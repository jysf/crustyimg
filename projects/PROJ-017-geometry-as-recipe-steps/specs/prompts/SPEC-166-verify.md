# SPEC-166 — VERIFY prompt: the stale Make, the double Make and the stale drag

Cycle: **verify**. Run it in a fresh CLI session, in its own worktree, on **Opus**. The session is
**read-only**. You didn't frame, design or build SPEC-166. Your job is to find what the build's own
evidence can't show. A green CI and 11 met ACs are claims until you drive them.

```
just wt verify/spec-166 -- --model opus
```

Put the worktree on the PR's code. The fresh branch has nothing on it to lose:
```
git fetch origin feat/spec-166-stale-make:refs/remotes/origin/feat/spec-166-stale-make
git reset --hard origin/feat/spec-166-stale-make
```

When this was written, draft PR #276's head was `268f730b`, a docs-only commit on top of `4e47274b`.
The orchestrator read every leg at `268f730b`: 17 pass, 8 skipping, 0 red. Record the SHA you verify.

The maintainer pastes your final message back to the orchestrator, so it must stand on its own.
**Write it as plain lists, not box-drawn tables.**

⛔ **Don't merge PR #276 until this verify has reported.**

## What the build claims
- **ACs:** 11 of 11 met, all ticked.
- **Red baseline**, today's page run through `DDPHOTOS_EDIT_DIR`:
  - parity: X32–X34 red, 52 lines, with the spec's three first lines. X35 is green;
  - page: H12–H16 red with the spec's messages, and H20 red with M7's. H17, H18, H19 and H21 are
    green.
- **Parity, in both modes:** `… 173 crop-mode rows, 15 fit rows; 0 row failures, 0 other failures,
  K=1 (cap 78)`. The self-test has 25 PASS.
- **Page:** `ddphotos-page: 21 rows, 0 failed`.
  - With a delayed HTML body (headers 8 ms, body 1,511 ms) it also read 21 rows, 0 failed, in 46 s.
  - H14's make took 107.8 ms on the Mac. CI doesn't log the figure.
  - The page check took about 29 s on the Mac and 54 s on CI, of which H21 takes about 0.1 s.
- **AC6:** `grep -n 'disabled =' edit.js` finds one line, in `syncMake`. The orchestrator's own
  `grep -n disabled` on the branch found one write (`edit.js:224`) and two comments.
- **Mutations:** all match the spec except two cells:
  - **M7b** also turns H17 red. The build says the preview bumps `previewSeq` during the make;
  - **M14's** message matched only after the build changed H21's empty-dir run to pass no argument
    (commit `4e47274b`). The build says the spec's wording implied it.
- **Scope:** `edit.js`, `recipe.js`, both harnesses, `guidance/ideas.yaml`, the new DEC-120 and the
  spec, 7 files. The must-not-change diff was empty.
- **Findings the build reported:**
  - "The build prompt said it was on main. It was on this branch." That's wrong:
    `prompts/SPEC-166-build.md` landed on `main` as `26aec819`, which is the branch's merge base.
    **Not a finding.**
  - The trap-22 scratch layout needs the parity harness beside the page check, because H21 spawns it
    from the check's own folder.

## Gaps the orchestrator saw
Check each one and classify it. Don't fix any of them.
- **M7b's extra red on H17.** Is H17 red under M7b for the reason the build gives? Is that a real
  catch, so the spec's cell should list H17, or is H17 failing for an unrelated reason, such as a
  timeout (trap 13)? Say what the cell should read.
- **H21's empty-dir run with no argument (`4e47274b`).** The spec says each harness on an empty dir
  "must exit 1" with `FAIL DDPHOTOS_EDIT_DIR <dir> has no edit.js or recipe.js`.
  - Does running it with no argument still prove the override check runs first, before argument
    parsing?
  - Would a harness that checked `--pkg` first and the override second still pass H21? Drive it: a
    scratch harness with the two checks swapped.
  - Say whether H21 is weaker than the spec meant.
- **H14 has no measured time on CI.** The row fails when the make takes 200 ms or more, so a pass
  says it was under 200 ms. Confirm from the code that the bound is asserted on every run, not
  logged only. Say whether the figure should be printed, so a slow runner shows its margin.
- **Make's `disabled` from anywhere else.** AC6's grep reads only `.disabled =`. Look for any other
  way the button's state changes: `setAttribute`, `toggleAttribute`, `removeAttribute`, a form
  `reset`, or `index.html`'s markup.
- **H21's cost** in CI's `ddphotos-parity` job. The build says about 0.1 s. Confirm it from the CI
  log's timings, if they're there.

## ⛔ Read-only, and the PR stays a draft
- No merge, no `gh pr ready`, no commits, no pushes, no CI reruns. Report; don't fix.
- **You push nothing.** If you find yourself about to run `git push`, stop. A refused or attempted
  push is a deviation to report, not something to retry or work around.
