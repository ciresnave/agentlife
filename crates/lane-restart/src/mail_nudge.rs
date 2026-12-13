// SPDX-License-Identifier: MIT OR Apache-2.0

//! ROADMAP O22(a): a session that sits idle with mail waiting. The launcher asks for a start only when a role has
//! mail, so a start refused `already-running` for a lane that has been idle leaves a request file, and that lane's
//! host types one line into the session telling it to read its inbox. The host checks again before typing: a
//! line submitted into a dialog, or on top of a person's half-typed one, is worse than a late message.
//!
//! ROADMAP O21(b): the same host also types one line when its own session compacted and then wrote nothing. No
//! request is involved: a stalled lane may have no mail, so the launcher would never ask.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use lane_state::timestamp::Timestamp;

use crate::compaction_stall;

/// How long the lane's last hook write must be behind the clock before it counts as idle.
pub(crate) const IDLE_SECS: i64 = 300;

/// The least time between two lines typed by one host.
pub(crate) const REPEAT_SECS: i64 = 1800;

/// What the host types (then Enter). One line, ASCII.
pub(crate) const NUDGE_LINE: &str = "[lane-restart host] Mail is waiting for this lane. Fetch your Synapse inbox now (use the synapse CLI if the channel tools are missing), ack and act on it.";

pub(crate) fn request_path(state_dir: &Path, role: &str) -> PathBuf {
    state_dir.join(format!("mail-nudge-{role}.request"))
}

/// Seconds `role` has been idle: its turn has ended, it runs no subagent, and `IDLE_SECS` have passed.
/// `None` when it is not idle or its state cannot be read.
fn idle_since(state_dir: &Path, role: &str, now: Timestamp) -> Option<Timestamp> {
    let st = lane_state::state::load(state_dir, role).ok()?;
    let idle = !st.busy && st.subagents_running == 0 && now.secs_since(st.updated_at) >= IDLE_SECS;
    idle.then_some(st.updated_at)
}

/// The launcher side: leaves the request when the lane is idle. `Ok(false)`: not idle, nothing written.
pub(crate) fn request_if_idle(
    state_dir: &Path,
    role: &str,
    now: Timestamp,
) -> std::io::Result<bool> {
    if idle_since(state_dir, role, now).is_none() {
        return Ok(false);
    }
    std::fs::write(request_path(state_dir, role), now.to_rfc3339())?;
    Ok(true)
}

/// True when a chunk of outer input holds something a person did. A terminal answers queries and reports focus on
/// the same stream, with more kinds of reply than can be listed, so this names what a keyboard sends: text and
/// control bytes, Alt chords, history arrows, `~` keys (paste, delete), and the kitty and win32 key encodings.
/// Every other escape sequence is the terminal talking.
pub(crate) fn is_typing(chunk: &[u8]) -> bool {
    let mut rest = chunk;
    while let Some((&first, tail)) = rest.split_first() {
        if first != 0x1b {
            return true;
        }
        match tail.split_first() {
            // A lone Esc is a key.
            None => return true,
            Some((b'[', body)) => {
                let Some(end) = body.iter().position(|b| (0x40..=0x7e).contains(b)) else {
                    return false;
                };
                if csi_is_a_key(&body[..end], body[end]) {
                    return true;
                }
                rest = &body[end + 1..];
            }
            Some((b'O', body)) => return matches!(body.first(), Some(b'A' | b'B')),
            // OSC, DCS and APC replies run to BEL or `ESC \`.
            Some((b']' | b'P' | b'_', body)) => {
                let Some(end) = body.iter().position(|&b| b == 0x07 || b == 0x1b) else {
                    return false;
                };
                let skip = if body[end] == 0x07 { 1 } else { 2 };
                rest = body.get(end + skip..).unwrap_or_default();
            }
            Some(_) => return true,
        }
    }
    false
}

/// `ESC [ params final`: whether a key press sends it.
fn csi_is_a_key(params: &[u8], last: u8) -> bool {
    if matches!(params.first(), Some(b'?' | b'>' | b'<' | b'=')) {
        return false;
    }
    match last {
        b'A' | b'B' | b'~' | b'u' => true,
        // win32-input-mode: Vk;Sc;Uc;Kd;Cs;Rc. A key going down that carries a character, or Up or Down.
        b'_' => {
            let n: Vec<u32> = params
                .split(|&b| b == b';')
                .map(|p| {
                    std::str::from_utf8(p)
                        .ok()
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(0)
                })
                .collect();
            let at = |i: usize| n.get(i).copied().unwrap_or(0);
            at(3) == 1 && (at(2) != 0 || matches!(at(0), 38 | 40))
        }
        _ => false,
    }
}

