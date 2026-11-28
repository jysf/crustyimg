# SPEC-166 — FRAME prompt: crop on the page, the crop mode's DOM

Cycle: **frame**. Fresh CLI session, own worktree, **Opus**:

```
just wt docs/spec-166-frame -- --model opus
```

**Reserved: SPEC-166.** The highest spec id on `main` is SPEC-165. SPEC-154 to SPEC-158 are reserved by
PROJ-011's STAGE-063. Before you allocate, confirm SPEC-166 is unused:

```
for b in $(git for-each-ref --format='%(refname)' refs/heads refs/remotes); do /usr/bin/git grep -l 'SPEC-166' "$b" -- . ; done
```

The expected hits are this prompt, STAGE-060's reservation line, and `prompts/SPEC-165-frame.md`,
which names the id only as an example. If a spec file or another reservation uses SPEC-166, stop and report, and don't pick another
number.
- ⚠ `just new-spec` skips any id named in prose, so it may offer SPEC-167 or later. Take SPEC-166
  anyway (see "Allocate the id").
- If you recommend a DEC, it takes the next free id, which is DEC-120 on `main` today. Recommend its
  content; don't write it.

Your item is the STAGE-060 Spec Backlog entry "**Crop on the page: the crop mode's DOM.**". Read it in
full, including its two "Found at" sentences. Touch no other item except as this prompt says.

## Why this spec exists
SPEC-161 and SPEC-164 built everything the crop mode needs except the part a person touches:
- SPEC-161 built the recipe model, and the oriented base image the worker renders once at load.
- SPEC-164 built the state machine, the box geometry, the size line, the CLI sentence and a headless
  page check.
- SPEC-165 made the page ask the engine whether the watermark fits, and block Make when no size does.
  It landed first because this entry is the first change that lets a user draw a box small enough to
  hit that.

This entry adds the DOM: the Crop button, the box and its handles, the buttons, pointer, touch and
keyboard input, ARIA, and the live lines. All of it calls SPEC-164's functions, with no logic of its
own. It also owns two gaps verify found in the code it will touch:
- a Swap or a key press during a drag leaves `drag.start` stale;
- `makeCopy` shows a copy made from an earlier form after the form changes
  (`edit-page-stale-make-result` in `guidance/ideas.yaml`).

## Settled; don't re-open
- **The recipe model** (SPEC-161, SPEC-164, DEC-118):
  - crop after `auto-orient`, before `resize`;
  - an untouched preset emits `aspect` plus the orientation key, and a dragged box emits a box;
  - `MIN_CROP = 64`;
  - `cropReducer`'s `{ crop, preset, drag }` state and its actions.
- **SPEC-164's maintainer rulings:**
  - presets follow the photo's orientation, and Swap pressed twice stays explicit;
  - crop mode updates only the size line;
  - dragging renders nothing, and Done schedules one finished preview.
- **SPEC-165's ruling:** when no watermark size fits, Make is blocked with a sentence naming the
  fixes. The page never makes an unmarked copy on its own.
- **Parity** (DEC-110): the page's numbers are checked against native `apply` with literals
  (HANDOFF trap 19), never against the page's own code.
- **The page is a static add-on** on the slim wasm (`pkg-slim`). It gets no save flow, no ddphotos code
  change, and no flip, pad or trim.
- **Never the maintainer's browser.** Every browser check runs headless, through
  `tests/ddphotos_page.mjs` and `scripts/lib/chrome.mjs`. A check on a real phone or a real Windows
  machine is a checklist for the maintainer, never a build criterion.

## What already exists (read it; don't assume)
- **`integrations/ddphotos/edit/recipe.js`.** Read SPEC-164's six functions: `toCopyDelta`,
  `moveBox`, `resizeBox`, `MIN_CROP`, `cropReducer` and `sizeLine`. Also read `presetCrop`,
  `swapCrop`, `cropBox`, and `planEdit` with its `refuses` callback and `blocked` field.
- **`integrations/ddphotos/edit/edit.js`, `worker.js` and `index.html`.** Confirm what crop wiring
  exists today, if any. Then trace:
  - `readEdit`, which now asks the worker to plan;
  - `schedulePreview` and its 200 ms debounce;
  - `runPreview` and its sequence check;
  - `makeCopy`;
  - `showFit`;
  - the worker's `load`, `plan`, `preview` and `make` messages;
  - where the oriented base image (`meta.bytes`) lives.
- **`tests/ddphotos_page.mjs`.**
  - Rows H1–H11.
  - How `open()` proves which document it is in (HANDOFF trap 22).
  - The render counter.
  - What `scripts/lib/chrome.mjs` can send. Can the check send CDP `Input.dispatchMouseEvent` and
    `Input.dispatchTouchEvent`, and do they reach Pointer Events listeners in headless Chrome?
