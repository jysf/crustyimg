---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes Claude plays every role. The context normally
# in a separate handoff doc lives in the ## Implementation Context
# section below.

task:
  id: SPEC-166
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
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
  implementer: claude-sonnet-5-5   # usually same Claude, different session
  created_at: 2026-11-28

references:
  decisions: [DEC-110, DEC-118, DEC-119, DEC-120]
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
    - cycle: design
      date: 2026-11-28
      model: claude-opus-5-5
      interface: claude-code
      tokens_total: 8725835
      tokens_breakdown:
        input: 102
        cache_creation: 220058
        cache_read: 8422243
        output: 83432
      estimated_usd: 7.67
      rates: "Opus $5/$25 per MTok; cache_creation x1.25, cache_read x0.10 of input"
      note: "Measured at the last turn, after the design push was refused, from the session JSONL found by content, deduped by message.id (max output_tokens); 51 messages, all claude-opus-5-5, no subagents. Excludes this cost commit's own turn."
    - cycle: build
      date: 2026-11-28
      model: claude-sonnet-5-5
      interface: claude-code
      tokens_total: 12155179
      tokens_breakdown:
        input: 158
        cache_creation: 186584
        cache_read: 11915997
        output: 52440
      estimated_usd: 5.06
      rates: "Sonnet $3/$15 per MTok; cache_creation x1.25, cache_read x0.10 of input"
      note: "Re-measured at ship (was 10692451 tokens, $4.45, taken before the final turns): the whole session JSONL found by its first user message, deduped by message.id (max output_tokens); 74 messages, all claude-sonnet-5-5, no subagents."
    - cycle: verify
      date: 2026-11-28
      model: claude-opus-5-5
      interface: claude-code
      tokens_total: 6991310
      tokens_breakdown:
        input: 108
        cache_creation: 157932
        cache_read: 6791369
        output: 41901
      estimated_usd: 5.43
      rates: "Opus $5/$25 per MTok; cache_creation x1.25, cache_read x0.10 of input"
      note: "Measured at ship (verify reported $5.10): the whole session JSONL found by its first user message, deduped by message.id (max output_tokens); 52 messages, all claude-opus-5-5, no subagents."
    - cycle: ship
      date: 2026-11-28
      model: claude-sonnet-5-5
      interface: claude-code
      tokens_total: 2465163
      tokens_breakdown:
        input: 50
        cache_creation: 92281
        cache_read: 2356727
        output: 16105
      estimated_usd: 1.29
      rates: "Sonnet $3/$15 per MTok; cache_creation x1.25, cache_read x0.10 of input"
      note: "Measured after the ship push (25 messages, claude-sonnet-5-5, no subagents), from the session JSONL found by its first user message, deduped by message.id (max output_tokens). Excludes this cost commit's own turn."
  totals:
    tokens_total: 37584743
    estimated_usd: 25.95
    session_count: 5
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

## Design

Designed 2026-11-28 on a scratch prototype: the fix, the harness override and every row below were
built in the scratchpad and run there against the slim wasm and native binary from SPEC-165's punch
build. Every red message quoted here is pasted from a run. Nothing in the working tree was edited
(`git status --porcelain` read 0 lines before, during and after every mutant run).

### Design corrections to the frame

1. **The generation is bumped in the form's `input` listener, not in `schedulePreview`.** A format
   change never calls `schedulePreview` (`edit.js:375-376`: `if (e.target.id !== "format")
   schedulePreview(); else $("result").hidden = true;`). A bump there lets a copy made before a
   format change show. Driven as M7c: only H20 goes red.
2. **H15 is not timing-bound.** With a `MutationObserver` on the button, an AVIF Make with the size
   changed 20 ms after the `make` message went `encoding+enabled` in 20 of 20 runs on today's code,
   and 0 of 20 on the fix. No CPU throttling is needed. The frame polled every 100 ms, which is why it
   saw the state once. The cause, read and driven: the size change's `runPreview` posts a `plan` 200 ms
   later. The worker is still in the synchronous encode, so the `plan` waits in its queue. It runs at
   the first `await` in `make`, which is `avifToPng` (`worker.js:80`). Its reply reaches `showFit`,
   which re-enables Make (`edit.js:211`). JPEG and PNG have no `await` there, so there is no window.
3. **H14's window is real.** A PNG copy at 400 px takes 107–110 ms from the `make` message to its
   reply, which is inside the 200 ms debounce. With a `previewSeq` check in place of the generation
   (M7b), the stale `400 × 268 · PNG` copy is shown.
4. **The 4 no-op rows cover all three actions, not keys alone.** There is one each for `key-move` and
   `key-resize` at an edge, one for `key-move` on a whole-photo 1:1, and one for Swap on 1:1. An
   existing row, X17 (`p4:5 ds:move dm:50,50 sw`, Swap on a box mid-drag), already pins the other
   no-op Swap. It goes red under M6e too.
5. **Page rows: 10, not 5.** Each "never" gets one row per operation that can be in flight. A row
   was also added for a format change, one for a failed make, and two controls.
6. **M13 (a plan reply drawn without the latest-sent check) is B's.** A never sends a plan that it
   draws out of order: there is no crop mode, and `runPreview`'s `previewSeq` already guards the
   preview's plan. DEC-120's plan clause is scoped to B.
7. **The note lives in `#error` as a note**, the element the page already uses for notes. No new
   element, and `index.html` is unchanged.

### The form generation

- **Where it lives:** `edit.js`, a module-level `let formGeneration = 0`, beside the editor's state
  (after `previewSeq`, `edit.js:220`).
- **Its bumps:** one place, the first statement of the form's `input` listener (`edit.js:370`). Every
  form control fires `input` there: `#size`, `#wm-on`, `#wm-text`, `#wm-gravity`, `#wm-size`,
  `#wm-color`, `#wm-opacity` and `#format`. Nothing else writes to the form after load: the
  watermark text (`edit.js:347`) and `fillSizes` (`edit.js:367`) run before the listener is added. B
  adds a bump for every crop change and for Done.
- **A change of photo** is a navigation to a new document (`?photo=n`), so the counter starts again
  at 0. There is no in-page photo change to bump it.
- **What `makeCopy` captures, and when:** `formGeneration`, at its first line after the `making`
  guard. That is before it plans: `readEdit` reads the form in the same tick, so the generation
  names the form the plan was made from. `makeCopy` checks it twice:
  - **after the plan reply.** If it changed, nothing is made: no `make` message is sent. This is H16.
  - **after the `make` reply.** If it changed, the reply is dropped. This is H12–H14 and H20.
- **A dropped reply:**
  - `#result` stays hidden. It was hidden when the Make started (`edit.js:287`), and every input
    hides it again.
  - No download URL is made, and the old one is not revoked.
  - `#error` shows the note: `showError(STALE_COPY, "note", "make")`.
  - The preview's `#busy` is not touched: it belongs to `runPreview`.
  - The Make button gets its text back ("Make the copy"), and `making` clears in `finally`.
