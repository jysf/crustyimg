# SPEC-167 — VERIFY prompt: the crop box, after the merge

Cycle: **verify**. Run it in a fresh CLI session, in its own worktree, on **Opus**. The session is
**read-only**. You didn't frame, design or build SPEC-167. Your job is to find what the build's own
evidence can't show. A green CI and 18 ticked ACs are claims until you drive them.

**This verify runs after the merge.** The maintainer merged PR #277 on 2026-12-03 at 15:49 UTC as
the squash commit `9d43738a`, before any verify. Nothing waits on your verdict to merge. What you
find lands as a follow-up PR on `main`, written later from your report. You write none of it.

```
just wt verify/spec-167 -- --model opus
```

Put the worktree on `main`. The fresh branch has nothing on it to lose:
```
git fetch origin main
git reset --hard origin/main
```

- The code under verify is `9d43738a`. Its parent `61e20b3e` (#278, `Cargo.lock` only) is "today's
  page" for every before/after comparison: `git diff 61e20b3e 9d43738a` is SPEC-167's whole diff.
- Later docs-only commits on `main`, such as this prompt's, are fine. Name the `main` SHA you verify,
  and confirm with `git diff --stat 9d43738a HEAD -- integrations tests decisions` that nothing past
  the merge touches the page, the harnesses or DEC-120.
- The orchestrator read every leg on the PR's last head `19314987`: 17 pass, 8 skipping, 0 red. The
  page leg read `ddphotos-page: 58 rows, 0 failed`, with H14 at 181 ms.

The maintainer pastes your final message back to the orchestrator, so it must stand on its own.
**Write it as plain lists, not box-drawn tables.**

## What the build claims
- **ACs:** 18 of 18 met, all ticked.
- **Red baseline**, today's page through `DDPHOTOS_EDIT_DIR`: `ddphotos-page: 20 rows, 1 failed`,
  `FAIL Error: TypeError: Cannot read properties of null (reading 'click')` at D1. The build applied
  the page **before** taking this baseline, and took it from a `git archive` copy of `HEAD`.
- **Page:** `ddphotos-page: 58 rows, 0 failed`, 83 s on the Mac, H14 102 ms. Behind a 1,500 ms body
  delay: the same, in 155 s, H14 108 ms.
- **The `disabled =` grep:** three lines, `edit.js:226` (Make) and `:227` (Crop) in `syncMake`, and
  `:470` (Swap) in `drawCrop`.
- **Parity:** `16 table rows, 36 crop rows, 20 replay rows, 26 orientation rows, 2 alpha rows, 173
  crop-mode rows, 15 fit rows; 0 row failures, 0 other failures, K=1 (cap 78)`; N1–N5 pass; the demo
  smoke passes.
- **Mutations:** all 30 re-driven, "every red set equals the spec's": 25 red, 5 green (M5a, M13, M18,
  M18b, M31). M31 ran as an identical copy of the fixed page.
- **Scope:** 7 files (6 plus the spec); the forbidden-paths diff was empty.
- **The harness fix after the first CI run** (`6e0b1129`): Linux headless Chrome drew a 15 px classic
  scrollbar, so W showed at ratio 0.505615234375, not 0.514990234375, and ten drag rows failed. The
  fix calls `Emulation.setScrollbarsHidden {hidden:true}` after each metrics override, and `openPhoto`
  throws `Stop` unless `document.documentElement.clientWidth` is 1200. No row literal changed. The
  maintainer ruled this on 2026-12-03.

## Gaps the orchestrator saw
Check each one and classify it. Don't fix any of them.
- **The page with a real scrollbar.** Hiding scrollbars makes the rows' literals hold. It says
  nothing about the page on a desktop that draws a classic scrollbar (Windows, Linux, macOS with
  "always show"). Drive the page in headless Chrome **with** scrollbars shown, at 1200 × 900, so W is
  shown at the narrower width. Re-derive D1's and E1's expected boxes by hand from the shown width you
  measure, never from `edit.js`. Say whether the drag still moves by the CSS distance over the shown
  ratio, rounded once, and whether E1's corner is still reached 2 px inside the photo's corner.
- **The red baseline.** The build took it from a `git archive` copy after applying the page. Re-drive
  it yourself: `git archive 61e20b3e integrations/ddphotos/edit` into scratch, and run the merged
  harness against it through `DDPHOTOS_EDIT_DIR`. Quote the last line and the first FAIL. Say whether
  the build's baseline could have been the fixed page.
- **The mutants ran before the harness fix.** The fix adds a `Stop` in `openPhoto` and three CDP
  calls. Re-drive at least M1, M3, M9, M10, M12b, M15, M24, M28 and M32 against the merged harness,
  and the five green ones (M5a, M13, M18, M18b, M31). Compare each red set with the spec's table. Say
  whether any red set moved.
- **M31.** The spec says M31 removes an extra `.frame img[hidden] { display: none; }` rule, which the
  final prototype had already dropped, so the build ran it as an identical copy. Is M31 a mutant at
  all? Say whether `edit.css:45` (or wherever it now sits) still makes `hidden` win, and whether A1's
  computed-`display` check would catch its removal. Drive that removal.
- **H14 on CI.** It read 234, 241 (twice, once on #278's `main` code) and 181 ms on the same CI job.
  The bound is 200 ms. Read H14's code: what does `took` measure, from what event to what event?
  Confirm the bound is asserted on every run. Say whether the row is flaky by design on a shared runner
  (trap 13), and what you'd measure first to fix it (decode, encode, or the page's own wait). Don't
  change it; the orchestrator will write its fix as its own PR.
- **The squash merge.** Confirm `9d43738a`'s tree equals `19314987`'s tree for every file in the
  spec's Outputs (`git diff 19314987 9d43738a -- <files>` empty).
- **Build Completion is stale.** It says "PR #277 (draft)", records CI as red on H14, and its
  reflection says "No design call turned out wrong" while its CI line says the ratio literals were "a
  wrong design call". List what ship must correct.

## ⛔ Read-only
- No commits, no pushes, no PRs, no CI reruns. Report; don't fix.
- **You push nothing.** If you find yourself about to run `git push`, stop. A refused or attempted
  push is a deviation to report, not something to retry or work around.
- Run every mutation through `DDPHOTOS_EDIT_DIR=<scratch copy>`, or in a scratch `git worktree`
  under your scratchpad with its own `CARGO_TARGET_DIR`. Never edit the working files.
  - Show `git status --porcelain` empty after each run.
  - Check that each mutant applied (byte count or `diff | wc -l`) before you read its run, and that
    the run printed `EDIT_DIR overridden: <copy>`.
- **Never drive the maintainer's browser.** The page check starts its own headless Chrome.

## Temp folders
- Before the first run, count the system temp folder's `ddphotos-*` folders and their size, with
  `/bin/ls -d "$(getconf DARWIN_USER_TEMP_DIR)"ddphotos-*`. Delete none of them: some belong to other
  sessions. The build counted 0.
- Run every harness and page-check command with `TMPDIR` set to a folder in your scratchpad that
  already exists. After the first run of each, confirm the folders landed there.
- Empty that folder after you've read each run, with `rm -rf "${SCR:?}"/tmp/*`. A page-check run
  leaves hundreds of MB.
- At the end, count the system `ddphotos-*` folders again, and report both counts and the space you
  freed.

## Read first
1. The spec on `main`, in full:
   `projects/PROJ-017-geometry-as-recipe-steps/specs/SPEC-167-crop-on-the-page-the-crop-box.md`.
   - `## Frame`, and its "Maintainer rulings (2026-12-02)";
   - `## Design` in full: the corrections, the DOM, the CSS, the handle size, the wiring, every
     transition, DEC-120's rule 4, the README and the mutation table;
   - the ACs, the Failing Tests (the literals and their arithmetic), the Notes and Build Completion.
2. Its timeline, `SPEC-167-crop-on-the-page-the-crop-box-timeline.md`, for the 2026-12-03 ruling.
3. DEC-120 on `main`, and DEC-119, DEC-118 and DEC-112.
4. `projects/PROJ-011-surface-reach-and-predictability/HANDOFF.md`: "Traps this wave paid for",
   especially 12–14, 19, 20 and 22.
5. AGENTS §15: a bound or "can't happen" is a claim until its worst input is driven, and every finding
   is classified.

## Maintainer rulings the build had to honour
1. **One spec at [M].**
2. **DEC-120 rule 4** is the generation check in `makeCopy`, above `showFit` (H22). Live plans get no
   check of their own. It amends rule 4; no new DEC.
3. **Escape has no binding.**
4. **The key step is 1 and 10 copy pixels.**
5. **H23** is H22's case with a format change.
6. **(2026-12-03)** The page check hides scrollbars and asserts `clientWidth === 1200`; the literals
   stay.
7. No comment in the page code, the harnesses or `guidance/` names a spec, stage, DEC or project id.
   DEC-120's own file is the exception.

## Check, in order
1. **Scope.**
   - Compare `git diff --name-only 61e20b3e 9d43738a` with `## Outputs`. Give the real count, and
     name every file outside the list.
   - Confirm `recipe.js`, `worker.js`, `tests/ddphotos_parity.mjs`, `CHANGELOG.md`, every Rust and
     wasm file, `.github/workflows/`, the `justfile` and `scripts/` have an empty diff.
   - Confirm the squash commit carries a `Signed-off-by` line.
   - Run `gh pr list --state open --json number,title,files` once, and name any open PR that touches
     the page's files.
2. **The drag, adversarially (AC2, AC3).**
   - Read the crop-mode section of `edit.js` in full: `cropRatio`, the gesture, every pointer
     listener, `lostpointercapture`, `pointercancel` and `leaveCrop`.
   - Drive in headless Chrome, each through your own scratch check, not the build's rows: a drag that
     leaves the window and comes back; a drag released outside the window; a press on a handle
     then a second mouse button; a drag while a preview from before Crop is still in flight; Crop
     pressed twice fast; a resize of the window mid-drag. For each, quote the box and the render and
     plan counts.
   - Drive the "rounded once" claim at a ratio other than the two in the rows (a width that isn't
     1200, and DPR 1.5). Work the expected box by hand.
   - Report what you drove as a sample, not a bound.
3. **Crop mode fails closed (AC7, AC9, AC10, AC11).**
   - List every way a render can start: `schedulePreview`, the form's `input` and `change`, Make,
     Done, `showEditor`, the worker's replies. For each, say what stops it in crop mode, and point to
     the line.
   - Read every path out of `makeCopy` again with the new guard and order: success, the blocked plan,
     the stale plan (H22, H23), the stale reply, and a worker error during the plan and during the
     make. For each, say whether `making` ends false and Make and Crop end in the state `syncMake`
     says.
   - Confirm `syncMake` is still the only code that changes Make's and Crop's `disabled`, across
     `setAttribute`, `toggleAttribute`, `removeAttribute`, a form `reset` and `index.html`'s markup.
4. **Keys and ARIA (AC4, AC14).**
   - Drive every arrow with and without Shift on the box and on the corner, at each of the photo's
     four edges, on W and on P. Check the box never leaves the photo and never goes below `MIN_CROP`.
   - Read the status region's text after a key settles, and the tab order, against "The DOM".
5. **Presets (AC5)** against your own arithmetic. Work 3:2, 4:5, 1:1, 16:9 and each Swap on W, R, P, S
   and T by hand from the rule in "Failing Tests", and compare with what the page shows. Confirm the O
   rows' literals are typed in (trap 19).
6. **The handle size (AC13).** Drive E2's thin box, and a box at `MIN_CROP` on each axis. Say whether
   the middle still moves it and each handle still resizes it.
7. **The page check, driven by you.**
   - Run `just ddphotos-page` (own `CARGO_TARGET_DIR`), redirect its output, read `$?`, and quote its
     last line and H14's time.
   - Read the 37 rows. Does each prove a new document before its first poll (trap 22)? Does each
     literal's comment show its arithmetic?
   - Re-drive the mutants listed in the gaps, with the spec's quoted edits.
8. **The parity harness.** Run `just ddphotos-parity` once in each mode. Redirect output, read `$?`,
   and quote both summary lines. Run `--self-test`.
9. **Nothing else changed (AC18).** Diff H1–H21 against `61e20b3e`: only H14's name may change.
   Run the demo smoke.
10. **Docs.**
    - Check DEC-120 against "DEC-120's rule 4, amended": rule 4's text, rules 1, 2 and 5,
      `affected_scope` and the Validation line.
    - Check the README's three texts against "The README".
11. **Comments.** Run `/usr/bin/grep` for `SPEC-`, `STAGE-`, `DEC-` and `PROJ-` over every added line
    outside the spec and DEC-120. Also read the new comments for any that describe the spec's history
    rather than the code.
12. **CI.** Run `gh run list --branch main --limit 3` once and read the run for `9d43738a`, if there
    is one. Say whether every leg is green, and quote the page leg's last line and H14's time, and
    the parity leg's two summary lines. Neither may say `OVERRIDDEN`. Don't wait for a run that is
    still going: say it was pending.

## Classify every finding (AGENTS §15)
Give each punch item and optional cleanup one of these kinds:
- **wording:** a doc, comment, spec cell or table cell that misstates what the code already does;
- **assert:** a missing or loose assertion, where the behaviour is already right;
- **claim:** a fix that would change what a doc or test claims is true, or how the code behaves.

Only a **claim** needs a re-verify after its punch list.

For every bound, count or "can't happen" in the spec, say whether it was driven, by whom, and over
what range. Examples: "rounded once from where the pointer went down", "a drag renders nothing",
"`syncMake` is the only writer", "H14 under 200 ms", "the box never leaves the photo".

## Guardrails
- A piped command reports the pipe's exit code, so redirect output and read `$?`.
- zsh doesn't word-split unquoted parameters, and `${H}:` needs braces.
- macOS has no `timeout(1)`.
- Use `/usr/bin/grep`, `/bin/ls` and `/usr/bin/git` for anything you count.
- Never share a `CARGO_TARGET_DIR` with another session.
- **Never poll CI, and never write your own wait loop.**
- Write scratch files only in your session's scratchpad. Delete the scratch target dirs and
  worktrees, measuring them first, and say how much space that freed. Leave the tree clean.
- **Budget ~100 exchanges.**

## Measure your own cost
- Your transcript is a JSONL under `~/.claude/projects/<slug>/`. The `<slug>` is your working
  directory's absolute path with every `/`, `.` and `_` replaced by `-`.
- Find it by its content: `/usr/bin/grep -l "SPEC-167 — VERIFY prompt" ~/.claude/projects/<slug>/*.jsonl`.
- Dedup by `.message.id`. Take the input and both cache counts once per id, and the **MAX**
  `output_tokens`. Include any subagent transcripts.
- Price at Opus: $5 per MTok input and $25 output, with cache_creation at ×1.25 and cache_read at
  ×0.10. Measure at your last turn. You're read-only, so report the numbers; ship writes them into
  `cost.sessions`.

## Report back (your final message — it is pasted to the orchestrator)
Plain lists only, no box-drawn tables. The first line is exactly one of:
- `✅ APPROVED — SPEC-167 holds on main at <SHA>.`
- `⚠ PUNCH LIST — SPEC-167 on main at <SHA> needs a follow-up PR: <one-line summary>.`
- `❌ REJECTED — <reason, and whether the merge should be reverted>.`

Then:
- items 1–12, one or two lines each, with the evidence;
- the seven gaps the orchestrator saw, each with its kind;
- the punch items, numbered, each with its kind (wording / assert / claim), its evidence and the fix
  you'd expect;
- optional cleanups, listed separately, each with its kind;
- the mutation-table cells ship should correct, one line each;
- what ship must correct in Build Completion;
- out-of-spec findings, each with where it belongs (a stage entry, H14's own PR, or
  `guidance/ideas.yaml`);
- the system temp folder's `ddphotos-*` counts before and after, and the space freed;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own
  line.
