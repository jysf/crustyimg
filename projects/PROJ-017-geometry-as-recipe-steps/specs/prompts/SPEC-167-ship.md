# SPEC-167 — SHIP prompt: crop on the page, the crop box

Cycle: **ship**. The work is:
- bookkeeping;
- correcting a stale Build Completion, and ticking the ACs;
- one new idea in `guidance/ideas.yaml` (verify's three page findings) and one new STAGE-060 entry
  (H14's flaky time bound);
- the reflection, and every session's cost.

Fresh CLI session, own worktree, Sonnet:

```
just wt docs/spec-167-ship -- --model sonnet
```

The maintainer will paste your final message back to the orchestrator, so it must stand on its own.
**Write it as plain lists, not box-drawn tables.**

## Step 0 — check both merges, then get onto current `main`
1. Run `git fetch origin && git checkout --detach origin/main`.
2. ⛔ **Go on only if all of these hold.** Otherwise, stop and report.
   - **PR #277 is merged** as `9d43738a` (squash), 2026-12-03 15:49 UTC, head `19314987`. Check with
     `gh pr view 277 --json state,mergeCommit,mergedAt,headRefOid`.
   - **PR #279 is merged** as `085859a1`, 2026-12-04 01:41 UTC, head `3120572b`. Check the same way.
     Its head is two commits past the punch list's own `037c958e`: a GitHub "Update branch" merge
     (`2485e47c`) and an empty commit (`3120572b`) that re-triggered CI during a GitHub Actions
     incident. `git log --first-parent --no-merges --oneline 037c958e..3120572b` should list only
     that empty commit; stop if it lists anything else.
   - **The timeline**
     (`projects/PROJ-017-geometry-as-recipe-steps/specs/SPEC-167-crop-on-the-page-the-crop-box-timeline.md`)
     has frame, design, build, verify and punch list ticked `[x]`, and ship `[ ]`.
3. Confirm the work is on `main`:
   - `integrations/ddphotos/edit/edit.js` has `function enterCrop`;
   - `/usr/bin/grep -c 'would otherwise show a hidden' integrations/ddphotos/edit/edit.css` reads 0;
   - `tests/ddphotos_page.mjs` has `setScrollbarsHidden`;
   - the spec's `## Build Completion` has a `### Punch list (verify)` subsection.

## Read first
- `/AGENTS.md` §4 (cost), §13 (ship bookkeeping lands on `main`) and §15 "During ship".
- **The spec in full**
  (`projects/PROJ-017-geometry-as-recipe-steps/specs/SPEC-167-crop-on-the-page-the-crop-box.md`). In
  particular: the Frame and its "Maintainer rulings (2026-12-02)"; the Design's corrections and
  mutation table; the ACs; `## Build Completion` with its punch-list subsection and reflection; the
  cost block.
- **The timeline**, all of it. It carries the 2026-12-03 scrollbar ruling, the merge before verify,
  verify's result and the punch list's result.
- **STAGE-060's `## Spec Backlog`** and its `**Count:**` line
  (`projects/PROJ-017-geometry-as-recipe-steps/stages/STAGE-060-ddphotos-edit-page-crops-and-straightens.md`).
- **SPEC-166's `## Reflection (Ship)`** (in `specs/done/`). It proposed six rules, (i)–(vi), none
  applied yet.

## The facts to reflect on (frame to ship)
- **Frame (Opus, $9.36): GO at [M], no split.** 10 of 29 rows and 10 of 15 mutants driven on a
  scratch copy. Found the stale "blocked" plan on `main` (203 ms of the old form's block, no note).
  All five recommendations accepted.
- **Design (Opus, $17.81).** All 37 new rows (58 total) and 30 mutants driven on a prototype, also
  behind a 1,500 ms body delay. Ten corrections to the frame. **It wrote every drag literal assuming
  no scrollbar,** measured only on the Mac, where overlay scrollbars take no width.
- **Build (Sonnet).** 58/0 on the Mac, all 30 mutants matched. **First CI red:** on Linux a classic
  15 px scrollbar made W show at ratio 0.505615234375, not 0.514990234375, and ten drag rows failed;
  H14 read 234 ms; cargo-deny was red from a yanked crate, on `main` too (fixed by #278).
  - **Ruled 2026-12-03:** the harness hides scrollbars and `openPhoto` asserts `clientWidth === 1200`;
    the literals stay. Fix in `6e0b1129`.
  - Its plain push was rejected as non-fast-forward, because the build prompt said "rebase before
    each push" on an already-pushed branch. The maintainer authorized one force-with-lease. Later
    prompts say: rebase only before the first push.
  - The maintainer's "Update branch" made `29f706c6`; CI there: 58 rows, 1 failed, H14 only (241 ms,
    also red at 241 ms on #278's `main` code). The final head `19314987` was all green, H14 181 ms.
- **The merge came before verify.** The maintainer marked #277 ready and merged it 18 s later. The
  orchestrator had said not to merge until H14 was fixed and verify approved.
- **Verify (Opus, $9.69), after the merge: PUNCH LIST, 4 wording items.** The page held: a real
  scrollbar (ratio 0.5056) still drags by the hand-worked amount; the red baseline re-driven on
  `61e20b3e`; 13 mutants re-driven on the merged harness, no red set moved; 5,300 key presses kept
  the box in the photo and ≥ 64; the squash tree equals `19314987`'s. **M31 was not a mutant:** the
  build ran it as an identical copy. H14 is flaky by design: `took` is the worker's PNG encode plus
  the round trip, CI read 143–241 ms against a 200 ms bound.
- **Punch list (Sonnet, $1.22 re-priced; it self-reported $0.79 measured early): PR #279.** Deleted
  the stray `edit.css` comment, re-drove M31 as the real `[hidden]` removal (13 red including A1),
  synced the spec's `openPhoto` and D7 code with the harness. It left a literal `CI_SNAPSHOT`
  placeholder.

## Do, in order
1. **Update the timeline.**
   - Add two merge lines in date order, each checked against `gh`:
     - after the build line: `- [x] **merge** (2026-12-03, maintainer) — PR #277 as 9d43738a (squash), head 19314987, before verify.`
     - after the punch-list line: `- [x] **merge** (2026-12-04, maintainer) — PR #279 as 085859a1, head 3120572b.`
       The build line already says the first merge came before verify; leave it.
   - Mark ship `[~]`.
2. **Correct the spec**, and mark each change `(corrected at ship)` in place. Find each target by its
   content. If a target no longer reads as quoted here, skip that edit and report the text as it
   stands. Take every literal from this prompt, the timeline or `gh`. Drive nothing.
   - **The ACs.** In `## Acceptance Criteria`, tick AC1–AC18 (`- [ ]` → `- [x]`): each was met at
     build, and verify confirmed the page holds. Count the ticks with `/usr/bin/grep -c`.
   - **Build Completion, the PR line.** `- **PR (if applicable):** #277 (draft)` → `#277, merged as
     the squash 9d43738a on 2026-12-03 at 15:49 UTC, before verify; punch list #279, merged as
     085859a1`.
   - **Build Completion, Deviations.**
     - Add: "The harness fix `6e0b1129`, after the first CI run: `Emulation.setScrollbarsHidden`
       after each metrics override, and `openPhoto` throws unless `clientWidth` is 1200 (ruled
       2026-12-03). The punch list synced the spec's code with it."
     - The M31 line ("M31 ran as an identical copy of the fixed page (green)"): strike it through
       (`~~…~~`) and add "(corrected at ship: an identical copy is not a mutant; the punch list
       re-drove M31 as the `[hidden]` rule at `edit.css:45` removed, 13 red including A1)".
   - **Build Completion, "Follow-up work identified: none."** → the H14 entry and the idea from
     steps 3 and 4, by their names.
   - **Build Completion, the CI paragraph.** Leave its text. Append one bullet: "Final head
     `19314987`: every leg green, H14 181 ms. The merge run on `9d43738a` (run 47143145600): all 14
     jobs green, H14 143 ms. H14 read 234, 241, 241, 181 and 143 ms on CI against a 200 ms bound: a
     flaky row, filed as its own STAGE-060 entry."
   - **The punch-list subsection's `CI_SNAPSHOT`.** Replace it with: "PR #279 at `037c958e`: every
     leg green. Merged head `3120572b`: the three required build legs and the page check green."
     Check the second sentence with `gh pr checks 279` once.
   - **The build-phase reflection, Q3.** It ends "No design call turned out wrong." Strike that
     sentence through and add "(corrected at ship: the drag rows' ratio literals assumed no
     scrollbar, measured only on the Mac; Linux CI drew a 15 px scrollbar, and the 2026-12-03 ruling
     fixed it in the harness)".
   - **The cost note on build.** It says both "just before the last commit" and "at the last turn".
     Step 6 re-measures it; write one note.

   Nothing else in the spec's body changes, apart from the reflection and the cost block.
3. **File one idea** in `guidance/ideas.yaml`, following the format of the entries around it:
   - `id: crop-box-loose-ends`, `status: proposed`, `source: "2026-12-03 SPEC-167 verify (on main
     after PR #277)"`, `home: null`, `likely_home: "PROJ-017 STAGE-060"`, `gate: null`.
   - `title: "Crop box loose ends: the live line behind a render, the ratio frozen at the press, a
     blur-ended drag's status"`.
   - `notes`, three numbered items, none a defect, each with its kind:
     (1) claim: the size line can queue behind a preview render posted before Crop; it read empty 18
     ms after Crop and was right later, because the live plans wait behind that render in the one
     worker. (2) claim: the ratio is read at the press, so a window resize mid-drag makes the box lag
     the pointer (about 11 CSS px in verify's drive). (3) assert: a drag ended by window blur does not
     repeat the line in the status region. Then one sentence: "Verify's optional cleanups, not filed:
     no row presses 16:9 on a portrait or square photo or Swaps it, no row drives blur mid-drag, some
     literals lack worked arithmetic (D1's 4:5 box, T3's 264, O4's 1:1), and DEC-120 rule 1's first
     line is about 170 characters."
   - Run `just ideas proposed` and quote the line that names the new id.
4. **Add one entry to STAGE-060's `## Spec Backlog`**, after the last `(not yet written)` entry, in
   the style of the others:
   `- [ ] (not yet written) — [S] **Make H14 hold on CI.**` Then, in prose: H14 ("a copy that lands
   inside the debounce is not shown") asserts the make took under 200 ms. `took` runs from the page
   posting `make` to the button reading idle and enabled, so it is the worker's PNG encode plus the
   round trip. CI read 234, 241, 241, 181 and 143 ms; the Mac reads 102–126 ms. Measure the reply's
   `r.ms` against `took` on CI first. The row really tests order (the reply lands before the debounced
   preview), so asserting that order may beat a time bound; SPEC-166 named a smaller copy as the
   fallback. Found at SPEC-167's build and verify.
   - Don't change any other entry's text.
5. **Write `## Reflection (Ship)`.** Outcome-focused: three answers, drawn only from the evidence.
   1. **What would I do differently?** Weigh at least these:
      - The scrollbar: design drove all 58 rows, twice, but only on one OS. Was there any way the
        design record could have shown the literals were platform-bound? What would a design prompt
        need to say: run once on the CI image, or assert the layout facts the literals depend on
        (as `openPhoto` now does)?
      - The merge before verify. Verify still ran and found only wording. Say what the evidence
        shows about the cost of verifying after a merge (a separate PR, a second CI wait, an Actions
        incident) against verifying before, and nothing more.
      - M31: the design said it was driven green; the build re-ran it as an identical copy and called
        it matched. Both "green" claims were vacuous. What check would have caught a mutant that
        changes nothing? (`cmp` against the page, which the design's method said it did.)
      - The build prompt's "rebase before each push" forced a force-push. The verify, punch-list and
        ship prompts say "rebase only before the first push". Is that enough?
      - The punch list measured its cost early and under-reported it by a third. The same happened at
        SPEC-166 (frame and design). Is "measure after your last push" being followed?
      - Size: [M] cost about $44 through the punch list (frame $9.36, design $17.81, build $6.32 before re-pricing, verify $9.69, punch list $1.22). Compare with SPEC-166's [S] (~$25) and
        SPEC-165.
   2. **Does any template, constraint or decision need updating?** Candidates:
      - SPEC-166's (i)–(vi), still unapplied. Say which this spec adds evidence to: (i) the mechanical
        red set (M31 is a new kind: a green cell that never differed); (ii) fails-closed rows (AC7,
        AC9, AC10, AC11 here); (v) push in its own plain call.
      - New: "A row whose literal depends on layout asserts the layout fact first" (`clientWidth`,
        DPR).
      - New: "A mutant's run is read only after `cmp` shows the copy differs from the page."
      - New: "A time bound on a CPU encode is not asserted on a shared runner without a measured
        margin there."

      Check AGENTS §15–16, HANDOFF, `guidance/` and SPEC-166's reflection first. Say which of these
      already covers each. **Propose; don't apply.**
   3. **A follow-up spec?** The H14 entry (step 4) and the idea (step 3). The next STAGE-060 entries
      are Straighten (waits for STAGE-059), the test-bed round and the slim-wasm gate. File nothing
      else unless the evidence names a gap they don't cover.
6. **Cost.** Every session needs an entry in `cost.sessions`: frame, design, build, verify,
   punchlist, and your own `ship`.
   - **Re-measure build and punchlist** from their whole transcripts. Build's note is mixed; the
     punch list self-reported 19 messages and $0.79, and the orchestrator measured 32 messages,
     2,608,263 tokens, $1.22. Record what you measure.
   - **Add verify's entry.** It reported 13,697,320 tokens, $9.69 (Opus, 73 messages). Measure it.
   - **Leave frame and design** as recorded; their notes say they exclude only their own cost
     commit's turn.
   - **The rulings, the merges, the "Update branch" clicks, the force-push authorization and the
     empty commit are the maintainer's or the orchestrator's**, so they get no entry.
   - **Find each transcript by its marker**, the prompt's first line on `main`:
     - `SPEC-167 — BUILD prompt`
     - `SPEC-167 — VERIFY prompt`
     - `SPEC-167 — PUNCH LIST prompt`
   - **Use the transcript whose first user message holds the marker.** The orchestrator's transcript
     contains every marker, so a plain grep matches it too. Search with
     `find ~/.claude/projects -name '*.jsonl' -exec /usr/bin/grep -l '<marker>' {} +` (zsh has no
     `--include` glob). If a cycle has two such transcripts, measure both and record one entry with
     their sum; its note names both.
   - **Dedup by `.message.id`.** Count the three input counts once per id, and take the **MAX**
     `output_tokens`. Include any subagent transcripts under the session's `subagents/` folder.
   - **Price** at the model in `.message.model`: Sonnet $3/$15 per MTok, Opus $5/$25. cache_creation
     is ×1.25 the input rate and cache_read ×0.10.
   - **Recompute `cost.totals`** from every entry, your own included. Measure your own entry **after**
     your push. Run `just cost-audit` and quote the line that names SPEC-167.
7. **Mark ship `[x]`** with the merge SHAs, both PRs, the date and the total cost.
8. **Advance and archive.** Run `just advance-cycle SPEC-167 ship`, then `just archive-spec SPEC-167`.
   - Read STAGE-060's SPEC-167 entry back. It should read
     `- [x] **SPEC-167** (merged 2026-12-03, PR #277; punch list PR #279) — [M] …`, in the style of
     the other shipped entries. Fix it by hand if not, and touch no other entry beyond step 4.
   - Recount the `**Count:**` line with the four greps it names, and show them.
     - Today it reads `7 resolved (6 shipped specs, 1 folded) / 1 active / 3 pending`.
     - Expect `8 resolved (7 shipped specs, 1 folded) / 0 active / 4 pending` (step 4 adds one),
       unless another session changed the stage meanwhile.
   - ⛔ Don't change STAGE-060's `status` or its reflection.
9. **Commit to `main` directly** (AGENTS §13). Each step below is **its own tool call**: never chain
   the commit, the rebase and the push into one command, and never pipe a push through `tail` or
   `head`.
   1. Commit with
      `git commit -s -m "ship(SPEC-167): the crop box — corrected, reflected, archived"`
      and the trailer `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. DCO sign-off is
      mandatory.
   2. Run `git fetch origin`, then `git rebase origin/main`. You push only to `main`, never a branch,
      so this rebase is safe.
   3. Run `git push origin HEAD:main` on its own, with nothing before or after it. On a reject for
      being behind, repeat 2 and 3.
   4. A "Changes must be made through a pull request" notice can still mean the push landed. Check
      with `git ls-remote origin refs/heads/main`.
   5. ⛔ **If a permission check refuses the push, stop and report.** Name the commits and the command
      for the maintainer to run. Don't retry it in another form, and don't claim the push happened.
   6. Read back `git show --stat HEAD`.
   7. Then measure your own cost. If it moved, amend nothing: push one more commit that updates only
      your `ship` entry and `cost.totals`, with the same separate calls.

## Guardrails
- ⛔ No version bump, tag, release or CHANGELOG edit.
- **Edits are limited** to the spec, its timeline, `guidance/ideas.yaml` (step 3's one entry) and
  STAGE-060 (step 4's entry, the SPEC-167 line and the Count line). Don't edit code, tests, CI,
  HANDOFF, templates or any DEC, DEC-120 included.
- Another session may push to `main` while you work. Rebase; never force.
- **Never poll CI,** and never write your own wait loop.
- **Shell traps:**
  - A piped command reports the pipe's exit code.
  - zsh doesn't word-split unquoted parameters.
  - zsh reads `$R:r…` as a modifier, so brace it (`${R}:`).
- `rtk` can truncate `grep`, so count with `/usr/bin/grep` or Python.
- Don't run `decisions-audit`: it takes over 3 minutes. The pre-push hook's checks are enough.
- Write scratch files only in your session's scratchpad, never `/tmp`.
- **Budget ~40 exchanges.**

## Report back (your final message — it is pasted to the orchestrator)
Plain lists only. The first line is `SPEC-167 ship: archived — <commit SHA on main>`. Then:
- both merges: SHA, date and merged head;
- step 2's changes, one line each, with the AC tick count;
- the new idea's id and the `just ideas proposed` line;
- the new STAGE-060 entry's first line;
- STAGE-060's SPEC-167 line as it now reads, and the recounted `**Count:**` line with its greps;
- the three reflection answers, one line each;
- every cost entry you added or re-measured, old → new;
- `cost.totals` and the `just cost-audit` line;
- any template, constraint or DEC change you propose;
- any push that was refused, with its exact command;
- your measured cost after your last push: input, cache_creation, cache_read, output, total tokens and
  dollars, each on its own line.
