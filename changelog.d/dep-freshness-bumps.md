kind: **BREAKING**: dependency bumps (persistant 0.30, user-request 0.19, synapse rc.295)
---
Bumped direct dependencies to their latest crates.io versions: `persistant` 0.28.11 -> 0.30.21, `user-request` 0.18.0 -> 0.19.3, `synapse` and `synapsed-client` =6.0.0-rc.292 -> =6.0.0-rc.295, `rustix` 1.1.6 -> 1.1.7 (lane-restart, lane-state). `Cargo.lock` carries the resolved versions. Verified with `cargo check --workspace --all-targets` (clean, no source changes needed); CI runs the tests.
