# SPEC-171 — VERIFY prompt: the build cache's identity (`svg` and an output epoch)

Cycle: **verify**. Run it in a fresh CLI session, in its own worktree, on **Opus**. You didn't frame,
design or build SPEC-171. Your job is to find what the build's own evidence can't show. A green CI
and 12 ticked ACs are claims until you drive them.

The session is **read-only**, except for one scratch PR that the spec makes verify's job (below).

```
just wt verify/spec-171 -- --model opus
```

Put the worktree on the PR's code. The fresh branch has nothing on it to lose:
```
git fetch origin feat/spec-171-cache-identity:refs/remotes/origin/feat/spec-171-cache-identity
git reset --hard origin/feat/spec-171-cache-identity
```

When this was written, draft PR #289's head was `60d77944`, a docs-only commit on top of the code
commit `5551bedf`.
- The build read CI at `5551bedf`: run 50205717751, all three required legs and every other job green.
- The run at `60d77944` was still pending when the orchestrator looked.

Record the SHA you verify.

This is 0.9.0 blocker 3. The release waits on your verdict.

The maintainer pastes your final message back to the orchestrator, so it must stand on its own.
**Write it as plain lists, not box-drawn tables.**

⛔ **Don't merge PR #289, and don't mark it ready.**

## What the build claims
- **The diff (16 files):**
  - code: `src/build/cache.rs`, `src/build/lock.rs`, `src/cli/build.rs`;
  - tests: `tests/build_cache.rs`, `tests/build_lock.rs`, `tests/recipe_corpus_output.rs`;
  - CI: `scripts/check-output-epoch.sh` (new) and `.github/workflows/ci.yml`;
  - docs: the corpus README, `docs/cli-reference.md`, `AGENTS.md`, `CHANGELOG.md` and
    `RELEASING.md`;
  - DECs: DEC-058 and DEC-059;
  - the spec.
- **Red, then green:**
  - FT-1 to FT-11 failed to compile on `main`;
  - FT-12 failed at runtime (`lockfile has no output_epoch`);
  - FT-10's pin was shown only by NC12, since its target didn't compile on `main`;
  - all are green now: default 1473 passed, lean 1407 passed.
- **Mutants:**
  - NC1 (drop `svg`): default FT-1, 2, 4 and 8 red; lean FT-1, 4 and 7 red;
  - NC3 (one golden `sha256=`): the corpus test and FT-5 red. The first run was contaminated by a
    stale library and re-run;
  - NC5 and NC6 (drop tag 8 or 9): FT-3 only;
  - NC9: FT-11 only;
  - NC12: FT-10 only;
  - NC14a: R5 exits 1;
  - NC14b: R2 and R8 exit 0.
- **The script rows:** R1–R8 gave identical output under `/bin/sh` and `/bin/dash`.
- **The `--check` drive:** against a Homebrew 0.8.2 lockfile, run before any plain build:
  - the note line, then the drift line, exit 7, and the lockfile untouched;
  - `--frozen` the same;
  - 0.8.2 reading the new lockfile exits 2 on `output_epoch`.
- **The digest:** `9f39151a…11ec8` over 66 files, equal to the spec's Python value.
- **CI at `5551bedf`:**
  - FT-5, FT-6 and FT-8 `ok` on all three required legs;
  - FT-7 `ok` in the `lean` job;
  - the epoch step printed `no existing recipe golden changed since 4b473af4…`.
- **Four deviations:**
  1. FT-1 reads `Cargo.toml` at run time through `CARGO_MANIFEST_DIR`, not `include_str!`, because
     `tests/help_has_no_internal_ids.rs` scans every `include_str!` as shipped text.
  2. FT-12's step 2 zeroes each key as well, standing in for an older binary's keys.
  3. `compute_key_with_schema` carries `#[allow(clippy::too_many_arguments)]`.
  4. The script lists the changed files after its failure message.

## Gaps the orchestrator saw
Check each one and classify it. Don't fix any of them.
- **The CI step's red path has never run on CI.** The spec makes it verify's job to prove it. This
  is the one write you may do (see "The scratch PR").
- **The push-to-`main` path.**
  - On a push, the step fetches `github.event.before` at `--depth=1` and **skips with exit 0** when
    that fetch fails.
  - Is a skip ever possible for an ordinary direct push to `main`, for example a push of several
    commits, or a merge of a PR whose branch was far behind? Drive both in a scratch repo with a
    shallow clone that mimics the job's checkout (`fetch-depth: 2`).
  - If an ordinary push can skip, the guard is weaker than AC-8 says: a **claim**.
- **Renames and copies.** `--diff-filter=a` excludes only additions. Drive a renamed golden and a
  copied one under the script's real `git diff`, with and without rename detection, and say what
  each reports. R1–R8 have a deleted row (R8) but no rename row.
