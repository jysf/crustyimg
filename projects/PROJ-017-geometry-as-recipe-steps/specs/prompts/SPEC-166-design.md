# SPEC-166 — DESIGN prompt: the stale Make, the double Make and the stale drag

Cycle: **design**. Start a fresh CLI session in its own worktree, on **Opus**:

```
just wt docs/spec-166-design -- --model opus
```

Your spec is
`projects/PROJ-017-geometry-as-recipe-steps/specs/SPEC-166-crop-on-the-page-the-stale-make-the-double-make-and-the-stale-drag.md`,
at `cycle: design`. Read its `## Frame` in full, ending with "Maintainer rulings (2026-11-28)".

**This spec is half A of a split.** It draws no box. The Frame covers both halves so their designs
agree, and marks each item (A) or (B). Design only the (A) items. Read the (B) items so nothing you
design contradicts them, but write no AC, row or mutant for B.

The maintainer pastes this prompt into a fresh session, then pastes your final message back to the
orchestrator. That message must make sense on its own. **Write it as plain lists, not box-drawn
tables.**

## Rulings (settled — do not re-open)
1. **Split.** A (this spec, [S]) covers four things:
   - the stale Make reply;
   - the double Make;
   - the reducer rule "an action that changes the crop ends the drag";
   - `DDPHOTOS_EDIT_DIR`.

   B, the crop box, is the next STAGE-060 entry.
2. **Keys (B):** arrows move the box, and Shift+arrow moves it 10 px. A focusable bottom-right corner
   resizes with arrows. There is no Alt binding. Nothing in A changes for this. Confirm that the
   reducer's `key-move` and `key-resize` actions already serve it.
3. **`pointercancel` (B)** is `drag-end`. No new reducer action.
4. **A dropped Make (A)** shows the note "The form changed while the copy was being made. Make it
   again."
5. **Crop is disabled while a copy encodes (B).** A's single "Make enabled" function must leave room
   for B's "and not in crop mode" condition, and for B's Crop button reading the same `making` flag.

DEC-120 holds the frame's recommended content. You write its content into the spec, and the build
writes the file.

## Your calls
1. **The form generation.**
   - Say where it lives, and every place that bumps it, with `file:line`. In A, that is every form
     input. Say whether a change of photo bumps it too.
   - Say what `makeCopy` captures and when: before it plans, or before it sends `make`.
   - Say what happens to `#result`, `#error`, the busy state and the Make button when a reply is
     dropped.
   - Say where the note shows: its element, its `role`, and whether it is cleared by the next input or
     the next Make.
2. **The single "Make enabled" function.**
   - Give its name and its inputs: blocked, `making`, and a slot for B's crop mode.
   - List every place that sets `make.disabled` today, with `file:line`, and confirm each becomes a
     call to this function.
   - Set `making` before the `make` message is sent, and clear it in `finally`. Drive the case where
     the worker errors mid-make, and show that Make comes back.
3. **The reducer rule.**
   - `swap`, `key-move` and `key-resize` set `drag: null` when they return a new state.
   - Say what a key with nothing to move does mid-drag. Under SPEC-164's contract it returns the same
     object, so the drag stays. Confirm that's right, or say why not.
   - Give the 16 Node rows with literal expected states: 12 rows of change mid-drag then a move, and
     4 rows of no-op mid-drag. Take the literals from native geometry or hand arithmetic you show,
     never from `recipe.js` (trap 19). Write the square in both orders (trap 20).
4. **The override.**
   - `DDPHOTOS_EDIT_DIR` in `tests/ddphotos_parity.mjs` and `tests/ddphotos_page.mjs`.
   - Give the exact first line and summary-line text when it is set.
   - Give the exit code and message for a path that lacks `edit.js` or `recipe.js`.
   - Say whether CI ever sets it. It mustn't.
   - **Its proof is the point of it.** Drive one of this spec's mutants through the override, against
     a scratch copy:
     1. show it red;
     2. show the working tree's `git status` clean throughout;
     3. show the same run without the override green.
5. **DEC-120's content.**
   - Write it from the frame's recommendation.
   - Scope the plan-reply clause to B, or drop it here if B owns it: the frame says M13 is probably
     vacuous.
   - Give `affected_scope` in block-list form.
6. **CHANGELOG.** Check whether `CHANGELOG.md` lists edit-page changes, for example from
   SPEC-161–165. Say whether the build adds a line. If it doesn't, drop it from Outputs.

## Things in the frame to check before you build on them
Each one is only a claim until you drive it (AGENTS §15; HANDOFF traps 13 and 17).
1. **The stale reply on today's `main`.**
   - Re-drive H12 (AVIF, size changed at +20 ms) and H13 (JPEG at +20 ms) on a scratch copy of
     today's page.
   - Quote what `#result` shows.
   - These are the rows' red runs on the old code (trap 14).
