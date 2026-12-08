# SPEC-169 — DESIGN + BUILD prompt: gate the slim wasm bundle's size

Cycle: **design and build in one session**, by the maintainer's ruling of 2026-12-08. Run it in a
fresh CLI session, in its own worktree, on **Opus**:

```
just wt ci/spec-169-slim-wasm-gate -- --model opus
```

The spec is `projects/PROJ-017-geometry-as-recipe-steps/specs/SPEC-169-gate-the-slim-wasm-bundle-s-size.md`,
at `cycle: design`. Its `## Frame` is done, measured and ruled. Read "Maintainer rulings
(2026-12-08)" at the end of it. You do two things, in order:
1. Write the design into the spec, and push it to `main`.
2. Build it on a branch, as a draft PR.

The maintainer pastes your final message back to the orchestrator, so it must stand on its own.
**Write it as plain lists, not box-drawn tables.**

## Settled; don't re-open
- **Fix (a):** a slim baseline, tolerance and floor beside the full ones in
  `scripts/lib/wasm-artifact.mjs`. They are asserted in two places:
  - a new step after `Parity harness` in the `ddphotos page parity` job, with
    `if: ${{ !cancelled() }}`;
  - `just ddphotos-edit-install`, between `wasm-build-slim` and the copy.
- **The baseline starts at 836,841 B** (CI, `brotli -q 11`, seven `main` runs). The gate measures
  with node's `zlib.brotliCompressSync`, which CI has never printed for the slim build. If your
  step's first CI line reads a different figure, move the baseline to it in its own commit, with a
  note in the SPEC-122/SPEC-128 style that quotes the run and job ids. Don't move it for a Mac figure.
- **Tolerance:** reuse `WASM_BROTLI_TOLERANCE` (5%). The floor is the baseline −5%.
- **The `name` section check:** reuse `WASM_NAME_SECTION_MAX` and the module's own section walker.
- **`just ddphotos-edit-install` refuses** outside the band or on a fat `name` section, and doesn't
  copy. It doesn't merely warn.
- **Unchanged:**
  - `scripts/ddphotos-edit-install.mjs` itself;
  - the full gate's constants and `demo-assemble.mjs`'s behaviour;
  - every Rust file, page file and DEC;
  - the required checks;
  - `wasm-opt`.
- STAGE-060's Success Criteria text and the DEC-066 ledger row are **ship's** job, not yours.

## Step 0 — check
1. `git fetch origin`, then `git checkout --detach origin/main`.
2. ⛔ Go on only if all of these hold; otherwise stop and report:
   - the spec reads `cycle: design` and has `### Maintainer rulings (2026-12-08)`;
   - `gh pr list --state open --json number,files` lists no PR that touches `scripts/lib/wasm-artifact.mjs`,
     `.github/workflows/ci.yml` or the `justfile`.
3. Read, in order:
   - the spec in full;
   - `/AGENTS.md` §13, §15 (design, build, and the verify paragraphs on red sets and `cmp`) and §16;
   - `scripts/lib/wasm-artifact.mjs`;
   - `scripts/demo-assemble.mjs` and `tests/npm_smoke.mjs`, both callers of the gate;
   - the `justfile` recipes `wasm-build`, `wasm-size`, `wasm-build-slim`, `ddphotos-parity` and
     `ddphotos-edit-install`;
   - `.github/workflows/ci.yml`'s `ddphotos-parity` job;
   - DEC-066.

## Part 1 — design (on `main`)
Decide each of these, and write the result into the spec:
- **The checker's shape.** Either a new `scripts/wasm-slim-gate.mjs`, or a slim mode on a function
  shared with `demo-assemble.mjs`. Pick one. If you factor shared code out of `demo-assemble.mjs`,
  its output and exit codes must not change; say how you'll prove that.
- **Its lines.** The pass line and each fail line, exact, in the frame's scratch shape. A failure
  exits non-zero. If more than one check fails, every reason is printed.
