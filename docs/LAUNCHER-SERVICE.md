# `agentlife launcher`: the always-on launch-on-message service (design)

**Status: the notifier-only service is built (build order step 1; see `CHANGELOG.md`, Unreleased); steps 2
and 3 are not.** Written 2026-10-15 at `origin/main` 0.15.2 (0ad1a91); the rest of this file is the design
as written and still says "not built" in its tables.
Inputs read by SHA: Synapse `docs/superpowers/specs/2026-10-15-cutover-and-lane-launch.md` (#172 @006c9a9,
revised to cf0c5e5 by its lane) and OverMind `docs/LANE-LAUNCH-POLICY.md` (#145 @e4c6ae3). Where those two
disagree with each other or with this repo, this file says so.

## What it is

One Rust binary mode, `agentlife launcher`, run under its **own** Task Scheduler task (Windows; the systemd
`--user` unit is print-only, as `install-task` is today). The existing logon task runs `restore --from-logon`
and has no restart setting, so it cannot host this: the build adds a second task, `agentlife-launcher`, whose
action is `agentlife launcher`, trigger logon, settings restart-on-failure every minute (no attempt limit, no
execution time limit, a second instance is ignored). `install-task` registers and removes both. It is **not a
lane session**: lanes restart at every task boundary, and the role that is down may be the one that would have
launched it (Synapse spec C2a).

**Relation to Revision 3.** `DESIGN-REVISION-3.md` section 3 already specifies `agentlife watch` (poll
`/v1/list`, wake `lazy` agents under a grant). This service is that process with a better signal: Synapse's
`/v1/waiting` (level-triggered, with `signal_id`/`attempt`) instead of diffing `pending` counts. One process,
not two; the name `watch` or `launcher` is a naming choice for the PM.

Loop, per OverMind's policy section 2: long-poll `GET /v1/waiting?wait=30` as role `agentlife-launcher` (a distinct role in Synapse's `launcher_roles`; never `overmind`, which is the OverMind lane's and holds one session); for each
signal apply rules 1-7 in order; call the mechanism once; `POST /v1/launch-result`
`{signal_id, attempt, role, outcome, reason}`; once per cycle read `GET /v1/list` for the online
observation (R7) and the `transient` re-checks (`launch-clear`).

## Intent: a parked or closed lane is never woken

OverMind's rule 3 is "known lane" only. Revision 2/3 intent still binds (*"any lane that is intentionally
closed should remain closed unless intentionally reopened"*, CireSnave, quoted in `DESIGN-REVISION-2.md`).
The service adds a rule between OverMind's 3 and 4, from the **registry**: a role whose intent is `closed`
(`parked` or `exited`) is `refused: closed-on-purpose`, terminal for that signal, never launched; only `wanted`
(not running) and `lazy` are launchable.

**Verified at `origin/main` 3de10ab and re-read at 0.15.4 (code read; no run):** the two stop paths record
different things, and neither guarantees the end state.

| stopped by | registry intent afterwards | spec state afterwards |
|---|---|---|
| `agentlife down` (`src/down.rs`) | `Closed{how}`, `how` = what was asked (`parked` or `exited`), written **before** the kill and put back if the kill fails | `suspended` **best effort**: a failed `mark_suspended` is journalled and leaves the earlier spec (`running`) in place; a process already gone before the verified kill can return early |
| `lane-restart stop` (the PM) | **unchanged** (whatever it was: `Wanted`, `Lazy`, `Closed`, or absent) | `stopping` before the kill, `suspended` after; if the final write fails the spec stays `stopping` (exit 4) |

`crates/lane-restart` has 0 references to the registry and does not depend on `agentlife` (the dependency
runs the other way), so it cannot write intent. Before 0.15.3 nothing on the agentlife side read spec state
either (`plan.rs`, `restore.rs`, `select.rs` and `intent.rs` had 0 references to `suspended`/`SpecState`,
while `plan.rs:403` gates on `Intent::Wanted`, the control for that grep). Consequence: **a lane the PM
stopped with `lane-restart stop` kept its intent, so a `Wanted` one was a restore candidate and, by the
registry alone, launchable by this service.** 0.15.3 closed the restore half: `restore` excludes a lane whose
spec is `suspended` or `stopping` (`Reason::SuspendedSpec`).

**The launcher rule, read from both stores.** A role is launchable only if **registry intent is `wanted` or
`lazy` AND its launch spec is neither `suspended` nor `stopping`**. Registry `closed{parked|exited}` is
`refused: closed-on-purpose`; so is a `suspended`/`stopping` spec whatever the intent says (an intent of
`lazy` does not override a spec that records a stop, because `lane-restart stop` leaves `lazy` as it was).
A role with no registry intent is `refused: unknown-role`. A spec that is `running` or `crashed` while the
process is gone (a stop that did not complete, or a lane that died) is launchable: that is a lane that should
be up.

**Reopening.** `agentlife unpark --no-start` clears `Closed` to `Wanted` but, at 0.15.3, left the spec
`suspended`, which under the rule above (and under 0.15.3's `restore`) would keep a deliberately reopened
lane refused. The two are indistinguishable by state alone (`Wanted` + `suspended` is both "the PM stopped
it" and "a person reopened it"), so the reopen must change the spec: `unpark --no-start` rewrites a
`suspended`/`stopping` spec to `crashed` ("ended without a stop, last known launch is the way back").
That is a code change, tracked as its own PR; until it lands, an unparked lane is not launched by this
service or by `restore`, which is the safe side. `unpark` without `--no-start` is not built.

**What `restore` does with it.** `agentlife restore` (non-dry-run, after a person's approval) is built
(`run::restore_now`); its `--help` text for `install-task` still says "not built", which is stale. At logon
the plan is frozen and asked about; with 0.15.3 a stopped lane is not in it.

## Parts, and who owns each

| Part | Owner | State at 0.15.2 |
|---|---|---|
| Poll, decision rules 1-6, store, R7 alarm, results | AgentLife (this service) | not built |
| Synapse access and the bearer session | `synapsed-client` | **not usable: see Blockers** |
| Mechanism: start one lane by role, `--model sonnet`, reports one of 8 results | AgentLife | `lane-restart start` (0.15.0-0.15.2) covers the spec/duplicate path; since 0.15.13 the launcher path also holds `restore.lock`, the caps and the memory floor (not run against a real lane) |
| Consent: standing grant for rule 7 | AgentLife (M5) + CireSnave ruling | **unbuilt; board 216** |
| Policy numbers (caps 3 per role per hour and 24 per role per day, no-claim 3, replay 5 min) | OverMind | proposals, unmeasured |

## Identity

After taking the instance lock and loading the store, the service writes `<state>/agentlife-launcher.launcher-caller`
(`{role:"agentlife-launcher", pid, pid_start_secs}`); on exit it removes the file **only if it still names its own pid
and start time**. A second instance never gets that far (it fails the lock first). `lane-restart start`
accepts the record only from that process's direct child (0.15.2).
The trust root is the Synapse credential, not this file: the service must write the record **only while it
holds a valid session**, and remove it on a 401/403 (rule 5). The file is same-user-forgeable
(`docs/LAUNCH-ON-MESSAGE-THREAT.md`).

## Store

`<state>/launcher-store.json`, written atomically (temp file, flush, rename), schema version field first.
Two tables as OverMind section 4: request rows and role rows. Fail closed (rule 1) on unreadable,
newer-schema or unwritable; **never recreate on its own** (an operator runs `agentlife launcher
--init-store`). Pruned at 24 h.

**Request key and generations.** Rows are keyed `(signal_id, attempt, epoch, generation)`. `epoch` is
Synapse's counter once it exists, else a constant. `generation` starts at 0 and is incremented when the same
`(signal_id, attempt, epoch)` arrives again **after** the 5-minute replay window while its row is still
retained: the older generation stays (it still counts toward the hour caps) and the new one is evaluated
afresh. So an epochless repeat never overwrites or collides with the earlier result, and a change of `epoch`
is a new request, never a replay. `LAUNCH-ON-MESSAGE-THREAT.md` uses the same key.

**Crash safety: write intent first, then act, then record, then answer.** Each request row moves through
`intent` -> `called` -> `answered`, each transition an atomic write **before** the next step:

1. `intent`: written before the mechanism is called, with the role and the time. It counts as a spawn
   toward rules 5 and 6 from this moment (conservative: a crash never under-counts a launch).
2. The mechanism is called once. Its result is written to the row (`called`, with the mapped outcome and
   reason) **before** the POST to Synapse.
3. `POST /v1/launch-result`; only on a 2xx does the row become `answered`. A row that is `called` but not
   `answered` is the **outbox**: it is re-posted each poll cycle until it succeeds. Whether the POST is
   idempotent for the same `(signal_id, attempt)` is not stated in the Synapse spec: **asked of the Synapse
   lane**; the service treats a 409/duplicate reply as success.

On restart a row left in `intent` (crash between steps 1 and 2) is resolved by reading the process table:
`role_status` shows the role running -> record `started`/`already-running` from the observation and move on;
not running -> record `failed: spawn-failed`, counted, and let Synapse re-signal. The mechanism is **never
called again for a row that reached `intent`**. This can lose one launch (the lane did not start and Synapse
re-signals with `attempt+1`, which is a new key) but cannot double one.

**One instance.** The service holds an OS advisory lock on `<state>/launcher.lock` for its lifetime
(`File::try_lock`, stable since Rust 1.89), taken with a create-or-open of the same path, so there is no
stale-file reclaim and nothing to race: the OS releases it on a crash. The file's pid/start-time text is
informational only. A second instance fails to lock and exits, **before** it touches the caller record or the
store.

## Two starters at once

`plan_start` reads the process table and `execute_start` spawns later, with no lock in between: a launcher
request racing a person's `lane-restart start`, or two launches of one role, can both pass the check
(`duplicate::check` narrows it, but a session that has not yet written a state file is invisible to both).
The instance lock above does not cover a human or another caller. **Required of the mechanism before the
service launches unattended** (a `start`/`start-role` change, its own PR): a per-role start lock
`<state>/<role>.start.lock` (OS advisory lock, held across check, spawn and the confirmed-live wait), and a
re-check of `role_status` and `duplicate::check` after the lock is taken and immediately before the spawn.
The second starter then gets `already-running` (exit 3), which is the contract it already has. **Landed in
0.15.11**: the lock is taken before `plan_start` (so the plan's checks are the re-check), `--json` reason
`start-lock-held`; a lock that cannot be taken is `failed` / `start-lock-unavailable`. Not exercised against
two real starters.

## Soft and hard stops (board 216)

CireSnave ruled "216: yes" (2026-10-15, relayed by the PM): a **soft** stop carries an implied restart grant.
The launch spec records `stop_kind`, written by every stop:

| `stop_kind` | meaning | who writes it | the launcher may start it |
|---|---|---|---|
| `hard` (the default) | a person or the PM stopped it on purpose | `lane-restart stop` (PM), `agentlife stop`, `agentlife park` | never |
| `soft` | the lane ended in the course of its own work | `lane-restart stop --self` (always), or `--soft` by the PM; `agentlife stop --soft` (a person) | yes, subject to rules 5-6 |
| none (unclassified) | an older spec, a launch (`running`), a crash import | | never |

A crash (`crashed` spec state, or a `running` spec whose process is gone) is soft by nature and needs no
mark. A lane can never turn a hard stop into a soft one or start a hard-stopped role: `--self` refuses
`--hard`, and only the PM or a person writes or clears a hard stop. 0.15.10 was the **writer** half.
**Reader (0.15.12):** for a launcher caller `lane-restart start` starts a `suspended`/`stopping` spec only if
`stop_kind` is `soft` (`stop-hard` / `stop-unclassified` otherwise, `refused`), and a `crashed` or dead
`running` spec without a mark. The spec, not the registry, is read: `agentlife stop --soft` leaves registry
intent `Closed{exited}` and writes `soft` here. A launch clears `stop_kind`.

## The wake switch, the standing consent and the sender allowlist (2026-11-13)

**Consent.** CireSnave, 2026-11-13, verbatim: *"Soft-stopped lanes that receive messages should auto-start to process
those messages."* (and ruling 436 A: the soft-stopped lanes with old mail may start when the wake switch is on). Rule:
a spec `suspended`/`stopping` with `stop_kind: soft`, and registry intent `wanted`, `lazy` or none, **is launchable when
mail waits**; a `closed{parked|exited}` intent that no soft stop overrides, and any hard or unclassified stop, stay
refused. This is `RegistryDirectory::lane` and `granted` in `src/launcher_service.rs`; the table above already said so,
what changed is that it is now the standing grant, not only board 216.

**The switch.** The wake path is on only when `~/.overmind/lane-restart.json` has `lazy_enabled: true` (ships off, and
absent means off). Off, a registry-less soft-stopped lane is `refused: unknown-role` and a registry one `refused:
no-grant`; nothing starts. It is global: it covers every soft-stopped lane that has mail.
Measured 2026-11-13, switch off, `origin/main` bacbc03 / installed 0.30.53: `launcher` answered 4 real signals (cpufish,
sageant, surfaceant, thinkersfoundation) `refused: unknown-role`, `called: false`, nothing started.

**Who can wake a lane (daemon side).** Synapse raises a launch signal only for mail from roles in the daemon's
`SYNAPSE_LAUNCH_SENDERS` (pilot value `pm@ciresnave`); mail from any other lane never wakes a role (Synapse lane, code and
`tests/launch.rs` 13/13, relayed by the PM 2026-11-13). Widening it is a daemon setting, `launch.senders` in
`<home>/synapsed.toml` (reloaded every 5 s, no restart), and is CireSnave's decision. The exact TOML (Synapse lane,
`crates/synapsed/src/settings.rs:82`): `[launch]` then `senders = ["pm@ciresnave", "synapse", "agentlife"]`; each entry is
`role` (this account) or `role@account`; **no wildcard**, every lane is listed; an empty list means nobody. **The
environment wins over the file**: the pilot task cmd sets `SYNAPSE_LAUNCH_SENDERS=pm@ciresnave`, so a toml edit is
ignored until that line is removed from `scripts/synapsed-task.ps1`'s generated cmd (it is written from the `-LaunchSenders`
parameter) and the daemon is restarted once. `/v1/waiting` and
`/v1/launch-result` need no grant for the launcher role (measured: 4 posts accepted with none). The launcher task is
registered by `agentlife install-task --register` (a third task, `agentlife-launcher`: logon trigger, `launcher`, restarted
every minute on failure, a second instance ignored); `--remove` deletes it. `--only launcher` registers or removes just that task (the default is all three, including the two
restore tasks, which a person must decide on separately).

## Wake-on-message, measured live (2026-11-13, pilot daemon rc.247, launcher 0.30.65, lane-restart 0.30.65)

Five soft-stopped lanes with mail waited (capant, cpufish, sageant, surfaceant, thinkersfoundation). Two woke, three did not.
Times are UTC from `restart.log`, `launcher-store.json` and `synapse list` polled every 10 s.

| lane | cleared | started (launcher answer) | launch-to-live (ledger) | first seen online | clear to online |
|---|---|---|---|---|---|
| capant | 00:40:46 | 00:41:08 | 17 s | 00:41:23 | about 34 s |
| cpufish | about 00:40:49 | 00:41:27 | 13 s | 00:41:36 | about 47 s |

N = 2, so the 120 s `launch_wait` stays UNMEASURED beyond "both were online within 50 s". Queues drained and acked by 00:42:00.
Memory 15 to 18 GB free against the 8 GB floor; no cap was hit; both started on sonnet.

What went wrong first, in the order it was found (each cost a cycle; the fixes are in the code or the setup notes):

1. **`lazy_enabled` is read from `<home>/config.json` (or `AGENTLIFE_LAZY_ENABLED`), not from `~/.overmind/lane-restart.json`.** The
   switch was first set in the wrong file; the launcher kept refusing as `unknown-role` until `C:/Projects/.agentlife/config.json` held
   `{"lazy_enabled": true}` and the launcher was restarted (until the Fix B release it read the switch once, at start; killing the process was
   needed, `schtasks /end` does not stop the orphaned exe behind the wrapper). From then on it re-reads the switch every cycle, logs a
   change, and an unreadable config reads as OFF; the start line prints wake ON/OFF.
2. **A dry run with the switch off consumes the signals.** The daemon keeps a refused launch signal terminal; its id is the role plus the
   enqueue time of the OLDEST queued message, so new mail behind it raises nothing. It re-raises only when that oldest mail is acked, the
   role claims, or the launcher calls `POST /v1/launch-clear` (`agentlife launcher --clear <role>`). Clear only after the policy changed.
3. **The task needs the Synapse home.** A scheduled task has no environment; the first registration used a wrapper `.cmd` that set
   `SYNAPSE_HOME`/`SYNAPSE_ADDR`. Since the Fix B release the config key `synapse_home` (`<home>/config.json`, else `SYNAPSE_HOME`, else the
   platform default) does it, so the bare exe works.
4. **The lane-restart sibling must exist** next to the launcher exe (`LaneRestartMechanism::sibling`): it was not installed with `agentlife`.
5. **Unsigned soft stops are not wakeable.** sageant, surfaceant and thinkersfoundation have soft stops written before stops were signed
   (`tool_version` 0.29.0, no `stop_mac`); `spec::read` reads such a stop as unclassified and every launcher refuses it, by design. It is
   reported as `unknown-role` for a registry-less lane (a test pins that). To wake one: start it once and let it stop itself (`stop
   --self` signs), or a PM re-sign decision.
6. **The launcher role needs `see` grants** for `/v1/list` to show it who is online. WITHOUT one it can never see the role online, so
   `spawns_since_online` only rises: the `launch-stalled ... started-never-claimed` alarm fires ~4 minutes after every wake AND rule 5
   (`no-claim`, bound 3) refuses the role on its third wake (measured 2026-11-21: `launchtest` 3 and refused, kiss, capant, cpufish at 1;
   not alarm text only). **Measured after CireSnave's grant (2026-11-21, five `synapse:see` grants to `agentlife-launcher@ciresnave`, 73 lanes):
   no launcher restart was needed (last `started` line 16:34:50Z, none after); `launcher-store.json` rewritten 17:13:24Z had kiss, capant, cpufish
   `spawns_since_online` 0, `alarmed` false, `last_seen_online` 17:12:58Z (N=1 observation).** `launchtest` stays at 1 with `last_seen_online` null
   until it is next seen online (it is soft-stopped). **A NEW LANE that gets a launch spec needs `synapse:see` for `agentlife-launcher@ciresnave`
   in the same step** (account holder; a grant object holds at most 16): `synapse access grant --role <account holder> --to agentlife-launcher@ciresnave --action see --object agent:<role>@ciresnave`.

## Caps, ledger line, memory floor and `restore.lock` (0.15.13)

For a launcher caller, `lane-restart start` applies these after every spec refusal and before anything
spawns, in this order: `restore.lock` (`failed: lock-held`), the caps (`refused: rate` at 3 spawns of a role
in the last hour; `refused: rate-daily` at 24 of a role in the last day; no cap across all roles, CireSnave 2026-12-08), the
memory floor (`failed: held-for-memory`). A gate that cannot be read fails closed (`store-unavailable`,
`config-unreadable`, `restore-lock-unavailable`). Caps are counted from `restart.log` rows where a launcher
caller's `start` set `spawned: true`; refusals and non-spawns consume nothing. Each `start` row carries
`signal_id`, `result` and `spawned`. `restore.lock` is the file `agentlife restore` takes, so the two
exclude each other. Not run against a real lane.

**Daily cap and the settle row (PM ruling 2026-11-26, `docs/LAUNCHER-CAP-DESIGN.md`).** The hourly caps and rule 5 count every
attempt; the per-role DAILY cap (24) counts only sessions that ran. A `start` row carries `ran`: `true` for `started:started`,
`false` for `failed:spawn-failed`, absent for a start left at the dialog and for rows from before the field (these count as they did).
A dialog-stuck start spends the daily cap for 10 minutes (`SETTLE_SECS`), then stops spending it unless the launcher wrote a `settle`
row (kind `settle`, `ran: true`, same `signal_id`) when it saw the role online (once per start, `Source::settle`; a failed write is
retried next cycle). A start refused by the daily cap is recorded as `refused: rate-daily`, so it spends no hourly budget; the launcher
then mails a `[FINDING] launch-cap-hit` once per role per UTC day (set only after delivery, `cap_notified_day` in `launcher-store.json`) with
the cap number and the role's last 8 outcomes to the role's cluster PM, read from the table `AGENTLIFE_LANE_REPORTING` names
(the portfolio's `LANE-REPORTING.md`; the launcher task's wrapper sets it, `scripts/launcher-task-wrapper.ps1 -LaneReporting`), else to
`pm-platform` with a note saying so. A launch spec left in `stopping` for over 15 minutes with no process reads as `suspended`
in `status` (the launcher already refused it as closed-on-purpose). Unit-tested; not run against a real lane.


## Mapping the mechanism to Synapse (OverMind section 3)

The mechanism answers in the `--json` vocabulary of `lane-restart start` (0.15.1) today:
`started/awaiting-dialog`, `already-running`, `refused`, `failed`. OverMind's section 3 also wants
`held-for-memory`, `lock-held`, `invalid-argument`. Those exist only on `agentlife restore`
(`Outcome::NotStarted("held for memory")`, `restore.lock`), so the service needs `start-role` (one lane, same
checks, `--json` with the eight results OverMind named: Working, Started, AwaitingDialog, AlreadyRunning,
HeldForMemory, LockHeld, Failed, InvalidArgument) before section 3 can map without parsing text.

## Blockers (each is a decision or a build that is not this service's)

1. **RESOLVED 2026-10-15: `synapsed-client` 6.0.0-rc.80 is on crates.io** with `waiting`, `launch_result` and
   `launch_clear` (not yanked). The text below is what was true when this was written; its cost is a large
   dependency tree (see the changelog). Was: **`synapsed-client` is not on crates.io.** `crates.io/crates/synapsed-client` is `0.0.0`, "Name reserved
   for the Synapse project; no code yet" (checked 2026-10-15; owner `ciresnave`). The crate exists in the
   Synapse repo, and the rule is crates.io versions only, no path or git deps (CIRESNAVE-EXPECTATIONS 6.8). The
   Synapse lane told this lane not to hand-roll the signed claim. Needs: Synapse publishes it, or the PM
   rules otherwise.
2. **No standing grant (M5) and no ruling (board 216).** Without them rule 7 answers `refused: no-grant` for
   every signal: the service is a notifier (PM notice to the portfolio PM through AgentLife's notify path)
   and a person starts the lane. That is a valid first deliverable and should ship alone.
3. **`start-role`** (above) **is built as the launcher path of `lane-restart start` (0.15.13)**; before it the service could only have called `lane-restart start`, which skipped the
   memory floor and `restore.lock`.
4. **`epoch` in the signal** (OverMind asked Synapse; unbuilt). Until then the 5-minute window separates a
   replay from a new request, as OverMind's section 1 says.

## `launch_wait`: measured, not guessed

Not measured: `restart.log` held 4 real starts and recorded no duration. Two biases to state, both found in
review of this design:

- **`launch-to-live` changed meaning in 0.15.7.** Through 0.15.6 (0.15.1 introduced it) `main.rs` started
  the timer before `execute_start` and read it after the spec write-back returned, so it was an upper bound
  that included pre-spawn setup and the `running` spec write. From 0.15.7 `execute_start` returns
  `launch_elapsed`, taken around `launch_and_wait_with` alone: argument preparation (no I/O), the spawn and
  the wait for progress. It still excludes planning and the spec write-back, is truncated to whole seconds,
  and is only reported when progress was confirmed (never for an awaiting-dialog hand-off). The ledger text
  `launch-to-live:<n>s` and the `--json` field are the same in both eras and carry no marker: a ledger entry
  written by a 0.15.6-or-earlier build is an upper bound and must not be pooled with later ones. N was 0
  real claims when this changed, so no pooled estimate exists yet.
- **The first `online` observation is not the claim.** Observing `online` at the next 30 s poll measures when
  the service noticed, so it overstates start-to-claim by up to one poll interval. The claim time itself
  must come from Synapse: **requested of the Synapse lane**, a per-role `claimed_at` (session start) in
  `/v1/list`, or in the signal. `last_seen` is a heartbeat and moves, so it cannot stand in. Until it
  exists the service records `observed_online_at`, reports it as an upper bound with the poll interval as the
  error, and never as a measured claim time.

Report when N >= 5 real launches; ship a provisional value marked UNMEASURED until then (PM ruling).

## Scratch-daemon check (the Synapse send path)

Unit tests cannot show what the daemon accepts: the 0.16.15/0.16.16 sends were wrong as merged and only a real daemon said so
(`/v1/send` with a bare role is `unknown_recipient`; it wants `role@account`). To re-measure, in a throwaway home (never the pilot
home): `cargo install synapsed synapsectl --version <pinned> --locked --root <scratch>`; `SYNAPSE_HOME` under `%LOCALAPPDATA%`
(an ACL-inheriting folder is refused), `SYNAPSE_ADDR` a spare port; `synapse id init --account scratch`; claim the target
(`synapse list --role pm`) and the sender (`synapse list --role agentlife-launcher`); then drive `SynapseSource::send`,
`SynapseMessenger::{recipients,send}` and `relay_outbox` from a throwaway example and read `synapse inbox --role pm`. Stop the
daemon by the pid in `synapsed.json` after checking its `ExecutablePath`, then delete the home. A recipient must have claimed once;
it counts as `online` for 90 s after its last heartbeat. 2026-10-17 result: all three paths reached `pm`, an unknown role was 404.

**2026-10-22, outbox to daemon (`examples/synapse_outbox_check.rs`, installed `synapsed`/`synapse` 6.0.0-rc.123, agentlife `origin/main` c9e8c59, scratch home `%LOCALAPPDATA%\synapse-scratch-g6`, port 7960, account `ciresnave`, redb store, no `SYNAPSE_LAUNCHER_ROLES`):** `pm` claimed first. Two messages were queued with `notify::enqueue` (one to `pm`, one to `unclaimed-role`) and `relay_outbox` returned `(1 sent, 1 kept)`; the `pm` file left the outbox, the other stayed, and a second pass returned `(0, 1)`. `synapse inbox --role pm` showed the message once, from `agentlife-launcher@ciresnave`, as `agentlife-launcher@ciresnave/<outbox message_id>`; after its 60 s lease lapsed it came back once more (`attempts` 2, same id, same `enqueued_at`). Re-sending the SAME `message_id` through `relay_outbox` (a hand-written outbox file) was accepted and added nothing: `stats --role pm` read `sent` 2 for the 2 distinct messages after 3 sends. `ack` returned `removed`, a second ack `already_acked`. Negative control: `synapse send --to unclaimed-role` was refused `unknown_recipient: no such role on this daemon`, and the launcher keeps that message queued (kept 1). `security-events.jsonl` was empty (0 bytes) at the end. Stopped by the pid in `synapsed.json` after checking its `ExecutablePath`, home deleted, `7920` (the pilot daemon) never touched. Not covered: the `agentlife launcher` process itself (it takes the shared instance lock and the platform state dir, so it was not run), an sqlite-store daemon, and replies (nothing fetches them).


## Build order

1. Notifier-only service: poll, rules 1-6 and R7, store, results, `refused: no-grant`, notify. Needs blocker 1
   only. Tests (a)-(u) of OverMind section 5 against a stand-in daemon and a stand-in mechanism, each seen red.
2. `start-role --json` on the launcher path.
3. Grant read (M5) and rule 7, after board 216.

## Out of scope

Choosing whether a lane should be launched (OverMind), the mailbox and signal (Synapse), a terminal emulator
or tmux (Q1: direct process first), and any launch under Opus or with `--resume`.