- **The note:**
  - The text is `const STALE_COPY = "The form changed while the copy was being made. Make it
    again.";`.
  - It shows in `#error`, which has `role="alert"` (`index.html:32`), with `class="note"` and
    `data-from="make"`.
  - The next input doesn't clear it: the note stays true until a copy is made.
  - The next Make clears it, at `$("error").hidden = true` (`edit.js:288`), once that Make's plan is
    not blocked.
  - A later preview failure replaces it, as `showError` already does.
  - The page check's `ERROR_NOW` reads only `className === "error"`, so the note never stops a
    `waitFor`.

### The single "Make enabled" function

```js
// Whether the last plan shown found no watermark size that fits.
let blocked = false;
// Whether a copy is being made: from the click until its reply has been handled.
let making = false;

/// Make is enabled only when the plan is not blocked and no copy is being made. This is the
/// one place that sets the button's `disabled`.
function syncMake() {
  $("make").disabled = blocked || making;
}
```

- **Inputs:** `blocked`, which `showFit` sets as `edit.blocked !== null`, and `making`. B adds
  `|| cropMode` to the one expression, and B's Crop button reads `making` itself (ruling 5).
- **Every place that sets `make.disabled` today**, each becoming `syncMake()`:
  1. `edit.js:211`, `showFit`: `$("make").disabled = edit.blocked !== null;`. It becomes
     `blocked = edit.blocked !== null;`, with `#make-blocked` set from `blocked`, then `syncMake()`.
     This is the double-Make line.
  2. `edit.js:285`, `makeCopy`: `button.disabled = true;`. It is replaced by `making = true;
     syncMake();` at the top of `makeCopy`, before the plan.
  3. `edit.js:322`, `makeCopy`'s `finally`: `button.disabled = !$("make-blocked").hidden;`. It
     becomes `making = false; syncMake();`. `blocked` replaces the DOM read.
  4. `edit.js:380`, `showEditor`: `$("make").disabled = false;`. It becomes `syncMake()`, which
     enables Make as before, since both flags start false.
- **After the build**, `/usr/bin/grep -c 'disabled =' integrations/ddphotos/edit/edit.js` reads `1`
  (the line in `syncMake`). Verify checks this. It is not a test row.
- **`makeCopy`'s shape:**
  - `if (making) return;` comes first, so a second submit while a copy is being made does nothing.
    An Enter in a text field can submit the form even if the button is stale.
  - Then `making = true; syncMake();` and the captured generation.
  - Then one `try { … } finally { making = false; syncMake(); button.textContent = "Make the copy"; }`
    around everything after: the plan, the blocked return, both generation checks, the make, and both
    `catch`es.
  - `making` is therefore set before the `make` message is sent, and before the plan. It clears on
    every exit, a worker error included.
- **A worker error mid-make, driven (H19):**
  - The row rewrites the `make` message's recipe to `"not a recipe"` in a one-shot wrapper on
    `Worker.prototype.postMessage`, set from the check, not the page.
  - On the fix, `#error` reads "Could not make the copy: …" and Make comes back enabled.
  - The button's states were `idle+enabled > idle > encoding > idle+enabled`.
  - Under M8b, which clears `making` only on the exits that aren't failures, it ended `… > encoding
    > idle`, disabled.

### The reducer rule

In `recipe.js`, beside `toBox`:

```js
// A key press or a Swap that changes the crop ends a drag in progress: the drag's start is
// the box before the change, so the next move would put that box back. One that changes
// nothing returns the same state, drag and all.
const endDrag = (s, next) => (next === s ? s : { ...next, drag: null });
```

- `swap`: `return { ...s, crop: swapCrop(s.crop, photo), drag: null };`. Its no-op guard is
  unchanged.
- `key-move`: `return endDrag(s, toBox(s, moveBox(from, …), from));`.
- `key-resize`: `return endDrag(s, toBox(s, resizeBox(from, "se", …), from));`.
- `toBox` stays as it is (`drag: s.drag`), because `drag-move` needs it to keep the drag. Update the
  reducer's doc comment to say that an action that changes the crop ends the drag, and that
  `drag-move` is the one that keeps it.
- **A key with nothing to move, mid-drag, returns the same object, and the drag stays.** That is
  right:
  - nothing changed, so the drag's `start` still describes the box the pointer is dragging, and the
    next move is correct;
  - ending the drag there would turn the held pointer's next move into a stray one for no reason.

  Rows X35W, X35P and X35S pin it, and M6d (always end the drag) turns them red.
- **Frame check 4, re-driven on today's `recipe.js`** (Node, the W photo 1600 × 1071):
  - `p3:2 ds swap` gives `{"crop":{"aspect":[2,3],"follow":false},"preset":[3,2],"drag":{"handle":"move","start":{"x":0,"y":2,"w":1600,"h":1067}}}`.
  - `p1:1 ds dm-50 km+10 dm-60` gives `{"crop":{"box":{"x":204,"y":0,"w":1071,"h":1071}},"preset":null,"drag":{"handle":"move","start":{"x":264,"y":0,"w":1071,"h":1071}}}`.
  - On the prototype: `drag` is null after the Swap, and the second ends at box x 224.
- **The 16 rows' literals, by hand.** The shapes are W 1600 × 1071, P 1071 × 1600, S 1071 × 1071,
  and R 1071 × 1600 upright. A preset's box is `aspectSize`'s rule, worked by hand from the long
  side, then centred with `floor`:
  - 3:2 on W: 1600 × 1067, at y 2. 2:3 on P and R: 1067 × 1600, at x 2. 2:3 on S: 714 × 1071, at
    x 178.
  - 4:5 (follows) on W: 1339 × 1071, at x 130. On P and R: 1071 × 1339, at y 130. 4:5 on S (no
    follow): 857 × 1071, at x 107. 5:4 on S: 1071 × 857, at y 107.
  - 1:1 on W: 1071 × 1071, at x 264. On R: at y 264. On S: the whole photo.
  - **X32, Swap mid-drag, then a move of (−50, −50).** The Swap ends the drag, so the move is a stray
    one and returns the same state. W and S end at 2:3 and 3:2 written as shown, without follow, and
    P and R at 3:2.
  - **X33, a key move mid-drag, then a move of (−60, −60).** W: x 130 − 50 = 80, then +10 = 90, and y
    stays at 0 (it can't move). P and R: y 130 − 50 + 10 = 90. S: x 107 − 50 + 10 = 67.
  - **X34, a key resize mid-drag, then a move of (−60, −60).** W: x 80, right 80 + 1339 − 10 = 1409,
    so w 1329, and h 1071 − 10 = 1061. P and R: y 80, w 1061, h 1339 − 10 = 1329. S (5:4): y 107 − 50
    = 57, w 1061, and h 857 − 10 = 847.
  - **X35, no-ops mid-drag:**
    - W: x 130 − 200 clamps at 0, and a key of −10 stays at 0.
    - P: y 130 + 300 clamps at 1600 − 1339 = 261, and a key resize of +10 is clamped on both edges.
    - S: 1:1 is the whole photo, so a key of −10 moves nothing.
    - R: Swap on 1:1 is a no-op.
  - The crop step's fractions are `x / width` and so on, worked out with Node's plain division (for
    example `90 / 1600 = 0.05625`). `recipe.js` is never asked.
- **The square in both orders** (trap 20): S's rows use 2:3 (X32S), 4:5 (X33S) and 5:4 (X34S), so a
  portrait-shaped box and a landscape-shaped box are both dragged on the square.

### The override

In both `tests/ddphotos_parity.mjs` (replacing `:33`) and `tests/ddphotos_page.mjs` (replacing
`:30`), the same block:

```js
// DDPHOTOS_EDIT_DIR points the run at another copy of the page, such as a scratch copy with a
// mutant in it, so a control never edits the real files. A run on another copy says so on its
// first line and in its summary line, so it cannot pass for a run on the page itself. CI never
// sets it.
const EDIT_DIR_OVERRIDE = process.env.DDPHOTOS_EDIT_DIR;
const EDIT_DIR =
  EDIT_DIR_OVERRIDE === undefined ? join(ROOT, "integrations/ddphotos/edit") : resolve(EDIT_DIR_OVERRIDE);
