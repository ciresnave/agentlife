// SPDX-License-Identifier: MIT OR Apache-2.0
//! `agentlife launcher`: the always-on launch-on-message service, **notifier-only** build
//! (`docs/LAUNCHER-SERVICE.md`, build order step 1).
//!
//! The decision logic is the `launcher` crate's (`Engine`, `service::cycle`); this module is the
//! seam to the real world: the Synapse daemon through `synapsed-client`, the registry and launch
//! specs for "is this a lane that may be launched", the process table, the PM notification, one
//! OS advisory lock and the caller record that lets `lane-restart start` recognise the service.
//!
//! It never starts a lane: the mechanism it hands the engine always fails closed, and rule 7
//! (no standing grant, M5 unbuilt, board 216) answers `refused: no-grant` before it could be
//! called.

use crate::identity::{ProcessTable, SysinfoTable};
use crate::list::{liveness, Liveness};
use crate::registry::{Intent, Registry};
use lane_restart::start::{launcher_record_name, LauncherRecord, LAUNCHER_ROLE};
use launcher::service::{Notify, Source, SourceError};
use launcher::{Directory, Lane, LaunchResult, MechResult, Mechanism, Outcome, Signal};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Synapse's `launch_wait` default. Provisional and UNMEASURED (N=0 real claims): it only paces
/// the stale-`started` alarm, which cannot fire in notifier-only mode.
pub const LAUNCH_WAIT_SECS: i64 = 120;
/// The long-poll hold, at the daemon's own cap.
pub const POLL_WAIT_SECS: u64 = 30;
/// The role stall alarms go to.
pub const ALARM_ROLE: &str = "pm";

/// The store file in the lane state directory.
pub fn store_path(state_dir: &Path) -> PathBuf {
    state_dir.join("launcher-store.json")
}

/// The instance lock file in the lane state directory.
pub fn lock_path(state_dir: &Path) -> PathBuf {
    state_dir.join("launcher.lock")
}

// ---------------------------------------------------------------------------------------------
// The daemon.

/// Signals out of a `/v1/waiting` reply (`{"roles": [...]}`). An entry that does not parse (no
/// id, no attempt) cannot be answered, so it is counted and skipped, never guessed at. Only the
/// four fields of [`Signal`] are read: nothing else in an entry is trusted or kept.
pub fn parse_signals(reply: &Value) -> (Vec<Signal>, usize) {
    let mut ok = Vec::new();
    let mut skipped = 0;
    match reply.get("roles").and_then(Value::as_array) {
        Some(entries) => {
            for e in entries {
                match serde_json::from_value::<Signal>(e.clone()) {
                    Ok(s) => ok.push(s),
                    Err(_) => skipped += 1,
                }
            }
        }
        None => skipped += 1,
    }
    (ok, skipped)
}

/// `launch_senders_set` from `GET /v1/stats` (synapsed rc.178 and later). `None` when the field is
/// absent or not a boolean, which includes a daemon too old to have an allowlist: not a yes.
pub fn parse_senders_set(reply: &Value) -> Option<bool> {
    reply.get("launch_senders_set").and_then(Value::as_bool)
}

/// Role names `/v1/list` shows `online` (`{"roles": [{"global_id": "<role>@<account>", ...}]}`).
pub fn parse_online(reply: &Value) -> BTreeSet<String> {
    reply
        .get("roles")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|e| e.get("online").and_then(Value::as_bool) == Some(true))
        .filter_map(|e| e.get("global_id").and_then(Value::as_str))
        .filter_map(|g| g.split('@').next())
        .map(str::to_string)
        .collect()
}

/// A daemon refusal as the cycle understands it.
pub fn map_error(e: synapsed_client::MailError) -> SourceError {
    use synapsed_client::MailError as M;
    match e {
        M::Api { kind, message, .. } => match kind.as_str() {
            "unauthorized" | "forbidden" | "superseded" => {
                SourceError::Unauthorized(format!("{kind}: {message}"))
            }
            "stale_signal" => SourceError::Stale,
            _ => SourceError::Unavailable(format!("{kind}: {message}")),
        },
        other => SourceError::Unavailable(other.to_string()),
    }
}

/// The `outcome` string of `POST /v1/launch-result`: the client's own wire string for [`launch_outcome`].
pub fn outcome_wire(o: Outcome) -> &'static str {
    launch_outcome(o).as_str()
}

/// The client's typed outcome for `POST /v1/launch-result`. Synapse's daemon accepts EXACTLY these
/// four (anything else is a 400 `malformed`), and the client's enum can name no other; `dry-run` is
/// never posted.
pub fn launch_outcome(o: Outcome) -> synapsed_client::LaunchOutcome {
    use synapsed_client::LaunchOutcome as W;
    match o {
        Outcome::Started => W::Started,
        Outcome::AlreadyRunning => W::AlreadyRunning,
        Outcome::Refused => W::Refused,
        Outcome::Failed => W::Failed,
    }
}

/// The daemon's announce file in the Synapse home (`synapsed-client`'s `ANNOUNCE_FILE`).
const ANNOUNCE_FILE: &str = "synapsed.json";

