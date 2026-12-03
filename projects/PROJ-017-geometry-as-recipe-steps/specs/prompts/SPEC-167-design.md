# SPEC-167 — DESIGN prompt: crop on the page, the crop box

Cycle: **design**. Start a fresh CLI session in its own worktree, on **Opus**:

```
just wt docs/spec-167-design -- --model opus
```

Your spec is `projects/PROJ-017-geometry-as-recipe-steps/specs/SPEC-167-crop-on-the-page-the-crop-box.md`, at
`cycle: design`. Read its `## Frame` in full, ending with "Maintainer rulings (2026-12-02)".

The frame did more than most. It prototyped the box on a scratch copy of the page, and drove:
- 10 of the 29 page rows;
- 10 of the 15 mutants, through `DDPHOTOS_EDIT_DIR`.

Your job is to turn that into a spec a separate Sonnet build can follow from the text alone:
- every row's steps and literal expectations;
- every mutant driven, with its red set pasted from the run;
- the DOM, CSS and wiring named exactly;
- DEC-120's new rule 4.

The rows and mutants the frame planned but didn't drive are where the risk is. Drive every one.

The maintainer pastes this prompt into a fresh session, then pastes your final message back to the
orchestrator. That message must make sense on its own. **Write it as plain lists, not box-drawn
tables.**

## Rulings (settled — do not re-open)
1. **One spec at [M].** No split.
2. **DEC-120 rule 4** is settled as the generation check in `makeCopy`, moved above `showFit(edit)`
   (row H22).
   - Live plans in crop mode get no check of their own: there is one worker, and it replies in order.
   - It is an **amendment to DEC-120's rule 4**, not a new DEC. You write the new wording into the
     spec; the build edits DEC-120's file.
   - The frame suggested this wording. Use it or improve it, and say which: "A plan reply is drawn
     only for the form it was asked for: `makeCopy` checks the generation before it draws its plan.
     The live plans in crop mode need no check of their own, because the one worker replies in order
     and each later state sends a later plan."
3. **Escape has no binding.**
4. **The key step is 1 and 10 copy pixels.** An arrow moves the box by 1, and Shift+arrow by 10. On
   the focused bottom-right corner, the arrows resize by the same steps.
5. **H23 is taken.** It is H22's case with a format change in place of the second position change.

Carried from SPEC-166's rulings (2026-11-28), and still settled:
- **Keys:** the bottom-right corner is focusable on its own. There is no Alt binding and no Ctrl
  binding.
- **`pointercancel`** is `drag-end`: the box keeps its last move.
- **Crop is disabled while a copy encodes.**

And from earlier specs:
- **The recipe model** (DEC-118):
  - `MIN_CROP = 64`;
  - `cropReducer`'s state and actions;
  - an untouched preset emits `aspect` plus the orientation key, and a dragged box emits a box.
- **SPEC-164's rulings:**
  - presets follow the photo's orientation;
  - crop mode updates only the size line;
  - dragging renders nothing, and Done schedules one finished preview.
- **DEC-119:** the page never makes an unmarked copy on its own.

## Your calls
1. **The DOM and CSS, exactly.**
   - Give every element the frame lists (about 25) with its id, class, attributes and ARIA, and
     where it sits in `index.html`.
   - Give the CSS:
     - `.frame.cropping` with radius 0;
     - the box's inset-shadow edge;
     - the handles inside the box;
     - the visually-hidden class.
   - **Size the handles for a thin box.** On T, the box is 27 CSS px wide, and 24 px corners plus
     12 px side handles cover almost all of it.
     - Choose a rule, for example `min(24px, 33%)`, and say what it gives on T and on W.
     - Drive a move and a corner resize on T with it.
     - Say what a user can still grab on the thinnest box `MIN_CROP` allows at the smallest display
       size the page supports.
2. **The wiring in `edit.js`.**
   - For each function the frame names, give its name, what it reads and writes, and every caller:
     the crop state, `cropDispatch`, `drawCrop`, `planLive`, enter, Done and the listeners.
   - Say where the base image's blob URL is made (once, at load), and when it's revoked.
   - Give `readEdit`'s change: it sends the crop state's crop.
   - Give every change to `syncMake`. The frame has it gain `|| cropMode` and set Crop's `disabled`
     from `making`. Say whether Crop's own `disabled` belongs in `syncMake` or in a sibling, and keep
     a single writer per button. AC6 of SPEC-166 pins that `syncMake` is Make's only writer.
   - Give the form `input` branch in crop mode: it bumps the generation and plans live, with no
     preview.
   - Give the order of operations in `makeCopy` after the H22 fix, line by line.
   - Say what `makeCopy` does in crop mode. The frame suggests it returns at once, as a guard like
     `if (making)`.
