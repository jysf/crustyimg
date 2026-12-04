---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes Claude plays every role. The context normally
# in a separate handoff doc lives in the ## Implementation Context
# section below.

task:
  id: SPEC-167
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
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
    - cycle: design
      date: 2026-12-02
      model: claude-opus-5-5
      interface: claude-code
      tokens_total: 25066131
      tokens_breakdown:
        input: 226
        cache_creation: 301895
        cache_read: 24619501
        output: 144509
      estimated_usd: 17.81
      rates: "Opus $5/$25 per MTok; cache_creation x1.25, cache_read x0.10 of input"
      note: "Measured at the last turn after the design push, from the session JSONL found by content, deduped by message.id (max output_tokens); 105 messages, all claude-opus-5-5, no subagents. Excludes this cost commit's own turn."
    - cycle: build
      date: 2026-12-02
      model: claude-sonnet-5-5
      interface: claude-code
      tokens_total: 15724691
      tokens_breakdown:
        input: 256
        cache_creation: 250707
        cache_read: 15411840
        output: 61888
      estimated_usd: 6.49
      rates: "Sonnet $3/$15 per MTok; cache_creation x1.25, cache_read x0.10 of input"
      note: "Re-measured at ship from the whole session transcript (found by its worktree, feat-spec-167-crop-box), deduped by message.id (max output_tokens); 118 messages, all claude-sonnet-5-5, no subagents. Covers the build, the scrollbar fix and the CI reads to the last turn. Replaces the earlier $6.32 (114 messages), whose note said both 'just before the last commit' and 'at the last turn'."
    - cycle: verify
      date: 2026-12-03
      model: claude-opus-5-5
      interface: claude-code
      tokens_total: 13950867
      tokens_breakdown:
        input: 152
        cache_creation: 225021
        cache_read: 13656727
        output: 68967
      estimated_usd: 9.96
      rates: "Opus $5/$25 per MTok; cache_creation x1.25, cache_read x0.10 of input"
      note: "Measured at ship from the whole session transcript (found by its worktree, verify-spec-167), deduped by message.id (max output_tokens); 74 messages, all claude-opus-5-5, no subagents. The session reported 13,697,320 tokens, $9.69, 73 messages; the extra message is its last turn."
    - cycle: punchlist
      date: 2026-12-03
      model: claude-sonnet-5-5
      interface: claude-code
      tokens_total: 2608263
      tokens_breakdown:
        input: 66
        cache_creation: 70452
        cache_read: 2524484
        output: 13261
      estimated_usd: 1.22
      rates: "Sonnet $3/$15 per MTok; cache_creation x1.25, cache_read x0.10 of input"
      note: "Re-measured at ship from the whole session transcript (found by its worktree, fix-spec-167-punch), deduped by message.id (max output_tokens); 32 messages, no subagents. The session self-reported 1,437,463 tokens, $0.79 over 19 messages, measured before its last turns; this equals the orchestrator's measurement."
    - cycle: ship
      date: 2026-12-04
      model: claude-sonnet-5-5
      interface: claude-code
      tokens_total: 3130694
      tokens_breakdown:
        input: 68
        cache_creation: 85700
        cache_read: 3027688
        output: 17238
      estimated_usd: 1.49
      rates: "Sonnet $3/$15 per MTok; cache_creation x1.25, cache_read x0.10 of input"
      note: "Measured after the ship push, from the session JSONL found by its worktree (docs-spec-167-ship), deduped by message.id (max output_tokens); no subagents. Excludes any later cost-only commit's turn."
  totals:
    tokens_total: 72431914
    estimated_usd: 46.33
    session_count: 6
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

## Design

Designed 2026-12-02 on `main` at `38776ae5`. The prototype is a scratch copy of today's page with the box added
(`index.html` +46/−1, `edit.css` +80, `edit.js` +199/−12; no `recipe.js` or `worker.js` change). The page check is a
scratch copy of `tests/ddphotos_page.mjs` with the 37 rows below. Both were driven in headless Chrome through
`scripts/lib/chrome.mjs`, against the slim wasm from SPEC-166's build worktree
(`feat-spec-166-stale-make/target/ddphotos-parity/pkg-slim`, built 2026-11-28 20:58, after the last Rust change
`5ac1834f` at 16:06 the same day; `crustyimg_bg.wasm` sha1 `4a3e2c2f…`). The prototype reads
`ddphotos-page: 58 rows, 0 failed` (21 existing rows and 37 new), in 83 s. Run once behind a proxy that holds every `.html` body back by
1,500 ms (trap 22), it reads the same, in 155 s. Every red message below is pasted from a run,
with the scratch path shortened to `<scr>` and the server's port to `<url>`. `git status --porcelain` read 0 lines
throughout.

### Design corrections to the frame

1. **`#make-blocked` does not change "only on a change" (frame check 6).** Driven on the prototype with today's
   `showFit`: a drag on T at 400 that crosses once from blocked to fits, then moves five more times, gives
   **6 mutation records** on `#make-blocked`. `showFit` sets `hidden = true` on every plan that fits, and setting a
   reflected boolean attribute to its present value still queues a record. While blocked, `hidden = false` removes
   an absent attribute, which queues none. So `showFit` writes `hidden` only when it changes (row A2, mutant M28).
2. **Entering crop mode must drop a preview in flight, not only a pending one.** The frame's C2 cancels the
   debounce. A preview whose `plan` is already in flight when Crop is pressed still posts its `preview` when the
   plan lands (driven: renders `preview` 2 in crop mode, M19). `enterCrop` also bumps `previewSeq` and hides
   `#busy` (row C7).
3. **The frame's C6 cannot see `makeCopy`'s crop-mode guard.** Driven: with the guard removed (M20), Enter in a
   text field still submits nothing, because the form's default button (Make) is disabled. The guard's fails-closed
   row is C3, which forces Make enabled in crop mode and clicks it, as H9 does for the blocked state.
4. **The base image's blob URL is made before the bytes are transferred.** `ask("load", { bytes }, [bytes])`
   detaches the buffer, so a Blob made after it is empty (M32).
5. **D6 is rewritten.** The press is 14 CSS px inside the box's leading edge and the first move takes the pointer
   past that edge before the box has moved, so only pointer capture delivers it. M10 now turns D6 red.
6. **M5 is equivalent only in its DOM-only form** (M5a, driven green). With the reducer's `done` also kept from
   clearing the drag (M5b), D5 goes red: pointer capture outlives `#crop-view`'s `hidden`, so the moves after Done
   still reach the box. D5 stays. **M18 is equivalent**, driven green, and so is Done's own bump (M18b).
7. **The row count.** The frame's list says 29 but names 32 ids. Design has 37 new rows: the frame's 32, plus C7,
   A2, E2 (the thin box), O4 (W's presets) and H23.
8. **The frame's T2 literal** (x 128) was for another box. T2 here is 1:1 on W moved −20 CSS px: x 225.
9. **The status line repeats the size line only after the plans in flight land.** An announce on `pointerup`
   that read the line at once could read the line of the move before last.
10. **PR #237 is closed, not parked** (`gh pr view 237`: `CLOSED`). There is no open PR.

### The DOM (`index.html`)

The `<figure class="preview">` becomes the block below: `.frame` gets `id="frame"`, the crop view sits inside it
after `#preview`, and the tool row follows the caption. The tool row sits outside `#controls`, so none of its
buttons is a form button, and Make stays the form's only submit button (its default button, which C6 relies on).
Every crop button is `type="button"`.

```html
<figure class="preview">
  <div id="frame" class="frame">
    <img id="preview" alt="" />
    <div id="crop-view" class="crop-view" hidden>
      <img id="crop-base" alt="" draggable="false" />
      <div
        id="crop-box"
        class="crop-box"
        role="group"
        aria-roledescription="crop box"
        aria-label="Crop box"
        aria-describedby="crop-help"
        tabindex="0"
      >
        <span class="handle" data-handle="nw"></span>
        <span class="handle" data-handle="n"></span>
        <span class="handle" data-handle="ne"></span>
        <span class="handle" data-handle="e"></span>
        <span class="handle" data-handle="sw"></span>
        <span class="handle" data-handle="s"></span>
        <span class="handle" data-handle="w"></span>
        <span
          class="handle"
          data-handle="se"
          tabindex="0"
          aria-label="Bottom-right corner"
          aria-describedby="crop-help"
        ></span>
      </div>
    </div>
    <span id="busy" class="busy" hidden>Updating&hellip;</span>
  </div>
  <figcaption id="caption"></figcaption>
  <div class="crop-tools">
    <button id="crop" type="button" aria-pressed="false" disabled>Crop</button>
    <span id="crop-controls" class="crop-controls" hidden>
      <button type="button" class="preset" data-a="1" data-b="1" aria-pressed="false">1:1</button>
      <button type="button" class="preset" data-a="4" data-b="5" aria-pressed="false">4:5</button>
      <button type="button" class="preset" data-a="3" data-b="2" aria-pressed="false">3:2</button>
      <button type="button" class="preset" data-a="16" data-b="9" aria-pressed="false">16:9</button>
      <button id="crop-swap" type="button">Swap</button>
      <button id="crop-reset" type="button">Reset</button>
      <button id="crop-done" type="button">Done</button>
    </span>
    <p id="crop-size" class="hint crop-size" hidden></p>
    <p id="crop-help" class="visually-hidden">
      Arrow keys move the box, Shift for 10 pixels. Arrow keys on its bottom-right corner
      resize it.
    </p>
    <p id="crop-status" class="visually-hidden" role="status"></p>
  </div>
</figure>
```

The elements (24): `#frame` (an id on the existing `.frame`), `#crop-view`, `#crop-base`, `#crop-box`, its 8
handles, the `.crop-tools` row, `#crop`, `#crop-controls`, the 4 presets, `#crop-swap`, `#crop-reset`,
`#crop-done`, `#crop-size`, `#crop-help` and `#crop-status`.
- **`#crop`** starts `disabled` in the HTML and `syncMake` enables it once the photo is loaded, so it can't be
  pressed before `photo` exists. `aria-pressed` is `"false"`, `"true"` in crop mode.
- **The presets** carry their pair in `data-a` and `data-b`, written 1:1, 4:5, 3:2 and 16:9 (one portrait-written
  and two landscape-written, so both orders are on every photo).
- **`#crop-box`** is `role="group"`, `aria-roledescription="crop box"`, `aria-label="Crop box"`,
  `aria-describedby="crop-help"`, `tabindex="0"`.
- **Only the `se` handle is focusable:** `tabindex="0"`, `aria-label="Bottom-right corner"`,
  `aria-describedby="crop-help"`. The other 7 have no role and no tabindex.
- **`#crop-base`** has `alt=""` (the group carries the label) and `draggable="false"`.
- **`#crop-status`** is `role="status"` and visually hidden.

### The CSS (`edit.css`, appended)

```css
/* ── the crop mode ── */

/* Square corners while cropping: a rounded, clipping corner also clips where a press lands,
   so the corner handle could not be reached on the photo's own corner. */
.frame.cropping {
  border-radius: 0;
}

.crop-view {
  position: relative;
  touch-action: none;
  user-select: none;
  -webkit-user-select: none;
}

/* The edge is drawn inside the box, not as a border, so a press anywhere on the box reaches a
   handle or the box itself. The wide outer shadow dims the photo outside the crop. */
.crop-box {
  position: absolute;
  box-sizing: border-box;
  cursor: move;
  touch-action: none;
  box-shadow:
    inset 0 0 0 2px #fff,
    0 0 0 9999px rgb(0 0 0 / 0.5);
  /* Corners and side handles shrink with a thin box, so the middle can still be grabbed. */
  --corner: min(24px, 33%);
  --side: min(12px, 17%);
}

.crop-box:focus-visible,
.crop-box .handle:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: -4px;
}

.crop-box .handle {
  position: absolute;
  touch-action: none;
}

.handle[data-handle="nw"] { left: 0; top: 0; width: var(--corner); height: var(--corner); cursor: nwse-resize; }
.handle[data-handle="ne"] { right: 0; top: 0; width: var(--corner); height: var(--corner); cursor: nesw-resize; }
.handle[data-handle="sw"] { left: 0; bottom: 0; width: var(--corner); height: var(--corner); cursor: nesw-resize; }
.handle[data-handle="se"] { right: 0; bottom: 0; width: var(--corner); height: var(--corner); cursor: nwse-resize; }
.handle[data-handle="n"] { top: 0; left: var(--corner); right: var(--corner); height: var(--side); cursor: ns-resize; }
.handle[data-handle="s"] { bottom: 0; left: var(--corner); right: var(--corner); height: var(--side); cursor: ns-resize; }
.handle[data-handle="w"] { left: 0; top: var(--corner); bottom: var(--corner); width: var(--side); cursor: ew-resize; }
.handle[data-handle="e"] { right: 0; top: var(--corner); bottom: var(--corner); width: var(--side); cursor: ew-resize; }

.crop-tools {
  margin-top: 0.5rem;
}

.crop-tools button {
  padding: 0.35rem 0.7rem;
  margin: 0 0.3rem 0.3rem 0;
}

.crop-tools button[aria-pressed="false"] {
  background: var(--surface);
  color: var(--text);
  border: 1px solid var(--border);
}

/* Read by screen readers, not shown. */
.visually-hidden {
  position: absolute;
  width: 1px;
  height: 1px;
  margin: -1px;
  padding: 0;
  overflow: hidden;
  clip-path: inset(50%);
  white-space: nowrap;
  border: 0;
}
```

- **`.frame.cropping`** sets the radius to 0 while cropping: `.frame`'s 8 px radius with `overflow: hidden` clips
  hit testing inside its arc (E1, M12).
- **The edge is an inset shadow,** not a border, so a press 2 px inside the box's corner lands on the `se` handle
  (E1, M12b). The second shadow dims the photo outside the box; `.frame`'s `overflow: hidden` clips it.
- **The handles sit inside the box,** so `overflow: hidden` never clips them.
- **`touch-action: none`** is on the view, the box and each handle (T1, T4, M9).
- **No `[hidden]` rule is added:** `edit.css:45` already has `[hidden] { display: none !important; }`, so
  `#preview`'s `hidden` wins over `.frame img`'s `display: block` (A1 asserts its computed `display` is `none`).

### The handle size for a thin box

**The rule:** a corner is `min(24px, 33%)` on each axis, and a side handle is `min(12px, 17%)` thick, with its
length running between the corners. A percentage resolves against the box's own width (for widths and left/right)
or height (for heights and top/bottom), so a thin box shrinks its handles on its thin axis only.

What it gives, read from `getBoundingClientRect` on the prototype at 1200 × 900:
- **W, whole photo** (824 × 551.6 CSS px): corners 24 × 24, side handles 12 thick. The rule changes nothing at a
  normal size.
- **T, whole photo** (64 × 1600 shown 27 × 675): a corner is 8.91 × 24 (33 % of 27), a west or east handle
  4.58 × 627 (17 % of 27 = 4.59, laid out in 1/64 px). That leaves a move strip about 17.8 CSS px wide down the
  middle. `elementFromPoint` at the box's centre is `#crop-box` (E2).
- **Driven on T (E2):** the `nw` corner dragged 100 CSS px down resizes to `{x:0,y:237,w:64,h:1363}`; a press at
  the box's middle dragged 50 up moves it to `y 118`; the `se` corner dragged 50 up resizes to `h 1244`. With the
  fixed 24/12 px handles (M30), E2 reads `corner 24 × 24, expected 8.91 × 24; west side 12 × 627, expected 4.58 × 627`; the middle
  keeps only a 3 px strip between the side handles.

**The thinnest box at the smallest display** (driven, a probe, not a row): at 320 × 568 (mobile, DPR 2), with the
corner keyed down to `MIN_CROP`:
- **W** (shown 287.97 × 192.77, ratio 0.18): the 64 × 64 box is **11.52 × 11.52 CSS px**. Each corner is 3.8 ×
  3.8 (33 %), each side handle 3.92 long and 1.95 thick, and the box's middle (`elementFromPoint` at its centre)
  is `#crop-box`, about 7.6 px across. The line reads "Crop 64 × 64 of 1600 × 1071 · the copy will be 64 × 64".
- **T** (shown 17.03 × 425.78): the 64 × 64 box is **17.03 × 17.03**; corners 5.61, sides 5.81 by 2.89; the
  middle is `#crop-box`.

So at that size the user can still grab every handle and the move area, each a few CSS px across, and the keys
always work. A larger touch target would need handles outside the box, which `overflow: hidden` clips (the cause
the frame found); that is a test-bed checklist item, not a build criterion.

### The wiring (`edit.js`)

**State, all module-level, beside `formGeneration`:**
- `cropState`: `cropReducer(null, { type: "reset" })`, that is `{ crop: null, preset: null, drag: null }`.
  Written only by `cropDispatch`. Read by `readEdit`, `drawCrop`, `planLive` and Swap's `disabled`.
- `cropMode` (false): written by `enterCrop` and `leaveCrop`. Read by `syncMake`, `makeCopy`, the form's `input`
  listener and Crop's click.
- `gesture` (null, or `{ id, x0, y0, ratio }`): written by `pointerdown`, `endGesture`, window `blur` and
  `leaveCrop`. Read by `pointerdown` (one gesture at a time), `pointermove` and `endGesture`.
- `livePlans` (0) and `announcePending` (false): written by `planLive` and `announce`.
- `keyTimer`: the 300 ms settle timer for keys; written by `keydown`, cleared by `leaveCrop`.
- `photo` is unchanged and is the reducer's photo: `{ width, height }` is the upright size the engine read.

**Functions** (the prototype's code is in "The code" below):
- **`readEdit()`:** sends `crop: cropState.crop` in place of `crop: null` (`edit.js:202`). Callers unchanged
  (`runPreview`, `makeCopy`) plus `planLive`.
- **`showFit(edit)`:** unchanged, except it writes `#make-blocked`'s `hidden` only when it changes. Callers:
  `runPreview`, `makeCopy` (after the generation check), `planLive`.
- **`syncMake()`:** `$("make").disabled = blocked || making || cropMode;` and `$("crop").disabled = making;`. It
  stays the only writer of both buttons' `disabled`, and `drawCrop` is the only writer of Swap's. So each button
  has one writer, and `syncMake` keeps SPEC-166's AC6 for Make. Callers unchanged (`showFit`, `makeCopy` twice,
  `showEditor`) plus `enterCrop` and `leaveCrop`. Crop's `disabled` belongs here, not in a sibling, because it
  changes exactly when `making` does, and `syncMake` already runs at each of those points.
- **`cropDispatch(action)`:** runs `cropReducer(cropState, action, photo)`. The same object back means nothing
  changed: it returns. Otherwise it stores the state and calls `drawCrop()`; if `next.crop !== cropState.crop`
  it also bumps `formGeneration` (DEC-120 rule 1) and calls `planLive()`. Callers: the preset, Swap and Reset
  clicks, `pointerdown` (`drag-start`), `pointermove` (`drag-move`), `endGesture` and `blur` (`drag-end`),
  `keydown` (`key-move` or `key-resize`), `leaveCrop` (`done`).
- **`drawCrop()`:** writes the box's `left`, `top`, `width` and `height` as percentages of `photo` from
  `cropBox(cropState.crop, photo)`, each preset's `aria-pressed` (true only when `cropState.preset` equals its
  `[a, b]`), and `#crop-swap.disabled = cropReducer(cropState, { type: "swap" }, photo) === cropState`. Callers:
  `cropDispatch`, `enterCrop`. Percentages keep the box on the photo if the window is resized.
