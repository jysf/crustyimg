---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes Claude plays every role. The context normally
# in a separate handoff doc lives in the ## Implementation Context
# section below.

task:
  id: SPEC-166
  type: story                      # epic | story | task | bug | chore
  cycle: design  # frame | design | build | verify | ship
  blocked: false
  priority: high
  complexity: S                    # S | M | L  (L means split it)

project:
  id: PROJ-017
  stage: STAGE-060
repo:
  id: crustyimg

agents:
  architect: claude-opus-5-5
  implementer: claude-opus-5-5     # usually same Claude, different session
  created_at: 2026-11-28

references:
  decisions: [DEC-110, DEC-118, DEC-119]
  constraints: []
  related_specs: [SPEC-161, SPEC-164, SPEC-165]

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-060's <capability>". Optional; null is acceptable.
value_link: "infrastructure enabling STAGE-060's crop: the page shows only a copy made from the form on screen, Make can't start a second copy, and a drag can't undo a Swap or a key press, before the crop box lets a user change the edit mid-flight"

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
      date: 2026-11-28
      model: claude-opus-5-5
      interface: claude-code
      tokens_total: 7247256
      tokens_breakdown:
        input: 92
        cache_creation: 195739
        cache_read: 6980087
        output: 71338
      estimated_usd: 6.50
      rates: "Opus $5/$25 per MTok; cache_creation x1.25, cache_read x0.10 of input"
      note: "Measured at the last turn after the frame push, from the session JSONL found by content, deduped by message.id (max output_tokens); 46 messages, all claude-opus-5-5, no subagents. Excludes this cost commit's own turn."
  totals:
    tokens_total: 0
    estimated_usd: 0
    session_count: 0
---

# SPEC-166: Crop on the page: the stale Make, the double Make and the stale drag

## Context

STAGE-060's backlog entry "**Crop on the page: the crop mode's DOM.**" is the last piece of the crop.
SPEC-161 built the recipe model and the oriented base image. SPEC-164 built the crop mode's state
machine and box geometry (`toCopyDelta`, `moveBox`, `resizeBox`, `MIN_CROP`, `cropReducer`,
`sizeLine`) and the headless page check. SPEC-165 made the page ask the engine whether the watermark
fits, and block Make when no size does. What is left is the part a person touches, plus two gaps
verify found in the code it touches.

This frame drove the whole entry in a scratch copy of the page and split it. **This spec is the first
half:** the faults the crop box would make worse, fixed on today's page before any box exists. The
second half, the box itself, is the next STAGE-060 entry.

What a photo owner can do today: resize, watermark and re-encode a copy, with no crop on the page.
Three faults are on `main` now, all driven at this frame:
- **A stale copy.** Change the form while a copy is encoding, and the result panel shows the earlier
  copy beside the new form. Driven three ways in headless Chrome (AVIF with the size changed 20 ms and
  600 ms after Make, JPEG at 20 ms). Each time the summary read `1600 × 1071` while the form said 400
  (`edit-page-stale-make-result`).
- **A second Make.** During an AVIF copy, a form change re-enables Make while the button still reads
  "Encoding…". Driven once, with the size changed 20 ms after Make; not seen at 600 ms
  (`edit-page-double-make-during-avif`).
- **A stale drag.** `cropReducer` keeps `drag.start` through a Swap, a key move and a key resize. The
  next move is computed from the stale start, so it throws away the key's move, and can throw away the
  Swap. Driven in Node:
  `p1:1 ds dm-50 key-move+10 dm-60 → box x 204, drag.start x 264`.
  No page can reach this today (no box yet), but the box's DOM will.

## Goal

When this ships, the page shows a copy only if it was made from the form on screen. Make can't be
pressed again while a copy is encoding. Any crop action that changes the crop ends a drag in
progress. The page check can also point at a scratch copy of the page. The crop box's DOM then lands
on top of all four, as the next entry.

## Frame

### Verdict: SPLIT, then GO on this half at [S]

