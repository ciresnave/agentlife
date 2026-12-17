// SPDX-License-Identifier: MIT OR Apache-2.0

//! clap-derive argument grammars for the cold subcommands. Each keeps the hand-written parser's
//! behaviour: the same spellings, a flag's value is taken verbatim even when it starts with `-`
//! (`allow_hyphen_values`), a repeated flag is last-wins unless the old parser refused it, and
//! `--help`/`--version` stay main's (clap's are disabled). A failed parse is the caller's exit 1.

use clap::Parser;
use std::path::PathBuf;
use std::process::ExitCode;

/// Runs one `lane-restart` command line: `args` is the whole command line, program name first, as
/// `std::env::args_os()` gives it. The `lane-restart` binary is exactly this call, so everything
/// the tool does can be driven (and tested) in-process. The argument grammars below are this
/// module's own; the commands they feed are in `app.rs`.
pub fn run(args: Vec<std::ffi::OsString>) -> ExitCode {
    crate::app::run(args)
}

/// One subcommand's tail, parsed as if `lane-restart <name>` had been typed. `takes_value` names
/// the flags that consume the next token whatever it is: a bare `--` anywhere else would be clap's
/// end-of-options marker, which the hand-written parsers never had - it is refused as unknown.
fn parse<T: Parser>(name: &str, takes_value: &[&str], rest: &[String]) -> Result<T, String> {
    let mut prev_takes_value = false;
    for a in rest {
        if a == "--" && !prev_takes_value {
            return Err("unexpected argument \"--\"".to_string());
        }
        prev_takes_value = !prev_takes_value && takes_value.contains(&a.as_str());
    }
    T::try_parse_from(std::iter::once(format!("lane-restart {name}")).chain(rest.iter().cloned()))
        .map_err(|e| e.render().to_string().trim_end().to_string())
}

#[derive(Parser, Debug)]
#[command(disable_help_flag = true, disable_version_flag = true)]
struct Install {
    #[arg(long, allow_hyphen_values = true, overrides_with = "from")]
    from: PathBuf,
    #[arg(long, overrides_with = "dry_run")]
    dry_run: bool,
}

/// `install --from <exe> [--dry-run]` -> `(exe, dry_run)`.
pub(crate) fn install(rest: &[String]) -> Result<(PathBuf, bool), String> {
    let a: Install = parse("install", &["--from"], rest)?;
    Ok((a.from, a.dry_run))
}

#[derive(Parser, Debug)]
#[command(disable_help_flag = true, disable_version_flag = true)]
struct Status {
    #[arg(long, overrides_with = "json")]
    json: bool,
    #[arg(long, overrides_with = "peers")]
    peers: bool,
    /// Positive whole seconds; given twice is an error (the default clap behaviour).
    #[arg(long, allow_hyphen_values = true, value_parser = positive_seconds)]
    quiet_over: Option<i64>,
    /// Adds each live role's IDLE / WAITING / ACTIVE verdict (`idle_verdict.rs`).
    #[arg(long, overrides_with = "verdict")]
    verdict: bool,
    #[arg(long, allow_hyphen_values = true, value_parser = positive_seconds)]
    idle_quiet_secs: Option<i64>,
    #[arg(long, allow_hyphen_values = true, value_parser = positive_seconds)]
    audit_secs: Option<i64>,
    #[arg(long, allow_hyphen_values = true, value_parser = positive_seconds)]
    stale_secs: Option<i64>,
    #[arg(long, allow_hyphen_values = true)]
    priority_lane: Vec<String>,
}

/// Everything `status` accepts.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct StatusArgs {
    pub json: bool,
    pub quiet_over: Option<i64>,
    pub peers: bool,
    /// `Some` with `--verdict` (any of the threshold flags also asks for it).
    pub verdict: Option<crate::idle_verdict::Config>,
}

fn positive_seconds(v: &str) -> Result<i64, String> {
    v.parse()
        .ok()
        .filter(|n| *n > 0)
        .ok_or_else(|| format!("not a positive whole number: {v:?}"))
}

/// `status [--json] [--quiet-over <secs>] [--peers]` -> `(json, quiet_over, peers)`.
#[cfg(test)]
pub(crate) fn status(rest: &[String]) -> Result<(bool, Option<i64>, bool), String> {
    let a = status_args(rest)?;
    Ok((a.json, a.quiet_over, a.peers))
}

