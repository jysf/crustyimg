---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes Claude plays every role. The context normally
# in a separate handoff doc lives in the ## Implementation Context
# section below.

task:
  id: SPEC-167
  type: story                      # epic | story | task | bug | chore
  cycle: design  # frame | design | build | verify | ship
  blocked: false
  priority: high
  complexity: M                    # S | M | L  (L means split it)

project:
  id: PROJ-017
  stage: STAGE-060
repo:
  id: crustyimg

agents:
  architect: claude-opus-5-5
  implementer: claude-sonnet-5-5     # usually same Claude, different session
  created_at: 2026-12-02

references:
  decisions: [DEC-110, DEC-118, DEC-119, DEC-120]
  constraints: []
  related_specs: [SPEC-161, SPEC-164, SPEC-165, SPEC-166]

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-060's <capability>". Optional; null is acceptable.
value_link: "STAGE-060's crop on the page: a photo owner places a crop box over the upright photo by pointer, touch, keys or preset, and Make copies that crop, or blocks with the reason"

# Self-reported AI cost per cycle. Each cycle (design, build, verify,
# ship) appends one entry to sessions[]. Totals are computed at ship.
# Record a REAL tokens_total for metered cycles (build/verify): the
# orchestrator fills it from the Agent result's subagent_tokens at ship
# (or /cost interactively). Only un-metered cycles (design/ship main-loop)
# may be null-with-note. `just cost-audit` enforces this on shipped specs.
# See AGENTS.md §4 and docs/cost-tracking.md. interface: claude-code |
# claude-ai | api | ollama | other.
cost:
  sessions:
    - cycle: frame
      date: 2026-12-02
      model: claude-opus-5-5
      interface: claude-code
      tokens_total: 11951268
      tokens_breakdown:
        input: 138
        cache_creation: 215936
        cache_read: 11647772
        output: 87422
      estimated_usd: 9.36
      rates: "Opus $5/$25 per MTok; cache_creation x1.25, cache_read x0.10 of input"
      note: "Measured at the last turn after the frame push, from the session JSONL found by content, deduped by message.id (max output_tokens); 67 messages, all claude-opus-5-5, no subagents. Excludes this cost commit's own turn."
  totals:
    tokens_total: 0
    estimated_usd: 0
    session_count: 0
---

# SPEC-167: Crop on the page: the crop box

## Context

The STAGE-060 backlog entry "**Crop on the page: the crop box.**" (B), split off at SPEC-166's frame. It is the
half that a person touches. SPEC-166 (A) shipped the half that draws no box:
- the stale and double Make;
- the reducer rule "an action that changes the crop ends the drag";
- `DDPHOTOS_EDIT_DIR`;
- DEC-120.

The pieces B wires together already exist:
- the recipe model (SPEC-161, DEC-118);
- the crop mode's pure functions (SPEC-164);
- the blocked plan (SPEC-165, DEC-119);
- the reply rules (SPEC-166, DEC-120).

**Today** a photo owner can resize, watermark and re-encode a copy of a published photo on the edit page, but can't
crop it. `readEdit` sends `crop: null` (`edit.js:205`), and nothing on the page imports the crop-mode functions.

## Goal

A photo owner presses Crop and sees the whole photo, upright, with a box over it. They place the box by dragging,
by touch, with the arrow keys or with a preset. As they go, they read the crop's size and the copy's size, and see
whether the watermark fits. Done shows the finished preview, and Make copies that crop, or is blocked with the
reason.

## Frame

Framed 2026-12-02 on today's `main` (`5fd924a2`). The prototype is a scratch copy of the page with the box added,
built from today's `edit.js`. It was driven in headless Chrome through `scripts/lib/chrome.mjs` against the slim wasm
built after the last Rust change (`5ac1834f`).

Rows were added to a scratch copy of `tests/ddphotos_page.mjs` and run through `DDPHOTOS_EDIT_DIR` against the
prototype and its mutant copies. Every number and red message below is pasted from a run. `git status --porcelain`
read 0 lines throughout.

### Verdict: GO at [M], no split

B is the top of [M]:
- about 190 lines of DOM wiring;
- 25 elements and 13 listeners;
- 29 page rows;
- 15 mutants.

SPEC-166's frame called the whole entry [L] mostly for its unknowns. This frame has removed most of them:
- 10 of B's rows and 10 of its mutants are written and driven;
- the interaction runs end to end on the prototype;
- the two open findings (the hit area and the stale blocked plan) have causes and driven fixes.

The only split that stands on its own is "pointer and presets now, keys and ARIA later" (maintainer question 1). It
would save about 6 rows, at the cost of a full cycle, and it would ship a box that a keyboard user can't place.

### What changed since SPEC-166's frame (`2cf5af99`)

`/usr/bin/git diff --stat 2cf5af99 HEAD`:
- `edit.js` +135/−63;
- `recipe.js` +16;
- `tests/ddphotos_page.mjs` +271;
- `tests/ddphotos_parity.mjs` +43.

`worker.js`, `index.html`, `edit.css` and the README are unchanged.

