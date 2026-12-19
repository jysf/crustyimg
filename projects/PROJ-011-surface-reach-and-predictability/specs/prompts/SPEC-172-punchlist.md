# SPEC-172 — PUNCH LIST prompt: an exact smoke-step check, plain comments, and four test rows

Cycle: **build (punch list)**. Run it in a fresh CLI session, in its own worktree, on **Sonnet**. You
didn't design, build or verify SPEC-172. Its draft PR #294 is open at `4d7f9258`. Verify drove the
scripts, the pipeline check and a scratch upload PR on all four runners, and found the behaviour
right. It returned three punch items. The maintainer added all four optional cleanups. Each is a
test row that catches a planted bug that gets through today.

None of this changes how the gate or the smoke behaves, so no re-verify follows. The orchestrator
reads your diff and CI itself. Then the maintainer runs the branch-tag control on your final head
and marks the PR ready. So your proof has to be in your report.

```
just wt punch/spec-172 -- --model sonnet
```

Put the worktree on the PR's branch. The fresh branch has nothing on it to lose:
```
git fetch origin feat/spec-172-release-gate:refs/remotes/origin/feat/spec-172-release-gate
git reset --hard origin/feat/spec-172-release-gate
```

⛔ Confirm `git rev-parse HEAD` is `4d7f9258b963fb5ebd90124d34d35c6a805d8b4e`. If it isn't, stop and
report. You add commits to **PR #294's branch**. Don't open any PR.

The maintainer will paste your final message back to the orchestrator, so it must stand on its own.
**Write it as plain lists, not box-drawn tables.**

## What to fix (settled; don't re-decide)

1. **assert: C9 checks the smoke's run step by prefix.** In `scripts/check-release-pipeline.sh`, C9
   matches the gate's run step exactly but the smoke's only by prefix. Verify appended `|| true` to
   the smoke's run step and got `9 checks, 0 failed`. Require the step's `run` to equal exactly
   `scripts/release-smoke.sh "${{ matrix.target }}" smoke-in smoke-in/plan.json`, the same way the
   gate's is checked.
   - Add **NC-C9h** to the spec's negative controls: `|| true` appended to the smoke's run step
     makes C9 red, and only C9.
   - Drive it, and re-drive NC-C9d, both on scratch copies (see "Prove it").

2. **wording: ids in comments.** `.github/workflows/release-gate.yml:3`,
   `.github/workflows/release-smoke.yml:5` and `scripts/release-gate.sh:2` each end with
   `(DEC-111)`. Drop the id. The comments already say what happens; change nothing else in them.

3. **wording: the spec's branch-tag checklist, step 1,** still says `origin/feat/spec-172-<slug>`.
   Make it `git fetch origin && git switch -c gate-check origin/feat/spec-172-release-gate`.

