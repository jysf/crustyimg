---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes Claude plays every role. The context normally
# in a separate handoff doc lives in the ## Implementation Context
# section below.

task:
  id: SPEC-172
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: high
  complexity: M                    # S | M | L  (L means split it)

project:
  id: PROJ-011
  stage: STAGE-063
repo:
  id: crustyimg

agents:
  architect: claude-opus-5-5
  implementer: claude-sonnet-5-5   # usually same Claude, different session
  created_at: 2026-12-19

references:
  decisions: [DEC-111, DEC-052, DEC-040, DEC-015]
  constraints: []
  related_specs: [SPEC-144, SPEC-171]

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-063's <capability>". Optional; null is acceptable.
value_link: "0.9.0 blockers B1 and B2: a tag publishes only a commit on main with every ci.yml job green, and only archives that were unpacked and run on their own OS and arch (STAGE-063 release line)"

# Self-reported AI cost per cycle. Each cycle (design, build, verify,
# ship) appends one entry to sessions[]. Totals are computed at ship.
# Record a REAL tokens_total for metered cycles (build/verify): the
# orchestrator fills it from the Agent result's subagent_tokens at ship
# (or /cost interactively). Only un-metered cycles (design/ship main-loop)
# may be null-with-note. `just cost-audit` enforces this on shipped specs.
# See AGENTS.md §4 and docs/cost-tracking.md. interface: claude-code |
# claude-ai | api | ollama | other.
cost:
  sessions:
    - cycle: frame
      agent: claude-opus-5-5
      interface: claude-code
      tokens_total: 5974583
      tokens_breakdown:
        input: 104
        output: 54767
        cache_creation: 226566
        cache_read: 5693146
      estimated_usd: 5.04
      note: "measured after the frame push from the session JSONL plus one web-fetch subagent, deduped by message.id (max output_tokens); 47 main messages (Opus) + 4 subagent messages (Haiku, priced $1/$5); Opus $5/$25, cache_creation x1.25, cache_read x0.10; excludes this cost commit's own turn"
    - cycle: design
      agent: claude-opus-5-5
      interface: claude-code
      tokens_total: 12272428
      tokens_breakdown:
        input: 136
        output: 103958
        cache_creation: 250581
        cache_read: 11917753
      estimated_usd: 10.12
      note: "measured after the design push from the session JSONL, deduped by message.id (max output_tokens); 68 messages, all Opus, no subagents; Opus $5/$25, cache_creation x1.25, cache_read x0.10; excludes this cost commit's own turn"
    - cycle: build
      agent: claude-sonnet-5-5
      interface: claude-code
      tokens_total: 10934211
      tokens_breakdown:
        input: 126
        output: 84904
        cache_creation: 211630
        cache_read: 10637551
      estimated_usd: 5.26
      note: "re-measured at ship over the whole session from the session JSONL deduped by message.id (max output_tokens); 61 messages, all Sonnet at $3/$15, cache_creation x1.25, cache_read x0.10; no subagents"
    - cycle: verify
      agent: claude-opus-5-5
      interface: claude-code
      tokens_total: 8006846
      tokens_breakdown:
        input: 106
        output: 37141
        cache_creation: 173712
        cache_read: 7795887
      estimated_usd: 5.91
      note: "measured at ship over the whole session from the session JSONL deduped by message.id (max output_tokens); 52 messages, all Opus at $5/$25, cache_creation x1.25, cache_read x0.10; no subagents"
    - cycle: punchlist
      agent: claude-sonnet-5-5
      interface: claude-code
      tokens_total: 2940669
      tokens_breakdown:
        input: 64
        output: 14541
        cache_creation: 94528
        cache_read: 2831536
      estimated_usd: 1.42
      note: "measured at ship over the whole session from the session JSONL deduped by message.id (max output_tokens); 31 messages, all Sonnet at $3/$15, cache_creation x1.25, cache_read x0.10; no subagents"
    - cycle: ship
      agent: claude-sonnet-5-6
      interface: claude-code
      tokens_total: 2190991
      tokens_breakdown:
        input: 48
        output: 19038
        cache_creation: 101312
        cache_read: 2070593
      estimated_usd: 1.29
      note: "measured after the ship push from the session JSONL deduped by message.id (max output_tokens), the step-0 stop included; 23 messages, all Sonnet at $3/$15, cache_creation x1.25, cache_read x0.10; no subagents; excludes the turns after this measurement"
  totals:
    tokens_total: 42319728
    estimated_usd: 29.04
    session_count: 6
---

# SPEC-172: A tag publishes only a verified revision, and every archive is run first

## Context

0.9.0 is held for five blockers (`docs/reviews/2026-12-13-revised-plan.md` §2). This spec is **B1 and
B2**, which that plan made one spec (STAGE-063, PROJ-011). B3 shipped as SPEC-171. The finding is the
reconciliation's E12 (`docs/reviews/2026-12-12-external-review-reconciliation.md`).

What a tag can publish today:
- **Any commit, with or without CI.** A `v*` tag push runs `release.yml`. Nothing in it reads the
  tagged commit's `ci.yml` result or checks that the commit is on `main`.
  `scripts/release-publish-guard.sh` runs only inside the two registry publish workflows, after `host`,
  and checks only the tag's format, its match with `Cargo.toml` and a clean tree. "Run the full gate
  suite" is a manual step (RELEASING.md step 4).
- **Archives nobody ran.** `build-local-artifacts` compiles and packages; no job executes a packaged
  binary. x86_64-apple-darwin has no `ci.yml` leg at all.
- The pipeline is generated by cargo-dist 0.32.0 (DEC-040, DEC-111), and
  `scripts/check-release-pipeline.sh` C1 fails on any hand edit to `release.yml`.

## Goal

A tag publishes nothing (no GitHub Release, no Homebrew, crates.io or npm) unless its commit is an
ancestor of `main` with every job of its latest `ci.yml` push run green, and every one of the four
packaged archives has been unpacked and run (`--version` equal to the tag, one checked `convert`) on a
runner of its own OS and arch. Both checks are added through cargo-dist hooks, so `dist generate`
keeps them and `check-release-pipeline.sh` turns red if either is removed.

## Frame

*Framed 2026-12-19 on `main` @ 889c6b62, cargo-dist 0.32.0. Labels: **driven** = run here;
**macOS-only** = driven on an arm64 Mac; **read, not driven** = from docs or source only.*

### Verdict: GO, with one amendment to the B1 row's wording

The bar is sound and buildable, with one exception: **B1's gate cannot live in "the plan stage".**
cargo-dist's `plan-jobs` hook does not stop `host`. The same check in `local-artifacts-jobs` does.
That is maintainer question Q1. Everything else in rows B1 and B2 can be built as written.

### Q1. Where a gate can sit (driven: `dist generate --mode=ci` on six scratch copies)

Each scratch copy set one hook to `["./release-gate"]`, with a stub `workflow_call` workflow. Generated
`needs:` lines, and the result for `host` when the gate job fails:

- **`plan-jobs`: does NOT block.** `custom-release-gate: needs=` (none, runs beside `plan`, no `if:`),
  and `build-local-artifacts: needs=plan,custom-release-gate`. `host` is unchanged:
  `needs: plan, build-local-artifacts, build-global-artifacts` and
  `if: ${{ always() && needs.plan.result == 'success' && needs.plan.outputs.publishing == 'true' && (needs.build-global-artifacts.result == 'skipped' || needs.build-global-artifacts.result == 'success') && (needs.build-local-artifacts.result == 'skipped' || needs.build-local-artifacts.result == 'success') }}`.
  A failed gate makes both builds **skipped**, and `host` accepts skipped, so `host` still runs `dist
  host --steps=upload --steps=release` and `gh release create` with no binaries (read, not driven: no
  tag was pushed). It also runs on every PR, because it has no `if:`.
- **`local-artifacts-jobs`: BLOCKS.** `custom-release-gate: needs: [plan]`,
  `if: ${{ needs.plan.outputs.publishing == 'true' || fromJson(needs.plan.outputs.val).ci.github.pr_run_mode == 'upload' }}`;
  `build-global-artifacts: needs=plan,build-local-artifacts,custom-release-gate`;
  `host: needs=plan,build-local-artifacts,custom-release-gate,build-global-artifacts` and its `if:` gains
  `&& (needs.custom-release-gate.result == 'skipped' || needs.custom-release-gate.result == 'success')`.
  It runs right after `plan`, beside the four builds.
- **`global-artifacts-jobs`: BLOCKS, after the archives exist.**
  `custom-release-gate: needs=plan,build-local-artifacts`;
  `host: needs=plan,build-local-artifacts,build-global-artifacts,custom-release-gate`, with the same added
  `if:` clause. It is the only hook that runs after the local archives exist and before `host`.
- **`host-jobs`: does not gate `host`.** `custom-release-gate: needs=plan,build-local-artifacts,build-global-artifacts`
  runs beside `host`; the publish jobs and `announce` gain it in `needs`, but `host` (the GitHub Release)
  does not.
- **`publish-jobs`: does not gate.** `custom-release-gate: needs=plan,host`.
- **`post-announce-jobs`: does not gate.** `custom-release-gate: needs=plan,announce`.
- **`github-build-setup`** (driven): its steps land in `build-local-artifacts` after
  "Install Rust…" and **before** "Build artifacts". A failing step fails the build leg, which blocks
  `host`, but it runs four times, has only the workflow-level `contents: write` token, and cannot see
  the packaged archive. It suits neither B1 nor B2.
- Other `[dist]` keys read, not driven: `github-custom-job-permissions` (driven below), `pr-run-mode`,
  `github-custom-runners`, `github-release`, `dispatch-releases`, `publish-prereleases`.

**The layout that works (driven as one scratch copy):** `local-artifacts-jobs = ["./release-gate"]`,
`global-artifacts-jobs = ["./release-smoke"]`, plus
`"release-gate" = { contents = "read", actions = "read" }` and `"release-smoke" = { contents = "read" }`
in `[dist.github-custom-job-permissions]`. It generates:
- `custom-release-gate: needs=plan perms={"actions"=>"read", "contents"=>"read"}`;
- `custom-release-smoke: needs=plan,build-local-artifacts,custom-release-gate`;
- `host: needs=plan,build-local-artifacts,custom-release-gate,build-global-artifacts,custom-release-smoke`,
  and its `if:` requires each of the gate's and the smoke's result to be `skipped` or `success`.

A failed gate therefore stops `build-global-artifacts`, the smoke and `host`, and through `host` every
publish job and `announce`. The four builds still run to completion beside it, but nothing publishes.

**`check-release-pipeline.sh` on each scratch copy (driven):** only **C3** changes, every time:
`FAIL C3: release.yml jobs are [...custom-release-gate...]` plus one `needs` line per moved job. C1, C2
and C4–C7 stay `ok`. The build must teach C3 the new jobs and edges. It must also add a check that
`host.if` names both new jobs' results, because a `needs` entry alone does not block (the
`host-jobs` case).

⚠ **"skipped" counts as passing for `host`.** That is safe only if the gate's and the smoke's own jobs
can never be skipped on a tag push. Design must give the inner jobs no `if:` that can skip on a tag.
A called workflow whose jobs all skip reports to its caller as passing (read, not driven).

### Q2. What "CI green on the SHA" means (driven, read-only `gh api`)

- **Trigger:** `ci.yml` runs `on: push: branches: [main]` and `pull_request`. A tag push does **not**
  run it. The release commit gets its own `main` push run whether it lands by direct push or by a
  squash PR. v0.8.2's `5a912302 chore(release): v0.8.2 (#236)` has run 41251294850.
- **Docs-only skips:** on a docs-only push the six non-`check` gates **skip**. Current `main` @ 889c6b62
  is run 50456154883, which concluded `success` with 7 jobs succeeded and 6 skipped (wasm round-trip,
  lean, heic, webp-lossy, msrv, ddphotos parity). **Recommended rule: `skipped` is not success.** Every
  job in the run must have conclusion `success`. A release commit always changes `Cargo.toml`, which
  `scripts/ci-code-paths.sh` classifies as code (driven: `true`), so its run is always full. Tagging a
  later docs-only commit is refused; tag the release commit itself.