2. **The in-debounce window (H14).**
   - The frame reasoned that `previewSeq` advances only 200 ms after an input, so a reply landing
     inside that window would pass a `previewSeq` check. It didn't drive this.
   - Drive it with a fast Make (a PNG or a small JPEG) and a change inside the debounce.
   - Show that a `previewSeq`-based fix lets it through and the generation fix doesn't.
   - If you can't make a reply land inside 200 ms, say so, and say what H14 can still pin.
3. **The double Make (H15).**
   - The frame saw Make enabled during "Encoding…" once, and calls it timing-bound.
   - Find a deterministic trigger. One option is CDP's `Emulation.setCPUThrottlingRate`, which slows
     the encode so the plan lands during `avifToPng`'s await. Another is a larger source.
   - Record the hit rate over at least 20 runs, both on the old code and on the fix.
   - A row that passes on the old code isn't a row. If no trigger is deterministic, the row asserts
     the rule's state directly. For example, it could start a Make, fire an input, and read
     `make.disabled` and the `making` flag at every poll until the reply. Say which you chose and why.
4. **The stale drag.** Re-drive the frame's Node cases `p3:2 ds swap` and
   `p1:1 ds dm-50 key-move+10 dm-60` on today's `recipe.js`. Quote the states. They are the reducer
   rows' red runs.
5. **M6, the reducer mutant.** The frame didn't drive it as rows. Drive it against your 16 rows on a
   scratch copy, and paste the red set from the run.

## Tests: each one must be able to fail
- **The mutation table.** Drive every row yourself, on a prototype in your scratchpad.
  - Each row quotes its exact edit, and lists every test expected red. **Paste each red row's
    failure message from the run, never from what you expect** (traps 12 and 13). SPEC-164's M4 and
    four of SPEC-165's cells were tabled as expected and were wrong.
  - List the green tests.
  - A control edits a scratch copy reached through the override, never the working file (trap 14).
    Mark any row you couldn't run as "not driven".
  - Cover at least:
    - M6: `swap` or a key keeps the drag;
    - M7: `makeCopy` with no generation check;
    - M7b: a `previewSeq` check in place of the generation;
    - M8: Make re-enabled by `showFit` while `making`;
    - M8b: `making` not cleared on a worker error;
    - a dropped reply that shows no note;
    - the override silently ignored.
