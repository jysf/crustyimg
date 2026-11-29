# SPEC-166 — SHIP prompt: the stale Make, the double Make and the stale drag

Cycle: **ship**. The work is:
- bookkeeping;
- one mutation-table cell and one timing figure that verify asked for;
- one finding added to an existing idea, and two sentences for B's entry in STAGE-060.

Fresh CLI session, own worktree, Sonnet:

```
just wt docs/spec-166-ship -- --model sonnet
```

The maintainer will paste your final message back to the orchestrator, so it must stand on its own.
**Write it as plain lists, not box-drawn tables.**

## Step 0 — check the merge, then get onto current `main`
1. Run `git fetch origin && git checkout --detach origin/main`.
2. ⛔ **Go on only if both of these hold.** Otherwise, stop and report.
   - **PR #276 is merged.**
     1. Run `gh pr view 276 --json state,mergeCommit,mergedAt,headRefOid`.
     2. Record the merge SHA, the date and the merged head.
     3. The approved head is `268f730b`. If the merged head isn't `268f730b`, run
        `git log --first-parent --no-merges --oneline 268f730b..<head>`. GitHub's "Update branch"
        adds a merge commit from `main`, which that command doesn't list. Stop if it lists anything.
   - **The timeline**
     (`projects/PROJ-017-geometry-as-recipe-steps/specs/SPEC-166-crop-on-the-page-the-stale-make-the-double-make-and-the-stale-drag-timeline.md`)
     has frame, design, build and verify ticked `[x]`, and ship `[ ]`.
3. Confirm the merge brought the work onto `main`:
   - `integrations/ddphotos/edit/edit.js` has `function syncMake`;
   - `tests/ddphotos_parity.mjs` reads `DDPHOTOS_EDIT_DIR`, and `MODE_ROW_COUNT` is 173;
   - DEC-120 exists;
   - the spec's `## Build Completion` is filled in.

   If any of this is missing, stop and report.

## Read first
- `/AGENTS.md` §4 (cost), §13 (ship bookkeeping lands on `main`) and §15 "During ship".
- **The spec in full.** In particular:
  - the Frame and its "Maintainer rulings (2026-11-28)";
  - the Design, including "Design corrections to the frame" and the "Mutation table";
  - the ACs, the Failing Tests and `## Outputs`;
  - `## Build Completion` and its reflection;
  - the cost block.
- **The timeline**, all of it.
- **STAGE-060's `## Spec Backlog`**, all of it, and its `**Count:**` line
  (`projects/PROJ-017-geometry-as-recipe-steps/stages/STAGE-060-ddphotos-edit-page-crops-and-straightens.md`).
- **SPEC-165's `## Reflection (Ship)`** (in `specs/done/`). It proposed four rules, (i)–(iv). Read
  them and what came of them.

## The facts to reflect on (frame to ship)
- **Frame (Opus, $6.50): SPLIT, then GO on this half at [S].**
  - Driven on a scratch page: a stale Make shown on three races, Make re-enabled mid-AVIF once, and
    `drag.start` stale after Swap and keys.
  - The crop box became B, a new [M] entry in STAGE-060.
  - The maintainer accepted all five recommendations.
- **Design (Opus, $7.67).**
  - All of it driven on a scratch prototype, through the new `DDPHOTOS_EDIT_DIR` override, with the
    working tree's `git status` clean throughout.
  - **It corrected the frame twice.** The generation is bumped in the form's `input` listener, not in
    `schedulePreview`, because a format change skips it. And H15 is deterministic, 20 of 20 on the
    old code, once a `MutationObserver` replaced the frame's 100 ms poll.
  - 16 Node rows, 10 page rows and 14 mutants, all driven.
  - Its own push to `main` was refused by the auto-mode permission check. The maintainer pushed it.
- **Build (Sonnet, $4.45).**
  - 11 of 11 ACs, CI 17 pass / 8 skipping.
  - Every mutant matched except two cells: M7b also turned H17 red, and M14 matched only after
    `4e47274b` made H21's empty-dir run pass no argument.
  - Its report said the build prompt wasn't on `main`. That was wrong: `26aec819` was the branch's
    merge base. **SPEC-165's build made the same false claim.**
- **Verify (Opus, $5.10): APPROVED at `268f730b`, no punch items.**
  - Over 15 timed races on AVIF, JPEG and PNG, plus format, watermark and text changes, every stale
    copy was dropped with the note. A change that is undone also drops the copy, which matches DEC-120
    rule 1 to the letter.
  - Two clicks in one tick, and a click plus `requestSubmit()`, each made one copy.
  - A worker error during the plan, which no row covers, brought Make back.
  - H15 re-driven 20 of 20 on the fix.
  - The reducer matched verify's own model over 3 seeds × 5,000 sequences (about 68,600 steps), with
    negative controls of 532 and 500 mismatches.
  - It drove H21 with the harness's two checks swapped: H21 went red, so the argument-less run is not
    weaker.
  - **It corrected two things:** the M7b cell, and H21's CI cost (0.17 s, not 0.1 s).
