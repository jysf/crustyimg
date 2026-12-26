# SPEC-173 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-173-<cycle>.md`.

## Instructions

- [x] **frame** (`prompts/SPEC-173-frame.md`, Opus, 2026-12-26) — GO, sized M. Wider than reported: `web`, `apply`,
  `build` and plain `optimize` leak by default, and EXIF GPS in WebP/AVIF ships too. Fix: rebuild the kept source from
  an allow-list and compare pixels (prototype: 0 of 18 checks red, the revert 13); `OUTPUT_EPOCH` must rise. The same
  predicate also loses a `watermark` step before `optimize`. Four maintainer questions (Q-M1..Q-M4).
- [ ] **design** (`prompts/SPEC-173-design.md`)
- [ ] **build**
- [ ] **verify**
- [ ] **ship**
