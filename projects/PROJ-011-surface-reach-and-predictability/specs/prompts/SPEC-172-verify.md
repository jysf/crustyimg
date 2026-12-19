# SPEC-172 — VERIFY prompt: a tag publishes only a verified revision, and every archive is run first

Cycle: **verify**. Run it in a fresh CLI session, in its own worktree, on **Opus**. You didn't frame,
design or build SPEC-172. Your job is to find what the build's own evidence can't show. A green CI
and 22 ticked ACs are claims until you drive them.

The session is **read-only**, except for one scratch PR that the spec makes verify's job (below).

```
just wt verify/spec-172 -- --model opus
```

Put the worktree on the PR's code. The fresh branch has nothing on it to lose:
```
git fetch origin feat/spec-172-release-gate:refs/remotes/origin/feat/spec-172-release-gate
git reset --hard origin/feat/spec-172-release-gate
```

When this was written, draft PR #294's head was `4d7f9258`, a spec-only commit on top of the code
commit `c5d14d14`. CI ran at `c5d14d14` and was green: 18 checks passed and 12 skipped, the skips
being the release jobs in `plan` mode and the code-gated CI legs. Record the SHA you verify.

These are 0.9.0 blockers B1 and B2. The release waits on your verdict, **and on one control only
the maintainer can run** (AC-23, the branch tag). Your verdict covers everything else. Say plainly
that AC-23 is still open.

The maintainer pastes your final message back to the orchestrator, so it must stand on its own.
**Write it as plain lists, not box-drawn tables.**

⛔ **Don't merge PR #294, don't mark it ready, and don't push any tag.**

## What the build claims
- **The diff (15 files):**
  - new: `scripts/release-gate.sh`, `scripts/release-smoke.sh`, `scripts/png-check.py`,
    `.github/workflows/release-gate.yml` and `release-smoke.yml`;
  - changed: `dist-workspace.toml`, `release.yml` (regenerated, 29 lines),
    `scripts/check-release-pipeline.sh`, `publish-crates.yml`, `ci.yml`, `pages.yml`,
    `scheduled-audit.yml`, `RELEASING.md` and DEC-111;
  - the spec.
- **Harnesses:**
  - gate: 27 rows; all 27 red against an always-pass stub, then 0 failed;
  - smoke: 19 rows; all 19 red, then 0 failed;
  - PNG checker: 9 rows; all 9 red, then 0 failed;
  - pipeline check: `9 checks, 3 failed` on `main`, `9 checks, 0 failed` after the regenerate.

  The red runs used scratch stubs, not a committed stub, so the red state isn't in git history.
- **Mutants:**
  - GM1 → G14; GM2 → G16 newest-last; GM3 → G5; GM4 → G7; GM5 → G12a and G13; GM6 → G2; GM7 → G20;
  - SM1 → S9 and S10c; SM2 → S1, S6 and S7;
  - the five PNG mutants → P3, P4, P5, P7 and P8, one each;
  - NC-pipe: C3 and C8 red, 2 failed;
  - NC-C8 by hand: C1, C2 and C8 red. With a stand-in dist, C8 alone;
  - NC-C9a–g: C9 alone, each.
- **One test change:** G6 used to assert a `skipped:` line the spec doesn't require. That would have
  put G6 in GM3's red set, so the build **removed that assertion**.
- **CI at `c5d14d14`:**
  - `publish-crates / dry-run` (run 50527200955, job 155905390894) printed all five summaries;
  - the release `plan` job passed (run 50527201061);
  - the three required legs (run 50527200943) and DCO passed;
  - no Node-20 annotation remains.
