---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-060
  status: on_hold
  priority: medium
  target_complete: null

project:
  id: PROJ-017
repo:
  id: crustyimg

created_at: 2026-10-30
shipped_at: null

value_contribution:
  advances: >
    The proof half of PROJ-017's thesis: an edit made in a page that cannot run
    the CLI (the ddphotos edit page) is handed to the CLI as a recipe and
    reproduces on the original. Without this stage the thesis is asserted;
    with it, it is demonstrated by its first consumer.
  delivers:
    - "Crop on the ddphotos edit page: free-form and aspect presets"
    - "A recipe from the page that the CLI replays on the full-size original, proven by a native-vs-wasm parity test"
  explicitly_does_not:
    - "Save the edit next to the photo (roadmap row 6b, recipe sidecars)"
    - "Add anything to ddphotos itself. The page stays a static add-on; an Edit button in the lightbox is Doug's call"
    - "Straighten on the page. It moved to STAGE-059 on 2026-12-09 (maintainer), so this stage can close with crop"
    - "Add flip, pad or trim to the page. They're available in the recipe, but a photo owner rarely reaches for them, and each control is UI to maintain"
---

# STAGE-060: The ddphotos edit page crops, and its recipe replays on the original

> **Re-scoped 2026-12-09 (maintainer).** This stage was "crops and straightens". Its "Straighten on
> the page" entry moved to STAGE-059, which now owns straighten from the engine to the page, so this
> stage closes with crop and the test-bed round. The file name keeps the old wording.

## What This Stage Is

When this stage ships, the edit page (`integrations/ddphotos/edit/`) has a crop control beside
its resize and watermark controls. The preview, the finished copy
and the "run this on the original" recipe all agree, and a test proves the recipe means the
same thing to the native CLI as to the page.

## Why Now

