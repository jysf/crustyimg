# SPEC-171 — PUNCH LIST prompt: prove the epoch step red on CI, and five wording fixes

Cycle: **build (punch list)**. Run it in a fresh CLI session, in its own worktree, on **Sonnet**. You
didn't design, build or verify SPEC-171. Its draft PR #289 is open at `60d77944`. Verify found the
code correct everywhere it drove it: every number the build reported reproduced, and the CI step
goes red when its base already has the epoch. It returned three punch items. The maintainer added
four optional cleanups: three are wording, and one changes when `--check` prints its note line.

No re-verify follows. The orchestrator reads your diff and CI itself, and the maintainer marks the
PR ready. So your proof has to be in your report.

```
just wt punch/spec-171 -- --model sonnet
```

Put the worktree on the PR's branch. The fresh branch has nothing on it to lose:
```
git fetch origin feat/spec-171-cache-identity:refs/remotes/origin/feat/spec-171-cache-identity
git reset --hard origin/feat/spec-171-cache-identity
```

⛔ Confirm `git rev-parse HEAD` is `60d779441c5949415cd360471c8e46ecf46932ab`. If it isn't, stop and
report. You add commits to **PR #289's branch**. Don't open a new PR, except the one scratch PR in
item 7.

The maintainer will paste your final message back to the orchestrator, so it must stand on its own.
**Write it as plain lists, not box-drawn tables.**

## What to fix (settled; don't re-decide)

1. **wording: `tests/fixtures/recipe_corpus/README.md` contradicts CI.** It says a new `.output`
   file "or new lines for a new recipe" needs the new digest only. But the CI step fails any edit
   to an existing `.output` file, including new lines and comment-only lines (verify drove both).
   Replace that bullet with this rule: a new `.output` file needs the new digest only. Any edit to
   an existing one, comment lines included, also raises `OUTPUT_EPOCH`.

2. **wording: `AGENTS.md` puts the epoch duty only under "During verify".** The `#### Output epoch`
   subsection (around line 665) sits in the verify part of §15, but the PR author owes the raise
   in the same PR. Add one plain sentence under `### During **build**`, next to the wasm
   paragraph. It says a change that can move an output's bytes raises `OUTPUT_EPOCH` in
   `src/build/cache.rs` in the same PR, and points to "Output epoch" below. Don't move or reword
   the subsection itself.

3. **wording: the script's failure message on a stale branch** (`scripts/check-output-epoch.sh`,
   line 58). Verify drove it this way:
   - `main` raised the epoch to 2, and a PR that also changes a golden says 2 as well.
   - The script correctly demands 3, but its message says "stayed at 2 (base 2)" to an author who
     raised it from 1 to 2.
   - Raising to 3 on the branch then conflicts in `cache.rs`, so the author has to merge the base
     first. The message doesn't say so.

   Rewrite the message so it states all of these:
   - the epoch here and at the base;
   - that it must be above the base's;
   - that if the base raised it since the branch was cut, the author merges the base first;
   - the value to set, `base + 1`.

   Use one or two lines on stderr, starting with `error:`. The exit code and the comparison stay as
   they are. R4 (head 0, base 1) must read sensibly too.

   Then update every place the spec quotes the old wording (the R2, R4 and R8 rows and any AC
   text) to the new one, and say so in your punch paragraph.

4. **wording: DEC-059's revisit trigger contradicts itself.** In
   `decisions/DEC-059-build-lockfile-format-and-check-policy.md` (around line 196), the first bullet
   says "(a schema bump; see the 2026-12 amendment: an added `[env]` field is not a `version`
   bump)". Drop "a schema bump". Say instead that `[env]` would grow a field, and that by the
   2026-12 amendment this does not bump `version`. Change nothing else in the DEC.

5. **wording: the CHANGELOG entry leaves out what a user sees.** Keep the entry. Add, in plain
   words:
   - the first `build --check` after upgrading exits 7;
   - an older crustyimg reading the new lockfile exits 2;
   - the cache rebuilds once.

   Drive each number before you write it (see "Prove it").