/// The address the announce file names (`{"addr": "127.0.0.1:port", ...}`); `None` when the text
/// is not that. Reads nothing else from it.
pub fn announce_addr(text: &str) -> Option<std::net::SocketAddr> {
    serde_json::from_str::<Value>(text)
        .ok()?
        .get("addr")?
        .as_str()?
        .parse()
        .ok()
}

/// Whether something accepts a connection at the address the home's announce file names. It sends
/// nothing and proves nothing (`Daemon::connect` does the proof); it only answers "is there a
/// daemon to find", because `Daemon::connect` STARTS a bare `synapsed` when nothing answers, with
/// none of the environment the daemon's own task sets (`SYNAPSE_LAUNCHER_ROLES`,
/// `SYNAPSE_LAUNCH_SENDERS`). That auto-start at logon, ahead of the task, left the launcher
/// refused on the launch routes (PM, 2026-11-21: synapsed pid 19312, auto-spawned 04:50:47).
pub fn daemon_listening(home: &Path) -> bool {
    std::fs::read_to_string(home.join(ANNOUNCE_FILE))
        .ok()
        .and_then(|t| announce_addr(&t))
        .is_some_and(|a| {
            std::net::TcpStream::connect_timeout(&a, std::time::Duration::from_secs(1)).is_ok()
        })
}

/// Polls [`daemon_listening`] every `pause` until it is true (`max_polls`: `None` = for ever, the
/// service; `Some(n)` = n polls, for tests). `on_wait` gets the poll count (0, 1, ...) before each
/// sleep. Returns whether a daemon is listening. It never starts one: the launcher's only way to
/// reach `synapsed_client::Daemon::connect` (which would `spawn_daemon`) is after this is true.
pub fn wait_for_daemon(
    home: &Path,
    max_polls: Option<u32>,
    pause: std::time::Duration,
    mut on_wait: impl FnMut(u32),
) -> bool {
    let mut n = 0u32;
    loop {
        if daemon_listening(home) {
            return true;
        }
        if max_polls.is_some_and(|m| n >= m) {
            return false;
        }
        on_wait(n);
        n += 1;
        std::thread::sleep(pause);
    }
}

/// The real daemon, as role [`LAUNCHER_ROLE`].
pub struct SynapseSource {
    /// Bound to ONE daemon instance (its session cache is keyed by it); [`SynapseSource::reconnect`]
    /// replaces it after a daemon restart.
    daemon: std::cell::RefCell<synapsed_client::Daemon>,
    home: PathBuf,
    /// The home's account: `/v1/send` wants `role@account` (measured on a scratch daemon
    /// 2026-10-17: a bare `pm` is `unknown_recipient`).
    account: String,
    notes: std::cell::RefCell<Vec<String>>,
    /// The lane state directory whose wake-at registry (`docs/WAKE-AT.md`) the cycle reads; `None`: no wakes.
    wake_dir: Option<PathBuf>,
}

impl SynapseSource {
    /// Reads the wake-at registry in `dir` each cycle.
    pub fn with_wake_dir(mut self, dir: PathBuf) -> Self {
        self.wake_dir = Some(dir);
        self
    }

    /// Finds this home's daemon (starting `synapsed` if nothing answers, as every Synapse client
    /// does) and proves it.
    pub fn connect(home: &Path) -> Result<Self, String> {
        let account = account_of(home)?;
        synapsed_client::Daemon::connect(home)
            .map(|daemon| SynapseSource {
                daemon: std::cell::RefCell::new(daemon),
                home: home.to_path_buf(),
                account,
                notes: std::cell::RefCell::new(Vec::new()),
                wake_dir: None,
            })
            .map_err(|e| e.to_string())
    }

    /// Finds and proves the daemon again. A handle only knows the instance it connected to, so
    /// after a daemon restart it keeps sending the old instance's token and every call is refused
    /// `unauthorized` (2026-12-12: no lane was woken from 03:56Z). `Ok(true)`: a new instance, whose
    /// next call claims the role afresh. `Ok(false)`: the same instance, so its refusal stands
    /// (re-claiming could take the role from another holder). Never starts a daemon.
    pub fn reconnect(&self) -> Result<bool, String> {
        if !daemon_listening(&self.home) {
            return Err("synapsed is not listening".into());
        }
        let fresh = synapsed_client::Daemon::connect(&self.home).map_err(|e| e.to_string())?;
        let changed = fresh.instance_id() != self.daemon.borrow().instance_id();
        *self.daemon.borrow_mut() = fresh;
        Ok(changed)
    }

