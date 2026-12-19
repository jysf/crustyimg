# SPEC-171 — DESIGN prompt: the build cache's identity (`svg` and an output epoch)

Cycle: **design**. Run it in a fresh CLI session, in its own worktree, on **Opus**:

```
just wt docs/spec-171-design -- --model opus
```

Start from the stub the frame session pushed to `main` (929124c9, cost entry 89a7a951):
`projects/PROJ-011-surface-reach-and-predictability/specs/SPEC-171-the-build-cache-s-identity-svg-and-an-output-epoch.md`.
It should already have `cycle: design`.

This is 0.9.0 blocker 3 (`docs/reviews/2026-12-13-revised-plan.md` §2). 0.9.0 is held for it, so
design tight. **Read the stub's `## Frame` section first.** It holds the reproductions and the scratch
patch's results, and it is your binding scope.

## Rulings (maintainer, 2026-12-17): settled, don't re-open
These answer the four questions in the stub's `## Frame`. Copy them into that section, under its
`### Open maintainer questions`, as answered: one line each, with the date.

1. **The golden tie is met by two things together, as the frame recommended:**
   - **(A)** the recorded corpus digest goes into the key (tag 9), so a golden change re-keys every
     cache entry even when someone skips the epoch bump;
   - **(B)** a CI step fails when `tests/fixtures/recipe_corpus/*.output` changed against the base
     but `OUTPUT_EPOCH` did not.

   **(B) must run in a required check.** Today the required checks are the three
   `build / test / clippy / fmt (<os>)` legs, all from the `check` job in `.github/workflows/ci.yml`.
   A step in any other job is only advisory. Running it on one leg is enough, because it reads
   committed files. Design what it does on a `push` to `main`, where there is no PR base: compare
   against `github.event.before`, or skip with a printed reason. Say which, and why.
2. **`--check` names a tool change as one. In scope, XS.**
   - When the committed and current `[env]` differ in `crustyimg_version`, `features` or
     `output_epoch`, print one line before the per-output drift lines. It names what changed and
     gives the refresh command.
   - The exit code is unchanged (7).
   - Find out whether `--frozen` reaches the same path, and cover it if it does.
3. **No extra byte guards in B3.** Lossy-byte goldens and a `Cargo.lock` crate list stay in the
   unscheduled STAGE-063 item the frame filed. The AGENTS.md review duty is the guard for 0.9.0.
4. **No `CACHE_SCHEMA_VERSION` bump.** Amend DEC-058:
   - the schema is bumped for the cache's own logic and entry frame;
   - a key-composition change that already moves every key needs no bump;
   - schema 2 stays reserved for E11.