/// `status [--json] [--quiet-over N] [--peers] [--verdict [--idle-quiet-secs N] [--audit-secs N]
/// [--stale-secs N] [--priority-lane R]...]`.
pub(crate) fn status_args(rest: &[String]) -> Result<StatusArgs, String> {
    let a: Status = parse(
        "status",
        &[
            "--quiet-over",
            "--idle-quiet-secs",
            "--audit-secs",
            "--stale-secs",
            "--priority-lane",
        ],
        rest,
    )?;
    let asked = a.verdict
        || a.idle_quiet_secs.is_some()
        || a.audit_secs.is_some()
        || a.stale_secs.is_some()
        || !a.priority_lane.is_empty();
    let d = crate::idle_verdict::Config::default();
    Ok(StatusArgs {
        json: a.json,
        quiet_over: a.quiet_over,
        peers: a.peers,
        verdict: asked.then(|| crate::idle_verdict::Config {
            idle_quiet_secs: a.idle_quiet_secs.unwrap_or(d.idle_quiet_secs),
            audit_secs: a.audit_secs.unwrap_or(d.audit_secs),
            stale_secs: a.stale_secs.unwrap_or(d.stale_secs),
            priority: a.priority_lane,
        }),
    })
}

#[derive(Parser, Debug)]
#[command(disable_help_flag = true, disable_version_flag = true)]
struct Ledger {
    #[arg(long, allow_hyphen_values = true, overrides_with = "role")]
    role: Option<String>,
    #[arg(long, allow_hyphen_values = true, overrides_with = "kind")]
    kind: Option<String>,
    #[arg(long, allow_hyphen_values = true, overrides_with = "since")]
    since: Option<String>,
    #[arg(long, overrides_with_all = ["acted", "refused"])]
    acted: bool,
    #[arg(long, overrides_with_all = ["acted", "refused"])]
    refused: bool,
    #[arg(long, allow_hyphen_values = true, overrides_with = "last")]
    last: Option<usize>,
    #[arg(long, overrides_with = "json")]
    json: bool,
    #[arg(long, overrides_with = "by_lane")]
    by_lane: bool,
}

/// `ledger [--role R] [--kind K] [--since T] [--acted|--refused] [--last N] [--json] [--by-lane]`
/// -> `(filter, json, since as typed, by_lane)`.
pub(crate) fn ledger(
    rest: &[String],
) -> Result<(crate::ledger::Filter, bool, Option<String>, bool), String> {
    let a: Ledger = parse("ledger", &["--role", "--kind", "--since", "--last"], rest)?;
    let acted = match (a.acted, a.refused) {
        (true, _) => Some(true),
        (_, true) => Some(false),
        _ => None,
    };
    let f = crate::ledger::Filter {
        role: a.role,
        kind: a.kind,
        acted,
        last: a.last,
        ..Default::default()
    };
    Ok((f, a.json, a.since, a.by_lane))
}

#[derive(Parser, Debug)]
#[command(disable_help_flag = true, disable_version_flag = true)]
struct AssertIdle {
    #[arg(long, allow_hyphen_values = true, overrides_with = "role")]
    role: Option<String>,
}

/// `assert-idle [--role <name>]` and `approvals [--role <name>]` -> the role.
pub(crate) fn assert_idle(rest: &[String]) -> Result<Option<String>, String> {
    let a: AssertIdle = parse("assert-idle", &["--role"], rest)?;
    Ok(a.role)
}

/// `waits [--role <name>]` -> the role.
pub(crate) fn waits(rest: &[String]) -> Result<Option<String>, String> {
    let a: AssertIdle = parse("waits", &["--role"], rest)?;
    Ok(a.role)
}

#[derive(Parser, Debug)]
#[command(disable_help_flag = true, disable_version_flag = true)]
struct Wakes {
    #[arg(long, overrides_with = "json")]
    json: bool,
}

/// `wakes [--json]` -> `json`.
pub(crate) fn wakes(rest: &[String]) -> Result<bool, String> {
    let a: Wakes = parse("wakes", &[], rest)?;
    Ok(a.json)
}

#[derive(Parser, Debug)]
#[command(disable_help_flag = true, disable_version_flag = true)]
struct WaitsPoll {
    #[arg(long, overrides_with = "dry_run")]
    dry_run: bool,
}

/// `waits-poll [--dry-run]` -> `dry_run`.
pub(crate) fn waits_poll(rest: &[String]) -> Result<bool, String> {
    let a: WaitsPoll = parse("waits-poll", &[], rest)?;
    Ok(a.dry_run)
}