- **`planLive()`:** captures `cropState.crop`, counts itself in `livePlans`, awaits `readEdit()`, then
  `showFit(edit)` and `#crop-size = sizeLine(edit, photo, crop)`; on a failure it shows "Could not plan the crop:
  …" (`from` `"crop"`). In `finally` it counts down and runs a pending `announce`. Callers: `cropDispatch` (a
  crop change), `enterCrop`, the form's `input` listener in crop mode. It has no sequence check (DEC-120 rule 4).
- **`announce()`:** copies `#crop-size` into `#crop-status`, or, while plans are in flight, sets
  `announcePending` so the last of them does. Callers: `endGesture`, the preset, Swap and Reset clicks, the key
  timer (300 ms after the last key), `planLive`'s `finally`.
- **`enterCrop()`**, in this order: `clearTimeout(previewTimer)`; `previewSeq++`; `#busy` hidden; `cropMode =
  true`; `syncMake()`; Crop's `aria-pressed="true"`; `#frame` gets `cropping`; `#preview`, `#result` hidden;
  `#crop-view`, `#crop-controls`, `#crop-size` shown; `drawCrop()`; `planLive()`; focus `#crop-box`. Caller:
  Crop's click when not in crop mode.
- **`leaveCrop()`**, in this order: `gesture = null`; `clearTimeout(keyTimer)`; `cropDispatch({ type: "done" })`;
  `cropMode = false`; `formGeneration++`; `syncMake()`; Crop's `aria-pressed="false"`; `cropping` removed;
  `#crop-view`, `#crop-controls`, `#crop-size` hidden; `#preview` shown; `schedulePreview()`; focus `#crop`.
  Callers: Done's click, and Crop's click in crop mode.
- **`cropRatio()`:** `#crop-base`'s `getBoundingClientRect().width / photo.width`, read once at `pointerdown`.
- **`endGesture(e)`:** if `e.pointerId` is the gesture's: `gesture = null`, `cropDispatch({ type: "drag-end" })`,
  `announce()`. Callers: `pointerup`, `pointercancel`, `lostpointercapture` on `#crop-box`.
- **`listenCrop()`:** adds the listeners, once, from `showEditor` after the `submit` listener (so not before
  `photo` exists). The 13 listeners: Crop, Done, Swap, Reset, a delegated preset click on `#crop-controls`,
  `pointerdown`, `pointermove`, `pointerup`, `pointercancel`, `lostpointercapture` and `keydown` on `#crop-box`,
  and window `blur`; the form's `input` branch is the 13th change.
- **`pointerdown`:** ignored when a gesture is on or `e.button !== 0`; else `preventDefault()`,
  `setPointerCapture(e.pointerId)` on `#crop-box`, `gesture = { id, x0: clientX, y0: clientY, ratio:
  cropRatio() }`, and `drag-start` with `e.target.dataset.handle ?? "move"`.
- **`pointermove`:** for the gesture's pointer only, `drag-move` with `dx = toCopyDelta(clientX − x0, ratio)` and
  the same for `dy`: from where the pointer went down, so the rounding happens once (D3, M3).
- **`keydown`:** an arrow with no Alt, Ctrl or Meta: `preventDefault()`, step `n = shiftKey ? 10 : 1`, type
  `key-resize` when `e.target.dataset.handle === "se"`, else `key-move`; then restart the 300 ms `announce` timer.
  Any other key, or an arrow with Alt, Ctrl or Meta, is left alone (K5).
- **The form's `input` listener:** after its existing lines, `if (cropMode) planLive(); else if (e.target.id !==
  "format") schedulePreview(); else $("result").hidden = true;`. The generation is already bumped on its first
  line, so a form change in crop mode bumps it, plans live, and schedules no preview (C5, M23).
- **The base image:** in `showEditor`, between the fetch and `ask("load", …)`:
  `$("crop-base").src = URL.createObjectURL(new Blob([bytes]));`. It is made once per document, before the bytes
  are transferred (M32). The page never revokes it: it is reused on every entry, and the browser frees it with
  the document.

**`makeCopy`'s order after the H22 fix**, line by line:
1. `event.preventDefault();`
2. `if (making || cropMode) return;` (a submit in crop mode does nothing: C3, M20)
3. `making = true; syncMake();` (Make and Crop disabled from the click: C1, H15)
4. `const generation = formGeneration;`
5. `edit = await readEdit();` (on a failure: "Could not make the copy: …", return)
6. `if (generation !== formGeneration) { showError(STALE_COPY, "note", "make"); return; }` (moved up from after
   `showFit`: a stale plan draws nothing, H22, H23, M15)
7. `showFit(edit);`
8. `if (edit.blocked) return;`
9. Unchanged from here: the button text, `#result` and `#error` hidden, `ask("make")`, the second generation
   check, the result; `finally { making = false; syncMake(); … }`.

### Every transition

Each lists Make, Crop, the size line, `#make-blocked`, `#result`, `#error` and the renders, and the rows that pin it.
1. **Load.** Make and Crop disabled until `showEditor`'s `syncMake()`, then enabled (Make stays disabled if the
   first plan is blocked). Line hidden; `#make-blocked` from the first plan; `#result` hidden; renders `LOADED`.
   (H1, H2, every `openPhoto`.)
2. **Into crop mode** (Crop, not making). Make disabled; Crop enabled, `aria-pressed="true"`, focus on the box;
   line shown, drawn by one plan; `#make-blocked` from that plan; `#result` hidden; `#error` unchanged; renders
   unchanged, with a pending preview cancelled and a preview in flight dropped. (C3, C2, C7, A1, D4, NF1.)
3. **A crop change in crop mode** (drag, key, preset, Swap, Reset). Make disabled; Crop enabled; one plan per
   change and none for an action that changes nothing; line live; `#make-blocked` written only when the fit
   changes; renders unchanged. (D1–D3, K1–K4, O1–O4, A2, NF1.)
4. **A form change in crop mode.** As 3: the generation bumped, one plan, the line, no preview. (C5.)
5. **Out of crop mode** (Done, or Crop again). Make enabled unless the plan is blocked; Crop enabled,
   `aria-pressed="false"`, focused; line hidden; one preview scheduled, so renders `preview` +1 after 200 ms; on
   a blocked plan the published photo, no render. (D4, D9, C3, NF1, A1.)
6. **Done mid-drag.** As 5, and the drag is over: a later move with the button still down changes nothing and
   plans nothing. (D5.)
7. **Make pressed** (not in crop mode). Make and Crop disabled from the click until `finally`; Crop's click does
   nothing meanwhile. (C1, H15.)
8. **Make's plan is for a form that changed in flight.** No block drawn, no fit drawn; `#error` is the
   stale-copy note; no make. (H22, H23.)
9. **Make straight after Done.** The copy of the crop on screen is shown. (C4.)
10. **A submit in crop mode.** Enter in a text field submits nothing (Make, the default button, is disabled); a
    click on a Make forced enabled makes nothing. (C6, C3.)

### DEC-120's rule 4, amended (the build edits the file)

Rule 4 now reads (the frame's wording, improved: it names what is not drawn and the row for the preview):

> 4. **A plan reply is drawn only for the form it was asked for.** `makeCopy` checks the generation before it
>    draws its plan: a plan for a form that changed while it was in flight draws neither the block nor the fit,
>    and shows the stale-copy note. Entering crop mode drops a preview whose plan is in flight. The live plans in
>    crop mode need no check of their own: there is one worker, it replies in the order it was asked, and each
>    later state sends a later plan, so the last reply drawn is always for the latest state.

The build also:
- rewrites rule 1's and rule 2's "(from the crop box's entry …)" clauses in the present tense, since they now hold;
- adds to rule 5's rows H22, H23, C1–C7, D2b, D5, D8 and T2;
- adds `integrations/ddphotos/edit/index.html` to `affected_scope` (Make as the form's only submit button, which
  C6 relies on, and Crop's starting `disabled`). `edit.css` holds no rule of DEC-120, so it isn't added;
- adds a line under `## Validation`: "Amended 2026-12-0N (SPEC-167): rule 4 settled as the `makeCopy` check; live
  plans need none (M13 driven green both ways)."

### The README (`integrations/ddphotos/README.md`)

Checked against the prototype:
- **A new row after Size:** "| **Crop** | Crop shows the photo, upright, with a box over it. Drag the box or its
  edges and corners, or pick 1:1, 4:5, 3:2 or 16:9: a preset follows the photo's orientation, and Swap turns it.
  Arrow keys move the box (Shift for 10 pixels), and arrow keys on its bottom-right corner resize it. Reset goes
  back to the whole photo. The line under the photo gives the crop and the copy's size as you go, and the note
  above Make says when the watermark cannot fit. Done shows the finished preview; Make is off until then. |"
  - Corrected from the frame's text: the line doesn't say the watermark can't fit (`#make-blocked`, above Make,
    does), and Reset and Make's state were missing. "Shows the whole photo" became "shows the photo": the box
    is over the current crop, the whole photo only when there is none.
- **The limit** (`README.md:127-129`), reworded: "**No rotate, flip, pad, trim or colour on the page yet.**
  Recipes can rotate, flip, pad and trim (`op = "rotate"`, `op = "flip"`, `op = "pad"`, `op = "trim"`), but the
  edit page offers only crop. Colour grading is planned in PROJ-015." (The frame's text, unchanged.)
- **The Preview row** (`:114`): "Live, re-rendered by the engine about 200 ms after each change (not while you
  crop: Done shows it)." (The frame's text, unchanged.)

### Mutation table (every row driven on the prototype, through the override)

Each mutant is a copy of the prototype in `<scr>/m/<id>` with one edit. A script applied each edit, asserted it
matched the expected number of times, and printed the changed file's byte count (or confirmed by `cmp` that a
same-length edit differs). Each ran as `DDPHOTOS_EDIT_DIR=<scr>/m/<id>`, three at a time, `TMPDIR` per run in the
scratchpad. H14 stayed under 200 ms in every run. The red lines are pasted from the runs, cut at about 330
characters. "Green" means every other row of the 58 passed.

These runs used the rows as written except two edits made after them: A1's check that `#preview`'s computed
`display` is `none` (added late; the final prototype run includes it), and two unused helper
lines removed. Only M31 touches `#preview`'s display.

- **M1, the ratio not applied** (`toCopyDelta(e.clientX - gesture.x0, gesture.ratio)` → `…, 1)`, and the same for
  `dy`). 14 red, for example:
  - D1: `{"x":70,"y":0,"w":1339,"h":1071}, expected {"x":13,"y":0,"w":1339,"h":1071}`;
  - E1: `{"x":0,"y":0,"w":1550,"h":1021}, expected {"x":0,"y":0,"w":1503,"h":974}`;
  - NF1: `step 1: BLOCKED | Crop 64 × 1500 of 64 × 1600 · the copy will be 17 × 400, expected fits | Crop 64 × 1363 of 64 × 1600 · the copy will be 19 × 400`;
  - A2: `… fit per move BBBBBBBBBBBBBBB, expected BBBBBBBBBFFFFFF; changes to #make-blocked over the drag 0, expected 1`.
  - The full red set: D1, D2, D2b, D3, D5, D7, D8, T1, T2, T4, E1, E2, NF1, A2.