    /// Sends one message to `to_role` as [`LAUNCHER_ROLE`]. `message_id` is the caller's, so a
    /// resend is a duplicate at the daemon, not a second copy.
    pub fn send(&self, to_role: &str, message_id: &str, text: &str) -> Result<(), String> {
        self.daemon
            .borrow()
            .call(
                LAUNCHER_ROLE,
                "/v1/send",
                Some(&send_body(
                    &qualify(to_role, &self.account),
                    message_id,
                    text,
                )),
            )
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// Holds a valid session for the role: the cached one, else a claim. The caller record is
    /// written only after this succeeds.
    pub fn session_ok(&self) -> Result<(), SourceError> {
        self.daemon
            .borrow()
            .session_info(LAUNCHER_ROLE)
            .map(|_| ())
            .map_err(map_error)
    }
}

impl Source for SynapseSource {
    fn due_wakes(&self, now: i64) -> Vec<launcher::service::WakeDue> {
        let Some(dir) = &self.wake_dir else {
            return Vec::new();
        };
        let reg = match lane_restart::wakes::Registry::load(dir) {
            Ok(r) => r,
            Err(e) => {
                // Loud, never "no wakes": an unreadable registry must not look empty.
                self.notes.borrow_mut().push(format!("wakes: {e}"));
                return Vec::new();
            }
        };
        let at = lane_state::timestamp::Timestamp::from_unix_secs(now).unwrap_or_else(|| {
            lane_state::timestamp::Timestamp::from_unix_secs(0).expect("the epoch is in range")
        });
        lane_restart::wakes::due(&reg, at)
            .into_iter()
            .map(|w| launcher::service::WakeDue {
                role: w.role.clone(),
                event: w.event.clone(),
                signal_id: lane_restart::wakes::signal_id(w),
                due_ts: lane_restart::wakes::due_at(w).unix_secs(),
            })
            .collect()
    }

    fn consume_wake(&self, w: &launcher::service::WakeDue) {
        let Some(dir) = &self.wake_dir else { return };
        if let Err(e) = lane_restart::wakes::consume_by_signal(dir, &w.role, &w.event, &w.signal_id)
        {
            self.notes.borrow_mut().push(format!(
                "wakes: could not consume {} {}: {e}",
                w.role, w.event
            ));
        }
    }

    fn waiting(&self, wait_secs: u64) -> Result<Vec<Signal>, SourceError> {
        let reply = self
            .daemon
            .borrow()
            .waiting(LAUNCHER_ROLE, wait_secs)
            .map_err(map_error)?;
        let (signals, skipped) = parse_signals(&reply);
        if skipped > 0 {
            // The readable entries are still answered; the unreadable ones are named in the log
            // every poll they stay (they cannot be answered, so they are never dropped silently).
            self.notes.borrow_mut().push(format!(
                "waiting: {skipped} entr{} could not be read (no id, attempt or epoch) and was not answered",
                if skipped == 1 { "y" } else { "ies" }
            ));
        }
        if skipped > 0 && signals.is_empty() {
            return Err(SourceError::Unavailable(format!(
                "{skipped} waiting entries could not be read"
            )));
        }
        Ok(signals)
    }

    fn post(&self, r: &LaunchResult) -> Result<(), SourceError> {
        let outcome = launch_outcome(r.outcome);
        let reason = (!r.reason.is_empty()).then_some(r.reason.as_str());
        self.daemon
            .borrow()
            .launch_result(
                LAUNCHER_ROLE,
                &r.signal_id,
                &r.epoch,
                r.attempt,
                &r.role,
                outcome,
                reason,
            )
            .map(|_| ())
            .map_err(map_error)
    }

    fn clear(&self, role: &str) -> Result<(), SourceError> {
        self.daemon
            .borrow()
            .launch_clear(LAUNCHER_ROLE, role)
            .map(|_| ())
            .map_err(map_error)
    }

    fn online(&self) -> Result<BTreeSet<String>, SourceError> {
        self.daemon
            .borrow()
            .call(LAUNCHER_ROLE, "/v1/list", None)
            .map(|v| parse_online(&v))
            .map_err(map_error)
    }

    fn senders_set(&self) -> Result<bool, SourceError> {
        let stats = self
            .daemon
            .borrow()
            .call(LAUNCHER_ROLE, "/v1/stats", None)
            .map_err(map_error)?;
        parse_senders_set(&stats)
            .ok_or_else(|| SourceError::Unavailable("stats has no launch_senders_set".into()))
    }

    fn settle(&self, role: &str, signal_id: &str) -> bool {
        // The state directory is the wake dir the service was given; without one there is no ledger to write.
        self.wake_dir
            .as_deref()
            .is_some_and(|d| lane_restart::launcher_gate::write_settle_row(d, role, signal_id))
    }

    fn drain_notes(&self) -> Vec<String> {
        std::mem::take(&mut *self.notes.borrow_mut())
    }
}

// ---------------------------------------------------------------------------------------------
// What the engine asks about the machine.

/// Rule 3 and the intent rule, read from the registry and the launch specs: launchable only if
/// registry intent is `wanted` or `lazy` AND the spec is neither `suspended` nor `stopping`.
pub struct RegistryDirectory<'a> {
    pub registry: &'a Registry,
    pub lane_state_dir: &'a Path,
    pub table: &'a dyn ProcessTable,
    /// The config's `lazy_enabled` (ships off). Off, a soft stop is a stop like any other here and
    /// rule 7 grants nothing, exactly as before the implied grant (board 216) was read.
    pub wake_enabled: std::cell::Cell<bool>,
}