## Scope (from the frame; binding)
- **In:**
  - `svg` keyed, through a `KEYED_FEATURES` / `BYTE_NEUTRAL_FEATURES` table;
  - `OUTPUT_EPOCH = 1` (tag 8) and the recorded corpus digest (tag 9), both absorbed in
    `compute_key_with_schema`;
  - `[env] output_epoch` with `#[serde(default)]`;
  - the completeness test, the tie test, the D1 integration test and the compatibility tests;
  - the CI base-diff step;
  - the `--check` message (ruling 2);
  - the stale `""` doc comments;
  - the docs list from the frame;
  - the DEC-058 and DEC-059 amendments;
  - the AGENTS.md review-duty sentence (the frame's draft is your starting point);
  - one CHANGELOG `Unreleased` entry.
- **Out:** everything the stub's `### Out of scope` lists, plus anything ruled out above.

## Design calls that are yours
- **The D1 integration test.** The frame designed it but didn't drive it. It needs two feature
  sets: the frame's plan runs it in the lean CI leg and seeds the cache under the default build's
  key. Work out how a test in one build computes the other build's key without hard-coding a
  digest that rots, then drive the test RED on `main` the way it will run in CI. If it can't
  run in a required leg, say so, and give the closest required guard.
- **How the digest gets recorded and checked.**
  - The digest covers every committed `*.output`, sorted, with CRLF→LF and comment lines
    dropped. The frame drove that only on macOS. Make the test's normalization explicit, so a
    Windows checkout with `core.autocrlf` gives the same digest.
  - Name the bless path, so re-blessing a golden prints the new digest and the epoch to bump.
    Extend the existing `CRUSTYIMG_BLESS=1` flow if you can.
- **The compatibility tests.** Pin both directions without a 0.8.2 binary in CI:
  - **new binary, old lockfile:** a lockfile with no `output_epoch` parses, then reports drift;
  - **old binary, new lockfile:** a fixture string shows the refusal.

  If the old direction can only be shown by a fixture of the error text, say that is a
  description, not a guard (AGENTS §16), and keep it out of the AC count.
- **The `--check` line's wording.** Draft it behaviour-first, with no spec or DEC ids. Drive it on a
  scratch build against a 0.8.2-written lockfile and paste the output.
- **The AGENTS.md sentence.** Decide where it goes: the frame's draft names a section; choose the
  one a reviewer reads. Keep the list of byte-moving changes: codec settings, pixel maths, and a
  `Cargo.lock` bump of a codec, resize or SVG crate.
- **Size.** The frame says S. It stays S if the tests add up: one completeness test, one tie test,
  one D1 test, two compatibility tests, one message test and the CI step. If any AC must be tested
  on every OS or every feature set separately, re-size and report before writing.

## Overlap the orchestrator needs to know about
- **SPEC-158** (reserved, not designed) also lives in `src/build/` and `src/cli/build.rs`. The frame
  keeps `cache_key_for`'s read path untouched. Keep it that way, and list each function you touch
  in `src/cli/build.rs` and `src/build/lock.rs`.
- **B1+B2** (the release gate) will touch `.github/workflows/`. Your CI step touches `ci.yml`. Name
  the job and the step, so a later spec can see the overlap.
- Write the `### Overlap with other open work` map from `gh pr list --state open --json
  number,title,files` and `git branch -r`, with the date and time, as the template says.

## DECs to read
- DEC-058 (the cache key and its schema) and DEC-059 (the lockfile), with the lines the frame cites.
- DEC-081 (`avif` on by default, which is why `""` is stale).
- DEC-015 (exit codes).
- Any DEC that `src/build/` cites; run `grep -rn 'DEC-' src/build`.

The highest DEC on `main` is DEC-120. This spec amends two DECs. Write a new one only if an
amendment can't hold the decision, and say why.

---

## Rules every design session follows

**You are the design cycle only.** Write the spec; don't build it. The maintainer will paste this
prompt into a fresh CLI session and paste your final message back to the orchestrator, so that
message must stand on its own. **Write it as plain lists, not box-drawn tables.**

### Step 0 — get onto current `main`
Run `git fetch origin`, then `git checkout --detach origin/main`. The stub must be at SPEC-171 with
`cycle: design`. If it's missing or still says `cycle: frame`, stop and report; don't create it. If
`git status` shows you are in the maintainer's main checkout rather than a worktree, stop and say
so.

### Read first
1. `/AGENTS.md`: §2 sizing, §8 cycles, §10 cross-refs, §12 tests, §13 git, §15 and §16.
2. `projects/PROJ-011-surface-reach-and-predictability/HANDOFF.md`, its "Read first" and "Traps
   this wave paid for". The traps are binding.
3. STAGE-063's "Active again" note and your backlog item.
4. The stub in full, including `## Frame`.
5. `src/build/cache.rs`, `src/build/lock.rs`, the `--check` and `--frozen` paths in
   `src/cli/build.rs`, `tests/build_lock.rs`, `tests/build.rs`, `tests/recipe_corpus_output.rs`, and
   the `check` job in `.github/workflows/ci.yml`.
6. A recent shipped spec as the shape to match: `specs/done/SPEC-129-*.md`.

### How to design well here
- **Read the code before writing the spec.** Cite `file:line`.
- **Drive the current behaviour** on a release build of `main` before you describe it, using your
  own `CARGO_TARGET_DIR` in your scratchpad. Give every measurement a negative control, and say
  what it is.
- **Every AC names its surface** (`build`, `build --check`, `build --frozen`, the test suite, or CI),
  and the Failing Tests section lists each test by name with why it is RED on `main` today. A CI
  step can't be RED in a unit test: say how verify proves it, for example a scratch PR that
  changes a golden.
- **Count the nouns in every AC against the Failing Tests list.** An AC that names two things
  needs a test for each.
- **Name the negative control for each independent condition** (AGENTS §15), so verify knows what
  to revert. Start from the frame's four.
- List **every source file the build will touch** in Implementation Context.
- Write comments and user-facing text behaviour-first, with no spec or DEC ids.
- Say which of your results are macOS-only. Don't claim another OS from a Mac run.

### What to write
- Fill Acceptance Criteria, Failing Tests and Implementation Context. Keep `## Frame`, with the
  rulings added.
- Write the failing tests themselves on `main` only if AGENTS §13 says design commits them there;
  otherwise specify them fully in the spec, so build writes them first.
- The DEC amendments and the AGENTS.md sentence are build-cycle edits. Specify their exact text in
  the spec.
- **The timeline:** mark **design** `[x]` with a 2–4 line summary, and point the build line at
  `prompts/SPEC-171-build.md` (the orchestrator writes it).

### Landing the design
Design commits go straight to `main` (AGENTS §13), with no PR.
1. Run `just advance-cycle SPEC-171 build`.
2. Commit with `git commit -s`; the DCO sign-off is mandatory. Use the message
   `docs(SPEC-171): design the build cache's identity`, with the trailer
   `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
3. **Push in separate tool calls:**
   1. Run `git fetch origin`, then `git rebase origin/main`.
   2. Run `git push origin HEAD:main` on its own, with nothing chained before it and nothing piped
      after it. If it's rejected for being behind, repeat step 1 and then this step.
   3. A "Changes must be made through a pull request" notice can still mean the push landed. Check
      with `git ls-remote origin refs/heads/main`.
   4. ⛔ **If a permission check refuses the push, stop and report** the commits and the exact
      command. Don't retry it in another form.
4. Read back what you pushed: `git show --stat HEAD`.

### Guardrails
- ⛔ No production code, test, script or workflow change on `main`, beyond what AGENTS §13 lets
  design commit. No version bump, no tag, no CHANGELOG edit. No DEC edit at design: specify the
  text instead.
- Don't move or close any other STAGE-063 entry. Don't touch PROJ-017: it's on hold.
- Don't run `decisions-audit`: it takes over 3 minutes.
- **Never poll CI,** and never write your own wait loop.
- **Shell traps:**
  - a piped command reports the pipe's exit code, so redirect output and read `$?`;
  - zsh doesn't word-split unquoted parameters;
  - macOS has no `timeout(1)`;
  - use `/usr/bin/grep`, `/bin/ls` and `/usr/bin/git` for anything you count;
  - a manifest wants integer `version = 1`, a recipe wants string `version = "1"`.
- **Drive an old binary's lockfile compatibility with `--check` first.** A plain `build` rewrites
  the unknown field away and fakes a pass (the frame paid for this).
- Keep scratch files in your session's scratchpad. Delete your target dirs at the end and report
  their sizes.
- **Budget ~50 exchanges.**

### Measure your own cost
Your transcript is a JSONL under `~/.claude/projects/<slug>/`. `<slug>` is your working directory's
absolute path with every `/`, `.` and `_` replaced by `-`. Find it by your worktree's slug
(`docs-spec-171-design`), and confirm it contains `SPEC-171 — DESIGN prompt`.
- ⚠ **Dedup by `.message.id`.** Count the input and both cache counts once per id, and take the
  **MAX** `output_tokens`. Include any subagent transcripts.
- **Price** at `.message.model`: Opus $5/$25 per MTok, Sonnet $3/$15. cache_creation costs ×1.25 the
  input rate, and cache_read ×0.10.
- Measure **after** the push. Append a `design` entry to the spec's `cost.sessions` in a final
  small commit, and push it the same way.

### Report back (your final message, which is pasted to the orchestrator)
Plain lists only. The first line is `SPEC-171 design: DONE | BLOCKED`, then the commit SHA on
`main`. Then, short:
- the ACs, one line each, with their surface;
- the failing tests by name, and why each is RED on `main`;
- how the D1 integration test computes the other build's key, and where it runs in CI;
- the CI step's job, leg and push-to-`main` behaviour, and whether it is in a required check;
- the `--check` line as driven, pasted;
- the digest's normalization, and the bless path;
- the negative controls, one per condition;
- the DEC amendment and AGENTS.md text, summarised;
- the build file list, with the functions touched in shared files;
- the overlap map, with the date and time;
- size, and whether it stayed S;
- anything you found wrong in the frame, and any maintainer questions;
- which results are macOS-only;
- target dirs measured and deleted;
- any push that was refused, with its exact command;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own
  line.
