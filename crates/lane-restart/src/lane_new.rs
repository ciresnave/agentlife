// SPDX-License-Identifier: MIT OR Apache-2.0

//! `lane-restart lane-new <role> <repo>` - docs/LANE-NEW.md. **Slice 1: the local-file steps only.**
//! Step 0 (validate), 3 (MCP config), 4 (launch spec) and 5 (soak list); the repo, seed, provisioning
//! and start steps are printed in the plan as later slices and never run here.
//!
//! The rules that are the point of the module (the PM's three paid failure modes, 2026-10-30):
//! * **No hand-written JSON.** The spec is a `SpecFile` written by `spec::write_atomic`, the MCP config a
//!   `serde_json::Value`: a backslash in a path is escaped by the serializer, never by this file.
//! * **No relative path.** Every path comes from [`Roots`], whose constructor refuses a relative one, so
//!   the process's cwd is never consulted.
//! * **A never-started lane is `suspended` with no `stop_kind`.** `lane-restart start` accepts it (the
//!   PM started six that way); the launcher service refuses it (`stop-unclassified`), so a new lane
//!   does not wake on mail before the PM starts it.
//!
//! Every step is check, act, read back; a step whose end state already holds is `already` and does
//! nothing, so rerunning converges. Nothing is overwritten: an existing artifact that differs from what
//! this would write is a failure, found by step 0 before any step writes.

use crate::lane_new_host::{host_log_since, Host};
use crate::lane_new_remote::{self as remote, Vcs};
use crate::spec::{self, SpecFile, SpecState, WrittenBy};
use crate::start;
use lane_state::timestamp::Timestamp;
use std::path::{Path, PathBuf};

/// The org every lane repo lives in (PM answer 2026-10-30: `ThinkersJournal/rockfish` exists).
pub const ORG: &str = "ThinkersJournal";
const SOAK_FILE: &str = "roles-soak.txt";
const SYNAPSE_ADDR: &str = "127.0.0.1:7920";

/// The three roots every path derives from, plus the two Synapse constants. All absolute.
#[derive(Debug, Clone)]
pub struct Roots {
    pub state_dir: PathBuf,
    pub projects: PathBuf,
    pub lane_homes: PathBuf,
    pub pilot_home: PathBuf,
    pub channel_exe: PathBuf,
}

impl Roots {
    /// `Err` naming the first path that is not absolute: a relative root is how a changed cwd breaks a
    /// run (the PM's `> .lane-state/x.log` incident).
    pub fn new(
        state_dir: PathBuf,
        projects: PathBuf,
        lane_homes: PathBuf,
        pilot_home: PathBuf,
        channel_exe: PathBuf,
    ) -> Result<Roots, String> {
        for (what, p) in [
            ("state dir", &state_dir),
            ("projects root", &projects),
            ("lane-home root", &lane_homes),
            ("pilot home", &pilot_home),
            ("channel exe", &channel_exe),
        ] {
            if !p.is_absolute() {
                return Err(format!(
                    "the {what} is not an absolute path: {}",
                    p.display()
                ));
            }
        }
        Ok(Roots {
            state_dir,
            projects,
            lane_homes,
            pilot_home,
            channel_exe,
        })
    }

    /// The layout on this machine: the projects root is the state dir's parent; the Synapse homes are
    /// under `%LOCALAPPDATA%` and the channel binary in `%USERPROFILE%\.cargo\bin`.
    pub fn standard(state_dir: PathBuf) -> Result<Roots, String> {
        let projects = state_dir
            .parent()
            .ok_or("the state dir has no parent")?
            .to_path_buf();
        let local = std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA is not set")?;
        let profile = std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .ok_or("USERPROFILE is not set")?;
        let local = PathBuf::from(local);
        let exe = if cfg!(windows) {
            "synapse-claude-channel.exe"
        } else {
            "synapse-claude-channel"
        };
        Roots::new(
            state_dir,
            projects,
            local.join("synapse-lanes"),
            local.join("synapse-pilot"),
            PathBuf::from(profile).join(".cargo").join("bin").join(exe),
        )
    }

    pub(crate) fn mcp_path(&self, role: &str) -> PathBuf {
        self.state_dir.join(format!("{role}.mcp.json"))
    }
    pub(crate) fn spec_path(&self, role: &str) -> PathBuf {
        self.state_dir.join(format!("{role}.launch.json"))
    }
    pub(crate) fn lane_home(&self, role: &str) -> PathBuf {
        self.lane_homes.join(role)
    }
    fn repo_dir(&self, repo: &str) -> PathBuf {
        self.projects.join(repo)
    }
    fn soak_path(&self) -> PathBuf {
        self.state_dir.join(SOAK_FILE)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Acted, and the read-back confirmed it.
    Ok,
    /// The end state already held; nothing was done.
    Already,
    /// Dry run: this would be done.
    Would,
    /// Not done, or the read-back did not confirm it. The run stops here.
    Fail,
    /// Not part of this build (a later slice).
    Later,
    /// Left out on purpose by a flag (`--no-start`); nothing was done and nothing is owed.
    Skipped,
}

#[derive(Debug, Clone)]
pub struct StepRow {
    pub n: u8,
    pub name: &'static str,
    pub status: Status,
    pub detail: String,
}

#[derive(Debug)]
pub struct Report {
    pub rows: Vec<StepRow>,
    /// Every path the report names (all absolute; tested).
    pub paths: Vec<PathBuf>,
    /// Set by a dry run that found nothing wrong: [`plan_hash`] of the arguments it planned. `--apply` must
    /// be given this value.
    pub plan: Option<String>,
}

/// The grant the launcher needs before it can wake `role` (ROADMAP O18; docs/LAUNCHER-SERVICE.md
/// section 6). Printed, never run: granting is the account holder's act, and nothing here can read it
/// back, so the text does not call the lane wakeable.
pub(crate) fn see_grant_note(role: &str) -> String {
    format!(
        "NOT yet confirmed wakeable: the launcher needs a `see` grant on {role}. The account holder runs \
         this (not run here), then the PM confirms it:\n  synapse access grant --role <account holder> \
         --to agentlife-launcher@ciresnave --action see --object agent:{role}@ciresnave\n"
    )
}

impl Report {
    pub fn failed(&self) -> bool {
        self.rows.iter().any(|r| r.status == Status::Fail)
    }

    pub fn render(&self, apply: bool) -> String {
        self.render_as("lane-new", "the same role, repo and model", apply)
    }