3. **Every transition, with Make and Crop's state.** Use the frame's seven transitions, and add any
   you find. For each, say what Make, Crop, the size line, `#make-blocked`, `#result`, `#error` and
   the render count show, and which row pins it.
4. **DEC-120's new rule 4**, worded as an amendment. Say whether `affected_scope` changes: B adds
   `index.html` and `edit.css`.
5. **The README.** Use the frame's three texts (the Crop row, the reworded limit and the Preview
   row) or correct them. Check each against what the build will do.

## Things in the frame to check before you build on them
Each one is only a claim until you drive it (AGENTS §15; HANDOFF traps 13 and 17).
1. **C4, C5 and C6** were planned, not driven:
   - a make reply after Done;
   - form input in crop mode;
   - Enter in a text field in crop mode.

   Drive each. For C6, the frame cites the HTML rule that implicit submission does nothing when the
   form's default button is disabled. Show it on this page, and with `makeCopy`'s crop-mode guard
   removed.
2. **M5, Done not clearing the pointer state.** The frame thinks a DOM-only M5 is equivalent, now that
   the reducer's `done` clears the drag. Drive both forms:
   - the DOM gesture kept;
   - the reducer's `done` also mutated.

   Keep D5 only if one of them goes red. If neither does, record M5 as equivalent, with the runs.
3. **M10 and D6.** D6 stayed green under M10, because the box reaches the clamp while the pointer is
   still over it. Rewrite D6 so the press starts within a few CSS px of the box's leading edge, and
   the pointer leaves the box before the clamp. Drive M10 red on the new D6.
4. **M18, no generation bump on a crop change,** was reasoned equivalent: a copy can't be in flight
   across a crop change. Try to drive it red. If you can't, record it as equivalent, with the reason
   and the run.
5. **The format-change case (H23).** The STAGE-060 entry says a stale block from a format change can
   stay "until the next input". The frame didn't drive that, and argued that a format change doesn't
   change the fit. Drive H23 on today's order (M15), and on the fix, and quote both.
6. **`#make-blocked`'s announcements.** In crop mode, it announces when a drag crosses into or out of
   "no size fits". Confirm it updates only on a change, not on every move. Count its mutations over a
   drag that crosses once.
7. **P and S on the fake site.** The frame found that `buildSite` serves only W, R and T. Say how P
   and S are added as photos 4 and 5, and confirm no existing row's index or literal moves.
8. **The DPR row (D7).** The frame drove DPR 2 once. Say how the page check sets it: CDP
   `Emulation.setDeviceMetricsOverride` with `deviceScaleFactor`. Confirm the row reads a new document
   (trap 22).
9. **The mutants planned but not named:**
   - key-move and key-resize swapped;
   - the Shift step ignored;
   - Swap's `disabled` inverted;
   - `aria-pressed` never set.

   Number them, drive each, and paste the red sets.