/// What a lane's launch spec says to the launcher, by the predicate `lane-restart start` applies
/// itself (`launcher_may_start`), so the two cannot disagree.
enum SpecVerdict {
    /// No spec file at all: the registry decides (`lane-restart start` refuses a role with no spec).
    Absent,
    /// A spec that exists but may not be used: it records a hard or unclassified stop, or is
    /// corrupt, incomplete, another role's, or of a newer schema. Fails closed.
    Blocked,
    /// A spec the launcher may start from. `soft_stop` is true when it records a soft stop
    /// (`suspended`/`stopping` with `stop_kind` soft), false for a crash or a lane marked running.
    Startable { soft_stop: bool },
}

impl RegistryDirectory<'_> {
    /// The spec stops the launcher: it records a stop, or it exists but cannot be used (corrupt,
    /// incomplete, another role's, a newer schema). Only a spec that is genuinely absent leaves
    /// the decision to the registry (`lane-restart start` itself refuses a role with no spec).
    /// An unusable spec fails closed because it may be hiding a deliberate stop.
    fn spec_verdict(&self, role: &str) -> SpecVerdict {
        use lane_restart::spec::{SpecError, SpecState};
        match lane_restart::spec::read(self.lane_state_dir, role) {
            Err(SpecError::NotFound(_)) => SpecVerdict::Absent,
            Err(_) => SpecVerdict::Blocked,
            Ok(s) => {
                if s.role.as_str() != role
                    || s.check().is_err()
                    || lane_restart::start::launcher_may_start(&s).is_err()
                {
                    return SpecVerdict::Blocked;
                }
                SpecVerdict::Startable {
                    soft_stop: matches!(s.state, SpecState::Suspended | SpecState::Stopping),
                }
            }
        }
    }

    fn records(&self, role: &str) -> Option<Vec<crate::registry::AgentRecord>> {
        let listing = self.registry.list().ok()?;
        Some(
            listing
                .records
                .into_iter()
                .filter(|r| r.spec_role().as_deref() == Some(role))
                .collect(),
        )
    }
}

impl Directory for RegistryDirectory<'_> {
    fn lane(&self, role: &str) -> Lane {
        let Some(recs) = self.records(role) else {
            // An unreadable registry launches nothing, but it is not a verdict on the role: the
            // refusal is conditional and re-checked (a terminal `unknown-role` here once left three
            // soft-stopped lanes unwakeable after a registry write raced the read).
            return Lane::Unavailable;
        };
        // The role's intent is its CURRENT record's: the registry keeps one record per agent, so a
        // parked old agent and a wanted newer one can share a role, and the old row must not
        // override the lane that is wanted now. The newest by `first_seen` is the current one.
        let Some(current) = recs.iter().max_by_key(|r| r.first_seen) else {
            // A registry-less lane is known by its spec alone, and only with the wake path on: a
            // spec the launcher may start from makes it launchable. A blocked or absent spec, or
            // the wake path off, leaves it unknown, as before (pinned by a test: an unsigned soft
            // stop, a hard stop and a corrupt file all read `unknown-role` here).
            return match self.spec_verdict(role) {
                SpecVerdict::Startable { .. } if self.wake_enabled.get() => Lane::Launchable,
                _ => Lane::Unknown,
            };
        };
        let closed = matches!(current.intent, Intent::Closed { .. });
        match self.spec_verdict(role) {
            SpecVerdict::Blocked => Lane::ClosedOnPurpose,
            // `agentlife stop --soft` leaves registry intent `Closed{exited}` and writes `soft`
            // in the spec, which is the authority (`start.rs`); only with the wake path on.
            SpecVerdict::Startable { soft_stop: true } if self.wake_enabled.get() => {
                Lane::Launchable
            }
            SpecVerdict::Startable { soft_stop: true } => Lane::ClosedOnPurpose,
            _ if closed => Lane::ClosedOnPurpose,
            _ => Lane::Launchable,
        }
    }

    /// Rule 7. The grant is the implied one of board 216 (CireSnave: "216: yes"): a lane whose spec
    /// the launcher may start from (a soft stop, a crash) is granted; a hard or unclassified stop,
    /// an unusable spec and no spec are not. Nothing is granted while `lazy_enabled` is off. There
    /// is no M5 store behind this (docs/M5-WAKE-DESIGN.md).
    fn granted(&self, role: &str) -> bool {
        self.wake_enabled.get()
            && matches!(self.spec_verdict(role), SpecVerdict::Startable { .. })
            // The grant never exceeds the lane rule: a closed registry intent that no soft stop
            // overrides is not granted even though a spec says `running`.
            && self.lane(role) == Lane::Launchable
    }

    fn running(&self, role: &str) -> bool {
        self.records(role).is_some_and(|recs| {
            recs.iter()
                .any(|r| liveness(r, self.table).0 == Liveness::Running)
        })
    }
}