- **M2, the ratio from the finished preview** (`/ photo.width` → `/ $("preview").naturalWidth` in `cropRatio`).
  Red only where the size is below the photo's (800): D1 `{"x":72,…}, expected {"x":13,…}`, D2b `{"x":81,…},
  expected {"x":33,…}`, D7 `{"x":72,…}, expected {"x":13,…}`.
- **M3, rounding on every move** (a running sum of per-move `toCopyDelta`s). 10 red: D1 `{"x":10,…}`, D2b
  `{"x":35,…}`, D3 `{"x":70,"y":0,"w":1339,"h":1071}, expected {"x":72,"y":0,"w":1339,"h":1071}`, D7, T1 `{"x":164,…}`,
  T2 `{"x":224,…}`, E1 `{…"w":1500,"h":971}`, E2, NF1 (`64 × 1360`, then `64 × 1597`), A2 (`64 × 1240`).
- **M4, a drag that renders** (`schedulePreview();` after `drag-move`'s dispatch). Red:
  - D2b: `renders while held {"load":1,"preview":3,"make":0}, expected {"load":1,"preview":2,"make":0}; renders after the pointer is up {"load":1,"preview":3,"make":0}, …`;
  - D8: `renders {"load":1,"preview":2,"make":0}, expected {"load":1,"preview":1,"make":0}`;
  - T2: the same as D8.
  - D4 is green: it has no drag (the frame's M4 put its red on D4 too).
- **M5a, Done keeps the DOM gesture** (`gesture = null;` removed from `leaveCrop`). **Green, 58 rows: equivalent.**
  The reducer's `done` clears `drag`, so the stray move is a no-op.
- **M5b, M5a plus the reducer's `done` keeping the drag** (scratch `recipe.js`: `case "done": return s;`). Red,
  D5: `{"x":0,"y":0,"w":1339,"h":1071}, expected {"x":72,"y":0,"w":1339,"h":1071}; plans after Done 4, expected 0`.
- **M9, `touch-action: none` removed** (all 3 lines in the crop block). Red:
  - T1: `{"x":225,"y":0,"w":1071,"h":1071}, expected {"x":167,"y":0,"w":1071,"h":1071}; events pointercancel:touch pointerdown:touch pointermove:touch, expected pointerdown:touch pointermove:touch pointerup:touch`;
  - T4: `{"x":0,"y":46,"w":1600,"h":900}, expected {"x":0,"y":0,"w":1600,"h":900}; scrollY 77, expected 0; pointercancel seen true, expected false`.
- **M10, `setPointerCapture` removed.** Red:
  - D6: `{"x":130,"y":0,"w":1339,"h":1071}, expected {"x":261,"y":0,"w":1339,"h":1071}` (the rewritten D6 catches it);
  - D8: `captured false, expected true; {"x":0,"y":0,"w":1339,"h":1071}, expected {"x":72,"y":0,"w":1339,"h":1071}`;
  - NF1: `step 2: fits | Crop 64 × 1363 of 64 × 1600 · the copy will be 19 × 400, expected BLOCKED | Crop 64 × 1600 of 64 × 1600 · the copy will be 16 × 400; after Done {"blocked":false,"disabled":false,"path":"<url>/…"}, …`.
- **M11, Crop never disabled while making** (`$("crop").disabled = making;` → `= false;`). Red, C1: `Crop disabled
  at +50 ms: false, expected true; crop view hidden after a click at +50 ms: false, expected true`.
- **M12, `.frame`'s radius kept while cropping** (`border-radius: 0` → `8px`). Red, E1: `under the press FIGURE,
  expected se; {"x":0,"y":0,"w":1600,"h":1071}, expected {"x":0,"y":0,"w":1503,"h":974}`.
- **M12b, the box's edge as a 2 px border** (the inset shadow → `border: 2px solid #fff`). Red:
  - E1: `under the press DIV, expected se; {"x":0,"y":0,"w":1600,"h":1071}, expected {"x":0,"y":0,"w":1503,"h":974}`;
  - D6: `{"x":130,"y":0,"w":1470,"h":1071}, expected {"x":261,"y":0,"w":1339,"h":1071}` (14 px inside now lands on the
    east handle);
  - E2: `corner 7.58 × 24, expected 8.91 × 24; west side 3.91 × 623, expected 4.58 × 627`.
- **M13, a latest-sent check added to the live plans** (`const seq = ++planSeq; … if (seq !== planSeq) return;`).
  **Green, 58 rows: equivalent**, from this side as the frame found it from the other. Rule 4 needs no such check.
- **M15, `makeCopy` draws its plan before the generation check** (today's order). Red:
  - H22: `the note is null, expected note: The form changed while the copy was being made. Make it again.; the block was shown at +3 ms`;
  - H23: the same message. **This is the format-change case on today's order:** the block shows at +3 ms, with no
    note. On the fix, H23 is green: no block from Make's plan, the note shows, and the debounced preview's plan
    then draws the block for bottom right, which is right for the form on screen.
- **M16, Crop not cancelling the pending preview** (`clearTimeout(previewTimer);` removed from `enterCrop`). Red,
  C2: `renders in crop mode {"load":1,"preview":2,"make":0}, expected {"load":1,"preview":1,"make":0}`.
- **M17, `syncMake` without `|| cropMode`.** Red:
  - C3: `in crop mode disabled=false, expected true`;
  - C6: `in crop mode: submits, renders 1 {"load":1,"preview":2,"make":0}, expected 0 {"load":1,"preview":2,"make":0}; out of crop mode: submits 2, expected 1`.
- **M18, no generation bump on a crop change** (`formGeneration++;` removed from `cropDispatch`). **Green, 58 rows:
  equivalent.** A copy can't be in flight across a crop change: Crop is disabled while making (C1) and Make in crop
  mode (C3). Keep the bump, as ruled (DEC-120 rule 1).
- **M18b, no generation bump on Done.** **Green, 58 rows: equivalent**, for the same reason. Keep it.
- **M19, entering crop mode not dropping a preview in flight** (`previewSeq++;` removed from `enterCrop`). Red, C7:
  `renders {"load":1,"preview":2,"make":0}, expected {"load":1,"preview":1,"make":0}`.
- **M20, `makeCopy`'s crop-mode guard removed** (`if (making || cropMode) return;` → `if (making) return;`). Red,
  C3: `a click in crop mode: renders {"load":1,"preview":1,"make":1}, expected {"load":1,"preview":1,"make":0}; after
  Done disabled=true, expected false`. **C6 stays green:** implicit submission does nothing while Make is disabled.
- **M21, no `lostpointercapture` listener.** Red, D8: `{"x":0,"y":0,"w":1339,"h":1071}, expected
  {"x":72,"y":0,"w":1339,"h":1071}`.
- **M22, a second pointer not ignored** (`if (gesture || e.button !== 0)` → `if (e.button !== 0)`). Red, T3:
  `{"x":167,"y":0,"w":1071,"h":1071}, expected {"x":264,"y":0,"w":1071,"h":1071}; plans 10, expected 0`.
- **M23, a form change in crop mode previews instead of planning** (`if (cropMode) planLive();` →
  `if (cropMode) schedulePreview();`). Red, C5: `line Crop 5:4, 1339 × 1071 of 1600 × 1071 · the copy will be 1339 × 1071, expected Crop 5:4, 1339 × 1071 of 1600 × 1071 · the copy will be 800 × 640; plans 0, expected 1; renders {"load":1,"preview":2,"make":0}, expected {"load":1,"preview":1,"make":0}`.
- **M24, key-move and key-resize swapped** (`=== "se" ? "key-resize" : "key-move"` → the other way). Red:
  - K1: `Left {"x":130,"y":0,"w":1338,"h":1071}, expected {"x":129,"y":0,"w":1339,"h":1071}; …`;
  - K2: `Shift+Left {"x":130,"y":0,"w":1329,"h":1071}, expected {"x":120,"y":0,"w":1339,"h":1071}; …`;
  - K3: `Left, Up {"x":129,"y":0,"w":1339,"h":1071}, expected {"x":130,"y":0,"w":1338,"h":1070}; …`;
  - K4: `plans 4, expected 0; line Crop 1600 × 1071 of 1600 × 1071 · the copy will be 1600 × 1071, expected The whole photo, 1600 × 1071 · the copy will be 1600 × 1071`;
  - K5: `after Alt+Left, Ctrl+Left, Left {"x":130,"y":0,"w":1338,"h":1071}, expected {"x":129,"y":0,"w":1339,"h":1071}`;
  - A1: `after Up {"x":0,"y":2,"w":1600,"h":1066}, expected {"x":0,"y":1,"w":1600,"h":1067}; status after the key settles …`.
- **M25, the Shift step ignored** (`const n = e.shiftKey ? 10 : 1;` → `const n = 1;`). Red:
  - K2: `Shift+Left {"x":129,"y":0,"w":1339,"h":1071}, expected {"x":120,"y":0,"w":1339,"h":1071}; Shift+Right twice {"x":131,…}, expected {"x":140,…}`;
  - K3: `Shift+Left, Shift+Up {"x":130,"y":0,"w":1337,"h":1069}, expected {"x":130,"y":0,"w":1328,"h":1060}; …`.
- **M26, Swap's `disabled` inverted** (`=== cropState` → `!== cropState`). Red:
  - O1, O2: `Swap: {"x":2,"y":0,"w":1067,"h":1600}, expected {"x":0,"y":443,"w":1071,"h":714}; Swap: line Crop 2:3, …`;
  - O3: `Swap: {"x":0,"y":178,"w":1071,"h":714}, expected {"x":178,"y":0,"w":714,"h":1071}; …`;
  - O4: `Swap: {"x":0,"y":2,"w":1600,"h":1067}, expected {"x":443,"y":0,"w":714,"h":1071}; …`;
  - A1: `no crop: pressed, Swap disabled |false, expected |true; 3:2: 3:2|true, expected 3:2|false; … Tab order se crop 1:1 4:5 3:2 16:9 crop-swap crop-reset, expected se crop 1:1 4:5 3:2 16:9 crop-reset crop-done; …`.
- **M27, the presets' `aria-pressed` never set** (the `setAttribute` in `drawCrop` removed). Red, A1: `3:2: |false,
  expected 3:2|false; 1:1: |true, expected 1:1|true`.
- **M28, `showFit` writing `hidden` on every plan** (today's line). Red, A2: `changes to #make-blocked over the drag
  6, expected 1`.
- **M30, fixed 24 px corners and 12 px sides** (`--corner: 24px; --side: 12px;`). Red, E2: `corner 24 × 24,
  expected 8.91 × 24; west side 12 × 627, expected 4.58 × 627`. The move and resizes still worked on T (a 3 px
  strip stays between the side handles), so the rule's guard is the handle size.
- **M31, the `[hidden]` rule at `edit.css:45` removed** (the rule only; its comment stays). 13 red: D1, D2, D2b,
  D3, D5, D6, D7, D8, T1, T2, T4, E1, A1. A1: `the preview's display in crop mode block, expected none`.
- **M32, the blob URL made after the bytes are transferred.** 26 red. For example O1: `base 0 × 0, expected 1071 ×
  1600; 3:2: {"x":0,"y":0,"w":0,"h":0}, expected {"x":2,"y":0,"w":1067,"h":1600}; …`, and D1: `ratio undefined,
  expected 0.514990234375; …`.

**Summary:** 30 mutants driven, all through the override. 26 red, each on the rows listed. 4 green, each recorded:
M5a, M13, M18 and M18b are all equivalent. None was left undriven. Every red row
above is read off its run; no cell was kept from the frame's expectations (the frame's M4 cell named D4, which
stays green here).

## Inputs

- **Files to read:** this spec's `## Frame` and `## Design`; `integrations/ddphotos/edit/edit.js`, `index.html`,
  `edit.css` and `recipe.js` (the crop-mode exports, read-only); `tests/ddphotos_page.mjs`;
  `decisions/DEC-120-the-edit-page-shows-a-reply-only-for-the-state-it-was-asked-for.md`;
  `integrations/ddphotos/README.md`.
- **External APIs:** none. Chrome's DevTools Protocol through `scripts/lib/chrome.mjs` (`Input.dispatchMouseEvent`,
  `Input.dispatchTouchEvent`, `Input.dispatchKeyEvent`, `Emulation.setDeviceMetricsOverride`).
- **Related code paths:** `cropReducer`, `cropBox`, `sizeLine`, `toCopyDelta` and `MIN_CROP` in `recipe.js`
  (unchanged); `makeCopy`, `showFit`, `syncMake`, `readEdit` and `showEditor` in `edit.js`.

## Outputs

- **Files modified:**
  - `integrations/ddphotos/edit/index.html`: the crop view, box and handles in `.frame` (now `id="frame"`), and the
    tool row after the caption ("The DOM").
  - `integrations/ddphotos/edit/edit.css`: the crop block appended ("The CSS").
  - `integrations/ddphotos/edit/edit.js`: the imports, `readEdit`, `showFit`, `syncMake`, `makeCopy`'s guard and
    order, the base image's blob URL, the form's `input` branch, `listenCrop()` in `showEditor`, and the crop-mode
    section ("The wiring", "The code").
  - `tests/ddphotos_page.mjs`: P and S on the fake site, the `__plans` counter, H14's pass line, the crop helpers
    and the 37 rows ("Failing Tests"), and the header comment's list of what it checks.
  - `integrations/ddphotos/README.md`: the Crop row, the Preview row and the limit.
  - `decisions/DEC-120-the-edit-page-shows-a-reply-only-for-the-state-it-was-asked-for.md`: rule 4 amended, rules
    1, 2 and 5 updated, `affected_scope` + `index.html`, the Validation line.
- **Files created:** none.
- **New exports:** none. Every new function is module-private to `edit.js`.
- **Unchanged:** `recipe.js`, `worker.js`, `tests/ddphotos_parity.mjs`, `CHANGELOG.md` (the page ships in no
  crustyimg release; SPEC-161–166 added no line), every Rust and wasm file, `.github/workflows/`, `justfile` and
  `scripts/`.

## Acceptance Criteria

- [x] **AC1, Crop shows the box.** Crop shows the published photo, upright, with a box over the current crop (the
  whole photo for none), the size line, and focus on the box. Crop's `aria-pressed` is `"true"` (A1, O1–O4).
- [x] **AC2, a pointer drag moves or resizes the box** by the CSS distance over the shown ratio, rounded once from
  where the pointer went down, at DPR 1 and 2 (D1, D2, D3, D7, E1, E2).
- [x] **AC3, the drag survives the pointer leaving the box, and ends on every interruption.** The box follows a
  pointer that has left it, to the photo's edge (D6). A lost capture (D8), a cancelled touch (T2, keeping the last
  move) and Done mid-drag (D5) end the drag: later moves change nothing. A second pointer is ignored (T3). Touch
  drags the box (T1) and doesn't scroll the page (T4).
- [x] **AC4, keys.** An arrow moves the box 1 photo pixel and Shift+arrow 10 (K1, K2); on the focused bottom-right
  corner they resize it (K3); a key with nothing to move sends no plan (K4); Alt or Ctrl with an arrow is left to
  the browser (K5).
- [x] **AC5, presets follow the photo's orientation, in both written orders,** with Swap and Reset, on W, R, P and
  S (O1–O4, D9).
- [x] **AC6, the live line and fit.** Each crop change sends one plan and updates the line; an action that changes
  nothing sends none (D2, K4, C5). A box where no size fits blocks live, mid-drag, and unblocks (NF1), and
  `#make-blocked` is written only when the fit changes (A2).
- [x] **AC7, crop mode renders nothing (fails closed).** No preview is rendered during or after a drag, with the
  pointer held (D2b), up (D2b), cancelled (T2), capture lost (D8) or Done mid-drag (D5, nothing after Done's own
  preview); nor for a form change in crop mode (C5); nor for a preview pending (C2) or in flight (C7) when Crop is
  pressed.
- [x] **AC8, Done shows the finished preview:** of a box (D4), a reset (D9), and, on a blocked plan, the published
  photo with the reason and no render (NF1). Each Done renders one preview (D4), and focus returns to Crop (D4,
  A1).
- [x] **AC9, Make is disabled in crop mode (fails closed).** A Make forced enabled and clicked in crop mode makes
  nothing (C3); Enter in a text field submits nothing (C6); after Done, Make comes back (C3).
- [x] **AC10, Crop is disabled while a copy is made (fails closed),** and a click on it then does nothing; it comes
  back after the copy (C1).
- [x] **AC11, a plan for a form no longer on screen is never drawn (fails closed).** Make's plan, when the form
  changed in flight, draws no block and shows the stale-copy note, for a position change (H22) and a format change
  (H23). A preview's plan in flight at Crop is dropped (C7). The live plans need no check (M13, equivalent).
- [x] **AC12, a copy made straight after Done is the crop's,** and shown (C4).
- [x] **AC13, the hit area.** The corner handle is reached 2 CSS px inside the photo's own corner (E1); on a thin
  box the handles shrink by `min(24px, 33%)` and `min(12px, 17%)` and the middle still moves it (E2).
- [x] **AC14, ARIA.** The roles, labels, `aria-pressed`, Swap's `disabled`, the one focusable handle, the status
  after a key settles, and the tab order are as "The DOM" lists (A1).
- [x] **AC15, the page check.** P and S are photos 4 and 5 of the fake site; H14 prints its time on a pass; the 37
  rows each prove their document (trap 22); the whole check passes once against a server that delays the HTML
  body by 1,500 ms.
