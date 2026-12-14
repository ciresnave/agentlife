# C:\rust: tighten the shared Rust install (board 429, stage 2)

A plan and one script. **Nothing here has been applied**; a lane never passes `-Apply`. CireSnave agreed on 2026-12-14 to preparing it; running it is a separate decision.

## Why

`C:\rust` (the machine `CARGO_HOME` and `RUSTUP_HOME`) inherits `Authenticated Users:(M)` from `C:\`, so a job on any runner account can replace the toolchain every lane and runner uses. Stage 1 (`credentials.toml`) is done: its ACL lists only SYSTEM, Administrators and `cires`.

## What `scripts/rust-acl-stage2.ps1` does

Dry run by default. `-Apply` (elevated pwsh) stops at the first failure.

1. Each runner service in the registry whose `.env` has no private `CARGO_HOME` gets `<runner dir>\..\cargo-home`. It refuses while one of those runners has a job.
2. `antspawn-run`, `ghr-spawn1` and `ghr-spawn2` get a per-user `CARGO_HOME` under `C:\cargo-homes`.
3. Saves the current ACLs to `C:\ProgramData\rust-acl` (SYSTEM and Administrators only) and takes ownership away from any runner or spawn account.
4. Grants SYSTEM and Administrators Full, `cires` Modify and Users read-and-execute, then removes inheritance.
5. Controls: `icacls /findsid` finds no Authenticated Users or Everyone entry; a temporary local account can write its own folder and run `rustc` but cannot write into `C:\rust`. The account is removed.

**Restore** (rehearsed on a scratch tree on 2026-12-14: ACLs identical afterwards):

```powershell
icacls C:\rust /inheritance:e; icacls C:\rust /remove:g "*S-1-5-18" "*S-1-5-32-544" "*S-1-5-32-545" "TUF-LAPTOP\cires"
```

The same is `-Undo -Apply`; `-Undo -Runners -Apply` also puts back the `.env` files and removes the spawn variables. Last resort: `icacls C:\ /restore <backup file>`.

## State read 2026-12-14 (read-only; job logs, registry, ACLs)

| runner account | CARGO_HOME | evidence |
|---|---|---|
| `ghr-fuel` | private | job log, run 49322197382 |
| `ghr-baracuda` | private | job log, run 49159394301 |
| `ghr-mlmf-corpus` | private | job log, run 49153760222 |
| `ghr-licence-tools` | unread; its `spdx` job runs `cargo install` | decided by step 1 |
| `ghr-aocl` (service Stopped) | unread; its jobs run `cargo` | decided by step 1 |
| `gh-runner` (PersistAnt) | none (`.env` read) | step 1 adds it |
| `gh-runner-cpufish` | unread; no self-hosted job at the default branch | decided by step 1 |

No file under `C:\rust` is owned by a runner or spawn account. Pins (`1.98.0`, with clippy and rustfmt, in fuel, baracuda and mlmf) are installed.

## What would break after step 4

* `cires` (every lane build, `cargo install`, `rustup update`): nothing; keeps Modify.
* A runner job that needs a toolchain, component or target not yet installed (a new pin, `dtolnay/rust-toolchain`, `rustup add`): denied. `cires` installs it first.
* A runner job that `cargo install`s a tool and runs it by name: it lands in its own `cargo-home\bin`, not on PATH.
* A runner with a private `CARGO_HOME` no longer reads `C:\rust\.cargo\config.toml` (dev profile, `build-dir = C:/cb/...`).
* AntSpawn jobs: they inherit the machine `CARGO_HOME` today. Step 2 is **not verified with a job** (that a task picks up the per-user value is inferred). The variable is per account, not per job; a per-job one belongs in AntSpawn's shim.

## Not closed by this

Runners that run as `cires` keep write access: `humboldt` and `humboldt-2` (running; private repo), and the scheduled task `gh-runner-baracuda-gpu`, which would start a runner for the **public** baracuda repo as `cires` (no such listener was running on 2026-12-14).
