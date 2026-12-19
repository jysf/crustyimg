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
- [ ] **build** (`prompts/SPEC-172-build.md`)
- [ ] **verify** (scratch `pr-run-mode = "upload"` PR stacked on the feature branch; branch-tag checklist if Q-M3 is accepted)
- [ ] **ship**