- **The merge-commit base on a stale branch.** On a PR, the base is `HEAD^1` of the merge commit,
  which is `main`'s tip. Reason it through, and drive it if it's cheap:
  - `main` raised the epoch to 2 since the branch forked;
  - the PR also changes a golden and also says 2.

  Does the step demand 3? Is that the right answer, and does the failure message tell the author
  what to do?
- **FT-12's stand-in.** The deviation zeroes each key to stand in for an older binary's keys. Is that
  the same shape as a real 0.8.2 lockfile? Diff a real one against the test's fixture, field by
  field. If the test could pass while the real case fails, that's an **assert** finding. Re-drive
  the real case yourself with Homebrew 0.8.2, if it's installed; otherwise say so.
- **NC3's contaminated first run.** Re-run NC3 from a clean target dir, and paste its red set.
- **The `too_many_arguments` allow.** Say whether the allow is the right call or a smell, as an
  optional cleanup at most. Don't punch-list a style point.
- **The no-SVG test is advisory.** FT-7, the direct test of the bug as reported, runs only in the
  `lean` job, which isn't required. Confirm that dropping `svg` still fails a **required** leg
  through FT-1, FT-3 or FT-8, with the red lines from your own NC1 run.
- **The AGENTS.md subsection.** Read it where it landed, in §15's verify part. Is it where a PR
  author meets it before they open the PR, or only where a verifier meets it afterwards? Say
  whether its list of byte-moving changes matches the spec's text, and report placement as
  **wording** if you think it's in the wrong place.
- **The CHANGELOG entry and B4.** The 0.9.0 migration note is B4's job. Check that the
  `Unreleased` entry doesn't promise anything B4 still has to write, and that it states the
  upgrade facts correctly:
  - the first `--check` after an upgrade exits 7;
  - 0.8.x refuses the new lockfile with exit 2;
  - the cache rebuilds once.

## The scratch PR (the one write you may make)
The spec's verify plan makes this a step you must run, not an option: it is how AC-8's red path is
proved on the CI that runs it.
1. From PR #289's head, create `verify/spec-171-nc4-scratch`. Make one commit that:
   - changes one `sha256=` in one golden;
   - updates `OUTPUT_EPOCH_GOLDEN_DIGEST` to match, so FT-5 stays green;
   - leaves `OUTPUT_EPOCH` alone. This is NC4.
2. Push it in its own plain call. Open a **draft** PR against `main` titled
   `DO NOT MERGE: SPEC-171 verify scratch (NC4)`, with a one-line body saying it proves the epoch
   step's red path and will be closed.
3. Start `gh pr checks <N> --watch` **once, in the background**, and go on with the rest.
4. When it exits, read the `build / test / clippy / fmt (ubuntu-latest)` log once. Quote the
   `Output epoch moves with the goldens` failure line, and FT-5's `ok` line from the same leg, with
   the run and job ids.
5. Close the PR with `gh pr close <N> --delete-branch`, and confirm with `git ls-remote origin` that
   the branch is gone.

Nothing else is pushed: no commit to PR #289, no commit to `main`. If a push is refused, stop and
report the exact command.

## Read first
1. The spec on the PR branch, in full:
   `projects/PROJ-011-surface-reach-and-predictability/specs/SPEC-171-the-build-cache-s-identity-svg-and-an-output-epoch.md`.
   That means `## Frame` with its rulings, Calls 1–6, the ACs, the Failing Tests, the negative
   controls and the coverage map, Implementation Context, and Build Completion.
2. DEC-058 and DEC-059, both on `main` and on the PR, so you can read the amendments as a diff.
3. The full diff of `src/build/cache.rs`, `src/build/lock.rs` and `src/cli/build.rs`.
4. `scripts/check-output-epoch.sh`, and the `check` job in `.github/workflows/ci.yml` in full.
5. AGENTS §15 and §16: driving the worst input of a bound or a "can't happen", red sets from one
   complete run, `cmp` before reading a mutant, and classifying every finding.
6. `projects/PROJ-011-surface-reach-and-predictability/HANDOFF.md`, "Traps this wave paid for".

## Check, in order
1. **Scope.**
   - Compare `git diff --name-only origin/main...HEAD` with the spec's `### Files the build touches`.
   - `Cargo.toml`, every wasm module, `cache_key_for`, `target_recipe_hash`, and `lock.rs`'s
     `from_toml`, `to_toml` and `diff` must show no change. Show the function-level diff.
   - Every commit must be signed off, and the PR must merge cleanly onto current `main`.
   - Run `gh pr list --state open --json number,files` once.
2. **The tests.** Run the default and lean suites, each with its own `CARGO_TARGET_DIR`, and quote
   the totals. Then read every FT against its AC:
   - does each AC that names two things have a test for each?
   - does each test assert values, not only that something ran?
