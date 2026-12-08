# SPEC-169 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-169-<cycle>.md`.

## Instructions

- [x] **frame** (`prompts/SPEC-169-frame.md`, Opus, 2026-12-08): GO at [S], fix (a). Slim brotli 836,841 B on
  CI (7 `main` runs, deterministic), 837,346 B on the Mac; full 1,315,149 B CI, 13,865 B under its ceiling.
  Full gate does not stand in: SPEC-165's export, same toolchain, +816 B slim vs −218/+239 B full, and a slim-only
  regression (flags dropped, +57%) leaves it green. Slim band 794,999..878,683 B: lean, full and stock profile all
  red, real slim green. Stage growth +807 B on CI. Four maintainer questions (one: merge design and build).
- [ ] **design** (`prompts/SPEC-169-design.md`) — or one design+build cycle, if the maintainer rules so
- [ ] **build**
- [ ] **verify**
- [ ] **ship**
