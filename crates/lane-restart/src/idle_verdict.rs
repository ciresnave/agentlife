// SPDX-License-Identifier: MIT OR Apache-2.0

//! `status --verdict`: the PM's ruling of 2026-12-17 on what "idle" means, as one word per live role.
//!
//! - **IDLE**: quiet for at least [`Config::idle_quiet_secs`] (60 min), no build process under the
//!   lane's `claude`, no open PR or held TASK, no named `WAIT:` and no no-work audit file younger
//!   than [`Config::audit_secs`] (24 h).
//! - **WAITING**: not working (quiet, no build child) and the HANDOFF holds a well-formed `WAIT:`
//!   line, which carries a wake time.
//! - **ACTIVE**: everything else.
//!
//! The verdict is read-only: nothing in this tool acts on it, and a *priority* lane (the sweep
//! list, `--priority-lane`) is only reported, with the same class it would otherwise get.
//!
//! What it cannot see, and how it errs: no state file records an open PR or a held TASK, so both are
//! read from the HANDOFF text (`CLAUDE.md` section 9: a HANDOFF records every TASK held and every
//! waiter). A line counts as a held TASK when it carries the upper-case word `TASK` and no
//! "no"/"none" wording; as an open PR when it carries a `#N` and one of "open", "[READY]",
//! "awaiting", "waiting on", "in review" or "queued" and none of "merged", "closed", "declined".
//! Both readings err toward ACTIVE. A process table that cannot be read makes the build-child term
//! unknown, which is also not IDLE.

use crate::facts::{ProcEntry, SystemFacts};
use crate::waits;
use lane_state::timestamp::Timestamp;
use serde::Serialize;
use std::path::Path;

/// Defaults from the PM's ruling (60 min, 24 h) and the cluster PM's staleness threshold (3 h).
pub const IDLE_QUIET_SECS: i64 = 60 * 60;
pub const AUDIT_SECS: i64 = 24 * 60 * 60;
pub const STALE_SECS: i64 = 3 * 60 * 60;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub idle_quiet_secs: i64,
    pub audit_secs: i64,
    pub stale_secs: i64,
    /// Roles on the sweep's priority list: reported, never stopped.
    pub priority: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            idle_quiet_secs: IDLE_QUIET_SECS,
            audit_secs: AUDIT_SECS,
            stale_secs: STALE_SECS,
            priority: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Class {
    Idle,
    Waiting,
    Active,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Verdict {
    pub class: Class,
    /// What keeps the lane from IDLE (or from WAITING): empty for IDLE and for a plain WAITING.
    pub blockers: Vec<String>,
    /// On the sweep's priority list: reported only.
    pub priority: bool,
    /// Quiet for at least [`Config::stale_secs`]: the stall no hook event announces. A mark on the
    /// raw number, not a stall verdict (a lane in one long tool call is also quiet).
    pub stale: bool,
    /// The soonest wake time among the HANDOFF's well-formed waits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_wake: Option<String>,
}

impl Verdict {
    /// `IDLE`, `WAITING` or `ACTIVE`, then ` (priority: report only)` and ` STALE`.
    pub fn text(&self) -> String {
        let word = match self.class {
            Class::Idle => "IDLE",
            Class::Waiting => "WAITING",
            Class::Active => "ACTIVE",
        };
        format!(
            "{word}{}{}",
            if self.priority {
                " (priority: report only)"
            } else {
                ""
            },
            if self.stale { " STALE" } else { "" }
        )
    }
}

/// Everything the verdict reads about one live role.
pub struct Inputs<'a> {
    pub quiet_secs: i64,
    /// `Err` when the process table could not be read.
    pub build_child: Result<bool, String>,
    pub handoff: Option<&'a str>,
    /// Age of the newest `<role>-*.md` under `no-work-audits/`.
    pub audit_age_secs: Option<i64>,
}

const BUILD_NAMES: &[&str] = &[
    "cargo",
    "rustc",
    "rustdoc",
    "clippy-driver",
    "cl",
    "link",
    "lld-link",
    "cc",
    "gcc",
    "clang",
    "ld",
    "ninja",
    "make",
    "cmake",
    "msbuild",
];

fn is_build_process(p: &ProcEntry) -> bool {
    let name = p.name.to_ascii_lowercase();
    let name = name.strip_suffix(".exe").unwrap_or(&name);
    BUILD_NAMES.contains(&name) || p.cmd.iter().any(|a| a.contains("build-slot.py"))
}

/// Is any descendant of `pid` a build process (`cargo`, `rustc`, the build-slot wrapper, a linker)?
pub fn has_build_descendant(table: &[ProcEntry], pid: u32) -> bool {
    let mut stack = vec![pid];
    let mut seen = std::collections::HashSet::new();
    while let Some(cur) = stack.pop() {
        if !seen.insert(cur) {
            continue;
        }
        for p in table.iter().filter(|p| p.parent == Some(cur)) {
            if is_build_process(p) {
                return true;
            }
            stack.push(p.pid);
        }
    }
    false
}