The whole entry, counted from the prototype, is [L]:
- 21 controls and 12 listeners;
- 8 interruptions and 2 race fixes;
- a reducer rule;
- about 20 page rows, 16 Node rows and 13 mutants;
- a harness override and the README.

Split by what each half can prove on its own:
- **This spec (A), [S]:**
  - the stale-Make fix and the double-Make fix, on today's page;
  - the reducer rule "an action that changes the crop ends the drag", with Node rows;
  - the harness's `EDIT_DIR` override.

  It draws no box, so it can't let a user draw one the page can't preview, copy or block. It fixes
  two driven bugs on `main`, and the second half's rows need its override.
- **The next entry (B), [M]: "Crop on the page: the crop box."**
  - The DOM, pointer, touch and keys, ARIA, the live lines, and the README's Crop row.
  - Every page row and mutant below that needs a box.
  - It lands after A. From its first commit, every box it draws previews on Done, makes a copy, or
    blocks Make with the reason, because SPEC-165's `plan` message already takes a crop.

The rest of this Frame covers both halves, so the two designs agree. Each item is marked **(A)** or
**(B)**.

### The gap, driven

What exists:
- `recipe.js` has all six crop-mode functions, plus `presetCrop`, `swapCrop`, `cropBox` and
  `planEdit` with its `refuses` callback and `blocked` field.
- The page has no crop wiring:
  - `readEdit` sends `crop: null` (`edit.js:202`);
  - `showEditor` drops `meta.bytes`, the oriented base JPEG that the worker transfers on `load`
    (`worker.js:113`, `edit.js:362`);
  - nothing imports the crop-mode functions.
- The worker's `plan` case already passes `req.crop` to `planEdit` (`worker.js:49`). So the page
  needs no worker change.

What B adds, each wired to an existing function:
- **Elements:**
  - `#crop`, with `aria-pressed`;
  - four preset buttons, each `data-a`/`data-b` with `aria-pressed`;
  - Swap, Reset and Done;
  - `#crop-base`, an `<img>` of `meta.bytes` as one blob URL made at load;
  - `#crop-box`, with 8 handle spans;
  - the size line, a help line, and a visually hidden `role="status"`.
- **Listeners:**
  - Crop and Done clicks, which set the mode; Done also runs `schedulePreview`;
  - a preset click → `preset`, Swap → `swap`, Reset → `reset`;
  - `pointerdown` → `drag-start`, plus `setPointerCapture`;
  - `pointermove` → `drag-move`, with `toCopyDelta(clientX − x0, ratio)` from the pointer's start;
  - `pointerup`, `pointercancel`, `lostpointercapture` and window `blur` → `drag-end`;
  - `keydown` on the box (and on the corner, if ruled) → `key-move` / `key-resize`;
  - form `input` in crop mode → re-plan, with no preview.
- **Wires:**
  - `readEdit` sends `cropState.crop`;
  - the size line is `sizeLine(edit, dims, crop)`, from the plan's reply;
  - Swap's `disabled` is "the reducer returns the same object for `swap`", which is SPEC-164's
    contract, so the DOM computes nothing.

"No logic of its own" holds, with three exceptions. Each one is named, with where it lives:
1. **(A, `recipe.js`, Node rows)** An action that changes the crop ends the drag (see
   "Interruptions"). It is a reducer rule.
2. **(A, DOM-only)** Make is enabled only when the plan isn't blocked and no copy is encoding. B adds
   "and not in crop mode" (SPEC-164 ruling 4). Today `showFit` sets `make.disabled = blocked !== null`
   (`edit.js:211`). That is the double-Make bug, and in crop mode it would re-enable Make. It becomes
   one function that every caller uses. It doesn't belong in `recipe.js`: it reads page state, not
   recipe values.