- **The self-test.** It drives every red path without a wasm build: under the floor, over the
  ceiling, and a fat `name` section. One way is synthetic `.wasm` bytes with a chosen `name` payload
  and incompressible filler sized to land where you want. Each case asserts its exit code and the
  reason in its line. The self-test also has a "must pass" case inside the band. Say where it runs:
  the same CI step, or a `--self-test` flag the step calls first.
- **The real negative controls.** These are real builds through the real checker, each on its own
  `CARGO_TARGET_DIR` in your scratchpad:
  - the real slim build (green);
  - lean, `--no-default-features` (red under the floor);
  - full, `pkg/` (red over the ceiling).

  The stock profile is optional: the self-test's fat-`name` case covers that path. Name the
  commands.
- **The `justfile` line,** exact. It must not leave a half-copied install on a refusal.
- **The CI step,** exact YAML.
- **Mutants.** List the mutants the self-test must kill, each a quoted one-match edit: drop the
  floor check, drop the ceiling check, drop the `name` check, compare against the full baseline, and
  read `pkg/` instead of the path given.
- Fill in `## Inputs`, `## Outputs`, `## Acceptance Criteria` (each naming its evidence),
  `## Failing Tests`, `## Implementation Context` and `## Notes for the Implementer`.

Then land the design on `main`:
1. Run `just advance-cycle SPEC-169 build`, and set `agents.architect` and `agents.implementer` to
   `claude-opus-5-5`.
2. In STAGE-060's backlog, change SPEC-169's marker from `(framed 2026-12-08)` to `(designed <date>)`.
   Touch no other entry.
3. Mark `design + build` `[~]` in the timeline, with one line saying the design landed.
4. Commit with `git commit -s -m "docs(SPEC-169): design gating the slim wasm bundle's size"` and
   the trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
5. Run `git fetch origin`, then `git rebase origin/main`. Then push with `git push origin HEAD:main`
   in its own plain tool call. A "must be made through a pull request" notice can still mean the
   push landed, so check with `git ls-remote origin refs/heads/main`.

## Part 2 — build (on a branch)
1. Branch from the design commit: `git checkout -b ci/spec-169-slim-wasm-gate`.
2. **Red first.** Before the checker exists, show that nothing guards the slim build today, and
   quote the lines:
   - `/usr/bin/grep -n` over `.github/workflows/ci.yml` and `scripts/` shows no reader of
     `pkg-slim`'s size;
   - a lean build placed in `pkg-slim/` is copied by `node scripts/ddphotos-edit-install.mjs
     <scratch dir> pkg-slim` without complaint. That's the install path's copy step, run without
     the rebuild.
3. **Write the change** as designed. Then:
   - run the self-test green;
   - run the real controls (slim green, lean red, full red), quoting each line;
   - run `just ddphotos-edit-install <scratch dir>` once on the real slim build (copies), and once
     with a lean `pkg-slim` in place (refuses, and the destination is unchanged);
   - run `demo-assemble.mjs`'s and `npm_smoke.mjs`'s gate paths if you touched shared code, and
     show their output unchanged.
4. **Mutants.** Apply each mutant from your design on a scratch copy. Before reading its run, show
   the copy differs (`cmp` and a byte count) and the edit matched once. Paste each red set from the
   one complete self-test run; don't predict it.
5. **Commit and push the code** (a checkpoint):
   - `git commit -s -m "ci(wasm): gate the slim bundle's size in the page job and on install (SPEC-169)"`
     with the Opus trailer;
   - push with `git push -u origin HEAD:ci/spec-169-slim-wasm-gate`, in its own plain call;
   - open a **draft** PR with the same title. Its body names the spec, says no Rust or page file
     changed, and ends with `🤖 Generated with [Claude Code](https://claude.com/claude-code)`;
   - start `gh pr checks <N> --watch` once, in the background. Don't wait on it; go on.
6. **CI.** When the watch exits, read the `ddphotos page parity` job's log once, and paste the slim
   gate's line with the run and job ids.
   - If the node figure differs from 836,841 B, move the baseline in its own commit (see Settled),
     push it, and read that run's line once.
   - If any leg fails, paste the FAIL lines and stop; don't re-run it.
