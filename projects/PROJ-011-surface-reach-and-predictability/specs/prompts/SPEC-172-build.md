# SPEC-172 — BUILD prompt: a tag publishes only a verified revision, and every archive is run first

Cycle: **build**. Run it in a fresh CLI session, in its own worktree, on **Sonnet** (verify runs on
Opus):

```
just wt feat/spec-172-release-gate -- --model sonnet
```

The spec is
`projects/PROJ-011-surface-reach-and-predictability/specs/SPEC-172-a-tag-publishes-only-a-verified-revision-and-every-archive-is-run-first.md`,
at `cycle: build`, designed in fcee53b5. **The spec is your whole contract.** It has 24 ACs; the
self-test rows G1–G24, S1–S15 and P1–P9; the C3, C8 and C9 assertions; the exact text for
RELEASING.md, DEC-111 and the script header; and the file list. Build what it says. Where it's
wrong, stop and report; don't redesign it.

These are 0.9.0 blockers B1 and B2. The release is held for them.

The maintainer pastes your final message back to the orchestrator, so it must stand on its own.
**Write it as plain lists, not box-drawn tables.**

## Settled; don't re-open
- The five maintainer rulings (2026-12-19), in the spec's `### Open maintainer questions`.
- The design's prototypes were **not committed**. Write the scripts and workflows from the spec's
  `## Design` text, in the shape of `scripts/release-publish-guard.sh`.
- `release.yml` is **regenerated only**, with `dist generate --mode=ci` from cargo-dist **0.32.0**
  (check `dist --version` first; stop if it differs). Never hand-edit it; C1 compares it byte for
  byte.
- `pr-run-mode` stays `plan`. The scratch `upload` PR is verify's, not yours.
- No `Cargo.toml` or `Cargo.lock` change, no version bump, no CHANGELOG entry, no tag.
- The feature branch is `feat/spec-172-release-gate`. Put that name where the spec's branch-tag
  checklist says `feat/spec-172-<slug>`.

## Step 0 — check
1. Run `git fetch origin`, then `git checkout --detach origin/main`.
2. ⛔ Go on only if all of these hold; otherwise stop and report:
   - the spec reads `cycle: build`;
   - its `## Failing Tests` lists the G, S and P rows and the C3/C8/C9 output;
   - `dist --version` prints `cargo-dist 0.32.0`;
   - `gh pr list --state open --json number,title,files` lists no PR that touches a file in the
     spec's `### Every file the build touches`. PR #293 adds only prompt files, so it doesn't count.
3. Re-run the overlap map: `git branch -r`, then diff each branch ahead of `main` against it. Record
   anything the spec's `### Overlap with other open work` missed, with the date and time, in Build
   Completion.
4. Read, in order:
   - the spec in full, especially `## Design`, `### Coverage map`, `## Failing Tests`, `### Text for
     the build to write` and `## Notes for the Implementer`;
   - `/AGENTS.md` §12, §13, §15 (build and verify) and §16;
   - `projects/PROJ-011-surface-reach-and-predictability/HANDOFF.md`, "Traps this wave paid
     for". Traps 7 and 14 are cited by the spec;
   - every file in the spec's list, before you change it.

## The build
1. Branch: `git checkout -b feat/spec-172-release-gate`. Set `agents.implementer` to
   `claude-sonnet-5-5` in the spec's front matter.
2. **Tests first.** Write each script's `--self-test` with every row the spec names (G1–G24, S1–S15,
   P1–P9), and the new C3, C8 and C9 assertions in `scripts/check-release-pipeline.sh`. Then show each
   harness RED, and record it in Build Completion:
   - the three self-tests against a stub that always passes. For the gate, that's one that prints
     `GATE PASSED` and exits 0; the smoke and PNG stubs are the same idea. Paste the red row count
     and the first three red rows of each;
   - `check-release-pipeline.sh` against `main`'s pipeline: expect `9 checks, 3 failed` (C3, C8, C9).
     Paste the FAIL lines.