3. **(A, DOM-only)** A Make reply is shown only for the form generation it was asked for (see "The
   stale Make reply").

### The live lines (B)

The plan round trip, measured in headless Chrome over 40 `plan` messages each, on W
(1600 × 1071, slim wasm). Each line gives min / median / p90 / max, in ms:
- watermark off: 0 / 0 / 0.1 / 0.1;
- Medium, no crop: 0.2 / 0.4 / 0.7 / 4.5;
- Medium, an 800 × 600 box: 0 / 0.1 / 0.2 / 0.2;
- Large with a 120-character text: 0.3 / 0.4 / 0.5 / 0.6;
- Large, a 64 × 64 box: 0 / 0.1 / 0.1 / 0.1;
- **one plan sent 30 ms into an AVIF Make: 673.6.** The worker is single-threaded, and the encode is
  synchronous.

**Choice: (a), plan on every move**, with the reply drawn only if it is the latest one sent. A
pointer moves every 8–16 ms, and a plan costs a median of 0.4 ms (max 4.5 ms), so the size line,
the "Made smaller to fit" note and the blocked sentence all come from one reply, one frame late at
most:
- (b) adds a timer for no gain at these numbers;
- (c) leaves the note from before the drag on screen during the drag.

The one case that breaks (a) is a plan queued behind an encode (674 ms here; an AVIF copy takes
seconds). So B disables Crop while a copy is encoding. Make is already disabled in crop mode, so no
encode can start inside it.

A box where no size fits, during a drag: the blocked sentence (`#make-blocked`) appears live, and
`#wm-capped` hides. Make is already disabled in crop mode. After Done, `runPreview` plans again, finds
it blocked, shows the published photo and the sentence, keeps Make disabled, and renders nothing.
This is SPEC-165's path, unchanged. A row on T drives both. (Not driven at this frame: the prototype
planned with the watermark off on the page thread.)

### Interruptions (B; one reducer change in A)

For each case, its action and its outcome. Driven where noted.
- **Swap** → `swap`. **Ends the drag (A: reducer change).** Today it keeps the stale start. Driven in
  Node: `p3:2 ds swap` leaves `drag.start` at the landscape box 1600 × 1067 under a 2:3 crop. The next
  move that leaves the clamp rebuilds the pre-swap box.