7. **Build Completion.** Fill it in:
   - the branch and the PR;
   - each AC ticked with its evidence (tick them in `## Acceptance Criteria` too);
   - the controls and the mutants' red sets;
   - the CI lines;
   - deviations, or "none";
   - follow-ups, or "none";
   - the three reflection answers.
8. **Cost.** Measure your own (below). Add a `design` entry and a `build` entry to `cost.sessions`,
   splitting at the design push. The design entry goes in Part 2's commit, since Part 1 has already
   landed. Run `just advance-cycle SPEC-169 verify`. Commit with `git commit -s` and the trailer,
   and push in its own plain call. The PR stays a draft.

## Pushing
- Each push is its own plain tool call (AGENTS §13). On a refusal, stop and report the exact command.
- Never rebase the branch once it is on GitHub, and never force-push. If a push is rejected as
  behind, run `git pull --no-rebase origin ci/spec-169-slim-wasm-gate` and push again.

## Guardrails
- ⛔ **On `main`:** only the spec, its timeline and the stage file.
- ⛔ **On the branch:**
  - `scripts/lib/wasm-artifact.mjs`;
  - the new checker and its self-test;
  - `.github/workflows/ci.yml`'s `ddphotos-parity` job;
  - the `justfile`'s `ddphotos-edit-install` recipe;
  - `demo-assemble.mjs`, only if you factor shared code out of it;
  - the spec and its timeline.

  Nothing else. No `gh pr ready`, no merge, no version bump, no tag, no CHANGELOG.
- **Never poll CI,** and never write your own wait loop. The one background `--watch` is enough.
- **Never drive the maintainer's browser.**
- Use your own `CARGO_TARGET_DIR` per feature set in your scratchpad, never shared. Run a wasm build
  in the background if it may take over 2 minutes. At the end, measure and delete every target dir
  and scratch copy.
- If you run a `ddphotos` harness, count `ddphotos-*` in the system temp folder before and after,
  with `/bin/ls -d "$(getconf DARWIN_USER_TEMP_DIR)"ddphotos-*`, and run it with `TMPDIR` in your
  scratchpad.
- **Shell traps:**
  - a piped command reports the pipe's exit code, so redirect output and read `$?`;
  - zsh doesn't word-split unquoted parameters, and `${R}:` needs braces;
  - macOS has no `timeout(1)`;
  - use `/usr/bin/grep`, `/bin/ls` and `/usr/bin/git` for anything you count.
- Comments are plain: no SPEC, STAGE, DEC or PROJ ids in code comments, except the existing ledger
  style in `wasm-artifact.mjs`'s baseline notes. Keep that style.
- **Budget ~70 exchanges.**

## Measure your own cost
Your transcript is a JSONL under `~/.claude/projects/<slug>/`, where `<slug>` is your working
directory's absolute path with every `/`, `.` and `_` replaced by `-`. Your first message is a short
paste line, so find the transcript by your worktree's slug (`ci-spec-169-slim-wasm-gate`), and
confirm it contains `SPEC-169 — DESIGN + BUILD prompt`.
- Dedup by `.message.id`: count the input and both cache counts once per id, and take the **MAX**
  `output_tokens`. Include any subagent transcripts.
- Price at Opus: $5 per MTok input and $25 per MTok output. cache_creation costs ×1.25 the input
  rate, and cache_read ×0.10.
- Measure at your last turn, after your last push, and say so in the entry's note.

## Report back (your final message, which is pasted to the orchestrator)
Plain lists only. The first line is
`SPEC-169 design+build: design <SHA> on main; draft PR #<N> at <head SHA> — CI <green | red: legs>`.
Then:
- each design call, one line each;
- the red-first evidence;
- the self-test cases and the real controls, with their lines;
- the mutants, each with its red set and proof that its copy differed;
- the `ddphotos-edit-install` copy and refusal, with the destination check;
- the slim gate's CI line, with run and job ids, and whether the baseline moved;
- each AC on one line, with its evidence;
- deviations, follow-ups, and the three reflection answers;
- target dirs measured and deleted, and any `ddphotos-*` counts;
- any push that was refused, with its exact command;
- your cost, split into design and build: input, cache_creation, cache_read, output, total tokens
  and dollars.