3. **The mutants.**
   - Re-drive NC1 (default and lean), NC3 (clean), NC5, NC6 and NC14a/b, with the spec's quoted
     edits. Compare each red set with the build report's.
   - Then one mutant of your own in the digest's normalization: for example, drop the length prefix
     on the file name, or sort by path bytes rather than name. Say what catches it.
4. **The script.**
   - Run R1–R8 against the committed script under `/bin/sh` and `/bin/dash`.
   - Then the rename, copy and push-path rows from the gaps above.
5. **The `--check` line**, driven by you on a release build against an older lockfile, `--check`
   first. Paste it.
6. **Old and new binaries, both directions.** Re-drive them yourself. If Homebrew 0.8.2 is missing,
   say so, and say what you used instead.
7. **The text.**
   - Run `/usr/bin/grep -n -E 'SPEC-|STAGE-|DEC-|PROJ-'` over every added line outside `decisions/`
     and the spec. Any hit is a finding.
   - Read the new doc comments and the docs for numbers the code doesn't assert, for example "nine
     key fields" and "four `[env]` fields". Count them in the code.
8. **CI.**
   - Run `gh pr checks 289` once at the head, and name any leg still pending.
   - Read the required legs' logs at the head once: FT-5, FT-6 and FT-8 on all three OSes, and the
     epoch step's line on ubuntu.
   - Read FT-7's line from the `lean` job.
9. **The scratch PR**, as above.

## Classify every finding (AGENTS §15)
Give each punch item and optional cleanup one of these kinds:
- **wording:** a doc, comment, spec cell or table cell that misstates what the code already does;
- **assert:** a missing or loose assertion, where the behaviour is already right;
- **claim:** a fix that would change what a doc or test claims is true, or how the code behaves.

Only a **claim** needs a re-verify after its punch list. For every bound, count or "can't happen"
in the spec, say whether it was driven, by whom, and over what range. Examples: "a skip happens only
on a branch creation or a force-push", "the digest is the same on every OS", "a target-only change
prints nothing".

## Guardrails
- ⛔ No merge, no `gh pr ready`, no commits or pushes except the scratch PR, and no CI reruns.
  Report; don't fix.
- Run every mutation on a scratch copy, never on the working files.
  - Show `git status --porcelain` empty after each run.
  - Before you read a run, show the copy differs (`cmp` and a byte count), and that the edit
    matched exactly once.
  - Rebuild after every revert, from a clean or touched tree. The build's NC3 run read a stale
    library.
- **Drive `--check` before a plain `build`** against any old lockfile. A plain build rewrites it
  and fakes a pass.
- **Never poll CI,** and never write your own wait loop. The one background `--watch` is enough.
- **Never drive the maintainer's browser.**
- **Shell traps:**
  - a piped command reports the pipe's exit code, so redirect output and read `$?`;
  - zsh doesn't word-split unquoted parameters, and `${R}:` needs braces;
  - macOS has no `timeout(1)`;
  - use `/usr/bin/grep`, `/bin/ls` and `/usr/bin/git` for anything you count.
- Use your own `CARGO_TARGET_DIR` per feature set in your scratchpad, never shared. At the end,
  measure and delete every target dir and scratch copy. Leave the tree clean.
- Say which results are macOS-only.
- **Budget ~70 exchanges.**

## Measure your own cost
Your transcript is a JSONL under `~/.claude/projects/<slug>/`. `<slug>` is your working directory's
absolute path with every `/`, `.` and `_` replaced by `-`. Find it by your worktree's slug
(`verify-spec-171`), and confirm it contains `SPEC-171 — VERIFY prompt`.
- Dedup by `.message.id`: count the input and both cache counts once per id, and take the **MAX**
  `output_tokens`. Include any subagent transcripts.
- Price at Opus: $5 per MTok input and $25 output. cache_creation costs ×1.25 the input rate, and
  cache_read ×0.10.
- Measure at your last turn. You're read-only, so report the numbers; ship writes them into
  `cost.sessions`.

## Report back (your final message, which is pasted to the orchestrator)
Plain lists only. The first line is exactly one of:
- `✅ APPROVED — merge PR #289 at commit <SHA>.`
- `⚠ PUNCH LIST — PR #289 at <SHA> needs: <one-line summary>.`
- `❌ REJECTED — <reason>.`

Then:
- items 1–9, one or two lines each, with the evidence;
- the scratch PR: its number, the red line with run and job ids, FT-5's line, and confirmation
  that it's closed and the branch deleted;
- the gaps the orchestrator saw, each with its kind;
- the punch items, numbered, each with its kind, its evidence, the fix you'd expect, and whether it
  lands on the PR or on `main`;
- optional cleanups, listed separately, each with its kind;
- findings outside this spec, each with where it belongs (a stage entry or `guidance/ideas.yaml`);
- which results are macOS-only;
- target dirs measured and deleted;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own
  line.
