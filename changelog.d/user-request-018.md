kind: **BREAKING**: `consent::Proof::approval()` times are `jiff`, not `chrono` (`user-request` 0.18.0)
---
`user-request` 0.17.2 -> 0.18.0. `Proof::approval()` is public and returns `&user_request::Approval`, whose `approved_at` is now a `jiff::Timestamp`. The two time conversions in `src/consent/real.rs` follow, `agentlife` no longer depends on `chrono` itself, and the lock drops the old registry `lane-state` 0.14.27. `chrono` is still in the tree through `synapse` and `synapsed-client` (6.0.0-rc.279 still depends on it), so the `deny.toml` ignore of RUSTSEC-2026-0543 stays.
