kind: `specs retire` marks the launch spec retired instead of moving state files
---
`lane-restart specs retire` (PM only) now rewrites the role's launch spec as `suspended`, `stop_kind` hard, `stop_reason` `retired: ...`, `written_by` retire, so a launcher never starts it and `lane-restart start --role R` reverses it. It no longer moves or deletes anything. A role is refused when it has no launch spec, a live process, a HANDOFF that claims a held TASK (the `status --verdict` reading), or is already retired; the report says what changed per role. Verified by unit tests through the `Ctx` seam.
