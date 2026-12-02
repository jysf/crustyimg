# SPEC-167 — FRAME prompt: crop on the page, the crop box

Cycle: **frame**. Fresh CLI session, own worktree, **Opus**:

```
just wt docs/spec-167-frame -- --model opus
```

**Reserved: SPEC-167.** The highest spec id on `main` is SPEC-166. Before you allocate, confirm
SPEC-167 is unused:

```
for b in $(git for-each-ref --format='%(refname)' refs/heads refs/remotes); do /usr/bin/git grep -l 'SPEC-167' "$b" -- . ; done
```

The expected hits are:
- this prompt;
- STAGE-060's reservation line;
- `prompts/SPEC-166-frame.md`, which names the id only as an example.

If a spec file or another reservation uses SPEC-167, stop and report, and don't pick another number.
- ⚠ `just new-spec` skips any id named in prose, so it may offer SPEC-168 or later. Take SPEC-167
  anyway (see "Allocate the id").
- If you recommend a DEC, it takes the next free id, which is DEC-121 on `main` today. Recommend its
  content; don't write it.

Your item is the STAGE-060 Spec Backlog entry "**Crop on the page: the crop box.**" (B). Read it in
full, including its two "Found at SPEC-166's verify" sentences. Touch no other item except as this
prompt says.

## Why this frame is different
**Most of B is already framed.** SPEC-166's frame framed the whole crop DOM, then split it:
- SPEC-166 (A) shipped the half that draws no box:
  - the stale Make reply and the double Make;
  - the reducer rule "an action that changes the crop ends the drag";
  - the harness override `DDPHOTOS_EDIT_DIR`;
  - DEC-120.
- B is everything a person touches: the Crop button, the box, presets, Swap, Reset, Done, pointer,
  touch and keys, ARIA, the live lines and the README.

SPEC-166's `## Frame` (now in `specs/done/`) already holds B's analysis:
- the live lines;
- the interruptions;
- keys, pointer and touch;
- the render count;
- display and orientation;
- ARIA;
- rows D1–D5, D2b, T1–T4, K1–K4, O1–O3, E1, B1 and A1;
- mutants M1–M5 and M9–M13.

**Your job isn't to redo that.** It's to:
1. check it still holds on today's `main`, which SPEC-166 changed;
2. re-drive what it left undriven or drove on a prototype only;
3. fold in the maintainer's rulings and verify's two findings;
4. size B honestly. It was [M] at SPEC-166's frame, before anyone counted its rows.

Every claim in SPEC-166's frame is a claim until you've checked it (AGENTS §15, HANDOFF traps 13 and
17).

## Settled; don't re-open
- **The recipe model** (SPEC-161, SPEC-164, DEC-118):
  - crop goes after `auto-orient` and before `resize`;
  - an untouched preset emits `aspect` plus the orientation key, and a dragged box emits a box;
  - `MIN_CROP = 64`;
  - `cropReducer`'s `{ crop, preset, drag }` state and its actions.
- **SPEC-164's rulings:**
  - presets follow the photo's orientation, and Swap pressed twice stays explicit;
  - crop mode updates only the size line;
  - dragging renders nothing, and Done schedules one finished preview.
- **SPEC-165's ruling and DEC-119:** when no watermark size fits, Make is blocked, with a sentence
  naming the fixes. The page never makes an unmarked copy on its own.
- **SPEC-166's rulings (2026-11-28), and DEC-120:**
  - **Keys:** the arrows move the box, and Shift+arrow moves it 10 px. The bottom-right corner is
    focusable on its own, and the arrows on it resize. There is no Alt binding and no Ctrl binding.
  - **`pointercancel`** is `drag-end`: the box keeps its last move. There is no new reducer action.
  - **Crop is disabled while a copy encodes,** until the copy is made.
  - **DEC-120's rules hold.** Rule 1's generation is bumped by every crop change and by Done, as
    well as by form input. Rule 2's `syncMake` gains "and the page isn't in crop mode". Rule 4, the
    latest-plan check, is B's to settle.
- **Parity** (DEC-110): the page's numbers are checked against native `apply` with literals (HANDOFF
  trap 19), never against the page's own code.
- **The page is a static add-on** on the slim wasm (`pkg-slim`). It gets no save flow, no ddphotos code
  change, and no flip, pad or trim. Straighten is its own STAGE-060 entry.