- **SPEC-165's reflection (iv)** said the harness needed a path override, because two punch lists in
  a row had to mutate the working copy. This spec built it. Every mutant in design, build and verify
  ran through it, and no session edited a file under test.

## Do, in order
1. **Update the timeline.**
   - Add a merge line: `- [x] **merge** (<date>, maintainer) — PR #276 as <merge SHA>, head <head>.`
     Check it against `gh`.
   - Mark ship `[~]`.
2. **Correct the spec**, and mark each change `(corrected at ship)` in place.
   - Find each target by its content. If a target no longer reads as quoted here, skip that edit and
     report the text as it stands.
   - Take every literal below from the text quoted here, or from the spec's own Build Completion.
     Drive nothing.

   The edits:
   - **The M7b cell** in the mutation table, under "M7b, `previewSeq` in place of the generation".
     - Keep its mutant description and its three quoted reds.
     - Add a fourth red: H17, `the result is null; the note is "note: The form changed while the copy
       was being made. Make it again."`. H17 changes the size before the click, and the preview that
       fires 200 ms later bumps `previewSeq` during the make, so a copy for the form on screen is
       dropped.
     - Mark it "(found by build, confirmed by verify)".
     - Its "Green" line stays H12 and H13.
   - **Build Completion's page-check timing.** It reads "H21 costs about 0.1 s of it on both". Change
     it to "H21 costs about 0.1 s of it on the Mac, and 0.17 s on CI".
   - **The build-phase reflection's prompt claim.** One answer reads "The prompt said the build
     prompt was on main, but it was on the branch". Strike that clause through (`~~…~~`) and add
     "(corrected at ship: it was on `main` as 26aec819, the branch's merge base)". Leave the rest of
     that answer as it is.
   - **The ACs.** They are already ticked. Leave them.

   Nothing else in the spec's body changes, apart from the reflection and the cost block.
3. **Add verify's measurement to an existing idea** in `guidance/ideas.yaml`. Don't file a new one.
   - The entry is `aspect-orientation-loose-ends`. Its item (4) already says every `--self-test` run
     leaves a `ddphotos-orientation-*` folder.
   - Append to item (4): "Measured at SPEC-166's verify (2026-11-28): about 382 MB per run, kept even
     when the self-test passes, because N3 fails on purpose (`tests/ddphotos_parity.mjs:1996`)."
   - Run `just ideas proposed` or whatever check validates `ideas.yaml` (look in the `justfile`), and
     quote its line.
4. **Add two sentences to B's entry in STAGE-060**, the `(not yet written) — [M] **Crop on the page:
   the crop box.**` entry. Append:
   - "Found at SPEC-166's verify: in `makeCopy`, the `edit.blocked` return comes before the generation
     check, so a stale plan that says blocked draws the old form's block, with no note, until the next
     preview plan replaces it. A format change schedules no preview, so it can stay until the next
     input. No copy is made. It belongs with this entry's latest-plan check (DEC-120 rule 4)."
   - "Optional, from the same verify: H14 prints its measured make time only on a failure. Printing it
     on a pass too would show how close a slow CI runner is to the 200 ms bound."

   Don't change any other entry's text.
5. **Write `## Reflection (Ship)`.** Outcome-focused: three answers, drawn only from the evidence.
   1. **What would I do differently?** Weigh at least these:
      - SPEC-165's reflection (iv) asked for a path override. This spec built it, and no punch list
        was needed. Was the override what let design, build and verify each drive every mutant
        without touching a file under test? Say what the evidence shows, not more.
      - Two cells still differed from what was driven (M7b, and M14 until H21 changed), even with
        design driving every cell. Was each a design miss, a build change, or neither? What does that
        say about SPEC-165's proposal (i)?
      - Both builds in a row claimed their prompt wasn't on `main` when it was. Look at what each
        build ran to decide, if its Build Completion says. What would stop a third?
      - Design's push was refused by a permission check, and the maintainer pushed it by hand. The
        refused command chained a rebase, a push to `main` and `| tail` in one call. The verify and
        later prompts now say to push in its own plain call. Is a prompt line enough?
      - The frame's split into A and B, [S] then [M]: did A's size hold? Compare the cycle costs with
        SPEC-165's.
   2. **Does any template, constraint or decision need updating?** Candidates:
      - SPEC-165's proposals (ii) "every fails-closed AC has a row that drives the closed path" and
        (iii) "a 'never' about the UI names the in-flight operations it was checked against": this
        spec's AC1, AC2, AC4 and AC10 are fails-closed, and DEC-120 rule 5 names the operations. Is
        that a second piece of evidence for each?
      - "Every prompt that pushes says: push in its own plain call, and on a refusal stop and report."
      - "A build that says its prompt isn't on `main` shows the command it ran to decide."

      Check AGENTS §15–16, HANDOFF, `guidance/` and SPEC-165's reflection first. Say which of these
      already covers each. **Propose; don't apply.**
   3. **A follow-up spec?** B is already the next STAGE-060 entry, and step 4 adds verify's two
      findings to it. File nothing else unless the evidence names a gap they don't cover.