3. **Checkpoint:** commit with `git commit -s`, push (see Pushing), and open a **draft** PR:
   - title `ci(SPEC-172): publish only a verified revision, and run every archive first`;
   - the body names the spec and both blockers, lists the files, says the scratch upload PR and the
     branch tag are verify's and the maintainer's, and ends with
     `🤖 Generated with [Claude Code](https://claude.com/claude-code)`.
4. **Write the scripts** until each self-test is green: `scripts/release-gate.sh`,
   `scripts/release-smoke.sh`, `scripts/png-check.py`.
   - Heed the Notes: never call a function that can fail inside `$(…)`; the smoke's work folder is
     `smoke-work/` under the repo root.
   - `shellcheck` both shell scripts with zero findings, and paste the command and its exit code.
5. **The workflows and the regenerate.**
   - Write `.github/workflows/release-gate.yml` and `release-smoke.yml` as specified: `workflow_call`
     only, no `if:` and no `continue-on-error` on any job or step, no secret read, and four smoke legs.
   - Edit `dist-workspace.toml` (the two hooks and `github-custom-job-permissions`), then run
     `dist generate --mode=ci`. Show `git diff --stat .github/workflows/release.yml`, and quote the
     generated `needs:` of `custom-release-gate`, `custom-release-smoke` and `host`, plus `host`'s
     `if:`.
   - Parse both new workflows with `ruby -ryaml`, as C9 does.
   - Run `scripts/check-release-pipeline.sh` and paste `9 checks, 0 failed`.
