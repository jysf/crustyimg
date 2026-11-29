# SPEC-166 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-166-<cycle>.md`.

## Instructions

- [x] **frame** (2026-11-28, `prompts/SPEC-166-frame.md`, Opus): SPLIT, then GO on this half at [S]. Driven on a
  scratch page in headless Chrome: a stale Make shown (`1600 × 1071` against a 400 form, three races), Make re-enabled
  mid-AVIF once, `drag.start` stale after Swap and keys (Node), plan RTT 0.4 ms median but 674 ms behind an encode,
  5 drag mutants red, Alt+arrow unprovable headless. The crop box itself is the next STAGE-060 entry (B, [M]).
  **Ruled 2026-11-28:** all five recommendations accepted (split; arrows plus a focusable corner; `pointercancel`
  keeps the last move; the dropped-Make note; Crop disabled while encoding). Frame $6.50.
- [x] **design** (2026-11-28, `prompts/SPEC-166-design.md`, Opus): all on a scratch prototype via the new override.
  H15 is deterministic (20/20 red on `main`, 0/20 on the fix; a MutationObserver, not a poll); H14's window is real
  (PNG at 400 in ~108 ms, a `previewSeq` fix shows it). The generation bumps in the `input` listener (a format change
  skips `schedulePreview`). 16 Node rows (X32-X35), 10 page rows (H12-H21), 14 mutants all driven red. DEC-120 content.
  Pushed by the maintainer as 950c24e/ea7de46 after the session's own push was refused. Design $7.67.
- [ ] **build** (2026-11-28, `prompts/SPEC-166-build.md`, Sonnet; `just wt feat/spec-166-stale-make -- --model sonnet`)
- [ ] **verify** (`prompts/SPEC-166-verify.md`)
- [ ] **ship** (`prompts/SPEC-166-ship.md`)
