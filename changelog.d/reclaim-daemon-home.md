kind: fix: the launcher's role reclaim can reach the daemon
---
The launcher's automatic role reclaim now passes `SYNAPSE_DAEMON_HOME` (the pilot home) to `synapse claim`, with `SYNAPSE_NO_AUTOSTART=1`. Without it the CLI read a stale daemon announce file in the lane home and the claim failed with "synapsed is not running" (3 failed reclaims of one role in the ledger, 2026-12-10; synapse#409). Verified by a unit test on the command's environment; not run against the live daemon.