- **SPEC-161, SPEC-164 and SPEC-165 in `specs/done/`.** For SPEC-161, read its `## Frame`, which
  describes the interaction. For SPEC-164, read its mutation table and its reflection. For SPEC-165,
  read "The blocked state", the verify race findings in Build Completion, and the reflection.
- **`guidance/ideas.yaml`:** `edit-page-stale-make-result` and `edit-page-double-make-during-avif`.

## Questions this frame must answer
1. **The gap, driven.**
   - List what the page does today, and what SPEC-164's functions already do.
   - Then list exactly what this spec adds: every element, listener and wire to a SPEC-164 function.
   - Confirm "no logic of its own" holds. If any DOM behaviour needs a rule that `recipe.js` doesn't
     have, name it. Then say whether it belongs in `recipe.js`, with Node rows, or is DOM-only.
2. **Live lines during a drag.** The entry asks for a live size line and a live "Made smaller to fit"
   note.
   - Since SPEC-165, `planEdit` runs in the worker. Is the capped note available during a drag
     without a worker round trip per move?
   - Measure one plan's round trip in headless Chrome.
   - Choose one, with numbers:
     - (a) plan on every move;
     - (b) plan on a throttle;
     - (c) show the size line live and the capped or blocked note only on Done.
   - Say what happens if the box being dragged becomes one where no size fits: what the user sees
     during the drag, and after Done.
3. **A drag interrupted.** For each of these during a drag, say whether it ends the drag, is ignored,
   or is applied:
   - a Swap, a preset, Reset or Done;
   - an arrow key or Alt+arrow;
   - a second pointer;
   - `pointercancel`;
   - the window losing focus.

   For each, say which `cropReducer` action it maps to, and whether the reducer needs a change.
   Drive each in a scratch copy, or say where you didn't.
4. **The stale Make reply.** `makeCopy` shows a reply even when the form changed while it was
   encoding.
   - Read SPEC-165's verify finding, and recommend the fix: for example, drop a reply whose plan
     sequence is older than the current one.
   - Say whether `edit-page-double-make-during-avif` comes in too.
   - Name the row that drives each path. Remember that design must drive it: SPEC-165's "never" was
     reasoned, not driven.
5. **Keys.**
   - Alt+Left and Alt+Right are Back and Forward in Chrome on Windows and Linux. Can the page cancel
     them with `preventDefault` on a focused element?
   - Drive it in headless Chrome on this machine if you can. Say what you can't prove here: Windows
     isn't available.
   - If it isn't provable, recommend a binding that needs no browser shortcut, such as Shift+arrow, and
     say what changes in SPEC-164's reducer actions, if anything.
6. **Pointer and touch in the headless check.**
   - Drive one pointer drag and one touch drag end to end in a prototype, outside the repo:
     - down on the box or a handle, a move, then up;
     - read the box, the size line and the render count.
   - Report whether `touch-action: none` and `setPointerCapture` behave in headless Chrome as they do
     on a device, and what the check can't see.
7. **The render count.** "Dragging renders nothing, and Done schedules one finished preview."
   - Plan the rows that pin it: the counts before, during and after a drag and Done, on W, P and R.
   - Say how each row proves which document and which state it reads (trap 22).
8. **Display and orientation.**
   - The base image is shown at copy size and scaled by CSS. Confirm the CSS-to-copy ratio that
     `toCopyDelta` needs, and where the page reads it: on resize, on zoom, and with a DPR other than 1.
   - Drive one non-1 DPR in headless Chrome.
   - Check R (stored landscape, upright portrait): the box must live in oriented space.
9. **ARIA and docs.**
   - List each ARIA attribute and live-region sentence, with its text.
   - Give the README's Crop row and the reworded "No crop …" limit.
   - List each behaviour sentence the build must drive on every exit path it names (AGENTS §15).
10. **Rows and mutants.**
    - Plan the page rows and any Node rows, with their count and where they live.
    - The entry names five drag mutants:
      - the ratio not applied;
      - the ratio taken from the finished preview;
      - rounding on every move;
      - a drag that renders;
      - Done not clearing the pointer state.

      Add any your answers to questions 2–5 create. For each, say which row catches it and with what
      failure message.
    - Drive at least two mutants red in your prototype. Traps 12, 13 and 19–22 apply, and SPEC-165's
      ship proposed that a mutation cell be pasted from the run.
