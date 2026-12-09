# SPEC-169 — VERIFY prompt: gate the slim wasm bundle's size

Cycle: **verify**. Run it in a fresh CLI session, in its own worktree, on **Opus**. The session is
**read-only**. You didn't frame, design or build SPEC-169. Your job is to find what the build's own
evidence can't show. A green CI and 8 ticked ACs are claims until you drive them.

```
just wt verify/spec-169 -- --model opus
```

Put the worktree on the PR's code. The fresh branch has nothing on it to lose:
```
git fetch origin ci/spec-169-slim-wasm-gate:refs/remotes/origin/ci/spec-169-slim-wasm-gate
git reset --hard origin/ci/spec-169-slim-wasm-gate
```

When this was written, draft PR #284's head was `3b403f1d`, a spec-only commit on top of the code
commit `e20bc66c`. The orchestrator read the checks at `3b403f1d` once: every leg passed, including
`ddphotos page parity (native vs wasm)` (run 48175344690, job 147863878467). Record the SHA you
verify.

The maintainer pastes your final message back to the orchestrator, so it must stand on its own.
**Write it as plain lists, not box-drawn tables.**

⛔ **Don't merge PR #284 until this verify has reported.**

## What the build claims
- **The diff:**
  - `scripts/wasm-slim-gate.mjs`, new, +212;
  - `scripts/lib/wasm-artifact.mjs`, +20 −0: `WASM_SLIM_BROTLI_BASELINE` 836,841 and its MAX/MIN;
  - `.github/workflows/ci.yml`, +9: a `Slim wasm size gate` step, `if: ${{ !cancelled() }}`, placed
    after the page step;
  - `justfile`, +1: `@node scripts/wasm-slim-gate.mjs pkg-slim` in `ddphotos-edit-install`, before
    the copy;
  - the spec.
- **The self-test:** `--self-test` has 8 cases on synthetic wasm, each run through the script's own
  CLI: in-band, under-floor, over-ceiling, fat-name, fat-name-and-over, missing, usage and at-edges.
  It prints `8/8 ok` on the Mac and on CI.
- **The real controls:**
  - slim is GREEN, 837,346 B (Mac);
  - lean is RED under the floor, 558,167 B;
  - full is RED over the band, 1,315,997 B.
- **The mutants:** M1–M5 were all killed, by the red sets in the build report:
  - M1, drop the floor: under-floor;
  - M2, drop the ceiling: over-ceiling, fat-name-and-over;
  - M3, drop the name check: fat-name, fat-name-and-over;
  - M4, use the full baseline: 5 red;
  - M5, read `pkg/`: 5 red.
- **The install:**
  - it copies on the real slim build;
  - the refusal (AC-6) was driven by hand, as the recipe's two body lines joined with `&&`, because
    `wasm-build-slim` hard-codes `avif`. The destination held 0 entries before and after.
- **CI:** at `e20bc66c`, run 48172880580, job 147855274899, the line was
  `slim-gate GREEN target/ddphotos-parity/pkg-slim/crustyimg_bg.wasm: 836841 B brotli … (0.00% from 836841), name 42 B`.
  Node brotli equals the CLI figure, so the baseline didn't move.
- **Cost:** the spec's build entry says $2.05, measured before the completion commit; the report
  says $2.51 at the last turn. Ship re-prices it.

## Gaps the orchestrator saw
Check each one and classify it. Don't fix any of them.
- **A stale `pkg-slim` under `!cancelled()`.** The page step's comment in `ci.yml` explains that it
  runs only after a green parity step, because `target/` comes back from the cache, so after a failed
  build `pkg-slim` could be an older commit's. The new step runs whenever the job wasn't cancelled.
  After a failed `Parity harness`, does it read a stale cached bundle and report GREEN or RED for
  code that never built? Read the job's cache key and the parity recipe's output dir, and say whether
  that can happen. If it can, say what the step should check, or whether it should run only after a
  green parity step.
