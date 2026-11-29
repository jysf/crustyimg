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
- [x] **build** (2026-11-28, `prompts/SPEC-166-build.md`, Sonnet): draft PR #276 at `268f730b`, CI 17 pass / 8 skip / 0 red.
  11/11 ACs. Parity 173 crop-mode rows, page 21 rows, both 0 failed; red baseline through the override matched the spec.
  Mutants match except M7b (also red on H17) and M14 (matched after `4e47274b` made H21's empty-dir run argument-less).
  Its "prompt not on main" finding is wrong (`26aec819` is the merge base). Build $4.45.
- [x] **verify** (2026-11-28, `prompts/SPEC-166-verify.md`, Opus): APPROVED at `268f730b`, no punch items. 15 timed races
  plus format/watermark/text changes all dropped with the note; reducer matched its own model over ~68.6k steps (controls 532/500
  mismatches); H21 with the checks swapped goes red, so `4e47274b` doesn't weaken it. Ship fixes the M7b cell (+H17) and H21's
  CI cost (0.17 s). PR marked ready by the orchestrator 2026-11-28. Verify $5.10.
- [x] **merge** (2026-11-28, maintainer) — PR #276 as 0ab9dedb, head 1c483e84.
- [x] **ship** (2026-11-28, `prompts/SPEC-166-ship.md`, Sonnet; `just wt docs/spec-166-ship -- --model sonnet`) — archived: PR #276 merged as 0ab9dedb, total cost $25.70 (frame 6.50, design 7.67, build 5.06, verify 5.43, ship 1.04).
