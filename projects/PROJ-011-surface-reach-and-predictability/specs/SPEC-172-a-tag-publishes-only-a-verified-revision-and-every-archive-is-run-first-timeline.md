# SPEC-172 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-172-<cycle>.md`.

## Instructions

- [x] **frame** (`prompts/SPEC-172-frame.md`, Opus, 2026-12-19) — GO, sized M. `plan-jobs` cannot stop `host`
  (driven on six scratch generates); the gate goes in `local-artifacts-jobs` and the smoke in `global-artifacts-jobs`,
  both in `host.if`. CI-green = newest `main` push run, latest attempt, run success, every job `success` (skipped
  is not); a cancelled run once passed vacuously with 0 jobs. Five maintainer questions (Q-M1..Q-M5).
- [ ] **design** (`prompts/SPEC-172-design.md`)
- [ ] **build**
- [ ] **verify** (scratch `pr-run-mode = "upload"` PR stacked on the feature branch; branch-tag checklist if Q-M3 is accepted)
- [ ] **ship**
