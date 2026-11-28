# SPEC-165 — SHIP prompt: the watermark's fit on a small or thin crop

Cycle: **ship**. The work is:
- bookkeeping;
- the spec corrections verify asked for;
- five findings to file.

Fresh CLI session, own worktree, Sonnet:

```
just wt docs/spec-165-ship -- --model sonnet
```

The maintainer will paste your final message back to the orchestrator, so it must stand on its own.
**Write it as plain lists, not box-drawn tables.**

## Step 0 — check the merge, then get onto current `main`
1. Run `git fetch origin && git checkout --detach origin/main`.
2. ⛔ **Go on only if both of these hold.** Otherwise, stop and report.
   - **PR #275 is merged.**
     1. Run `gh pr view 275 --json state,mergeCommit,mergedAt,headRefOid`.
     2. Record the merge SHA, the date and the merged head.
     3. The approved head is `d07aea4`. If the merged head isn't `d07aea4`, run
        `git log --first-parent --no-merges --oneline d07aea4..<head>`, and stop if it lists
        anything.
   - **The timeline**
     (`projects/PROJ-017-geometry-as-recipe-steps/specs/SPEC-165-the-watermark-s-fit-on-a-small-or-thin-crop-timeline.md`)
     has frame, design, build, verify and the punch list ticked `[x]`, and ship `[ ]`.
3. Confirm the merge brought the work onto `main`:
   - `src/wasm.rs` has `watermarkRefusal`;
   - `tests/fixtures/ddphotos/photo_thin.webp` exists;
   - DEC-119 exists, and its rule 3 says "a blocked plan offers no copy or recipe of its own";
   - the spec's `## Build Completion` has a `### Punch list (verify)` subsection.

   If any of this is missing, stop and report.

## Read first
- `/AGENTS.md` §4 (cost), §13 (ship bookkeeping lands on `main`) and §15 "During ship".
- **The spec in full.** In particular:
  - the Frame, and its "Maintainer rulings (2026-11-28)";
  - the Design, including "The blocked state (what the page shows)" and "Mutation table";
  - the ACs, the Failing Tests and `## Outputs`;
  - `## Build Completion`, with its punch-list subsection;
  - the cost block.
- **The timeline**, all of it.
- **STAGE-060's `## Spec Backlog`**, all of it, and its `**Count:**` line
  (`projects/PROJ-017-geometry-as-recipe-steps/stages/STAGE-060-ddphotos-edit-page-crops-and-straightens.md`).
- **The reflections of SPEC-161, SPEC-163 and SPEC-164** (in `specs/done/`). Read them for their
  proposals and what came of them.

## The facts to reflect on (frame to ship)
- **Frame (Opus, $7.15).**
  - Of 37.7M planned runs, 465,951 are refused by the engine's watermark checks.
  - It recommended asking the engine through a wasm export, and leaving the mark off with a note when
    no size fits.
  - **The maintainer ruled otherwise:** when nothing fits, Make is blocked with the fixes named,
    because silently dropping the mark would make an unmarked copy.
- **Design (Opus, $15.72).**
  - A verdict export, `watermarkRefusal` (+966 B brotli), and `planEdit` with a `refuses` callback
    answered in the worker.
  - 15 fit, 3 replay, 5 export and 3 page rows, all literal and driven.
- **Build (Sonnet, $10.57).**
  - 14 of 14 ACs, CI green.
  - It drove M6 and M10 red on more rows than the spec lists.
  - It added a stale-click check to H9, and M12, because AC-9 ("Make fails closed") had no row.
  - It also changed `scripts/wasm-ci-check.sh`, which `## Outputs` doesn't list. The script pins the
    wasm test counts.
  - Its report said the build prompt wasn't on `main`. That was wrong: the prompt had been on `main`
    since `e7150d2`.
- **Verify (Opus, $8.77): PUNCH LIST at `c631e7c`, wording only, no re-verify.**
  - The export agreed with native `apply` in 1,000 of 1,000 random cases. Bad input never panicked.
  - `planEdit` agreed with verify's own model in 12,000 of 12,000 cases.
  - The CLI refused 0 of 180 edge edits. That's a sample, not a bound.
  - No unmarked output appeared on any of five races it drove in headless Chrome.
  - **One path breaks three sentences:**
    1. A Make is still encoding.
    2. Within about 20 ms, the form changes to an edit where no size fits.
    3. `#result` then shows the earlier copy, which carries the mark.

    That path contradicts the Design's "a blocked plan never shows either panel", AC-7's "`#result`
    hidden", and DEC-119's "no recipe is offered".
  - The M6, M7c, M10 and M11 cells don't match what was driven, and M12 has no entry.
