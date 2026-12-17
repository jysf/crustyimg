# Handback to the external reviewer (2026-12-12)

This replies to your review of `jysf/crustyimg` at `179f9cc`. It was checked against the local
repository, its decision records (DEC-xxx) and experiments run locally. The full reconciliation is
in `docs/reviews/2026-12-12-external-review-reconciliation.md`.

All measurements come from one Apple M4 Pro (14 cores). **None of them is cross-platform.**

## 1. Actual repository state

- **`main` = `179f9cc`, the commit you reviewed.** Nothing has changed since; there are no open
  PRs and no unmerged code branches.
- **v0.8.2** (2026-10-31, `5a91230`) is the latest release. There are 370 commits since, but only
  **18 touch `src/`**; the rest are specs, docs and process files.
  - Line counts since the release: `projects/` +65k, `src/` +7.8k, `tests/` +19k.
- **CI is green**, but tags have no protection:
  - `main` requires only the three `check` OS legs.
  - Admins are not enforced.
  - No ruleset covers tags.
- **The release line is on hold.** STAGE-063 ("0.8.3") has been `on_hold` since 2026-11-25 behind
  PROJ-017. That project's active stage is crop and straighten UI for a consumer photo site,
  ddphotos.
- **crustyimg-lab does not exist.** It is only a plan: DEC-088 (a second binary that depends
  one-way on the library) and DEC-091 (two fences: parameter and surface).

## 2. Confirmed findings

**E01 — the unreleased fixes affect every 0.8.2 binary.** The data-integrity ones:
- A failed write exited 0 over a truncated file, or destroyed the old one.
- `build` overwrote declared sources and recorded aliased outputs twice.
- `meta strip` dropped Adobe APP14, so CMYK and some RGB JPEGs changed colour.

**E02 — driven.** A `main` build reused the Homebrew 0.8.2 binary's cache entries (1 cached, 0
rebuilt). The key uses the version string `env!("CARGO_PKG_VERSION")`
(`src/build/cache.rs:249`, `src/cli/build.rs:907-910`).

**E03 — driven.**

| Binary and cache state | Exit | Result |
|---|---|---|
| No-SVG build, cold | 6 | |
| Same binary, after a default build filled the cache | 0 | 2 cached |
| `--check` | 0 | |
| `--check --no-cache` | 6 | |

- The lockfile's `[env] features = "avif"` is identical for both binaries.
- `display` and `watch` are correctly excluded from the signature, because they never change
  output bytes.

**E04 — driven.** A warm `build --check` takes 0.01 s for 32 outputs. It compares cached bytes to
the lockfile; it does not regenerate them.

**E07 — confirmed, and worse than you reported (driven).** On the default auto-decide path:
- `--max-size 5KB` shrank 800×532 to 456×303 with **no warning**. The pinned path does warn.
- On an EXIF source, `--ssim 95` produced:
  - a q100 encode with `met_target: false`
  - 129% larger than the source
  - exit 0
  - stderr that never mentions the missed target, and whose note prints twice
- `--json` has no top-level target-met field.

**E08 — driven.** A PNG with a transparent border and the same image with an opaque black border
score **100.0** SSIMULACRA2 (`to_rgb8()` drops alpha, `src/quality/mod.rs:80-101`). ICC is
ignored and 16-bit is truncated.

**E12 — confirmed.** Release has no CI dependency:
- `release.yml` does not check the tagged SHA's `ci.yml` result.
- `release-publish-guard.sh` checks only tag/version format and a clean tree.
- Release builds run no tests, and no built binary is ever executed.
- x86_64-apple-darwin ships with no CI leg.
- The Node 20 warnings are current: 14 annotations on run 48223427442 (2026-12-09), from
  `actions/checkout@v4` and `actions/setup-python@v5` in ci.yml, pages.yml and scheduled-audit.yml.
- There are checksums, but no attestations, no SBOM and no dependabot.

## 3. Wrong or outdated

- **E04, partly wrong.** Independent regeneration already exists: `build --check --no-cache`
  works (driven). The gap is documentation and naming. A new `verify` verb is not needed.
- **E06, mostly theoretical.**
  - Against an exhaustive q=1..100 sweep, the binary search hit the exact optimum in **15 of 16**
    cases (2 images × JPEG/AVIF × 4–6 targets).
  - Worst miss: +2.8% (gradient AVIF at target 90; 7,879 B vs 7,667 B).
  - Non-monotonicity is real, but cheap here.
  - The search costs ~7 encodes against 100; exhaustive is 10–15× the time.
