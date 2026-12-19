# Lane user pool: one Unix user per lane, no root helper (plan, one page)

**Status: a plan for the PM to read first. Docs only: no code, no root helper, nothing built.** Tasked by pm-platform
2026-12-18; direction is board 179 B (per-lane Linux users inside bubblewrap, pilot lane commysdk) and CireSnave's
ruling as the PM quotes it (not seen by this lane): *"lets go with the pool. We can probably make the expansion command
runnable only by root since it will almost never need to be run since we're using a pool."* Measured facts (section 9)
come from a read-only look at distro `lane-spike` on 2026-12-18; **everything else is unmeasured** and labelled so.

## 1. The pool

Users `lane001` .. `laneNNN` (suggest uid 20001 up, clear of the human range 1000+ already used there), each with its
own group, a locked password, no sudo, shell `/bin/bash`, home `/home/laneNNN`. **Root creates them once, at install**,
from a root-owned list `/etc/agentlife/pool.d/` (the only definition of which slots exist). A **registry**
`/var/lib/agentlife/pool/registry.json` maps slot to role and state (`free`, `bound`, `retired`), is owned by the
lifecycle account (section 2), and can name only slots the root-owned list defines. A role keeps its slot (sticky), so a
uid is reused for another role only after a release (section 5).

## 2. The lifecycle account

One account, `lifecycle`: never root, never a lane, in no pool group, **no agent runs as it**. It starts, stops,
restarts and cleans lanes through narrow rules only:

* **Primary: systemd + polkit.** A template unit `lane@.service` with `User=%i` (PID 1 drops to the lane uid; no
  helper is involved). A polkit rule lets `lifecycle` (and nobody else) run `start`, `stop` and `restart` on units
  matching `lane@lane[0-9]{3}.service` and `lane-clean@lane[0-9]{3}.service`, nothing else.
* **Fallback if polkit proves unsuitable: sudoers**, one line per slot naming the exact full command to act *as* that
  lane user (`lifecycle ALL=(lane001) NOPASSWD: <exact argv>`), generated at pool creation, with no wildcards.
* **Not allowed: a setuid-root helper, or any helper that runs as root on the lifecycle account's request.**

This account is the crown jewel of the design: whoever drives it can start, stop and wipe every lane. So it runs **no
agent, no LLM and no model output**, reads no lane-written file as instructions, and takes requests **only** through
section 6's closed verbs.

## 3. Delete is cleanup run as the lane user

`lane-clean@.service` has `User=%i`: it stops the lane's cgroup (`KillMode=control-group`), then removes the user's own
files, so **no root is needed**. Only a root-owned path would need root, and none is meant to be in a lane's tree.

## 4. Pool expansion is root-only

Adding slots (`useradd`, a new `pool.d` entry, the per-slot sudoers lines if the fallback is used) is a command that
**root alone can run**. It is not reachable from the lifecycle account: that account cannot write `/etc/agentlife` or
`/etc/polkit-1`, and no Synapse verb maps to it. Expected frequency: almost never.

## 5. uid-reuse hazards, and the release step

A uid freed and handed to another role inherits anything that uid still owns. A release is complete only when all of
these are done and read back (`find / -xdev -user laneNNN` returns nothing; `pgrep -u laneNNN` returns nothing):

1. **Shared trees are group-owned** (setgid directory, umask 002, sticky bit), so the owner can delete its own files
   there without root. Nothing a lane writes should stay in a shared tree after release.
2. **Wipe** `/tmp`, `/var/tmp`, `/dev/shm`, SysV IPC, the home directory, `~/.cache`, user crontab and any `at` jobs,
   and any lingering `systemd --user` state.
3. **Rotate the credentials** of section 7.
4. **Worktrees.** A shared git worktree (`<name>-wt-<topic>`, as CLAUDE.md s3 uses) keeps the lane's uid on its files,
   so `find / -xdev -user laneNNN` would fail while one exists. Decision for this plan: **a lane's topic worktrees live
   in its own home** (`/home/laneNNN/wt/`), never in a shared tree; only the group-owned primary checkouts are shared
   (item 1). **Release requires**, before the read-back: every worktree of that lane removed (`git status --porcelain`
   first; uncommitted or unmerged work saved as a patch outside the home, or the release stops and asks, never a force
   remove), then `git worktree prune` in each primary so no registration points at a deleted path.
