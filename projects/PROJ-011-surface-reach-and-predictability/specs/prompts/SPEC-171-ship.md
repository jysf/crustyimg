# SPEC-171 — SHIP prompt: the build cache's identity (svg and an output epoch)

Cycle: **ship**. The work is:
- bookkeeping;
- the negative-control list's new rows, from verify and the punch list;
- STAGE-063's SPEC-171 entry and its Count line;
- one idea in `guidance/ideas.yaml`;
- the reflection, and every session's cost.

Fresh CLI session, own worktree, Sonnet:

```
just wt docs/spec-171-ship -- --model sonnet
```

The maintainer will paste your final message back to the orchestrator, so it must stand on its own.
**Write it as plain lists, not box-drawn tables.**

## Step 0 — check the merge, then get onto current `main`
1. Run `git fetch origin && git checkout --detach origin/main`.
2. ⛔ **Go on only if all of these hold.** Otherwise, stop and report.
   - **PR #289 is merged**, with head `1ad2666d5856a3aea3c9906320ab58f5a6d6bb7e`. Check with
     `gh pr view 289 --json state,mergeCommit,mergedAt,headRefOid`, and note the merge SHA and date.
     If the head differs, someone pushed after the orchestrator's check: stop and report.
   - CI passed at that head (run 50428967084).
   - **The timeline**
     (`projects/PROJ-011-surface-reach-and-predictability/specs/SPEC-171-the-build-cache-s-identity-svg-and-an-output-epoch-timeline.md`)
     has frame, design, build, verify and punch list ticked `[x]`, and ship `[ ]`.
3. Confirm the work is on `main`, and quote each with `/usr/bin/grep -n`:
   - `src/build/cache.rs` has `pub const OUTPUT_EPOCH: u32 = 1;`;
   - `scripts/check-output-epoch.sh` exists;
   - `.github/workflows/ci.yml` has a step named `Output epoch moves with the goldens`;
   - `src/cli/build.rs` has `if !d.changes.is_empty()`.

## Read first
- `/AGENTS.md`: §4 (cost), §13 (ship bookkeeping lands on `main`), and §15 "During ship". Also
  read §15's new "Output epoch" subsection, which this spec added.
- **The spec in full**
  (`projects/PROJ-011-surface-reach-and-predictability/specs/SPEC-171-the-build-cache-s-identity-svg-and-an-output-epoch.md`):
  - the Frame, with its maintainer rulings;
  - the Design;
  - the ACs, the Failing Tests and the negative controls;
  - Build Completion, with its punch-list paragraph and reflection;
  - the cost block.
- **The timeline**, all of it.
- **STAGE-063** (`projects/PROJ-011-surface-reach-and-predictability/stages/STAGE-063-honest-output-and-the-0-8-3-release.md`):
  its `## Spec Backlog`, the SPEC-171 entry, the unscheduled "Byte guards that the output epoch
  cannot see" item, and the `**Count:**` line.
- **`docs/reviews/2026-12-13-revised-plan.md` §2.** SPEC-171 is blocker B3 of five for 0.9.0.
  Read it; don't edit it.
- **SPEC-162's `## Reflection (Ship)`** (in `specs/done/`), for the style.

## The facts to reflect on (frame to ship)
- **Frame (Opus, $6.27): GO at [S].**
  - D1: a no-SVG binary exits 6 on a cold build and 0 once a default build filled the cache.
  - D2: a `main` build reused 0.8.2's cache entry.
  - It filed the byte-guards item.
  - Its plan for seeding D1 turned out vacuous, because the lean leg lacks `avif` too. Design caught
    that.
- **Maintainer rulings (2026-12-17), all as recommended:**
  - the recorded golden digest goes into the key, plus a CI base-diff step on a required leg;
  - `--check` names a tool change, with exit 7 unchanged;
  - no extra byte guards in this spec;
  - no `CACHE_SCHEMA_VERSION` bump: amend DEC-058 instead;
  - an added golden needs no epoch raise (`--diff-filter=a`);
  - the builder is Sonnet and the verifier Opus.
- **Design (Opus, $7.34):** 12 ACs and 12 failing tests. FT-7 (no-SVG D1) is lean-only and
  advisory; FT-1, FT-2, FT-4 and FT-8 cover a dropped `svg` on the required legs.
- **Build (Sonnet, $6.44, measured before its last docs push):** draft PR #289. All 12 FTs went red,
  then green. Eight mutants driven; R1–R8 identical under sh and dash. Four deviations, none a
  finding.
- **Verify (Opus, $7.22, measured before its last turn): PUNCH LIST at `60d77944`.** Every number
  the build reported reproduced. Verify drove:
  - renames and copies;
  - the push-to-`main` path, locally, under git protocol v2;
  - a stale branch;
  - FT-12's stand-in against a real 0.8.2 lockfile.

  Its scratch PR #290 targeted `main`, which had no epoch line. The base read as 0, the step printed
  `0 -> 1: ok`, and so AC-8's CI red path was not proven. **The verify prompt told it to open that
  PR without saying which base would let the step go red.** That is the orchestrator's miss, and
  the idea in step 5 records it.
