# SPEC-172 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-172-<cycle>.md`.

## Instructions

- [x] **frame** (`prompts/SPEC-172-frame.md`, Opus, 2026-12-19) — GO, sized M. `plan-jobs` cannot stop `host`
  (driven on six scratch generates); the gate goes in `local-artifacts-jobs` and the smoke in `global-artifacts-jobs`,
  both in `host.if`. CI-green = newest `main` push run, latest attempt, run success, every job `success` (skipped
  is not); a cancelled run once passed vacuously with 0 jobs. Five maintainer questions (Q-M1..Q-M5).
- [x] **design** (`prompts/SPEC-172-design.md`, Opus, 2026-12-19) — stayed M. Gate keys on the runner's event (a PR
  decides nothing, never prints `GATE PASSED`), 40-hex SHA (the compare API accepts a short one), newest run by
  `run_number`, latest attempt's jobs; 26-row fixture self-test driven RED first. Smoke: manifest lookup, Python
  unpack, setup-python on all legs; new C8 (`host.if`) and C9 (no `if:`/`continue-on-error` inside), every NC red.
- [x] **build** (`prompts/SPEC-172-build.md`, Sonnet, 2026-12-19) — draft PR #294, code at c5d14d14, CI green
  (dry-run job ran gate 27 rows, smoke 19, PNG 9, pipeline 9 checks, all 0 failed, first Linux run). Every harness
  red against an always-pass stub first; all GM/SM/PNG/NC-pipe/NC-C8/NC-C9 mutants matched the spec's red sets.
- [x] **verify** (`prompts/SPEC-172-verify.md`, Opus, 2026-12-19) — PUNCH LIST at 4d7f9258, no claim items. Scratch
  upload PR #295 (base = feature branch) ran all four smoke legs `SMOKE OK` on their own runners and the gate's PR
  path (`nothing decided`, token reads ok); closed. Punch: exact C9 match on the smoke step (`|| true` passed), three
  `(DEC-111)` comment ids, the checklist's branch name; plus four maintainer-chosen rows killing surviving mutants.
- [x] **punch list** (`prompts/SPEC-172-punchlist.md`, Sonnet, 2026-12-19) — PR #294 at dfbda7e4, code at b87157cd,
  CI green there. C9 matches the smoke step exactly (NC-C9h red), ids dropped, checklist names the branch; new rows
  G25, S16, P10 and G6's restored line each red under their mutant. Totals: gate 28, smoke 20, PNG 10, pipeline 9.
- [x] **branch tag** (AC-23, maintainer, 2026-12-24, before merge) — run 51674526072: the gate refused twice (`diverged`,
  no `ci.yml` run), `host` and every publish job skipped, no Release, tag deleted.
- [x] **merge** (2026-12-24, maintainer) — PR #294 as 282110a0, head 0b06b68e (dfbda7e4 + update-branch merge of main).
- [x] **ship** (2026-12-24) — PR #294 merged as 282110a0; reflected and archived; about $30 across six sessions (exact in `cost.totals`).