6. **behaviour: print the tool-change note only when something drifted.** Today, in
   `src/cli/build.rs` (around line 1381), the note prints whenever `lock::tool_change` returns
   `Some`, even when `d.changes` is empty. Verify drove it:
   - Take a lockfile this binary wrote, and remove only `output_epoch` from it.
   - `--check` then prints "every output's key changed", then "lockfile … is up to date", and
     exits 0.

   The fix is to print the note only when `d.changes` is non-empty.
   - **Test first.** Add a test to `tests/build_lock.rs`, next to
     `check_names_a_tool_change_before_the_drift_lines`. It reproduces verify's case: build, remove
     only the `output_epoch` line, then run `--check`. Assert all three:
     - exit 0;
     - stderr has no `note:` line;
     - stderr says the lockfile is up to date.

     Show the test red on the current code, then green after the fix.
   - The existing test must stay green unchanged: real drift still prints the note before the
     drift lines.
   - Check whether `docs/cli-reference.md` or the CHANGELOG describe when the note prints. If they
     do, make them match.

7. **assert: prove AC-8's red path on CI.** Verify's scratch PR targeted `main`, which has no epoch
   line yet, so the step read the base as 0 and printed `0 -> 1: ok`. A scratch PR **based on
   PR #289's branch** has a base whose epoch is already 1.

   The CI workflow's `pull_request:` trigger has no branch filter, so a PR into
   `feat/spec-171-cache-identity` runs the full matrix. Do this **after items 1–6 are pushed**:
   1. From the pushed head, make branch `punch/spec-171-nc4-scratch` with one commit:
      - Change one `sha256=` value in `tests/fixtures/recipe_corpus/v1_resize_max.linux-x86_64.output`.
      - Set `OUTPUT_EPOCH_GOLDEN_DIGEST` to the digest FT-5 then names.
      - Leave `OUTPUT_EPOCH` at 1.

      Before you push, show locally that FT-5 (`golden_corpus_matches_the_recorded_epoch`) is green
      on that commit, and that `scripts/check-output-epoch.sh <PR head>` exits 1 with the new
      message.
   2. Push it, then open the PR with
      `gh pr create --draft --base feat/spec-171-cache-identity --head punch/spec-171-nc4-scratch --title "DO NOT MERGE: SPEC-171 epoch-step red-path proof"`.
      The body says it is a scratch proof that will be closed.
   3. Wait for its checks with one background `gh pr checks <n> --watch`. From the
      `build / test / clippy / fmt (ubuntu-latest)` job, quote the step's error line, with the run
      id and job id.

      The red step ends that leg before its Test step. That's why FT-5's green comes from step 1,
      not from CI.
   4. Close it with `gh pr close <n> --delete-branch`. Show that
      `git ls-remote origin refs/heads/punch/spec-171-nc4-scratch` prints nothing.
   5. In the spec, under AC-8 and in the Failing Tests "CI" block, record:
      - the run id and job id;
      - that the scratch PR was based on the feature branch;
      - that FT-5's green was shown locally, because a red step ends the leg.

      Commit that and push it to PR #289.

## Prove it
- **Tests, from a fresh `CARGO_TARGET_DIR`** in your scratchpad: run `cargo test` (default) and
  `cargo test --no-default-features` (lean). Give each one its own target dir, and run them one
  after the other, not at once. Quote each summary's totals. Verify counted default 1473 and lean
  1407 passed. Yours should be one more in each if the new test runs in both. Explain any other
  difference.
- **The new test's mutant.** On a scratch copy (`git archive HEAD | tar -x -C <dir>`), revert only
  your `d.changes` condition. Before you read the run, show that the edit matched once and that the
  copy differs (`cmp` and a byte count). The new test must go red, and only it.
- **R1–R8.** Re-run the eight script rows from the spec's Design section, in a scratch repo, under
  both `/bin/sh` and `/bin/dash`. The exit codes must be unchanged, and the messages are the new
  ones. Paste the output.
- **The CHANGELOG numbers.** Build a release binary of the head. Use a lockfile written by
  Homebrew's 0.8.2 (`brew list --versions crustyimg`, or ask the maintainer if it's missing; don't
  install anything). Run `--check` **first**, because a plain `build` rewrites the lockfile, and
  quote the note line and `$?`. Then run 0.8.2's `--check` on a lockfile this build wrote, and
  quote its error and `$?`.
