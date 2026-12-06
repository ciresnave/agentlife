kind: fix: the launcher and synapsed tasks run hidden and keep their restart-on-failure; the roster epoch check reads as a reader role
---
New binary `agentlife-hidden` runs a command with no console window and exits with its exit code.
`install-task` registers the launcher through it, and `scripts/synapsed-task.ps1` registers its wrapper through it
(new `-Hidden` parameter). `conhost.exe --headless` was rejected: measured, it exits 0 whatever its child exits.
Ending a task now leaves the program the runner started running (docs/TASKS.md). The logon and unlock tasks print for a person and are unchanged. ROADMAP O26 removed as built.

`lane-restart start` reads the Synapse roster as the dedicated role `agentlife-reader` (from the pilot
home) instead of running `synapse list` without `--role`, which the CLI refuses, so the epoch check never
compared (O27). Until that role is provisioned the ledger says so.