/// The real mechanism behind the wake switch, which the service re-reads every cycle: while the switch
/// is off a start answers `wake-off` and nothing is spawned, even if a decision slipped through.
pub struct SwitchedMechanism<'a> {
    pub inner: LaneRestartMechanism,
    pub wake: &'a std::cell::Cell<bool>,
}

impl Mechanism for SwitchedMechanism<'_> {
    fn start(&self, role: &str, model: &str, signal_id: &str) -> MechResult {
        if self.wake.get() {
            self.inner.start(role, model, signal_id)
        } else {
            MechResult::Failed("wake-off".into())
        }
    }
}

/// The notifier-only mechanism: it starts nothing. Rule 7 refuses before it can be called; if a
/// later change ever reaches it, the answer is a failure, never a launch.
pub struct NoMechanism;

/// What [`refresh_sibling`] did.
#[derive(Debug, PartialEq, Eq)]
pub enum SiblingRefresh {
    /// The sibling already is the launcher's version: nothing touched.
    Same(String),
    /// Replaced; the old one is kept at `kept`, and both files' SHA-256 were read back equal.
    Replaced {
        from: Option<String>,
        to: String,
        kept: Option<PathBuf>,
        sha256: String,
    },
    /// Not replaced, and why (source not the launcher's version, file held, copy or hash failed).
    /// Never silent: the caller logs it.
    NotReplaced(String),
}

/// PM option B (2026-11-21, ROADMAP O16): the launcher runs the `lane-restart` next to its own exe,
/// so at start it makes that sibling the launcher's own version, copying `source` (the installed
/// `.claude-hooks/lane-restart.exe`) over it ONLY when the versions differ and `source` IS the
/// launcher's version. The old file is renamed to `lane-restart.exe.bak-<version>` first (Windows
/// lets a running exe be renamed but not overwritten, so a file held by a live session moves aside
/// rather than blocking), the copy is read back by hash, and any failure puts the old file back.
/// `version_of` reads a file's `lane-restart --version` (injected so a test needs no real exe).
pub fn refresh_sibling(
    source: &Path,
    sibling: &Path,
    own: &str,
    version_of: &dyn Fn(&Path) -> Option<String>,
) -> SiblingRefresh {
    let sib_v = version_of(sibling);
    if sib_v.as_deref() == Some(own) {
        return SiblingRefresh::Same(own.to_string());
    }
    match version_of(source) {
        Some(v) if v == own => {}
        Some(v) => {
            return SiblingRefresh::NotReplaced(format!(
                "source {} is {v}, not {own}: not copying a build that does not match the launcher",
                source.display()
            ))
        }
        None => {
            return SiblingRefresh::NotReplaced(format!(
                "cannot read the version of source {}",
                source.display()
            ))
        }
    }
    let kept = sibling.exists().then(|| {
        let mut name = sibling.file_name().unwrap_or_default().to_os_string();
        name.push(format!(".bak-{}", sib_v.as_deref().unwrap_or("unknown")));
        sibling.with_file_name(name)
    });
    if let Some(bak) = &kept {
        let _ = std::fs::remove_file(bak);
        if let Err(e) = std::fs::rename(sibling, bak) {
            return SiblingRefresh::NotReplaced(format!(
                "held: cannot move {} aside: {e}",
                sibling.display()
            ));
        }
    }
    let put_back = |why: String| {
        let _ = std::fs::remove_file(sibling);
        if let Some(bak) = &kept {
            let _ = std::fs::rename(bak, sibling);
        }
        SiblingRefresh::NotReplaced(why)
    };
    if let Err(e) = std::fs::copy(source, sibling) {
        return put_back(format!("copy to {} failed: {e}", sibling.display()));
    }
    match (
        lane_restart::install::sha256_file(source),
        lane_restart::install::sha256_file(sibling),
    ) {
        (Ok(a), Ok(b)) if a == b => SiblingRefresh::Replaced {
            from: sib_v,
            to: own.to_string(),
            kept,
            sha256: a,
        },
        (a, b) => put_back(format!(
            "hash read-back differs or failed (source {a:?}, copy {b:?}); old file put back"
        )),
    }
}

/// The version in `lane-restart --version` output (`lane-restart 0.30.81` on the first line).
pub fn parse_lane_restart_version(out: &str) -> Option<&str> {
    out.lines()
        .next()?
        .strip_prefix("lane-restart ")?
        .split_whitespace()
        .next()
}

/// `<exe> --version` parsed; `None` when it cannot run or does not say `lane-restart <v>`.
pub fn lane_restart_version_of(exe: &Path) -> Option<String> {
    let out = std::process::Command::new(exe)
        .arg("--version")
        .stdin(std::process::Stdio::null())
        .output()
        .ok()?;
    parse_lane_restart_version(&String::from_utf8_lossy(&out.stdout)).map(str::to_string)
}

