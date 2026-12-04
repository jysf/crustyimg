# SPEC-168 — SHIP prompt: make H14 hold on CI

Cycle: **ship**. The work is:
- bookkeeping;
- two wording corrections verify asked for, and two mutation rows to add;
- one idea in `guidance/ideas.yaml`;
- the reflection, and every session's cost.

Fresh CLI session, own worktree, Sonnet:

```
just wt docs/spec-168-ship -- --model sonnet
```

The maintainer will paste your final message back to the orchestrator, so it must stand on its own.
**Write it as plain lists, not box-drawn tables.**

## Step 0 — check the merge, then get onto current `main`
1. Run `git fetch origin && git checkout --detach origin/main`.
2. ⛔ **Go on only if all of these hold.** Otherwise, stop and report.
   - **PR #281 is merged** as `424b5a76`, 2026-12-04 20:35 UTC, head `41973078`. Check with
     `gh pr view 281 --json state,mergeCommit,mergedAt,headRefOid`.
   - Verify approved `12175c44`. The merged head `41973078` is GitHub's "Update branch" merge of
     `main` into the branch. `git log --first-parent --no-merges --oneline 12175c44..41973078` must list
     nothing, and `git diff 12175c44 41973078 -- tests integrations` must be empty.
   - **The timeline**
     (`projects/PROJ-017-geometry-as-recipe-steps/specs/SPEC-168-make-h14-hold-on-ci-timeline.md`) has
     frame, design, build and verify ticked `[x]`, and ship `[ ]`.
3. Confirm the work is on `main`: `tests/ddphotos_page.mjs` has `const ORDER` and
   `async function replyBeforePlan`, and the spec's `## Build Completion` is filled in.

## Read first
- `/AGENTS.md` §4 (cost), §13 (ship bookkeeping lands on `main`) and §15 "During ship".
- **The spec in full** (`projects/PROJ-017-geometry-as-recipe-steps/specs/SPEC-168-make-h14-hold-on-ci.md`):
  the Frame and its "Maintainer rulings (2026-12-04)", the Design (calls, code, coverage map, mutation
  table), the ACs, Build Completion with its reflection, the cost block.
- **The timeline**, all of it. Its verify line summarizes the approval.
- **STAGE-060's `## Spec Backlog`** and its `**Count:**` line
  (`projects/PROJ-017-geometry-as-recipe-steps/stages/STAGE-060-ddphotos-edit-page-crops-and-straightens.md`).
- **SPEC-167's `## Reflection (Ship)`** (in `specs/done/`). It proposed three new rules and listed
  SPEC-166's six as still unapplied.

## The facts to reflect on (frame to ship)
- **Frame (Opus, $6.11): GO at [S].** `took` is all worker time; CI runs it at about 1.9× the Mac, so
  W's PNG at 400 px sat on the 200 ms bound: 8 of 14 CI runs red. A probe PR (#280, closed unmerged)
  measured CI's split. Four fixes driven; recommended T at 400 px PNG with an order guard (CI margin
  172–178 ms). It found half of a PNG make is scoring a lossless copy (filed as an idea).
- **Rulings (2026-12-04):** the recommended fix; **a separate design cycle**, though the frame
  recommended folding it into build; keep H14.