- **Deviations:** none claimed. The PNG checker's bad-signature message reads `not a PNG (bad
  signature)`; the spec didn't fix its wording.

## Gaps the orchestrator saw
Check each one and classify it. Don't fix any of them.
- **The scratch upload PR is the only proof of B2 on real runners,** and of the gate's PR-mode
  token reads. It's yours to run (below).
- **The comments cite ids.** `release-gate.yml` line 3 and `release-smoke.yml`'s header say
  `(DEC-111)`, and `release-gate.sh` has one hit too. Project rule: comments and user-facing text are
  behaviour-first, with no spec or DEC ids. Grep every added line outside `decisions/` and the spec,
  and list each hit as **wording**.
- **The G6 change.** Was removing the `skipped:` assertion right, or did it loosen G6 below what
  AC-3 or AC-4 promises? Read G6's fixture, its assertions and the AC text. If a mixed
  skipped-and-failed run could now print a misleading message and pass the row, that's **assert**.
- **Where the self-tests run.** They run only in `publish-crates.yml`'s dry-run job. That job is
  path-filtered to release files, and it isn't a required check. Can a PR change
  `scripts/release-gate.sh` and merge while its self-test is red? Is every new file in the paths
  list? Say what guards the scripts on a PR that touches only them, and whether that's enough for
  0.9.0. A gap here is **claim** only if the spec says the check is required; otherwise list it as a
  follow-up.
- **"Skipped never passes `host`."**
  - Read the generated `release.yml`. The gate's caller job has dist's
    `if: publishing == 'true' || pr_run_mode == 'upload'`. Reason through a tag push where `plan`
    reports `publishing` false: is `host` then held by its own `if:`?
  - Confirm C9 rejects `if:` and `continue-on-error` at **every** level: job, step and matrix entry.
    Drive one edit C9's controls didn't cover, for example `if:` on the matrix-level
    `strategy`, or `continue-on-error` at the job level of the smoke.
- **The gate's not-a-tag path.** It keys on `GITHUB_EVENT_NAME` checked against `GITHUB_REF`. Drive
  the cross cases the rows may have missed: `push` with a `refs/tags/` ref but `GITHUB_REF_TYPE=branch`,
  and `pull_request` with an empty ref. Each must refuse, or end at `nothing decided` without ever
  printing `GATE PASSED`.
- **Windows and the plan JSON.** The smoke passes `inputs.plan` (about 14 KB) through an env var on
  `windows-2022`, where the limit is about 32 KB. The scratch PR proves today's size; say how much
  headroom is left, and what fails, and how loudly, if a future plan outgrows it.
- **The Node-20 bumps.** `upload-pages-artifact` v5 drops dotfiles by default. Confirm the Pages
  build job on the PR uploaded the same file list as the last `main` deploy, or say the deploy only
  runs on `main` and leave it for ship to check after merge.
- **The text.** Read the RELEASING.md steps and the DEC-111 amendment against the generated job
  order. Every job name they cite must exist in `release.yml`. The branch-tag checklist in the spec
  must name `feat/spec-172-release-gate`.

## The scratch upload PR (the one write you may make)
This proves AC-22. The spec's proof plan makes it a step you must run.
1. From PR #294's head, create `verify/spec-172-upload-scratch`. Make one commit that adds
   `pr-run-mode = "upload"` under `[dist]` in `dist-workspace.toml` and regenerates `release.yml`
   with `dist generate --mode=ci` (check that `dist --version` is 0.32.0).
2. Push it in its own plain call. Open a **draft** PR with **base `feat/spec-172-release-gate`**,
   not `main`: a scratch PR against a base without the guard can't prove it. Title
   `DO NOT MERGE: SPEC-172 verify scratch (upload mode)`, with a one-line body saying it runs the
   gate and the smoke on real runners and will be closed.
3. Confirm the Release workflow started for that PR (`gh run list --workflow release.yml --branch
   verify/spec-172-upload-scratch`). If it didn't start because of the base branch, stop and report.
4. Start `gh pr checks <N> --watch` **once, in the background**, and go on with the rest.
5. When it exits, read each log once and quote, with run and job ids:
   - the four `build-local-artifacts` jobs: success;
   - `custom-release-gate`: `NOT A TAG PUSH`, both `token check: … readable` lines, and
     `GATE: pull request, nothing decided.` It must not print `GATE PASSED`;
   - each of the four smoke legs (`macos-15`, `macos-15-intel`, `ubuntu-22.04`, `windows-2022`):
     which archive it unpacked, `version ok: crustyimg <Cargo.toml version>`, the PNG `decode ok`
     line, and `SMOKE OK`;
   - C2 red in the dry-run job (`pr_run_mode is upload, expected plan`), as expected there only.
6. Close the PR with `gh pr close <N> --delete-branch`, and confirm with `git ls-remote origin` that
   the branch is gone.

Nothing else is pushed: no commit to PR #294, no commit to `main`, no tag. If a push is refused,
stop and report the exact command.

## Read first
1. The spec on the PR branch, in full:
   `projects/PROJ-011-surface-reach-and-predictability/specs/SPEC-172-a-tag-publishes-only-a-verified-revision-and-every-archive-is-run-first.md`.
   That means `## Frame` with its rulings, `## Design`, the ACs, the Failing Tests, the negative
   controls and the proof plan, Implementation Context, and Build Completion.
2. DEC-111 on `main` and on the PR, so you can read the amendment as a diff.
3. Every new script and workflow in full, and the `release.yml` diff.
4. `scripts/check-release-pipeline.sh` in full.
5. AGENTS §15 and §16: driving the worst input of a bound or a "can't happen", red sets from one
   complete run, `cmp` before reading a mutant, and classifying every finding.
6. `projects/PROJ-011-surface-reach-and-predictability/HANDOFF.md`, "Traps this wave paid for".

