# Changelog

One version for the whole workspace (`agentlife`, `lane-restart`, `lane-state`).

## 0.40.0 — **BREAKING**: dependency bumps (persistant 0.30, user-request 0.19, synapse rc.295)

Bumped direct dependencies to their latest crates.io versions: `persistant` 0.28.11 -> 0.30.21, `user-request` 0.18.0 -> 0.19.3, `synapse` and `synapsed-client` =6.0.0-rc.292 -> =6.0.0-rc.295, `rustix` 1.1.6 -> 1.1.7 (lane-restart, lane-state). `Cargo.lock` carries the resolved versions. Verified with `cargo check --workspace --all-targets` (clean, no source changes needed); CI runs the tests.

## 0.39.13 — docs: LANE-USER-POOL worktree release step, lifecycle-account rule, GitHub App tokens, verb-table sources

Docs only. `docs/LANE-USER-POOL.md`: a lane's worktrees live in its home and release removes them first (section 5); the lifecycle account runs no agent or model output (section 2); section 6 cites DESIGN-REVISION-2 and CONSENT.md and keeps the placeholder only where they are silent; section 7 prefers a per-role GitHub App installation token with PATs as fallback. ROADMAP O29 added for the verb table. Nothing built or run.

## 0.39.12 — docs: ATTACH-THREAT.md, the threat-model note for interactive attach (P6c)

Adds `docs/ATTACH-THREAT.md`, the note `PORT-LINUX-PLAN.md` row P6c owed: how a same-user agent could be kept off a write attach socket. It finds that on one Unix user nothing does (`0600`, a `0700` directory and `SO_PEERCRED` all admit the owner), weighs six options with their costs (do nothing, uid check, ancestry heuristic, FIDO2-gated one-shot grant, named answers, a second Unix user), recommends keeping P6c closed and building the FIDO2 grant only if a need is measured, and records a small P6b hardening finding. Docs only, no code and no approval claimed; the ROADMAP and plan rows point at it. Verified by reading `watch.rs` at `9ffab36`; nothing was run on Linux.

## 0.39.11 — `specs retire` marks the launch spec retired instead of moving state files

`lane-restart specs retire` (PM only) now rewrites the role's launch spec as `suspended`, `stop_kind` hard, `stop_reason` `retired: ...`, `written_by` retire, so a launcher never starts it and `lane-restart start --role R` reverses it. It no longer moves or deletes anything. A role is refused when it has no launch spec, a live process, a HANDOFF that claims a held TASK (the `status --verdict` reading), or is already retired; the report says what changed per role. Verified by unit tests through the `Ctx` seam.

## 0.39.10 — `lane-restart status --verdict`: IDLE, WAITING or ACTIVE per live role, with a staleness mark

`status --verdict` (JSON key `verdict`, text column `verdict=`) classifies each live role under the PM's 2026-12-17 ruling. IDLE: quiet for 60 minutes or more, no build process under its `claude`, no open PR or held TASK, no `WAIT:` line, and no no-work audit file (`<state dir>/no-work-audits/<role>-*.md`) under 24 hours old. WAITING: not working and a well-formed `WAIT:` line (`next_wake` names the soonest). ACTIVE otherwise. `stale` marks 3 hours or more of quiet. `--idle-quiet-secs`, `--audit-secs` and `--stale-secs` set the thresholds; `--priority-lane <role>` labels a sweep-list role "priority: report only" and leaves its class unchanged. Read-only: nothing acts on a verdict. A held TASK and an open PR are read from the HANDOFF text because no state file records them; both readings err toward ACTIVE, and an unreadable process table is not IDLE. `docs/ROADMAP.md` records which "Next slice 2" rows are accepted, built or struck (rows 1, 3 and 4 were already in `status`). Tests: one per class, each threshold boundary, the priority lane, the build-child walk, and the flag grammar. New `docs/CLAUDE-CODE-COST-SOURCES.md`: what a lane's transcript, status line and hooks expose about token use and cost (measured over 121 calls; summing transcript lines overcounts 2.3x to 2.9x, so deduplicate by `message.id`).

## 0.39.9 — CI

The `deny` job's cargo-deny action is repinned to the fix that restores the Docker action's `--all-features` default (coderipper 0.52.7); the job name, the checks and `deny.toml` are unchanged.

## 0.39.8 — CI

The `deny` job runs cargo-deny from the checksummed release binary of CodeRipper's composite action (cargo-deny 0.20.2, SHA-256 checked, no Docker Hub pull, which throttles) instead of the EmbarkStudios Docker image. The job name, the checks and `deny.toml` are unchanged.

— lane: coderipper

## 0.39.7 — Fixed

The launcher now records `wake-at time reached`, not `wake on mail`, as the reason of a start made from the wake-at registry; a mail start is unchanged. ROADMAP O20 records the first real-lane wake (N=1, 2026-12-14).

`scripts/rust-acl-stage2.ps1` is now one script for the whole of board 429 stage 2 (runner and AntSpawn CARGO_HOME, ACL backup, tighten, deny control, restore); dry run by default.

## 0.39.6 — a lane stalled after a context compaction is told to continue

A lane's `lane-restart host` now types one line into its session when the transcript named for the lane's recorded session ends in a compact summary that nothing has answered for 10 minutes (ROADMAP O21(b); #303 only marked it in `status`). It looks once a minute and does not type while a dialog is on the screen, a subagent runs or someone typed in the last 30 minutes, and types at most once per 30 minutes. Only hosts started after the install do this. Verified with unit tests, red first; NOT seen on a real stall.

Also: a release record now lives outside the repository (its old `CHANGELOG.md` mentions are trimmed), and the portfolio job runs CodeRipper 0.48.27.

Dependencies: `synapse` and `synapsed-client` 6.0.0-rc.280 to rc.292 (the rc of the running daemon, ROADMAP O28), `persistant` 0.28.11, `saphyr` 0.4.1, `windows-sys` 0.101.0, and the lockfile updated. `lettre` is no longer in the tree (O11).

## 0.39.5 — a deaf Synapse channel is reported, and an idle lane with mail waiting is told to read it

ROADMAP O22(b). After it answers the dev-channels dialog, `lane-restart host` creates `redeliver-<role>.request`
in the lane's Synapse home, and a running adapter removes it. If the file is still there 90 s later, the host logs
`CHANNEL-DEAF` and tells the notify role (`[NOTICE] topic=synapse-channel-deaf affects=<role>`). Nothing is
restarted. The startup banner "no MCP server configured with that name" is not used: it showed in all 142 host
logs read on 2026-12-12, lanes with working channels included. Not covered: a second live adapter of the same role
can consume the request, and a launch with no dev-channels dialog is not watched.

ROADMAP O22(a). When the launcher's `start` is refused `already-running` for a lane whose turn ended at least 5 minutes
ago, `lane-restart` leaves `mail-nudge-<role>.request` in the state directory, and that lane's host types one line into
the session telling it to read its Synapse inbox. The host types nothing if the lane is busy, a dialog is on the
screen, someone typed since the lane went idle or in the last 30 minutes, or it typed a line in the last 30 minutes.
Only hosts started after the install watch for the request. Not yet seen working against a real `claude`.

## 0.39.4 — launcher survives a Synapse daemon restart

`agentlife launcher` built its daemon handle once at startup, so after `synapsed` was replaced it kept sending the old instance's cached session token and every call was refused `unauthorized`. On 2026-12-12 no lane was woken from 03:56Z until the task was restarted by hand. After a lost session the launcher now finds and proves the daemon again (`SynapseSource::reconnect`); a new instance gets a fresh claim, the same instance's refusal stands. Checked by hand against a scratch `synapsed` 6.0.0-rc.292 restarted under a running source: the old handle answered `unauthorized` while `session_ok` still said ok, and worked again after `reconnect`.

## 0.39.3 — fix: the launcher's role reclaim can reach the daemon

The launcher's automatic role reclaim now passes `SYNAPSE_DAEMON_HOME` (the pilot home) to `synapse claim`, with `SYNAPSE_NO_AUTOSTART=1`. Without it the CLI read a stale daemon announce file in the lane home and the claim failed with "synapsed is not running" (3 failed reclaims of one role in the ledger, 2026-12-10; synapse#409). Verified by a unit test on the command's environment; not run against the live daemon.

## 0.39.2 — lock: serde 1.0.230

Lock: serde, serde_core, serde_derive 1.0.229 -> 1.0.230 (serde_derive 1.0.229 is yanked); `cargo clippy --workspace --all-targets --locked` is clean on Windows. ROADMAP O27 marked verified live.
The hook.log line for a skipped child session now names the ancestor chain (image, pid, start time), so the unexplained CI skip can be diagnosed on its next failure.

## 0.39.1 — lane-new prints the launcher see grant

`lane-restart lane-new` and `lane-provision` print the `synapse access grant ... --action see` line the launcher needs before it can wake the lane (printed, not run; ROADMAP O18).

Also: ROADMAP rows O1, O2, O18-O21 corrected; the missing SPDX line added to `tools/mail-first-latency.py`. The sweep header notes 0.39 (cap numbers only, not searched again).

## 0.39.0 — **BREAKING**: launcher daily cap 24 per role; the all-roles hourly cap is removed

CireSnave, 2026-12-08: "Raise the daily cap to 24 per role.  Keep the per role hourly limit but remove the other hourly limit."
The per-role daily cap goes from 8 to 24 and the 24-per-hour cap across all roles is gone, in both the engine and
`lane-restart start`. 3 per role per hour, the no-claim bound, grants, the memory floor and `restore.lock` are unchanged.
Removed: `RATE_OVERALL`, `MAX_SPAWNS_PER_HOUR`, `CapHit::OverallPerHour`, `SpawnCounts::all_hour`. The rate log text is now
`role n/3`. Live only once the launcher and `lane-restart` are rebuilt and installed.

## 0.38.4 — patch

`gpu-run`: a waiter no longer logs `RECLAIMED stale GPU lock from DEAD pid` after the holder it waited for exited cleanly (the lockfile was read before the wait; it is read again once the mutex is held), and two processes can no longer glue log lines together (one write per line; `released` is logged before the release). Both were seen on 2026-12-07 with the installed exe. The harness now checks both.

The launcher now reads the result of `wait_for_daemon` and stops instead of connecting if it is false. It cannot be false today, so behaviour is unchanged; this clears the one ERR-012 portfolio finding read from the CI run at ded19f5.

## 0.38.3 — lock update for RustSec advisories

Lock only: serde_json 1.0.154 -> 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650) and pin-project-lite 0.2.17 -> 0.2.19 (0.2.17 is yanked). `cargo build --workspace --locked` and `cargo deny check advisories` run on the result.

## 0.38.2 — fix: the launcher and synapsed tasks run hidden and keep their restart-on-failure; the roster epoch check reads as a reader role

New binary `agentlife-hidden` runs a command with no console window and exits with its exit code.
`install-task` registers the launcher through it, and `scripts/synapsed-task.ps1` registers its wrapper through it
(new `-Hidden` parameter). `conhost.exe --headless` was rejected: measured, it exits 0 whatever its child exits.
Ending a task now leaves the program the runner started running (docs/TASKS.md). The logon and unlock tasks print for a person and are unchanged. ROADMAP O26 removed as built.

`lane-restart start` reads the Synapse roster as the dedicated role `agentlife-reader` (from the pilot
home) instead of running `synapse list` without `--role`, which the CLI refuses, so the epoch check never
compared (O27). Until that role is provisioned the ledger says so.

ROADMAP O28 records that launcher 0.37.0 (client rc.266) was refused `unauthorized` by daemon rc.280 and 0.38.1 was not; the cause is unproven.

## 0.38.1 — dependency: `persistant` 0.21.0; flaky listener test fixed (ROADMAP O25)

The flaky `a_listener_at_the_announced_address_is_found_and_a_closed_port_is_not` test no longer depends on one just-closed port staying silent; it tries up to 20 fresh ports. Cause not proven. Verified: the test passes, and still fails when `daemon_listening` always returns true.

`persistant` 0.14.3 -> 0.21.0. agentlife uses only its filesystem blob store (`src/atomic.rs`), so the breaking notes in 0.19.0 (TLS by default), 0.20.0 (no chrono in `persistant-sqlx`) and 0.21.0 (`unisql`, MySQL batch locks) do not apply.

## 0.38.0 — **BREAKING** dependency: `synapse` and `synapsed-client` 6.0.0-rc.280; a daily-cap refusal is retried

`synapse` and `synapsed-client` go to `=6.0.0-rc.280` (upstream breaking: `synapse::time::Timestamp`). `chrono` leaves the lock, so the `deny.toml` ignore of RUSTSEC-2026-0543 is removed.

Launcher: a mail signal refused `rate-daily` was never cleared, so the role got no further signal. It is now cleared one hour after the refusal and the daemon raises it again; the refusal stays recorded so an undelivered cap mail is still sent. Verified: `cargo test -p agentlife-launcher`.

## 0.37.2 — Lock: `auto-discovery` 0.3.6, which no longer depends on `chrono`

`auto-discovery` 0.3.3 -> 0.3.6 (lock only; it uses `jiff`). `chrono` is still in the tree through `synapse`, `synapse-security` and `synapsed-client`, so the `deny.toml` ignore of RUSTSEC-2026-0543 stays; ROADMAP O10 says so. Our own crates have no `chrono` code or manifest dependency (the remaining mentions in `.rs` files are comments, test names and one method name describing the on-disk timestamp format). Resolution checked with `cargo metadata --locked` and `cargo tree -i chrono`; build and tests by CI.

## 0.37.1 — deny.toml: chrono ignore renewed once to 2027-01-16; unused pin-utils ignore removed

The `RUSTSEC-2026-0543` (chrono, unmaintained) ignore is renewed once, to 2027-01-16: our own crates are off chrono, which still arrives through `synapse` and `synapsed-client` (synapse row "synapsed-client off chrono", due 2026-12-31; ROADMAP O10). The `RUSTSEC-2026-0441` (`pin-utils`) ignore matched no crate in the lock and is removed. Verified by CI `cargo deny`; not run locally.

## 0.37.0 — **BREAKING**: `consent::Proof::approval()` times are `jiff`, not `chrono` (`user-request` 0.18.0)

`user-request` 0.17.2 -> 0.18.0. `Proof::approval()` is public and returns `&user_request::Approval`, whose `approved_at` is now a `jiff::Timestamp`. The two time conversions in `src/consent/real.rs` follow, `agentlife` no longer depends on `chrono` itself, and the lock drops the old registry `lane-state` 0.14.27. `chrono` is still in the tree through `synapse` and `synapsed-client` (6.0.0-rc.279 still depends on it), so the `deny.toml` ignore of RUSTSEC-2026-0543 stays.

## 0.36.4 — lock-only security update (RUSTSEC-2026-0620)

`Cargo.lock` takes `curve25519-dalek` 5.0.0 -> 5.1.0, which clears RUSTSEC-2026-0620 (no `deny.toml` ignore added). `cargo update` also re-resolved `tempfile`'s `getrandom` 0.4.3 -> 0.3.4. Verified: `cargo audit` reports the advisory on the old lock and not on the new one; `cargo deny check` and `cargo check --workspace --locked` pass.

## 0.36.3 — fixed: soft-stop signatures verify across lane-restart 0.30.x and 0.33-0.36 builds

The soft-stop MAC signs the re-serialised spec, so the text of `written_at` and `handoff_mtime` was part of the signature. From 0.33.0 `Timestamp` (jiff) trimmed trailing zeros of a fraction (`.1138122Z`) where 0.30.x (chrono) wrote 0, 3, 6 or 9 digits (`.113812200Z`). Measured on copies of the live `.lane-state` (2026-11-29): of 57 soft-stopped specs signed by one version, 56 read as unclassified (`stop_kind` None, so launchers refuse to start the lane) under the other, in both directions.

Fixed in two halves. `Timestamp` serialises with chrono's digit rule again (0/3/6/9; the instant is unchanged), so what this build signs verifies on 0.30.88. `marker::verify` also accepts the same message with the stamps in the trimmed spelling, so signatures made by 0.33.0 to 0.36.2 verify here. Only the text of a stamp is re-rendered: a changed instant or any changed field still fails.

Verified by two small fixture specs signed with a TEST-ONLY key (never the real `spec-mac.key`) by the real `marker::sign` of 0.30.88 and 0.36.2 (`tests/fixtures/mac-compat/`): both verify, and a changed cwd, stop_kind, instant, removed handoff_mtime or made-up MAC fails. Removing either half makes a test fail by name. Not tested: Unix, the CLI start/stop protocol across versions, a real swap of installed binaries.

## 0.36.2 — fixed: the lane-restart host re-checks the folder-trust dialog after answering it and resends the key that was dropped (hotfix)

After the host answered the folder-trust dialog it never looked again, so one dropped key left claude waiting at the dialog (seen: `<Down><Enter>` where the Down took and the Enter was dropped). The host now re-checks the dialog every 500 ms after answering and, while it is still shown, sends ONE key chosen from where the cursor is: Enter when the cursor is on "Yes, I trust this folder", Down when it is still on "No, exit" (an Enter there would exit); at most 6 resends, each logged. Only `crates/lane-restart/src/host.rs` changes (0 `pub` lines). Verified by the lane with a fake dialog that drops the first Enter (two new tests, both fail with the change mutated out), `lane-restart` 954 passed, clippy clean on Windows and Linux; NOT run against a real ConPTY or a never-trusted folder (the lane's words). Fragment written by pm-assist: the PR carried none.

## 0.36.1 — docs: the 0.35.0 CHANGELOG entry names the unpublished 0.32.0-0.34.0; 0.36.0 and 0.36.1 are published together

0.36.0 was not published separately; its change (BREAKING: `user-request` 0.16.0 to 0.17.2, whose types are in the public API) ships in this release, 0.36.1, which also carries the sentence added to the 0.35.0 entry (0.32.0, 0.33.0 and 0.34.0 were not published separately).

## 0.36.0 — **BREAKING**: `user-request` 0.16.0 to 0.17.2 (repo ciresnave/consent); its types are in the public API (`consent::Proof` wraps `user_request::Approval`, `Proof::approval()` returns `&user_request::Approval`, `from_channel` takes `user_request::Outcome`), so consumers must move to 0.17 with it

The `user-request` dependency moves from 0.16.0 to 0.17.2 (`Cargo.toml`, `Cargo.lock`), per the standing rule to track the newest versions. Both versions still take `chrono::DateTime<Utc>`, so the `consent/real.rs` bridge (`to_ur_time`/`from_ur_time`) is unchanged and chrono stays in the root crate; RUSTSEC-2026-0543 is confined to that bridge, not closed, and the `deny.toml` ignore (expires 2026-12-17) stays until `user_request` stops taking chrono. Verified by `cargo test --workspace` (1694 passed, 0 failed), `cargo clippy --workspace --all-targets -- -D warnings` clean on Windows, and `cargo deny check advisories` ok. Not run on a real lane.

0.32.0, 0.33.0 and 0.34.0 were not published separately (crates.io has 0.31.0, then 0.35.0, read 2026-11-29); their changes (O10 B1/B2, chrono-free lane-state and lane-restart) ship in 0.35.0, together with O10 C (the library time values, apart from the `user_request` bridge).

## 0.35.0 — **BREAKING**: the `agentlife` library's time values (registry and journal records, `clock::Clock::now`, `import::parse_since` and `import::Inputs::since`, intent, marks, readiness, restore and consent entry points) are `lane_state::timestamp::Timestamp`, and `import::parse_since` returns whole seconds (`i64`), not `chrono::Duration`

O10 (RUSTSEC-2026-0543, chrono is unmaintained), root-crate stage 3 of 3, stacked on the lane-restart stages. The root crate holds no chrono value of its own any more. The one remaining `chrono` is a two-function bridge in `consent/real.rs` (`to_ur_time`, `from_ur_time`) because the `user_request` crate still takes `chrono::DateTime<Utc>` for a grant's expiry and an approval's `approved_at`; the bridge keeps every nanosecond (`a_time_crosses_the_user_request_boundary_to_the_nanosecond_and_back`, including negative instants) and the dependency is now `default-features = false`. chrono stays in the tree, and the `deny.toml` ignore for RUSTSEC-2026-0543 stays, until `user_request` moves. `lane_state::timestamp::Timestamp` gains `duration_since` (std `Duration`, nanosecond exact, zero when negative) and `plus_duration`, so the restore and down waits keep their sub-second arithmetic. On-disk state and journal files read back unchanged (RFC 3339 in, RFC 3339 out); the journal segment name is still `journal-YYYY-MM.jsonl`. Verified by the workspace tests (lane-state 88, lane-restart 952 plus 1 ignored as before, root lib 486), clippy on Windows for the whole workspace and on the Linux target for lane-state and lane-restart, and two mutations that each fail by name: the mark time-to-live direction (`marks::tests::a_waiting_mark_expires_after_its_time_to_live`) and the import age comparison (`import::tests::the_age_window_is_inclusive_and_older_files_are_skipped_with_why`). The new `Timestamp` methods were written with their tests first (red on a missing method, then green). The root crate's real-process e2e tests were run detached from a `claude` ancestor (scheduled task, interactive): `plan_properties` 4 passed, `hook_e2e` 24 passed, `launch_e2e` 7 passed (the first task ended with result 1 after `hook_e2e` and never ran `launch_e2e`; `hook_e2e` was re-run alone twice more (three runs in all, 24 passed each time), and the last run, whose wrapper wrote its post-test lines to a separate file from the test's output, kept its wrapper alive and recorded `hook_e2e exit=0`. The wrapper's lost lines happened only when it appended to the same file the test's output was redirected to, so this is a wrapper artifact, inferred from that contrast; the process holding the file was not identified. `launch_e2e` was run in its own task and passed). Not run: clippy for the root crate on the Linux target (`aws-lc-sys` does not build for it here), and any real lane.

0.32.0, 0.33.0 and 0.34.0 were not published separately (crates.io has 0.31.0, then 0.35.0, read 2026-11-29); their changes (O10 B1/B2, chrono-free lane-state and lane-restart) ship in this release.

## 0.34.0 — **BREAKING**: lane-restart's public time values (`SpecFile::written_at`, ledger `Row::timestamp`, `log::Entry::timestamp`, `HandlerSpec::expires_at`, the `wakes`, `waits`, `idle_stop`, `launcher_gate` and `lane_new` entry points) are `lane_state::timestamp::Timestamp`, not `chrono::DateTime<Utc>`; `idle_stop::Params` and `Keep::TooRecent` are whole seconds (`i64`), not `chrono::Duration`

O10 (RUSTSEC-2026-0543, chrono is unmaintained), lane-restart stage 2 of 2, stacked on stage 1 (the rest of lane-restart; stage 1 moved the ledger, log, launcher gate, handlers and host). lane-restart no longer depends on chrono and the `ts_compat` bridge is gone; the root crate adapts at the lane-restart boundary only (`written_at`, wake due times) and keeps chrono for its own values until its stage. `lane_state::timestamp::Timestamp` gains `format` (strftime in UTC), `from_utc`, `unix_millis`, `unix_micros`, `from_unix_micros` and `From<Timestamp> for SystemTime`; new `lane_state::timestamp::Date` replaces `chrono::NaiveDate` for an approval's `said_on` (still `YYYY-MM-DD`; an impossible day or a timestamp string is refused). Files on disk read back unchanged (RFC 3339 in, RFC 3339 out). **Visible text changes**: instants that chrono printed as `+00:00` now print `Z` in `approvals` (`expires=`), `waits` (the `wake:` line) and the `[NOTICE] wait-due ... when=` header, and `restart.log` and the host log notes write `Z`; nothing in this repo parses them. Verified by the workspace tests (lane-state 87, lane-restart 952 plus 1 ignored as before, root lib 485), clippy on Windows and the Linux target, and mutations that each fail by name: `parse_since` span sign (`ledger::tests::since_takes_a_time_or_a_span_and_refuses_anything_else`), handler expiry `exp > now` flipped (9 tests, e.g. `handlers::tests::is_active_treats_an_expired_handler_as_not_present`), wake jitter sign (`wakes::tests::a_wake_is_due_only_after_its_time_plus_jitter`), idle quiet-time direction (5 `idle_stop` tests). The new `Timestamp` methods were added with their tests in one step (not red first). The root crate's real-process e2e tests were not run here. Not run on a real lane.

## 0.33.0 — **BREAKING**: lane-restart's ledger `Row::timestamp` and `Filter::since`, `log::Entry::timestamp`, `HandlerSpec::expires_at`, `launcher_gate::count_spawns`/`decide`, `handlers::is_active`/`match_report`/`check_and_inject` and `notify::lane_progressed_since` take or hold `lane_state::timestamp::Timestamp`, not `chrono::DateTime<Utc>`

O10 (RUSTSEC-2026-0543, chrono is unmaintained), lane-restart stage 1 of 2, stacked on the lane-state stage: the ledger, the restart log, the launcher spawn-cap gate, handler expiry, the host start time and `lane_progressed_since` move to `Timestamp`. Files on disk read back unchanged (RFC 3339 in, RFC 3339 out). **Visible text change**: the `approvals` listing prints `expires=` as `Z`, not `+00:00` (nothing in this repo parses it). Verified by the lane-restart tests (953 passed, 1 ignored as before at each of the three commits), clippy on Windows and the Linux target, and mutations that fail by name: `parse_since` span sign (`ledger::tests::since_takes_a_time_or_a_span_and_refuses_anything_else`) and handler expiry `exp > now` flipped (9 tests, e.g. `handlers::tests::is_active_treats_an_expired_handler_as_not_present`). lane-restart still depends on chrono and `ts_compat` stays until stage 2. Not run on a real lane.

## 0.32.0 — **BREAKING**: lane-state's `LaneState::updated_at` and `SystemFacts::now` are `lane_state::timestamp::Timestamp`, not `chrono::DateTime<Utc>`

O10 (RUSTSEC-2026-0543, chrono is unmaintained), lane-state stage. New `lane_state::timestamp::Timestamp`, a newtype over `jiff::Timestamp` that serialises as RFC 3339, so every state file already on disk reads back unchanged (`an_existing_state_file_reads_back_and_rewrites_with_the_same_instant`: `Z`, nanosecond and `+02:00` forms). lane-state no longer depends on chrono. Migration for a consumer: `Timestamp::now()`, `from_unix_secs`, `unix_secs`, `secs_since`, `plus_secs`, `to_rfc3339`. lane-restart and the root crate still use chrono for their own values and convert at the lane-state boundary (`ts_compat`); they leave chrono in their own stages. Verified by the workspace tests, clippy (Windows and the Linux target) and mutations: a flipped age sign in `authorize` fails `the_age_of_a_state_file_is_judged_against_the_facts_own_clock_in_the_right_direction` (the two existing stale/future tests did not catch it, so that test is new). Not run on a real lane.

## 0.31.0 — **Breaking** (`lane-restart`: `StartPlan` gains `channel_notice` and is now `#[non_exhaustive]`), otherwise additive

**Breaking (allocated by pm-assist):** `lane-restart::StartPlan` gains the public field `channel_notice` and is now `#[non_exhaustive]`; `lane-restart` is published (0.30.88 on crates.io), so an external crate that builds a `StartPlan` with a struct literal (or matches it without `..`) no longer compiles: construct it through the crate's own constructor or add `..`.

O22: a launcher-started lane now (a) reclaims its role with `synapse claim --role` from the lane home when the cached epoch is behind the roster and the role is offline (logged; an online role is never claimed over), and (b) gets a NOTICE in its first prompt, in `start --json` (`notice`) and in the launcher log when the role is held, the reclaim failed, or online state was unread. Red-first; mutations (claim call off, notice dropped from plan) each fail the new tests by name. Not run on a real lane.

## 0.30.88 — launcher daily cap spends only on sessions that ran, one cap mail per role per day, stale `stopping` reads suspended

`docs/LAUNCHER-CAP-DESIGN.md` (PM-approved 2026-11-26, jds-kt), built:

- **A1.** `restart.log` start rows gain `ran` (additive, absent on old rows). `started:started` writes `ran: true`, `failed:spawn-failed` writes `ran: false`, a start left at the dialog writes none. The per-role DAILY cap (8) no longer counts a failed start, or a dialog-stuck one older than `SETTLE_SECS` (10 min) unless a `settle` row (`ran: true`, same `signal_id`) exists; the hourly caps and rule 5 still count every attempt. The launcher cycle writes that `settle` row once, when it sees the role online (`Source::settle`, `Engine::unsettled_online`, `Request.settled`).
- **B.** A start refused by the daily cap (`rate-daily`) is now recorded as `refused`, not `failed:spawn-failed`, so it spends no hourly budget either. The launcher mails a `[FINDING] launch-cap-hit` once per role per UTC day (`RoleRow.cap_notified_day`, set only after delivery) with the cap number and the role's last 8 outcomes, to the role's cluster PM read from the table named by `AGENTLIFE_LANE_REPORTING` (`LANE-REPORTING.md`), else `pm-platform` with a note saying so.
- **C.** `status` reads a launch spec left in `stopping` for over 15 min (`STOPPING_STALE_SECS`) with no live process as `suspended` ("stop did not finish"); the launcher already refused it as closed-on-purpose, so the two now agree. No auto-write.
- `scripts/synapsed-task.ps1 -FetchLog <v>` writes `set "SYNAPSE_FETCH_LOG=<v>"` into the generated wrapper; unset writes no line.
- **Pip's review of #304.** The "ignored a degenerate console size" note is logged once while the console stays that size (it repeated every 500 ms); a degenerate size at pty creation falls back to 80x25 and says so; the REDRAW note says it was requested (the resize thread logs `PTY SIZE REDRAW` with the outcome); `tools/mail-first-latency.py` no longer crashes on an empty population; ROADMAP O10 says 89 files with its counting rule.
- **H1 host request.** After the host answers a dev-channels dialog it creates `redeliver-<role>.request` in the Synapse home of the lane's `--mcp-config` (file name and sanitising read from synapse `lane/h1-redeliver` d7f0bdf3), so the adapter writes unacked mail again before the first prompt. A failure is a host-log line, never a failed start. Needs a published adapter with H1 to have any effect.
- **`scripts/launcher-task-wrapper.ps1`** (new, PM FIX jds-lk): the source of `%USERPROFILE%\.agentlife-launcher\launcher-task.cmd`, which was hand-written on 2026-11-13. Dry run by default; `-Write` keeps a dated `.bak-*` of the existing file and reads the new one back. `-LaneReporting` (default `C:\Projects\LANE-REPORTING.md`, absolute, ASCII, no cmd metacharacters) writes `set "AGENTLIFE_LANE_REPORTING=..."`; the installed launcher 0.30.87 ignores the variable, so it takes effect with the launcher release that carries the cap mail. Tested by `scripts/tests/launcher-task-wrapper.tests.ps1` (run by `tests/launcher_task_wrapper.rs` on the Windows leg).

Verified by unit tests (fake clock, no sleeps) in `launcher_gate`, `spec`, the launcher crate's `service` and `launcher_service`; the `-FetchLog` text by running the script's dry run with and without it. Not run against a real lane.

## 0.30.87 — host ignores a degenerate console size and redraws once; host log records the pty size; mail-before-first-turn docs and probe tool

