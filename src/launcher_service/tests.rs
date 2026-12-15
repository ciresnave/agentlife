// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;
use crate::identity::ProcessIdentity;
use crate::registry::{AgentId, AgentRecord, ClosedHow};
use lane_restart::spec;
use lane_state::timestamp::Timestamp;
use serde_json::json;

struct Nothing;
impl ProcessTable for Nothing {
    fn identity_of(&self, _: u32) -> Option<ProcessIdentity> {
        None
    }
}

// ---- refresh_sibling (O16, PM option B) ----
// A fake exe is a file whose text is `v=<version>`; the injected reader returns that version.

fn fake_version(p: &Path) -> Option<String> {
    std::fs::read_to_string(p)
        .ok()?
        .strip_prefix("v=")
        .map(|v| v.trim().to_string())
}

fn refresh_setup(src_v: &str, sib_v: &str) -> (tempfile::TempDir, PathBuf, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("hooks-lane-restart.exe");
    let sib = dir.path().join("lane-restart.exe");
    std::fs::write(&src, format!("v={src_v}")).unwrap();
    std::fs::write(&sib, format!("v={sib_v}")).unwrap();
    (dir, src, sib)
}

#[test]
fn a_stale_sibling_is_replaced_by_the_matching_build_and_the_old_one_is_kept() {
    let (dir, src, sib) = refresh_setup("0.30.81", "0.30.67");
    match refresh_sibling(&src, &sib, "0.30.81", &fake_version) {
        SiblingRefresh::Replaced { from, to, kept, .. } => {
            assert_eq!(from.as_deref(), Some("0.30.67"));
            assert_eq!(to, "0.30.81");
            assert_eq!(
                kept.unwrap(),
                dir.path().join("lane-restart.exe.bak-0.30.67")
            );
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(std::fs::read_to_string(&sib).unwrap(), "v=0.30.81");
    assert_eq!(
        std::fs::read_to_string(dir.path().join("lane-restart.exe.bak-0.30.67")).unwrap(),
        "v=0.30.67"
    );
}

#[test]
fn a_sibling_that_already_matches_is_not_touched() {
    let (dir, src, sib) = refresh_setup("0.30.81", "0.30.81");
    assert_eq!(
        refresh_sibling(&src, &sib, "0.30.81", &fake_version),
        SiblingRefresh::Same("0.30.81".into())
    );
    assert!(!dir.path().join("lane-restart.exe.bak-0.30.81").exists());
}

#[test]
fn a_source_that_is_not_the_launchers_version_is_never_copied() {
    let (_dir, src, sib) = refresh_setup("0.30.80", "0.30.67");
    match refresh_sibling(&src, &sib, "0.30.81", &fake_version) {
        SiblingRefresh::NotReplaced(why) => assert!(why.contains("not 0.30.81"), "{why}"),
        other => panic!("{other:?}"),
    }
    assert_eq!(std::fs::read_to_string(&sib).unwrap(), "v=0.30.67");
}

/// A file a live session holds open without delete sharing cannot be moved aside: that is reported,
/// not skipped silently, and the file is left as it was.
#[cfg(windows)]
#[test]
fn a_held_sibling_is_reported_and_left_alone() {
    use std::os::windows::fs::OpenOptionsExt;
    let (_dir, src, sib) = refresh_setup("0.30.81", "0.30.67");
    let _held = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&sib)
        .unwrap();
    // fake_version cannot read a file opened with no sharing, so say the version directly
    let version = |p: &Path| {
        if p == sib {
            Some("0.30.67".to_string())
        } else {
            fake_version(p)
        }
    };
    match refresh_sibling(&src, &sib, "0.30.81", &version) {
        SiblingRefresh::NotReplaced(why) => assert!(why.starts_with("held:"), "{why}"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_lane_restart_version_is_read_from_its_first_line_and_a_mismatch_is_a_warning() {
    let out = "lane-restart 0.30.67\nembedded approvals: none\n";
    assert_eq!(parse_lane_restart_version(out), Some("0.30.67"));
    for bad in ["", "agentlife 0.30.81", "lane-restart"] {
        assert_eq!(parse_lane_restart_version(bad), None, "{bad:?}");
    }
    let missing = lane_restart_version_line(Path::new("no-such-lane-restart.exe"), "0.30.81");
    assert!(missing.starts_with("WARNING: cannot read"), "{missing}");
}

/// The reboot case: the launcher's task starts at logon BEFORE synapsed's task, so for a while no
/// daemon answers. Waiting must start nothing. `synapsed-client`'s `spawn_daemon` always creates
/// `synapsed-start.err` in the home before it spawns, so that file (and any announce file) absent
/// after the wait is the observable "spawn_daemon was never called".
#[test]
fn waiting_for_a_daemon_that_is_not_up_never_starts_one() {
    let dir = tempfile::tempdir().unwrap();
    let mut seen = Vec::new();
    let up = wait_for_daemon(
        dir.path(),
        Some(3),
        std::time::Duration::from_millis(1),
        |n| seen.push(n),
    );
    assert!(!up);
    assert_eq!(seen, vec![0, 1, 2], "it waited and reported each poll");
    let left: Vec<_> = std::fs::read_dir(dir.path()).unwrap().collect();
    assert!(left.is_empty(), "nothing was created in the home: {left:?}");
}

#[test]
fn waiting_returns_at_once_when_a_daemon_is_listening() {
    let dir = tempfile::tempdir().unwrap();
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    std::fs::write(
        dir.path().join("synapsed.json"),
        format!(
            r#"{{"addr":"{}","instance_id":"x","pid":1}}"#,
            l.local_addr().unwrap()
        ),
    )
    .unwrap();
    let mut calls = 0;
    assert!(wait_for_daemon(
        dir.path(),
        Some(3),
        std::time::Duration::from_millis(1),
        |_| calls += 1
    ));
    assert_eq!(calls, 0);
}

#[test]
fn the_announce_address_is_read_and_anything_else_is_none() {
    let ok = r#"{"addr":"127.0.0.1:9123","instance_id":"x","pid":7}"#;
    assert_eq!(announce_addr(ok), Some("127.0.0.1:9123".parse().unwrap()));
    for bad in [
        "",
        "not json",
        r#"{"pid":7}"#,
        r#"{"addr":5}"#,
        r#"{"addr":"nope"}"#,
    ] {
        assert_eq!(announce_addr(bad), None, "{bad}");
    }
}

#[test]
fn a_home_with_no_announce_file_has_no_daemon_to_find() {
    let dir = tempfile::tempdir().unwrap();
    assert!(!daemon_listening(dir.path()));
}

#[test]
fn a_listener_at_the_announced_address_is_found_and_a_closed_port_is_not() {
    // A port just closed can still answer: tests in this process bind port 0 and spawn children
    // in parallel, so another may be handed the number, or a forked child may hold the socket
    // until its exec. So the closed half passes on any of several fresh ports; a probe that
    // always says "listening" still fails all of them.
    let dir = tempfile::tempdir().unwrap();
    let closed_was_seen = (0..20).any(|_| {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = l.local_addr().unwrap();
        std::fs::write(
            dir.path().join("synapsed.json"),
            format!(r#"{{"addr":"{addr}","instance_id":"x","pid":1}}"#),
        )
        .unwrap();
        assert!(daemon_listening(dir.path()), "control: a live listener");
        drop(l);
        !daemon_listening(dir.path())
    });
    assert!(closed_was_seen, "the same address, closed, in 20 tries");
}

// ---- the wire shapes, read from Synapse's own tests (`crates/synapsed/tests/launch.rs`) ----

#[test]
fn a_real_signal_entry_is_read_with_its_string_epoch() {
    let reply = json!({"roles": [{
        "role": "alpha", "signal_id": "alpha:alpha@acct", "epoch": "e-77",
        "attempt": 2, "count": 3, "oldest_enqueued_at": "2026-10-15T00:00:00Z"
    }]});
    let (s, skipped) = parse_signals(&reply);
    assert_eq!(skipped, 0);
    assert_eq!(
        s,
        vec![Signal {
            role: "alpha".into(),
            signal_id: "alpha:alpha@acct".into(),
            attempt: 2,
            epoch: "e-77".into(),
        }]
    );
}

#[test]
fn an_entry_that_cannot_be_answered_is_counted_not_guessed() {
    let reply = json!({"roles": [
        {"role": "alpha", "attempt": 1, "epoch": "e"},
        {"role": "beta", "signal_id": "beta:x", "attempt": 1, "epoch": "e"}
    ]});
    let (s, skipped) = parse_signals(&reply);
    assert_eq!((s.len(), skipped), (1, 1));
    assert_eq!(s[0].role, "beta");
    // A reply with no `roles` array at all is one unreadable item, not an empty queue.
    assert_eq!(parse_signals(&json!({})).1, 1);
}

#[test]
fn only_online_roles_are_taken_from_the_list_and_the_account_is_stripped() {
    let reply = json!({"roles": [
        {"global_id": "alpha@acct", "online": true},
        {"global_id": "beta@acct", "online": false},
        {"global_id": "gamma@acct", "online": null},
        {"online": true}
    ]});
    let on = parse_online(&reply);
    assert_eq!(on.into_iter().collect::<Vec<_>>(), ["alpha"]);
}

#[test]
fn daemon_refusals_map_to_what_the_cycle_acts_on() {
    use synapsed_client::MailError as M;
    let api = |k: &str| M::Api {
        kind: k.into(),
        message: "m".into(),
        current: None,
    };
    assert!(matches!(
        map_error(api("forbidden")),
        SourceError::Unauthorized(_)
    ));
    assert!(matches!(
        map_error(api("unauthorized")),
        SourceError::Unauthorized(_)
    ));
    assert!(matches!(
        map_error(api("superseded")),
        SourceError::Unauthorized(_)
    ));
    assert_eq!(map_error(api("stale_signal")), SourceError::Stale);
    assert!(matches!(
        map_error(api("malformed")),
        SourceError::Unavailable(_)
    ));
    assert!(matches!(
        map_error(M::Transport("x".into())),
        SourceError::Unavailable(_)
    ));
}

// ---- the directory ----

fn record(role: &str, intent: Intent) -> AgentRecord {
    let mut r = AgentRecord::new(
        AgentId::generate(),
        format!("C:/Projects/{role}"),
        Timestamp::now(),
    );
    r.role = Some(role.into());
    r.intent = intent;
    r
}

fn spec_in(dir: &Path, role: &str, state: spec::SpecState) {
    spec_in_kind(dir, role, state, None);
}

fn spec_in_kind(dir: &Path, role: &str, state: spec::SpecState, kind: Option<spec::StopKind>) {
    let s = spec::SpecFile {
        schema: spec::SCHEMA,
        role: lane_state::role::Role::new(role).unwrap(),
        name: lane_state::role::Role::new(role).unwrap(),
        cwd: format!("C:/Projects/{role}"),
        model: "sonnet".into(),
        permission_mode: None,
        remote_control: false,
        launch_args: vec![],
        handoff_path: None,
        handoff_mtime: None,
        state,
        written_at: lane_state::timestamp::Timestamp::now(),
        written_by: "test".into(),
        stopped_session_id: None,
        stopped_pid_start_secs: None,
        stop_reason: None,
        stop_kind: kind,
        stop_mac: None,
        tool_version: "test".into(),
        launch: None,
        wsl: None,
    };
    spec::write_atomic(dir, &s).unwrap();
}

#[test]
fn the_launcher_rule_reads_registry_intent_and_spec_state_together() {
    let reg_dir = tempfile::tempdir().unwrap();
    let state = tempfile::tempdir().unwrap();
    let reg = Registry::new(reg_dir.path());
    let closed = Intent::Closed {
        how: ClosedHow::Parked,
        by: "test".into(),
        at: Timestamp::now(),
    };
    for (role, intent) in [
        ("wanted", Intent::Wanted),
        ("lazy", Intent::Lazy),
        ("parked", closed),
        ("stopped", Intent::Wanted),
        ("lazy-stopped", Intent::Lazy),
    ] {
        reg.create(&record(role, intent)).unwrap();
    }
    spec_in(state.path(), "wanted", spec::SpecState::Running);
    spec_in(state.path(), "stopped", spec::SpecState::Suspended);
    spec_in(state.path(), "lazy-stopped", spec::SpecState::Stopping);
    let table = Nothing;
    let dir = RegistryDirectory {
        registry: &reg,
        lane_state_dir: state.path(),
        table: &table,
        wake_enabled: std::cell::Cell::new(false),
    };
    assert_eq!(dir.lane("wanted"), Lane::Launchable);
    assert_eq!(
        dir.lane("lazy"),
        Lane::Launchable,
        "no spec at all is launchable"
    );
    assert_eq!(dir.lane("parked"), Lane::ClosedOnPurpose);
    assert_eq!(dir.lane("stopped"), Lane::ClosedOnPurpose);
    assert_eq!(
        dir.lane("lazy-stopped"),
        Lane::ClosedOnPurpose,
        "a lazy intent does not override a spec that records a stop"
    );
    assert_eq!(dir.lane("ghost"), Lane::Unknown);
    assert!(!dir.granted("wanted"), "no grant exists until M5");
    assert!(!dir.running("wanted"), "nothing in the table");
}

#[test]
fn an_unreadable_registry_launches_nothing() {
    let state = tempfile::tempdir().unwrap();
    let missing = state.path().join("no-such-dir").join("agents");
    let reg = Registry::new(missing);
    let table = Nothing;
    let dir = RegistryDirectory {
        registry: &reg,
        lane_state_dir: state.path(),
        table: &table,
        wake_enabled: std::cell::Cell::new(false),
    };
    assert_ne!(dir.lane("wanted"), Lane::Launchable);
}

#[test]
fn the_notifier_only_mechanism_never_reports_a_start() {
    let m = NoMechanism.start("alpha", launcher::MODEL, "alpha:x");
    assert!(matches!(m, MechResult::Failed(_)));
    assert_eq!(
        launcher::map_mechanism(&m),
        (Outcome::Failed, "spawn-failed")
    );
}

#[test]
fn start_json_maps_to_the_eight_results() {
    let j = |o: &str, r: &str| format!(r#"{{"role":"a","outcome":"{o}","reason":"{r}"}}"#);
    assert_eq!(
        map_start_json(&j("started", "started")),
        MechResult::Started
    );
    assert_eq!(
        map_start_json(&j("started", "awaiting-dialog")),
        MechResult::AwaitingDialog
    );
    assert_eq!(
        map_start_json(&j("already-running", "start-lock-held")),
        MechResult::AlreadyRunning
    );
    assert_eq!(
        start_detail(r#"{"role":"a","outcome":"failed","reason":"held-for-memory","detail":"held for memory: 3.1 GB free, floor 8 GB"}"#)
            .as_deref(),
        Some("held for memory: 3.1 GB free, floor 8 GB")
    );
    assert_eq!(start_detail(&j("started", "started")), None);
    assert_eq!(
        map_start_json(&j("failed", "held-for-memory")),
        MechResult::HeldForMemory
    );
    assert_eq!(
        map_start_json(&j("failed", "lock-held")),
        MechResult::LockHeld
    );
    assert_eq!(
        map_start_json(&j("refused", "invalid-role")),
        MechResult::InvalidArgument
    );
    assert_eq!(
        map_start_json(&j("refused", "model-not-pinned")),
        MechResult::Failed("model-not-pinned".into())
    );
    assert_eq!(
        map_start_json("not json"),
        MechResult::Failed("unparsable-output".into())
    );
    assert_eq!(
        map_start_json(r#"{"outcome":"started"}"#),
        MechResult::Started,
        "a started line is a start whatever the reason"
    );
    assert_eq!(
        map_start_json("{}"),
        MechResult::Failed("unparsable-output".into())
    );
}

#[test]
fn a_missing_executable_is_a_failure_not_a_start() {
    let m = LaneRestartMechanism {
        exe: PathBuf::from("definitely-not-a-real-lane-restart"),
        timeout: std::time::Duration::from_secs(1),
    };
    assert_eq!(
        m.start("alpha", launcher::MODEL, "alpha:x"),
        MechResult::Failed("spawn-failed".into())
    );
}

// ---- identity ----

#[test]
fn a_second_instance_cannot_take_the_lock_and_the_first_can_after_release() {
    let d = tempfile::tempdir().unwrap();
    let first = take_instance_lock(d.path()).unwrap();
    assert!(first.is_some());
    assert!(take_instance_lock(d.path()).unwrap().is_none());
    drop(first);
    assert!(take_instance_lock(d.path()).unwrap().is_some());
}

#[test]
fn the_caller_record_is_removed_only_while_it_still_names_this_process() {
    let d = tempfile::tempdir().unwrap();
    let mine = LauncherRecord {
        role: LAUNCHER_ROLE.into(),
        pid: 4242,
        pid_start_secs: 1000,
    };
    write_caller_record(d.path(), &mine).unwrap();
    let path = d.path().join("agentlife-launcher.launcher-caller");
    assert!(path.exists());

    // A successor wrote its own record: ours must not delete it.
    let successor = LauncherRecord {
        pid: 9999,
        pid_start_secs: 2000,
        ..LauncherRecord {
            role: LAUNCHER_ROLE.into(),
            pid: 0,
            pid_start_secs: 0,
        }
    };
    write_caller_record(d.path(), &successor).unwrap();
    assert!(!remove_caller_record(d.path(), &mine));
    assert!(path.exists(), "the successor's record survives");

    assert!(remove_caller_record(d.path(), &successor));
    assert!(!path.exists());
    // Removing what is not there is not an error and removes nothing.
    assert!(!remove_caller_record(d.path(), &successor));
}

#[test]
fn the_record_lane_restart_reads_is_the_one_written_here() {
    // The file name and fields are lane-restart's own types, so a rename there breaks this build;
    // this pins the on-disk name that `launcher_caller` looks for.
    assert_eq!(
        launcher_record_name(LAUNCHER_ROLE),
        "agentlife-launcher.launcher-caller"
    );
    let rec = own_record().expect("this process has a start time");
    assert_eq!(rec.pid, std::process::id());
    assert_eq!(rec.role, LAUNCHER_ROLE);
}

// ---- review of #98 ----

#[test]
fn an_entry_without_an_epoch_is_skipped_not_answered_with_a_blank_one() {
    let reply = json!({"roles": [
        {"role": "alpha", "signal_id": "alpha:x", "attempt": 1}
    ]});
    let (s, skipped) = parse_signals(&reply);
    assert_eq!((s.len(), skipped), (0, 1));
}

fn dir_over<'a>(reg: &'a Registry, state: &'a Path, table: &'a Nothing) -> RegistryDirectory<'a> {
    RegistryDirectory {
        registry: reg,
        lane_state_dir: state,
        table,
        wake_enabled: std::cell::Cell::new(false),
    }
}

#[test]
fn a_spec_that_exists_but_cannot_be_used_fails_closed_and_an_absent_one_does_not() {
    let reg_dir = tempfile::tempdir().unwrap();
    let state = tempfile::tempdir().unwrap();
    let reg = Registry::new(reg_dir.path());
    for role in ["absent", "corrupt", "other"] {
        reg.create(&record(role, Intent::Wanted)).unwrap();
    }
    std::fs::write(state.path().join("corrupt.launch.json"), "{ not json").unwrap();
    // a spec that is well formed but belongs to another role
    spec_in(state.path(), "someone-else", spec::SpecState::Running);
    std::fs::rename(
        state.path().join("someone-else.launch.json"),
        state.path().join("other.launch.json"),
    )
    .unwrap();
    let table = Nothing;
    let dir = dir_over(&reg, state.path(), &table);
    assert_eq!(
        dir.lane("absent"),
        Lane::Launchable,
        "no spec: the registry decides"
    );
    assert_eq!(dir.lane("corrupt"), Lane::ClosedOnPurpose);
    assert_eq!(dir.lane("other"), Lane::ClosedOnPurpose);
}

#[test]
fn the_current_record_decides_intent_not_an_older_parked_one() {
    let reg_dir = tempfile::tempdir().unwrap();
    let state = tempfile::tempdir().unwrap();
    let reg = Registry::new(reg_dir.path());
    let closed = || Intent::Closed {
        how: ClosedHow::Parked,
        by: "test".into(),
        at: Timestamp::now(),
    };
    let long_ago = Timestamp::now().plus_secs(-259200);
    // an old parked agent, then a newer wanted one: the role is wanted
    let mut old = record("revived", closed());
    old.first_seen = long_ago;
    reg.create(&old).unwrap();
    reg.create(&record("revived", Intent::Wanted)).unwrap();
    // an old wanted agent, then a newer parked one: the role is closed
    let mut old = record("retired", Intent::Wanted);
    old.first_seen = long_ago;
    reg.create(&old).unwrap();
    reg.create(&record("retired", closed())).unwrap();
    let table = Nothing;
    let dir = dir_over(&reg, state.path(), &table);
    assert_eq!(dir.lane("revived"), Lane::Launchable);
    assert_eq!(dir.lane("retired"), Lane::ClosedOnPurpose);
}

// Synapse's daemon accepts exactly these four outcome strings on /v1/launch-result (its
// `Outcome::parse`; PM/Synapse lane 2026-10-16). Anything else is a 400, so each of ours must be one.
#[test]
fn every_outcome_we_post_is_one_of_the_four_the_daemon_accepts() {
    const ACCEPTED: [&str; 4] = ["started", "already-running", "refused", "failed"];
    let all = [
        Outcome::Started,
        Outcome::AlreadyRunning,
        Outcome::Refused,
        Outcome::Failed,
    ];
    let wire: Vec<&str> = all.into_iter().map(outcome_wire).collect();
    for w in &wire {
        assert!(ACCEPTED.contains(w), "{w} is not accepted by Synapse");
    }
    // each outcome posts its own string, so a swap of two accepted strings is caught
    assert_eq!(wire, ["started", "already-running", "refused", "failed"]);
    // and all four are reachable, so none is silently merged into another
    let mut sorted = wire.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), 4);
}

// ---- the notify path (M8) ----

#[test]
fn the_send_body_is_what_synapsectl_send_builds() {
    let b = send_body("pm", "m-1", "hi ✓");
    assert_eq!(b["to"], "pm");
    assert_eq!(b["message_id"], "m-1");
    // Standard base64 of the UTF-8 bytes, not the text.
    assert_eq!(b["body_b64"], "aGkg4pyT");
    assert_eq!(b.as_object().unwrap().len(), 3);
}

#[test]
fn the_notify_transport_is_the_broker_unless_the_config_says_synapse() {
    use lane_restart::notify::Transport;
    assert_eq!(notify_transport(None), Transport::Broker);
    let home = tempfile::tempdir().unwrap();
    assert_eq!(
        notify_transport(Some(home.path())),
        Transport::Broker,
        "no file"
    );
    let path = lane_restart::approvals::config_path(home.path());
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let write = |extra: &str| {
        std::fs::write(
            &path,
            format!(r#"{{"approvals": {{"repo": "a/b", "path": "p"}}{extra}}}"#),
        )
        .unwrap()
    };
    write("");
    assert_eq!(notify_transport(Some(home.path())), Transport::Broker);
    write(r#", "notify_transport": "synapse""#);
    assert_eq!(notify_transport(Some(home.path())), Transport::Synapse);
    write(r#", "notify_transport": "carrier-pigeon""#);
    assert_eq!(
        notify_transport(Some(home.path())),
        Transport::Broker,
        "invalid falls back"
    );
}

#[test]
fn a_bare_role_is_addressed_as_role_at_account() {
    assert_eq!(qualify("pm", "scratch"), "pm@scratch");
    assert_eq!(qualify("pm@other", "scratch"), "pm@other");
}

// ---- the implied grant (board 216, docs/M5-WAKE-DESIGN.md slice 1) ----

use spec::{SpecState, StopKind};

/// Seven lanes, one per way a lane can have ended, all with a `wanted` registry record except
/// `exited-soft`, whose registry intent is what `agentlife stop --soft` leaves: `Closed{exited}`.
fn grant_fixture(reg: &Registry, state: &Path) {
    let exited = Intent::Closed {
        how: ClosedHow::Exited,
        by: "test".into(),
        at: Timestamp::now(),
    };
    for (role, intent, st, kind) in [
        (
            "soft",
            Intent::Wanted,
            SpecState::Suspended,
            Some(StopKind::Soft),
        ),
        (
            "soft-stopping",
            Intent::Wanted,
            SpecState::Stopping,
            Some(StopKind::Soft),
        ),
        (
            "hard",
            Intent::Wanted,
            SpecState::Suspended,
            Some(StopKind::Hard),
        ),
        ("unclassified", Intent::Wanted, SpecState::Suspended, None),
        ("crashed", Intent::Wanted, SpecState::Crashed, None),
        (
            "exited-soft",
            exited.clone(),
            SpecState::Suspended,
            Some(StopKind::Soft),
        ),
        // a parked lane whose suspend write failed leaves an earlier `running` spec behind
        ("parked-running", exited, SpecState::Running, None),
    ] {
        reg.create(&record(role, intent)).unwrap();
        spec_in_kind(state, role, st, kind);
    }
    reg.create(&record("no-spec", Intent::Wanted)).unwrap();
    reg.create(&record("corrupt", Intent::Wanted)).unwrap();
    std::fs::write(state.join("corrupt.launch.json"), "{ not json").unwrap();
}

#[test]
fn with_the_wake_path_off_nothing_is_granted_and_a_soft_stop_stays_closed() {
    let (reg_dir, state) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let reg = Registry::new(reg_dir.path());
    grant_fixture(&reg, state.path());
    let table = Nothing;
    let dir = dir_over(&reg, state.path(), &table);
    for role in [
        "soft",
        "soft-stopping",
        "crashed",
        "exited-soft",
        "hard",
        "no-spec",
    ] {
        assert!(
            !dir.granted(role),
            "{role}: nothing is granted while lazy is off"
        );
    }
    for role in [
        "soft",
        "soft-stopping",
        "hard",
        "unclassified",
        "exited-soft",
    ] {
        assert_eq!(
            dir.lane(role),
            Lane::ClosedOnPurpose,
            "{role}: as before 216"
        );
    }
    assert_eq!(dir.lane("crashed"), Lane::Launchable);
}

#[test]
fn with_the_wake_path_on_a_soft_stop_and_a_crash_are_granted_and_nothing_else_is() {
    let (reg_dir, state) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let reg = Registry::new(reg_dir.path());
    grant_fixture(&reg, state.path());
    let table = Nothing;
    let dir = dir_over(&reg, state.path(), &table);
    dir.wake_enabled.set(true);
    // (role, granted, lane)
    for (role, granted, lane) in [
        ("soft", true, Lane::Launchable),
        ("soft-stopping", true, Lane::Launchable),
        ("crashed", true, Lane::Launchable),
        // `agentlife stop --soft`: registry says exited, the spec (the authority) says soft
        ("exited-soft", true, Lane::Launchable),
        ("hard", false, Lane::ClosedOnPurpose),
        ("unclassified", false, Lane::ClosedOnPurpose),
        // a closed registry intent is not overridden by a spec that merely says `running`
        ("parked-running", false, Lane::ClosedOnPurpose),
        ("corrupt", false, Lane::ClosedOnPurpose),
        ("no-spec", false, Lane::Launchable),
        ("ghost", false, Lane::Unknown),
    ] {
        assert_eq!(dir.granted(role), granted, "granted({role})");
        assert_eq!(dir.lane(role), lane, "lane({role})");
    }
}

#[test]
fn a_spec_alone_makes_a_registry_less_lane_known_only_with_the_wake_path_on() {
    let (reg_dir, state) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let reg = Registry::new(reg_dir.path());
    // no registry record for any of these
    for (role, st, kind) in [
        ("soft", SpecState::Suspended, Some(StopKind::Soft)),
        ("crashed", SpecState::Crashed, None),
        ("hard", SpecState::Suspended, Some(StopKind::Hard)),
        ("unclassified", SpecState::Suspended, None),
    ] {
        spec_in_kind(state.path(), role, st, kind);
    }
    std::fs::write(state.path().join("corrupt.launch.json"), "{ not json").unwrap();
    let table = Nothing;
    let off = dir_over(&reg, state.path(), &table);
    let on = dir_over(&reg, state.path(), &table);
    on.wake_enabled.set(true);
    for (role, with_wake) in [
        ("soft", Lane::Launchable),
        ("crashed", Lane::Launchable),
        ("hard", Lane::Unknown),
        ("unclassified", Lane::Unknown),
        ("corrupt", Lane::Unknown),
        ("ghost", Lane::Unknown),
    ] {
        assert_eq!(off.lane(role), Lane::Unknown, "off: {role}");
        assert!(!off.granted(role), "off: granted({role})");
        assert_eq!(on.lane(role), with_wake, "on: {role}");
        assert_eq!(
            on.granted(role),
            with_wake == Lane::Launchable,
            "on: granted({role})"
        );
    }
}

#[test]
fn a_hand_made_soft_stop_is_not_granted_and_a_signed_one_is() {
    let (reg_dir, state) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let reg = Registry::new(reg_dir.path());
    let table = Nothing;
    let dir = dir_over(&reg, state.path(), &table);
    dir.wake_enabled.set(true);
    // a real soft stop (signed by `write_atomic`) and a hard stop edited to read `soft`
    for role in ["signed", "forged"] {
        reg.create(&record(role, Intent::Wanted)).unwrap();
    }
    spec_in_kind(
        state.path(),
        "signed",
        SpecState::Suspended,
        Some(StopKind::Soft),
    );
    spec_in_kind(
        state.path(),
        "forged",
        SpecState::Suspended,
        Some(StopKind::Hard),
    );
    let p = state.path().join("forged.launch.json");
    let text = std::fs::read_to_string(&p).unwrap();
    assert!(text.contains("\"hard\""), "control: the anchor is present");
    std::fs::write(&p, text.replace("\"hard\"", "\"soft\"")).unwrap();
    assert!(
        dir.granted("signed"),
        "control: a genuine soft stop is granted"
    );
    assert!(!dir.granted("forged"), "an edited-to-soft stop is not");
    assert_eq!(dir.lane("forged"), Lane::ClosedOnPurpose);
}

#[test]
fn rule_seven_and_lane_restart_start_read_one_predicate() {
    // The directory must agree with `launcher_may_start` for every (state, kind) pair.
    let (reg_dir, state) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let reg = Registry::new(reg_dir.path());
    let table = Nothing;
    let dir = dir_over(&reg, state.path(), &table);
    dir.wake_enabled.set(true);
    let mut n = 0;
    for st in [
        SpecState::Running,
        SpecState::Crashed,
        SpecState::Suspended,
        SpecState::Stopping,
        SpecState::FailedRelaunch,
    ] {
        for kind in [None, Some(StopKind::Soft), Some(StopKind::Hard)] {
            let role = format!("r{n}");
            n += 1;
            reg.create(&record(&role, Intent::Wanted)).unwrap();
            spec_in_kind(state.path(), &role, st, kind);
            let s = spec::read(state.path(), &role).unwrap();
            assert_eq!(
                dir.granted(&role),
                lane_restart::start::launcher_may_start(&s).is_ok(),
                "{st:?} {kind:?}"
            );
        }
    }
    assert_eq!(n, 15, "control: every pair was visited");
}

#[test]
fn the_sender_allowlist_flag_is_read_from_stats_and_anything_else_is_not_a_yes() {
    // The shape synapsed rc.178 sends (`crates/synapsed/src/lib.rs`, `stats`).
    let set = json!({"scope": "process", "since": "t", "launch_senders_set": true, "roles": []});
    let unset = json!({"scope": "process", "since": "t", "launch_senders_set": false, "roles": []});
    assert_eq!(parse_senders_set(&set), Some(true));
    assert_eq!(parse_senders_set(&unset), Some(false));
    // An older daemon has no such field; a string is not a boolean.
    assert_eq!(
        parse_senders_set(&json!({"scope": "process", "roles": []})),
        None
    );
    assert_eq!(
        parse_senders_set(&json!({"launch_senders_set": "true"})),
        None
    );
    assert_eq!(parse_senders_set(&json!(null)), None);
}

#[test]
fn a_role_only_home_gives_its_account_from_the_name_file() {
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(home.path().join("account")).unwrap();
    std::fs::write(
        home.path().join("account").join("name"),
        "acct
",
    )
    .unwrap();
    assert_eq!(account_of(home.path()).as_deref(), Ok("acct"));
}

#[test]
fn a_home_with_no_account_at_all_is_still_refused() {
    let home = tempfile::tempdir().unwrap();
    assert!(account_of(home.path()).is_err());
    std::fs::create_dir_all(home.path().join("account")).unwrap();
    std::fs::write(
        home.path().join("account").join("name"),
        "  
",
    )
    .unwrap();
    assert!(
        account_of(home.path()).is_err(),
        "an empty name is no account"
    );
    for bad in ["a@b", "a b", "a/b", r"a\b", "a\tb"] {
        std::fs::write(home.path().join("account").join("name"), bad).unwrap();
        assert!(
            account_of(home.path()).is_err(),
            "{bad:?} is not an account name"
        );
    }
}

// The wake switch is re-read every cycle: turning it off again refuses a soft-stopped lane at once, and the
// switched mechanism spawns nothing while it is off (a missing `lane-restart` shows when it is on).
#[test]
fn the_wake_switch_can_be_turned_off_again_and_the_switched_mechanism_obeys_it() {
    use launcher::{MechResult, Mechanism};
    let (reg_dir, state) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let reg = Registry::new(reg_dir.path());
    spec_in_kind(
        state.path(),
        "soft",
        SpecState::Suspended,
        Some(StopKind::Soft),
    );
    let table = Nothing;
    let dir = dir_over(&reg, state.path(), &table);
    assert_eq!(dir.lane("soft"), Lane::Unknown, "off at the start");
    dir.wake_enabled.set(true);
    assert_eq!(dir.lane("soft"), Lane::Launchable, "on");
    assert!(dir.granted("soft"));
    dir.wake_enabled.set(false);
    assert_eq!(
        dir.lane("soft"),
        Lane::Unknown,
        "off again, no restart needed"
    );
    assert!(!dir.granted("soft"));

    let mech = SwitchedMechanism {
        inner: LaneRestartMechanism {
            exe: state.path().join("no-such-lane-restart.exe"),
            timeout: std::time::Duration::from_secs(1),
        },
        wake: &dir.wake_enabled,
    };
    assert_eq!(
        mech.start("soft", "sonnet", "soft:1"),
        MechResult::Failed("wake-off".into())
    );
    dir.wake_enabled.set(true);
    assert_eq!(
        mech.start("soft", "sonnet", "soft:1"),
        MechResult::Failed("spawn-failed".into()),
        "on: it tried the (missing) lane-restart"
    );
}

// docs/LAUNCHER-CAP-DESIGN.md B: the cap mail goes to the role's cluster PM, read from the portfolio's
// LANE-REPORTING.md table; a role not in it goes to pm-platform and the mail says so.
const REPORTING: &str = "| Cluster PM | Lanes |
|---|---|
| `pm-kernels` (compute stack) | unpopped, baracuda, kiss |
| `pm-ants` (developer-facing) | commy, agent-loop, httpant |
| `pm-platform` (identity and platform) | auth-framework (primary; sub-lanes -ac, -keys), synapse, agentlife |
| `pm-web` (web applications) | humboldt, thinkersfoundation |
| `pm` (directly) | `pm-assist` and the four cluster PMs |
";

#[test]
fn a_role_is_found_under_its_cluster_pm() {
    assert_eq!(
        cluster_pm_of("kiss", REPORTING).as_deref(),
        Some("pm-kernels")
    );
    assert_eq!(
        cluster_pm_of("httpant", REPORTING).as_deref(),
        Some("pm-ants")
    );
    assert_eq!(
        cluster_pm_of("humboldt", REPORTING).as_deref(),
        Some("pm-web")
    );
    assert_eq!(
        cluster_pm_of("agentlife", REPORTING).as_deref(),
        Some("pm-platform")
    );
}

#[test]
fn a_role_followed_by_a_parenthetical_is_still_found() {
    assert_eq!(
        cluster_pm_of("auth-framework", REPORTING).as_deref(),
        Some("pm-platform")
    );
}

#[test]
fn a_role_not_in_the_table_or_a_sub_string_of_one_is_not_found() {
    assert_eq!(cluster_pm_of("ghost", REPORTING), None);
    assert_eq!(cluster_pm_of("kis", REPORTING), None, "whole names only");
    assert_eq!(
        cluster_pm_of("pm", REPORTING),
        None,
        "the header's own cells are not lanes"
    );
}

#[test]
fn an_unresolved_cluster_pm_falls_back_to_pm_platform_and_says_so() {
    let (to, text) = cap_mail_target("ghost", "[FINDING] x", Some(REPORTING));
    assert_eq!(to, CAP_FALLBACK_ROLE);
    assert!(text.contains("cluster PM not resolved"), "{text}");
    let (to, text) = cap_mail_target("kiss", "[FINDING] x", Some(REPORTING));
    assert_eq!(to, "pm-kernels");
    assert!(!text.contains("not resolved"), "{text}");
    let (to, _) = cap_mail_target("kiss", "[FINDING] x", None);
    assert_eq!(to, CAP_FALLBACK_ROLE, "no table at all");
}

#[test]
fn a_start_notice_is_read_from_the_json_line_and_absent_means_none() {
    let with = r#"{"role":"a","outcome":"started","reason":"started","notice":"NOTICE: your Synapse channel may not connect (x)"}"#;
    assert_eq!(
        start_notice(with).as_deref(),
        Some("NOTICE: your Synapse channel may not connect (x)")
    );
    assert_eq!(
        start_notice(r#"{"role":"a","outcome":"started","reason":"started"}"#),
        None
    );
    assert_eq!(start_notice("not json"), None);
}

#[test]
fn the_start_reason_says_whether_mail_or_a_wake_time_started_the_lane() {
    let w = |s| start_reason("agentlife", s);
    assert_eq!(w("agentlife:wake-20261214T071500Z"), "wake-at time reached");
    assert_eq!(w("agentlife:2026-11-14T00:20:03.537553Z"), "wake on mail");
    // another role's wake id is not this role's wake
    assert_eq!(w("fuel:wake-20261214T071500Z"), "wake on mail");
}
