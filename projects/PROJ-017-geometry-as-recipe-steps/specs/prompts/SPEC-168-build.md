# SPEC-168 — BUILD prompt: make H14 hold on CI

Cycle: **build**. Fresh CLI session, own worktree, **Sonnet**:

```
just wt test/spec-168-h14-order-guard -- --model sonnet
```

The spec is `projects/PROJ-017-geometry-as-recipe-steps/specs/SPEC-168-make-h14-hold-on-ci.md`, at
`cycle: build`. Its design is complete and driven: the code you paste, the ten ACs, the three red-first
runs, every mutant edit quoted, and the scratch layout. **Apply it; don't redesign it.** If something in
the spec doesn't match the file as it is, stop and report rather than improvise.

The maintainer will paste your final message back to the orchestrator, so it must stand on its own.
**Write it as plain lists, not box-drawn tables.**

## Step 0 — check, then branch
1. `git fetch origin`, then `git reset --hard origin/main`. The fresh branch has nothing on it to lose.
2. ⛔ Go on only if all of these hold; otherwise stop and report:
   - `git log --oneline origin/main` contains `95a0a66f` (the design) and `d77e10ef` (its cost);
   - the spec reads `cycle: build`, and its `## Design` has "The change, exactly as the build pastes it"
     with two code blocks;
   - `gh pr list --state open --json number,files` lists no PR that touches `tests/ddphotos_page.mjs`.
3. Read, in order: the spec in full (Frame, rulings, Design, ACs, Failing Tests, Notes for the
   Implementer, Out of scope); `/AGENTS.md` §13, §15 and §16; HANDOFF's traps 13, 19 and 22
   (`projects/PROJ-011-surface-reach-and-predictability/HANDOFF.md`).

## Do, in order
1. **Paste the change.** Insert the helper before `const watched = ...` and replace H14's comment and
   block in place, both cut from the spec's code blocks by script, not retyped. Then
   `git diff --stat origin/main -- tests/ddphotos_page.mjs` must read about 50 added and 16 removed, in
   two hunks (AC7). Quote the hunk headers.
2. **Commit and push the code first** (a checkpoint):
   - `git commit -s -m "test(ddphotos): run H14 on a thin photo and assert order, not time (SPEC-168)"`
     with the trailer `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`;
   - push with `git push -u origin HEAD:test/spec-168-h14-order-guard`, in its own plain call;
   - open a **draft** PR titled `test(ddphotos): run H14 on a thin photo and assert order, not time
     (SPEC-168)`, whose body names the spec, says the page is unchanged, and ends with
     `🤖 Generated with [Claude Code](https://claude.com/claude-code)`;
   - start `gh pr checks <N> --watch` once, in the background. Don't wait on it; go on.
3. **AC1, the real check.** Run `just ddphotos-page` with your own `CARGO_TARGET_DIR` and `TMPDIR`,
   stdout redirected, reading `$?`. Quote the last line and H14's line.
4. **The reds and controls**, each on a scratch copy per the spec's Notes (layout, one-match edit
   script, `cmp` and byte count shown **before** reading the run, JSON written from Python, never zsh
   `echo`):
   - Failing Tests' Red 1: quote it from `gh run view 47128672113 --log --job 144332117243`;
   - Red 2 (HL, AC3) and Red 3 (M7b on T, AC4), with their first FAIL lines and summary lines;
   - AC5: HGL under M7b (H14 PASS, the other six red) and HW on the page (H14 red);
   - AC6: HN (the run stops at H14), and the whole check behind the 1,500 ms delayed body, with the
     measured header and body times.
   Compare every red set with the spec's mutation table, cell by cell, and say where yours differs.
5. **AC8, AC9, AC10:** the parity summary line from CI; `git diff --name-only origin/main...HEAD`; the
   `SPEC-|DEC-|PROJ-` grep on `tests/ddphotos_page.mjs`.