- **Design (Opus, $6.31).** Six calls; an `ORDER` log injected only in H14's document; the guard is
  "the reply landed before the first plan posted after the make". Found M7b's red set is now 7 rows,
  not 4 (SPEC-167 added C4, H22, H23). Every mutant checked with `cmp` and a byte count before its run
  was read; one copy came out identical (zsh's `echo` broke the JSON) and `cmp` caught it. The spec
  said the diff would be "50 lines added".
- **Build (Sonnet, $1.86 at its last turn; the spec's entry says $1.69, measured before its own cost
  commit).** PR #281, +52 −16. Every mutant matched. It explained the 52-vs-50 gap as "the blank line
  before H20, which the paste ate and I restored". CI margin 178 ms.
- **Verify (Opus, $3.15): APPROVED at `12175c44`.** The blocks were pasted byte for byte, and **no
  blank line was added**: the spec's "50" was a miscount (39 + 13 = 52), and the build's explanation
  was wrong. The guard flips at a reply near +200 ms and nowhere else (held 170 ms passes, 190 ms red).
  Two of its own mutants: HF (the last plan instead of the first, equivalent here) and HA (the
  listener added after the make, which reaches "the copy's reply never came back", a message the
  design called unreachable). Second CI run: margin 176 ms.
- **The merge.** The maintainer clicked "Update branch" before merging, so the merged head is a merge
  commit over the approved one, with no code change.

## Do, in order
1. **Update the timeline.**
   - Add a merge line after the verify line: `- [x] **merge** (2026-12-04, maintainer) — PR #281 as
     424b5a76, head 41973078 ("Update branch" over the approved 12175c44; no code change).` Check it
     against `gh`.
   - Mark ship `[~]`.
2. **Correct the spec**, and mark each change `(corrected at ship)` in place. Find each target by its
   content. If a target no longer reads as quoted here, skip that edit and report the text as it
   stands. Drive nothing.
   - **"50 lines added"**, twice: in the Design (around "The whole diff against `main` is two hunks, 50
     lines added and 16 removed") and in Notes for the Implementer (`two hunks, 50 lines added and 16
     removed`). Make each "52 lines added (39 in the helper's hunk, 13 in H14's)".
   - **The build reflection's explanation.** The answer that says the 50 "is 52 once the blank line
     before H20 is kept": strike that clause through (`~~…~~`) and add "(corrected at ship: verify
     found the blocks pasted byte for byte and no blank line added; the spec's 50 was a miscount)".
     Leave the rest of that answer.
   - **The coverage map's "No make posted / no reply logged"** entry. It says both are unreachable as
     a row message because `settle` waits first. Rewrite it: "No reply logged: reachable when the
     listener is attached after the make (verify's HA: `the copy's reply never came back`); on the
     real row it can't happen, because the listener is attached on Make's own plan, which `makeCopy`
     always posts before the make. No make posted: not driven." Keep the entry's place.
   - **The mutation table: add two rows** after the last one, in the same style, from verify:
     - **HF, the last plan after the make instead of the first** (`posts.slice(i + 1).find(` →
       `posts.slice(i + 1).findLast(`): green, 58 rows, H14 187/14 ms. Equivalent on this row: exactly
       one plan follows the make. "(added at ship, driven by verify)".
     - **HA, the listener added on the first post after the make**: red, H14 only, `the copy's reply
       never came back`. "(added at ship, driven by verify)".
   - The ACs are already ticked. Leave them.
   Nothing else in the spec's body changes, apart from the reflection and the cost block.
3. **File one idea** in `guidance/ideas.yaml`, following the format of the entries around it:
   - `id: page-check-margin-warnings`, `status: proposed`, `source: "2026-12-04 SPEC-168 verify (PR
     #281)"`, `home: null`, `likely_home: "PROJ-017 STAGE-060"`, `gate: null`.
   - `title: "Page check: warn when a row passes on a thin margin"`.
   - `notes`: (1) assert: H14 passes at any positive margin; SPEC-168's AC2 said a margin under 100 ms
     would be "reported as a finding", but only a person reading the line would see it. Print or flag
     a margin under a stated bar. CI read 176–178 ms; the row flips when the copy alone nears 200 ms,
     about 8× CI's make time. (2) wording: H14's comment says the copy "is made in a few tens of
     milliseconds", which the row doesn't assert; measured 11–21 ms on the Mac and 22–25 ms on CI.
     Both are verify's optional cleanups; neither is a defect.
   - Run `just ideas proposed` and quote the line that names the new id.
4. **Write `## Reflection (Ship)`.** Outcome-focused: three answers, drawn only from the evidence.
   1. **What would I do differently?** Weigh at least these:
      - **The separate design cycle.** The frame had prototyped and driven the fix and recommended
        folding design into build; the maintainer ruled a separate design. Design cost $6.31 and found
        M7b's red set had grown to 7 rows, the `ORDER` scoping, and a `cmp`-caught identical copy;
        build then cost $1.86 with no deviation. Say what the evidence shows the design cycle bought,
        and nothing more.
      - **The probe PR.** A frame pushed code to measure CI. It answered the question the Mac
        couldn't. Was it the right tool, and what should a frame prompt say about it next time?
      - **The "50 lines added" miscount**, and the build's explanation of the gap, which verify found
        false. A build that explains a mismatch with a story it didn't check: what would have caught
        it (the build pasting a diff of the blocks against the file, as verify did)?
      - **SPEC-167's three proposals** ("a row whose literal depends on layout asserts the layout fact
        first"; "read a mutant only after `cmp` shows the copy differs"; "no time bound on a CPU
        encode on a shared runner without a measured margin there"): did this spec follow each, and
        did it help? The `cmp` rule caught a real identical copy here.
      - **Cost.** Total through verify, against SPEC-167's [M] and SPEC-166's [S].
   2. **Does any template, constraint or decision need updating?** Candidates:
      - SPEC-166's (i)–(vi) and SPEC-167's three, still unapplied. Say which this spec adds evidence to.
      - New: "A build that finds a mismatch with the spec shows the check that explains it, or reports
        it unexplained."
      - New: "A frame may push one probe branch, as a draft PR closed unmerged, when the question
        can only be answered on CI."
      Check AGENTS §15–16, HANDOFF, `guidance/` and both earlier reflections first. Say which of these
      already covers each. **Propose; don't apply.**
   3. **A follow-up spec?** The idea in step 3, and the frame's
      `edit-page-png-make-scores-a-lossless-copy`. STAGE-060's remaining entries are Straighten
      (waits for STAGE-059), the test-bed round and the slim-wasm gate. File nothing else unless the
      evidence names a gap they don't cover.
5. **Cost.** Every session needs an entry in `cost.sessions`: frame, design, build, verify, and your
   own `ship`.
   - **Re-measure build.** Its entry ($1.69, 3,807,259 tokens) was taken before its own cost commit;
     it reported $1.86 and 4,276,182 tokens at its last turn. Record what you measure.
   - **Add verify's entry.** It reported $3.15 and 3,777,856 tokens (Opus, 34 messages). Measure it.
   - **Leave frame and design** as recorded; their notes say they exclude only their own cost commit's
     turn.
   - **The rulings, the probe PR's CI and the merge** get no entry.
   - **Find each transcript by its worktree slug**, since each session's first message is a short
     paste line: `test-spec-168-h14-order-guard` (build) and `verify-spec-168` (verify). Confirm each
     contains `SPEC-168 — BUILD prompt` or `SPEC-168 — VERIFY prompt`. Use
     `find ~/.claude/projects -name '*.jsonl' -path '*<slug>*'`.
   - **Dedup by `.message.id`.** Count the three input counts once per id, and take the **MAX**
     `output_tokens`. Include any subagent transcripts under the session's `subagents/` folder.
   - **Price** at `.message.model`: Sonnet $3/$15 per MTok, Opus $5/$25. cache_creation is ×1.25 the
     input rate and cache_read ×0.10.
   - **Recompute `cost.totals`** from every entry, your own included. Measure your own entry **after**
     your push. Run `just cost-audit` and quote its line.
6. **Mark ship `[x]`** with the merge SHA, PR #281, the date and the total cost.
7. **Advance and archive.** Run `just advance-cycle SPEC-168 ship`, then `just archive-spec SPEC-168`.
   - Read STAGE-060's SPEC-168 entry back. It should read
     `- [x] **SPEC-168** (merged 2026-12-04, PR #281) — [S] …`, in the style of the other shipped
     entries. `archive-spec` didn't rewrite SPEC-167's; fix it by hand if needed, and touch no other
     entry.
   - Recount the `**Count:**` line with the four greps it names, and show them.
     - Today it reads `8 resolved (7 shipped specs, 1 folded) / 1 active / 3 pending`.
     - Expect `9 resolved (8 shipped specs, 1 folded) / 0 active / 3 pending`, unless another session
       changed the stage meanwhile.
   - ⛔ Don't change STAGE-060's `status` or its reflection.
8. **Commit to `main` directly** (AGENTS §13). Each step below is **its own tool call**: never chain
   the commit, the rebase and the push into one command, and never pipe a push through `tail` or
   `head`.
   1. Commit with `git commit -s -m "ship(SPEC-168): make H14 hold on CI — corrected, reflected,
      archived"` and the trailer `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. DCO
      sign-off is mandatory.
   2. Run `git fetch origin`, then `git rebase origin/main`. You push only to `main`, so this rebase is
      safe.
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
  STAGE-060 (the SPEC-168 line and the Count line). Don't edit code, tests (H14's comment included), CI,
  HANDOFF, templates or any DEC.
- Another session may push to `main` while you work. Rebase; never force.
- **Never poll CI,** and never write your own wait loop.
- **Shell traps:** a piped command reports the pipe's exit code; zsh doesn't word-split unquoted
  parameters; brace `${R}:`.
- `rtk` can truncate `grep`, so count with `/usr/bin/grep` or Python.
- Don't run `decisions-audit`: it takes over 3 minutes. The pre-push hook's checks are enough.
- Write scratch files only in your session's scratchpad, never `/tmp`.
- **Budget ~35 exchanges.**

## Report back (your final message — it is pasted to the orchestrator)
Plain lists only. The first line is `SPEC-168 ship: archived — <commit SHA on main>`. Then:
- the merge SHA, date and merged head, and the `12175c44..41973078` check;
- step 2's changes, one line each;
- the new idea's id and the `just ideas proposed` line;
- STAGE-060's SPEC-168 line as it now reads, and the recounted `**Count:**` line with its greps;
- the three reflection answers, one line each;
- every cost entry you added or re-measured, old → new;
- `cost.totals` and the `just cost-audit` line;
- any template, constraint or DEC change you propose;
- any push that was refused, with its exact command;
- your measured cost after your last push: input, cache_creation, cache_read, output, total tokens and
  dollars, each on its own line.
