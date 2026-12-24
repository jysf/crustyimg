# SPEC-172 — SHIP prompt: a tag publishes only a verified revision, and every archive is run first

Cycle: **ship**. The work is:
- bookkeeping;
- ticking the two runner-only ACs, from verify's scratch PR and the maintainer's branch tag;
- the negative-control list's new rows, from the punch list and the branch tag;
- STAGE-063's SPEC-172 entry and its Count line;
- one idea in `guidance/ideas.yaml`;
- a read of the first Pages deploy after the merge;
- the reflection, and every session's cost.

Fresh CLI session, own worktree, Sonnet:

```
just wt docs/spec-172-ship -- --model sonnet
```

The maintainer will paste your final message back to the orchestrator, so it must stand on its own.
**Write it as plain lists, not box-drawn tables.**

## Step 0 — check the merge, then get onto current `main`
1. Run `git fetch origin && git checkout --detach origin/main`.
2. ⛔ **Go on only if all of these hold.** Otherwise, stop and report.
   - **PR #294 is merged**, as `282110a0658af27a7911a629545eef9323049c5d` on 2026-12-24, with head
     `dfbda7e49d1647ea10ec4003d11369b5319500b6`. Check with
     `gh pr view 294 --json state,mergeCommit,mergedAt,headRefOid`. If the head differs, someone
     pushed after the orchestrator's check: stop and report.
   - **The timeline**
     (`projects/PROJ-011-surface-reach-and-predictability/specs/SPEC-172-a-tag-publishes-only-a-verified-revision-and-every-archive-is-run-first-timeline.md`)
     has frame, design, build, verify and punch list ticked `[x]`, and both branch tag and ship `[ ]`.
   - **The throwaway tag is gone:** `git ls-remote origin 'refs/tags/v0.0.0-gate.1*'` prints nothing,
     and `gh release view v0.0.0-gate.1` says the release is not found.
3. Confirm the work is on `main`, and quote each with `/usr/bin/grep -n`:
   - `dist-workspace.toml` names `./release-gate` and `./release-smoke`;
   - `.github/workflows/release.yml` has a job `custom-release-gate:` and a job `custom-release-smoke:`;
   - `scripts/check-release-pipeline.sh` has a check labelled `C9`;
   - `.github/workflows/publish-crates.yml` has a step named `Release gate self-test`.

## Read first
- `/AGENTS.md`: §4 (cost), §13 (ship bookkeeping lands on `main`), and §15 "During ship".
- **The spec in full**
  (`projects/PROJ-011-surface-reach-and-predictability/specs/SPEC-172-a-tag-publishes-only-a-verified-revision-and-every-archive-is-run-first.md`):
  - the Frame, with its maintainer questions;
  - the Design;
  - the ACs (AC-22 and AC-23 are still `[ ]`), the Failing Tests and `### Negative controls: one per
    condition, and who drives each`;
  - Build Completion, with its punch-list paragraph and reflection;
  - the cost block (frame, design and build only; totals are zero).
- **The timeline**, all of it.
- **STAGE-063** (`projects/PROJ-011-surface-reach-and-predictability/stages/STAGE-063-honest-output-and-the-0-8-3-release.md`):
  its `## Spec Backlog`, the SPEC-172 entry, the three items the SPEC-172 frame filed after it (rc.1's
  version, an x86_64-apple-darwin CI leg, build attestations), and the `**Count:**` line.
- **`docs/reviews/2026-12-13-revised-plan.md` §2.** SPEC-172 is blockers B1 and B2 of five for 0.9.0.
  Read it; don't edit it.
- **SPEC-171's `## Reflection (Ship)`** (in `specs/done/`), for the style.

