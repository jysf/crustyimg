# SPEC-172 — DESIGN prompt: a tag publishes only a verified revision, and every archive is run first

Cycle: **design**. Run it in a fresh CLI session, in its own worktree, on **Opus**:

```
just wt docs/spec-172-design -- --model opus
```

Start from the stub the frame session pushed to `main` (ddf00239, cost entry 1ef21e60):
`projects/PROJ-011-surface-reach-and-predictability/specs/SPEC-172-a-tag-publishes-only-a-verified-revision-and-every-archive-is-run-first.md`.
It should already have `cycle: design`.

These are 0.9.0 blockers B1 and B2 (`docs/reviews/2026-12-13-revised-plan.md` §2). **Read the stub's
`## Frame` section first.** It holds the six scratch generates, the real gate results and the
negative controls, and it is your binding scope.

## Rulings (maintainer, 2026-12-19): settled, don't re-open
Copy these into the stub's `### Open maintainer questions` as answered, one line each, with the date.

1. **Q-M1, accepted.** The gate goes in `local-artifacts-jobs` (`./release-gate`) and the smoke in
   `global-artifacts-jobs` (`./release-smoke`). Read the B1 row's "plan stage" as "before any build
   output is used".
2. **Q-M2, accepted: `skipped` is not success.** Every job in the run's latest attempt must conclude
   `success`. The maintainer asked whether this holds up a release made after a docs-only commit.
   The orchestrator drove `scripts/ci-code-paths.sh` on `main`:
   - a version bump (`Cargo.toml`) is classified as code, so it runs full CI;
   - so is a `README.md` edit, which is on the EXCEPT list;
   - a `CHANGELOG.md`-only or `docs/`-only commit is docs-only, so its jobs skip.

   A real release is therefore never held up. Only tagging a *later* docs-only commit is refused, and
   the fix is to tag the release commit itself. **The refusal message must say so:** when the only
   non-success jobs are `skipped` and the run concluded `success`, name the cause (a docs-only commit)
   and the fix (tag the release commit, the last one whose `ci.yml` ran every job). Design the exact
   wording.