4. **assert (cleanup): restore G6's `skipped:` line.** Put back the assertion the build removed
   (`skipped: wasm round-trip tests (Node)`, or the exact line G6's fixture produces). GM3, which
   counts `skipped` as success, then turns **G5 and G6** red, which is correct. Update the spec
   wherever it gives GM3's red set.

5. **assert (cleanup): a gate row for a tag ref on a branch push.** Add a row, named in the next
   free G slot, for `GITHUB_EVENT_NAME=push`, `GITHUB_REF=refs/tags/v0.9.0` and
   `GITHUB_REF_TYPE=branch`. Expect exit 1 and `is not a tag push`, and no `GATE PASSED`. Verify's
   mutant, which turns the tag check's `||` into `&&`, passed all 27 rows. It must turn this row,
   and only this row, red.

6. **assert (cleanup): a smoke row with a checksum entry.** Add a row, named in the next free S slot,
   whose fixture manifest also lists a checksum artifact with `target_triples == [target]`, as
   `dist plan` really does. Expect `SMOKE OK` on the right archive. The mutant that drops the
   `kind == "executable-zip"` clause must turn this row red: it then finds two entries.

7. **assert (cleanup): a PNG row for a missing IEND.** Add `P10`: a valid PNG cut just before IEND
   (`good[:-12]`). Expect exit 1 and a message that names the missing IEND. The mutant that drops
   the no-IEND check must turn this row, and only this row, red.

After items 4–7, update every row count the spec and Build Completion quote (gate 27, smoke 19, PNG
9) to the new totals, and add the new rows to `## Failing Tests`.

## Prove it
- **Harnesses on the head:** run the three self-tests and `scripts/check-release-pipeline.sh`.
  Quote each summary line.
- **Mutants, each on a scratch copy** (`git archive HEAD | tar -x -C <dir>`), never on the working
  files. For each one, show that the edit matched exactly once and that the copy differs (`cmp` and
  a byte count). Then paste the red set from one complete run of its harness:
  - NC-C9h (item 1) → C9 only, `9 checks, 1 failed`;
  - NC-C9d, re-driven → C9 only;
  - GM3 → G5 and G6;
  - the `||` → `&&` tag-check mutant → the new G row only;
  - the dropped `executable-zip` kind → the new S row (and any other row; say which);
  - the dropped no-IEND check → P10 only.

  If a red set differs from the one above, stop and report it. Don't adjust the row to fit.
- **The regenerate.** Run `dist generate --mode=ci` (check `dist --version` is 0.32.0) and show
  `git status --porcelain` is empty: your comment edits are in the called workflows, not in
  `release.yml`.
- **shellcheck** both shell scripts, and parse both workflows with `ruby -ryaml`.
- **ID grep:** `/usr/bin/grep -n -E 'SPEC-|STAGE-|DEC-|PROJ-'` over every added line on the branch
  outside `decisions/` and `projects/` (`git diff origin/main...HEAD`). It must find none.

## Land it
1. Commit items 1–7, one commit or one per item. Use `git commit -s` and the trailer
   `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`, and a conventional subject such as
   `test(release): pin the smoke step exactly and cover four more refusals (SPEC-172)`.
2. Push with `git push origin HEAD:feat/spec-172-release-gate`, in its own plain tool call (AGENTS
   §13). If it's rejected as behind, run `git pull --no-rebase origin feat/spec-172-release-gate`
   and push again. Never rebase, and never force-push. If the permission check refuses a push, stop
   and report the exact command.
3. Start `gh pr checks 294 --watch` once, in the background. When it exits, read the
   `publish-crates / dry-run` log once and quote its five summary lines, with the run and job ids.
   Report every other leg's result. If a leg fails, paste its FAIL lines and stop; don't re-run it.
4. In the spec's `## Build Completion`, add a short "Punch list" paragraph. List the seven items,
   the mutants' red sets and the CI run id. Commit and push it the same way. **The PR stays a
   draft.**

## Guardrails
- ⛔ Change only these files:
  - `scripts/check-release-pipeline.sh` (C9's smoke-step check);
  - `scripts/release-gate.sh` (the comment, and the new self-test row);
  - `scripts/release-smoke.sh` (the new self-test row and its fixture);
  - `scripts/png-check.py` (the new self-test row);
  - `.github/workflows/release-gate.yml` and `release-smoke.yml` (the comment only);
  - the spec.

  The gate's and the smoke's own logic don't change; only their self-tests grow. Don't touch
  `release.yml`, `dist-workspace.toml`, `RELEASING.md` or any DEC. No `gh pr ready`, no merge.
- ⛔ **No tag push, no workflow dispatch, no re-run, no new PR.** `gh api` calls are GET only. The
  branch tag is the maintainer's.
- **Never poll CI,** and never write your own wait loop. The one background `--watch` is enough.
- **Never drive the maintainer's browser.**
- **Shell traps:**
  - a piped command reports the pipe's exit code, so redirect output and read `$?`;
  - zsh doesn't word-split unquoted parameters;
  - never call a function that can fail inside `$(…)`; its message is lost;
  - use `/usr/bin/grep` and `/usr/bin/git` for anything you count.
- Keep scratch copies in your session's scratchpad. Delete them when you're done and report their
  size. Leave the tree clean, with no `smoke-work/`.
- **Budget ~45 exchanges.**

## Measure your own cost
Your transcript is a JSONL under `~/.claude/projects/<slug>/`, where `<slug>` is your working
directory's absolute path with every `/`, `.` and `_` replaced by `-`. Find it by your worktree's slug
(`punch-spec-172`), and confirm it contains `SPEC-172 — PUNCH LIST prompt`.
- Dedup by `.message.id`: count the input and both cache counts once per id, and take the **MAX**
  `output_tokens`.
- Price at Sonnet: $3 per MTok input and $15 output. cache_creation is ×1.25 the input rate, and
  cache_read ×0.10.
- Measure at your last turn, after your last push. Report the numbers; ship writes them into
  `cost.sessions`.

## Report back (your final message, which is pasted to the orchestrator)
Plain lists only. The first line is
`SPEC-172 punch list: PR #294 at <head SHA> — CI <green | red: legs>`. Then:
- the seven items, one line each, naming each new row;
- the harness summaries on the head;
- each mutant's red set, with proof its copy differed;
- the regenerate (empty status), shellcheck, the YAML parse and the id grep;
- PR #294's CI per leg, with the dry-run job's five summary lines and the run and job ids;
- any push that was refused, with its exact command;
- scratch copies, measured and deleted;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own
  line.
