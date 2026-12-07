kind: patch
---
`gpu-run`: a waiter no longer logs `RECLAIMED stale GPU lock from DEAD pid` after the holder it waited for exited cleanly (the lockfile was read before the wait; it is read again once the mutex is held), and two processes can no longer glue log lines together (one write per line; `released` is logged before the release). Both were seen on 2026-12-07 with the installed exe. The harness now checks both.

The launcher now reads the result of `wait_for_daemon` and stops instead of connecting if it is false. It cannot be false today, so behaviour is unchanged; this clears the one ERR-012 portfolio finding read from the CI run at ded19f5.
