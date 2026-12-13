kind: a deaf Synapse channel is reported, and an idle lane with mail waiting is told to read it
---
ROADMAP O22(b). After it answers the dev-channels dialog, `lane-restart host` creates `redeliver-<role>.request`
in the lane's Synapse home, and a running adapter removes it. If the file is still there 90 s later, the host logs
`CHANNEL-DEAF` and tells the notify role (`[NOTICE] topic=synapse-channel-deaf affects=<role>`). Nothing is
restarted. The startup banner "no MCP server configured with that name" is not used: it showed in all 142 host
logs read on 2026-12-12, lanes with working channels included. Not covered: a second live adapter of the same role
can consume the request, and a launch with no dev-channels dialog is not watched.

ROADMAP O22(a). When the launcher's `start` is refused `already-running` for a lane whose turn ended at least 5 minutes
ago, `lane-restart` leaves `mail-nudge-<role>.request` in the state directory, and that lane's host types one line into
the session telling it to read its Synapse inbox. The host types nothing if the lane is busy, a dialog is on the
screen, someone typed since the lane went idle or in the last 30 minutes, or it typed a line in the last 30 minutes.
Only hosts started after the install watch for the request. Not yet seen working against a real `claude`.
