# SPEC-171 — BUILD prompt: the build cache's identity (`svg` and an output epoch)

Cycle: **build**. Run it in a fresh CLI session, in its own worktree, on **Sonnet** (maintainer,
2026-12-17; verify runs on Opus):

```
just wt feat/spec-171-cache-identity -- --model sonnet
```

The spec is
`projects/PROJ-011-surface-reach-and-predictability/specs/SPEC-171-the-build-cache-s-identity-svg-and-an-output-epoch.md`,
at `cycle: build`, designed in c87f4797. **The spec is your whole contract.** It has 12 ACs, 12
named failing tests, the exact text for the docs, DEC amendments and AGENTS.md, and the file list.
Build what it says. Where it's wrong, stop and report; don't redesign it.

This is 0.9.0 blocker 3. The release is held for it.

The maintainer pastes your final message back to the orchestrator, so it must stand on its own.
**Write it as plain lists, not box-drawn tables.**

## Settled; don't re-open
- The four frame rulings (2026-12-17), in the spec's `## Frame`.
- **A fifth ruling, from the design's open question (maintainer, 2026-12-17):** keep the
  `--diff-filter=a` exemption. An **added** golden needs no epoch raise. A changed, deleted or
  renamed one does, and an added golden still moves every key through the digest. Record it in the
  spec under `### Open maintainer questions` as answered, one line with the date, in your first
  branch commit.
- `CACHE_SCHEMA_VERSION` stays 1; the lockfile `version` stays 1; `Cargo.toml` is not edited.
- `cache_key_for`, `target_recipe_hash`, and `src/build/lock.rs`'s `from_toml`, `to_toml` and
  `diff` are not touched. That boundary keeps you off SPEC-158's ground.

## Step 0 — check
1. Run `git fetch origin`, then `git checkout --detach origin/main`.
2. ⛔ Go on only if all of these hold; otherwise stop and report:
   - the spec reads `cycle: build`;
   - its `## Failing Tests` lists FT-1 to FT-12;
   - `gh pr list --state open --json number,title,files` lists no PR that touches a file in the
     spec's `### Files the build touches`. PR #288 adds only a prompt file, so it doesn't count.
3. Re-run the overlap map: `git branch -r`, then diff each branch ahead of `main` against it. Record
   anything the spec's `### Overlap with other open work` missed, with the date and time, in Build
   Completion.
4. Read, in order:
   - the spec in full, especially `## Frame`'s Calls 1–6, `### Files the build touches`, `### The
     text build writes` and `## Notes for the Implementer`;
   - `/AGENTS.md` §12, §13, §15 (build and verify) and §16;
   - `projects/PROJ-011-surface-reach-and-predictability/HANDOFF.md`, "Traps this wave paid
     for". Traps 7 and 19 are cited by the spec;
   - every source file in the spec's list, before you change it.

## The build
1. Branch: `git checkout -b feat/spec-171-cache-identity`. Set `agents.implementer` to
   `claude-sonnet-5-5` in the spec's front matter.
2. **Tests first.** Write FT-1 to FT-12 as the spec names them, then run them, and record each one's
   red in Build Completion:
   - say whether it failed to compile, failed at runtime, or (FT-10 only) passed by design;
   - quote the line;
   - give the behavioural red the spec names for each test that only fails to compile. Drive at
     least FT-1, FT-3, FT-7 and FT-8 behaviourally once the code exists, by applying their NC and
     quoting the red.
3. **Checkpoint:** commit the tests and the ruling line with `git commit -s`, push (see Pushing), and
   open a **draft** PR:
   - title `fix(SPEC-171): key the build cache on svg and an output epoch`;
   - the body names the spec and the blocker, lists the files, and ends with
     `🤖 Generated with [Claude Code](https://claude.com/claude-code)`.
4. **Write the code** as specified: `src/build/cache.rs`, `src/build/lock.rs` (`LockEnv`,
   `current_env`, the new `tool_change`, the doc comments), and the about-three-line change to
   `run_build` in `src/cli/build.rs`. Then the bless-path print in `tests/recipe_corpus_output.rs`.
   - **Record the digest FT-5 actually computes.** Don't use the spec's value: it came from a Python
     model. If the two differ, say so, with both values.
