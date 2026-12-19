# Interactive attach (P6c): how a same-user agent is kept off the socket

**Status: a note for the PM to approve or reject. No code, no approval claimed.** Owed by `PORT-LINUX-PLAN.md`
row P6c ("not approved until a threat-model note says how a same-user agent is kept off the socket"); tasked by
pm-platform on 2026-12-18. Facts below were read at `origin/main` = `9ffab36`; nothing was run on Linux (this box
is Windows), so every Linux behaviour is stated from the code or marked **unmeasured**.

## 1. Answer in one paragraph

**On one Unix user, nothing keeps a same-user agent off a write socket.** The socket's owner is the agent's own user,
so `0600`, a `0700` directory, and a `SO_PEERCRED` uid check all admit it. A real boundary needs either a second
Unix user (option F) or an approval the agent cannot give (option D, a hardware touch); everything cheaper only
looks like one. **Recommendation: keep P6c closed (option A).** If a measured need appears, build D, scoped to a
one-shot, consent-granted window, and F is the direction (board 179 B) and, once built, removes the need for D.

## 2. What exists, and what write attach would add

`lane-restart attach --watch` (P6b, `watch.rs`) is read-only by construction: the connection handler only writes
to the stream and never reads from it, so a watcher that sends bytes has them ignored. The host's own stdin stays
the only way into the child. Measured by reading `watch.rs` at `9ffab36`: the socket directory is created `0o700`
(only when it did not already exist; `DirBuilder` does not change an existing directory) and the socket file's
own mode is left to the umask. Positive control: the same read finds `.mode(0o700)` at the `DirBuilder` call.

Interactive attach would add a **byte path from a socket client into the child's pty**: whatever connects can type
as the human at the lane's prompt, answer its dialogs and permission prompts, and run its slash commands.

## 3. The threat

The adversary is **any process running as the same Unix user**:

* the lane's own `claude` child and the tools it spawns (a prompt-injected agent is the realistic case);
* every other lane's agent: today, and until the per-lane-user direction (board 179 B: per-lane Linux users inside
  bubblewrap, pilot lane commysdk) lands, all lanes on a machine run as one user;
* any other program of that user.

What it gains from a write path: it answers another lane's permission prompt or trust dialog itself, or types
instructions that the lane takes for the human's. That turns "an agent can influence a lane through Synapse
messages, which lanes treat as untrusted" into "an agent can speak to a lane with the human's authority".

**Why `0600` is not enough.** `connect()` on a Unix socket needs write permission on the socket file, and the owner
has it whatever the mode says; `chmod` and directory permissions bind other users, not the owner. `SO_PEERCRED`
reports the peer's uid, pid and gid, and the uid is the same. **Unmeasured here:** the pty already admits same-user
processes by other routes (`/proc/<pid>/fd`, `ptrace` where `ptrace_scope` is 0, `TIOCSTI` where the kernel still
allows it). That is the sense of P6c's "the same trust boundary the pty already has": a socket would add a
supported, documented path, not the first one.

## 4. Options, with cost

| | Option | Keeps a same-user agent off? | Cost | Verdict |
|---|---|---|---|---|
| A | **Do not build write attach** (status quo) | n/a: no path exists | A headless Linux lane stuck at a dialog can be watched, not answered; recover by relaunch or by the existing trust-dialog handler (`TRUST-DIALOG.md`) | **Recommended** |
| B | Write socket with `0600` + `SO_PEERCRED` uid check | **No**: same uid | Low | Reject |
| C | Admit only a peer with a controlling tty that is not a descendant of any lane host (pid from `SO_PEERCRED`) | **Weak**: an agent loses its ancestry with `setsid` or a double fork, and can open its own pty with `openpty` to get a tty | Medium | Reject |
| D | **Presence-gated grant**: write attach is a consent grant approved by a FIDO2 touch (the channel already ruled for Linux approvals, `PORT-LINUX-PLAN.md` "Approval channel", board 205 Q2); the host accepts a write connection only while a live one-shot grant for (role, session) exists | **Yes for minting a grant** (an agent cannot touch a key). Residuals below | A security key; `libfido2`; integration with the `user-request` consent store (another repo, OverMind's owner); one touch per attach; Linux only | Build this **if** the need is shown |
| E | Accept only named answers (`trust-yes`, `enter`, `esc`) mapped to fixed key sequences, and only while the vt100 screen matches a known dialog | **No**: an agent that can connect can send the same answers, and approving a prompt is what it would want | Low | Reject as an attach feature; if wanted, do it **inside the host**, with no socket, as the trust-dialog handler already does |
| F | **Second Unix user**: the child runs as a lane user, the host and socket belong to the human | **Yes**: the only real boundary on one machine | High: the host must spawn the child under another uid (root or a setuid helper); worktrees, git config, `~/.claude`, and each lane's Synapse identity all need per-uid ownership; no Windows analogue in this plan | **The direction (board 179 B), not an optional extra.** Not built and not measured on the bare-metal Linux path. Plan: `LANE-USER-POOL.md` |

### Residuals of option D (stated so nobody has to find them)

1. **A touch proves a person touched the key, not that they read the request** (`PORT-LINUX-PLAN.md`, same
   section): the prompt is drawn on a surface a same-user agent may influence. Signing the nonce, role, session
   and expiry defeats replay, not misdirection.
2. **During an approved window a same-user agent that connects first wins.** Narrow it: one connection, a short
   lifetime (suggest 60 s), single use, a banner in the lane's screen, and a ledger row for grant, connect and close.
3. **The registry of trusted keys must live where the agent cannot write**, or it registers its own virtual key.
   This is the consent store's problem and is not solved here; D inherits whatever `user-request` decides.

## 5. Recommendation

1. **Keep P6c closed (A) as the interim: no write attach while lanes share a user.** No Linux lane is shown to be stuck at a dialog that the host cannot already handle; the
   need is unmeasured. Do not build on a guess.
2. **If the need is measured** (a count of Linux lanes held at a dialog the trust-dialog handler does not cover),
   build **D**. It is a security-model choice and, per the plan's own wording for Q2, needs CireSnave and the
   OverMind owner, not this repo alone.
3. **Never** ship B, C or E as the attach boundary; document them as non-boundaries.
4. **F is the direction (board 179 B)** and the answer if a same-user agent must be excluded for good; it is a change
   to how lanes are launched, not to attach. Once lanes run as separate users and the socket belongs to the human,
   write attach needs no D. That is **unmeasured**: to be checked by a measurement on the pilot distro.

## 6. If D is ever built: acceptance tests

* A write connection with no live grant is refused and nothing reaches the pty.
* A grant is single-use and expires; a second connection in the window is refused.
* Read-only watchers behave exactly as today with and without a grant.
* A ledger row exists for grant, connect and close, naming role and session.
* The socket file mode is set explicitly to `0600` and the directory's owner and mode are verified, not assumed.

## 7. Follow-up

Follow-up (own row): set the watch socket's mode explicitly and verify the directory's owner and mode.

## 8. Not verified

No Linux run: the kernel and Yama settings, `TIOCSTI` behaviour, and any `libfido2` behaviour are unmeasured.
Whether any lane is actually stuck at an unhandled dialog on Linux is unmeasured.

— lane: agentlife