- [x] **AC16, the README** reads the three texts in "The README".
- [x] **AC17, DEC-120** reads the amended rule 4 and the updates in "DEC-120's rule 4, amended".
- [x] **AC18, nothing else changes.**
  - H1–H21 pass unchanged (H14's name gains its time on a pass), and the page reads `ddphotos-page: 58 rows, 0
    failed`.
  - The parity summary reads `16 table rows, 36 crop rows, 20 replay rows, 26 orientation rows, 2 alpha rows, 173
    crop-mode rows, 15 fit rows; 0 row failures, 0 other failures, K=1 (cap 78)`.
  - N1–N5 pass, the parity `--self-test` passes, and the demo smoke passes.
  - `git diff --name-only main` lists only the Outputs files, and is empty for `recipe.js`, `worker.js`, Rust,
    `.github/` and the `justfile`.
  - `/usr/bin/grep -n 'disabled =' integrations/ddphotos/edit/edit.js` reads three lines: Make's and Crop's in
    `syncMake`, Swap's in `drawCrop`.

## Failing Tests

All in **`tests/ddphotos_page.mjs`**. No new parity or Node rows: B adds no `recipe.js` function, and the reducer's
no-op and drag-ending rows are X17, X21 and X32–X35.

**Expected values are literals from hand arithmetic or native geometry,** shown in each row's comment, never read
from `recipe.js` or `edit.js` (trap 19):
- **The shown ratios** are layout facts, asserted as preconditions in the rows that depend on them. W's 1600 px is
  shown 823.984375 CSS px wide at 1200 × 900 with scrollbars hidden (ratio `0.514990234375`). With a 15 px
  scrollbar W shows 808.984375 px wide (ratio `0.505615234375`), and the drag still moves by the CSS distance over
  that ratio, rounded once. R, P and T's 1600 px are shown 675 tall
  (75vh of 900; ratio `0.421875`).
- **A drag of `d` CSS px** moves `round(|d| / ratio)` photo px: −60 → 116.51 → 117; −30 → 58.25 → 58; −50 →
  97.09 → 97; −20 → 38.84 → 39; 100 → 237.04 → 237 on T; 150 → 355.56 → 356 on T.
- **Preset boxes** follow `aspectSize`'s rule as the engine computes it (the long side is the image's, the other
  `floor((2·L·b + a) / (2a))`), centred with `floor`. They are worked in each O row's comment, and match the
  parity table's X rows.
- **A copy's sides** at a size are `round(side × size / long edge)`: 1071 × 800 / 1339 = 639.88 → 640; 1071 ×
  800 / 1600 = 535.5 → 536; 64 × 400 / 1363 = 18.78 → 19.

**The harness changes, before the rows:**
- `buildSite`: `albums.json`'s `count` 3 → 5, and `photos` gains `photo_portrait.webp` (P, photo 4) and
  `photo_square.webp` (S, photo 5), appended so W, R and T keep photos 1–3. No existing row's index or literal
  moves: H1–H21 open only photos 1–3 by number, and none reads the count. The header comment's "two photos" list
  names all five.
- `Emulation.setScrollbarsHidden { hidden: true }` after the first `setDeviceMetricsOverride` (and after each of
  D7's two): a classic scrollbar takes 15 px on Linux, and the rows' literals assume none. `openPhoto` also reads
  `clientWidth` and stops unless it is 1200.
- `COUNTER` also counts `plan` messages in `window.__plans`, outside `__renders`, so `LOADED` and every existing
  renders literal stay as they are.
- H14's row name gains ` (the make took N ms)` on a pass, from the `took` it already measures.
- The helpers below, after `runHarness` and before "the run".
- The rows below, after H21 and before H8 (H8 stays last: it reads every page exception).

**Trap 22, every row:** each row opens its own document through `openPhoto(which, label)`, which waits for the
first preview and then throws `Stop` unless `location.href` is that photo's URL, `window.__renders` is `LOADED`
(a fresh counter) and `#cli-size` is the photo's upright size. D7 also reads `window.devicePixelRatio === 2`.

### The helpers (paste after `runHarness`)

```js
// ── helpers for the crop rows ────────────────────────────────────────────────

// The photos on the fake site, by their number in the album, with their upright sizes.
const PHOTOS = {
  W: { n: 1, size: "1600 × 1071" },
  R: { n: 2, size: "1071 × 1600" },
  T: { n: 3, size: "64 × 1600" },
  P: { n: 4, size: "1071 × 1600" },
  S: { n: 5, size: "1071 × 1071" },
};
const photoPath = (which) => `/edit/index.html?album=test&photo=${PHOTOS[which].n}`;

/// Open a photo in a new document and prove it is that photo's fresh document before the row
/// reads anything: the URL, a fresh render counter and the photo's upright size.
async function openPhoto(which, label) {
  await open(photoPath(which));
  await waitForFirstPreview(label);
  const seen = await read(
    `({ href: location.href, renders: JSON.stringify(window.__renders), size: ${byId("cli-size")}.textContent })`,
  );
  if (seen.href !== `${baseUrl}${photoPath(which)}` || seen.renders !== LOADED || seen.size !== PHOTOS[which].size) {
    throw new Stop(`${label}: not ${which}'s fresh document: ${q(seen)}`);
  }
  const width = await read("document.documentElement.clientWidth");
  if (width !== 1200) throw new Stop(`${label}: layout width ${width}, expected 1200 (a scrollbar takes width)`);
}

const click = (id) => read(`${byId(id)}.click()`);
const clickPreset = (label) =>
  read(`[...document.querySelectorAll("#crop-controls .preset")].find((b) => b.textContent === ${q(label)}).click()`);
const line = () => read(`${byId("crop-size")}.textContent`);
const plans = () => read("window.__plans");

/// The box as the page drew it, in photo pixels: its inline style's percentages of the base
/// image's natural size, rounded. Read from the DOM, never from the page's code.
const readBox = () =>
  read(`(() => {
    const s = ${byId("crop-box")}.style;
    const b = ${byId("crop-base")};
    const f = (v, n) => Math.round((parseFloat(v) / 100) * n);
    return JSON.stringify({ x: f(s.left, b.naturalWidth), y: f(s.top, b.naturalHeight), w: f(s.width, b.naturalWidth), h: f(s.height, b.naturalHeight) });
  })()`);
const box = (x, y, w, h) => JSON.stringify({ x, y, w, h });

/// The base image's shown width over its natural width, and the box's rectangle on screen.
const ratio = () => read(`${byId("crop-base")}.getBoundingClientRect().width / ${byId("crop-base")}.naturalWidth`);
const rect = (id) =>
  read(`(() => { const r = ${byId(id)}.getBoundingClientRect(); return { l: r.left, t: r.top, r: r.right, b: r.bottom, w: r.width, h: r.height }; })()`);

/// Press Crop and wait for the size line.
async function enterCrop(label) {
  await click("crop");
  await waitFor(`!${byId("crop-view")}.hidden && ${byId("crop-size")}.textContent !== ""`, `crop mode on ${label}`);
  await sleep(150);
}

/// Let the plans in flight land: a plan's round trip is under 2 ms.
const quiet = () => sleep(150);

/// A mouse press, moves and release, in CSS pixels on the page.
const mouse = (type, x, y, down) =>
  cdp.send("Input.dispatchMouseEvent", {
    type,
    x,
    y,
    button: type === "mouseMoved" && !down ? "none" : "left",
    buttons: down ? 1 : 0,
    clickCount: 1,
  });
const press = (x, y) => mouse("mousePressed", x, y, true);
const moveTo = (x, y) => mouse("mouseMoved", x, y, true);
const release = (x, y) => mouse("mouseReleased", x, y, false);

/// `n` mouse moves of (`dx`, `dy`) CSS pixels each from (`x`, `y`), with the button down.
async function moves(x, y, n, dx, dy) {
  for (let i = 1; i <= n; i++) await moveTo(x + dx * i, y + dy * i);
  return [x + dx * n, y + dy * n];
}

const touch = (type, points) => cdp.send("Input.dispatchTouchEvent", { type, touchPoints: points });

const KEY_CODES = { ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40, Tab: 9, Enter: 13 };
// CDP's modifier bits.
const ALT = 1;
const CTRL = 2;
const SHIFT = 8;
async function key(k, modifiers = 0) {
  const base = { key: k, code: k, windowsVirtualKeyCode: KEY_CODES[k], modifiers };
  if (k === "Enter") await cdp.send("Input.dispatchKeyEvent", { type: "keyDown", text: "\r", ...base });
  else await cdp.send("Input.dispatchKeyEvent", { type: "rawKeyDown", ...base });
  await cdp.send("Input.dispatchKeyEvent", { type: "keyUp", ...base });
}
const focused = () =>
  read(`(() => { const a = document.activeElement; return a.id || a.dataset.handle || a.textContent.trim(); })()`);

/// Problems as one message, or null.
const problemsOf = (list) => (list.length ? list.join("; ") : null);
function check(list, got, want, label) {
  if (got !== want) list.push(`${label}${got}, expected ${want}`);
}

/// T at 400 px with the watermark on in the bottom-right corner: no size fits (H9's state).
async function blockT(label) {
  await read(
    `(() => { ${byId("wm-on")}.checked = true; ${byId("size")}.value = "400"; ` +
      `for (const id of ["wm-on", "size"]) document.getElementById(id).dispatchEvent(new Event("input", { bubbles: true })); })()`,
  );
  await waitFor(`!${byId("make-blocked")}.hidden && ${byId("busy")}.hidden`, `the blocked message on ${label}`);
}

/// What the blocked state shows: "BLOCKED" or "fits", then the size line.
const fitLine = async () => `${(await read(`${byId("make-blocked")}.hidden`)) ? "fits" : "BLOCKED"} | ${await line()}`;