/// The log line naming the `lane-restart` the launcher will run and whether it matches this
/// launcher's own version (`own`). Runs `<exe> --version` (a read-only flag).
pub fn lane_restart_version_line(exe: &Path, own: &str) -> String {
    let out = std::process::Command::new(exe)
        .arg("--version")
        .stdin(std::process::Stdio::null())
        .output();
    let theirs = out.as_ref().ok().and_then(|o| {
        parse_lane_restart_version(&String::from_utf8_lossy(&o.stdout)).map(str::to_string)
    });
    match theirs {
        Some(v) if v == own => format!("lane-restart {} is {v}, same as this launcher", exe.display()),
        Some(v) => format!(
            "WARNING: lane-restart {} is {v} but this launcher is {own}: replace it with the matching build (a woken lane gets the OLD start prompt and claim step)",
            exe.display()
        ),
        None => format!("WARNING: cannot read the version of lane-restart {}", exe.display()),
    }
}

impl Mechanism for NoMechanism {
    fn start(&self, _role: &str, _model: &str, _signal_id: &str) -> MechResult {
        MechResult::Failed("mechanism-not-built".into())
    }
}

/// Maps one `lane-restart start --json` line to the mechanism's result. Anything it does not
/// recognise is a failure, never a start; a line that is not JSON is `unparsable-output`.
pub fn map_start_json(line: &str) -> MechResult {
    let Ok(v) = serde_json::from_str::<Value>(line) else {
        return MechResult::Failed("unparsable-output".into());
    };
    let field = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("");
    match (field("outcome"), field("reason")) {
        ("started", "awaiting-dialog") => MechResult::AwaitingDialog,
        ("started", _) => MechResult::Started,
        ("already-running", _) => MechResult::AlreadyRunning,
        ("failed", "held-for-memory") => MechResult::HeldForMemory,
        ("failed", "lock-held") => MechResult::LockHeld,
        ("refused", "invalid-role") => MechResult::InvalidArgument,
        (_, reason) if !reason.is_empty() => MechResult::Failed(reason.to_string()),
        _ => MechResult::Failed("unparsable-output".into()),
    }
}

thread_local! {
    /// What the start path said about a refusal (`held for memory: 3.1 GB free, floor 8 GB`), for the
    /// service log; drained by [`take_start_notes`]. The mechanism returns only a code.
    static NOTES: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    /// O22(b): channel notices given to lanes that started; drained by [`take_start_notices`].
    static NOTICES: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The `detail` of a `lane-restart start --json` line (present on a refusal), if any.
pub fn start_detail(line: &str) -> Option<String> {
    let v = serde_json::from_str::<Value>(line).ok()?;
    let d = v.get("detail")?.as_str()?;
    (!d.is_empty()).then(|| d.to_string())
}

/// O22(b): the `notice` of a `lane-restart start --json` line, the words the lane was given when its channel was
/// not expected to connect. Logged by the service so a deaf start is visible there too.
pub fn start_notice(line: &str) -> Option<String> {
    let v = serde_json::from_str::<Value>(line).ok()?;
    let n = v.get("notice")?.as_str()?;
    (!n.is_empty()).then(|| n.to_string())
}

/// Takes the channel notices given to started lanes since the last call.
pub fn take_start_notices() -> Vec<String> {
    NOTICES.with(|n| std::mem::take(&mut *n.borrow_mut()))
}

/// Takes the refusal details noted by starts since the last call.
pub fn take_start_notes() -> Vec<String> {
    NOTES.with(|n| std::mem::take(&mut *n.borrow_mut()))
}

/// The real mechanism: `lane-restart start --role R --model M --signal-id S --json`, run as a
/// direct child of this service (the caller identity `launcher_gate` accepts). It is only handed
/// to the engine when `lazy_enabled` is on.
pub struct LaneRestartMechanism {
    pub exe: PathBuf,
    pub timeout: std::time::Duration,
}

impl LaneRestartMechanism {
    /// `lane-restart` next to the running executable.
    pub fn sibling(timeout: std::time::Duration) -> std::io::Result<Self> {
        let me = std::env::current_exe()?;
        let name = format!("lane-restart{}", std::env::consts::EXE_SUFFIX);
        Ok(Self {
            exe: me.with_file_name(name),
            timeout,
        })
    }
}

/// The `--reason` of a start the launcher makes, which the ledger keeps. A wake-at signal's id is
/// `<role>:wake-<time>` (`lane_restart::wakes::signal_id`); any other id is a mail signal.
fn start_reason(role: &str, signal_id: &str) -> &'static str {
    let wake = signal_id
        .strip_prefix(role)
        .and_then(|r| r.strip_prefix(':'))
        .is_some_and(|r| r.starts_with(lane_restart::wakes::SIGNAL_MARK));
    if wake {
        "wake-at time reached"
    } else {
        "wake on mail"
    }
}