#[derive(Parser, Debug)]
#[command(disable_help_flag = true, disable_version_flag = true)]
struct SpecsImport {
    #[arg(long, allow_hyphen_values = true, overrides_with = "role")]
    role: Option<String>,
    #[arg(long, overrides_with = "dry_run")]
    dry_run: bool,
    #[arg(long, overrides_with = "verbose")]
    verbose: bool,
}

/// `specs import [--role R] [--dry-run] [--verbose]` -> `(role, dry_run, verbose)`.
pub(crate) fn specs_import(rest: &[String]) -> Result<(Option<String>, bool, bool), String> {
    let a: SpecsImport = parse("specs import", &["--role"], rest)?;
    Ok((a.role, a.dry_run, a.verbose))
}

#[derive(Parser, Debug)]
#[command(disable_help_flag = true, disable_version_flag = true)]
struct SpecsRetire {
    #[arg(long = "role", allow_hyphen_values = true, required = true)]
    roles: Vec<String>,
    #[arg(long, overrides_with = "dry_run")]
    dry_run: bool,
}

/// `specs retire --role R [--role R]... [--dry-run]` -> `(roles, dry_run)`.
pub(crate) fn specs_retire(rest: &[String]) -> Result<(Vec<String>, bool), String> {
    let a: SpecsRetire = parse("specs retire", &["--role"], rest)?;
    Ok((a.roles, a.dry_run))
}

#[derive(Parser, Debug)]
#[command(disable_help_flag = true, disable_version_flag = true)]
struct SpecsSynapseOnly {
    #[arg(long = "role", allow_hyphen_values = true)]
    roles: Vec<String>,
    #[arg(long, overrides_with = "all")]
    all: bool,
    #[arg(long, overrides_with = "strict")]
    strict: bool,
    #[arg(long, overrides_with = "dry_run")]
    dry_run: bool,
}

/// Which roles a rewrite covers: the ones named, or every recorded one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Roles {
    Named(Vec<String>),
    All,
}

/// Exactly one of `--role R...` and `--all`.
fn roles_or_all(roles: Vec<String>, all: bool) -> Result<Roles, String> {
    match (roles.is_empty(), all) {
        (false, true) => Err("--all and --role cannot be given together".to_string()),
        (true, false) => Err("give --role <name> (repeatable) or --all".to_string()),
        (_, true) => Ok(Roles::All),
        (false, false) => Ok(Roles::Named(roles)),
    }
}

/// `specs synapse-only (--role R... | --all) [--strict] [--dry-run]` -> `(roles, strict, dry_run)`.
pub(crate) fn specs_synapse_only(rest: &[String]) -> Result<(Roles, bool, bool), String> {
    let a: SpecsSynapseOnly = parse("specs synapse-only", &["--role"], rest)?;
    Ok((roles_or_all(a.roles, a.all)?, a.strict, a.dry_run))
}

#[derive(Parser, Debug)]
#[command(disable_help_flag = true, disable_version_flag = true)]
struct SpecsSet {
    #[arg(long = "role", allow_hyphen_values = true)]
    roles: Vec<String>,
    #[arg(long, overrides_with = "all")]
    all: bool,
    #[arg(long, allow_hyphen_values = true, overrides_with = "model")]
    model: Option<String>,
    #[arg(
        long = "permission-mode",
        allow_hyphen_values = true,
        overrides_with = "permission_mode"
    )]
    permission_mode: Option<String>,
    #[arg(
        long = "remote-control",
        allow_hyphen_values = true,
        overrides_with = "remote_control"
    )]
    remote_control: Option<String>,
    #[arg(long = "add-arg", allow_hyphen_values = true)]
    add_args: Vec<String>,
    #[arg(long = "remove-arg", allow_hyphen_values = true)]
    remove_args: Vec<String>,
    #[arg(long, overrides_with = "dry_run")]
    dry_run: bool,
}

/// `specs set (--role R... | --all) [--model M] [--permission-mode P] [--remote-control true|false]
/// [--add-arg A]... [--remove-arg A]... [--dry-run]` -> `(roles, options, dry_run)`.
pub(crate) fn specs_set(
    rest: &[String],
) -> Result<(Roles, crate::spec_set::SetOptions, bool), String> {
    let a: SpecsSet = parse(
        "specs set",
        &[
            "--role",
            "--model",
            "--permission-mode",
            "--remote-control",
            "--add-arg",
            "--remove-arg",
        ],
        rest,
    )?;
    let remote_control = match a.remote_control.as_deref() {
        None => None,
        Some("true") => Some(true),
        Some("false") => Some(false),
        Some(other) => {
            return Err(format!(
                "--remote-control takes true or false, not {other:?}"
            ))
        }
    };
    let opts = crate::spec_set::SetOptions {
        model: a.model,
        permission_mode: a.permission_mode,
        remote_control,
        add_args: a.add_args,
        remove_args: a.remove_args,
    };
    crate::spec_set::validate(&opts)?;
    Ok((roles_or_all(a.roles, a.all)?, opts, a.dry_run))
}