/// Set the size to `v` and wait for its preview to land (the second preview on a fresh page).
async function sizeTo(v, previews = 2) {
  await read(setControl("size", v));
  await waitFor(
    `window.__renders.preview === ${previews} && ${byId("busy")}.hidden && ${byId("preview")}.src.startsWith("blob:")`,
    `the preview at ${v} px`,
  );
  await sleep(100);
}
```

### The rows (paste before H8)

Each row's failure message is `<row name>: <label><got>, expected <want>`, joined by `; ` when a row checks several
things. The red messages in the mutation table are pasted from runs.

```js
    // ── the crop box ───────────────────────────────────────────────────────────
    // Every row opens its own document and proves it (openPhoto). Boxes are read from the box's
    // inline style, lines from #crop-size, and both are compared with literals worked out by hand.

    const W_RATIO = 0.514990234375; // W's 1600 px shown 823.984375 CSS px wide at 1200 x 900
    const TALL_RATIO = 0.421875; // R, P and T: 1600 px shown 675 CSS px tall (75vh of 900)

    // D1 a mouse drag moves the box by the CSS distance over the ratio, rounded once.
    {
      await openPhoto("W", "D1");
      await sizeTo("800");
      await enterCrop("D1");
      await clickPreset("4:5");
      await quiet();
      const p = [];
      check(p, await ratio(), W_RATIO, "ratio ");
      check(p, await readBox(), box(130, 0, 1339, 1071), "4:5 box ");
      const r = await rect("crop-box");
      const [cx, cy] = [r.l + r.w / 2, r.t + r.h / 2];
      await press(cx, cy);
      await moves(cx, cy, 10, -6, 0);
      await release(cx - 60, cy);
      await quiet();
      // -60 / 0.514990234375 = -116.51, rounded to 117: 130 - 117 = 13.
      check(p, await readBox(), box(13, 0, 1339, 1071), "");
      check(p, await line(), "Crop 1339 × 1071 of 1600 × 1071 · the copy will be 800 × 640", "line ");
      row("D1 a mouse drag moves the box by the distance over the ratio", problemsOf(p));
    }

    // D2 mid-drag, before the pointer is up, the box and the line already show the move, and
    // the move sent one plan and no render.
    {
      await openPhoto("W", "D2");
      await enterCrop("D2");
      await clickPreset("4:5");
      await quiet();
      const r = await rect("crop-box");
      const [cx, cy] = [r.l + r.w / 2, r.t + r.h / 2];
      await press(cx, cy);
      const before = await plans();
      await moveTo(cx - 30, cy);
      await quiet();
      const p = [];
      // -30 / 0.514990234375 = -58.25, rounded to 58: 130 - 58 = 72.
      check(p, await readBox(), box(72, 0, 1339, 1071), "");
      check(p, await line(), "Crop 1339 × 1071 of 1600 × 1071 · the copy will be 1339 × 1071", "line ");
      check(p, (await plans()) - before, 1, "plans for one move ");
      check(p, await renders(), LOADED, "renders ");
      await release(cx - 30, cy);
      row("D2 mid-drag the box and the line show the move", problemsOf(p));
    }

    // D2b a drag renders nothing: not while the pointer is held still, and not after it is up.
    {
      await openPhoto("W", "D2b");
      await sizeTo("800");
      await enterCrop("D2b");
      await clickPreset("4:5");
      await quiet();
      const r = await rect("crop-box");
      const [cx, cy] = [r.l + r.w / 2, r.t + r.h / 2];
      await press(cx, cy);
      await moves(cx, cy, 5, -10, 0);
      await sleep(700);
      const p = [];
      check(p, await renders(), AFTER_BURST, "renders while held ");
      await release(cx - 50, cy);
      await sleep(700);
      check(p, await renders(), AFTER_BURST, "renders after the pointer is up ");
      // -50 / 0.514990234375 = -97.09, rounded to 97: 130 - 97 = 33.
      check(p, await readBox(), box(33, 0, 1339, 1071), "");
      row("D2b a drag renders nothing", problemsOf(p));
    }

    // D3 thirty moves of 1 CSS px are rounded once, from where the pointer went down.
    {
      await openPhoto("W", "D3");
      await enterCrop("D3");
      await clickPreset("4:5");
      await quiet();
      const r = await rect("crop-box");
      const [cx, cy] = [r.l + r.w / 2, r.t + r.h / 2];
      await press(cx, cy);
      await moves(cx, cy, 30, -1, 0);
      await release(cx - 30, cy);
      await quiet();
      // -30 / 0.514990234375 = -58.25, rounded once to 58: 72. Per move it would be 30 x 2 = 60: 70.
      row("D3 thirty 1 px moves are rounded once", expectEqual(await readBox(), box(72, 0, 1339, 1071)));
    }

    // D4 entering renders nothing; Done renders one finished preview, of the crop; a second
    // Done another.
    {
      await openPhoto("W", "D4");
      await sizeTo("800");
      await enterCrop("D4");
      const p = [];
      check(p, await renders(), AFTER_BURST, "renders in crop mode ");
      await clickPreset("4:5");
      await quiet();
      await click("crop-done");
      await waitFor(`window.__renders.preview === 3 && ${byId("busy")}.hidden`, "the preview after Done");
      await sleep(400);
      const shownSize = () => read(`${byId("preview")}.naturalWidth + " × " + ${byId("preview")}.naturalHeight`);
      check(p, await renders(), '{"load":1,"preview":3,"make":0}', "after Done ");
      // 1339 x 1071 at 800 px: 1071 x 800 / 1339 = 639.88, rounded to 640.
      check(p, await shownSize(), "800 × 640", "preview ");
      check(p, await focused(), "crop", "focus after Done ");
      await enterCrop("D4 again");
      await click("crop-done");
      await waitFor(`window.__renders.preview === 4 && ${byId("busy")}.hidden`, "the preview after a second Done");
      await sleep(400);
      check(p, await renders(), '{"load":1,"preview":4,"make":0}', "after a second Done ");
      row("D4 Done renders one finished preview of the crop", problemsOf(p));
    }

    // D5 Done mid-drag ends the drag: a move after it, with the button still down, changes
    // nothing and plans nothing.
    {
      await openPhoto("W", "D5");
      await enterCrop("D5");
      await clickPreset("4:5");
      await quiet();
      const r = await rect("crop-box");
      const [cx, cy] = [r.l + r.w / 2, r.t + r.h / 2];
      await press(cx, cy);
      await moveTo(cx - 30, cy);
      await quiet();
      await click("crop-done");
      await waitFor(`window.__renders.preview === 2 && ${byId("busy")}.hidden`, "the preview after Done");
      await sleep(300);
      const before = await plans();
      await moves(cx - 30, cy, 6, -10, 0);
      await release(cx - 90, cy);
      await sleep(700);
      const p = [];
      check(p, await readBox(), box(72, 0, 1339, 1071), "");
      check(p, (await plans()) - before, 0, "plans after Done ");
      check(p, await renders(), AFTER_BURST, "renders ");
      row("D5 a move after Done mid-drag changes nothing", problemsOf(p));
    }

    // D6 the box stops at the photo's edge, and keeps following a pointer that has left it.
    // The press is 14 CSS px inside the leading edge, and the first move takes the pointer
    // past it before the box has moved: only pointer capture delivers that move.
    {
      await openPhoto("W", "D6");
      await enterCrop("D6");
      await clickPreset("4:5");
      await quiet();
      const r = await rect("crop-box");
      const [x0, y0] = [r.r - 14, r.t + r.h / 2];
      await press(x0, y0);
      await moves(x0, y0, 45, 20, 0);
      await release(x0 + 900, y0);
      await quiet();
      // 1600 - 1339 = 261.
      row("D6 the box stops at the edge and follows a pointer that left it", expectEqual(await readBox(), box(261, 0, 1339, 1071)));
    }

    // D7 D1 at a device pixel ratio of 2: both sides of the ratio are CSS px, so the box is the same.
    {
      await cdp.send("Emulation.setDeviceMetricsOverride", { width: 1200, height: 900, deviceScaleFactor: 2, mobile: false });
      await cdp.send("Emulation.setScrollbarsHidden", { hidden: true });
      const p = [];
      try {
        await openPhoto("W", "D7");
        check(p, await read("window.devicePixelRatio"), 2, "devicePixelRatio ");
        await sizeTo("800");
        await enterCrop("D7");
        await clickPreset("4:5");
        await quiet();
        check(p, await ratio(), W_RATIO, "ratio ");
        const r = await rect("crop-box");
        const [cx, cy] = [r.l + r.w / 2, r.t + r.h / 2];
        await press(cx, cy);
        await moves(cx, cy, 10, -6, 0);
        await release(cx - 60, cy);
        await quiet();
        check(p, await readBox(), box(13, 0, 1339, 1071), "");
      } finally {
        await cdp.send("Emulation.setDeviceMetricsOverride", { width: 1200, height: 900, deviceScaleFactor: 1, mobile: false });
        await cdp.send("Emulation.setScrollbarsHidden", { hidden: true });
      }
      row("D7 a drag at a device pixel ratio of 2", problemsOf(p));
    }

    // D8 a lost pointer capture ends the drag: later moves, with the button still down and the
    // pointer over the box, change nothing.
    {
      await openPhoto("W", "D8");
      await enterCrop("D8");
      await clickPreset("4:5");
      await quiet();
      const r = await rect("crop-box");
      const [cx, cy] = [r.l + r.w / 2, r.t + r.h / 2];
      await press(cx, cy);
      await moveTo(cx - 30, cy);
      await quiet();
      const p = [];
      check(p, await read(`${byId("crop-box")}.hasPointerCapture(1)`), true, "captured ");
      await read(`${byId("crop-box")}.releasePointerCapture(1)`);
      await moves(cx - 30, cy, 6, -10, 0);
      await release(cx - 90, cy);
      await quiet();
      check(p, await readBox(), box(72, 0, 1339, 1071), "");
      check(p, await renders(), LOADED, "renders ");
      row("D8 a lost pointer capture ends the drag", problemsOf(p));
    }

    // D9 Reset then Done: no crop, and the finished preview is the whole photo.
    {
      await openPhoto("W", "D9");
      await sizeTo("800");
      await enterCrop("D9");
      await clickPreset("4:5");
      await quiet();
      await click("crop-reset");
      await quiet();
      const p = [];
      // 1071 x 800 / 1600 = 535.5, rounded to 536.
      check(p, await line(), "The whole photo, 1600 × 1071 · the copy will be 800 × 536", "line ");
      await click("crop-done");
      await waitFor(`window.__renders.preview === 3 && ${byId("busy")}.hidden`, "the preview after Done");
      await sleep(400);
      check(p, await read(`${byId("preview")}.naturalWidth + " × " + ${byId("preview")}.naturalHeight`), "800 × 536", "preview ");
      row("D9 Reset then Done previews the whole photo", problemsOf(p));
    }

    // The pointer events the box receives, as type:pointerType, recorded by the check.
    const RECORD_POINTERS = `(() => {
      window.__pointers = [];
      for (const t of ["pointerdown", "pointermove", "pointerup", "pointercancel"]) {
        ${byId("crop-box")}.addEventListener(t, (e) => window.__pointers.push(e.type + ":" + e.pointerType), true);
      }
    })()`;
    const pointerKinds = async () => [...new Set(await read("window.__pointers"))].sort().join(" ");

    // T1 a touch drag moves the box as a mouse drag does.
    {
      await openPhoto("W", "T1");
      await enterCrop("T1");
      await clickPreset("1:1");
      await quiet();
      await read(RECORD_POINTERS);
      const r = await rect("crop-box");
      const [cx, cy] = [r.l + r.w / 2, r.t + r.h / 2];
      await touch("touchStart", [{ x: cx, y: cy, id: 1 }]);
      for (let i = 1; i <= 10; i++) await touch("touchMove", [{ x: cx - 5 * i, y: cy, id: 1 }]);
      await touch("touchEnd", []);
      await quiet();
      const p = [];
      // 1:1 on W is 1071 x 1071 at x = (1600 - 1071) / 2 = 264.5, floored. -50 / 0.514990234375
      // = -97.09, rounded to 97: 264 - 97 = 167.
      check(p, await readBox(), box(167, 0, 1071, 1071), "");
      check(p, await line(), "Crop 1071 × 1071 of 1600 × 1071 · the copy will be 1071 × 1071", "line ");
      check(p, await pointerKinds(), "pointerdown:touch pointermove:touch pointerup:touch", "events ");
      row("T1 a touch drag moves the box", problemsOf(p));
    }

    // T2 a cancelled touch keeps the box where the last move put it, and renders nothing.
    {
      await openPhoto("W", "T2");
      await enterCrop("T2");
      await clickPreset("1:1");
      await quiet();
      await read(RECORD_POINTERS);
      const r = await rect("crop-box");
      const [cx, cy] = [r.l + r.w / 2, r.t + r.h / 2];
      await touch("touchStart", [{ x: cx, y: cy, id: 1 }]);
      for (let i = 1; i <= 4; i++) await touch("touchMove", [{ x: cx - 5 * i, y: cy, id: 1 }]);
      await touch("touchCancel", []);
      await sleep(700);
      const p = [];
      // -20 / 0.514990234375 = -38.84, rounded to 39: 264 - 39 = 225.
      check(p, await readBox(), box(225, 0, 1071, 1071), "");
      check(p, (await read("window.__pointers")).includes("pointercancel:touch"), true, "pointercancel seen ");
      check(p, await renders(), LOADED, "renders ");
      row("T2 a cancelled touch keeps its last move", problemsOf(p));
    }

    // T3 a second pointer is ignored while one is dragging.
    {
      await openPhoto("W", "T3");
      await enterCrop("T3");
      await clickPreset("1:1");
      await quiet();
      const r = await rect("crop-box");
      const [cx, cy] = [r.l + r.w / 2, r.t + r.h / 2];
      await press(cx, cy);
      const before = await plans();
      await touch("touchStart", [{ x: cx, y: cy + 40, id: 1 }]);
      for (let i = 1; i <= 10; i++) await touch("touchMove", [{ x: cx - 5 * i, y: cy + 40, id: 1 }]);
      await touch("touchEnd", []);
      await quiet();
      const p = [];
      check(p, await readBox(), box(264, 0, 1071, 1071), "");
      check(p, (await plans()) - before, 0, "plans ");
      await release(cx, cy);
      row("T3 a second pointer is ignored", problemsOf(p));
    }

    // T4 the box takes touch from the browser: a vertical touch drag moves the box and does not
    // scroll the page.
    {
      await openPhoto("W", "T4");
      await enterCrop("T4");
      await clickPreset("16:9");
      await quiet();
      await read(RECORD_POINTERS);
      const p = [];
      // 16:9 on W: 1600 x (2 x 1600 x 9 + 16) / 32 floored = 900, at y = (1071 - 900) / 2 = 85.5, floored.
      check(p, await readBox(), box(0, 85, 1600, 900), "16:9 box ");
      const r = await rect("crop-box");
      const [cx, cy] = [r.l + r.w / 2, r.t + r.h / 2];
      await touch("touchStart", [{ x: cx, y: cy, id: 1 }]);
      for (let i = 1; i <= 10; i++) await touch("touchMove", [{ x: cx, y: cy - 5 * i, id: 1 }]);
      await touch("touchEnd", []);
      await quiet();
      // -50 / 0.514990234375 = -97: 85 - 97 stops at 0.
      check(p, await readBox(), box(0, 0, 1600, 900), "");
      check(p, await read("window.scrollY"), 0, "scrollY ");
      check(p, (await read("window.__pointers")).includes("pointercancel:touch"), false, "pointercancel seen ");
      row("T4 a vertical touch drag moves the box, not the page", problemsOf(p));
    }

    // K1-K5: keys on the box and on its bottom-right corner. Each press is read from the box.
    const focusBox = () => read(`${byId("crop-box")}.focus()`);
    const focusCorner = () => read(`document.querySelector('#crop-box [data-handle="se"]').focus()`);

    // K1 an arrow moves the box by 1 photo pixel, each way.
    {
      await openPhoto("W", "K1");
      await enterCrop("K1");
      await clickPreset("4:5");
      await quiet();
      await focusBox();
      const p = [];
      await key("ArrowLeft");
      await quiet();
      check(p, await readBox(), box(129, 0, 1339, 1071), "Left ");
      check(p, await line(), "Crop 1339 × 1071 of 1600 × 1071 · the copy will be 1339 × 1071", "line ");
      await key("ArrowRight");
      await key("ArrowRight");
      await quiet();
      check(p, await readBox(), box(131, 0, 1339, 1071), "Right twice ");
      row("K1 an arrow moves the box 1 pixel", problemsOf(p));
    }

    // K2 Shift and an arrow moves it 10, each way.
    {
      await openPhoto("W", "K2");
      await enterCrop("K2");
      await clickPreset("4:5");
      await quiet();
      await focusBox();
      const p = [];
      await key("ArrowLeft", SHIFT);
      await quiet();
      check(p, await readBox(), box(120, 0, 1339, 1071), "Shift+Left ");
      await key("ArrowRight", SHIFT);
      await key("ArrowRight", SHIFT);
      await quiet();
      check(p, await readBox(), box(140, 0, 1339, 1071), "Shift+Right twice ");
      row("K2 Shift and an arrow moves the box 10 pixels", problemsOf(p));
    }

    // K3 arrows on the focused bottom-right corner resize the box, by 1 and by 10, each way.
    {
      await openPhoto("W", "K3");
      await enterCrop("K3");
      await clickPreset("4:5");
      await quiet();
      await focusCorner();
      const p = [];
      await key("ArrowLeft");
      await key("ArrowUp");
      await quiet();
      check(p, await readBox(), box(130, 0, 1338, 1070), "Left, Up ");
      await key("ArrowLeft", SHIFT);
      await key("ArrowUp", SHIFT);
      await quiet();
      check(p, await readBox(), box(130, 0, 1328, 1060), "Shift+Left, Shift+Up ");
      await key("ArrowRight", SHIFT);
      await key("ArrowDown");
      await quiet();
      check(p, await readBox(), box(130, 0, 1338, 1061), "Shift+Right, Down ");
      check(p, await line(), "Crop 1338 × 1061 of 1600 × 1071 · the copy will be 1338 × 1061", "line ");
      row("K3 arrows on the corner resize the box", problemsOf(p));
    }

    // K4 a key with nothing to move sends no plan and leaves the line.
    {
      await openPhoto("W", "K4");
      await enterCrop("K4");
      await focusBox();
      const before = await plans();
      for (const k of ["ArrowLeft", "ArrowUp", "ArrowRight", "ArrowDown"]) await key(k);
      await focusCorner();
      for (const k of ["ArrowRight", "ArrowDown"]) await key(k, SHIFT);
      await quiet();
      const p = [];
      check(p, (await plans()) - before, 0, "plans ");
      check(p, await line(), "The whole photo, 1600 × 1071 · the copy will be 1600 × 1071", "line ");
      check(p, await readBox(), box(0, 0, 1600, 1071), "");
      row("K4 a key with nothing to move plans nothing", problemsOf(p));
    }

    // K5 Alt or Ctrl with an arrow is the browser's: the box does not move, and the key's default
    // is not prevented.
    {
      await openPhoto("W", "K5");
      await enterCrop("K5");
      await clickPreset("4:5");
      await quiet();
      await focusBox();
      await read(`(() => { window.__prevented = []; window.addEventListener("keydown", (e) => window.__prevented.push(e.defaultPrevented)); })()`);
      await key("ArrowLeft", ALT);
      await key("ArrowLeft", CTRL);
      await key("ArrowLeft");
      await quiet();
      const p = [];
      check(p, JSON.stringify(await read("window.__prevented")), "[false,false,true]", "defaultPrevented ");
      check(p, await readBox(), box(129, 0, 1339, 1071), "after Alt+Left, Ctrl+Left, Left ");
      row("K5 Alt or Ctrl with an arrow is left to the browser", problemsOf(p));
    }

    // O1-O4: a preset follows the photo's orientation. Each photo takes a preset written landscape
    // (3:2), Swap, then one written portrait (4:5) and 1:1.
    async function orientationRow(which, name, steps) {
      await openPhoto(which, name);
      await enterCrop(name);
      const p = [];
      check(p, await read(`${byId("crop-base")}.naturalWidth + " × " + ${byId("crop-base")}.naturalHeight`), PHOTOS[which].size, "base ");
      for (const [act, wantBox, wantLine] of steps) {
        if (act === "Swap") await click("crop-swap");
        else await clickPreset(act);
        await quiet();
        check(p, await readBox(), wantBox, `${act}: `);
        check(p, await line(), wantLine, `${act}: line `);
      }
      row(name, problemsOf(p));
    }
    // A portrait 1071 x 1600: 3:2 follows to 2:3, (2 x 1600 x 2 + 3) / 6 floored = 1067 wide at
    // x 2; Swap is 3:2 as shown, 1071 x 714 at y (1600 - 714) / 2 = 443; 4:5 is 1071 x 1339 at
    // y 130; 1:1 is 1071 x 1071 at y 264.
    const portrait = (of) => [
      ["3:2", box(2, 0, 1067, 1600), `Crop 2:3, 1067 × 1600 of ${of} · the copy will be 1067 × 1600`],
      ["Swap", box(0, 443, 1071, 714), `Crop 3:2, 1071 × 714 of ${of} · the copy will be 1071 × 714`],
      ["4:5", box(0, 130, 1071, 1339), `Crop 4:5, 1071 × 1339 of ${of} · the copy will be 1071 × 1339`],
      ["1:1", box(0, 264, 1071, 1071), `Crop 1:1, 1071 × 1071 of ${of} · the copy will be 1071 × 1071`],
    ];
    await orientationRow("R", "O1 presets follow R's upright orientation", portrait("1071 × 1600"));
    await orientationRow("P", "O2 presets follow P's orientation", portrait("1071 × 1600"));
    // A square 1071: a preset keeps the order it is written in. 3:2 is 1071 x 714 at y 178, Swap
    // 714 x 1071 at x 178, 4:5 is (2 x 1071 x 4 + 5) / 10 floored = 857 x 1071 at x 107.
    await orientationRow("S", "O3 presets on the square S keep their written order", [
      ["3:2", box(0, 178, 1071, 714), "Crop 3:2, 1071 × 714 of 1071 × 1071 · the copy will be 1071 × 714"],
      ["Swap", box(178, 0, 714, 1071), "Crop 2:3, 714 × 1071 of 1071 × 1071 · the copy will be 714 × 1071"],
      ["4:5", box(107, 0, 857, 1071), "Crop 4:5, 857 × 1071 of 1071 × 1071 · the copy will be 857 × 1071"],
      ["1:1", box(0, 0, 1071, 1071), "Crop 1:1, 1071 × 1071 of 1071 × 1071 · the copy will be 1071 × 1071"],
    ]);
    // Landscape W 1600 x 1071: 3:2 is 1600 x 1067 at y 2; Swap is 2:3, 714 x 1071 at x 443; 4:5
    // follows to 5:4, 1339 x 1071 at x 130.
    await orientationRow("W", "O4 presets follow W's orientation", [
      ["3:2", box(0, 2, 1600, 1067), "Crop 3:2, 1600 × 1067 of 1600 × 1071 · the copy will be 1600 × 1067"],
      ["Swap", box(443, 0, 714, 1071), "Crop 2:3, 714 × 1071 of 1600 × 1071 · the copy will be 714 × 1071"],
      ["4:5", box(130, 0, 1339, 1071), "Crop 5:4, 1339 × 1071 of 1600 × 1071 · the copy will be 1339 × 1071"],
      ["1:1", box(264, 0, 1071, 1071), "Crop 1:1, 1071 × 1071 of 1600 × 1071 · the copy will be 1071 × 1071"],
    ]);

    // E1 the corner handle is reachable on the photo's own corner: a press 2 CSS px inside it
    // resizes the box.
    {
      await openPhoto("W", "E1");
      await enterCrop("E1");
      const r = await rect("crop-box");
      const [x0, y0] = [r.r - 2, r.b - 2];
      const p = [];
      check(p, await read(`document.elementFromPoint(${x0}, ${y0})?.dataset?.handle ?? document.elementFromPoint(${x0}, ${y0})?.tagName`), "se", "under the press ");
      await press(x0, y0);
      await moves(x0, y0, 10, -5, -5);
      await release(x0 - 50, y0 - 50);
      await quiet();
      // -50 / 0.514990234375 = -97.09, rounded to 97 each way: 1503 x 974.
      check(p, await readBox(), box(0, 0, 1503, 974), "");
      row("E1 the corner handle works on the photo's corner", problemsOf(p));
    }

    // E2 on the thin T (27 CSS px wide) the handles shrink with the box: its middle still moves it,
    // and its corners still resize it.
    {
      await openPhoto("T", "E2");
      await enterCrop("E2");
      const p = [];
      check(p, await ratio(), TALL_RATIO, "ratio ");
      const handle = (h) =>
        read(`(() => { const r = document.querySelector('#crop-box [data-handle="${h}"]').getBoundingClientRect(); return Math.round(r.width * 100) / 100 + " × " + Math.round(r.height * 100) / 100; })()`);
      // 64 x 0.421875 = 27 CSS px wide, 675 tall: a corner is min(24, 33% of 27 = 8.91) wide and
      // 24 tall; a side handle is min(12, 17% of 27 = 4.59) wide, which Chrome lays out in 1/64 px
      // as 4.578125; it runs from 24 below the top to 24 above the bottom, 675 - 48 = 627.
      check(p, await handle("nw"), "8.91 × 24", "corner ");
      check(p, await handle("w"), "4.58 × 627", "west side ");
      const r = await rect("crop-box");
      check(p, await read(`document.elementFromPoint(${r.l + r.w / 2}, ${r.t + r.h / 2}).id`), "crop-box", "under the middle ");
      await press(r.l + 4, r.t + 4);
      await moves(r.l + 4, r.t + 4, 10, 0, 10);
      await release(r.l + 4, r.t + 104);
      await quiet();
      // 100 / 0.421875 = 237.04, rounded to 237: the top edge moves down 237.
      check(p, await readBox(), box(0, 237, 64, 1363), "nw corner ");
      const m = await rect("crop-box");
      const [mx, my] = [m.l + m.w / 2, m.t + m.h / 2];
      await press(mx, my);
      await moves(mx, my, 5, 0, -10);
      await release(mx, my - 50);
      await quiet();
      // -50 / 0.421875 = -118.52, rounded to 119: 237 - 119 = 118.
      check(p, await readBox(), box(0, 118, 64, 1363), "move ");
      const s = await rect("crop-box");
      await press(s.r - 3, s.b - 4);
      await moves(s.r - 3, s.b - 4, 5, 0, -10);
      await release(s.r - 3, s.b - 54);
      await quiet();
      // The bottom edge moves up 119: 1363 - 119 = 1244.
      check(p, await readBox(), box(0, 118, 64, 1244), "se corner ");
      check(p, await line(), "Crop 64 × 1244 of 64 × 1600 · the copy will be 64 × 1244", "line ");
      row("E2 on a thin box the middle moves it and the corners resize it", problemsOf(p));
    }

    // NF1 a box where no watermark size fits, during a drag: blocked, then fits, then blocked again;
    // Done then shows the published photo with the reason and renders nothing.
    {
      await openPhoto("T", "NF1");
      await blockT("NF1");
      await enterCrop("NF1");
      const p = [];
      check(p, await fitLine(), "BLOCKED | The whole photo, 64 × 1600 · the copy will be 16 × 400", "on entry: ");
      check(p, await read(`${byId("make")}.disabled && ${byId("wm-capped")}.hidden`), true, "Make disabled, no made-smaller note: ");
      const r = await rect("crop-box");
      const [x0, y0] = [r.l + 4, r.t + 4];
      await press(x0, y0);
      await moves(x0, y0, 10, 0, 10);
      await quiet();
      // 237 down: 64 x 1363 is 400 x 64 / 1363 = 18.78, rounded to 19 wide at 400.
      check(p, await fitLine(), "fits | Crop 64 × 1363 of 64 × 1600 · the copy will be 19 × 400", "step 1: ");
      await moveTo(x0, y0);
      await quiet();
      check(p, await fitLine(), "BLOCKED | Crop 64 × 1600 of 64 × 1600 · the copy will be 16 × 400", "step 2: ");
      await release(x0, y0);
      await click("crop-done");
      await sleep(700);
      const after = await read(
        `({ blocked: !${byId("make-blocked")}.hidden, disabled: ${byId("make")}.disabled, path: new URL(${byId("preview")}.src).pathname })`,
      );
      check(p, JSON.stringify(after), JSON.stringify({ blocked: true, disabled: true, path: PUBLISHED_T }), "after Done ");
      check(p, await renders(), LOADED, "renders ");
      row("NF1 a box where no size fits blocks live, and Done shows the published photo", problemsOf(p));
    }

    // A1 the ARIA state: Crop, the box, the corner, the presets, Swap, the status and the tab order.
    {
      await openPhoto("W", "A1");
      const p = [];
      const pressed = () =>
        read(`[...document.querySelectorAll("#crop-controls .preset")].filter((b) => b.getAttribute("aria-pressed") === "true").map((b) => b.textContent).join(",")`);
      const swapOff = () => read(`${byId("crop-swap")}.disabled`);
      check(p, await read(`${byId("crop")}.getAttribute("aria-pressed")`), "false", "Crop before ");
      await enterCrop("A1");
      check(p, await read(`${byId("crop")}.getAttribute("aria-pressed")`), "true", "Crop in crop mode ");
      check(p, await focused(), "crop-box", "focus on entry ");
      // The preview is out of the layout and the accessibility tree, not just squeezed to no width
      // beside the box: its alt is the caption, which would otherwise be read twice.
      check(p, await read(`getComputedStyle(${byId("preview")}).display`), "none", "the preview's display in crop mode ");
      const attrs = await read(`(() => {
        const b = ${byId("crop-box")};
        const a = (e, n) => e.getAttribute(n);
        const hs = [...b.querySelectorAll(".handle")];
        const se = b.querySelector('[data-handle="se"]');
        return [a(b, "role"), a(b, "aria-roledescription"), a(b, "aria-label"), a(b, "aria-describedby"), a(b, "tabindex"),
          a(se, "tabindex"), a(se, "aria-label"), a(se, "aria-describedby"),
          hs.filter((h) => h !== se && (h.hasAttribute("tabindex") || h.hasAttribute("role"))).length, hs.length,
          a(${byId("crop-base")}, "alt"), a(${byId("crop-status")}, "role"),
          ${byId("crop-help")}.textContent.replace(/\\s+/g, " ").trim()].join(" | ");
      })()`);
      check(
        p,
        attrs,
        "group | crop box | Crop box | crop-help | 0 | 0 | Bottom-right corner | crop-help | 0 | 8 |  | status | " +
          "Arrow keys move the box, Shift for 10 pixels. Arrow keys on its bottom-right corner resize it.",
        "attributes ",
      );
      check(p, `${await pressed()}|${await swapOff()}`, "|true", "no crop: pressed, Swap disabled ");
      await clickPreset("3:2");
      await quiet();
      check(p, `${await pressed()}|${await swapOff()}`, "3:2|false", "3:2: ");
      await focusBox();
      await key("ArrowUp");
      await sleep(450);
      check(p, `${await pressed()}|${await swapOff()}`, "|true", "after a key: ");
      check(p, await readBox(), box(0, 1, 1600, 1067), "after Up ");
      check(p, await read(`${byId("crop-status")}.textContent`), "Crop 1600 × 1067 of 1600 × 1071 · the copy will be 1600 × 1067", "status after the key settles ");
      await clickPreset("1:1");
      await quiet();
      check(p, `${await pressed()}|${await swapOff()}`, "1:1|true", "1:1: ");
      await click("crop-reset");
      await quiet();
      check(p, `${await pressed()}|${await swapOff()}`, "|true", "Reset: ");
      await focusBox();
      const order = [];
      for (let i = 0; i < 8; i++) {
        await key("Tab");
        order.push(await focused());
      }
      check(p, order.join(" "), "se crop 1:1 4:5 3:2 16:9 crop-reset crop-done", "Tab order ");
      await key("Tab");
      check(p, await focused(), "size", "Tab after Done ");
      await click("crop-done");
      check(p, await read(`${byId("crop")}.getAttribute("aria-pressed")`), "false", "Crop after Done ");
      row("A1 the ARIA state of the crop controls", problemsOf(p));
    }

    // A2 #make-blocked (a status region) changes only when the fit does: once for a drag that
    // crosses from blocked to fits.
    {
      await openPhoto("T", "A2");
      await blockT("A2");
      await enterCrop("A2");
      await read(`(() => { window.__blockedChanges = 0; new MutationObserver((rs) => (window.__blockedChanges += rs.length)).observe(${byId("make-blocked")}, { attributes: true, childList: true, subtree: true, characterData: true }); })()`);
      const r = await rect("crop-box");
      const [x0, y0] = [r.l + 4, r.t + 4];
      await press(x0, y0);
      // 15 moves of 10 CSS px: blocked at first, fits from 64 x 1363 (the 10th), and fits for five more.
      const fits = [];
      for (let i = 1; i <= 15; i++) {
        await moveTo(x0, y0 + 10 * i);
        await quiet();
        fits.push((await fitLine()).split(" |")[0] === "fits" ? "F" : "B");
      }
      await release(x0, y0 + 150);
      await quiet();
      const p = [];
      // 150 / 0.421875 = 355.56, rounded to 356: 64 x 1244, 400 x 64 / 1244 = 20.58, so 21 wide.
      check(p, await fitLine(), "fits | Crop 64 × 1244 of 64 × 1600 · the copy will be 21 × 400", "");
      check(p, fits.join(""), "BBBBBBBBBFFFFFF", "fit per move ");
      check(p, await read("window.__blockedChanges"), 1, "changes to #make-blocked over the drag ");
      row("A2 the blocked message changes only when the fit does", problemsOf(p));
    }

    // C1 Crop is disabled while a copy is being made, and comes back after it.
    {
      await openPhoto("W", "C1");
      await read(setControl("format", "avif"));
      await afterPost(
        "make",
        50,
        `window.__c1 = ${byId("crop")}.disabled; ${byId("crop")}.click(); window.__c1view = ${byId("crop-view")}.hidden;`,
      );
      await read(CLICK_MAKE);
      await settle("the AVIF copy to end on W", 1);
      const p = [];
      check(p, await read("window.__c1"), true, "Crop disabled at +50 ms: ");
      check(p, await read("window.__c1view"), true, "crop view hidden after a click at +50 ms: ");
      check(p, await read(`${byId("crop")}.disabled`), false, "Crop disabled after the copy: ");
      check(p, await read(`${byId("result")}.hidden`), false, "result hidden: ");
      row("C1 Crop is disabled while a copy is made", problemsOf(p));
    }

    // C2 a preview scheduled just before Crop does not render in crop mode.
    {
      await openPhoto("W", "C2");
      await read(`(() => { ${setControl("size", "800")}; setTimeout(() => ${byId("crop")}.click(), 20); })()`);
      await sleep(700);
      const p = [];
      check(p, await renders(), LOADED, "renders in crop mode ");
      await click("crop-done");
      await waitFor(`window.__renders.preview === 2 && ${byId("busy")}.hidden`, "the preview after Done");
      row("C2 a preview scheduled before Crop does not render in crop mode", problemsOf(p));
    }

    // C3 Make is disabled in crop mode, and a click on it there makes nothing even if the
    // button lags; after Done it comes back.
    {
      await openPhoto("W", "C3");
      await enterCrop("C3");
      const p = [];
      check(p, await read(`${byId("make")}.disabled`), true, "in crop mode disabled=");
      await read(`(() => { ${byId("make")}.disabled = false; ${byId("make")}.click(); })()`);
      await sleep(1000);
      check(p, await renders(), LOADED, "a click in crop mode: renders ");
      check(p, await read(`${byId("result")}.hidden && ${byId("error")}.hidden && !${byId("crop-view")}.hidden`), true, "a click in crop mode: result hidden, no error, still cropping: ");
      await click("crop-done");
      await sleep(100);
      check(p, await read(`${byId("make")}.disabled`), false, "after Done disabled=");
      row("C3 Make is disabled in crop mode", problemsOf(p));
    }

    // C4 control: Make pressed straight after Done copies the crop on screen, and shows it.
    {
      await openPhoto("W", "C4");
      await read(setControl("format", "png"));
      await enterCrop("C4");
      await clickPreset("4:5");
      await quiet();
      await read(`(() => { ${byId("crop-done")}.click(); ${CLICK_MAKE}; })()`);
      await settle("the PNG copy after Done", 1);
      row("C4 a copy made straight after Done is the crop's", await shown("1339 × 1071 · PNG", '{"load":1,"preview":2,"make":1}'));
    }

    // C5 a form change in crop mode updates the line, with one plan and no render.
    {
      await openPhoto("W", "C5");
      await enterCrop("C5");
      await clickPreset("4:5");
      await quiet();
      const before = await plans();
      await read(setControl("size", "800"));
      await quiet();
      const p = [];
      check(p, await line(), "Crop 5:4, 1339 × 1071 of 1600 × 1071 · the copy will be 800 × 640", "line ");
      check(p, (await plans()) - before, 1, "plans ");
      await sleep(600);
      check(p, await renders(), LOADED, "renders ");
      row("C5 a form change in crop mode updates only the line", problemsOf(p));
    }

    // C6 Enter in a text field submits nothing in crop mode (Make, the form's default button, is
    // disabled); out of crop mode the same Enter makes a copy.
    {
      await openPhoto("W", "C6");
      await read(setControl("format", "png"));
      await sizeTo("400");
      await read(`(() => { window.__submits = 0; ${byId("controls")}.addEventListener("submit", () => window.__submits++, true); })()`);
      await enterCrop("C6");
      await read(`${byId("wm-text")}.focus()`);
      await key("Enter");
      await sleep(700);
      const p = [];
      check(p, `${await read("window.__submits")} ${await renders()}`, `0 ${AFTER_BURST}`, "in crop mode: submits, renders ");
      await click("crop-done");
      await waitFor(`window.__renders.preview === 3 && ${byId("busy")}.hidden && !${byId("make")}.disabled`, "the preview after Done");
      await read(`${byId("wm-text")}.focus()`);
      await key("Enter");
      await settle("the PNG copy from Enter", 1);
      check(p, await read("window.__submits"), 1, "out of crop mode: submits ");
      const o = await readShown();
      check(p, o.result?.startsWith("400 × 268 · PNG") ?? false, true, `out of crop mode: the result ${q(o.result)} starts 400 × 268 · PNG: `);
      row("C6 Enter in a text field submits nothing in crop mode", problemsOf(p));
    }

    // C7 a preview whose plan is in flight when Crop is pressed renders nothing in crop mode.
    {
      await openPhoto("W", "C7");
      // On the preview's own plan: post it, then press Crop in the same task, so its reply lands
      // in crop mode.
      await read(`(() => {
        const inner = Worker.prototype.postMessage;
        Worker.prototype.postMessage = function (m, ...rest) {
          if (!m || m.type !== "plan") return inner.call(this, m, ...rest);
          Worker.prototype.postMessage = inner;
          const out = inner.call(this, m, ...rest);
          ${byId("crop")}.click();
          return out;
        };
      })()`);
      await read(setControl("size", "800"));
      await sleep(1000);
      const p = [];
      check(p, await read(`!${byId("crop-view")}.hidden`), true, "in crop mode: ");
      check(p, await renders(), LOADED, "renders ");
      check(p, await read(`${byId("busy")}.hidden`), true, "busy hidden: ");
      row("C7 a preview in flight at Crop renders nothing", problemsOf(p));
    }

    // H22 and H23: Make's own plan is for a form that changed while it was in flight. T at 400 with
    // the watermark centred fits; bottom right does not. In one tick the position goes to bottom
    // right and Make is clicked; as Make's plan is posted, the form changes again. The plan's block
    // is never drawn, and the stale-copy note shows.
    async function stalePlanRow(name, change, wantRenders, blockAfterMs) {
      await openPhoto("T", name);
      await blockT(name);
      await read(setControl("wm-gravity", "center"));
      await waitFor(`${byId("make-blocked")}.hidden && !${byId("make")}.disabled && ${byId("busy")}.hidden && window.__renders.preview === 2`, `the centred mark on ${name}`);
      await sleep(300);
      await read(`(() => {
        const el = ${byId("make-blocked")};
        window.__blockShown = [];
        new MutationObserver(() => { if (!el.hidden) window.__blockShown.push(Math.round(performance.now() - window.__clickAt)); }).observe(el, { attributes: true });
        const inner = Worker.prototype.postMessage;
        Worker.prototype.postMessage = function (m, ...rest) {
          if (!m || m.type !== "plan") return inner.call(this, m, ...rest);
          Worker.prototype.postMessage = inner;
          const out = inner.call(this, m, ...rest);
          ${change};
          return out;
        };
      })()`);
      await read(`(() => { window.__clickAt = performance.now(); ${setControl("wm-gravity", "southeast")}; ${CLICK_MAKE}; })()`);
      await sleep(1500);
      const p = [];
      const o = await readShown();
      check(p, o.note, `note: ${STALE_COPY}`, "the note is ");
      check(p, await renders(), wantRenders, "renders ");
      const early = (await read("window.__blockShown")).filter((t) => t < blockAfterMs);
      if (early.length) p.push(`the block was shown at +${early.join(", +")} ms`);
      row(name, problemsOf(p));
    }
    await stalePlanRow("H22 a stale plan's block is never shown", setControl("wm-gravity", "center"), '{"load":1,"preview":3,"make":0}', Infinity);
    // A format change schedules no preview: the block the debounced preview draws for bottom right
    // (correct for the form on screen) is at about +200 ms; Make's own plan lands within a few ms.
    await stalePlanRow("H23 a stale plan's block is not drawn after a format change", setControl("format", "png"), '{"load":1,"preview":2,"make":0}', 150);