- **Punch list (Sonnet, $1.99):** `62bee5b9` + `1ad2666d`.
  - Verify's three items: the AC-8 proof, the corpus README rule, the AGENTS build-side pointer.
  - The maintainer's four picks:
    - the stale-branch message;
    - DEC-059's revisit trigger;
    - the CHANGELOG exit codes;
    - the note line printed only on drift, with a new test that is red before the fix and green
      after.
  - Scratch PR #291, based on the feature branch, failed the step on CI: run 50427629142, job
    155593092553.
  - Default 1474 passed, lean 1408. The orchestrator read the diff and CI; there was no re-verify.
- **Not taken, by ruling:** a pinned literal digest row in FT-6. Today a normalization change is
  caught only by FT-5's recorded value. Verify's own mutant showed that.

## Do, in order
1. **Update the timeline.**
   - After the punch-list line, add a merge line: `- [x] **merge** (<date>, maintainer) — PR #289 as
     <merge SHA>, head 1ad2666d.` Take the date and SHA from `gh`.
   - Mark ship `[~]`.
2. **Complete the spec.** Find each target by its content. If a target no longer reads as described,
   skip that edit and report the text as it stands. Drive nothing.
   - **Negative controls** (the `### Negative controls (one per independent condition)` list): after
     the last entry, add these rows in the same style, each marked "(added at ship)":
     - **`corpus_digest` drops the file-name length prefix:** only FT-5 red, new digest
       `c79f2247…`; FT-6 stays green (verify).
     - **The `--check` note's drift condition reverted to always print:** only
       `check_prints_no_note_when_the_env_differs_but_nothing_drifted` red, 13 of 14 in `build_lock`
       pass (punch list).
     - **NC4 on CI:** green against `main` (#290, base epoch 0); red against the feature branch (#291,
       run 50427629142, job 155593092553). A red step ends the leg before its Test step, so FT-5's
       green on the same commit was shown locally (verify and punch list).
   - The ACs are already ticked. Leave them.

   Nothing else in the spec's body changes, apart from the reflection and the cost block.
3. **STAGE-063.**
   - Rewrite the SPEC-171 entry's head in the style of SPEC-162's:
     `- [x] **SPEC-171** (merged <date>, PR #289) — [S] **0.9.0 blocker 3: …`. Keep its body text.
   - Leave the byte-guards item as it is.
4. **Do not edit** the revised plan or any other project file. The orchestrator tracks B3's state.
5. **File one idea** in `guidance/ideas.yaml`, following the format of the entries around it:
   - `id: scratch-pr-base-must-carry-the-guard`, `status: proposed`,
     `source: "2026-12-17 SPEC-171 verify (PR #289, scratch PR #290)"`, `home: null`,
     `likely_home: "templates / cycle prompts"`, `gate: null`.
   - `title: "A scratch PR that proves a base-diff guard red must target a base that already has the guard"`.
   - `notes`: The guard compares a PR against its base. A scratch PR into a base without the guard (or
     at its pre-guard value) cannot go red: SPEC-171's printed `0 -> 1: ok` against `main`. Target the
     feature branch instead (CI's `pull_request` trigger has no branch filter), or prove it after
     merge. A red step that ends a leg also means no same-leg test result; prove the companion test
     locally. Proposed for the verify-prompt template, not yet applied.
   - Run `just ideas proposed` and quote the line that names the new id.
6. **Write `## Reflection (Ship)`.** Make it outcome-focused, with three answers drawn only from the
   evidence.
   1. **What would I do differently?** Weigh at least these:
      - **The scratch PR's base.** Two prompts (the design's Failing Tests "CI" block and the verify
        prompt) asked for a scratch PR without naming a base that could fail. What would have caught
        it before verify spent the run?
      - **"FT-5 green on the same leg"** was asked for, but can never hold when the step is red, since
        the step runs before the toolchain install. Say what a design should check before it asks a
        CI run for two results.
      - **The vacuous D1 seeding plan at frame**, caught at design. Was it caught cheaply enough?
      - **Cost.** Give the total through the punch list. Compare it with SPEC-169's ($14.18) and
        SPEC-162's, and say where the money went: verify and build were each about a quarter.
   2. **Does any template, constraint or decision need updating?** Candidates:
      - the idea in step 5, for the verify-prompt template;
      - "a CI step that can end a leg makes same-leg results unavailable; ask for them locally".

      Check AGENTS §15–16, HANDOFF and `guidance/` first, and say which of these something already
      covers. **Propose; don't apply.**
   3. **A follow-up spec?** The byte-guards item is already filed in STAGE-063. FT-6's literal-digest
      row was declined. Say whether the evidence argues for revisiting it, but file nothing. The
      next 0.9.0 blockers (B1+B2, B4) are the orchestrator's to schedule.
