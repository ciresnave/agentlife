# What a Claude Code lane exposes about token use and cost

Measurement note for the fleet cap (agent-loop budget governor, decision 3). Measurement only: no process, no
polling, no enforcement; the cap stays opt-in through `THROTTLE.md`. Field names and counts only, no transcript
content.

**Ref:** Claude Code 2.1.351 on Windows, model `claude-sonnet-5-5`, 2026-12-17. Docs read the same day:
`code.claude.com/docs/en/statusline.md` and `.../hooks.md` (the last ~6k characters of the hooks page were not read).
Two kinds of claim below: **MEASURED** (read from this machine) and **DOCUMENTED** (the docs say so; not run here).

## 1. Transcript `~/.claude/projects/<dir>/<session>.jsonl` (MEASURED)

Population: the 5 newest transcripts of the `agentlife` project, 1831 lines, 290 `type:"assistant"` lines, of which
121 are distinct `message.id` (121 distinct `requestId`, none shared by two message ids; 0 sidechain lines).
No top-level key contains `cost` or `usd`: **a transcript carries tokens, never money.** (Positive control for that
null: the same scan lists `requestId`, `requestedModel`, `effort`, so it reads keys that are there.) The transcript's
usage fields are not described in the docs ("not documented"), so they can change without notice.

`message.usage` on every assistant line (121 of 121 distinct messages): `input_tokens`,
`cache_creation_input_tokens`, `cache_read_input_tokens`, `output_tokens`, `output_tokens_details.thinking_tokens`,
`cache_creation.ephemeral_1h_input_tokens`, `cache_creation.ephemeral_5m_input_tokens`,
`server_tool_use.web_search_requests`, `server_tool_use.web_fetch_requests`, `service_tier`, `speed`,
`inference_geo`, `iterations` (a list), `fallback_credit` (always null here).

- **Per API call, not cumulative.** One `message.id` is one call; its usage is that call's.
- **A message is written once per content block, with the same usage on each.** 290 lines against 121 ids; 100 ids
  appear on more than one line and all 100 have identical usage on every line. Summing lines overstates: tokens
  summed by line were 313221 output and 27162303 cache-read, deduplicated by `message.id` 108817 and 11578589
  (2.9x and 2.3x too high). **Deduplicate by `message.id` before adding.**
- **Units:** tokens. `input_tokens` is only the uncached part (260 across all 121 calls, against 11578589 cache
  reads): context size is `input + cache_read + cache_creation`, and cost needs all three priced separately.
  `cache_creation_input_tokens` equals the 1h plus 5m split (468416 = 468416 + 0 here).
- **Reliability:** the repeated usage is identical on every block, so it is a final figure, not a streaming partial
  (output tokens per call ranged 60 to 9172). The window is one project and one model, so the pricing tier and
  the `fallback_credit` and `speed` variants (only `standard` and null were seen) are not covered.
- A subagent's usage was not in this sample (0 sidechain lines); whether it lands in the parent transcript is unmeasured.

## 2. Status line (DOCUMENTED only)

This machine's `~/.claude/settings.json` has no `statusLine` (MEASURED), so none of this was run. Fields the docs list
for the command's stdin:

- `cost.total_cost_usd`: session total, an estimate computed client-side at list price, "may differ from your actual
  bill", reset by `/clear`. `cost.total_duration_ms`, `cost.total_api_duration_ms` (ms); `cost.total_lines_added`,
  `cost.total_lines_removed`.
- `context_window.current_usage` (`input_tokens`, `output_tokens`, `cache_creation_input_tokens`,
  `cache_read_input_tokens`): the LAST call only, null at the start and after a compact.
  `context_window.total_input_tokens`/`total_output_tokens` are the context's current size, NOT a session total.
  Also `context_window_size`, `used_percentage`, `remaining_percentage`, `exceeds_200k_tokens`.
- `prompt_cache.*` (session cache statistics).
- `rate_limits.five_hour` and `rate_limits.seven_day` (`used_percentage`, `resets_at`): claude.ai Pro, Max and Ultra only,
  and only after the first response. The one field that says how much of the weekly allowance is used.
  `rate_limits.spend_limit.*` only behind a Claude apps gateway.
- Run on event updates debounced at 300 ms (plus an optional `refreshInterval`), and the docs say it costs no API tokens.
  It needs a configured command, which is a new process: out of scope here.

## 3. Hooks (DOCUMENTED only)

No usage or cost field in `Stop`, `SubagentStop`, `SessionEnd`, `StopFailure` or `PostToolUse` (`PostToolUse` has only
`duration_ms`). Exceptions: a foreground Agent tool's `tool_response` carries `totalTokens` and `usage` for the
final request only; `PreModelSwitch` and `SessionStart` on resume or fork carry `context_tokens` and
`estimated_cache_write_usd`. The payload `lane-restart` itself parses (`HookInput`) has no usage field.

## 4. What this means for a cap

| need | source | caveat |
|---|---|---|
| tokens per lane, per call | transcript `message.usage`, deduplicated by `message.id` | undocumented format; a file read, no process |
| session money | status line `cost.total_cost_usd` | estimate at list price; needs a status line command |
| share of the weekly allowance | status line `rate_limits.*` | subscription plans only; needs a status line command |
| hook-time usage | none | hooks carry none |

The transcript is the only source that needs no new process, and it gives tokens, not money; turning tokens into
money needs a price table that the transcript does not carry. Not measured: a status line run, a hook payload read raw,
subagent usage in a transcript, a second model.