- **The step's shell.** The `run: |` block has two commands. Confirm GitHub Actions' default shell
  for that job stops on the self-test's failure (`bash -e`), so a red self-test can't be followed by
  a green gate that passes the step. Drive it locally with `bash -e` on a scratch copy if you can.
- **The install refusal was never driven through `just`.** Drive it through the real recipe on a
  scratch copy of the `justfile`, for example with the `wasm-build-slim` dependency removed and a
  lean build in `pkg-slim/`. Confirm three things: `just` stops at the gate, `ddphotos-edit-install.mjs`
  never runs, and the destination is unchanged. Then show the same scratch `justfile` copies a real
  slim build.
- **Mutants the build didn't write.** The self-test can't see these:
  - the `justfile` line removed, or moved after the copy;
  - the CI step pointed at the wrong dir (`pkg/` doesn't exist in that job; what does the step say?);
  - the self-test line dropped from the step.

  Say which of these anything catches. A gap here is a finding, not a bug in the build's mutants.
- **Edges.** The at-edges case: is the band inclusive at both ends, the way `demo-assemble.mjs`'s
  full band is? Quote both comparisons.
- **The self-test's filler.** It builds synthetic bytes "at literal target sizes". Confirm each
  case's actual node-brotli size lands where its name says, so in-band isn't near an edge and
  under-floor isn't over it. If a target size moves with the zlib version, say how much slack each
  case has.
- **The usage case.** It now asserts `not: ["RED", "GREEN"]` and an exit code. Does it still fail if
  usage handling breaks, for example if the script treats a missing argument as `pkg/`?

## ⛔ Read-only, and the PR stays a draft
- No merge, no `gh pr ready`, no commits, no pushes, no CI reruns. Report; don't fix.
- **You push nothing.** If you find yourself about to run `git push`, stop. A refused or attempted
  push is a deviation to report, not something to retry or work around.
- Run every mutation on a scratch copy, never on the working files.
  - Show `git status --porcelain` empty after each run.
  - Before you read a run, show the copy differs (`cmp` and a byte count) and the edit matched exactly
    once (AGENTS §15).
- **Never drive the maintainer's browser.**

## Read first
1. The spec on the PR branch, in full:
   `projects/PROJ-017-geometry-as-recipe-steps/specs/SPEC-169-gate-the-slim-wasm-bundle-s-size.md`.
   That means the Frame and its maintainer rulings, the Design (D1 onward and the coverage map D4),
   the ACs, the Failing Tests, the Notes and the Build Completion.
2. DEC-066 and DEC-065.
3. `scripts/wasm-slim-gate.mjs`, `scripts/lib/wasm-artifact.mjs` and `scripts/demo-assemble.mjs`.
4. The `justfile` recipes `wasm-build`, `wasm-build-slim`, `ddphotos-parity` and
   `ddphotos-edit-install`, and `.github/workflows/ci.yml`'s `ddphotos-parity` job in full.
5. AGENTS §15: driving the worst input of a bound or a "can't happen", red sets from one complete
   run, `cmp` before reading a mutant, and classifying every finding.

## Check, in order
1. **Scope.**
   - Compare `git diff --name-only origin/main...HEAD` with `## Outputs`.
   - Every Rust file, page file, `demo-assemble.mjs`, `npm_smoke.mjs`, `ddphotos-edit-install.mjs`
     and every DEC must show an empty diff.
   - The full constants must be byte-identical to `main`.
   - Every commit must be signed off, and the PR must merge cleanly onto current `main`.
   - Run `gh pr list --state open --json number,files` once.
2. **The self-test.** Run it. Then read every case and say what each one asserts: exit code,
   required text, forbidden text.
3. **The real controls.** Build slim, lean and full yourself, each with its own `CARGO_TARGET_DIR`,
   and run them through the checker. Quote each line and its `$?`. Is the Mac's slim figure still
   +0.06%?
4. **The mutants.**
   - Re-drive M1–M5 with the spec's quoted edits, and compare each red set with the build report's.
   - Then the gaps' mutants above.
   - Then one of your own: for example `<` for `<=` at the floor, or the `name` check reading the
     wrong section. Say what it shows.
5. **The install,** through `just`, as in the gaps above.
6. **The stale-bundle question,** answered from the workflow and the recipe. If you can show it
   without CI, do. Otherwise reason it from the cache key and output dir, and say which you did.
7. **Comments.** Run `/usr/bin/grep -n -E 'SPEC-|STAGE-|DEC-|PROJ-'` over every added line. The
   existing ledger style in `wasm-artifact.mjs`'s baseline notes is allowed; anything outside it is
   a finding. Read the new comments for numbers the code doesn't assert.
8. **CI.** Run `gh pr checks 284` once at the head, and name any leg still pending. Read the page
   job's log from run 48175344690 once, and paste the self-test line and the gate line.

## Classify every finding (AGENTS §15)
Give each punch item and optional cleanup one of these kinds:
- **wording:** a doc, comment, spec cell or table cell that misstates what the code already does;
- **assert:** a missing or loose assertion, where the behaviour is already right;
- **claim:** a fix that would change what a doc or test claims is true, or how the code behaves.

Only a **claim** needs a re-verify after its punch list. For every bound, count or "can't happen" in
the spec, say whether it was driven, by whom, and over what range. Examples: "the band is inclusive
at both ends", "a refusal leaves no half-copied install", "node brotli equals the CLI's on CI".

## Guardrails
- A piped command reports the pipe's exit code, so redirect output and read `$?`.
- zsh doesn't word-split unquoted parameters, and `${R}:` needs braces. macOS has no `timeout(1)`.
- Use `/usr/bin/grep`, `/bin/ls` and `/usr/bin/git` for anything you count.
- Use your own `CARGO_TARGET_DIR` per feature set in your scratchpad, and never share one. Run a wasm
  build in the background if it may take over 2 minutes. At the end, measure and delete every target
  dir and scratch copy, and any `pkg-slim/` you created in the worktree.
- **Never poll CI, and never write your own wait loop.**
- Write scratch files only in your session's scratchpad, and leave the tree clean.
- **Budget ~60 exchanges.**

## Measure your own cost
Your transcript is a JSONL under `~/.claude/projects/<slug>/`, where `<slug>` is your working
directory's absolute path with every `/`, `.` and `_` replaced by `-`. Your first message is a short
paste line, so find the transcript by your worktree's slug (`verify-spec-169`), and confirm it
contains `SPEC-169 — VERIFY prompt`.
- Dedup by `.message.id`: count the input and both cache counts once per id, and take the **MAX**
  `output_tokens`. Include any subagent transcripts.
- Price at Opus: $5 per MTok input and $25 output. cache_creation is ×1.25 the input rate, and
  cache_read ×0.10. Measure at your last turn. You're read-only, so report the numbers; ship writes
  them into `cost.sessions`.

## Report back (your final message, which is pasted to the orchestrator)
Plain lists only. The first line is exactly one of:
- `✅ APPROVED — merge PR #284 at commit <SHA>.`
- `⚠ PUNCH LIST — PR #284 at <SHA> needs: <one-line summary>.`
- `❌ REJECTED — <reason>.`

Then:
- items 1–8, one or two lines each, with the evidence;
- the seven gaps the orchestrator saw, each with its kind;
- the punch items, numbered, each with its kind, its evidence, the fix you'd expect, and whether it
  lands on the PR or on `main`;
- optional cleanups, listed separately, each with its kind;
- the mutation-table cells ship should correct, one line each;
- findings outside this spec, each with where it belongs (a stage entry or `guidance/ideas.yaml`);
- target dirs measured and deleted;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own line.
