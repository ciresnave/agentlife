// SPDX-License-Identifier: MIT OR Apache-2.0
//! The Task Scheduler side of coming back after a logon (DESIGN.md §2.1, DESIGN-REVISION-2 §6.3).
//!
//! Two per-user tasks, both "run only when the user is logged on" (a `wt.exe` tab needs the desktop):
//!
//! * **logon**: `agentlife restore --from-logon`;
//! * **unlock**: `agentlife pending --prompt`, on the session-unlock state change.
//!
//! DESIGN-REVISION-2 §6.3 says "the same task" has the unlock trigger. One task has one action list,
//! and these are two different commands (unlock must never start a restore), so they are two tasks.
//!
//! This module only *builds* the task XML and the `schtasks` argument lists, and waits for the
//! preconditions a logon restore needs. Registering is `agentlife install-task --register`, run by a
//! person; nothing here touches the scheduler.

use std::time::Duration;

pub const LOGON_TASK: &str = "agentlife-logon";
pub const UNLOCK_TASK: &str = "agentlife-unlock";
pub const LAUNCHER_TASK: &str = "agentlife-launcher";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    Logon,
    SessionUnlock,
    /// The always-on launch-on-message service (`agentlife launcher`, docs/LAUNCHER-SERVICE.md).
    /// Starts at logon like `Logon`, but is restarted when it fails and is never a lane session.
    Launcher,
}

impl Trigger {
    pub fn task_name(self) -> &'static str {
        match self {
            Trigger::Logon => LOGON_TASK,
            Trigger::SessionUnlock => UNLOCK_TASK,
            Trigger::Launcher => LAUNCHER_TASK,
        }
    }

    /// The arguments the task passes to `agentlife`.
    pub fn arguments(self) -> &'static str {
        match self {
            Trigger::Logon => "restore --from-logon",
            Trigger::SessionUnlock => "pending --prompt",
            Trigger::Launcher => "launcher",
        }
    }

    /// Every task, in the order `install-task` handles them.
    pub const ALL: [Trigger; 3] = [Trigger::Logon, Trigger::SessionUnlock, Trigger::Launcher];

    /// The short name `install-task --only` takes: `logon`, `unlock` or `launcher`.
    pub fn short_name(self) -> &'static str {
        match self {
            Trigger::Logon => "logon",
            Trigger::SessionUnlock => "unlock",
            Trigger::Launcher => "launcher",
        }
    }

    pub fn from_short_name(name: &str) -> Option<Trigger> {
        Trigger::ALL.into_iter().find(|t| t.short_name() == name)
    }

    /// The tasks an `install-task` run touches: just `only` when given, else all three (the default).
    pub fn selected(only: Option<Trigger>) -> Vec<Trigger> {
        only.map_or_else(|| Trigger::ALL.to_vec(), |t| vec![t])
    }

    fn description(self) -> &'static str {
        match self {
            Trigger::Logon => {
                "agentlife: bring back the agents that should be running (asks first)"
            }
            Trigger::SessionUnlock => {
                "agentlife: ask about restores that are waiting for an answer"
            }
            Trigger::Launcher => {
                "agentlife: start a soft-stopped lane when mail waits for it (launch-on-message)"
            }
        }
    }
}

/// Escapes text for an XML element body.
pub fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c => out.push(c),
        }
    }
    out
}

/// The file name of the hidden runner (`src/bin/agentlife-hidden.rs`), installed beside `agentlife`.
pub const HIDDEN_EXE: &str = "agentlife-hidden.exe";

/// The Windows action (command, arguments) of one task. The launcher stays open and shows nothing a
/// person reads, so it runs through `hidden` (the `agentlife-hidden` binary), which keeps the exit
/// code `RestartOnFailure` needs. The two restore tasks print for a person and are run directly.
fn action(trigger: Trigger, exe: &str, hidden: &str) -> (String, String) {
    if trigger != Trigger::Launcher {
        return (exe.to_string(), trigger.arguments().to_string());
    }
    let exe = if exe.contains(char::is_whitespace) {
        format!("\"{exe}\"")
    } else {
        exe.to_string()
    };
    (hidden.to_string(), format!("{exe} {}", trigger.arguments()))
}

