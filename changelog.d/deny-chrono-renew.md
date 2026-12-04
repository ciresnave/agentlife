kind: deny.toml: chrono ignore renewed once to 2027-01-16; unused pin-utils ignore removed
---
The `RUSTSEC-2026-0543` (chrono, unmaintained) ignore is renewed once, to 2027-01-16: our own crates are off chrono, which still arrives through `synapse` and `synapsed-client` (synapse row "synapsed-client off chrono", due 2026-12-31; ROADMAP O10). The `RUSTSEC-2026-0441` (`pin-utils`) ignore matched no crate in the lock and is removed. Verified by CI `cargo deny`; not run locally.
