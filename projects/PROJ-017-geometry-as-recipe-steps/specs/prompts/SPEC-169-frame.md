# SPEC-169 — FRAME prompt: gate the slim wasm bundle's size

Cycle: **frame**. Run it in a fresh CLI session, in its own worktree, on **Opus**:

```
just wt docs/spec-169-frame -- --model opus
```

**Reserved: SPEC-169.** The highest spec id on `main` is SPEC-168. Before you allocate, confirm that
SPEC-169 is unused:

```
for b in $(git for-each-ref --format='%(refname)' refs/heads refs/remotes); do /usr/bin/git grep -l 'SPEC-169' "$b" -- . ; done
```

The only expected hit is this prompt. If a spec file or another reservation already uses SPEC-169,
stop and report; don't pick another number. If you recommend a DEC or a DEC amendment, recommend its
content but don't write it.

Your item is the STAGE-060 Spec Backlog entry "**Gate the slim wasm bundle's size.**" Read it in
full. Don't touch any other item, except where this prompt says to.

## The problem
The edit page ships the slim build: `just wasm-build-slim`, which is `--no-default-features
--features avif` written to `pkg-slim/`. CI's size gate guards only the full build:
- the gate is `scripts/lib/wasm-artifact.mjs`;
- its numbers are `WASM_BROTLI_BASELINE` 1,266,535 B ± 5% and `WASM_NAME_SECTION_MAX`;
- `scripts/demo-assemble.mjs` and `tests/npm_smoke.mjs` use it.

`just wasm-size` prints the slim build's raw, gzip and brotli sizes. At SPEC-161's frame they were
4,147,159 B raw and 833,239 B brotli. It asserts nothing.

CI's `ddphotos page parity` job builds the slim bundle in its `Parity harness` step (`just
ddphotos-parity` runs `wasm-build`, whose `&& wasm-size` prints the size banner). The page step then
loads that build. So CI already prints the slim size on every run, but nothing fails on it. STAGE-060's
Success Criteria say "the wasm bundle stays inside its size gate (`just wasm-size`), with the growth
from the new ops stated." The bundle the page loads has no gate.

The entry gives two ways out: add a slim baseline and tolerance, or say in the Success Criteria that
the full build's gate stands in for it. This frame finds out which one the evidence supports.

## Questions this frame must answer
1. **The numbers today.** Give the slim and full brotli sizes:
   - **on the Mac:** build both yourself with your own `CARGO_TARGET_DIR`;
   - **on CI:** read the size banner from the `ddphotos page parity` job's `Parity harness` step in
     at least five recent runs on `main`. For the full build, find the job whose log prints the
     gate's own line. Name the job and the run ids.

   Is the slim size the same on every CI run of one commit? How far apart are Mac and CI? (SPEC-122
   found 57 B for the full build.) Is the full build inside its ± 5% band today, and by how much?
2. **The growth across this stage.** What did the slim brotli size read before STAGE-060's first
   spec, and at each merged spec where a log still shows it? Sources: CI logs, the specs'
   `## Build Completion` sections, and SPEC-165's "+697 B brotli". Say which numbers you measured and
   which you quoted, and from where. This is the growth the Success Criteria ask the stage to state.
3. **Does the full gate stand in for the slim one?** The two builds differ by `svg` alone. Find out
   whether a change can grow the slim build without growing the full one by about the same amount,
   or the reverse. Look at the features under each build, for example
   `cargo tree -e features --target wasm32-unknown-unknown` with each feature set. Back the answer
   with at least one measured pair: the same change, built both ways. For example, check out the
   commit before and after SPEC-165's wasm export, or use a scratch edit. If the deltas match,
   say within what margin.