fn has_word(line: &str, word: &str) -> bool {
    line.match_indices(word).any(|(i, _)| {
        let before = line[..i].chars().next_back();
        let after = line[i + word.len()..].chars().next();
        !before.is_some_and(|c| c.is_ascii_alphanumeric())
            && !after.is_some_and(|c| c.is_ascii_alphanumeric())
    })
}

fn has_pr_number(line: &str) -> bool {
    line.match_indices('#')
        .any(|(i, _)| line[i + 1..].starts_with(|c: char| c.is_ascii_digit()))
}

/// `(held TASK, open PR)` as the HANDOFF text claims them. See the module docs for the rules.
pub fn handoff_claims(text: &str) -> (bool, bool) {
    let (mut task, mut pr) = (false, false);
    for line in text.lines() {
        let lower = line.to_ascii_lowercase();
        if has_word(line, "TASK") && !lower.contains("no task") && !lower.contains("none") {
            task = true;
        }
        let pr_words = [
            "open",
            "[ready]",
            "awaiting",
            "waiting on",
            "in review",
            "queued",
        ];
        let done_words = ["merged", "closed", "declined", "not open", "no open"];
        if has_pr_number(line)
            && pr_words.iter().any(|w| lower.contains(w))
            && !done_words.iter().any(|w| lower.contains(w))
        {
            pr = true;
        }
    }
    (task, pr)
}

/// The verdict for one live role. Pure.
pub fn classify(i: &Inputs, role: &str, cfg: &Config) -> Verdict {
    let mut working = Vec::new();
    if i.quiet_secs < cfg.idle_quiet_secs {
        working.push(format!("quiet-{}m", i.quiet_secs / 60));
    }
    match &i.build_child {
        Ok(true) => working.push("build-child".to_string()),
        Ok(false) => {}
        Err(_) => working.push("build-child-unknown".to_string()),
    }
    let mut wakes = Vec::new();
    let mut malformed = false;
    if let Some(text) = i.handoff {
        for w in waits::parse(text) {
            match w {
                Ok(w) => wakes.push(w.wake),
                Err(_) => malformed = true,
            }
        }
    }
    let mut blockers = working;
    let next_wake = wakes.iter().min().map(|t| t.to_rfc3339());
    let class = if !blockers.is_empty() {
        Class::Active
    } else if !wakes.is_empty() {
        Class::Waiting
    } else {
        let (task, pr) = i.handoff.map(handoff_claims).unwrap_or((false, false));
        if task {
            blockers.push("held-task".to_string());
        }
        if pr {
            blockers.push("open-pr".to_string());
        }
        if malformed {
            blockers.push("malformed-wait".to_string());
        }
        if let Some(age) = i.audit_age_secs.filter(|a| *a < cfg.audit_secs) {
            blockers.push(format!("audited-{}h-ago", age / 3600));
        }
        if blockers.is_empty() {
            Class::Idle
        } else {
            Class::Active
        }
    };
    Verdict {
        class,
        blockers,
        priority: cfg.priority.iter().any(|p| p == role),
        stale: i.quiet_secs >= cfg.stale_secs,
        next_wake,
    }
}

fn audit_age(state_dir: &Path, role: &str, now: Timestamp) -> Option<i64> {
    let prefix = format!("{role}-");
    std::fs::read_dir(state_dir.join("no-work-audits"))
        .ok()?
        .flatten()
        .filter(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            n.starts_with(&prefix) && n.ends_with(".md")
        })
        .filter_map(|e| e.metadata().ok()?.modified().ok())
        .map(|m| now.secs_since(Timestamp::from(m)).max(0))
        .min()
}

/// Fills `verdict` for every live role.
pub fn annotate(
    report: &mut crate::spec::StatusReport,
    state_dir: &Path,
    facts: &dyn SystemFacts,
    cfg: &Config,
) {
    let table = facts.process_table().map_err(|e| format!("{e:?}"));
    let now = facts.now();
    for r in &mut report.roles {
        let Some(a) = &r.activity else { continue };
        let Ok(st) = crate::state::load(state_dir, &r.role) else {
            continue;
        };
        let text = r
            .handoff
            .as_ref()
            .and_then(|h| std::fs::read_to_string(&h.path).ok());
        let inputs = Inputs {
            quiet_secs: a.quiet_secs,
            build_child: table.clone().map(|t| has_build_descendant(&t, st.pid)),
            handoff: text.as_deref(),
            audit_age_secs: audit_age(state_dir, &r.role, now),
        };
        r.verdict = Some(classify(&inputs, &r.role, cfg));
    }
}

#[cfg(test)]
mod tests;