    /// As [`Report::render`] for the command `cmd`; `same` names what a repeat must keep identical.
    pub fn render_as(&self, cmd: &str, same: &str, apply: bool) -> String {
        let mut s = format!(
            "{cmd}: {}\n",
            if apply {
                "APPLY"
            } else {
                "DRY RUN (nothing is written or run)"
            }
        );
        for r in &self.rows {
            let tag = match r.status {
                Status::Ok => "ok",
                Status::Already => "already",
                Status::Would => "would",
                Status::Fail => "FAIL",
                Status::Later => "later",
                Status::Skipped => "skipped",
            };
            s.push_str(&format!(
                "  step {} {:<22} {:<7} {}\n",
                r.n, r.name, tag, r.detail
            ));
        }
        if let Some(p) = &self.plan {
            s.push_str(&format!(
                "plan {p}\n  to act, repeat {same} with: --apply --plan {p}\n"
            ));
        }
        s
    }
}

/// Fingerprint of what a run would do, from the arguments alone (never from what exists, so a resume after a
/// failed step still matches the plan that was read): role, org/repo, model, the roots every path derives
/// from, and the name and SHA-256 of every seed file (which carries the repo name into the stub crate). A
/// typo in the role or repo changes it, and so does a new build with a different seed. Sixteen hex digits.
pub fn plan_hash(roots: &Roots, role: &str, repo: &str, model: &str) -> Result<String, String> {
    let seed = remote::render(ORG, role, repo)?;
    let mut s = format!(
        "lane-new plan v1\nrole={role}\nrepo={ORG}/{repo}\nmodel={model}\nstate_dir={}\nprojects={}\nlane_homes={}\npilot_home={}\nchannel_exe={}\n",
        roots.state_dir.display(),
        roots.projects.display(),
        roots.lane_homes.display(),
        roots.pilot_home.display(),
        roots.channel_exe.display()
    );
    for f in &seed {
        s.push_str(&format!(
            "seed {} {}\n",
            f.path,
            remote::sha256_hex(&f.bytes)
        ));
    }
    Ok(remote::sha256_hex(s.as_bytes())[..16].to_string())
}

/// `--apply`: refuses unless `plan` is the [`plan_hash`] of exactly these arguments, then runs for real. The
/// only way the binary reaches `run_full` with `apply` true. Nothing is read, written or run on a mismatch.
#[allow(clippy::too_many_arguments)]
pub fn run_apply(
    roots: &Roots,
    vcs: Option<&dyn Vcs>,
    host: Option<&dyn Host>,
    role: &str,
    repo: &str,
    model: &str,
    plan: Option<&str>,
    now: Timestamp,
) -> Report {
    let refuse = |why: String| Report {
        rows: vec![StepRow {
            n: 0,
            name: "plan",
            status: Status::Fail,
            detail: why,
        }],
        paths: Vec::new(),
        plan: None,
    };
    let Some(given) = plan else {
        return refuse("--apply needs --plan <hash>, printed at the end of a dry run of the same role, repo and model".to_string());
    };
    match plan_hash(roots, role, repo, model).map(|h| plan_id(host, h)) {
        Ok(want) if want == given => run_full(roots, vcs, host, role, repo, model, true, now),
        Ok(_) => refuse(format!(
            "--plan {given} is not the plan for role {role:?}, repo {repo:?}, model {model:?}: dry-run these exact arguments again and use the hash it prints"
        )),
        Err(e) => refuse(format!("cannot plan these arguments: {e}")),
    }
}

/// The hash a dry run prints and `--apply` must repeat: `base` as is, or for `--no-start` re-hashed with that
/// word, so the two modes never share a plan.
fn plan_id(host: Option<&dyn Host>, base: String) -> String {
    if host.is_some_and(|h| h.no_start()) {
        remote::sha256_hex(format!("{base}\nno-start").as_bytes())[..16].to_string()
    } else {
        base
    }
}

/// Role and repo names: the weekly provisioning script's rule, so a name this accepts that script accepts.
pub fn safe_name(s: &str) -> bool {
    let mut cs = s.chars();
    cs.next().is_some_and(|c| c.is_ascii_alphanumeric())
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
        && !s.contains("..")
}

/// The MCP config a lane gets, as a value (the serializer escapes every path).
pub fn mcp_config(roots: &Roots, role: &str) -> serde_json::Value {
    let home = fwd(&roots.lane_home(role));
    serde_json::json!({
        "mcpServers": { "synapse": {
            "command": fwd(&roots.channel_exe),
            "args": ["--role", role, "--home", home],
            "env": {
                "SYNAPSE_HOME": home,
                "SYNAPSE_ADDR": SYNAPSE_ADDR,
                "SYNAPSE_DAEMON_HOME": fwd(&roots.pilot_home),
            },
        }}
    })
}

/// Forward slashes, as the existing lanes' MCP configs write them.
fn fwd(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

/// The spec a new lane gets. `suspended`, no `stop_kind`, never `running`.
pub fn build_spec(
    roots: &Roots,
    role: &str,
    repo: &str,
    model: &str,
    now: Timestamp,
) -> Result<SpecFile, String> {
    build_spec_at(roots, role, &roots.repo_dir(repo), model, now)
}

/// [`build_spec`] for a lane whose working directory is `cwd` (the repo's checkout, or a worktree of it).
pub fn build_spec_at(
    roots: &Roots,
    role: &str,
    cwd: &Path,
    model: &str,
    now: Timestamp,
) -> Result<SpecFile, String> {
    let r = lane_state::role::Role::new(role).map_err(|e| format!("role {role:?}: {e}"))?;
    Ok(SpecFile {
        schema: spec::SCHEMA,
        role: r.clone(),
        name: r,
        cwd: cwd.to_string_lossy().into_owned(),
        model: model.to_string(),
        permission_mode: Some(start::START_PERMISSION_MODE),
        remote_control: false,
        launch_args: vec![
            "--mcp-config".into(),
            roots.mcp_path(role).to_string_lossy().into_owned(),
            "--dangerously-load-development-channels".into(),
            "server:synapse".into(),
        ],
        handoff_path: Some(cwd.join("HANDOFF.md").to_string_lossy().into_owned()),
        handoff_mtime: None,
        state: SpecState::Suspended,
        written_at: now,
        written_by: WrittenBy::Other("lane-new".into()),
        stopped_session_id: None,
        stopped_pid_start_secs: None,
        stop_reason: None,
        stop_kind: None,
        stop_mac: None,
        tool_version: env!("CARGO_PKG_VERSION").to_string(),
        launch: None,
        wsl: None,
    })
}

/// Same lane? Everything a launch reads; not the timestamps or the tool version.
fn same_launch(a: &SpecFile, b: &SpecFile) -> bool {
    a.role == b.role
        && a.name == b.name
        && a.cwd == b.cwd
        && a.model == b.model
        && a.permission_mode == b.permission_mode
        && a.remote_control == b.remote_control
        && a.launch_args == b.launch_args
        && a.handoff_path == b.handoff_path
        && a.state == b.state
        && a.stop_kind == b.stop_kind
        && a.launch == b.launch
        && a.wsl == b.wsl
}

/// The role names a soak file lists, by the weekly script's rule. `Err` on an unsafe line, which the
/// script would refuse the whole file for.
fn soak_roles(text: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if !safe_name(t) {
            return Err("the roles file holds an unsafe role name".to_string());
        }
        out.push(t.to_string());
    }
    Ok(out)
}

/// `text` with `role` added as a line, keeping the file's own line ending.
fn soak_with(text: &str, role: &str) -> String {
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut s = text.to_string();
    if !s.is_empty() && !s.ends_with('\n') {
        s.push_str(nl);
    }
    s.push_str(role);
    s.push_str(nl);
    s
}

pub(crate) fn write_text_atomic(path: &Path, text: &str) -> Result<(), String> {
    let dir = path.parent().ok_or("no parent directory")?;
    let tmp = dir.join(format!(
        ".{}.lane-new.tmp",
        path.file_name().and_then(|n| n.to_str()).unwrap_or("file")
    ));
    let r = std::fs::write(&tmp, text).and_then(|()| std::fs::rename(&tmp, path));
    if r.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    r.map_err(|e| format!("cannot write {}: {e}", path.display()))
}

struct Want {
    spec: SpecFile,
    mcp: String,
}

pub(crate) fn fail(rows: &mut Vec<StepRow>, n: u8, name: &'static str, detail: String) {
    rows.push(StepRow {
        n,
        name,
        status: Status::Fail,
        detail,
    });
}

/// Step 6: the Synapse identity. `already` if the lane home holds the certificate and the announce file;
/// else (with `apply`) runs the provisioning script for this role alone and reads back both its counts
/// and the files.
pub(crate) fn step_identity(
    host: &dyn Host,
    roots: &Roots,
    role: &str,
    apply: bool,
) -> Result<(Status, String), String> {
    let home = roots.lane_home(role);
    let cert = home.join("roles").join(role).join("cert.pem");
    let announce = home.join("synapsed.json");
    let files = || (cert.is_file(), announce.is_file());
    if files() == (true, true) {
        return Ok((Status::Already, home.display().to_string()));
    }
    if !apply {
        return Ok((
            Status::Would,
            format!(
                "synapse-provision-weekly.ps1 -Apply for {role} alone; home {}",
                home.display()
            ),
        ));
    }
    let roles_file = roots.state_dir.join(format!(".lane-new-{role}.roles.tmp"));
    write_text_atomic(&roles_file, &format!("{role}\n"))?;
    let counts = host.provision(&roles_file);
    let _ = std::fs::remove_file(&roles_file);
    let c = counts?;
    if c.refused != 0 || c.other != 0 || c.total() != 1 || c.created + c.ok + c.renewed != 1 {
        return Err(format!(
            "the provisioning script reported ok={} created={} renewed={} refused={} other={}; expected exactly one role, none refused",
            c.ok, c.created, c.renewed, c.refused, c.other
        ));
    }
    match files() {
        (true, true) => Ok((
            Status::Ok,
            format!(
                "created={} ok={}; certificate and announce file in {}",
                c.created,
                c.ok,
                home.display()
            ),
        )),
        (has_cert, has_announce) => Err(format!(
            "the script reported success but {} lacks {}",
            home.display(),
            match (has_cert, has_announce) {
                (false, false) => "the certificate and synapsed.json",
                (false, true) => "the certificate",
                _ => "synapsed.json",
            }
        )),
    }
}

/// Step 6b: make the daemon KNOW the role. A role that was never claimed is unknown to Synapse, so mail to
/// it cannot queue and cannot wake it (PM finding 2026-11-19: ~57 soft-slept lanes created that way).
/// Read the roster first: a role already there (epoch >= 1) is `Already` and is NOT claimed, because a
/// claim takes a role over from its holder. A roster that cannot be read is an error, never "absent".
/// After the claim the roster is read again and must show epoch >= 1.
pub(crate) fn step_claim(
    host: &dyn Host,
    role: &str,
    apply: bool,
) -> Result<(Status, String), String> {
    step_claim_from(host, role, None, apply)
}

/// [`step_claim`] from a named Synapse home (a lane with its own setup); `None` is the lane-home default.
pub(crate) fn step_claim_from(
    host: &dyn Host,
    role: &str,
    home: Option<&Path>,
    apply: bool,
) -> Result<(Status, String), String> {
    if let Some(n) = host.role_epoch(role)? {
        return Ok((
            Status::Already,
            format!("the daemon knows {role} (epoch {n}); not claimed again"),
        ));
    }
    if !apply {
        return Ok((
            Status::Would,
            format!("synapse claim --role {role} from its lane home, retried with back-off"),
        ));
    }
    host.claim_from(role, home)?;
    match host.role_epoch(role)? {
        Some(n) => Ok((
            Status::Ok,
            format!("claimed; the daemon now lists {role} at epoch {n}"),
        )),
        None => Err(format!(
            "the claim reported success but the roster still does not list {role}"
        )),
    }
}

/// Step 7: start the lane. The spec is `suspended` until this; the read-back is the lane's own state file
/// naming a live `claude`, the spec now `running`, and a non-empty host log written since this step began.
fn step_start(
    host: &dyn Host,
    roots: &Roots,
    role: &str,
    model: &str,
    apply: bool,
) -> Result<(Status, String), String> {
    let cmd = format!("lane-restart start --role {role} --model {model} --reason lane-new");
    if host.no_start() {
        return Ok((
            Status::Skipped,
            format!("--no-start: the spec stays suspended; the PM starts it with `{cmd}`"),
        ));
    }
    if !apply {
        return Ok((Status::Would, cmd));
    }
    let since = std::time::SystemTime::now();
    let code = host.start(role, model)?;
    let state = crate::state::load(&roots.state_dir, role)
        .map_err(|e| format!("start returned {code} but the lane wrote no state: {e}"))?;
    if !host.claude_alive(state.pid) {
        return Err(format!(
            "start returned {code} but pid {} in {role}.json is not a live claude",
            state.pid
        ));
    }
    let have = spec::read(&roots.state_dir, role).map_err(|e| e.to_string())?;
    if have.state != SpecState::Running {
        return Err(format!(
            "start returned {code} but the spec is {:?}, not running",
            have.state
        ));
    }
    let log = host_log_since(&roots.state_dir, role, since).ok_or_else(|| {
        format!(
            "start returned {code} but there is no non-empty host-{role}-<pid>.log in {} written since the start",
            roots.state_dir.display()
        )
    })?;
    let dialog = if code == 2 {
        "; AWAITING the dev-channels dialog: someone must confirm it"
    } else {
        ""
    };
    Ok((
        Status::Ok,
        format!(
            "pid {} live, spec running, host log {}{dialog}",
            state.pid,
            log.display()
        ),
    ))
}

/// Slice 1: steps 0, 3, 4 and 5 with no `gh`/`git`; steps 1 and 2 are listed as later.
pub fn run_local(
    roots: &Roots,
    role: &str,
    repo: &str,
    model: &str,
    apply: bool,
    now: Timestamp,
) -> Report {
    run_with(roots, None, role, repo, model, apply, now)
}

/// Runs steps 0, 1, 2, 3, 4 and 5 (writing and creating only if `apply`; a dry run only reads), then lists
/// the later steps. Step 0 reads every existing artifact first, so a conflict is found before anything is
/// written. With `vcs` `None`, steps 1 and 2 are listed as later (slice 1).
pub fn run_with(
    roots: &Roots,
    vcs: Option<&dyn Vcs>,
    role: &str,
    repo: &str,
    model: &str,
    apply: bool,
    now: Timestamp,
) -> Report {
    run_full(roots, vcs, None, role, repo, model, apply, now)
}

/// Slice 3: as [`run_with`], plus the disk floor in step 0 and steps 6 (Synapse identity) and 7 (start)
/// through `host`. With `host` `None` those two steps are listed as later.
#[allow(clippy::too_many_arguments)]
pub fn run_full(
    roots: &Roots,
    vcs: Option<&dyn Vcs>,
    host: Option<&dyn Host>,
    role: &str,
    repo: &str,
    model: &str,
    apply: bool,
    now: Timestamp,
) -> Report {
    run_inner(roots, vcs, host, role, repo, None, model, apply, now)
}

/// `lane-new-worktree`: a lane whose working directory is `worktree`, a git worktree of the existing
/// checkout `<projects>/<repo>`. No GitHub repo, no clone, no seed (steps 1, 2 and 8 do not exist here);
/// steps 0 and 3 to 7 are the same code as [`run_full`].
#[allow(clippy::too_many_arguments)]
pub fn run_full_worktree(
    roots: &Roots,
    vcs: Option<&dyn Vcs>,
    host: Option<&dyn Host>,
    role: &str,
    repo: &str,
    worktree: &Path,
    model: &str,
    apply: bool,
    now: Timestamp,
) -> Report {
    run_inner(
        roots,
        vcs,
        host,
        role,
        repo,
        Some(worktree),
        model,
        apply,
        now,
    )
}

/// Fingerprint of a `lane-new-worktree` run: as [`plan_hash`] but over the worktree path, with no seed.
pub fn plan_hash_worktree(
    roots: &Roots,
    role: &str,
    repo: &str,
    worktree: &Path,
    model: &str,
) -> String {
    let s = format!(
        "lane-new-worktree plan v1\nrole={role}\nrepo={repo}\nworktree={}\nmodel={model}\nstate_dir={}\nprojects={}\nlane_homes={}\npilot_home={}\nchannel_exe={}\n",
        worktree.display(),
        roots.state_dir.display(),
        roots.projects.display(),
        roots.lane_homes.display(),
        roots.pilot_home.display(),
        roots.channel_exe.display()
    );
    remote::sha256_hex(s.as_bytes())[..16].to_string()
}

/// `--apply` for a worktree lane: refuses unless `plan` is the [`plan_hash_worktree`] of exactly these arguments.
#[allow(clippy::too_many_arguments)]
pub fn run_apply_worktree(
    roots: &Roots,
    vcs: Option<&dyn Vcs>,
    host: Option<&dyn Host>,
    role: &str,
    repo: &str,
    worktree: &Path,
    model: &str,
    plan: Option<&str>,
    now: Timestamp,
) -> Report {
    let refuse = |why: String| Report {
        rows: vec![StepRow {
            n: 0,
            name: "plan",
            status: Status::Fail,
            detail: why,
        }],
        paths: Vec::new(),
        plan: None,
    };
    let Some(given) = plan else {
        return refuse("--apply needs --plan <hash>, printed at the end of a dry run of the same role, repo, worktree and model".to_string());
    };
    if plan_id(host, plan_hash_worktree(roots, role, repo, worktree, model)) == given {
        run_full_worktree(roots, vcs, host, role, repo, worktree, model, true, now)
    } else {
        refuse(format!(
            "--plan {given} is not the plan for role {role:?}, repo {repo:?}, worktree {}, model {model:?}: dry-run these exact arguments again and use the hash it prints",
            worktree.display()
        ))
    }
}

/// Step 0 problems with a worktree argument: it must be an absolute, existing, clean git worktree whose
/// `.git` file points into the primary checkout's `.git/worktrees`, on the same origin as the primary.
fn worktree_problems(vcs: Option<&dyn Vcs>, primary: &Path, worktree: &Path) -> Vec<String> {
    let mut p = Vec::new();
    if !worktree.is_absolute() {
        p.push(format!(
            "the worktree path is not absolute: {}",
            worktree.display()
        ));
        return p;
    }
    if !primary.join(".git").is_dir() {
        p.push(format!(
            "{} is not a git checkout: no repo to take a worktree of",
            primary.display()
        ));
        return p;
    }
    if fwd(worktree)
        .trim_end_matches('/')
        .eq_ignore_ascii_case(fwd(primary).trim_end_matches('/'))
    {
        p.push(
            "the worktree is the primary checkout itself; use lane-new for a first lane"
                .to_string(),
        );
        return p;
    }
    let dotgit = worktree.join(".git");
    match std::fs::read_to_string(&dotgit) {
        Err(_) => {
            p.push(format!(
                "{} is not a git worktree: no .git file in it",
                worktree.display()
            ));
            return p;
        }
        Ok(t) => {
            let gitdir = t
                .lines()
                .next()
                .and_then(|l| l.strip_prefix("gitdir:"))
                .map(|g| g.trim().replace('\\', "/").to_ascii_lowercase());
            let want = format!("{}/.git/worktrees/", fwd(primary).trim_end_matches('/'))
                .to_ascii_lowercase();
            if !gitdir.is_some_and(|g| g.starts_with(&want)) {
                p.push(format!(
                    "{} is not a worktree of {} (its .git file does not point into {}.git/worktrees)",
                    worktree.display(),
                    primary.display(),
                    fwd(primary).trim_end_matches('/').to_string() + "/"
                ));
                return p;
            }
        }
    }
    if let Some(v) = vcs {
        match (v.local_state(worktree), v.local_state(primary)) {
            (Err(e), _) | (_, Err(e)) => p.push(format!("cannot read the checkout: {e}")),
            (
                Ok(remote::LocalState::Repo {
                    origin,
                    head,
                    clean,
                }),
                Ok(remote::LocalState::Repo { origin: o2, .. }),
            ) => {
                if !clean {
                    p.push(format!(
                        "{} has uncommitted changes; a new lane starts from a clean worktree",
                        worktree.display()
                    ));
                }
                if head.is_none() {
                    p.push(format!("{} has no commit", worktree.display()));
                }
                if origin != o2 {
                    p.push(format!(
                        "{} has origin {origin:?} but {} has {o2:?}",
                        worktree.display(),
                        primary.display()
                    ));
                }
            }
            _ => p.push(format!(
                "{} or {} is not a git checkout",
                worktree.display(),
                primary.display()
            )),
        }
    }
    p
}

#[allow(clippy::too_many_arguments)]
fn run_inner(
    roots: &Roots,
    vcs: Option<&dyn Vcs>,
    host: Option<&dyn Host>,
    role: &str,
    repo: &str,
    worktree: Option<&Path>,
    model: &str,
    apply: bool,
    now: Timestamp,
) -> Report {
    let nwo = format!("{ORG}/{repo}");
    let cwd = worktree
        .map(Path::to_path_buf)
        .unwrap_or_else(|| roots.repo_dir(repo));
    // gh and the seed are for a new repo only; a worktree lane's vcs use is the local checks.
    let wt_vcs = vcs;
    let vcs = if worktree.is_some() { None } else { vcs };
    let mut rows = Vec::new();
    let mut paths = vec![
        roots.state_dir.clone(),
        cwd.clone(),
        roots.mcp_path(role),
        roots.spec_path(role),
        roots.soak_path(),
        roots.lane_home(role),
    ];
    paths.dedup();
    let rep = |rows: Vec<StepRow>, paths: Vec<PathBuf>| Report {
        rows,
        paths,
        plan: None,
    };

    // --- step 0: validate, and read what exists -----------------------------------------------
    let mut problems = Vec::new();
    if !safe_name(role) || !lane_state::role::is_valid(role) {
        problems.push(format!("role {role:?} is not a plain identifier"));
    }
    if role == start::PM_ROLE {
        problems.push("the role pm cannot be created".to_string());
    }
    if !safe_name(repo) {
        problems.push(format!("repo {repo:?} is not a plain repository name"));
    }
    let (pinned, replaced) = spec::pin_model(model);
    if replaced.is_some() || pinned != model {
        problems.push(format!(
            "model {model:?} is not sonnet or haiku (never Opus)"
        ));
    }
    if !problems.is_empty() {
        fail(&mut rows, 0, "validate", problems.join("; "));
        return rep(rows, paths);
    }
    let want = match build_spec_at(roots, role, &cwd, model, now) {
        Ok(spec) => Want {
            spec,
            mcp: serde_json::to_string_pretty(&mcp_config(roots, role)).unwrap_or_default() + "\n",
        },
        Err(e) => {
            fail(&mut rows, 0, "validate", e);
            return rep(rows, paths);
        }
    };
    if let Err(e) = want.spec.check() {
        fail(
            &mut rows,
            0,
            "validate",
            format!("the spec would be incomplete: {e}"),
        );
        return rep(rows, paths);
    }
    if roots.state_dir.join(format!("{role}.json")).exists() {
        problems.push(format!("{role}.json exists: a lane with this role has run"));
    }
    let mcp_have = std::fs::read_to_string(roots.mcp_path(role)).ok();
    let mcp_same = match &mcp_have {
        Some(t) => {
            serde_json::from_str::<serde_json::Value>(t).ok() == Some(mcp_config(roots, role))
        }
        None => false,
    };
    if mcp_have.is_some() && !mcp_same {
        problems.push(format!(
            "{} exists and differs",
            roots.mcp_path(role).display()
        ));
    }
    let spec_same = match spec::read(&roots.state_dir, role) {
        Ok(have) => {
            if !same_launch(&have, &want.spec) {
                problems.push(format!(
                    "{} exists and differs",
                    roots.spec_path(role).display()
                ));
            }
            true
        }
        Err(spec::SpecError::NotFound(_)) => false,
        Err(e) => {
            problems.push(format!(
                "{} is unusable: {e}",
                roots.spec_path(role).display()
            ));
            false
        }
    };
    let soak_text = std::fs::read_to_string(roots.soak_path());
    let soak_have = match &soak_text {
        Ok(t) => match soak_roles(t) {
            Ok(v) => Some(v),
            Err(e) => {
                problems.push(e);
                None
            }
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            problems.push(format!("{} not found", roots.soak_path().display()));
            None
        }
        Err(e) => {
            problems.push(format!("cannot read {}: {e}", roots.soak_path().display()));
            None
        }
    };
    let seed = if vcs.is_some() {
        match remote::render(ORG, role, repo) {
            Ok(s) => Some(s),
            Err(e) => {
                problems.push(e);
                None
            }
        }
    } else {
        None
    };
    if let Some(v) = vcs {
        problems.extend(remote::local_problems(v, &roots.repo_dir(repo), &nwo));
    }
    if let Some(wt) = worktree {
        problems.extend(worktree_problems(wt_vcs, &roots.repo_dir(repo), wt));
    }
    if let Some(h) = host {
        if let Err(why) = h.disk_floor(&roots.state_dir) {
            problems.push(format!("disk floor: {why}"));
        }
    }
    if !problems.is_empty() {
        fail(&mut rows, 0, "validate", problems.join("; "));
        return rep(rows, paths);
    }
    rows.push(StepRow {
        n: 0,
        name: "validate",
        status: Status::Ok,
        detail: match worktree {
            Some(wt) => format!(
                "{role} / worktree {} of {repo} / {model}; nothing in the way",
                wt.display()
            ),
            None => format!("{role} / {nwo} / {model}; nothing in the way"),
        },
    });

    // --- steps 1 and 2: the repo, then the clone and seed (slice 2) ----------------------------
    if let (Some(v), Some(seed)) = (vcs, seed.as_ref()) {
        let status = |o: remote::Outcome| match o {
            remote::Outcome::Ok => Status::Ok,
            remote::Outcome::Already => Status::Already,
            remote::Outcome::Would => Status::Would,
        };
        let repo_made = match remote::step_repo(v, &nwo, apply) {
            Ok((o, detail)) => {
                rows.push(StepRow {
                    n: 1,
                    name: "create repo",
                    status: status(o),
                    detail,
                });
                o != remote::Outcome::Would
            }
            Err(e) => {
                fail(&mut rows, 1, "create repo", e);
                return rep(rows, paths);
            }
        };
        match remote::step_seed(v, &nwo, &roots.repo_dir(repo), seed, apply, repo_made) {
            Ok((o, detail)) => rows.push(StepRow {
                n: 2,
                name: "clone + seed + CI",
                status: status(o),
                detail,
            }),
            Err(e) => {
                fail(&mut rows, 2, "clone + seed + CI", e);
                return rep(rows, paths);
            }
        }
    }

    // --- step 3: MCP config --------------------------------------------------------------------
    let p = roots.mcp_path(role);
    if mcp_same {
        rows.push(StepRow {
            n: 3,
            name: "mcp config",
            status: Status::Already,
            detail: p.display().to_string(),
        });
    } else if !apply {
        rows.push(StepRow {
            n: 3,
            name: "mcp config",
            status: Status::Would,
            detail: format!("write {}", p.display()),
        });
    } else {
        let back = write_text_atomic(&p, &want.mcp).and_then(|()| {
            let t = std::fs::read_to_string(&p).map_err(|e| e.to_string())?;
            let v: serde_json::Value = serde_json::from_str(&t).map_err(|e| e.to_string())?;
            if v == mcp_config(roots, role) {
                Ok(())
            } else {
                Err("the file read back differs from what was written".to_string())
            }
        });
        match back {
            Ok(()) => rows.push(StepRow {
                n: 3,
                name: "mcp config",
                status: Status::Ok,
                detail: format!("{} read back equal", p.display()),
            }),
            Err(e) => {
                fail(&mut rows, 3, "mcp config", e);
                return rep(rows, paths);
            }
        }
    }

    // --- step 4: launch spec -------------------------------------------------------------------
    let p = roots.spec_path(role);
    if spec_same {
        rows.push(StepRow {
            n: 4,
            name: "launch spec",
            status: Status::Already,
            detail: p.display().to_string(),
        });
    } else if !apply {
        rows.push(StepRow {
            n: 4,
            name: "launch spec",
            status: Status::Would,
            detail: format!("write {} (suspended, no stop_kind)", p.display()),
        });
    } else {
        let back = spec::write_atomic(&roots.state_dir, &want.spec)
            .map_err(|e| e.to_string())
            .and_then(|()| spec::read(&roots.state_dir, role).map_err(|e| e.to_string()))
            .and_then(|have| {
                if same_launch(&have, &want.spec) {
                    Ok(())
                } else {
                    Err("the spec read back differs from what was written".to_string())
                }
            });
        match back {
            Ok(()) => rows.push(StepRow {
                n: 4,
                name: "launch spec",
                status: Status::Ok,
                detail: format!("{} read back equal", p.display()),
            }),
            Err(e) => {
                fail(&mut rows, 4, "launch spec", e);
                return rep(rows, paths);
            }
        }
    }

    // --- step 5: soak list ---------------------------------------------------------------------
    let p = roots.soak_path();
    let have = soak_have.unwrap_or_default();
    let n_have = have.iter().filter(|r| r.as_str() == role).count();
    if n_have == 1 {
        rows.push(StepRow {
            n: 5,
            name: "soak list",
            status: Status::Already,
            detail: p.display().to_string(),
        });
    } else if n_have > 1 {
        fail(
            &mut rows,
            5,
            "soak list",
            format!("{role} is listed {n_have} times"),
        );
        return rep(rows, paths);
    } else if !apply {
        rows.push(StepRow {
            n: 5,
            name: "soak list",
            status: Status::Would,
            detail: format!("append {role} to {}", p.display()),
        });
    } else {
        let text = soak_text.unwrap_or_default();
        let back = write_text_atomic(&p, &soak_with(&text, role)).and_then(|()| {
            let t = std::fs::read_to_string(&p).map_err(|e| e.to_string())?;
            let now_roles = soak_roles(&t)?;
            let count = now_roles.iter().filter(|r| r.as_str() == role).count();
            if count == 1 && now_roles.len() == have.len() + 1 {
                Ok(())
            } else {
                Err(format!(
                    "read back: {role} listed {count} times, {} roles (was {})",
                    now_roles.len(),
                    have.len()
                ))
            }
        });
        match back {
            Ok(()) => rows.push(StepRow {
                n: 5,
                name: "soak list",
                status: Status::Ok,
                detail: format!("{role} listed once; {} roles", have.len() + 1),
            }),
            Err(e) => {
                fail(&mut rows, 5, "soak list", e);
                return rep(rows, paths);
            }
        }
    }

    // --- the later slices, printed so the whole plan is visible --------------------------------
    let later = |n, name, detail: String| StepRow {
        n,
        name,
        status: Status::Later,
        detail,
    };
    if vcs.is_none() && worktree.is_none() {
        rows.push(later(
            1,
            "create repo",
            format!("gh repo create {ORG}/{repo} --public (bot token)"),
        ));
        rows.push(later(
            2,
            "clone + seed + CI",
            format!(
                "clone to {}, seed, push main",
                roots.repo_dir(repo).display()
            ),
        ));
    }
    if let Some(h) = host {
        // One at a time: step 7 never runs after a failed step 6.
        match step_identity(h, roots, role, apply) {
            Ok((status, detail)) => rows.push(StepRow {
                n: 6,
                name: "synapse identity",
                status,
                detail,
            }),
            Err(e) => {
                fail(&mut rows, 6, "synapse identity", e);
                return rep(rows, paths);
            }
        }
        match step_claim(h, role, apply) {
            Ok((status, detail)) => rows.push(StepRow {
                n: 6,
                name: "synapse claim",
                status,
                detail,
            }),
            Err(e) => {
                fail(&mut rows, 6, "synapse claim", e);
                return rep(rows, paths);
            }
        }
        match step_start(h, roots, role, model, apply) {
            Ok((status, detail)) => rows.push(StepRow {
                n: 7,
                name: "start",
                status,
                detail,
            }),
            Err(e) => {
                fail(&mut rows, 7, "start", e);
                return rep(rows, paths);
            }
        }
    } else {
        rows.push(later(
            6,
            "synapse identity",
            format!(
                "synapse-provision-weekly.ps1 for {role}; home {}",
                roots.lane_home(role).display()
            ),
        ));
        rows.push(later(
            7,
            "start",
            format!("lane-restart start --role {role} --model {model} --reason lane-new"),
        ));
    }
    if worktree.is_none() {
        rows.push(later(
            8,
            "protect main (PM)",
            format!(
                "after the first CI run on main: tools/protect-main.sh {nwo} {}",
                remote::REQUIRED_CONTEXTS
                    .iter()
                    .map(|c| format!("\"{c}\""))
                    .collect::<Vec<_>>()
                    .join(" ")
            ),
        ));
    }
    rows.sort_by_key(|r| r.n);
    let mut report = rep(rows, paths);
    if !apply && !report.failed() {
        report.plan = match worktree {
            Some(wt) => Some(plan_hash_worktree(roots, role, repo, wt, model)),
            None => plan_hash(roots, role, repo, model).ok(),
        }
        .map(|h| plan_id(host, h));
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::{tempdir, TempDir};

    fn roots(d: &TempDir) -> Roots {
        let b = d.path();
        std::fs::create_dir_all(b.join("state")).unwrap();
        std::fs::write(b.join("state").join(SOAK_FILE), "# soak\npm-assist\nfuel\n").unwrap();
        Roots::new(
            b.join("state"),
            b.join("proj"),
            b.join("homes"),
            b.join("pilot"),
            b.join("bin").join("chan"),
        )
        .unwrap()
    }

    #[must_use]
    fn go(r: &Roots, role: &str, apply: bool) -> Report {
        run_local(r, role, "zetafish", "sonnet", apply, Timestamp::now())
    }

    fn statuses(rep: &Report) -> Vec<(u8, Status)> {
        rep.rows
            .iter()
            .filter(|r| r.n != 0 && r.status != Status::Later)
            .map(|r| (r.n, r.status))
            .collect()
    }

    fn listing(r: &Roots) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(&r.state_dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        v.sort();
        v
    }

    #[test]
    fn a_relative_root_is_refused_and_every_reported_path_is_absolute() {
        let d = tempdir().unwrap();
        let ok = roots(&d);
        let bad = Roots::new(
            "rel/state".into(),
            ok.projects.clone(),
            ok.lane_homes.clone(),
            ok.pilot_home.clone(),
            ok.channel_exe.clone(),
        );
        assert!(bad
            .unwrap_err()
            .contains("state dir is not an absolute path"));
        let rep = go(&ok, "zetafish", false);
        assert!(!rep.paths.is_empty());
        assert!(rep.paths.iter().all(|p| p.is_absolute()), "{:?}", rep.paths);
    }

    #[test]
    fn a_dry_run_writes_nothing_and_apply_writes_three_files() {
        let d = tempdir().unwrap();
        let r = roots(&d);
        let before = listing(&r);
        let dry = go(&r, "zetafish", false);
        assert!(!dry.failed(), "{}", dry.render(false));
        assert_eq!(
            statuses(&dry),
            vec![(3, Status::Would), (4, Status::Would), (5, Status::Would)]
        );
        assert_eq!(listing(&r), before, "a dry run changed the state dir");
        // control: the same run with --apply does change it
        let run = go(&r, "zetafish", true);
        assert_eq!(
            statuses(&run),
            vec![(3, Status::Ok), (4, Status::Ok), (5, Status::Ok)],
            "{}",
            run.render(true)
        );
        let after = listing(&r);
        assert!(
            after.contains(&"zetafish.mcp.json".to_string())
                && after.contains(&"zetafish.launch.json".to_string())
        );
    }

    #[test]
    fn rerunning_converges_and_a_missing_artifact_is_the_only_thing_redone() {
        let d = tempdir().unwrap();
        let r = roots(&d);
        let _ = go(&r, "zetafish", true);
        let spec_bytes = std::fs::read(r.spec_path("zetafish")).unwrap();
        let again = go(&r, "zetafish", true);
        assert_eq!(
            statuses(&again),
            vec![
                (3, Status::Already),
                (4, Status::Already),
                (5, Status::Already)
            ]
        );
        assert_eq!(
            std::fs::read(r.spec_path("zetafish")).unwrap(),
            spec_bytes,
            "an already-step rewrote the spec"
        );
        std::fs::remove_file(r.spec_path("zetafish")).unwrap();
        let third = go(&r, "zetafish", true);
        assert_eq!(
            statuses(&third),
            vec![(3, Status::Already), (4, Status::Ok), (5, Status::Already)]
        );
    }

    #[test]
    fn the_spec_is_suspended_with_no_kind_reads_back_whole_and_the_launcher_refuses_it() {
        let d = tempdir().unwrap();
        let r = roots(&d);
        let _ = go(&r, "zetafish", true);
        let s = spec::read(&r.state_dir, "zetafish").unwrap();
        assert_eq!(s.state, SpecState::Suspended);
        assert!(s.stop_kind.is_none());
        assert_eq!(s.cwd, r.projects.join("zetafish").to_string_lossy());
        assert_eq!(s.launch_args[1], r.mcp_path("zetafish").to_string_lossy());
        assert!(matches!(
            start::launcher_may_start(&s),
            Err(start::StartRefusal::StopNotSoft("stop-unclassified"))
        ));
        // an unknown variant is a parse failure, not a spec (the PM's `stopped`)
        let p = r.spec_path("zetafish");
        let t = std::fs::read_to_string(&p)
            .unwrap()
            .replace("\"suspended\"", "\"stopped\"");
        std::fs::write(&p, t).unwrap();
        assert!(spec::read(&r.state_dir, "zetafish").is_err());
    }

    #[test]
    fn a_backslash_in_a_path_survives_the_json_round_trip() {
        let d = tempdir().unwrap();
        let b = d.path();
        std::fs::create_dir_all(b.join("state")).unwrap();
        std::fs::write(b.join("state").join(SOAK_FILE), "fuel\n").unwrap();
        // a literal backslash and a quote in a directory name (legal on Linux; on Windows `\` is a separator)
        let proj = b.join(if cfg!(windows) { "p r" } else { "p\\r\"q" });
        let r = Roots::new(
            b.join("state"),
            proj.clone(),
            b.join("homes"),
            b.join("pilot"),
            b.join("bin").join("chan"),
        )
        .unwrap();
        let rep = go(&r, "zetafish", true);
        assert!(!rep.failed(), "{}", rep.render(true));
        let s = spec::read(&r.state_dir, "zetafish").unwrap();
        assert_eq!(s.cwd, proj.join("zetafish").to_string_lossy());
        let v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(r.mcp_path("zetafish")).unwrap())
                .unwrap();
        let home = v["mcpServers"]["synapse"]["env"]["SYNAPSE_HOME"]
            .as_str()
            .unwrap()
            .to_string();
        assert_eq!(home, fwd(&r.lane_home("zetafish")));
    }

    #[test]
    fn the_mcp_config_has_the_shape_of_a_lane_that_works() {
        let d = tempdir().unwrap();
        let r = roots(&d);
        let v = mcp_config(&r, "zetafish");
        let s = &v["mcpServers"]["synapse"];
        let keys: Vec<&str> = s.as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(keys, vec!["args", "command", "env"]);
        let args: Vec<&str> = s["args"]
            .as_array()
            .unwrap()
            .iter()
            .map(|a| a.as_str().unwrap())
            .collect();
        assert_eq!(&args[..2], &["--role", "zetafish"]);
        assert_eq!(args[2], "--home");
        let env: Vec<&str> = s["env"]
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            env,
            vec!["SYNAPSE_ADDR", "SYNAPSE_DAEMON_HOME", "SYNAPSE_HOME"]
        );
        assert_eq!(s["env"]["SYNAPSE_ADDR"], SYNAPSE_ADDR);
    }