4. **What a slim gate must catch.** Build each of these on a scratch target and give its brotli
   size and its `name` section size:
   - the slim build;
   - the slim build without `avif` (lean, `--no-default-features`);
   - the full build (someone dropped the slim flags);
   - the slim build with the stock profile (bypassing `just wasm-build`'s profile env).

   Then say whether `WASM_NAME_SECTION_MAX`, a ± 5% band around a slim baseline, and a floor each
   catch the cases they should. Re-derive the floor against the slim baseline, as the SPEC-128 note
   did for the full one. Where does the full build land relative to a slim ± 5% band?
5. **Where the gate would run.** Name the CI step that would assert it. Options include:
   - the `Parity harness` step;
   - a new step after it, in the same job;
   - `tests/ddphotos_page.mjs` reading `--pkg`;
   - `scripts/ddphotos-edit-install.mjs`, which is what a user runs.

   Say which runs on every PR that changes code, and whether that job is a required check. Today
   only the three `build / test / clippy / fmt` legs are required. Explain what a red would look
   like, and what should happen locally when someone runs `just ddphotos-edit-install`.
6. **The candidate fixes.** Drive each one against a scratch copy, never the working files, and give
   its measured margins:
   - **(a)** a slim baseline, tolerance, and floor in `wasm-artifact.mjs`, asserted in CI;
   - **(b)** a Success Criteria amendment saying the full gate stands in, if question 3 supports it;
   - **(c)** anything else the code suggests, such as asserting the slim and full builds' brotli
     difference rather than the slim size alone.

   Recommend one, and explain why the others lose. For (a), name the DEC that holds the size ledger
   (DEC-066, from `wasm-artifact.mjs`'s comments). Say whether the slim baseline needs an entry
   there, as a recommendation.
7. **The negative control.** Whatever the fix, it must go red on a real regression. Under (a), show
   the gate red on at least two of the cases in question 4 and green on the real slim build, each
   with its line quoted. Under (b), show a change that grows the slim build also trips the full gate.
   If you can't find one, (b) loses.

## Settled; don't re-open
- **No page change and no new feature set.** The slim build stays `--no-default-features --features
  avif`. This spec gates its size; it does not shrink it.
- **The full build's gate stays as it is.** Its baseline, tolerance, floor and fingerprint don't
  move. If the evidence says one should, stop and put that to the maintainer as a question.
- **`wasm-opt` stays off** (DEC-066).
- Required checks stay the three `build / test / clippy / fmt` legs. Making another job required is
  a maintainer question, not part of this spec.

## Rules every frame session follows
**You are the frame cycle only.** Your job is a go/no-go verdict plus a spec stub that is sized and
scoped correctly. You don't write acceptance criteria, failing tests, Implementation Context or any
DEC.

The maintainer will paste this prompt into a fresh CLI session and paste your final message back to
the orchestrator, so your final message must stand on its own. **Write it as plain lists, not
box-drawn tables.**

### Step 0 — get onto current `main`
Run `git fetch origin`, then `git checkout --detach origin/main`. If `git status` shows you are in
the maintainer's main checkout rather than a worktree, stop and say so.

### Read first
1. `/AGENTS.md`: §2 sizing, §8 cycles, §10 backlog, §13 git, §15 and §16.
2. STAGE-060
   (`projects/PROJ-017-geometry-as-recipe-steps/stages/STAGE-060-ddphotos-edit-page-crops-and-straightens.md`):
   your item, the Success Criteria, and the `**Count:**` line.
3. DEC-066 and DEC-065, and the SPEC-122 and SPEC-128 notes in `scripts/lib/wasm-artifact.mjs`.
4. The `justfile` recipes `wasm-build`, `wasm-size`, `wasm-build-slim`, `ddphotos-parity` and
   `ddphotos-edit-install`. Then `.github/workflows/ci.yml` and the `ddphotos page parity` job.
5. `scripts/demo-assemble.mjs`, `tests/npm_smoke.mjs` and `scripts/ddphotos-edit-install.mjs`.
6. SPEC-161's `## Frame`, which holds the 833,239 B reading, and SPEC-165's wasm export note. Both
   are in `specs/done/`.

### The CI evidence
Read logs; don't push anything. Use `gh run list --workflow CI --branch main --limit 30`, then
`gh run view <id> --log`. Read each run you need once. This frame doesn't get a probe branch: CI
already prints the slim size. If you can't find the full gate's line in any CI log, say so, and say
where it runs.

### Temp folders and build dirs
- Use your own `CARGO_TARGET_DIR` in your scratchpad, never shared, and a separate one per feature
  set if you build them concurrently. Measure each and delete it at the end.
- If you run any `ddphotos` harness, count the system temp folder's `ddphotos-*` folders and their
  size before and after with `/bin/ls -d "$(getconf DARWIN_USER_TEMP_DIR)"ddphotos-*`. Run the
  harness with `TMPDIR` set to a folder in your scratchpad. Delete none of the existing ones.
- Report the space you freed.

### Allocate the id
Run `just new-spec "Gate the slim wasm bundle's size" STAGE-060 PROJ-017`.
- If it gives anything other than SPEC-169, `git mv` the spec and its timeline to SPEC-169, and fix
  the id inside both.
- Then run `just advance-cycle SPEC-169 frame`.

### What to write into the stub
- **Front matter:** `type`, `priority` and `complexity` (your sizing); `value_link`; `references`:
  DEC-066, DEC-065, SPEC-161, SPEC-165; `cycle: frame`.
- **`## Context` and `## Goal`:** what isn't gated today, and what holds when this ships.
- **A `## Frame` section directly after `## Goal`**, containing:
  - the verdict;
  - the numbers (Mac and CI, pasted, with run ids);
  - the stage's growth;
  - whether the full gate stands in;
  - each case's size;
  - each candidate fix with its margins;
  - the recommendation;
  - the negative controls with their lines;
  - sizing;
  - scope in and out;
  - the rough build file list;
  - the open maintainer questions, each with your recommendation.
- **`### Out of scope (for this spec specifically)`**, filled in from your scope boundary.
- Leave Acceptance Criteria, Failing Tests and Implementation Context as template placeholders.
- **The timeline:** mark **frame** `[x]` with a 2–4 line summary. Add `[ ]` lines for design
  (`prompts/SPEC-169-design.md`), build, verify and ship.
  - If the fix is small enough that design and build could be one cycle, ask the maintainer; don't
    merge the cycles yourself.
  - If you recommend (b), say whether the spec still needs a build cycle at all, or only a stage edit.

### Landing the frame
Frame commits go straight to `main` (AGENTS §13), with no PR.
1. On **go**, run `just advance-cycle SPEC-169 design`. On no-go, leave `cycle: frame`.
2. In STAGE-060's backlog, change your item's `- [ ] (not yet written)` marker to
   `- [ ] **SPEC-169** (framed <date>)`.
   - File any finding outside this spec as a new `- [ ] (not yet written)` entry in the stage it
     belongs to, or in `guidance/ideas.yaml` if it has no stage (AGENTS §10).
   - Update the `**Count:**` line from greps you've just run, and show them. Today it reads
     `9 resolved (8 shipped specs, 1 folded) / 0 active / 3 pending`. Expect
     `9 resolved (8 shipped specs, 1 folded) / 1 active / 2 pending`.
3. Commit with `git commit -s`; the DCO sign-off is mandatory. Use the message
   `docs(SPEC-169): frame gating the slim wasm bundle's size`, with the trailer
   `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
4. **Push in separate tool calls**, per AGENTS §13:
   1. Run `git fetch origin`, then `git rebase origin/main`. The rebase is safe because you push only
      to `main`.
   2. Run `git push origin HEAD:main` on its own, with nothing chained before it and nothing piped
      after it. If it's rejected for being behind, repeat step 1 and then this step.
   3. A "Changes must be made through a pull request" notice can still mean the push landed. Check
      with `git ls-remote origin refs/heads/main`.
   4. ⛔ **If a permission check refuses the push, stop and report.** Name the commits and give the
      exact command for the maintainer to run. Don't retry it in another form, and don't claim the
      push happened.
5. Read back what you pushed: `git show --stat HEAD` and the STAGE-060 diff.

### Guardrails
- ⛔ No code, test, script or workflow change on `main`. No DEC, no version bump, no tag, no
  CHANGELOG edit. Nothing leaves your scratchpad except the spec, its timeline and the stage file.
- Don't move or close any other STAGE-060 entry, and don't change STAGE-060's status.
- **Never drive the maintainer's browser.**
- Don't run `decisions-audit`: it takes over 3 minutes.
- **Never poll CI,** and never write your own wait loop.
- **Shell traps:**
  - a piped command reports the pipe's exit code, so redirect output and read `$?`;
  - zsh doesn't word-split unquoted parameters, and `${R}:` needs braces;
  - macOS has no `timeout(1)`;
  - use `/usr/bin/grep`, `/bin/ls` and `/usr/bin/git` for anything you count.
- Keep scratch files in your session's scratchpad, never in `~`, `/tmp` or the system temp folder.
- Run wasm builds in the background if they may exceed 2 minutes, and read their output when they
  finish.
- **Budget ~50 exchanges.**

### Measure your own cost
Your transcript is a JSONL under `~/.claude/projects/<slug>/`. `<slug>` is your working directory's
absolute path with every `/`, `.` and `_` replaced by `-`. Your first message is a short paste line,
so find the transcript by your worktree's slug (`docs-spec-169-frame`), and confirm it contains
`SPEC-169 — FRAME prompt`.
- ⚠ **Dedup by `.message.id`.** Count the input and both cache counts once per id, and take the
  **MAX** `output_tokens`. Include any subagent transcripts under the session's `subagents/` folder.
- **Price** at `.message.model`: Opus $5/$25 per MTok, Sonnet $3/$15. cache_creation costs ×1.25 the
  input rate, and cache_read ×0.10.
- Measure at your last turn, **after** the push. Append a `frame` entry to the spec's `cost.sessions`
  in a final small commit, and push it the same way.

### Report back (your final message, which is pasted to the orchestrator)
Plain lists only. The first line is `SPEC-169 frame: GO | NO-GO`, then the commit SHA on `main`.
Then, short:
- the slim and full sizes on the Mac and on CI, with run ids, and the full gate's current headroom;
- the stage's growth, measured or quoted, with sources;
- whether the full gate stands in, with the measured pair;
- each case from question 4, with its brotli and `name` sizes;
- where the gate would run, and whether that job is required;
- each candidate fix with its margins, and the recommendation;
- the negative controls, with their lines;
- size and why, scope in and out;
- the rough build file list;
- maintainer questions, each with your recommendation;
- any findings outside this spec, and where you filed them;
- target dirs measured and deleted, and any `ddphotos-*` counts;
- any push that was refused, with its exact command;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own
  line.