## Tests: each one must be able to fail
- **The rows.** Give all 31 page rows (the frame's 29, plus H23 and anything you add) in
  `tests/ddphotos_page.mjs`. For each, give:
  - its steps;
  - the document check (trap 22: `location.href`, the render counter's `LOADED`, and the photo's
    size);
  - its literal expectations, from hand arithmetic or native geometry you show, never from
    `recipe.js` or `edit.js` (trap 19);
  - its failure message.

  Write the square and every orientation-sensitive row in both orders (trap 20).
- **The mutation table.** Drive every mutant yourself, through `DDPHOTOS_EDIT_DIR`, on a scratch
  copy of your prototype.
  - Each row quotes its exact edit, and lists every test expected red. **Paste each red row's failure
    message from the run, never from what you expect** (traps 12 and 13). Both of the last two specs
    had a cell that didn't match the run.
  - List the green tests.
  - Check that each mutant applied (byte count or diff) before you read its run.
  - Mark any row you couldn't run as "not driven", and say why.
- **Every fails-closed AC has a row that drives the closed path.** In this spec those are at least:
  - Make disabled in crop mode;
  - Crop disabled while making;
  - a stale plan never drawn;
  - a blocked box on Done showing the published photo.
- **Every "never" names its in-flight operations:** a preview, a plan and a Make. "A drag renders
  nothing" and "a plan for a form no longer on screen is never drawn" each need a row for each
  operation that can be in flight.
- **The behaviour sentences.** The frame lists six, each with its exit-path rows. Confirm each path
  has a row, or add one.
- **Trap 22:** every new page row proves which document it is reading, and the whole check runs once
  against a server that delays the HTML body by 1,500 ms.
- **Nothing else changes.** Say what pins it:
  - H1–H21, and the parity summary line (unchanged at 173 crop-mode rows);
  - N1–N5;
  - the demo smoke;
  - an empty diff for `recipe.js`, `worker.js`, Rust, CI and the `justfile`.

## Temp folders (set up before the first harness run)
- Before the first run, count the system temp folder's `ddphotos-*` folders and their size. Delete
  none of them: some belong to other sessions.
- Run every harness and headless command with `TMPDIR` set to a folder in your scratchpad, and
  confirm after the first run that the folders landed there. Point Chrome's `--user-data-dir` at the
  scratchpad too.
- Never run the harness while you're editing files it reads.
- Empty the folder after you've read each red run, with `rm -rf "${SCR:?}"/tmp/*`.
- At the end, count again and report both counts.
- Write the build's temp-folder instructions into Implementation Context.

## Rules every design session follows

**You are the design cycle only.** You write the Acceptance Criteria, the Failing Tests and the
Implementation Context. You don't write the code. A separate build session then works from your text
alone, and a separate verify session checks it, so everything the builder needs must be in the spec
(AGENTS §15).

### Step 0 — get onto current `main`
1. Run `git fetch origin`, then `git rebase origin/main`.
2. If `git status` shows you're in the maintainer's main checkout and not a worktree, stop and say
   so.
3. Build the overlap map with `gh pr list --state open --json number,files` and `git branch -r`. PR
   #237 is parked: list it, and don't touch it.

### Read first
1. `/AGENTS.md`: §2 sizing, §8 cycles, §10 cross-refs, §12 tests, §13 git, §15 and §16 habit 6.
2. `projects/PROJ-011-surface-reach-and-predictability/HANDOFF.md`: "Traps this wave paid for",
   especially 12–14, 17 and 19–22.
3. `projects/PROJ-017-geometry-as-recipe-steps/stages/STAGE-060-ddphotos-edit-page-crops-and-straightens.md`:
   your entry.
4. `/guidance/constraints.yaml`, then DEC-110, DEC-112, DEC-118, DEC-119 and DEC-120.
5. In `specs/done/`:
   - SPEC-164: the reducer, the page check and its punch lists;
   - SPEC-165: the blocked state;
   - SPEC-166: the Frame's (B) sections, the Design, the mutation table and both reflections.
6. The page code in full: `integrations/ddphotos/edit/recipe.js`, `edit.js`, `worker.js`,
   `index.html` and `edit.css`. Then `tests/ddphotos_page.mjs`, `tests/ddphotos_parity.mjs`,
   `scripts/lib/chrome.mjs`, `scripts/serve.mjs`, and CI's `ddphotos-parity` job.

### How to design well here
- **Read the code before writing the spec**, and cite `file:line`.
- **Drive before you write.** Use a headless Chrome you start yourself, and give every measurement a
  negative control.
- **Count the nouns in every AC against the Failing Tests list.**
- Expected values come from literals or hand arithmetic you show, never from the code under test.
- No version bump.

### Ids
Don't run `just new-spec`. Fill in Inputs, Outputs, Acceptance Criteria, Failing Tests and
Implementation Context, and keep `## Frame`. If the frame is wrong somewhere, say so in a short
`### Design corrections to the frame` subsection at the top of `## Design`, and in your report. New
row and mutant ids must be unused in both harnesses: the frame renamed B1 to NF1 for that reason.

### Landing the design
Design commits go straight to `main` (AGENTS §13), with no PR.
1. Run `just advance-cycle SPEC-167 build`.
2. Set `agents.implementer` to the model you recommend for the build. The orchestrator's default is
   `claude-sonnet-5-5`. If you think this DOM work needs Opus, say why.
3. In STAGE-060's backlog, change SPEC-167's marker from `(framed 2026-12-02)` to `(designed <date>)`.
   Touch no other entry.
4. In the timeline, mark design `[x]` with a 2–4 line summary, and put `prompts/SPEC-167-build.md`
   on the build line.
5. Commit with `git commit -s`. **The DCO sign-off is mandatory.** Use the message
   `docs(SPEC-167): design the crop box`, with the trailer
   `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
6. **Push in separate tool calls.** Never chain the commit, the rebase and the push into one command,
   and never pipe a push through `tail` or `head`. SPEC-166's design push was refused by the
   permission check for a chained call.
   1. Run `git fetch origin`, then `git rebase origin/main`.
   2. Run `git push origin HEAD:main` on its own, with nothing before or after it. On a reject for
      being behind, repeat step 1 and then this step.
   3. A "Changes must be made through a pull request" notice can still mean the push landed. Check
      with `git ls-remote origin refs/heads/main`.
   4. ⛔ **If a permission check refuses the push, stop and report it** (trap 21). Name the commits,
      and give the maintainer the exact command to run. Don't retry it in another form.
7. Read the commit back with `git show --stat HEAD`.

### Guardrails
- ⛔ **What you may change:** the spec, the timeline and the stage file. Nothing else.
  - No code changes, no DEC edit (the build amends DEC-120), and no pushed probe branch.
  - No version bump, no tag, and no CHANGELOG edit.
  - Never edit PROJ-011's files.
- **Never drive the maintainer's browser.** A headless Chrome you start yourself, with its profile in
  your scratchpad, is fine.
- Don't run `decisions-audit`: it takes over 3 minutes (`decisions-audit-quadratic`).
- **Shell traps:**
  - A piped command reports the pipe's exit code, so redirect output and read `$?`.
  - zsh doesn't word-split unquoted parameters. Check that every mutant really applied (byte count or
    diff) before you read its run.
  - `${R}:` needs braces.
  - macOS has no `timeout(1)`.
  - Use `/usr/bin/grep`, `/bin/ls` and `/usr/bin/git` for anything you count.
- **Scratch space:**
  - Never share a `CARGO_TARGET_DIR` with another session. The frame copied the slim package from
    SPEC-166's build worktree instead of building; say where yours came from, and confirm it was
    built after the last Rust change (`5ac1834f`).
  - Before you finish, remove the prototype, any target dirs and Chrome's profiles. Measure them
    first, and say how much space that freed.
- **Budget ~80 exchanges.** This design has more rows than SPEC-166's.

### Measure your own cost
Your transcript is a JSONL under `~/.claude/projects/<slug>/`. `<slug>` is your working directory's
absolute path with every `/`, `.` and `_` replaced by `-`.
- **Find it by its content, not by which file is newest:**
  `/usr/bin/grep -l "SPEC-167 — DESIGN prompt" ~/.claude/projects/<slug>/*.jsonl`. If your first
  message holds only this prompt's path, grep for `SPEC-167-design.md` instead.
- **Dedup by `.message.id`.** Take the input count and both cache counts once per id, and the **MAX**
  `output_tokens`. Include any `subagents/` transcripts.
- **Price** at the model in `.message.model`: Opus is $5/$25 per MTok and Sonnet $3/$15.
  cache_creation costs ×1.25 the input rate, and cache_read ×0.10.
- **Measure at your last turn, after the push.** Append a `design` entry to `cost.sessions`, commit
  it as a final small commit, and push it the same way.

### Report back (your final message — it is pasted to the orchestrator)
Plain lists only. First line: `SPEC-167 design: DONE | BLOCKED`, then the commit SHA on `main` (or
"not pushed" and why). Then, briefly:
- each of the nine frame checks, with what you drove: C4–C6, M5, D6 under M10, M18, and H23 first;
- any correction to the frame;
- the DOM and CSS, with the handle-size rule and what it gives on T and W;
- the wiring: each function, `syncMake`'s changes, and `makeCopy`'s new order;
- every transition, with Make and Crop's state and its row;
- DEC-120's new rule 4, and any `affected_scope` change;
- the README texts;
- the AC list, one line each;
- the rows by family, with counts and how you derived them;
- the mutation table: each row with its quoted edit, its red tests with failure messages pasted from
  the run, its green tests, and whether it was driven;
- what pins "nothing else changes";
- the overlap map, from the PRs' file lists;
- the implementer you recommend, and why;
- anything the build prompt must carry (checkpoints, CI legs, Chrome, the temp-folder rules);
- any question for the maintainer, with your recommendation;
- any push that was refused, with its exact command;
- the system temp folder's `ddphotos-*` counts before and after, and the space freed;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own
  line.
