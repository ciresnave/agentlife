kind: lock-only security update (RUSTSEC-2026-0620)
---
`Cargo.lock` takes `curve25519-dalek` 5.0.0 -> 5.1.0, which clears RUSTSEC-2026-0620 (no `deny.toml` ignore added). `cargo update` also re-resolved `tempfile`'s `getrandom` 0.4.3 -> 0.3.4. Verified: `cargo audit` reports the advisory on the old lock and not on the new one; `cargo deny check` and `cargo check --workspace --locked` pass.