- **Punch list (Sonnet, $0.83, measured before its record commit).**
  - It rewrote DEC-119 rule 3, two harness comments and the guard's message (now "is not the
    ceiling").
  - It re-drove M6: 16 red rows, matching verify's set exactly.
  - It ran M6 on the working copy of `recipe.js`, not a scratch copy, because the harness loads a
    fixed path. It restored the file with `git checkout`.
  - SPEC-164's punch list 1 did the same, and SPEC-164's reflection named it.

## Do, in order
1. **Update the timeline.**
   - In the punch list's line, replace `$0.83 before its record commit` with the re-measured cost from step 6.
   - Add a merge line: `- [x] **merge** (<date>, maintainer) — PR #275 as <merge SHA>, head <head>.`
     Check it against `gh`.
   - Mark ship `[~]`.
2. **Correct the spec**, and mark each change `(corrected at ship)` in place.
   - Find each target by its content. If a target no longer reads as quoted here, skip that edit and
     report the text as it stands.
   - Take every literal below from the text quoted here, or from the spec's own Build Completion.
     Drive nothing.

   The edits:
   - **The Design sentence.** It's in "The blocked state", under "The CLI and recipe panels". It
     reads: "so a blocked plan never shows either panel."
     - Change it to: "so a blocked plan shows no panel of its own."
     - Add a sentence: "A copy made from an earlier form can still show if the form changed while that
       copy was being encoded. That copy carries the mark."
   - **AC-7.** Its last bullet, "`#error`, `#wm-capped` and `#result` are hidden", gets the same
     scope. `#result` is hidden unless a copy made from an earlier form, which carries the mark, is
     still being shown.
   - **`## Outputs`.** Under "Files modified", add: `scripts/wasm-ci-check.sh`: the pinned wasm test
     counts (57 full, 55 slim), which the script requires to change in the same PR as the tests.
   - **The mutation table.** Change these four cells and add one entry. Keep each cell's mutant
     description.
     - **M6.**
       - Red on the mark: C29, C30, R14, R15, F4, F7 and F15.
       - Also red, via the control guard: F1, F2, F3, F5, F9, F12, F14, R18 and R19. Each throws
         "the control's size N is not the ceiling, M", where M is 10 for F1, F2, R18 and R19, 16 for
         F3, F5, F9 and F12, and 96 for F14. Quote the punch list's line: "FAIL fit F1 -- threw: the
         control's size 6 is not the ceiling, 10".
       - Green: the goldens, F6, F8, F10, F11, F13 and R20.
       - Mark it "(found by build, confirmed by verify and the punch list)".
       - The control-guard reds are a control message, not a behaviour change: the blocked rows'
         output doesn't move.
     - **M7c.**
       - H9 red with "Make is enabled; Make is enabled after a click while blocked".
       - H10 passes, because it needs Make enabled only in an unblocked state, which M7c gives it.
       - Then a Stop at H11's wait for a disabled Make.
       - Green: H1–H7 and H10.
       - Nothing else catches "Make enabled while blocked".
     - **M10.** H9's reasons also include "the preview is … not the published photo", and a click on
       a stale enabled Make raises "Preview failed: …".
     - **M11.** Add: cargo stops at E2. The build drove that; verify didn't re-drive it.
     - **Add M12 (found by build).**
       - The mutation: `makeCopy`'s `if (edit.blocked) return;` deleted.
       - H9 goes red with: a click on a stale enabled Make raised "Could not make the copy: the
         watermark does not fit this copy at any size".
       - Then a Stop at H10's wait.
       - `pixelRecipe`'s throw is the second wall: no unmarked copy is made either way.
   - **Build Completion.** The deviation "The prompt file `SPEC-165-build.md` is on this branch
     (commit e7150d2), not on `main`" is wrong. Strike it through (`~~…~~`), and add "(corrected at
     ship: it was on `main` from e7150d2)".
   - **Front matter.** Set `agents.implementer` to `claude-sonnet-5-5`.
   - **The ACs.** They are already ticked. Leave them.

   Nothing else in the spec's body changes, apart from the reflection and the cost block.
