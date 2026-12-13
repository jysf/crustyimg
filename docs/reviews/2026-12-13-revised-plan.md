# Revised plan after the external review, 2026-12-13

This follows `2026-12-12-external-review-reconciliation.md` and the reviewer's reply. It is a
proposal: nothing is released, re-prioritized or changed in code until the maintainer approves
it. Costs are from spec frontmatter (SPEC-141..162). Those sums may double-count per-cycle and
total fields, so treat them as upper bounds.

## Two facts checked for this plan

**`--strict` (correction).** Behaviour per `src/build/lock.rs:429-499`, `tests/build_lock.rs:301,340`,
and driven here:

| Lockfile written on | Checked on | Default `--check` | `--check --strict` |
|---|---|---|---|
| this target | this target | a byte difference fails (exit 7) | fails (exit 7) |
| another target | this target | a byte difference is a note (exit 0) | fails (exit 7) |

So the default already enforces same-target identity. `--strict` adds cross-target identity,
which 12 of 22 corpus recipes cannot meet. The handback said `--strict` enforced same-target
identity only; that is corrected in both 2026-12-12 files.

**What this means:** a lockfile committed from a Mac gives Linux CI input-consistency assurance
only, not byte assurance.

**Clean CI works.** A tree with only sources, recipe, manifest and lockfile (no outputs, no
`.crustyimg/`) passes `build --check`: a cold rebuild, 32 outputs, 2.9 s, exit 0.

**New defect found while checking.** Every lock record's `source` is an absolute path with a
doubled slash, for example `source = "//Users/<name>/proj/src/p1.png"`. This happens in 0.8.2 and
on `main`, so it is not a regression. Consequences:
- A committed lockfile carries the committer's home path.
- A `build` on any other machine rewrites every record.

`--check` ignores the field, so it causes no false drift. The reference repo
(`crustyimg-example`) commits no lockfile, so nothing has been published, and the clean-CI path
has never been exercised by a real integration.

## 1. Release sequence

1. **Switch the active project:** PROJ-017 → `on_hold`; PROJ-011 and STAGE-063 → `active`.
   `just status` shows only the highest-numbered active project, so PROJ-017 must be on hold for
   PROJ-011 to show. This is a docs-only commit.
   - STAGE-063's scope narrows to "the release line + its blockers"; its other items stay listed
     and unscheduled.
   - It needs nothing from PROJ-017. STAGE-063 already excludes `src/operation/`, `src/recipe/`
     and PROJ-017's paths, and `main` is a clean point (SPEC-169 shipped; SPEC-170 is a frame
     prompt only).
2. **B1 + B2** (release gate), **B3** (cache identity): two PRs.
3. **B4:** version 0.9.0, CHANGELOG `[0.9.0]` with a migration note.
4. **`v0.9.0-rc.1`**, driven through the pipeline. Prereleases skip the registries.
5. **`v0.9.0`**, with every channel checked. Then 0.9.x carries Sprint 2.

## 2. Blockers and acceptance

| # | Blocker | Acceptance |
|---|---|---|
| B1 | **Release runs only on a verified revision.** `release.yml`'s plan step, added through cargo-dist's supported hooks so `dist generate` keeps it. | Publishing requires both: the tagged commit is an ancestor of `origin/main`, and every `ci.yml` job on that SHA succeeded (all legs, not only the three that branch protection requires). Negative control: a throwaway prerelease tag on a commit without green CI publishes nothing, and its GitHub Release is deleted afterwards. |
| B2 | **Packaged artifact smoke test.** | Each of the four archives is unpacked on a runner of its own OS and arch and runs `crustyimg --version` (must equal the tag) plus one `convert` of a committed fixture, whose decoded output is checked. x86_64-apple-darwin: an Intel macOS runner if one is offered; otherwise `arch -x86_64` on arm64, labelled the weaker check. |
| B3 | **Cache identity.** `svg` joins `feature_signature()`. An explicit `OUTPUT_EPOCH` joins the key and the lockfile `[env]`. | The D1 reproduction gives exit 6 cold **and** warm for a no-SVG build. A test fails when a `Cargo.toml` feature is in neither the signature nor the byte-neutral list (`display`, `watch`). A test fails when the golden corpus hash changes without an epoch bump. `OUTPUT_EPOCH` is also a stated review duty: AGENTS.md says any change that can move output bytes bumps it, whether or not a golden catches it. |
| B4 | **Version and notes.** | `Cargo.toml` 0.9.0. CHANGELOG `[0.9.0]` with a migration section: the `edit` op order, `-y` and `--save-recipe`, the two library API changes, and a one-time cache invalidation. Release notes define the three verification guarantees (below). |
| B5 | **rc.1, then 0.9.0, on every channel.** | rc.1: the GitHub prerelease, B1 and B2 green. 0.9.0: crates.io, GitHub Release, Homebrew tap, npm and jysf.org each installed and run `--version`. SPEC-144 AC-18 closed. |

**Not blockers. They ride along only if ready, and never hold the release:**
- attestations, SBOM, dependabot
- Node-24 action bumps (warnings only; GitHub already forces Node 24)
- SPEC-158
- the lock `source` path defect
- the optimizer and transparency fixes

**The three guarantees, as release notes will state them:**
- **Input consistency:** the inputs, recipe, version and features are unchanged, so every key
  matches. Any `--check` gives this, in any cache state and on any target.
- **Existing-output verification:** the files on disk match the lockfile. **Not available
  today**: `--check` never reads outputs on disk (filed in STAGE-063). Sprint 2.