    #[test]
    fn step_0_refuses_before_anything_is_written() {
        let d = tempdir().unwrap();
        let r = roots(&d);
        let before = listing(&r);
        for (role, repo, model, why) in [
            ("pm", "x", "sonnet", "pm"),
            ("a/b", "x", "sonnet", "plain identifier"),
            ("zetafish", "a/b", "sonnet", "repository name"),
            ("zetafish", "..", "sonnet", "repository name"),
            ("zetafish", "x", "opus", "never Opus"),
            ("zetafish", "x", "claude-opus-5-5", "never Opus"),
        ] {
            let rep = run_local(&r, role, repo, model, true, Timestamp::now());
            assert!(
                rep.failed() && rep.rows[0].detail.contains(why),
                "{role} {repo} {model}: {}",
                rep.render(true)
            );
        }
        // a lane that has run
        std::fs::write(r.state_dir.join("zetafish.json"), "{}").unwrap();
        let rep = go(&r, "zetafish", true);
        assert!(rep.failed() && rep.rows[0].detail.contains("has run"));
        std::fs::remove_file(r.state_dir.join("zetafish.json")).unwrap();
        // an existing spec for another cwd differs: refused, and nothing else was written either
        let mut other =
            build_spec(&r, "zetafish", "elsewhere", "sonnet", Timestamp::now()).unwrap();
        other.state = SpecState::Suspended;
        spec::write_atomic(&r.state_dir, &other).unwrap();
        let before2 = listing(&r);
        let rep = go(&r, "zetafish", true);
        assert!(
            rep.failed() && rep.rows[0].detail.contains("differs"),
            "{}",
            rep.render(true)
        );
        assert_eq!(
            listing(&r),
            before2,
            "step 0 refused but something was written"
        );
        assert!(
            before.len() < before2.len(),
            "control: the earlier listing was shorter"
        );
        // a missing soak file
        std::fs::remove_file(r.soak_path()).unwrap();
        std::fs::remove_file(r.spec_path("zetafish")).unwrap();
        assert!(go(&r, "zetafish", true).rows[0]
            .detail
            .contains("not found"));
    }

