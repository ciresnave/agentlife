kind: **BREAKING**: launcher daily cap 24 per role; the all-roles hourly cap is removed
---
CireSnave, 2026-12-08: "Raise the daily cap to 24 per role.  Keep the per role hourly limit but remove the other hourly limit."
The per-role daily cap goes from 8 to 24 and the 24-per-hour cap across all roles is gone, in both the engine and
`lane-restart start`. 3 per role per hour, the no-claim bound, grants, the memory floor and `restore.lock` are unchanged.
Removed: `RATE_OVERALL`, `MAX_SPAWNS_PER_HOUR`, `CapHit::OverallPerHour`, `SpawnCounts::all_hour`. The rate log text is now
`role n/3`. Live only once the launcher and `lane-restart` are rebuilt and installed.
