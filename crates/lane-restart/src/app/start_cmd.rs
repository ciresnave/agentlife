// SPDX-License-Identifier: MIT OR Apache-2.0

//! `lane-restart start --role R --reason <text> [--model sonnet|haiku] [--signal-id <id>]
//! [--dry-run] [--json]` - 14.5.
//!
//! A launcher caller (and only one) is also held to `restore.lock`, the caps and the memory floor
//! (`launcher_gate`); the PM's own start is not.
//!
//! Moved out of `app.rs` unchanged apart from reading the caller, the process facts, the launch
//! spawner, the sleep, the environment and free memory, and writing its text and ledger rows,
//! through the [`Ctx`] (thin-main PR 11). The `finish`/`refuse` closures became methods of
//! [`Outcome`] taking the context, so the `awaiting` notice can borrow it too.

use super::ctx::Ctx;
use super::shared::{disk_gate, print_status_json};
use super::StartArgs;
use crate::{relaunch, start};
use std::process::ExitCode;

/// What one `start` writes about itself: one ledger line and, under `--json`, one stdout line, from
/// one `(outcome, reason)` so the two cannot disagree.
struct Outcome<'a> {
    args: &'a StartArgs,
    requested_by: String,
    caller_role: Option<String>,
    reason_for_log: String,
    /// O22(b): the channel notice this start gave the lane, reported in the `--json` line.
    notice: std::cell::RefCell<Option<String>>,
}

impl Outcome<'_> {
    /// `spawned` is whether a spawn was attempted: what the launcher caps count. `--json`:
    /// `{role,outcome,reason[,launch_to_live_secs][,detail][,notice]}` (`notice`: O22(b), only when the lane was told its channel may not connect); the human lines stay on stderr and the exit
    /// codes do not change.
    #[allow(clippy::too_many_arguments)]
    fn finish(
        &self,
        ctx: &mut Ctx,
        model: Option<&str>,
        text: &str,
        acted: bool,
        outcome: &str,
        reason: &str,
        spawned: bool,
        secs: Option<u64>,
    ) {
        let result = format!("{outcome}:{reason}");
        ctx.log_ledger_start(
            &self.requested_by,
            &self.args.role,
            self.caller_role.as_deref(),
            model,
            Some(&self.reason_for_log),
            text,
            acted,
            self.args.signal_id.as_deref(),
            &result,
            spawned,
        );
        if self.args.json {
            let mut v = serde_json::json!({
                "role": self.args.role, "outcome": outcome, "reason": reason,
            });
            // The refusal's own words (floor and free memory, which cap): the launcher logs them.
            if let Some(d) = text.strip_prefix("refused: ") {
                v["detail"] = d.into();
            }
            if let Some(s) = secs {
                v["launch_to_live_secs"] = s.into();
            }
            if let Some(n) = self.notice.borrow().as_deref() {
                v["notice"] = n.into();
            }
            ctx.outln(&v.to_string());
        }
    }

    fn refuse(&self, ctx: &mut Ctx, refusal: &start::StartRefusal) -> ExitCode {
        ctx.errln(&format!("lane-restart start: refused - {refusal}"));
        let (o, r) = refusal.outcome();
        self.finish(
            ctx,
            None,
            &format!("refused: {refusal}"),
            false,
            o,
            r,
            false,
            None,
        );
        ExitCode::from(refusal.exit_code())
    }
}