3. **File five findings in `guidance/ideas.yaml`**, with `status: proposed`, in the format of the
   entries around `chrome-checks-leak-on-sigint`. Each has `Source: SPEC-165 verify`.
   - `edit-page-stale-make-result`: `makeCopy` shows its result even when the form changed while it
     was encoding, so a later edit can sit next to an earlier copy.
     - On a blocked edit, the copy still carries the mark.
     - The same class is on `main` before SPEC-165, from reading the code; it wasn't driven there.
     - The fix is that `makeCopy` drops a reply whose plan is stale. It belongs with STAGE-060's crop
       DOM entry.
   - `edit-page-double-make-during-avif`: Make can be clicked twice during an AVIF make.
     - The worker's make awaits `avifToPng`, so a plan can run mid-make and re-enable Make while the
       copy encodes.
     - Both copies would carry the mark.
     - From reading the code, not driven.
   - `watermark-refusal-u32-wrap`: the export's `u32` arguments wrap in JS (wasm-bindgen's `>>> 0`).
     - A margin of NaN reaches the engine as 0, so a mark is accepted that wouldn't be.
     - A width of −1 becomes 4294967295.
     - The page never sends these, so this matters only if the export gets another caller.
   - `watermark-refusal-large-size-cost`: the export takes any size up to 1024.
     - A 120-character text at 1024 builds a 56,438×1,000 mark, about 226 MB RGBA, before answering.
     - The page's ceiling is at most 96, so the page can't reach it.
   - `decisions-audit-quadratic`: `decisions-audit` compares every pair of decisions' scopes, so it
     takes over 3 minutes and looks hung.
     - It isn't hung: after 3 minutes, `main` and the branch were both still printing scope-overlap
       warnings at the same pace.
     - DEC-119 isn't the cause.

   Run whatever check validates `ideas.yaml` (look in the `justfile`), and quote its line.
4. **Add one sentence to STAGE-060's crop DOM entry**, the `(not yet written) — [M] **Crop on the
   page: the crop mode's DOM.**` entry. Append: "Found at SPEC-165's verify: `makeCopy` shows a copy
   made from an earlier form after the form changes, so the DOM entry also drops a Make reply whose
   plan is stale (`edit-page-stale-make-result`)." Don't change any other entry's text.
5. **Write `## Reflection (Ship)`.** Outcome-focused: three answers, drawn only from the evidence.
   1. **What would I do differently?** Weigh at least these:
      - Three documents (the Design, AC-7 and DEC-119) each claimed "never" about a panel. Design
        reasoned that path out from `schedulePreview` hiding `#result`, but didn't drive a Make still
        in flight. Verify found the race by driving timing. What would have made design drive it?
      - Design tabled four mutant cells as expected rather than as driven, as SPEC-164's M4 did.
        SPEC-164's reflection proposed "a mutation cell records the red set as driven". Did that
        proposal land anywhere? If not, what does a second occurrence argue?
      - AC-9 ("fails closed") had no row until build added one. The build's own reflection proposed a
        rule: every fails-closed AC needs a row that drives the closed path.
      - Two punch lists in a row (SPEC-164 and SPEC-165) ran a mutant on the working copy, because the
        harness loads a fixed path. Is a prompt line enough, or does the harness need a path
        override?
      - The frame's recommendation (leave the mark off) was overruled. Did the frame present the
        choice in a way that let the maintainer rule quickly?
   2. **Does any template, constraint or decision need updating?** Candidates:
      - "a mutation cell records the red set as driven, never as expected", now with two specs'
        evidence;
      - "every fails-closed AC has a row that drives the closed path";
      - "a 'never' about the UI names the in-flight operations it was checked against".

      Check AGENTS §15–16, HANDOFF, `guidance/`, and the reflections of SPEC-161, SPEC-163 and
      SPEC-164 first. Say which of these already covers each. **Propose; don't apply.**
   3. **A follow-up spec?** Steps 3 and 4 file the known gaps. File nothing else unless the evidence
      names a gap they don't cover.