#[derive(Parser, Debug)]
#[command(disable_help_flag = true, disable_version_flag = true)]
struct SpecsBothChannels {
    #[arg(long = "role", allow_hyphen_values = true)]
    roles: Vec<String>,
    #[arg(long, overrides_with = "all")]
    all: bool,
    #[arg(long, overrides_with = "dry_run")]
    dry_run: bool,
}

/// `specs both-channels (--role R... | --all) [--dry-run]` -> `(roles, dry_run)`.
pub(crate) fn specs_both_channels(rest: &[String]) -> Result<(Roles, bool), String> {
    let a: SpecsBothChannels = parse("specs both-channels", &["--role"], rest)?;
    Ok((roles_or_all(a.roles, a.all)?, a.dry_run))
}

#[derive(Parser, Debug)]
#[command(disable_help_flag = true, disable_version_flag = true)]
struct SpecsAudit {
    #[arg(long = "role", allow_hyphen_values = true)]
    roles: Vec<String>,
    #[arg(long, overrides_with = "json")]
    json: bool,
}

/// `specs audit [--role R]... [--json]` -> `(roles, json)`; no role means every recorded one.
pub(crate) fn specs_audit(rest: &[String]) -> Result<(Vec<String>, bool), String> {
    let a: SpecsAudit = parse("specs audit", &["--role"], rest)?;
    Ok((a.roles, a.json))
}

#[derive(Parser, Debug)]
#[command(disable_help_flag = true, disable_version_flag = true)]
struct LaneProvision {
    role: String,
    #[arg(long, overrides_with = "apply")]
    apply: bool,
    #[arg(long, allow_hyphen_values = true, overrides_with = "plan")]
    plan: Option<String>,
}

/// `lane-provision <role> [--apply --plan <hash>]` -> `(role, apply, plan)`.
pub(crate) fn lane_provision(rest: &[String]) -> Result<(String, bool, Option<String>), String> {
    let a: LaneProvision = parse("lane-provision", &["--plan"], rest)?;
    Ok((a.role, a.apply, a.plan))
}

#[derive(Parser, Debug)]
#[command(disable_help_flag = true, disable_version_flag = true)]
struct LaneNew {
    role: String,
    repo: String,
    #[arg(long, allow_hyphen_values = true, overrides_with = "model")]
    model: Option<String>,
    #[arg(long, overrides_with = "apply")]
    apply: bool,
    #[arg(long, overrides_with = "no_start")]
    no_start: bool,
    #[arg(long, allow_hyphen_values = true, overrides_with = "plan")]
    plan: Option<String>,
}

/// `(role, repo, model, apply, plan, no_start)` of a `lane-new` command line.
pub type LaneNewArgs = (String, String, String, bool, Option<String>, bool);

/// `lane-new <role> <repo> [--model M] [--no-start] [--apply --plan H]`; the model defaults to `sonnet`.
pub(crate) fn lane_new(rest: &[String]) -> Result<LaneNewArgs, String> {
    let a: LaneNew = parse("lane-new", &["--model", "--plan"], rest)?;
    Ok((
        a.role,
        a.repo,
        a.model.unwrap_or_else(|| "sonnet".to_string()),
        a.apply,
        a.plan,
        a.no_start,
    ))
}

#[derive(Parser, Debug)]
#[command(disable_help_flag = true, disable_version_flag = true)]
struct LaneNewWorktree {
    role: String,
    repo: String,
    worktree: String,
    #[arg(long, allow_hyphen_values = true, overrides_with = "model")]
    model: Option<String>,
    #[arg(long, overrides_with = "apply")]
    apply: bool,
    #[arg(long, allow_hyphen_values = true, overrides_with = "plan")]
    plan: Option<String>,
}

/// `(role, repo, worktree, model, apply, plan)` of a `lane-new-worktree` command line.
pub type LaneNewWorktreeArgs = (String, String, String, String, bool, Option<String>);

