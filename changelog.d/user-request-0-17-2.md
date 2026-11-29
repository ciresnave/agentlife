kind: `user-request` 0.16.0 to 0.17.2 (repo ciresnave/consent)
---
The `user-request` dependency moves from 0.16.0 to 0.17.2 (`Cargo.toml`, `Cargo.lock`), per the standing rule to track the newest versions. Both versions still take `chrono::DateTime<Utc>`, so the `consent/real.rs` bridge (`to_ur_time`/`from_ur_time`) is unchanged and chrono stays in the root crate; RUSTSEC-2026-0543 is confined to that bridge, not closed, and the `deny.toml` ignore (expires 2026-12-17) stays until `user_request` stops taking chrono. Verified by `cargo test --workspace` (1694 passed, 0 failed), `cargo clippy --workspace --all-targets -- -D warnings` clean on Windows, and `cargo deny check advisories` ok. Not run on a real lane.

0.33.0, 0.34.0 and 0.35.0 were not published separately; their changes (O10 B1/B2/C, chrono-free lane-state, lane-restart and root crate apart from the `user_request` bridge) ship here. The PM adjusts the versions named once it reports which one shipped.
