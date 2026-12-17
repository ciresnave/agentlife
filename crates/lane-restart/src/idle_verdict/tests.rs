use super::*;

fn ts(s: &str) -> Timestamp {
    s.parse().unwrap()
}

fn base<'a>(handoff: Option<&'a str>) -> Inputs<'a> {
    Inputs {
        quiet_secs: 2 * 3600,
        build_child: Ok(false),
        handoff,
        audit_age_secs: None,
    }
}

fn class(i: &Inputs) -> Class {
    classify(i, "lane", &Config::default()).class
}

#[test]
fn a_quiet_lane_with_nothing_to_do_is_idle() {
    let v = classify(
        &base(Some("# H\nnothing here\n")),
        "lane",
        &Config::default(),
    );
    assert_eq!(v.class, Class::Idle);
    assert!(v.blockers.is_empty());
    assert!(!v.stale);
}

#[test]
fn quiet_under_the_threshold_is_active_and_the_threshold_is_exact() {
    let mut i = base(None);
    i.quiet_secs = IDLE_QUIET_SECS - 1;
    assert_eq!(class(&i), Class::Active);
    i.quiet_secs = IDLE_QUIET_SECS;
    assert_eq!(class(&i), Class::Idle);
}

#[test]
fn a_build_child_or_an_unreadable_process_table_is_active() {
    let mut i = base(None);
    i.build_child = Ok(true);
    assert_eq!(class(&i), Class::Active);
    i.build_child = Err("denied".into());
    let v = classify(&i, "lane", &Config::default());
    assert_eq!(v.class, Class::Active);
    assert_eq!(v.blockers, vec!["build-child-unknown"]);
}

#[test]
fn a_held_task_or_an_open_pr_in_the_handoff_is_active() {
    assert_eq!(class(&base(Some("TASK: ship the thing"))), Class::Active);
    assert_eq!(
        class(&base(Some("PR #12 open, awaiting the gate"))),
        Class::Active
    );
    assert_eq!(class(&base(Some("[READY] sent for #12"))), Class::Active);
}

#[test]
fn finished_and_negated_claims_do_not_block() {
    for t in [
        "#332 merged; worktree removed",
        "#12 closed, declined",
        "no TASK held",
        "TASK: none",
        "ASKED about tasks and subtasks",
        "see issue 284 open",
    ] {
        assert_eq!(class(&base(Some(t))), Class::Idle, "{t}");
    }
}

#[test]
fn a_named_wait_is_waiting_with_its_wake_time_even_beside_an_open_pr() {
    let h = "PR #12 open\nWAIT: gate | check: gh pr view 12 | wake: 2026-12-30T12:00:00Z\n";
    let v = classify(&base(Some(h)), "lane", &Config::default());
    assert_eq!(v.class, Class::Waiting);
    assert_eq!(
        v.next_wake.as_deref(),
        Some(ts("2026-12-30T12:00:00Z").to_rfc3339().as_str())
    );
}

#[test]
fn the_soonest_of_several_waits_is_named() {
    let h = "WAIT: a | check: x | wake: 2026-12-30T12:00:00Z\nWAIT: b | check: y | wake: 2026-12-18T01:00:00Z\n";
    let v = classify(&base(Some(h)), "lane", &Config::default());
    assert_eq!(
        v.next_wake.unwrap(),
        ts("2026-12-18T01:00:00Z").to_rfc3339()
    );
}

#[test]
fn a_working_lane_with_a_wait_is_still_active() {
    let mut i = base(Some("WAIT: a | check: x | wake: 2026-12-30T12:00:00Z"));
    i.quiet_secs = 60;
    assert_eq!(class(&i), Class::Active);
    i.quiet_secs = 7200;
    i.build_child = Ok(true);
    assert_eq!(class(&i), Class::Active);
}

#[test]
fn a_malformed_wait_is_not_idle() {
    let v = classify(&base(Some("WAIT: broken")), "lane", &Config::default());
    assert_eq!(v.class, Class::Active);
    assert_eq!(v.blockers, vec!["malformed-wait"]);
}

#[test]
fn a_recent_no_work_audit_blocks_idle_and_an_old_one_does_not() {
    let mut i = base(None);
    i.audit_age_secs = Some(AUDIT_SECS - 1);
    assert_eq!(class(&i), Class::Active);
    i.audit_age_secs = Some(AUDIT_SECS);
    assert_eq!(class(&i), Class::Idle);
}

#[test]
fn thresholds_are_configurable() {
    let cfg = Config {
        idle_quiet_secs: 60,
        audit_secs: 10,
        stale_secs: 100,
        priority: vec![],
    };
    let mut i = base(None);
    i.quiet_secs = 60;
    i.audit_age_secs = Some(10);
    let v = classify(&i, "lane", &cfg);
    assert_eq!(v.class, Class::Idle);
    assert!(!v.stale);
}

#[test]
fn staleness_is_marked_from_three_hours() {
    let mut i = base(None);
    i.quiet_secs = STALE_SECS - 1;
    assert!(!classify(&i, "lane", &Config::default()).stale);
    i.quiet_secs = STALE_SECS;
    assert!(classify(&i, "lane", &Config::default()).stale);
}

#[test]
fn a_priority_lane_gets_the_same_class_and_is_only_labelled() {
    let cfg = Config {
        priority: vec!["pm-platform".into()],
        ..Config::default()
    };
    let plain = classify(&base(None), "other", &cfg);
    let prio = classify(&base(None), "pm-platform", &cfg);
    assert_eq!(plain.class, Class::Idle);
    assert_eq!(prio.class, Class::Idle);
    assert!(prio.priority && !plain.priority);
    assert_eq!(prio.text(), "IDLE (priority: report only)");
    assert_eq!(plain.text(), "IDLE");
}

fn p(pid: u32, parent: Option<u32>, name: &str, cmd: &[&str]) -> ProcEntry {
    ProcEntry {
        pid,
        parent,
        name: name.into(),
        start_time_secs: 1,
        exe: None,
        cmd: cmd.iter().map(ToString::to_string).collect(),
    }
}

#[test]
fn build_descendants_are_found_through_the_tree_and_siblings_are_not() {
    let t = vec![
        p(1, None, "claude.exe", &[]),
        p(2, Some(1), "bash.exe", &[]),
        p(
            3,
            Some(2),
            "python.exe",
            &["python", "C:/Projects/tools/build-slot.py", "--", "cargo"],
        ),
        p(10, None, "claude.exe", &[]),
        p(11, Some(10), "mcp.exe", &[]),
        p(20, None, "cargo.exe", &[]),
    ];
    assert!(has_build_descendant(&t, 1));
    assert!(!has_build_descendant(&t, 10));
    let t2 = vec![
        p(1, None, "claude.exe", &[]),
        p(2, Some(1), "Rustc.EXE", &[]),
    ];
    assert!(has_build_descendant(&t2, 1));
}