11. **The harness path.** SPEC-164's and SPEC-165's punch lists both had to mutate the working copy of
    `recipe.js`, because `tests/ddphotos_parity.mjs:33` and `tests/ddphotos_page.mjs:30` fix
    `EDIT_DIR`.
    - Should this spec add an environment-variable override, given it extends the page check?
    - Recommend yes or no, and the cost.
12. **Size.** The entry says [M].
    - Count the DOM, the interruptions, the stale-reply fix, the rows and the mutants.
    - If it's [L], recommend a split, and say what each half ships on its own. A half must not let a
      user draw a box the page can't preview, copy or block.

---

## Rules every frame session follows

**You are the frame cycle only.** Your job is a go/no-go plus a correctly sized, correctly scoped spec
stub.
- You don't write acceptance criteria, failing tests, Implementation Context or any DEC.
- You recommend a DEC's content.

The maintainer will paste this prompt into a fresh CLI session and paste your final message back to
the orchestrator, so your final message must stand on its own. **Write it as plain lists, not
box-drawn tables.**

### Step 0 — get onto current `main`
Run `git fetch origin`, then `git rebase origin/main`. If `git status` shows you are in the
maintainer's main checkout rather than a worktree, stop and say so.

### Read first
1. `/AGENTS.md`: §2 sizing, §8 cycles, §10 backlog, §12, §13 git, §15 (its rules bind every cycle) and
   §16 habit 6 (no CI wait loops).
2. `projects/PROJ-017-geometry-as-recipe-steps/brief.md`.
3. `projects/PROJ-017-geometry-as-recipe-steps/stages/STAGE-060-ddphotos-edit-page-crops-and-straightens.md`:
   your item, every open entry, the `delivers` lines and the Success Criteria.
4. `projects/PROJ-011-surface-reach-and-predictability/HANDOFF.md`, "Traps this wave paid for",
   especially 12–14 and 17–22.
5. DEC-110, DEC-112, DEC-113, DEC-118 and DEC-119.
6. SPEC-161, SPEC-164 and SPEC-165 in `specs/done/`, with their ship reflections.
7. `/guidance/constraints.yaml`.

### What a good frame does here
- **Prototype before you answer.** Use a scratch copy of the edit page, served from your scratchpad and
  driven by your own headless Chrome through `scripts/lib/chrome.mjs`. Never commit it.
- **Size the verification, not just the code** (AGENTS §2): inputs (pointer, touch, keys) × photos
  (W, P, R, square) × interruptions × the blocked state.
- **Scope boundary:** what's in, what's out, and where each out item lives. The test-bed round and the
  README's other rows are their own STAGE-060 entry.
- **Rough build file list** (paths).
- **Questions only the maintainer can answer:** one line each, with your recommendation.

### Temp folders and build dirs
- Before your first harness run, count the system temp folder's `ddphotos-*` folders and their size.
  Don't delete any of them: some belong to other sessions.
- Run every harness command with `TMPDIR` set to a folder in your scratchpad, and confirm the folders
  landed there.
- Use your own `CARGO_TARGET_DIR` in the scratchpad, never shared, and delete it at the end.
- Report both `ddphotos-*` counts and the space you freed.

### Allocate the id
Run `just new-spec "<title>" STAGE-060 PROJ-017`.
- If it gives anything other than SPEC-166, `git mv` the spec and its timeline to SPEC-166, and fix the
  id inside both.
- Then run `just advance-cycle SPEC-166 frame`.

### What to write into the stub
- **Front matter:**
  - `type`, `priority` and `complexity` (your sizing);
  - `value_link`;
  - `references`: DEC-110, DEC-118, DEC-119, SPEC-161, SPEC-164 and SPEC-165;
  - `cycle: frame`.
- **`## Context` and `## Goal`:** what a photo owner can do today, and what they can do when this
  ships.
- **A `## Frame` section directly after `## Goal`.** It holds:
  - the verdict (go, no-go or split);
  - the gap;
  - the live lines;
  - interruptions;
  - the stale Make reply;
  - keys;
  - pointer and touch;
  - the render count;
  - display and orientation;
  - ARIA and docs;
  - rows and mutants;
  - the harness path;
  - sizing and any split;
  - scope in and out;
  - the rough build file list;
  - the open maintainer questions.
- **`### Out of scope (for this spec specifically)`**, filled from your scope boundary.
- Leave Acceptance Criteria, Failing Tests and Implementation Context as template placeholders.
- **The timeline:** mark **frame** `[x]` with a 2–4 line summary. Add `[ ]` lines for design
  (`prompts/SPEC-166-design.md`), build, verify and ship.