## The facts to reflect on (frame to ship)
- **Frame (Opus, $5.04): GO at [M].**
  - It drove `dist generate --mode=ci` on six scratch copies. `plan-jobs` cannot stop `host`, because
    `host` accepts `skipped` from its needs. So the gate goes in `local-artifacts-jobs` and the smoke
    in `global-artifacts-jobs`, each with a clause in `host.if`.
  - It defined CI-green as the newest `main` push run, its latest attempt, every job `success`. A
    cancelled run with zero jobs had once passed a naive check.
  - It filed three items in STAGE-063 and asked five maintainer questions.
- **Maintainer rulings (2026-12-19), all as recommended:**
  - Q-M1: the gate in `local-artifacts-jobs`, the smoke in `global-artifacts-jobs`;
  - Q-M2: skipped is not green. The maintainer first asked whether this held up a docs-only release.
    It does not: every version bump touches `Cargo.toml` and runs full CI, so only a *later* docs-only
    commit is refused, and the refusal says to tag the release commit;
  - Q-M3: the maintainer runs the branch tag before merge;
  - Q-M4: fail fast;
  - Q-M5: B4 bumps to `0.9.0-rc.1`, and 0.9.0 gets a second bump.
- **Design (Opus, $10.12):** 24 ACs; rows G1–G24, S1–S15, P1–P9; new checks C8 (`host.if`) and C9 (the
  called workflows carry no `if:` or `continue-on-error`). It caught that the compare API accepts a
  short SHA, so the gate requires 40 hex. It drove every negative control red.
- **Build (Sonnet, $4.72, measured before its last commit):** draft PR #294, code at `c5d14d14`. Every
  harness went red against an always-pass stub first. Every mutant matched the spec's red set. Two
  slips that verify found:
  - C9 matched the smoke's run step by prefix only, so `|| true` appended to it still passed;
  - G6's `skipped:` assertion was dropped, which shrank GM3's red set to G5 alone.
- **Verify (Opus, $5.45, measured before its last turn): PUNCH LIST at `4d7f9258`, no claim items.**
  - Scratch PR #295 used the **feature branch** as its base, with `pr-run-mode = "upload"` (the
    SPEC-171 lesson, applied). Release run 50530617107: all four smoke legs printed `SMOKE OK` on
    `macos-15`, `macos-15-intel`, `ubuntu-22.04` and `windows-2022`. The gate's PR path read both APIs,
    printed `GATE: pull request, nothing decided.`, and printed `GATE PASSED` zero times. Closed, branch
    deleted.
  - Against the real API: `v0.8.2` and `4bd5e4d8` pass; `main`'s then-tip `d22088a1` is refused as
    docs-only; `1a1e7de0` gets two refusals.
  - It found that the release self-tests are not in any required check (step 5).
- **Punch list (Sonnet, about $1.27):** `36ed01bc`, `b87157cd`, `dfbda7e4`.
  - Verify's items: C9's exact smoke-step match (NC-C9h red), the three `(DEC-111)` comment ids
    dropped, the checklist's branch name.
  - The maintainer's four picks: G6's line restored (GM3 now turns G5 and G6 red), G25
    `tag-ref-on-branch-push`, S16 `checksum-ignored`, P10 `no-iend`.
  - Totals: gate 28 rows, smoke 20, PNG 10, pipeline 9 checks, each 0 failed. CI run 50536111004,
    `dry-run` job 155933322247. The orchestrator read the diff and CI; there was no re-verify.
- **Branch tag (maintainer, 2026-12-24, before merge): PASSED.** Tag `v0.0.0-gate.1` on throwaway
  commit `eeeeb7857d09facc608f535a035d8345ab23f7a0` (the branch was never pushed). Release run
  51674526072:
  - `plan` and the four `build-local-artifacts` legs succeeded;
  - `custom-release-gate / gate`: the self-test step passed, then the gate step failed with
    `GATE REFUSED: … is not an ancestor of main (compare status: diverged). Tag a commit on main.`,
    `GATE REFUSED: no ci.yml push run on main for …`, and `GATE: 2 refusal(s); nothing is published.`;
  - skipped: `custom-release-smoke`, `host`, `build-global-artifacts`, `custom-publish-crates`,
    `publish-homebrew-formula`, `custom-publish-npm`, `announce`;
  - no Release. The tag was deleted afterwards.

  The status read `diverged`, not `ahead`, because `main` had moved since the branch was cut. The
  checklist allowed either.