6. **Cost.** Every session needs an entry in `cost.sessions`: frame, design, build, verify,
   punchlist, and your own `ship`.
   - **Re-measure build.** Its note says it excludes the cost commit and the CI follow-up.
   - **Re-measure the punch list.** Its note says it excludes the record commit.
   - **Measure verify and add its entry.** It reported $8.77 (Opus), and the cost block has no verify
     entry yet.
   - **Re-measure frame and design** only if their notes say they were taken early. Both say they
     were taken after the push.
   - **The rulings and the merge are the maintainer's**, so they get no entry.
   - **Find each transcript by its marker**, the prompt's first line on `main`:
     - `SPEC-165 — FRAME prompt`
     - `SPEC-165 — DESIGN prompt`
     - `SPEC-165 — BUILD prompt`
     - `SPEC-165 — VERIFY prompt`
     - `SPEC-165 — PUNCH LIST prompt`
   - **Use the transcript whose first user message holds the marker.** The orchestrator's transcript
     contains every marker, so a plain grep matches it too. If a cycle has two such transcripts,
     measure both and record one entry with their sum. Its note names both.
   - **Dedup by `.message.id`.** Count the three input counts once per id, and take the **MAX**
     `output_tokens`. Include any subagent transcripts under the session's `subagents/` folder.
   - **Price** at the model in `.message.model`: Sonnet $3/$15 per MTok, Opus $5/$25. cache_creation
     is ×1.25 the input rate and cache_read ×0.10.
   - **Recompute `cost.totals`** from every entry, your own included. Measure your own entry **after**
     your push. Run `just cost-audit` and quote the line that names SPEC-165.
7. **Mark ship `[x]`** with the merge SHA, PR #275, the date and the total cost.
8. **Advance and archive.** Run `just advance-cycle SPEC-165 ship`, then `just archive-spec SPEC-165`.
   - Read STAGE-060's SPEC-165 entry back. It should read
     `- [x] **SPEC-165** (merged <date>, PR #275) — [M] …`, in the style of the other shipped entries.
     Fix it by hand if not, and touch no other entry beyond step 4.
   - Recount the `**Count:**` line with the four greps it names, and show them.
     - Today it reads `5 resolved (4 shipped specs, 1 folded) / 1 active / 4 pending`.
     - Expect `6 resolved (5 shipped specs, 1 folded) / 0 active / 4 pending`, unless another session
       changed the stage meanwhile.
   - ⛔ Don't change STAGE-060's `status` or its reflection.
9. **Commit to `main` directly** (AGENTS §13).
   - Commit with
     `git commit -s -m "ship(SPEC-165): the watermark's fit — corrected, reflected, archived"` and
     the trailer `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. DCO sign-off is
     mandatory.
   - Push with `git fetch origin && git rebase origin/main && git push origin HEAD:main`. On a reject,
     rebase and push again.
   - A "Changes must be made through a pull request" notice can still mean the push landed. Check
     with `git ls-remote origin refs/heads/main`.
   - ⛔ **If a permission check refuses the push, stop and report.** Name the commits and the command
     for the maintainer to run, and don't claim the push happened.
   - Read back `git show --stat HEAD`.
   - Then measure your own cost. If it moved, amend nothing: push one more commit that updates only
     your `ship` entry and `cost.totals`.

## Guardrails
- ⛔ No version bump, tag, release or CHANGELOG edit.
- **Edits are limited.**
  - Don't edit code, tests, CI, HANDOFF, templates or any DEC, DEC-119 included.
  - In `guidance/`, edit only step 3's five `ideas.yaml` entries.
- Another session may push to `main` while you work. Rebase; never force.
- **Never poll CI,** and never write your own wait loop.
- **Shell traps:**
  - A piped command reports the pipe's exit code.
  - zsh doesn't word-split unquoted parameters.
  - zsh reads `$R:r…` as a modifier, so brace it (`${R}:`).
- `rtk` can truncate `grep`, so count with `/usr/bin/grep` or Python.
- Don't run `decisions-audit`: it takes over 3 minutes (step 3 files why). The pre-push hook's checks
  are enough.
- Write scratch files only in your session's scratchpad, never `/tmp`.
- **Budget ~40 exchanges.**

## Report back (your final message — it is pasted to the orchestrator)
Plain lists only. The first line is `SPEC-165 ship: archived — <commit SHA on main>`. Then:
- the merge SHA, date and merged head;
- step 2's changes, one line each, with the Design sentence, AC-7's bullet and the M6 and M12 entries
  quoted as they now read;
- the five `ideas.yaml` entries' ids and the validation line;
- the sentence added to the DOM entry;
- STAGE-060's SPEC-165 line as it now reads, and the recounted `**Count:**` line with its greps;
- the three reflection answers, one line each;
- any follow-up filed, or "none" and why;
- every cost entry you added or re-measured, old → new;
- `cost.totals` and the `just cost-audit` line;
- any template, constraint or DEC change you propose;
- your measured cost after your last push: input, cache_creation, cache_read, output, total tokens and
  dollars, each on its own line.