/// O19(a): the roster epoch beside the lane home's cached epoch, printed and returned as a ledger
/// suffix. Never blocks a start: any part that cannot be read just says so.
fn epoch_note(ctx: &mut Ctx, plan: &start::StartPlan, launcher: bool) -> (String, Option<String>) {
    let role = plan.launch.role.to_string();
    let Some(cfg) = crate::spec_synapse::mcp_config_arg(&plan.argv) else {
        return (String::new(), None);
    };
    let home = std::fs::read_to_string(cfg)
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| crate::spec_audit::mcp_home(&v));
    let Some(home) = home else {
        return (String::new(), None);
    };
    let home = std::path::PathBuf::from(home);
    let mut notice = None;
    let msg = match (
        crate::epoch_check::cached_epoch(&home, &role),
        ctx.roster_epoch(&home, &role),
    ) {
        (Ok(c), Ok(r)) => {
            let mut m = crate::epoch_check::note(&role, c, r).0;
            if launcher && matches!((c, r), (Some(c), Some(r)) if c < r) {
                let (note, n) = reclaim_note(ctx, &home, &role, c, r);
                m.push_str(&note);
                notice = n;
            }
            m
        }
        (c, r) => format!(
            "synapse epoch for {role}: not compared (cached: {}; roster: {})",
            c.map_or_else(|e| e, |_| "ok".to_string()),
            r.map_or_else(|e| e, |_| "ok".to_string())
        ),
    };
    ctx.errln(&format!("lane-restart start: {msg}"));
    (format!(" [{msg}]"), notice)
}

/// O22(a) (PM ruling 2026-11-24): the cache is behind the roster on a launcher start. Claim from the lane home only
/// when the role is read OFFLINE; an online role is never claimed over. Every outcome is said, never silent.
fn reclaim_note(
    ctx: &Ctx,
    home: &std::path::Path,
    role: &str,
    cached: Option<u64>,
    roster: Option<u64>,
) -> (String, Option<String>) {
    let notice = |why: &str| {
        Some(format!(
            "NOTICE: your Synapse channel may not connect ({why}). Fetch your inbox with the CLI now and do not wait for a channel event; if the mail names work, do it, and tell your cluster PM that this start had no channel."
        ))
    };
    let online = match ctx.roster_online(home, role) {
        Ok(o) => o,
        Err(e) => {
            return (
                format!("; not reclaimed: online state unread ({e})"),
                notice("the launcher could not check whether the role is held"),
            )
        }
    };
    if !crate::epoch_check::should_reclaim(cached, roster, online, true) {
        return match online {
            Some(true) => (
                format!("; not reclaimed: {role} is online, an online role is never claimed over"),
                notice("the role is held by another session"),
            ),
            _ => (
                format!("; not reclaimed: {role} is not read offline"),
                notice("the role was not read offline"),
            ),
        };
    }
    // `synapse claim` takes a role from any holder and has no offline-only form: re-read the flag right before it, so
    // the window for another session to come online is one list-to-claim round trip, and say so if it did.
    match ctx.roster_online(home, role) {
        Ok(Some(false)) => {}
        other => {
            return (
                format!("; not reclaimed: {role} was offline a moment ago but is now {other:?}"),
                notice("the role changed state while the launcher was checking it"),
            )
        }
    }
    let claimed = ctx.claim_role(home, role).and_then(|()| {
        // A zero exit is not proof: the role must be listed, once, under this home's identity.
        match ctx.roster_online(home, role) {
            Ok(Some(_)) => Ok(()),
            Ok(None) => Err("claim exited 0 but the roster does not list the role".to_string()),
            Err(e) => Err(format!(
                "claim exited 0 but the roster could not confirm it: {e}"
            )),
        }
    });
    match claimed {
        Ok(()) => (
            format!(
                "; reclaimed {role} from its lane home (it was offline, cache behind the roster)"
            ),
            None,
        ),
        Err(e) => (
            format!("; reclaim of {role} FAILED: {e}"),
            notice("the launcher's claim from the lane home failed"),
        ),
    }
}

