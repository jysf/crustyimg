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
- [x] **design** (2026-12-02, `prompts/SPEC-167-design.md`, Opus): prototyped and drove all 37 new page rows (58
  total, green, also behind a 1,500 ms body delay) and 30 mutants (25 red, 5 green and recorded: M5a, M13, M18, M18b
  equivalent; M31 a redundant rule). Corrections: `#make-blocked` re-written on every plan (A2), a preview in flight at
  Crop (C7), C6 can't see the guard (C3 does), H23 driven on today's order. DEC-120 rule 4 wording written. Design $17.81.
- [x] **build** (2026-12-02, `prompts/SPEC-167-build.md`, Sonnet; `just wt feat/spec-167-crop-box -- --model sonnet`)
  Draft PR #277 at `29c678d6`: 58/0 on the Mac, all 30 mutants match the spec. CI red: 10 drag rows (W shown 15.0 px
  narrower on Linux, a classic scrollbar) and H14 at 234 ms; cargo-deny red from a yanked `pin-project-lite`, on
  `main` since 2026-12-03 00:27, not this PR. Build $3.59 (measured early).
  **Ruled 2026-12-03:** the page check hides scrollbars in its own headless Chrome (`Emulation.setScrollbarsHidden`)
  and asserts `clientWidth === 1200` in `openPhoto`; the rows' literals stay. H14: if ≥ 200 ms again, re-run the job
  once; twice red → stop and report.
  Harness fix `6e0b1129`; CI at `29f706c6` (after the maintainer's "Update branch", which brought in #278): 58 rows,
  1 failed, H14 only (241 ms, also red on #278's `main` code). Final head `19314987`: every leg green, H14 181 ms.
  Build $6.32 (measured at the last turn, last record per id; ship re-prices it at max `output_tokens`).
  **Merged 2026-12-03 15:49 UTC as `9d43738a` (squash), before verify.** The PR was marked ready 18 s earlier.
- [x] **merge** (2026-12-03, maintainer) — PR #277 as 9d43738a (squash), head 19314987, before verify.
- [x] **verify** (2026-12-03, `prompts/SPEC-167-verify.md`, Opus; `just wt verify/spec-167 -- --model opus`):
  after the merge, on `main` at `dfdb8a7d`. **PUNCH LIST, 4 items, all wording** (no re-verify): an orphan comment
  at `edit.css:388` for a rule the prototype dropped; M31 was an identical copy, not a mutant (the real removal,
  `edit.css:45`'s `[hidden]`, turns 13 rows red incl. A1); the spec's `openPhoto`/D7 code and the "823.984375 px"
  sentence predate the scrollbar fix; Build Completion stale. The page holds: a real 15 px scrollbar (ratio
  0.5056) drags and hits E1's corner by hand arithmetic; the red baseline re-driven on `61e20b3e`; 13 mutants
  re-driven on the merged harness, no red set moved; 5,300 key presses kept the box in the photo and ≥ 64; squash
  tree equals `19314987`'s; CI on `9d43738a` green, H14 143 ms. H14 is flaky by design on CI (`took` is the worker's
  PNG encode plus round trip; 143–241 ms) → its own PR. Three page findings → `guidance/ideas.yaml`. Verify $9.69.
- [x] **punch list** (2026-12-03, `prompts/SPEC-167-punchlist.md`, Sonnet; `just wt fix/spec-167-punch -- --model sonnet`):
  draft PR #279 at `037c958e`, `edit.css` −2 and the spec +40/−12; every CI leg green. The stray comment is gone; M31
  is now the real `[hidden]` removal, 13 red (D1 D2 D2b D3 D5 D6 D7 D8 T1 T2 T4 E1 A1); the spec's `openPhoto` and D7
  blocks equal the harness (empty diffs). Left for ship: the `CI_SNAPSHOT` placeholder in "Punch list (verify)",
  and Deviations' M31 line. Self-reported $0.79 over 19 messages, measured early; the whole transcript is 32
  messages, 2,608,263 tokens, **$1.22** (orchestrator re-priced, max output per id). Ship records $1.22.
- [x] **merge** (2026-12-04, maintainer) — PR #279 as 085859a1, head 3120572b.
- [x] **ship** (2026-12-04, `prompts/SPEC-167-ship.md`, Sonnet): merges `9d43738a` (#277, 2026-12-03) and `085859a1` (#279, 2026-12-04). Corrected the spec (ACs ticked, M31, the scrollbar deviation, Build Completion), filed the idea `crop-box-loose-ends` and the STAGE-060 entry "Make H14 hold on CI", wrote the reflection, re-measured build, verify and the punch list. Spec total $46.33 over six sessions (frame $9.36, design $17.81, build $6.49, verify $9.96, punch list $1.22, ship $1.49).