### Landing the frame
Frame commits go to `main` directly (AGENTS §13), with no PR.
1. On **go**, run `just advance-cycle SPEC-166 design`. On no-go or split, leave `cycle: frame`.
2. In STAGE-060's backlog, change your item's `- [ ] (not yet written)` marker to
   `- [ ] **SPEC-166** (framed <date>)`.
   - On a split, file the second half as a new `- [ ] (not yet written)` entry right after yours.
   - File any out-of-spec finding as a new `- [ ] (not yet written)` entry in the stage it belongs to,
     or in `guidance/ideas.yaml` if it has no stage (AGENTS §10).
   - Update the `**Count:**` line with greps you've just run, and show them. Today it reads
     `6 resolved (5 shipped specs, 1 folded) / 0 active / 4 pending`. With no split, expect
     `… / 1 active / 3 pending`.
3. Commit with `git commit -s`. **The DCO sign-off is mandatory.** Use the message
   `docs(SPEC-166): frame the crop mode's DOM`, with the trailer
   `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
4. Run `git fetch origin && git rebase origin/main`, then `git push origin HEAD:main`.
   - A "Changes must be made through a pull request" notice can still mean the push landed. Check with
     `git ls-remote origin refs/heads/main`.
   - ⛔ **If a permission check refuses the push, stop and report** (trap 21). Name the commits and the
     command for the maintainer, and don't claim the push happened.
5. Read back what you pushed: `git show --stat HEAD` and the STAGE-060 diff.
   - ⚠ The status tooling shows only the highest-numbered project. If `just status` or `just backlog`
     doesn't show STAGE-060, that's expected; use a grep instead.

### Guardrails
- ⛔ No code, no tests, no DEC, no version bump, no tag, no CHANGELOG edit. Prototypes and probes live
  in the scratchpad and are never committed.
- Don't move or close any other STAGE-060 entry, and don't change STAGE-060's status. Don't touch the
  test bed.
- **Never drive the maintainer's browser.** A headless Chrome you start yourself is fine.
- Never share a `CARGO_TARGET_DIR`. If `git rebase origin/main` conflicts in a file outside PROJ-017,
  stop and report.
- Don't run `decisions-audit`: it takes over 3 minutes (`decisions-audit-quadratic`).
- **Shell traps:**
  - A piped command reports the pipe's exit code, so redirect output and read `$?`.
  - zsh doesn't word-split unquoted parameters.
  - zsh reads `$R:r…` as a modifier, so brace it (`${R}:`).
  - macOS has no `timeout(1)`.
- `rtk` can truncate `grep` and `git log`, so use `/usr/bin/grep` and `/usr/bin/git` for anything you
  count.
- Keep scratch files in your session's scratchpad, never in `~`, `/tmp` or the system temp folder.
- **Budget ~50 exchanges.**

### Measure your own cost
Your transcript is a JSONL under `~/.claude/projects/<slug>/`. `<slug>` is your working directory's
absolute path with every `/`, `.` and `_` replaced by `-`.
- **Find it by content, not recency:**
  `/usr/bin/grep -l "SPEC-166 — FRAME prompt" ~/.claude/projects/<slug>/*.jsonl`.
- ⚠ **Dedup by `.message.id`.** Take the input and both cache counts once per id, and the **MAX**
  `output_tokens`. Include any subagent transcripts under the session's `subagents/` folder.
- **Price** at `.message.model`: Opus $5/$25 per MTok, Sonnet $3/$15. cache_creation is ×1.25 the
  input rate, and cache_read ×0.10.
- Measure at your last turn, **after** the push. Append a `frame` entry to the spec's `cost.sessions`
  in a final small commit.

### Report back (your final message — it is pasted to the orchestrator)
Plain lists only. The first line is `SPEC-166 frame: GO | NO-GO | SPLIT`, then the commit SHA on
`main`. Then, short:
- the gap: what this spec adds, and any rule `recipe.js` is missing;
- the live lines: the measured plan round trip, and your choice with its numbers;
- each interruption, and its outcome;
- the stale Make reply fix, and whether the double-Make idea comes in;
- keys: what you drove, what you couldn't, and your binding;
- pointer and touch: what the headless check can and can't drive;
- the render-count rows;
- display, DPR and orientation;
- ARIA, README wording, and the behaviour sentences;
- the rows planned, with their count and where they live;
- the mutants, which row catches each, and the two you drove red, with their quoted messages;
- the harness path recommendation;
- size and why, scope in and out, and any split;
- the rough build file list;
- maintainer questions, each with your recommendation;
- any out-of-spec findings, and where you filed them;
- the `ddphotos-*` counts before and after, and the space freed;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own
  line.