6. **AC2, CI.** When the background watch exits, read the `ddphotos page parity` job's log once. Paste
   H14's line with the run and job ids. A margin under 100 ms is a finding, reported, not passed. If
   the page leg fails, paste the FAIL lines and stop; don't re-run it.
7. **Build Completion.** Fill it in: the branch, the PR, each AC ticked with its evidence, the red
   sets, the CI lines, deviations (or "none"), follow-ups (or "none"), and the three build-phase
   reflection answers. Tick the ACs in `## Acceptance Criteria` too.
8. **Cost.** Measure your own (below), add a `build` entry to `cost.sessions`, then run
   `just advance-cycle SPEC-168 verify`. Commit with `git commit -s` and the same trailer, and push in
   its own plain call. The PR stays a draft.

## Pushing
- Each push is **its own plain tool call**: just the `git push …` line, with nothing chained or piped
  before or after it. On a refusal by the permission check, stop and report the exact command.
- **Never rebase once the branch is on GitHub,** and never force-push. If a push is rejected as behind
  (for example the maintainer clicked "Update branch"), run `git pull --no-rebase origin
  test/spec-168-h14-order-guard`, then push again.

## Temp folders and build dirs
- Before the first run, count the system temp folder's `ddphotos-*` folders and their size, with
  `/bin/ls -d "$(getconf DARWIN_USER_TEMP_DIR)"ddphotos-*`. Delete none of them.
- Run every harness with `TMPDIR` set to a folder in your scratchpad that already exists. Prove it once
  with `--keep`. Empty it after each run you've read.
- Use your own `CARGO_TARGET_DIR` in the scratchpad, never shared. At the end, measure and delete it,
  and the scratch copies.
- Report both counts and the space freed.

## Guardrails
- ⛔ Change only `tests/ddphotos_page.mjs`, the spec and its timeline. No page file, no DEC, no other
  test, no workflow, no `justfile`. No `gh pr ready`, no merge, no version bump, no tag, no CHANGELOG.
- **Never poll CI,** and never write your own wait loop. The one background `--watch` is enough.
- **Never drive the maintainer's browser.** The page check starts its own headless Chrome.
- **Shell traps:** a piped command reports the pipe's exit code, so redirect output and read `$?`; zsh
  doesn't word-split unquoted parameters; brace `${R}:`; macOS has no `timeout(1)`. Use
  `/usr/bin/grep`, `/bin/ls` and `/usr/bin/git` for anything you count.
- Keep scratch files in your session's scratchpad, never in `~`, `/tmp` or the system temp folder.
- **Budget ~50 exchanges.**

## Measure your own cost
Your transcript is a JSONL under `~/.claude/projects/<slug>/`, where `<slug>` is your working
directory's absolute path with every `/`, `.` and `_` replaced by `-`. Your first message is a short
paste line, so find it by your worktree's slug (`test-spec-168-h14-order-guard`), and confirm it contains
`SPEC-168 — BUILD prompt`.
- Dedup by `.message.id`: the input and both cache counts once per id, and the **MAX**
  `output_tokens`. Include any subagent transcripts.
- Price at `.message.model`: Sonnet $3/$15 per MTok, Opus $5/$25; cache_creation ×1.25 the input rate,
  cache_read ×0.10.
- Measure at your **last** turn, after your last push, and say so in the entry's note. If the number
  moves after the commit, push one more commit with only the cost entry.

## Report back (your final message — it is pasted to the orchestrator)
Plain lists only. The first line is
`SPEC-168 build: draft PR #<N> at <head SHA> — CI <green | red: legs>`. Then:
- the diff stat and the two hunk headers;
- AC1–AC10, one line each, with the evidence pasted;
- each red set against the spec's mutation table, and any cell that differs;
- H14's line from every CI run, with run and job ids;
- deviations, follow-ups, and the three reflection answers, one line each;
- the `ddphotos-*` counts before and after, and the space freed;
- any push that was refused, with its exact command;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own line.