```

### The rows by family (37)

- **Drags (10): D1–D9 and D2b.** D1 the move over the ratio at size 800; D2 the box and line mid-drag, with one
  plan per move; D2b no render while held or after `pointerup`; D3 thirty 1 px moves rounded once; D4 one
  finished preview per Done, of the crop, and focus back on Crop; D5 Done mid-drag; D6 the clamp with the pointer
  outside the box; D7 D1 at DPR 2; D8 `lostpointercapture`; D9 Reset then Done.
- **Touch (4): T1–T4.** A drag, `pointercancel` keeping the last move, a second pointer ignored, `touch-action`.
- **Keys (5): K1–K5.** 1 px each way, 10 px each way, the corner's resize, a key with nothing to move, Alt and
  Ctrl left alone.
- **Orientation (4): O1 R, O2 P, O3 S, O4 W.** Each takes 3:2 (written landscape), Swap, 4:5 (written portrait)
  and 1:1, so every photo sees a preset in each written order (trap 20).
- **Hit area (2): E1, E2.** The corner on the photo's corner; the thin box.
- **The blocked state (2): NF1, A2.**
- **ARIA (1): A1.**
- **Crop mode and Make (7): C1–C7.**
- **The stale plan (2): H22, H23.**

How the count was derived: the frame's list (D×10, T×4, K×5, O×3, E1, NF1, A1, C1–C6, H22 = 32 ids, though its
text says 29), plus H23 (ruled), C7 and A2 (design corrections 1 and 2), E2 (the handle-size rule, prompt call 1)
and O4 (W's presets: D1 covers only 4:5 on W). Total page rows: 21 + 37 = 58.

### On today's page

Run through `DDPHOTOS_EDIT_DIR` on a copy of today's page, the check runs H1–H21 green, then D1 stops the run:
`ddphotos-page: 20 rows, 1 failed` with `FAIL Error: TypeError: Cannot read properties of null (reading 'click')`
(there is no `#crop`; H8 never runs because the run stops). Driven.
The build writes the rows and helpers first, runs them against today's page and quotes that line, then builds.