impl Mechanism for LaneRestartMechanism {
    fn start(&self, role: &str, model: &str, signal_id: &str) -> MechResult {
        use std::io::Read;
        use std::process::{Command, Stdio};
        let mut child = match Command::new(&self.exe)
            .args(["start", "--role", role, "--reason"])
            .arg(start_reason(role, signal_id))
            .args(["--model", model, "--signal-id", signal_id, "--json"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(c) => c,
            Err(_) => return MechResult::Failed("spawn-failed".into()),
        };
        let mut out = child.stdout.take().expect("stdout is piped");
        let reader = std::thread::spawn(move || {
            let mut s = String::new();
            let _ = out.read_to_string(&mut s);
            s
        });
        let deadline = std::time::Instant::now() + self.timeout;
        loop {
            match child.try_wait() {
                Ok(Some(_)) => break,
                Ok(None) if std::time::Instant::now() >= deadline => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return MechResult::Timeout;
                }
                Ok(None) => std::thread::sleep(std::time::Duration::from_millis(100)),
                Err(_) => return MechResult::Failed("spawn-failed".into()),
            }
        }
        let text = reader.join().unwrap_or_default();
        match text.lines().rev().find(|l| l.trim_start().starts_with('{')) {
            Some(line) => {
                if let Some(d) = start_detail(line) {
                    NOTES.with(|n| n.borrow_mut().push(format!("role={role} {d}")));
                }
                let mapped = map_start_json(line);
                // Only a start that went through says the lane was GIVEN the notice, and it is logged as a
                // notice, not as a refusal (the log prefixes `start refused:` on `NOTES`).
                if matches!(mapped, MechResult::Started | MechResult::AwaitingDialog) {
                    if let Some(d) = start_notice(line) {
                        NOTICES.with(|n| {
                            n.borrow_mut().push(format!("role={role} lane told: {d}"));
                        });
                    }
                }
                mapped
            }
            None => MechResult::Failed("unparsable-output".into()),
        }
    }
}

/// The account of the Synapse home, read without starting a daemon. An account home answers from its
/// keystore. A role-only home (`synapse id provision`: role keys and certificate, NOT the account key)
/// has only `<home>/account/name`, so that is read when the keystore will not open, as the adapter does.
pub fn account_of(home: &Path) -> Result<String, String> {
    match synapse::keystore::Keystore::open(home) {
        Ok(k) => Ok(k.account().account),
        Err(e) => account_from_name_file(home)
            .ok_or_else(|| format!("cannot read the Synapse account in {}: {e}", home.display())),
    }
}

/// `<home>/account/name`, trimmed; `None` if absent, unreadable or empty.
fn account_from_name_file(home: &Path) -> Option<String> {
    let text = std::fs::read_to_string(home.join("account").join("name")).ok()?;
    let name = text.trim();
    // Nothing that would break a `role@account` address: empty, `@`, whitespace, a path separator or a control character.
    let bad = |c: char| c == '@' || c == '/' || c == '\\' || c.is_whitespace() || c.is_control();
    (!name.is_empty() && !name.contains(bad)).then(|| name.to_string())
}

/// `role` as the daemon addresses it: `role@account` (an address that already has an `@` is kept).
pub fn qualify(to: &str, account: &str) -> String {
    if to.contains('@') {
        to.to_string()
    } else {
        format!("{to}@{account}")
    }
}

/// The `/v1/send` request body (the shape `synapsectl send` builds).
pub fn send_body(to_role: &str, message_id: &str, text: &str) -> Value {
    serde_json::json!({
        "to": to_role,
        "message_id": message_id,
        "body_b64": synapsed_client::encode_body(text.as_bytes()),
    })
}

/// Which transport the notify path uses: `notify_transport` in `~/.overmind/lane-restart.json`,
/// `broker` when the file is missing or unreadable (the claude-peers path stays the default
/// until the cutover flips it).
pub fn notify_transport(home: Option<&Path>) -> lane_restart::notify::Transport {
    lane_restart::approvals::configured_transport(home)
}

/// Where the daily-cap mail goes when the role's cluster PM cannot be found (`docs/LAUNCHER-CAP-DESIGN.md` B).
pub const CAP_FALLBACK_ROLE: &str = "pm-platform";
/// The portfolio's lane-to-cluster-PM table (`LANE-REPORTING.md`); unset: every cap mail goes to the fallback.
pub const LANE_REPORTING_ENV: &str = "AGENTLIFE_LANE_REPORTING";

/// The cluster PM whose row of the `LANE-REPORTING.md` table lists `role`, as a whole name (a lane may be
/// followed by a parenthetical, as `auth-framework (primary; ...)`). `None` when it is in no row.
pub fn cluster_pm_of(role: &str, reporting_md: &str) -> Option<String> {
    for line in reporting_md
        .lines()
        .filter(|l| l.trim_start().starts_with('|'))
    {
        let cells: Vec<&str> = line
            .trim()
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        if cells.len() < 2 {
            continue;
        }
        let pm = cells[0]
            .split_whitespace()
            .next()
            .map(|w| w.trim_matches('`'))
            .filter(|w| w.starts_with("pm"));
        let Some(pm) = pm else { continue };
        let listed = cells[1].split(',').any(|t| {
            t.split_whitespace()
                .next()
                .is_some_and(|w| w.trim_matches('`') == role)
        });
        if listed && pm != "pm" {
            return Some(pm.to_string());
        }
    }
    None
}

