# Patent sweep: agentlife 0.38.4 @ 46d0764, version line 0.39 noted at 0de125a (0.39.0 changed launcher cap numbers only, idea 7; no new search was run for it) (re-sweep of 2026-12-08; first sweep 0.29.60, 2026-10-31)

Date: 2026-10-31; Run by: agentlife lane, Claude Sonnet 5.5; Method: AI-assisted web search of patents.google.com results and claim reading with `tools/patent-claims.py`. **A due-diligence read, NOT legal advice and NOT a freedom-to-operate opinion.** It is **thin**: one search per idea, the first page of results each, claims read for seven patents. Nothing here says the project is clear of any patent; it says what was looked at, and what was not.

Standing instruction: *"Ensure a patent sweep has been done of every one of our projects before release."* (CireSnave, 2026-10-25; process: `C:\Projects\PATENT-SWEEP-PROCESS.md`). The wording below follows the PM's instruction of 2026-10-31: per patent, "outside as read", never "clear" or "no infringement".

Version line covered: 0.29 (before 1.0 the second number is the major). `agentlife` is the lifecycle core plus the Claude Code adapter (`lane-restart`, `lane-state`, `launcher`, `runner-lint`, `pin-plan`); the ideas below are the mechanisms, not the features.

## Ideas swept

1. **Plan-hash-bound, one-use human approval for restoring a fleet of agent sessions.** A restore is planned, the plan is hashed, and a person approves exactly that hash; the approval is spent once, before the action it covers, and is only ever the one the approval channel issued (the type cannot be constructed by the restoring program, and is not copyable).
2. **Process liveness by identity, not file age.** A session is live only if the recorded process id is a live process of the right kind AND its start time equals the recorded start time; a second launch of the same role is refused by reading the process table for a host or an agent process carrying the role's name, whatever the state file says.
3. **Write-ahead restart specification.** Before an agent session is stopped, a complete launch specification is written to disk, read back and checked; the session may be stopped only if it can be started again from that file; the new session is launched from the file, not from the old session's state.
4. **Startup-dialog answering in a pseudo-terminal host.** A host owns the session's pseudo-terminal, relays every byte unchanged, and only during a startup window compares the screen text to provenance-checked handlers and injects the matching handler's keystrokes; an unanswered dialog is reported to a person.
5. **Agent-asserted quiescence before a restart.** A restart is authorised only when the agent itself has asserted (after writing its hand-off note, size-limited) that no background process it started is still running, together with the not-busy and no-sub-agent state from its own hooks.
6. **Soft and hard stop classification with a signed marker.** A stop records whether the agent ended in the course of its own work (a message may wake it) or was stopped on purpose (it stays stopped until a person or the project manager starts it); the soft marker is signed so it cannot be forged by editing the file.
7. **Wake-on-message launcher service with caps.** A service starts a stopped agent when a message arrives for it, subject to a per-role start lock, a rate and concurrency cap, a free-memory floor, and the stop classification of idea 6.
8. **Launch command rebuilt from an allowlist.** A restored session's command line is rebuilt from an allowlist of flags parsed from the recorded one (dropping and listing everything else, refusing a more permissive permission mode than the session last ran in), so a restore cannot widen what was granted.

## Queries (source, query, date)

All: Google Patents results through the web-search tool (`allowed_domains: patents.google.com`), 2026-10-31. One query per idea; the tool is US-oriented and returns about ten results.