/// True when the screen shows a choice that Enter would answer.
fn shows_a_dialog(screen: &str) -> bool {
    let lower = screen.to_ascii_lowercase();
    ["enter to confirm", "enter to select", "esc to cancel"]
        .iter()
        .any(|footer| lower.contains(footer))
}

/// What the host does with the request.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// No request.
    Nothing,
    /// A request that must not be acted on now, with why. The request is gone; the launcher asks again.
    Skip(&'static str),
    /// Type this line.
    Type(&'static str),
}

/// What the host types at a lane that compacted and then wrote nothing (ROADMAP O21).
pub(crate) const STALL_LINE: &str = "[lane-restart host] No reply since this session's context was compacted. Continue the work from the summary and your HANDOFF, and check your Synapse inbox.";

/// ROADMAP O21(b): whether to type [`STALL_LINE`]. The transcript is the one named for the lane's recorded
/// session, never a neighbour's. `busy` is not asked: a lane stalled mid-turn still reads busy.
pub(crate) fn stall_verdict(
    state_dir: &Path,
    projects_root: &Path,
    role: &str,
    now: Timestamp,
    screen: &str,
    last_typed: Option<Timestamp>,
    last_nudge: Option<Timestamp>,
) -> Verdict {
    let Ok(st) = lane_state::state::load(state_dir, role) else {
        return Verdict::Nothing;
    };
    let transcript = projects_root
        .join(compaction_stall::project_dir_name(&st.cwd))
        .join(format!("{}.jsonl", st.session_id));
    let Ok(tail) = compaction_stall::read_tail(&transcript) else {
        return Verdict::Nothing;
    };
    let stalled = compaction_stall::stalled_secs(&tail, now)
        .is_some_and(|s| s >= compaction_stall::STALL_AFTER_SECS);
    if !stalled || last_nudge.is_some_and(|t| now.secs_since(t) < REPEAT_SECS) {
        return Verdict::Nothing;
    }
    if st.subagents_running > 0 {
        return Verdict::Skip("a subagent is running");
    }
    if last_typed.is_some_and(|t| now.secs_since(t) < REPEAT_SECS) {
        return Verdict::Skip("someone typed at the keyboard");
    }
    if shows_a_dialog(screen) {
        return Verdict::Skip("a dialog is on the screen");
    }
    Verdict::Type(STALL_LINE)
}

/// The host side. Consumes the request whatever the answer.
pub(crate) fn take_request(
    state_dir: &Path,
    role: &str,
    now: Timestamp,
    screen: &str,
    last_typed: Option<Timestamp>,
    last_nudge: Option<Timestamp>,
) -> Verdict {
    let path = request_path(state_dir, role);
    if !path.exists() {
        return Verdict::Nothing;
    }
    if std::fs::remove_file(&path).is_err() {
        return Verdict::Skip("the request cannot be removed");
    }
    let Some(idle_from) = idle_since(state_dir, role, now) else {
        return Verdict::Skip("the lane is not idle");
    };
    if last_nudge.is_some_and(|t| now.secs_since(t) < REPEAT_SECS) {
        return Verdict::Skip("a line was typed recently");
    }
    if last_typed.is_some_and(|t| t >= idle_from || now.secs_since(t) < REPEAT_SECS) {
        return Verdict::Skip("someone typed at the keyboard");
    }
    if shows_a_dialog(screen) {
        return Verdict::Skip("a dialog is on the screen");
    }
    Verdict::Type(NUDGE_LINE)
}

/// What one running host needs to act on requests.
pub(crate) struct Watcher {
    state_dir: PathBuf,
    role: String,
    /// How often the loop looks for a request, and how long after the text the Enter follows (one write holding
    /// both reads as a paste, which leaves the line in the box unsent).
    every: Duration,
    pub(crate) submit_after: Duration,
    next: Instant,
    last_nudge: Option<Timestamp>,
    /// `~/.claude/projects`, where the lane's transcript is; `None`: no stall look.
    projects_root: Option<PathBuf>,
    /// The stall look reads a transcript's end, so it runs on every twelfth pass (once a minute).
    next_stall: Instant,
    last_skip: Option<&'static str>,
}

impl Watcher {
    pub(crate) fn new(state_dir: PathBuf, role: &str) -> Self {
        let mut watcher = Self::with_times(
            state_dir,
            role,
            Duration::from_secs(5),
            Duration::from_secs(1),
        );
        watcher.projects_root =
            crate::paths::home_dir().map(|home| home.join(".claude").join("projects"));
        watcher
    }

    pub(crate) fn with_times(
        state_dir: PathBuf,
        role: &str,
        every: Duration,
        submit_after: Duration,
    ) -> Self {
        Self {
            state_dir,
            role: role.to_string(),
            every,
            submit_after,
            next: Instant::now() + every,
            last_nudge: None,
            projects_root: None,
            next_stall: Instant::now() + every,
            last_skip: None,
        }
    }

    /// One pass of the host's loop. `screen` is read only when a look is due.
    pub(crate) fn tick(
        &mut self,
        screen: impl FnOnce() -> String,
        last_typed: Option<Timestamp>,
    ) -> Verdict {
        if Instant::now() < self.next {
            return Verdict::Nothing;
        }
        self.next = Instant::now() + self.every;
        let now = Timestamp::now();
        let verdict = if request_path(&self.state_dir, &self.role).exists() {
            take_request(
                &self.state_dir,
                &self.role,
                now,
                &screen(),
                last_typed,
                self.last_nudge,
            )
        } else {
            self.look_for_stall(now, screen, last_typed)
        };
        if matches!(verdict, Verdict::Type(_)) {
            self.last_nudge = Some(now);
        }
        verdict
    }

    /// One stall look when it is due. A standing reason not to type is reported once, not every minute.
    fn look_for_stall(
        &mut self,
        now: Timestamp,
        screen: impl FnOnce() -> String,
        last_typed: Option<Timestamp>,
    ) -> Verdict {
        let Some(root) = &self.projects_root else {
            return Verdict::Nothing;
        };
        if Instant::now() < self.next_stall {
            return Verdict::Nothing;
        }
        self.next_stall = Instant::now() + self.every * 12;
        let verdict = stall_verdict(
            &self.state_dir,
            root,
            &self.role,
            now,
            &screen(),
            last_typed,
            self.last_nudge,
        );
        let skip = match verdict {
            Verdict::Skip(why) => Some(why),
            _ => None,
        };
        if skip.is_some() && skip == self.last_skip {
            return Verdict::Nothing;
        }
        self.last_skip = skip;
        verdict
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_800_000_000;

    fn at(secs: i64) -> Timestamp {
        Timestamp::from_unix_secs(secs).unwrap()
    }

    fn lane(dir: &Path, busy: bool, subagents: u32, idle_secs: i64) {
        let mut st = crate::testing::state_at("alpha", "s", "Stop");
        st.busy = busy;
        st.subagents_running = subagents;
        st.updated_at = at(NOW - idle_secs);
        std::fs::write(dir.join("alpha.json"), serde_json::to_string(&st).unwrap()).unwrap();
    }

    fn take(dir: &Path, screen: &str, typed: Option<i64>, nudged: Option<i64>) -> Verdict {
        take_request(dir, "alpha", at(NOW), screen, typed.map(at), nudged.map(at))
    }

    #[test]
    fn a_request_is_left_only_for_an_idle_lane() {
        for (busy, subagents, idle, want) in [
            (false, 0, IDLE_SECS, true),
            (false, 0, IDLE_SECS - 1, false),
            (true, 0, 900, false),
            (false, 1, 900, false),
        ] {
            let d = tempfile::tempdir().unwrap();
            lane(d.path(), busy, subagents, idle);
            let left = request_if_idle(d.path(), "alpha", at(NOW)).unwrap();
            assert_eq!(left, want, "busy {busy} subagents {subagents} idle {idle}");
            assert_eq!(request_path(d.path(), "alpha").exists(), want);
        }
        let d = tempfile::tempdir().unwrap();
        assert!(!request_if_idle(d.path(), "alpha", at(NOW)).unwrap());
    }

    #[test]
    fn the_host_types_only_into_an_idle_untouched_prompt_and_consumes_the_request() {
        let d = tempfile::tempdir().unwrap();
        lane(d.path(), false, 0, 600);
        assert_eq!(take(d.path(), "> ", None, None), Verdict::Nothing);
        for (screen, typed, nudged, want) in [
            ("> ", None, None, Verdict::Type(NUDGE_LINE)),
            (
                "> ",
                Some(NOW - 7200),
                Some(NOW - REPEAT_SECS),
                Verdict::Type(NUDGE_LINE),
            ),
            (
                "> ",
                None,
                Some(NOW - 60),
                Verdict::Skip("a line was typed recently"),
            ),
            (
                "> ",
                Some(NOW - 100),
                None,
                Verdict::Skip("someone typed at the keyboard"),
            ),
            (
                "1. Yes\nEnter to confirm",
                None,
                None,
                Verdict::Skip("a dialog is on the screen"),
            ),
        ] {
            assert!(request_if_idle(d.path(), "alpha", at(NOW)).unwrap());
            assert_eq!(take(d.path(), screen, typed, nudged), want);
            assert!(!request_path(d.path(), "alpha").exists());
        }
        std::fs::write(request_path(d.path(), "alpha"), "x").unwrap();
        lane(d.path(), true, 0, 600);
        assert_eq!(
            take(d.path(), "> ", None, None),
            Verdict::Skip("the lane is not idle")
        );
    }

    #[test]
    fn a_compaction_stall_is_typed_at_only_when_nothing_else_is_using_the_prompt() {
        let d = tempfile::tempdir().unwrap();
        let root = tempfile::tempdir().unwrap();
        lane(d.path(), true, 0, 900);
        let st = lane_state::state::load(d.path(), "alpha").unwrap();
        let dir = root
            .path()
            .join(crate::compaction_stall::project_dir_name(&st.cwd));
        std::fs::create_dir_all(&dir).unwrap();
        let summary = |age: i64| {
            format!(
                "{{\"type\":\"user\",\"isCompactSummary\":true,\"timestamp\":\"{}\"}}\n",
                at(NOW - age).to_rfc3339()
            )
        };
        let own = dir.join(format!("{}.jsonl", st.session_id));
        let stall = |screen: &str, typed: Option<i64>, nudged: Option<i64>| {
            stall_verdict(
                d.path(),
                root.path(),
                "alpha",
                at(NOW),
                screen,
                typed.map(at),
                nudged.map(at),
            )
        };
        // A neighbour's stalled transcript in the same project is not this lane's.
        std::fs::write(dir.join("other.jsonl"), summary(900)).unwrap();
        assert_eq!(stall("> ", None, None), Verdict::Nothing);
        std::fs::write(&own, summary(599)).unwrap();
        assert_eq!(stall("> ", None, None), Verdict::Nothing);
        std::fs::write(&own, summary(600)).unwrap();
        assert_eq!(stall("> ", None, None), Verdict::Type(STALL_LINE));
        assert_eq!(stall("> ", None, Some(NOW - 60)), Verdict::Nothing);
        assert_eq!(
            stall("> ", Some(NOW - 100), None),
            Verdict::Skip("someone typed at the keyboard")
        );
        assert_eq!(
            stall("Enter to confirm", None, None),
            Verdict::Skip("a dialog is on the screen")
        );
        lane(d.path(), true, 1, 900);
        assert_eq!(
            stall("> ", None, None),
            Verdict::Skip("a subagent is running")
        );
    }

    #[test]
    fn the_running_watcher_types_at_a_stall_once() {
        let d = tempfile::tempdir().unwrap();
        let root = tempfile::tempdir().unwrap();
        lane(d.path(), true, 0, 900);
        let st = lane_state::state::load(d.path(), "alpha").unwrap();
        let dir = root
            .path()
            .join(crate::compaction_stall::project_dir_name(&st.cwd));
        std::fs::create_dir_all(&dir).unwrap();
        // The watcher reads the real clock, so this summary is long past.
        std::fs::write(
            dir.join(format!("{}.jsonl", st.session_id)),
            "{\"type\":\"user\",\"isCompactSummary\":true,\"timestamp\":\"2026-01-01T00:00:00Z\"}\n",
        )
        .unwrap();
        let mut w = Watcher::with_times(
            d.path().to_path_buf(),
            "alpha",
            Duration::ZERO,
            Duration::ZERO,
        );
        assert_eq!(w.tick(|| "> ".into(), None), Verdict::Nothing, "no root");
        w.projects_root = Some(root.path().to_path_buf());
        assert_eq!(
            w.tick(|| "Esc to cancel".into(), None),
            Verdict::Skip("a dialog is on the screen")
        );
        assert_eq!(
            w.tick(|| "Esc to cancel".into(), None),
            Verdict::Nothing,
            "said once"
        );
        assert_eq!(w.tick(|| "> ".into(), None), Verdict::Type(STALL_LINE));
        assert_eq!(w.tick(|| "> ".into(), None), Verdict::Nothing);
    }

    #[test]
    fn terminal_reports_are_not_typing() {
        for reply in [
            &b"\x1b[12;40R"[..],
            b"\x1b[?62;22c",
            b"\x1b[>0;10;1c",
            b"\x1b[I",
            b"\x1b[O",
            b"\x1b[?2026;2$y",
            b"\x1b[?0u",
            b"\x1b[4;600;800t",
            b"\x1b[<35;10;5M",
            b"\x1b]11;rgb:0/0/0\x07",
            b"\x1bP>|WindowsTerminal\x1b\\",
            b"\x1b[1;1R\x1b[I",
            b"\x1b[16;42;0;1;16;1_",
            b"\x1b[65;30;97;0;0;1_",
        ] {
            assert!(!is_typing(reply), "{reply:?}");
        }
        for typing in [
            &b"a"[..],
            b"\r",
            b"\x1b",
            b"\x1b[A",
            b"\x1bOB",
            b"\x1bb",
            b"\x1b[200~text",
            b"\x1b[97u",
            b"\x1b[65;30;97;1;0;1_",
            b"\x1b[38;72;0;1;256;1_",
            b"\x1b[Iyes please",
        ] {
            assert!(is_typing(typing), "{typing:?}");
        }
    }
}