- **A preset** → `preset`. Ends the drag. Already does: `p1:1 ds p3:2 dm-50 → drag null`, crop 3:2.
- **Reset** → `reset`. Ends the drag. Already does: driven.
- **Done** → `done`. Ends the drag. Already does: driven in Chrome (D5 below), and its mutant is red.
- **Arrow key or Alt+arrow** → `key-move` / `key-resize`. **Ends the drag (A: reducer change)**, so
  the next move from the still-held pointer is a stray move. Driven in Node:
  `p1:1 ds dm-50 key-move+10 dm-60` and `… key-resize-10 dm-60` both end at box x 204, from the stale
  start x 264, with the key thrown away. The rule: **an action that changes the crop ends the drag;
  one that changes nothing returns the same object** (SPEC-164's contract). So `toBox` keeps the drag
  for `drag-move`, while `key-*` and `swap` clear it.
- **A second pointer** → ignored by the DOM: no action while one gesture is live. Driven: a mouse
  held on the box, then a touch down, moved 50 CSS px and up. The state was unchanged.
- **`pointercancel`** → `drag-end`. The box stays where the last move put it. Driven: a CDP
  `touchCancel` fired `pointercancel` after a 20 CSS px move, and the box kept the move (x 167 → 128).
  No reducer change. The alternative, reverting to `drag.start`, would need a new `drag-cancel`
  action (maintainer question 3).
- **The window losing focus** → window `blur` → `drag-end`, plus `lostpointercapture` → `drag-end`.
  Not driven: headless Chrome has no OS focus to lose. A synthetic `blur` drives only the wiring.

Reducer change (A): `swap`, `key-move` and `key-resize` set `drag: null` when they return a new state.
Node rows: each of the three, mid-drag then a move, on all four shapes. That is 12 rows, plus 4 that
check a key with nothing to move, mid-drag, returns the same object.

### The stale Make reply (A)

Read and driven: `makeCopy` (`edit.js:271`) awaits the `make` reply and shows it with no check. Fix:
- **a form generation**, bumped synchronously by every input (in `schedulePreview`) and, in B, by
  every crop change and by Done;
- `makeCopy` captures the generation before it plans, and drops a reply whose generation is no longer
  current;
- the dropped reply's place gets a note: "The form changed while the copy was being made. Make it
  again." (maintainer question 4).

**Not `previewSeq`:** it advances only when `runPreview` runs, 200 ms after the input. So a reply
landing inside that window would pass a `previewSeq` check. That window was read off the code, not
driven. Design must drive it with a fast Make (a PNG or a small JPEG) and a change inside the
debounce.

**`edit-page-double-make-during-avif` comes in.** It is the same line: `showFit` re-enables Make. The
one "Make enabled" function fixes both, with a `making` flag set before the `make` message and
cleared in `finally`.

Rows (page check, A):
- **H12:** an AVIF Make, then the size set to 400 at +20 ms. `#result` stays hidden, the note shows,
  and the renders read make 1. Today it shows `1600 × 1071`, driven.
- **H13:** the same with JPEG at +20 ms. Driven: today it shows `1600 × 1071`.
- **H14:** the in-debounce window (above).
- **H15:** an AVIF Make, then the size changed at +20 ms. Make reads disabled at every poll while the
  button says "Encoding". Today it was seen `encoding+ENABLED`, driven once. ⚠ This is timing: the
  window opens only when the plan lands during `avifToPng`'s await. Design finds a deterministic
  trigger, or records the row as timing-bound with its measured hit rate.

### Keys (B)

Driven on this Mac in headless Chrome:
- CDP `Input.dispatchKeyEvent` Alt+ArrowLeft on the focused box reached `keydown` with
  `altKey: true`. The page's `preventDefault` ran, the box resized (`w 1599`), and the page didn't
  navigate.
- **The control is vacuous.** With three history entries and nothing focused, Alt+Left, Cmd+[ and
  Cmd+Left didn't navigate either. Only `Page.navigateToHistoryEntry` did. Headless Chrome doesn't run
  the browser's keyboard shortcuts, so no check here can prove the page beats Back, on any OS.
- Windows and Linux aren't available. Chrome's source, as recalled and not read here, treats Back as
  a shortcut a page's `preventDefault` can suppress. That is unproven.

**Recommendation: a binding that needs no browser shortcut.**
- Arrows move the box 1 px, and Shift+arrow 10 px. Unchanged.
- **The bottom-right corner handle is focusable on its own.** Arrows on it resize by 1 px, and
  Shift+arrow by 10.
- No Alt binding, and no Ctrl either: Ctrl+Left and Ctrl+Right switch Spaces on macOS.
- **The reducer doesn't change:** `key-resize` already resizes from the bottom-right corner, and the
  corner's `keydown` dispatches it.

If the maintainer keeps Alt+arrow, it becomes a test-bed checklist item on a real Windows machine,
never a build criterion.

### Pointer and touch in the headless check (B)

Driven, using `cdp.send` alone (`chrome.mjs` sends any CDP method):
- **Pointer.** On a 4:5 preset on W at size 800 (ratio 0.51499):
  - `Input.dispatchMouseEvent` press, 10 moves totalling −60 CSS px, then release: 10 `pointermove`s
    of type `mouse`, and the box went from x 130 to x 13 (−117 = round(60 / 0.515)). The size line
    read "Crop 1339 × 1071 of 1600 × 1071 · the copy will be 800 × 640". Renders were unchanged.
  - 30 moves of 1 CSS px gave +58 (from 13 to 71), rounded once from the start.
  - A 900 CSS px drag past the image's edge clamped at x 261 = 1600 − 1339. **`setPointerCapture`
    works headless:** moves outside the box kept arriving.
- **Touch.** `Input.dispatchTouchEvent` start, 10 moves of −5 CSS px, then end, on a 1:1 preset:
  `pointerType` `touch`, the box went from x 264 to x 167 (−97), and ended on `pointerup`.
  `touchCancel` delivered `pointercancel`.
- **`touch-action` is observable headless.** With `touch-action: auto` on the box and handles, the
  same vertical touch drag fired `pointercancel` on its own, scrolled the page 90 px, and didn't move
  the box. So the check can pin `touch-action: none`.
- **What the check can't see:**
  - a real finger's slop and inertia;
  - iOS's edge-swipe Back;
  - Android's pull-to-refresh;
  - pinch;
  - the OS losing focus;
  - real browser shortcuts.

  These go on the test-bed checklist for the maintainer, never as build criteria.
- **A handle on the image's edge wasn't hit.** In the prototype, with a box whose bottom-right corner
  sat on the image's corner, `elementFromPoint` 2 px inside that corner returned the `<figure>`, not
  the handle, and a resize from it did nothing. The cause wasn't isolated. `.frame` has
  `overflow: hidden` (`edit.css:212`), which SPEC-164's frame warned of. Every preset box touches at
  least two edges, so this is the common case. B gives handles a hit area inside the frame, and a row
  resizes from a corner on the image's edge (E1).

### The render count (B)

`window.__renders` counts `load`, `preview` and `make`, and not `plan`. So plan-per-move leaves the
existing literals alone. Driven on W, R, P and the square (`photo_square.webp`):
- load: `{"load":1,"preview":1}`;
- entering crop mode: unchanged;
- a drag, presets and keys: unchanged;
- Done: preview +1;
- a second Done: +1 more (W read preview 4 after a size change and two Dones).

Rows:
- **D2:** mid-drag, with the pointer down: the preview count is unchanged.
- **D2b:** the same, read after the pointer has been held still for 700 ms. **This is the row that
  catches "a drag that renders".** Driven: with `schedulePreview()` added to `pointermove`, D2 stayed
  green, because the 200 ms debounce hadn't fired, and D2b went red.
- **D4:** each Done adds exactly 1.
- On W, P and R, each row reads `location.href` and a crop state that `open()` didn't create. The
  photo's base size (`naturalWidth × naturalHeight` of `#crop-base`) proves the photo and the
  orientation (trap 22). The state comes from the DOM itself: the size line's text and the box's
  inline style. Neither is a test hook. Design runs the check once against a body-delayed server.

### Display and orientation (B)

- **The ratio** that `toCopyDelta` needs is `#crop-base`'s `getBoundingClientRect().width /
  naturalWidth`, read once at `pointerdown`. The box is positioned in percentages of the photo, so a
  window resize between drags needs nothing.
- At 1200 × 900 CSS px: W 0.51499, R and P 0.42188, the square 0.63025.
- **A DPR of 2 changes nothing.** Driven: `deviceScaleFactor: 2` gave the same ratio, and D1–D5 were
  identical. Both sides are CSS px.
- Browser zoom also scales both sides. Not driven: CDP has no zoom emulation.
- A resize or zoom mid-drag keeps the ratio from `pointerdown`. Accepted: it is one drag, re-read on
  the next.
- **R:** the base is 1071 × 1600, upright. A 1:1 box sits at y 264, and 40 CSS px down moved it to y
  359, the same on R and P. A 3:2 preset on R reads "Crop 2:3, 1067 × 1600 of 1071 × 1600". The box
  lives in oriented space.

### ARIA and docs (B)

- **`#crop`:** a `<button>` "Crop", with `aria-pressed` true in crop mode. Done returns focus to it
  (driven).
- **The presets:** `<button>`s "1:1", "4:5", "3:2" and "16:9". `aria-pressed` is true only while
  `state.preset` equals the button's `[a, b]`.
- **Swap, Reset, Done:** `<button>`s. Swap is `disabled` when `swap` would return the same object.
- **The box:** `role="group"`, `aria-roledescription="crop box"`, `aria-label="Crop box"`,
  `aria-describedby="crop-help"`, `tabindex="0"`.
- **The corner** (if ruled): `tabindex="0"`, `aria-label="Bottom-right corner"`, and the same
  `aria-describedby`.
- **`#crop-help`:** "Arrow keys move the box, Shift for 10 pixels. Arrow keys on its bottom-right
  corner resize it."
- **`#crop-status`:** `role="status"` (polite), visually hidden. It repeats the size line on settle:
  `pointerup` or `pointercancel`, a preset, Swap, Reset, or a key after 300 ms without another.
- **The size line:** `sizeLine`'s text, for example "Crop 1339 × 1071 of 1600 × 1071 · the copy will
  be 800 × 640".
- **README, `integrations/ddphotos/README.md`.**
  - New row: "| **Crop** | Crop shows the whole photo, upright, with a box over it. Drag the box or
    its edges and corners, or pick 1:1, 4:5, 3:2 or 16:9; a preset follows the photo's orientation,
    and Swap turns it. Arrow keys move the box (Shift for 10 pixels), and arrow keys on its
    bottom-right corner resize it. The line under the photo gives the crop and the copy's size as you
    drag. Done shows the finished preview. |"
  - The limit, reworded: "**No rotate, flip, pad, trim or colour on the page yet.** Recipes can
    rotate, flip, pad and trim (`op = "rotate"`, `op = "flip"`, `op = "pad"`, `op = "trim"`), but
    the edit page offers only crop. Colour grading is planned in PROJ-015."
  - The Preview row gains "(not while you drag a crop)".
- **Behaviour sentences the build drives, each on every exit path it names (AGENTS §15):**
  - "A drag renders nothing": up, `pointercancel`, Done mid-drag, `lostpointercapture`.
  - "Done shows the finished preview": from a box, a preset, no crop, and a blocked box.
  - "The line gives the crop and the copy's size as you drag": pointer, touch and keys.
  - "A preset follows the photo's orientation": on W, P, R and the square, in both orders (trap 20).
  - "Make is disabled in crop mode and while a copy is encoding."
  - (A) "A copy made from an earlier form is not shown": after a form change, after a crop change via
    Done, and the control (no change, shown).

### Rows and mutants

Rows, with where they live:
- **(A) Node** (`tests/ddphotos_parity.mjs`): 16 reducer rows, listed under "Interruptions".
- **(A) Page** (`tests/ddphotos_page.mjs`): H12–H15, plus one override row. The override prints its
  path, and a path without `edit.js` exits 1.
- **(B) Page:**
  - drags: D1, D2, D2b, D3, D4, D5;
  - touch: T1 a drag, T2 `pointercancel`, T3 a second pointer, T4 `touch-action`;
  - keys: K1 a move, K2 Shift, K3 a corner resize, K4 a key with nothing to move;
  - orientation: O1 R, O2 P, O3 the square, each with a preset in both orders;
  - E1 a corner on the image's edge;
  - B1 a blocked box on T, during the drag and after Done;
  - A1 the ARIA state.

  That is about 20 rows, plus the photos `photo_portrait.webp` and `photo_square.webp` on the fake
  site.

Mutants. "Driven" means run against the prototype, with the message quoted from that run. Each was
applied to the scratch site's copy of `edit.js`, and its `MUTANT … applied` byte count was checked.
- **M1, the ratio not applied** (`toCopyDelta(dx, 1)`) → D1 and D3. Driven:
  `FAIL D1 a 60 css px drag left moves the 4:5 box 117 photo px: {"x":70,"y":0,"w":1339,"h":1071}, expected {"x":13,"y":0,"w":1339,"h":1071}`
  and `FAIL D3 …: 100, expected 71`.
- **M2, the ratio from the finished preview** → D1 and D3. Driven, with the same two messages, at
  size 800. ⚠ At "As published" both images are 1600 wide, so this mutant is green there (reasoned).
  The row must set a smaller size first.
- **M3, rounding on every move** → D1 and D3. Driven: `FAIL D1 …: {"x":10,…}, expected {"x":13,…}`
  and `FAIL D3 …: 70, expected 71`.
- **M4, a drag that renders** (`schedulePreview()` in `pointermove`) → D2b and D4. Driven:
  `FAIL D2b a held drag renders nothing after the debounce: 3, expected 2` and
  `FAIL D4 Done schedules one preview each time: 5, expected 4`. D2 stayed green.
- **M5, Done not clearing the pointer state** → D5. Driven:
  `FAIL D5 a move after Done leaves the box: {"x":0,"y":0,"w":1339,"h":1071}, expected {"x":222,"y":0,"w":1339,"h":1071}`.
- **M6 (A), `swap` or `key-*` keeps the drag** → the 16 Node rows. Not driven as rows. The
  behaviour the rows pin was driven ("Interruptions").
- **M7 (A), `makeCopy` without the generation check** → H12 and H13. It is today's code: the stale
  `1600 × 1071` was driven.
- **M8 (A), Make enabled while encoding** → H15. It is today's code: driven once, timing-bound.
- **M9, `touch-action: none` removed** → T4. Driven: `pointercancel` fired, scrollY was 90, and the
  box didn't move.
- **M10, `setPointerCapture` removed** → the drag past the edge stops short. Not driven.
- **M11, Crop enabled during a Make** → a row that starts an AVIF Make and expects Crop disabled.
  Not driven.
- **M12, handles clipped at the edge** → E1. The clipped state was driven: the corner wasn't hit.
- **M13, a plan reply drawn without the latest-sent check.** ⚠ Probably vacuous. The worker replies
  in order, so an older reply never lands after a newer one, except across a mode change. Design
  drives it before claiming either way.

Traps 12, 13 and 19–22 apply. Every page literal is a value read off native geometry (photo pixels
from `toCopyDelta`'s arithmetic), never from the page's own code. As SPEC-165's ship proposed, each
cell's red set is pasted from its run.

### The harness path (A)

**Yes, add the override.** `DDPHOTOS_EDIT_DIR` overrides `EDIT_DIR` in `tests/ddphotos_page.mjs:30`
and `tests/ddphotos_parity.mjs:33`.
- When it is set, the run prints `EDIT_DIR overridden: <path>` on its first line and in its summary
  line, so a green run on a scratch copy can't pass for a run on the real page.
- A path without `edit.js` and `recipe.js` exits 1.

Cost: about 10 lines per harness, plus one row. Without it, this frame had to copy `tests/`,
`scripts/` and `integrations/` into the scratchpad, as SPEC-165's verify did. And two punch lists in
a row mutated the working `recipe.js` (SPEC-165's ship, reflection (d)).

### Sizing and the split

- **The whole entry: [L].** The DOM is about 150 lines of `edit.js`, plus HTML and CSS, with 21
  controls and 12 listeners. Add 8 interruptions, 2 races, a reducer rule, the override, about 25 page
  rows and 16 Node rows, and 13 mutants. The verification matrix is:
  - inputs: pointer, touch and keys;
  - photos: W, P, R and square;
  - 8 interruptions;
  - the blocked state.

  SPEC-164 was [M] with no DOM, and SPEC-165 was [M] at $46.
- **A, this spec: [S].** Two DOM fixes in `makeCopy` and `showFit`, a 3-line reducer change, the
  override, 16 Node rows and 5 page rows. Its risk is H15's timing.
- **B: [M].** The DOM and its rows, on top of A's override and reducer rule.

### Scope

In (A):
- the form generation, and `makeCopy` dropping a stale reply, with a note;
- the one "Make enabled" function: not blocked, not encoding;
- the reducer rule "an action that changes the crop ends the drag", with Node rows;
- `DDPHOTOS_EDIT_DIR` in both harnesses;
- the page rows H12–H15 and the override row;
- `edit-page-stale-make-result` and `edit-page-double-make-during-avif` closed.

Out, and where each lives:
- the crop box's DOM, its rows and the README's Crop row: B, the next STAGE-060 entry;
- the test-bed round and the README's other rows: STAGE-060's "Test-bed round and README";
- straighten: STAGE-060's "Straighten on the page";
- pinch, multi-touch resize and a real-device check: B's test-bed checklist;
- the other SPEC-165 ideas (`watermark-refusal-u32-wrap`, `watermark-refusal-large-size-cost`):
  `guidance/ideas.yaml`, unchanged.

### Rough build file list

- A:
  - `integrations/ddphotos/edit/edit.js`;
  - `integrations/ddphotos/edit/recipe.js` (`cropReducer` only);
  - `tests/ddphotos_parity.mjs` (the override, and the reducer rows);
  - `tests/ddphotos_page.mjs` (the override, and H12–H15);
  - `guidance/ideas.yaml` (the two ideas closed);
  - `CHANGELOG.md`, if the page's changes are listed.
- B:
  - `integrations/ddphotos/edit/index.html`, `edit.js` and `edit.css`;
  - `tests/ddphotos_page.mjs`;
  - `tests/fixtures/ddphotos/` (no new photos: the portrait and square are there);
  - `integrations/ddphotos/README.md`.

### DEC (recommended content; design writes it)

DEC-120, "The edit page shows a reply only for the state it was asked for":
- a `make` reply is shown only while the form generation it was asked under is current;
- Make is enabled only when the plan isn't blocked, no copy is encoding, and the page isn't in crop
  mode;
- a plan reply is drawn only if it is the latest one sent.

It generalises SPEC-165's "never" about a panel into a rule with a row per in-flight operation:
preview, plan and Make. It is the rule SPEC-165's reflection (iii) asked for.

### Open questions for the maintainer

1. **Split as above?** Recommend yes: A [S] (the stale reply, the double Make, the reducer rule and
   the override), then B [M] (the box). The alternative is one [L] spec.
2. **Keys.** Alt+arrow can't be proved headless on any OS. Recommend: arrows move the box (Shift for
   10), and the bottom-right corner, focusable on its own, resizes with arrows; no Alt. The
   alternative: keep Alt+arrow, with a Windows test-bed check.
3. **`pointercancel`.** Recommend: keep the box where the last move put it (`drag-end`, no reducer
   change). The alternative: revert to the start, with a new action.
4. **The dropped Make.** Recommend: show "The form changed while the copy was being made. Make it
   again." as a note. The alternative: drop it silently.
5. **Crop while a copy is encoding.** Recommend: Crop is disabled until the copy is made, because a
   plan waits 674 ms or more behind an encode.

### Maintainer rulings (2026-11-28)

All five recommendations accepted.
1. **Split.** This spec is A, [S]: the stale Make reply, the double Make, the reducer rule "an action
   that changes the crop ends the drag", and `DDPHOTOS_EDIT_DIR`. It draws no box. The crop box is B,
   [M], the next STAGE-060 entry, and lands after A.
2. **Keys (B).** Arrows move the box, and Shift+arrow moves it 10 px. The bottom-right corner is
   focusable on its own, and arrows on it resize. No Alt binding and no Ctrl binding.
3. **`pointercancel` (B).** It is `drag-end`: the box keeps its last move. No new reducer action.
4. **A dropped Make (A).** The page shows the note "The form changed while the copy was being made.
   Make it again."
5. **Crop while a copy encodes (B).** Crop is disabled until the copy is made.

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

- The crop box: the Crop button, presets, Swap, Reset, Done, the box and handles, pointer, touch and
  key input, ARIA, the live size line and note, and the README's Crop row. All of it is the next
  STAGE-060 entry, "Crop on the page: the crop box" (B).
- The test-bed round and the README's other rows ("Test-bed round and README").
- Straighten ("Straighten on the page").
- Any change to `planEdit`, `sizeLine`, `toCopyDelta`, `moveBox`, `resizeBox` or `MIN_CROP`.
- A save flow, a ddphotos code change, and flip, pad or trim on the page.
- Any Rust or wasm change. The slim wasm stays byte-identical.
- `watermark-refusal-u32-wrap` and `watermark-refusal-large-size-cost`.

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
