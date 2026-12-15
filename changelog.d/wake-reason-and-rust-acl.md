kind: Fixed
---
The launcher now records `wake-at time reached`, not `wake on mail`, as the reason of a start made from the wake-at registry; a mail start is unchanged. ROADMAP O20 records the first real-lane wake (N=1, 2026-12-14).

`scripts/rust-acl-stage2.ps1` is now one script for the whole of board 429 stage 2 (runner and AntSpawn CARGO_HOME, ACL backup, tighten, deny control, restore); dry run by default.