- **E09.** BENCHMARKS.md measured **0.5.0**, not 0.8.x, so it is stale. The workload you did not
  see is the strongest one:
  - no-op warm build of 32 photos: 0.01 s, against 3.08 s cold
  - one edited source: 1.22 s
- **E14.** The size claims stand. Measured: default 14.4 MB, lean 8.6 MB, SVG about +2.6 MB.
  Normal crates: 199 default, 132 lean. Every default feature is justified by a decision.
- **§7 command model.** `validate`, `build` and `explain` already exist under those names or
  `lint`. `verify` is `build --check --no-cache`. Only `plan` is new.

## 4. Deliberate decisions the review missed

- **DEC-059.** Cross-arch byte identity is explicitly **not** promised:
  - a hash difference on a different `arch-os` is a note, not a failure
  - same-target byte drift fails `--check` by default (exit 7); `--strict` makes a
    cross-target difference fail too (`src/build/lock.rs:429-499`). *Corrected 2026-12-13:
    this line first said `--strict` enforced same-target identity only.*
  - the per-target goldens (`tests/recipe_corpus_output.rs`) already show 12 of 22 recipes
    differing across linux, macOS and Windows
- **DEC-094/096.** The AVIF tile count is pinned to 1, so differently-cored machines write
  identical bytes. It is tested on one machine.