6. **CI wiring and the Node-20 bumps.**
   - `publish-crates.yml`: the three self-test steps in the dry-run job, and the five new paths in
     its `pull_request` paths list.
   - Bump `ci.yml`, `pages.yml` and `scheduled-audit.yml` to the targets in the spec's Node-20
     section. Then grep each old `@v4`/`@v3`/`@v5` pin it names, show zero hits, and cite the grep.
     `ci.yml:209–243` (SPEC-171's output-epoch step) must be byte-identical; show `git diff` touches
     only the `uses:` lines.
7. **The text.** Make the RELEASING.md, DEC-111 and check-script header edits with their exact text
   from `### Text for the build to write`. Use the block-list `affected_scope` form (trap 7).
8. **Mutants,** each on a scratch copy in your scratchpad, never on the file under test (trap 14):
   - GM1–GM7 on the gate, SM1 and SM2 on the smoke, the five PNG mutants;
   - NC-pipe, both forms of NC-C8, and NC-C9a–g on `check-release-pipeline.sh`.

   Before each run, show the copy differs (`cmp` and a byte count) and that the edit matched exactly
   once. Then paste the red set from one complete run of the harness; don't predict it. Each red set
   must match the rows the spec names. If one doesn't, stop and report it.
9. **Commit and push the code** as a second checkpoint. Then start `gh pr checks <N> --watch` **once,
   in the background**, and don't wait on it.
10. **CI.** When the watch exits, read each leg's log once:
    - `publish-crates / dry-run`: the three self-test summary lines (`N rows, 0 failed`) and the
      pipeline check's `9 checks, 0 failed`. This is the first time these run on Linux;
    - the release workflow's `plan` job on the PR (it runs in `plan` mode). Quote that it succeeded;
    - the three required `build / test / clippy / fmt` legs, and the DCO check.

    If any leg fails, paste the FAIL lines with the run and job ids and stop; don't re-run it. A
    green macOS run is not the matrix. The smoke and the gate don't run on this PR. That is expected;
    verify's scratch upload PR runs them.
11. **Build Completion.** Fill it in:
    - the branch and the PR;
    - each AC ticked with its evidence (tick them in `## Acceptance Criteria` too). AC-22 and AC-23
      stay unticked, marked "verify" and "maintainer";
    - each harness's red, then green;
    - the shellcheck and YAML-parse results;
    - the generated `needs:` and `host.if` lines;
    - the mutants' red sets;
    - the CI lines, with run and job ids;
    - the branch-tag checklist with the real branch name filled in;
    - deviations, or "none";
    - follow-ups, or "none";
    - the three reflection answers.
12. **Cost and cycle.** Measure your cost (below), add a `build` entry to `cost.sessions`, run
    `just advance-cycle SPEC-172 verify`, commit, and push. **The PR stays a draft.**

## Pushing
- Each push is its own plain tool call, with nothing chained before it and nothing piped after it
  (AGENTS §13). The first one is `git push -u origin HEAD:feat/spec-172-release-gate`.
- On a refusal, stop and report the exact command. Don't retry it in another form.
- Never rebase the branch once it is on GitHub, and never force-push. If a push is rejected as
  behind, run `git pull --no-rebase origin feat/spec-172-release-gate` and push again.
- Every commit uses `git commit -s` (DCO) and the trailer
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Guardrails
- ⛔ **No tag push, no workflow dispatch, no re-run, no repository-setting change, no second PR.**
  `gh api` calls are GET only.
- ⛔ **Nothing on `main`.** All work is on the branch. The orchestrator keeps the timeline and the
  stage file. Don't edit either.
- ⛔ **On the branch, only these:** the files in the spec's `### Every file the build touches`, plus
  the spec itself (its front matter, Build Completion, AC ticks and cost). Nothing else: no other
  DEC, no `Cargo.toml`, no hand edit to `release.yml`.
- No `gh pr ready`, and no merge.
- **Never poll CI,** and never write your own wait loop. The one background `--watch` is enough.
- **Never drive the maintainer's browser.**
- **Shell traps:**
  - a piped command reports the pipe's exit code, so redirect output and read `$?`;
  - zsh doesn't word-split unquoted parameters, and `${R}:` needs braces;
  - macOS has no `timeout(1)`;
  - use `/usr/bin/grep`, `/bin/ls` and `/usr/bin/git` for anything you count.
- Comments, script output and user-facing text are behaviour-first, with no spec or DEC ids. The
  DEC amendment may name the spec.
- Keep scratch files, scratch copies and any `dist build` output in your scratchpad. At the end,
  measure and delete them, and report their sizes.
- **Long builds checkpoint:** push after step 3 and after step 9, even if later steps are not done.
- **Budget ~80 exchanges.** If you reach it before CI, push what you have, fill Build Completion
  with what's done and what's left, and report.

## Measure your own cost
Your transcript is a JSONL under `~/.claude/projects/<slug>/`. `<slug>` is your working directory's
absolute path with every `/`, `.` and `_` replaced by `-`. Find it by your worktree's slug
(`feat-spec-172-release-gate`), and confirm it contains `SPEC-172 — BUILD prompt`.
- Dedup by `.message.id`: count the input and both cache counts once per id, and take the **MAX**
  `output_tokens`. Include any subagent transcripts.
- Price at `.message.model`: Sonnet $3/$15 per MTok, Opus $5/$25, Haiku $1/$5. cache_creation costs
  ×1.25 the input rate, and cache_read ×0.10.
- Measure at your last turn, after your last push, and say so in the entry's note.

## Report back (your final message, which is pasted to the orchestrator)
Plain lists only. The first line is
`SPEC-172 build: draft PR #<N> at <head SHA> — CI <green | red: legs>`. Then:
- each harness's red and green, with row counts;
- shellcheck and the YAML parse;
- the generated `needs:` for the gate, the smoke and `host`, and `host.if`, quoted;
- the mutants, each with its red set and proof that its copy differed;
- the CI lines: the dry-run job's four summary lines, the `plan` job, the required legs and DCO,
  with run and job ids;
- each AC on one line, with its evidence;
- the branch-tag checklist's first line, with the real branch name;
- anything the overlap re-check found;
- deviations, follow-ups, and the three reflection answers;
- scratch copies and target dirs measured and deleted;
- any push that was refused, with its exact command;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own
  line.
