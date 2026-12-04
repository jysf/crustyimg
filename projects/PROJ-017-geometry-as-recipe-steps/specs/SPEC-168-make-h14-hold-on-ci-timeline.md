# SPEC-168 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-168-<cycle>.md`.

## Instructions

- [x] **frame** (`prompts/SPEC-168-frame.md`, Opus, 2026-12-04): GO at [S]. `took` is all worker time (r.ms);
  CI runs it at about 1.9× the Mac, so W's PNG at 400 px sits on the 200 ms bound (probe PR #280, closed unmerged:
  193–201 ms, margin −1 to 8 ms). Recommended: H14 on T at 400 px PNG with an order guard (reply before the
  debounced plan), margin 172–178 ms on CI; M7b red and a slow copy red, driven. Three maintainer questions.
  **Ruled 2026-12-04:** (d) with (b)'s guard (T at 400 px PNG, order not time); a separate design cycle; keep H14.
- [ ] **design** (`prompts/SPEC-168-design.md`, Opus; `just wt docs/spec-168-design -- --model opus`)
- [ ] **build**
- [ ] **verify**
- [ ] **ship**
