kind: a lane stalled after a context compaction is told to continue
---
A lane's `lane-restart host` now types one line into its session when the transcript named for the lane's recorded session ends in a compact summary that nothing has answered for 10 minutes (ROADMAP O21(b); #303 only marked it in `status`). It looks once a minute and does not type while a dialog is on the screen, a subagent runs or someone typed in the last 30 minutes, and types at most once per 30 minutes. Only hosts started after the install do this. Verified with unit tests, red first; NOT seen on a real stall.

Also: a release record now lives outside the repository (its old `CHANGELOG.md` mentions are trimmed), and the portfolio job runs CodeRipper 0.48.27.