pub(super) fn run(ctx: &mut Ctx, args: StartArgs) -> ExitCode {
    let facts = ctx.facts();
    let caller = ctx.verified_start_caller();
    let caller_role = caller.as_ref().ok().cloned();
    let is_launcher = caller_role
        .as_deref()
        .is_some_and(start::is_launcher_caller);
    let requested_by = caller_role
        .clone()
        .unwrap_or_else(|| "unverified".to_string());
    // The ledger line names the signal this start answers, inside the 200-character reason cap.
    let reason_for_log: String = match args.signal_id.as_deref() {
        Some(s) => format!("{} [signal {s}]", args.reason.trim()),
        None => args.reason.trim().to_string(),
    }
    .chars()
    .take(start::REASON_MAX_CHARS)
    .collect();
    let out = Outcome {
        notice: std::cell::RefCell::new(None),
        args: &args,
        requested_by,
        caller_role: caller_role.clone(),
        reason_for_log,
    };
    let req = start::StartRequest {
        role: &args.role,
        reason: &args.reason,
        model: args.model.as_deref(),
        signal_id: args.signal_id.as_deref(),
    };
    let state = ctx.state_dir.clone();
    // One starter per role from the check to the confirmed-live wait: the lock is taken before
    // `plan_start`, so its checks are the re-check after the lock. A dry run spawns nothing.
    let _start_lock = if args.dry_run {
        None
    } else {
        match start::take_start_lock(&state, &args.role) {
            Ok(lock) => lock,
            Err(refusal) => return out.refuse(ctx, &refusal),
        }
    };
    let mut plan = match start::plan_start(&state, &req, caller, &*facts) {
        Ok(p) => p,
        Err(refusal) => {
            // O22(a): the launcher asks only for a role with mail; an idle running lane is not reading it.
            if is_launcher
                && !args.dry_run
                && matches!(refusal, start::StartRefusal::AlreadyRunning)
            {
                match crate::mail_nudge::request_if_idle(&state, &args.role, facts.now()) {
                    Ok(true) => ctx.errln(
                        "lane-restart start: the lane is idle; asked its host to say mail is waiting",
                    ),
                    Ok(false) => {}
                    Err(e) => ctx.errln(&format!(
                        "lane-restart start: cannot ask the lane's host to say mail is waiting: {e}"
                    )),
                }
            }
            return out.refuse(ctx, &refusal);
        }
    };
    if let Err(refusal) = disk_gate(ctx, "start") {
        out.finish(
            ctx,
            None,
            &format!("refused: {refusal}"),
            false,
            "failed",
            "disk-floor",
            false,
            None,
        );
        return ExitCode::FAILURE;
    }
    let pin_note = format!(
        "{}{}",
        plan.pinned_from
            .as_deref()
            .map(|was| format!(" model-pinned:{was}"))
            .unwrap_or_default(),
        plan.healed
            .as_deref()
            .map(|added| format!(" channel-healed:{added}"))
            .unwrap_or_default()
    );
    if args.dry_run {
        let cmdline: Vec<String> = plan
            .argv
            .iter()
            .map(|a| {
                if a.contains(' ') {
                    format!("{a:?}")
                } else {
                    a.clone()
                }
            })
            .collect();
        ctx.outln(&format!(
            "lane-restart start: DRY RUN - would launch {} via wt.exe (conhost.exe fallback), \
             hosted by `lane-restart host --role {} -- {}`, in {}{pin_note}",
            plan.launch.role,
            plan.launch.role,
            cmdline.join(" "),
            plan.launch.cwd
        ));
        out.finish(
            ctx,
            Some(&plan.model),
            &format!("dry run - no action taken{pin_note}"),
            false,
            "dry-run",
            "dry-run",
            false,
            None,
        );
        return ExitCode::SUCCESS;
    }
    // The launcher path's own gates, after every spec refusal (so `already-running` is still
    // `already-running` on a full machine) and before anything spawns. `restore.lock` is taken
    // first and held to the end, so two launcher starts cannot both read a count of 11 spawns.
    // A dry run took none of this and says so only by not reporting it.
    let _restore_lock = if is_launcher {
        let home = crate::launcher_gate::agentlife_home(ctx.env_var("AGENTLIFE_HOME").as_deref());
        let lock = match crate::launcher_gate::take_restore_lock(&home, &*facts) {
            Ok(l) => l,
            Err(refusal) => return out.refuse(ctx, &refusal),
        };
        let floor = crate::launcher_gate::resolve_floor_gb(
            &home.join("config.json"),
            ctx.env_var("AGENTLIFE_FREE_RAM_FLOOR_GB").as_deref(),
        );
        if let Err(refusal) = crate::launcher_gate::decide(
            crate::launcher_gate::load_rows(&state.join("restart.log")),
            &args.role,
            lane_state::timestamp::Timestamp::now(),
            floor,
            ctx.free_memory_gb(),
        ) {
            return out.refuse(ctx, &refusal);
        }
        Some(lock)
    } else {
        None
    };
    let (epoch_text, channel_notice) = epoch_note(ctx, &plan, is_launcher);
    let pin_note = format!("{pin_note}{epoch_text}");
    if let Some(n) = &channel_notice {
        ctx.errln(&format!(
            "lane-restart start: channel notice given to the lane: {n}"
        ));
    }
    *out.notice.borrow_mut() = channel_notice.clone();
    plan.channel_notice = channel_notice;
    ctx.errln(&format!(
        "lane-restart start: launching {} on {}...",
        args.role, plan.model
    ));
    let state_reader = relaunch::RealStateReader { state_dir: &state };
    let role_for_notice = plan.launch.role.to_string();
    let spawn = ctx.launch_spawn();
    let sleeper = ctx.sleeper();
    let timing = ctx.liveness_timing();
    let mut on_awaiting = || print_status_json(ctx, "awaiting_confirmation", &role_for_notice);
    let result = start::execute_start(
        &plan,
        &*facts,
        &state_reader,
        &crate::spec::DirSpecStore { dir: state.clone() },
        &timing,
        &*spawn,
        &mut |d| (*sleeper)(d),
        &mut on_awaiting,
    );
    match result {
        Ok(done) => {
            // The lane is up and runs `lane-restart waits` itself: its passed wake times are done
            // (docs/WAKE-AT.md). Best effort; a stale entry is consumed by the launcher anyway.
            if let Ok(mut reg) = crate::wakes::Registry::load(&state) {
                reg.drop_passed(&role_for_notice, lane_state::timestamp::Timestamp::now());
                let _ = reg.save(&state);
            }
            let warn = done
                .spec_warning
                .as_deref()
                .map(|w| format!("; the launch spec could not be marked running: {w}"))
                .unwrap_or_default();
            // Seconds from spawn to confirmed progress, only when it was confirmed: an
            // awaiting-dialog wait is a person's time, not the launch's (spec C4 `launch_wait`).
            let (what, exit, secs, reason) = match done.outcome {
                relaunch::RelaunchOutcome::Relaunched => (
                    "started a fresh session (continuity via HANDOFF only)",
                    ExitCode::SUCCESS,
                    Some(done.launch_elapsed.as_secs()),
                    "started",
                ),
                relaunch::RelaunchOutcome::AwaitingConfirmation => (
                    "started; awaiting human confirmation at the dev-channels dialog",
                    ExitCode::from(2),
                    None,
                    "awaiting-dialog",
                ),
            };
            let live = secs
                .map(|s| format!(" launch-to-live:{s}s"))
                .unwrap_or_default();
            out.finish(
                ctx,
                Some(&plan.model),
                &format!("{what}{pin_note}{warn}{live}"),
                true,
                "started",
                reason,
                true,
                secs,
            );
            exit
        }
        Err(e) => {
            ctx.errln(&format!("lane-restart start: {e}"));
            out.finish(
                ctx,
                Some(&plan.model),
                &format!("action failed: {e}{pin_note}"),
                false,
                "failed",
                "spawn-failed",
                true,
                None,
            );
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests;