/// `(recipient, text)` of the daily-cap mail: the role's cluster PM, else [`CAP_FALLBACK_ROLE`] with a note
/// saying the cluster PM was not resolved.
pub fn cap_mail_target(role: &str, text: &str, reporting_md: Option<&str>) -> (String, String) {
    match reporting_md.and_then(|md| cluster_pm_of(role, md)) {
        Some(pm) => (pm, text.to_string()),
        None => (
            CAP_FALLBACK_ROLE.to_string(),
            format!(
                "{text}
note: cluster PM not resolved for {role}; sent to {CAP_FALLBACK_ROLE}"
            ),
        ),
    }
}

fn reporting_text() -> Option<String> {
    std::env::var_os(LANE_REPORTING_ENV).and_then(|p| std::fs::read_to_string(p).ok())
}

/// Stall alarms to the PM lane, through the Synapse daemon as [`LAUNCHER_ROLE`].
pub struct SynapseNotify<'a> {
    pub source: &'a SynapseSource,
}

impl Notify for SynapseNotify<'_> {
    fn alarm(&self, text: &str) -> bool {
        let id = format!(
            "launcher-alarm-{}-{}",
            lane_state::timestamp::Timestamp::now().unix_millis(),
            std::process::id()
        );
        self.source.send(ALARM_ROLE, &id, text).is_ok()
    }

    fn cap_notice(&self, role: &str, text: &str) -> bool {
        let (to, body) = cap_mail_target(role, text, reporting_text().as_deref());
        // One id per role per UTC day: a resend of a delivered mail is a duplicate at the daemon, not a second copy.
        let id = format!(
            "launcher-cap-{role}-{}",
            lane_state::timestamp::Timestamp::now().format("%Y%m%d")
        );
        self.source.send(&to, &id, &body).is_ok()
    }
}

/// Relays what hosts queued (`lane_restart::notify::enqueue`) through the daemon; returns
/// `(sent, kept)`. A refused message stays queued for the next pass.
pub fn relay_outbox(state_dir: &Path, source: &SynapseSource) -> (usize, usize) {
    lane_restart::notify::drain_outbox(state_dir, &mut |m| {
        source.send(&m.to, &m.message_id, &m.text)
    })
}

/// Stall alarms to the PM lane, over claude-peers.
pub struct PeerNotify<'a> {
    pub state_dir: &'a Path,
}

impl Notify for PeerNotify<'_> {
    fn alarm(&self, text: &str) -> bool {
        lane_restart::notify::notify_role(
            lane_restart::notify::broker_addr(),
            self.state_dir,
            ALARM_ROLE,
            text,
        )
        .is_ok()
    }

    fn cap_notice(&self, role: &str, text: &str) -> bool {
        let (to, body) = cap_mail_target(role, text, reporting_text().as_deref());
        lane_restart::notify::notify_role(
            lane_restart::notify::broker_addr(),
            self.state_dir,
            &to,
            &body,
        )
        .is_ok()
    }
}

// ---------------------------------------------------------------------------------------------
// Identity: the instance lock and the caller record.

/// Holds the OS advisory lock for the service's lifetime; the OS releases it on any exit.
pub struct InstanceLock {
    _file: std::fs::File,
}

/// `Ok(None)` when another instance holds it.
pub fn take_instance_lock(state_dir: &Path) -> std::io::Result<Option<InstanceLock>> {
    let file = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(lock_path(state_dir))?;
    match file.try_lock() {
        Ok(()) => Ok(Some(InstanceLock { _file: file })),
        Err(std::fs::TryLockError::WouldBlock) => Ok(None),
        Err(std::fs::TryLockError::Error(e)) => Err(e),
    }
}

/// This process's record, or `None` when its start time cannot be read (no record is better
/// than a wrong one).
pub fn own_record() -> Option<LauncherRecord> {
    let pid = std::process::id();
    let id = SysinfoTable.identity_of(pid)?;
    Some(LauncherRecord {
        role: LAUNCHER_ROLE.to_string(),
        pid,
        pid_start_secs: id.start_secs,
    })
}

fn record_path(state_dir: &Path) -> PathBuf {
    state_dir.join(launcher_record_name(LAUNCHER_ROLE))
}

/// Writes the caller record. Call only while a valid session is held.
pub fn write_caller_record(state_dir: &Path, rec: &LauncherRecord) -> std::io::Result<()> {
    let bytes = serde_json::to_vec(rec).map_err(std::io::Error::other)?;
    crate::atomic::write_atomic(&record_path(state_dir), &bytes)
}

/// Removes the record only if it still names `rec` (this pid and start time): a successor's
/// record is never deleted. Returns whether a file was removed.
#[must_use]
pub fn remove_caller_record(state_dir: &Path, rec: &LauncherRecord) -> bool {
    let path = record_path(state_dir);
    let still_mine = std::fs::read(&path)
        .ok()
        .and_then(|b| serde_json::from_slice::<LauncherRecord>(&b).ok())
        .is_some_and(|on_disk| on_disk == *rec);
    still_mine && std::fs::remove_file(&path).is_ok()
}

#[cfg(test)]
mod tests;