/// Task Scheduler 1.2 XML for one trigger. `user` is `DOMAIN\name`; `exe` the `agentlife` binary.
///
/// `InteractiveToken` + `LeastPrivilege` is "run only when the user is logged on", without storing a
/// password and without elevation. No execution time limit: a restore waits for a person.
pub fn task_xml(trigger: Trigger, user: &str, exe: &str, hidden: &str) -> String {
    let user = xml_escape(user);
    let trigger_xml = match trigger {
        Trigger::Logon | Trigger::Launcher => format!(
            "    <LogonTrigger>\n      <Enabled>true</Enabled>\n      <UserId>{user}</UserId>\n    </LogonTrigger>\n"
        ),
        Trigger::SessionUnlock => format!(
            "    <SessionStateChangeTrigger>\n      <Enabled>true</Enabled>\n      <StateChange>SessionUnlock</StateChange>\n      <UserId>{user}</UserId>\n    </SessionStateChangeTrigger>\n"
        ),
    };
    // The launcher is a service: restarted every minute when it fails (Task Scheduler allows at most
    // 999 attempts); a second instance is ignored. The two restore tasks run once, never restarted.
    let restart = match trigger {
        Trigger::Launcher => {
            "    <RestartOnFailure>\n      <Interval>PT1M</Interval>\n      <Count>999</Count>\n    </RestartOnFailure>\n"
        }
        _ => "",
    };
    let (command, arguments) = action(trigger, exe, hidden);
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-16\"?>\n\
<Task version=\"1.2\" xmlns=\"http://schemas.microsoft.com/windows/2004/02/mit/task\">\n\
  <RegistrationInfo>\n    <Description>{desc}</Description>\n  </RegistrationInfo>\n\
  <Triggers>\n{trigger_xml}  </Triggers>\n\
  <Principals>\n    <Principal id=\"Author\">\n      <UserId>{user}</UserId>\n      <LogonType>InteractiveToken</LogonType>\n      <RunLevel>LeastPrivilege</RunLevel>\n    </Principal>\n  </Principals>\n\
  <Settings>\n\
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>\n\
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>\n\
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>\n\
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>\n{restart}\
    <Enabled>true</Enabled>\n\
  </Settings>\n\
  <Actions Context=\"Author\">\n    <Exec>\n      <Command>{command}</Command>\n      <Arguments>{arguments}</Arguments>\n    </Exec>\n  </Actions>\n\
</Task>\n",
        desc = xml_escape(trigger.description()),
        command = xml_escape(&command),
        arguments = xml_escape(&arguments),
    )
}

/// One `ExecStart=` word for systemd: `%` and `$` doubled (systemd expands both), and the word
/// quoted when it holds whitespace or a quote.
pub fn systemd_word(s: &str) -> String {
    let doubled = s.replace('%', "%%").replace('$', "$$");
    if doubled
        .chars()
        .any(|c| c.is_whitespace() || c == '"' || c == '\\')
    {
        format!("\"{}\"", doubled.replace('\\', "\\\\").replace('"', "\\\""))
    } else {
        doubled
    }
}

/// The `systemd --user` unit for a trigger (`docs/PORT-LINUX-PLAN.md`, P8), or `None` when systemd
/// has no honest equivalent.
///
/// * **Logon**: a `Type=oneshot` user service wanted by `default.target`, which the user manager
///   starts when the user's session manager does. No start timeout: a restore waits for a person.
/// * **Unlock**: `None`. systemd has no unit trigger for "the session was unlocked"; logind
///   announces it as a D-Bus `Unlock` signal on the session object, and a listener for that is a
///   service this tool would have to ship and could not test here. Documented as a limit, not
///   guessed: on Linux `pending --prompt` is run by hand or from a desktop environment's own unlock
///   hook.
pub fn systemd_unit(trigger: Trigger, exe: &str) -> Option<String> {
    match trigger {
        Trigger::Logon => Some(format!(
            "[Unit]
Description={desc}
Documentation=file:docs/PORT-LINUX-PLAN.md

[Service]
Type=oneshot
ExecStart={exe} {args}
TimeoutStartSec=infinity

[Install]
WantedBy=default.target
",
            desc = trigger.description(),
            exe = systemd_word(exe),
            args = trigger.arguments(),
        )),
        Trigger::SessionUnlock => None,
        Trigger::Launcher => Some(format!(
            "[Unit]
Description={desc}
Documentation=file:docs/LAUNCHER-SERVICE.md

[Service]
Type=simple
ExecStart={exe} {args}
Restart=on-failure
RestartSec=60

[Install]
WantedBy=default.target
",
            desc = trigger.description(),
            exe = systemd_word(exe),
            args = trigger.arguments(),
        )),
    }
}