- **Never the maintainer's browser.** Every browser check runs headless, through
  `tests/ddphotos_page.mjs` and `scripts/lib/chrome.mjs`. A check on a real phone or a real Windows
  machine is a checklist for the maintainer, never a build criterion.

## What already exists (read it; don't assume)
- **`integrations/ddphotos/edit/recipe.js`.** Read:
  - SPEC-164's functions: `toCopyDelta`, `moveBox`, `resizeBox`, `MIN_CROP`, `cropReducer` and
    `sizeLine`;
  - `presetCrop`, `swapCrop`, `cropBox`;
  - `planEdit`;
  - SPEC-166's `endDrag`.
- **`integrations/ddphotos/edit/edit.js`, `worker.js` and `index.html`,** as SPEC-166 left them.
  Trace:
  - `syncMake`, `blocked`, `making` and `formGeneration`;
  - `makeCopy` with its guard, its two checks and its `finally`;
  - `showFit`, `readEdit`, `schedulePreview` and `runPreview`;
  - the worker's `load`, `plan`, `preview` and `make`;
  - where the oriented base image (`meta.bytes`) lives.
- **`tests/ddphotos_page.mjs`.**
  - Rows H1–H21 and their helpers: `openW`, `afterPost`, `WATCH`, `settle` and `dropped`.
  - The `DDPHOTOS_EDIT_DIR` override.
  - What `scripts/lib/chrome.mjs` can send.
- **`tests/ddphotos_parity.mjs`:** `MODE_ROWS` (173) and the override.
- **SPEC-166 in `specs/done/`.** Read in full:
  - `## Frame`, especially every section marked (B): the live lines, interruptions, keys, pointer
    and touch, the render count, display and orientation, ARIA and docs, and rows and mutants;
  - "Maintainer rulings (2026-11-28)";
  - the Design's corrections;
  - DEC-120's content;
  - Build Completion;
  - `## Reflection (Ship)`.
- **SPEC-161, SPEC-164 and SPEC-165 in `specs/done/`,** for the interaction SPEC-161's frame
  describes, SPEC-164's mutation table, and SPEC-165's blocked state.

## Questions this frame must answer
1. **What changed under B since SPEC-166's frame.**
   - Diff `edit.js`, `recipe.js` and both harnesses against SPEC-166's frame commit `2cf5af99`.
   - For each section of SPEC-166's frame marked (B), say whether it still holds on today's code. If
     it doesn't, say what changed and what B now does instead.
   - Confirm every row id and mutant id SPEC-166's frame planned for B is still free, now that A has
     used H12–H21, X32–X35, M6a–M8b and M14. Renumber any clash.
2. **The two verify findings.**
   - **The stale "blocked" plan.** In `makeCopy`, the `edit.blocked` return comes before the
     generation check. A stale plan that says blocked draws the old form's block, with no note, until
     the next preview plan replaces it.
     - Drive it on today's page, then recommend the fix.
     - Say how it relates to DEC-120 rule 4's latest-plan check, which is B's to settle. SPEC-166's
       frame thought M13 might be vacuous. Is it, now that this path exists?
     - Name the row that drives it.
   - **H14's time on a pass.** This one is optional: say whether B takes it. It's a one-line harness
     change.
3. **The live lines during a drag.**
   - SPEC-166's frame measured one plan's round trip at 0.4 ms median, and 674 ms when it was queued
     behind an encode.
   - It chose option (a), a plan on every move. Crop is disabled while a copy encodes, so the queued
     case can't occur inside crop mode.
   - Re-measure the round trip on today's page, and confirm or revise the choice with numbers.
   - Say what happens when the box being dragged becomes one where no size fits: what the user sees
     during the drag, and after Done. SPEC-166's frame didn't drive this; its prototype planned with
     the watermark off. Drive it on T, the thin photo.
4. **Keys, as ruled.**
   - Drive the arrows, Shift+arrow, and the focusable bottom-right corner in headless Chrome.
   - Say what each maps to in `cropReducer` (`key-move` and `key-resize` with what deltas), and
     whether the 10 px step is in copy pixels or CSS pixels.
   - Say how focus moves between the box, the corner and the buttons, and what Escape does, if
     anything.
   - Name each key row.
