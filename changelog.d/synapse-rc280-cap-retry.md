kind: **BREAKING** dependency: `synapse` and `synapsed-client` 6.0.0-rc.280; a daily-cap refusal is retried
---
`synapse` and `synapsed-client` go to `=6.0.0-rc.280` (upstream breaking: `synapse::time::Timestamp`). `chrono` leaves the lock, so the `deny.toml` ignore of RUSTSEC-2026-0543 is removed.

Launcher: a mail signal refused `rate-daily` was never cleared, so the role got no further signal. It is now cleared one hour after the refusal and the daemon raises it again; the refusal stays recorded so an undelivered cap mail is still sent. Verified: `cargo test -p agentlife-launcher`.