- **ID grep.** Run `/usr/bin/grep -n -E 'SPEC-|STAGE-|DEC-|PROJ-'` over your added lines outside
  `decisions/` and `projects/`. It must find none.
- **Clippy and fmt.** Run `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`.
- **YAML.** You don't touch `ci.yml`. If you find you must, stop and report instead.

## Land it
1. Commit items 1–6, either as one commit or as one per item. Use `git commit -s` and the trailer
   `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`, and a conventional subject such as
   `fix(build): print the tool-change note only on drift, and correct the epoch docs (SPEC-171)`.
2. Push with `git push origin HEAD:feat/spec-171-cache-identity`, in its own plain tool call (AGENTS
   §13). If it's rejected as behind (the maintainer may have clicked "Update branch"), run
   `git pull --no-rebase origin feat/spec-171-cache-identity` and push again. Never rebase, and
   never force-push. If the permission check refuses a push, stop and report the exact command.
3. Do item 7.
4. Start `gh pr checks 289 --watch` once, in the background, after your last push. When it exits,
   report each leg's result. If a leg fails, paste its FAIL lines and stop; don't re-run it.
5. In the spec's `## Build Completion`, add a short "Punch list" paragraph. It lists:
   - the seven items;
   - the new test and its mutant;
   - the scratch PR's red line.

   Commit and push it the same way. The PR stays a draft.

## Guardrails
- ⛔ Change only these files:
  - `tests/fixtures/recipe_corpus/README.md`;
  - `AGENTS.md` (one sentence);
  - `scripts/check-output-epoch.sh` (the message only);
  - `decisions/DEC-059-build-lockfile-format-and-check-policy.md` (that one bullet);
  - `CHANGELOG.md`;
  - `src/cli/build.rs` (the note's condition);
  - `tests/build_lock.rs` (the new test);
  - `docs/cli-reference.md`, only if item 6 requires it;
  - the spec.

  Don't touch `src/build/cache.rs`, `src/build/lock.rs`, any golden or `ci.yml` on PR #289's branch.
  The scratch branch is the only place a golden changes. No `gh pr ready`, no merge.
- **Never poll CI,** and never write your own wait loop. Each background `--watch` is enough.
- **Never drive the maintainer's browser.**
- **Shell traps:**
  - a piped command reports the pipe's exit code, so redirect output and read `$?`;
  - zsh doesn't word-split unquoted parameters;
  - use `/usr/bin/grep` and `/usr/bin/git` for anything you count;
  - a target dir shared with another build can serve a stale library, so use a fresh one per suite.
- Keep scratch files in your session's scratchpad. Delete the target dirs when you're done, and
  report their sizes. Leave the tree clean.
- **Budget ~60 exchanges.**

## Measure your own cost
Your transcript is a JSONL under `~/.claude/projects/<slug>/`, where `<slug>` is your working
directory's absolute path with every `/`, `.` and `_` replaced by `-`. Your first message is a short
paste line, so find the transcript by your worktree's slug (`punch-spec-171`). Confirm it contains
`SPEC-171 — PUNCH LIST prompt`.
- Dedup by `.message.id`: count the input and both cache counts once per id, and take the **MAX**
  `output_tokens`.
- Price at Sonnet: $3 per MTok input and $15 output. cache_creation is ×1.25 the input rate, and
  cache_read ×0.10.
- Measure at your last turn, after your last push. Report the numbers; ship writes them into
  `cost.sessions`.

## Report back (your final message, which is pasted to the orchestrator)
Plain lists only. The first line is
`SPEC-171 punch list: PR #289 at <head SHA> — CI <green | red: legs>`. Then:
- the seven items, one line each, quoting the new text for items 1–5;
- the new test: its name, red then green, and the mutant with proof that its copy differed;
- both suites' totals, from fresh target dirs;
- R1–R8 under sh and dash, with the new messages;
- the CHANGELOG drives: the note line and exit 7, then 0.8.2's error and exit 2;
- the scratch PR: its number, FT-5 green locally, the CI error line with run and job ids, and the
  close plus the `ls-remote` showing the branch is gone;
- PR #289's CI per leg, with the run id;
- the id grep, clippy and fmt;
- any push that was refused, with its exact command;
- target dir sizes, deleted;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own
  line.
