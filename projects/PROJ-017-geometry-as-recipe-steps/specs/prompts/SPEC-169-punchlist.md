# SPEC-169 — PUNCH LIST prompt: two wrong CI comments, and edge cases in the self-test

Cycle: **build (punch list)**. Run it in a fresh CLI session, in its own worktree, on **Sonnet**. You
didn't design, build or verify SPEC-169. Its draft PR #284 is open at `3b403f1d`. Verify found the
gate correct everywhere it drove it, and returned four items, each either **wording** or **assert**.
None is a claim, so no re-verify follows. The orchestrator reads your diff and CI itself, and the
maintainer marks the PR ready.

```
just wt punch/spec-169 -- --model sonnet
```

Put the worktree on the PR's branch. The fresh branch has nothing on it to lose:
```
git fetch origin ci/spec-169-slim-wasm-gate:refs/remotes/origin/ci/spec-169-slim-wasm-gate
git reset --hard origin/ci/spec-169-slim-wasm-gate
```

⛔ Confirm `git rev-parse HEAD` is `3b403f1d…`. If it isn't, stop and report. You add commits to
**PR #284's branch**. Don't open a new PR.

The maintainer will paste your final message back to the orchestrator, so it must stand on its own.
**Write it as plain lists, not box-drawn tables.**