5. Only then does the registry mark the slot `free`. Prefer assigning the least recently freed slot.

## 6. Authorization of lifecycle requests

Requests reach the lifecycle service over Synapse mail, which is **untrusted text**. Rules:

* Identity is the daemon-verified sender role, never a name written in the body.
* The slot comes from the registry for the *target role*; a message never names a uid or slot.
* Verbs are a closed list (`start`, `stop`, `restart`, `clean`, `status`); anything else is refused and ledgered.
* Today's split in code: a lane may restart **itself** only when the caller's `claude` ancestry matches
  (`Target::Myself`, `authorize.rs`); another lane's restart needs it confirmed idle (`Target::Other`).
* Rules this repo already holds (read 2026-12-19, not new): `DESIGN-REVISION-2.md` section 4 (ruling quoted there: *"a
  user or project manager agent should be able to park a lane or otherwise stop a lane"*): a person may stop any lane; a
  PM agent only an **idle** lane; a lane only itself; any other agent needs **consent**. R2-Q6 asks CireSnave to confirm
  that split; its answer is not read here. `CONSENT.md`: `bypassPermissions` stays PM-only, and an approval for a launch
  plan does **not** cover stopping, parking or later wakes (those need their own grants).
* Board 179 ruled only the direction (per-lane users), **not a per-verb table**. Where the rules above are silent the
  placeholder stands: `clean` and release are PM-only, and `restart`/`stop` of a lane that is not idle are refused as
  today. The PM approves the final table (ROADMAP O29).
* Every accepted or refused request writes a ledger row with sender, verb, role, slot and outcome.

## 7. Credentials per lane

A shared credential undoes the isolation, so each slot has its own, in its own home: the **Claude login** (one sign-in
per slot, attended by CireSnave: a cost that argues for a small first pool), the **`gh` token** for `ciresnave-bot`
(**preferred: a per-role GitHub App installation token**, short-lived and scoped to that role's repos, the standing
preference CireSnave stated 2026-10-22 as the PM relays it, not read here; the app key stays out of every lane's reach.
**Fallback: a fine-grained PAT per slot**, revoked and reissued at release) and the **Synapse role
key**, generated inside the distro with only public halves crossing (WSL-LANE-PILOT, identity decision 2026-10-23).
Unmeasured: whether the Claude login allows one separate sign-in per slot without limits, and whether an installation
token (or, as fallback, a per-slot fine-grained PAT) covers every repo a lane needs.

## 8. Where this meets the other notes

`ATTACH-THREAT.md` option F is this plan: once lanes run as separate users and the socket belongs to the human, write
attach needs no option D (unmeasured). `PORT-LINUX-PLAN.md` "Approval channel" now points here for the premise.

## 9. Measured, and not measured

**Measured** (read-only, as `lane-commysdk` in `lane-spike`, 2026-12-18): Ubuntu 24.04.5; `systemd=true` in
`/etc/wsl.conf` and PID 1 is `systemd`; `systemctl` present and a `polkitd` user (uid 990) exists; `UID_MIN` 1000,
`UID_MAX` 60000; existing users `laneA` 1000, `laneB` 1001, `lane-commysdk` 1002 (groups: its own only);
`kernel.yama.ptrace_scope` 1; `/tmp` mode 1777; `/home` owned by root; no `sudo` or `pkexec` on that user's PATH.
**Not measured:** every polkit rule and `User=%i` unit behaviour above, `lane-clean`, cgroup kill, sticky/setgid
sharing, credential rotation, and anything on the bare-metal Linux path (no run there; nothing here claims one).

**Owner question for the PM:** the lane-sandbox owner was not named in the task; this note assumes the PM (distro
hardening, `WSL-LANE-PILOT.md` item 1) and the Synapse lane (item 3) review it.

— lane: agentlife