/// `lane-new-worktree <role> <repo> <worktree-path> [--model M] [--apply --plan H]`; model defaults to `sonnet`.
pub(crate) fn lane_new_worktree(rest: &[String]) -> Result<LaneNewWorktreeArgs, String> {
    let a: LaneNewWorktree = parse("lane-new-worktree", &["--model", "--plan"], rest)?;
    Ok((
        a.role,
        a.repo,
        a.worktree,
        a.model.unwrap_or_else(|| "sonnet".to_string()),
        a.apply,
        a.plan,
    ))
}

#[derive(Parser, Debug)]
#[command(disable_help_flag = true, disable_version_flag = true)]
struct Start {
    #[arg(
        long,
        allow_hyphen_values = true,
        required = true,
        overrides_with = "role"
    )]
    role: String,
    #[arg(long, allow_hyphen_values = true, overrides_with = "reason")]
    reason: Option<String>,
    #[arg(long, allow_hyphen_values = true, overrides_with = "model")]
    model: Option<String>,
    #[arg(long, overrides_with = "dry_run")]
    dry_run: bool,
    #[arg(long, overrides_with = "json")]
    json: bool,
    #[arg(long, allow_hyphen_values = true, overrides_with = "signal_id")]
    signal_id: Option<String>,
}

/// `start --role R [--reason <text>] [--model M] [--signal-id I] [--dry-run] [--json]`. A missing
/// `--reason` is an empty one: `start::validate_reason` owns that refusal.
pub(crate) fn start(rest: &[String]) -> Result<crate::app::StartArgs, String> {
    let takes = ["--role", "--reason", "--model", "--signal-id"];
    let a: Start = parse("start", &takes, rest)?;
    Ok(crate::app::StartArgs {
        role: a.role,
        reason: a.reason.unwrap_or_default(),
        model: a.model,
        dry_run: a.dry_run,
        json: a.json,
        signal_id: a.signal_id,
    })
}

#[derive(Parser, Debug)]
#[command(disable_help_flag = true, disable_version_flag = true)]
struct Stop {
    #[arg(
        long,
        allow_hyphen_values = true,
        required = true,
        overrides_with = "role"
    )]
    role: String,
    #[arg(long, allow_hyphen_values = true, overrides_with = "reason")]
    reason: Option<String>,
    #[arg(long = "self", overrides_with = "target_self")]
    target_self: bool,
    #[arg(long, overrides_with = "soft", conflicts_with = "hard")]
    soft: bool,
    #[arg(long, overrides_with = "hard", conflicts_with = "soft")]
    hard: bool,
    #[arg(long, overrides_with = "dry_run")]
    dry_run: bool,
    #[arg(long = "yes", overrides_with = "confirmed")]
    confirmed: bool,
}

/// `stop --role R [--reason <text>] [--self] [--soft|--hard] [--dry-run] [--yes]`.
pub(crate) fn stop(rest: &[String]) -> Result<crate::app::StopArgs, String> {
    let a: Stop = parse("stop", &["--role", "--reason"], rest)?;
    let kind = match (a.soft, a.hard) {
        (true, _) => Some(crate::spec::StopKind::Soft),
        (_, true) => Some(crate::spec::StopKind::Hard),
        _ => None,
    };
    Ok(crate::app::StopArgs {
        role: a.role,
        reason: a.reason.unwrap_or_default(),
        target_self: a.target_self,
        dry_run: a.dry_run,
        confirmed: a.confirmed,
        kind,
    })
}

#[derive(Parser, Debug)]
#[command(disable_help_flag = true, disable_version_flag = true)]
struct Attach {
    #[arg(long, allow_hyphen_values = true, overrides_with = "role")]
    role: Option<String>,
    #[arg(long, overrides_with = "watch")]
    watch: bool,
}

/// `attach --role <r> --watch` -> `(role, watch)`. Whether the role is an identifier and whether
/// `--watch` was given are the caller's refusals, each with its own message.
pub(crate) fn attach(rest: &[String]) -> Result<(Option<String>, bool), String> {
    let a: Attach = parse("attach", &["--role"], rest)?;
    Ok((a.role, a.watch))
}

#[derive(Parser, Debug)]
#[command(disable_help_flag = true, disable_version_flag = true)]
struct Restart {
    #[arg(
        long,
        allow_hyphen_values = true,
        required_unless_present = "target_self",
        overrides_with = "role"
    )]
    role: Option<String>,
    #[arg(long = "self", overrides_with = "target_self")]
    target_self: bool,
    #[arg(long, overrides_with = "dry_run")]
    dry_run: bool,
    #[arg(long = "yes", overrides_with = "confirmed")]
    confirmed: bool,
}

