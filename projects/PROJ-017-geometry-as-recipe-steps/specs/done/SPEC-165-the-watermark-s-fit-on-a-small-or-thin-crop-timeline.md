# SPEC-165 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-165-<cycle>.md`.

## Instructions

- [x] **frame** (2026-11-27, `prompts/SPEC-165-frame.md`, Opus): GO at [M]. Of 37.7M planned runs, 465,951
  are refused (fit-w 288,078, fit-w-margin 166,680, coverage 11,193; 0 without a crop), and 97.6 % have no
  size that fits. Recommend asking the engine through a wasm export (+697 B brotli on `pkg-slim`), with
  2 px of headroom for DEC-118's original, and leaving the mark off with a note when nothing fits.
  **Ruled 2026-11-28:** (c), one spec, no floor; and when nothing fits, **Make is blocked** with the
  fixes named (larger box, shorter text, watermark off), rather than the mark left off.
- [x] **design** (2026-11-28, `prompts/SPEC-165-design.md`, Opus): a verdict export `watermarkRefusal`
  (+966 B brotli), called by `planEdit` through a callback that the worker satisfies with a `plan`
  message. A blocked plan disables Make, with the reason beside it, and renders nothing unmarked.
  15 fit, 3 replay, 5 export and 3 page rows, all literal and driven; portrait originals driven
  (at most 1 px per side).
- [x] **build** (2026-11-28, `prompts/SPEC-165-build.md`, Sonnet, $10.57): draft PR #275. 14/14 ACs;
  parity 15 fit + 20 replay rows green both modes, page 11 rows; slim wasm +966 B brotli (Mac). M6 and
  M10 red on more rows than the spec lists; AC-9 gained H9's stale-click row and M12.
- [x] **verify** (2026-11-28, `prompts/SPEC-165-verify.md`, Opus, $8.77): PUNCH LIST, wording only, no
  re-verify. Export 1,000/1,000 vs native; planEdit 12,000/12,000 vs an independent model; 0/180 CLI
  refusals on edge edits (a sample); no unmarked output on five Chrome races; CI 17/17 at `c631e7c`.
  One path breaks AC-7's wording: a Make in flight, then a blocked edit, shows the earlier marked copy.
- [x] **punch list** (2026-11-28, `prompts/SPEC-165-punchlist.md`, Sonnet, $1.26): `d07aea4`. DEC-119 rule 3, `forcedEdit`'s doc, the `FIT_ROWS` comment and the guard message
  ("is not the ceiling"); M6 re-driven, 16 rows, matching verify. CI 17/17 at `cedad8b`.
- [x] **merge** (2026-11-28, maintainer) — PR #275 as 5ac1834f54869545c8d8e50157168a7bf2128d7b, head b25b22c299370a226863bc8b4b1fbac3c57c9339.
- [x] **ship** (2026-11-28, `prompts/SPEC-165-ship.md`, Sonnet): merged as 5ac1834f, PR #275; total cost $46.60 over six sessions.