## Check, in order
1. **Scope.**
   - Compare `git diff --name-only origin/main...HEAD` with the spec's `### Every file the build
     touches`.
   - `release.yml` must equal a fresh `dist generate --mode=ci` from the PR's `dist-workspace.toml`.
   - `ci.yml`, `pages.yml` and `scheduled-audit.yml` must change only `uses:` lines.
   - Every commit must be signed off, and the PR must merge cleanly onto current `main`.
   - Run `gh pr list --state open --json number,files` once.
2. **The harnesses.** Run the three self-tests and the pipeline check yourself, and quote the
   summaries. Then read the rows against the ACs:
   - does each AC that names two things have a row for each?
   - does each row assert its message and its exit code, not only one?
3. **The mutants.** Re-drive NC-pipe, NC-C8 (the stand-in form), three NC-C9 controls of your choice,
   GM1, GM3 and SM1, with the spec's quoted edits, and compare each red set with the build's. Then
   one mutant of your own in each script, picked where the rows look thinnest. Say what catches it,
   or that nothing does.
4. **The gate against the real API** (GETs only): run the committed gate the way the frame and
   design did, on v0.8.2's commit, 4bd5e4d8, `main`'s tip and 1a1e7de0. Paste each verdict.
5. **The smoke on a real archive** (macOS-only): `dist build` the aarch64 archive from the PR head
   and run `scripts/release-smoke.sh` on it, then once with a wrong expected version. Paste both.
6. **The gaps above,** each classified.
7. **The text.**
   - Run `/usr/bin/grep -n -E 'SPEC-|STAGE-|DEC-|PROJ-'` over every added line outside `decisions/`
     and the spec. Any hit is a finding.
   - Check every count the docs and comments state ("four legs", "nine checks") against the code.
8. **CI.** Run `gh pr checks 294` once at the head, and name any leg still pending. Read the
   dry-run job's five summary lines once.
9. **The scratch PR**, as above.

## Classify every finding (AGENTS §15)
Give each punch item and optional cleanup one of these kinds:
- **wording:** a doc, comment, spec cell or table cell that misstates what the code already does;
- **assert:** a missing or loose assertion, where the behaviour is already right;
- **claim:** a fix that would change what a doc or test claims is true, or how the code behaves.

Only a **claim** needs a re-verify after its punch list. For every bound, count or "can't happen"
in the spec, say whether it was driven, by whom, and over what range. Examples: "skipped never
passes `host`", "the PR path never prints GATE PASSED", "each leg finds only its own archive".

## Guardrails
- ⛔ No merge, no `gh pr ready`, no tag, no workflow dispatch, no CI re-run, and no commits or pushes
  except the scratch PR. `gh api` calls are GET only. Report; don't fix.
- Run every mutation on a scratch copy, never on the working files.
  - Show `git status --porcelain` empty after each run.
  - Before you read a run, show the copy differs (`cmp` and a byte count), and that the edit
    matched exactly once.
- **Never poll CI,** and never write your own wait loop. The one background `--watch` is enough.
- **Never drive the maintainer's browser.**
- **Shell traps:**
  - a piped command reports the pipe's exit code, so redirect output and read `$?`;
  - zsh doesn't word-split unquoted parameters, and `${R}:` needs braces;
  - macOS has no `timeout(1)`;
  - use `/usr/bin/grep`, `/bin/ls` and `/usr/bin/git` for anything you count.
- Keep scratch copies and any `dist build` output in your scratchpad. At the end, measure and delete
  them, and leave the tree clean, with no `smoke-work/`.
- Say which results are macOS-only, and which only the scratch PR's runners proved.
- **Budget ~70 exchanges.**

## Measure your own cost
Your transcript is a JSONL under `~/.claude/projects/<slug>/`. `<slug>` is your working directory's
absolute path with every `/`, `.` and `_` replaced by `-`. Find it by your worktree's slug
(`verify-spec-172`), and confirm it contains `SPEC-172 — VERIFY prompt`.
- Dedup by `.message.id`: count the input and both cache counts once per id, and take the **MAX**
  `output_tokens`. Include any subagent transcripts.
- Price at `.message.model`: Opus $5/$25 per MTok, Sonnet $3/$15, Haiku $1/$5. cache_creation costs
  ×1.25 the input rate, and cache_read ×0.10.
- Measure at your last turn. You're read-only, so report the numbers; ship writes them into
  `cost.sessions`.

## Report back (your final message, which is pasted to the orchestrator)
Plain lists only. The first line is exactly one of:
- `✅ APPROVED — PR #294 at commit <SHA>, pending the maintainer's branch-tag control (AC-23).`
- `⚠ PUNCH LIST — PR #294 at <SHA> needs: <one-line summary>.`
- `❌ REJECTED — <reason>.`

Then:
- items 1–9, one or two lines each, with the evidence;
- the scratch PR: its number, each leg's lines with run and job ids, and confirmation that it's
  closed and the branch deleted;
- the gaps the orchestrator saw, each with its kind;
- the punch items, numbered, each with its kind, its evidence, the fix you'd expect, and whether it
  lands on the PR or on `main`;
- optional cleanups, listed separately, each with its kind;
- findings outside this spec, each with where it belongs (a stage entry or `guidance/ideas.yaml`);
- whether the branch-tag checklist in the spec is ready to hand to the maintainer as written, and
  any correction to it;
- which results are macOS-only, and which only the runners proved;
- scratch copies and target dirs measured and deleted;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own
  line.