### The behaviour sentences, each on every exit path

1. **"A drag renders nothing":** held (D2b), `pointerup` (D2b), `pointercancel` (T2), Done mid-drag (D5),
   `lostpointercapture` (D8). In-flight operations: a preview pending at Crop (C2) or in flight (C7); a plan (each
   live plan is a `plan`, never a `preview`: D2 counts one plan and no render); a make (can't be in flight: Crop
   is disabled while making, C1).
2. **"Done shows the finished preview":** from a box (D4), a preset (D4's 4:5), no crop (D9), and a blocked box
   (NF1: the published photo and the reason).
3. **"The line gives the crop and the copy's size as you go":** pointer (D1, D2), touch (T1), keys (K1–K3), a form
   change (C5).
4. **"A preset follows the photo's orientation":** W, P, R and S, both written orders (O1–O4).
5. **"Make is disabled in crop mode, and Crop while a copy is encoding":** C3 and C6; C1.
6. **"A plan for a form no longer on screen is never drawn":** Make's plan after a position change (H22) and a
   format change (H23); a preview's plan in flight at Crop (C7); a live plan (needs no check: M13 green both ways).

## Implementation Context

*Read this section (and the files it points to) before starting
the build cycle. It is the equivalent of a handoff document, folded
into the spec since there is no separate receiving agent.*

### Decisions that apply

- `DEC-120`: the reply rules. Rule 4 is amended by this build ("DEC-120's rule 4, amended"); rules 1 and 2 now
  hold for crop changes, Done and crop mode.
- `DEC-119`: the page never makes an unmarked copy on its own. Done on a blocked plan shows the published photo
  and renders nothing (NF1).
- `DEC-118`: the recipe model: `MIN_CROP = 64`, `cropReducer`'s state and actions, a preset emits `aspect` plus
  the orientation key, a dragged box emits a box. Unchanged; the page only dispatches.
- `DEC-112`, `DEC-110`: unchanged. No Rust or wasm change, so the parity table is unchanged.

### Constraints that apply

- `test-before-implementation`: write the helpers and the 37 rows first, run them on today's page through the
  override and quote the stopping line ("On today's page"), then build.
- `one-spec-per-pr`: this spec only. No straighten, no test-bed round.
- `cost-captured-per-cycle`: the build appends its `cost.sessions` entry.

### Overlap with other open work

Taken 2026-12-02 20:12 local, with `gh pr list --state open --json number,title,files` (empty) and `git branch
-r`:
- **No open PR.** PR #237 (the heifer swap) is now `CLOSED`, so it no longer needs parking.
- The pushed branches are older design and feature branches, all merged or abandoned; none has a commit on
  `integrations/ddphotos/edit/` or `tests/ddphotos_*.mjs` that isn't on `main`.
- The build re-runs both commands at its Step 0 and records any file the map missed.

### Prior related work

- `SPEC-166` (shipped, PR #276): `syncMake`, the form generation, `endDrag`, `DDPHOTOS_EDIT_DIR`, H12–H21, DEC-120.
- `SPEC-165` (shipped): `showFit`, the blocked plan, H9–H11.
- `SPEC-164` (shipped): `cropReducer`, `sizeLine`, `toCopyDelta`, the page check and trap 22's `open`.
- `SPEC-161` (shipped): the recipe model and the parity harness.

### The code (the prototype's, for reference)

The prototype is the spec's reference implementation. The build may restyle it but keeps every behaviour the rows
pin, the order in `enterCrop`, `leaveCrop` and `makeCopy`, and the one-writer rule for each button's `disabled`.
Comments stay plain and behaviour-first, with no spec or DEC ids.

**`edit.js`, the small changes:**
- the import: `import { cliRecipe, cropBox, cropReducer, pixelRecipe, sizeLine, toCopyDelta } from "./recipe.js";`
- `readEdit`: `crop: cropState.crop,`
- `showFit`: `if ($("make-blocked").hidden === blocked) $("make-blocked").hidden = !blocked;` with the comment "A
  status region: written only when the fit changes, not on every plan in crop mode."
- `syncMake`: `$("make").disabled = blocked || making || cropMode;` then `$("crop").disabled = making;`, and its
  doc comment names both buttons.
- `makeCopy`: `if (making || cropMode) return;`, and the generation check moved above `showFit` ("`makeCopy`'s
  order").
- `showEditor`: the blob URL before `ask("load")`; `if (cropMode) planLive(); else if (e.target.id !== "format")
  schedulePreview();` in the `input` listener; `listenCrop();` after `form.addEventListener("submit", makeCopy);`.

**`edit.js`, the crop-mode section** (before the `$("copy")` listener):

```js
// ── the crop mode ────────────────────────────────────────────────────────────

// The crop and its controls' state (`cropReducer`'s `{ crop, preset, drag }`).
let cropState = cropReducer(null, { type: "reset" });
// Whether the crop box is on screen in place of the preview.
let cropMode = false;
// The pointer that is dragging the box: its id, where it went down, and the shown image's
// width over the photo's, read once at the press. Null when no pointer is down.
let gesture = null;
// Plans for the size line still in flight, and whether the status should repeat the line
// once they have all landed.
let livePlans = 0;
let announcePending = false;
let keyTimer = null;

/// Apply a crop action. A new crop is a change to the form: it bumps the generation, redraws
/// the box and asks for a plan. An action that changes nothing does nothing.
function cropDispatch(action) {
  const next = cropReducer(cropState, action, photo);
  if (next === cropState) return;
  const cropChanged = next.crop !== cropState.crop;
  cropState = next;
  drawCrop();
  if (cropChanged) {
    formGeneration++;
    planLive();
  }
}

/// Draw the box, as fractions of the shown photo, and the buttons' state.
function drawCrop() {
  const { x, y, w, h } = cropBox(cropState.crop, photo);
  const s = $("crop-box").style;
  s.left = `${(x / photo.width) * 100}%`;
  s.top = `${(y / photo.height) * 100}%`;
  s.width = `${(w / photo.width) * 100}%`;
  s.height = `${(h / photo.height) * 100}%`;
  const p = cropState.preset;
  for (const b of document.querySelectorAll("#crop-controls .preset")) {
    const on = p !== null && p[0] === Number(b.dataset.a) && p[1] === Number(b.dataset.b);
    b.setAttribute("aria-pressed", String(on));
  }
  $("crop-swap").disabled = cropReducer(cropState, { type: "swap" }, photo) === cropState;
}

/// Plan the crop on screen, for the size line and the watermark's fit. The one worker replies
/// in order, so the last reply to land is for the latest crop.
async function planLive() {
  const crop = cropState.crop;
  livePlans++;
  try {
    const edit = await readEdit();
    showFit(edit);
    $("crop-size").textContent = sizeLine(edit, photo, crop);
    clearError("crop");
  } catch (e) {
    showError(`Could not plan the crop: ${e.message}`, "error", "crop");
  } finally {
    livePlans--;
    if (livePlans === 0 && announcePending) announce();
  }
}

/// Repeat the size line in the status, once the plans in flight have landed.
function announce() {
  if (livePlans > 0) {
    announcePending = true;
    return;
  }
  announcePending = false;
  $("crop-status").textContent = $("crop-size").textContent;
}

function enterCrop() {
  // A preview scheduled or in flight before Crop would render in crop mode.
  clearTimeout(previewTimer);
  previewSeq++;
  $("busy").hidden = true;
  cropMode = true;
  syncMake();
  $("crop").setAttribute("aria-pressed", "true");
  $("frame").classList.add("cropping");
  $("preview").hidden = true;
  $("result").hidden = true;
  $("crop-view").hidden = false;
  $("crop-controls").hidden = false;
  $("crop-size").hidden = false;
  drawCrop();
  planLive();
  $("crop-box").focus();
}

function leaveCrop() {
  gesture = null;
  clearTimeout(keyTimer);
  cropDispatch({ type: "done" });
  cropMode = false;
  // The crop on screen is the one the next copy is made from.
  formGeneration++;
  syncMake();
  $("crop").setAttribute("aria-pressed", "false");
  $("frame").classList.remove("cropping");
  $("crop-view").hidden = true;
  $("crop-controls").hidden = true;
  $("crop-size").hidden = true;
  $("preview").hidden = false;
  schedulePreview();
  $("crop").focus();
}

/// The shown photo's width over the photo's, for turning a pointer's CSS pixels into photo pixels.
function cropRatio() {
  return $("crop-base").getBoundingClientRect().width / photo.width;
}

function endGesture(e) {
  if (!gesture || e.pointerId !== gesture.id) return;
  gesture = null;
  cropDispatch({ type: "drag-end" });
  announce();
}

// An arrow key moves the box, or resizes it on the focused bottom-right corner, by 1 photo
// pixel, or 10 with Shift. Alt, Ctrl and Meta are left to the browser.
const ARROWS = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };

function listenCrop() {
  const box = $("crop-box");
  $("crop").addEventListener("click", () => (cropMode ? leaveCrop() : enterCrop()));
  $("crop-done").addEventListener("click", leaveCrop);
  $("crop-swap").addEventListener("click", () => {
    cropDispatch({ type: "swap" });
    announce();
  });
  $("crop-reset").addEventListener("click", () => {
    cropDispatch({ type: "reset" });
    announce();
  });
  $("crop-controls").addEventListener("click", (e) => {
    const b = e.target.closest(".preset");
    if (!b) return;
    cropDispatch({ type: "preset", a: Number(b.dataset.a), b: Number(b.dataset.b) });
    announce();
  });
  box.addEventListener("pointerdown", (e) => {
    if (gesture || e.button !== 0) return; // one gesture at a time
    e.preventDefault();
    box.setPointerCapture(e.pointerId);
    gesture = { id: e.pointerId, x0: e.clientX, y0: e.clientY, ratio: cropRatio() };
    cropDispatch({ type: "drag-start", handle: e.target.dataset.handle ?? "move" });
  });
  box.addEventListener("pointermove", (e) => {
    if (!gesture || e.pointerId !== gesture.id) return;
    // From where the pointer went down, so the rounding happens once, not per move.
    const dx = toCopyDelta(e.clientX - gesture.x0, gesture.ratio);
    const dy = toCopyDelta(e.clientY - gesture.y0, gesture.ratio);
    cropDispatch({ type: "drag-move", dx, dy });
  });
  box.addEventListener("pointerup", endGesture);
  box.addEventListener("pointercancel", endGesture);
  box.addEventListener("lostpointercapture", endGesture);
  window.addEventListener("blur", () => {
    if (!gesture) return;
    gesture = null;
    cropDispatch({ type: "drag-end" });
  });
  box.addEventListener("keydown", (e) => {
    const step = ARROWS[e.key];
    if (!step || e.altKey || e.ctrlKey || e.metaKey) return;
    e.preventDefault();
    const n = e.shiftKey ? 10 : 1;
    const type = e.target.dataset.handle === "se" ? "key-resize" : "key-move";
    cropDispatch({ type, dx: step[0] * n, dy: step[1] * n });
    clearTimeout(keyTimer);
    keyTimer = setTimeout(announce, 300);
  });
}
```

### Build notes (temp folders, Chrome, checkpoints, CI)

- **Temp folders.** Before the first run, count the system temp's `ddphotos-*` folders
  (`/bin/ls -d "$(getconf DARWIN_USER_TEMP_DIR)"ddphotos-* 2>/dev/null | wc -l`), and delete none. Run every
  harness and headless command with `TMPDIR=<your scratchpad>/tmp/<run>`, a folder per run, and confirm after the
  first run that the folders landed there. After reading each red run, remove that run's folder by its full name;
  in zsh, `rm -rf "${SCR:?}"/tmp/*` on an empty folder is a "no matches found" error that stops a `&&` chain.
  Count the system temp again at the end and report both counts. Design counted 0 before and 0 after.
- **Chrome.** The page check makes its own profile under `TMPDIR`. Never drive the maintainer's browser.
- **Mutant runs** go through `DDPHOTOS_EDIT_DIR=<scratch copy>`, never by editing the working files. Show
  `git status --porcelain` empty after each. Check each mutant applied (byte count or `cmp`) before reading its
  run. On macOS, `xargs -I` refuses a command over 255 bytes, which a scratchpad path exceeds: run mutants from a
  small script.
- **Parallel runs** were used at design (three at a time) and H14 stayed under 200 ms in each. If H14 fails on a
  loaded machine, re-run that mutant alone before reading it as red.
- **The body delay.** Run the whole check once against a server that delays every `.html` body by 1,500 ms
  (design used a scratch proxy in front of `startServer`; nothing of it is committed).
- **Artifacts.** `just ddphotos-page` builds the slim wasm (minutes, cold). Design reused SPEC-166's build's
  package, built after `5ac1834f`. The page run took 83 s alone (H14: `the make took 103 ms`), 155 s with the 1,500 ms body delay, and about 4
  minutes each with three runs in parallel.
- **Checkpoints:** commit and push after the helpers, P and S and the rows are written (red on today's page);
  again when the rows are green; again after the README and DEC-120.
- **CI:** the `ddphotos-parity` job runs both harnesses and must not set `DDPHOTOS_EDIT_DIR`. Read every CI leg
  green before handing to verify.
- **The demo smoke** must stay green. No demo file changes.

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

- **Crop starts `disabled` in the HTML.** `syncMake` enables it at the end of `showEditor`. Before that `photo`
  doesn't exist and the reducer would throw.
- **Make the blob before `ask("load")`.** The transfer detaches `bytes` (M32).
- **No `[hidden]` rule is needed.** `edit.css:45` already makes `hidden` win (`display: none !important`), and
  A1 asserts `#preview`'s computed `display` is `none` in crop mode.
- **The tool row stays outside `#controls`,** and every crop button is `type="button"`. A button inside the form
  without a type is a submit button, and would change which button is the form's default (C6).
- **`cropDispatch` bumps the generation and plans only when `crop` changed**, not on `drag-start` or `drag-end`,
  so K4's "no plan" and D2's "one plan per move" hold.
- **Don't add a sequence check to `planLive`.** DEC-120 rule 4 rules it out, and no row can see it (M13).
- **`showFit` writes `hidden` only on a change** (A2). Don't simplify it back to an unconditional write.
- **Don't read the ratio from `#preview`.** It is hidden in crop mode, and at a size below the photo its natural
  size is the copy's (M2).
- **The rows' timing.** `quiet()` waits 150 ms for plans to land (a plan's round trip is under 2 ms). The render
  rows wait 600–700 ms for a preview that should not come (the debounce is 200 ms).
- **Pointer ids.** CDP's mouse is pointer id 1 in Chrome; D8 asserts `hasPointerCapture(1)` before releasing it, so
  a different id fails the row, not silently passes it.
- **H14's speed bound is part of the row.** Don't relax it.
- Comments stay plain and behaviour-first, with no spec or DEC ids in `edit.js`, `index.html` or `edit.css`.

---

## Build Completion

*Filled in at the end of the **build** cycle, before advancing to verify.*

- **Branch:** `feat/spec-167-crop-box`
- **PR (if applicable):** #277, merged as the squash 9d43738a on 2026-12-03 at 15:49 UTC, before verify; punch list #279, merged as 085859a1 (corrected at ship)
- **All acceptance criteria met?** yes (the CI legs are read in the PR, see below)
- **New decisions emitted:** none (DEC-120's rule 4 amended)
- **Files this diff touches** (`git diff --name-only origin/main...HEAD`: 6 files before this commit; this commit adds the spec, so 7 with it):
  - `integrations/ddphotos/edit/index.html`: the crop view, box and 8 handles in `#frame`, and the tool row after the caption
  - `integrations/ddphotos/edit/edit.css`: the crop block appended
  - `integrations/ddphotos/edit/edit.js`: import, `readEdit`, `showFit`, `syncMake`, `makeCopy`'s guard and order, the base image's blob URL, the form's `input` branch, `listenCrop()`, the crop-mode section
  - `tests/ddphotos_page.mjs`: P and S, `__plans`, H14's pass line, the helpers, 37 rows, the header comment
  - `integrations/ddphotos/README.md`: the Crop row, the Preview row, the limit
  - `decisions/DEC-120-the-edit-page-shows-a-reply-only-for-the-state-it-was-asked-for.md`: rule 4 amended, rules 1, 2, 5, `affected_scope`, Validation
  - the spec itself (and its `cycle`)
- **Deviations from spec:**
  - The helpers, rows, DOM, CSS and crop section were applied from the spec's code blocks by script, not retyped.
  - The first `git push` needed `--set-upstream` (a new branch); it was not refused.
  - ~~M31: the fixed page never had the extra rule, so M31 ran as an identical copy of the fixed page (green).~~ (corrected at ship: an identical copy is not a mutant; the punch list re-drove M31 as the `[hidden]` rule at `edit.css:45` removed, 13 red including A1)
  - The harness fix `6e0b1129`, after the first CI run: `Emulation.setScrollbarsHidden` after each metrics override, and `openPhoto` throws unless `clientWidth` is 1200 (ruled 2026-12-03). The punch list synced the spec's code with it. (corrected at ship)
  - The page was written before the red baseline run; the baseline ran against a copy of today's page from `HEAD` (`git archive`), and the rows were committed and pushed alone first.
- **Follow-up work identified:** the H14 entry in STAGE-060's Spec Backlog ("Make H14 hold on CI"), and the idea `crop-box-loose-ends` in `guidance/ideas.yaml`. (corrected at ship)

**Evidence**
- **Red baseline** (today's page via the override): `ddphotos-page: 20 rows, 1 failed`, `FAIL Error: TypeError: Cannot read properties of null (reading 'click')` at D1. Nothing before D1 was red.
- **Green:** `ddphotos-page: 58 rows, 0 failed`, 83 s on the Mac; H14 `the make took 102 ms`.
- **Delayed body** (scratch `serve.mjs`, headers flushed, `.html` body held 1,500 ms): a `fetch` saw headers at 7 ms and the body at 1514 ms; last line `ddphotos-page: 58 rows, 0 failed`, 155 s, H14 108 ms. Not committed.
- **`disabled =` grep:** `edit.js:226` (Make, `syncMake`), `:227` (Crop, `syncMake`), `:470` (Swap, `drawCrop`).
- **Parity:** `16 table rows, 36 crop rows, 20 replay rows, 26 orientation rows, 2 alpha rows, 173 crop-mode rows, 15 fit rows; 0 row failures, 0 other failures, K=1 (cap 78)`; `--self-test` N1–N5, 5 PASS; `just demo-smoke` passes.
- **Forbidden paths:** `git diff --stat origin/main...HEAD -- src tests/*.rs tests/ddphotos_parity.mjs .github justfile scripts CHANGELOG.md recipe.js worker.js` is empty.
- **Overlap:** after the last fetch, `origin/main` is 0 commits ahead; PR #277 is the only open PR.
- **Temp folders:** system `ddphotos-*` count 0 before and 0 after; run folders went under the scratchpad `tmp/` (about 390 MB of `just` and Chrome output, deleted at the end); `target/` (1.2 GB) deleted at the end.

**Acceptance criteria** (each covered by its named rows, all green in the 58)
- [x] AC1  - [x] AC2  - [x] AC3  - [x] AC4  - [x] AC5  - [x] AC6  - [x] AC7  - [x] AC8  - [x] AC9
- [x] AC10  - [x] AC11  - [x] AC12  - [x] AC13  - [x] AC14  - [x] AC15  - [x] AC16  - [x] AC17  - [x] AC18

**Mutation table, re-driven** (all through `DDPHOTOS_EDIT_DIR`, each run printing `EDIT_DIR overridden: <copy>`, `git status --porcelain` empty; every red set equals the spec's):
- M1 14 red: D1 D2 D2b D3 D5 D7 D8 T1 T2 T4 E1 E2 NF1 A2.
- M2 D1 D2b D7. M3 10 red: D1 D2b D3 D7 T1 T2 E1 E2 NF1 A2.
- M4 D2b D8 T2 (not D4): `D2b ... renders while held {"load":1,"preview":3,"make":0}, expected {"load":1,"preview":2,"make":0}`.
- M5a green. M5b D5: `plans after Done 4, expected 0`.
- M9 T1 T4. M10 D6 D8 NF1: `D6 ... {"x":130,...}, expected {"x":261,...}`.
- M11 C1. M12 E1. M12b D6 E1 E2. M13 green.
- M15 H22 H23. M16 C2. M17 C3 C6. M18 green. M18b green. M19 C7.
- M20 C3 only (C6 green). M21 D8. M22 T3. M23 C5.
- M24 K1 K2 K3 K4 K5 A1. M25 K2 K3. M26 O1 O2 O3 O4 A1. M27 A1.
- M28 A2: `changes to #make-blocked over the drag 6, expected 1`.
- M30 E2. M31 13 red (D1 D2 D2b D3 D5 D6 D7 D8 T1 T2 T4 E1 A1). M32 26 red (D1 D2 D2b D3 D5 D6 D7 D8 T1 T2 T3 T4 K1–K5 O1–O4 E1 E2 NF1 A1 A2).
- Green: M5a, M13, M18, M18b, as the design called them. No cell of the spec's table was wrong.

**CI** (head 29f706c6, the build plus a merge of main that carries the pin-project-lite bump):
- The first CI run, before the harness fix, failed the page leg with 11 of 58 rows: H14 at 234 ms and ten geometry rows off by 1-2 px. The page's ratio was 0.505615 on the Linux runner, against 0.514990 on the Mac, because a classic scrollbar took width. That was a wrong design call: the rows' literals assume no scrollbar.
- The fix is in the harness only. It hides scrollbars after every metrics override, and `openPhoto` throws unless `clientWidth` is 1200. No row literal changed.
- With the fix: `ddphotos-page: 58 rows, 1 failed`. D1, D7, T1, T2 and E1 pass, so the ten geometry rows are green. The only failure is H14: `the make took 241 ms, not under 200 ms`. The bound is untouched, and the job was not re-run.
- H14 is a known failure outside this spec: main's own code reads 241 ms on PR #278, a `Cargo.lock`-only PR. On the Mac H14 reads 117 ms. The bound is unchanged; the page leg stays red on this row until the runner or the bound is dealt with separately.
- `ddphotos-parity`: `16 table rows, 36 crop rows, 20 replay rows, 26 orientation rows, 2 alpha rows, 173 crop-mode rows, 15 fit rows; 0 row failures, 0 other failures, K=1 (cap 78)`.
- Every other leg passes, including cargo-deny after the bump.
- Final head `19314987`: every leg green, H14 181 ms. The merge run on `9d43738a` (run 47143145600): all 14 jobs green, H14 143 ms. H14 read 234, 241, 241, 181 and 143 ms on CI against a 200 ms bound: a flaky row, filed as its own STAGE-060 entry. (corrected at ship)

### Punch list (verify)

Done on `fix/spec-167-punch`, text only; `edit.js`, `index.html`, `recipe.js`, `worker.js`, both harnesses and DEC-120 are unchanged.
- **Stray comment:** the `.frame img` comment is deleted from `edit.css` and from the spec's CSS block. `[hidden]` at `edit.css:45` is the rule that does that job.
- **M31:** now "the `[hidden]` rule at `edit.css:45` removed" (the rule only, its comment kept), driven through `DDPHOTOS_EDIT_DIR`: 13 red, D1 D2 D2b D3 D5 D6 D7 D8 T1 T2 T4 E1 A1, the same count as verify's. A1: `the preview's display in crop mode block, expected none`. The summary reads 30 mutants, 26 red, 4 green (M5a, M13, M18, M18b, all equivalent).
- **Test code:** `openPhoto` and D7 are pasted from `tests/ddphotos_page.mjs` and `diff` against it is empty for both; the harness-changes list gains the `setScrollbarsHidden` bullet; the shown-ratio sentence gains "with scrollbars hidden" and verify's 15 px measurement (808.984375 px, ratio `0.505615234375`).
- **Page check on this branch:** `ddphotos-page: 58 rows, 0 failed` (H14: 105 ms).
- **CI snapshot:** PR #279 at `037c958e`: every leg green. Merged head `3120572b`: the three required build legs and the page check green. (corrected at ship)

### Build-phase reflection (3 questions, short answers)

Process-focused: how did the build go? What friction did the spec create?

1. **What was unclear in the spec that slowed you down?**
   — Nothing. The code blocks were complete enough to apply by script; the only gap was that a new branch's first push needs an upstream.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The demo smoke needs its `TMPDIR` folder to exist before it runs; the build notes only say to make one per run.

3. **If you did this task again, what would you do differently?**
   — Run the red baseline before applying the page, not after (I applied the page first and took the baseline from a `git archive` copy). ~~No design call turned out wrong.~~ (corrected at ship: the drag rows' ratio literals assumed no scrollbar, measured only on the Mac; Linux CI drew a 15 px scrollbar, and the 2026-12-03 ruling fixed it in the harness)

---

## Reflection (Ship)

*Appended during the **ship** cycle. Outcome-focused reflection, distinct
from the process-focused build reflection above.*

1. **What would I do differently next time?**
   — Six things, from the evidence. (a) The scrollbar. The design drove all 58 rows twice, only on the Mac, where
   overlay scrollbars take no width; Linux CI drew a 15 px one and ten drag rows failed. The design record could
   not show the literals were platform-bound, because nothing in it named the layout fact they rest on. A design
   prompt for a geometry row should say: assert the layout fact (`clientWidth`, DPR) in the harness, as `openPhoto`
   now does; one run on the CI image would also have caught it, but only the assertion keeps catching it. The
   build's own reflection said "no design call turned out wrong"; that was corrected above. (b) The merge before
   verify. Verify still ran, on `main`, and found only wording; the cost was a second PR (#279), a second CI wait
   and an Actions incident that needed an empty commit to re-trigger CI. The evidence shows no defect a pre-merge
   verify would have stopped, and nothing more. (c) M31. The design called it driven and green, and the build ran
   it as an identical copy and called it matched; both "green" claims were vacuous, and verify found it. A `cmp`
   of the mutant against the page, which the design's method said it did, would have shown no difference. (d) The
   build prompt's "rebase before each push" forced a force-push on an already-pushed branch; the maintainer
   authorized one force-with-lease. The later prompts say "rebase only before the first push"; no later
   push is recorded as refused in the records I read, which is one spec of evidence, not proof the line is enough. (e) The punch list measured its cost
   at $0.79 and the whole transcript is $1.22, a third under; SPEC-166's frame and design did the same. "Measure
   after your last push" is not being followed by the sessions themselves, so ship re-measures. (f) Size. [M] cost
   $44.84 through the punch list (frame $9.36, design $17.81, build $6.49, verify $9.96, punch list $1.22),
   against SPEC-166's [S] at about $24.7 through verify and SPEC-165's $46.60 over six cycles. The design
   was the largest share ($17.81, 40%), and the CI round it did not predict (scrollbar, H14) fell to the build.

2. **Does any template, constraint, or decision need updating?**
   — Proposed, not applied. I grepped AGENTS.md, `guidance/constraints.yaml`, the two HANDOFF files in the repo
   (PROJ-010, PROJ-011) and SPEC-166's reflection. SPEC-166's (i) mechanical red set: M31 adds a new kind (a cell
   that was green because the copy never differed); AGENTS lines 683-684 cover naming an equivalent mutant, not
   proving the copy differs. (ii) fails-closed rows: AC7, AC9, AC10 and AC11 here each have a row that drives the
   closed path; still in no AGENTS section or `guidance/` file, so this is a third piece of evidence. (v) push in
   its own plain call: this ship prompt carries it; AGENTS and the HANDOFFs still do not. New: "A row whose
   literal depends on layout asserts the layout fact first" (`clientWidth`, DPR); I found nothing on it in those
   files. New: "A mutant's run is read only after `cmp` shows the copy differs from the page"; nothing covers it.
   New: "A time bound on a CPU encode is not asserted on a shared runner without a measured margin there"; nothing
   covers it, and H14 read 234, 241, 241, 181 and 143 ms against 200. No DEC changes (DEC-120's rule 4 was
   amended in the build).

3. **Is there a follow-up spec I should write now before I forget?**
   — Two items are filed: "Make H14 hold on CI" as a STAGE-060 Spec Backlog entry, and the idea
   `crop-box-loose-ends` in `guidance/ideas.yaml`. The next STAGE-060 entries are Straighten (waits for
   STAGE-059), the test-bed round and the slim-wasm gate. Nothing in the evidence names a gap they don't cover.
