kind: dependency: `persistant` 0.21.0; flaky listener test fixed (ROADMAP O25)
---
The flaky `a_listener_at_the_announced_address_is_found_and_a_closed_port_is_not` test no longer depends on one just-closed port staying silent; it tries up to 20 fresh ports. Cause not proven. Verified: the test passes, and still fails when `daemon_listening` always returns true.

`persistant` 0.14.3 -> 0.21.0. agentlife uses only its filesystem blob store (`src/atomic.rs`), so the breaking notes in 0.19.0 (TLS by default), 0.20.0 (no chrono in `persistant-sqlx`) and 0.21.0 (`unisql`, MySQL batch locks) do not apply.