5. **Pointer and touch.**
   - SPEC-166's frame drove a mouse drag, a touch drag and `touchCancel` on a prototype. Re-drive
     one of each through `scripts/lib/chrome.mjs` against a scratch copy of today's page with the box
     added.
   - Confirm the handle hit-area finding: a corner on the image's edge wasn't hit in the prototype.
     Recommend the fix.
   - Say what the headless check can't see.
6. **Crop mode and Make.**
   - With DEC-120 rule 2's crop-mode term, `syncMake` disables Make in crop mode.
   - Crop is disabled while a copy encodes.
   - List every transition: into crop mode, out of it by Done, while blocked, while making, and with a
     make reply landing after Done. Say what Make and Crop show in each.
   - Name the rows.
7. **The render count, display and orientation.** SPEC-166's frame planned these rows. Confirm them
   against today's page:
   - the counts before, during and after a drag and Done, on W, P and R;
   - the CSS-to-copy ratio at a non-1 DPR, driven once;
   - R in oriented space.
8. **ARIA and docs.**
   - Confirm or revise SPEC-166's ARIA list and live-region sentences against the ruled keys.
   - Give the README's Crop row and the reworded "No crop …" limit.
   - List each behaviour sentence the build must drive on every exit path it names (AGENTS §15).
9. **Rows and mutants.**
   - Give the full plan: page rows and any Node rows, with the count and where they live.
   - Include the mutants SPEC-166's frame planned for B (M1–M5 and M9–M13), renumbered if they
     clash, and any your answers create.
   - For each mutant, say which row catches it and with what failure message.
   - Drive at least two red through `DDPHOTOS_EDIT_DIR` on a scratch copy, and paste the messages
     from the run (traps 12, 13 and 19–22).
   - SPEC-165's and SPEC-166's ships both proposed that a mutation cell's reds be pasted from the
     run.
10. **Size.** Count the DOM, the listeners, the transitions, the rows and the mutants.
    - If it's [L], recommend a split, and say what each half ships on its own.
    - A half must not let a user draw a box the page can't preview, copy or block.
    - A half with no visible box (as A was) is fine only if it stands on its own.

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
5. DEC-110, DEC-112, DEC-118, DEC-119 and DEC-120.
6. SPEC-161, SPEC-164, SPEC-165 and SPEC-166 in `specs/done/`, with their ship reflections.
7. `/guidance/constraints.yaml`.

### What a good frame does here
- **Prototype before you answer.** Use a scratch copy of the edit page, served from your scratchpad,
  driven by your own headless Chrome through `scripts/lib/chrome.mjs`, and checked through
  `DDPHOTOS_EDIT_DIR`. Never edit the working files, and never commit the prototype.
- **Size the verification, not just the code** (AGENTS §2): inputs (pointer, touch, keys) × photos
  (W, P, R, S, T) × interruptions × the blocked state × a copy being made.
- **Scope boundary:** what's in, what's out, and where each out item lives. The test-bed round and the
  README's other rows are their own STAGE-060 entry, and so is Straighten.
- **Rough build file list** (paths).
- **Questions only the maintainer can answer:** one line each, with your recommendation. The rulings
  above are settled; don't ask them again.

### Temp folders and build dirs
- Before your first harness run, count the system temp folder's `ddphotos-*` folders and their size.
  Don't delete any of them: some belong to other sessions.
- Run every harness command with `TMPDIR` set to a folder in your scratchpad, and confirm the folders
  landed there. Empty it with `rm -rf "${SCR:?}"/tmp/*` after you've read each red run.
- Use your own `CARGO_TARGET_DIR` in the scratchpad, never shared, and delete it at the end.
- Report both `ddphotos-*` counts and the space you freed.

### Allocate the id
Run `just new-spec "<title>" STAGE-060 PROJ-017`.
- If it gives anything other than SPEC-167, `git mv` the spec and its timeline to SPEC-167, and fix the
  id inside both.
- Then run `just advance-cycle SPEC-167 frame`.

### What to write into the stub
- **Front matter:**
  - `type`, `priority` and `complexity` (your sizing);
  - `value_link`;
  - `references`: DEC-110, DEC-118, DEC-119, DEC-120, SPEC-161, SPEC-164, SPEC-165 and SPEC-166;
  - `cycle: frame`.
- **`## Context` and `## Goal`:** what a photo owner can do today, and what they can do when this
  ships.