const OVERRIDDEN = EDIT_DIR_OVERRIDE === undefined ? "" : `; EDIT_DIR overridden: ${EDIT_DIR}`;
if (EDIT_DIR_OVERRIDE !== undefined) {
  console.log(`EDIT_DIR overridden: ${EDIT_DIR}`);
  const missing = ["edit.js", "recipe.js"].filter((f) => !existsSync(join(EDIT_DIR, f)));
  if (missing.length) {
    console.error(`FAIL DDPHOTOS_EDIT_DIR ${EDIT_DIR} has no ${missing.join(" or ")}`);
    process.exit(1);
  }
}
```

- **First line, when it is set:** `EDIT_DIR overridden: <absolute path>`. It prints before argument
  parsing, so it comes first even on a usage error.
- **Summary line:** `OVERRIDDEN` is appended.
  - Parity: `… K=1 (cap 78); EDIT_DIR overridden: <path>`.
  - Page: `ddphotos-page: 21 rows, 0 failed; EDIT_DIR overridden: <path>`.
- **A bad path:**
  - It exits 1 at once, with `FAIL DDPHOTOS_EDIT_DIR <path> has no edit.js or recipe.js` (or the
    one file that is missing) on stderr.
  - An empty value resolves to the working directory, which has neither file, so it also exits 1.
- **CI never sets it.** `/usr/bin/grep -c DDPHOTOS_EDIT_DIR .github/workflows/*.yml justfile` reads
  0 for every file today. The build keeps it 0, and verify re-reads it.
- **Its proof, driven** (frame call 4):
  - **Red:** M6a–M6e, run through `DDPHOTOS_EDIT_DIR=<scratch>/edits/M6x` on the prototype parity
    harness, went red with the messages in the mutation table. M7–M8b went red through the page
    check's override in the same way.
  - **Git status:** `git status --porcelain` in the worktree read 0 lines before and after every
    run.
  - **Green:** the same harness with no override, reading the prototype's own fixed page, read
    `173 crop-mode rows … 0 row failures, 0 other failures, K=1 (cap 78)`, and the page check read
    `ddphotos-page: 21 rows, 0 failed`.
  - **Silently ignored** (M14: `const EDIT_DIR_OVERRIDE = undefined;` in the parity harness): H21
    went red with `ddphotos_parity.mjs on an empty dir: exit 1, "FATAL: --pkg is required (there are
    no defaults that could point at a stale build)"; ddphotos_parity.mjs first line ""`. H21 asserts
    the message, not only the exit code: the child gets no `--pkg`, so a harness that ignores the
    override still exits 1, but for the wrong reason.

### DEC-120's content (the build writes the file)

`decisions/DEC-120-the-edit-page-shows-a-reply-only-for-the-state-it-was-asked-for.md`, in
DEC-119's frontmatter form. Use `agent.id` of the build model, `project.id: PROJ-017`, and
`created_at` the build's date. It stands beside DEC-119 (the blocked plan) and DEC-118. It
supersedes none.

```yaml
affected_scope:
  - integrations/ddphotos/edit/edit.js
  - integrations/ddphotos/edit/recipe.js
  - tests/ddphotos_page.mjs
  - tests/ddphotos_parity.mjs
```

The decision:
1. **A `make` reply is shown only while the form generation it was asked under is current.** The
   generation is bumped by every form `input` (and, from the crop box's entry, by every crop change
   and by Done). `makeCopy` captures it before it plans, and checks it after the plan and after the
   make. A stale plan makes nothing. A stale reply is dropped, with the note "The form changed while
   the copy was being made. Make it again."
2. **Make is enabled only when the plan isn't blocked and no copy is being made**, through one
   function (`syncMake`), the only code that sets the button's `disabled`. The crop box's entry adds
   "and the page isn't in crop mode" to that one expression.
3. **An action that changes the crop ends a drag in progress; one that changes nothing returns the
   same state** (`cropReducer`: `swap`, `key-move`, `key-resize`; `drag-move` keeps the drag).
4. **(For the crop box's entry, not built here.)** A `plan` reply is drawn only if it is the latest
   one sent. That entry drives whether this needs a check of its own (SPEC-166's frame, M13).
5. Each rule has a page or Node row for every operation that can be in flight when the state
   changes: a preview, a plan and a make. The rows are H12–H20 and X32–X35.

Why: SPEC-165's "the page never shows a copy without its mark" held for the blocked plan, but not for
a reply that landed after the form changed. These rules generalise that "never" (SPEC-165's
reflection (iii)).

### CHANGELOG

`CHANGELOG.md`'s `[Unreleased]` lists no edit-page change. `/usr/bin/grep -n "SPEC-16[1-5]\|edit page"
CHANGELOG.md` finds nothing, and SPEC-161–165 added none. The page ships in no crustyimg release, so
the build adds no line, and CHANGELOG is dropped from Outputs.

## Inputs

- **Files to read:**
  - `integrations/ddphotos/edit/edit.js`: `showFit` (`:209-213`), `runPreview` (`:228-255`),
    `makeCopy` (`:271-325`) and the form listener (`:369-381`). These are what change.
  - `integrations/ddphotos/edit/recipe.js`: `toBox` and `cropReducer` (`:330-398`).
  - `integrations/ddphotos/edit/worker.js`: `make`'s `await avifToPng` (`:80`), the window H15 pins.
    It is read, not changed.
  - `tests/ddphotos_parity.mjs`: `EDIT_DIR` (`:33`), `MODE_ROW_COUNT` (`:1266`), `MODE_ROWS` and
    `parseAction` (`:1271-1435`), and the summary line (`:2041-2048`).
  - `tests/ddphotos_page.mjs`: `EDIT_DIR` (`:30`), `open` (`:162`), `finish` (`:62`), and H8's place
    (`:367`).
  - `scripts/lib/chrome.mjs` and `scripts/serve.mjs`: read, not changed.
- **External APIs:** none.
- **Related code paths:** `integrations/ddphotos/edit/`, `tests/ddphotos_*.mjs`.

## Outputs

- **Files created:**
  - `decisions/DEC-120-the-edit-page-shows-a-reply-only-for-the-state-it-was-asked-for.md`, with the
    content above.
- **Files modified:**
  - `integrations/ddphotos/edit/edit.js`: `blocked`, `making`, `formGeneration`, `syncMake`,
    `STALE_COPY`, the bump in the `input` listener, and `makeCopy`'s guard, two checks and one
    `finally`. All four `disabled` writes become `syncMake()`.
  - `integrations/ddphotos/edit/recipe.js`: `endDrag`, and `swap`, `key-move` and `key-resize` in
    `cropReducer`, plus its doc comment.
  - `tests/ddphotos_parity.mjs`: the override, rows X32–X35 (16), `MODE_ROW_COUNT` 157 → 173 and its
    comment (118 → 134 reducer rows), and `OVERRIDDEN` in the summary line.
  - `tests/ddphotos_page.mjs`: the override, rows H12–H21, `OVERRIDDEN` in `finish`, and the header
    comment's list of what it checks.
  - `guidance/ideas.yaml`: `edit-page-stale-make-result` and `edit-page-double-make-during-avif` set
    to `status: homed` (home already `PROJ-017 / STAGE-060 (SPEC-166)`). Each `notes` gains "Fixed by
    SPEC-166 (PR #<n>)."
- **New exports:** none. `endDrag` and `syncMake` are module-private.
- **Unchanged:** `index.html`, `edit.css`, `worker.js`, `integrations/ddphotos/README.md`,
  `CHANGELOG.md`, every Rust and wasm file, `.github/workflows/`, `justfile` and `scripts/`.

## Acceptance Criteria

- [x] **AC1, a stale make reply is dropped (fails closed).** A copy is shown only if the form has not
  changed since Make was pressed. When it has, `#result` stays hidden, and `#error` shows
  `class="note"` with "The form changed while the copy was being made. Make it again." The size was
  checked against an AVIF (H12), a JPEG (H13) and a PNG copy whose reply lands inside the 200 ms
  debounce (H14). The format was checked against a JPEG copy (H20).
- [x] **AC2, a stale plan makes nothing.** A form change while Make's own plan is in flight sends no
  `make` (renders `make` 0) and shows the same note (H16).
- [x] **AC3, the controls show.** A copy made with no form change after the click is shown, with the
  form's size. That holds when the preview's debounce runs out mid-make (H17), and when Make is
  pressed with a preview already in flight (H18).
- [x] **AC4, Make stays disabled while a copy is being made (fails closed).** Checked against the
  preview's plan landing mid-encode (H15, every button state recorded) and against Make's own plan.
  The existing H9 still pins that a click on a stale-enabled Make, made while blocked, makes nothing
  and leaves Make disabled.
- [x] **AC5, Make comes back after a failed make.** `#error` shows "Could not make the copy: …", and
  Make is enabled, reading "Make the copy" (H19).
- [x] **AC6, one function sets `make.disabled`.** `syncMake` is the only place `edit.js` writes the
  button's `disabled`. Verify reads this with grep; it is not a row.
- [x] **AC7, an action that changes the crop ends the drag.** `swap`, `key-move` and `key-resize`
  return `drag: null` when they return a new state, so the next `drag-move` is a stray one. This
  holds on W, P, S and R (X32–X34, 12 rows).
- [x] **AC8, an action that changes nothing keeps the drag** and returns the same object (X35, 4
  rows; X17 already pins Swap on a box).
- [x] **AC9, the override names itself.** With `DDPHOTOS_EDIT_DIR` set, both harnesses print
  `EDIT_DIR overridden: <path>` first, and append it to their summary line (H21, and every
  override run).
- [x] **AC10, a bad override path exits 1 (fails closed).** A path without `edit.js` or `recipe.js`
  exits 1 with `FAIL DDPHOTOS_EDIT_DIR <path> has no edit.js or recipe.js`, in both harnesses
  (H21).
- [x] **AC11, nothing else changes.**
  - The parity summary reads `16 table rows, 36 crop rows, 20 replay rows, 26 orientation rows, 2
    alpha rows, 173 crop-mode rows, 15 fit rows; 0 row failures, 0 other failures, K=1 (cap 78)`.
  - Parity's `--self-test` passes (25 PASS on the prototype).
  - H1–H11 pass unchanged, and the page reads `ddphotos-page: 21 rows, 0 failed`.
  - The demo smoke passes.
  - `git diff --name-only main` lists only the Outputs files.

## Failing Tests

Expected values are literals from the arithmetic in "The reducer rule" and from native geometry:
1071 × 400 / 1600 = 267.75, which rounds to 268. None is read from `recipe.js` or `edit.js`.

- **`tests/ddphotos_parity.mjs`**, appended to `MODE_ROWS` before its closing `];`, in its existing
  column order `[id, photo, actions, crop, preset, drag, same, step]`:

  ```js
  // A Swap or a key press that changes the crop ends the drag, so the move after it is a stray
  // one and changes nothing (X32-X34); one that changes nothing keeps the drag (X35).
  ["X32W","W","p3:2 ds:move sw dm:-50,-50","aspect 2:3","3:2",null,true,"aspect = \"2:3\"\n"],
  ["X32P","P","p3:2 ds:move sw dm:-50,-50","aspect 3:2","3:2",null,true,"aspect = \"3:2\"\n"],
  ["X32S","S","p2:3 ds:move sw dm:-50,-50","aspect 3:2","2:3",null,true,"aspect = \"3:2\"\n"],
  ["X32R","R","p3:2 ds:move sw dm:-50,-50","aspect 3:2","3:2",null,true,"aspect = \"3:2\"\n"],
  ["X33W","W","p4:5 ds:move dm:-50,-50 km:10,10 dm:-60,-60","box 90,0,1339,1071",null,null,true,"x = 0.05625\ny = 0\nwidth = 0.836875\nheight = 1\n"],
  ["X33P","P","p4:5 ds:move dm:-50,-50 km:10,10 dm:-60,-60","box 0,90,1071,1339",null,null,true,"x = 0\ny = 0.05625\nwidth = 1\nheight = 0.836875\n"],
  ["X33S","S","p4:5 ds:move dm:-50,-50 km:10,10 dm:-60,-60","box 67,0,857,1071",null,null,true,"x = 0.06255835667600373\ny = 0\nwidth = 0.800186741363212\nheight = 1\n"],
  ["X33R","R","p4:5 ds:move dm:-50,-50 km:10,10 dm:-60,-60","box 0,90,1071,1339",null,null,true,"x = 0\ny = 0.05625\nwidth = 1\nheight = 0.836875\n"],
  ["X34W","W","p4:5 ds:move dm:-50,-50 kr:-10,-10 dm:-60,-60","box 80,0,1329,1061",null,null,true,"x = 0.05\ny = 0\nwidth = 0.830625\nheight = 0.9906629318394025\n"],
  ["X34P","P","p4:5 ds:move dm:-50,-50 kr:-10,-10 dm:-60,-60","box 0,80,1061,1329",null,null,true,"x = 0\ny = 0.05\nwidth = 0.9906629318394025\nheight = 0.830625\n"],
  ["X34S","S","p5:4 ds:move dm:-50,-50 kr:-10,-10 dm:-60,-60","box 0,57,1061,847",null,null,true,"x = 0\ny = 0.05322128851540616\nwidth = 0.9906629318394025\nheight = 0.7908496732026143\n"],
  ["X34R","R","p4:5 ds:move dm:-50,-50 kr:-10,-10 dm:-60,-60","box 0,80,1061,1329",null,null,true,"x = 0\ny = 0.05\nwidth = 0.9906629318394025\nheight = 0.830625\n"],
  ["X35W","W","p4:5 ds:move dm:-200,0 km:-10,0","box 0,0,1339,1071",null,"move@130,0,1339,1071",true,"x = 0\ny = 0\nwidth = 0.836875\nheight = 1\n"],
  ["X35P","P","p4:5 ds:move dm:0,300 kr:10,10","box 0,261,1071,1339",null,"move@0,130,1071,1339",true,"x = 0\ny = 0.163125\nwidth = 1\nheight = 0.836875\n"],
  ["X35S","S","p1:1 ds:move km:-10,-10","aspect 1:1","1:1","move@0,0,1071,1071",true,"aspect = \"1:1\"\n"],
  ["X35R","R","p1:1 ds:move sw","aspect 1:1","1:1","move@0,264,1071,1071",true,"aspect = \"1:1\"\n"],
  ```

  - `MODE_ROW_COUNT = 173`. The comment reads "134 reducer rows, 31 geometry rows and 8 size-line
    rows". `modeChecks`'s doc says 173.
  - On today's code, through the override, X32–X34 fail with 52 lines (each row fails on crop,
    preset where it changes, drag, same state, and crop step), and X35 passes. The first lines read:
    - `FAIL mode-reducer: X32W "p3:2 ds:move sw dm:-50,-50": crop box 0,0,1600,1067, expected aspect 2:3`;
    - `FAIL mode-reducer: X33W "p4:5 ds:move dm:-50,-50 km:10,10 dm:-60,-60": crop box 70,0,1339,1071, expected box 90,0,1339,1071`;
    - `FAIL mode-reducer: X34W "p4:5 ds:move dm:-50,-50 kr:-10,-10 dm:-60,-60": crop box 70,0,1339,1071, expected box 80,0,1329,1061`.
- **`tests/ddphotos_page.mjs`**, ten rows after H11 and before H8. Each opens its own W document and
  proves it before its first poll (trap 22): `location.href` is the W URL, `window.__renders` is
  `LOADED` (a fresh counter, so a new document), and `#cli-size` reads `1600 × 1071`. Otherwise it
  throws `Stop`. The helpers, all from the check and none in the page:
  - **`afterPost(type, ms, js, edit)`:** a one-shot wrapper on `Worker.prototype.postMessage`, over
    the counter's. On the next message of `type`, it may rewrite the message, runs `js` after `ms`,
    and removes itself.
  - **`WATCH`:** a `MutationObserver` on `#make` (attributes, children, text) that records each state
    as `idle` or `encoding`, `+enabled`.
  - **`settle(label, makes)`:** waits for `__renders.make === makes`, the button's text "Make the
    copy" and `#busy` hidden, then 400 ms.
  - **`dropped(o, renders)`:** asserts `#result` hidden, `#error` = `note: <STALE_COPY>`, the renders
    literal, and Make enabled.

  The rows:
  - `"H12 an AVIF copy made from an earlier form is not shown"`: format AVIF; `afterPost("make", 20,
    size=400)`; click; `dropped` with `{"load":1,"preview":2,"make":1}`.
    - Today: `the result shows "1600 × 1071 · AVIF · 18 KB · quality 85 · similarity 80.3 / 100 · 1.5 s"; the note is null`.
  - `"H15 Make stays disabled while an AVIF copy encodes"`: H12's run, read from `WATCH`. It fails if
    the states include `encoding+enabled`, or never include `encoding`.
    - Today: `the button went idle+enabled > encoding > encoding+enabled > idle+enabled` (20 of 20
      runs). Fix: `idle+enabled > idle > encoding > idle+enabled` (20 of 20).
  - `"H13 a JPEG copy made from an earlier form is not shown"`: as H12, with the default JPEG.
    - Today: `the result shows "1600 × 1071 · JPEG · 223 KB · quality 100 · similarity 89.8 / 100 · 4.8 s. JPEG could not reach the 90 target on this photo, even at its highest quality."; the note is null`.
  - `"H14 a copy that lands inside the debounce is not shown"`:
    - Steps: format PNG; size 400; wait for preview 2; `afterPost("make", 0, size=800)`; click.
    - `dropped` with `{"load":1,"preview":3,"make":1}`.
    - It also fails if the make took ≥ 200 ms (`performance.now()` from the hook to `WATCH`'s first
      `idle+enabled`): then the row didn't test the window. Measured at 107–110 ms.
    - Today: `the result shows "400 × 268 · PNG · 88 KB · similarity 100.0 / 100 · 0.1 s"; the note is null`.
  - `"H20 a copy made before a format change is not shown"`: JPEG; `afterPost("make", 20,
    format=png)`; `dropped` with `{"load":1,"preview":1,"make":1}`. A format change schedules no
    preview.
    - Today (as M7): `the result shows "1600 × 1071 · JPEG · 223 KB · … 4.7 s. …"; the note is null`.
  - `"H16 a change during Make's plan makes nothing"`: click and size=400 in one evaluation. Wait for
    `#error` shown and the text "Make the copy" (a timeout is not a failure here), then 1500 ms;
    `dropped` with `{"load":1,"preview":2,"make":0}`.
    - Today: `the result shows "1600 × 1071 · JPEG · …"; the note is null; renders {"load":1,"preview":2,"make":1}, expected {"load":1,"preview":2,"make":0}`.
  - `"H17 a copy made while the preview's debounce runs out is shown"` (control): size=400 and click
    in one evaluation. `#result` starts `400 × 268 · JPEG`, there is no note, and renders read
    `{"load":1,"preview":2,"make":1}`.
  - `"H18 a copy made while a preview is in flight is shown"` (control): `afterPost("preview", 0,
    click)`, then size=400. The same three asserts as H17.
  - `"H19 a failed make brings Make back"`: `afterPost("make", 0, "", '({ ...m, recipe: "not a
    recipe" })')`; click. Poll up to 30 s for `#error` shown and the text "Make the copy", with a plain
    loop, not `waitFor`, whose error stop would fire. `#error` starts `error: Could not make the
    copy:`, Make is enabled, and `#result` is hidden.
  - `"H21 DDPHOTOS_EDIT_DIR names itself, and a path without the page exits 1"`: `spawnSync` of
    both harnesses.
    - With an empty `mkdtemp` dir, each run must exit 1, with stderr containing `FAIL
      DDPHOTOS_EDIT_DIR <dir> has no edit.js or recipe.js`.
    - With the run's own `EDIT_DIR` and the argument `--no-such-flag`, the first stdout line must be
      `EDIT_DIR overridden: <EDIT_DIR>`.
  - `finish()` appends `OVERRIDDEN`.
  - On the fix the run reads `ddphotos-page: 21 rows, 0 failed`. On today's page (the prototype
    check, override on `edits/old`), H12, H13, H14, H15 and H16 fail with the messages above. H20
    and H21 were added after that run. H20's red under today's code is M7's message.

### Mutation table (every row driven on the prototype, through the override)

Each mutant is a scratch copy of the prototype's fixed page in `<scratch>/edits/<id>`. Each edit was
checked as applied by byte count. The run was `DDPHOTOS_EDIT_DIR=<copy>`, with `git status
--porcelain` at 0 lines.

- **old** (today's `recipe.js` and `edit.js`):
  - Parity red: X32–X34 on all four shapes, 52 lines, quoted above.
  - Page red: H12, H13, H14, H15, H16, quoted above.
  - Green: X35, every existing row, and H1–H11.
- **M6a, Swap keeps the drag** (`crop: swapCrop(s.crop, photo), drag: null };` →
  `crop: swapCrop(s.crop, photo) };`):
  - Red: X32W, X32P, X32S and X32R, 20 lines. For example: `FAIL mode-reducer: X32S "p2:3 ds:move
    sw dm:-50,-50": crop box 128,0,714,1071, expected aspect 3:2`.
  - Green: everything else.
- **M6b, a key move keeps the drag** (`return endDrag(s, toBox(s, moveBox(…), from));` → `return
  toBox(s, moveBox(…), from);`):
  - Red: X33 ×4, 16 lines. For example: `FAIL mode-reducer: X33S "p4:5 ds:move dm:-50,-50 km:10,10
    dm:-60,-60": crop box 47,0,857,1071, expected box 67,0,857,1071`.
- **M6c, a key resize keeps the drag** (the same edit on `key-resize`):
  - Red: X34 ×4, 16 lines. For example: `FAIL mode-reducer: X34S "p5:4 ds:move dm:-50,-50
    kr:-10,-10 dm:-60,-60": crop box 0,47,1071,857, expected box 0,57,1061,847`.
- **M6d, the drag always ends** (`(next === s ? s : { ...next, drag: null })` → `({ ...next, drag:
  null })`):
  - Red: X21W, X21P, X21S and X21R (an existing row: `same state false, expected true`), plus X35W,
    X35P and X35S, 10 lines. For example: `FAIL mode-reducer: X35W "p4:5 ds:move dm:-200,0
    km:-10,0": drag null, expected move@130,0,1339,1071`.
  - Green: X35R.
- **M6e, a no-op Swap ends the drag** (`…aspect[1]) return s;` → `…aspect[1]) return s.drag ? {
  ...s, drag: null } : s;`):
  - Red: X17W, X17P, X17S and X17R, plus X35R, 10 lines. For example: `FAIL mode-reducer: X35R "p1:1
    ds:move sw": drag null, expected move@0,264,1071,1071`.
- **M7, no generation check** (both checks removed):
  - Red: H12, H13, H14, H20 and H16, with today's messages.
  - Green: H15, H17, H18, H19 and H21.
- **M7b, `previewSeq` in place of the generation** (`const generation = previewSeq;`, and both
  checks compare `previewSeq`):
  - Red:
    - H14: `the result shows "400 × 268 · PNG · 88 KB · similarity 100.0 / 100 · 0.1 s"; the note is null`;
    - H20: `the result shows "1600 × 1071 · JPEG · …"`;
    - H16: `renders {"load":1,"preview":2,"make":1}, expected {"load":1,"preview":2,"make":0}`;
    - H17 (found by build, confirmed by verify) (corrected at ship): `the result is null; the note is "note: The form changed while the copy was being made. Make it again."`. H17 changes the size before the click, and the preview that fires 200 ms later bumps `previewSeq` during the make, so a copy for the form on screen is dropped.
  - Green: H12 and H13 (their encode outlasts the debounce).
- **M7c, the bump in `schedulePreview`, not the listener:**
  - Red: H20 only: `the result shows "1600 × 1071 · JPEG · 223 KB · quality 100 · similarity 89.8 / 100 · 4.7 s. …"; the note is null`.
- **M7d, a preview bumps the generation** (`formGeneration++` after `++previewSeq` in `runPreview`):
  - Red: H17 only: `the result is null; the note is "note: The form changed while the copy was being made. Make it again."`.
  - Green: H18. It was the first control written, and it stayed green, which is why H17 exists.
- **M7e, a dropped reply shows no note** (the after-make check becomes `if (generation !==
  formGeneration) return;`):
  - Red: H12, H13, H14 and H20: `the note is null`.
  - Green: H16 (the after-plan note).
- **M8, `showFit` re-enables Make while making** (`syncMake()` in `showFit` →
  `$("make").disabled = blocked;`):
  - Red: H15 only: `the button went idle+enabled > idle > encoding+enabled > idle+enabled`.
- **M8b, `making` not cleared on a worker error** (`making = false` removed from `finally`, and added
  to each drop path, the blocked return and the success path):
  - Red: H19 only: `Make is disabled after the failure (idle+enabled > idle > encoding > idle)`.
  - A broader form, with `making` cleared only on success, also stops the run at H10 (`timed out
    waiting for the block to clear on T`), because H9's blocked click leaves `making` set.
- **M14, the override silently ignored** (`const EDIT_DIR_OVERRIDE = undefined;` in the parity
  harness):
  - Red: H21: `ddphotos_parity.mjs on an empty dir: exit 1, "FATAL: --pkg is required (there are no
    defaults that could point at a stale build)"; ddphotos_parity.mjs first line ""`.
- **Trap 22:** the whole page check, on the fix, against a server that flushed the headers at once
  and delayed every `.html` body by 1500 ms (measured: head 2 ms, body 1503 ms), read `ddphotos-page:
  21 rows, 0 failed` in 47 s. That control was applied to a scratch copy of `serve.mjs`; it is not a
  build output.

## Implementation Context

*Read this section (and the files it points to) before starting
the build cycle. It is the equivalent of a handoff document, folded
into the spec since there is no separate receiving agent.*

### Decisions that apply

- `DEC-119`: the blocked plan and `showFit`. `blocked` keeps its meaning, and H9–H11 keep passing.
- `DEC-118`, `DEC-112`: unchanged. No crop reaches a recipe in A.
- `DEC-110`: native against wasm. No Rust or wasm change, so the parity table is unchanged.
- `DEC-120` (new): written by this build, from "DEC-120's content" above.

### Constraints that apply

- `test-before-implementation`: write X32–X35 and H12–H21 first. Run them red on today's code
  through the override (the quoted messages), then make them green.
- `one-spec-per-pr`: A only. No box, no README.
- `cost-captured-per-cycle`: the build appends its `cost.sessions` entry.

### Overlap with other open work

Taken 2026-11-28 18:10 local, with `gh pr list --state open --json number,title,files` and `git
branch -r`:
- `PR #237` (heifer swap, parked) touches `.github/workflows/ci.yml`, `CHANGELOG.md`, `Cargo.*`,
  `justfile`, `src/image/*` and `tests/input_heic.rs`. None of these is in this spec's Outputs.
  Don't touch it.
- No other open PR. The pushed branches are older design/feature branches. None touches
  `integrations/ddphotos/edit/` or `tests/ddphotos_*.mjs` beyond what is merged.
- The build re-runs both commands at its Step 0.

### Prior related work

- `SPEC-164` (shipped): `cropReducer`, `toBox`, MODE_ROWS, the page check, and trap 22's `open`.
- `SPEC-165` (shipped): `showFit`, the blocked plan, H9–H11, and the two ideas this closes.
- `SPEC-161` (shipped): the page and the parity harness.

### Build notes (temp folders, Chrome, checkpoints, CI)

- **Temp folders.** Before the first run, count the system temp's `ddphotos-*` folders
  (`/bin/ls -d "$(getconf DARWIN_USER_TEMP_DIR)"ddphotos-* | wc -l`), and delete none. Run every
  harness with `TMPDIR=<your scratchpad>/tmp`, and confirm after the first run that the folders
  landed there. Empty that folder (`rm -rf "${SCR:?}"/tmp/*`) after reading each red run. Count the
  system temp again at the end, and report both counts. Design counted 0 before and 0 after.
- **Chrome.** The page check makes its own profile under `TMPDIR`. Never drive the maintainer's
  browser.
- **Mutant runs** go through `DDPHOTOS_EDIT_DIR=<scratch copy>`, never by editing the working files.
  Show `git status --porcelain` empty after each. Check each mutant applied (byte count or
  `diff | wc -l`) before reading its run: zsh doesn't word-split.
- **Artifacts.** `just ddphotos-parity` builds the native binary and the slim wasm (minutes, cold).
  Design used SPEC-165's punch build. The parity run took 29 s, and the page run 29 s (47 s with the
  body delay).
- **Checkpoint**: commit and push after the reducer rows and rule are green, and again after the page
  rows are green.
- **CI:** the `ddphotos-parity` job (`ci.yml:80-111`) runs both harnesses. It must not set
  `DDPHOTOS_EDIT_DIR`. Read all CI legs green before handing to verify (the lean, wasm and
  three-OS legs don't run these files, but must stay green).
- **The demo smoke** must stay green. No demo file changes.

### Out of scope (for this spec specifically)

- The crop box: the Crop button, presets, Swap, Reset, Done, the box and handles, pointer, touch and
  key input, ARIA, the live size line and note, and the README's Crop row. All of it is the next
  STAGE-060 entry, "Crop on the page: the crop box" (B).
- B's `cropMode` term in `syncMake`, the Crop button's `making` read, a generation bump on crop
  changes, and the plan-reply check (M13).
- The test-bed round and the README's other rows ("Test-bed round and README").
- Straighten ("Straighten on the page").
- Any change to `planEdit`, `sizeLine`, `toCopyDelta`, `moveBox`, `resizeBox` or `MIN_CROP`.
- A save flow, a ddphotos code change, and flip, pad or trim on the page.
- Any Rust or wasm change. The slim wasm stays byte-identical.
- `watermark-refusal-u32-wrap` and `watermark-refusal-large-size-cost`.
- A CHANGELOG line (see "CHANGELOG").

## Notes for the Implementer

- Indent `makeCopy`'s body inside the new outer `try`. The prototype didn't, and Prettier/eslint
  style elsewhere in the file is two spaces.
- `toBox` must keep `drag: s.drag`. `drag-move` relies on it, and X10–X27 pin it.
- `settle` must not wait for `#result` or `#error` to show. Under M7e neither shows, and a wait for
  them turns a red row into a run-stopping timeout.
- H14's speed bound is part of the row. If a slower runner takes ≥ 200 ms for a PNG at 400 px, the row
  fails, saying the window wasn't tested. Don't relax the bound: pick a smaller size if CI is slower
  (and re-derive the summary literal).
- Comments stay plain and behaviour-first, with no spec or DEC ids in `edit.js` or `recipe.js`.

---

## Build Completion

*Filled in at the end of the **build** cycle, before advancing to verify.*

- **Branch:** `feat/spec-166-stale-make`
- **PR (if applicable):** #276 (draft)
- **All acceptance criteria met?** yes (11 of 11)
- **New decisions emitted:**
  - `DEC-120`: The edit page shows a reply only for the state it was asked for
- **Files this diff touches** (from `git diff --name-only origin/main...HEAD`: 6 files, plus this spec, which carries this section and the cost entry):
  - `decisions/DEC-120-the-edit-page-shows-a-reply-only-for-the-state-it-was-asked-for.md`: new
  - `guidance/ideas.yaml`: the two ideas set to `homed`, with "Fixed by SPEC-166 (PR #276)."
  - `integrations/ddphotos/edit/edit.js`: `blocked`, `making`, `formGeneration`, `syncMake`, `STALE_COPY`; the bump in the `input` listener; `makeCopy`'s guard, two checks and one `finally`
  - `integrations/ddphotos/edit/recipe.js`: `endDrag`; `swap`, `key-move`, `key-resize` end the drag; doc comment
  - `tests/ddphotos_parity.mjs`: the override, X32-X35 (16 rows), `MODE_ROW_COUNT` 173, `OVERRIDDEN` in the summary
  - `tests/ddphotos_page.mjs`: the override, H12-H21 with `afterPost`, `WATCH`, `settle`, `dropped`, `OVERRIDDEN` in `finish`, header comment
  - `projects/PROJ-017-geometry-as-recipe-steps/specs/SPEC-166-*.md`: this section, the ACs and the cost entry
  - `git diff --stat origin/main...HEAD` for src, tests/*.rs, .github, justfile, scripts, CHANGELOG.md, index.html, worker.js: empty.
- **RED baseline (today's page, through the override):**
  - parity: X32-X34 red, 52 lines; first lines match the spec's three; X35 green.
  - page: H12, H13, H14, H15, H16 red with the spec's messages, and H20 red with M7's message; H17, H18, H19, H21 green. Nothing else red.
- **Results:**
  - parity, both modes: `16 table rows, 36 crop rows, 20 replay rows, 26 orientation rows, 2 alpha rows, 173 crop-mode rows, 15 fit rows; 0 row failures, 0 other failures, K=1 (cap 78)`; `--self-test` 25 PASS.
  - page: `ddphotos-page: 21 rows, 0 failed`.
  - AC6: `/usr/bin/grep -n 'disabled =' edit.js` reads one line, in `syncMake`: `$("make").disabled = blocked || making;`.
  - Delayed-body run (trap 22): headers 8 ms, body 1511 ms; `21 rows, 0 failed` in 46 s.
  - H14's make: 107.8 ms on the Mac; on CI the row passed, so under 200 ms (not logged).
  - Page check total: about 29 s on the Mac and 54 s on CI; H21 costs about 0.1 s of it on the Mac, and 0.17 s on CI (corrected at ship).
  - Demo smoke: passed.
  - CI at 4e47274b: 17 pass, 8 skipping, 0 red. `ddphotos-parity`'s summary lines: the parity line above and `ddphotos-page: 21 rows, 0 failed`; neither says `OVERRIDDEN`.
  - Overlap after the last rebase: PR #237 only (no shared file); the branch was up to date with origin/main.
  - Temp folders: system `ddphotos-*` 0 before, 0 after; scratch `TMPDIR` emptied after each run; scratch copies are in the scratchpad.
- **Mutation table, re-driven** (spec's quoted edits; each copy differed from the fixed page; `git status --porcelain` stayed empty):
  - M6a: X32 x4, 20 lines. As the spec.
  - M6b: X33 x4, 16 lines. As the spec.
  - M6c: X34 x4, 16 lines. As the spec.
  - M6d: X21 x4 and X35W, X35P, X35S, 10 lines; X35R green. As the spec.
  - M6e: X17 x4 and X35R, 10 lines. As the spec.
  - M7: H12, H13, H14, H20, H16 red; H15, H17, H18, H19, H21 green. As the spec.
  - **M7b: H14, H20, H16 and also H17 red (the spec lists three).** H17's control goes red because the preview bumps `previewSeq` during the make. The table is incomplete, not the build.
  - M7c: H20 only. As the spec.
  - M7d: H17 only. As the spec.
  - M7e: H12, H13, H14, H20 (`the note is null`); H16 green. As the spec.
  - M8: H15 only, `idle+enabled > idle > encoding+enabled > idle+enabled`. As the spec.
  - M8b (narrow form): H19 only, `Make is disabled after the failure (idle+enabled > idle > encoding > idle)`. As the spec.
  - M14: H21 only, with the spec's message once the empty-dir run passes no argument (my first version passed `--no-such-flag` and read `FATAL: unknown argument`; fixed).
- **Deviations from spec:**
  - H21's empty-dir run passes no argument, so M14 reads as the spec quotes.
  - The page check for trap 22 needs the parity harness beside it, because H21 spawns it from the check's own folder.
- **Follow-up work identified:**
  - none

### Build-phase reflection (3 questions, short answers)

Process-focused: how did the build go? What friction did the spec create?

1. **What was unclear in the spec that slowed you down?**
   — Little. ~~The prompt said the build prompt was on main, but it was on the branch~~ (corrected at ship: it was on `main` as 26aec819, the branch's merge base); H21's exact empty-dir arguments were implied by M14's message, not stated.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The spec's M7b red set misses H17. No design call turned out wrong.

3. **If you did this task again, what would you do differently?**
   — Script every mutant copy in one file from the start; it ran all 13 unattended in one pass.

---

## Reflection (Ship)

*Appended during the **ship** cycle. Outcome-focused reflection, distinct
from the process-focused build reflection above.*

1. **What would I do differently next time?**
   — Five things, from the evidence. (a) The path override did what SPEC-165's (iv) asked. The design, build and
   verify records each say every mutant ran through `DDPHOTOS_EDIT_DIR` on a scratch copy, the design's
   `git status` stayed clean and the build's `git status --porcelain` stayed empty; I did not look at verify's
   `git status`, only its report. No punch list was needed, so the override is the one change that the evidence
   ties to the end of the working-copy edits; it is not proof that nothing else would have mattered. (b) Two cells
   differed from what was driven. M7b's list of reds (three) missed H17, found by build and confirmed by verify:
   a design miss, since the cell says "driven" and I can't tell from the record whether H17 existed when M7b was
   driven. M14 matched only after the build made H21's empty-dir run pass no argument: the spec quoted the message
   but not the arguments, so the build's first version (`--no-such-flag`) read a different message; that is a gap
   in the spec's wording, and the build's change fixed it. Neither was a design call turned out wrong. For
   SPEC-165's proposal (i) this is a third sighting, and this time the build's re-drive caught both, not only
   verify; the mechanical form (paste each cell's reds from the run) is still the open item. (c) Both builds in a
   row said their prompt was not on `main` when it was (`26aec819` was the merge base here). This build's
   Build Completion does not say what command it ran to decide, so I cannot say what misled it; what would stop a
   third is a line that shows the command, as proposed below. (d) Design's push was refused by the permission
   check when one command chained a rebase, a push to `main` and `| tail`. The verify and later prompts now say to
   push in its own plain call. One spec of
   evidence is not enough to say a prompt line is enough; a refused push that stops the session is still the
   safe outcome. (e) The split held. A at [S] cost about $24.7 through verify (frame $6.50, design $7.67, build
   $5.06, verify $5.43), against SPEC-165's $46.60 over six cycles, with no punch list; the crop box (B) is the
   next [M]. I measured frame and design again and they read $7.23 and $8.37 now, because their notes exclude only
   the cost commit's turn but the sessions ran on; I left them as recorded, as the ship prompt said.

2. **Does any template, constraint, or decision need updating?**
   — Proposed, not applied. (i) SPEC-165's (i), the mechanical form for a mutation cell's red set: covered only
   by HANDOFF trap 13 in prose; M7b is a third sighting. (ii) "Every fails-closed AC has a row that drives the
   closed path": not in AGENTS §15-16, HANDOFF or `guidance/` (I grepped for "fail closed" and "fails closed");
   this spec's AC1, AC2, AC4 and AC10 are fails-closed and each has a row among H12-H21, per the build's 11 of 11
   (I did not read each AC), so this is a second piece of evidence. (iii) "A 'never' about the UI names the
   in-flight operations it was checked against": not covered; DEC-120 rule 5 names them, so the second piece of
   evidence is a decision that now says it for this page only. (iv) SPEC-165's (iv), the path override: built here;
   the general rule (a harness with files under test at a fixed path takes an override) is still unwritten. (v)
   "Every prompt that pushes says: push in its own plain call, and on a refusal stop and report": not in AGENTS or
   HANDOFF; it is in the verify and ship prompts only. (vi) "A build that says its prompt isn't on `main` shows
   the command it ran to decide": not covered anywhere I looked. No DEC changes.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new one. B (the crop box) is the next STAGE-060 entry, and step 4 added verify's two findings to it (the
   `edit.blocked` return before the generation check, and H14's timing printed on a pass). The disk note is on the
   existing `aspect-orientation-loose-ends` idea. Nothing in the evidence names a gap they don't cover.