- Run every mutation through `DDPHOTOS_EDIT_DIR=<scratch copy>`, or in a scratch `git worktree`
  under your scratchpad with its own `CARGO_TARGET_DIR`. Never edit the working files.
  - Show `git status --porcelain` empty after each run.
  - Check that each mutant applied (byte count or `diff | wc -l`) before you read its run.
- **Never drive the maintainer's browser.** The page check starts its own headless Chrome.

## Temp folders
- Before the first run, count the system temp folder's `ddphotos-*` folders and their size, with
  `/bin/ls -d "$(getconf DARWIN_USER_TEMP_DIR)"ddphotos-*`. Delete none of them: some belong to other
  sessions. The build counted 0.
- Run every harness and page-check command with `TMPDIR` set to a folder in your scratchpad. After
  the first run of each, confirm the folders landed there.
- Empty that folder after you've read each red run, with `rm -rf "${SCR:?}"/tmp/*`.
- At the end, count the system `ddphotos-*` folders again, and report both counts and the space you
  freed.

## Read first
1. The spec, on the PR branch, in full:
   `projects/PROJ-017-geometry-as-recipe-steps/specs/SPEC-166-crop-on-the-page-the-stale-make-the-double-make-and-the-stale-drag.md`.
   - `## Frame` for context (much of it is B's, the crop box, which isn't this spec), and its
     "Maintainer rulings (2026-11-28)";
   - `## Design` in full: the corrections, the form generation, `syncMake`, the reducer rule, the
     override, DEC-120's content, and the mutation table;
   - the ACs, the Failing Tests, the Notes and Build Completion.
2. DEC-120 on the branch. Then DEC-119, DEC-118 and DEC-112 on `main`.
3. `projects/PROJ-011-surface-reach-and-predictability/HANDOFF.md`: "Traps this wave paid for",
   especially 12–14, 19 and 22.
4. AGENTS §15: a bound or "can't happen" is a claim until its worst input is driven, and every finding
   is classified.

## Maintainer rulings the build had to honour
1. **Split.** This spec is A: the stale Make reply, the double Make, the reducer rule and
   `DDPHOTOS_EDIT_DIR`. No Crop button, box, handles, pointer or key input on the page, ARIA, or
   README row.
2. **A dropped Make** shows the note "The form changed while the copy was being made. Make it
   again." The page never shows a copy made for a form that's no longer on screen.
3. Rulings 2, 3 and 5 (keys and the focusable corner, `pointercancel`, Crop disabled while encoding)
   are B's. None of them should be in this diff.
4. No comment in the page code, the harnesses or `guidance/` names a spec, stage, DEC or project id.
   DEC-120's own file is the exception.

## Check, in order
1. **Scope.**
   - Compare `git diff --name-only origin/main...HEAD` with `## Outputs`. Give the real count, and name
     every file outside the list.
   - Confirm `index.html`, `edit.css`, `worker.js`, `integrations/ddphotos/README.md`, `CHANGELOG.md`,
     every Rust and wasm file, `.github/workflows/`, the `justfile` and `scripts/` have an empty diff.
   - Check that every commit is signed off, and that the PR merges cleanly onto current `main`.
   - Run `gh pr list --state open --json number,files` once.
2. **The stale reply, adversarially (AC1, AC2, AC3).**
   - Read `makeCopy` in full. List every `await` in it and in the worker's `make`, and for each one
     say what happens if the form changes while it waits.
   - Drive in headless Chrome, each through your own scratch check, not the build's rows:
     - a size change at several delays across an AVIF, a JPEG and a PNG make (for example 0, 20, 100
       and 500 ms, and just before the reply);
     - a format change, the watermark toggled, and the watermark text edited mid-make;
     - two changes that cancel out (size 400, then back to the first size) mid-make. Say what the
       page does, and whether that matches DEC-120's rule 1;
     - Make pressed twice fast, and Make pressed while the form's debounce is still pending.
   - For each, quote what `#result`, `#error` and the render counts showed.
   - Report what you drove as a sample, not a bound.
3. **Make's state (AC4, AC5, AC6).**
   - Confirm `syncMake` is the only code that changes Make's `disabled`, across every way listed in
     the gaps above.
   - Read every path out of `makeCopy`: success, the blocked plan, the stale plan, the stale reply,
     a worker error during the plan, and one during the make. For each, say whether `making` ends
     false and Make ends in the state the spec says.
   - Drive a worker error during the plan, which no row covers. Quote what the page showed.
   - Re-drive H15's observation yourself, 20 times on the fix, and quote the state sequences.
4. **The reducer rule (AC7, AC8) against your own model.**
   - Write your own model of "an action that changes the crop ends the drag; one that changes nothing
     returns the same object" **from the spec's `## Design` text**, never from `recipe.js`.
   - Compare it with `cropReducer` over a few thousand random action sequences on W, P, S and R:
     presets, Swap, Reset, `key-move`, `key-resize`, `drag-start`, `drag-move` and `drag-end`, with
     moves at the edges. Check `drag`, object identity on a no-op, and the crop.
   - Check X32–X35 against it, and confirm their literals are typed in, not read from `recipe.js`
     (trap 19).