- **A `## Frame` section directly after `## Goal`.** It holds:
  - the verdict (go, no-go or split);
  - what changed since SPEC-166's frame;
  - the two verify findings;
  - the live lines;
  - keys;
  - pointer and touch;
  - crop mode and Make;
  - the render count, display and orientation;
  - ARIA and docs;
  - rows and mutants;
  - sizing and any split;
  - scope in and out;
  - the rough build file list;
  - the open maintainer questions.

  Where a section of SPEC-166's frame still holds unchanged, cite it by name rather than copying it.
- **`### Out of scope (for this spec specifically)`**, filled from your scope boundary.
- Leave Acceptance Criteria, Failing Tests and Implementation Context as template placeholders.
- **The timeline:** mark **frame** `[x]` with a 2–4 line summary. Add `[ ]` lines for design
  (`prompts/SPEC-167-design.md`), build, verify and ship.

### Landing the frame
Frame commits go to `main` directly (AGENTS §13), with no PR.
1. On **go**, run `just advance-cycle SPEC-167 design`. On no-go or split, leave `cycle: frame`.
2. In STAGE-060's backlog, change your item's `- [ ] (not yet written)` marker to
   `- [ ] **SPEC-167** (framed <date>)`.
   - On a split, file the second half as a new `- [ ] (not yet written)` entry right after yours.
   - File any out-of-spec finding as a new `- [ ] (not yet written)` entry in the stage it belongs to,
     or in `guidance/ideas.yaml` if it has no stage (AGENTS §10).
   - Update the `**Count:**` line with greps you've just run, and show them. Today it reads
     `7 resolved (6 shipped specs, 1 folded) / 0 active / 4 pending`. With no split, expect
     `7 resolved (6 shipped specs, 1 folded) / 1 active / 3 pending`.
3. Commit with `git commit -s`. **The DCO sign-off is mandatory.** Use the message
   `docs(SPEC-167): frame the crop box`, with the trailer
   `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
4. **Push in separate tool calls.** Never chain the commit, the rebase and the push into one command,
   and never pipe a push through `tail` or `head`. SPEC-166's design was refused by the permission
   check for a chained call.
   1. Run `git fetch origin`, then `git rebase origin/main`.
   2. Run `git push origin HEAD:main` on its own, with nothing before or after it. On a reject for
      being behind, repeat step 1 and then this step.
   3. A "Changes must be made through a pull request" notice can still mean the push landed. Check
      with `git ls-remote origin refs/heads/main`.
   4. ⛔ **If a permission check refuses the push, stop and report** (trap 21). Name the commits and
      the command for the maintainer. Don't retry it in another form, and don't claim the push
      happened.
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
  `/usr/bin/grep -l "SPEC-167 — FRAME prompt" ~/.claude/projects/<slug>/*.jsonl`. If your first
  message holds only this prompt's path, grep for `SPEC-167-frame.md` instead.
- ⚠ **Dedup by `.message.id`.** Take the input and both cache counts once per id, and the **MAX**
  `output_tokens`. Include any subagent transcripts under the session's `subagents/` folder.
- **Price** at `.message.model`: Opus $5/$25 per MTok, Sonnet $3/$15. cache_creation is ×1.25 the
  input rate, and cache_read ×0.10.
- Measure at your last turn, **after** the push. Append a `frame` entry to the spec's `cost.sessions`
  in a final small commit, pushed the same way.

### Report back (your final message — it is pasted to the orchestrator)
Plain lists only. The first line is `SPEC-167 frame: GO | NO-GO | SPLIT`, then the commit SHA on
`main`. Then, short:
- what changed since SPEC-166's frame, and which of its (B) sections still hold;
- the stale "blocked" plan: driven or not, the fix, M13's verdict, and the row;
- whether B takes H14's printed time;
- the live lines: the re-measured round trip, the choice, and the blocked-during-drag behaviour on T;
- keys: what you drove, the deltas, focus order, and the rows;
- pointer and touch: what you re-drove, the hit-area fix, and what the check can't see;
- crop mode and Make: each transition and its rows;
- the render count, DPR and orientation rows;
- ARIA, README wording, and the behaviour sentences;
- the rows planned, with their count and where they live;
- the mutants, which row catches each, and the two you drove red, with their pasted messages;
- size and why, scope in and out, and any split;
- the rough build file list;
- maintainer questions, each with your recommendation;
- any out-of-spec findings, and where you filed them;
- the `ddphotos-*` counts before and after, and the space freed;
- any push that was refused, with its exact command;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own
  line.