- **Merge:** PR #294 as `282110a0` on 2026-12-24.

## Do, in order
1. **Update the timeline.**
   - Mark the branch tag line `[x]` and give it the facts in one or two lines, in the style of the lines
     above it: 2026-12-24, run 51674526072, the gate refused twice (`diverged`, no `ci.yml` run), host
     and every publish job skipped, no Release, tag deleted.
   - After it, add a merge line: `- [x] **merge** (<date>, maintainer) — PR #294 as <merge SHA>, head
     dfbda7e4.` Take the date and SHA from `gh`.
   - Mark ship `[~]`.
2. **Complete the spec.** Find each target by its content. If a target no longer reads as described,
   skip that edit and report the text as it stands. Drive nothing.
   - **Tick AC-22** and append, inside the item: `Verify: scratch PR #295 (base = the feature branch),
     Release run 50530617107; four legs SMOKE OK, gate PR path nothing decided.`
   - **Tick AC-23** and append, inside the item: `Maintainer, 2026-12-24: tag v0.0.0-gate.1 on
     eeeeb785, Release run 51674526072; both refusals, host and every publish job skipped, no Release.`
   - **Negative controls** (the `### Negative controls: one per condition, and who drives each` list):
     after the last entry, add these rows in the same style, each marked "(added at ship)":
     - **C9 matched the smoke step by prefix (`|| true` passed):** fixed by the exact match; NC-C9h
       turns only C9 red (verify found it, the punch list fixed it).
     - **G25, S16 and P10, and G6's restored line:** each red under its own mutant only; GM3 now turns
       G5 and G6 red (punch list).
     - **NC-B1, end to end:** run 51674526072, both refusals, every downstream job skipped, no Release
       (maintainer, branch tag).
   - Nothing else in the spec's body changes, apart from the reflection and the cost block.
3. **STAGE-063.**
   - Rewrite the SPEC-172 entry's head in the style of SPEC-171's:
     `- [x] **SPEC-172** (merged <date>, PR #294) — [M] **0.9.0 blockers 1 and 2: …`. Keep its body
     text.
   - Leave the three items the SPEC-172 frame filed as they are.
4. **Do not edit** the revised plan or any other project file. The orchestrator tracks B1 and B2.
5. **File one idea** in `guidance/ideas.yaml`, following the format of the entries around it:
   - `id: release-self-tests-are-not-a-required-check`, `status: idea`,
     `source: "2026-12-19 SPEC-172 verify (PR #294)"`, `home: null`,
     `likely_home: "STAGE-063 Sprint 2 or PROJ-013"`, `gate: null`.
   - `title: "The release scripts' self-tests run in no required check"`.
   - `notes`: The gate, smoke, PNG, publish-guard and pipeline self-tests run only in
     `publish-crates.yml`'s `dry-run` job, which runs on a pull request only when one of its listed
     paths changes, and is not a required check (main requires the three `ci.yml` build/test legs). A
     PR can merge with those self-tests red. At tag time the gate job runs its own self-test before
     the gate, so a broken gate fails closed (run 51674526072); the smoke and PNG self-tests have no
     such step. Options: make `dry-run` required, which needs it to report on every PR rather than be
     path-filtered; or run the self-tests inside a required `ci.yml` leg. A branch-protection change
     is the maintainer's.
   - Before filing it, check that `gh api repos/jysf/crustyimg/branches/main/protection/required_status_checks --jq '.contexts'`
     still lists only the three `ci.yml` legs, and that `publish-crates.yml`'s `pull_request` trigger
     still has a `paths:` filter. Quote both. If either has changed, adjust the notes and say so.
   - Run `just ideas idea` and quote the line that names the new id.