- **Every fails-closed AC has a row that drives the closed path** (SPEC-165's ship proposal). In this
  spec, those ACs are "drops a stale reply", "Make stays disabled while encoding" and "a bad override
  path exits 1".
- **A "never" names its in-flight operations** (SPEC-165's ship proposal). Every AC that says the page
  never shows something names the operations it was checked against: preview, plan and Make. Each
  needs a row for each operation that can be in flight.
- **Trap 22:** every new page row proves which document it is reading, and runs once against a server
  that delays the body.
- **Nothing else changes.** Say what pins it:
  - the parity summary line's counts, with each new count derived;
  - H1–H11;
  - N1–N5;
  - the demo smoke.

  No Rust or wasm changes. Confirm this with the diff list, not with a size.

## Temp folders (set up before the first harness run)
- Before the first run, count the system temp folder's `ddphotos-*` folders and their size. Delete
  none of them: some belong to other sessions.
- Run every harness and headless command with `TMPDIR` set to a folder in your scratchpad, and
  confirm after the first run that the folders landed there. Point Chrome's `--user-data-dir` at the
  scratchpad too.
- Never run the harness while you're editing files it reads.
- Empty the folder after you've read each red run.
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
   your entry and B's entry after it.
4. `/guidance/constraints.yaml`, then DEC-110, DEC-112, DEC-118 and DEC-119.
5. In `specs/done/`:
   - SPEC-164: the reducer, the page check and its punch lists;
   - SPEC-165: the blocked state, verify's race findings and the ship reflection.
6. `guidance/ideas.yaml`: `edit-page-stale-make-result` and `edit-page-double-make-during-avif`.
7. The page code in full: `integrations/ddphotos/edit/recipe.js`, `edit.js`, `worker.js` and
   `index.html`. Then `tests/ddphotos_parity.mjs`, `tests/ddphotos_page.mjs`,
   `scripts/lib/chrome.mjs`, and CI's `ddphotos-parity` job.

### How to design well here
- **Read the code before writing the spec**, and cite `file:line`.
- **Drive before you write.** Use Node against `recipe.js` and a headless Chrome you start yourself.
  Give every measurement a negative control.
- **Count the nouns in every AC against the Failing Tests list.**
- Expected values come from literals or hand arithmetic you show, never from the code under test.
- No version bump.

### Ids
Don't run `just new-spec`. Fill in Inputs, Outputs, Acceptance Criteria, Failing Tests and
Implementation Context, and keep `## Frame`. If the frame is wrong somewhere, say so in a short
`### Design corrections to the frame` subsection at the top of `## Design`, and in your report.

### Landing the design
Design commits go straight to `main` (AGENTS §13), with no PR.
1. Run `just advance-cycle SPEC-166 build`.
2. Set `agents.implementer` to the model you recommend for the build. The orchestrator's default for
   a mechanical [S] is `claude-sonnet-5-5`.
3. In STAGE-060's backlog, change SPEC-166's marker from `(framed 2026-11-28)` to
   `(designed <date>)`.
   - The entry still reads `[M] **Crop on the page: the crop mode's DOM.**`, which is the pre-split
     title. Change it to `[S] **Crop on the page: the stale Make, the double Make and the stale
     drag.**`, and keep the rest of the entry.
   - Touch no other entry.
4. In the timeline, mark design `[x]` with a 2–4 line summary, and put `prompts/SPEC-166-build.md`
   on the build line.
5. Commit with `git commit -s`. **The DCO sign-off is mandatory.** Use the message
   `docs(SPEC-166): design the stale-reply, double-Make and stale-drag fixes`, with the trailer
   `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
6. Push.
   - Make the commit on its own, then push in a separate call. The frame's combined
     commit-rebase-push call was refused by the permission check.
   - The push is `git fetch origin && git rebase origin/main`, then `git push origin HEAD:main`.
   - Check the push with `git ls-remote origin refs/heads/main`.
   - ⛔ **If a permission check refuses the push, stop and report it** (trap 21). Name the commits,
     and give the maintainer the exact command to run.
7. Read the commit back with `git show --stat HEAD`.

### Guardrails
- ⛔ **What you may change:** the spec, the timeline and the stage file. Nothing else.
  - No code changes, no DEC file, and no pushed probe branch.
  - No version bump, no tag, and no CHANGELOG edit.
  - Never edit PROJ-011's files.
- **Never drive the maintainer's browser.** A headless Chrome you start yourself, with its profile in
  your scratchpad, is fine.
- Don't run `decisions-audit`: it takes over 3 minutes (`decisions-audit-quadratic`).
- **Shell traps:**
  - A piped command reports the pipe's exit code, so redirect output and read `$?`.
  - zsh doesn't word-split unquoted parameters. The frame's first mutant pass applied nothing
    because `--mut x` arrived as one argument. Check that every mutant really applied (byte count or
    diff) before you read its run.
  - `${R}:` needs braces.
  - macOS has no `timeout(1)`.
  - Use `/usr/bin/grep`, `/bin/ls` and `/usr/bin/git` for anything you count.
- **Scratch space:**
  - Never share a `CARGO_TARGET_DIR` with another session.
  - Before you finish, remove the prototype, any target dirs and Chrome's profiles. Measure them
    first, and say how much space that freed.
- **Budget ~60 exchanges.**

### Measure your own cost
Your transcript is a JSONL under `~/.claude/projects/<slug>/`. `<slug>` is your working directory's
absolute path with every `/`, `.` and `_` replaced by `-`.
- **Find it by its content, not by which file is newest:**
  `/usr/bin/grep -l "SPEC-166 — DESIGN prompt" ~/.claude/projects/<slug>/*.jsonl`.
- **Dedup by `.message.id`.** Take the input count and both cache counts once per id, and the **MAX**
  `output_tokens`. Include any `subagents/` transcripts.
- **Price** at the model in `.message.model`: Opus is $5/$25 per MTok and Sonnet $3/$15.
  cache_creation costs ×1.25 the input rate, and cache_read ×0.10.
- **Measure at your last turn, after the push.** Append a `design` entry to `cost.sessions`, commit
  it as a final small commit, and push it the same way.

### Report back (your final message — it is pasted to the orchestrator)
Plain lists only. First line: `SPEC-166 design: DONE | BLOCKED`, then the commit SHA on `main` (or
"not pushed" and why). Then, briefly:
- each of the five frame checks, with what you drove: H14's window and H15's trigger first, with hit
  rates;
- any correction to the frame;
- the form generation: where it lives, its bumps, and the dropped reply's note and element;
- the "Make enabled" function: its inputs, and every caller it replaces;
- the reducer rule, and the 16 rows by kind;
- the override: its text, its exit, and the mutant driven through it with `git status` clean;
- DEC-120's content;
- the AC list, one line each;
- the rows by family (Node, page, override), with counts and how you derived them;
- the mutation table: each row with its quoted edit, its red tests with failure messages pasted from
  the run, its green tests, and whether it was driven;
- what pins "nothing else changes";
- the CHANGELOG call;
- the overlap map, from the PRs' file lists;
- anything the build prompt must carry (checkpoints, CI legs, Chrome, the temp-folder rules);
- any question for the maintainer, with your recommendation;
- the system temp folder's `ddphotos-*` counts before and after, and the space freed;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own
  line.