    #[test]
    fn the_soak_list_keeps_its_line_ending_and_counts_only_real_entries() {
        let d = tempdir().unwrap();
        let r = roots(&d);
        // CRLF file with no final newline, and the role only in a comment
        std::fs::write(r.soak_path(), "# zetafish soon\r\nfuel").unwrap();
        let rep = go(&r, "zetafish", true);
        assert!(!rep.failed(), "{}", rep.render(true));
        assert_eq!(
            std::fs::read_to_string(r.soak_path()).unwrap(),
            "# zetafish soon\r\nfuel\r\nzetafish\r\n"
        );
        // an unsafe line anywhere fails the run, as the weekly script would
        std::fs::write(r.soak_path(), "fuel\n..\\x\n").unwrap();
        std::fs::remove_file(r.spec_path("zetafish")).unwrap();
        std::fs::remove_file(r.mcp_path("zetafish")).unwrap();
        let rep = go(&r, "zetafish", true);
        assert!(
            rep.failed() && rep.rows[0].detail.contains("unsafe"),
            "{}",
            rep.render(true)
        );
        // listed twice: step 5 refuses to guess
        std::fs::write(r.soak_path(), "zetafish\nzetafish\n").unwrap();
        let rep = go(&r, "zetafish", true);
        assert!(
            rep.failed()
                && rep
                    .rows
                    .iter()
                    .any(|x| x.n == 5 && x.status == Status::Fail),
            "{}",
            rep.render(true)
        );
    }