1. `patent restoring autonomous AI agent sessions after reboot plan hash bound one-time human approval`
2. `patent process liveness start time pid reuse prevent duplicate launch of agent session process table`
3. `patent persist launch specification to disk and verify before terminating process so it can be restarted write-ahead restart`
4. `patent automatically answering terminal startup dialog by matching screen text pseudo terminal host injecting keystrokes allowlisted handler`
5. `patent software agent asserts quiescent no background tasks before restart authorized handoff document`
6. (idea 6 shares query 7's search; a separate query for the signed soft/hard marker was **not run**)
7. `patent wake stopped software agent on incoming message launcher service resource cap memory floor soft stop hard stop`
8. `patent relaunch command line rebuilt from allowlist of flags dropping unrecognized arguments prevent privilege escalation on restore`
9. (idea 1, second angle) `patent consent approval token cannot be constructed outside issuing channel unforgeable approval type linear single use`

## Hits

"Read in full" = every claim of the patent was read as printed by `tools/patent-claims.py`. "Claim 1, first ~900 characters" = the independent claim 1 was cut off by my own display limit and the remaining claims were **not read**: those are **UNREAD** beyond that. Status (in force, lapsed, expired) was **not checked for any patent**; "outside as read" says nothing about whether a patent is alive.

| # | patent | title | assignee | status | claim(s) read | overlap | our difference | verdict |
|---|---|---|---|---|---|---|---|---|
| 1 | US20160004560A1 | Method for singleton process control | not recorded | published application, status not checked | all 9 claims, read in full | a background process's id is used, not the program name, so only one instance starts | claim 1 needs a parent process storing the last spawned process's id in a first temporary file and a second, global temporary file; we use no id files and compare the process table by id AND start time | outside as read |
| 2 | US20020184295A1 | Method for mutual computer process monitoring and restart | not recorded | published application, status not checked | all 8 claims, read in full | restarts a process that ended abnormally | claim 1 is a monitoring policy in which one process monitors another and restarts it on abnormal termination; ours has no mutual or ring monitoring, and a restart is a person's or the launcher's act from a recorded spec | outside as read |
| 3 | US9565218B2 | Resource management for WebRTC | not recorded | granted, status not checked | all 7 claims, read in full | a sleeping client is woken when a message arrives for it | claim 1 is a gateway closing a connection, a push notification server, a JSON session id and a token for a WebRTC application; ours starts a local process under a start lock, caps and a memory floor | outside as read |
| 4 | US11755364B2 | Transferral of process state and/or components in computing environments | not recorded | granted, status not checked | claim 1, first ~900 characters; other claims UNREAD | a second instance replaces the first | claim 1 is an operating-system function that sends the first process an update notice so it captures its state and resources and hands them to the new instance; ours transfers no process state (a fresh session starts from a written specification) | outside claim 1 as read in part; remaining claims UNREAD |
| 5 | US7478434B1 | Authentication and authorization protocol for secure web-based access to a protected resource | not recorded | granted, status not checked | claim 1, first ~900 characters; other claims UNREAD | a one-time-use piece of data bound to a request | claim 1 is a client generating one-time data bound to an identity in a cookie set by an authentication server, validated by a web server; ours is a local approval bound to a plan hash, issued by a person at a prompt | outside claim 1 as read in part; remaining claims UNREAD |
| 6 | US11100278B2 | Systems and methods for presentation of a terminal application screen | not recorded | granted, status not checked | claim 1, first ~900 characters; other claims UNREAD | compares terminal screen text with identification text | claim 1 selects a transformation template and renders the screen as an HTML page on a client; ours sends keystrokes back to the host for a matched, allowlisted dialog | outside claim 1 as read in part; remaining claims UNREAD |
| 7 | US7761873B2 | User-space resource management | not recorded | granted, status not checked | claim 1, first ~1000 characters; other claims UNREAD | a limit on a resource and a reaction when it is exceeded | claim 1 is a user-space process paging memory pages of a workload out when a limit is exceeded; ours refuses to start a session when free memory is under a floor and pages nothing | outside claim 1 as read in part; remaining claims UNREAD |

## Seen in the results, UNREAD

Listed so that nothing in the results is silently dropped. None of these was opened beyond the title and the search snippet; **UNREAD**:

- Idea 1 and 9: EP3289505A1 (resumption of logon across reboots), US12450494B1 (validating autonomous AI agents), US12412138B1 (agentic orchestration), US7627895B2 (trust tokens), US20160232527A1 (token processing utilizing multiple authorizations), US12719671 ("Consent chain certification"; the closest to consent, and unread).
- Idea 2: US20100138189A1, WO2017001916A1, US6286025B1, US20020116151A1, WO2000022527A1.
- Idea 3: WO2005071522A1, USRE42936E1, US6205450B1, WO2015095427A1, US20050177832A1.
- Idea 4: US5627977 (an old "trainable user interface translator" that synchronises a pseudo-terminal host on a screen string; likely lapsed, **not checked**), US20030120838A1.
- Idea 5: US20120260118A1 and family (management of background tasks).
- Idea 7: US7761873 family and EP0723236B1 (agent processes sleeping and waking).
- Idea 8: US8239688B2 (securely recovering a computing device), US20210294909A1.

Non-patent results (arXiv papers on agent hand-offs, human-in-the-loop approval, session persistence) are prior art, not patents, and were not assessed here.

## Needs review (to the PM)

None *as read*. That is a statement about seven patents and about claim text, not about the project. The closest unread documents for the consent idea (US12719671) and for the screen-matching idea (US5627977, expiry unchecked) should be read before a first publish.

## Limitations

- **Thin.** One search per idea, first page only, seven patents read, four of them only in part. Idea 6 (signed soft/hard marker) had no search of its own.
- **Not a patent database search.** The web-search tool is US-oriented and returns about ten results; USPTO, EPO/Espacenet and WIPO were not queried directly, nor were non-English or non-US publications.
- **Status unchecked.** Whether any hit is granted, lapsed or expired was not checked.
- **AI-assisted reading.** Read by a model; a person who knows the claims should confirm any "outside as read".
- **Prior-art papers are not part of this**, and the evidence index CodeRipper's `patent-index-match` uses (a dependency-level check) is a different thing from this sweep.
- Before a first publish of any crate from this repository: repeat with the databases above, read the UNREAD list, and have the project manager check the version line this file names against the manifest.

## Addendum for 0.30 (2026-11-16): what changed since 0.29.60, and what was NOT searched

**No search was run for this addendum.** The sweep above is dated 2026-10-31 and read at 0.29.60; the manifest is now at 0.30.x. This section says what is new, which of the eight ideas above it falls under, and what a new sweep should query. It is not a clearance of anything.

| New in 0.30 (CHANGELOG) | Relates to | Searched? |
|---|---|---|
| Launcher service hardening: `lazy_enabled` re-read each cycle, `launcher --clear`, `install-task` registers the launcher task (0.30.54-0.30.67) | idea 7 (wake-on-message launcher) | covered by query 7 only as before; nothing new searched |
| `idle_stop::verdict`, the dry-run rule for an idle soft stop, with per-lane learned quiet time and wake-ahead (0.30.69, SUPERVISION-DESIGN 8a) | ideas 5 and 6 (agent asserts idle; soft/hard stop) | NOT searched: "learned idle threshold" is a new claim shape |
| Per-job runner cleanup hook and apply/measure scripts (0.30.70) | none of the eight (CI runner housekeeping) | NOT searched; mechanism is the GitHub runner's own `ACTIONS_RUNNER_HOOK_JOB_COMPLETED` |
| Native `gpu-run` exe: a named-mutex wrapper with a lockfile and log (0.30.72) | none of the eight | NOT searched; the protocol is a port of the baracuda/fuel `gpu-run.ps1`, itself a named mutex around a command |

For the next sweep: one query each for the idle-threshold learning (query shape like 5 and 7: `patent software agent idle threshold learned per agent soft stop restart on message`) and for GPU job serialization by a named mutex; repeat the UNREAD list above; and re-check the manifest version against this file's first line (CodeRipper rule WSP-013).

## Re-sweep for 0.38 (2026-12-08)

Run by: agentlife lane, Claude Sonnet 5.5; same method and the same limits as above (thin; one query per idea; not legal advice). This replaces "version line covered: 0.29" with **0.38** for the ideas listed here and above; ideas 1 to 8 were **not searched again**.

### Ideas added

9. **Idle soft stop from a per-lane learned quiet time** (a verdict rule only; nothing stops a lane on it yet).
10. **GPU job serialization** by one named mutex around a command, with a lock file and a log.
11. **Wake-at registry:** a stopped agent's declared wake times are copied to a file and a launcher starts it when due, under per-role and overall caps.
12. **Compaction-stall detection:** a live agent whose newest transcript ends in a compaction summary with no assistant entry after it for a fixed time is reported.
6 (searched now for the first time). The signed soft/hard stop marker.

### Queries (Google Patents through the web-search tool, `patents.google.com` only, 2026-12-08)

- 9: `patent software agent idle threshold learned per agent suspend and restart on incoming message`
- 10: `patent serializing GPU jobs across processes named mutex wrapper lock file log`
- 6: `patent signed stop marker distinguishes intentional shutdown from idle stop to decide whether to restart process`
- 11: `patent stopped software agent registers wake time external scheduler restarts agent at wake time with rate limits`
- 12: `patent detect stalled language model agent by transcript log ending in context summary with no further response while process alive`

### Hits (all claims as printed by `tools/patent-claims.py`; status is Google Patents', not the official record)

| # | patent | title | assignee | status | claim(s) read | overlap | our difference | verdict |
|---|---|---|---|---|---|---|---|---|
| 8 | US12719671B1 | Consent chain certification | Individual | Active | all 20 | a recorded consent bound to a hash | independent claims 1, 12, 15 need identity verification artifacts, an intent strength score from user interaction patterns, a consent certificate and a signature token for later data transfers; ours has none of these | outside as read |
| 9 | US5627977A | Trainable user interface translator | Orchid Systems | Expired (fee) | all | watches a host program's prompts | translates a first user interface into a second one on a client computer after training; ours renders no second interface | outside as read |
| 10 | US10338962B2 | Metrics to control throttling and swapping in a message processing system | Microsoft | Expired (fee) | all 20 | predicts idle time and acts on a threshold | claims 1, 8, 16 move an idle process instance to secondary storage based on system workload; ours moves no instance, and ends a session that has a written restart specification | outside as read |
| 11 | US9542235B2 | Process-safe read/write locks | Ivanti | Active | all 15 | named kernel lock objects across processes | claims 1 and 8 need two mutual exclusion objects plus a counted set of read event objects; ours is one mutex with no readers | outside as read |
| 12 | US20080010490A1 | Job Scheduler | Oracle | Active (published application) | all 23 | scheduled work started by a timer | independent claims 1, 9, 19 need a timer master in an application-server cluster that is reassigned after a crash; ours is one local launcher | outside as read |
| 13 | US6052779A | Automatic wake-up of systems in a data processing network | Lenovo | Expired (lifetime) | all 12 | scheduled wake-up by a controller | wakes client computers to boot from a server before a user's target time; ours starts a local process at a time the agent itself wrote | outside as read |

### Seen and UNREAD

US6144989A, WO1999066381A2, CN110543945A, US20150067665A1 (idea 9); US8368701B2, US20100110089A1, US9633407B2, US8321872B2 (idea 10); CN102135059A and the other vehicle idle-stop results (idea 6, apparently off subject by title); US11640305B2, US20040216098A1 (idea 11); US20260111708A1, WO2025221751A1 (idea 12). The UNREAD list of 2026-10-31 stays unread except US12719671 and US5627977, read above.

### Needs review (to the PM)

None *as read*.