6. **Read the first Pages deploy after the merge.** The build bumped `upload-pages-artifact` from
   v3 to v5, which no longer uploads dotfiles by default.
   - Run `gh run list --workflow pages.yml --branch main --limit 3 --json databaseId,headSha,conclusion,status`.
     Find the run for `282110a0` (or the first after it that ran).
   - If it has not finished, **do not wait**: report it as still running, with its id, and go on.
   - If it finished, quote its conclusion and the `deploy` job's conclusion. If it failed, quote the
     failing step's last 20 log lines and report it as a finding. Fix nothing.
   - Check that the published demo serves no path the old one did that starts with `.`: list the
     dotfiles under `demo/` (the path `pages.yml` uploads) on `main`, with `find demo -name '.*'`. Expect none.
7. **Write `## Reflection (Ship)`.** Make it outcome-focused, with three answers drawn only from the
   evidence.
   1. **What would I do differently?** Weigh at least these:
      - **C9's prefix match.** The design said "the exact run steps" for C9. The build matched the
        gate's step exactly and the smoke's by prefix. What in the design's text, or in the build's
        mutant list, would have caught that before verify? (The design drove NC-C9a–g; none appended
        to the smoke step.)
      - **G6's dropped assertion.** The build removed a line the design named, and reported it under
        "Deviations" as a small choice. Was that the right place to report it, and did verify catch it
        cheaply?
      - **The SPEC-171 lesson, applied.** The verify prompt named the feature branch as the scratch
        PR's base, and the four smoke legs were proven on CI first time. Say what that cost against
        SPEC-171's miss.
      - **The branch tag ran after the punch list,** five days after verify. Say whether anything in
        that gap could have changed the result (it read `diverged`, not `ahead`).
      - **Cost.** Give the total through ship. Compare it with SPEC-171 ($31.42) and SPEC-169
        ($14.18), and say where the money went. The design was the largest single session.
   2. **Does any template, constraint or decision need updating?** Candidates:
      - "when a check compares against an exact text for one item, its mutants include an append to
        every item it covers";
      - "a build that removes an assertion the design named reports it as a deviation, with its effect
        on a mutant's red set".

      Check AGENTS §15–16, HANDOFF and `guidance/` first, and say which of these something already
      covers. **Propose; don't apply.**
   3. **A follow-up spec?** The three frame items (rc.1's version, the x86_64-apple-darwin CI leg,
      build attestations) are already filed in STAGE-063, and step 5's idea is filed. Say whether the
      evidence argues for any other, but file nothing. B4 and B5 are the orchestrator's to schedule.
8. **Cost.** Every session needs an entry in `cost.sessions`: frame, design, build, verify,
   `punchlist`, and your own `ship`.
   - **Leave frame and design as recorded.**
   - **Re-measure build.** Its $4.72 was taken before its last commit. Measure the whole session.
   - **Add verify's entry.** Its $5.45 was taken before its last turn, so measure the whole session.
   - **Add the punch list's entry** (about $1.27 reported, Sonnet, `cycle: punchlist`). Measure it.
   - **The rulings, the branch tag and the merge** get no entry. They were the maintainer's, plus the
     orchestrator's main session.
   - **Find each transcript by its worktree slug:**
     - `feat-spec-172-release-gate` (build), which contains `SPEC-172 — BUILD prompt`;
     - `verify-spec-172` (verify), which contains `SPEC-172 — VERIFY prompt`;
     - `punch-spec-172` (punch list), which contains `SPEC-172 — PUNCH LIST prompt`.

     Use `find ~/.claude/projects -name '*.jsonl' -path '*<slug>*'`. Check each transcript for its
     string. If a heading in a prompt file differs from the string listed here, match the prompt
     file's heading.
   - **Dedup by `.message.id`.** Count the three input counts once per id, and take the **MAX**
     `output_tokens`. Include any subagent transcripts under the session's `subagents/` folder.
   - **Price** at `.message.model`: Sonnet $3/$15 per MTok, Opus $5/$25, Haiku $1/$5. cache_creation
     is ×1.25 the input rate and cache_read ×0.10.
   - **Recompute `cost.totals`** from every entry, your own included. Measure your own entry **after**
     your push. Run `just cost-audit` and quote its line.
