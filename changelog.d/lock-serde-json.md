kind: lock update for RustSec advisories
---
Lock only: serde_json 1.0.154 -> 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650) and pin-project-lite 0.2.17 -> 0.2.19 (0.2.17 is yanked). `cargo build --workspace --locked` and `cargo deny check advisories` run on the result.