/// The unit's file name, in `~/.config/systemd/user/`.
pub fn systemd_unit_name(trigger: Trigger) -> String {
    format!("{}.service", trigger.task_name())
}

/// The `schtasks` arguments that register a task from an XML file. `/F` replaces an existing task of
/// the same name, so running `install-task --register` twice is harmless.
pub fn create_args(trigger: Trigger, xml_path: &str) -> Vec<String> {
    [
        "/Create",
        "/TN",
        trigger.task_name(),
        "/XML",
        xml_path,
        "/F",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

/// The `schtasks` arguments that remove a task.
pub fn delete_args(trigger: Trigger) -> Vec<String> {
    ["/Delete", "/TN", trigger.task_name(), "/F"]
        .iter()
        .map(|s| s.to_string())
        .collect()
}

/// `schtasks` reads the XML file as UTF-16 with a byte-order mark.
pub fn utf16le_with_bom(text: &str) -> Vec<u8> {
    let mut out = vec![0xFF, 0xFE];
    for u in text.encode_utf16() {
        out.extend_from_slice(&u.to_le_bytes());
    }
    out
}

/// What a logon restore waits for, because each is otherwise a silent failure at logon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Precondition {
    /// `gh api rate_limit` succeeds (the approvals fetch needs it).
    Network,
    /// The claude-peers broker answers.
    Broker,
    /// The `lane-restart` host program is installed.
    HostProgram,
}

impl Precondition {
    pub const ALL: [Precondition; 3] = [
        Precondition::Network,
        Precondition::Broker,
        Precondition::HostProgram,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Precondition::Network => "network (gh api rate_limit)",
            Precondition::Broker => "claude-peers broker",
            Precondition::HostProgram => "lane-restart host program",
        }
    }
}

pub trait Probe {
    fn holds(&self, p: Precondition) -> bool;
    fn sleep(&self, d: Duration);
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitReport {
    /// Preconditions still unmet when the budget ran out (empty = ready).
    pub missing: Vec<Precondition>,
    /// Time spent waiting, as slept (not as measured), so it is deterministic under a fake.
    pub waited: Duration,
}

impl WaitReport {
    pub fn ready(&self) -> bool {
        self.missing.is_empty()
    }
}

/// Waits until every precondition holds or `budget` has been slept. Always probes at least once, so a
/// zero budget is "check now". Each probe round re-checks only what is still missing.
#[must_use]
pub fn wait_ready(probe: &dyn Probe, budget: Duration, interval: Duration) -> WaitReport {
    let mut missing: Vec<Precondition> = Precondition::ALL.to_vec();
    let mut waited = Duration::ZERO;
    loop {
        missing.retain(|p| !probe.holds(*p));
        if missing.is_empty() || waited >= budget {
            return WaitReport { missing, waited };
        }
        let step = interval.min(budget - waited).max(Duration::from_millis(1));
        probe.sleep(step);
        waited += step;
    }
}

#[cfg(test)]
mod systemd_tests {
    use super::*;

    #[test]
    fn the_logon_unit_is_a_oneshot_user_service_wanted_by_default_target() {
        let u = systemd_unit(
            Trigger::Logon,
            "/home/u/.local/lib/agentlife/hooks/agentlife",
        )
        .unwrap();
        assert!(
            u.contains(
                "Type=oneshot
"
            ),
            "{u}"
        );
        assert!(
            u.contains(
                "ExecStart=/home/u/.local/lib/agentlife/hooks/agentlife restore --from-logon
"
            ),
            "{u}"
        );
        assert!(
            u.contains(
                "WantedBy=default.target
"
            ),
            "{u}"
        );
        // a restore waits for a person: no start timeout
        assert!(
            u.contains(
                "TimeoutStartSec=infinity
"
            ),
            "{u}"
        );
    }

    /// systemd has no unlock trigger: no unit is produced, rather than one that never fires.
    #[test]
    fn there_is_no_unit_for_unlock() {
        assert_eq!(systemd_unit(Trigger::SessionUnlock, "/x/agentlife"), None);
    }

