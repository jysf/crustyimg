# SPEC-171 — FRAME prompt: the build cache's identity (`svg` and an output epoch)

Cycle: **frame**. Run it in a fresh CLI session, in its own worktree, on **Opus**:

```
just wt docs/spec-171-frame -- --model opus
```

**Reserved: SPEC-171.** SPEC-170 is reserved by PROJ-017's frame prompt, which is on hold. Before you
allocate, confirm that SPEC-171 is unused:

```
for b in $(git for-each-ref --format='%(refname)' refs/heads refs/remotes); do /usr/bin/git grep -l 'SPEC-171' "$b" -- . ; done
```

The expected hits are this prompt and STAGE-063's backlog entry. If a spec file or another
reservation already uses SPEC-171, stop and report; don't pick another number. If you recommend a
DEC or a DEC amendment, recommend its content but don't write it.

Your item is the STAGE-063 Spec Backlog entry "**0.9.0 blocker 3: the build cache's identity misses
`svg` and has no output epoch.**" Read it in full. Don't touch any other item, except where this
prompt says to.

## Why this spec exists
0.9.0 is held for five blockers (`docs/reviews/2026-12-13-revised-plan.md` §2). This is the third.
Its row there is the acceptance bar the maintainer approved:

- `svg` joins `feature_signature()`.
- An explicit `OUTPUT_EPOCH` joins the cache key and the lockfile `[env]`.
- The D1 reproduction exits 6 both cold **and** warm for a no-SVG build.
- A test fails when a `Cargo.toml` feature is in neither the signature nor a byte-neutral list
  (`display`, `watch`).
- A test fails when the golden corpus changes without an epoch bump.
- AGENTS.md states the bump as a review duty: any change that can move output bytes bumps the
  epoch, whether or not a golden catches it.

The frame tests whether that bar is sound and complete. It does not re-decide it. If the evidence
says part of it is wrong, report that as a maintainer question.

## The problem
The cache key (`compute_key`, `src/build/cache.rs`; called from `cache_key_for`,
`src/cli/build.rs`) is made of:
- the schema version;
- `CARGO_PKG_VERSION`;
- `feature_signature()`;
- the recipe hash;
- quality;
- the input's extension;
- the input's content hash.

Two gaps, both driven on `179f9cc` by the 2026-12-12 reconciliation
(`docs/reviews/2026-12-12-external-review-reconciliation.md`, E02, E03, and §D, D1 and D2):

1. **`svg` is missing from `feature_signature()`.** A no-SVG binary
   (`--no-default-features --features avif,watch,display`) exits 6 on an SVG source when the cache
   is cold. It exits 0 with "2 cached" once a default build has filled the cache. Both binaries
   write `[env] features = "avif"`. `--check` passes; `--check --no-cache` exits 6.
2. **Nothing in the key moves when output changes within one version.** `main` still says 0.8.2,
   so every commit since the release shares 0.8.2's key space. A `main` build reused the Homebrew
   0.8.2 binary's entry ("1 cached, 0 rebuilt"). It was harmless there only because no recipe's
   bytes differed.

The D1 steps are in §D of the reconciliation. Reproduce them yourself, on `main`, before you change
anything.

## Questions this frame must answer
1. **Reproduce D1 and D2 on current `main`.** Paste the exit codes and the lines that show the cache
   hit. Use two binaries, each with its own `CARGO_TARGET_DIR` in your scratchpad. For D2, a `main`
   build against a cache filled by any other version string is enough, if there's no Homebrew
   0.8.2. Say which binary you used.
2. **The feature audit.** For every entry in `Cargo.toml`'s `[features]`, say whether it can change
   an output's bytes, and show how you know. `display` and `watch` are the claimed byte-neutral
   pair. For `heic` and `webp-lossy`, say whether they change the decode, the encode, or both.
   - Does any feature reach the build path through a dependency's features rather than its own name?
     For example, `avif = ["image/avif"]`. Check with
     `cargo tree -e features --no-default-features --features <each>`.
   - The doc comments say `""` for the default build (`feature_signature()`; the example in the
     `src/build/lock.rs` header). The default build has `avif` on. Are those comments stale?
3. **How the completeness test should know the feature list.** Recommend one of these and drive it
   on a scratch copy:
   - **(a)** parse `Cargo.toml` in the test (`include_str!` plus a TOML parse);
   - **(b)** derive the signature in `build.rs` from `CARGO_FEATURE_*`, so no list exists to forget;
   - **(c)** anything better the code suggests.

   Remember the wasm build (`just wasm-check`) and the lean build (`--no-default-features`). Say
   what each option does to both.
4. **The epoch's shape.**
   - Where the constant lives.
   - Its tag in the key's length-prefixed composition.
   - Its name in the lockfile `[env]`.
   - What an older binary does with a lockfile that has the new field, and what a newer binary does
     with one that lacks it: read `LockEnv`'s serde attributes and **drive both directions** with a
     0.8.2 binary if you have one.
   - Does the lockfile or cache schema version need a bump? How does `OUTPUT_EPOCH` differ from the
     existing schema version, and should they stay separate?