/// The restart flags: `(--role <name> | --self) [--dry-run] [--yes]`.
///
/// ⚠️ `--self` DEFAULTS TO FALSE. Omitting it means "restart a different
/// lane" - the SAFER default is the one that requires `--yes` to act for
/// real, not the one that acts unconditionally. A caller who wants to
/// restart their own session must say so explicitly.
pub(crate) fn restart(rest: &[String]) -> Result<crate::app::Args, String> {
    let a: Restart = parse("", &["--role"], rest)?;
    Ok(crate::app::Args {
        role: a.role,
        target_self: a.target_self,
        dry_run: a.dry_run,
        confirmed: a.confirmed,
    })
}

#[derive(Parser, Debug)]
#[command(disable_help_flag = true, disable_version_flag = true)]
struct Host {
    #[arg(
        long,
        allow_hyphen_values = true,
        required = true,
        overrides_with = "role"
    )]
    role: String,
    /// Everything after the first `--` that is not a `--role` value, verbatim.
    #[arg(last = true, required = true, allow_hyphen_values = true)]
    child: Vec<String>,
    /// Set by a launcher start only: record the raw terminal stream for the startup window.
    #[arg(long)]
    raw_startup: bool,
}

/// `host --role <role> -- <child argv...>` -> `(role, child_argv)`. The `--` separator belongs to
/// this grammar, so `parse`'s refusal of a bare `--` does not apply.
#[cfg(test)]
pub(crate) fn host(rest: &[String]) -> Result<(String, Vec<String>), String> {
    host_full(rest).map(|(role, child, _)| (role, child))
}

/// [`host`], plus whether `--raw-startup` was given (a launcher start).
pub(crate) fn host_full(rest: &[String]) -> Result<(String, Vec<String>, bool), String> {
    let a = Host::try_parse_from(
        std::iter::once("lane-restart host".to_string()).chain(rest.iter().cloned()),
    )
    .map_err(|e| e.render().to_string().trim_end().to_string())?;
    Ok((a.role, a.child, a.raw_startup))
}

#[cfg(test)]
mod lane_new_tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn lane_new_takes_a_plan_hash_and_defaults_to_a_dry_run_without_one() {
        let (role, repo, model, apply, plan, _) = lane_new(&args(&[
            "rockfish",
            "rockfish",
            "--apply",
            "--plan",
            "0123456789abcdef",
        ]))
        .unwrap();
        assert_eq!(
            (role.as_str(), repo.as_str(), model.as_str()),
            ("rockfish", "rockfish", "sonnet")
        );
        assert!(apply);
        assert_eq!(plan.as_deref(), Some("0123456789abcdef"));
        // control: no flags is a dry run with no plan
        let (_, _, _, apply, plan, no_start) = lane_new(&args(&["rockfish", "rockfish"])).unwrap();
        assert!(!apply && plan.is_none() && !no_start);
        let (.., no_start) = lane_new(&args(&["rockfish", "rockfish", "--no-start"])).unwrap();
        assert!(no_start);
    }

    #[test]
    fn lane_new_worktree_takes_a_path_a_model_and_a_plan() {
        let (role, repo, wt, model, apply, plan) = lane_new_worktree(&args(&[
            "coderipper-b",
            "coderipper",
            "C:/Projects/coderipper-wt-pkg-b",
            "--model",
            "haiku",
            "--apply",
            "--plan",
            "0123456789abcdef",
        ]))
        .unwrap();
        assert_eq!(
            (role.as_str(), repo.as_str(), wt.as_str(), model.as_str()),
            (
                "coderipper-b",
                "coderipper",
                "C:/Projects/coderipper-wt-pkg-b",
                "haiku"
            )
        );
        assert!(apply && plan.as_deref() == Some("0123456789abcdef"));
        // control: no flags is a dry run on sonnet
        let (_, _, _, model, apply, plan) = lane_new_worktree(&args(&["r", "p", "w"])).unwrap();
        assert!(model == "sonnet" && !apply && plan.is_none());
    }

    #[test]
    fn lane_new_worktree_refuses_a_missing_path_and_an_extra_argument() {
        assert!(lane_new_worktree(&args(&["r", "p"])).is_err());
        assert!(lane_new_worktree(&args(&["r", "p", "w", "x"])).is_err());
        assert!(lane_new_worktree(&args(&["r", "p", "w", "--bogus"])).is_err());
    }
}