5. **The CI step.**
   - Write `scripts/check-output-epoch.sh` and the `check` job edits in `.github/workflows/ci.yml`
     (`fetch-depth: 2` on the Checkout step, and the new step on `matrix.os == 'ubuntu-latest'`), as
     specified.
   - Run R1 to R8 against the committed script in a scratch repo in your scratchpad, twice: once
     under `/bin/sh` and once under `/bin/dash` (it's at `/bin/dash` on this Mac). Paste both sets.
   - Run `scripts/ci-code-paths.sh --self-test`, because FT-1 adds an `include_str!`.
6. **The text.** Make the docs, the CHANGELOG `Unreleased` entry, the RELEASING.md line, the AGENTS.md
   §15 subsection, and the DEC-058 and DEC-059 amendments, with their exact text from `### The text
   build writes`. Use the block-list `affected_scope` form (trap 7). Then grep for each stale `""`
   doc comment the spec names, show zero hits, and cite the grep.
7. **Local gates**, each with its own `CARGO_TARGET_DIR` in your scratchpad. Redirect output, then
   read `$?`, never through a pipe:
   - `cargo fmt --check`;
   - `cargo clippy --all-targets -- -D warnings`;
   - `cargo test` (default features);
   - `cargo test --no-default-features` (the lean leg; FT-7 runs here). Quote FT-7's `ok` line.
   - Drive the `--check` line once on a release build against a lockfile written by an older binary
     (Homebrew 0.8.2 if it is installed, otherwise a lockfile with `output_epoch` removed by hand).
     **Run `--check` before any plain `build`.** Paste the output and the exit code, and set it
     beside the spec's Call 4 text.
8. **Mutants.** Apply the spec's NC1, NC3, NC9, NC12 and NC14a/b to scratch copies, one at a time.
   - Before each run, show the copy differs (`cmp` and a byte count), and that the edit matched
     exactly once.
   - Then paste the red set from one complete run; don't predict it.
   - Remember that reverting source does not rebuild the binary: rebuild after every revert.
9. **Commit and push the code** as a second checkpoint. Then start `gh pr checks <N> --watch` **once,
   in the background**, and don't wait on it.
10. **CI.** When the watch exits, read each leg's log once:
    - the three required `build / test / clippy / fmt` legs: FT-5, FT-6 and FT-8 run on Linux and
      Windows for the first time here, so quote their `ok` lines from those two legs;
    - the ubuntu leg's `Output epoch moves with the goldens` line. On this PR it should say no
      existing golden changed;
    - the `lean` job's FT-7 `ok` line.

    If any leg fails, paste the FAIL lines with the run and job ids and stop; don't re-run it. A
    green macOS run is not the matrix.

    Don't open the scratch PR that proves the CI step goes red: that is verify's.
11. **Build Completion.** Fill it in:
    - the branch and the PR;
    - each AC ticked with its evidence (tick them in `## Acceptance Criteria` too);
    - each FT's red, then green;
    - the R1–R8 sets under both shells;
    - the mutants' red sets;
    - the `--check` output;
    - the recorded digest;
    - the CI lines, with run and job ids;
    - deviations, or "none";
    - follow-ups, or "none";
    - the three reflection answers.
12. **Cost and cycle.** Measure your cost (below), add a `build` entry to `cost.sessions`, run
    `just advance-cycle SPEC-171 verify`, commit, and push. **The PR stays a draft.**

## Pushing
- Each push is its own plain tool call, with nothing chained before it and nothing piped after it
  (AGENTS §13). The first one is `git push -u origin HEAD:feat/spec-171-cache-identity`.
- On a refusal, stop and report the exact command. Don't retry it in another form.
- Never rebase the branch once it is on GitHub, and never force-push. If a push is rejected as
  behind, run `git pull --no-rebase origin feat/spec-171-cache-identity` and push again.
- Every commit uses `git commit -s` (DCO) and the trailer
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Guardrails
- ⛔ **Nothing on `main`.** All work is on the branch. The orchestrator keeps the timeline and the
  stage file. Don't edit either.
- ⛔ **On the branch, only these:** the files in the spec's `### Files the build touches`, plus the
  spec itself (its front matter, the ruling line, Build Completion, AC ticks and cost). Nothing
  else: no `Cargo.toml`, no wasm module, no other DEC, no version bump, no tag.
- No `gh pr ready`, and no merge.
- **Never poll CI,** and never write your own wait loop. The one background `--watch` is enough.
- **Never drive the maintainer's browser.**
- **Shell traps:**
  - a piped command reports the pipe's exit code;
  - zsh doesn't word-split unquoted parameters, and `${R}:` needs braces;
  - macOS has no `timeout(1)`;
  - use `/usr/bin/grep`, `/bin/ls` and `/usr/bin/git` for anything you count;
  - a manifest wants integer `version = 1`, a recipe wants string `version = "1"`.
- Comments and user-facing text are behaviour-first, with no spec or DEC ids. The DEC amendments
  may name the spec.
- Keep scratch files and target dirs in your scratchpad. At the end, measure and delete every target
  dir and scratch copy, and report their sizes.
- **Long builds checkpoint:** push after step 3 and after step 9, even if later steps are not done.
- **Budget ~80 exchanges.** If you reach it before CI, push what you have, fill Build Completion
  with what's done and what's left, and report.

## Measure your own cost
Your transcript is a JSONL under `~/.claude/projects/<slug>/`. `<slug>` is your working directory's
absolute path with every `/`, `.` and `_` replaced by `-`. Find it by your worktree's slug
(`feat-spec-171-cache-identity`), and confirm it contains `SPEC-171 — BUILD prompt`.
- Dedup by `.message.id`: count the input and both cache counts once per id, and take the **MAX**
  `output_tokens`. Include any subagent transcripts.
- Price at `.message.model`: Sonnet $3/$15 per MTok, Opus $5/$25. cache_creation costs ×1.25 the
  input rate, and cache_read ×0.10.
- Measure at your last turn, after your last push, and say so in the entry's note.

## Report back (your final message, which is pasted to the orchestrator)
Plain lists only. The first line is
`SPEC-171 build: draft PR #<N> at <head SHA> — CI <green | red: legs>`. Then:
- each FT's red and green, one line each;
- the mutants, each with its red set and proof that its copy differed;
- R1–R8 under `/bin/sh` and `/bin/dash`;
- the `--check` output against an older lockfile, with its exit code;
- the recorded digest, and whether it matched the spec's;
- the CI lines: FT-5, FT-6 and FT-8 on Linux and Windows, FT-7 in `lean`, and the epoch step on
  ubuntu, with run and job ids;
- each AC on one line, with its evidence;
- anything the overlap re-check found;
- deviations, follow-ups, and the three reflection answers;
- target dirs measured and deleted;
- any push that was refused, with its exact command;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own
  line.