    #[test]
    fn a_new_lanes_spec_is_the_synapse_only_end_state() {
        let d = tempfile::tempdir().unwrap();
        let r = roots(&d);
        let s = build_spec(&r, "zetafish", "zetafish", "sonnet", Timestamp::now()).unwrap();
        assert_eq!(
            crate::spec_channels::check_synapse_only(&s.launch_args),
            Ok(())
        );
        // control: lacking the config or the synapse channel, or carrying claude-peers, is refused
        for (drop, want) in [
            ("--mcp-config", "--mcp-config"),
            ("server:synapse", "server:synapse"),
        ] {
            let mut a = s.launch_args.clone();
            let i = a.iter().position(|x| x == drop).unwrap();
            a.remove(i);
            if drop == "--mcp-config" {
                a.remove(i); // its path
            }
            let e = crate::spec_channels::check_synapse_only(&a).unwrap_err();
            assert!(e.contains(want), "{drop}: {e}");
        }
        let mut with_peers = s.launch_args.clone();
        with_peers.push("server:claude-peers".into());
        let e = crate::spec_channels::check_synapse_only(&with_peers).unwrap_err();
        assert!(e.contains("server:claude-peers"), "{e}");
    }

    /// A `Vcs` that answers `local_state` only: what `worktree_problems` asks of git.
    struct LocalOnly {
        primary: remote::LocalState,
        worktree: remote::LocalState,
        primary_dir: PathBuf,
    }
    impl Vcs for LocalOnly {
        fn repo_state(&self, _: &str) -> Result<remote::RepoState, String> {
            unimplemented!()
        }
        fn create_public(&self, _: &str, _: &str) -> Result<(), String> {
            unimplemented!()
        }
        fn remote_head(&self, _: &str) -> Result<Option<String>, String> {
            unimplemented!()
        }
        fn remote_file(&self, _: &str, _: &str, _: &str) -> Result<Option<Vec<u8>>, String> {
            unimplemented!()
        }
        fn remote_paths(&self, _: &str, _: &str) -> Result<Vec<String>, String> {
            unimplemented!()
        }
        fn local_paths(&self, _: &Path) -> Result<Vec<String>, String> {
            unimplemented!()
        }
        fn clone_repo(&self, _: &str, _: &Path) -> Result<(), String> {
            unimplemented!()
        }
        fn local_state(&self, dir: &Path) -> Result<remote::LocalState, String> {
            Ok(if dir == self.primary_dir {
                self.primary.clone()
            } else {
                self.worktree.clone()
            })
        }
        fn commit_all(&self, _: &Path, _: &str) -> Result<String, String> {
            unimplemented!()
        }
        fn push_main(&self, _: &Path) -> Result<(), String> {
            unimplemented!()
        }
    }