- **Timing:** full code runs on `main` take **11–12 minutes**: 4bd5e4d8 (run 50440918193) 04:01:59 →
  04:13:06, and 0ec037bf (48223427442) 03:46:36 → 03:58:47. Docs-only runs take ~40–60 s.
  **Recommended: fail fast, no waiting.** If the run is not `completed`, the gate fails with "wait for
  it, then re-run this job". GitHub's *Re-run failed jobs* then re-runs only the gate, the smoke,
  global and `host`; the builds that succeeded are kept. RELEASING.md gains "push the tag after the
  release commit's CI is green". A waiting loop would be a poll, which the rules forbid.
- **Several runs on one SHA:** **the concurrency queue cancels `main` runs.** `ci.yml` has
  `cancel-in-progress` false on `main`, but GitHub keeps only one *pending* run per group. 73c505a3's
  run 48223905581 and 082ceb88's run 48224213812 were `cancelled` with **0 jobs** when later pushes
  queued behind 0ec037bf. Rule: take only `event=push`, `branch=main` runs of `ci.yml` for that
  `head_sha`, use the newest, read its **latest attempt** (`/actions/runs/{id}/attempts/{n}/jobs`), and
  require run conclusion `success`, at least one job, and every job `success`. A cancelled or
  superseded commit has no green run; tag a commit whose run completed, or re-run it.