What A changed under B, and whether each (B) section holds:
- **`syncMake`** is now the one place that sets Make's `disabled` (`blocked || making`). B adds `|| cropMode`, and
  B's Crop button reads `making` in the same function. The prototype puts `$("crop").disabled = making` there.
- **`formGeneration`** is bumped in the form's `input` listener. B adds a bump on every crop change and on Done
  (DEC-120 rule 1).
- **`makeCopy`** checks the generation after the plan and after the make, but `showFit` runs before the first
  check. That is the stale "blocked" plan below.
- **`cropReducer`'s `endDrag`** (X32–X35). The interruptions SPEC-166 listed as "A: reducer change" are done, so B
  only wires them.
- **SPEC-166's (B) sections, re-checked on the prototype:**
  - "The live lines": holds, re-measured below.
  - "Interruptions": holds. Driven: the second pointer is ignored (T3), and `pointercancel` keeps the last move (T2).
  - "Keys": holds as ruled.
  - "Pointer and touch": holds, except the hit-area finding, which has a different cause (below).
  - "The render count": holds.
  - "Display and orientation": holds, with the same numbers to the pixel.
  - "ARIA and docs": holds, with the revisions below.
- **One correction.** SPEC-166's frame says the portrait and square photos are "there". They are in
  `tests/fixtures/ddphotos/`, but the page check's fake site (`buildSite`) serves only W, R and T. B adds
  `photo_portrait.webp` (P) and `photo_square.webp` (S) to it.
- **Ids.**
  - A used H12–H21, X32–X35, M6a–M8b and M14, so the B ids SPEC-166 planned (D1–D5, D2b, T1–T4, K1–K4, O1–O3,
    E1, A1; M1–M5, M9–M13) are free in `ddphotos_page.mjs`.
  - **`B1` clashes**: `tests/ddphotos_parity.mjs:1696` labels a compare row `B1 one pixel off by 2`, and both
    harnesses print into the same CI job. So the blocked-box row is **NF1**.
  - The ids this frame adds are D6, C1–C6 and H22–H23, and mutants M12b and M15–M18. None are used in either
    harness or in SPEC-164–166's mutation tables.

### The two verify findings

**The stale "blocked" plan: driven on today's page, and fixed on a scratch copy.**
- The setup is T at 400 px with the watermark on and centred, where the mark fits. In one tick the position is set
  to bottom right, where no size fits, and Make is clicked: Make is still enabled, because the preview's debounce
  hasn't run. As Make's `plan` message is sent, the position goes back to the centre.
- A `MutationObserver` on `#make-blocked` and `#error` read:
  - **today:** `[[3,"BLOCKED",""],[206,"clear",""]]`. The old form's block shows 3 ms after the click, with no
    note, until the debounced preview's plan clears it 203 ms later. No copy is made (`make: 0`).
  - **with the fix:** `[[3,"clear","note:The form changed whi…"], …]`. The block is never drawn, and the stale-copy
    note shows, as H16 does for a stale plan that isn't blocked.
- In this driven path the block lasts one debounce. The stage entry says a format change can keep it "until the next
  input". That case wasn't driven. A format change doesn't change the fit, so a block drawn there would be right for
  the form on screen; only the missing note would be wrong.
- **Fix:** in `makeCopy`, move the `generation !== formGeneration` check above `showFit(edit)`. A stale plan then
  draws nothing and shows `STALE_COPY`.
- **Row H22**, "a stale plan's block is never shown". It is green on the prototype, and red under M15 (today's
  order) with the message pasted under "Rows and mutants".
- **DEC-120 rule 4 ("a plan reply is drawn only if it is the latest one sent"): settle it as a generation check in
  `makeCopy`, and no sequence check on the live plans.**
  - There is one worker, and it replies in the order it was asked. Every plan sent in crop mode (per move, per key,
    per form input) is sent after the change it describes.
  - So the last plan reply to arrive is always the latest one sent. Any reply drawn before it is replaced, within
    the same task queue, by a reply for a later state.
  - The only plan that can describe a form no longer on screen *after the latest reply has landed* is one whose
    form changed while it was in flight and that no later plan has yet replaced: `makeCopy`'s plan, inside the
    preview's 200 ms debounce. That is exactly the finding.
  - Suggested wording for rule 4: "A plan reply is drawn only for the form it was asked for: `makeCopy` checks the
    generation before it draws its plan. The live plans in crop mode need no check of their own, because the one
    worker replies in order and each later state sends a later plan."