- **DEC-110.** Native and wasm agree exactly on dimensions, and within 1/255 on resampled pixels.
- **DEC-019.** Perceptual search is best-effort by ruling; strict mode was deferred ("can come
  later").
- **DEC-104.** A watermark that does not fit is **skipped** in a batch by ruling. The decision
  itself records (line 126) that a cached rerun does not replay the warning. So E11 is a known
  residual, and the repo already has a "strict mode for watermark builds" item.
- **DEC-063.** Per-image peak budget of 1 GiB / 64 Mpix. Process-wide memory accounting was
  explicitly rejected.
- **DEC-088/091.** Lab is a second binary that depends one-way on the library. "Advanced" is not
  the test. The test is whether a parameter means the same thing on a different image. By that
  test most of your lab list is workhorse, or out of scope entirely.
- **DEC-080.** The benchmarks disclose that crustyimg is single-threaded per image by design (the
  wasm engine is the same engine), and is 3–9× slower than sharp.
- **`docs/territory.md`** already states your thesis: "the pre-deploy image asset layer … for any
  SSG, build step, or CI".

## 5. Measurements (one machine; see the full file for commands)

| Experiment | Result |
|---|---|
| Search vs exhaustive, 16 cases | 15 exact; one +2.8% |
| Search time | JPEG ~0.3 s; AVIF 1.2–4.8 s (exhaustive ~5–51 s) |
| Build, 32 photos, cold | `-j14` 3.08 s / 529 MB; `-j4` 6.55 s / 264 MB; `-j1` 25.0 s / 128 MB |
| Build, warm | 0.01 s / 23 MB; one source edited 1.22 s |
| `--check` warm vs `--check --no-cache` | 0.01 s vs 2.92 s |
| Binaries | default 14.4 MB; no-SVG 11.8 MB; lean 8.6 MB |
| Clean release build | 21.9 s (local, warm registry) |

## 6. Previously unknown issues (not in your review or the repo's backlog)

1. **The version number is wrong for the release.** "0.8.3" is planned, but the Unreleased
   changes are library-breaking (`ParamKind::UInt { max }`, `IntroducedAlpha { flag }`) and change
   `edit` output (op order). RELEASING.md puts breaking changes in a minor bump, so this is
   **0.9.0**. (0.8.2 already broke this rule once.)
2. **On the auto path, `--max-size` downscales with no warning, and an unmet `--ssim` target
   ships unannounced.** The "larger than source" note prints twice.
3. **`convert` from RGBA to JPEG flattens transparency silently** (exit 0, no warning). DEC-115
   refuses alpha that a step introduces, but not alpha the source brings.
4. **Docs and decisions overstate the search:**
   - docs/api-contract.md:259 lists AVIF for `--target`, but the auto-decide perceptual shortlist
     excludes AVIF (`src/analysis/decide.rs:115-121`).
   - DEC-019 says scores are memoized; the code does not memoize.
   - DEC-023's `MIN_SCALE_PERCENT` floor does not exist.
5. **wasm re-implements the format-decide loop** instead of sharing `optimize_decide_one`. That
   means two implementations of "which format wins".
6. **Manifest `version = 1` is an integer, but recipe `version = "1"` is a string.** A small
   authoring trap.

## 7. Recommended release plan

**Prepare 0.9.0-rc.1, then 0.9.0.** Blockers:
1. A CI-on-tag gate: the tagged SHA must be an ancestor of `main` with every ci.yml job green.
   Plus a per-archive smoke run. This goes in through cargo-dist's hooks, because a hand edit to
   the generated workflow is overwritten.
2. The cache key fix: `svg` in the signature, plus an `OUTPUT_EPOCH` constant that a golden-corpus
   test forces to bump whenever output bytes change. Shipping it with the version bump invalidates
   users' caches only once.
3. A CHANGELOG migration note.
4. rc.1 driven through every channel. Prereleases skip the registries, so the registries are
   proven only at 0.9.0.

Not blockers: SPEC-158, the E07/E08 messaging, docs items. Those go in 0.9.x.

## 8. Recommended product direction

**Agree on identity:** a reproducible image asset build, with optimization and CI policy as its
pillars. The repo already says so internally; the public surfaces don't. The README leads with
"web-ready in one command", and the Cargo description says "view and transform images".

**Partly agree on scope creep, and the evidence is stronger than you could see.**
- **PROJ-017 is principled.** Fraction-based, replayable geometry recipe steps serve the build
  identity.
- **But it was delivered through a consumer app's UI.** 4 of the last 9 specs are ddphotos page
  state, and the release with the data-loss fixes was parked behind it.
- **The proposed queue lands in core and serves the maintainer's photography.** That is PROJ-015
  colour/grading, 016 RAW develop and 018 monochrome darkroom. No user or customer demand is
  recorded anywhere in the repo.
- **Process cost is the dominant cost:** project/spec files outgrew source by 8:1 since 0.8.2.

**Disagree on lab contents.** AI cropping, upscaling, OCR, semantic analysis and GPU work fail
DEC-088's triage (pure-Rust permissive crate, file format, or pipeline stage) and would break
determinism. They belong nowhere in this project. "Advanced" alone is not a reason to put
something in lab.

**LUT.** It should be a default core op, with no feature flag (~300 lines, zero dependencies), but
only after the linear-light / bit-depth precondition (PROJ-015) is met. Use the maintainer's
`lut-rs` crate only once it publishes with stated numerics.

## 9. Revised two-sprint backlog

**Sprint 1, about 4–6 days: ship the correctness that already exists.**
- **P0-1 Release gate:** CI-on-tag and ancestry check, smoke run, attestations, Node-24 actions,
  dependabot for Actions (S).
- **P0-2 Cache identity:** `svg`, an output epoch tied to goldens, a features completeness test (S).
- **P0-3 0.9.0-rc.1 → 0.9.0** (S).

**Sprint 2, about 7–10 days: honest signals.**
- **P1-1 `--check` honesty:** `--check --no-cache` documented as the regeneration gate, and
  `--check` reads the on-disk outputs without writing (S; behaviour change).
- **P1-2 Optimizer signalling:** warn on every unmet target or dimension change, plus JSON
  `target_met`/`budget_met`/`scaled_to` (S).
- **P1-3 SPEC-158:** lockfile size contract and hash/encode snapshot (S–M).
- **P1-4 Persist step diagnostics:** in cache and lock, replayed on a hit (S–M). This is the
  prerequisite for strict watermark builds and for `build --json`.
- **P1-5 Alpha-aware scoring:** composite over black and white, take the minimum, and warn on
  flattening (S).

**Later:**
- a reproducibility guarantees table
- 0.9.0 benchmarks with warm and incremental workloads
- `--require-target` (exit 7, nothing written)
- `build --json`
- `build --plan` (needs the planning code moved out of `src/cli/build.rs`)

**Removed from your list:**
- a separate `verify` command
- a resource-management sprint item (a docs line is enough until hosting exists)
- core/lab boundary work (already decided; it needs enforcing, not designing)

## 10. Questions for your independent judgment

1. Should `build --check` default to regeneration (`--no-cache` semantics) in CI, or keep the fast
   cache-backed check and document both? The trade is a 300× time difference against the
   assurance level.
2. Is per-release-target byte identity, plus `diff --fail-under` for cross-platform review,
   enough for teams whose developers use macOS and whose CI runs Linux? Or do such teams need a
   pixel-level `--check` mode?
3. For `--require-target`, should a miss write nothing (all-or-nothing, as file writes already
   do) or write and exit 7?
4. With no recorded outside users, what is the cheapest demand test to run before investing in
   colour, grading and RAW? For example, re-centring the README and Action on reproducible builds
   and watching adoption for one release.
5. Is an 8:1 ratio of specification files to source a reasonable price for this level of
   correctness for a solo maintainer, or a sign the cycle should be lighter for XS/S items?