The page is the reason PROJ-017 is framed now (roadmap row 5, rewritten in #219), and its
test bed went green on 2026-10-29 (#227). The crop half can start as soon as STAGE-058's crop
spec ships. (The straighten half moved to STAGE-059 on 2026-12-09.)

## Success Criteria

- The page offers crop with free-form drag and presets (at least 1:1, 4:5, 3:2, 16:9). (The
  straighten control moved to STAGE-059 on 2026-12-09.)
- The recipe the page shows carries crop in size-independent units (STAGE-058's unit DEC) and
  in the right place in the step order relative to `resize`.
- A parity test runs the page's emitted recipe through native `crustyimg apply` and through
  wasm `transform` on the same input. It asserts the outputs match exactly for crop, and runs it again on a 4× larger copy to prove the units
  are size-independent.
- The test bed's browser checks cover the crop control on dev, static and apache, as #227's
  rounds did.
- The wasm bundle stays inside its size gates, with the growth from the new ops stated
  (updated at SPEC-169's ship, 2026-12-09). There are two gates: the full build's
  (`scripts/lib/wasm-artifact.mjs`, read by `demo-assemble.mjs` and `npm_smoke.mjs`) and the
  slim build's, which is the bundle the edit page loads (`scripts/wasm-slim-gate.mjs`, run in
  CI's `ddphotos page parity` job and by `just ddphotos-edit-install`). Growth so far: slim
  brotli +807 B on CI from this stage's own specs (+185 SPEC-163, +622 SPEC-165), +0.10%; later
  specs add theirs.

## Scope

### In scope
- `edit.js` controls, preview, and the recipe text (`pixelRecipe` / `cliRecipe`)
- The parity test and the larger-copy replay
- The page README's description of the new controls
- A test-bed round covering them

### Explicitly out of scope
- Recipe sidecars and any save flow (row 6b)
- The prebuilt edit-page zip on each release (#225's proposal, logged in `guidance/ideas.yaml`)
- ddphotos code changes

## Spec Backlog

In build order.

- [x] **SPEC-142** (merged 2026-11-01, PR #234) — [S] **The parity harness, first.** Before any UI: a test that takes
  a recipe string, runs it through native `apply` and wasm `transform` on the same fixture,
  and compares. Run it on today's resize + watermark recipes so it's green before geometry
  arrives. Then each later spec adds a row. ⚠ Assert it can fail: feed it two recipes that
  differ by one pixel of crop and require red.
- [x] **SPEC-163** (merged 2026-11-26, PR #272) — [M] **`crop`'s aspect can follow each image's orientation.** Filed by the
  orchestrator on 2026-11-05 at the maintainer's request. `aspect = "7:5"` always means 7 wide by 5
  tall (SPEC-145). A batch recipe such as "5×7 prints of this folder" wants 7:5 on landscape
  photos and 5:7 on portrait ones, which today takes two recipes and a hand sort. Add one optional
  key (for example `orientation = "match"`). Leaving it off keeps SPEC-145's meaning, so no
  existing recipe or golden changes. Design decides what a square image gets, the key's name, and
  the refusals. ⚠ `pad` to an aspect has the same question: decide it here, or name it in `pad`'s
  frame. Named presets (`"5x7"`, `"square"`) stay out of the recipe format: a ratio is
  unambiguous, and presets belong to the page's buttons (STAGE-060) and a docs table. After
  SPEC-145. SPEC-151's frame (2026-11-06) named this entry for `pad`: its aspect means W wide by H
  tall as crop's does, and this entry's spec adds the key to both ops with one rule.
  **Moved here from STAGE-058 on 2026-11-11** (maintainer ruling at SPEC-160's frame): the page's aspect
  presets are this key's first user, and it changes no shipped output, so STAGE-058 closes without it.
  **Ahead of SPEC-161 (maintainer ruling 2026-11-22, at SPEC-161's frame):** the page's presets emit
  `aspect`, not a box, so a recipe copied from the page reads `aspect = "3:2"` and works on any
  photo. To work on a folder of mixed photos it needs this key, so SPEC-161 emits it and this
  entry builds first. Builds after the STAGE-063 P1 fixes ship.
- [x] **SPEC-161** (merged 2026-11-27, PR #273) — [M] **Crop on the page.** Free-form and aspect-preset crop over
  the preview, emitting a `crop` step ahead of `resize` in both `pixelRecipe` and `cliRecipe`
  (`integrations/ddphotos/edit/recipe.js`): an untouched preset as an `aspect` (with
  `orientation = "match"` unless the photo is square or the preset is 1:1), a placed box as four
  fractions. Parity rows for each preset, plus the
  4× replay. ⚠ The page's existing "Made smaller to fit this photo" watermark logic runs after
  the crop. Check that a crop which shrinks the image re-triggers it.
  ⚠ **The page takes the photo's size from wasm `info()`, which reports the stored size.** For
  an EXIF-rotated JPEG that is 1600×1071 when the output is 1071×1600, so `planEdit` predicts
  landscape and sizes the watermark for it. Crop coordinates must live in the space `auto-orient`
  produces. This is a page workaround and belongs to this spec, not an `info()` bug: native
  `crustyimg info` reports the stored size too, and wasm `info()` is its twin. Found in SPEC-142's
  design; rows 15–16 of its harness pin the transposed prediction. Harmless today, because
  photogen publishes WebP copies that are already oriented.
  **Split at frame (2026-11-22):** SPEC-161 is the half Node can test: `recipe.js`'s crop model,
  the oriented-size fix, the parity rows and the 4× replay. The crop mode is the next entry.
  **Designed 2026-11-26:** 35 crop rows, 17 replay rows within the new DEC-118 (box exact at an
  integer multiple except at an `f64` tie, aspect within 1 px; PSNR floors 53.5/59 dB that a
  one-pixel shift falls below), N4 and N5; no Rust change, 0 B of wasm.
  **Ruled 2026-11-22:** an untouched preset emits `aspect` plus the orientation key (readable and
  reusable), and a dragged box emits a box. See SPEC-161's "Maintainer rulings". After the
  orientation-key entry above.
- [x] **SPEC-164** (merged 2026-11-27, PR #274) — [M] **Crop on the page: the crop mode.** The second half of the entry
  above, split at SPEC-161's frame. A "Crop" button shows the oriented base image (rendered once at
  load by SPEC-161's worker) with a DOM box over it; dragging renders nothing, and "Done" schedules
  one finished preview. Preset buttons (1:1, 4:5, 3:2, 16:9) that follow the photo's orientation,
  with a swap, and emit `aspect` until the box is dragged; Pointer Events with `touch-action: none`; a focusable box that arrow keys move and
  Alt+arrow resizes; a live size line. The CLI panel says to run the recipe on the original or any
  file at least as large as the copy (a smaller one gives a smaller output, or a refused watermark).
  Calls SPEC-161's `recipe.js` functions and adds no recipe logic. Its browser check is the
  "Test-bed round and README" entry. After SPEC-161. See SPEC-161's `## Frame` for the interaction.
  **Split at frame (2026-11-27):** SPEC-164 is the half provable before the DOM exists: the crop
  mode's state machine and box geometry as pure `recipe.js` functions (`toCopyDelta`, `moveBox`,
  `resizeBox`, `MIN_CROP`, `cropReducer`, `sizeLine`) with a Node table, the CLI panel's
  smaller-file sentence, and an in-repo headless-Chrome check of the edit page (`tests/ddphotos_page.mjs`,
  in CI's `ddphotos-parity` job). The DOM is the next entry. See SPEC-164's `## Frame`.
  **Ruled 2026-11-27:** all six frame recommendations accepted (split; `MIN_CROP = 64`; swap twice
  stays explicit; crop mode updates only the size line; the check in the advisory job; README crop
  rows with the DOM entry). See SPEC-164's "Maintainer rulings".
  **Designed 2026-11-27:** six functions with a `{ crop, preset, drag }` reducer, 153 Node rows, a
  headless check H1–H8 with a shared `scripts/lib/chrome.mjs`. Finding: `MIN_CROP = 64` still lets
  thin resized strips refuse a watermark (69 of 1,260 runs); put to the maintainer, ruling kept.
  **Ruled on the design (2026-11-27):** keep `MIN_CROP = 64`; the watermark-fit entry takes the
  width-plus-margin case and lands before the DOM entry.
- [x] **SPEC-165** (merged 2026-11-28, PR #275) — [M] **The watermark's fit on a small or thin crop.** `watermarkSize`
  (`integrations/ddphotos/edit/recipe.js`) caps the mark to 90 % of the width and a tenth of the short
  side, but not to the engine's 5 % coverage limit, and the margin (`round(outLong × 0.02)`) is never
  checked against the short side. Without a crop the outputs are at least 400 px and neither was
  reached; a dragged box reaches both. Driven at SPEC-164's frame with native `apply` on the 1600×1071
  fixture: "© 2026 Jane Doe" at Medium is refused on square boxes of 1–13, 20–25, 30–35, 40, 41 and
  50 px (`the mark would cover 5.08 % of the 50×50 px image … the limit is 5 %`), and a 1600×20 strip
  at Large is refused on its 32 px margin. None above 50 px on the sweeps run (measured, not a bound).
  SPEC-164 recommends a 64 px minimum box on the page as a stopgap; this entry makes the page predict
  the engine instead. Parity rows for each refusal kind, with literals.
  **Found at SPEC-164's design (2026-11-27): a third refusal kind.** A thin *vertical* strip resized
  below its long edge refuses on the mark's width plus one margin against the output's width, even
  at a 64 px box: `P 64x1600 @400 -> 16x400` gives `the 23×2 px mark plus its 8 px margin does not
  fit inside the 16×400 px image` (69 of 1,260 runs refused at 64; 122 the smallest clean short side
  over that sweep; a 120-character text still refused at 192). No copy-pixel minimum covers every
  text, because the output is resized after the crop, so this entry must predict it.
  **Ruled 2026-11-27:** `MIN_CROP` stays 64 (a usability floor, not a watermark guard), and this
  entry lands **before** the crop mode's DOM entry, the first change that lets a user draw such a box.
  **Reserved: SPEC-165** (2026-11-27, frame prompt `specs/prompts/SPEC-165-frame.md`).
  **Framed 2026-11-27: GO at [M].** Over 37.7M planned runs, 465,951 refused (0 without a crop), and
  97.6 % have no size that fits. The page asks the engine (a wasm export, +697 B brotli) with 2 px of
  headroom, because the CLI recipe on a 3.75× original refused a mark the copy accepted (driven 30/30).
  **Ruled 2026-11-28:** when nothing fits, Make is blocked with a sentence naming the fixes, turning
  the watermark off among them. The mark is never silently left off. See SPEC-165's `## Frame`.
  **Designed 2026-11-28:** a verdict export `watermarkRefusal` (+966 B brotli), called by `planEdit`
  through a callback that the worker satisfies with a new `plan` message. A blocked plan disables
  Make, with the reason beside it, and renders nothing without the mark. 15 fit rows, 3 replay rows
  (R18 and R19 are blocked on 3.75× landscape and portrait originals), 5 export rows and 3 page rows.
- [x] **SPEC-166** (merged 2026-11-28, PR #276) — [S] **Crop on the page: the stale Make, the double Make and the stale drag.** The second half of the entry
  above, split at SPEC-164's frame. The Crop button and the box over the oriented base (`meta.bytes`,
  shown at copy size and scaled by CSS), the preset, Swap, Reset and Done buttons, Pointer Events with
  `touch-action: none` on the box and handles, arrow keys and Alt+arrow, ARIA (`role="group"` box,
  `aria-pressed` presets, a polite `role="status"` on settle), the live size line and the live
  "Made smaller to fit" note, all calling SPEC-164's functions with no logic of their own. The
  README's Crop row and the reworded "No crop …" limit. Its rows go on SPEC-164's headless check:
  drags (pointer and touch), keys, the render count across a drag and Done, and the drag mutants
  (ratio not applied, ratio from the finished preview, per-move rounding, a drag that renders, Done
  not clearing the pointer state). ⚠ Alt+Left/Right are Back/Forward in Chrome on Windows and Linux:
  design checks the page can keep them. After SPEC-164 and the watermark-fit entry above.
  Found at SPEC-164's verify: a Swap or a key press during a drag leaves `drag.start` stale, so the DOM
  entry decides whether they end the drag or are ignored mid-drag.
  Found at SPEC-165's verify: `makeCopy` shows a copy made from an earlier form after the form changes, so the DOM entry also drops a Make reply whose plan is stale (`edit-page-stale-make-result`).
  **Reserved: SPEC-166** (2026-11-28, frame prompt `specs/prompts/SPEC-166-frame.md`).
  **Split at frame (2026-11-28):** SPEC-166 is the half that draws no box, [S]: `makeCopy` drops a reply made
  from an earlier form, Make stays disabled while a copy encodes (both driven on `main`), `cropReducer` ends a
  drag on any action that changes the crop (Swap, keys), and `DDPHOTOS_EDIT_DIR` lets both harnesses run a
  scratch copy. The box is the next entry. See SPEC-166's `## Frame`.
  **Ruled 2026-11-28:** all five frame recommendations accepted (split; arrows plus a focusable corner,
  no Alt; `pointercancel` keeps the last move; a dropped Make shows a note; Crop disabled while a copy
  encodes). See SPEC-166's "Maintainer rulings".
  **Shipped 2026-11-28 as the split half** (PR #276, verify APPROVED at `268f730b`, DEC-120): the scope text above is the
  pre-split entry; the box, presets and keys moved to the crop-box entry below.
- [x] **SPEC-167** (merged 2026-12-03, PR #277; punch list PR #279) — [M] **Crop on the page: the crop box.** The second half of the entry above, split at
  SPEC-166's frame. The Crop button and the box over the oriented base (`meta.bytes`), presets, Swap, Reset and
  Done, Pointer Events with `touch-action: none` and `setPointerCapture`, keys, ARIA, the live size line and the
  live note from a `plan` per move (0.4 ms median at SPEC-166's frame), Crop disabled while a copy encodes, handle
  hit areas inside `.frame` (a corner on the image's edge was not hit in the prototype), and the README's Crop
  row and reworded "No crop …" limit. Its page rows and mutants are planned in SPEC-166's `## Frame` (D1–D5,
  D2b, T1–T4, K1–K4, O1–O3, E1, B1, A1; M1–M5, M9–M13). After SPEC-166. Key binding per SPEC-166's maintainer
  question 2. Found at SPEC-166's verify: in `makeCopy`, the `edit.blocked` return comes before the generation
  check, so a stale plan that says blocked draws the old form's block, with no note, until the next preview plan
  replaces it. A format change schedules no preview, so it can stay until the next input. No copy is made. It
  belongs with this entry's latest-plan check (DEC-120 rule 4). Optional, from the same verify: H14 prints its
  measured make time only on a failure. Printing it on a pass too would show how close a slow CI runner is to the
  200 ms bound.
  **Reserved: SPEC-167** (2026-12-02, frame prompt `specs/prompts/SPEC-167-frame.md`).
  **Framed 2026-12-02: GO at [M], no split.** Prototyped on a scratch copy and driven headless: 10 of its 29 page
  rows and 10 of its 15 mutants were driven through `DDPHOTOS_EDIT_DIR`. The stale "blocked" plan was driven on
  `main`: the old form's block showed for 203 ms with no note. The fix is the generation check above `showFit`
  (row H22). DEC-120 rule 4 is settled as that check: no live-plan check, because the worker replies in order and
  M13 is vacuous. The corner miss has two causes, `.frame`'s 8 px radius and the box's 2 px border, and the fix
  was driven (E1). New: Crop must cancel a pending preview (C2). B takes H14's time on a pass. See SPEC-167's
  `## Frame`.
  **Ruled 2026-12-02:** all five frame recommendations accepted: one spec at [M]; DEC-120 rule 4 amended to the
  `makeCopy` generation check (H22); no Escape binding; key steps of 1 and 10 copy pixels; H23 taken. See SPEC-167's
  "Maintainer rulings".
  **Shipped 2026-12-04:** PR #277 merged 2026-12-03 as `9d43738a` before verify; verify's punch list (4 wording items) merged as PR #279, `085859a1`. Findings filed: the idea `crop-box-loose-ends` and the entry "Make H14 hold on CI" below.
- [x] (moved to STAGE-059, 2026-12-09, maintainer) — [S] **Straighten on the page.** An angle control
  emitting a `rotate` step in `crop-to-fit` mode. It is now STAGE-059's last entry.
- [ ] (not yet written) — [S] **Test-bed round and README.** Rerun the test bed's browser
  checks on all three servers with the crop control. Update the README and the CLI panel's
  wording. Record the wasm size delta.
- [x] (folded into SPEC-161) — [S] **Label the parity harness's table checks.** The three P5 checks
  (rows 4, 8, 12) all print `P5:`, so the closing count line shows `P5, P5, P5` and cannot say
  which recipe text moved. A comment in `tests/ddphotos_parity.mjs` also says "P1-P5" though there
  is no P1. Give each check its own label and fix the comment; no behaviour change. Found by
  SPEC-142's re-verify. Do it alongside the crop spec's first harness rows, not on its own.
- [x] **SPEC-169** (merged 2026-12-09, PR #284) — [S] **Gate the slim wasm bundle's size.** The page ships the slim build
  (`--no-default-features --features avif`, `pkg-slim`), but the CI size gate
  (`scripts/lib/wasm-artifact.mjs`, used by `demo-assemble.mjs` and `npm_smoke.mjs`) measures only
  the full build. `just wasm-size` on the slim build reports (raw 4,147,159 B, brotli 833,239 B at
  SPEC-161's frame) but asserts nothing, so this stage's "stays inside its size gate" criterion has
  no gate for the bundle the page actually loads. Add a slim baseline and tolerance, or say in the
  Success Criteria that the full build's gate stands in for it. Found at SPEC-161's frame.
- [x] **SPEC-168** (merged 2026-12-04, PR #281) — [S] **Make H14 hold on CI.** H14 ("a copy that lands inside the debounce is not shown")
  asserts the make took under 200 ms. `took` runs from the page posting `make` to the button reading idle and
  enabled, so it is the worker's PNG encode plus the round trip. CI read 234, 241, 241, 181 and 143 ms; the Mac
  reads 102–126 ms. Measure the reply's `r.ms` against `took` on CI first. The row really tests order (the reply
  lands before the debounced preview), so asserting that order may beat a time bound; SPEC-166 named a smaller
  copy as the fallback. Found at SPEC-167's build and verify.

**Count:** 11 resolved (9 shipped specs, 1 folded, 1 moved) / 0 active / 1 pending — re-derived 2026-12-09 when straighten moved to STAGE-059, over the file, with `/usr/bin/grep -c '^- \[x\] \*\*SPEC-'` (9), `/usr/bin/grep -c '^- \[x\] (folded'` (1), `/usr/bin/grep -c '^- \[x\] (moved'` (1), `/usr/bin/grep -c '^- \[ \] \*\*SPEC-'` (0) and `/usr/bin/grep -c '^- \[ \] (not yet written)'` (1)

## Design Notes

- **The page edits a preview, the CLI runs on the original.** This is why STAGE-058's unit
  DEC exists, and why the parity test replays at 4× size. A pixel crop that passes at 1× and
  fails at 4× is exactly the bug this stage must not ship.
- **Step order on the page is fixed:** `auto-orient` → `rotate` → `crop` → `resize` →
  `watermark` → (`optimize`). It's written once in `edit.js` and asserted by the parity
  harness.

## Dependencies

### Depends on
- STAGE-058's `crop` spec and unit DEC (for crop)
- The ddphotos test bed (#227)

### Enables
- Roadmap row 6b: an editor whose edit is worth saving
- A first contact with Doug about an Edit button, with something concrete to show

## Stage-Level Reflection

*Filled in when status moves to shipped. Run Prompt 1c (Stage Ship) in
FIRST_SESSION_PROMPTS.md to draft this.*

- **Did we deliver the outcome in "What This Stage Is"?** <yes/no + notes>
- **How many specs did it actually take?** <number vs. plan>
- **What changed between starting and shipping?** <one sentence>
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - <one-line updates>
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - <one-line items>
