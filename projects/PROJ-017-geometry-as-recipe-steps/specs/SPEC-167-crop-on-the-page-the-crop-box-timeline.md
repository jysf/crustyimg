# SPEC-167 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-167-<cycle>.md`.

## Instructions

- [x] **frame** (`prompts/SPEC-167-frame.md`, Opus, 2026-12-02): GO at [M], no split. Prototyped the box on a
  scratch copy and drove 10 of 29 page rows and 10 of 15 mutants headless through `DDPHOTOS_EDIT_DIR`. Driven:
  the stale "blocked" plan on `main` (fix: the generation check above `showFit`, row H22), the corner-miss causes
  (radius and border, E1), and a new preview leak into crop mode (C2). Rule 4 is settled as the `makeCopy` check;
  M13 is vacuous. Frame $9.36.
  **Ruled 2026-12-02:** all five recommendations accepted (one spec at [M]; rule 4 as the `makeCopy` check, amending
  DEC-120; no Escape binding; 1/10 copy-pixel steps; H23 taken).
- [ ] **design** (2026-12-02, `prompts/SPEC-167-design.md`, Opus; `just wt docs/spec-167-design -- --model opus`)
- [ ] **build**
- [ ] **verify**
- [ ] **ship**