- **M13** (the live plan's latest-sent check removed) **stays vacuous.** Driven: under M13 every row reads the same
  as on the prototype (pasted below). SPEC-166's frame suspected this, and the FIFO argument above is why. It is
  recorded as an equivalent mutant, not a row. The plan-reply mutant that does go red is M15, which is the
  finding's path.
- **H23** (optional, not driven): the same as H22 with a format change in place of the second position change. It
  pins that the stale-copy note shows there too.

**H14's time on a pass: B takes it.** It is one line: print `the make took N ms` on H14's PASS line as well. A
slow CI runner then shows how close it is to the 200 ms bound before it fails.

### The live lines

- **Re-measured on the prototype.** This is the time from `pointermove` to the size line changing: the reducer,
  the `plan` round trip and the DOM write. Over 10 moves on W it read `[1.4, 0.9, 0.9, 0.8, 0.9, 0.7, 1, 0.8, 0.8,
  0.8]` ms (median 0.85). SPEC-166 measured 0.4 ms for the plan alone.
- **Choice (a), a plan on every move: confirmed.** A pointer moves every 8–16 ms, and the whole round trip is under
  1.5 ms. The queued case (674 ms behind an encode) can't occur in crop mode: Crop is disabled from Make's click
  until its `finally` (C1), and Make is disabled in crop mode (C3).
- **A box where no size fits, during a drag, driven on T at 400 px** (row NF1, green on the prototype):
  - The whole photo, `64 × 1600 · the copy will be 16 × 400`, is BLOCKED on entry. The sentence shows, Make is
    disabled, and `#wm-capped` is hidden.
  - The nw corner dragged 100 CSS px down gives `Crop 64 × 1363 … · the copy will be 19 × 400`, which fits (capped).
  - Back up to the top, `Crop 64 × 1600 … 16 × 400` is BLOCKED again, live and mid-drag.
  - A data point from M1's run: `64 × 1500 → 17 × 400` is BLOCKED.
  - After Done, the preview is the published photo, Make stays disabled, and the renders are unchanged. This is
    SPEC-165's path.
- **On T as published (1600), no dragged box blocks.** Driven from `64 × 1363` down to `64 × 83`, every box fit,
  capped. So the blocked state is reached by a size and a box together, not by the box alone.

### Keys

Driven on the prototype through CDP `Input.dispatchKeyEvent`, on W at "As published", with the 4:5 box clamped at
x 261:
- **The arrows on the box** → `key-move` with `{dx, dy}` of ±1, and Shift for ±10:
  - Left: x 261 → 260;
  - Shift+Left: → 250.
- **The arrows on the focused bottom-right corner** → `key-resize` with the same deltas:
  - Left: w 1339 → 1338;
  - Shift+Up: h 1071 → 1061.
- **The step is in copy pixels, not CSS pixels.** The reducer takes photo pixels and the size line counts them, so a
  press changes the line by exactly 1 or 10. On W at 1200 × 900 CSS px, one press is about 0.5 CSS px on screen.
  Recommended; the alternative, `toCopyDelta(1, ratio)` (2 photo px per press on W), would make the line jump
  unevenly.
- **Alt, Ctrl and Meta with an arrow are not handled and not `preventDefault`ed,** so the browser's own shortcuts
  keep working. Design drives one such press and checks that the box doesn't move.
- **Focus.**
  - Crop moves focus to the box.
  - Driven Tab order from there: the box, the corner, Crop, 1:1, 4:5, 3:2, 16:9, Swap (skipped while disabled),
    Reset, Done, then the form.
  - Done returns focus to Crop (driven: `document.activeElement.id` was `crop`).
- **Escape: no binding.** No revert exists to give it ("Cancel" would be a new reducer action), and the rulings list
  none. Recommended; see the maintainer questions.
- **Rows:**
  - K1, an arrow moves 1;
  - K2, Shift+arrow moves 10;
  - K3, an arrow on the corner resizes;
  - K4, a key with nothing to move (the box at an edge) sends no plan and leaves the line;
  - K5, Alt+Left does nothing to the box.

  Each reads the box from its inline style and the size line, never from a hook.

### Pointer and touch

Re-driven on the prototype through `chrome.mjs`. Each result matches SPEC-166's frame to the pixel:
- **Mouse (D1):** 4:5 on W at 800 (ratio 0.51499), 10 moves totalling −60 CSS px: x 130 → **13**.
- **30 moves of 1 CSS px (D3):** → **71**, rounded once from the start.
- **900 CSS px past the edge (D6):** clamps at **261**, so pointer capture works headless.
- **Touch (T1):** 1:1 on W, 10 moves of −5 CSS px: x 264 → **167**. The events were `pointerdown`, `pointermove`
  and `pointerup`, all of type `touch`.
- **`touchCancel` (T2)** after −20 CSS px: `pointercancel`, and the box **kept** the move (x 128).
- **A second pointer (T3):** a mouse held on the box, then a touch moved 50 CSS px: the box was unchanged.
- **`touch-action: auto` (T4, M9):** a vertical touch drag fired `pointercancel` on its own, scrolled the page 110
  px, and didn't move the box.

**The hit-area finding has a different cause from the one SPEC-166 suspected, and there are two parts to it.**
- Driven with the whole-photo box (Reset), which puts the box's bottom-right corner on the image's corner.
  `elementFromPoint` at 1, 2, 4, 6 and 10 px inside that corner returned `FIGURE`, `FIGURE`, `SPAN.h:se`,
  `SPAN.h:se` and `SPAN.h:se`. The result was the same whether the handle sat inside the box or was centred on its
  edge.
- **Cause 1: `.frame`'s `border-radius: 8px` with `overflow: hidden`** (`edit.css:208-214`). The rounded corner
  clips hit testing within its arc. Two px in from both edges lies outside an 8 px radius (√(6² + 6²) ≈ 8.5).
- **Cause 2: the box's 2 px border.** With the radius set to 0 while cropping, the press 2 px inside the corner
  landed on `.crop-box`'s own border, which belongs to the box. So it moved the box (clamped, no change) instead of
  resizing it. E1 read `{"x":0,"y":0,"w":1600,"h":1071}`, expected `{"x":0,"y":0,"w":1503,"h":974}`.
- **The fix, driven green:**
  - `.frame` gets `border-radius: 0` while cropping, through a class set on entry and cleared on Done;
  - the box draws its edge as an inset `box-shadow`, not a border, so the handles reach the box's edge;
  - handles sit inside the box (24 px corners, 12 px sides), so `overflow: hidden` never clips them.

  E1 is green on that. M12 (the radius restored) and M12b (the border restored) each turn E1 red.
- **A thin box has little room for its handles (design item, not a row).** On T, the box is 27 CSS px wide at 1200
  × 900. The 24 px corners and the 12 px side handles cover all but about 3 px of its width, and the side handles'
  24 px insets exceed it. The nw corner still resized T (NF1). Design sizes the handles to the box, for example
  `min(24px, 33%)`, and drives a move on T.
- **What the headless check can't see** (unchanged from SPEC-166): a real finger's slop and inertia, iOS's
  edge-swipe Back, Android's pull-to-refresh, pinch, the OS losing focus, and real browser shortcuts. These go on
  the test-bed checklist, never in build criteria.

### Crop mode and Make

Every transition, and what Make and Crop show:
1. **Into crop mode** (Crop, when not making):
   - the mode is set, then `syncMake()` disables Make;
   - Crop reads `aria-pressed="true"` and stays enabled, since it toggles;
   - **a pending preview debounce is cancelled.**
     - New, and driven: a size change 20 ms before Crop otherwise lets the 200 ms timer fire inside crop mode and
       render a preview, which breaks SPEC-164's "crop mode updates only the size line".
     - Row C2. Mutant M16 (no `clearTimeout`) is red.
   - one live plan draws the size line.
2. **Out by Done, or Crop pressed again:**
   - `done` is dispatched, and the gesture is cleared;
   - the generation is bumped;
   - `syncMake()` runs, so Make comes back unless the plan is blocked;
   - one preview is scheduled (D4: preview 3, then 4);
   - focus returns to Crop.

   Rows D4, C3 and NF1.
3. **While blocked:** entering keeps Make disabled, and the blocked sentence updates live. Done shows the published
   photo with the sentence, and renders nothing (NF1).
4. **While making:** Crop is disabled from the click, before the plan, through `making = true; syncMake()`, until
   `makeCopy`'s `finally`. So no crop mode can start while a copy encodes, and no plan queues behind an encode.
   - Driven: Crop read `disabled` 50 ms after an AVIF `make` was sent, and enabled after the copy (C1).
   - M11 (Crop never disabled) is red.
5. **A make reply landing after Done.** It can't come from a make started before crop mode, because Crop was
   disabled. A make started after Done is made from the crop on screen, under the post-Done generation, and is
   shown. C4 is the control: Done, then Make before the debounce, shows `<crop's size> · JPEG`. Planned, not driven.
6. **Form input in crop mode:**
   - the generation is bumped;
   - a live plan updates the size line and the fit;
   - no preview is scheduled (prototype: `if (cropMode) planLive()`).

   C5: a size change in crop mode changes the line, and the renders are unchanged. Planned, not driven.
7. **Enter in a text field in crop mode.** Implicit submission does nothing when the form's default button is
   disabled (the HTML standard's rule). Design drives it (C6), and `makeCopy` also returns at once in crop mode, as
   a guard like `if (making)`. Planned, not driven.
- **The crop-change generation bumps (DEC-120 rule 1) are unobservable on their own.** A copy can't be in flight
  across a crop change: Crop is disabled while making, and Make is disabled in crop mode. Done's bump covers the
  exit. So M18 (no bump on a crop change) is an **equivalent mutant**. Keep the bump as ruled, because it costs one
  line and keeps rule 1 true if a later spec lets Make run in crop mode. This was reasoned, not driven.

### The render count, display and orientation

- **Renders on W, driven:**
  - load: `{"load":1,"preview":1,"make":0}`;
  - size 800: preview 2;
  - entering crop mode: unchanged;
  - a drag held 700 ms after its last move: unchanged (D2b);
  - presets and keys: unchanged;
  - Done: preview 3; a second Done: preview 4 (D4).

  P and R get the same pair of rows (planned; their boxes are driven below).
- **DPR 2, driven once:** the same ratio (0.514990234375), and identical boxes for D1 (13), D3 (71), the clamp
  (261) and the keys. Both sides of the ratio are CSS px, so nothing changes. One row (D7) runs D1 at
  `deviceScaleFactor: 2`.
- **R in oriented space, driven.** `#crop-base` is 1071 × 1600 at ratio 0.421875.
  - 3:2 → `{"x":2,"y":0,"w":1067,"h":1600}`, read as "Crop 2:3, 1067 × 1600 of 1071 × 1600".
  - 1:1 → y 264, and +40 CSS px down → y 359.
  - Swap from 2:3 → `{"x":0,"y":443,"w":1071,"h":714}`, read as "Crop 3:2".
  - **P is identical to R** on every line.
- **S:**
  - 3:2 → `{"x":0,"y":178,"w":1071,"h":714}`; Swap → `{"x":178,"y":0,"w":714,"h":1071}`;
  - 1:1 is the whole photo, and a 40 px move moves nothing.
- **Rows:** O1 R, O2 P, O3 S, each with 3:2 then 1:1 and back (trap 20). Each reads `location.href`,
  `#crop-base`'s `naturalWidth × naturalHeight` and the size line (trap 22).

### ARIA and docs

SPEC-166's list holds under the ruled keys, with these revisions:
- **Crop:** `<button id="crop" aria-pressed>`.
- **The presets:** `aria-pressed` is true only while `state.preset` equals the button's pair.
- **Swap** is `disabled` when `cropReducer(state, {type:"swap"}) === state`, driven: it was skipped in Tab order on
  a dragged box.
- **The box:** `role="group"`, `aria-roledescription="crop box"`, `aria-label="Crop box"`,
  `aria-describedby="crop-help"`, `tabindex="0"`.
- **Only the bottom-right corner is focusable:** `tabindex="0"`, `aria-label="Bottom-right corner"`,
  `aria-describedby="crop-help"`. The other 7 handles have no role and no tabindex.
- **`#crop-base`** gets `alt=""`. The group carries the label, and the caption already names the photo.
- **`#crop-help`:** "Arrow keys move the box, Shift for 10 pixels. Arrow keys on its bottom-right corner resize
  it."
- **`#crop-status`:** `role="status"`, visually hidden. It repeats the size line on settle: `pointerup` or
  `pointercancel`, a preset, Swap or Reset, and a key after 300 ms without another. Driven: after `pointerup` it
  read the size line, and 400 ms after the keys it read `Crop 1338 × 1061 of 1600 × 1071 · the copy will be 800 ×
  634`.
- **New: `#make-blocked` already has `role="status"`,** so in crop mode it also announces each time a drag crosses
  into or out of "no size fits". That is acceptable: it is the one change a screen-reader user must hear. Design
  confirms it fires only on a change.
- **README** (`integrations/ddphotos/README.md`):
  - **A new row after Size:** "| **Crop** | Crop shows the whole photo, upright, with a box over it. Drag the box or
    its edges and corners, or pick 1:1, 4:5, 3:2 or 16:9; a preset follows the photo's orientation, and Swap turns
    it. Arrow keys move the box (Shift for 10 pixels), and arrow keys on its bottom-right corner resize it. The
    line under the photo gives the crop and the copy's size as you go, and says when the watermark cannot fit. Done
    shows the finished preview. |"
  - **The limit (`README.md:127-129`), reworded:** "**No rotate, flip, pad, trim or colour on the page yet.**
    Recipes can rotate, flip, pad and trim (`op = "rotate"`, `op = "flip"`, `op = "pad"`, `op = "trim"`), but the
    edit page offers only crop. Colour grading is planned in PROJ-015."
  - **The Preview row (`:114`):** "Live, re-rendered by the engine about 200 ms after each change (not while you
    crop: Done shows it)."
- **Behaviour sentences the build drives, each on every exit path it names (AGENTS §15):**
  1. "A drag renders nothing": `pointerup` (D2b), `pointercancel` (T2), Done mid-drag (D5), and
     `lostpointercapture` (D8, released by the check through `releasePointerCapture`).
  2. "Done shows the finished preview": from a box (D4), a preset (O1), no crop (Reset then Done, D9) and a blocked
     box (NF1, where it shows the published photo and the reason).
  3. "The line gives the crop and the copy's size as you go": pointer (D1), touch (T1) and keys (K1–K3).
  4. "A preset follows the photo's orientation": W, P, R and S, in both orders (O1–O3, plus D1's 4:5 on W).
  5. "Make is disabled in crop mode, and Crop while a copy is encoding": C3 and C1.
  6. "A plan for a form no longer on screen is never drawn": H22, and H23 if taken.

### Rows and mutants

**Page rows, all in `tests/ddphotos_page.mjs`: 29, plus H23 if taken.** "Driven" means the row was written in the
scratch harness and run.
- **Drags:**
  - D1, driven;
  - D2, mid-drag;
  - D2b, driven;
  - D3, 30 × 1 px;
  - D4, driven;
  - D5, Done mid-drag, then a move;
  - D6, the clamp past the edge, driven;
  - D7, D1 at DPR 2;
  - D8, `lostpointercapture`;
  - D9, Reset then Done.
- **Touch:** T1 a drag, T2 `pointercancel`, T3 a second pointer, T4 `touch-action`.
- **Keys:** K1–K5.
- **Orientation:** O1 R, O2 P, O3 S.
- **E1, the corner on the image's corner:** driven.
- **NF1, the blocked box on T:** driven.
- **A1, the ARIA state:** roles, `aria-pressed`, Swap's `disabled`, and the status text after a key settles.
- **Crop mode:** C1 driven, C2 driven, C3 driven, C4, C5 and C6.
- **The stale plan:** H22 driven.
- **H14's pass line** prints its time. That is not a new row.
- **The fake site** gains P and S as photos 4 and 5.

No new Node rows: B adds no `recipe.js` function. The reducer's no-op and drag-ending rows are X17, X21 and X32–X35.

**Mutants.** The fixed prototype read `ddphotos-page: 31 rows, 0 failed` (21 existing rows plus 10 prototype rows).
Every mutant below is that prototype with one edit, built by a script that asserts the edit matched once and that
the copy differs. Each was run through `DDPHOTOS_EDIT_DIR=<scratch>/m/<id>`. Each red line is pasted from the run,
with the scratch path shortened to `<scr>`.

- **M1, the ratio not applied** (`toCopyDelta(dx, 1)`). Driven. Red:
  - D1: `{"x":70,"y":0,"w":1339,"h":1071}, expected {"x":13,"y":0,"w":1339,"h":1071}`;
  - E1: `{"x":0,"y":0,"w":1550,"h":1021}, expected {"x":0,"y":0,"w":1503,"h":974}`;
  - NF1: `step 1: "BLOCKED | Crop 64 × 1500 of 64 × 1600 · the copy will be 17 × 400", expected "fits | Crop 64 × 1363 of 64 × 1600 · the copy will be 19 × 400"`.
- **M2, the ratio from the finished preview.** Catches: D1 and D3, at size 800. Not driven here; SPEC-166's frame
  drove it with D1's message.
- **M3, rounding on every move.** Catches: D3 (`70, expected 71`) and D1. Not driven here; SPEC-166's frame drove
  it.
- **M4, a drag that renders** (`schedulePreview()` in `pointermove`). Driven. Red:
  - D2b: `renders {"load":1,"preview":3,"make":0}, expected {"load":1,"preview":2,"make":0}`;
  - D4: `renders {"load":1,"preview":4,"make":0} {"load":1,"preview":5,"make":0}, expected {"load":1,"preview":3,"make":0} {"load":1,"preview":4,"make":0}`.
- **M5, Done not clearing the pointer state.** Catches: D5.
  - ⚠ With A's reducer, `done` already clears `drag`. A DOM-only M5 (the gesture kept) is therefore stray-move
    safe, and it is equivalent unless the reducer's `done` is also mutated.
  - Design drives both forms, and keeps D5 only if one of them goes red. Not driven.
- **M9, `touch-action: none` removed.** Catches: T4. Driven in the probe, not yet as a harness row: `pointercancel`
  fired on its own, `scrollY` read 110, and the box didn't move.
- **M10, `setPointerCapture` removed.** Driven.
  - **D6 stayed green.** The box reaches the clamp while the pointer is still over it, so D6 as written can't see
    capture. Design rewrites D6 to press within a few CSS px of the box's leading edge, so the pointer leaves the
    box before the clamp.
  - NF1 went red, because on T the pointer goes above the 27 px box:
    `step 2: "fits | Crop 64 × 1363 of 64 × 1600 · the copy will be 19 × 400", expected "BLOCKED | Crop 64 × 1600 of 64 × 1600 · the copy will be 16 × 400"; renders {"load":1,"preview":2,"make":0}, expected {"load":1,"preview":1,"make":0}; after Done {"blocked":false,"disabled":false,"src":"blob:http://127.0.0.1:52554/…"}`.
- **M11, Crop enabled while making.** Driven. Red, C1: `Crop disabled at +50 ms: false; after the copy: false`.
- **M12, `.frame`'s radius kept while cropping.** Driven. Red, E1:
  `{"x":0,"y":0,"w":1600,"h":1071}, expected {"x":0,"y":0,"w":1503,"h":974}`.
- **M12b, the box's edge as a 2 px border.** Driven. Red, E1: the same message.
- **M13, the live plan's latest-sent check removed.** Driven. **Green:** `ddphotos-page: 31 rows, 0 failed`. It is
  an equivalent mutant ("The two verify findings").
- **M15, `makeCopy` draws its plan before the generation check** (today's order). Driven. Red, H22:
  `the block was shown; the note is null`.
- **M16, Crop not cancelling the pending preview.** Driven. Red, C2:
  `renders {"load":1,"preview":2,"make":0}, expected {"load":1,"preview":1,"make":0}`.
- **M17, `syncMake` without `|| cropMode`.** Driven. Red, C3: `in crop mode disabled=false; after Done enabled=true`.
- **M18, no generation bump on a crop change.** Equivalent: reasoned, not driven ("Crop mode and Make").
- **Also planned, design writes and drives them:**
  - K rows: key-move and key-resize swapped (K1 and K3);
  - the Shift step ignored (K2);
  - Swap's `disabled` inverted (A1);
  - `aria-pressed` never set (A1).

The count is 15 numbered mutants: M1–M5, M9–M13, M12b and M15–M18. Ten were driven through the override (eight red,
M13 green, and M10 caught by NF1, not D6), and M9 was driven in the probe. The rest are planned.

### Sizing

- **DOM:**
  - 25 elements: Crop, 4 presets, Swap, Reset, Done, `#crop-view`, `#crop-base`, `#crop-box`, 8 handles, the
    size line, the help line, the status, and the controls' span;
  - 13 listeners: Crop, Done, Swap, Reset, a preset click, `pointerdown`, `pointermove`, `pointerup`,
    `pointercancel`, `lostpointercapture`, window `blur`, `keydown`, and the form `input` branch.
- **Code:** the prototype's `edit.js` grew by about 140 lines, `index.html` by 25 and `edit.css` by 20. No
  `recipe.js` or `worker.js` change.
- **Transitions:** 7 (the list above), plus the 8 interruptions SPEC-166 listed, which A's reducer rule now
  settles.
- **Verification matrix:**
  - inputs: pointer, touch and keys;
  - photos: W, P, R, S and T;
  - interruptions: a second pointer, cancel, capture loss, a change before Crop, and Done mid-drag;
  - the blocked state (T at 400);
  - a copy being made (C1).

  That is 29 rows and 15 mutants. Of those, 10 rows were driven here, and 10 mutants through the override.
- **[M], at its top.** SPEC-165 was [M] at $46 with a Node table and no DOM. B is mostly DOM wiring with no new
  logic, against rows this frame has already shaped.
- **The split alternative:**
  - (B1) pointer, touch, presets, Swap, Reset, Done, the live lines, the blocked state, Crop/Make, the stale plan
    and the hit area;
  - (B2) keys, the focusable corner, ARIA's live region and the README.

  B1 stands on its own: it never draws a box the page can't preview, copy or block. But a keyboard user could crop
  only by preset until B2 ships. Not recommended.

### Scope

In:
- the Crop button, the box over `meta.bytes` (as one blob URL made at load), the presets, Swap, Reset and Done;
- Pointer Events with `touch-action: none`, `setPointerCapture`, one gesture at a time, and `pointercancel` as
  `drag-end`;
- the keys as ruled;
- ARIA, as listed above;
- the live size line and fit from a plan per move;
- `syncMake` gains `|| cropMode`, and Crop is disabled while making;
- the pending preview is cancelled on entering crop mode;
- the generation is bumped on every crop change and on Done;
- `makeCopy`'s generation check moves above `showFit` (the stale "blocked" plan);
- the hit-area fix (radius 0 while cropping, an inset-shadow edge, handles inside the box);
- handles sized for a thin box;
- the README's Crop row, the reworded limit and the Preview row;
- H14 prints its time on a pass;
- the page check: P and S on the fake site, and the rows above.

Out, and where each lives:
- **The test-bed round** (all three servers) and the README's other rows: STAGE-060's "Test-bed round and README";
- **straighten:** STAGE-060's "Straighten on the page";
- **the slim bundle's size gate:** its own STAGE-060 entry;
- **Escape or Cancel to revert a crop:** not ruled. It would be a new reducer action; maintainer question 3;
- **pinch, multi-touch resize, and real-device checks** (iOS edge swipe, Android pull-to-refresh, OS focus loss,
  real shortcuts): the test-bed checklist, never build criteria;
- **a save flow, ddphotos code changes, flip, pad or trim:** settled out for this page;
- **any `recipe.js` or `worker.js` change:** none is needed. If the build finds one, it stops and reports.

### Rough build file list

- `integrations/ddphotos/edit/index.html`: the crop view, box and handles, and the tool row with the size line, help
  and status.
- `integrations/ddphotos/edit/edit.js`:
  - the crop state, `cropDispatch`, `drawCrop`, `planLive`, enter and Done, and the listeners;
  - `readEdit` sends `cropState.crop`;
  - `syncMake`;
  - `makeCopy`'s check order;
  - the form `input` branch.
- `integrations/ddphotos/edit/edit.css`: `.crop-view`, `.crop-box` with an inset-shadow edge, the handles,
  `.frame.cropping`, and a visually-hidden class.
- `tests/ddphotos_page.mjs`: P and S on the fake site, the rows above, and H14's pass line.
- `integrations/ddphotos/README.md`.
- `decisions/DEC-120-…md`: rule 4's wording, as an amendment the design writes (see the maintainer questions).
- No `recipe.js`, `worker.js`, Rust, CI or `justfile` change.

### Open questions for the maintainer

1. **Size and split.** Recommend GO at [M] as one spec. The alternative is the B1 (pointer) / B2 (keys and ARIA)
   split above.
2. **DEC-120 rule 4.** Recommend settling it as "a plan reply is drawn only for the form it was asked for:
   `makeCopy` checks the generation before it draws its plan; live plans need no check, because the one worker
   replies in order". That amends DEC-120's rule 4 text, which design writes, and needs no new DEC. The alternative
   is a `planSeq` check on live plans that no row can turn red (M13).
3. **Escape.** Recommend no binding: Tab reaches Done, and there is no revert to give Escape. The alternative is
   Escape = Done.
4. **The key step.** Recommend 1 and 10 *copy* pixels, so the line moves by exactly that. The alternative is CSS
   pixels converted through the ratio.
5. **H23.** Recommend taking it (one row, the format-change variant of H22). The alternative is H22 alone.

### Maintainer rulings (2026-12-02)

All five recommendations accepted.
1. **One spec at [M].** No split.
2. **DEC-120 rule 4** is settled as the generation check in `makeCopy`, above `showFit` (row H22). Live plans in
   crop mode get no check of their own. It is written as an amendment to DEC-120's rule 4, not a new DEC. Design
   writes the new rule 4 wording; the build edits DEC-120's file.
3. **Escape: no binding.**
4. **The key step is 1 and 10 copy pixels**, so the size line moves by exactly that.
5. **H23 is taken**: H22's case with a format change in place of the second position change.

## Inputs

- **Files to read:** `path/to/file.ext` — why
- **External APIs:** <name, docs link, auth>
- **Related code paths:** `src/some/module/`

## Outputs

- **Files created:** `path/to/new.ext` — purpose
- **Files modified:** `path/to/existing.ext` — what changes
- **New exports:** <names and signatures>
- **Database changes:** <migrations>

## Acceptance Criteria

Testable outcomes. Cover happy path, error cases, edge cases.

- [ ] Criterion 1 (testable)
- [ ] Criterion 2 (testable)

## Failing Tests

Written during **design**, BEFORE build. The implementer's job in
**build** is to make these pass.

- **`path/to/test.file`**
  - `"test description 1"` — asserts: ...

## Implementation Context

*Read this section (and the files it points to) before starting
the build cycle. It is the equivalent of a handoff document, folded
into the spec since there is no separate receiving agent.*

### Decisions that apply

- `DEC-NNN` — <one-line summary of why this matters here>
- `DEC-MMM` — <one-line summary>

### Constraints that apply

These constraints apply to the paths touched by this task (see
`/guidance/constraints.yaml` for full text):

- `constraint-id-1` — <one-line summary>
- `constraint-id-2` — <one-line summary>

### Overlap with other open work

Design writes this map from the other work's actual file lists, never from their specs or from
memory: `gh pr list --state open --json number,title,files` and `git branch -r` (diff each pushed
feature branch against `main`). Record the date and time it was taken. Open PRs keep changing, so
the build re-runs both commands at its Step 0 and records any file the map missed.

- `PR #NNN` (`<branch>`) — touches `<file>` that this spec also touches; <how they meet>
- (or: none, as of <date time>)

### Prior related work

- `SPEC-YYY` (shipped) — <one-line summary, if relevant>
- `PR #NNN` — <link, if relevant>

### Out of scope (for this spec specifically)

Explicit list of what this spec does NOT include. If any of these feel
necessary during build, create a new spec rather than expanding this one.

- **The test-bed round** on all three servers, and the README's other rows: STAGE-060's "Test-bed round and
  README".
- **Straighten:** STAGE-060's "Straighten on the page".
- **The slim bundle's size gate:** its own STAGE-060 entry.
- **Escape or Cancel to revert a crop:** not ruled, and it would need a new reducer action (Frame, maintainer
  question 3).
- **Pinch, multi-touch resize, and real-device or real-OS checks** (iOS edge swipe, Android pull-to-refresh, OS
  focus loss, real browser shortcuts): the maintainer's test-bed checklist, never build criteria.
- **A save flow, any ddphotos code change, and flip, pad or trim on the page.**
- **Any change to `recipe.js`, `worker.js`, Rust, CI or the `justfile`.** None is needed. If the build finds one, it
  stops and reports.

## Notes for the Implementer

Gotchas, style preferences, reuse opportunities.

---

## Build Completion

*Filled in at the end of the **build** cycle, before advancing to verify.*

- **Branch:**
- **PR (if applicable):**
- **All acceptance criteria met?** yes/no
- **New decisions emitted:**
  - `DEC-NNN` — <title> (if any)
- **Files this diff touches** — **list every one**, with a phrase on what changed
  in each. Not "src/foo and tests": the enumeration is what a verify cycle diffs
  the real change against, and what tells you whether every affected `DEC-*` has
  the path in its `affected_scope`. SPEC-122's Deviations claimed "`src/operation`
  and `tests/` only" and was wrong by two `scripts/` files, which left
  `affected_scope` blind; SPEC-124's build added this section by hand after that
  lesson and still listed 8 of its 9 files. It is a checklist because it is easy
  to get wrong from memory — build it from `git diff --name-only`, not recall.
  - `path/to/file` — <what changed>
- **Deviations from spec:**
  - [list]
- **Follow-up work identified:**
  - [any new specs for the stage's backlog]

### Build-phase reflection (3 questions, short answers)

Process-focused: how did the build go? What friction did the spec create?

1. **What was unclear in the spec that slowed you down?**
   — <answer>

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — <answer>

3. **If you did this task again, what would you do differently?**
   — <answer>

---

## Reflection (Ship)

*Appended during the **ship** cycle. Outcome-focused reflection, distinct
from the process-focused build reflection above.*

1. **What would I do differently next time?**
   — <answer>

2. **Does any template, constraint, or decision need updating?**
   — <answer>

3. **Is there a follow-up spec I should write now before I forget?**
   — <answer>
