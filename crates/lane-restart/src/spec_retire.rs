// SPDX-License-Identifier: MIT OR Apache-2.0

//! `lane-restart specs retire` - take a role out of service without deleting anything (the PM's
//! ruling, 2026-12-17): **retire = mark the launch spec retired**, i.e. rewrite `<role>.launch.json`
//! as `suspended`, `stop_kind: hard`, `stop_reason: "retired: ..."`, `written_by: retire`. A hard
//! suspended spec is never started by a launcher or by a message; only the PM's
//! `lane-restart start --role <role>` starts it, which is the one command that reverses a retire.
//! Nothing is moved or deleted, and the lane-state file is not touched.
//!
//! A role is refused when it has no launch spec (run `specs import` first), when its recorded
//! process is live, when a spec that says `running` has no state file to prove the process gone,
//! when its HANDOFF claims a held TASK (`idle_verdict::handoff_claims`, the same reading `status
//! --verdict` uses; no state file records a TASK), or when it is already retired. A role whose
//! HANDOFF cannot be read (its directory is gone) is retired, and the report says so.

use crate::facts::SystemFacts;
use crate::idle_verdict::handoff_claims;
use crate::relaunch::valid_identifier;
use crate::spec::{self, SpecFile, SpecState, StopKind, WrittenBy};
use crate::state;
use lane_state::timestamp::Timestamp;
use std::path::Path;

/// The role the PM session runs as: never retired.
const PM_ROLE: &str = "pm";

/// What every retired spec's `stop_reason` starts with (`status` shows it).
pub const RETIRED_PREFIX: &str = "retired: ";

#[derive(Debug, PartialEq, Eq)]
pub enum RetireOutcome {
    /// The spec was rewritten; the text says what changed.
    Retired(String),
    /// `--dry-run`: the spec would be rewritten like this.
    WouldRetire(String),
    /// Not retired; the reason is the whole answer.
    Refused(String),
}

#[derive(Debug, PartialEq, Eq)]
pub struct RetireRow {
    pub role: String,
    pub outcome: RetireOutcome,
}

fn is_retired(s: &SpecFile) -> bool {
    s.state == SpecState::Suspended
        && s.stop_reason
            .as_deref()
            .is_some_and(|r| r.starts_with(RETIRED_PREFIX))
}

/// The HANDOFF text, from the spec's recorded path else the lane's cwd; `None` when unreadable.
fn handoff_text(s: &SpecFile, role: &str) -> Option<String> {
    let path = s
        .handoff_path
        .clone()
        .filter(|p| Path::new(p).is_file())
        .or_else(|| spec::find_handoff(&s.cwd, role).map(|(p, _)| p))?;
    std::fs::read_to_string(path).ok()
}

fn retire_one(
    dir: &Path,
    role: &str,
    facts: &dyn SystemFacts,
    dry_run: bool,
    now: Timestamp,
) -> RetireOutcome {
    if !valid_identifier(role) {
        return RetireOutcome::Refused(format!("not a plain role identifier: {role:?}"));
    }
    if role == PM_ROLE {
        return RetireOutcome::Refused("role pm is never retired".to_string());
    }
    let old = match spec::read(dir, role) {
        Ok(s) => s,
        Err(e) => {
            return RetireOutcome::Refused(format!(
                "no readable launch spec: {e} (a role with only a state file needs `specs import` first)"
            ))
        }
    };
    if is_retired(&old) {
        return RetireOutcome::Refused(
            "already retired (reverse with `lane-restart start`)".to_string(),
        );
    }
    match state::load(dir, role) {
        Ok(st) if spec::state_process_is_live(&st, facts) => {
            return RetireOutcome::Refused(format!(
                "its recorded process (pid {}) is live: stop it first",
                st.pid
            ));
        }
        Ok(_) => {}
        Err(e) if old.state == SpecState::Running => {
            return RetireOutcome::Refused(format!(
                "the spec says running and there is no readable lane state to show the process gone: {e}"
            ));
        }
        Err(_) => {}
    }
    let text = handoff_text(&old, role);
    if text.as_deref().is_some_and(|t| handoff_claims(t).0) {
        return RetireOutcome::Refused(
            "its HANDOFF claims a held TASK: finish or hand it back first".to_string(),
        );
    }
    let mut new = old.clone();
    new.state = SpecState::Suspended;
    new.stop_kind = Some(StopKind::Hard);
    new.stop_mac = None;
    new.stop_reason = Some(format!(
        "{RETIRED_PREFIX}by the PM with `specs retire`; reverse with `lane-restart start --role {role}`"
    ));
    new.written_by = WrittenBy::Retire;
    new.written_at = now;
    let changed = format!(
        "state {:?}->Suspended, stop_kind {}->hard, written_by {}->retire; {}",
        old.state,
        old.stop_kind.map_or("none", StopKind::as_str),
        old.written_by.as_str(),
        if text.is_some() {
            "HANDOFF read: no held TASK"
        } else {
            "no HANDOFF readable"
        }
    );
    if dry_run {
        return RetireOutcome::WouldRetire(changed);
    }
    if let Err(e) = spec::write_atomic(dir, &new) {
        return RetireOutcome::Refused(format!("could not write the spec: {e}"));
    }
    // Read it back: the file on disk says retired.
    match spec::read(dir, role) {
        Ok(back) if is_retired(&back) && back.stop_kind == Some(StopKind::Hard) => {
            RetireOutcome::Retired(changed)
        }
        _ => RetireOutcome::Refused("the write did not read back as retired".to_string()),
    }
}

/// One row per requested role, in the order given.
pub fn retire_roles(
    dir: &Path,
    roles: &[String],
    facts: &dyn SystemFacts,
    dry_run: bool,
    now: Timestamp,
) -> Vec<RetireRow> {
    roles
        .iter()
        .map(|role| RetireRow {
            role: role.clone(),
            outcome: retire_one(dir, role, facts, dry_run, now),
        })
        .collect()
}

/// The report: first and last line say whether anything changed.
pub fn render(rows: &[RetireRow], dry_run: bool) -> String {
    let mut out = String::from(if dry_run {
        "DRY RUN - nothing changed\n"
    } else {
        "RETIRE - marking launch specs retired (suspended, reversible with `lane-restart start`; a dry run is --dry-run)\n"
    });
    let (mut done, mut would) = (0usize, 0usize);
    for r in rows {
        match &r.outcome {
            RetireOutcome::Retired(c) => {
                done += 1;
                out.push_str(&format!("{}\tretired\t{c}\n", r.role));
            }
            RetireOutcome::WouldRetire(c) => {
                would += 1;
                out.push_str(&format!("{}\twould retire\t{c}\n", r.role));
            }
            RetireOutcome::Refused(why) => {
                out.push_str(&format!("{}\trefused\t{why}\n", r.role));
            }
        }
    }
    out.push_str(&format!("({} role(s) considered)\n", rows.len()));
    if dry_run {
        out.push_str(&format!(
            "DRY RUN - nothing changed ({would} would be retired)\n"
        ));
    } else {
        out.push_str(&format!("RETIRED {done} role(s)\n"));
    }
    out
}