7. **Cost.** Every session needs an entry in `cost.sessions`: frame, design, build, verify,
   `punchlist`, and your own `ship`.
   - **Leave frame and design as recorded.**
   - **Re-measure build.** Its $6.44 was taken before its last docs push. Measure the whole session.
   - **Add verify's entry.** Its $7.22 was taken before its last turn, so measure the whole session.
   - **Add the punch list's entry** ($1.99 reported, Sonnet, `cycle: punchlist`). Measure it.
   - **The rulings and the merge** get no entry.
   - **Find each transcript by its worktree slug:**
     - `feat-spec-171-cache-identity` (build), which contains `SPEC-171 — BUILD prompt`;
     - `verify-spec-171` (verify), which contains `SPEC-171 — VERIFY prompt`;
     - `punch-spec-171` (punch list), which contains `SPEC-171 — PUNCH LIST prompt`.

     Use `find ~/.claude/projects -name '*.jsonl' -path '*<slug>*'`. Check each transcript for its
     string. If a heading in a prompt file differs from the string listed here, match the prompt
     file's heading.
   - **Dedup by `.message.id`.** Count the three input counts once per id, and take the **MAX**
     `output_tokens`. Include any subagent transcripts under the session's `subagents/` folder.
   - **Price** at `.message.model`: Sonnet $3/$15 per MTok, Opus $5/$25. cache_creation is ×1.25 the
     input rate and cache_read ×0.10.
   - **Recompute `cost.totals`** from every entry, your own included. Measure your own entry **after**
     your push. Run `just cost-audit` and quote its line.
8. **Mark ship `[x]`** with the merge SHA, PR #289, the date and the total cost.
9. **Advance and archive.** Run `just advance-cycle SPEC-171 ship`, then `just archive-spec SPEC-171`.
   - Read STAGE-063's SPEC-171 entry back. `archive-spec` may rewrite it; fix it by hand if needed, and
     touch no other entry.
   - Recount the `**Count:**` line from grep counts of the backlog checkboxes above
     `### Items carried`, as its own text describes. Show the greps.
     - Today it reads `8 shipped + 3 folded into SPEC-150 / 1 active (SPEC-171, in design) / **16 pending**`.
     - Expect `9 shipped + 3 folded into SPEC-150 / 0 active / **16 pending**`, unless another session
       changed the stage meanwhile. Update its "Re-derived" sentence to today's date and counts.
   - ⛔ Don't change STAGE-063's `status` or its reflection.
10. **Commit to `main` directly** (AGENTS §13). Each step below is **its own tool call**: never chain
    the commit, the rebase and the push into one command, and never pipe a push through `tail` or
    `head`.
    1. Commit with `git commit -s -m "ship(SPEC-171): the build cache's identity — reflected,
       archived"` and the trailer `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. DCO
       sign-off is mandatory.
    2. Run `git fetch origin`, then `git rebase origin/main`. You push only to `main`, so this rebase
       is safe.
    3. Run `git push origin HEAD:main` on its own, with nothing before or after it. If it's rejected
       for being behind, repeat 2 and 3.
    4. A "Changes must be made through a pull request" notice can still mean the push landed. Check
       with `git ls-remote origin refs/heads/main`.
    5. ⛔ **If a permission check refuses the push, stop and report.** Name the commits and the command
       for the maintainer to run. Don't retry it in another form, and don't claim the push happened.
    6. Read back `git show --stat HEAD`.
    7. Then measure your own cost. If it moved, amend nothing: push one more commit that updates only
       your `ship` entry and `cost.totals`, with the same separate calls.

## Guardrails
- ⛔ No version bump, tag, release or CHANGELOG edit. 0.9.0 still waits on B1, B2, B4 and B5.
- **Edits are limited** to:
  - the spec and its timeline;
  - `guidance/ideas.yaml` (step 5's one entry);
  - STAGE-063 (the SPEC-171 line and the Count line).

  Don't edit code, scripts, tests, CI, the `justfile`, AGENTS, HANDOFF, templates, the revised plan or
  any DEC.
- Another session may push to `main` while you work. Rebase; never force.
- **Never poll CI,** and never write your own wait loop.
- **Shell traps:**
  - a piped command reports the pipe's exit code;
  - zsh doesn't word-split unquoted parameters;
  - brace `${R}:`.
- `rtk` can truncate `grep`, so count with `/usr/bin/grep` or Python.
- Don't run `decisions-audit`: it takes over 3 minutes. The pre-push hook's checks are enough.
- Write scratch files only in your session's scratchpad, never `/tmp`.
- **Budget ~35 exchanges.**

## Report back (your final message — it is pasted to the orchestrator)
Plain lists only. The first line is `SPEC-171 ship: archived — <commit SHA on main>`. Then:
- the merge SHA, date and merged head;
- step 0's four quoted grep lines;
- step 2's changes, one line each;
- the new idea's id and the `just ideas proposed` line;
- STAGE-063's SPEC-171 line as it now reads, and the recounted `**Count:**` line with its greps;
- the three reflection answers, one line each;
- every cost entry you added or re-measured, old → new;
- `cost.totals` and the `just cost-audit` line;
- any template, constraint or DEC change you propose;
- any push that was refused, with its exact command;
- your measured cost after your last push: input, cache_creation, cache_read, output, total tokens and
  dollars, each on its own line.