5. **The golden tie.** The goldens are `tests/fixtures/recipe_corpus/<stem>.output`
   (`tests/recipe_corpus_output.rs`). They pin pixels for all 22 recipes, but bytes only for the two
   that end in PNG or lossless WebP.
   - **The tie must not be satisfiable without a bump.** A naive test (`digest == CONST`) passes when
     someone updates `CONST` and leaves the epoch alone. Design a tie that can't be satisfied that way.
     For example, a committed history of `(epoch, digest)` pairs where a new digest needs a new epoch.
     Drive it: change a golden, update only the digest, and show the test red.
   - Are the goldens the same on every OS in CI? If a golden is per-target, the tie has to handle that.
   - **List what the tie cannot see:**
     - lossy JPEG, WebP and AVIF bytes;
     - a `Cargo.lock` bump of an encoder crate;
     - a decode change on an input format no golden covers.

     For each, say whether the review-duty clause is the only guard. Say whether a cheap mechanical
     guard exists, such as a lossy-bytes golden pinned on one CI target. The reconciliation rejected a
     full dependency fingerprint: don't re-open that unless you find a cheap form of it, and then only
     as a question.
6. **The upgrade cost.** With `svg` and the epoch in the key, what does a user's committed lockfile
   do on their first 0.9.0 run?
   - Does `--check` exit 7 on the key change alone?
   - Does that already happen today on every version bump, since the key holds `CARGO_PKG_VERSION`?
     Drive it with two version strings, if you can do that without editing `Cargo.toml` on `main`
     (a scratch copy is fine).
   - Is the message clear about the reason?

   If the release forces a lockfile refresh anyway, say so: it decides what B4's migration note must
   carry.
7. **Docs.** List every place that states the key's composition or the `[env]` fields:
   - `docs/cli-reference.md`
   - the `src/build/lock.rs` and `src/build/cache.rs` module docs
   - DEC-059 and any other DEC
   - `RELEASING.md`

   Then draft the AGENTS.md review-duty sentence, as a recommendation for design.
8. **Negative controls.** Name the control that must go red for each criterion:
   - drop `svg` from the signature → the completeness test and the D1 integration test both go red;
   - add a fake byte-affecting feature to `Cargo.toml` → the completeness test goes red;
   - change a golden without an epoch bump → the tie goes red;
   - change a golden and only the recorded digest → the tie still goes red.

   Drive at least the first and the last on a scratch copy, and quote the red lines.

## Settled; don't re-open
- **The cache-backed `--check` stays the default.** `--check --no-cache` is the documented
  regeneration path, and there's no CI auto-detection (maintainer, 2026-12-13). The open STAGE-063
  item about `--check` reading the tree is a separate entry and stays out of this spec.
- **Byte identity is per target** (maintainer, 2026-12-13). The cross-target note-versus-`--strict`
  behaviour doesn't change.
- **No git revision in the key**, and no full dependency fingerprint (reconciliation, E02).
- SPEC-158 (the lockfile size contract, and hash-one-read-encode-another) is a separate spec. If your
  change would touch `cache_key_for`'s read path, name the overlap and stop there.
- No version bump and no CHANGELOG entry at frame. Design writes the Unreleased line; B4 owns the
  version.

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
2. STAGE-063
   (`projects/PROJ-011-surface-reach-and-predictability/stages/STAGE-063-honest-output-and-the-0-8-3-release.md`):
   the "Active again" note, your item, SPEC-158's entry, and the `**Count:**` line.
3. `docs/reviews/2026-12-13-revised-plan.md` §1–§3, and the reconciliation's E02, E03, E04 and §D.
4. `src/build/cache.rs`, `src/build/lock.rs`, and `cache_key_for` in `src/cli/build.rs`.
5. `tests/build_lock.rs`, `tests/build.rs`, and `tests/recipe_corpus_output.rs` with its fixtures.
6. DEC-059, and any DEC that `src/build/` cites for the key or the lockfile.

### Builds and temp folders
- Use your own `CARGO_TARGET_DIR` in your scratchpad, one per feature set, never shared. Measure
  each and delete it at the end.
- Run every experiment in a scratch tree in your scratchpad, never in the repo. A build writes
  `.crustyimg/`, `dist/` and a lockfile next to its manifest.
- Run release builds in the background if they may exceed 2 minutes.
- Say which results are macOS-only. Don't claim another OS from a Mac run. If a question needs CI's
  OS matrix, say so and leave it to build.

### Allocate the id
Run `just new-spec "The build cache's identity: svg and an output epoch" STAGE-063 PROJ-011`.
- If it gives anything other than SPEC-171, `git mv` the spec and its timeline to SPEC-171, and fix
  the id inside both.
- Then run `just advance-cycle SPEC-171 frame`.