5. **The override (AC9, AC10).**
   - Run both harnesses with `DDPHOTOS_EDIT_DIR` unset, set to the real folder, set to an empty
     folder, set to a folder with only one of the two files, set to a path that doesn't exist, and set
     to an empty string. Quote the first line and the exit code of each.
   - Confirm CI never sets it, from `.github/workflows/ci.yml` and the `justfile`.
6. **The page check, driven by you.**
   - Run `just ddphotos-page` (own `CARGO_TARGET_DIR`), redirect its output, read `$?`, and quote its
     last line.
   - Read H12–H21. Does each prove a new W document before its first poll (trap 22)? Does each
     `dropped` call assert all four of its facts?
   - Re-drive M7, M7b, M7c, M7d, M7e, M8 and M8b with the spec's quoted edits. Quote each red line,
     and compare each red set with the spec's and the build's.
7. **The parity harness.**
   - Run `just ddphotos-parity` once in each mode. Redirect output, read `$?`, and quote both summary
     lines.
   - Re-drive M6a–M6e and M14 with their quoted edits, and read each red set off its run. Quote the
     first failure line.
8. **Nothing else changed (AC11).** Diff `TABLE`, `CROP_TABLE`, R1–R20, the orientation, alpha and fit
   rows, the 157 existing crop-mode rows, N1–N5 and H1–H11 against `main`. Run the demo smoke.
9. **Docs.**
   - Check DEC-120's content against the spec's "DEC-120's content", and its `affected_scope`
     against the files the diff touches.
   - Check the two `guidance/ideas.yaml` entries: `status: homed`, and the `notes` line naming
     PR #276.
10. **Comments.** Run `/usr/bin/grep` for `SPEC-`, `STAGE-`, `DEC-` and `PROJ-` over every added line
    outside the spec and DEC-120. Also read the new comments for any that describe the spec's history
    rather than the code.
11. **CI.** Run `gh pr checks 276` once, at the head. Say whether every leg is green, and name any that
    are still pending. Read the `ddphotos-parity` log once, and quote its two summary lines. Neither
    may say `OVERRIDDEN`.

## Classify every finding (AGENTS §15)
Give each punch item and optional cleanup one of these kinds:
- **wording:** a doc, comment, spec cell or table cell that misstates what the code already does;
- **assert:** a missing or loose assertion, where the behaviour is already right;
- **claim:** a fix that would change what a doc or test claims is true, or how the code behaves.

Only a **claim** needs a re-verify after its punch list.

For every bound, count or "can't happen" in the spec, say whether it was driven, by whom, and over
what range. Examples: "20 of 20 on today's code, 0 of 20 on the fix", "107–110 ms", "the page never
shows a copy for a form that's no longer on screen", "`syncMake` is the only writer".

## Guardrails
- A piped command reports the pipe's exit code, so redirect output and read `$?`.
- zsh doesn't word-split unquoted parameters, and `${H}:` needs braces.
- macOS has no `timeout(1)`.
- Use `/usr/bin/grep`, `/bin/ls` and `/usr/bin/git` for anything you count.
- Never share a `CARGO_TARGET_DIR` with another session.
- **Never poll CI, and never write your own wait loop.**
- Write scratch files only in your session's scratchpad. Delete the scratch target dirs and
  worktrees, measuring them first, and say how much space that freed. Leave the tree clean.
- **Budget ~90 exchanges.**

## Measure your own cost
- Your transcript is a JSONL under `~/.claude/projects/<slug>/`. The `<slug>` is your working
  directory's absolute path with every `/`, `.` and `_` replaced by `-`.
- Find it by its content: `/usr/bin/grep -l "SPEC-166 — VERIFY prompt" ~/.claude/projects/<slug>/*.jsonl`.
- Dedup by `.message.id`. Take the input and both cache counts once per id, and the **MAX**
  `output_tokens`. Include any subagent transcripts.
- Price at Opus: $5 per MTok input and $25 output, with cache_creation at ×1.25 and cache_read at
  ×0.10. Measure at your last turn. You're read-only, so report the numbers; ship writes them into
  `cost.sessions`.

## Report back (your final message — it is pasted to the orchestrator)
Plain lists only, no box-drawn tables. The first line is exactly one of:
- `✅ APPROVED — merge PR #276 at commit <SHA>.`
- `⚠ PUNCH LIST — PR #276 at <SHA> needs: <one-line summary>.`
- `❌ REJECTED — <reason>.`

Then:
- items 1–11, one or two lines each, with the evidence;
- the five gaps the orchestrator saw, each with its kind;
- the punch items, numbered, each with its kind (wording / assert / claim), its evidence, the fix
  you'd expect, and whether it lands on the PR or on `main`;
- optional cleanups, listed separately, each with its kind;
- the mutation-table cells ship should correct, one line each;
- out-of-spec findings, each with where it belongs (a stage, B's entry, or `guidance/ideas.yaml`);
- the system temp folder's `ddphotos-*` counts before and after, and the space freed;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own
  line.
