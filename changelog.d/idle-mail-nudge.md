kind: an idle lane with mail waiting is told to read it
---
ROADMAP O22(a). When the launcher's `start` is refused `already-running` for a lane whose turn ended at least 5 minutes
ago, `lane-restart` leaves `mail-nudge-<role>.request` in the state directory, and that lane's host types one line into
the session telling it to read its Synapse inbox. The host types nothing if the lane is busy, a dialog is on the
screen, someone typed since the lane went idle or in the last 30 minutes, or it typed a line in the last 30 minutes.
Only hosts started after the install watch for the request. Not yet seen working against a real `claude`.