## What to fix (settled; don't re-decide)
1. **wording: the new step's comment in `.github/workflows/ci.yml`** (`Slim wasm size gate`). It says
   that after a failed build `pkg-slim` may be an older commit's, because `target/` comes back from
   the cache. That's wrong. `Swatinem/rust-cache@v2` runs `cleanTargetDir` before it saves, and it
   saves only on success. `target/ddphotos-parity/` and its `pkg-slim/` aren't profile dirs, so every
   regular file in them is deleted. Only directories and symlinks survive (`CACHEDIR.TAG` and the
   venv's `bin/python` link).

   Rewrite the comment to say the step runs even when the parity step fails. In that case the
   cached `pkg-slim/` holds no `.wasm`, so the gate reports `no such file`, never a result from
   another commit. Keep it plain, in two or three lines, with no spec or DEC ids.
2. **wording: the page step's older comment, in the same job.** It says "after a failed build
   pkg-slim could be an older commit's", which has the same error. Fix the reason and keep the
   conclusion: the page step still runs only after a green parity step, because a failed build
   leaves no bundle to test. Don't change the step itself (`if`, `run`, name).
3. **assert: edge cases in the self-test** (`scripts/wasm-slim-gate.mjs`). Today `at-edges` checks
   only that `MIN === 794999` and `MAX === 878683`, and drives no input. Verify's two mutants
   survived 8/8: `<` → `<=` at the floor, and `>` → `>=` at the ceiling.
   - Factor the decision into a pure function, for example
     `reasons({ brotli, name }) → string[]`. An empty array means pass. `check()` must call it, so
     the CLI's output and exit codes don't change.
   - In the self-test, assert it in-process at these values:
     - brotli 794998 is red (under the floor);
     - 794999 is green;
     - 878683 is green;
     - 878684 is red (over the ceiling);
     - name 4096 is green and 4097 is red. Use an in-band brotli for both name cases.

     Keep `at-edges` as the name of this case, or rename it. Say which.
   - Don't build exact-size brotli fixtures for the edges: an edge fixture has 0 B of slack against
     brotli's framing.
   - The other seven cases stay as they are, run through the CLI.
4. **wording: the self-test's comment on the zero-filled `name` section.** It says the section
   "compresses to almost nothing". Measured, the 8,192 B section adds 8,195 B of brotli
   (836,865 → 845,060). Say what it does instead: it adds about its own size, and the fat-name case
   still lands inside the band.

Not yours: the uncaught `justfile` and CI-step mutants (gate line moved or removed, self-test line
dropped). Ship files them as an idea.

## Prove it
- **Run the self-test:** `node scripts/wasm-slim-gate.mjs --self-test`. Quote its last line and `$?`.
- **Kill verify's two survivors.** Apply each to a scratch copy of the script, with a one-match edit:
  - V1: `<` → `<=` at the floor comparison;
  - V2: `>` → `>=` at the ceiling comparison.

  Before you read each run, show the edit matched once and the copy differs (`cmp` and a byte
  count). Paste each red set from the one complete self-test run.
- **Also drive these mutants** the same way:
  - the name threshold's `>` → `>=`. It must go red at 4096.
  - M1 (drop the floor check) on the new pure function, to show the CLI cases still see it.
- **Show the CLI's output is unchanged.** Run the gate on three inputs, before and after your change,
  and diff the outputs. They must be identical:
  - a synthetic in-band file;
  - a synthetic under-floor file;
  - a missing directory.

  You don't need a wasm build: reuse the self-test's synthetic generator from a scratch script, or
  copy its bytes out.
- **Run `/usr/bin/grep -n -E 'SPEC-|STAGE-|DEC-|PROJ-'` over your added lines.** It must find none.
- **Check `ci.yml` still parses**, for example with
  `python3 -c 'import yaml,sys; yaml.safe_load(open(sys.argv[1]))' .github/workflows/ci.yml`. If
  `yaml` is missing, say so and skip; don't install anything globally.

## Land it
1. Commit with
   `git commit -s -m "ci(wasm): correct the stale-bundle comments and pin the slim band's edges (SPEC-169)"`
   and the trailer `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
2. Push with `git push origin HEAD:ci/spec-169-slim-wasm-gate`, in its own plain tool call (AGENTS
   §13). If it's rejected as behind (the maintainer may have clicked "Update branch"), run
   `git pull --no-rebase origin ci/spec-169-slim-wasm-gate` and push again. Never rebase, and never
   force-push. On a refusal by the permission check, stop and report the exact command.
3. Start `gh pr checks 284 --watch` once, in the background. When it exits, read the
   `ddphotos page parity` job's log once, and paste the self-test line and the gate line, with the
   run and job ids. If a leg fails, paste the FAIL lines and stop; don't re-run it.
4. In the spec's `## Build Completion`, add a short "Punch list" paragraph: the four items, the
   survivors killed, and the CI lines. Commit and push it the same way. The PR stays a draft.

## Guardrails
- ⛔ Change only:
  - `scripts/wasm-slim-gate.mjs`;
  - the two comments in `.github/workflows/ci.yml`'s `ddphotos-parity` job;
  - the spec.

  Don't touch `wasm-artifact.mjs`'s constants, the `justfile`, any Rust or page file, or any DEC. No
  `gh pr ready`, no merge.
- **Never poll CI,** and never write your own wait loop. The one background `--watch` is enough.
- **Never drive the maintainer's browser.**
- **Shell traps:**
  - a piped command reports the pipe's exit code, so redirect output and read `$?`;
  - zsh doesn't word-split unquoted parameters;
  - use `/usr/bin/grep` and `/usr/bin/git` for anything you count.
- Keep scratch files in your session's scratchpad, and leave the tree clean.
- **Budget ~35 exchanges.**

## Measure your own cost
Your transcript is a JSONL under `~/.claude/projects/<slug>/`, where `<slug>` is your working
directory's absolute path with every `/`, `.` and `_` replaced by `-`. Your first message is a short
paste line, so find the transcript by your worktree's slug (`punch-spec-169`), and confirm it
contains `SPEC-169 — PUNCH LIST prompt`.
- Dedup by `.message.id`: count the input and both cache counts once per id, and take the **MAX**
  `output_tokens`.
- Price at Sonnet: $3 per MTok input and $15 output. cache_creation is ×1.25 the input rate, and
  cache_read ×0.10. Measure at your last turn, after your last push. Report the numbers; ship writes
  them into `cost.sessions`.

## Report back (your final message, which is pasted to the orchestrator)
Plain lists only. The first line is
`SPEC-169 punch list: PR #284 at <head SHA> — CI <green | red: legs>`. Then:
- the four items, one line each, with the new comment text quoted for items 1, 2 and 4;
- the self-test's last line, and the edge values it now asserts;
- V1, V2, the name mutant and M1, each with its red set and proof that its copy differed;
- the before/after CLI diff (empty);
- the id grep and the YAML parse;
- the CI lines, with run and job ids;
- any push that was refused, with its exact command;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own line.