3. **Q-M3, accepted.** Before merge, the maintainer runs the branch-tag negative control
   (`v0.0.0-gate.1` on a throwaway commit on the feature branch, the frame's Q4 checklist). Design
   writes the checklist in its final form, with exact commands and expected output, so the verify
   prompt can hand it over unchanged. Nobody in design or build pushes a tag.
4. **Q-M4, accepted: fail fast.** No waiting loop. A run that hasn't completed is a refusal that says
   "wait for it to finish, then use Re-run failed jobs".
5. **Q-M5, accepted (for B4 and B5, not this spec):** B4 bumps `Cargo.toml` to `0.9.0-rc.1`, and 0.9.0
   gets a second bump after rc.1. Add one line saying so to the STAGE-063 rc.1 item the frame filed.
   Don't write that spec.

## Scope (from the frame; binding)
- **In:**
  - the gate: the commit is an ancestor of `main` (compare API), and its newest `main` push run of
    `ci.yml` concluded `success`, with at least one job, every job in the latest attempt `success`;
  - the four-leg archive smoke on `macos-15`, `macos-15-intel`, `ubuntu-22.04` and `windows-2022`:
    unpack the target's own archive, compare `--version` exactly, convert the AVIF fixture to PNG, and
    check the PNG with the stdlib-only Python reader;
  - the hook and permission config in `dist-workspace.toml`, plus a regenerated `release.yml`;
  - C3 taught the new jobs and edges, and a new check that `host.if` names both new jobs' results;
  - the Node-20 bumps in `ci.yml`, `pages.yml` and `scheduled-audit.yml`;
  - RELEASING.md, the check script's header, and the DEC-111 amendment.
- **Out:** everything the stub's `### Out of scope` lists. That includes `pr-run-mode = "upload"` on
  `main`, attestations, dependabot, an x86_64 test leg and any repository setting.

## Design calls that are yours
- **The gate's script interface and self-test.**
  - Inputs: the full SHA (never a short one) and the repository. Say where each comes from inside
    the called workflow.
  - What it does when the run is **not a tag push**. On the scratch upload PR the gate job runs. It
    must not pass there by the same branch a real tag could reach. Key the decision on state the
    workflow can't fake, not on a string; say what that state is.
  - The fixture-JSON `--self-test` covers at least:
    - all success;
    - one `failure`;
    - `skipped` only (the docs-only message from ruling 2);
    - zero jobs;
    - a `cancelled` run;
    - an `in_progress` run (the ruling-4 message);
    - no run at all;
    - compare `ahead`, `diverged`, `behind` and `identical`. `identical`, a tag on `main`'s tip,
      must pass; the frame didn't drive it.

    Drive it RED first: each fixture's verdict, against a gate that always passes.
  - Re-runs: read the **latest attempt** (`/attempts/{n}/jobs`). Say what happens when a failed job
    is re-run to success. Give the new attempt's job list and show the gate reads it.
  - Several push runs for one SHA: use the newest. Say how "newest" is ordered.
- **"Skipped never passes `host`."** `host` accepts `skipped` from both new jobs. Show that on a tag
  push neither the called workflows' inner jobs nor the matrix legs carry an `if:` that can skip.
  Then make that a C3 assertion if you can, so a later edit can't add one quietly.
- **The smoke.**
  - How each leg finds its own archive. Use the target-to-archive map from `dist plan` or the
    manifest, not a glob that could match a sibling.
  - The Windows leg: `.zip`, `crustyimg.exe`, `shell: bash`. Say how a missing Python or a missing
    `tar` zip reader shows up: a loud failure, never a skipped check.
  - The version source: the tag on a tag push, `Cargo.toml` on the upload PR. Say which state picks
    each.
  - Whether the optional SVG convert is in. The row asks for one convert, so it stays out unless
    it's free.
- **C3 and the `host.if` check.** Write the exact new assertions. Drive both red on a scratch copy
  with the hook removed (NC-pipe), and with the `host.if` clause stripped from a generated copy. C1,
  C2 and C4–C7 must stay `ok`. Paste the output.
- **The Node-20 targets.** Confirm `deploy-pages` and `upload-pages-artifact` by reading each action's
  releases (`gh api`, read-only). Say whether the new major changes any input `pages.yml` passes. The
  checkout and setup-python bumps go to `@v6`, as the frame found.
- **The text.** Specify the DEC-111 amendment, the RELEASING.md sentences (steps 4, 7 and 8) and the
  check-script header sentence exactly.
- **The proof plan, for verify.**
  - The scratch upload PR is **stacked on the feature branch**, not `main`: a scratch PR against a
    base without the guard cannot go red. List exactly what it proves (all of B2, and that the jobs
    start with their permissions) and what it can't (that `host` is stopped).
  - The branch-tag checklist (ruling 3).
  - Which negative controls build drives locally, which verify drives, and which the maintainer
    drives.
- **Size.** The frame says M. If the tests and the runner proof add up to more, re-size and report
  before writing.

## Overlap the orchestrator needs to know about
- `ci.yml` was last changed by SPEC-171's output-epoch step on the `check` job. The Node bumps touch
  the same file: name the lines.
- Write the `### Overlap with other open work` map from `gh pr list --state open --json
  number,title,files` and `git branch -r`, with the date and time, as the template says.

## DECs to read
DEC-111 (the publish order and channel atomicity), DEC-040 (cargo-dist), DEC-052 (default features)
and DEC-015 (exit codes, if the scripts use more than 0 and 1). Amend DEC-111 only. Write a new DEC
only if an amendment can't hold the decision, and say why.

---

## Rules every design session follows

**You are the design cycle only.** Write the spec; don't build it. The maintainer will paste this
prompt into a fresh CLI session and paste your final message back to the orchestrator, so that
message must stand on its own. **Write it as plain lists, not box-drawn tables.**

### Step 0 — get onto current `main`
Run `git fetch origin`, then `git checkout --detach origin/main`. The stub must be at SPEC-172 with
`cycle: design`. If it's missing or still says `cycle: frame`, stop and report; don't create it. If
`git status` shows you are in the maintainer's main checkout rather than a worktree, stop and say
so. The frame prompt `prompts/SPEC-172-frame.md` reaches `main` through PR #293; it may not be there
yet, and you don't need it.

### Read first
1. `/AGENTS.md`: §2 sizing, §8 cycles, §10 cross-refs, §12 tests, §13 git, §15 and §16.
2. `projects/PROJ-011-surface-reach-and-predictability/HANDOFF.md`, its "Read first" and "Traps
   this wave paid for". The traps are binding.
3. STAGE-063's "Active again" note and your backlog item.
4. The stub in full, including `## Frame`.
5. `dist-workspace.toml`, `.github/workflows/release.yml`, `scripts/check-release-pipeline.sh`,
   `scripts/release-publish-guard.sh`, `RELEASING.md`, DEC-111, and `.github/workflows/ci.yml`.
6. A recent shipped spec as the shape to match: `specs/done/SPEC-171-*.md`.

### How to design well here
- **Read the files before writing the spec.** Cite `file:line`.
- **Drive before you describe.** Use `dist generate --mode=ci` on scratch copies, and read-only
  `gh api`. Give every result a negative control, and say what it is.
- **Every AC names its surface:** the gate script, the smoke script, the PNG checker,
  `check-release-pipeline.sh`, the generated `release.yml`, CI, or a runner-only proof. The Failing
  Tests section lists each self-test case by name, with why it is RED on `main` today. A runner-only
  proof can't be RED locally: say which verify step proves it.
- **Count the nouns in every AC against the Failing Tests list.** An AC that names two things
  needs a test for each.
- **Name the negative control for each independent condition** (AGENTS §15), so verify knows what
  to revert. Start from the frame's NC-B1a–c, NC-B2a–c and NC-pipe.
- List **every file the build will touch** in Implementation Context.
- Write comments, script output and user-facing text behaviour-first, with no spec or DEC ids.
- Say which of your results are macOS-only. Don't claim Linux or Windows from a Mac run.

### What to write
- Fill Acceptance Criteria, Failing Tests and Implementation Context. Keep `## Frame`, with the
  rulings added.
- Write the failing tests themselves on `main` only if AGENTS §13 says design commits them there;
  otherwise specify them fully in the spec, so build writes them first.
- The DEC amendment, RELEASING.md and script headers are build-cycle edits. Specify their exact text
  in the spec.
- **The timeline:** mark **design** `[x]` with a 2–4 line summary, and point the build line at
  `prompts/SPEC-172-build.md` (the orchestrator writes it).

### Landing the design
Design commits go straight to `main` (AGENTS §13), with no PR.
1. Run `just advance-cycle SPEC-172 build`.
2. Commit with `git commit -s`; the DCO sign-off is mandatory. Use the message
   `docs(SPEC-172): design the release gate and archive smoke test`, with the trailer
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
- ⛔ **No tag push, no workflow dispatch, no PR, no re-run, no repository-setting change.** `gh api`
  calls are GET only.
- ⛔ No script, workflow or config change on `main`, beyond what AGENTS §13 lets design commit. No
  hand edit to `release.yml`, ever. No version bump, no CHANGELOG edit. No DEC edit at design:
  specify the text instead.
- Don't move or close any other STAGE-063 entry, except the one-line Q-M5 note (ruling 5). Don't
  touch PROJ-017: it's on hold.
- Don't run `decisions-audit`: it takes over 3 minutes.
- **Never poll CI,** and never write your own wait loop.
- **Shell traps:**
  - a piped command reports the pipe's exit code, so redirect output and read `$?`;
  - zsh doesn't word-split unquoted parameters;
  - macOS has no `timeout(1)`;
  - use `/usr/bin/grep`, `/bin/ls` and `/usr/bin/git` for anything you count.
- Keep scratch files and scratch repo copies in your session's scratchpad. Delete any target dir or
  `dist build` output at the end and report its size.
- **Budget ~55 exchanges.**

### Measure your own cost
Your transcript is a JSONL under `~/.claude/projects/<slug>/`. `<slug>` is your working directory's
absolute path with every `/`, `.` and `_` replaced by `-`. Find it by your worktree's slug
(`docs-spec-172-design`), and confirm it contains `SPEC-172 — DESIGN prompt`.
- ⚠ **Dedup by `.message.id`.** Count the input and both cache counts once per id, and take the
  **MAX** `output_tokens`. Include any subagent transcripts.
- **Price** at `.message.model`: Opus $5/$25 per MTok, Sonnet $3/$15, Haiku $1/$5. cache_creation
  costs ×1.25 the input rate, and cache_read ×0.10.
- Measure **after** the push. Append a `design` entry to the spec's `cost.sessions` in a final
  small commit, and push it the same way.

### Report back (your final message, which is pasted to the orchestrator)
Plain lists only. The first line is `SPEC-172 design: DONE | BLOCKED`, then the commit SHA on
`main`. Then, short:
- the ACs, one line each, with their surface;
- the failing tests by name, and why each is RED on `main`;
- the gate's inputs, its not-a-tag behaviour and the state it keys on;
- the refusal messages as driven, pasted (docs-only, in-progress, cancelled, not on `main`);
- how "skipped never passes `host`" is enforced, and where;
- the smoke's archive lookup, its version source and its Windows handling;
- the new C3 and `host.if` assertions, with their red output pasted;
- the Node-20 targets, and any input change;
- the negative controls, one per condition, and who drives each;
- the branch-tag checklist, final form;
- the DEC-111, RELEASING.md and header text, summarised;
- the build file list;
- the overlap map, with the date and time;
- size, and whether it stayed M;
- anything you found wrong in the frame, and any maintainer questions;
- which results are macOS-only, and which are read, not driven;
- target dirs measured and deleted;
- any push that was refused, with its exact command;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own
  line.
