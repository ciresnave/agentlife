kind: fix: the launcher and synapsed tasks run hidden and keep their restart-on-failure
---
New binary `agentlife-hidden` runs a command with no console window and exits with its exit code.
`install-task` registers the launcher through it, and `scripts/synapsed-task.ps1` registers its wrapper through it
(new `-Hidden` parameter). `conhost.exe --headless` was rejected: measured, it exits 0 whatever its child exits.
Ending a task now leaves the program the runner started running (docs/TASKS.md). The logon and unlock tasks print for a person and are unchanged. ROADMAP O26 removed as built.