    #[test]
    fn exec_words_are_quoted_and_percent_and_dollar_are_doubled() {
        assert_eq!(systemd_word("/usr/bin/agentlife"), "/usr/bin/agentlife");
        assert_eq!(
            systemd_word("/opt/my tools/agentlife"),
            "\"/opt/my tools/agentlife\""
        );
        assert_eq!(systemd_word("/a/%h/$X"), "/a/%%h/$$X");
        assert_eq!(systemd_word("/a\"b"), "\"/a\\\"b\"");
    }

    #[test]
    fn the_unit_file_name_is_the_task_name() {
        assert_eq!(systemd_unit_name(Trigger::Logon), "agentlife-logon.service");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    fn xml(trigger: Trigger, user: &str, exe: &str) -> String {
        task_xml(trigger, user, exe, r"C:\bin\agentlife-hidden.exe")
    }

    #[test]
    fn logon_xml_has_the_logon_trigger_and_the_restore_action() {
        let x = xml(Trigger::Logon, "PC\\cires", "C:\\bin\\agentlife.exe");
        assert!(x.contains("<LogonTrigger>"));
        assert!(!x.contains("SessionStateChangeTrigger"));
        assert!(x.contains("<Arguments>restore --from-logon</Arguments>"));
        assert!(x.contains("<Command>C:\\bin\\agentlife.exe</Command>"));
        assert!(x.contains("<LogonType>InteractiveToken</LogonType>"));
        assert!(x.contains("<RunLevel>LeastPrivilege</RunLevel>"));
        assert!(x.contains("<UserId>PC\\cires</UserId>"));
    }

    #[test]
    fn unlock_xml_runs_pending_prompt_and_never_restore() {
        let x = xml(Trigger::SessionUnlock, "PC\\cires", "agentlife.exe");
        assert!(x.contains("<StateChange>SessionUnlock</StateChange>"));
        assert!(x.contains("<Arguments>pending --prompt</Arguments>"));
        assert!(
            !x.contains("<Arguments>restore"),
            "unlock must never start a restore"
        );
        assert!(!x.contains("<LogonTrigger>"));
    }

    #[test]
    fn launcher_xml_runs_launcher_at_logon_and_restarts_on_failure() {
        let x = xml(Trigger::Launcher, "PC\\cires", "agentlife.exe");
        assert!(x.contains("<LogonTrigger>"));
        assert!(x.contains(r"<Command>C:\bin\agentlife-hidden.exe</Command>"));
        assert!(x.contains("<Arguments>agentlife.exe launcher</Arguments>"));
        assert!(x.contains("<Interval>PT1M</Interval>"));
        assert!(x.contains("<Count>999</Count>"));
        assert!(x.contains("<MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>"));
        assert!(!x.contains("restore"), "the launcher task never restores");
        // the two restore tasks are not restarted
        assert!(!xml(Trigger::Logon, "u", "a").contains("RestartOnFailure"));
        assert_eq!(Trigger::Launcher.task_name(), "agentlife-launcher");
    }

    #[test]
    fn a_launcher_path_with_a_space_is_quoted_and_the_restore_tasks_stay_visible() {
        let exe = r"C:\a b\agentlife.exe";
        let x = xml(Trigger::Launcher, "u", exe);
        assert!(x.contains(r"<Arguments>&quot;C:\a b\agentlife.exe&quot; launcher</Arguments>"));
        for t in [Trigger::Logon, Trigger::SessionUnlock] {
            assert!(!xml(t, "u", exe).contains(HIDDEN_EXE));
        }
    }

    #[test]
    fn only_selects_one_task_and_the_default_is_all_three() {
        assert_eq!(Trigger::selected(None), Trigger::ALL.to_vec());
        assert_eq!(
            Trigger::selected(Trigger::from_short_name("launcher")),
            [Trigger::Launcher]
        );
        assert_eq!(Trigger::from_short_name("logon"), Some(Trigger::Logon));
        assert_eq!(Trigger::from_short_name("restore"), None);
        // the restore tasks are never part of a launcher-only run
        assert!(!Trigger::selected(Some(Trigger::Launcher)).contains(&Trigger::Logon));
        assert!(!Trigger::selected(Some(Trigger::Launcher)).contains(&Trigger::SessionUnlock));
    }

    #[test]
    fn user_and_path_are_escaped() {
        let x = xml(Trigger::Logon, "A&B\\o<'>", "C:\\a & b\\\"x\".exe");
        assert!(x.contains("A&amp;B\\o&lt;&apos;&gt;"));
        assert!(x.contains("C:\\a &amp; b\\&quot;x&quot;.exe"));
        assert!(!x.contains("A&B"));
    }

    #[test]
    fn schtasks_arguments() {
        assert_eq!(
            create_args(Trigger::Logon, "x.xml"),
            ["/Create", "/TN", "agentlife-logon", "/XML", "x.xml", "/F"]
        );
        assert_eq!(
            delete_args(Trigger::SessionUnlock),
            ["/Delete", "/TN", "agentlife-unlock", "/F"]
        );
    }

    #[test]
    fn utf16_has_a_bom_and_two_bytes_per_unit() {
        assert_eq!(utf16le_with_bom("a€"), [0xFF, 0xFE, b'a', 0, 0xAC, 0x20]);
    }

    struct Fake {
        /// Rounds before each precondition holds; `None` = never.
        ready_after: Vec<(Precondition, Option<u32>)>,
        round: Cell<u32>,
        slept: RefCell<Vec<Duration>>,
        probes: Cell<u32>,
    }

    impl Fake {
        fn new(ready_after: Vec<(Precondition, Option<u32>)>) -> Self {
            Self {
                ready_after,
                round: Cell::new(0),
                slept: RefCell::new(vec![]),
                probes: Cell::new(0),
            }
        }
    }

    impl Probe for Fake {
        fn holds(&self, p: Precondition) -> bool {
            self.probes.set(self.probes.get() + 1);
            self.ready_after
                .iter()
                .any(|(q, r)| *q == p && r.is_some_and(|r| self.round.get() >= r))
        }
        fn sleep(&self, d: Duration) {
            self.slept.borrow_mut().push(d);
            self.round.set(self.round.get() + 1);
        }
    }

    const S: Duration = Duration::from_secs(1);

    #[test]
    fn ready_at_once_does_not_sleep() {
        let f = Fake::new(Precondition::ALL.iter().map(|p| (*p, Some(0))).collect());
        let r = wait_ready(&f, 120 * S, 5 * S);
        assert!(r.ready());
        assert_eq!(r.waited, Duration::ZERO);
        assert!(f.slept.borrow().is_empty());
    }

    #[test]
    fn waits_until_the_last_precondition_holds() {
        let f = Fake::new(vec![
            (Precondition::Network, Some(3)),
            (Precondition::Broker, Some(1)),
            (Precondition::HostProgram, Some(0)),
        ]);
        let r = wait_ready(&f, 120 * S, 5 * S);
        assert!(r.ready());
        assert_eq!(r.waited, 15 * S, "three rounds of 5 s");
    }

    #[test]
    fn a_met_precondition_is_not_probed_again() {
        let f = Fake::new(vec![
            (Precondition::Network, Some(2)),
            (Precondition::Broker, Some(0)),
            (Precondition::HostProgram, Some(0)),
        ]);
        let _ = wait_ready(&f, 120 * S, 1 * S);
        // round 0: three probes; rounds 1 and 2: only the network one.
        assert_eq!(f.probes.get(), 3 + 1 + 1);
    }

    #[test]
    fn gives_up_at_the_budget_and_names_what_is_missing() {
        let f = Fake::new(vec![
            (Precondition::Network, None),
            (Precondition::Broker, Some(0)),
            (Precondition::HostProgram, None),
        ]);
        let r = wait_ready(&f, 12 * S, 5 * S);
        assert!(!r.ready());
        assert_eq!(
            r.missing,
            [Precondition::Network, Precondition::HostProgram]
        );
        assert_eq!(r.waited, 12 * S, "5 + 5 + the 2 s that remain");
    }

    #[test]
    fn a_zero_budget_checks_once() {
        let f = Fake::new(vec![(Precondition::Broker, Some(0))]);
        let r = wait_ready(&f, Duration::ZERO, 5 * S);
        assert_eq!(r.missing.len(), 2);
        assert_eq!(r.waited, Duration::ZERO);
        assert!(f.slept.borrow().is_empty());
        assert_eq!(f.probes.get(), 3);
    }
}