- **Independent regeneration:** a fresh encode matches the lockfile. `--check --no-cache`. On the
  target that wrote the lockfile this is byte identity; elsewhere it gives a note, or a failure
  with `--strict`.

The fast cache-backed `--check` stays the default, and nothing detects CI to change behaviour.
For byte assurance, CI must check a lockfile written on CI's own target. Docs show a CI job that
regenerates the lockfile on that target and fails on a diff.

## 3. Ordering

1. **Now:** STAGE-063 release line (B1–B5).
2. **Then:** Sprint 2 (below), in STAGE-063 or PROJ-013. No new stage or project.
3. **Then resume PROJ-017.** STAGE-059 straighten is engine work. Before it resumes, decide
   whether STAGE-060's page-state work moves to the ddphotos repository (a maintainer ruling).
4. **PROJ-015/016/018 and PROJ-012** wait for the adoption experiment's result (§7) and the
   promotion criteria. LUT goes through `lut-rs` once that crate publishes with stated numerics;
   until then it is not scheduled.

## 4. Pause or defer

- **Pause:** PROJ-017 (STAGE-059, STAGE-060 / SPEC-170) until 0.9.0 ships.
- **Defer:**
  - `verify` verb, pixel-level check mode, process-wide memory management
  - `build --plan`, `build --json`, `--require-target`
  - native/wasm decide sharing: an investigation note only, done when decide logic next changes
  - attestations, SBOM
  - all proposed projects
- **Labelling, not a project:** each brief gets one line saying whom it serves (crustyimg users,
  Onyx and other apps, or a reusable library). That separates the commercial case from shared
  technology investment without new hierarchy.

## 5. Two-sprint estimate

| Sprint | Items | Size | Agent cost | Human time | Elapsed |
|---|---|---|---|---|---|
| 1: release | B1+B2 (one spec), B3, B4, rc.1 and 0.9.0 | 2 S + release | $100–200 | ~3–4 h: 2 PR reviews, 1 ruling, channel checks | 5–7 working days |
| 2: honest signals | optimizer signalling (auto-path warnings, deduplicated note, JSON `target_met`/`budget_met`/`scaled_to`); transparency warnings + alpha-aware scoring; on-disk output verification + the three-guarantee docs; lock `source` path; SPEC-158 | 4 S + 1 S–M | $200–400 | ~4–6 h: 5 PR reviews, 1–2 rulings | 8–10 working days |

- Persisting step diagnostics in cache and lock (E11) is S–M. It slips to a third sprint unless
  Sprint 2 runs light.
- If the process experiment (§6) halves S costs, Sprint 2 absorbs it.

## 6. Lightweight process experiment

- **Light cycle, for XS and S only:**
  1. One brief, with its acceptance list and a named negative control.
  2. One build session that writes the tests and drives the negative control.
  3. One independent verify pass in a fresh session.
  4. A PR.

  It drops the separate frame, design, punch-list and ship-reflection files. Decisions are still
  written when a ruling is made.
- **Sample:** the four Sprint 2 S items. Two run light, two run the full cycle, assigned
  alternately by order. n = 4 is anecdotal; treat the result as a signal, not proof.
- **Measure per item:**
  - agent cost (session `estimated_usd`)
  - elapsed time from start to merge
  - human interventions (messages and rulings)
  - verify findings
  - rework rounds
  - defects found in that change within 14 days of merge
- **Decision rule:** adopt light for XS/S if its cost is ≤ 60% of full, and no light item has a
  defect that full verify would have caught. Otherwise keep full.

## 7. Adoption experiment (30 days, starting at 0.9.0)

- **Reference repository:** `crustyimg-example`, with a committed lockfile (after the `source`
  fix), a CI job running `build --check` and a regeneration job, and the README re-centred on
  reproducible image builds.
- **Two maintainer integrations:**
  - the Eleventy blog
  - the ddphotos site build, with outputs built by crustyimg in CI, not only the edit page
- **Benchmarks:** 0.9.0 single image, cold batch and warm/incremental, on a public corpus.
- **Recruitment:** five independent developers, using PROJ-019's existing launch material. Ask
  each to integrate into a real site and report back.
- **Measures:**
  - crates.io, npm and GitHub Release downloads
  - public `uses: jysf/setup-crustyimg` / `crustyimg-action` references
  - issues from non-maintainers
  - how many of the five still run it in CI after two weeks
- **Decision at day 30:**
  - **Success:** ≥ 2 of 5 still running it, or ≥ 3 external issues or PRs. Then keep "asset
    build" as the identity and schedule from external demand.
  - **Otherwise:** treat crustyimg as reusable technology for the maintainer's own apps (Onyx,
    ddphotos) and stop investing in public-product polish.

## 8. Remaining disagreements and refinements

- **Per-target guarantee needs a workflow.** "Per-target byte identity" is right, but a single
  committed lockfile serves one target. Teams that develop on Macs and run CI on Linux get only
  input consistency unless CI regenerates the lockfile on its own target. That should be
  documented, not built around (no per-target lockfiles yet).
- **The epoch is a convention.** I agree it is an explicit responsibility. A golden test catches
  most byte changes, but only the review rule can catch the rest.
- **Node-24 bumps are not optional in the long run.** I agree they are not blockers, but they
  cost minutes; do them in the same PR as B1.
- **No other disagreements.** The reviewer's answers to the five questions are adopted as given.
  For a required-target miss, "documented policy failure" means exit 7, the existing gate code,
  with the destination untouched.

## 9. Totals

- **Agent cost:** about $300–600 across both sprints (upper-bound basis).
- **Human time:** about 7–10 hours, mostly PR review and release-channel checks, plus the
  adoption outreach, which is the maintainer's own time and not estimated here.
