kind: lock: serde 1.0.230
---
Lock: serde, serde_core, serde_derive 1.0.229 -> 1.0.230 (serde_derive 1.0.229 is yanked); `cargo clippy --workspace --all-targets --locked` is clean on Windows. ROADMAP O27 marked verified live.
The hook.log line for a skipped child session now names the ancestor chain (image, pid, start time), so the unexplained CI skip can be diagnosed on its next failure.
