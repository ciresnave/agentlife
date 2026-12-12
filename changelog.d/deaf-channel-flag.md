kind: a lane whose Synapse channel never started is reported
---
ROADMAP O22(b). After it answers the dev-channels dialog, `lane-restart host` creates `redeliver-<role>.request`
in the lane's Synapse home, and a running adapter removes it. If the file is still there 90 s later, the host logs
`CHANNEL-DEAF` and tells the notify role (`[NOTICE] topic=synapse-channel-deaf affects=<role>`). Nothing is
restarted. The startup banner "no MCP server configured with that name" is not used: it showed in all 142 host
logs read on 2026-12-12, lanes with working channels included. Not covered: a second live adapter of the same role
can consume the request, and a launch with no dev-channels dialog is not watched.