6. **Cost.** Every session needs an entry in `cost.sessions`: frame, design, build, verify, and your
   own `ship`.
   - **Re-measure build.** Its note says it excludes the final turns after the measurement.
   - **Measure verify and add its entry.** It reported $5.10 (Opus), and the cost block has no verify
     entry yet.
   - **Re-measure frame and design** only if their notes say they were taken early. Both say they
     exclude only their own cost commit's turn.
   - **The rulings, the design push and the merge are the maintainer's**, so they get no entry.
   - **Find each transcript by its marker**, the prompt's first line on `main`:
     - `SPEC-166 — FRAME prompt`
     - `SPEC-166 — DESIGN prompt`
     - `SPEC-166 — BUILD prompt`
     - `SPEC-166 — VERIFY prompt`
   - **Use the transcript whose first user message holds the marker.** The orchestrator's transcript
     contains every marker, so a plain grep matches it too. If a cycle has two such transcripts,
     measure both and record one entry with their sum. Its note names both.
   - **Dedup by `.message.id`.** Count the three input counts once per id, and take the **MAX**
     `output_tokens`. Include any subagent transcripts under the session's `subagents/` folder.
   - **Price** at the model in `.message.model`: Sonnet $3/$15 per MTok, Opus $5/$25. cache_creation
     is ×1.25 the input rate and cache_read ×0.10.
   - **Recompute `cost.totals`** from every entry, your own included. Measure your own entry **after**
     your push. Run `just cost-audit` and quote the line that names SPEC-166.
7. **Mark ship `[x]`** with the merge SHA, PR #276, the date and the total cost.
8. **Advance and archive.** Run `just advance-cycle SPEC-166 ship`, then `just archive-spec SPEC-166`.
   - Read STAGE-060's SPEC-166 entry back. It should read
     `- [x] **SPEC-166** (merged <date>, PR #276) — [S] …`, in the style of the other shipped entries.
     Fix it by hand if not, and touch no other entry beyond step 4.
   - Recount the `**Count:**` line with the four greps it names, and show them.
     - Today it reads `6 resolved (5 shipped specs, 1 folded) / 1 active / 4 pending`.
     - Expect `7 resolved (6 shipped specs, 1 folded) / 0 active / 4 pending`, unless another session
       changed the stage meanwhile.
   - ⛔ Don't change STAGE-060's `status` or its reflection.
9. **Commit to `main` directly** (AGENTS §13). Each step below is **its own tool call**: never chain
   the commit, the rebase and the push into one command, and never pipe a push through `tail` or
   `head`. A chained call was refused by the permission check at this spec's design.
   1. Commit with
      `git commit -s -m "ship(SPEC-166): the stale Make, the double Make and the stale drag — corrected, reflected, archived"`
      and the trailer `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. DCO sign-off is
      mandatory.
   2. Run `git fetch origin`, then `git rebase origin/main`.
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
- **Edits are limited.**
  - Don't edit code, tests, CI, HANDOFF, templates or any DEC, DEC-120 included.
  - In `guidance/`, edit only step 3's one note.
- Another session may push to `main` while you work. Rebase; never force.
- **Never poll CI,** and never write your own wait loop.
- **Shell traps:**
  - A piped command reports the pipe's exit code.
  - zsh doesn't word-split unquoted parameters.
  - zsh reads `$R:r…` as a modifier, so brace it (`${R}:`).
- `rtk` can truncate `grep`, so count with `/usr/bin/grep` or Python.
- Don't run `decisions-audit`: it takes over 3 minutes (`decisions-audit-quadratic`). The pre-push
  hook's checks are enough.
- Write scratch files only in your session's scratchpad, never `/tmp`.
- **Budget ~35 exchanges.**

## Report back (your final message — it is pasted to the orchestrator)
Plain lists only. The first line is `SPEC-166 ship: archived — <commit SHA on main>`. Then:
- the merge SHA, date and merged head;
- step 2's changes, one line each, with the M7b cell quoted as it now reads;
- the `ideas.yaml` note as it now reads, and the validation line;
- the two sentences added to B's entry;
- STAGE-060's SPEC-166 line as it now reads, and the recounted `**Count:**` line with its greps;
- the three reflection answers, one line each;
- any follow-up filed, or "none" and why;
- every cost entry you added or re-measured, old → new;
- `cost.totals` and the `just cost-audit` line;
- any template, constraint or DEC change you propose;
- any push that was refused, with its exact command;
- your measured cost after your last push: input, cache_creation, cache_read, output, total tokens and
  dollars, each on its own line.
