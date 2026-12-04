kind: Lock: `auto-discovery` 0.3.6, which no longer depends on `chrono`
---
`auto-discovery` 0.3.3 -> 0.3.6 (lock only; it uses `jiff`). `chrono` is still in the tree through `synapse`, `synapse-security` and `synapsed-client`, so the `deny.toml` ignore of RUSTSEC-2026-0543 stays; ROADMAP O10 says so. Our own crates have no `chrono` code or manifest dependency (the remaining mentions in `.rs` files are comments, test names and one method name describing the on-disk timestamp format). Resolution checked with `cargo metadata --locked` and `cargo tree -i chrono`; build and tests by CI.