9. **Mark ship `[x]`** with the merge SHA, PR #294, the date and the total cost.
10. **Advance and archive.** Run `just advance-cycle SPEC-172 ship`, then `just archive-spec SPEC-172`.
    The front matter still reads `cycle: verify`; if `advance-cycle` refuses to skip from verify to
    ship, run it for each cycle in turn and report each line.
    - Read STAGE-063's SPEC-172 entry back. `archive-spec` may rewrite it; fix it by hand if needed, and
      touch no other entry.
    - Recount the `**Count:**` line from grep counts of the backlog checkboxes above
      `### Items carried`, as its own text describes. Show the greps.
      - Today it reads `9 shipped + 3 folded into SPEC-150 / 1 active (SPEC-172, framed) / **19 pending**`,
        from 32 in total, 12 ticked, 20 open.
      - Expect `10 shipped + 3 folded into SPEC-150 / 0 active / **19 pending**`, from 32 in total, 13
        ticked, 19 open, unless another session changed the stage meanwhile. Update its "Re-derived"
        sentence to today's date and counts.
    - ⛔ Don't change STAGE-063's `status` or its reflection.
11. **Commit to `main` directly** (AGENTS §13). Each step below is **its own tool call**: never chain
    the commit, the rebase and the push into one command, and never pipe a push through `tail` or
    `head`.
    1. Commit with `git commit -s -m "ship(SPEC-172): the verified-revision release gate and archive
       smoke — reflected, archived"` and the trailer
       `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. DCO sign-off is mandatory.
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
- ⛔ No version bump, tag, release or CHANGELOG edit. 0.9.0 still waits on B4 and B5. **Never push a
  tag**, not even a throwaway one: the branch tag is done.
- **Edits are limited** to:
  - the spec and its timeline;
  - `guidance/ideas.yaml` (step 5's one entry);
  - STAGE-063 (the SPEC-172 line and the Count line).

  Don't edit code, scripts, tests, CI, `dist-workspace.toml`, the `justfile`, AGENTS, HANDOFF,
  templates, the revised plan, RELEASING.md or any DEC.
- Another session may push to `main` while you work. Rebase; never force.
- **Never poll CI,** and never write your own wait loop. Step 6 reads the Pages run once.
- **Shell traps:**
  - a piped command reports the pipe's exit code;
  - zsh doesn't word-split unquoted parameters;
  - brace `${R}:`.
- `rtk` can truncate `grep`, so count with `/usr/bin/grep` or Python.
- Don't run `decisions-audit`: it takes over 3 minutes. The pre-push hook's checks are enough.
- Write scratch files only in your session's scratchpad, never `/tmp`.
- **Budget ~35 exchanges.**

## Report back (your final message — it is pasted to the orchestrator)
Plain lists only. The first line is `SPEC-172 ship: archived — <commit SHA on main>`. Then:
- the merge SHA, date and merged head;
- step 0's four quoted grep lines, and the tag check;
- step 2's changes, one line each;
- the new idea's id, the two quoted checks, and the `just ideas idea` line;
- the Pages run: id, SHA, conclusion (or "still running"), and the dotfile check;
- STAGE-063's SPEC-172 line as it now reads, and the recounted `**Count:**` line with its greps;
- the three reflection answers, one line each;
- every cost entry you added or re-measured, old → new;
- `cost.totals` and the `just cost-audit` line;
- any template, constraint or DEC change you propose;
- any push that was refused, with its exact command;
- your measured cost after your last push: input, cache_creation, cache_read, output, total tokens and
  dollars, each on its own line.