The lane-restart host now writes the pty size at creation (and whether it came from the console or the 80x25 fallback) and every resize it applies (nudge wider, nudge back, follows the host's own console) to the host log, so a footer-only stall in a tiny pty can be traced to its source (design note docs/FOOTER-STALL-PTY-SIZE.md). Behaviour: a polled console under 10 rows or 40 columns is no longer forwarded to the pty, and a footer-only dialog still footer-only after 2 repaints gets one resize to 120x30 so the handlers can match it; an unmatched dialog is never answered. Adds docs/MAIL-BEFORE-FIRST-TURN.md and tools/mail-first-latency.py, ROADMAP O10 and O23 rows, a visible SKIP for the e2e tests under a claude ancestor, and the coderipper caller pin at 467fd259. Verified: clippy --workspace, cargo test.

## 0.30.86 — status flags a lane that resumed after a context compaction and went silent

`lane-restart status` now reads the end of each live lane's newest Claude transcript (`~/.claude/projects/<cwd with every non-alphanumeric as `-`>/*.jsonl`) and appends ` COMPACT-STALL=<N>s` when the last entry is a compaction summary (`type:"user"`, `isCompactSummary:true`) with no assistant entry after it for 600 s or more; `status --json` carries `activity.compaction_stall_secs` (absent when the lane has answered or the transcript cannot be read). Background: three lanes wrote nothing for 33-51 minutes after a "This session is being continued" entry while `claude.exe` stayed alive (PM finding 2026-11-23). The summary is matched by its fields, not its text, because the same prose appears inside quoted peer messages. Detection only: no nudge is sent yet (ROADMAP O21(b)). Verified with fixture-transcript tests; a live run over 87 roles found no stalled lane, so there is no positive control on real data yet.

lane-restart host: a launcher start (`--raw-startup`, added after the role by a start that carries a signal) records the raw terminal stream for the first 120 s and at most 1 MiB of the host log, then writes one `RAW-STREAM stopped` line. Hand starts and running lanes are unchanged (off unless `LANE_HOST_RAW_LOG=1`). Why: on 2026-11-24 two launcher starts stayed on a footer-only dialog through 5 of 5 repaints with the bytes unknown. The capture holds what the TUI paints at startup (no secret is typed there) and is deleted with the host logs after 24 h.

## 0.30.85 — host footer-repaint test: stop feeding a pty-echoed reply on Unix

`host::tests::a_dialog_footer_with_no_body_gets_repaint_requests_in_the_host_log` failed on the ubuntu CI job of main fe03f444 (job 138130494943) and again on this PR's first head, whose 10 s window therefore refuted the timing explanation. Cause, observed: the test feeds the host `ESC[1;1R` as outer stdin (the reply ConPTY needs on Windows); a Unix pty echoes it onto the screen as `^[[1;1R`, and when the echo lands AFTER the child's `echo` the screen has two lines (`Enter to confirm . Esc to cancel` / `^[[1;1R`), so `footer_only` is false and no repaint is requested ("notes: []"); when it lands first, both share one line and the test passes, hence the intermittency. The failing screen was captured on Ubuntu 24.04 (WSL) with 12 parallel copies of the test pinned to 2 cores. Fix, test-only: the reply is fed only on Windows, and the window and child sleep are back to 6 s and 7 s. No product code changed.

## 0.30.84 — wake-at registry: a stopped lane is started at its WAIT wake time

`lane-restart assert-idle` now copies a lane's valid `WAIT:` lines to `<state>/wakes.json`, and the launcher starts a stopped lane when a wake falls due (its time plus a stable per-role offset under 10 minutes), with no mail and no session. A wake goes through the same engine as a mail signal, so the 3/h per-role, 24/h overall and 8/day caps, the grant and the closed-on-purpose refusal all apply; at most 2 wake-starts per cycle; nothing is posted to Synapse; a wake refused for a cap is kept and retried, and given up after 24 h with a log note; a lane already running is not started twice. `start` drops passed entries, a wake start gets its own prompt (no mail to fetch), and `lane-restart wakes [--json]` lists pending wakes. Also (O19a): `start` logs the roster epoch beside the cached epoch and warns on a mismatch. Design: `docs/WAKE-AT.md`. Verified with fake-clock tests (`wakes.rs`, `launcher/src/service.rs`), `cargo clippy --workspace --all-targets -- -D warnings` clean; not yet run on a real lane.

## 0.30.83 — a startup dialog that shows only its footer is repainted, not left unanswered

Four launches on 2026-11-22 stopped on "a startup dialog no approval matched" with a captured screen of only "Enter to confirm / Esc to cancel". The dialog body never reached the host's screen model, and handlers run only when output arrives, so nothing looked again. The host now notices a screen that is one dialog footer line for 2 s, asks ConPTY for a repaint (the pty is resized one column wider and back, up to 5 times), and the repaint's output runs the handlers as usual. Each request is written to the host log as `REPAINT n/5` with the screen. Verified: a test with a child that prints only a footer sees the request (and fails with the repaints set to 0); a control confirms a footer with a body, a blank screen and an unrelated line are not taken for a bare footer. Not verified against a real claude dialog under load. The capture file still holds the screen as the host saw it.

A lane whose hooks stop looked the same as an idle lane: its state file just stayed at its last event (the PM found four working lanes reading `SessionStart` for hours). Every `lane-restart state <event>` now appends one line to `.lane-state/<role>.hooks.log` (`<time> <event> ok|err <ms>ms`; a hook that failed before it knew the role goes to `_unrouted.hooks.log`; 64 KiB, then one rotated generation; a write failure never fails the hook). `status` shows `hook=<N>s` (the journal's age, not moved by `assert-idle` or the launcher) beside `quiet=`, and `activity.last_hook_secs` in `--json`. A lane that is working but whose `hook=` keeps growing has dead hooks; a lane that is idle has both large. Not yet seen against the two stuck lanes: their sessions predate the journal.

Lock-only bump of `url` 2.5.8 to 2.5.9 (and `form_urlencoded` 1.2.2 to 1.2.3) so cargo-deny is green again. No source change.

## 0.30.82 — the launcher no longer lets synapsed-client start a bare synapsed at logon

`agentlife launcher` called `synapsed_client::Daemon::connect`, which STARTS `synapsed` when nothing answers. At logon the launcher ran before the daemon's own task, so it auto-spawned a daemon without `SYNAPSE_LAUNCHER_ROLES` and `SYNAPSE_LAUNCH_SENDERS`; the task's own daemon then exited on the held lock, and the launcher was refused on the launch routes (`forbidden: this role may not use the launch routes`, 30 s loop in `launcher.log`, 2026-11-21). The launcher now waits, logging every 30 s, until something accepts a connection at the address `synapsed.json` names, and only then connects; it never starts the daemon. Cause read from the PM's measurement (pid 19312 auto-spawned 04:50:47 by `agentlife.exe launcher`) and from the client source (`connect` spawns once nothing answers). Reboot case: the launcher's task and the daemon's task both start at logon in no fixed order; if the launcher is first it now waits (and keeps logging) until the daemon task has the daemon up, then connects, so the daemon always carries the task's environment. Test: waiting on an empty home creates nothing there (`spawn_daemon` always creates `synapsed-start.err` first). Not run against the real daemon; the manual `--clear` path is unchanged and still may start one.

Also: the launcher logs at start which `lane-restart` it will run (the one NEXT TO its own exe) and warns when its version differs from the launcher's. Why: on 2026-11-21 the PM replaced only `agentlife.exe` (0.30.81) in `~/.agentlife-launcher/bin`; the sibling `lane-restart.exe` there stayed 0.30.67, so a woken launchtest still got the old generic start prompt and no claim step (retest: first fetch +79.9 s, no ack at +93 s). The fix for that run is PM-side (copy the 0.30.81 `lane-restart.exe` into that `bin`).

And: the launcher log gains `cycle: decided signal <signal_id> attempt <n>` (the id ends with the mail's enqueue time, so the log timestamp minus it is the mail-to-decision wait) and `cycle: took N ms` for a cycle that decided something, to locate the ~75 s wake delay measured 2026-11-21 (enqueue 16:18:37Z, lane-restart start ~16:19:52Z; earlier run ~6 s). ROADMAP O16 records that making `lane-restart install` refresh the sibling is NOT built and needs a decision.

And (PM option B, ROADMAP O16): at start the launcher makes the `lane-restart` next to its own exe its own version: when they differ and the installed `.claude-hooks/lane-restart.exe` IS the launcher's version, it renames the old one to `lane-restart.exe.bak-<version>` (a held file moves aside), copies, reads both SHA-256 back, and puts the old file back on any failure; a source that is not the launcher's version is never copied. Every outcome is logged, a failure as `WARNING: lane-restart sibling NOT refreshed: <why>`. Tests (with two mutations tried: no copy, no version guard; both failed a test): a stale sibling is replaced and the old kept, a matching one is untouched, a mismatched source is refused, a held file (Windows share-mode 0) is reported. The held-file test was not mutated.


Rate cap and refusal log lines (PM decision 2026-11-21): the overall launcher spawn cap is 24 an hour (was 12) in both the launcher engine and `lane-restart start`'s own gate; the per-role cap stays 3. A `refused:rate` log line now ends with the counts (`role n/3, overall n/24`), so it says which cap tripped. A held start's `--json` answer gains `detail` (`held for memory: 3.1 GB free, floor 8 GB`; the same field carries any refusal's words), and the launcher logs it as `start refused: role=<r> ...`. Held-for-memory attempts never counted toward either cap (a 2026-11-21 reading that they did was wrong: 14 real spawns in the hour had reached the overall cap of 12). Tests: the rate text, the `detail` field, the overall constant.


Caller detection (pm-ants/PM finding 2026-11-21, ontologicant: `stop --self` from the Bash tool refused with "could not be found"): when no `claude` is found above a command, stderr now says why and prints the ancestry that was read (`pid (this process) > pid bash.exe > ... > (no parent of N in the process table)`), for every command that verifies its caller. The walk re-reads a real process table (3 reads, 150 ms apart) before reporting a missing parent, and passes `nohup`, `env`, `timeout`, `time`, `setsid`, `stdbuf` like a shell hop (still the nearest `claude`; a stranger such as `python` or `node` is still refused). Not reproduced: from this lane's Bash tool and PowerShell tool `stop --self --dry-run` both verify the caller, so the cause on ontologicant is not established; the printed ancestry will name it. Tests: bash in bash with wrappers, a short table read retried and bounded, the ancestry text.


Lane host log volume (PM TASK 2026-11-21, Defender recording: `.log` files were 3,096 s of scan time over 140,619 scans, the largest single cost, from `host-<role>-<pid>.log`): the raw terminal stream (`child->relay`, `relay->outer_stdout`, `outer_stdin->child`, one line per chunk) is OFF by default; the log keeps its lifecycle lines (approvals, `RAW-STREAM off|on`, screen changes in the 60 s startup window, injections, asks). `LANE_HOST_RAW_LOG=1` turns the stream on, and then it is buffered and written in one append every 3 s (or 64 KiB, or at the end of the host). A host log at 10 MB moves to `<name>.1` (two files at most). A host start deletes its role's host logs older than 24 h, and the launcher deletes every role's at start and logs the count. Not measured: the Defender scan seconds after the change (needs an installed build and a busy period; before: 3,096 s). Other per-event writers read: `launcher.log` and `restart.log` write per decision or per start, not per chunk; the agentlife journal appends one line per hook event (`.jsonl`, not in the Defender top list).

## 0.30.81 — lane windows start minimized (`LANE_START_WINDOW=normal` undoes it); gpu-run test, ERR-012

CireSnave 2026-11-19: *"I don't need to see every lane start. Is it possible to have their windows start minimized?"* `lane-restart`'s `wt.exe` launch now opens the lane's window with the fixed title `lane-<role>` (`--title ... --suppressApplicationTitle`), then finds it by class `CASCADIA_HOSTING_WINDOW_CLASS` and that exact title and calls `ShowWindow(SW_MINIMIZE)` every 250 ms until it stays minimized (at most 5 s, never a reason to fail a launch; the outcome goes to `spawn.log`). **The window is visible for about 0.5-1 s first; that is how it works, not a bug.** `LANE_START_WINDOW=normal` restores the old launch (no title, no minimize). New module `window_start`, `windows-sys` feature `Win32_UI_WindowsAndMessaging`. **Measured 2026-11-20** (scratch launches, interleaved with an untouched control): title + retried `SW_MINIMIZE` left 10/10 windows iconic at 1, 2 and 4 s, control 0/10; through the real `spawn_launch` and `lane-restart host` with a benign child, 5/5 iconic at 1, 2 and 4 s and the hosted child ran 10/10 (5 minimized, 5 normal), windows minimized 720-740 ms after the launch. **What did not work** (so not used): the start state of the process running `wt.exe` (`Start-Process -WindowStyle Minimized` 1/3 then 0/2, `CreateProcessW` `wShowWindow` 7 and 2 and `start /min` 0/1 each); a single `SW_SHOWMINNOACTIVE` 0/5; a single `SW_MINIMIZE` at first sight 0/10. **Real starts (2026-11-20, the PM ran `lane-restart start` on the scratch lane `launchtest` with this build, N=2):** both logged `window minimized after 740 ms (2 calls)` in `spawn.log` and both reached launch-to-live in 4 s; the `lane-launchtest` window was iconic when I read it (late: 42 s and 4.7 min after, not at 1/2/4 s); in start 1 the host relayed 1.9 MB of lane output while minimized, and both startup dialogs were answered by the host's handlers while minimized. Start 2's session then sat idle because the lane declined a PM self-stop `[TASK]` as untrusted (read from its host log: not a dialog, not blocked input, not caused by minimizing; start 1 acted on the same kind of message). A third real start (the PM's `wake-test-prep` start, 13:42:02Z, launch-to-live 5 s, caught by my watcher) was read at 1/2/4 s: `lane-launchtest` normal at 0.3 s, iconic at 1, 2 and 4 s, `spawn.log` `window minimized after 740 ms (2 calls)`; so one real start read at the planned times. Real-start control (`LANE_START_WINDOW=normal`): **0 run**, the test was ended at N=2. **Not measured:** keystrokes typed by a person into a minimized window, more than one real start read at 1/2/4 s, and agentlife's own `src/launch.rs` launcher (`wt -w agentlife-<k> new-tab`), which is unchanged. **Lane-run only (not repeated by the PM or CI):** the scratch and stand-in measurements above. **Also in this PR:** `scripts/gpu-run-native-test.sh` accepts the ps1's own version in the interleave log check (baracuda's ps1 is v4, the native is v3; run 14/14 with the real ps1 while the lock was free); ROADMAP O3 closed (two pwsh seen, one a live lane's shell, nothing killed); ERR-012: the 13 functions are `#[must_use]` and the 50 discarded calls are written `let _ =`.

## 0.30.80 — wake path: claim step, mail-aware start prompt, launcher cycle log; durable-timers and sub-lanes designs; cancel-test results

One day of work on branch feat/wake-path (PM TASKs 2026-11-19). **Code:** (1) `lane-new` and `lane-provision` gain a claim step so the daemon knows a new role (a never-claimed role cannot queue or wake): the roster is read first, a role it lists is never claimed again (a claim takes a role over), an unknown one is claimed from its lane home with 4 tries and 5/10/20 s back-off, and the roster is read again; an unreadable roster is an error, not "absent". (2) A lane the LAUNCHER starts for a mail signal gets the start prompt "You were started because mail arrived for you (signal ...). Fetch your inbox FIRST ...", a start by a person or a restart keeps the generic prompt; the launcher knows only the signal id, not sender or text. (3) The launcher log adds `cycle: role=<r> outcome=<started|already-running|refused:<why>|failed:<why>>` per posted result. **Docs:** `docs/DURABLE-TIMERS.md` (design; B1 the sender is not a launch sender, B2 the launcher lacks `see`, kiss wake MEASURED N=1), `docs/SUB-LANES.md` (design), `docs/RUNNER-CANCEL-TEST.md` (trigger corrected to the push form, results recorded, relayed by the PM), ROADMAP D7-D9, O6, O12 closed, O13, O14. **Verified:** `lane_new_host`, `lane_provision`, `step_claim` (38), `start::`/`launch::` (121) and the launcher crate (40) tests pass locally; the claim step was not run against the real daemon.

## 0.30.79 — docs: runner cancel test design, ROADMAP O11 and O12

Docs only: `docs/RUNNER-CANCEL-TEST.md` designs (does not run) the two-case cancel test for the humboldt runner (PM plan 2026-11-19); ROADMAP O11 (drop lettre after the Synapse email opt-in release) and O12 (the cancel test).

## 0.30.78 — security: lettre 0.11.24 (RUSTSEC-2026-0560 to -0565)

Hotfix (PM TASK 2026-11-18): `cargo update -p lettre` takes lettre 0.11.23 to 0.11.24 (and email-encoding 0.4.2 to 0.4.3), fixing the STARTTLS response injection (RUSTSEC-2026-0560), the missing dot-stuffing SMTP command injection (-0561), the EHLO-reply DoS panic and the rest of -0562 to -0565. Lock-only. agentlife sends no mail with lettre itself: it arrives through `synapse` 6.0.0-rc.123 feature `email` (via `native-base`), which agentlife and synapsed-client enable. `cargo audit` on the old lock exits 1 listing 0560-0565; on the new lock it exits 0. `cargo deny check` is clean.

## 0.30.77 — ci: deny.toml ignores RUSTSEC-2026-0543 (chrono) until 2026-12-17

PM ruling 2026-11-17 (pm-platform): chrono 0.4.45 is unmaintained (RUSTSEC-2026-0543, "No safe upgrade is available!"), so `cargo deny check advisories` failed. `deny.toml` ignores that one id with a reason and an expiry of 2026-12-17; ROADMAP row O10 tracks the move to jiff or time. After the change `cargo deny check` is clean (output in the PR body).

## 0.30.76 — docs: root ROADMAP.md

Docs only: a short root `ROADMAP.md` (PM TASK, pm-platform 2026-11-16: absent on the default branch). Done rows D1-D6 each name their proof; the lane-restart idle_stop (6) and lane_new (56) tests were run at d4c7323 and pass. Open rows O1-O9 carry state and owner. `docs/ROADMAP.md` keeps the history.

## 0.30.75 — Fixed: lock Debug output redacts the token; SPDX headers

CodeRipper 0.47.5 findings on this repo, fixed: SEC-012 (`FileLock`, `RestoreLock`, `RestoreLockGuard` derived `Debug` printed their `token`; they now print `<redacted>`, with a red-first test each that names no value in its failure message), SUP-016 (SPDX header on the six `.rs` and three shell files that lacked one (the two gpu-run scripts and tools/golden-lane-restart.sh), including `crates/gpu-run`), ERR-012 (the `write_handoff` helper in lane_stop.rs tests returned a time every caller discarded; it returns nothing). GOV-010 and TYP-007 (style) are left for later.

## 0.30.74 — Changed: portfolio checks run CodeRipper 0.47.5

CI pins the shared portfolio workflow at coderipper c72a6e0 (coderipper#356), which installs CodeRipper 0.47.5 (was 33cc3b7, 0.43.49). `tools/migrate-rule-ids.py --dry-run` from that SHA reports nothing to migrate: this repo names no renamed rule. The Portfolio job of this PR is the evidence for new findings.

## 0.30.73 — Fixed: gpu-run bash harness no longer races the holder start

`scripts/gpu-run-native-test.sh` waited a fixed 1 s for the first holder to take the lock; on a loaded host the exe took longer to start, so the "B waited / WAIT logged" check failed 1 run in 3 against the installed release exe (measured 2026-11-15). It now polls for the lockfile (up to 10 s). 5 runs in a row pass after the change; the exe itself is unchanged.

## 0.30.72 — Added: native Windows `gpu-run` exe (no PowerShell)

Added `gpu-run`, a native Windows exe (crates/gpu-run) of baracuda/fuel `scripts/gpu-run.ps1` v3: the same `Global\gpu-run` mutex and ACL, the same `%TEMP%\gpu-run.lock` and `gpu-run.log` lines, `GPU_RUN_HELD` nesting, abandoned and stale-lock reclaim, so GPU jobs start without PowerShell. Measured: 0.09 s to start while `powershell -NoProfile -Command 1` hangs over 60 s on the Defender-frozen host. A bash harness (`scripts/gpu-run-native-test.sh`) tests it; the interleave with the ps1 is skipped when PowerShell cannot start. The fuel/baracuda copies are untouched.

## 0.30.71 — SUPERVISION-DESIGN 8a rewritten for CireSnave's board 437 ruling (idle is a state, N and M learned, only the PM excluded)

Idle is now a state (judged externally or asserted by the agent) and quiet time only a further check that can delay a stop; N and M are measured and adapted per lane with the first guesses (30 min, 60 min) as initial values; the only exclusion is the PM; the dry-run day stays; a stopped lane is noticed through the ledger. `idle_stop.rs` comments follow. Docs and comments only; the adaptation, gatherer and ledger writer are not built and every number is UNMEASURED.

## 0.30.70 — runners clean up after every job: job-completed hook, apply and measure scripts

CireSnave 2026-11-14: runners of every type must clean up after each run. `scripts/runner-job-cleanup-hook.ps1` is a `ACTIONS_RUNNER_HOOK_JOB_COMPLETED` hook that empties `_work`, `_temp`, `cargo-target`, `cargo-home`, `cb`, `npm-cache` and `playwright-browsers` inside the runner dir it sits in (it refuses a folder without `config.cmd`; a junction is removed as a link). `gh-runner-setup.ps1` copies it into each runner dir and puts the hook path, `CARGO_TARGET_DIR`, `CARGO_HOME` and `CARGO_BUILD_BUILD_DIR` in that runner's `.env`, all INSIDE the runner dir (CARGO_HOME moved from `<Root>\cargo-home`; a re-arm already deletes and re-extracts the dir). `scripts/runner-cleanup-apply.ps1` does the same for the three owner-run runners (idempotent `.env` edit, never printed, only idle listeners restarted) (it also deletes the leftover `bin.<x.y.z>`/`externals.<x.y.z>` self-update copies, about 0.7 GB per runner) and `scripts/runner-measure.ps1` is the elevated read-only size report. Verified by `tests/runner_cleanup_hook.rs` (real process) and the extended env tests; the setup script's other test files still pass. UNMEASURED: a live job through the hook, the elevated measure run, the apply run on the live runners.

## 0.30.69 — lane-restart: `idle_stop::verdict`, the pure dry-run rule for the idle soft stop

`crates/lane-restart/src/idle_stop.rs` decides, from inputs a caller gathers, whether a lane WOULD be soft-stopped (SUPERVISION-DESIGN 8a) and lists every reason it stays up. It reads and stops nothing, and the five numbers (N, N2, W, K, M) have no default: they await CireSnave's ruling on board 437. The self-idle assertion is the existing `assert-idle`, which any later busy hook clears, so `LaneState::is_idle` is the "asserted and quiet since" test; no new tool call was needed. Six unit tests: a never-asserted lane is never stopped, mail resets the quiet clock, K wakes need N2, a WAIT due inside M blocks, all seven reasons are reported together.

## 0.30.68 — the identity many-rounds test reports what held a pid when a killed child is not NotRunning

Test only, no behaviour change. `identity::tests::a_killed_child_is_never_a_different_exe_over_many_real_rounds` failed once on a
Windows CI leg of #283 (`1 of 320 killed children were not NotRunning: [Same]`, issue #284) and passed on rerun. It could not be
reproduced locally in 7520 real rounds (4 and 8 threads; pids were reused in about 7.8 % of rounds but never within the same start
second, so the same-second pid recycle hypothesis has no support). Each non-`NotRunning` verdict now carries the recorded identity,
what held the pid at that moment, and what held it 50 ms and 500 ms later, so the next occurrence says whether a live holder stayed
(a recycled pid) or a dead process was still listed. Verified: the test passes locally; the cause is NOT found.

— lane: agentlife

## 0.30.67 — the launcher re-reads `lazy_enabled` every cycle and takes a `synapse_home` key

Measured 2026-11-13: the scheduled launcher task has no `SYNAPSE_HOME`, so it exited 1 until a wrapper script set it, and the wake
switch was read once at start, so flipping it needed a kill and restart. New config key `synapse_home` (`<home>/config.json`, empty =
`SYNAPSE_HOME`, else the platform default) is used by `launcher` and `launcher --clear`. The wake switch (`lazy_enabled`) is re-read every
cycle: a change is logged, an unreadable config reads as OFF, and while it is off the real mechanism (now always built) answers `wake-off`
and spawns nothing. Verified: a test that turns the switch on and off again and drives the switched mechanism, the config key tables, clippy
`--workspace --all-targets`; not run live. `docs/LAUNCHER-SERVICE.md` lists the grants the launcher role still lacks.

— lane: agentlife

## 0.30.66 — `launcher --clear <role>` re-raises a refused launch signal; the start line says whether the wake path is on

Measured 2026-11-13: Synapse keeps a refused launch signal terminal (its id is the role plus the enqueue time of the
oldest queued message), so mail sent behind it raises nothing; only the launcher role can re-raise it, with
`POST /v1/launch-clear`. `agentlife launcher --clear <role>` (repeatable) does exactly that as the launcher role, prints the
result and exits, needs no instance lock and starts nothing. The launcher's start line no longer says "notifier-only" whatever
the config says: it prints whether the wake path is ON or OFF and where `lazy_enabled` comes from (flag, `AGENTLIFE_LAZY_ENABLED`
or `<home>/config.json`, not `~/.overmind/lane-restart.json`). An unreadable registry now answers the conditional refusal `registry-unreadable` (the launcher clears it itself once the registry reads
again) instead of the terminal `unknown-role`. Verified: parser tests for `--clear`; the live call is run by
the lane that measures the wake. Not done here: re-reading `lazy_enabled` each cycle and a `synapse_home` key.

— lane: agentlife

## 0.30.65 — `install-task` also registers the launcher task

`agentlife install-task --register` (and `--remove`, and the printed XML and systemd unit) now include a third task,
`agentlife-launcher`: `agentlife launcher` from logon, restarted every minute on failure (999 attempts, the scheduler's
maximum), a second instance ignored. `--only <logon|unlock|launcher>` limits `--register`, `--remove` and the printout to one task (default unchanged: all three),
so the launcher can be registered without the restore-at-logon tasks. Until now the launch-on-message service had no task and ran only when started by
hand. `docs/LAUNCHER-SERVICE.md` records CireSnave's 2026-11-13 standing consent for soft-stopped lanes, the
`lazy_enabled` switch and the `SYNAPSE_LAUNCH_SENDERS` allowlist. Verified: a unit test for the XML (logon trigger,
`launcher` argument, restart settings, no restore, the two restore tasks not restarted). The task itself has not been
registered or run.

— lane: agentlife

## 0.30.64 — SUPERVISION-DESIGN.md records the board 435 rulings and the idle-stop rule

Docs only. Section 8 is now marked ruled (CireSnave, board 435, 2026-11-13); question 3 changed, so the idle bullet in
section 2 is amended and new section 8a rewrites the idle-stop rule: idle is self-asserted by a tool call from inside the
agent, and only the duration is derived (a minimum quiet time and a flap guard, so a lane contacted every minute or two is
not stopped and restarted). The numbers N, N2, W, K, M are proposals, UNMEASURED, put as numbered questions. No code.

— lane: agentlife

## 0.30.63 — docs: `SUPERVISION-DESIGN.md` records what Synapse already offers for the event contract

Section 4 and question 2 of `docs/SUPERVISION-DESIGN.md` now state what was read at synapse `origin/main` on 2026-11-13 instead of deferring to the Synapse lane: rooms exist but deliver only to online members, the daemon path has no per-sender send rule, and a new `[LIFECYCLE]` tag must be added to `MESSAGE-FORMATS.md` and the daemon's lint key table. The recommendation for question 2 changes from "until Synapse offers fan-out" to "one message per subscriber; rooms later". Docs only.

## 0.30.62 — docs: `docs/SUPERVISION-DESIGN.md`, the design note for one common supervision layer

Added `docs/SUPERVISION-DESIGN.md` (PM TASK 2026-11-13, CireSnave's standing direction of 2026-10-31): the core/adapter split read off `docs/SUPERVISION-INPUTS.md`, the `[LIFECYCLE]` event contract over Synapse (spec and ledger are the record; events are at-least-once notifications of a state already read back), per-agent-kind adapters (Claude Code, OverMind, Ollama, Lightbulb/Fuel, remote, the last four marked UNVERIFIED where unread), what `lane-restart`, AntSpawn and AgentLife each keep, a four-slice migration that never breaks `lane-restart`, and nine numbered decisions for CireSnave, each with a recommendation. Design only: no code, no behaviour change. Verified: every cited fact traced to the inputs note; links and section numbers checked by reading.

## 0.30.61 — gh-runner-setup.ps1: ephemeral registration works (separate config.cmd arguments); runner .env blanks RUSTC_WRAPPER

The first live `-Rearm -Apply` failed: config.cmd refused "Unrecognized command-line input arguments ... 'replace --ephemeral'", because the call built `--replace$ephFlag` with a leading-space flag and PowerShell passed ONE argument. The same call serves plain `-Apply`, so every ephemeral registration failed. The argument list is now built by `Get-ConfigArgs`, one element per argument. Verified by `scripts/tests/gh-runner-setup-ephemeral.tests.ps1` (the array, and a stub config.cmd that echoes each argument it receives). The runner `.env` now also sets `RUSTC_WRAPPER=` (empty): a machine-level sccache wrapper under one user's profile is unreadable by the runner account and failed every cargo step of mlmf's first job (run 43457440425). `gh-runner-setup-env.tests.ps1` asserts the empty line. It also sets `CARGO_BUILD_BUILD_DIR=<runner dir>\cb` so a job never depends on the machine config's `C:\cb` build-dir; UNMEASURED (an old cargo may ignore the variable), the PM measures it after the re-arm.

## 0.30.60 — `gh-runner-setup.ps1`: runner `.env` puts Git bash before the WSL launcher and gives jobs Rust; probe as the account

The first mlmf job (2026-11-12) died before any test: `shell: bash` resolved to `C:\Windows\System32\bash.exe` (the WSL launcher, no distribution installed) and `dtolnay/rust-toolchain` failed the same way. `<runner dir>\.env` now carries `PATH` (Git `bin` and `usr\bin` first, then `C:\rust\.cargo\bin`, then the machine PATH without repeats), `RUSTUP_HOME=C:\rust\.rustup` (the shared toolchains) and `CARGO_HOME=<Root>\cargo-home` (the account's own cache, so a job cannot write into the shared `.cargo`); `-GitRoot` and `-RustRoot` override the defaults and `-RustRoot ''` leaves Rust out. After the service read-back the script runs a probe AS the account (`Start-Process -Credential`, Secondary Logon, with the `.env` values): bash must resolve under Git's root, `bash -c "echo ok"` must print `ok`, and `cargo`/`rustc --version` must run; any failure stops the run with the probe's output. With `-Rearm` (#272) the one existing command fixes an installed runner. Verified by `gh-runner-setup-env.tests.ps1` (pure functions, plus the generated environment run under a real process as the current user: Git's bash first, bash, cargo and rustc run; dropping the Git-first entries turns 5 checks red). NOT measured: the probe running as a `ghr-*` account (needs an elevated run), and that the runner's Listener applies a `PATH` from `.env` (it applies `PSExecutionPolicyPreference` from it, measured 2026-10-17).

## 0.30.57 — `gh-runner-setup.ps1 -Rearm`

`-Rearm -Apply` re-arms an ephemeral runner that has taken its one job: one elevated run and ONE registration token, same account and labels. Per `-Repo` it stops and deletes the runner's service (read back absent), deletes the runner directory (read back absent), then does the normal `-Apply` (rotate the account password, extract the hash-checked release, register, read the service back). It never calls `config.cmd remove`, so it does not depend on how that behaves for a runner that already unregistered itself (not measured). `Get-RearmPlan` refuses a directory that is not a direct child of the account's root, holds no `config.cmd`, or whose service logs on as another account, before anything is touched. The dry run prints the plan. Verified by `gh-runner-setup-rearm.tests.ps1` (11 checks on real temp directories and fake services; deleting the direct-child guard turns the grandchild check red). NOT measured: a live `-Rearm` (service delete and directory removal against a real runner), which needs an elevated run.

## 0.30.59 — docs: `RUST-ACL-STAGE2.md`, the plan to tighten `C:\rust`

A plan, nothing run (board 429): which Rust runner accounts write under `C:\rust\.cargo` today because the machine `CARGO_HOME` is inherited, the per-runner private `CARGO_HOME` step (manual `.env` edit and service restart for a registered runner, `-Rearm` for one that has taken its job), then the `icacls /save` backup, the tightened ACL, the read-backs (with a deny control) and the restore line. Read from the service registry, the ACLs and each repo's workflows on 2026-11-12; unmeasured items are marked in the text.

## 0.30.56 — `lane-new --no-start`

`lane-restart lane-new <role> <repo> --no-start` runs steps 0 to 6 (repo, seed, MCP config, launch spec, soak list, Synapse identity) and skips step 7: the spec stays `suspended` and step 8 prints the `lane-restart start` command for the PM. The flag changes the plan hash, so a dry run with it cannot be applied without it, nor the reverse (a lane meant to wait cannot be started by a mistyped apply). Verified by a fake-host test that asserts `start` is never called, the spec is `suspended`, both cross-applications run nothing, and the control without the flag starts the lane.

## 0.30.55 — tests: Rust 1.100 (`ExitCode` must_use; example path under the new build layout)

Rust 1.100.0 (released 2026-11-09; CI picked it up 2026-11-12 19:28Z, replacing 1.99.1) broke two things in the tests, the second hidden behind the first. (1) `std::process::ExitCode` is now `#[must_use]`, so `clippy --all-targets -D warnings` failed on `crates/lane-restart/src/app/host_cmd/tests.rs:94`; the test now writes `let _ = run_with(...)`. (2) Cargo 1.100's build layout puts test executables under `target/<profile>/build/<pkg>/<hash>/out/`, and `tests/hook_e2e.rs` and `tests/launch_e2e.rs` found the `fake_claude`/`fake_host`/`fake_conhost` examples as `<test exe>/../../examples`, which is no longer `target/<profile>/examples`: 29 tests (24 + 5) failed with "the fake_claude example is not built". They now anchor on `CARGO_BIN_EXE_agentlife` (the built binary, which stays in `target/<profile>`) and take its sibling `examples`. Verified with cargo 1.100.0: `cargo test --workspace` failed those 29 before and the whole workspace passes after; clippy `--all-targets` and the Linux-target clippy are clean.

## 0.30.54 — `agentlife launcher` runs from a role-only Synapse home (PM FINDING 2026-11-12)

`launcher_service::account_of` fell over in a home made by `synapse id provision` (role keys and certificate, no account key): `Keystore::open` needs the account key, so `agentlife launcher --init-store` and `--once` both stopped with "no account". It now falls back to `<home>/account/name` when the keystore will not open, as the Synapse adapter does; an account home still answers from its keystore, and a home with no account, an empty name file, or a name that would break a `role@account` address (`@`, whitespace, a path separator, a control character) is still refused. Tests: the name-file read, and the two refusals. Not run: against the live daemon (the PM's step 4 repeats on the installed build). Not breaking.

## 0.30.53 — CI: portfolio workflow repinned to coderipper 33cc3b7

- **The `portfolio` caller job is repinned to coderipper 33cc3b7 (coderipper#307), which installs CodeRipper 0.43.49** (was 4bcf55e, 0.43.41). Advisory check, not required; no rule is silenced.

## 0.30.52 — CI: one changelog fragment per PR

- **Changelog fragments and a stamp script (PM order of CireSnave 2026-11-12).** `tools/stamp-version.py`, `tools/check-fragment.py`, the `changelog-fragment` workflow and `changelog.d/README.md` are adopted from the portfolio kit: a PR carries one `changelog.d/<topic>.md` fragment and no version edit; the PM stamps the version at merge. This PR carries a fragment itself so it does not collide with open version bumps. Verified with a throwaway fragment and `stamp-version.py 99.99.99 --dry-run`.

## 0.30.51

- **CI: the portfolio workflow is repinned to coderipper 4bcf55e (coderipper#303), which installs CodeRipper 0.43.41** (was b45eb41, CodeRipper 0.10.0). Advisory check, not required; no rule is silenced. Version 0.30.51 is provisional (the PM allocates).

## 0.30.50

- **`gh-runner-setup.ps1 -Remove -RemoveAccount`, slice 4 (ROADMAP row 8; `docs/RUNNER-ACCOUNTS.md` T7).** After the runners are removed and the service is read back as absent, the local account is deleted only when no other service still logs on as it (the service list is re-read after the removal; `.ccount`, `COMPUTERccount` and any case count). Built-in accounts and the person running the script are refused in the dry run, before any runner is touched; `-RemoveAccount` without `-Remove` is refused. An account still in use is kept and the services named. `Get-AccountRemovalPlan` is tested on fake service objects (15 checks); the real `Remove-LocalUser` needs elevation and was not run. Never run with `-Apply`.

## 0.30.49

- **`gh-runner-setup.ps1 -PrintMigration`: the printed migration of a shared root, slice 3 (ROADMAP row 8; `docs/RUNNER-ACCOUNTS.md` T6).** With `-Root` naming a shared root it reads which service runs from each runner directory under it and as which account (a service that logs on as LocalSystem or a non-local account is refused, not guessed), then PRINTS the elevated `icacls` commands in the safe order: each directory detached from the root and granted to its own account, every runner account removed from the root, the root left to SYSTEM, Administrators and the invoker. Read-only, nothing is run. **T6** executes that plan on real ACLs in a temp directory built the way the old script built a root (both accounts Modify on the root, inherited): before, a directory lists both accounts (control); after, each lists only its own, the root lists neither, and no foreign principal is left. **Measured on the live machine (read-only, 2026-11-10):** `C:\gh-runner` is already in the planned end state and the other runners already live in their own roots, so nothing is left to migrate here today. Also fixes a stray tab in two comments of the script. **Not built:** `-RemoveAccount`. **Never run with `-Apply`.** Version 0.30.49 is provisional (the PM allocates).

## 0.30.48

- **`gh-runner-setup.ps1`: a root per account, slice 2 (ROADMAP row 8; `docs/RUNNER-ACCOUNTS.md` T3).** The default `-Root` is `C:\gh-runner-<account>` instead of the shared `C:\gh-runner`, whose root-level Modify grant let every runner account rewrite every other runner's binaries. `-Apply` now REFUSES a root that already grants any principal besides SYSTEM, Administrators and the account (`Get-RootForeignPrincipals`), before anything is changed, and the ACL step is `Set-RunnerRootAcl`. The dry run prints `root plan:`. **Tests:** T3 in `gh-runner-setup-account.tests.ps1` runs both functions on real ACLs in a temp directory (Backup Operators and Replicator stand in for two accounts, since an account cannot be made without elevation): neither root lists the other principal, and a mutation (the second principal granted on the first root, the old shared-root shape) is reported. The shared `C:\gh-runner` must now be passed as `-Root` for `-Remove` or `-CheckAclsOnly`. **Not built:** the printed migration for the three live runners (slice 3), `-RemoveAccount`. **Never run with `-Apply`.** The invoking user's own entry (CI's `runneradmin` appears on a fresh directory) is not counted as foreign. Version 0.30.48 is provisional (the PM allocates).

## 0.30.47

- **`gh-runner-setup.ps1`: one account per runner, slice 1 (ROADMAP row 8, PM RULING 2026-10-30; `docs/RUNNER-ACCOUNTS.md` T1, T2, T4, T5).** `-Account` no longer defaults to the shared `gh-runner`: with exactly one `-Repo` it is `ghr-<repo>`, cut to the 20-character limit as 15 characters, a dash and a stable 4-hex suffix of the repo slug (two long names cannot collide); with more than one `-Repo` it is required. **An existing account that a service already logs on as is REFUSED** before its password is touched (`Assert-AccountReusable`, called before `Set-LocalUser -Password`), because rotating it means pushing the new password into each service through `Win32_Service.Change`, which has never run on a live service; `-RotateShared` is the explicit way to the old path, and an existing account with no services is rotated as before. **Groups are listed, never defaulted:** `-AddToGroup <name> -Because <reason>` adds the account to one named local group and cuts the reason into the account description (48-character limit); Administrators, Remote Desktop Users, Users, Everyone, Authenticated Users and Guests are refused; the dry run prints `group memberships: none` or the group and why. **Tests:** `scripts/tests/gh-runner-setup-account.tests.ps1`, 39 checks, run by `tests/runner_setup_account.rs` on the Windows leg: the name rules (with a 21-character control), the refusal (and a mutation check that removing the guard call from the script text is caught, plus the order of the guard against `Set-LocalUser -Password` read from the source, since nothing here can run it), the group rules, and a dry run that creates no account and no directory (controls: a real account is found by the same query, an absent one is not). Found by the test, fixed: `@($null).Count` is 1 in PowerShell, so a null dependents list read as one dependent. `gh-runner-setup-acl.tests.ps1` now passes `-Account` where it needs one (two repos; the "is the account itself" refusal) and checks that `-Account` has no literal default. **Not built:** `-RemoveAccount`, the per-account root (slice 2), the printed migration for the three live runners (slice 3). **Never run with `-Apply`** (not mine to run); the real `New-LocalUser`, `Add-LocalGroupMember` and service paths are untested by design, as the doc says. Version 0.30.47 is provisional (the PM allocates).

## 0.30.46

- **Tests only (ROADMAP row 7): `a_hand_started_agent_started_again_after_its_process_died_is_one_agent` waits for the first stand-in to leave the process table before starting the second.** It was red once on Windows CI (run 41128992581 attempt 1, `sessions.len()` 1 where 2 was expected) and green on the rerun of the same SHA. `Child::wait` returns at the OS's exit report, but on a loaded shared runner the process table can list the pid a moment longer, so the second `SessionStart` could see the first as alive and treat it as the same session. New `Rig::run_until_gone` waits (50 ms polls, 60 s cap, a loud assertion at the cap), used for the first run only. **Cause is the roadmap's hypothesis, not instrumented here:** the flake was not reproduced, so the next red of this test is the evidence either way. No `#[ignore]`, no retry. Version 0.30.46 is provisional (#261 is 0.30.45; the PM allocates).

## 0.30.45

- **`SessionEnd` logs how long each step took (issue #233, PM [TASK]).** The hook log line gains `[steps claude_pid N ms, start_time N ms, pointer N ms, registry_update N ms, journal N ms]` (`registry_scan` appears only when the pointer misses). Why: on CI a `SessionEnd` took 1534 ms against the documented 1500 ms budget with `+snapshot to 8 ms`, and that number is taken BEFORE `SessionEnd`'s work (it never snapshots), so it says nothing about where the time went; the next slow run now names the step. **No budget changed, no behaviour changed;** the existing `total N ms` parse is unaffected. **Tests:** a unit test (`timed_steps_are_reported_by_name_and_emptied_by_the_read`) and the existing SessionEnd end-to-end test now requires the log line to name `registry_update`. Version 0.30.45 is provisional (0.30.44 is #260; the PM allocates).

## 0.30.44

- **Tests only (issue #233): the `hook_e2e` stand-ins that must still be alive when `list` looks are held 300 s, not 30 s.** Two tests spawned a stand-in `claude` with `--fake-hold 30` and then ran several processes before asking `list` for `running`; a whole-file run under load took 119.8 s (idle about 16 s), so the stand-in had exited and `stopped` was the right answer to a question asked too late. Both stand-ins are killed by the test at its end, so a longer hold costs nothing. No `#[ignore]`, no retry. **Not fixed, still open in #233:** the second observation there (`session_end_stamps_the_reason...`, hook own time 4850 ms against the documented 1500 ms budget) is a different bound, the hook's contractual budget, which I did not widen; its cause is unverified. Version 0.30.44 is provisional (PM allocates).

## 0.30.43

- **`specs audit`: an account-home role's certificate age is INFO, not a failure (PM [TASK], Synapse lane's explanation).** agentlife, overmind, pm and synapse run from the account home and hold the account key; their certificates last 24 h and the adapter's `load_role` re-makes one with under 12 h left (every claim path calls it), while the daemon checks a certificate only at claim, so a session that claimed before expiry stays online with an aged `cert.pem`. The audit read only `cert.pem` and reported those healthy roles EXPIRED. A home holding `account/account.key.pem` now reports an expired or near-expiry certificate as a new `Info` finding ("renews on next start"): it fails nothing and counts as neither a failing nor a warning row. A role-only home (the lane homes) keeps failing when expired and warning near expiry; a missing certificate still fails everywhere. `Severity::Info` and `AuditRow.account_key` are new in the `--json` output; the daemon is not touched. Tests: full-home expired/near-expiry is Info online and offline, role-only still Fail/Warn, an Info row is clean.

## 0.30.42

- **`github-app-setup.ps1 -Owner <account> -OwnerType Organization|User` (PM [TASK], option B for the runner App on `ciresnave`-owned repositories).** The existing App is organization-owned and private, so it can never be installed on a personal account; the script can now create a second, user-owned App. `-Owner` (old name `-Org` still works) and `-OwnerType` choose the page the manifest is posted to (`/organizations/<owner>/settings/apps/new`, or `/settings/apps/new` for a User) and the permissions: a User App asks `administration: write` + `metadata: read` and no organization permission; the Organization App's manifest is unchanged. A User App's default name is `AntSpawn Runner Personal` (the first name is taken). `-RepoAdminFallback` is refused for a User App. The two Apps share one `-KeyDir`: `-Apply` refuses a second App for the same owner and kind (metadata `owner`, `owner_type`; older files `org`), not one for another. `-Verify` takes owner and kind from the App's metadata unless told, checks the owner's installation against the right permissions, and now records **every** installation (`installations`: id, account, target_type) while `installation_id` stays the owner's. Tests (`scripts/tests/github-app-setup.tests.ps1`, against the stand-in GitHub) add the User dry run and manifest, the User apply beside the organization key (which stays byte-identical), the second-apply refusal, two keys needing `-Slug`, and `-Verify` for a User install, a missing permission, an organization-only install (known-bad), and several installations; two mutations (record only the owner's installation, never post to `/settings/apps/new`) each fail tests. **Docs corrected:** `docs/GITHUB-APP.md` now says plainly that the existing App cannot install on a personal account, and that `-RepoAdminFallback` never served `ciresnave`-owned repositories (it only added administration to the organization App); `docs/RUNNER-REREGISTRATION.md` likewise. **Dry run only: no `-Apply`, no key, no GitHub call, no change to the existing App.** That GitHub refuses a private App's install on another account is GitHub's documented rule, not something seen here; the first real `-Verify` is the measurement.

## 0.30.41

- **Linux `gpu-run.sh`: SIGQUIT measured (PM follow-up to #256).** New test **T16** compares the child's whole `SigIgn` mask with the mask of the same command run directly, so it works where the environment already ignores QUIT on entry (WSL does). Against a mutant with the old `"$@" &` line it is red (`0x6` added: INT and QUIT; WSL2 Ubuntu 24.04); against the real script it is green, 29/29. So the old script did ignore SIGQUIT in the child, and the fix removes that: what 0.30.40 left as "the manual's word" is now measured. No script change. Native CI evidence is this PR's `gpu-run` job.

## 0.30.40

- **Linux `gpu-run.sh`: two real defects fixed, checked before fixing (PM [TASK], Fuel's review of #189).** The script's child ran as `"$@" &` without job control, which gives it **`/dev/null` as stdin** and **SIGINT ignored** (WSL2 Ubuntu 24.04: stdin `/dev/null` vs a pipe in the foreground control; an async `sleep` survived `kill -INT`, a plain subshell child died; `SigIgn` `0x6` vs `0x4`). Now `( trap - INT QUIT; exec "$@" ) <&0 &`. New tests **T14** (stdin) and **T15** (SIGINT to the wrapper) were red against the old script and are green: 27/27. SIGQUIT is the manual's word only: WSL already ignores it on entry, so it is not measured. **The scripts moved out of `docs/LINUX-GPU-RUN-SLICE1.md` into `scripts/gpu-run.sh`, `scripts/gpu-run-test.sh`** (LF via `.gitattributes`) plus **`scripts/gpu-run-system-test.sh`** (root-only: real `/run/lock` tmpfs, a second user, `fs.protected_regular=2` with a control) and a new CI job **`gpu-run`** (ubuntu-latest, not yet a required check, PM's call). **Design item 7 was wrong and is corrected:** `baracuda-forge` takes no slots (0 hits for `slot` in forge, build and cutlass-sys at baracuda 35060e3a; the same grep finds `fs2`); the open question about moving forge's slot code is answered "nothing to move". The system test was not run locally (needs root, changes users and a sysctl). **Its first CI run (native Linux 7.0.0-azure, unit suite 27/27) found three things, all fixed here:** (1) `gpu-run.log` and `current.json` were created 0644, so a second user in the shared group could not append to the log (`log()` swallowed the error: every later user's lines were silently lost) or overwrite a crashed holder's `current.json`; now created `umask 002` in a subshell (the child keeps its umask) and `current.json` is `rm -f`'d first. (2) The design's reason for the read-only open was overstated: the kernel exempts a file owned by the directory's owner, so the root-owned lock the tmpfiles line creates is **not** protected by `fs.protected_regular`; only a user-created file is (system test S1a/S1b/S6). (3) My S0 check used `findmnt` on a directory that is not a mount; now `stat -f`. tmpfs, the second user and `protected_regular=2` are proven only when the `gpu-run` job is green on this head.

## 0.30.39

- **Linux port P10, hook origin: a `claude` started by hand under a Linux terminal is `Origin::Hand`, not `Other`.** `lane-state::platform::names` gains `TERMINAL_HOSTS` / `is_terminal_host` (the Windows names `hook.rs` kept privately, plus `gnome-terminal-server` and its 15-character truncation, `konsole`, `xterm`, `kitty`, `alacritty`, `wezterm-gui`, `tmux`, `sshd`); `hook::classify_origin` uses it. A host launch (`lane-restart`/`agentlife` as the first non-shell ancestor) is still `Host`, and a terminal not in the list is still `Other`, never a wrong `Hand`. Tests: the new names test and the extended `origin_is_classified_from_the_first_non_shell_ancestor` (Linux chains). ⚠️ The Linux names are the emulators' documented process names and are NOT measured on a real box (`PORT-LINUX-PLAN.md` section 8). **Not changed, on purpose:** `tab_close.rs` (`TERMINAL_SHELLS`/`TERMINAL_HOSTS`) stays Windows-only: it kills a shell, the Linux names are unmeasured, and emulator support was dropped by ruling (CireSnave 2026-10-14). ROADMAP row P6b corrected to built (it shipped in #86). **Lockfile only (PM go 2026-11-05): `inout` 0.2.3 -> 0.2.5**, because 0.2.3 was yanked (`cargo deny` warning); newest-deps rule. **`deny.toml`: one advisory ignore, `RUSTSEC-2026-0441` (`pin-utils` unmaintained, via synapse -> async-imap 0.12.0), PM ruling 2026-11-05; owner the synapse lane (synapse#318); remove when a synapse release without async-imap 0.12.0 is the one we depend on.**

## 0.30.38

- **Docs (PM [TASK] fleet-spec-tooling, slice 6): `docs/SYNAPSE-ROLE-ENV.md`, whether one user-level Synapse entry could serve every lane.** The adapter takes its role from `SYNAPSE_ROLE` (run with an empty temp home and a closed port: role and home resolved, failure only at "synapsed is not running"; control without the variable: usage, exit 2). It cannot derive its home from the role (`--home`, else `SYNAPSE_HOME` or one platform default), so the home must come from outside: `${LANE_ROLE}` inside a path in the entry's env, or lane-restart exporting `SYNAPSE_HOME` beside the `LANE_ROLE` it already sets. Not verified: that Claude Code expands `${LANE_ROLE}` in a user-scope entry (needs a session, which claims a role); the document gives the safe test. Lanes on the shared pilot home would need a different home from per-lane ones. No code changed.

## 0.30.37

- **`lane-restart specs set (--role R... | --all) [--model] [--permission-mode] [--remote-control] [--add-arg]... [--remove-arg]... [--dry-run]` (PM [TASK] fleet-spec-tooling, slice 3).** Changes the recorded launch fields that `specs synapse-only` and `specs both-channels` do not own, across named roles or every recorded one. Writing is PM only; `--dry-run` writes nothing and any caller may run it. Refused, the role untouched: any model but an explicit `sonnet` or `haiku` (no Opus; CireSnave 2026-10-08), `bypassPermissions` (or any mode but default/acceptEdits/auto), a channel flag, `--model`/`--permission-mode` or `--dangerously-skip-permissions` as an argument, a removal of an argument the spec does not carry, and a result that `SpecFile::check` says would not launch. One backup per spec, `<role>.launch.json.pre-set`, written once and never overwritten. `write_atomic` signs a soft-stop spec and the command reads it back and refuses (naming the backup) if the stop kind no longer reads as it did. With `--all`, refused roles are skipped and named and the exit is 0 only if none was. Ledger kind `set`. New: `spec_set.rs`; tests use temp directories only.

## 0.30.36

- **`lane-restart lane-provision <role> [--apply --plan <hash>]` (PM only): Synapse for an existing lane (PM [TASK] fleet-spec-tooling, slice 5).** Six lanes had no Synapse identity or `mcp.json`, so `specs both-channels` refused them and their mail queued unread (the PM provisioned eight by hand on 2026-11-04). For a role with a recorded launch spec, and with no repo, checkout or new spec and no start: step 3 writes `<role>.mcp.json` as `lane-new` writes it; step 6 provisions the identity through the same script and read-back `lane-new` uses; step 4 brings the spec to the full push-channel form (`specs both-channels`, one backup). Dry run by default; `--apply` needs the hash a dry run of the same role printed. Reruns converge (`already`). An existing `mcp.json` that differs is kept only when it already works (names a synapse server whose identity directory exists), else the run stops and overwrites nothing. A `Report::render_as` generalises the `lane-new` report text. New: `lane_provision.rs`, `app/lane_provision_cmd.rs`; nothing here ran a real provision.

## 0.30.35

- **`start` and a restart heal a recorded launch that lacks the synapse channel (PM [TASK] fleet-spec-tooling, slice 4).** kiss, 2026-11-04: a spec without `server:synapse` relaunched silently without the tool, so mail to the lane queued unread. `spec_channels::heal_synapse` now runs on the recorded arguments at `start` (`plan_start`) and at a restart (`DirSpecStore::existing`, whose spec `carry_spec_flags` launches and writes back): when the role has a Synapse identity (`<role>.mcp.json` names a synapse server and the identity home it names has the role's directory) and the arguments lack `--mcp-config` or `server:synapse`, it adds them (`--mcp-config <role>.mcp.json`, the dev-channels flag, `server:synapse`; other channels such as claude-peers are neither added nor removed). The healed arguments are launched and written back with the spec; `start` reports `channel-healed:server:synapse`, a restart prints a stderr line. A role with no identity is launched exactly as recorded (there is nothing to heal with; `specs audit` reports it). There is no refuse path: with an identity the fix is always computable. `specs both-channels` and `specs synapse-only` are unchanged.

## 0.30.34

- **`specs both-channels` and `specs synapse-only` take `--all` (PM [TASK] fleet-spec-tooling, slice 2; stacked on #249 for `spec_audit::roles`).** Exactly one of `--role R...` and `--all` (every role with a recorded launch spec). A role that cannot be rewritten is skipped, untouched, and named with its reason in a final `SKIPPED n of m role(s) as refused` line; the command exits 0 only when none was refused (`ALL m role(s) handled, none refused`). Measured with `both-channels --all --dry-run` on the real specs: 50 roles, 10 would be rewritten, 32 unchanged, 8 refused (no mcp.json). Nothing was written and no ledger row either.

## 0.30.33

- **`lane-restart specs audit [--role R]... [--json]` (any caller, writes nothing): can a Synapse message reach each lane? (PM [TASK] fleet-spec-tooling, slice 1.)** One row per recorded role: launch channels (`mcp+peers+synapse`), model, permission mode, spec state, whether `<role>.mcp.json` parses and names a synapse server, whether the identity home it names has the role's directory and a certificate and when that expires (read from the certificate body, `synapse/agent-cert/v1`: an unrecognised shape is `unreadable`, never valid), whether the role is online on the daemon (one `synapse list`, acting as an existing role so no keys are created) and how old its queued mail is. Exit 1 on a peers-only or channel-less launch, a bad or missing mcp.json, a missing identity home, or a missing/expired certificate; warnings (not failures): a certificate with under 6 h left, mail queued 30 min or more to an offline role, a role the daemon never heard of, Opus recorded. Measured on the real 50 specs at this build: 13 failing, 14 warning, 23 clean; the real certificates last 24 h, not days. No `restart.log` row is written. New: `spec_audit.rs`, `Ctx::presence`.

## 0.30.32

- **`lane-restart lane-new-worktree <role> <repo> <worktree-path> [--model sonnet|haiku] [--apply --plan <hash>]` (PM only): a second lane on an existing repo.** `lane-new` refuses a non-empty repo ("not empty and not seed-only") and a hand-written launch spec cannot be made by the PM, so extra lanes for one repo (the extra CodeRipper lanes CireSnave ordered 2026-11-03, and a first EasyAnts lane) had no supported path. The new command is the same code as `lane-new` over a git worktree: steps 0 and 3-7 (validate, MCP config, launch spec with `cwd` = the worktree and `HANDOFF.md` in it, soak list, Synapse identity, start) with no GitHub repo, clone, seed or protect-main step. Step 0 refuses a worktree path that is relative, is the primary checkout itself, has no `.git` file, whose `.git` file does not point into `<projects>/<repo>/.git/worktrees/`, that is dirty or has no commit, or whose origin differs from the primary's; a dry run is the default and `--apply` needs the `--plan` hash of exactly these arguments (the hash covers the worktree path). Nothing about `lane-new` changes. Tests: four through the `Ctx` seam (dry run writes nothing and omits the repo steps, apply writes a suspended spec with the worktree as cwd, plan bound to the worktree, non-PM refused by command name, five bad paths refused with a real worktree as the control) and one fake-`Vcs` test for dirty, headless and foreign-origin worktrees; mutation-checked on the dirty guard and the points-into-primary guard.

## 0.30.31

- **Docs (issue #175): the user-repo app-folders spec moves here from OverMind.** `USER-REPO-APP-FOLDERS-SPEC.md` (DRAFT 0.1, 2026-09-27; the standard for per-app folders in a user's `<username>/<username>` repo, `lane-restart` being its first user) is copied from OverMind `origin/main` 2920f08 (last touched by 4746945) under `MIT OR Apache-2.0` (the PM's 2026-10-25 ruling, not CC0), with its provenance in a header comment: origin repo, file, commit, author and the four edits made (where it lives, licence, home, and the `links.json` check). Every other line is byte-identical to the origin (diffed). The existing references to the file in RESTART-TOOL-DESIGN.md now resolve in this repo. `lane-restart` does not follow `links.json`: `git grep links.json` finds 0 hits outside the spec at 2e8ccb9 (control: 31 lines mention `approvals` in RESTART-TOOL-DESIGN.md). No code change. OverMind's copy is removed by OverMind once this merges; nothing was written to OverMind.

## 0.30.30

- **thin-main PR 16, the last: `models`, `--help` and `--version` move behind the `Ctx` seam (PM ruling A).** `app/models_cmd.rs` (read-only: the report of each lane's recorded model, Opus flagged) and `app/info_cmd.rs` hold them, unchanged apart from reading the context's state directory and home directory and writing their text through the `Ctx`; `print_version` is gone from `app.rs`, and so is every direct `print!` of a command's text. 9 fixture tests: lanes listed sorted with Opus flagged and a missing model shown as `-`, no lanes prints one empty line, a spec file is not a lane, `models extra` is not the report; `--help`/`-h` print the usage text exactly and win over a bad flag; `--version`/`-V` with no home, with a home but no config (names the config path), and with a config (source, path and notify role) - the home is a tempdir, so `~/.overmind` is never read. Three mutations (version ignores the context's home; help prints nothing; models reads another directory) each fail their tests. `tools/golden-lane-restart.sh` gains 4 cases (`models` on the real state directory, compared before/after back to back since it only reads; `models extra`; help and version beating a bad flag); golden before/after: 101 cases, 0 differing. No behaviour change. **This ends the series:** all 16 commands now run behind `Ctx`.

## 0.30.29

- **thin-main PR 15: the `state` hook moves behind the `Ctx` seam (PM ruling A).** `app/state_cmd.rs` holds it, unchanged apart from reading its standard input, the process-parent walk and `LANE_ROLE`, and writing its text, through the `Ctx` (new `stdin()` and `parent_full_scans()`; `Ctx` keeps the concrete real walk beside the trait handle so `slow_note` still reports the number of whole-process scans without a change to the `ParentProcess` trait in `lane-state`; only test code can replace them). It stays a `[cmd, event]` slice pattern in `run_with`, dispatched before the subcommand loop, and it is the hook hot path: the real `Ctx` builds nothing eagerly and the parent walk is created at the same point as before (when the hook asks for it). 10 fixture tests with a string for stdin, a fake parent walk and a tempdir state directory (a real `state <event>` writes lane state, so none touches the machine's): a `SessionStart` writes the state under the context's role and releases its lock, a `SessionEnd` removes it, unparseable input and a missing `claude` ancestor each fail on stderr naming the event and write nothing, a slow hook (a 520 ms walk) prints the slow note and still succeeds, a fast one prints nothing, exactly one argument dispatches to the hook while `state` alone and `state a b` do not, and the real context starts with no parent scans. Three mutations (drop the slow note; ignore `LANE_ROLE`; swallow the failure) each fail their tests. `tools/golden-lane-restart.sh` gains 2 parser-level cases (`state` alone and `state a b` fall to the restart parser and fail; `state <event>` writes the machine's real lane state and is not a golden case); golden before/after: 97 cases, 0 differing, and a shim control differs. No behaviour change.

## 0.30.28

- **Fix: nine `start`/`restart` fixture tests no longer depend on how full the machine is.** Main's ubuntu run at 3d97be7 (run 41496605996) failed `app::start_cmd::tests` (5) and `app::restart_cmd::tests` (4) with `disk floor: / has 14.0 GB free, below the 20.0 GB floor`: the commands' disk gate (`disk::guard`, a 20 GB floor) read the runner's REAL free space, which the `Ctx` seam had no way to replace (it had one for memory, not disk). The prior main run and #243's own ubuntu run were green, so it depended on the runner at that moment. **Now:** `Ctx::disk_guard()` is the one place the gate asks (really `disk::guard`; production behaviour is unchanged), and a test context (`Ctx::capture`) defaults to a roomy disk, with `with_disk` to replace it. **Proof of cause:** with `LANE_DISK_FLOOR_BYTES` set to 1 PiB on a debug build, the unchanged code fails exactly those 9 tests (`app::` 125 passed, 9 failed) and the seam code passes all 127. **Tests added:** a volume below the floor refuses `start` (exit 1, `disk-floor`, nothing spawned; control: the roomy default reaches the spawn), an unreadable disk is a warning and the launch goes ahead, and a volume below the floor refuses a restart and kills nothing. No tests were ignored. No behaviour change.

## 0.30.27

- **Fix (issue #241): `FileLock` no longer takes a lock from a LIVE holder that is merely slow.** The file lock behind the registry, the journal and the pending approvals judged a lock abandoned by its file's age alone (`DEFAULT_STALE_AFTER`, 5 s). Under load a holder can be slow: a local run held one registry lock for 7,068 ms; a waiter reclaimed it at 5 s, both ran their read-modify-write at once, and an `Ok` update was silently lost (`registry::tests::twenty_threads_updating_one_agent_lose_no_session`: 198 of 200 sessions, no panic, no error). **Measured:** with 64 busy-loop workers the instrumented, unfixed test failed 1 of 12 runs, that run having 4 reclaims and a 7,068 ms hold, and the other 11 having 0 reclaims and holds of 3,104 ms or less; idle, 0 of 6, longest hold 341 ms; the fixed code passed all 28 loaded runs completed before the load was stopped. (With 4 busy workers at idle priority, the load the PM later set as the limit, neither build failed in 6 runs: 0 reclaims, longest hold 482 ms. That load does not reproduce it.) **Now:** a token names its owner as `pid:start:...`, and an old lock is reclaimed only if its owner is gone (nothing runs under that pid, or what runs there started at another time: a recycled pid). A waiter whose lock's owner is alive waits, re-asking at most every 250 ms, and past its timeout fails with `LockError::TimedOut`: loud, not lossy. A token with no owner (an empty file, or one from an older binary) is still judged by age alone. Start times within a second count as the same process (off Windows `sysinfo` can read one live process's start a second apart, issue #14; a false "different process" would rob a live holder), so a recycled pid is told apart only when it started more than a second from the owner. **Tests:** `a_live_holder_slower_than_stale_after_is_not_robbed_of_its_lock` is the deterministic positive control (it FAILS on the old code: the waiter enters while the live holder is still inside), plus an old lock with a live owner is not reclaimed, a dead owner's, a recycled pid's and an ownerless one are, a fresh dead owner's is waited for, and a new lock records this process; `a_holder_whose_lock_was_reclaimed_does_not_delete_its_successors` now reclaims from a dead owner, since a live owner's lock is exactly what is no longer reclaimed. **Open:** `DEFAULT_ACQUIRE_TIMEOUT` is still 7 s, so a waiter behind a holder stalled for longer now errors instead of robbing it; whether to raise it is the PM's call.

## 0.30.26

- **thin-main PR 14: `host` moves behind the `Ctx` seam (PM ruling A).** `app/host_cmd.rs` holds it, unchanged apart from writing the boot record into the context's state directory, running the host through the context (`Ctx::host_runner`, really `host::run`; only test code can replace it) and writing its text through it. The boot record is still written BEFORE the arguments are parsed. 5 fixture tests with a fake host (no ConPTY, no `claude`): the host is asked for the role and child it was given and a clean exit is success; the boot record is written first, named for this process, holding the host's own arguments; a nonzero child exit is failure while no code is success; a host that cannot run is reported on stderr and fails; wrong arguments still leave the boot record and never start a host. Two mutations (skip the record; map a nonzero exit to success) each fail their tests. `tools/golden-lane-restart.sh` gains 2 help cases and NO argument-error cases: `host` writes its boot record into the machine's real state directory before it parses a word, so even `host --bogus` is not hermetic (the 32 `host-boot-*` files and the ledger were unchanged across the golden runs); golden before/after: 95 cases, 0 differing, and a shim control differs. No behaviour change.

## 0.30.25

- **thin-main PR 13: the default restart command (`lane-restart (--role R | --self) [--dry-run] [--yes]`) moves behind the `Ctx` seam (PM ruling A).** `app/restart_cmd.rs` holds it, unchanged apart from reading the caller, the claude pid, the working directory, `LANE_ROLE`, the process facts, the launch spawner, the sleep and the Opus permit, and writing its text and ledger rows, through the `Ctx`. It calls `kill_and_relaunch_persisting` with those pieces, which is exactly what `kill_and_relaunch` passed. `Ctx` gains `opus_permit()` (only `LANE_RESTART_ALLOW_OPUS` exactly `1` in the context's environment; `OpusPermit::from_value` is the one place that rule lives and `from_env` delegates to it). What `start`, `stop` and the restart share (the disk floor, the leftover-tab close, the awaiting-dialog notice) now lives once in `app/shared.rs`; the copies in `app.rs`, `start_cmd` and `stop_cmd` are gone, as are the old free `verified_caller`, `log_*` and `log_path` helpers (nothing left in `app.rs` writes the ledger). 8 fixture tests whose fake facts record every kill and whose spawner opens no window: a non-PM and an unverifiable caller refused and recorded, a dry run, a restart that kills, relaunches and closes the leftover tab last, a session stuck at the dialog (exit 2, status line), a failed relaunch (recorded failed, the tab left alone), a bare `--self` found through `LANE_ROLE` and recorded as `self`, and a bare `--self` that finds nothing. Plus a test that the Opus permit is exactly the value `1`. Three mutations (ignore the dry-run gate; open the PM-only gate; close the tab after a failed relaunch) each fail their tests. `tools/golden-lane-restart.sh` gains 6 parser-level cases (`--role r` already parses and would write a row to the real `restart.log`); golden before/after: 93 cases, 0 differing, and a shim control differs. No behaviour change.

## 0.30.24

- **thin-main PR 12: `stop` moves behind the `Ctx` seam (PM ruling A).** `app/stop_cmd.rs` holds the command and its leftover-tab close, unchanged apart from reading the caller, the claude pid, the process facts and the sleep, and writing its text and ledger rows, through the `Ctx` (new `caller_claude_pid`; the rest are the accessors earlier PRs added). The `ledger` closure became a small `Ledger` taking the context. `app::close_leftover_tab` stays for the restart path, which has not moved; the stop copy goes when it does. 6 fixture tests whose fake process facts record every kill, so no process or shell is ever killed: a lane that is not the PM cannot stop another (refused, recorded, nothing killed or written), an unverifiable caller is recorded as unverified, a PM stop without `--yes` is a dry run, with `--yes` it kills the verified pid and suspends the spec (hard) with the leftover-tab row, a lane stops itself softly and is recorded as `self`, and a hand-started lane's leftover shell is closed and logged before the kill. Two mutations (ignore the dry-run gate; skip the tab close) each fail one test. `tools/golden-lane-restart.sh` gains 6 parser-level cases (`stop --role r` already parses and would write a row to the real `restart.log`); golden before/after: 87 cases, 0 differing, and a shim control differs. No behaviour change.

## 0.30.23

- **thin-main PR 11: `start` moves behind the `Ctx` seam (PM ruling A).** `app/start_cmd.rs` holds the command, unchanged apart from reading the caller (`verified_start_caller`, PM by process else the launcher by record), the process facts, the launch spawner, the sleep, the liveness timings, two environment variables (`AGENTLIFE_HOME`, `AGENTLIFE_FREE_RAM_FLOOR_GB`) and free memory, and writing its text and ledger rows, through the `Ctx` (new `verified_start_caller`, `launch_spawn`, `sleeper`, `liveness_timing`, `env_var`, `free_memory_gb`, `log_ledger_start`; only test code can replace them). The `finish`/`refuse` closures became methods of a small `Outcome` taking the context, so the awaiting-dialog notice can borrow it too. 8 fixture tests with a recording spawner that never opens a window: a non-PM and an unverifiable caller refused and recorded, a dry run (text, `--json`, no lock, spec untouched), already-running, a failed spawn (recorded failed but spawned), a session that comes up (recorded started, spec marked running by launch, `launch_to_live_secs`), a session stuck at the dialog (exit 2, the status line), and a launcher start held for memory with a positive control that proceeds. Two mutations (drop the launcher gate; ignore `--dry-run`) each fail one test. `tools/golden-lane-restart.sh` gains 8 argument-error/help cases (`start --role r` already parses and would write a row to the real `restart.log`); golden before/after: 81 cases, 0 differing, and a shim control differs. No behaviour change.

## 0.30.22

- **Issue #228 (`no_helper_thread_outlives_a_host_run`): F1 instrumentation, the measured cause, and a test-side fix.** `HostOutcome::reader_end_after_exit` records how long after the child exited the PTY reader ended (`None` if it had not); the test failure message prints it. Measured over 80 whole-suite runs (docs/ROADMAP.md, issue #228 section): the reader ends within 100 ms in about 95% of host runs and takes 0.5 to 5 s in about 5%, and the slow ones ended in the same 60-70 ms window as a `rustup`/`cargo` child of the test process exiting (3 of 3 observed) - a process spawned while the host opens its ConPTY inherits the pipe and holds it. A test-only lock (`host::SPAWN_VS_PTY_OPEN`) is held by the host while it opens the pty and by the `cargo metadata` spawns of `lane_new_remote`'s stub-crate test around their spawn. Production code is unchanged (the new field is data only; no lock outside tests). **Result: 0 failures in 40 whole `lane-restart` lib runs, against 8 in 80 before.** `waits_poll::...kills_a_slow_check` also failed once under load; not addressed.

## 0.30.21

- **thin-main PR 10: `lane-new` moves behind the `Ctx` seam (PM ruling A).** `app/lane_new_cmd.rs` holds the command, unchanged apart from reading the caller, the lane-new roots, the GitHub client and the host, and writing its text and ledger row, through the `Ctx` (new `lane_new_roots`/`lane_new_vcs`/`lane_new_host`; the real host is still built only after the roots are known good). 6 fixture tests on tempdir roots with the local-file steps (non-PM and unverifiable callers refused and recorded, unbuildable roots stop before any row, dry run writes and logs nothing, `--apply` without a plan recorded as failed, `--apply` with the dry run's plan writes the lane files and records it). `tools/golden-lane-restart.sh` gains 7 argument-error/help cases (a parsed call writes a row to the real `restart.log`); golden before/after: 73 cases, 0 differing, and a shim control differs. No behaviour change.

## 0.30.20

- **thin-main PR 9: the four `specs` commands (`import`, `retire`, `synapse-only`, `both-channels`) move behind the `Ctx` seam (PM ruling A).** `app/specs_cmd.rs` holds them, unchanged apart from reading the caller, the process facts, their text and their `restart.log` rows through the `Ctx`; `app/specs_cmd/tests.rs` adds 11 fixture tests (PM-only refusal by name and recorded, dry-run behaviour, backups, exit codes). `tools/golden-lane-restart.sh` gains 10 argument-error/help cases (a parsed call writes a row to the machine's real `restart.log`, so none is run); golden before/after: 66 cases, 0 differing, and a shim control differs. No behaviour change.

## 0.30.19

- **thin-main PR 8: `install`, the first MUTATING command, moves behind the `Ctx` seam (PM ruling A); the seam gains the shared pieces the other mutating commands need.** `app/install_cmd.rs` holds the command (and `RealProbe`, which really runs the candidate), unchanged apart from reading the caller, the hooks directory and the candidate probe, and writing its text and its ledger rows, through the context. `Ctx` gained `verified_caller()` (the role whose `claude` session is running this command, by pid and start time, never `LANE_ROLE`; built from the context's parent-walk and facts), `log_ledger(..)` (one `restart.log` line in the context's own state directory; a failed write is a stderr warning, not a failure), `hooks_dir()` and `probe()`; as before, only `#[cfg(test)]` setters (`with_caller`, `with_hooks_dir`, `with_probe`) replace them, `Ctx`/`run_with` stay `pub(crate)` and `cli::run` the only entry point. The old free `verified_caller`/`log_ledger` in `app.rs` stay until the commands that still use them move. **Tests (in-crate; a hooks directory, a candidate file and a state directory in a tempdir, a fake probe, a fake caller; the machine's hooks directory and ledger are never touched):** a caller that is not the PM is refused by name, exit 1, with a `refused:` ledger row (`requested_by` the caller, `acted` false) and nothing installed; an unverifiable caller is refused and recorded as `unverified`; the PM dry run prints the exact `DRY RUN - nothing written. ... sha256 ...` line and writes neither a file nor a ledger row; the PM install swaps the exe in, keeps the previous one as the `.bak`, rewrites the sha file, prints the exact `INSTALLED ...` line and writes an `acted` ledger row with the version and sha; a candidate that is not a file is refused and the refusal recorded; and the command line through `run_with` with `--bogus` and a missing `--from` as the refused controls. **Behaviour identical, shown not asserted:** `tools/golden-lane-restart.sh` now has 56 hermetic cases (five new for `install`), 0 differing between a build of main and a build of this branch, and a wrapper that alters `install` output is reported on all five. **Deliberately argument errors only:** a call that parses runs the real command, whose first act is to check the caller and write a `refused` row into the machine's real `restart.log`, and a test run must not write the PM's audit trail; the real `restart.log` was 514,308 bytes before and after the golden run. So there is no real-path comparison for `install` (a refused row is all a non-PM caller can produce, and the success path needs the PM session and writes the installed binary); the in-crate tests cover both paths.

## 0.30.18

- **thin-main PR 7: `attach` moves behind the `Ctx` seam (PM ruling A).** `app/attach_cmd.rs` holds the command, unchanged apart from reading the state directory and writing its text through the context. The watched screen is raw bytes from a running host, so it must never go through a text print: `Ctx` now implements `io::Write` (to the process's real stdout, byte for byte, or, in a test, into the captured text), and `watch::connect_and_copy` writes into the context. `Ctx`/`run_with` stay `pub(crate)` and `cli::run` the only entry point. **Tests (in-crate, text captured):** a bad flag is named by the parser; a missing role, or one that is not a plain identifier (`a;b`, `has space`), is refused with the exact message before anything else; without `--watch` the exact "only read-only watching exists" refusal; on Windows a valid `--watch` is "not available on this OS"; and, gated to unix: with no host running it names the socket and asks `(is a direct host running for alpha?)`, and with a fixture host on a real unix socket its screen is copied to stdout until the host closes (`SCREEN AND MORE`). **The unix tests could not be RUN on this Windows box** (UNVERIFIED here; they run on the Ubuntu CI leg); they were compiled and linted for `x86_64-unknown-linux-gnu` with `cargo clippy --target x86_64-unknown-linux-gnu --all-targets -- -D warnings`, which passed. **Behaviour identical, shown not asserted:** `tools/golden-lane-restart.sh` now has 51 hermetic cases (eight new for `attach`: a bad flag, no role, an unsafe role, no `--watch`, a missing value, a stray positional, help, and on Windows the valid-watch refusal), 0 differing between a build of main and a build of this branch, and a wrapper that alters `attach` output is reported on all eight. There is no real-path comparison to make: with no direct host (none exists on Windows) the real command is the Windows refusal, which the golden case pins.

## 0.30.17

- **thin-main PR 6: `approvals` moves behind the `Ctx` seam (PM ruling A), so its fetch-and-validate output is testable with no network and no real `~/.overmind`.** `app/approvals_cmd.rs` holds the command, unchanged apart from reading the home directory and the approvals reader, and writing its text, through the context. `Ctx` gained `home()` (the real home unless a test supplies one, including "there is none") and `repo_reader(home)` (the real `gh` reader, cached by commit under the home, unless a test supplies one); as before only `#[cfg(test)]` setters (`with_home`, `with_repo_reader`) can replace them, `Ctx`/`run_with` stay `pub(crate)` and `cli::run` the only entry point. **Tests (in-crate, text captured; a config file under a test home and a fake approvals repo):** an active approval is listed with its hash, roles and expiry under the `approvals: 1 active, 0 refused, from <repo>:<path>@<12 hex> [tip read live]` summary; `--role` marks an approval `[applies to R]` or `[NOT active for R]` (an expired one is listed and not active; a role no approval names is the control); a refused approval is named with its reason (a file whose name is not its id) while the others still load; an unreachable repo loads nothing and fails with the reason; no config file is `0 active - no approvals repo configured (<path> does not exist)` and a failure; no home directory is named on stderr before anything is read; and the command line through `run_with` with `--bogus` as the refused control. (My first fixture failed because the loader refuses a tip that is not a 40-hex SHA; the fake repo now returns one.) **Behaviour identical, shown not asserted:** `tools/golden-lane-restart.sh` now has 43 hermetic cases (nine new for `approvals`: no home, no config, a broken config file, an invalid repo name, the argument errors and help; each stops before any network fetch, using a test `USERPROFILE`), 0 differing between a build of main and a build of this branch, and the new cases are reported when a wrapper alters `approvals` output; and the REAL `approvals` on this machine, run by both binaries (it reads the configured approvals repo through `gh`, read-only, and refreshes its own cache), is byte-identical in stdout, stderr and exit code for `approvals` and `approvals --role overmind` (9 lines each: `8 active, 0 refused ... [tip read live]` and the 8 handlers).

## 0.30.16

- **thin-main PR 5: `ledger` moves behind the `Ctx` seam (PM ruling A), with fixture tests on a real `restart.log`.** `app/ledger_cmd.rs` holds the command, unchanged apart from reading `restart.log` from the context's state directory and writing its text through the context; `Ctx` needed nothing new. `Ctx` and `run_with` stay `pub(crate)` and `cli::run` the only entry point. **Tests (in-crate, text captured; the log is written into the test's own state directory with the real `log::append`):** a missing log is an empty ledger and not an error; the text view (one tab-separated row per entry, oldest first, and the footer); the filters (`--role`, `--acted`/`--refused`, `--last`); `--since` keeping only newer entries, and a bad `--since` named on stderr with exit 1 (the control that the empty case above is not an error swallowed); `--json` (one object per line on stdout, the footer on stderr); `--by-lane`; an unreadable line counted and named (`line 4 (...)`) and never dropped silently; the log is read from the context's state directory only (a log in another directory is not read); and the command line through `run_with` with `--bogus` and `--last x` as the refused controls. **Behaviour identical, shown not asserted:** `tools/golden-lane-restart.sh` now has 34 hermetic cases (six new for `ledger` argument errors, the `--since` parse error and help), 0 differing between a build of main and a build of this branch, and the six new cases are reported when a wrapper alters `ledger` output; and the REAL `ledger` on this machine's 512 KB `restart.log`, run by both binaries back to back, is byte-identical in stdout, stderr and exit code for six invocations (`ledger` 2179 lines, `--json` 2178, `--by-lane` 76, `--role agentlife --last 20`, `--refused --since 2d` 101, `--kind start --last 5`). Read-only command, so that comparison needed no masking.

## 0.30.15

- **thin-main PR 4: `status` moves behind the `Ctx` seam (PM ruling A), with the tests the seam was for; and the `no_helper_thread_outlives_a_host_run` flake gets its ROADMAP row (issue #228).** `app/status_cmd.rs` holds the command and its four text helpers (`quiet_mark`, `duplicate_text`, `peers_text`, `channels_text`), unchanged apart from reading the process facts, the notify transport, the broker's peers and the process-parent walk, and writing its text, through the context. `Ctx` gained `transport()`, `broker_peers()` and `parents()`; the shared handles (`facts()`, `parents()`) are now owned `Rc` handles so a command can hold several at once (`waits-poll` adjusted to match). As before they are built on demand and only `#[cfg(test)]` code (`with_transport`, `with_broker_peers`, `with_parents`) can replace them; `Ctx` and `run_with` stay `pub(crate)` and `cli::run` the only entry point. The fixture builder moved to a shared test-only module (`app/test_fixtures.rs`) used by the `waits-poll` and `status` tests. **Tests (in-crate, text captured, a fixture state directory with a LIVE lane):** the text view (disk line, role row with spec/startable/idle/handoff size, spec coverage line), an empty state directory, `--json` (report on stdout, disk line on stderr), `--quiet-over` (a role quiet for an hour is marked `QUIET>120s`; a threshold it has not passed, and no threshold, are not), `--peers` with the broker transport (a session joins its role by parent; an unmatched session is named), an unreadable broker (every role `unknown`, never no-peer), `--peers` with the Synapse transport (the `moved` notice, and the broker is never asked), a role whose process is gone (`Crashed`, `idle=-`), and the command line through `run_with` with a bad flag, a missing value and a non-number as the refused controls. (The first run of the quiet test failed on my fixture, not the command: the fake facts' clock is fixed in 2026, so a file written "now" reads as 0 s quiet; the fixture now ages the file against that clock.) **Behaviour identical, shown not asserted:** `tools/golden-lane-restart.sh` now has 28 hermetic cases (six new for `status` argument errors and help), 0 differing between a build of main and a build of this branch, and the six new cases are reported when a wrapper alters `status` output; and the REAL commands on this machine, run by both binaries: text `status` is byte-identical in two back-to-back pairs (62 lines, with only the always-moving idle/quiet/disk-free fields masked; stderr identical), and `status --json` differs from the unchanged binary's own second run by exactly the same 26 lines of live data (a live lane's `busy`, `updated_at`, `quiet_secs`; the disk's `free_bytes`), and after masking those fields by 2 lines (`free_bytes`) in both the before-vs-before and the before-vs-after comparison. (One text pair differed because the PM restarted the `baracuda` lane between the two runs, Suspended to Running: the fleet, not the code.) **ROADMAP:** a new section for issue #228 with the measured "when it fires" and row F1, the instrumentation (child exit to reader end, 50+ full-suite runs), right behind this PR as the PM asked. Docs and a code move only; no behaviour change.

## 0.30.14

- **thin-main PR 3: `waits-poll` moves behind the `Ctx` seam, and the seam grows what it needed (PM ruling A).** `app/waits_poll_cmd.rs` holds the command, unchanged apart from reading the process facts and the check runner and sending its notice through the context. `Ctx` gained three optional overrides, `facts`, `runner` and `sender`, that are **`None` in the real context and built on demand** the way the command built them before: the real process facts resolve the Claude config directory, which panics when there is no home, so a command that never asks for them (`--help`, `waits`) must never pay for them. Only `#[cfg(test)]` code (`with_facts`, `with_runner`, `with_sender`) can set them, so nothing outside the crate can swap the facts, the runner or the transport. **Tests (in-crate, text captured, a fixture state directory with a LIVE lane, a complete spec and a HANDOFF):** a passing wait is sent once to its lane and recorded in the ledger; a second pass says `Already` and sends nothing; a dry run reports `Dry` and sends and records nothing; a false check with the wake ahead is not due (and the check WAS run); the PM is never polled; a lane whose process is not alive is not read (the control for the two before it); a failed send is `Failed(..)` and not recorded, so the next pass retries; and the command line reaches it through `run_with` with a bad flag as the refused control. **Behaviour identical, shown not asserted:** `tools/golden-lane-restart.sh` now has 22 hermetic cases (four new for `waits-poll`: bad flag, a stray positional, `--help`, `--dry-run -h`), 0 differing between a build of main and a build of this branch, and the four new cases are reported when a wrapper changes `waits-poll` output; and a REAL `waits-poll --dry-run` run once on this machine by both binaries gave the same stdout and stderr (`waits-poll: 9 live role(s) read, 0 wait(s) due (dry run: nothing sent)`, no ledger written), which is evidence for the real path the hermetic harness cannot reach, not a harness case. The remaining commands still use the real stdout and stderr until their own PRs.

## 0.30.13

- **thin-main PR 2: the `Ctx` seam, and `waits` and `assert-idle` are the first commands to move behind it (PM ruling A, 2026-11-01: an internal context seam, not an environment override).** `crates/lane-restart/src/app/ctx.rs` adds `Ctx` (the lane state directory, the working directory or why it could not be read, `$LANE_ROLE`, and where stdout and stderr go) and `app::run_with(ctx, args)`; `cli::run` builds the REAL context (`Ctx::real()`: `lane_restart::state_dir()`, the process's own cwd and environment, its own stdout and stderr via `print!`/`eprint!`) and stays the ONLY public entry point. **`Ctx` and `run_with` are `pub(crate)`**; a `Ctx` whose text is captured and whose state directory is a test's own exists only under `#[cfg(test)]`, so no caller outside the crate, and no environment variable, can point the supervisor tool at another state directory. `waits` moved to `app/waits_cmd.rs` and `assert-idle` to `app/assert_idle_cmd.rs`, unchanged apart from reading their inputs and writing their text through the context. **Tests (in-crate, text captured):** `waits` for no HANDOFF, no wait lines, a good wait, a malformed wait (named, exit 1), the role order (flag, then `LANE_ROLE`, then the directory leaf) and an unreadable cwd; `assert-idle` refusing a malformed wait BY NAME with the test's state directory never created, the control that a good wait goes on to the state lookup instead (`no state file`, a different refusal), an unreadable cwd; both reached through `run_with` with a bad flag as the control; and **`the_real_context_uses_the_fixed_machine_state_dir`** (the real context's state directory is `C:/Projects/.lane-state` on Windows and a `lane-state` directory elsewhere, so the production location cannot drift silently). **Behaviour identical, shown not asserted:** `tools/golden-lane-restart.sh` runs 18 hermetic invocations (help, version, bad flags, `waits` and `assert-idle` cases in temp directories with no lane state) against a `lane-restart` built from main and one built from this branch and diffs stdout, stderr and exit code: 0 differing; with a wrapper that appends a line to `waits` output as the "after" it reports the differing cases, so the harness can fail. Each later PR adds its command's cases. The remaining commands still use the real stdout and stderr until their own PRs. `cargo test --workspace`: see the PR.

## 0.30.12

- **The free-RAM injection is compiled out of a release build, and a release-profile test shows it (PM condition on #224, which merged with the runtime gate: "the gate is COMPILE-TIME ... so a release binary does not even read the variable ... add one test ... in a release-profile path showing the injected value is ignored").** In 0.30.11 `agentlife`'s `free_memory_gb` read `AGENTLIFE_FREE_RAM_GB` in every build and ignored it in release (`cfg!(debug_assertions)` at run time); the constant, the parser (`injected_free_ram_gb`) and the environment read are now `#[cfg(debug_assertions)]`, so a release binary does not compile them. **Verified on the release profile, two ways:** `cargo test --release --locked -p agentlife --bin agentlife free_ram` runs `a_release_build_ignores_the_injected_free_memory` (sets the variable to 7777.5 and asserts the reading is not 7777.5; it passes), and a `cargo build --release` binary run as `agentlife restore --dry-run --json` with the variable unset and with `AGENTLIFE_FREE_RAM_GB=7777.5` reported `free_ram_gb` 15.28 and 15.39, the machine's own (and moving) reading both times. CI's jobs are debug builds, so the release test is not in CI; it is a local check, said here. The debug-side test (`a_debug_build_honours_only_a_positive_finite_number`) and the `hook_e2e` test of 1 GB and 64 GB injected are unchanged in behaviour. Release behaviour is unchanged by this PR (the variable was ignored before); what changes is that it is no longer read.

## 0.30.11

- **The `restore` end-to-end tests no longer depend on how much RAM this machine has free (PM row, 2026-11-01: "inject the memory floor into the test (no real RAM read) ... the same scenario passes at 1 GB and at 64 GB of injected free memory ... no #[ignore]").** Three `hook_e2e` restore tests (`restore_dry_run_launches_a_lane_from_its_launch_spec_when_it_has_a_complete_one`, `restore_without_an_approval_starts_nothing_and_leaves_a_pending_request`, `restore_dry_run_over_the_real_registry_plans_the_stopped_lane_and_writes_nothing`) failed once in a local full run with `held: memory` at 5.77 GB free (the floor is 8 GB) while other builds ran, and passed 23 of 23 on a rerun; they read the host's free memory. **Fix:** `agentlife`'s `free_memory_gb` honours `AGENTLIFE_FREE_RAM_GB` in a **debug build only** (a release build ignores it, because a lane that could set it high would have no memory floor; the same rule and shape as the disk floor's `LANE_DISK_FLOOR_BYTES`); only a finite number above zero counts (`injected_free_ram_gb`, unit-tested: debug honours it, release ignores it, text/zero/negative/NaN/inf/empty are not injected). The e2e rig injects 64 GB by default (`Rig::agentlife_ram`). **New test** `the_restore_plan_depends_on_injected_free_memory_not_on_the_hosts`: with the config floor at 0.5 GB the same scenario gives the same plan (the gone lane planned, nothing held) at 1 GB and at 64 GB injected, differing only in the `free_ram_gb` it reports and the hash that covers it, and 0.1 GB, below the floor, holds the lane for `memory`, which is the control that shows the injection is read. **Mutation-checked:** with the injection disabled the new test fails (the plan then reports the host's real free memory, 3.1 GB on the machine it was written on). No `#[ignore]`, no retry. Test-only plus one debug-only environment variable; release behaviour is unchanged.

## 0.30.10

- **`lane-restart` is now a wrapper around its library (thin-main, PR 1 of a mechanical series; CireSnave 2026-11-01: "any Rust binary should be a wrapper around its library so that the library can be used for testing all internal functionality").** `crates/lane-restart/src/main.rs` (2,636 lines of command logic) moved, history kept, to `src/app.rs`, a private library module; `main.rs` is now `lane_restart::cli::run(std::env::args_os().collect())`, the shape of `coderipper`'s. **New public API: `lane_restart::cli::run(args: Vec<OsString>) -> ExitCode`** (the whole command line, program name first); the argument grammars in `cli.rs` (formerly the binary's own module) are `pub(crate)`, as are the `Args`, `StartArgs` and `StopArgs` they build. `lib.rs` gains `extern crate self as lane_restart;` so the moved code's `lane_restart::` paths resolve unchanged. **Pure move, no behaviour change, with one deliberate exception:** the old `main` read `std::env::args()`, which panics on a non-UTF-8 argument; `run` reads its arguments lossily. The binary's own unit tests (the `cli_tests` module and the usage text tests) now run as library tests. **New tests, `tests/run_in_process.rs`**, drive `run` in-process: `--help`/`-h`/`--version`/`-V` succeed (with the accepted call as the control for the refused one), an unknown flag or subcommand argument is exit 1, `waits` is exit 0 for no HANDOFF, a HANDOFF with no waits and a good wait and exit 1 for a malformed one, and `assert-idle` fails on a malformed WAIT line and writes no lane state. **Limits, stated:** `run` prints with `println!`/`eprintln!`, so the tests read the exit code and files, not the text, and the `assert-idle` pair cannot tell the two refusals apart by exit code (the file check proves nothing was recorded either way); the state directory is the tool's fixed machine path (on Windows `C:/Projects/.lane-state`), so there is no `status` or `waits-poll --dry-run` test on a fixture directory yet: that needs a seam for the directory and the output, which is a design call raised with the PM. The next PRs split `app.rs` one command per module.

## 0.30.9

- **A killed process no longer reads as a different executable (PM: "treat the race as a REAL defect of yours (it is in the supervision path, identity.rs:418)").** Seen once, on the Windows leg of #221 (run 41327044740): `identity::tests::the_real_table_identifies_a_real_spawned_child_and_notices_it_die` got `DifferentExe { actual: "" }` instead of `NotRunning` right after `child.kill()` and `wait()`. **Cause, read from `sysinfo` 0.40.1's source:** on Windows `get_exe` ignores the failure of `GetModuleFileNameExW` and returns `Some("")`, and `status()` is always `Run`, so a process that has exited but is still listed reads as a live process whose image is the EMPTY path. An empty path is neither a different exe nor gone, and in the supervision path a dead lane read as "a different program" is a wrong verdict. **Fix:** `SysinfoTable::identity_of` re-reads (up to 40 times, 25 ms apart, so at most 1 s and only for a pid in that state) while the image is the empty path (`settle_image`), so the pid settles into gone (`None`, so `NotRunning`) or its real image; if it is still empty after every read the empty image is returned as it is, so it never matches a recorded exe (never `Same`, never a lane taken for running): the safe direction. `None` (the OS would not say) is not waited on. No `#[ignore]` and no retry in the test. **Tests:** `settle_image` over scripted reads (empty, empty, gone -> `NotRunning` through `check`; empty then real; one read for a readable, gone or unknown image; a stuck empty image stays empty and is `DifferentExe`), mutation-checked (with the settling disabled both scripted tests fail), and `a_killed_child_is_never_a_different_exe_over_many_real_rounds`: 8 threads x 40 rounds of spawn, wait for the image to become ping/sleep, kill, reap, `check` immediately, asserting every verdict is `NotRunning`. **Flake rate, stated plainly:** before the fix 0 failures in 1730 real killed children on this (idle, Windows) machine (450 on one thread, 1280 on eight), so the failure does NOT reproduce here and the real loop cannot show a before/after difference; after the fix the same loop is 0 in 1600 (four runs of 320, plus the full-suite run). The one observed failure is 1 of the Windows CI runs of #221, so the before and after rates here are both 0 and say nothing about the fix; the scripted tests, which fail without it, are the evidence. **Separate observation, not fixed here:** three `hook_e2e` restore tests (`restore_dry_run_*`, `restore_without_an_approval_*`) failed once in a local full run with the plan output `held: memory` at `free_ram_gb` 5.77 (other lanes and my own loops were using RAM) and passed 23 of 23 on a rerun; they depend on the host's free memory instead of injecting the floor (cause inferred from that output, not tested). The cause above is read from the source, not reproduced: **UNVERIFIED as the cause of that run**.

## 0.30.8

- **ROADMAP: waits v3 row (PM 2026-11-01).** The `synapse:<role> replied` check, named in the v2 ask and left out of v2, is now a row in "Waits that cannot be forgotten", marked **blocked on board 359 (Synapse events), no code**: "replied" means reading the waiting lane's inbox, `synapse inbox` leases messages (leased until acked, then the dead set after the delivery cap), so a supervisor polling an inbox would steal or burn the lane's own mail. `waits-poll` stays in `lane-restart` and dependency-free. Docs only; no code, no behaviour change.

## 0.30.7

- **Waits v2: `lane-restart waits-poll [--dry-run]`, the supervisor's side of a `WAIT:` line (PM rulings 1A, 2A, 3A, 4A, 2026-11-01).** One pass, no daemon; the PM calls it from `tools/lane-pulse.sh` each oversight tick, this lane registers nothing. For every live role with a complete spec (never the PM) it reads the HANDOFF and tells the lane, through the configured `notify_transport` (broker, or the Synapse outbox), `[NOTICE] wait-due affects=<role> when=<wake> action=check-passed|wake-reached|unverified`, once per (role, event, wake). **Deviation from the ruling, to confirm:** the once-only ledger (`waits-ledger.json` beside the lane state, capped at 500 keys, written only for notices that were delivered, so a failed send is retried) keys on the event text, not the line number, because a HANDOFF is rewritten at every task boundary and the line moves. **A supervisor never runs lane-written text:** a `check:` runs only if it is exactly `gh pr view <N> [--repo o/n] --json state,mergedAt`, `gh run view <N> [--repo o/n] --json conclusion,status` or `git ls-remote --heads <remote-name> <branch>`, every token from `[A-Za-z0-9._/:@=,-]`, exec'd directly with no shell, stdin closed and a 30 s timeout that kills the child; a URL as the remote, an option-shaped branch, `..`, and every shell metacharacter (`;` `&&` `|` backtick `$(` quotes redirects glob characters, tab and newline) are refused and never reach the runner. A check that is not allowlisted is told to the lane at its wake time as `unverified`; one that is true is told at once (`check-passed`); one that is false or unreadable is quiet until the wake time, then `wake-reached`. Tests: every allowed form round-trips to its argv; the metacharacter table in three positions, plus a poll whose runner panics if called; option, URL and `..` tricks; the pass test of each form; the reason table (before, at and after the wake time; unreadable; unverified runs nothing); the message; deliver-once, failed-send retry and dry run; key stable across a line move; ledger round trip, cap and bad file; and the real runner (stdout, failure, missing program, and a slow child killed in under 4 s). **Not built:** the `synapse:<role> replied` check (it would need a Synapse read from `lane-restart`, which the published crate does not depend on). **Not verified:** a live pass over Synapse (a live pass would message real lanes).

## 0.30.6

- **Waits that cannot be forgotten, v1 (CireSnave 2026-11-01: "Perhaps if a lane is waiting for something it must be required to set a timer or arrange for a callback that it can't ignore?"; PM rulings 1A, 2A, 3A).** A lane that waits writes one line per wait in its HANDOFF: `WAIT: <event> | check: <command> | wake: <RFC3339 UTC time>` (new `lane-restart` module `waits`; absolute time only, because a relative one goes stale at the restart that loses the wait). **`lane-restart assert-idle` now refuses** (exit 1, before anything is recorded, so a refused call does not leave the lane looking idle) a HANDOFF with a malformed wait: no event, no `check`, no `wake`, an unknown part, or a `wake` that is not absolute RFC3339; every bad line is named. A wake already in the past is a warning, not a refusal. "Registered" means exactly this: the line carries a valid wake; `lane-restart` cannot see a session timer. **New `lane-restart waits [--role R]`** prints each wait soonest first with the time left (exit 1 on a malformed line). **The startup prompt of every launch** is now "read <role> HANDOFF and continue, and arm every WAIT in it (lane-restart waits)" (`launch::startup_prompt`, the one place it is built), because a session timer dies with its session and the next session must set it again. Tests: parse of every part and each missing or wrong part, list markers and mid-sentence mentions, offsets converted, refusal naming every bad line, the past-wake boundary, report order; the five launch tests that hard-coded the old prompt now use `startup_prompt`. **Not verified:** that a real lane given the new prompt arms a timer (the prompt text and the parser are tested; arming is the model's act). Behaviour change for existing HANDOFFs: a line that starts with `WAIT:` and is not in this format is now refused. v2 (a supervisor polls each `check` and delivers a message to the lane) is a separate PR; the one-line rule in `C:\Projects\CLAUDE.md` is the PM's after this merges.

## 0.30.5

- **`crates/launcher` is renamed `agentlife-launcher` and becomes publishable, so `agentlife` can be.** The root crate depends on it, and a crate with a `publish = false` dependency cannot be published. The old name `launcher` on crates.io belongs to another author (an unrelated CLI task launcher, 2023), so our crate can never be published under it. The PM claimed `agentlife-launcher` 0.0.0 on crates.io. The root dependency uses the `package =` alias form (`launcher = { package = "agentlife-launcher", ... }`), so the 7 `launcher::` uses in `src/launcher_service.rs`, its tests and `src/main.rs` are untouched and no code changes. The crate gains `readme`, `keywords`, `categories`, the two licence files (copied from `lane-state`, same `MIT OR Apache-2.0`) and a README that says why the name differs; `publish = false` is gone. No API of an already-published crate changes, so this is not Breaking. The four crates (`lane-state`, `lane-restart`, `agentlife-launcher`, `agentlife`) are then published at one version, from the merge commit. The `cargo package` check cannot run offline until `lane-state` at this version is on crates.io (UNVERIFIED here).

## 0.30.4

- **`docs/SUPERVISION-INPUTS.md`: facts-only input to the supervision stack mapping (PM-requested; no design, no code).** What the state model is today, 12 failure modes already paid for (each with its rule and merged PR, or marked open with cause UNVERIFIED), what a generic layer could take unchanged versus what stays Claude-specific, what depends on AgentLife's commands and files, and what is not measured. Failure 12 is the restore that said "no session appeared" on `5c62f44` (open defect, cause UNVERIFIED; #215 and #216 merged). Docs only.

## 0.30.3

- **A hook that cannot see itself retries, and a restore reports a visible hook skip at once (PM-accepted follow-up to the unverified restore failure on `5c62f44`).** `SnapshotParents::capture()` now re-reads the process table (3 reads, 25 ms apart) until it contains the hook's own pid, because `sysinfo` returns an empty table without an error when the OS snapshot call fails; if all reads lack the hook, `claude_pid` says "the process table did not contain this process after 3 reads" instead of the hook skipping on a bare "not under a claude process". `hook.log` skip and error lines now end ` [agent <id>]` when `AGENTLIFE_AGENT_ID` is set, and `restore` reads them (`RegistryObserver::hook_log`, `skip_for_agent`): an agent with no session whose hook skipped since its launch is reported `Failed("its SessionStart hook skipped: <why>")` at the next poll instead of after the liveness timeout. Tests: retry until valid, give up after the attempts, one read when the first is good, the log line and its parser (other agent, older, untagged lines ignored), and `settle` failing early. **Cause of the `5c62f44` failure remains UNVERIFIED**; this removes one candidate (one empty read) and makes the next occurrence name its cause.

## 0.30.2

- **Evidence for an open restore defect (PM 2026-10-31: "treat it as a defect in the restore path even if the rerun is green"): main's Windows leg on `5c62f44` (#213) failed attempt 1 and passed attempt 2 on the same commit; `docs/ROADMAP.md` has the incident, my read and what is unverified; the failing test now prints what the next failure needs.** The test: `tests/launch_e2e.rs restore_now_asks_spends_and_starts_the_real_stand_ins_and_a_lane_caller_starts_nothing`; the failure: alpha `Failed("no session appeared within 40 s")` although both stand-in hooks had exited 0 (alpha's in 36 ms, beta's in 161 ms, 40 ms apart), beta `AwaitingDialog`, 40.7 s. Not reproduced locally (6 runs, then 3 rounds of 12 concurrent runs, all pass). Read from the code, **cause UNVERIFIED**: `settle` emits that message only when `progress()` found no session in alpha's registry record; the registry is one file and lock per agent, so the two agents do not contend; `hook::session_start` returns `Ok(Skipped)` with no write and no stderr in three cases (not under a claude process, headless, another claude above), logging only to `hook.log`; a candidate for the first is a silently empty process snapshot (`sysinfo` returns 0 processes when `CreateToolhelp32Snapshot` fails). `System::new()` cannot fail on Windows in 0.40.1, so #208 is not the cause. **Code change, test only:** that test's failure message now includes agentlife's `hook.log` and every agent record in the rig, so a repeat names its cause (a `skipped: ...` line, or a record with no session). Re-run result is in the PR body. Version 0.30.2 is provisional.

## 0.30.1

- **Consent hardening from the PM's review of #210: `Answer::from_channel` and `answer_from_channel` take the channel's `user_request::Outcome` BY VALUE, and the `Proof` documentation says what actually stops a replay.** Before, both took `&Outcome` and cloned the approval into the `Proof`, so anyone holding the same outcome could mint a second `Proof`. Today only `HelloPrompt::ask` holds it and drops it, so there was no hole, but the doc claim ("one approval cannot be replayed") rested on that. Now the approval is MOVED into the `Proof` (this crate holds the only copy it was given), `HelloPrompt::ask` and the tests pass the outcome by value, and the doc names the two layers: (1) no second copy is held here, and a `Proof` is neither `Clone` nor `Copy` and is moved into `resolve`; (2) the store makes a second use worthless: a resolved request's reservation is spent and its pending request closed, so a second `resolve` for it fails whatever approval is offered (`one_approval_cannot_be_replayed_on_a_second_restore` offers a fresh, genuine one). No behaviour change; 32 consent tests and the 5 doctests pass. **Cargo.lock now holds three `sysinfo` versions, read with `cargo tree -i`:** 0.40.1 (this workspace: `agentlife`, `lane-restart`, `lane-state`), 0.39.6 (through `lane-state` 0.14.27 from crates.io, which the `user-request` 0.16 dependency brings in) and 0.36.1 (through `synapse` 6.0.0-rc.123). The PM's note said two; there are three. Harmless to behaviour here (each is private to its dependent) but three copies of the process-table crate are compiled; they go away when `user-request` and `synapse` move to `sysinfo` 0.40. Version 0.30.1 is the PM's allocation.

## 0.30.0

- **Breaking (pre-1.0: the second number; PM ruling 2026-10-31): five `pub` items of `lane-restart` are test-only. Reverse dependencies checked first: none outside this repository.** Population read 2026-10-31: **crates.io** `lane-restart` (newest published 0.14.1, 2026-10-14) has ONE reverse dependency, `agentlife` 0.14.1 (`^0.14.1`), this project's own earlier release, and so the only consumer of any published API of the crate. 0.14.1 is also the last release that has any of these items, read from its published source: `run_with_handlers` and `run_with_handlers_and_window` are in it (`src/host.rs`, `pub`); `LICENSE_MIT_SHA256`, `LICENSE_APACHE_SHA256` and `watcher_count` are not (added after it, never published); **every repository under `C:\Projects`** (68 directories with a `.git` directory, enumerated by directory and searched through each repository's git index, tracked files only; the `agentlife-wt-*` worktrees are the same repository) searched for the five names with `git grep -w`: `LICENSE_MIT_SHA256`, `LICENSE_APACHE_SHA256` and `watcher_count` appear only in `agentlife`; `run_with_handlers` and `run_with_handlers_and_window` appear in `agentlife` and in `OverMind`, whose own `crates/lane-restart` is a separate copy of the original source (its own definitions and its own tests; its `Cargo.toml` has `lane-restart` as a workspace member, not as a dependency on this crate). **Positive controls:** the same loop over the same 68 repositories finds `resolve_launch_model` (a name this crate exports and uses) in `agentlife` only, and finds the crate name `lane_restart`/`lane-restart` in `agentlife` (72 files), `OverMind` (6), `coderipper` and `consent` (2 each, strings and prose, no dependency). Nothing outside the crate uses any of the five, so none is kept pub; if one turns out to be needed downstream, restore it as a `public_api` entry. **The rest of this entry:** CodeRipper 0.10.0 `reachability` (Medium, 19 rows: 18 in `lane-restart`, 1 in `pin-plan`; PM order: each decided on its own, none waived in bulk).** Re-run on `f65397d` with the workflow's flags, each item looked up for what calls it: **(a) test-only, now `#[cfg(test)]` (5 in lane-restart):** `LICENSE_MIT_SHA256` and `LICENSE_APACHE_SHA256` (`lane_new_remote.rs`; used only by the tests that pin the embedded licence texts), `WatchHub::watcher_count` (`watch.rs`), `run_with_handlers` and `run_with_handlers_and_window` (`host.rs`; the host's own entry is `run_with_handlers_and_window_watched`, these are the unwatched shape its tests run through). **These are pub items of the published `lane-restart` crate, so making them test-only is a Breaking change in principle (pre-1.0: the second number); nothing in this repository or in the OverMind notes I could read names them. The PM allocates the version.** **(b) test-only in an unpublished crate (1 in pin-plan):** `pin_line` is now `#[cfg(test)]` (`pin-plan` is `publish = false`; the planner calls `pin_line_as`). **(c) given a real caller (1):** `spec_channels::check_synapse_only` is now the post-condition of `specs synapse-only`: a rewrite whose result is not the end state (config, `server:synapse`, no claude-peers) is refused instead of written; the new test `a_synapse_only_rewrite_lands_in_the_checked_end_state` runs peers-only, both channels, and another channel kept with and without `--strict`. **(d) declared public, one entry per ITEM with its own reason, in a new `crates/lane-restart/.coderipper.toml` (a member reads its own file; 12 entries):** `find_matching_handler` (the plain form; the host calls `find_matching_handler_resolved`), `launch_and_wait` (the lane-start seam documented for OverMind's reuse), `resolve_model` (the CLI path uses `resolve_launch_model`), `LAUNCHER_RECORD` (deprecated on purpose since 0.15.2 so code that names it compiles), `SpecFile::with_wsl` and the seven `wsl.rs` helpers (`default_state_dir`, `state_dir_or_default`, `unc_path`, `unc_state_dir`, `unc_claude_dir`, `parse_distro_list`, `distro_installed`): the WSL launch mode is built and held for CireSnave, so they have no production caller until the hold lifts. They are printed by CodeRipper as `declared-public` with the reason, not hidden. Result: `coderipper check reachability --workspace` reports `no findings (24 waived, shown above)` (the 12 above plus the 12 agentlife `public_api` entries already in the root file). fmt, clippy `--workspace --all-targets -D warnings` and `lane-restart`/`pin-plan` lib+bin tests (652+25+11) pass. Version 0.30.0 is the PM's allocation (Breaking).

## 0.29.63

- **Docs only:** a release record required by a CodeRipper rule. Version 0.29.63 is the PM's allocation.

## 0.29.62

- **Licence headers (CodeRipper 0.10.0 `licence`, Medium: "22 of 133 source files carry no SPDX-License-Identifier in their first 15 lines"; PM order): the 22 files now carry one.** One line added at the top of each, nothing else changed (22 insertions, 0 deletions): `// SPDX-License-Identifier: MIT OR Apache-2.0` on the 13 `.rs` files (`crates/lane-restart/src/handlers/real_records.rs`, the four `cli_basics.rs`, `launcher`, `runner-lint` and four `src/*/tests.rs` test modules, `src/consent/real/tests.rs`, `examples/synapse_outbox_check.rs`), and `# SPDX-License-Identifier: MIT OR Apache-2.0` on the 8 `scripts/**/*.ps1` and `docs/spike/synapse_reconnect_probe.py`. The value is the one the other 111 `.rs` files use and the workspace `license` field; `LICENSE-MIT` and `LICENSE-APACHE` are in the repository. A comment before a PowerShell comment-based help block or `#Requires` line is allowed, and before a Python module docstring it leaves the docstring in place. Verified: the two script-driven tests that run these scripts on Windows (`runner_setup_acl`, `runner_setup_service`) pass. The one `licence` finding left is Info: `LICENSE-MIT` names a person as the copyright holder, which is the licence text. Version 0.29.62 is the PM's allocation.

## 0.29.61

- **Security-sensitive (PM TASK 2026-10-31, shape agreed, PM reads the whole diff): the restore-consent backend is rebuilt on `user-request` 0.16.0, so an approval can only be the one the real channel issued; ends the standing-rule exception from the dependency PR (#208).** Why: 0.16 makes `user_request::Approval` `#[non_exhaustive]` ("an approval can only come from a channel", their audit 2026-10-18), and `UserRequestBackend::resolve` built one itself after the person answered (`consent/real.rs:270`), from our own `Outcome::Approved`, with `approved_at: now`. **Design:** `consent::Prompt::ask` returns an `Answer { outcome, proof }`; `Proof` wraps the `ur::Approval` the Hello channel returned and cannot be made by this crate (`Answer::from_channel` is the only way in); `Consent::resolve` takes the `Answer`. `UserRequestBackend::resolve` records an approval only if it is the channel's own **and** its kind, subject and requester equal the held request's; `Approved` with no proof, or a proof for another request, releases the reservation as "not asked" (the request stays pending, nothing granted, nothing spent) and fails the call. `Proof` and `Answer` are not `Clone`/`Copy`, so one channel approval cannot be kept and replayed (PM). `outcome_from_channel` is replaced by `answer_from_channel`; `ur::Request` gets `allowed_lanes: None` (only a secret request fills it). Tests (`consent::real::tests`): the channel's answer maps without inventing an approval (every non-approval carries no proof); an approval with no proof is refused, the request stays pending, nothing can be spent, and a real approval still works afterwards; an approval the channel gave for another request is refused; a second approval for an already-spent request is refused and the one-use grant is spent once; a denying, timing-out, unavailable or refusing channel (a subject that is not a plan: the channel itself refuses) authorises nothing; in every test an approval is minted by `ur::HelloChannel` over a scripted person, never written by hand. Doctests (compile_fail, each with a control): an `Approval` cannot be written outside `user-request`; an `Answer` with a claimed proof cannot be built; `Proof` is not `Clone`. Mutations (each red, restored green): the subject comparison dropped (the other-request test), and the refusal return dropped (the no-proof test). **0.16 also changed the store's protector, and we pin the old behaviour on purpose (PM, 2026-10-31):** `locate::PROTECTOR` was DPAPI and is now a tiered protector that, off Windows, keeps the store key under a key-encrypting-key FILE beside the store. The first CI run of this PR failed on Linux for exactly that (`the_production_backend_uses_the_shared_stores_place_and_dpapi` and `hook_e2e::restore_without_an_approval_starts_nothing_and_leaves_a_pending_request` expected the store to refuse; it opened). A key file is weaker than DPAPI and buys a Windows-only restore path nothing, so `UserRequestBackend::production` calls `refuse_off_windows(cfg!(windows))` first and fails with the 0.11.1 wording (`DPAPI is Windows-only ...`); the two tests stay as written and pass on every OS, and `the_production_store_is_refused_off_windows_with_the_old_message` holds the guard (the function takes a bool so it runs everywhere; on a non-Windows host it also calls the real constructor). Version 0.29.61 is the PM's allocation.

## 0.29.60

- **Tests only (PM NOTICE 2026-10-31): the `relaunch` tests no longer read the machine's own state directory, and a guard keeps it so.** The hazard, from my #205: six tests call the real `kill_and_relaunch`, whose `DirSpecStore` reads (and on a launch writes) `C:\Projects\.lane-state`, and they named the real lane `overmind`. Since #205 the real store returns `overmind`'s recorded spec, whose flags replace the `;` flag under test, so `relaunch::tests::kill_and_relaunch_refuses_a_launch_arg_carried_over_flag_value_containing_a_semicolon` failed on any box that runs the lane (it passed on clean CI, which is why #205 merged green). Now the test module shadows `kill_and_relaunch` with one that runs the same code through `kill_and_relaunch_persisting` with an empty temporary directory and a spawn that must not be reached, and the 20 `state_with_role("overmind")` become `testlane`. **Guard** `relaunch::tests::no_test_here_calls_the_real_restart_or_names_a_role_the_machine_runs`: a source scan that no test names the real `kill_and_relaunch`, and that no role a test names has `<role>.launch.json` or `<role>.json` in the real state directory (with a control that the scan finds roles). The second half only bites on a box that runs lanes; a clean CI runner has none. **Limit, said plainly:** it covers `relaunch.rs`'s tests; other modules' tests also name real roles (`baracuda` and others) but go through temporary directories, and a project-wide rename is not done here. Mutations (each red, restored green): a test role put back to `overmind` turns the guard red with the file named; the shadow removed with `overmind` restored reproduces the original failure. **Also in this PR, its own entry (PM NOTICE 2026-10-31: a test that fails 1 in 4 under load is a defect): `host::tests::a_folder_trust_answer_is_logged_for_the_pm_and_announced_as_one_line` raced `notify::enqueue`.** `enqueue` writes `<stamp>.tmp` and renames it to `<stamp>.json`; the test took the first file `read_dir` showed and `unwrap`ped its `read_to_string`, so it failed when it caught the `.tmp` just before the rename (panic at the `unwrap`, 2 of 25 full-suite runs of the test binary on this box). It now takes only a `.json` file. Not a sleep or a deadline: a read of a name that was about to disappear. **Still open, with what is known:** `host::tests::no_helper_thread_outlives_a_host_run` failed with `run 1: helper threads still alive after return: ["pty-reader"]` (2 of about 12 full-suite runs; 0 of 20 `host::` runs, 0 of 20 runs at 32 threads, 0 of 3 rounds of 16 single-test processes, so it needs the rest of the suite running beside it). The message means the PTY reader was still blocked in `read` after the host's fixed `READER_END_TIMEOUT` of 3 s (`drain_tail` returns early only on a disconnect, which the reader causes by ending; the reader clears its `LiveFlag` before its sender drops, so a late flag is not the cause). Cause UNVERIFIED: either the ConPTY close takes longer than 3 s on a loaded box, or a process spawned by a concurrent test inherited the pipe handle and holds it open. It is a wall-clock assumption in the test, not a missing join. Not retried away; the next step is to log, in the failure message, how long the teardown waited, and to measure with the suite's process-spawning tests held back, before any change to the 3 s. Version 0.29.60 is the PM's allocation.

## 0.29.59

- **Dependencies to their latest versions (CireSnave's standing rule; CodeRipper 0.10.0 `dependency-freshness`, PM order), with one named exception.** Upgraded: `sysinfo` 0.39.6 -> 0.40.1, `vt100` 0.16.2 -> 0.18.1, `saphyr` 0.2.2 -> 0.3.3, `persistant` 0.9.42 -> 0.14.3 (manifest said 0.9.28), `synapse` and `synapsed-client` 6.0.0-rc.101 -> rc.123, `serde_json` 1.0.151 -> 1.0.154, `rustix` 1.1.5 -> 1.1.6, `sha2` 0.11.0 -> 0.11.1. MSRV unchanged (1.95: sysinfo 0.40.1 still declares 1.95). **Source changes the upgrades forced:** (1) `sysinfo::System::new()`, `System::boot_time()` and `Disks::new_with_refreshed_list()` are fallible in 0.40. Each of the 19 `System::new()` call sites answers as it would for a process it cannot find, never as "safe": liveness `false`, identity/cwd/cmdline `None`, a shell-descendant or process-table enumeration `Err(EnumerationFailed)` (which already counted as UNSAFE), a kill `Err(Failed)` (refused, never killed), a unix presence check `Other` (never signalled), an empty parent snapshot, `free_memory_gb` `None`, `has_child_named` `false`; `RealParentProcess::with_snapshot` returns `None` when the table cannot be opened; `intent::boot_time` falls back to now as before; `disk::probe` returns its existing `Err(String)`; `Disks` is a slice now (no `.list()`). (2) `vt100` sizes are `NonZeroU16` and `contents_formatted` is a `String`: `host::screen_text`, `Parser::new` call sites (a zero size falls back to 1) and `watch::snapshot_of` follow. **STANDING-RULE EXCEPTION, `user-request` stays at 0.11.1 (0.16.0 is out):** 0.16 makes `Approval` `#[non_exhaustive]` ("an approval can only come from a channel", their audit 2026-10-18), and `src/consent/real.rs:270` builds one itself after the person answers, so it does not compile. Moving to 0.16 means rebuilding that module on `user_request::channel::HelloChannel`/`Consent`, a security-sensitive change the PM reads in full: its own PR (#210, PM go given), then this exception ends. Verified: `cargo fmt --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --lib --bins` over the workspace, with one failure on this box that is not from this change: `relaunch::tests::kill_and_relaunch_refuses_a_launch_arg_carried_over_flag_value_containing_a_semicolon` fails here because the real state dir holds a spec for the real lane `overmind` (since #205 the real spec store reads it); it fails the same on `main`, passes on clean CI, and has its own PR (#209). Another test, `host::tests::no_helper_thread_outlives_a_host_run`, failed once in four full-suite runs and passes alone and on rerun (timing under load; not caused by this change, UNVERIFIED on `main`). Version 0.29.59 is the PM's allocation.

## 0.29.58

- **CI (PM TASK 2026-10-31, go given): the portfolio job calls coderipper's `portfolio.yml` at commit b45eb41f (CodeRipper 0.10.0) instead of c665210 (0.8.19).** The task said "re-sync `portfolio.yml`", but agentlife has no copy: `.github/workflows/ci.yml` calls the reusable workflow by SHA, so this is a one-line repin. Why: main's portfolio job was red on every push ("a rule did not run"), because the 0.8.19 workflow fails the job on the lint-suppression ratchet note "a run on the default branch", which b45eb41's workflow excludes. b45eb41 is the newest coderipper commit touching `portfolio.yml` and its file is byte-identical to coderipper `main` 62348f4. The repin also brings 12 workflow commits (+187/-7 lines): Git for Windows bash, a member-by-member workspace sweep, `DOCS_RS=1`, protoc, a per-run binary and build cache, a disk-free step with an 8 GB floor, an installed-version check, and CodeRipper 0.8.19 -> 0.10.0. The PR's own portfolio run under 0.10.0 passed. **CodeRipper 0.10.0 findings printed by a local sweep of `a6a67f4` (same flags as the workflow, exit 0), by name; none waived here, each gets its own PR or an entry with a reason (PM order: dependencies, then SPDX and the patent sweep):** Medium `dependency-freshness` x10 (persistant 0.9.42 -> 0.14.3, user-request 0.11.1 -> 0.16.0, vt100 0.16.2 -> 0.18.1, saphyr 0.2.2 -> 0.3.3, sysinfo 0.39.6 -> 0.40.1, synapse and synapsed-client 6.0.0-rc.101 -> rc.123, serde_json, rustix, sha2); Medium `licence` (22 of 133 source files without an SPDX line in the first 15, first `crates/lane-restart/src/handlers/real_records.rs:1`); Medium `patent-sweep-record` (no `docs/PATENT-SWEEP.md`); Medium `reachability` x18 in `lane-restart` (for example `find_matching_handler`, `run_with_handlers`, `run_with_handlers_and_window`, `LICENSE_MIT_SHA256`); Medium `unused-return-values` (`write_handoff` at `lane_stop.rs:394`); Low `dependency-freshness` x60, `lint-suppression` x23, `unused-return-values` x12; 12 `declared-public`. Version 0.29.58 is the PM's allocation.

## 0.29.57

- **Docs only (PM FIX 2026-10-31, "do group 2 now"; CireSnave: "Get claude-peers out of our workflow and get every lane on Synapse."): a "Retired 2026-10-31" notice under the title of the five documents that describe claude-peers, the broker or peer ids as how things work today** (`README.md`, `docs/GLOSSARY.md`, `docs/GRACEFUL-STOP.md`, `docs/PLAN.md`, `docs/TASKS.md`). Per the PM's rule the dated measurements and design history (`DESIGN`, `DESIGN-REVISION-3`, `ROSTER-SCHEMA`, `RESTORE-GAP-ANALYSIS`, `PROPOSAL-STATUS-PEERS-JOIN`, `V0.1`, `RESTART-TOOL-DESIGN`, `SYNAPSE-REQUIREMENTS`, `ROADMAP`) are untouched, as is `CHANGELOG.md`. The notice says the broker code stays until every lane answers a PING on Synapse and is then deleted in its own PR. `docs/LANE-NEW.md` changed in 0.29.56. **Not changed, on purpose:** the code and tests that still speak to the broker (`tests/hook_e2e.rs`, `launch_e2e.rs`, `plan_properties.rs`, the `approvals` fixtures): they test behaviour that still exists and change in the group-1 PR. Version 0.29.57 is the PM's allocation.

## 0.29.56

- **Added (PM TASK 2026-10-31, CireSnave: "Get claude-peers out of our workflow and get every lane on Synapse."), step 2: the Synapse-only end state is a tested definition, and new lanes start in it.** `spec_channels::check_synapse_only` fails when launch args lack `--mcp-config`, lack `server:synapse`, or still carry `server:claude-peers`, and names each. `lane-new` now writes `--mcp-config <state>\<role>.mcp.json --dangerously-load-development-channels server:synapse` (no claude-peers; `docs/LANE-NEW.md` follows). `status` marks a live lane that cannot receive Synapse pushes `NO-SYNAPSE` (the `channels=` text still shows `peers` where it is loaded). The command that applies the end state to recorded specs already exists (`specs synapse-only --role R...`, PM only). Tests: the three failure modes each named, and `lane-new`'s spec passes with controls for each. **Fixed in the same PR (PM FIX 2026-10-31): `agentlife restore` dropped `server:synapse` and `--mcp-config` from every plan.** `plan::rebuild` accepted one `server:claude-peers` value only, so a Synapse-only spec lost its channel (and the 14 "both" specs lost `server:synapse`, which fell to the dropped positionals), and `--mcp-config` was always dropped, which leaves `server:synapse` naming a server that never loads. Now the `server:` names after the flag are read to the next non-`server:` token, `ALLOWED_CHANNELS` is `server:claude-peers` and `server:synapse` (written in that order, once each, anything else still flagged `channel-not-allowlisted`), and `--mcp-config` is kept only as a path ending `.mcp.json` (inline JSON, which can carry a secret, and any other file are dropped and flagged `mcp-config-not-allowlisted`). Tests write a real `<role>.launch.json` and read it back through `spec_launch::load`: a Synapse-only spec restores with its config and channel; both channels come out in one order whatever the record's order; a foreign channel and an inline or foreign config are dropped and flagged. Mutation (`ALLOWED_CHANNELS` with synapse removed) turned three tests red, restored green. Rebased onto main a6a67f4+#206 as the diff of its own files only (6 files), after the first attempt showed already-merged content. Version 0.29.56 is the PM's allocation.

## 0.29.55

- **Fixed (PM TASK 2026-10-31): `lane-new --apply` stopped at step 7 with "lane-restart start: refused - only the PM session may start a lane, and the caller could not be verified: this command is not running under a claude session".** Evidence from the PM's run (`lane-restart.exe lane-new surfaceant surfaceant --apply --plan 359152881bbbdf92`): steps 0-6 ok, step 7 refused; the same `start` run by hand from the same Git Bash session with the installed exe worked. Cause: step 7 runs `std::env::current_exe() start --role R --model M --reason lane-new` as a CHILD of the `lane-restart` that is running `lane-new` (so it is the NEW exe, not the installed one; the installed exe was not involved). `lane_state::claude_proc::claude_parent_pid` walks up from the child skipping ONLY known shells, and its first ancestor is `lane-restart.exe`, which it refused as a stranger (`UnexpectedAncestor`) before it ever reached the `claude` four hops up. Now the walk also passes through this tool's own `lane-restart` image (`names::is_lane_restart`). It borrows no identity: the answer is still the NEAREST `claude` above, so a process under a lane's session is that lane, and one under no `claude` is still refused. Tests: the exact chain (`start <- lane-restart <- bash x3 <- claude`) now resolves to the claude pid; controls: a `node` in that position is still refused, a `lane-restart` with only `services.exe` above it is still refused, and with two `claude` above the nearest is the answer. Mutation (restore the shell-only check) turned the test red, restored green. **Not reproduced end to end**: a real `lane-new --apply` is the PM's, so the proof here is the unit chain, which is the shape the error text names; the PM's rerun on a throwaway role is the real check. Version 0.29.55 is the PM's allocation.

## 0.29.54

- **Fixed (PM TASK 2026-10-31 URGENT): a restart or a stop overwrote the lane's launch spec with the running session's flags, undoing every `specs ...` edit.** Evidence from the PM: after `specs both-channels` kiss's spec read both channels; kiss's own `lane-restart --self` then rewrote it with `written_by=restart` and only `server:claude-peers`, and the new session had no Synapse tool. Cause: `kill_and_relaunch_persisting` built the spec to write (and to launch from) with `LaunchSpec::try_from(state)`, whose `launch_args` are the RUNNING session's argv, and `lane_stop::build_stop_plan` did the same for the suspended spec. Now both keep the flags of the complete spec already recorded for the role (`SpecStore::existing`, read through `DirSpecStore`; `carry_spec_flags`): the session's explicit `--model` is kept, every other carried flag comes from the spec; with no complete spec the session's flags are used as before. So the new session is launched with the edited flags and the spec on disk is unchanged by the restart. Tests: a restart with an edited spec on disk keeps it in the spec AND in the argv given to the spawn (control: with no spec, the running flags are recorded and launched, no `server:synapse`); a stop keeps the edited flags in the suspended spec (control: without a recorded spec, the session's). Mutations (each made the named test red, restored green): the restart's `carry_spec_flags` call replaced by a no-op; the stop's `with_recorded_flags` call replaced by `state`. `restart --dry-run` shows the spec's flags too (it prints the stop plan's state). Version 0.29.54 is provisional.

## 0.29.51

- **Added (PM TASK 2026-10-31, CireSnave: "Get claude-peers out of our workflow and get every lane on Synapse."), step 1 of the move: `lane-restart specs both-channels --role R... [--dry-run]` and a `channels=` column in `status`.** Measured from the `claude.exe` command lines: 3 lanes loaded only Synapse, 10 only claude-peers, 14 both. The command brings a recorded spec to `--mcp-config <state>\<role>.mcp.json --dangerously-load-development-channels server:claude-peers server:synapse` (other `server:` names kept, an existing `--mcp-config` kept); writing is PM only, a `--dry-run` writes nothing and any caller may run it. Refused, untouched: the config file missing or without a `synapse` server, `--strict-mcp-config` in the spec, a bad role. One backup per spec, `<role>.launch.json.pre-both-channels`, never overwritten. A running session is not touched: it takes the change at its next launch. `status` prints `channels=mcp+peers+synapse` (a missing flag is `-`, an incomplete lane is marked `INCOMPLETE`, a live lane whose state recorded no launch arguments is `?`) and `--json` carries `channels`. New `spec_channels::check` is the one definition of a complete spec; a test runs `lane-new`'s spec through it with each of the three flags removed in turn. Tests: `check` names each missing flag; each measured shape (Synapse-only, peers-only with no config, no dev-channels flag, another channel present) completes and is idempotent; a rewrite writes one backup and a second run is `Unchanged`; refusals leave the spec alone; the status column reads a live lane and nothing for a dead one. Mutation (turn `complete()` into mcp+peers only) turned the check test red, restored green. Dry run on the machine (the 10 peers-only roles): 10 would be rewritten, 0 unchanged, 0 refused, nothing written. Version 0.29.51 is provisional.

## 0.29.50

- **Docs only (PM TASK 2026-10-30, board 340 option A): `docs/RUNNER-ACCOUNTS.md`, the changeover for the live runners.** Read from the machine and GitHub, nothing applied: PersistAnt (`gh-runner`, untouched, keeps `Hyper-V Administrators` for `machine-durability.yml` line 49), `licence-tools` (private, persistent) moves to `ghr-licence-tools` in `C:\ghr-licence-tools`, and `ThinkersFoundation-site` is found **public with a persistent runner (RUNNER-SETUP 2a forbids it), service Stopped, runner offline**, so it is removed and, if wanted, re-registered ephemeral as `ghr-tf-site`. Pastes the unedited dry runs (exit 0, new accounts and roots absent before), the no-jobs precheck, order, read-back and undo. Not measured and said so: PersistAnt's labels and ephemeral mode (bot gets 403; the PM reads them in step 0). Version 0.29.50 is provisional.

## 0.29.49

- **Fixed (PM HOLD on #200): `lane_new_host::run_tests::an_honest_run_provisions_then_starts_and_cleans_up_its_roles_file` failed on Linux CI on `main` since 7ab6da2.** Cause (read from the CI log, run 41167811564): step 7 reported "no non-empty host-<role>-<pid>.log ... written since the start" while steps 0-6 were fine. The fake host wrote its log within milliseconds of `since = SystemTime::now()`, and Linux stamps a file with a coarse kernel clock that can read behind that, so `mtime < since` and the log was skipped. It was **not** the forge: steps 1 and 2 read `later` (the fake), step 0 read `nothing in the way`, and `run_full` is called with no `Vcs`. The fake now stamps its log 5 s ahead, as a real host's later write is. Production code is unchanged. Tests also stop using the real lane name: `rockfish` becomes `zetafish` in the `lane_new*` test modules. Control: the 40 `lane_new` lib tests pass with `gh` removed from `PATH` (`Get-Command gh` empty first). Not reproduced locally (Windows has a fine clock); the fix is argued from the log, and CI on this PR is the test.

## 0.29.47

- **Docs only (PM TASK 2026-10-30, board 339 option A): `docs/RUNNER-ACCOUNTS.md`, the cpufish runner.** Corrects a wrong fact: oneAPI/oneMKL **is** installed, at `C:\Program Files (x86)\Intel\oneAPI` (`2026.1`, `latest`, `mkl\latest\include\mkl.h` present, `icpx.exe` under `compiler\latest\bin`, `BUILTIN\Users` read-and-execute); the earlier note looked under `C:\Program Files` only. `MKLROOT`/`ONEAPI_ROOT` are unset. Re-ran the cpufish dry run at `origin/main` ce69169 and pasted its output (exit 0, `ACL preflight: clean`; `gh-runner-cpufish` and `C:\gh-runner-cpufish` absent before and after, read with `Get-LocalUser` and `Test-Path`). Adds an explicit undo block (removal token, `-Remove -Apply`, `Remove-LocalUser`, delete the root, a read-back with a positive control). The elevated paste block is unchanged. No machine change. Version 0.29.47 is provisional.

## 0.29.46

- **Tightened before merge (PM HOLD on #198, from pm-assist's security read): `--apply` needs a plan hash, and an existing repo must be empty or seed-only.** (1) A clean dry run ends with `plan <16 hex>`; `--apply` is refused unless `--plan <that hash>` is given, and the hash (`lane_new::plan_hash`) is over the role, `org/repo`, model, the five roots, and the name and SHA-256 of every seed file (which carries the repo name into the stub crate), so a typo'd role or repo, another model, another root or another build's seed gives a different hash and **nothing is read, written or run** (`run_apply` is the only path from the binary to an applying `run_full`). It is computed from the arguments, not from what exists, so a resume after a failed step 7 still matches the plan that was read. (2) Step 2 refuses an existing repo whose `main` holds any file that is not a seed file (`Vcs::remote_paths`, the git tree listing, refused if truncated), and a checkout holding any file `git add -A` would commit that is not a seed file (`Vcs::local_paths`), in the dry run too, before any clone, commit or push; an empty repo or one holding only seed files (the resume case) is completed. Tests: hash printed, absent on a failed dry run, stable across a partial run, accepted when right; six refusals (no plan, typo'd role, typo'd repo, other model, wrong hash, empty hash) each run nothing and write nothing; the hash covers each argument and the roots; a remote with an unrelated file refused in dry run and apply with nothing cloned, committed or pushed and the remote unchanged; a resume repo with a subset of the seed is completed to exactly the seed; a checkout with a stray file refused with nothing committed and the file left alone; the `--plan` flag parses. Mutations (each turned exactly one test red, restored green): plan comparison always true, remote extras ignored, local extras ignored.

- **`lane-restart lane-new`, slice 3: Synapse identity (step 6), start (step 7), the disk floor, and `--apply` is on (docs/LANE-NEW.md; PM RULING 2026-10-30).** New `lane_new_host` module: the two external commands sit behind a `Host` trait (`disk_floor`, `provision`, `start`, `claude_alive`) the way `Vcs` fronts `gh`/`git`; `RealHost` runs `pwsh scripts/synapse-provision-weekly.ps1 -RolesFile <temp file holding only this role> -Apply` and `lane-restart start --role R --model M --reason lane-new` (this exe, argument arrays). **Read-backs, never exit codes:** step 6 requires the script's printed counts to be exactly one role, none refused, none `other`, **and** `roles/<role>/cert.pem` and `synapsed.json` present in the lane home (`already` if both are); step 7 requires the lane's own `<role>.json` to name a pid the process table says is a live `claude`, the spec to read `running`, and a non-empty `host-<role>-<pid>.log` written since the step began (its absolute path is printed); exit 2 (dev-channels dialog) is `ok` and says someone must confirm it. Step 7 never runs after a failed step 6; step 0 gains the disk-floor refusal; a rerun after a started lane is refused by step 0 (`<role>.json` exists), never a second start. `run_with` keeps its signature (host `None` lists 6 and 7 as later); `run_full` adds the host. `run_lane_new_cmd` drops the `--apply` refusal and writes one ledger line per apply. Tests (all against a fake host, none provisions or starts anything real): an honest run (order disk, provision, start, alive; the roles file held this role only and is removed), a dry run runs nothing, each of four step-6 lies (refused, two roles, no cert, no announce) stops the run before any start, each of five step-7 lies (no state, dead pid, spec still suspended, empty host log, start fails) fails step 7, the dialog case, a full disk refuses before any write, a rerun after a start is refused, a failed 7 converges on rerun with step 6 `already`, the counts parser and the host-log matcher (a longer role name and a non-numeric tail are not this lane's). Mutation: `claude_alive` ignored plus the step-6 file check made unconditional turned 3 tests red; restored, 10 green. **Not run:** `--apply` against anything real; the first real run is the PM's, on a throwaway role, dry run first. Version 0.29.46 is provisional.

## 0.29.45

- **`lane-restart lane-new`, slice 2: the repo (step 1) and the clone + seed (step 2) (docs/LANE-NEW.md; PM RULING 2026-10-30).** New `lane_new_remote` module. `gh` and `git` sit behind a `Vcs` trait (the real `GhGit` runs each with an argument array, never a shell); every step is tested against an in-memory fake. Step 1 creates `ThinkersJournal/<repo>` public with the bot's ambient token and reads visibility back (a private repo, or a create that does not read back, fails). Step 2 clones to the absolute `C:\Projects\<repo>`, writes the **seed** (12 files: README, HANDOFF, `.gitignore` `/target`, `.gitattributes`, `LICENSE-MIT`/`LICENSE-APACHE`, `deny.toml`, capant's CI (fmt, clippy, test x3 OS, doc, cargo deny, advisory portfolio; no `hashFiles` guards), `CODEOWNERS`, and the **stub crate**: `publish = false`, version 0.0.0, `Cargo.lock`, `src/lib.rs`), commits, pushes, then reads back that `main` is the pushed commit and every file is there byte for byte. It never overwrites: a file that exists and differs (on the remote's `main` or in the checkout) fails the step; a commit made but not pushed is pushed on the rerun. Sources, read 2026-10-30: licences = onemkl `origin/main` (SHA-256 pinned in code and tested), CI/`deny.toml`/`CODEOWNERS` = capant `7639c53` minus its `capant-check` job, `.gitattributes` = onemkl's; templates are marked `-text` so they embed byte for byte. The dry run now also **reads** GitHub (repo visibility, `main`'s head and files) and the clone directory, and creates and writes nothing. Step 8 prints the `protect-main.sh` command with the required job names; it is never run. **`--apply` is still refused** (slice 3: provisioning, start). Tests (15 new): licence hashes (with a changed byte as control), unguarded required jobs, the stub's `Cargo.lock` against `cargo metadata --locked` (with a wrong lock as control: a first version using `--no-deps` accepted the wrong lock and the control caught it), repo create once/read back/private/lying create, seed an empty repo and read every file back, second run does nothing, a push that did not land fails (honest push as control), dry run changes nothing, never overwrite (remote and checkout), another remote's checkout found by step 0 before a repo is created, unpushed commit pushed on rerun, full run converges, early failure writes no lane file, every directory handed to git is absolute. Mutation: dropping the remote-differs check turned 1 red, dropping the pushed-head read-back turned 1 red. The real `GhGit` was exercised read-only once against `ThinkersJournal/cpufish` (public, head `76f9d30`, `Cargo.toml` 642 bytes, a missing file `None`, a nonexistent repo `Absent`); create, clone, commit and push have **not** run against GitHub. Not run: a seeded repo's CI (the first push of a real lane is the test). Version 0.29.45 is provisional.

## 0.29.44

- **Docs only (PM RULINGS 2026-10-30, lifting the 8b hold): `docs/RUNNER-SETUP.md` section 8b, the PersistAnt runner.** Read-only facts: public repo, service `.\gh-runner`, `gh-runner` is in Hyper-V Administrators because `machine-durability.yml`'s `power-loss` job needs it, three workflows tabulated against section 2a/5.1h; whether the runner is ephemeral was **not read**. Plus ROADMAP row 8 (a runner account per runner) and its design, `docs/RUNNER-ACCOUNTS.md`: the measured shared-root ACL (`gh-runner` and `gh-runner-private` have Modify on all of `C:\gh-runner`, inherited into every runner directory), add-only accounts, groups listed not defaulted, five tests first, and the cpufish dry run (separate account and root; nothing created) with the one-paste command list; and `docs/RUNNER-REREGISTRATION.md` + ROADMAP row 9 (re-registering ephemeral runners is AntSpawn's GitHub adapter, read at `ecb6f76`: built but no job run end to end; the PM's three rulings recorded: an org JIT group for named ThinkersJournal repos is allowed, the `account` launcher with a row-8 account, and no cpufish self-hosted job before AntSpawn's end-to-end proof). No code. Version 0.29.44 is provisional.

## 0.29.43

- **Docs only (PM RULINGS 2026-10-30): `docs/LANE-NEW.md` question 7 answered (the seed includes a stub crate, `publish = false`, version 0.0.0, no `hashFiles` guards) and the MCP key-order wording corrected; ROADMAP row 7 records the `hook_e2e` flake with the red and green job ids and an untested hypothesis.** No code. Version 0.29.43 is provisional.

## 0.29.42

- **`lane-restart lane-new <role> <repo> [--model M]`, slice 1 (docs/LANE-NEW.md; PM TASK 2026-10-30).** New `lane_new` module. PM only (the `specs import` caller check). Validates names, model (never Opus) and what exists, then plans the lane's MCP config (a `serde_json::Value`), launch spec (a `SpecFile` through `spec::write_atomic`: `suspended`, no `stop_kind`) and `roles-soak.txt` entry (line endings kept, weekly-script name rule), with every path absolute (`Roots::new` refuses a relative one). Each step is check, act, read back, `already` when its end state holds, and an existing artifact that differs is refused before any step writes. The binary only plans: **`--apply` is refused** until the repo/seed (slice 2) and provisioning/start (slice 3) steps exist; the apply path is exercised by the tests. Not done: the disk-floor check (comes with start), steps 1, 2, 6, 7. Tests (9): dry run writes nothing with the apply run as control, rerun converges, step 0 refuses before writing, backslash/quote round trip, relative root, MCP shape, soak CRLF/duplicates/unsafe line, and in `start.rs` that the real `plan_start` accepts the spec for the PM and the launcher refuses it (`stop-unclassified`). Mutation: spec written `running` turned 2 red, no absolute-path check turned 1 red. MCP config keys are serde's sorted order (`args, command, env`), not the hand-written order of existing lanes; same content. Version 0.29.42 is provisional.

## 0.29.41

- **Docs only (PM RULING 2026-10-30): the PM's answers to six of `docs/LANE-NEW.md`'s seven questions folded in.** The bot token creates the repo (no pause step, no `--continue`); a new lane's spec has `stop_kind` absent, not `hard`; CI seed in capant's shape and the protection command printed; onemkl is the licence reference; the cwd incident recorded as the test. One question left (7: CI seed in a repo with no `Cargo.toml`). No code. Version 0.29.41 is provisional.

## 0.29.40

- **Docs only (PM TASK 2026-10-30): `docs/LANE-NEW.md`, design of `lane-restart lane-new <role> <repo>`, plus ROADMAP row 6.** Eight read-back steps, the PM's three paid failure modes as rules and tests, six open questions. No code. Version 0.29.40 is provisional.

## 0.29.39

- **Docs only (PM ruling 2026-10-30): `docs/LINUX-GPU-RUN-SLICE1.md`, slice 1 of the Linux `gpu-run` (#189): `gpu-run.sh` spec, test plan, and the script and its 22-check test inline.** Run once on WSL2 Ubuntu 24.04: 22/22; mutation (child gets the lock fd closed) turned T6 red. Not run: real `/run/lock` tmpfs, `fs.protected_regular`, second user, container, GPU. Version 0.29.39 is provisional.

## 0.29.38

- **Docs only (PM TASK 2026-10-30): `docs/SYNAPSE-MCP-RECONNECT-MEASURE.md` and `docs/spike/synapse_reconnect_probe.py`, a scratch-daemon measurement of the Synapse adapter across a `synapsed` kill.** The adapter stays up and delivers 0.3 to 0.9 s after a daemon is reachable, but in 3 of 4 kills it started a replacement daemon itself within about 2 s, so no gap longer than that was measured. Adapter only (no Claude session); two runs are marked invalid in the doc. The live `synapsed` was not touched.

## 0.29.37

- **Docs only (PM TASK 2026-10-30, Fuel ROADMAP hardware-free step): `docs/LINUX-GPU-RUN-DESIGN.md`, the Linux counterpart of Fuel's `gpu-run` lock and `cuda-build` slots for the Windows/Linux dual-boot desktop.** `flock(2)` on tmpfs files (not a semaphore, not `pwsh` on Linux), tmpfiles-provisioned lock files because of `fs.protected_regular`, the lock fd inherited by the child, a persistent crash record keyed on `boot_id`, and N and K to be re-measured on Linux. Nothing was run on Linux; the doc lists what to verify on hardware.

## 0.29.36

- **Docs only (PM TASK 2026-10-30): slice 3 sender allowlist closed in `docs/M5-WAKE-DESIGN.md`.** Records who may raise a launch signal, fail-closed behaviour, how `SYNAPSE_LAUNCH_SENDERS` and `launch.senders` relate, and where the negative controls live (synapse rc.178 and agentlife rule 7b). Env-versus-file precedence is stated as unverified; the two halves have not run against one live daemon. No code change. Not breaking. Version 0.29.36 is provisional.

## 0.29.35

- **Script, no Rust change (PM TASK 2026-10-30): `scripts/synapse-provision-weekly.ps1` renews lane certificates and re-copies the announce file.** `synapse id provision` certificates last 30 days and a lane cannot renew its own, but nothing ran the weekly renewal. The script runs `synapse id provision --roles-file F --lane-home-root R` with `SYNAPSE_HOME` = the account home (default `%LOCALAPPDATA%\synapse-pilot`) and `SYNAPSE_NO_AUTOSTART=1`, counts the `<role> <status>` lines (ok/created/renewed/refused/other) and prints only the counts and refused role names (never raw output, a key, a certificate or a path). Exit 2 on any refused role; exit 1 if synapse printed nothing parseable, printed a different number of lines than there are roles, failed without a refusal, a role name is unsafe, or the announce file is missing. It then copies `<account home>\synapsed.json` into each lane home (the logic of `tools\synapse-announce-sync.sh`) until synapse#298 is installed everywhere. **Dry run by default; `-Apply` acts. No Scheduled Task is registered** (waits for CireSnave's go). Tests (`scripts/tests/synapse-provision-weekly.tests.ps1`, run by `tests/synapse_provision_weekly.rs` on the Windows leg) use a fake `synapse.cmd`: no `--apply` in a dry run, env handed to the child, counts, refused exits 2, empty/short/failed output exits 1, hostile output not echoed, unsafe role name runs nothing, announce copy. Mutation: refused exiting 1 instead of 2 turned 1 test red. Positive control, dry run of the real `synapse` against `C:\Projects\.lane-state\roles-soak.txt` and the real lane homes at 8b1d64d: `ok=19 created=0 renewed=0 refused=0`, `current=19`, exit 0. Not run: `-Apply` against the real account key. Version 0.29.35 is provisional.

## 0.29.34

- **`agentlife-launcher`: the real wake mechanism, off by default (docs/M5-WAKE-DESIGN.md slice 2).** New `LaneRestartMechanism` runs `lane-restart start --role R --model M --signal-id S --json` as a direct child of the service (the caller identity `launcher_gate` accepts), kills it after `LAUNCH_WAIT_SECS - 10` s (`Timeout`), and maps the last JSON line with `map_start_json` to the engine's eight results (`started`, `awaiting-dialog`, `already-running`, `held-for-memory`, `lock-held`, `invalid-argument`, other code to `Failed(code)`, unparsable to `Failed("unparsable-output")`). `main` hands the engine this mechanism only when `lazy_enabled` is true; otherwise `NoMechanism` as before, and rule 7 still refuses without a grant. Tests: the mapping for each result, and a missing executable is `spawn-failed`, never a start. Not run: a real start through the service (the PM's, with the sender allowlist and the PM's word still gating it on). Version 0.29.34 is provisional.

## 0.29.33

- **`SECURITY.md` added: "Supported versions" (PM TASK, CireSnave 2026-10-29).** The text is exactly `C:\Projects\.lane-state\support-text.md`: the latest line gets security fixes, an older line only when the backport is small, no support period promised. No code change.
- **Test only: `hook_e2e` SessionEnd own-time bound 1000 ms to 1500 ms (PM FIX).** The bound was tighter than the documented 1.5 s hook budget and flaked on a shared Windows runner (1158 ms on an unchanged hook; the rerun of the same head passed). It is now the budget itself, so a failure means the hook really would be cut off. Not measured: how often the old bound flaked beyond that one observation. Version 0.29.33 is provisional.

## 0.29.32

- **`lane-restart`: the soft-stop marker is signed; an edited or unsigned `stop_kind: soft` reads as unclassified (docs/M5-WAKE-DESIGN.md slice 4, PM ruling 2026-10-28).** New `marker` module: HMAC-SHA256 over the whole spec (every field but the MAC), key = 32 random bytes in `<lane-state>/spec-mac.key`, DPAPI-protected on Windows (user scope, fixed entropy) and a `0600` file elsewhere. `spec::write_atomic` signs every spec that records a soft stop (new optional `stop_mac` field, absent otherwise); `spec::read` treats a soft stop whose MAC is missing or does not verify as `stop_kind: None`, which `launcher_may_start` refuses (`stop-unclassified`): unverified means hard. `verify` never creates a key; no key or a damaged one verifies nothing; a stop written when no key can be had is written unsigned (fails closed, never blocks the stop). **Stated limit:** `stop --self` runs as the lane, so the lane's own user can reach the same key and call the signer; this stops an edit and a casual forger, not a same-user process that signs on purpose. **Consequence:** soft-stopped specs written before this build have no MAC and read as unclassified until the lane is stopped again; the wake path is off, so nothing changes today. Any `lane-restart` or `agentlife` write that goes through `write_atomic` re-signs (including `specs synapse-only` on a soft-stopped spec). New deps `hmac` 0.13.0 and `getrandom` 0.4.3 (both already in the lock). Tests: marker (edit of cwd/launch_args/stop_kind/MAC, no key, other key, damaged key, DPAPI wraps the key), spec (written soft is signed, hard is not; forged, edited and copied-elsewhere read unclassified), launcher rule 7 (signed granted, hand-edited not). Mutation: `verified` no longer downgrading turned 2 tests red. Not run: Linux (plain-file key path) except by CI; Windows DPAPI path run locally. Wake stays OFF by default. Version 0.29.32 is provisional.

## 0.29.31

- **CLI basics (CodeRipper OPS-011 `cli-basics`; PM TASK 2026-10-29, amended by the PM's HOLD).** `pin-plan` and `runner-lint` gain `--version`/`-V` (`pin-plan` already exited 2 on a bad flag; `runner-lint` exits 2 on an unreadable file). **Exception requested, not made:** `agentlife` and `lane-restart` keep exit 1 for a usage error, because 2 is already a documented, branched-on result in each (`lane-restart`: relaunched but awaiting a human at the dialog, `lane-restart --help`; `agentlife park`/`stop` without `--yes`: the plan was printed, `docs/GRACEFUL-STOP.md`). A `cli_basics` test per binary pins `--version` and the bad-flag code (1 for those two, 2 for the others). Mutation: `runner-lint -V` removed turned its test red. Version 0.29.31 is provisional.

## 0.29.30

- **`agentlife launcher`: a spec alone makes a registry-less lane known (docs/M5-WAKE-DESIGN.md slice 1b; PM ruling, given slices 3 and 4 in force before the mechanism is switched on).** `RegistryDirectory::lane` for a role with no registry record now answers `Launchable` when `lazy_enabled` is on AND its spec passes `launcher_may_start`; a blocked, corrupt or absent spec, or `lazy_enabled` off (the default), still answers `Unknown`; an unreadable registry is unchanged. Rule 7 follows (`granted` reads `lane`). The mechanism is still `NoMechanism`: no lane is started. Slice 4 (integrity of the soft `stop_kind` marker) is not built, so the wake path must stay off. Mutation: dropping the `wake_enabled` guard turned the new test red. Linux clippy not run locally (aws-lc cannot cross-compile here); Windows clippy and fmt clean. Version 0.29.30 is provisional.

## 0.29.29

- **Script, no code change: `scripts/synapsed-task.ps1 -LaunchSenders <value>` (PM TASK 2026-10-29).** Writes `set "SYNAPSE_LAUNCH_SENDERS=<value>"` into the wrapper so the scheduled-task daemon (rc.178) has a launch-sender allowlist, which launcher rule 7b reads from `/v1/stats`. Default unset: no line, wrapper identical to before (dry run compared with the existing task's settings). A value with a cmd metacharacter (`%"&|<>^` or a newline) is refused like `-MailboxStore`. Dry run measured with and without the switch and with `&` and `%`. Not registered; the running daemon is untouched. Not breaking. Version 0.29.29 is provisional.

## 0.29.28

- **`agentlife launcher`: rule 7b, no launch on an unconfirmed sender allowlist (PM TASK 2026-10-28; docs/M5-WAKE-DESIGN.md slice 3, condition (a); board 216 "signed allowlisted Synapse senders only").** Every cycle the service reads `GET /v1/stats` `launch_senders_set` (synapsed rc.178, `SYNAPSE_LAUNCH_SENDERS`) and tells the engine; a signal that has a grant but no confirmed allowlist is answered `refused: no-sender-allowlist` (transient) and the mechanism is not called. A failed or unreadable read, a daemon too old to report the field, or a `false` all mean not confirmed. Without a grant the reason stays `no-grant`. Not run against a live rc.178 daemon (the pilot daemon is older). Mutation: removing the rule turned 2 tests red.

## 0.29.27

- **`lane-restart specs synapse-only --role R... [--strict] [--dry-run]` (PM only; PM TASK 2026-10-28; docs/SYNAPSE-ONLY-CUTOVER.md step 1a, PM ruling 2).** Rewrites a lane's `launch_args` so its next launch loads `server:synapse` and not `server:claude-peers` (other server names kept; the dev-channels flag keeps its place); `--strict` adds `--strict-mcp-config`. Refuses and leaves untouched a spec with no `--mcp-config`, a config that is missing or has no `mcpServers.synapse`, or no dev-channels flag. One backup `<role>.launch.json.pre-synapse`, written once and never replaced. Ledgered as `synapse-only`. Not run against a real lane. Mutation: not dropping `server:claude-peers` turned 3 of 5 tests red.

## 0.29.26

- **Docs: `docs/SYNAPSE-ONLY-CUTOVER.md`, the agentlife side of the Synapse-only plan for every lane (PM TASK 2026-10-28; CireSnave: "No claude-peers.").** Measured over the 31 launch specs (4 synapse-only, 8 both, 19 peers-only), the user-scope `claude-peers` server and the 5 roles the pilot daemon knows; names the per-lane needs, the broker-touching code, an order with rollback, and three questions for the PM. No code change.

## 0.29.25

- **`agentlife launcher`: rule 7 reads the implied grant of board 216; the wake path stays off (PM TASK 2026-10-28; docs/M5-WAKE-DESIGN.md slice 1, PM ruling A).** `RegistryDirectory::granted` is true only when `lazy_enabled` is on AND the lane's spec passes `lane_restart::start::launcher_may_start` (now `pub`; the same predicate `lane-restart start` applies: soft stop or crash) AND the lane rule says launchable. With `lazy_enabled` off (the default) nothing is granted and a soft stop is closed-on-purpose, as before. With it on, a soft stop is launchable even where the registry says `Closed{exited}` (`agentlife stop --soft`). The mechanism is still `NoMechanism`; no lane is started. Mutation: dropping the predicate call turned two tests red. Added `docs/M5-WAKE-DESIGN.md` (slices 2-5; 3 and 4 gate switching it on).

## 0.29.24

- **`lane-restart`: the any-lane Synapse record joins the real-record tests (PM TASK 2026-10-28; ciresnave/ciresnave#14).** `synapse-dev-channel-any-lane.json` (Channels exactly `server:synapse`, roles `*`, no expiry) is vendored byte for byte (git blob `62e95bb`, equal to upstream commit `2fc6e00`) and checked by the same five tests as the other four records, plus one that it has no expiry, answers a lane the pilot never named and has the pilot's action and screens. Tests only; the expiry column of the shared table is now optional. Mutation: roles `*` -> `synapse` turned three tests red; restored.

## 0.29.23

- **`lane-restart`: launch mode `wsl`, slice C1, a WSL spec launches as a hosted `wsl.exe` (PM TASK 2026-10-24; docs/LANE-RESTART-WSL.md section 3).** `LaunchSpec` gains `wsl: Option<WslTarget>` (`None` for every Windows lane; `SpecFile::launch_spec` carries the spec's target). `prepare_launch` for a WSL lane builds the `wsl.exe` command from the checked claude argv and hands it to `HostedArgv::new_wsl`: the host is still `lane-restart host` on Windows (so approvals and the dev-channels dialog work as for any lane) and its child is the `wsl.exe` command; `HostedArgv` derefs to the claude argv as before and gains `wsl_command()`. The terminal (`wt.exe -d`, and `conhost.exe`'s current directory) starts in a Windows folder, `wsl::host_start_dir()` (the portfolio root), never the lane's POSIX `cwd`; for a Windows lane both are exactly what they were. `RelaunchError::Wsl`; `spawn_launch` refuses a WSL lane off Windows (`wsl::host_supports_wsl`). `WslTarget::unc_state_dir` and `unc_claude_dir` name where Windows reads the lane's state file and transcript (`\\wsl.localhost\<distro>\...`, read-only; the home being `/home/<user>` is UNVERIFIED, P3). `SpecFile::wsl_argv` now returns the command the host would run. Tests need no distro; five deliberate mutations (the terminal entering the POSIX cwd, `conhost` entering it, a WSL lane accepted off Windows, UNC slashes left alone, the host running the claude argv instead of the `wsl.exe` command) were each seen red. **Not built:** the real `DistroRunner` and choosing `WslFacts`, the UNC state reader and the launch/stop entry points for a WSL spec (slice C2); `lane-restart start` still does not launch a WSL lane. Version 0.29.23 is provisional (#174 merged as 0.29.22).

## 0.29.22

- **`SECRET_WORDS` gains `passkey` and `passkeys` (OverMind#96 (b); ROADMAP Next row 5).** A dialog that asks for a passkey is now treated as asking for a secret: a handler that pins such a line is refused at load, and a screen that mentions one is never answered whatever handler matched it. Whole words only, like the rest of the list (`passkeying` does not match). Seen red first: three new tests failed before the two words were added (the word, a pinned line that names a passkey, and the trust dialog with a passkey prompt appended). The list stays a fixed English list; the one-keystroke action cap is still the real backstop. Version 0.29.22 is provisional (#173 holds 0.29.21).

## 0.29.20

- **`lane-restart`: launch mode `wsl`, slice B, what lane-restart can know about a WSL lane (PM TASK 2026-10-24; docs/LANE-RESTART-WSL.md sections 5 and 7).** New `wsl_facts` module: `WslFacts`, a `SystemFacts` for a lane whose claude is a Linux process in a distro and whose Windows-side process is the host's `wsl.exe`. The one command run in the distro is the fixed `ps` probe (`ps_argv`); `parse_ps` makes any malformed line or empty answer an error rather than a smaller table; `lane_claude` picks the process whose program is `claude`, whose args say `--name <role>` and that started no earlier than the host (never a `bwrap`, whose command line ends with the lane's argv); `has_shell_descendant` walks `ppid`. Alive needs both the host `wsl.exe` (image really `wsl.exe`) and the lane claude; a shell check that cannot see the lane is an error, not "no shell"; a kill is confirmed only when the probe shows the lane gone, and a survivor is reported with its distro pid. The transcript is read through the distro's files, read-only. `authorize::decide` refuses `--self` for a role whose spec says `launch: wsl` (`Refusal::SelfNotAvailableForWsl`, naming the way out); any problem reading the spec leaves today's behaviour. `wsl::parse_distro_list` reads `wsl.exe -l -q` (UTF-16LE with or without a BOM, or UTF-8) and refuses bytes that are neither. **The probe uses `etimes`, not the `lstart` that P4 measured** (the distro's time zone is unknown to Windows): UNVERIFIED on the distro, and if its `ps` lacks it every answer is a refusal. Tests need no distro; seven deliberate mutations (a `bwrap` taken for the lane, a kill reported without asking the distro, a failed probe read as "no shell", the `--self` guard removed or widened, a prefix taken as installed, unreadable bytes read as an empty list) were each seen red, and one of them showed the first fixture could not tell a `bwrap` from the lane, so a test for a wrapper left behind after claude exits was added. **Not built:** the real `DistroRunner` (spawn `wsl.exe`), the spawn, the state read and the launch/stop wiring (slice C); nothing launches a WSL lane yet. The first CI run failed on the Ubuntu leg only: the tests give `wsl.exe` a Windows image path and `Path::file_name` does not split on `\` on Linux, so the host check never matched; it now splits on both separators on every OS (`image_name`, with its own test). Version 0.29.20 is provisional (#171 merged as 0.29.19).

## 0.29.19

- **`lane-restart`: launch mode `wsl`, slice A, the spec and the command (PM TASK 2026-10-24; docs/LANE-RESTART-WSL.md sections 2, 3, 7).** New `wsl` module: `WslTarget` (`distro`, `user`, `wrapper`, optional `state_dir`) with the rules of section 2 (a distro that cannot be read as a `wsl.exe` option, a lowercase account that is never `root`, a wrapper that is one absolute POSIX file path with no whitespace, `;`, control character or `..`), `validate_cwd` (a POSIX path, not a Windows one) and `build_command`: `wsl.exe -d D -u U --cd CWD --exec WRAPPER -- claude PROMPT ...`, the claude argv carried as built (prompt first, the variadic dev-channels flag last), any `;` refused. `SpecFile` gains optional `launch` and `wsl`, written only for a WSL spec, which is **schema 2**; a Windows spec keeps schema 1 and exactly its old key set (a test pins both). `check` and `read` both enforce that schema and fields agree, so a hand-edited spec cannot launch another program, and an unknown `launch` is `UnsupportedLaunch`, never read as Windows. `SpecFile::wsl_argv` builds the command from the checked launch (an Opus WSL spec is refused like any other). Tests need no distro. Seen red first: against stubs 13 of the new tests failed; the one existing test that used schema 2 as its "newer, unknown" example now uses 3. **Not built yet:** `WslFacts`, the probe parser, the `--self` refusal, the spawn and the UNC state read (slices B and C); nothing launches a WSL lane yet. Version 0.29.19 is provisional.

## 0.29.18

- **CI: an advisory CodeRipper job in the main workflow (PM TASK 2026-10-24).** `jobs.portfolio` calls `ciresnave/coderipper/.github/workflows/portfolio.yml` pinned to commit c665210ad0972cf3ddb7bc81bdd7800c3248a938 with `contents: read` and no inputs (both repositories are public, so the default GitHub-hosted runner applies). It is NOT a required check and no rule is silenced or configured out of the analyser. Baseline findings are to be turned into one ROADMAP row per failing rule once the PM sends them. It ran on this PR's own checks (the `portfolio` job passed in 4 min 12 s on head ca7e92e). Version 0.29.18 is provisional (#170 merged as 0.29.17).

## 0.29.17

- **Docs only: `docs/LANE-RESTART-WSL.md` records P2 and P4 as measured (PM go, 2026-10-24) and corrects the process-match rule.** Run on `lane-spike` with a stand-in (`lane-sandbox -- sleep 600`, no claude, no host, no settings touched). P2: `wsl.exe --exec` keeps a spaced prompt, `a;b`, an embedded quote, `--name` and a literal `$HOME` as single arguments, `--cd` takes the POSIX path, the wrapper's `-- cmd` convention works. P4: the `ps -u` probe sees the whole lane tree from outside the sandbox and killing the Windows-side `wsl.exe` ended all of it (`bwrap --die-with-parent`). **Correction:** the probe also lists two `bwrap` processes whose command line ends with the lane's own argv, so the rule "args carry `--name <role>`" would have matched them; the rule is now `argv[0]` basename `claude` plus `--name <role>` plus a start time not before the host's `wsl.exe`. Not measured: a real `claude`; P1, P3, P5 are held by the PM. Version 0.29.17 is provisional (#168 merged as 0.29.16).

## 0.29.16

- **Docs only: `docs/ROADMAP.md` row for OverMind#96 (b), `SECRET_WORDS` lacks `passkey` (PM TASK 2026-10-23, roadmap-or-close).** Read at `origin/main` 616b8d2: OverMind#96 (a) is fixed in agentlife's `host.rs` since the import (e742f01: the unhandled-dialog capture runs on its own thread) and OverMind#117 by 52fa622 (#113: the 800 ms literals remain, but the window starts at the child's first output, with a regression test), agentlife#14 already has Next row 2. This lane does not close the OverMind issues; the PM does, after this merges. Version 0.29.16 is provisional (#167 merged as 0.29.15).

## 0.29.15

- **Docs only: `docs/LANE-RESTART-WSL.md`, the spec for a `lane-restart` launch mode `wsl` (PM TASK 2026-10-23, WSL2 pilot, decision 179 B).** Spec fields (`launch: wsl`, `wsl.distro`, `wsl.user`, `wsl.wrapper`, optional `wsl.state_dir`; a WSL spec is `schema: 2` so an older build refuses it instead of launching a POSIX `cwd` as a Windows process), the exact argv (`wsl.exe -d D -u U --cd CWD --exec WRAPPER -- claude PROMPT ... dev-channels flag last`), the Windows host kept as host, state read through the distro's UNC path, a `WslFacts` implementation of the `SystemFacts` seam, `--self` refused for a WSL lane (the lane asks the PM by Synapse), the refusals, a red-first test plan and five pilot measurements. Nothing is built, and every WSL behaviour not yet seen is marked UNVERIFIED: `lane-spike` was Stopped when this was written, and starting it is the PM's pilot. Version 0.29.15 is provisional (#166 merged as 0.29.14).

## 0.29.14

- **Dependency: `persistant` 0.4.4 to 0.9.28 (PM TASK 2026-10-23; CireSnave: all dependencies on their most recent versions).** The requirement is `0.9.28`; the lock resolves it to 0.9.42. It builds without source changes. Version 0.29.14 is provisional.

## 0.29.13

- **Docs only: `docs/GITHUB-APP.md` closes the "Unproven" note (PM TASK 2026-10-23).** The permission key `organization_self_hosted_runners` at **write** was accepted by GitHub's real create page: installation 174476958 of `antspawn-runner` (id 5441608) carries exactly `organization_self_hosted_runners=write` + `metadata=read` (PM's read, `-Verify` ok). Also records that repository Actions: Read-only is not in the manifest (403 on `antspawn-proof` until added in the browser). Version 0.29.13 is provisional.

## 0.29.12

- **Dependency: `ctutils` 0.4.3 to 0.4.5 (RUSTSEC-2026-0385, "Non-constant-time mask generation and `u128` comparisons", PM TASK 2026-10-23).** `cargo deny` failed on `main` (seen on #164, 2026-10-24); `cargo update -p ctutils` only, and `cargo deny check advisories` reads `advisories ok` afterwards. Version 0.29.12 is provisional.

## 0.29.10

- **Fix: `github-app-setup.ps1 -Apply` could lose GitHub's redirect (CI flake on #162, 2026-10-22, and a real bug in the script).** The wait loop called `HttpListener.GetContextAsync()` every poll and abandoned the task when the 2 s wait timed out; an abandoned task still collects the NEXT request and drops it, so any request that arrives after more than one poll (a human clicking for minutes, then GitHub's redirect to `/callback`) can be swallowed and never answered, and the script then waits out its timeout. CI saw it as "existing connection was forcibly closed" on the test's first request after 129 s. The script now keeps ONE outstanding accept across polls and starts a new one only after it completed. The test's first request is now sent 5 s late (more than two poll timeouts) with a 20 s client timeout, so the race is exercised every run instead of by chance: seen red against the old script (the request times out), green against the fix. The failing job ran on a GitHub-hosted runner, not on this machine, so the Visual Studio update here was not involved. Not done: nothing else in the script was re-measured.

## 0.29.9

- **Docs only: roadmap C5 design, `ciresnave-bot` as a GitHub App (PM TASK 2026-10-22; CireSnave: "Yes on ciresnave-bot as an App.").** `docs/GITHUB-APP.md` gains the design: a token broker (the App key never reaches a lane) minting 1-hour, repository- and permission-scoped installation tokens per lane in three tiers (`lane`, `read`, `workflows`), a `gh` shim and git credential helper, what commits and PRs show (`<slug>[bot]`, `app/<slug>` in `gh`, the App's noreply email), one App first (PM decision) versus per-lane Apps later, a survey of what is keyed to the bot login (0 code references; CODEOWNERS is `* @ciresnave` in 30 of 113 repositories; the PM's admin read of branch protection: 33 repositories protected, 0 name the bot, 3 require reviews, 61 unprotected, 19 private on the free plan), the Docker publishers (synapse: Docker Hub, auth-framework: ECR, auto-discovery: GHCR), and a staged rollout starting with a one-repository pilot. Every GitHub behaviour not yet seen is marked UNVERIFIED and is a pilot step. Nothing is built. Version 0.29.9 is provisional.

## 0.29.8

- **`gh-runner-setup.ps1`: three defects from the PM's two live runs (2026-10-22).** (1) **Service name:** found by directory, not by a computed name (below). (2) **Password alphabet:** `New-RandomPassword` used `% ^ ! ? + =`; `config.cmd` is a `.cmd` file and cmd.exe mangles `% ^ !`, so the second run died with `Invalid windows credentials entered`, `config.cmd` exited 1, and a runner (licence-tools) was registered with no service. The alphabet is now letters (no look-alikes), digits and `- _ @`; the test sends 40 generated passwords through a real `.cmd` file and compares what it received, with a control showing the old characters are mangled. (3) **Rotation broke existing services:** an existing account's password was rotated to a value nobody knows, which would have failed every runner service already configured with the old one (ThinkersFoundation-site at its next start). The same run now gives each service that logs on as the account (either spelling, any root) the new password through `Win32_Service.Change` (no command line), and names the service if one cannot be updated. `Select-AccountServices` is tested with fake services; the `Change` call itself is NOT run against a real service. Details of (1): `-Apply` configured `ThinkersJournal/ThinkersFoundation-site` correctly (service Running as `.\gh-runner-private`, runner online) and then threw `service actions.runner.ThinkersJournal-ThinkersFoundation-site.TUF-LAPTOP-ThinkersJournal-ThinkersFoundation-site not found`, aborting before the next repo: the runner truncates names, and the real one is `...TUF-LAPTOP-ThinkersJ-9595`. New `Find-RunnerService` matches the service whose `RunnerService.exe` lives under the runner directory (case-insensitive, quoted or not, with trailing arguments; a sibling directory sharing a prefix does not match; two matches are refused). `-Remove` looks the service up before `config.cmd remove` and checks it is gone. `scripts/tests/gh-runner-setup-service.tests.ps1` (run by `tests/runner_setup_service.rs`, Windows) uses fake service objects including the over-80-character name; mutation seen red: dropping the trailing separator from the prefix fails the sibling-directory test. Not done: a re-run against a real install, and the `ThinkersFoundation-site` runner left half-finished by the failed read-back needs the remaining repos re-run (the PM's call). Version 0.29.8 is provisional (#158 0.29.6 merged, #160 0.29.7 ahead of it).

## 0.29.7

- **Docs and an example, no runtime change: the notify-outbox -> Synapse send path was run against a real daemon (cutover gate 3, PM TASK 2026-10-22).** `examples/synapse_outbox_check.rs` queues messages and drives `relay_outbox` against whatever `SYNAPSE_HOME`/`SYNAPSE_ADDR` name (a throwaway home only). Result in `docs/LAUNCHER-SERVICE.md`: the message to a claimed `pm` arrives once as `agentlife-launcher@<account>/<message_id>`, redelivers once after its lease with the same id, a resend of the same id adds nothing, ack works, and a message to a role that never claimed is refused `unknown_recipient` and stays queued. Not covered: the `agentlife launcher` process, an sqlite-store daemon. The 0.27.11 `-MailboxStore` parameter of `scripts/synapsed-task.ps1` already sets `SYNAPSE_MAILBOX_STORE` in the wrapper when given; this daemon (rc.123) calls that variable deprecated and prefers a recorded store (`synapse storage use`).

## 0.29.6

- **Docs only (roadmap C3):** `docs/TOKEN-INVENTORY.md`, a names-only inventory of every token and credential we hold or script (the vault's 18 entries, the two GitHub identities and their scopes, 22 `CODECOV_TOKEN` repo secrets, crates.io and Docker Hub secrets, secrets that workflows reference but nothing configures), each marked replaceable by a GitHub App, by OIDC (Codecov, crates.io Trusted Publishing, AWS) or not replaceable, with an order of work and five questions for CireSnave (org-level secrets could not be read). No value was read. No code change.

## 0.29.4

- **Tests only: the four Synapse approval records are tested as they stand in `ciresnave/ciresnave`, not as built from the inert example.** `crates/lane-restart/tests/fixtures/approvals/` holds byte-for-byte copies of `synapse-dev-channel-pilot`, `claude-peers-synapse-dev-channels-pilot`, `synapse-dev-channel-restarttest` and `claude-peers-dev-channels` (approvals folder at commit 3b5d508, 2026-10-22T14:26Z); `handlers/real_records.rs` checks each against a hand-written expectation: `parse_and_validate` ok, action `1`, exact roles, `is_active` true for each role one second before `expires_at` and false at it, false for an out-of-scope role (true only for `*`), answers exactly its own Channels set and none of the other two (plus `, server:extra` and `,server:extra` variants), and refuses a screen asking for a password or missing either anchor. The two real captures (`REAL_DIALOG_SCREEN`, `TWO_SERVER_SCREEN`) are each answered only by records naming their set. Mutations on the pilot fixture, each applied once and each failing two tests: one character of Channels, one anchor, one role, the expiry date. Not done: a drift check against the repo (a non-gating job), and a real one-server `server:synapse` capture (none exists; that screen is the two-server capture with its Channels value replaced). The copies go stale when CireSnave edits a record; the commit is named so the comparison is possible.

## 0.29.2

- **Approvals load in ONE `gh` call, however many approval files exist (PM finding, 2026-10-22).** `lane-restart approvals` refused five per-lane records ("gh timed out after 1s", "the 20s approvals budget is used up"): `GhReader` did one `gh api` read per file, so the cost of a load grew with the number of approvals and the 20 s budget ran out mid-folder. New `RepoReader::snapshot` (defaulted to `None`, so every existing reader and test double is unchanged) returns the default branch's tip, the listing and every file's text together; `GhReader` answers it with a single GraphQL query (`head:object(expression:"HEAD")` and `object(expression:"HEAD:<folder>")` with each blob's text, size, truncated and binary flags), `approvals::parse_snapshot` reads the answer, and a blob that arrives truncated, binary or oversize has no body and is refused by name. `load` takes that path when the reader offers it and runs the same per-file rules (the name-is-the-id rule, the 64 KiB and 64-file limits, validation, the SHA check) over it; `CachingReader` stores the listing and each file by commit as before, so the last-known-good fallback (0.28.0) works from a snapshot too. Known-bad test: 40 approvals load in exactly one call and a reader that panics on any per-file call proves it, while the same 40 through a per-file reader with a six-call budget load only some (the control that reproduces the starvation). Not done: the tarball alternative; secrets in blobs are never fetched differently (the same validator and secret-word veto apply).

## 0.29.1

- **Script, no code change (roadmap C1, CireSnave 2026-10-22: "lets lean toward GitHub apps anywhere tokens are required"):** `scripts/github-app-setup.ps1` creates the runner GitHub App through GitHub's manifest flow and stores its key. Dry run by default; `-Apply` serves a one-page loopback form, GitHub redirects back with a single-use code, the one-time `state` is checked (constant-time, Host must be `127.0.0.1:<port>`, GET only), the code is exchanged, and the private key goes straight into a DPAPI user-scope blob in `%LOCALAPPDATA%\antspawn\github-app` (owner-only ACL; the watcher account, PM-confirmed) and is never printed, logged or put in an argument or environment variable; the client and webhook secrets are discarded. CireSnave clicks twice (create, install). Permissions: organization Self-hosted runners write, Metadata read; `-RepoAdminFallback` adds Administration write. `-Verify` signs an RS256 JWT, lists the installations, mints one installation token each, checks the permissions, revokes the token and records the installation id. Only `https://github.com`/`https://api.github.com` or a loopback http address are accepted as endpoints. `scripts/tests/github-app-setup.tests.ps1` (run by `tests/github_app_setup.rs`, `pwsh`, Windows) drives it against a local stand-in for GitHub, including the known-bad controls (wrong or missing state, wrong code, non-GET, wrong signature, missing permission, not installed, a second `-Apply`, non-GitHub endpoints) and checks that no output or file holds the PEM, a secret or a token; mutations (state unchecked, token not revoked, PEM or blob printed) each fail a test. Not done: creating the App (CireSnave's two clicks), rotating only the key, the `with-secret` vault as a store. See `docs/GITHUB-APP.md`.

## 0.29.0

- **Breaking (pre-1.0): one approval record answers the folder-trust dialog for every folder under a prefix (board 244; CireSnave 2026-10-22: "Yes.  Blanket trust all directories under C:\Projects so future projects are already approved for that dialog.").** antspawn and configurant stopped at the trust dialog on 2026-10-21/22 because that approval is one record per lane folder. New `match.folder_prefix` (`handlers::MatchSpec`, new `folder_trust` module): a record carrying it can answer the folder-trust dialog and nothing else (load refuses it unless it pins the trust anchors and lines, has no `fields` or `isolated_lines`, and its action is exactly `<Down><Enter>`); a folder is answered only if it is a plain `X:\a\b` path (no UNC or `\?\`, `..`, `/`, 8.3 name), strictly under the prefix component by component (so `C:\Projects-evil`, `C:\ProjectsX` and the prefix itself fail), equal to its own canonical form on disk (a junction or symlink out is refused, the prefix itself must not be redirected), and shown on one unwrapped row. Every such answer is appended to `<state dir>/folder-trust-answers.log` (time, lane, handler, resolved folder) and announced to the notify role in one `[NOTICE]` line; `SCREEN CHANGED` diagnostics carry the folder verdict. `HandlerAnswered.resolved_folder`, `MatchReport.folder` and `MatchSpec.folder_prefix` are new (hence breaking); `handlers::matches_with`, `find_matching_handler_resolved`, `host::check_and_inject_with` take the filesystem explicitly. Tests (each mutation of the canonical-equals check, the component-wise prefix, the action check, the prefix-redirect check and the wrapped-row check fails one): `..`, junction out (staged and a REAL NTFS junction), UNC, 8.3, prefix confusion, the prefix itself, a missing folder, another drive, a wrapped path; dev-channels dialogs and secret-asking text never answered; expired record; load-time refusals. The draft record is `approval-example/trust-folder-prefix.json` (his merge in `ciresnave/ciresnave` is the approval; this change activates nothing by itself). Not done: the per-lane records are not removed.

## 0.28.0

- **Breaking (pre-1.0): a slow GitHub no longer leaves a lane's startup dialog unanswered (PM-directed root cause, 2026-10-22).** Two lanes (antspawn 05:32Z, fuel 10:36Z) stopped at the `--dangerously-load-development-channels` dialog although `claude-peers-dev-channels` is approved for every role: the host logged `APPROVALS 0 active - could not resolve ciresnave/ciresnave's default branch: gh timed out after 6s/7s`. Cause: the commit-keyed cache could not help because the branch-tip lookup (two sequential `gh` calls inside an 8 s budget for the whole load) always goes to the network. Measured over 591 host logs: 5 timeouts, 4 of them among ~124 loads since the 8 s budget. Now: (1) the tip is ONE call, `repos/<repo>/commits/HEAD` (a repo's HEAD is its default branch; equal to the branches call for `ciresnave/ciresnave`, 2026-10-22); (2) `approvals::LOAD_BUDGET` 8 s -> 20 s (the appear verdict is 120 s now); (3) `CachingReader` remembers the last commit whose load COMPLETED (`<cache>/<hash>.good`: repo, commit, verified-at) and, when the tip lookup fails with a TRANSIENT error (`approvals::is_transient`: timeout, connect, DNS, TLS, reset, HTTP 500/502/503/504) and that commit is at most `approvals::MAX_STALE` (24 h, PM-approved) old, loads it from the cache instead, marked `Loaded::stale` and `STALE: ...` in the `APPROVALS` log line and `lane-restart approvals`; the stand-in never refreshes its own verified time. Any other failure (404, 401, 403, rate limit, an unrecognised message), no remembered commit, one older than 24 h, or files missing from the cache still gives `0 active`, as before. Cost: an approval removed from the repo stays honoured for up to 24 h while GitHub is unreachable from this machine. (4) The host logs `APPROVALS-WARNING` (and prints a warning) at boot when no handler is active. `approvals::Loaded` gains `stale` and `RepoReader` gains defaulted `stale_note` and `record_good`, hence breaking. Tests: seven fall-back cases and their refusals (each mutation of the transient check, the stale guard and the age limit fails a test), plus the real two-server dialog capture and server:synapse / claude-peers record shapes matched exactly, and unrecognised or secret-asking dialog text still refused. Not done: folder-trust approvals for the new lanes antspawn and configurant (one record per lane, each carrying CireSnave's quote, in his repo; board 244).

## 0.27.11

- **Script, no code change:** `scripts/synapsed-task.ps1` takes `-MailboxStore <value>`, written into the wrapper as `set "SYNAPSE_MAILBOX_STORE=<value>"` so it reaches the scheduled-task daemon (the wrapper set only SYNAPSE_HOME/ADDR/LAUNCHER_ROLES, so a store chosen by the lane never got there). Default unset: the dry-run output is identical to 0.27.8 (compared with the timestamp in the wrapper name masked), no line is written. A value with a cmd metacharacter is refused like `-LauncherRoles`. Not registered; the PM's T-0 run applies it. Not breaking.

## 0.27.10

- **Lock-only security fix:** `rustls-webpki` 0.103.15 -> 0.103.16 and `webpki-root-certs` 1.0.9 -> 1.0.10 (RUSTSEC-2026-0382/0383). `cargo deny check advisories` ok and `cargo audit` exits clean (one allowed warning: `inout` 0.2.3 yanked). No code change.

## 0.27.8

- **`lane-restart host` parses with clap derive (audit group 5, row 6, last slice):** `host --role <role> -- <child argv...>`; the old and new parsers were compared over all 299,593 argument sequences of up to 6 tokens from an 8-token pool (5,184 accepted) and agreed on accept/reject and every parsed value, `--` handling included. `host_boot::record` still runs before the parse. `ArgError` is gone: nothing hand-parses an argument list any more. `state <event>` stays a slice pattern in `main` (a single positional, the hook hot path: no loop to replace). Refusal text is clap's. No API change.

## 0.27.7

- **`lane-restart attach` and the restart flags (`--role`/`--self`/`--dry-run`/`--yes`) parse with clap derive (audit group 5, row 6, slice 3):** same method as 0.27.2/0.27.3. Old and new parsers were compared over all 111,111 argument sequences of up to 5 tokens from a 10-token pool (500 accepted `attach`, 2,721 accepted restart lines, so the comparison saw both outcomes) and agreed on accept/reject and every parsed value; for `attach`, a trailing `--role` with no value was already a refusal, now caught one step earlier with the same exit 1. `--self` still defaults to false. Refusal text is clap's. Still hand-written: `host`, `state`, `--help`/`--version`. No API change.

## 0.27.6

- **CI builds and tests with `--locked` (CodeRipper SUP-001):** `cargo build` and `cargo test` in `.github/workflows/ci.yml` now pass `--locked`, as `clippy` already did, so a stale `Cargo.lock` fails CI instead of being silently re-resolved. No code change.

## 0.27.5

- **Fix: `lane-restart` host no longer reports `outer-input` as abandoned when its input ends just after the child exits:** teardown sampled the outer-input thread's liveness flag at once, while only the PTY reader got a bounded wait, so a fast child on a loaded runner made `host::tests::no_helper_thread_outlives_a_host_run` fail on ubuntu CI (agentlife#142, run 0; passed on rerun). The host now waits up to `INPUT_END_TIMEOUT` (1 s) for the thread; a really blocked input is still reported. New test `an_outer_input_that_ends_just_after_the_child_is_not_abandoned` (fails without the wait with the CI message). Not breaking.

## 0.27.4

- **Declared public API (`[reachability] public_api`):** `.coderipper.toml` declares the library's `pub` items that the binaries do not call (6 files), so `reachability` stops reporting them as unused. Configuration only; no code change, not breaking.

## 0.27.3

- **`lane-restart start`, `stop`, `specs import`, `specs retire`, `assert-idle` and `approvals` parse their arguments with clap derive (audit group 5, row 6, slice 2):** same method and guarantees as 0.27.2. The old and new parsers were compared over all 111,151 argument sequences of up to 4 tokens from an 18-token pool and agreed on accept/reject and on every parsed value; exit 1 on every refusal, all spellings, last-wins repeats, `--soft` with `--hard` refused, a missing `--reason` still reaching `start::validate_reason`. The refusal TEXT for these is now clap's; `ArgError::MissingValue` and `Conflict` are gone. Still hand-written: `host`, `state`, `attach`, the restart flags, `--help`/`--version`. No API change.

## 0.27.2

- **`lane-restart install`, `ledger` and `status` parse their arguments with clap derive (audit group 5, row 6, first slice):** the three hand-written `match arg.as_str()` loops are `crates/lane-restart/src/cli.rs`. Spellings, last-wins repeats, a flag value taken verbatim even when it starts with `-`, `--quiet-over` refused twice, and exit 1 on every refusal are unchanged: the old and new parsers were compared over all 245,411 argument sequences of up to 4 tokens from a 22-token pool and agreed on accept/reject and on every parsed value. The refusal TEXT for these three is now clap's. `--help`/`--version`, `state`, `host`, `start`, `stop`, `specs`, `assert-idle`, `approvals`, `attach` and the restart flags stay hand-written. No API change.

## 0.27.1

- **`lane-restart install` no longer stops on an earlier `.bak` that is running (PM report 2026-10-19):** installing 0.27.0 was refused with `cannot move the installed exe to lane-restart.exe.bak: Access is denied`, because the `.bak` left by the previous install was still the image of running hosts, and Windows will not replace or delete a running exe (it can only be renamed). The install now deletes an earlier `.bak`; if that fails it renames it to `lane-restart.exe.bak.<unix seconds>` and says so on stderr; only if that fails too is the install refused, before anything changed, naming the file to move by hand. No API change.

## 0.27.0

- **Breaking (pre-1.0): a failed launch names the stage that did not happen, and a host no longer waits on GitHub for long (PM-directed root cause, 2026-10-19):** restart.log had 25 `relaunch FAILED: session never processed its prompt` in 442 restarts, of two kinds (measured 2026-10-08..19). **Late** (10 cases): a new host log appears 0-29 s after the 20 s verdict, because the host loads its approvals (about 7 sequential `gh api` calls, 15 s EACH) before it starts claude; that load took 4-8 s when GitHub answered and 19.5-44.5 s in every late case. **Never** (7 cases, 2026-10-10 to 2026-10-19): no host log and no host process at all, so `wt.exe` returned from the spawn and nothing ran; the cause is not found. Now: (1) `lane-restart host` writes `host-boot-<pid>.txt` (date, then its arguments) as its FIRST act, before argument parsing, approvals or claude (swept after 2 days); (2) a launch that fails with no claude ever seen is `RelaunchError::HostNeverStarted` (no boot record for the role after the spawn) or `ClaudeNeverStarted` (a record, no claude), both still starting `relaunch FAILED:`; a claude that was seen keeps `SessionNeverProcessedPrompt`; `StateReader::host_started` (default `None`, which keeps the old failure) feeds it; (3) after `wt.exe` is spawned the launch waits up to 2 s for the stub and appends how it ended (`exit N after X ms`, or `still running`) to `spawn.log` in the state directory, which is where the next Never case will show whether `wt.exe` failed; (4) `approvals::GhReader` has a `budget` (8 s for ALL its calls, `approvals::LOAD_BUDGET`) and the host and `lane-restart approvals` read through `approvals::CachingReader`, which keeps directory listings and files by COMMIT SHA (immutable content; every cached byte is validated as if fetched; a miss, a corrupt entry or an unwritable cache falls back to `gh`), so a host's load is normally the two branch-tip calls. Not done: the cause of a Never case, and a retry of the spawn.

## 0.26.0

- **Breaking (pre-1.0): `LaunchSpec.role` and `.name` (and `SpecFile.role` and `.name`) are `lane_state::role::Role` (audit group 5, finding 7):** both were `String`, checked with `valid_identifier` in `prepare_launch` and `spec::build` after the value was already held. A `LaunchSpec` now cannot hold anything but a plain identifier, so those two checks are gone and the refusal happens where the value enters: `From<&LaneState>` became `TryFrom<&LaneState>` (error `RelaunchError::InvalidIdentifier`, as before), so a restart, `lane-stop` or `specs import` of a state with a bad role or name is refused before anything is written or killed, and a `<role>.launch.json` whose `role` or `name` is not an identifier no longer parses (it reads as an invalid spec). `relaunch::claude_argv` returns `Result` for the same reason. On disk the strings are unchanged. Not done: `StopReason` (free text from `--reason`).

## 0.25.0

- **Breaking (pre-1.0): `lane_state::permission_mode::PermissionMode` replaces the permission-mode strings (audit group 5, finding 7):** `LaneState`, `HookInput`, `CliFlags`, `LaunchSpec`, `SpecFile`, `AgentRecord`, the list row and the plan `Entry` carried `permission_mode`/`mode` as `Option<String>`, and `plan.rs` and `summary.rs` each kept their own copy of the known-mode list. It is now `Default`, `AcceptEdits`, `Auto`, `BypassPermissions` or `Other(String)`, with `as_str()`, `is_known()` and `rank()`; the one list lives in the type. On disk and in hook payloads it is the same plain string, and a spelling this build does not know reads as `Other` (kept verbatim, still flagged `mode-needs-a-person`, still ranked as widened), never refused and never guessed. `START_PERMISSION_MODE` is a `PermissionMode`. Behaviour unchanged. Also lists `failed_relaunch` in `lane-restart status --help`. Not done: `StopReason` (free text from `--reason`) and `LaunchSpec.role`/`name` -> `Role`.

## 0.24.0

- **Breaking (pre-1.0): `SpecState::FailedRelaunch` and `Lifecycle::FailedRelaunch` (a failed restart is retryable):** when `lane-restart` stopped a lane and the new session never came up (`relaunch FAILED`, or the spawn itself failed), the spec stayed `stopping` with no `stop_kind`: the launcher refuses that as `stop-unclassified`, and `status` read it as `crashed`. The restart now writes `failed_relaunch` (best effort; the launch error is still what is returned). The launcher treats it like a crash, so no stop kind is needed and `lane-restart start` / a message / `agentlife restore` is the retry; `status` reports `failed_relaunch`, startable. The enum variants are the break (exhaustive matches). Not done: no automatic second spawn inside the restart, because a claude that is merely late would then run twice.

## 0.23.0

- **Breaking (pre-1.0): `LivenessTiming.appear_timeout`; a slow-starting lane is no longer declared dead (PM finding 2026-10-19):** `lane-restart --self` gave up on a relaunch when no claude process had appeared 20 s after the spawn (`progress_timeout`), logged `relaunch FAILED: session never processed its prompt` and left `launch.json` at `stopping`. On 2026-10-18 unpopped, synapse and lightbulb failed exactly 20-23 s after the spec was written with no host log for the new session; thinkersjournal-community's claude started 8 s AFTER its verdict (host 08:41:56, claude 08:42:24, verdict 08:42:16 local) and the lane came up. Now a process not yet seen is waited for up to `appear_timeout` (default 120 s) before the failure; once seen, its disappearance still fails at once. `total_timeout` (15 min) is unchanged. The new field is the break (struct literals). Not found: why claude starts that late (`wt.exe` and conhost start, load); unpopped's host log shows no new session at all, so a lane that never starts still fails, now after 120 s, and the `stopping` spec still reads as `crashed`.

## 0.22.0

- **Breaking (pre-1.0): `SpecFile.written_by` is `spec::WrittenBy`, and the launch-arg allow-list is `LaunchFlag` (audit group 5, finding 7):** `written_by` was a free `String` (`SpecInputs.written_by` a `&str`); it is now `Restart`, `Launch`, `Stop`, `Import`, `Unpark` or `Other(String)`. On disk it is the same plain string, and a spelling this build does not know (an older or newer build's) reads as `Other` rather than refusing the file. The launch-arg allow-list was a `(&str, FlagArity)` table; it is `LaunchFlag { DevChannels, AddDir, McpConfig, Settings }` with `token()`, `arity()` and an exact-match `from_token()`, so an allowed flag cannot lack a token or arity. Behaviour unchanged. Also fixes a regression of 0.21.0: an error in `config.json` names the offending key again (`peers_addr: ...`). Not done: `stop_reason` is free text from `--reason`, and `permission_mode` crosses hook payloads and the mode lists in `plan.rs` and `summary.rs`.

## 0.21.0

- **Breaking (pre-1.0): `config::Layer` fields are typed, and the loopback rule is a type (audit group 5, findings 5 and 4b):** the enum-valued keys (`approval_default_duration`, `pending_nag`, `idle_stop_policy`) were `Option<String>` parsed later by `typed()` in `resolve`; the address keys were parsed and loopback-checked by two copies of the same code with different messages. Now `Layer` holds `DurationChoice`, `PendingNag`, `IdleStopPolicy`, `ProgramName`, `DirName` and the new `LoopbackAddr` (`peers_addr`, `synapse_addr`, also the `Config` field types; deref to `SocketAddr`), and `resolve` only picks. A bad value is refused where it enters: `Layer::set` (flag), `from_env_with` (error names the `AGENTLIFE_*` variable) or the config file (`ConfigError::File`; serde's message does not name the key, only the offending value). `resolve` no longer sees a malformed typed value. The two loopback messages are now one. Not changed: `pin_roles` and `synapse_account` stay `String` (checked in `resolve`).

## 0.20.0

- **Breaking (pre-1.0): `Config` program and directory fields are typed (audit group 5, finding 4):** `host_program` and `claude_program` are `config::ProgramName`, `portfolio_root` and `lane_state_dir` are `config::DirName`. The rule (non-empty, no `;` which `wt.exe` reads as its command separator, and for programs no control character) was an inline closure at the one parse site; `new` now carries it and the types deref to `str`. Behaviour unchanged. `launch::Programs` stays `String`.

## 0.19.1

- **runner-lint: `RunnerLabel` enum (audit group 5, finding 8):** the `RUNNER_LABELS` string slice is `enum RunnerLabel { SelfHosted, Gpu }` with a case-insensitive `parse`. Behaviour unchanged; additive, internal.

## 0.19.0

- **Breaking (pre-1.0): "never Opus" is a type, and it fails closed (audit group 5, finding 3):** the rule was `is_opus` (a substring test) plus an `allow_opus: bool` threaded through `prepare_launch`, `resolve_launch_model`, `launch_and_wait_with` and `kill_and_relaunch_*`; a new Opus id without "opus" in it passed, and any caller could pass `true`. Now `relaunch::Model` is built only by `Model::parse(name, Option<&OpusPermit>)`: only `sonnet`, `haiku`, `claude-sonnet-*` and `claude-haiku-*` (an optional `[...]` suffix ignored, and never any name containing "opus") parse without a permit; every other name, including future tiers such as `claude-fable-*`, is refused as `RelaunchError::ModelRefused` (replaces `OpusRefused`). `OpusPermit` has a private field and one constructor, `from_env()` (`LANE_RESTART_ALLOW_OPUS=1`), which is `pub(crate)` and called only by `launch_and_wait` and the interactive relaunch path: the launcher service, `lane-start`, spec import, the spec check and the stop path take `None`/no permit and cannot obtain one. `lane_stop` reads the recorded model with `recorded_launch_model` (plain text, no validation, nothing launches from it). `allow_opus_from_env` and `resolve_*(..., bool)` are gone. The environment variable remains an honest human gate: any process can set it, and a type cannot stop that.

## 0.18.0

- **Breaking (pre-1.0): the `wt.exe` command line is checked as a whole, by type (audit group 5, finding 2b):** `wt.exe` reads `;` as its own command separator. `first_unsafe_argument` ran on the working directory and the claude argv in `prepare_launch`, but `spawn_launch(&LaunchSpec, &[String])` was public and unchecked, and `host_wrapped_argv` prepended `lane-restart.exe`'s own path AFTER the check, so a `;` in that path reached `wt.exe` unchecked. Now `relaunch::HostedArgv` is built only by `HostedArgv::new(cwd, role, claude_argv)`, which wraps the argv and refuses a `;` anywhere in cwd or the final line; `spawn_launch`, `spawn_relaunch`, `SpawnFn` and `PreparedLaunch.argv` take/hold it (it derefs to the claude argv). `first_unsafe_argument` stays public. Not done: `LaunchSpec.role`/`name` stay `String` (checked by `valid_identifier` in `prepare_launch`); retyping them to `Role` touches ~100 test constructions and is a separate, additive change. Lane-restart/lane-state/launcher tests pass locally; the root crate's `hook_e2e` tests fail here only because this shell runs under a claude process ("another claude is above this one"), so CI is the read for them.

## 0.17.1

- **Audit group 5, finding 2a: one definition of a role (`lane_state::role`):** eleven hand-copied checks of `[A-Za-z0-9_-]{1,64}` (`relaunch::valid_identifier`, `launcher::valid_role`, `src/config.rs`, `src/launch.rs`, `AgentId::new`, `readiness.rs`, `run.rs`) now call `lane_state::role::is_valid`, and `Role` is a validated newtype (`new`/`FromStr`/`TryFrom<String>`/`Deserialize` all check). Additive; `launcher` gains a `lane-state` dependency. Not changed: `pending::check_id` (a request id: no length cap, a different rule) and `signal_names_role` (a signal id, allows `.` and `:`). `LaunchSpec.role`/`name` become `Role` in the 0.18.0 `WtArgv` change, which reshapes that struct anyway. UNMEASURED until built: written during a disk hold.

## 0.17.0

- **Audit group 5, finding 1: an unchecked handler cannot be constructed (`lane-restart` `handlers`):** `HandlerSpec` used to be a public, directly deserializable struct, and `refusal_reason` was a check callers had to remember. Reproduced: JSON with a bad id, no anchors and empty provenance deserialized into a `HandlerSpec`, and `check_and_inject` wrote its action on any screen (production was safe only because `approvals.rs` happened to call `parse_and_validate`). Now `RawHandlerSpec` is the unchecked shape, `HandlerSpec` is a private-inner newtype reachable only through `TryFrom<RawHandlerSpec>` / `Deserialize` (`serde(try_from)`), read via `Deref`, and `refusal_reason` is private. Breaking for library consumers that built `HandlerSpec` literals or mutated its fields; none in this workspace.

## 0.16.22

- **Docs: runner spike run 2 recorded (`docs/RUNNER-SETUP.md` 5a, 5, 2d):** as `gh-runner` in a Windows service (session 0, not interactive) the 4070 is visible to `nvidia-smi`, both GPUs to Vulkan, a CUDA kernel runs, the protected paths are not writable, and the MSVC step and the execution-policy `.env` worked. Decision rule: keep the service. Reboot/logoff behaviour is UNMEASURED.

## 0.16.21

- **Docs: the standard MSVC-environment step for Windows runner jobs (RUNNER-SETUP 2d, `docs/spike/runner-spike.yml`):** the probe's CUDA step failed with `Cannot find compiler 'cl.exe' in PATH` (the service has no developer environment). The step finds Visual Studio with vswhere, runs `VsDevCmd.bat -arch=x64`, exports the env to later steps and fails loudly naming the missing component. UNMEASURED until the probe is rerun.

## 0.16.20

- **Fix: `gh-runner-setup.ps1 -Apply` writes `PSExecutionPolicyPreference=Bypass` to the runner's `.env`:** spike run 1 died on the Restricted execution policy at every `shell: powershell` step. Process scope, that runner only; execution policy is not a security boundary here (RUNNER-SETUP 5a). UNMEASURED until the spike is rerun. An existing runner needs `-Remove` first.

## 0.16.19

- **Docs: runner spike run 1 recorded (`docs/RUNNER-SETUP.md` 5a):** setup and registration worked; every `shell: powershell` step failed on the Restricted execution policy, so nothing was measured. Options a-d and a recommendation are listed; no script change yet.

## 0.16.18

- **M8 phase 3: `agentlife status --peers` (Synapse transport):** one line (or `--json`) per Synapse role: online/offline, last seen, queued/leased mail, cleaned one-line summary. Role == lane, so there is no pid join. Needs `notify_transport=synapse`; otherwise it says to use the broker command. A daemon that cannot be read is an error, never an empty list. `lane-restart status --peers` keeps the broker and, when `notify_transport=synapse`, prints a one-line "moved: run `agentlife status --peers`" instead of querying a broker that is going away (the published `lane-restart` crate takes no Synapse dependency). The `/v1/list` entry shape (`global_id`, `online`, `last_seen`, `pending`) was seen on the scratch daemon of 2026-10-17; `summary` and `cwd` are read as optional and were null there. Run against a scratch daemon (rc.101) with a fake home: the Synapse table and `--json`, the lane-restart "moved" line, and the broker-config refusal all behaved as described; a lane that sets a `summary` was not exercised.

## 0.16.17

- **Fix: Synapse sends were addressed by bare role, which a real daemon refuses:** `/v1/send` wants `role@account`; a bare `pm` is `404 unknown_recipient` (measured 2026-10-17 on a scratch `synapsed` rc.101; `synapsectl send` qualifies the name itself, which hid it). The 0.16.15 launcher relay and alarms and the 0.16.16 `agentlife down` send were wrong as merged (default transport is still `broker`, so nothing live was affected). Now the account is read from the home's keystore and the recipient is qualified (an address with `@` is kept). Re-measured on the scratch daemon: a launcher send, a `down` send and a relayed outbox message all reached `pm`; an unknown role is still 404. The scratch recipe is in `docs/LAUNCHER-SERVICE.md` ("Scratch-daemon check"); not in CI, it needs `synapsed`.

## 0.16.16

- **M8 phase 2: `agentlife down` and the logon-restore probe can leave the claude-peers broker (same `notify_transport` switch, default `broker`):** with `synapse`, `down` asks the lane to wrap up through the Synapse daemon as role `agentlife-cli` (claimed per run), addressed by the lane's spec role and only if that role is online (`/v1/list`), instead of joining a broker peer by process parent. `Messenger::recipients` carries the difference (default = the old join, so the broker path is unchanged). The restore wait probes the daemon's address from `<SYNAPSE_HOME>/synapsed.json` (never starting one). `down`'s messages no longer say "claude-peers". **Needs at T-0:** role `agentlife-cli` with `send`, and the target role must have claimed once. **Not run:** a real claim/send against a daemon. Still on the broker: `lane-restart status --peers` (`notify::list_all`).

## 0.16.15

- **M8 phase 1: the notify path can leave the claude-peers broker (dual backend, default unchanged):** `notify_transport` in `~/.overmind/lane-restart.json` (`broker` default, or `synapse`). With `synapse`, a host's unmatched-dialog [ASK] is queued in `.lane-state/notify-outbox/` (temp file + rename, fixed `message_id`) instead of sent, and `agentlife launcher` relays the queue through the Synapse daemon as its own `agentlife-launcher` claim (`/v1/send` to role `pm`; a refused message stays queued, junk is renamed `*.bad`), and sends its stall alarms the same way. No per-host claims. `synapse` and `synapsed-client` pinned `=6.0.0-rc.101` (latest published). **Not run:** a real send/claim against a daemon (scratch-home test pending the recipe from the synapse lane), and `status --peers` and `src/peers.rs` still use the broker (next PR, 0.16.16). Unit tests: outbox order/retry/quarantine, transport parsing, send body, config fallback.

## 0.16.13

- **CI: `cargo clippy --locked` (coderipper SUP-001, Q14):** the clippy step now refuses to resolve past `Cargo.lock`. Build and test steps are unchanged.

## 0.16.12

- **`gh-runner-setup.ps1 -Apply` died creating the account; fixed:** the real spike run (2026-10-17) failed at `New-LocalUser`: `Description` was 61 characters, the limit is 48. Nothing was created. The dry run never reaches that cmdlet. Description shortened; red-first test (failed at length 61) now reads every `New-LocalUser` call from the script's AST and holds each literal `-Description` (48), `-FullName` (256) and `-Name` (20) to its limit, plus the default `-Account`. Still UNMEASURED: the rest of the `-Apply` path.

## 0.16.11

- **Runner spike workflow written (`docs/spike/runner-spike.yml`, docs/RUNNER-SETUP.md 5a):** session id, protected-path write
  attempts, `nvidia-smi`, `vulkaninfo --summary` and a real CUDA kernel launch, on `[self-hosted, windows, gpu]`, dispatch and
  push-to-main only. `runner-lint` reports 0 findings; the script's dry run for `ciresnave/runner-spike` is clean. **Not run yet:**
  the GPU-from-a-service question stays UNMEASURED until the PM registers the runner. Also documented: `-Apply` needs a
  `GH_TOKEN` that can see a private repo, since `ciresnave-bot` gets 404 and the visibility check throws.

## 0.16.10

- **`gh-runner-setup.ps1`: private repos default to a persistent runner (board 223, ruled):** CireSnave, 2026-10-16: "Go with your
  recommendations." With `-Ephemeral` unset the runner is persistent when every `-Repo` is named in `-Private`, ephemeral otherwise
  (a public or undeclared repo in the call makes the whole call ephemeral). An explicit `-Ephemeral` still overrides, and
  `-Ephemeral:$false` stays refused for a public repo. The dry run prints the mode and why. `docs/RUNNER-SETUP.md` records the ruling
  and the Humboldt exception. Registration still waits on board 224 (ACL); nothing was registered or run elevated. Tested by the dry
  run only (5 new cases in `scripts/tests/gh-runner-setup-acl.tests.ps1`, one mutation caught).

## 0.16.9

- **`lane-restart assert-idle` (and the state hook) walk up to 8 shell layers, not 4:** `lane-restart assert-idle: no claude
  process found within 4 shell hops` was raised in the coderipper lane by `(lane-restart assert-idle || lane-restart.exe
  assert-idle) | tail -5` from the Bash tool: the subshell-in-a-pipeline adds a fifth bash layer above the exe (on this box a
  plain call already sits under three). Reproduced in another lane with the same command; the plain call and `| tail` alone
  pass. Red-first test `walks_a_subshell_inside_a_pipeline_five_shells_deep` fails at 4. A stranger image before `claude` is
  still refused at once, so only depth is loosened; the exceeded-limit test now follows the constant.
- **Not a defect:** a PM dry run reading `state file is Ns old, refusing as stale` on an *idle* lane. `STALE_STATE_AFTER` is
  120 s and hooks write only on events, so an idle lane is always stale; the lane's own `--self` restart fires a hook first.
  (coderipper: no transcript events after its 20:19:58Z compaction = the state file's last write.) The refusal text now says so
  and names the `assert-idle` then `--self` path; the 120 s rule itself is unchanged, since a stale read must not pass as idle.

## 0.16.8

- **`lane-restart` `on_unhandled` tests start their window at the right moment (#113, OverMind):** a flaky test window
  (one failure in 160 iterations of `a_blocked`, message not captured, cause NOT identified) is hardened. Soak after the
  change: 0 failures in 520 iterations (2080 test runs) under CPU load; combined 1 in 680. No red-first test exists for the
  original failure, so this is a hardening, not a proven fix.

## 0.16.7

- **Test diagnostics, no behaviour change:** every `launch_e2e` failure message that prints the restore report now also prints the
  hook log. The same signature (one lane of several launched together: `no session appeared within 40 s`) failed a second,
  different test on the Windows CI leg (`twelve_real_stand_ins...`, run 38940546634, lane `l09` of a batch of five); the cause is
  still NOT found. A stress test of 12 threads writing distinct files in one directory through `atomic::write_atomic` (a suspected
  race in its shared scratch directory) did not fail in 3 runs, so that is not shown.
  The stand-in now also logs `start`, `hook-begin` and `hook-end` with epoch-millisecond timestamps, and the failure message lists
  each agent's session `started_at`, so the next occurrence says whether a lane launched late, started late, had a slow or failed hook,
  or registered and was not seen.

## 0.16.6

- **`lane-restart`: handlers gain `match.isolated_lines`, and a folder-trust record template:** like `match.lines`, and the row
  after the pinned row must be blank, so a trusted path exactly one column short of the screen width followed by a wrapped
  suffix cannot pass as the trusted path. `MatchSpec` gains the field; `MatchReport.lines` also lists isolated pins.
  New `docs/TRUST-DIALOG.md` (the captured dialog, the host PTY width: the console window size, 80 x 25 fallback, resized
  with the terminal) and `approval-example/trust-folder-agentlife.json` (inert template and test fixture).

## 0.16.5

- **Launch names are validated at record time (`lane-restart`):** a launch name that is not a safe token is
  recorded as unnamed instead of stored (OverMind's `name-validate-at-record`, #115). A later event never fills in
  an unsafe name, and a fresh launch replaces an older safe name with none.

## 0.16.4

- **Runner policy for private repos (docs, script, `runner-lint`):** every private repo uses the runner
  (CireSnave 2026-10-16). `runner-lint --private` lints as a private repo (a pull-request runner job needs the
  same-repo `if` but no `environment:`) and exits 2 unless `gh api` says the repo is private. `gh-runner-setup.ps1`
  no longer labels every runner `gpu`: `-Labels` defaults to none. `docs/RUNNER-SETUP.md` section 8a lists, per
  private repo and job, what must change for a plain Windows runner, and 2b gives the persistent and ephemeral
  variants as a one-line switch.
- **`gh-runner-setup.ps1` refuses to create the runner account while the lane tools are writable by it (board 224):**
  `-ProtectedPaths` (`C:\Projects`, `.claude-hooks`, `with-secret.exe`, `lane-restart.exe`, `.lane-state`) must grant no write
  right to Everyone, Authenticated Users, Users, Interactive or the account. New `-CheckAclsOnly`; the exact elevated `icacls` fix is
  printed, never run, and `-AlsoGrant <group>` keeps read-and-execute (never write) for a named group in it. This machine fails
  the check today. Tested by `tests/runner_setup_acl.rs` (Windows).

## 0.16.3

- **Test diagnostics, no behaviour change:** the `fake_claude` stand-in keeps each hook's exit code, time and stderr in
  `FAKE_HOOKLOG`, and `launch_e2e` prints it when a lane does not come up. A Windows CI run (2026-10-16, run
  38921949112) had one of two lanes launched together never register a session in 40 s, the rerun was clean, and
  nothing recorded why; the cause is NOT found.

## 0.16.2

- **Runner policy, widened (docs, script, new unpublished crate):** `docs/RUNNER-SETUP.md` records the policy
  (device tests on push/schedule/dispatch; a same-repo PR only behind the same-repo condition AND an environment;
  never a fork PR). `scripts/gh-runner-setup.ps1` now accepts any repo owned by `ciresnave` or `ThinkersJournal`
  (`-Owners`), treats a repo as public unless named in `-Private` (verified with `gh api`), and the 3-name
  `-TrustedRepos` default is gone. New crate `runner-lint` (`publish = false`) fails a workflow job that can run on a
  self-hosted runner and is reachable from a pull request or an unlisted trigger without both gates.

## 0.16.1

- **`lane-restart`: handlers gain `match.lines`:** each pin must equal one whole screen line (trimmed), so a folder
  pin cannot match a longer path (`C:\Projects\agentlife-evil`) as a text anchor would. A pin shorter than 8
  characters, spanning lines or naming a secret is refused at load; a wrapped line fails closed. `MatchSpec` and
  `MatchReport` gain a `lines` field.

## 0.16.0

- **Breaking for handler authors and API users (`lane-restart`):** a handler `action` is now a closed keystroke
  grammar: at most 3 tokens, at most one letter or digit, `\r`, `<Enter>`, `<Down>`; no raw ESC, no free text. The
  host sends `ESC [ B` for `<Down>` itself (`handlers::action_bytes`). `action_is_a_plain_keystroke` is replaced
  by `action_is_allowed` / `parse_action`. `"\r\r"` was refused before and is accepted now.

## 0.15.19

- **Script and docs, no code change:** `scripts/gh-runner-setup.ps1` and `docs/RUNNER-SETUP.md`, self-hosted GitHub
  runner setup (dry run by default; ephemeral runners; trusted repos only). Nothing registers a runner by itself.

## 0.15.18

- **Script and docs, no code change:** `scripts/synapsed-task.ps1`, the per-user logon task that starts the Synapse
  daemon with a fixed environment (dry run by default; not registered by anything). See `docs/TASKS.md`.

## 0.15.17

- **Dependency bump, no behaviour change:** `synapsed-client` and `synapse` 6.0.0-rc.85 -> rc.89 (the
  launch-result vocabulary is pinned in the client; the workspace is now rsa-free).

## 0.15.16

- **Test fix, no behaviour change:** `peers::tests::a_broker_that_is_not_there_is_an_error` bound a port,
  dropped it, and asserted the error text named the broker. Windows reports a closed-port connect as a 10060
  timeout, and nothing stops a parallel test's listener from taking the freed port, which would answer
  with a different error. The cause was not reproduced; the test now asserts only that an error has
  a message, and passes without asserting if a parallel listener answered.

## 0.15.15

- **Test fix, no behaviour change:** `launch::tests::a_direct_spawn_runs_the_hosted_command_in_the_tabs_directory`
  (Unix) waited for `role.txt` to exist, but the shell creates it before writing, so it could read an empty
  file (seen once on CI at #103, passed on rerun). It now waits for the whole expected text. Only a Linux run
  exercises it.
- **launch-result outcome vocabulary settled (Synapse lane, 2026-10-16):** the daemon accepts exactly
  `started | already-running | refused | failed` (anything else is a 400); `launching`/`unreachable` are its
  own list states and are never sent, so the OPEN note under 0.15.14 is closed: our `Outcome` already matches.
  The mapping is now `launcher_service::outcome_wire`, with a test that each of our outcomes is one of the four
  (mutation-checked); `dry-run` is never posted.

## 0.15.14

- **`agentlife launcher`: the launch-on-message service, notifier-only build** (`docs/LAUNCHER-SERVICE.md`,
  build order step 1). Long-polls Synapse as role `agentlife-launcher` through `synapsed-client` 6.0.0-rc.85
  (`waiting`, `launch_result`, `launch_clear`, and `/v1/list` for the R7 online observation), decides each
  signal with the `launcher` engine, posts every result (refusals included) from an outbox, re-checks
  conditional refusals with `launch-clear`, and sends stall alarms to the `pm` lane over claude-peers. It
  **never starts a lane**: with no standing grant (M5 unbuilt, board 216) a launchable signal is answered
  `refused: no-grant`, and the mechanism it hands the engine always fails closed. One instance (OS advisory
  lock `<state>/launcher.lock`); the caller record `<state>/agentlife-launcher.launcher-caller` is written only
  while a session is held and removed only if it still names this process; the store is never created on its
  own (`--init-store` once). `--once` runs a single cycle. Not run against a real daemon, lane or logon: unit
  tests use stand-ins and the wire shapes were read from Synapse's own tests at 3230c03.
- **Not in this change:** the second Task Scheduler task (`install-task` does not register the service yet, so it
  is run by hand) and the grant read (rule 7). The per-role start lock (0.15.11), `stop_kind` (0.15.10-12) and
  the launcher path's `restore.lock`/caps/floor (0.15.13) are in `main`.
- **Review fixes (Sourcery, 8 of 10 threads):** a launch spec that exists but cannot be used (corrupt,
  incomplete, another role's) now fails closed (`closed-on-purpose`) instead of reading as launchable; a role's
  intent is its newest registry record's, so an old parked agent no longer blocks a role that is wanted now;
  a `/v1/waiting` entry without `epoch` no longer parses (it was answered with a blank epoch) and any
  unreadable entry is named in the service log every poll; a stall alarm is marked raised only after it
  reached the PM (`Engine::pending_alarms` + `mark_alarmed`; `alarms()` kept) so a failed delivery is retried;
  `Engine::recheck` returns `Result` and the service does not send `launch-clear` unless the `Clearing`
  mark saved; repeated poll trouble backs off 5/10/20/40/60 s and resets on a clean cycle; the caller record
  is written to the state directory `lane-restart` reads (the platform one), not `lane_state_dir`.
  `recheck` returning `Result` and `Signal.epoch` being required are source-incompatible for the (unpublished)
  `launcher` crate. Answered with a reason, no change: conditional refusals are re-posted (the policy
  re-evaluates a stored refusal after `launch-clear`), and no duplicate-result mapping (the client documents
  only `stale_signal` for this endpoint).
- **OPEN, found in review, not fixed here:** `synapsed-client`'s `launch_result` documents the outcomes
  `launching`, `failed`, `refused`, `unreachable`, while `Outcome::Started`/`AlreadyRunning` serialise as
  `started`/`already-running`. Notifier-only never posts those two, so nothing breaks today; it must be
  settled with the Synapse lane before the mechanism is switched on.
- **Dependency tree, on the lean client (rc.85):** `synapse` is taken with `default-features = false,
  features = ["native-base"]` (the same features `synapsed-client` uses; the default features bring
  `jsonwebtoken` and so `rsa`, RUSTSEC-2023-0071; `cargo tree -i rsa` now matches nothing). **`deny.toml` (PM
  ruling 2026-10-16):** allows BSD-3-Clause, ISC, Zlib, 0BSD, CC0-1.0 and CDLA-Permissive-2.0 globally; MPL-2.0
  only through a `[[licenses.exceptions]]` entry for `attohttpc` 0.16.3, the one crate that carries it
  (unmodified dependency, file-level copyleft, notices kept). `cargo deny check`: advisories, bans, licences
  and sources ok.

## 0.15.13

- **The launcher path of `lane-restart start` holds `restore.lock`, the caps and the memory floor**
  (PM task 2026-10-15; OverMind `docs/LANE-LAUNCH-POLICY.md` @e4c6ae3 sections 2-3). For a launcher
  caller only (the PM's own `start` is unchanged), after every spec refusal and before anything spawns:
  1. **`restore.lock`**, the file `agentlife restore` takes (`<agentlife home>/restore.lock`, body
     `<pid> <start secs>`), held to the end of the start. Held by a live owner: `failed` /
     `lock-held`; unreadable: `failed` / `restore-lock-unavailable`. Two launcher starts of different
     roles therefore serialise (the second is `lock-held` and Synapse retries it), and so do a launcher
     start and a restore. A test in the root crate proves each side sees the other's file.
  2. **Caps**, counted from `restart.log`: spawns by launcher callers in the last hour, 3 per role and
     12 overall (`refused` / `rate`), and 8 per role in the last day (`refused` / `rate-daily`: **the
     daily number is this lane's proposal; the policy names none**). Only a row where a spawn was
     attempted counts, so refusals, `already-running`, `held-for-memory`, `lock-held` and dry runs never
     consume budget; the check runs under `restore.lock`, so two starts cannot both read 11. A ledger
     that is unreadable, or has a line that is not an entry, is `failed` / `store-unavailable` (fail
     closed: a spawn row might be hiding in it; `lane-restart ledger` names the line).
  3. **The memory floor** `agentlife restore` holds: `AGENTLIFE_FREE_RAM_FLOOR_GB`, else
     `free_ram_floor_gb` in `<agentlife home>/config.json` (`AGENTLIFE_HOME` honoured), else 8. Below it:
     `failed` / `held-for-memory`; a floor that cannot be read or is out of range: `failed` /
     `config-unreadable`. Unmeasurable memory passes, as it does in `restore`.
  Each `start` ledger line now also carries `signal_id`, `result` (`<outcome>:<reason>`, vocabulary A)
  and `spawned` (new optional `log::Entry` / `ledger::Row` fields: a struct-literal `Entry` in external
  code needs the three new fields). New `StartRefusal` variants `RateCap`, `HeldForMemory`,
  `RestoreLockHeld`, `GateUnavailable`. New `lane_restart::launcher_gate`. Vocabulary A reasons added:
  `rate`, `rate-daily`, `held-for-memory`, `lock-held`, `store-unavailable`, `config-unreadable`,
  `restore-lock-unavailable`. Unit-tested and each guard mutation-tested; **not run against a real lane,
  and `run_start_cmd`'s wiring is not unit-tested**. `--dry-run` takes no lock and applies no cap or floor.

## 0.15.12

- **The launcher starts only a soft stop or a crash** (board 216, "216: yes"). For a launcher caller,
  `lane-restart start` now reads the spec's `stop_kind`: a `suspended`/`stopping` spec must be `soft`;
  `hard` is refused `stop-hard` and no kind `stop-unclassified` (both `refused`, exit 1, terminal); a
  `crashed` spec, or `running` with its process gone, is a crash and is started without a mark. The PM's
  `start` is unchanged. The spec is the authority, not the agent registry: `agentlife stop --soft` leaves
  registry intent `Closed{exited}` and writes `soft` to the spec, `park` writes `hard`. A launch now
  clears `stop_kind` (it is not a stop), so a lane the PM restarts after a hard stop is not still
  marked hard when it later crashes. New `StartRefusal::StopNotSoft`. The 0.15.11 lock gains a test
  with two real processes (a re-run of the test binary holds the lock; the parent is refused until the
  child exits). Not run against a real lane. Still not built: the memory floor and `restore.lock` on the
  launcher path, the per-role daily cap and the ledger line for launcher starts.

## 0.15.11

- **`lane-restart start` takes a per-role start lock** (`docs/LAUNCHER-SERVICE.md`, "Two starters at once";
  the mechanism requirement before the launcher may start lanes unattended). `<state>/<role>.start.lock` is an
  OS advisory lock (`File::try_lock`), taken before `plan_start` and held through the spawn and the
  confirmed-live wait, so `role_status` and `duplicate::check` are the re-check after the lock. A second
  starter of the same role gets `already-running` (`--json` reason `start-lock-held`, exit 3, the contract it
  already had); a lock that cannot be created or taken is `failed` / `start-lock-unavailable` and launches
  nothing. A role that is not an identifier takes no lock and is refused as before; `--dry-run` takes none.
  Different roles never contend; the OS releases the lock on a crash, so there is no stale file. New
  `lane_restart::start_lock` module and `start::take_start_lock`; new `StartRefusal` variants (a public enum:
  a source-incompatible addition for an exhaustive external `match`). Unit-tested, each guard
  mutation-tested; not run against a real lane or two real starters.

## 0.15.10

- **Every stop records whether it is soft or hard** (board 216, PM task 2026-10-15; CireSnave verbatim:
  "216: yes"). New `stop_kind` (`soft` | `hard`) in the launch spec, written on both the `stopping` and the
  `suspended` write. **Hard** is the default and means a person or the PM stopped the lane on purpose: no
  launcher may undo it. **Soft** means the lane ended in the course of its own work. `lane-restart stop` takes
  `--soft` / `--hard` (both is an error); `--self` is soft and `--self --hard` is refused ("a lane cannot
  hard-stop itself"). `agentlife stop` takes `--soft` (a person only; it applies to ending a RUNNING session,
  and `--soft` on a not-running agent is refused rather than ignored); `agentlife park` is always hard. A spec
  with no `stop_kind` (written by an older build, by a launch, or by `specs import`) is **unclassified**; the
  launcher built on top of this never starts it. `lane-restart status --json` shows `stop_kind`. Nothing
  reads the kind yet: this is the writer half, so a launcher change can follow without a migration. The
  field is additive (schema stays 1); an older build that rewrites a spec drops it, which reads as
  unclassified, the safe side. Unit-tested on both write paths, the `--self` refusal and the park rule, with
  each guard mutation-tested; not run against a real lane.

## 0.15.8

- **`launcher` crate: `epoch` is a string.** Synapse's signal carries `epoch` as an opaque string and
  `/v1/launch-result` requires it back (`LaunchResultBody.epoch: String`, Synapse 3230c03); the engine modelled
  it as a number, so a real signal would not have parsed. `Signal.epoch`, the stored request rows and
  `LaunchResult` now carry it as a string and echo it verbatim. `Engine::mark_posted` takes the result and
  matches the full `(signal_id, attempt, epoch)` key, so another epoch's answer acknowledges nothing. Breaking
  for the unpublished `launcher` crate only; a store written by an earlier build (none exist: the service was
  not runnable) fails closed as unreadable. Unit-tested; nothing ran against a real daemon.

## 0.15.7

- **`start` launch-to-live seconds are timed around the launch only.** `lane-restart start --json`
  (`launch_to_live_secs`) and the ledger line used a timer started before the state-dir and reader setup, so
  the figure was an upper bound. `execute_start` now returns `launch_elapsed`, taken immediately around
  `launch_and_wait_with`; the spec write-back and planning are excluded. Unit tests unchanged (they inject a
  fake sleep, so the real elapsed time is about zero); not measured against a real launch.

## 0.15.6

- **`agentlife unpark --no-start` reopens a stopped lane's launch spec.** A `lane-restart stop` or `agentlife
  down` leaves the spec `suspended`; since 0.15.3 `restore` keeps such a lane out of its plan, and
  `Wanted` + `suspended` is the same state as "the PM stopped it", so an unparked lane would never be restored.
  `unpark --no-start` now rewrites a `suspended` or `stopping` spec to `crashed` (the existing "ended without a
  stop" state), journals `spec_reopened`, and leaves a `running`/`crashed` spec or no spec alone. Best effort:
  a failed write leaves the lane refused, the safe side. Also fixes the `install-task` help line that still
  said a non-dry-run `restore` is not built. Found in review of #92; unit-tested over all four spec states and
  the no-spec case, not run against a real lane. Regression from 0.15.3, which kept stopped lanes out of the plan
  without giving a reopen a way back.

## 0.15.5

- **New crate `launcher`: the decision engine of the launch-on-message service** (`docs/LAUNCHER-SERVICE.md`;
  PM task 2026-10-15, OverMind policy #145 @e4c6ae3 sections 2-4). Pure and trait-based: rules 1-7 in order, the
  section 3 mechanism mapping, the replay/rate/no-claim store with intent-before-call crash safety and an outbox,
  the R7 online observation and `launch-stalled` alarm, and the service-side `launch-clear` re-check. **No network,
  no process spawn and no Synapse dependency yet**: the daemon routes are synapse#175 (unbuilt at rc.77). The model
  is never read from a signal. 25 unit tests with stand-in daemon/mechanism/directory; five guards mutated out to
  see tests fail. Not a service yet; not published (`publish = false`).

## 0.15.4

- **The launcher caller is `agentlife-launcher`, not `overmind`** (PM ruling 2026-10-15). Synapse holds one
  session per role and a claim supersedes the other holder, so a service claiming `overmind` would knock the
  OverMind lane off its role. `lane-restart start` now accepts caller role `agentlife-launcher` (record
  `<state>/agentlife-launcher.launcher-caller`); the 0.15.2 name `overmind` and its record are **accepted for
  one more release** and removed after 0.16. A record must be filed under the name it carries. `stop` and a
  restart still refuse both. The caller is recorded as `launcher:<role>` (the `:` cannot appear in a lane's
  role), so a lane that shares the name, such as the OverMind lane, is not mistaken for the service (a
  hole in 0.15.2's gate, found in review of this change). `LAUNCHER_RECORD` stays as a deprecated alias.
  Threat note updated. No exit code or output changes; not run live (the service
  that writes the record does not exist yet).

## 0.15.3

- **`agentlife restore` no longer relaunches a lane that was stopped on purpose.** A `wanted` lane whose launch
  spec is `suspended` (written by `lane-restart stop` and `agentlife down`) is excluded from the plan with reason
  `SuspendedSpec` (routine, counted not listed); `lane-restart start` stays the resume path. Before, only
  `agentlife down` recorded `Closed` intent, so a `lane-restart stop`ped lane was `Wanted`, not running, and a
  restore candidate (found by the launcher design review, #92). A suspended spec that is not complete is also
  reported as suspended rather than falling back to the registry record, as is a `stopping` spec (the final
  `suspended` write failed) and a spec file that only partly reads but says `suspended`; another role's spec
  under a filename is not used. Not run against a real logon; the planner and loader are unit-tested, with the
  exclusion mutated out to see the test fail. **Residual, stated:** restore does not re-read the spec between
  building the plan and spawning, so a stop landing inside that window is still undone (not tested, not closed
  here); a pending restore frozen by 0.15.3 and read by an older exe would not parse the new `SuspendedSpec`
  reason (review finding, not run).

## Unreleased


- **Docs: `docs/LAUNCHER-SERVICE.md`, the design of the launch-on-message service** (`agentlife launcher`; PM task
  2026-10-15). Names what blocks it: `synapsed-client` is a `0.0.0` name reservation on crates.io (no code), the
  M5 grant store and board 216 are unbuilt, and `start-role` on the launcher path does not exist. Nothing built.

- **Docs: the launcher design now states how the two stop paths differ** (`docs/LAUNCHER-SERVICE.md`, Intent):
  `agentlife down` records `Closed` intent, `lane-restart stop` records only the `suspended` spec, and the
  launcher must read both. Code read at 3de10ab; nothing run.

## 0.15.2

- **`lane-restart start` accepts a second caller, role `overmind`, for the launch-on-message service** (PM task
  2026-10-15; authority: CireSnave "Synapse->OverMind->AgentLife launch", relayed by the PM). Identified by a
  record `<state>/overmind.launcher-caller` plus the direct parent's pid and start time, not by a `claude`
  ancestor; `start` only (`stop` and a restart still require the PM, now tested with `overmind` refused); requires
  `--signal-id <role>:<id>` naming the role started, else `refused: no-signal`; each call ledgered with the signal
  id. Threat note: `docs/LAUNCH-ON-MESSAGE-THREAT.md`. No service writes the record yet (PR3); not run live.
  **Stated limit:** the record is a same-user-forgeable local mirror of the Synapse `launcher_roles=overmind`
  credential, which `lane-restart` cannot check; the gate bounds what that identity may do (start existing,
  specced lanes only), not who can claim it. The rate cap lives in the service, not here.

## 0.15.1

- **`lane-restart start --json`** prints one line on stdout, `{"role","outcome","reason"[,"launch_to_live_secs"]}`,
  for a caller that must decide whether to retry (Synapse's `/v1/launch-result`, spec C4). `outcome` is
  `started` (reason `started` or `awaiting-dialog`), `already-running`, `refused` (terminal: `not-pm`, `pm-role`,
  `invalid-role`, `reason`, `model-not-pinned`, `no-spec`, `spec-unusable`) or `failed` (retryable:
  `duplicate-risk`, `process-table-unreadable`, `disk-floor`, `spawn-failed`); `dry-run` for `--dry-run`. Exit codes
  are unchanged (0/1/2/3). A confirmed start also records `launch-to-live:<n>s` (spawn to confirmed progress) in
  the ledger line and the JSON, so a measured `launch_wait` can accrue from real starts. Not run against a real
  lane; the outcome mapping is unit-tested.

## 0.15.0

- **BREAKING (exit code): `lane-restart start` exits 3 when the lane is already running.** Before, that refusal
  exited 1 like every other (no PM caller, no spec, a duplicate-risk process, a failed launch), so a caller that
  only wants "make sure this lane is up" could not tell a harmless no-op from a failure. Now: `0` started with
  progress confirmed, `2` started and awaiting the dev-channels dialog, `3` already running (a live claude matches
  the recorded pid and start time; nothing is launched or written, safe to call again), `1` any other refusal or a
  failed launch. `stop` keeps `4` (stopped, `suspended` mark not written). A `duplicate-risk` refusal stays `1`: a
  stuck or unrecorded session is not a confirmed live lane. Also in `RESTART-TOOL-DESIGN.md` 14.5. Not run against
  a real lane (`start` is PM-only); the mapping is unit-tested (`StartRefusal::exit_code`).

## 0.14.35

- **`agentlife install-task` off Windows prints a `systemd --user` logon unit** (`docs/PORT-LINUX-PLAN.md`, P8).
  Before, it refused outright (Task Scheduler exists only on Windows). Now it prints
  `agentlife-logon.service` (`Type=oneshot`, `ExecStart=<exe> restore --from-logon`, `WantedBy=default.target`, no
  start timeout because a restore waits for a person; `%` and `$` doubled and the path quoted when needed) and the
  `systemctl --user daemon-reload` / `enable` commands. **There is no unlock unit**: systemd has no trigger for a
  session unlock (logind announces it as a D-Bus `Unlock` signal that a listener would have to catch), so on Linux
  `agentlife pending --prompt` is run by hand or from the desktop's own unlock hook; this is printed, not hidden.
  `--register`/`--remove` stay Windows-only: nothing is written into the user's systemd directory and no
  `systemctl` runs. **Not verified against a real systemd.** The Windows path is unchanged.

## 0.14.34

- **`lane-restart attach --role <r> --watch`: a read-only view of a running direct lane host** (`docs/PORT-LINUX-PLAN.md`,
  P6b; approved by the PM 2026-10-14 as the only attach to build). The host serves a unix-domain socket
  `<state>/watch/host-<role>.sock` (the directory is created `0700` before the socket is bound in it). A watcher is
  given the current screen (the host's `vt100` model, as of the chunks relayed so far) and then every chunk the child
  writes, in order. **Nothing flows the other way**: the server has no read path, so the host's own stdin stays the
  only way into the lane, and a watcher's bytes are ignored. A watcher that falls behind (256 chunks) is dropped; the
  relay never waits for one. `--watch` is required: a bare `attach` is refused, because interactive attach is not
  built and not approved (plan row P6c, open: a threat-model note on keeping a same-user agent off the socket is
  owed). Unix only; the host's behaviour with no watcher is what it was, and Windows is unchanged.

## 0.14.33

- **A lane starts as a direct process off Windows** (`docs/PORT-LINUX-PLAN.md`, P6a; CireSnave 2026-10-14, verbatim:
  "Direct process first with tmux support on our roadmap to build later."). No terminal program, no tmux, no
  emulator. Windows is unchanged (`wt.exe`, then `conhost.exe`).
  - `lane-restart` (`start`, restart, `--self`): `relaunch::spawn_launch` runs the host itself through the pure
    `relaunch::direct_command`: the lane's directory, `LANE_ROLE` set to the launched role, the session identity
    removed, stdin the null device, stdout and stderr appended to `host-<role>.out` in the state directory.
  - `agentlife restore`: new `launch::DirectSpawner` and `launch::platform_spawner()` (Windows: `RealSpawner`,
    unchanged); `SpawnVia::Direct` is now the real direct launch, not only a test double.
  - The host makes itself a session leader (`setsid`) when its stdin is not a tty, so a launcher's terminal closing
    does not take every lane it started. A host a person runs in a terminal is left alone.
  - Not in this change: **attach**. Ruled by the PM 2026-10-14: read-only `--watch` is P6b; interactive attach is
    not approved until a threat-model note says how a same-user agent is kept off the socket.

## 0.14.32

- **Unix stop is TERM, grace, KILL to the process group** (`docs/PORT-LINUX-PLAN.md`, P5). `sysinfo`'s `kill()` is
  `SIGKILL` on Linux: no flush, and a lane's shells and helpers were left running. New
  `lane_state::platform::signal::terminate` (unix): `SIGTERM` to the target's process group when it leads one (a
  session leader on a pty does), else to the process alone; wait up to 5 s (`facts::KILL_GRACE`); then `SIGKILL`
  **only if the same process is still there**, asked again immediately before the signal (a pid that changed
  hands during the grace is never signalled; a zombie counts as gone). Used by `SysinfoFacts::kill_verified`
  (`lane-restart` restart and stop, `lane_stop`) and by `agentlife down`. **Behaviour change off Windows:** a stop
  can now take up to 5 s longer when the process ignores `SIGTERM`. Windows is unchanged (one `TerminateProcess`).
  New unix-only dependency `rustix` features `process` in `lane-state`.
- Docs: P9 is recorded as **not verified against a real systemd journal** in the plan and the ROADMAP.

## 0.14.31

- **Shutdown marker on Linux** (`docs/PORT-LINUX-PLAN.md`, P9). The reboot-vs-crash classifier (`intent`) had a
  marker only on Windows (`wevtutil`, events 1074/6006); elsewhere every ambiguous case became a candidate. On Linux
  it now reads the previous boot's closing journal entries (`journalctl --boot=-1 --output=short-unix --reverse`) and
  takes the newest `Shutting down.`, `systemd-shutdown` or `Journal stopped` line at or before this boot began. A
  crash or power cut leaves none, so it reads as no marker, and so does a journal that is not persistent
  (`journalctl` exits non-zero) or a host without systemd: the safe default is unchanged. `pick_journal_shutdown`
  is pure and tested on both OSes. **Not verified against a real journal** (the only Linux available here has no
  systemd); the ubuntu CI leg runs the parser, not `journalctl`.

## 0.14.30

- docs only (PM-allocated). `docs/PORT-LINUX-PLAN.md`: updated for the Q1 (direct host first, tmux later, no
  emulator), Q2 and Q3 rulings; P3 replaced by P3' and P11 marked already built; **the key-file tier is corrected
  from "parity with DPAPI user scope" to weaker than it** (its key sits beside the store and is copied with it;
  from OverMind's audit in `consent` `docs/LINUX-PORT-DESIGN.md`), and a security-key touch is noted as presence,
  not reading. `docs/ROADMAP.md`: a Linux port section with the tmux-viewer row, marked later. No code change.

## 0.14.29

- **Identity-mismatch diagnostic, no change to any decision** (`docs/PORT-LINUX-PLAN.md`, P3'; issue #14 has no
  failing log). New `lane_state::platform::diag::start_readings(pid)`: on Linux, the `/proc/<pid>/stat` start tick
  (boot-relative, so a stepped clock cannot move it), the `btime` `/proc/stat` reports now, and the epoch start they
  give together; off Linux it says it is unavailable. It is appended to the message when a kill is refused because
  the pid's identity no longer matches: `agentlife down` (`DownError::IdentityChanged`), and `lane-restart` restart
  and `stop` (`action failed: ... kill refused: ... (start readings: ...)`). A later clock step then shows in the
  ledger as `proc_start_ticks` stable while `btime` moved. The token redesign (old P3) stays out unless a log shows
  that.

## 0.14.28

- **`lane-restart host` on unix** (`docs/PORT-LINUX-PLAN.md`, slice P4). No change on Windows.
  - A raw-mode guard on the host's stdin (`rustix::termios`): a real tty goes raw (no line buffering or echo, so
    the terminal's cursor-position reply reaches the child) and its original mode is restored on every exit path,
    panic unwind included. A pipe, a file or a test's fake stdin is left alone. This is the unix counterpart of the
    Windows `ENABLE_VIRTUAL_TERMINAL_INPUT` fix.
  - `current_console_size()` reads the tty size (`TIOCGWINSZ`) instead of returning `None`, so the PTY is no longer
    always 80x25 on Linux and resize forwarding fires (the existing 500 ms poll; no SIGWINCH handler yet).
  - The 11 real-PTY host tests that were `cfg(windows)` now run on both OSes with an `sh -c` child on unix; three new
    tests exercise the guard and the size against a real pty. New dependency: `rustix` 1.1.5 (`termios`, `stdio`),
    unix only.

## 0.14.27

- **Linux port, slices P0 to P2** (`docs/PORT-LINUX-PLAN.md`, merged in #78 without a bump; PM-allocated number).
  **No behaviour change on Windows**: every Windows value is the literal it was.
  - **P0, fixed directories per OS.** New `lane_state::platform` (`state_dir`, `agentlife_home`, `hooks_dir`,
    `portfolio_root`, with fallible `try_*` forms and a testable `Env`). Off Windows they resolve under
    `XDG_STATE_HOME` (else `~/.local/state`): `lane-state/`, `agentlife/`; hooks under `~/.local/lib/agentlife/hooks`;
    portfolio root `~/Projects`. Before, off Windows `C:/Projects/.lane-state` was a *relative* directory created under
    the cwd. `lane_restart::state_dir()` and the two other copies in `host.rs` now use it; `Config::resolve`
    re-resolves `portfolio_root` and `lane_state_dir` for this OS (`Config::default()` stays the Windows layout);
    `Home::resolve`, `doctor` (`doctor::hook_exe()`), `worktrees --stale` and `install` use it too. The agentlife
    home is a sibling of the state directory, not inside it (a small change from the plan's wording).
  - **P1, naming.** `windows-sys` moves under `[target.'cfg(windows)'.dependencies]`; `install` names the installed
    file `lane-restart` (and `.bak`) off Windows. User-facing `wt.exe` text is left as is: it is accurate until a
    Linux launcher exists (P6).
  - **P2, one set of process names.** New `lane_state::platform::names` (`image_base`, `is_claude`, `is_shell`,
    `SHELLS`) replaces five private copies. **Behaviour change off Windows only:** `zsh`, `fish`, `dash` and `ksh`
    are accepted as shells above `claude` (a zsh user had every hook refused with `UnexpectedAncestor`), and count as
    "a live shell" below it. What Claude Code's process is called on Linux is still unmeasured, so `is_claude`
    accepts exactly `claude` / `claude.exe`.
  - Not changed, on purpose: `tab_close` shell and terminal lists (destructive, Windows-only until P10), `hook.rs`
    `TERMINALS` (P10), `pin-plan --root` default (a standalone crate with no dependency on `lane-state`).

## 0.14.26

- Double-launch guard (PM task 2026-10-14; the UniSQL case: a lane did `--self` at 09:03, the PM ran `start --role
  unisql` at 09:11 while the first host and claude were alive but stuck at a startup dialog, and no state file named
  either). `lane-restart start` and the restart / `--self` path now REFUSE while the process table holds a
  `lane-restart host --role <r>` or a claude whose launch arguments carry `--name <r>` (or the spec's own name),
  even when the state file says crashed, stale or absent; the pids are printed. A restart ignores only its own
  session and that session's host. An unreadable process table also refuses. `status` marks such a role
  `duplicate-risk: host pid N, claude pid M` (`duplicate_risk` in `--json`, absent for a normal row) and clears its
  `startable`. There is no override flag: close the stuck session, then retry. `lane_state::facts::ProcEntry` gains
  `cmd` (the full command line). The normal restart path is unchanged.

## 0.14.25

- docs/CI only (PM-allocated, portfolio hygiene from the CodeRipper triage 2026-10-14): `.github/CODEOWNERS`
  (`* @ciresnave`, WSP-001) and `docs/GLOSSARY.md` (DOC-009). No code change.

## 0.14.24

- `agentlife worktrees --stale [--json] [--root <dir> | --repo <path>...]` (PM task 2026-10-14, ROADMAP slice 3
  row (a)4): which registered worktrees belong to a merged branch, by the `CLAUDE.md` section 3/4 predicate: a MERGED
  PR whose head is the worktree's own HEAD, no open PR, `git ls-remote --heads origin <branch>` empty, and a clean
  tree. It prints the `git worktree remove` lines for the stale ones and **never removes anything**. Uncommitted
  files are `stale-dirty` (ask first), a branch reused after its merge is `merged-then-diverged`, a failed lookup is
  `unknown`; none of those is ever listed as stale. Worktrees come from `git worktree list --porcelain` per repo
  (main worktrees excluded); repos are the `--repo` paths, else the children of `--root` (default `C:/Projects`)
  that have a `.git` directory. Needs `git` and `gh`.

## 0.14.23

- `lane-restart status --peers` (PM ruling 2026-10-14, ROADMAP slice 3 row (a)3; `docs/PROPOSAL-STATUS-PEERS-JOIN.md`):
  per role, the claude-peers sessions whose MCP helper's **parent process** is the role's live `claude` (never joined
  by cwd, never by peer id), then the peers no role's live `claude` owns, with the cwd. `--json` gains `peers` per
  role, `peers_unmatched` and `peers_error`, all absent without the flag. A broker that cannot be read is
  `"unknown"` for every role, never an empty list. A peer's `summary` is printed (one line, control characters
  dropped, cut at 100 characters) only under `--peers`. Read-only: it sends nothing. `notify::Peer` gains
  `pid`, `summary` and `last_seen` (all defaulted) and `notify::list_all`; the notify send path is unchanged.

## 0.14.22

- docs only: `docs/PROPOSAL-STATUS-PEERS-JOIN.md`, the proposal for `lane-restart status --peers` (ROADMAP slice 3
  (a)3). No code change.

## 0.14.21

- `lane-restart install --from <exe> [--dry-run]` (PM only, even as a dry run; PM ruling 2026-10-14, ROADMAP slice 3
  row (a)2): installing a new `lane-restart.exe` was a hand ritual that left `.claude-hooks` with 13 `lane-restart*`
  files and a `lane-restart.sha256` that no longer described the exe. The candidate must run `--version` (first line
  `lane-restart x.y.z`) and `status` (exit 0) before anything changes. The installed exe is then renamed to the one
  `lane-restart.exe.bak` (an earlier `.bak` is replaced, so there is only ever one), the candidate is copied in and
  read back byte for byte, and `lane-restart.sha256` is rewritten (`<hex> *lane-restart.exe`) and read back. A
  failure after the rename puts the old exe back and says whether that worked. A ledger row of kind `install` is
  written for every attempt, including a refused non-PM caller. The directory is fixed
  (`C:/Projects/.claude-hooks`), like the state directory. It does not delete the older `.prev`/`.old*` files: those
  are the PM's to clear.

## 0.14.20

- `lane-restart --self` needs no `--role` (PM ruling 2026-10-14): the documented bare form in `CLAUDE.md` and
  `CIRESNAVE-EXPECTATIONS.md` 2.3b exited 1 with `--role <name> is required`. The role is `LANE_ROLE`, else the one
  role whose lane state records the current directory (case and separator insensitive); several matches are
  narrowed by the caller's claude pid, and if that does not leave exactly one the command refuses and names the
  candidates. An explicit `--role` is used as given, and every existing check on `--self` (the state file's pid
  must be the caller's claude) still runs on the result. Without `--self` the role is still required.

## 0.14.19

- docs only: `docs/ROADMAP.md` slice 3 (what the PM and lanes still do by hand around restart/restore/status, and
  where OverMind-split steps 6 and 7 stand, measured at OverMind `ca9e208` and consent `62b1788`). No code change.

## 0.14.18

- `status --quiet-over <secs>` (opt-in; no default, nothing enforced): marks each **live** role whose last hook
  write is older than `<secs>` as `QUIET>Ns` in text, and sets `activity.quiet_over` (and the report's
  `quiet_over_secs`) in `--json`. Without the flag the output is byte-for-byte what 0.14.17 printed. The PM's
  recommended value is **120**, a recommendation and not a default: a lane inside one long tool call is also
  quiet, so the mark is a prompt to look, not a stall verdict.

## 0.14.17

- `status` and `specs import` label a role whose recorded cwd is inside another role's cwd: `status` text
  `nested-in=<role>` and `nested_in` in JSON; an import row says `nested in <role>`. Report only: it changes
  neither `startable` nor what import writes, because a worktree under its repo is a legitimate nested lane.
  Why: a session that `cd`-ed into a sub-directory records the leaf name as its role (nine such roles on
  2026-10-14). Comparison is case-insensitive, `/` and `\` alike; equal cwds are not nesting.

## 0.14.16

- `status`: a role that is not idle says why: `idle=false(busy+shells_never_asserted) quiet=NNNs` and
  `activity.idle_blockers` in JSON (PM ruling 2026-10-14: a lane that never asserted shell-free is not idle).
  `quiet_secs` is the age of the lane's last hook write; no threshold is applied, the number is the claim.
- `status`: HANDOFF size per role against its ceiling (`handoff`: path, bytes, ceiling, over; text
  `handoff=NB/CB [OVER]`, `handoff=none` when no cwd or no file). Read-only, one `stat` per role, the same file
  `assert-idle` lints.
- `ledger --by-lane`: acted and refused counts per target role over the rows the other filters keep.

## 0.14.15

- `status` and `status --json` carry each **live** role's recorded activity (`activity`: `busy`,
  `subagents_running`, `no_background_shells`, `updated_at`, `updated_by_event`, `idle`). A role whose
  process is not live has no `activity` key, so a lane killed mid-turn cannot read as busy. Additive: the
  schema number is unchanged.
- One named idle predicate, `LaneState::is_idle` (PM ruling 2026-10-14: not busy, no subagents, no background
  shells asserted). `status` prints it and the restart gate asserts it, so the two cannot disagree. The
  ruling's fourth term, "no unread TASK", is not recorded in any state file, so it is **not** part of
  `idle`; a caller that needs it must read it elsewhere.

## 0.14.14

- Docs only: `docs/ROADMAP.md` gains "Next slice 2" (what the PM's sweep still does by hand: activity fields in
  `status --json`, one named idle predicate, HANDOFF size per role, a staleness mark, a ledger summary) and the
  measured breakdown of the 30 roles with no launch spec (18 cwd missing, 9 sub-directory leaf names, 3
  worktree or repo roots) with proposals for retiring or importing them. No code.

## 0.14.13

- Docs only: `docs/ROADMAP.md` slice item 4 is now a measurement item with its first measurement (this repo at
  `2ca6368`: 118 tracked files, 79 `.rs`, no `.py`/`.sh`/`.ts`/`.js`/`.ps1`) and the PM's ruling (2026-10-14
  11:48Z) on the open question: `tools/*.py` and `probe/` stay in OverMind, nothing is assigned here. No code.

## 0.14.12

- **`lane-restart assert-idle` warns when the HANDOFF is over its ceiling** (ROADMAP slice item 3, PM ruling
  2026-10-14: warn only, because refusing could block a mandatory restart). The ceiling is
  `CIRESNAVE-EXPECTATIONS.md` section 2.3c step 5: **8 KB for a lane's HANDOFF, 20 KB for the PM's**, measured in
  bytes (`wc -c`), "KB" read as 1024 bytes. The warning names the file, its size and the ceiling, goes to stderr
  and leaves the exit code alone. A missing HANDOFF is silent here (`stop` already refuses that).


## 0.14.11

- **`lane-restart status` says which roles still have no complete launch spec, and why** (ROADMAP slice item 5).
  After the human rows: `launch specs: N of M role(s) have a complete one; without:` and one line per reason with
  the roles under it: `launch spec invalid: ...`, `no launch spec; importable with specs import`, `no launch
  spec; cwd missing (...recreate the directory, or specs retire)`, `no launch spec; the state records no
  launch_args (not importable)`, `no lane state and no launch spec`. In `--json` the same is `coverage:
  {total, complete, gaps: [{why, roles}]}` (additive; `schema` stays 1). Every incomplete role is in exactly one
  gap. The reasons mirror what `specs import` checks (launch_args, cwd), read without writing anything.


## 0.14.10

- **`lane-restart ledger`** (read-only; ROADMAP slice item 2): prints `restart.log` oldest first, filtered by
  `--role`, `--kind`, `--since <RFC 3339|30m|2h|1d>`, `--acted`/`--refused`, `--last N`; `--json` prints the rows
  as JSON lines. A line that is not an entry is counted and named in the footer, never skipped silently; a line
  written before `kind` existed reads as a restart; unknown keys are ignored. It writes nothing (a missing log is
  an empty ledger and is not created). Answers "who restarted whom, and what was refused" without reading the
  file by hand.

## 0.14.9

- **`lane-restart status --json` carries each role's `model` and the disk floor** (ROADMAP slice item 1). `model`
  is what the launch spec records (`null` with no readable spec; Opus shown as recorded). `disk` is
  `{mount, free_bytes, floor_bytes, below_floor, unknown}` for the state volume; it was a stderr line before, and
  the stderr line stays. Additive: `schema` stays 1 and every existing field is unchanged.
  (The ROADMAP's earlier claim that `status` was human text only was wrong; `--json` has existed since 0.12.10.)


## 0.14.8

- **`lane-restart specs retire --role R [--role R]... [--dry-run]`** (PM only; PM-approved 2026-10-14). For a role
  whose recorded `cwd` is not a directory and whose recorded process is not live, **moves** its state file (and
  launch spec, if any) to `<state dir>/retired/<file>.<UTC stamp>`: never deletes, never overwrites, reads the
  move back, writes a ledger row. Role `pm`, a role with a directory (resume it with `start`) and a role with a
  live process are refused with the reason. Additive subcommand: proposed 0.14.x, not breaking.

## 0.14.7

- **`lane-restart specs import` reports unmistakably and groups what it refuses** (PM-approved 2026-10-14, ROADMAP
  "specs import: cwd-missing and Crashed roles", #57). The first and last lines say whether anything was written
  (`DRY RUN - nothing written` / `WROTE n spec(s)`). Roles refused for the same reason, notably `cwd missing`,
  share one line with a count and their names instead of one row each; a group of one keeps its full row, and
  `--verbose` restores one row per role. No role is dropped from the report, and what is written is unchanged.

## 0.14.6

- Docs only: `docs/ROADMAP.md` gains a proposed next slice (status `--json`, a ledger reader, a HANDOFF lint,
  specs coverage, the non-Rust pieces of the OverMind split) and the PM-approved `specs import` rulings
  (group `cwd missing` rows, `specs retire` PM-only, resume Crashed roles with `start`, first/last-line banner).

## 0.14.5

- **`pin-plan --target current|latest`** (with `--emit-patch`; default `current`, unchanged). `latest` pins a
  **tag** ref to the commit of the action's latest release tag (comment = that tag) instead of the commit the old
  ref names, which is how a node20 action reaches its node24 release. A **branch** ref is kept at the SHA it
  names now in either mode: a branch such as `dtolnay/rust-toolchain@stable` selects behaviour (the toolchain)
  that a release tag does not carry, and so is every ref of `dtolnay/rust-toolchain` (`@1.85.0` is a toolchain
  selector too; the `v1` release installs none). `DIR/ACTIONS.md` lists every distinct action with its runtime now (per ref)
  and at the latest release (`runs.using` at that commit), marks a major jump, and puts the actions whose
  latest release still declares node20 or older ("no node24 release yet") and those with no release first.

## 0.14.4

- **`pin-plan --emit-patch DIR`**: one `git apply`-able unified diff per repo (`DIR/<repo>.patch`) that pins each
  mutable `uses:` to the commit SHA its ref names now, the old ref kept as a comment (`@<sha> # v4`; an existing
  comment follows, CRLF kept). It writes only into `DIR`, refuses a `DIR` inside any planned repo, needs the
  network, and opens no PR; unresolvable refs are counted, not patched.
- **Dogfood test** (`crates/pin-plan/tests/own_workflows.rs`): this repo's workflow files, read from the index,
  hold 0 mutable refs and every pin carries its tag comment. `ci.yml` was already pinned (0.12.4, #36) and each
  SHA still equals what its commented ref names (read 2026-10-14); no workflow file changes here.

## 0.14.3

- **`pin-plan`: the SUP-008 read-only pin planner** (new workspace crate `crates/pin-plan`, not published). For
  every repo under `--root` (default `C:/Projects`) it prints one table per repo of each `uses:` that names a
  mutable tag or branch, with two SHAs and the runtime: the **commit the current ref names today** (pinning to
  it changes no behaviour; for a branch such as `dtolnay/rust-toolchain@stable` it is the only faithful pin), the
  **latest release** (tag and commit SHA; the highest plain-semver tag when the repo has no release; annotated
  tags dereferenced to the commit), and the **Node runtime** the action declares at each (`node20 -> node24`),
  flagging a current `node20` or older. It **writes nothing**: no file, no ref, no PR.
- Files are enumerated with `git ls-files` (never a disk walk) and their text is read from `origin/main`
  (`HEAD` if there is none), the ref printed per repo; a file in the index but not at that ref is named, not
  read. A child whose `.git` is a file (a linked worktree) is listed as skipped, so a repo is not planned twice.
  `uses:` lines inside `run: |` / `script: >` blocks are not read as references.
- Each distinct action is looked up once with `gh api`, however many files use it. `--no-network` lists the
  mutable refs without release data; `--all` also lists already pinned references; `--repo NAME` limits it.
  Anything that could not be resolved is printed as `UNRESOLVED:` with the reason and counted in the totals,
  never dropped.
- **Run for real** (2026-10-14, repos at their `origin/main` as fetched by each lane, `gh` as `ciresnave-bot`,
  206 s): 32 repos read (27 linked worktrees skipped), 51 files, 455 `uses:` references: 59 pinned, **393
  mutable** (313 tag, 80 branch) in 22 repos across 32 action repos; 1 unresolved (`NVIDIA/blossom-action@main`
  has no tags); 213 on node20 or older today (100 are `actions/checkout@v4`). This is a different population
  from CodeRipper's 235 pins in 18 repos: this counts every mutable reference in every repo here.
  The pure parts (classification, scanning, runtime and tag choice) are unit-tested.
## 0.14.2

- **Disk floor: nothing is launched while `C:` has less than 20 GB free** (PM task, incident 2026-10-14 04:45Z:
  `C:` hit 4 GB and builds failed in six lanes). New `lane_restart::disk` (`FLOOR_BYTES` = 20 GiB; the volume is
  the one holding the lane state directory, picked as the longest mount that is a path prefix, case and slash
  insensitive). It refuses, with exit 1 and the volume, free and floor named, in: `lane-restart start`
  (also `--dry-run`, which reports what would be refused), `lane-restart --role R --self|--yes` (checked
  **before** the kill, so a refusal never leaves a lane dead and not relaunched), `agentlife restore` and
  `agentlife pending approve` (checked **before** anyone is asked, so an approval is not spent on a refused
  run; `restore::preflight` repeats it as a fatal `disk floor` line at execution time). `restore --dry-run` is
  unaffected. `lane-restart status` prints a `C:\ free: N GB (floor 20.0 GB)` line first (stderr under `--json`,
  so the JSON on stdout keeps its shape).
- **An unreadable probe is a warning, not a refusal**: if no mount contains the state directory the launch goes
  ahead and says it did not check, so a broken probe cannot stop every lane restarting. Say so if you disagree.
- **Debug builds only** honour `LANE_DISK_FLOOR_BYTES` (tests set `0`) and `LANE_DISK_PROBE_PATH` (the path whose
  volume is measured, so Linux CI, where `C:/Projects/.lane-state` is on no mount, still exercises the refusal);
  a release build ignores both, so a lane cannot lower the floor.
- Not exercised for real: the refusal on this machine's actual `C:` (it has 130 GB free), and `lane-restart`'s
  start and restart paths end to end; those are covered by the pure `check`/`volume_for` tests, the restore
  preflight test and the `agentlife restore` e2e.

## 0.14.1

- **`lane-restart host` relays the child's last output instead of leaving it in the channel** (the quirk noted
  in 0.12.12 / #44: "host.rs main loop breaks on child exit without draining rx"). After the main loop stops and
  the ConPTY is closed, the reader can still deliver a final chunk (a ConPTY may flush its last frame only on
  close); it was sent into a channel nobody read any more. `host::drain_tail` now relays everything the reader
  sends until it ends or `READER_END_TIMEOUT` passes, and replaces the old "wait for the reader to end" poll.
  A write error on the outer side stops the relay without hanging the teardown.
- **Not reproduced end to end:** a real `cmd /c "echo ... & <nul set /p =TAIL"` child never lost its tail on this
  box (15 runs before the change, 5 per run after), so the new real-child test
  (`the_childs_final_output_reaches_the_outer_side_before_the_host_returns`) is a regression guard, not the
  proof. The proof is `drain_tail_relays_what_the_reader_sent_after_the_loop_stopped` (queued chunks, a late chunk,
  and a reader that never ends), which fails when the relay is removed.

## 0.14.0

- **`restore` launches a lane from its launch spec when it has a complete one; the registry record is the flagged
  fallback** (the PM's ruling "A", 2026-10-14; RESTART-TOOL-DESIGN.md 14, ROADMAP Next 4). A lane's
  `<role>.launch.json` (written by `lane-restart`, read through `lane_restart::spec`, used only when
  `SpecFile::check` passes) is turned into a recorded-style argv and given to the **same** rebuild as a
  registry record: the same allowlist, the explicit Sonnet/Haiku model pin (Opus is replaced, flagged
  `model-pinned:`), the bypass-is-PM-only refusal, the `;`/control-character refusal, and the portfolio-root and
  exists checks on the spec's directory. So `restore` and `lane-restart start` describe one launch, and a lane
  is no longer "not startable" for want of recorded arguments when it has a spec.
- **`plan::Entry.source`** (`spec` or `registry`) says which one a launch was rebuilt from. It is part of the plan
  hash, printed as `launch from:` in the plan text, and the approval summary adds a section naming every lane
  started from the registry. The role is the record's `LANE_ROLE`, else its launch directory's leaf.
- **Breaking** (second number, pre-1.0): the plan hash changes for every plan, so a frozen or pending plan built
  by 0.13.x no longer verifies and is re-planned, never approved as is. `plan::Inputs` has a new `specs` field.
- No spec is written or changed by `restore`; no live start was run.

## 0.13.1

- **A restore's report names every wanted agent it did not put in a batch, with why** (RESTORE-GAP-ANALYSIS 5b).
  `Report.unstarted` (and a `NOT IN ANY BATCH (n)` section of the text) lists agents the plan held (`held:max_running`,
  `held:memory`) or excluded (`excluded:Running`, `Unverifiable`, `DuplicateAlive`, `NoLaunchArgs`, `CwdMissing`,
  `CwdOutsideRoot`, `BypassNotPm`, `UnsafeArgument`), so a restore can no longer finish clean with a lane missing
  because it looked alive. `NotSelected` and `NotWanted` are the person's own choices and are not listed. Older report
  files still read (`#[serde(default)]`). Additive.
- `twelve_real_stand_ins_are_paced_...` now prints `held` and `running_now` as well as `excluded` when its entry count
  is wrong, so the known flake names its cause.

## 0.13.0

- **`agentlife park|stop` of a RUNNING lane now keeps `lane-restart stop`'s invariant: a lane is stopped only
  if it can be started again** (the PM's task of 2026-10-13: lane-stop and lane-start must keep every lane
  resumable). The lane's `<role>.launch.json` must exist and pass `lane_restart::spec::SpecFile::check`
  (complete, an explicit non-Opus model) twice: before the lane is asked to wrap up, and again just before
  the intent is recorded (the wait can be long). Without one nothing is asked, recorded or ended, and the
  refusal names `lane-restart specs import --role <role>`. After the process is gone the spec is marked
  `suspended` (best effort: a failure is journalled in `stopped` as `spec_error` and leaves the earlier
  complete spec, so the lane stays startable). Dry runs refuse too, so they cannot promise a stop that
  would be refused. **Breaking**: a `park|stop` that used to proceed on a lane with no spec is refused.
  A person who wants the old behaviour has no flag for it, on purpose.
- The role is the lane's self-claimed `LANE_ROLE`, else the leaf of its launch directory (the fallback the
  state file uses); a record with neither is refused.
- `agentlife` now depends on `lane-restart` (published, 0.12.16 on crates.io when read; by version plus
  workspace path, as `lane-state` is). This is what 0.12.15 said was missing.
- `docs/ROADMAP.md`: the priority-ordered list of what is built, what is unblocked and what waits on whom.
- Nothing is wired to a logon task and no live start/stop was run; tests use stand-in processes only.

## 0.12.16

- **The approval prompt's fourth thing: why (board 173, CireSnave 2026-10-12: *"four things, all prompts"*).**
  A restore's `Request.reason` is now `pending::restore_why`: the requester's words (cleaned, at most 60
  characters), `N lanes: <titles>`, and `plan <hash12>`, built from the same frozen plan as the hash, capped at
  200 characters with control and bidi characters stripped. It changes whenever the plan changes. The Hello
  channel shows it as `Reason given:` once `user-request` ships that line (OverMind); the wire field is the
  existing `Request.reason`. The stored pending record keeps the requester's own text. Supersedes the "three
  things" of decisions 134/150 and the logon-task caveat in `docs/CONSENT.md`.
- Nothing is wired to a logon task and no live start/stop was run.

## 0.12.15

- **PR 4 of RESTART-TOOL-DESIGN.md 14.13, the PM's option C: documentation only.** `agentlife park|stop`'s help
  and `src/down.rs`'s module docs now say that it ends the process without writing the lane's launch spec, so it
  does not keep `lane-restart stop`'s rule that a lane is suspended only if it can be started again, and that
  the PM stops a running lane with `lane-restart stop`. No behaviour changed.
- **Not done, and why:** refusing `park|stop`'s kill when no complete spec exists needs `lane_restart::spec`; the
  root crate depends on `lane-state` only, and `restore` launches from the registry, not the spec. A person-
  caller path for `lane-restart stop|start` was not specified (14.8: the PM session's alone), so agentlife does
  not call them.
- `tools/launch-lane.ps1` (the PM's) is named only in prose here (CHANGELOG, RESTART-TOOL-DESIGN.md,
  docs/RESTORE-GAP-ANALYSIS.md); no code, script or build step in this repository invokes it.

## 0.12.14

- **Restarting another lane is the PM session's alone, as `stop` is** (the PM's ruling of 2026-10-11, RESTART-TOOL-
  DESIGN.md 14.7 / 14.8). `lane-restart --role R` without `--self` is refused unless the caller's `claude`
  session is the one `pm`'s state file records (pid and start time; `LANE_ROLE` is not consulted), and the
  refusal is logged and happens before anything about the target is read, a dry run included. `--self` is
  unchanged. Before this, a restart of another lane was labelled `pm` in `restart.log` whoever ran it; all 475
  lines in `restart.log` at 2026-10-11 20:25Z carry `self` (453) or `pm` (22), so the log cannot show whether any
  `pm` line was a non-PM caller (the label was never checked), only that no other role was ever recorded.
  Breaking for anything that restarts another lane from outside the PM session, such as a person at a plain
  terminal, which has no `claude` ancestor to verify.
- `lane_stop::require_pm_for_other` is the one check `stop` and the restart share.

## 0.12.13

- **`lane-restart stop --role R --reason <text> [--self] [--dry-run] [--yes]`** (RESTART-TOOL-DESIGN.md 14.3,
  PR 3). Suspends a lane in a fixed order: every check, then the complete launch spec written durably and read
  back (`state: stopping`), then the verified kill, then the spec marked `suspended`. A lane is stopped only if
  it can be started again, so a spec that cannot be written leaves the process untouched. Another lane's stop is
  **PM only, by process** (the same ancestry check as `start`), needs the lane to be idle, and is a dry run
  without `--yes`; `--self` stops the calling lane. A HANDOFF is required, with no override: it must exist, be
  newer than the session being stopped, and (for another lane) not newer than the lane's idle assertion. Role
  `pm` is refused, because `start` refuses it and a suspended PM would have no way back. A lane on Opus (or an
  unknown model) is suspended with its model replaced by `sonnet`, and the ledger says `model-pinned:<was>`.
  Exit codes: 0 stopped and suspended, 1 refused or failed, 4 stopped but the `suspended` mark could not be
  written (the earlier spec is complete, so the lane stays startable).
- **A restart now launches from the spec it just wrote**, read back by the store, not from the state file it was
  derived from (14.7), and prepares that launch before the kill. A launch flag the spec's allowlist drops is
  therefore no longer carried into a restarted session.
- **`restart.log` `requested_by` is the verified caller** for a restart of another lane: the role whose `claude`
  session ran the command, or `unverified`, where it used to be the label `pm` whenever `--self` was absent.
  `caller_role` is set alongside it. A restart of another lane is not refused on it: the idle checks and `--yes`
  are unchanged.
- New public API: `lane_restart::lane_stop::{plan_stop, build_stop_plan, execute_stop, check_handoff,
  StopRequest, StopPlan, StopRefusal, StopError, StopDone}`; `spec::find_handoff` is public.
- Not in this change: PR 4 (agentlife's `park`/`stop`/`restore` consuming these, retiring `src/down.rs`'s kill
  and `tools/launch-lane.ps1`).

## 0.12.12

- **`lane-restart host` no longer abandons its helper threads.** The PTY reader sat blocked in `ReadFile` for the
  rest of the process and the resize thread, which owns the ConPTY master, never ended at all, so the pseudo
  console was never closed. The resize thread now stops when the child has exited; dropping the master closes
  the ConPTY and ends the reader, which the host waits for (3 s bound). `HostOutcome` gains
  `abandoned_threads`: the helpers still running at return, by name (a blocked outer stdin read cannot be
  cancelled through a generic `Read` and is reported as `outer-input`). Behaviour on the wire is unchanged.

## 0.12.11

- **`lane-restart start --role R --reason <text> [--model sonnet|haiku] [--dry-run]`**
  (RESTART-TOOL-DESIGN.md 14.5, PR 2). Starts a lane that is not running, from its launch spec, and writes the
  spec back as `running` once the session is confirmed. **PM only, by process**: the caller's `claude`
  ancestor must be the pid and start time recorded by `pm`'s state file (`LANE_ROLE` is never consulted).
  `--reason` is required (<= 200 characters, no control characters) and goes to the ledger, not the prompt.
  The model is `sonnet` or `haiku`; an Opus request is refused, a spec whose model is Opus, unknown or unset
  is launched on `sonnet` and the ledger says `model-pinned:<was>`, and `LANE_RESTART_ALLOW_OPUS` is not read.
  The permission mode is always `auto`; a start of role `pm` is refused and reported. The dead session's own
  state file is never mistaken for the new session coming up.
- **`lane-restart specs import [--role R] [--dry-run]`** (14.9, PM only): builds `<role>.launch.json` from a
  lane's state file for each role with no spec, labelled `written_by: "import"`, only when the spec is
  complete. The rest are listed with the reason; an existing spec is never overwritten and no state file is
  edited. This is what makes a lane that crashed before it ever launched under a spec-writing build (baracuda,
  2026-10-11) startable.
- `restart.log` lines gain `kind`, `caller_role`, `model` and `reason`, each omitted when unset, so existing
  lines and readers are unaffected. Restart-path lines now carry `kind: "restart"`.
- New public API: `lane_restart::start`, `lane_restart::spec_import`, `spec::pin_model`,
  `SpecFile::pinned`, `SpecState::Crashed`, `log::Entry::{kind, caller_role, model, reason}`.
- Not in this change (PR 3 onward): `lane-stop`, the `lane-restart` wrapper over stop + start, and the
  reader-thread fix in `host.rs`.

## 0.12.10

- **A restart writes the lane's launch spec before it kills anything** (RESTART-TOOL-DESIGN.md 14, PR 1).
  `C:/Projects/.lane-state/<role>.launch.json`: an allowlist serialisation of how the lane is launched
  (never the raw argv; inline-JSON `--mcp-config` / `--settings` are refused, not stored), written to a temp
  file, `sync_all`'d, renamed and read back. `kill_and_relaunch` refuses with `SpecNotWritten` when it
  cannot, and marks the spec `running` after a confirmed start, so a lane that later ends has a launch path.
  Invariant: a lane may be stopped only if it can be started again.
- **`lane-restart status [--json]`**: read-only; each role `running` / `suspended` / `crashed` /
  `never_run` / `unknown`, whether its spec is complete, whether it is startable. Liveness is the process
  table's (pid and start time), never a file's age.
- The `*.launch.json` files are skipped by `lane_state_writer::all_states`, `relaunch::models_report` and
  agentlife's `import::read_states` (they are not lane states).
- New public API: `lane_restart::spec`, `relaunch::kill_and_relaunch_persisting`,
  `RelaunchError::SpecNotWritten`. `kill_and_relaunch` and `kill_and_relaunch_with` keep their signatures.

## 0.12.9

- **Design: `RESTART-TOOL-DESIGN.md` section 14**, `lane-stop` / `lane-start` with `lane-restart` as the
  wrapper over them (PM task, CireSnave 2026-10-11). Proposal only: no code, nothing published. Acked by
  the PM 2026-10-11; the code PRs follow its section 14.13.

## 0.12.8

- **`persistant` 0.4.1 -> 0.4.4** (latest on crates.io; standing dependency rule). No code change.

## 0.12.7

- **CI: `actions/checkout` re-pinned to the current major** (v7.0.1, full SHA read from upstream). The
  other two pins (`dtolnay/rust-toolchain` stable, `cargo-deny-action` v2.1.1) were already the newest.
  `docs/PRE-PUBLISH.md` now records who owns `lane-state` on crates.io.

## 0.12.6

- **`docs/PRE-PUBLISH.md`**: the checklist for the unpublished crates (`lane-state`, `lane-restart`,
  `agentlife`): what must be true, the `cargo package` evidence, dependency order, version drift, and what
  only CireSnave decides. Nothing is published.

## 0.12.5

- **`agentlife doctor [--exe <path>]`** (R16, R17): read-only. Reports the installed `lane-restart` host
  (the configured `host_program`, resolved as a task would) and the `agentlife.exe` at the hook path
  (`C:/Projects/.claude-hooks/agentlife.exe`) with the version each reports against this build's, as OK,
  MISMATCH, MISSING or UNREADABLE; exits non-zero unless both are OK; installs nothing.

## 0.12.4

- **CI hardening.** A `deny` job (`cargo deny check advisories licenses bans sources`, `deny.toml`: a licence
  allow list read from `cargo deny list`, crates.io as the only source, wildcard requirements denied), and
  every action pinned to a full commit SHA read from its upstream repository.

## 0.12.3

- **The Hello prompt names who asked (#33).** `Asking` now carries the requester stored with the pending
  record, and the dialog shows that, not this process's: after a reboot the person saw the new pid while the
  grant kept the old one. `HelloPrompt::new()` no longer takes a requester.

## 0.12.2

- **`agentlife restore` runs.** Without `--dry-run` it freezes the plan, prints the agent list, asks the
  person (Windows Hello), and only if approved spends the one-use approval and starts the plan; the report
  goes to `<home>/reports`. New `agentlife::run` owns the order for `restore`, `pending approve` and
  `pending --prompt` (the last two run the plan at once on approval).
- **A lane cannot start agents:** an agent or unclear caller is refused (R10) before anything is stored,
  shown or asked. A person and the logon task pass.
- **The plan that runs is the plan that was approved:** it is rebuilt after the answer and before the
  spend; a different hash spends nothing and starts nothing.
- **A caveat, in `docs/CONSENT.md`:** the Hello text names only the plan hash, so a logon-task restore shows
  the person no agent list at the moment of approval.

## 0.12.1

- **The real consent backend.** `consent::installed()` returns `consent::real::UserRequestBackend`, over
  `user-request` 0.11.1 from crates.io (new dependency; it needs rust 1.95, which the workspace already
  does). It asks as agentlife, **not a registered lane** (role `agentlife`, empty session, own pid and start
  time), in the one store every user of `user-request` shares (`locate::dir()`, `head_copy()`, DPAPI),
  opened per call and dropped before a prompt is shown or a restore runs.
- `agentlife pending discard` now withdraws the request from that store. Nothing else a person sees
  changed: `pending approve` still says the prompt is not wired, and `restore` without `--dry-run` still
  refuses.
- **Fake corrected.** `RestorePlan` is `Scope::AnyRequester` in the real store (the plan hash is the
  binding), so the fake no longer narrows an approval by the requester's role, and the test that said
  another role "cannot spend" it now says the plan, not the spender, is what matches. Behaviour of
  `pending::spend_approval` against the real store is unchanged; only the fake's claim was wrong.
- New `consent::real::HelloPrompt` (`Prompt` over `user-request`'s Windows Hello channel). A channel
  `Refused` is `Unavailable`, which leaves the request pending. Not yet called by a command.
- Off Windows every consent call fails closed (the crate's DPAPI refuses), so nothing can be approved.

## 0.12.0

- **Breaking (library API):** the `Consent` trait takes the shape of `user-request` 0.11.1's store
  (RESTORE-GAP-ANALYSIS section 2, PR 3a). `spend_one_use(&mut self, kind, subject, &Requester)`
  returns `Result<String, String>`, the id spent; `Err` means nothing was spent and the restore must
  not run. A new `approved_at(kind, subject, &Requester)` reads when the approval was given, so
  freshness is still judged before the spend. `consent::Spent` and `consent::SpendError` are gone; a new
  `consent::Requester` carries who asks, supplied by the caller.
- `pending::spend_approval` takes a `&Requester`. A restore request's subject is now exactly
  `plan <64 lowercase hex>` (`consent::restore_plan_subject`, `parse_restore_plan_subject`), as the
  real crate requires; it used to be `restore N agents` (the count is still in the summary).
- The fake enforces the same: it refuses a restore-plan subject that is not `plan <hash>` or names
  another plan than the bound hash. (It also said the fake finds an approval by requester role; that
  was wrong for `RestorePlan`, a `Scope::AnyRequester` kind, and was retracted in 0.12.1: the plan hash
  is the binding, not who spends.)
- No real backend yet: `consent::installed()` still reports that none is installed, no dependency was
  added, and nothing a person sees or approves changed.

## 0.11.5

- New `agentlife import-lane-state [--write] [--json] [--since 48h] [--park a,b]`: seeds the registry
  from `.lane-state/<role>.json` (read only) so the first restore after a reboot does not have to
  wait for the hooks to fill it (RESTORE-GAP-ANALYSIS R3, R11, R12, R18). A dry run unless `--write`:
  it prints what it would write and what it skipped, and why.
  - Imported: files written within `--since` whose directory exists under the portfolio root and
    that recorded launch arguments; one record per name and directory (the newest file wins).
  - Skipped, each with its reason: too old, outside the root, missing directory, no launch
    arguments, test fixtures (`*restarttest*`), a name already in the registry, and files that are
    not lane states (`model-policy.json`).
  - The recorded `permission_mode` is carried as it was (so an `auto` lane comes back as `auto`);
    nothing is raised, and `restore` still refuses `bypassPermissions` for anyone but the PM.
  - The file's own session (pid and start time) is recorded, so a lane that is still running is
    seen as running, and one that died with the reboot is restored as a killed one.
  - `--park a,b` imports those agents as parked, so a restore leaves them down.
- `registry::Origin` gains `Imported` (`"imported"` in a record). A build older than 0.11.5 cannot
  read a record that carries it.

## 0.11.4

- A launched lane no longer inherits the spawner's `LANE_ROLE`. `lane-restart`'s role resolution
  lets `LANE_ROLE` win over the cwd leaf, so a lane started by a peer (the PM running
  `lane-restart --role x`, or `agentlife restore` from a lane's shell) used to write the
  spawner's role file instead of its own. `lane-restart`'s `spawn_launch` (both the `wt.exe` and
  the `conhost.exe` command) and agentlife's `RealSpawner` (via `TabLaunch.env_set`) now set
  `LANE_ROLE` to the launched role.

## 0.11.3

- `write_atomic` (used by the registry, the process index, pending restores, frozen plans and
  restore reports) now writes through `persistant` 0.4.1 (crates.io): its blocking `fs` store with
  a per-call scratch directory beside the target's directory, removed before the call returns, so
  an abandoned write cannot leave a temp file behind.
- Cost: each write starts persistant's worker thread and runtime. Measured at about 11 ms per
  write against about 4 ms for the previous temp-and-rename (release build, 1.5 KB files, 200
  writes per round, Windows). The most frequent caller, the registry, writes a few records per
  hook event, or about 20 in one fleet command, so no caller approaches one write per second.
- `is_temp_name` is kept only to skip `.<name>.tmp.<pid>.<n>` files the previous writer left
  beside their targets.