    fn repo_at(origin: &str, head: Option<&str>, clean: bool) -> remote::LocalState {
        remote::LocalState::Repo {
            origin: origin.into(),
            head: head.map(String::from),
            clean,
        }
    }

    #[test]
    fn a_dirty_headless_or_foreign_worktree_is_a_problem_and_a_clean_sibling_is_not() {
        let d = tempdir().unwrap();
        let primary = d.path().join("proj").join("zetafish");
        std::fs::create_dir_all(primary.join(".git").join("worktrees").join("b")).unwrap();
        let wt = d.path().join("proj").join("zetafish-wt-b");
        std::fs::create_dir_all(&wt).unwrap();
        std::fs::write(
            wt.join(".git"),
            format!("gitdir: {}/.git/worktrees/b\n", fwd(&primary)),
        )
        .unwrap();
        let o = "https://github.com/ThinkersJournal/zetafish.git";
        let check = |worktree: remote::LocalState| {
            let v = LocalOnly {
                primary: repo_at(o, Some("abc"), true),
                worktree,
                primary_dir: primary.clone(),
            };
            worktree_problems(Some(&v), &primary, &wt)
        };
        assert_eq!(
            check(repo_at(o, Some("abc"), true)),
            Vec::<String>::new(),
            "control: clean, committed, same origin"
        );
        assert!(check(repo_at(o, Some("abc"), false))[0].contains("uncommitted changes"));
        assert!(check(repo_at(o, None, true))[0].contains("has no commit"));
        assert!(
            check(repo_at("https://github.com/x/y.git", Some("abc"), true))[0]
                .contains("has origin")
        );
        assert!(check(remote::LocalState::NotRepo)[0].contains("is not a git checkout"));
    }
}