- **The query:** the Actions REST API, not check-runs (that would need `checks: read` and would mix in
  other workflows' checks):
  `GET /repos/jysf/crustyimg/actions/workflows/ci.yml/runs?head_sha=<sha>&event=push&branch=main`, then
  `GET /actions/runs/<id>/attempts/<n>/jobs`. The gate job needs `actions: read` (and `contents: read`
  for the compare call). `release.yml`'s workflow-level `permissions` grants only `contents: write`, so
  the gate goes through `github-custom-job-permissions`, which generated `permissions:` with
  `actions: read` on `custom-release-gate` (driven). Whether the token honours it on a real run is read,
  not driven.
- **Real results** (driven with a scratch gate script, `gh api`, read-only):
  - v0.8.2 `5a912302…`: `ancestor: … is on main (behind)` / `ci.yml run 41251294850 attempt 1:
    completed/success` / `GATE PASSED: … all 13 ci.yml jobs succeeded`.
  - 4bd5e4d8 (last code commit on `main`): `GATE PASSED: … all 14 ci.yml jobs succeeded in run
    50440918193`.
  - `main` tip 889c6b62: `GATE REFUSED: not every ci.yml job on 889c6b62… succeeded (of 13):` followed by
    the six `skipped:` lines.
  - 73c505a3 (cancelled): the first prototype printed `GATE PASSED: … all 0 ci.yml jobs succeeded`, a
    **vacuous pass**. After adding the run-conclusion and job-count checks it prints
    `GATE REFUSED: ci.yml run 48223905581 concluded cancelled, not success`. This is negative control
    NC-B1c below.

### Q3. "Ancestor of `origin/main`" (driven)

- `git merge-base --is-ancestor 5a912302 origin/main` gives rc=0 (v0.8.2's tag commit). For
  1a1e7de0 (PR #293's head, a branch-only commit) it gives rc=1.
- The same answer without a clone: `GET /repos/jysf/crustyimg/compare/main...<sha>` returns
  `status=behind ahead_by=0 behind_by=382` for v0.8.2 and `status=ahead ahead_by=1 behind_by=0` for
  1a1e7de0. **Recommended: use the compare API** (ancestor ⇔ `behind` or `identical`). It needs no
  fetch depth. `actions/checkout` defaults to depth 1, so the git route would need `fetch-depth: 0`.
- A squash-merged release PR holds: the tag goes on the squash commit on `main`, as v0.8.2 shows. A short
  SHA makes the compare call fail, and the gate refuses; the gate must use the full `github.sha`.

### Q4. The B1 negative control

- **What a prerelease tag does today (driven, macOS-only):** `dist plan --tag=v0.9.0-rc.1` on `main`
  (Cargo.toml 0.8.2) **exits 255**. dist refuses any tag whose version no package has. So a throwaway
  `v0.0.0-gate.1` on any current commit fails in `plan` and publishes nothing, **without ever reaching
  the gate**. That is the fallback path, and it would make the control vacuous. Homebrew's `if:` and both
  custom publish jobs' `if:` skip prereleases, and `release-publish-guard.sh` refuses `*-*`. So a
  prerelease that passed the gate would create **only a GitHub prerelease with binaries**.
- **The procedure (maintainer checklist, for verify or ship; nobody in frame or build pushes a tag):**
  1. On the SPEC-172 feature branch (not `main`), make one throwaway commit that sets `Cargo.toml` and
     `Cargo.lock` to `0.0.0-gate.1`. Don't push it to `main`. The branch commit carries the new
     `release.yml`, because a tag push runs the workflow file at the tagged commit.
  2. `git tag v0.0.0-gate.1 <that commit>` and `git push origin v0.0.0-gate.1`.
  3. Expected: `plan` succeeds. `custom-release-gate` fails and prints **both** refusals: `not an
     ancestor of main` and `no ci.yml push run on main`. The gate evaluates both and does not stop at the
     first, so the CI arm is proven too. `build-global-artifacts`, `custom-release-smoke`, `host`,
     `publish-homebrew-formula`, `custom-publish-crates`, `custom-publish-npm` and `announce` are all
     **skipped**. `gh release view v0.0.0-gate.1` gives "release not found".
  4. Clean-up: `gh release delete v0.0.0-gate.1 --yes --cleanup-tag` (only if a Release exists; its
     existence is a FAIL), then `git push origin :refs/tags/v0.0.0-gate.1`, then drop the throwaway
     commit from the branch.
- **Before merge:**
  - **A scratch PR stacked on the feature branch** that sets `pr-run-mode = "upload"` and regenerates
    builds all four archives on the PR. The gate job runs in PR mode, the smoke job runs on all four
    runners, and C2 goes red, as expected for a scratch PR. It proves **all of B2**, with the version
    compared against `Cargo.toml` because there is no tag, and it proves the jobs start with their
    permissions. It **cannot** prove that `host` is stopped, because `host` never runs on a PR.
    Stack it on the feature branch: a scratch PR against a base without the guard cannot go red. The
    scratch PR is closed and never merged.
  - **The branch tag above** proves `host` is stopped, end to end, before merge. It is a public tag, so
    it is the maintainer's call (Q-M3).
  - **Structural proof** in every PR: C3's new `needs` and `host.if` assertions.

### Q5. Where B2's smoke runs

- **In `global-artifacts-jobs` (`./release-smoke`, a reusable workflow)**, the only hook that runs after
  the archives and blocks `host` (Q1). It downloads them with `actions/download-artifact` (pattern
  `artifacts-build-local-*`, same run), then runs a matrix of four legs on `macos-15`, `macos-15-intel`,
  `ubuntu-22.04` and `windows-2022`. Those are the same runners as the build map C2 asserts. Each leg
  unpacks **its own target's archive**, not `target/`.
- `github-build-setup` is rejected: it runs before `dist build` (Q1). A step after `dist build` inside
  `build-local-artifacts` is not offered by any hook.
- **On PRs:** with the default `pr-run-mode = "plan"`, the builds, the gate and the smoke are all
  skipped. `upload` mode on every PR would cost about 21 runner-minutes of builds, plus four smoke legs
  of ~1 min each. v0.8.2's builds took 3 min (aarch64), 3 (linux), 6 (windows) and 9 (x86_64 mac).
  Public-repo minutes are free, but that adds ~10 min of wall time to every PR that touches release
  paths. **Recommended: keep `plan`, and use one scratch `upload` PR for verify (Q4).**

### Q6. The x86_64-apple-darwin runner

- **An Intel runner is offered, so the weaker check is not needed.** GitHub's runner docs
  (https://docs.github.com/en/actions/reference/runners/github-hosted-runners) list the standard Intel
  labels `macos-15-intel` and `macos-26-intel` ("macOS | 4 | 14 GB | 14 GB | Intel"). They are free on
  public repos. dist already **builds** x86_64-apple-darwin on `macos-15-intel` (C2's runner map).
  **Retirement:** runner-images issue #15456 says "The deprecation date is August 2, 2027, and the
  retirement date is November 29, 2027" for macOS 15 images, `macos-15-intel` included. No date is
  given for `macos-26-intel`. Read, not driven, via a fetch of those pages on 2026-12-19.
- `arch -x86_64` on arm64 is moot. Driven here (macOS-only): `arch -x86_64 /usr/bin/true` →
  `Bad CPU type in executable`, because Rosetta is not installed on this Mac. The runner-images
  macos-15-arm64 software list does not mention Rosetta (read, not driven). That fallback would be the
  weaker check because Rosetta translates x86_64 code on arm64 hardware: it never runs on an Intel CPU,
  and it does not support AVX-512.
- **A `ci.yml` test leg for this target:** recommended **neither here nor in B5 as a blocker**. The smoke
  closes "shipped but never run". A full test leg on `macos-15-intel` costs ~10 min per code push and
  belongs with the 0.9.x CI work. Filed unscheduled in STAGE-063.

### Q7. The smoke test's content

- **`--version`** (driven, macOS-only): Homebrew 0.8.2's binary prints `crustyimg 0.8.2`. The local
  `dist build` archive (aarch64-apple-darwin, 3,701,004-byte `.tar.xz`) also prints `crustyimg 0.8.2`.
  **The rule is an exact string compare,** `"$(crustyimg --version)" = "crustyimg ${TAG#v}"`. A `-rc.1`
  tag compares as `crustyimg 0.9.0-rc.1`, because the Cargo version must carry the suffix: dist refuses
  a tag that differs from `Cargo.toml` (Q4). On a PR (upload mode), compare against `Cargo.toml`'s
  version.
- **The fixture:** `tests/fixtures/avif/photo_128.avif` (128×128, committed). AVIF decode is the
  heaviest default codec the archive ships. `convert --format png -o out.png photo_128.avif` runs
  AVIF decode and PNG encode. An SVG fixture (`tests/fixtures/svg/rect_text_40x30.svg`) is an optional
  second convert. The row asks for one.
- **The decode check:** a ~25-line **stdlib-only Python** PNG reader. It checks the signature, every
  chunk CRC, the IHDR size equal to 128×128, and that the IDAT inflates to exactly
  `h × (1 + w × channels × depth/8)` bytes. It shares no code with the binary under test. Python is on
  all four images (read, not driven for Linux and Windows). Driven here: `decode ok: 128x128 depth=8
  colour=2, 49280 raw bytes`. Rejected as the primary check: the binary's own `inspect`, which is the
  weaker, self-referential check.
- **The Windows archive is a `.zip`** (`dist plan`: `crustyimg-x86_64-pc-windows-msvc.zip`). The other
  three are `.tar.xz`. Use `shell: bash` on all four legs. Windows images ship Git Bash, and bsdtar
  `tar -xf` reads zip; both are read, not driven. The binary is `crustyimg.exe` there.
- The prototype smoke script (unpack, version, convert, decode) was driven on the local archive. Its
  red lines are under negative controls.

### Q8. The Node-20 actions (driven: grep on `main` plus the annotations of runs 50440918193 and 50440918296)

None is in a dist-generated file. `release.yml` is already on `checkout@v6`, `upload-artifact@v7` and
`download-artifact@v8`, and `publish-*.yml` are on v6.
- `actions/checkout@v4`: 11 uses in `.github/workflows/ci.yml` (lines 40, 86, 139, 208, 296, 310, 354,
  393, 425, 441, 451), plus `pages.yml:69` and `scheduled-audit.yml:23`. Target `@v6`, as dist and
  the publish workflows use; we pass only `fetch-depth`, and that input is unchanged.
- `actions/setup-python@v5`: `ci.yml:97`. Target `@v6`; `python-version` is unchanged.
- **Missed by E12:** `actions/deploy-pages@v4` (`pages.yml:114`), annotated Node 20 on pages run
  50440918296. Also `actions/upload-artifact@v4` inside `actions/upload-pages-artifact@v3`
  (`pages.yml:97`). Target versions to be confirmed at design against each action's releases (read, not
  driven).
- Not annotated, so already on Node 24: `Swatinem/rust-cache@v2`, `setup-node@v6`,
  `cargo-deny-action@v2`, and the `taiki-e`/`dtolnay` actions.

### Q9. What stays out

- **Build attestations (`github-attestations = true`):** one `dist-workspace.toml` line plus a
  regenerate. It adds `id-token` and `attestations` permissions to the build jobs, which C1 and C3 would
  need to accept. Not in the approved row; the plan lists it as a ride-along that never holds the
  release. **Call: file it** unscheduled in STAGE-063; don't add it here.
- **Dependabot for `github-actions`:** one config file, but every bot PR would fail the DCO check
  (`dco.yml` has no bot exemption; read, not driven). **Call: file it in `guidance/ideas.yaml`**, with
  the DCO cost noted. Don't add it here.
- **The tag ruleset and the admin bypass:** repository settings, not files, so **the maintainer's**.
  Recommended: a tag ruleset restricting `v*` creation to the maintainer, done before rc.1. This spec's
  gate does not depend on it.

### Q10. Docs and DECs

- `RELEASING.md` needs sentences, no restructure:
  - step 4: keep it as a local pre-flight, and say CI now enforces it;
  - step 7: push the tag only after the release commit's CI is green, and list the gate and smoke jobs
    in the order line;
  - step 8: if `custom-release-gate` fails, use *Re-run failed jobs*.
- **DEC-111 needs an amendment:** rule 1's order gains `custom-release-gate` (beside the builds) and
  `custom-release-smoke` (after them), both before `host`. Its Validation section names the new C3
  assertions. Content to be recommended at design; not written here.
- DEC-040: no change. It is the cargo-dist choice, and hooks are its supported surface.
- DEC-052: no change. The smoke runs the default-feature archive, which proves it rather than changing
  it.
- SPEC-144 AC-18: no change. It still waits on the first real stable tag (B5).
- `scripts/check-release-pipeline.sh`'s header: a sentence for the extended C3 and the new `host.if`
  check.
- `docs/roadmap.md` mentions `release.yml` only for the ddphotos zip idea: no change.

### Q11. Negative controls

- **NC-B1a, a tag on a commit not on `main`:** driven. The scratch gate on 1a1e7de0 printed `GATE
  REFUSED: 1a1e7de0… is not an ancestor of main (compare status: ahead)`, exit 1. Its end-to-end form
  is the branch-tag checklist (Q4), which the maintainer drives.
- **NC-B1b, a `main` commit with a skipped or failed job:** driven. 889c6b62 gave `GATE REFUSED: not
  every ci.yml job … succeeded (of 13):` and six `skipped:` lines, exit 1. No real `main` run with a
  failed job was found in the last 25; the build adds a fixture-JSON self-test for `failure`.
- **NC-B1c, a missing or cancelled run:** driven. 73c505a3 gave `GATE REFUSED: ci.yml run 48223905581
  concluded cancelled, not success`. Before the fix, the same input printed `GATE PASSED … all 0 …
  jobs`: the zero-job case must stay in the gate's self-test.
- **NC-B2a, an archive whose binary prints the wrong version:** driven, macOS-only. The local archive
  checked against tag `v0.9.0-rc.1` gave `SMOKE FAIL: --version printed 'crustyimg 0.8.2', expected
  'crustyimg 0.9.0-rc.1'`, exit 1.
- **NC-B2b, a convert output that does not decode:** driven, macOS-only. A non-PNG file gave `SMOKE FAIL:
  …/bad.png is not a PNG`, and the real output with one IDAT byte flipped gave `SMOKE FAIL: bad CRC in
  b'IDAT'`. Both exit 1.
- **NC-B2c, the smoke on its own runner:** needs runners. The scratch upload PR proves it (verify drives
  it).
- **NC-pipe, the hook removed from `dist-workspace.toml`:** driven, inverted. Adding a hook turns C3 red
  (Q1), so C3 is sensitive to these jobs. The build makes C3 expect them; removing the hook then gives
  `FAIL C3: release.yml jobs are [...]` without `custom-release-gate`. Verify re-drives that on a scratch
  copy.

### Sizing, scope and files

- **Size M** (not S, as the backlog guessed; no split, since B1 and B2 are one spec by the plan). It
  covers two scripts with self-tests, two reusable workflows, dist config and a regenerate, an extended
  pipeline check, the Node bumps in three workflows, and docs. The part that costs the most is proof
  that needs runners: a scratch upload PR, and the branch tag if the maintainer allows it.
- **Scope in:** the gate (ancestor plus all-jobs-green), the four-leg archive smoke, the hook and
  permission config, C3 and a new `host.if` check, the Node-20 bumps (ci, pages, scheduled-audit),
  RELEASING.md, and the check script's header.
- **Rough build file list:**
  - `scripts/release-gate.sh` (new, with `--self-test` on fixture JSON);
  - `scripts/release-smoke.sh` and `scripts/png-check.py` (new);
  - `.github/workflows/release-gate.yml` and `release-smoke.yml` (new, `workflow_call`);
  - `dist-workspace.toml`;
  - `.github/workflows/release.yml` (regenerated only);
  - `scripts/check-release-pipeline.sh`;
  - `.github/workflows/ci.yml`, `pages.yml` and `scheduled-audit.yml` (bumps);
  - `RELEASING.md`;
  - DEC-111 (amendment, at design or ship per AGENTS).

### Open maintainer questions

All five answered by the maintainer on 2026-12-19:
- **Q-M1 — accepted (2026-12-19).** The gate is in `local-artifacts-jobs` (`./release-gate`), the smoke in `global-artifacts-jobs` (`./release-smoke`); the B1 row's "plan stage" reads as "before any build output is used".
- **Q-M2 — accepted (2026-12-19): `skipped` is not success.** Every job of the latest attempt must be `success`; the docs-only refusal names the cause and says to tag the release commit itself.
- **Q-M3 — accepted (2026-12-19).** The maintainer runs the branch-tag control (`v0.0.0-gate.1` on a throwaway feature-branch commit) before merge; design writes its final checklist; nobody in design or build pushes a tag.
- **Q-M4 — accepted (2026-12-19): fail fast.** No waiting loop; a run not completed is a refusal that says to wait, then use Re-run failed jobs.
- **Q-M5 — accepted (2026-12-19), for B4 and B5, not this spec.** B4 bumps `Cargo.toml` to `0.9.0-rc.1`; 0.9.0 gets a second bump after rc.1 (noted on the STAGE-063 rc.1 item).

### Out of scope (for this spec specifically)

- The version bump, the CHANGELOG roll, and any tag (B4, B5).
- Changing the publish order or channel atomicity (DEC-111), and any feature in the archives (DEC-052).
- A hand edit to `release.yml`.
- A `ci.yml` test leg for x86_64-apple-darwin (filed unscheduled).
- Build attestations (filed unscheduled) and dependabot (`guidance/ideas.yaml`).
- The tag ruleset, the admin bypass and branch protection's required checks: repository settings, the
  maintainer's.
- `pr-run-mode = "upload"` on `main` (scratch PR only).
- SBOM.

## Design

*Designed 2026-12-19 on `main` @ 1ef21e60, cargo-dist 0.32.0. Same labels as the frame: **driven**,
**macOS-only** (driven on an arm64 Mac), **read, not driven**. Every prototype below lived in a scratch
clone in the session scratchpad, never in this repo. The build writes the real files from this text.*

### Corrections to the frame

- **D-1. A short SHA does NOT make the compare call fail** (frame Q3). Driven:
  `gh api repos/jysf/crustyimg/compare/main...5a91230` returned `status: behind`, `behind_by: 384`. The
  runs query with `head_sha=5a91230` returned `total_count: 0`, so a short SHA would still be refused,
  but only through "no run". The gate therefore validates `^[0-9a-f]{40}$` itself, first (row G19).
- **D-2. A hand edit to `host.if` turns C2 red as well as C1** (frame Q1 implied C1 only). Driven:
  `dist plan` exits 255 on an out-of-date `release.yml`. So C8's own sensitivity was driven with a
  stand-in `dist` that passes C1 and C2 (NC-C8 below).
- **D-3. `custom-release-smoke` gets no caller-level `if:` from dist** (driven: only the gate's caller
  job has one). On a PR in `plan` mode it is skipped because `build-local-artifacts` is skipped.
- **D-4. `secrets: inherit` is on both new caller jobs** (dist's output, driven). Neither called
  workflow may read a secret; C9 asserts that.
- Not a correction, a fact the frame lacked: `ci.yml` has had **no re-run attempt** in its last 600 runs
  (driven). The re-run evidence below is the v0.8.2 `Release` run 41251779509, which had three attempts.

### The gate: `scripts/release-gate.sh`

**Inputs, all from the runner, none passed as arguments:**
- the commit: `GITHUB_SHA`. In a called workflow the `github` context is the caller's, so on a tag push
  this is the tagged commit. Validated as 40 lowercase hex before any call (D-1). v0.8.2's Release
  `--target` was this same value (read, not driven, from `release.yml:274`).
- the repository: `GITHUB_REPOSITORY`, validated as `owner/name`.
- the event: `GITHUB_EVENT_NAME`, `GITHUB_REF`, `GITHUB_REF_TYPE`.
- the token: `GH_TOKEN: ${{ github.token }}` on the step, with `actions: read` and `contents: read`.

**What it keys on: the event the runner reports, cross-checked against the ref.** It never reads a
string the workflow computes (`inputs.plan`, `needs.plan.outputs.tag`), and the fixture directory is a
script variable set only by `--self-test`, never read from the environment.
- `push` with `GITHUB_REF_TYPE=tag` and `GITHUB_REF=refs/tags/*` → the gate.
- `pull_request` with `GITHUB_REF=refs/pull/*` → **decides nothing.** It prints `NOT A TAG PUSH`, makes
  the two reads a tag push needs (compare `main...main`, and one `ci.yml` run) so the scratch PR proves
  the token's permissions, and ends `GATE: pull request, nothing decided.`, exit 0. It never prints
  `GATE PASSED` (row G20, and mutant GM7 below). A tag push can never arrive with
  `GITHUB_EVENT_NAME=pull_request`, so no tag can reach this exit.
- `pull_request` with any other ref, a branch push, or any other event → refused, exit 1.
- C9 forbids `if:`, `continue-on-error` and any secret in `release-gate.yml`, and requires a step whose
  `run` is exactly `scripts/release-gate.sh`, so a later edit cannot add `|| true` or an argument
  (NC-C9d). GitHub's docs say a workflow cannot overwrite the `GITHUB_*` defaults (read, not driven).

**On a tag push it evaluates both checks and prints every refusal before it exits** (the branch-tag
control relies on that):
1. **On `main`:** `GET repos/{repo}/compare/main...{sha}`. `identical` or `behind` passes; `ahead`,
   `diverged`, an unreadable answer or a failed call refuses.
2. **CI:** `GET repos/{repo}/actions/workflows/ci.yml/runs?head_sha={sha}&event=push&branch=main&per_page=100`.
   - Filter again in jq (`event == "push"`, `head_branch == "main"`, `head_sha == sha`); never trust the
     query alone (row G11: each of its three runs fails exactly one clause, so dropping any one clause
     admits a run and turns G11 red).
   - **Newest = highest `run_number`.** A re-run keeps its run number and raises `run_attempt`. Driven
     over the last 100 `main` push runs: ordering by `run_number`, by `id` and by `created_at` agree.
   - Not `completed` → the in-progress refusal (ruling 4, no waiting). `conclusion != success` → refuse.
   - `GET repos/{repo}/actions/runs/{id}/attempts/{run_attempt}/jobs?per_page=100`, the **latest attempt**.
     `total_count` must equal the listed count (paging), and must be at least 1.
   - Every job `success` passes. Only `skipped` among the rest → the docs-only refusal (ruling 2).
     Anything else → the job list refusal.

**Re-runs (driven, read-only, on the v0.8.2 Release run 41251779509):** attempt 1 lists 9 jobs, with
`build-local-artifacts (aarch64-apple-darwin)` `cancelled`. Attempt 3 lists all 9 again: the four
builds, `plan`, `build-global-artifacts`, `host`, `publish-homebrew-formula` and `announce`, every one
`success`. The jobs that were not re-run are listed again under the new attempt with their old
`started_at` (for example `plan`, 23:15:51 in all three attempts). The run itself reports
`run_attempt: 3`, `completed/success`, and keeps its `created_at`. So after "Re-run failed jobs" on a
`ci.yml` run, the gate reads `run_attempt` from the run, asks for that attempt's jobs, and sees the
complete list (rows G14 and G15; mutant GM1 reads attempt 1 and turns G14 red).

**Several push runs for one SHA:** none in the last 600 `ci.yml` runs (driven). The rule is to take the
highest `run_number`. Rows G16 list the failing newer run first and then last; `.[0]` (GM2) turns
the newest-last row red, and `last` would turn the newest-first row red.

**Refusal messages, as driven against the real API** (prototype, macOS-only, read-only GETs;
`GITHUB_REF=refs/tags/v0.0.0-design`):
- **docs-only** (889c6b62, run 50456154883), exit 1:
  ```
  GATE REFUSED: 889c6b62998628d12a083e6f0495a7bc094bde48 is a docs-only commit: ci.yml run 50456154883 passed but skipped these jobs:
    skipped: wasm round-trip tests (Node)
    skipped: lean build (--no-default-features)
    skipped: heic feature (build / test / clippy, system libheif)
    skipped: webp-lossy feature (build / test / clippy)
    skipped: msrv (rust 1.90.0)
    skipped: ddphotos page parity (native vs wasm)
  Tag the release commit itself, the last commit whose ci.yml ran every job, not a later docs-only commit.
  GATE: 1 refusal(s); nothing is published.
  ```
  `main`'s tip 1ef21e60 gives `compare status: identical` and then the same refusal (run 50465223674).
- **cancelled** (73c505a3, run 48223905581, 0 jobs), exit 1:
  `GATE REFUSED: ci.yml run 48223905581 on 73c505a3ffb507e90d72e2ad3b3d1fb7d3325a36 concluded cancelled, not success. Fix main, or re-run ci.yml until it passes, then use Re-run failed jobs on this Release run.`
- **failed run** (085859a1, run 47245572013, ddphotos parity failed), exit 1: the same line with
  `concluded failure`.
- **not on `main`** (1a1e7de0, now `diverged`, ahead 1, behind 2), exit 1, both refusals:
  ```
  GATE REFUSED: 1a1e7de0a78b755986bb6330404925790524deb6 is not an ancestor of main (compare status: diverged). Tag a commit on main.
  GATE REFUSED: no ci.yml push run on main for 1a1e7de0a78b755986bb6330404925790524deb6. Push the commit to main and wait for ci.yml, or tag a commit that has one.
  GATE: 2 refusal(s); nothing is published.
  ```
- **in progress** (fixture only: no `main` run was running when driven), exit 1:
  `GATE REFUSED: ci.yml run 9 on <sha> is in_progress, not completed. Wait for it to finish, then use Re-run failed jobs on this Release run.`
- **passes:** v0.8.2 `5a912302` (`behind`, run 41251294850, `all 13 ci.yml jobs succeeded … GATE PASSED`)
  and 4bd5e4d8 (run 50440918193, 14 jobs), exit 0.
- **pull request** (real token, read-only), exit 0: `NOT A TAG PUSH: pull request (refs/pull/293/merge)…`,
  `token check: compare API readable`, `token check: Actions API readable`, `GATE: pull request, nothing decided.`

Exit codes: 0 passed or a pull request, 1 refused, 2 usage. DEC-015 governs the CLI's codes, not these
scripts; they follow `release-publish-guard.sh`'s 0/1/2. A failed API call is a refusal (exit 1) whose
message says nothing is published.

### "Skipped never passes `host`": where it is enforced

`host.if` accepts `skipped` or `success` from each new job (driven, D-3). On a tag push:
- the gate's caller job has dist's `if: publishing == 'true' || pr_run_mode == 'upload'`, and
  `publishing` is `!github.event.pull_request`, so it is true on every tag push. C1 pins that line,
  because it is generated;
- the smoke's caller job has no `if:` (D-3). It is skipped only if a `needs` job failed or was skipped.
  A failed gate makes it skipped, but then `host.if` already fails on the gate. A skipped
  `build-local-artifacts` would also skip it. That is dist's own "skipped is fine" rule for an empty
  build matrix, which C2 rules out by asserting four targets. It is recorded as a residual risk; this
  spec does not change it;
- inside the two called workflows, **C9** fails on any `if:` or `continue-on-error` on any job or any
  step. A called workflow whose jobs all skip reports success to its caller (read, not driven).
  C9 also pins the four smoke legs (target = runner, the same pairs as C2), `workflow_call` as the only
  trigger, no `secrets.` reference, and the steps that decide.

### The smoke: `scripts/release-smoke.sh` and `scripts/png-check.py`

- **Interface:** `scripts/release-smoke.sh <target> <artifact-dir> <plan.json>`, run from the repo root,
  and `--self-test`. Exit 0 ok, 1 failed, 2 usage.
- **Archive lookup, from the manifest, never a glob:** the one entry in `.artifacts` with
  `kind == "executable-zip"` and `target_triples == [<target>]`. Zero or two is a failure. The binary's
  path is that entry's single `executable` asset (`crustyimg`, or `crustyimg.exe` for Windows). Driven
  on `dist plan`: exactly one archive per target; the shell installer lists four targets but is
  `kind: installer` and is ignored (row S10d). The workflow passes `inputs.plan`, which on a tag push
  is `dist host --steps=create`'s manifest (`release.yml:80`), as `smoke-in/plan.json`.
- **Which files a leg sees:** `actions/download-artifact@v8` with `name: artifacts-build-local-<target>`,
  an exact artifact name. The build uploads it as `artifacts-build-local-${{ join(matrix.targets, '_') }}`
  (`release.yml:163`), and each build leg has one target. A sibling's archive is never downloaded. If
  one were, the map still picks by name: row S9 puts a good sibling beside a wrong archive, and the
  glob mutant SM1 passes it. Archives land at the artifact's root (read, not driven; the scratch PR
  proves it).
- **Layout (driven, macOS-only):** the local `dist build` tarball holds `crustyimg-aarch64-apple-darwin/crustyimg`.
  The zip layout (files at the root) is read, not driven. The script tries `<stem>/<exe>` and then
  `<exe>`.
- **Unpacking with Python's standard library** (`tarfile` with the `data` filter where present,
  `zipfile`). That settles the `tar`-reads-zip question by not using `tar`. Git Bash's `tar` is GNU tar,
  which may not read a zip, and which `tar` is first on `PATH` under `shell: bash` on `windows-2022` is
  read, not driven. Python comes from `actions/setup-python@v6` with `python-version: "3.12"` on every
  leg, so it is present by construction. The script still looks for `python3`, then `python`, needs
  3.8+, and fails with `SMOKE FAIL: no python3 (3.8 or newer) on PATH; …` (row S11, driven with a PATH
  that holds every other tool). A missing `jq` fails at the manifest read with
  `SMOKE FAIL: cannot read the manifest …` (row S15, to be added at build; not driven).
- **Windows:** `defaults.run.shell: bash` for the job; `crustyimg.exe` from the manifest; the work
  directory is **relative to the repo root** (`smoke-work/`), not `mktemp -d`, so the native
  `python.exe` and `crustyimg.exe` get plain relative paths and no MSYS `/tmp` path (read, not driven).
  The prototype used `mktemp -d` on the Mac; the build changes it.
- **Version source:** keyed on the same runner state as the gate. `push` + `GITHUB_REF_TYPE=tag` →
  `GITHUB_REF_NAME` without its leading `v`. `pull_request` → `Cargo.toml`'s `[package]` version (the
  same `sed` as `release-publish-guard.sh:78`). Anything else → `SMOKE FAIL`. An empty version fails.
  The compare is exact: `"$(crustyimg --version)" = "crustyimg $VERSION"`.
- **Content:** `--version`, then `convert --format png -o smoke-work/out.png tests/fixtures/avif/photo_128.avif`,
  then `python -I scripts/png-check.py smoke-work/out.png 128 128`. **The SVG convert stays out.** It
  costs a second fixture and a second size literal, and the row asks for one convert.
- **Driven on the real local archive (macOS-only, aarch64-apple-darwin, 3,701,992-byte `.tar.xz`):**
  - tag `v0.8.2`: `version ok: crustyimg 0.8.2` / `decode ok: 128x128 depth=8 colour=2, 49280 raw bytes` /
    `SMOKE OK: aarch64-apple-darwin, crustyimg-aarch64-apple-darwin.tar.xz, crustyimg 0.8.2`, exit 0;
  - tag `v0.9.0-rc.1`: `SMOKE FAIL: --version printed 'crustyimg 0.8.2', expected 'crustyimg 0.9.0-rc.1'`, exit 1;
  - `pull_request`: version from `Cargo.toml`, `SMOKE OK`, exit 0;
  - target `x86_64-apple-darwin` with only the aarch64 archive present:
    `SMOKE FAIL: archive crustyimg-x86_64-apple-darwin.tar.xz not found in target/distrib.`, exit 1.
- **A bug the self-test found in the prototype** (trap 15's shape): `py=$(find_python)` with `fail`
  inside the substitution exited with the message captured and lost (S11 and S13b printed nothing).
  `find_python` and `expected_version` now set globals and are never called inside `$(…)`. The build
  keeps that shape; the Notes say why.
- **`png-check.py`:** stdlib only (`struct`, `zlib`). It checks the signature, every chunk's CRC, that the
  file ends at `IEND`, that `IHDR` comes first and is 13 bytes, the expected width and height, a known
  colour type with no interlace, and that the `IDAT` data inflates to exactly
  `h × (1 + ⌈w × channels × depth / 8⌉)` bytes. It writes its own valid PNGs for its self-test
  (`make_png`), so it shares no code with the binary.

### The workflows

- **`.github/workflows/release-gate.yml`**: `on: workflow_call` with input `plan` (dist passes it,
  unused). Top-level `permissions: contents: read`. One job `gate` on `ubuntu-22.04`, job permissions
  `actions: read` and `contents: read`. Steps: `actions/checkout@v6` with `persist-credentials: false`;
  `run: scripts/release-gate.sh --self-test`; `run: scripts/release-gate.sh` with
  `env: GH_TOKEN: ${{ github.token }}`. No `if:`, no `continue-on-error`, no `secrets.`.
- **`.github/workflows/release-smoke.yml`**: `on: workflow_call` with input `plan`. Top-level
  `permissions: contents: read`. One job `smoke`, `name: smoke (${{ matrix.target }})`,
  `strategy.fail-fast: false`, `matrix.include` of exactly the four `target`/`runner` pairs,
  `runs-on: ${{ matrix.runner }}`, `defaults.run.shell: bash`. Steps: `actions/checkout@v6`
  (`persist-credentials: false`); `actions/setup-python@v6` with `python-version: "3.12"`;
  `actions/download-artifact@v8` with `name: artifacts-build-local-${{ matrix.target }}` and
  `path: smoke-in`; a step that writes `${{ inputs.plan }}` to `smoke-in/plan.json` through an `env:`
  variable (never inline in the script); `run: scripts/release-smoke.sh "${{ matrix.target }}" smoke-in smoke-in/plan.json`.
- Both header comments say what the job refuses and why no `if:` is allowed, behaviour first with no
  spec or DEC id (the prototype comments are in the scratch copy; the build writes its own to that rule).
- **`dist-workspace.toml`** (driven): under `[dist]`, after `publish-jobs`:
  ```toml
  local-artifacts-jobs = ["./release-gate"]
  global-artifacts-jobs = ["./release-smoke"]
  ```
  and in `[dist.github-custom-job-permissions]`:
  ```toml
  "release-gate" = { contents = "read", actions = "read" }
  "release-smoke" = { contents = "read" }
  ```
  with a comment above the two hook keys saying, behaviour first, that the gate runs before any build
  output is used, the smoke after the builds, and that `host` needs both. `dist generate --mode=ci` then
  writes the 29-line `release.yml` diff driven here: the two caller jobs, `custom-release-gate` in
  `build-global-artifacts.needs`, both in `host.needs`, and two clauses in `host.if`.
- **Where the self-tests run in CI:** the `dry-run` job of `.github/workflows/publish-crates.yml`
  already runs `check-release-pipeline.sh` and the guard's self-test on every PR that touches the release
  path. Add three steps after `Publish guard self-test`: `scripts/release-gate.sh --self-test`,
  `scripts/release-smoke.sh --self-test`, `python3 scripts/png-check.py --self-test`. Add
  `.github/workflows/release-gate.yml`, `.github/workflows/release-smoke.yml`, `scripts/release-gate.sh`,
  `scripts/release-smoke.sh` and `scripts/png-check.py` to its `on.pull_request.paths`. C7 stays green
  with them (driven: C7 `ok` on the scratch copy, whose `publish-crates.yml` was unchanged; the build
  re-drives C7 after adding the steps). The gate's self-test also runs inside every Release run (above).
  The smoke's self-test uses shell-script stand-ins for the binary, so it is Unix only; it runs on the
  dry-run job's `ubuntu-latest`.

### `check-release-pipeline.sh`: the new assertions (driven on scratch copies)

- **C3**, extended: `want_jobs` gains `custom-release-gate` and `custom-release-smoke`; the `needs`
  table becomes
  `custom-release-gate=plan`, `build-global-artifacts=plan,build-local-artifacts,custom-release-gate`,
  `custom-release-smoke=plan,build-local-artifacts,custom-release-gate`,
  `host=plan,build-local-artifacts,custom-release-gate,build-global-artifacts,custom-release-smoke`, the
  rest unchanged.
- **C8 (new): host.if requires the gate and the smoke; their jobs' uses and permissions.** For
  `x` in `release-gate` (`{"actions":"read","contents":"read"}`) and `release-smoke` (`{"contents":"read"}`):
  `host.if` contains exactly `(needs.custom-x.result == 'skipped' || needs.custom-x.result == 'success')`;
  `jobs.custom-x.uses == "./.github/workflows/x.yml"`; `jobs.custom-x.permissions` equals the JSON above.
- **C9 (new): gate and smoke workflows: workflow_call only, nothing can skip, four legs, the steps that
  decide.** For each of `release-gate.yml` and `release-smoke.yml`: the file exists and parses;
  its triggers are exactly `[workflow_call]`; no job and no step has `if` or `continue-on-error`
  (the message names each, e.g. `smoke.steps[4].continue-on-error`); `tojson` contains no `secrets.`.
  Then: `release-gate.yml` has a step whose `run` is exactly `scripts/release-gate.sh --self-test` and
  one whose `run` is exactly `scripts/release-gate.sh`; `release-smoke.yml`'s `matrix.include` as
  sorted `target=runner` equals
  `aarch64-apple-darwin=macos-15,x86_64-apple-darwin=macos-15-intel,x86_64-pc-windows-msvc=windows-2022,x86_64-unknown-linux-gnu=ubuntu-22.04`;
  exactly one step's `run` starts with `scripts/release-smoke.sh `. (The prototype printed
  `in  steps` when the file was missing; the build makes that count default to 0.)
- **The header** (lines 6–13) gains:
  ```
  #   C3  release.yml's jobs and their `needs` graph, the release gate and archive smoke included
  #   C8  host's `if` requires the release gate and the archive smoke to pass, and
  #       their two jobs call the right workflows with the right permissions
  #   C9  the gate and smoke workflows cannot skip themselves: no `if:` or
  #       `continue-on-error` on any job or step, the four smoke legs, and the steps
  #       that run the gate and the smoke
  ```
  and this sentence after "Every check runs even after a failure.": `host` treats a skipped job as
  passing, so C8 and C9 check that the gate and the smoke are named in its condition and can never
  skip themselves.
- **Driven results** (all macOS-only; C1 and C2 run the local `dist`):
  - hooked copy with the new script: `ok` C1–C9, `9 checks, 0 failed`;
  - **`main` today with the new script:** C3 red (5 lines: jobs, both jobs missing, both needs), C8 red
    (6 lines), C9 red (6 lines: both files missing, both gate steps, `legs are []`, smoke step count);
    C1, C2 and C4–C7 `ok`; `9 checks, 3 failed`;
  - **NC-pipe** (both hook keys removed from `dist-workspace.toml`, regenerated; `release.yml` changed):
    `ok C1`, `ok C2`, C3 red (`job custom-release-gate missing`, `job custom-release-smoke missing`,
    and both needs lines), `ok` C4–C7, C8 red (6 lines), `ok C9`; `9 checks, 2 failed`;
  - **NC-C8, `host.if`'s gate clause stripped by hand:** C1 red (`release.yml has out of date
    contents`), C2 red (`dist plan exit 255`), C8 red, others `ok`. **With a stand-in `dist`** whose
    `generate --check` passes and whose `plan` adds `--allow-dirty`, i.e. as if dist itself had generated
    `host` without the clause: `ok` C1–C7, `FAIL C8: host.if lacks (needs.custom-release-gate.result == 'skipped' || needs.custom-release-gate.result == 'success')`,
    `ok C9`, `9 checks, 1 failed`. The same stand-in on the unedited copy: `9 checks, 0 failed`;
  - **NC-C9a–h**, one edit each, each `9 checks, 1 failed` with only C9 red:
    a. `if:` on the gate job → `can skip or swallow a failure: gate.if`;
    b. `continue-on-error: true` on the smoke step → `smoke.steps[4].continue-on-error`;
    c. the `x86_64-apple-darwin` leg removed → `legs are [aarch64…, x86_64-pc-windows-msvc…, x86_64-unknown-linux-gnu…]`;
    d. `scripts/release-gate.sh || true` → `has no step that runs exactly 'scripts/release-gate.sh'`;
    e. `GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}` → `release-gate.yml names a secret`;
    f. a `push:` trigger added → `triggers are [push,workflow_call]`;
    g. `if: always()` on the download step → `smoke.steps[2].if`;
    h. `|| true` appended to the smoke's run step → `has no step that runs exactly 'scripts/release-smoke.sh "${{ matrix.target }}" smoke-in smoke-in/plan.json'`.

### Node-20 targets (read with `gh api`, GETs only, 2026-12-19)

- `actions/deploy-pages@v4` → **`@v5`**. v4.0.5's `action.yml` says `using: 'node20'`; v5.0.1's says
  `using: 'node24'` (v5.0.0, 2026-03-25: "Update Node.js version to 24.x"). The inputs are the same in
  both (`token`, `timeout`, `error_count`, `reporting_interval`, `artifact_name`, `preview`) and the
  `page_url` output stays. `pages.yml:114` passes no input, and `pages.yml:111` reads
  `steps.deploy.outputs.page_url`: no change.
- `actions/upload-pages-artifact@v3` → **`@v5`**. v3.0.1 calls `actions/upload-artifact@v4`; **v4.0.0
  still calls upload-artifact v4.6.2** (Node 20), so `@v4` would not clear the annotation. v5.0.0 and
  v5.0.1 call upload-artifact v7. Since v4.0.0, dotfiles are left out unless `include-hidden-files: true`
  (added in v5.0.0). `pages.yml:99` passes only `path: demo`. The demo publishes no dotfile:
  `git ls-files demo` lists none, and `scripts/demo-assemble.mjs` copies only
  `["crustyimg.js", "crustyimg_bg.wasm"]` and writes a `README.md` (`:35`, `:80–90`). So no input
  changes. Whether the deployed site is unchanged is proved only by the first `main` push after merge
  (read, not driven).
- `actions/checkout@v4` → **`@v6`** (ruling: as the frame found, and as `release.yml` and `publish-*.yml`
  already use): `ci.yml:40, 86, 139, 208, 296, 310, 354, 393, 425, 441, 451`, `pages.yml:69`,
  `scheduled-audit.yml:23`. The only input passed is `fetch-depth` (`ci.yml:209–212`, SPEC-171's `check`
  job), unchanged in v6. `v7.0.1` exists (2026-07-20); not taken, to match the dist-generated file.
- `actions/setup-python@v5` → **`@v6`**: `ci.yml:97`; v6.0.0 is "Upgrade to node 24". `python-version` is
  unchanged. `v7.x` exists; not taken, for the same reason.
- **SPEC-171 overlap in `ci.yml`:** its output-epoch work is the `check` job's checkout at `ci.yml:207–212`
  (`fetch-depth: 2` and its comment) and the step at `ci.yml:214–243`. The bump touches only line 208's
  `@v4`; lines 209–243 stay byte-identical.

### Coverage map (AGENTS §15)

**The gate's predicate, one clause at a time, each with an input that passes every other clause:**
- event: tag push G1; `pull_request` G20 and G20b; branch push G22; `workflow_dispatch` G23;
- ref against event: a `pull_request` with a tag ref G21;
- SHA format G19; repository format **G24** (added at build: `GITHUB_REPOSITORY=bad` → `is not owner/name`);
- compare: `identical` G2, `behind` G1, `ahead` G12a, `diverged` G12b, unreadable G18;
- run filter: G11, which holds one run failing each of the three filter clauses;
- newest run G16a and G16b (both list orders); none G10;
- status G9; conclusion G3 (`failure`) and G8 (`cancelled`);
- latest attempt G14 (and G15 for attempt 1 alone); the job count G17 (paging) and G7 (zero);
- jobs: one failure G4, skipped only G5, skipped plus a failure G6;
- both refusals at once G13; the token probe G20b;
- a tag-shaped ref on a branch push G25 (both halves of the tag check must hold).

**Between steps:** none. The gate is one stateless read. The next observer is `host`, which reads only
the gate job's result. A `ci.yml` re-run or a `main` force-push after the gate has passed is not seen:
a snapshot by design. Force-push is branch protection's job and the maintainer's setting (out of scope).

**The smoke, the shapes it reads:**
- archive: `.tar.xz` with a prefix folder (S1), `.zip` at the root (S2);
- manifest: absent target S10a, two archives S10b, file absent S10c, an installer listing the target
  S10d, a sibling in the folder S9;
- binary missing S12; version from a tag S1/S3, from a PR S4/S5, refused S13a/S13b; convert exits non-zero
  S8; output not a PNG S6, the wrong size S7; no Python S11;
- fixture missing **S14** (added at build: run from a folder without `tests/fixtures/avif/photo_128.avif` →
  `fixture … is missing`); no `jq` **S15** (added at build); a checksum entry for the same target **S16**.

**The PNG checker:** P1–P10 cover the signature, CRC, size, truncation, trailing bytes, IDAT length, an
empty file and a missing IEND. Each is one condition.

**Fails closed: every refusal row asserts the user-visible line and the exit, and that `GATE PASSED`
(or `SMOKE OK`) is absent.** "Must not refuse" rows sit next to them: G1, G2 and G14 for the gate,
S1, S2 and S5 for the smoke.

## Inputs

- **Files to read:** `dist-workspace.toml`, `.github/workflows/release.yml` (generated; read to see the
  hooks land), `scripts/check-release-pipeline.sh`, `scripts/release-publish-guard.sh` (the shape to
  copy: usage, rows, summary line), `.github/workflows/publish-crates.yml`, `RELEASING.md`, DEC-111.
- **External APIs:** GitHub REST, read-only, with the job's `GITHUB_TOKEN`: compare
  (`/repos/{o}/{r}/compare/{base}...{head}`), workflow runs (`/actions/workflows/{file}/runs`), attempt
  jobs (`/actions/runs/{id}/attempts/{n}/jobs`). Docs: https://docs.github.com/en/rest/actions/workflow-runs
  and https://docs.github.com/en/rest/commits/commits#compare-two-commits.
- **Fixture:** `tests/fixtures/avif/photo_128.avif` (committed, 128×128).

## Outputs

- **Files created:** `scripts/release-gate.sh`, `scripts/release-smoke.sh`, `scripts/png-check.py`,
  `.github/workflows/release-gate.yml`, `.github/workflows/release-smoke.yml`.
- **Files modified:** `dist-workspace.toml` (two hook keys, two permission entries, one comment),
  `.github/workflows/release.yml` (regenerated, never hand-edited), `scripts/check-release-pipeline.sh`
  (C3, C8, C9, header), `.github/workflows/publish-crates.yml` (three self-test steps, five paths),
  `.github/workflows/ci.yml`, `pages.yml`, `scheduled-audit.yml` (action bumps), `RELEASING.md`,
  `decisions/DEC-111-…md` (amendment).
- **New exports:** none. No Rust changes, no `OUTPUT_EPOCH` question (no output byte can move).

## Acceptance Criteria

Each names its surface.

- [x] **AC-1 (gate script, pass):** on a tag push, `scripts/release-gate.sh` exits 0 and prints
      `GATE PASSED` when the commit's compare status is `behind` or `identical` and the newest `main` push
      run of `ci.yml` completed `success` with every job in its latest attempt `success`. (G1, G2, G14)
- [x] **AC-2 (gate script, not on main):** `ahead`, `diverged` or an unreadable compare is refused, exit 1,
      with `is not an ancestor of main (compare status: …)` or `could not compare`. (G12a, G12b, G18)
- [x] **AC-3 (gate script, CI not green):** no run, a run not `completed`, a run concluded other than
      `success`, zero jobs, a job count that does not match, or any job not `success` is refused, exit 1.
      The in-progress line says `Wait for it to finish, then use Re-run failed jobs`. (G3, G4, G6–G10, G15–G17)
- [x] **AC-4 (gate script, docs-only):** a run concluded `success` whose only non-success jobs are
      `skipped` is refused with `is a docs-only commit`, each skipped job's name, and `Tag the release
      commit itself, the last commit whose ci.yml ran every job, not a later docs-only commit.` (G5)
- [x] **AC-5 (gate script, which run and attempt):** only `event=push`, `head_branch=main` runs for the
      exact SHA count; the highest `run_number` is used; the jobs read are those of the run's
      `run_attempt`. (G11, G16a, G16b, G14, G15)
- [x] **AC-6 (gate script, both refusals):** a commit that is off `main` and has no run prints both
      refusals and `GATE: 2 refusal(s)`. (G13)
- [x] **AC-7 (gate script, inputs and events):** a SHA that is not 40-hex, a repository that is not
      `owner/name`, a branch push, any event other than a tag push or a pull request, and a
      `pull_request` whose ref is not `refs/pull/*` are refused, exit 1. A pull request exits 0 after
      both token reads succeed, prints `GATE: pull request, nothing decided.` and never `GATE PASSED`;
      a failed read on a pull request exits 1. (G19–G25)
- [x] **AC-8 (gate script, self-test):** `scripts/release-gate.sh --self-test` runs G1–G25 on fixture
      JSON with no network and exits 0. Its summary is `N rows, 0 failed`.
- [x] **AC-9 (smoke script, pass):** with the target's archive and the manifest,
      `scripts/release-smoke.sh` exits 0 and prints `SMOKE OK: <target>, <archive>, crustyimg <version>`
      for a `.tar.xz` with a prefix folder and for a `.zip` at the root. (S1, S2, S5)
- [x] **AC-10 (smoke script, version):** the expected version is the tag without `v` on a tag push and
      `Cargo.toml`'s on a pull request; a mismatch prints `--version printed '…', expected 'crustyimg …'`,
      exit 1; any other event is refused. (S3, S4, S13a, S13b)
- [x] **AC-11 (smoke script, archive lookup):** the archive is the manifest's one `executable-zip` for the
      target. Zero, two, a missing file, an installer and a binary missing from the archive each fail,
      exit 1. A sibling's archive is never used. (S9, S10a–d, S12)
- [x] **AC-12 (smoke script, convert and decode):** a non-zero convert, an output that is not a PNG, and a
      PNG of the wrong size each fail, exit 1. (S6, S7, S8)
- [x] **AC-13 (smoke script, tools):** no Python 3.8+ on `PATH`, no `jq`, and a missing fixture each fail
      loudly, exit 1, never skipped. (S11, S14, S15)
- [x] **AC-14 (smoke script, self-test):** `scripts/release-smoke.sh --self-test` runs S1–S16 with stand-in
      binaries and exits 0 (Unix only).
- [x] **AC-15 (PNG checker):** `scripts/png-check.py <file> <w> <h>` exits 0 on a whole PNG of that size,
      1 on each defect P3–P10 with its message, and 2 on usage; `--self-test` runs P1–P10 and exits 0.
- [x] **AC-16 (`check-release-pipeline.sh`, C3):** C3 expects both new jobs and the four changed `needs`
      lists, and is red when the hooks are removed (NC-pipe).
- [x] **AC-17 (`check-release-pipeline.sh`, C8):** C8 is red when `host.if` lacks either new job's clause
      (NC-C8, with C1–C7 `ok`), or when either caller job's `uses` or `permissions` differ.
- [x] **AC-18 (`check-release-pipeline.sh`, C9):** C9 is red for each of NC-C9a–h.
- [x] **AC-19 (generated `release.yml` and `dist-workspace.toml`):** `release.yml` is exactly
      `dist generate --mode=ci`'s output from the new `dist-workspace.toml` (C1), and
      `scripts/check-release-pipeline.sh` prints `9 checks, 0 failed`.
- [x] **AC-20 (CI):** the `publish-crates.yml` dry-run job runs the three self-tests, and its
      `pull_request.paths` lists the five new files; C7 stays `ok`.
- [x] **AC-21 (CI, Node 20):** no workflow uses `actions/checkout@v4`, `actions/setup-python@v5`,
      `actions/deploy-pages@v4` or `actions/upload-pages-artifact@v3`; the PR's `ci.yml` and `pages.yml`
      runs show no Node-20 deprecation annotation. `ci.yml:209–243` are unchanged.
- [x] **AC-22 — verify** (runner-only, scratch upload PR):** on a scratch PR stacked on the feature branch with
      `pr-run-mode = "upload"`, the gate job prints the two token-check lines and
      `GATE: pull request, nothing decided.`, and all four smoke legs print `SMOKE OK` on `macos-15`,
      `macos-15-intel`, `ubuntu-22.04` and `windows-2022`. Verify drives it.
      Verify: scratch PR #295 (base = the feature branch), Release run 50530617107; four legs SMOKE OK, gate PR
      path nothing decided.
- [x] **AC-23 — maintainer** (runner-only, branch tag):** the branch-tag checklist below ends with the gate refused
      (both lines), `host` and every publish job skipped, and no Release. The maintainer drives it before
      merge.
      Maintainer, 2026-12-24: tag v0.0.0-gate.1 on eeeeb785, Release run 51674526072; both refusals, host and
      every publish job skipped, no Release.
- [x] **AC-24 (docs):** RELEASING.md, DEC-111 and the check script's header carry the text below.

## Failing Tests

Design does not commit tests to `main` (AGENTS §13: design commits only the spec). The build writes these
first. **Why each is RED on `main` today (driven):** `scripts/release-gate.sh --self-test` and
`scripts/release-smoke.sh --self-test` exit 127 (no such file), `python3 scripts/png-check.py --self-test`
exits 2 (no such file), and the new `check-release-pipeline.sh` against `main`'s pipeline prints
`9 checks, 3 failed` (C3, C8, C9).

- **`scripts/release-gate.sh --self-test`.** Fixtures are trimmed copies of the real API answers named
  in each row (2026-12-19), edited only where a row says so, and written by the self-test, not the gate.
  **Driven RED first:** against a gate that prints `GATE PASSED` and returns 0, all 25 rows of the
  prototype were red: refusal rows on exit and message, and pass rows on their missing lines.
  - `G1-all-success`: v0.8.2's shape, 13 jobs → exit 0, `on main: … (compare status: behind)`, `all 13 ci.yml jobs succeeded in run 41251294850 attempt 1`, `GATE PASSED`.
  - `G2-identical-passes`: compare `identical` → exit 0 (GM6, which drops `identical`, turns it red).
  - `G3-run-failure`: run 47245572013 `failure` → `concluded failure, not success`.
  - `G4-one-job-failure`: run `success`, one job `failure` → `failure: ddphotos page parity (native vs wasm)`.
  - `G5-skipped-only`: the docs-only message (GM3, which counts `skipped` as success, turns this row red).
  - `G6-skipped-and-failure`: `not every ci.yml job`, `skipped: wasm round-trip tests (Node)`, `failure: lean` (GM3 turns it red too: the skipped line vanishes).
  - `G7-zero-jobs`: run `success`, 0 jobs → `has no jobs, so nothing was tested` (GM4).
  - `G8-cancelled`: run 48223905581 → `concluded cancelled, not success`.
  - `G9-in-progress`: `in_progress` → `Wait for it to finish, then use Re-run failed jobs`.
  - `G10-no-run`: `no ci.yml push run on main for <sha>`.
  - `G11-other-runs-ignored`: three runs, each failing one filter clause → `no ci.yml push run on main`.
  - `G12-compare-ahead`, `G12-compare-diverged`: `is not an ancestor of main (compare status: …)` (GM5 admits `ahead`: G12a and G13 red).
  - `G13-both-refusals`: `is not an ancestor`, `no ci.yml push run`, `GATE: 2 refusal(s)`.
  - `G14-latest-attempt-read`: run at attempt 3, attempt 1 has a `cancelled` job, attempt 3 all green → exit 0 (GM1 reads attempt 1: red).
  - `G15-attempt-1-cancelled-job`: the same run at attempt 1 → `cancelled: build (aarch64)`.
  - `G16-newest-run-newest-first`, `G16-newest-run-newest-last`: run 11 (`failure`) beats run 10 (`success`) → `ci.yml run 11 … concluded failure` (GM2, `.[0]`, reds newest-last).
  - `G17-job-count-mismatch`: `total_count` 101, one listed → `reports 101 jobs but lists 1`.
  - `G18-api-unreadable`: no answers → `could not compare` and `could not list ci.yml runs`.
  - `G19-short-sha`: `5a912302` → `is not a full 40-character SHA`.
  - `G20-pull-request`: exit 0, `NOT A TAG PUSH`, both token-check lines, and no `GATE PASSED` (GM7, which drops the PR end line, turns it red).
  - `G20b-pr-token-cannot-read`: exit 1, `cannot read the compare API`, `needs actions: read`.
  - `G21-pr-with-tag-ref`, `G22-branch-push`, `G23-dispatch`: exit 1 with their lines.
  - `G24-bad-repository` (new at build): `is not owner/name`.
  - `G25-tag-ref-on-branch-push` (punch list): `push`, `refs/tags/v0.9.0`, ref type `branch` → exit 1, `a push to refs/tags/v0.9.0 is not a tag push`, no `GATE PASSED`. The `||` → `&&` mutant of the tag check turns only this row red.
  - The summary: `N rows, 0 failed`; any row failing prints the row's output indented.
- **`scripts/release-smoke.sh --self-test`.** Stand-in binaries are `/bin/sh` scripts packed with Python;
  the PNGs come from `png-check.py`'s own `make_png`. **Driven RED first:** an always-OK smoke turned 16
  of 17 rows red (S5 wants only `SMOKE OK`). The glob mutant SM1 (first `*.tar.xz`/`*.zip` in the folder)
  turned S9 red (`SMOKE OK … crustyimg-aarch64-apple-darwin.tar.xz` for the linux target) and S10c.
  SM2 (no PNG check) turned S1, S6 and S7 red.
  - `S1-tarball-ok`, `S2-zip-ok`, `S3-wrong-version`, `S4-pr-uses-cargo-toml`, `S5-pr-ok`,
    `S6-output-not-png`, `S7-output-wrong-size`, `S8-convert-fails`, `S9-sibling-not-used`,
    `S10a-target-not-in-plan`, `S10b-two-archives`, `S10c-archive-absent`, `S10d-installer-ignored`,
    `S11-no-python`, `S12-binary-missing`, `S13a-branch-push`, `S13b-dispatch` (driven, 17/17 green);
    `S14-fixture-missing` and `S15-no-jq` (new at build);
    `S16-checksum-ignored` (punch list): the manifest also lists a checksum with `target_triples == [target]`, as `dist plan` does → exit 0, `SMOKE OK` on the right archive. Dropping the `executable-zip` clause turns only this row red (two entries).
- **`python3 scripts/png-check.py --self-test`:** `P1-valid`, `P2-rgba`, `P3-not-png`, `P4-bad-crc`,
  `P5-wrong-size`, `P6-truncated`, `P7-trailing`, `P8-short-idat` (127 rows under a 128-row IHDR:
  `IDAT inflates to 48895 bytes, expected 49280`), `P9-empty`, `P10-no-iend` (punch list: a valid PNG cut before IEND, `good[:-12]` → `truncated: no IEND chunk`). Driven: 10/10 green; each of six mutants
  (no signature, CRC, size, trailing-bytes, inflate-length or no-IEND check) turned exactly its row red.
- **`scripts/check-release-pipeline.sh`:** the C3/C8/C9 output on `main` above, then `9 checks, 0 failed`
  on the build's tree.

### Negative controls: one per condition, and who drives each

- **Build, locally, on a scratch copy (never the file under test; trap 14):**
  - GM1–GM7 on the gate (attempt 1 hard-coded; `.[0]`; skipped counted as success; zero-job check off;
    `ahead` admitted; `identical` dropped; PR end line dropped). Each red set must match the rows named
    above, read off one full self-test run, with `cmp` showing the copy differs;
  - SM1 and SM2 on the smoke; the five PNG mutants;
  - NC-pipe, NC-C8 (both forms) and NC-C9a–h on `check-release-pipeline.sh`.
- **Verify** re-drives NC-pipe, NC-C8 (stand-in form) and three of NC-C9 of its choosing, plus GM1, GM3
  and SM1, on its own scratch copies. It drives **NC-B2c**, the scratch upload PR (below).
- **The maintainer** drives the branch tag (NC-B1, end to end). Nobody in design or build pushes a tag.
- The frame's NC-B1a–c are now rows G12/G13, G4/G5 and G7/G8/G10. NC-B2a and NC-B2b are S3 and S6/S7,
  plus the real-archive runs above.
- **C9 matched the smoke step by prefix (`|| true` passed)** (added at ship): fixed by the exact match; NC-C9h
  turns only C9 red (verify found it, the punch list fixed it).
- **G25, S16 and P10, and G6's restored line** (added at ship): each red under its own mutant only; GM3 now turns
  G5 and G6 red (punch list).
- **NC-B1, end to end** (added at ship): run 51674526072, both refusals, every downstream job skipped, no Release
  (maintainer, branch tag).

### The proof plan, for verify

- **The scratch upload PR (verify drives; closed, never merged):** a branch cut from the **feature
  branch** with `pr-run-mode = "upload"` added under `[dist]` and `release.yml` regenerated. A PR against
  a base without the guard cannot go red. **It proves:** all four builds produce their archives; the gate
  job starts with `actions: read` and both token reads succeed (`token check: … readable` twice); each
  smoke leg finds its own archive by name, unpacks it on its own OS and arch (`windows-2022` with
  `.zip`, `crustyimg.exe` and `shell: bash` included), prints `version ok: crustyimg <Cargo.toml version>`,
  converts and decodes. C2 goes red there (`pr_run_mode is upload, expected plan`), as expected for that
  PR only. **It cannot prove** that `host` is stopped (`host` never runs on a PR), or the tag-push
  branch of either script.
- **The branch-tag checklist (ruling 3), final form, maintainer-driven, before merge:**
  1. `git fetch origin && git switch -c gate-check origin/feat/spec-172-release-gate` (the feature branch, with
     the new `release.yml`).
  2. Set the version: `sed -i '' 's/^version = ".*"/version = "0.0.0-gate.1"/' Cargo.toml && cargo update -p crustyimg --offline`
     (on Linux, `sed -i` without `''`). Driven on a scratch copy of `main`: `Downgrading crustyimg v0.8.2 … -> v0.0.0-gate.1`,
     a one-line change in each file, and `dist plan --tag=v0.0.0-gate.1` exits 0, so `plan` passes and the
     control reaches the gate. Check: `grep -m1 '^version' Cargo.toml` prints
     `version = "0.0.0-gate.1"`, and `git diff --stat` shows only `Cargo.toml` and `Cargo.lock`.
  3. `git commit -s -am "test: throwaway commit for the release gate's branch-tag control"`. **Do not push
     the branch.** A tag push sends the commit with it.
  4. `git tag -a v0.0.0-gate.1 -m "release gate control"` then `git push origin v0.0.0-gate.1`.
  5. In Actions → Release, the run for `v0.0.0-gate.1`. **Expected:**
     - `plan` succeeds. The four `build-local-artifacts` jobs run (they don't wait on the gate);
     - `custom-release-gate / gate` **fails**. Its `Gate self-test` step is green. Its last step prints
       `release gate: v0.0.0-gate.1 -> <full sha> in jysf/crustyimg`,
       `GATE REFUSED: <sha> is not an ancestor of main (compare status: ahead). Tag a commit on main.`,
       `GATE REFUSED: no ci.yml push run on main for <sha>. …` and `GATE: 2 refusal(s); nothing is published.`
       The status may read `diverged` instead of `ahead` if `main` moved after the branch was cut; both
       refuse;
     - `build-global-artifacts`, `custom-release-smoke`, `host`, `publish-homebrew-formula`,
       `custom-publish-crates`, `custom-publish-npm` and `announce` show **skipped**;
     - `gh release view v0.0.0-gate.1` prints `release not found`.
     Any other result is a FAIL. Stop and report it with the run URL.
  6. Clean-up: `gh release delete v0.0.0-gate.1 --yes --cleanup-tag` **only if a Release exists**, which
     is itself a FAIL. Then `git push origin :refs/tags/v0.0.0-gate.1`, `git tag -d v0.0.0-gate.1`,
     `git switch -` and `git branch -D gate-check`. The throwaway commit never reaches the feature branch,
     because it was never pushed as a branch. GitHub keeps the dangling commit until garbage collection.
  7. Paste the gate step's log lines and the skipped list into the verify readout.

### Text for the build to write

- **DEC-111 amendment** (the build edits the DEC; `affected_scope` gains, as a block list,
  `scripts/release-gate.sh`, `scripts/release-smoke.sh`, `scripts/png-check.py`,
  `.github/workflows/release-gate.yml` and `.github/workflows/release-smoke.yml`):
  - Rule 1 becomes: "**Order.** `plan` → the release gate (`custom-release-gate`) beside the four
    `build-local-artifacts` → `build-global-artifacts` and the archive smoke (`custom-release-smoke`, one
    leg per target) → `host` (creates the GitHub Release) → in parallel `publish-homebrew-formula`,
    `custom-publish-crates`, `custom-publish-npm` → `announce`. A failed build, a refused gate or a
    failed smoke means `host` never runs, so **nothing** publishes."
  - New rule 5: "**A tag publishes only a verified commit, and only archives that ran.** The gate
    (`scripts/release-gate.sh`, cargo-dist's `local-artifacts-jobs` hook) refuses unless the tagged
    commit is `main`'s tip or behind it, and the newest `ci.yml` push run on `main` for that commit
    completed `success` with at least one job and every job of its latest attempt `success`. A skipped
    job is not a success, so a later docs-only commit cannot be tagged: tag the release commit itself.
    The gate never waits; a run still in progress is a refusal, cleared by *Re-run failed jobs*. The
    smoke (`scripts/release-smoke.sh`, the `global-artifacts-jobs` hook) unpacks each of the four
    archives on a runner of its own OS and arch, compares `--version` with the tag exactly, and converts
    an AVIF fixture to a PNG that `scripts/png-check.py` decodes. `host` treats a skipped job as passing,
    so neither workflow may hold an `if:` or `continue-on-error`."
  - "The rule has four parts" becomes "five parts". Context gains one paragraph: E12 of the 2026-12-12
    review found that a tag published whatever commit it named, with or without CI, and archives no job
    had run; `plan-jobs` cannot stop `host`, so the gate sits in `local-artifacts-jobs` (SPEC-172).
  - Validation gains: "`check-release-pipeline.sh` C8 and C9, and the three self-tests, stay green; the
    branch-tag control (`v0.0.0-gate.1` on a branch commit) is refused with nothing published."
  - Consequences, Negative, gains: "A release now needs the release commit's `ci.yml` run to have
    finished green before the tag is pushed, about 12 minutes after the push to `main`."
  - No new DEC: the gate and the smoke are part of the publish order and its guards, which is what
    DEC-111 decides.
- **RELEASING.md:**
  - line 33, "If any build fails, nothing publishes." becomes: "If any build fails, the release gate
    refuses the tag, or an archive fails its smoke test, nothing publishes."
  - step 4, after the code block: "CI enforces this too: the Release run's `custom-release-gate` job
    refuses a tag whose commit is not on `main`, or whose `ci.yml` run on `main` did not pass every
    job. Run the suite here anyway; it fails sooner."
  - step 7, before "This single push": "Push the tag only after the release commit's `ci.yml` run on
    `main` has finished green. The release commit changes `Cargo.toml`, so every job runs. Tag the
    release commit itself, not a later docs-only commit: `ci.yml` skips jobs on a docs-only commit,
    and the gate refuses it." The order sentence becomes: "This single push fires all four channels, in
    this order: the release gate and the builds (four targets) → the archive smoke test (each archive
    unpacked and run on its own OS and arch) → `host` creates the **GitHub Release** → **Homebrew**,
    **crates.io** and **npm** in parallel → `announce`."
  - step 8, a new paragraph after "If one publish job fails": "**If `custom-release-gate` fails**,
    nothing was published. Read its `GATE REFUSED` lines. If the commit's `ci.yml` run was still
    running, wait for it to finish, then click **Re-run failed jobs**; the builds that passed are kept.
    If the commit is not on `main`, or its run failed or skipped jobs, delete the tag
    (`git push origin :refs/tags/vX.Y.Z`) and tag the right commit. **If `custom-release-smoke` fails**,
    nothing was published either: a `SMOKE FAIL` line means that target's archive does not run, so fix
    it and cut a new version. Re-run only if the log shows a runner fault, not a `SMOKE FAIL` line."
  - line 165's checklist item becomes: "four `build-local-artifacts` jobs green (Apple Silicon on
    `macos-15`) and `custom-release-gate` green, then four `custom-release-smoke` legs green, then `host`, …"
- **`check-release-pipeline.sh` header:** the four lines and the sentence given above.
- Sweep (AGENTS §15): `grep -rn -E 'If any build fails|nothing publishes|build-local-artifacts\` jobs green|builds \(four targets\)'`
  over `*.md`, `*.sh` and `*.yml` outside `projects/`, `docs/reviews/` and `.claude/` finds only RELEASING.md
  lines 33, 134 and 165, all covered above. DEC-111 rule 1 is the fourth place.

## Implementation Context

*Read this section (and the files it points to) before starting
the build cycle. It is the equivalent of a handoff document, folded
into the spec since there is no separate receiving agent.*

### Decisions that apply

- `DEC-111` — the publish order and its guards; amended here (rule 1, new rule 5). `release.yml` stays
  generated.
- `DEC-040` — cargo-dist 0.32.0; hooks and `github-custom-job-permissions` are its supported surface. No
  change; `check-release-pipeline.sh` exits 2 on another dist version.
- `DEC-052` — the archives build default features only. The smoke runs that archive, so it proves the
  decision and does not change it. No `features` key may appear in `dist-workspace.toml`.
- `DEC-015` — the CLI's exit codes. Not these scripts, which use 0/1/2 like `release-publish-guard.sh`.

### Constraints that apply

- `test-before-implementation` — the three self-tests and the new checks are written and seen RED first.
- `one-spec-per-pr` — the action bumps ride in this PR by the plan's §8, not a second PR.
- Never hand-edit `release.yml` (C1). Regenerate with `dist generate --mode=ci`.

### Overlap with other open work

Taken **2026-12-19 10:10 PST** from `gh pr list --state open --json number,title,files` and
`git branch -r`, with each unmerged branch diffed from its merge base against this spec's file list:
- `PR #293` (`docs/spec-172-frame-prompt`) touches only the two SPEC-172 prompt files: no overlap.
- `origin/feat/spec-171-cache-identity`, `origin/verify/spec-171-nc4-scratch` and `pr/289` touch
  `ci.yml` and `RELEASING.md`. SPEC-171 shipped by squash (#289, 4bd5e4d8), so these are stale, with no
  open PR. `ci.yml`'s live overlap is SPEC-171's `check` job (lines 207–243): the bump changes only
  `@v4` on line 208.
- `origin/ci/spec-169-slim-wasm-gate` touches `ci.yml`. SPEC-169 shipped; stale, no open PR.
- The other 15 unmerged remote branches touch none of this spec's files.
The build re-runs both commands at its Step 0 and records anything this map missed.

### Prior related work

- `SPEC-144` (shipped) — moved crates.io and npm behind `host`; wrote `release-publish-guard.sh` and
  `check-release-pipeline.sh` C1–C7, whose shape these scripts copy.
- `SPEC-171` (shipped, #289) — the last `ci.yml` change (the output epoch).
- `docs/reviews/2026-12-13-revised-plan.md` §2 rows B1 and B2; reconciliation E12.

### Out of scope (for this spec specifically)

See `## Frame` → "Out of scope (for this spec specifically)" above; it holds unchanged. Also out: the SVG
convert in the smoke, the archives' `.sha256` check, a `macos-26-intel` leg, `checkout@v7` and
`setup-python@v7`.

### Every file the build touches

- `scripts/release-gate.sh` (new, with `--self-test`)
- `scripts/release-smoke.sh` (new, with `--self-test`)
- `scripts/png-check.py` (new, with `--self-test`)
- `.github/workflows/release-gate.yml` (new)
- `.github/workflows/release-smoke.yml` (new)
- `dist-workspace.toml`
- `.github/workflows/release.yml` (regenerated only)
- `scripts/check-release-pipeline.sh`
- `.github/workflows/publish-crates.yml`
- `.github/workflows/ci.yml`, `.github/workflows/pages.yml`, `.github/workflows/scheduled-audit.yml`
- `RELEASING.md`
- `decisions/DEC-111-a-tag-push-is-the-one-decision-to-publish-registries-publish-after-the-binaries.md`
- this spec (`## Build Completion`)

## Notes for the Implementer

- **Never call a function that can `fail`/`exit` inside `$(…)`.** The message is captured and lost
  (driven in the smoke prototype: S11 and S13b printed nothing). Set a global instead.
- **Fixture paths in the gate's self-test** are the API path with `/ ? & =` turned into `_`, plus
  `.json`. The fixture variable is assigned only inside the self-test, in a subshell per row.
- **The smoke's work folder is `smoke-work/` under the repo root,** removed and re-created at the start,
  not `mktemp -d` (Windows; see the smoke section). The self-test may keep `mktemp -d`; it runs only on
  Unix.
- **Run every mutant on a scratch copy and `cmp` it against the original first** (AGENTS §15, trap 14).
  A red set is read off one full run of every harness, not predicted.
- The prototypes the design drove (`release-gate.sh`, `release-smoke.sh`, `png-check.py`, the two
  workflows and the C3/C8/C9 patch) are described above in full. They are not committed. Write the
  scripts from this text and the shape of `release-publish-guard.sh`.
- `shellcheck` both new scripts. `ruby -ryaml` must parse both workflows: C9 reads them that way.
- The macOS-only results: everything driven above that ran `dist` or a binary. The Linux and Windows
  behaviour of the smoke (Python on `PATH` after `setup-python`, the zip layout, relative paths under Git
  Bash, `jq` on `windows-2022`) is read, not driven, and the scratch upload PR is its proof.

---

## Build Completion

*Filled in at the end of the **build** cycle, before advancing to verify.*

- **Branch:** `feat/spec-172-release-gate`
- **PR (if applicable):** #294 (draft), head c5d14d14 at the CI read
- **All acceptance criteria met?** yes, except AC-22 (verify's scratch upload PR) and AC-23 (the maintainer's branch tag), both runner-only and left unticked
- **New decisions emitted:**
  - none (DEC-111 amended: rule 1, new rule 5, context, consequences, validation, `affected_scope`)
- **Files this diff touches:**
  - `scripts/release-gate.sh` (new) — the gate and its 28-row self-test
  - `scripts/release-smoke.sh` (new) — the archive smoke and its 20-row self-test
  - `scripts/png-check.py` (new) — stdlib PNG reader and its 10-row self-test
  - `.github/workflows/release-gate.yml` (new) — `workflow_call`, one job, no `if:`
  - `.github/workflows/release-smoke.yml` (new) — `workflow_call`, four legs
  - `dist-workspace.toml` — two hook keys, two permission entries, a comment
  - `.github/workflows/release.yml` — regenerated by `dist generate --mode=ci` (29-line diff)
  - `scripts/check-release-pipeline.sh` — C3 extended, C8 and C9 added, header
  - `.github/workflows/publish-crates.yml` — three self-test steps, five `pull_request` paths
  - `.github/workflows/ci.yml`, `pages.yml`, `scheduled-audit.yml` — action bumps (`uses:` lines only)
  - `RELEASING.md` — line 33, steps 4, 7, 8, and the first-tag checklist
  - `decisions/DEC-111-...md` — amendment
  - this spec — front matter, AC ticks, cost, this section
- **Evidence**
  - Red first (stubs that always pass): gate 27 of 27 rows red (G1 lacked `on main:`, G1 lacked `all 13 ci.yml jobs`, G2 lacked `(compare status: identical)`); smoke 19 of 19 (S1 lacked `version ok`, `decode ok`, `SMOKE OK`); PNG 9 of 9 (P1 and P2 wrong text, P3 exit 0 not 1). Pipeline check against `main`'s `release.yml`: `9 checks, 3 failed` (C3 5 lines, C8 6, C9 6).
  - Green: gate `27 rows, 0 failed`; smoke `19 rows, 0 failed`; PNG `9 rows, 0 failed`; `check-release-pipeline.sh` `9 checks, 0 failed`. `shellcheck scripts/release-gate.sh scripts/release-smoke.sh scripts/check-release-pipeline.sh` exit 0. `ruby -ryaml` parses all seven workflows.
  - Generated needs: `custom-release-gate: [plan]`; `custom-release-smoke: [plan, build-local-artifacts, custom-release-gate]`; `host: [plan, build-local-artifacts, custom-release-gate, build-global-artifacts, custom-release-smoke]`. `host.if` ends `(needs.custom-release-smoke.result == 'skipped' || needs.custom-release-smoke.result == 'success') && (needs.build-local-artifacts.result == 'skipped' || ...) && (needs.custom-release-gate.result == 'skipped' || needs.custom-release-gate.result == 'success')`.
  - Mutants (copy differed by `cmp`, edit matched once, red set read off one full run): GM1 G14; GM2 G16-newest-last; GM3 G5; GM4 G7; GM5 G12a and G13; GM6 G2; GM7 G20; SM1 S9 and S10c; SM2 S1, S6, S7; PNG signature P3, CRC P4, size P5, trailing P7, inflate-length P8. NC-pipe `9 checks, 2 failed` (C3 5 lines, C8 6). NC-C8 by hand: C1, C2, C8 red (3 failed). NC-C8 with a stand-in `dist`: only C8 red (1 failed); the stand-in on the unedited copy: `9 checks, 0 failed`. NC-C9a to g: each `9 checks, 1 failed`, only C9, with the message the spec names.
  - Node-20: grep of all workflows for the four old pins shows zero hits; 16 `uses:` lines changed in the three files and nothing else; `ci.yml` 207 to 243 differ only at line 208. The `ci.yml` and `pages.yml` runs carry no Node-20 annotation.
  - CI at c5d14d14: `publish-crates / dry-run` (run 50527200955, job 155905390894): pipeline `9 checks, 0 failed`, guard `14 rows, 0 failed`, gate `27 rows, 0 failed`, smoke `19 rows, 0 failed`, PNG `9 rows, 0 failed`. Release `plan` job (run 50527201061, job 155905391476) pass; gate, smoke, `host` and the publish jobs skipped, as expected in `plan` mode. `ci.yml` run 50527200943: macos, ubuntu and windows `build / test / clippy / fmt` pass (jobs 155905579484, 155905579498, 155905579555). DCO pass (run 50527200938).
  - Overlap re-check 2026-12-19 10:50 PST: `git branch -r` diffed against `origin/main`; only the four stale SPEC-171 and SPEC-169 branches the spec lists touch these files. Nothing missed; open PRs: only #293, prompt files.
  - Branch-tag checklist, first line with the real name: `git fetch origin && git switch -c gate-check origin/feat/spec-172-release-gate`.
- **Punch list (PR #294, after verify):** (1) C9 now requires the smoke's run step to equal `scripts/release-smoke.sh "${{ matrix.target }}" smoke-in smoke-in/plan.json` exactly, with NC-C9h; (2) the three `(DEC-111)` comment ids dropped; (3) the branch-tag checklist names `origin/feat/spec-172-release-gate`; (4) G6 asserts its `skipped:` line again; (5) G25 `tag-ref-on-branch-push`; (6) S16 `checksum-ignored`; (7) P10 `no-iend`. Totals now gate 28, smoke 20, PNG 10 (the earlier lines record what ran at c5d14d14). Mutants, red sets from one full run each: NC-C9h C9 only (`9 checks, 1 failed`); NC-C9d C9 only; GM3 G5 and G6; `||` to `&&` G25 only; dropped `executable-zip` kind S16 only; dropped no-IEND check P10 only. CI run 50536111004, `dry-run` job 155933322247: `9 checks, 0 failed`, `14 rows, 0 failed`, `28 rows, 0 failed`, `20 rows, 0 failed`, `10 rows, 0 failed`; all legs green at b87157cd.
- **Deviations from spec:**
  - none. Two small choices inside the spec's text: the PNG message for a bad signature is `not a PNG (bad signature)`, and G6 did not assert a `skipped:` line, so GM3's red set was G5 alone; the punch list restored the line, so it is G5 and G6.
- **Follow-up work identified:**
  - none. The Windows env-var size for `inputs.plan` is about 14 KB against a 32 KB limit; the scratch upload PR proves it.

### Build-phase reflection (3 questions, short answers)

Process-focused: how did the build go? What friction did the spec create?

1. **What was unclear in the spec that slowed you down?**
   — Little. G6's expected text was not given, and one extra assertion would have widened GM3's red set. The design's driven red sets were precise enough to check every mutant against.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. The note about never calling a failing function inside `$(...)` was the one that mattered, and it was there.

3. **If you did this task again, what would you do differently?**
   — Write each script as a stub-plus-harness commit first, as the prompt implies, so the red run is in history. I wrote the harnesses first and showed red against stubs, but committed the finished scripts.

---

## Reflection (Ship)

*Appended during the **ship** cycle. Outcome-focused reflection, distinct
from the process-focused build reflection above.*

1. **What would I do differently next time?**
   — Five points. (a) **C9's prefix match came from the design, not from a build departure.** The design's C9 text
   asked for a gate step whose `run` is *exactly* `scripts/release-gate.sh`, and for a smoke step whose `run`
   *starts with* `scripts/release-smoke.sh `. The build did what it said. NC-C9d appended `|| true` to the gate's
   step and none of NC-C9a to g appended it to the smoke's. That one extra mutant in the design's list would have
   shown the gap before any code. NC-C9h, added by the punch list, is that mutant; the design's "starts with"
   sentence above still reads as first written. (b) **G6's dropped assertion was reported, but too quietly.** The
   design's row named the `skipped:` line. The build mentioned dropping it under "Deviations", in an entry headed
   "none" and called a small choice, although it shrank GM3's red set from the design's. It belonged as a named
   deviation with that effect. Verify caught it, and restoring it rode in a punch list that was needed anyway
   ($1.42 for the whole list). (c) **The SPEC-171 lesson paid.** Verify's scratch PR #295 used the feature branch
   as its base, and all four smoke legs printed `SMOKE OK` on their first CI run (50530617107). SPEC-171's first
   scratch PR targeted `main`, could not go red, and needed a second one in its punch list. Here it cost one line in
   the verify prompt. (d) **The five days between verify and the branch tag could not change the result, as far as
   the evidence goes.** The tagged commit `eeeeb785` sits directly on `dfbda7e4`, so it ran the punch list's code.
   `main` had moved (#293, docs only), so the status read `diverged` rather than `ahead`; both are refused. The
   later update-branch merge (`0b06b68e`) changed only files under `projects/`. (e) **Cost.** About $30 through
   ship ($27.75 before the ship session; `cost.totals` has the exact figure), against SPEC-171's $31.42 and
   SPEC-169's $14.18. The design was the largest session at $10.12, about a third; frame and design together were
   about half. Build ($5.26), verify ($5.91) and the punch list ($1.42) were the rest before ship. The design spent
   it on driving the workflow hooks, the gate's rows and every negative control before any code, and the build's
   mutants matched its red sets.

2. **Does any template, constraint, or decision need updating?**
   — Two proposals, neither applied. (1) Under AGENTS §15 "Negative controls": when one check compares exact text
   for several items, its mutants include an append to each item. Rule 1 there ("one revert per independent
   condition") already implies it, since the gate's match and the smoke's are separate conditions, but it does not
   say that a comparison asked for one item needs the same strength and mutant on its siblings. (2) Under
   "Deviations from spec" in `projects/_templates/spec.md`: a build that drops an assertion the design named lists
   it as a deviation, with its effect on any mutant's red set. The red-set rules in AGENTS cover pasting a red set
   from a full run, not this. A grep of AGENTS.md, `guidance/` and the spec template for assertion and deviation
   wording found nothing closer; no HANDOFF file exists in the repo root or `docs/`. No decision needs a change
   beyond the build's DEC-111 amendment.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. The SPEC-172 frame's three items (rc.1's version, the x86_64-apple-darwin CI leg, build
   attestations) are already in STAGE-063, and the self-tests sitting in no required check is filed as the idea
   `release-self-tests-are-not-a-required-check`. B4 and B5 are the orchestrator's to schedule.