### What to write into the stub
- **Front matter:** `type`, `priority` and `complexity` (your sizing); `value_link`; `references`:
  DEC-059 and any DEC you cited; `cycle: frame`.
- **`## Context` and `## Goal`:** what the key misses today, and what holds when this ships.
- **A `## Frame` section directly after `## Goal`**, containing:
  - the verdict;
  - the D1 and D2 reproductions (pasted);
  - the feature audit;
  - the completeness-test option, with the recommendation;
  - the epoch's shape, with the compatibility results in both directions;
  - the tie's design and what it can't see;
  - the upgrade cost;
  - the doc list;
  - the negative controls with their red lines;
  - sizing;
  - scope in and out;
  - the rough build file list;
  - the open maintainer questions, each with your recommendation.
- **`### Out of scope (for this spec specifically)`**, filled in from your scope boundary.
- Leave Acceptance Criteria, Failing Tests and Implementation Context as template placeholders.
- **The timeline:** mark **frame** `[x]` with a 2–4 line summary. Add `[ ]` lines for design
  (`prompts/SPEC-171-design.md`), build, verify and ship. If design and build look small enough to
  be one cycle, ask the maintainer; don't merge the cycles yourself.

### Landing the frame
Frame commits go straight to `main` (AGENTS §13), with no PR.
1. On **go**, run `just advance-cycle SPEC-171 design`. On no-go, leave `cycle: frame`.
2. In STAGE-063's backlog, change your item's marker to `- [ ] **SPEC-171** (framed <date>)`.
   - File any finding outside this spec as a new `- [ ] (not yet written)` entry in the stage it
     belongs to, or in `guidance/ideas.yaml` if it has no stage (AGENTS §10).
   - Re-derive the `**Count:**` line from greps you've just run, and show them. It reads 2026-11-28
     and is stale. Count only the checkboxes above `### Items carried`, as its note says.
3. Commit with `git commit -s`; the DCO sign-off is mandatory. Use the message
   `docs(SPEC-171): frame the build cache's identity`, with the trailer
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
5. Read back what you pushed: `git show --stat HEAD` and the STAGE-063 diff.

### Guardrails
- ⛔ No code, test, script or workflow change on `main`. No DEC, no version bump, no tag, no
  CHANGELOG edit. Nothing leaves your scratchpad except the spec, its timeline and the stage file.
- Don't move or close any other STAGE-063 entry, and don't change STAGE-063's status.
- Don't touch PROJ-017: it's on hold.
- Don't run `decisions-audit`: it takes over 3 minutes.
- **Never poll CI,** and never write your own wait loop.
- **Shell traps:**
  - a piped command reports the pipe's exit code, so redirect output and read `$?`. This matters
    here: the D1 exit codes are the evidence;
  - zsh doesn't word-split unquoted parameters, and `${R}:` needs braces;
  - macOS has no `timeout(1)`;
  - use `/usr/bin/grep`, `/bin/ls` and `/usr/bin/git` for anything you count;
  - a manifest wants integer `version = 1`, a recipe wants string `version = "1"`, and `convert`
    needs `--format`.
- Keep scratch files in your session's scratchpad, never in `~`, `/tmp` or the system temp folder.
- **Budget ~50 exchanges.**

### Measure your own cost
Your transcript is a JSONL under `~/.claude/projects/<slug>/`. `<slug>` is your working directory's
absolute path with every `/`, `.` and `_` replaced by `-`. Your first message is a short paste line,
so find the transcript by your worktree's slug (`docs-spec-171-frame`), and confirm it contains
`SPEC-171 — FRAME prompt`.
- ⚠ **Dedup by `.message.id`.** Count the input and both cache counts once per id, and take the
  **MAX** `output_tokens`. Include any subagent transcripts under the session's `subagents/` folder.
- **Price** at `.message.model`: Opus $5/$25 per MTok, Sonnet $3/$15. cache_creation costs ×1.25 the
  input rate, and cache_read ×0.10.
- Measure at your last turn, **after** the push. Append a `frame` entry to the spec's `cost.sessions`
  in a final small commit, and push it the same way.

### Report back (your final message, which is pasted to the orchestrator)
Plain lists only. The first line is `SPEC-171 frame: GO | NO-GO`, then the commit SHA on `main`.
Then, short:
- D1 and D2 on `main`, with exit codes;
- the feature audit, one line per feature;
- the completeness-test option and why;
- the epoch's shape, and the old/new binary compatibility results;
- the tie's design, its red line, and what it can't see;
- the upgrade cost, and what B4's migration note must say;
- the doc list, and the drafted AGENTS.md sentence;
- the negative controls, with their lines;
- size and why, scope in and out;
- the rough build file list;
- maintainer questions, each with your recommendation;
- any findings outside this spec, and where you filed them;
- which results are macOS-only;
- target dirs measured and deleted;
- any push that was refused, with its exact command;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own
  line.
