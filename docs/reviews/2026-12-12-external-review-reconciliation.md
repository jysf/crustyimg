# External review reconciliation, 2026-12-12

An outside review (ChatGPT, 2026-12-12) of the public repository at `179f9cc` made fourteen
engineering findings (E01 to E14), a product thesis, a core/lab split and a two-sprint backlog.
This file checks each claim against this repository, its decisions and local experiments, and
recommends what to do next. **Nothing here is committed work.** No code, issue, release or
priority was changed. The companion file for the reviewer is
`docs/reviews/2026-12-12-handback-for-external-reviewer.md`.

Every number below was produced in this session unless it says it was read from a document.
Experiments ran on one machine (Apple M4 Pro, 14 cores, macOS 26 / Darwin 25.6). **No result here
is a cross-platform measurement.**

---

## A. Executive verdict

**Readiness.** The code on `main` is in better shape than the latest release. Three data-integrity
fixes (failed writes destroying files, `build` overwriting its own sources, `meta strip` changing
JPEG colours) have been merged since 2026-11-23 and are still unreleased. 0.8.2 users have the
bugs. The release line that would ship them (STAGE-063) has been `on_hold` since 2026-11-25
because PROJ-017 (geometry steps for the ddphotos edit page) is the one active project.

**Most important findings.**
1. **Release, not code, is the biggest risk.** Data-loss fixes have sat on `main` for 19 days.
   The planned version number (0.8.3) is wrong under RELEASING.md: Unreleased has a
   `### Breaking` section and an output-changing behaviour change (`edit` flag order).
2. **The release pipeline does not require the tagged commit to have passed CI** (E12). Release
   builds run no tests and no smoke test. One shipped target (x86_64-apple-darwin) has no CI leg.
3. **Two cache-identity gaps, both driven here** (E02, E03). A `main` build serves the 0.8.2
   release's cache entries. A no-SVG build fails on an SVG cold (exit 6), then succeeds warm
   (exit 0) and passes `--check` from the same cache.
4. **`build --check` on a warm cache checks the cache against the lockfile; it does not rebuild**
   (E04). `--check --no-cache` is the real regeneration check. It already works, but the docs
   never present it that way.
5. **The optimizer's best-effort contract leaks on the auto path** (E07, new). One run shrank an
   image from 800×532 to 456×303 to fit `--max-size` with no warning. Another wrote a q100 encode
   that missed its `--ssim` target, 129% larger than the source, exit 0, and the message never
   mentions the target.

**What the external review got right.** Most of its engineering findings are real. Its product
thesis matches the repo's own `docs/territory.md` almost word for word. Its concern that the
product is widening faster than its guarantees is supported by evidence it could not see (§G).

**What it got wrong or missed.** It credits no deliberate decisions: DEC-059 (no cross-arch
byte-identity promise), DEC-104 (watermark skips by ruling), DEC-019 (best-effort by ruling),
DEC-088/091 (the lab fence), DEC-063 (process-wide memory accounting rejected). Its search
concern (E06) is mostly theoretical: 15 of 16 measured cases hit the exhaustive optimum exactly.
`--check --no-cache` already exists, so a new `verify` verb is not needed.

**Highest-priority recommendation.** Un-hold the release line and cut **0.9.0** (not 0.8.3) via a
release candidate. Do it after one small hardening pass: a CI-on-tag gate, a binary smoke test,
and the two cache-identity fixes. Everything else waits until 0.9.0 is out.

**Should direction change?** Partly. The engine direction is sound. The **sequencing** should
change: correctness and release work has been parked behind a consumer integration (ddphotos).
Five proposed projects (PROJ-012/013/015/016/018) are driven by the maintainer's own photography,
with no recorded outside demand. See §G and §J.

---

## B. Repository baseline

| Item | Value |
|---|---|
| Local HEAD | `179f9cc` (this worktree, clean) |
| Remote `origin/main` | `179f9cc`: **identical to the reviewed commit; nothing changed since the review** |
| Latest release | `v0.8.2` → `5a91230`, 2026-10-31; all four binaries + checksums on the GitHub Release |
| Commits since v0.8.2 | 370 (`git rev-list --count`, rtk bypassed) |
| …touching `src/` | **18** (squash-merged PRs); the last on 2026-11-28 (SPEC-165) |
| Churn since v0.8.2 | `src/` +7,824/−627 · `tests/` +19,004 · `projects/` **+65,214** · `decisions/` +1,549 · `docs/` +1,957 |
| Open PRs | none |
| CI on `main` | green; last full code run 48223427442 (2026-12-09, 12 min); later runs docs-only |
| Branch protection | `main` requires 3 checks (`check` on ubuntu/macos/windows), strict; **admins not enforced**; no tag ruleset |
| Active project | PROJ-017 (geometry as recipe steps), STAGE-060 (ddphotos edit page) active, STAGE-059 (straighten) proposed |
| On hold | PROJ-011 with STAGE-054 (7 open) and STAGE-063 (the release line, ~14 open, mostly S) |
| Proposed | PROJ-012, 013, 015, 016, 018, 019 |
| Relevant remote branches | none with unmerged code; `docs/lab-plan-and-lint-gate` is the only lab artefact |
| crustyimg-lab | **does not exist** as a repo or checkout; plan only (`docs/lab-plan-2026-08.md`, DEC-088, DEC-091) |
| Sibling crates (local) | `lut-rs` 0.0.0 (unpublished), `diamond-exif`/`exif-core` 0.2.0-alpha.2, `irradiance` 0.3.1; crustyimg depends on none |

---

## C. External finding reconciliation

| ID | Classification | Severity | Evidence | Recommended action | Effort |
|---|---|---|---|---|---|
| E01 | PARTIALLY CONFIRMED (fixes exist, release missing) | **High** | CHANGELOG `[Unreleased]`; SPEC-155/156/157 merged 11-23..11-25; STAGE-063 `on_hold` | Cut **0.9.0** via `-rc.1`; see §H | S |
| E02 | CONFIRMED (driven) | Medium | `src/build/cache.rs:249-251`, `src/cli/build.rs:907-910`; D2 | Output-epoch constant tied to the golden corpus | S |
| E03 | CONFIRMED (driven) | Low–Med | `src/build/cache.rs:217-230` omits `svg`; D1 | Add `svg`; completeness test over `[features]` | XS |
| E04 | CONFIRMED (driven); partly a docs gap | Medium | D1/D3: warm `--check` = 0.01 s; `docs/cli-reference.md:478` | Document `--check --no-cache` as regeneration; make `--check` read the tree | S |
| E05 | PARTIALLY CONFIRMED; mostly INTENTIONAL (DEC-059) | Medium | DEC-059, DEC-096, DEC-110; per-target goldens differ for 12/22 recipes | Publish a guarantees table; add/declare x86_64-apple-darwin | S |
| E06 | PARTIALLY CONFIRMED | Low | D4: 15/16 exact, worst miss +2.8%; `src/quality/mod.rs:176,182,192-260` | Soften "smallest" in docs; optional ±1 neighbour probe | XS–S |
| E07 | CONFIRMED, **worse than reported** (driven) | **Med–High** | D5: silent downscale; unmet target shipped 129% larger, exit 0 | Always warn; top-level JSON flags; then `--require-target` | S + S–M |
| E08 | CONFIRMED (driven) | Medium | D6: transparent vs opaque border scores 100.0; `src/quality/mod.rs:80-101` | Alpha-aware scoring; warn on alpha flattening and non-sRGB ICC | S |
| E09 | PARTIALLY CONFIRMED (stale benchmarks) | Low | BENCHMARKS.md at **0.5.0**; D7: warm build 3.08 s → 0.01 s | Re-run on 0.9.0 with 3 workloads; lead with incremental | S |
| E10 | PARTIALLY CONFIRMED; process-wide cap INTENTIONALLY rejected (DEC-063) | Low (local) / High (hosted) | D7: RSS 128 → 264 → 529 MB at `-j` 1/4/14 | Document; a pixel-budget admission gate only if hosting happens | XS doc / M gate |
| E11 | INTENTIONAL TRADE-OFF (DEC-104:126), gap confirmed | Medium | DEC-104 §"cached re-run"; STAGE-063 "strict mode for watermark builds" | Persist step diagnostics in cache + lock; replay on hit | S–M |
| E12 | CONFIRMED | **High** | `release.yml` has no CI dependency; no smoke test; Node 20 annotations ×14 on run 48223427442 | Gate on CI of the tagged SHA; smoke-run each binary; bump actions | S |
| E13 | PARTIALLY CONFIRMED | Low | `src/cli/build.rs` ~1,690 impl lines; `optimize.rs` ~2,044; wasm re-implements decide | Extract `build` planning and the decide loop into the library only when a feature needs them | M (deferred) |
| E14 | CONFIRMED as measured; no action | Low | D8: 14.4 / 8.6 MB; 199 / 132 crates | Keep defaults; revisit `display` only if the identity becomes "build tool first" | — |

### E01 — Release readiness

- **What affects 0.8.2 users:** every `### Fixed` item. Data integrity:
  - **Failed write:** a short or empty output with exit 0, or an old file destroyed (SPEC-155, DEC-116).
  - **`build` overwrite:** it overwrote a declared source or recipe and double-recorded aliased outputs (SPEC-157, DEC-117).
  - **`meta strip` colour:** it changed Adobe CMYK/RGB JPEG colours (SPEC-156).

  Non-integrity: `build --watch` looping, non-ASCII colour panics.
- **Where they are fixed:** all on `main`, none on a branch. Nothing is local-only.
- **Release plan:** STAGE-063 ("honest output and the 0.8.3 release") holds the fixes. It was
  paused when PROJ-011 went `on_hold` (brief, line 135). The 2026-11-10 review recommended
  holding the release for SPEC-154..157; all four have shipped. SPEC-158 (P2: lockfile size
  contract, hash/encode snapshot) is still open.
- **Compatibility:** the library breaks (`ParamKind::UInt { max }`, `IntroducedAlpha { flag }`).
  The CLI changes include `edit` op order changing output, `-y` into unwritable directories, and
  `--save-recipe` needing `-y`. Under RELEASING.md:10-12 ("minor bumps may carry breaking
  changes") this is **0.9.0, not 0.8.3**. A downstream `crustyimg = "0.8"` would pull a
  library-breaking 0.8.3 on `cargo update`.
  - Honest counterpoint: 0.8.2 also shipped a `### Breaking` section, so the repo has done this
    before. It is still the wrong precedent.
- **Cadence:** 0.8.0, 0.8.1 and 0.8.2 shipped in four days (Oct 28–31). Nothing has shipped in
  the six weeks since. Feature work, not readiness, holds the release.

### E02 — Cache compatibility identity

`compute_key` takes `env!("CARGO_PKG_VERSION")` (`src/build/cache.rs:249-251`, called from
`src/cli/build.rs:907-910`). `main` still says `0.8.2`, so **every commit since the release shares
the release's key space**.

- **Driven (D2):** a `main` build reused the Homebrew 0.8.2 binary's cache entry ("1 cached, 0
  rebuilt") and `--check` passed.
- **Why it was harmless here:** SPEC-141's guard keeps existing recipe outputs byte-stable.
- **When it is not harmless:**
  - Any behaviour-changing commit between version bumps.
  - A `cargo install` without `--locked`. DEC-079's caret pins let codec crates float under the
    same version string. This one is inferred, not driven.
- **Exposure:** people building from source or `main` (the maintainer, CI of downstream sites
  pinned to a git rev). Released binaries are fine, because each release changes the version.

**Smallest adequate fix.** Add an explicit `OUTPUT_EPOCH: u32` to the key. A test hashes the
committed per-target golden files (`tests/fixtures/recipe_corpus/*.output`) and asserts the hash
equals a recorded constant. So any PR that changes a golden must also bump the epoch, or CI fails.
This invalidates caches exactly when output bytes change, never for docs or infra commits.

Rejected options:
- **Git revision:** invalidates on every docs commit.
- **Full dependency fingerprint:** a build script cannot see the resolved graph of an unlocked
  install.
- **Encoder-config fingerprint:** already covered by the epoch.

Also tell `cargo install` users to pass `--locked` (Homebrew and cargo-dist binaries already are).

### E03 — Feature signature completeness

`feature_signature()` lists `avif`, `heic` and `webp-lossy` but not `svg`. **Driven (D1):**

| Run | Exit | Result |
|---|---|---|
| Cold no-SVG build | 6 | the SVG failed |
| Cold default build | 0 | |
| Warm no-SVG build, same tree | 0 | "2 cached", the SVG output materialized |
| No-SVG `build --check` | 0 | |
| No-SVG `build --check --no-cache` | 6 | |

- **Consequence:** one declared build gets a different outcome depending on cache state, and the
  lockfile's `[env] features = "avif"` cannot tell the two binaries apart.
- **The bytes are not wrong:** the SVG build rendered them. The failure is capability and outcome
  divergence, not stale pixels.
- **Other features:** `display` and `watch` are byte-neutral and correctly excluded.
- **Where it belongs:**
  - In the key: `svg`.
  - In the lockfile: the same signature, via `[env]`.
  - Capability validation already exists (exit 4 on a cold miss).
- **Regression coverage:**
  - A unit test asserting `svg` appears under `cfg(feature = "svg")`.
  - A test that parses `Cargo.toml [features]` and fails if a feature is in neither the signature
    nor an explicit byte-neutral list (`display`, `watch`). That closes the class, not just this
    instance.

### E04 — What `--check` verifies

| Property | Exists? | How |
|---|---|---|
| 1. Cache integrity | Yes | every hit re-verifies the entry's payload hash (`cache.rs:52-57`) |
| 2. Lockfile consistency | Yes | `build --check`, exit 7 on drift |
| 3. Independent regeneration | **Yes, undocumented as such** | `build --check --no-cache` (D1, D3: 32 outputs re-encoded, 2.9 s) |
| 4. Cross-platform byte identity | **No, by decision** | DEC-059. Same-target byte drift fails by default (exit 7); a cross-target difference is a note unless `--strict` makes it fail (`src/build/lock.rs:429-499`; `tests/build_lock.rs:301,340`). *Corrected 2026-12-13: this row first said `--strict` enforced same-target identity only.* |

`docs/cli-reference.md:478` says `--check` "re-runs the build". On a warm cache it re-runs only
the cache: D7's warm `--check` took 0.01 s. Two related gaps were already filed in STAGE-063:
`--check` rewrites outputs, and it never reads the files on disk.

**A dedicated `verify` verb is not justified.** The capability exists, and a new verb doubles the
surface. Instead:
1. Document `--check --no-cache` as the regeneration gate and use it in the GitHub Action's CI
   recipe.
2. Make `--check` hash the outputs on disk and stop writing them. This is the filed item; it is
   a behaviour change, so it needs a maintainer ruling.

### E05 — Cross-platform determinism

| Guarantee | Status | Source |
|---|---|---|
| Same binary, same machine, run to run | **Established** | DEC-059; D3's two `--check`s |
| Same binary across thread count / `-j` | **Established** (one machine) | DEC-094/096; `tests/avif_tile_pin.rs` |
| Same target, different core counts (AVIF) | **Established** after DEC-096 tile pin | DEC-096 |
| linux-x86_64 vs macos-aarch64 vs windows-x86_64, bytes | **Established NOT identical** for resize/watermark recipes | per-target goldens: 12/22 recipes differ |
| Lossless WebP bytes across the three CI targets | Established identical (goldens) | `tests/fixtures/recipe_corpus/` |
| Native vs wasm pixels | Within 1/255 on ≤1 pixel (K=1) | DEC-110 (measured on aarch64-darwin, x86_64 ubuntu) |
| **x86_64-apple-darwin** | **Unmeasured**: shipped, no CI leg, no golden | `dist-workspace.toml:15-20` vs `ci.yml` matrix |
| Different SIMD levels on one arch (AVX2 vs not) | **Inferred risk, untested** | `fast_image_resize` dispatches at runtime |
| Optional codec configs | Separated in `[env]` and the key, except `svg` (E03) | |

**Certification matrix.** Certify byte identity **per release target**, not across them.
- Keep the per-target goldens.
- Add x86_64-apple-darwin, or label it uncertified in docs.
- State the guarantees table above in user docs. Users comparing a Mac laptop against Linux CI
  get `--check` notes, not failures, which is the intended DEC-059 behaviour.
- Pixel-level review uses `diff --fail-under`.
- Do not chase cross-arch identity: it would mean replacing float resampling everywhere
  (DEC-110 :111).

### E06 — Search guarantees

The algorithm is a binary search over q ∈ 1..100 that assumes monotone score and bytes
(`src/quality/mod.rs:176-260`). It makes at most 7 probes; the cap of 8 is never reached. Several
claims overstate it:
- The code (`:182`) and README (`:9`, `:173`) say "smallest".
- DEC-019 says the search memoizes. It does not.
- docs/api-contract.md:259 lists AVIF for `--target`, but AVIF is not on the auto-decide
  perceptual shortlist (`src/analysis/decide.rs:115-121`). It is reachable only when pinned.

**Measured (D4)**, against an exhaustive 1..100 sweep, scored with `crustyimg diff`:

| Image | Codec | Targets | Search = exhaustive min? | Search time | Exhaustive time |
|---|---|---|---|---|---|
| forest photo 800×532 | JPEG | 50/60/70/80/90/95 | 6/6 exact (90/95: source kept, correct) | ~0.3 s | ~7 s |
| forest photo | AVIF | 50/70/80/90 | 4/4 exact | 3.8–4.8 s | ~51 s |
| gradient 512² | JPEG | 50/70/80/90 | 4/4 exact | 0.21 s | ~5 s |
| gradient 512² | AVIF | 50/70/80/90 | 3/4; **T=90: 7,879 B vs 7,667 B (+2.8%)** | 1.2–2.6 s | ~30 s |

- **Non-monotonicity is real:** the gradient AVIF score dropped by more than 0.5 on 12 quality
  increments, and bytes are not monotone either.
- **It rarely costs anything:** 15 of 16 cases hit the exhaustive optimum.

**Disposition.** Adjust the docs: "the lowest quality that clears the target, found by binary
search; near-smallest, not guaranteed smallest". Optionally, after the search, probe q−1 and q−2
(two more encodes, about +30% cost) and keep the smallest that passes.

Do not add exhaustive search: it is 10–15× the cost for under 3%. The corpus is small (two
images); widen it before deciding on the neighbour probe.

### E07 — Best-effort vs mandatory targets

Best effort is a ruling: DEC-019:70-73 says "never errors for 'unreachable target'", and its
:144-147 says "a strict mode can come later". The pinned path follows the ruling well: it warns
(`src/cli/optimize.rs:365-406`), and tests cover it (`tests/cli.rs:4524-4565`).

The **auto path does not**. Driven (D5):
- `optimize photo.jpg --max-size 5KB --out-dir od` → 456×303 output from an 800×532 source,
  exit 0, stderr only `jpeg → jpeg · 178583 → 4952 B (97% smaller)`. **The dimension change is
  silent.** The pinned run of the same budget prints `scaled to 456x303`.
- `optimize photo_rot.jpg --ssim 95` (a rotated EXIF source) → q100 encode, `met_target: false`,
  294,683 B against a 128,696 B source, exit 0. The note mentions only the size; **the missed
  target is never mentioned**, and the note prints **twice**.
- `--json` has per-candidate `met_target` but **no top-level target-met / budget-met field**, and
  it refuses the pinned path entirely (exit 2).
- `web`, `build` and the `apply` terminal step always use the fixed-quality mode, so they have no
  targets to miss. A recipe-level policy is moot until recipe `optimize` takes keys.

**Policy model.**
1. **Default stays best-effort.** That suits interactive users.
2. **Every path that misses a target or changes dimensions warns on stderr.** The warning is
   unconditional, like DEC-104's skip line.
3. **JSON gains `target_met`, `budget_met` and `scaled_to`.**
4. **Then `--require-target`:** a miss writes nothing for that input (DEC-116 all-or-nothing). A
   batch continues and exits **7**, the existing gate code used by `diff --fail-under` and
   `build --check`. `--quiet` does not hide the failure.

Steps 2 and 3 are S and fix real silent behaviour. Step 4 is S–M and should wait for a user who
asks.

### E08 — Colour and transparency in scoring

`to_ss_rgb` (`src/quality/mod.rs:80-101`) does `to_rgb8()` and tags the result sRGB/BT.709:
- Alpha is dropped.
- 16-bit is truncated (DEC-097 keeps that, but reports it).
- ICC is ignored.
- CMYK is whatever `image` decodes it to (not driven).

**Driven (D6):** a PNG with a transparent 100 px border vs the same image with an opaque black
border → **score 100.0**. A transparent PNG converted to JPEG (transparency lost, silently, exit
0, no warning) → 91.5, "passed". Consequences:
- A lossy WebP/AVIF candidate's alpha quality is never scored.
- Any target on a transparent source measures the colour hidden under the transparency.

Within scope:
- Composite both images over two contrasting backgrounds (black and white) and score the
  **minimum**: about 40 lines, 2× scoring cost, only when alpha is present.
- Warn when an alpha source is flattened to an alpha-less format. DEC-115 already refuses this
  for alpha a step introduces, but not for alpha the source brings.
- Warn once that scores assume sRGB when the source has a non-sRGB ICC.

Out of scope: colour management (PROJ-015 owns the linear working buffer).

### E09 — Performance

BENCHMARKS.md measured **0.5.0** in July 2026 on a private 8-photo corpus, so it is three minor
versions stale.
- **Still true:** crustyimg is 3–9× slower than sharp and up to ~50% larger at matched SSIMULACRA2.
  AVIF is single-threaded per image by design (DEC-077/094/096), and the rav1e preset is fast.
- **Probably slightly better now:** DEC-096's tile pin cut photo AVIF by 1.5–2%.
- **Not re-run here:** sharp, ImageMagick and squoosh are not installed.

Measured (D7, 32 PNG photos ≤1600 px, bundled `web` recipe):

| Workload | Wall | User CPU | Peak RSS |
|---|---|---|---|
| cold, `-j` default (14) | 3.08 s | 30.5 s | 529 MB |
| cold, `-j 4` | 6.55 s | 25.1 s | 264 MB |
| cold, `-j 1` | 25.0 s | 24.8 s | 128 MB |
| warm, no change | **0.01 s** | 0.01 s | 23 MB |
| warm, mtime touched only | 0.01 s | | 22 MB |
| warm, one source edited | 1.22 s | 1.21 s | 78 MB (31 cached, 1 rebuilt) |

- **Batch:** it scales close to linearly with cores (8.1× at 14).
- **Incremental:** a no-op rebuild is ~300× faster than cold.
- **Where it loses:** single-image latency, because of per-image single-threaded AVIF.
- **Where it wins:** incremental builds, which are its strongest measurable advantage and appear
  in no benchmark.
- **Profiling:** not done here. Where the CPU time goes inside an encode is unmeasured beyond
  `--timing` (forest JPEG search: decode 2 ms, encode+score 325 ms).

**Targets.** Do not chase sharp on single-image speed. Instead:
- Publish three workloads (single, cold batch, warm/incremental) on 0.9.0 with a public corpus.
- Keep cold batch within 1.5× of `sharp` at the same `-j`.
- Gate a no-op rebuild on 1,000 inputs under 250 ms (32 inputs took 10 ms here, but hashing
  1,000 large sources must be measured).

### E10 — Aggregate resources

Per-image controls are thorough:
- 64 Mpix declared-pixel cap
- 512 MiB single allocation
- size caps on manifest, recipe, lockfile and cache entry

There is no process-wide cap. DEC-063:160-164 rejected one explicitly. Concurrency defaults to the
core count. D7 shows RSS scaling with `-j` (128 → 264 → 529 MB for 1.7 MP inputs). By DEC-063's
own 1 GiB-per-image budget, a 14-way build of 60 MP inputs could reach roughly 14 GiB. That figure
is inferred, not driven. Adequate for:
- trusted local work
- developer CI on normal assets

Inadequate for:
- constrained runners with large photos (use `-j`)
- any hosted processing

Recommendation: document "peak memory ≈ jobs × per-image peak; use `-j` on small runners", and
add a line to the GitHub Action docs. Build a declared-pixel admission gate (admit a decode only
while in-flight declared pixels stay under a budget) only if hosted processing is ever scheduled.

### E11 — Required steps and cached diagnostics

By ruling (DEC-104), a watermark that does not fit is **skipped** in a batch, and the image is
written unmarked with an unconditional warning. A skip never fails the batch. DEC-104:126 records
that **a cached re-run replays neither the warning nor the summary count**. STAGE-063 already
filed "strict mode for watermark builds" with the reason: "every image is marked or the build
fails is not expressible".

**This is a deliberate trade-off with a real gap.** The same declared build reports differently
depending on cache state. Not re-driven here: the decision documents it.

The smallest fix with the biggest reach:
- Store per-output diagnostics (skipped steps) in the cache entry frame. This needs
  `CACHE_SCHEMA_VERSION` 2; do it together with E02/E03's key change, so caches are invalidated
  only once.
- Record `skipped = ["watermark"]` on the lock record, and replay the warning on a hit.
- `--check` can then see it.
- A strict policy (`require` on a step, or a build-level flag) is a small follow-up once
  diagnostics persist.

Backward compatibility: a schema bump is a clean cache miss by design.

### E12 — Release pipeline

- **No CI on the tag:** a tag push runs `release.yml`. Nothing in it waits on or checks the
  tagged commit's `ci.yml` run (no `needs`, no `workflow_run`, no check-runs query).
  `scripts/release-publish-guard.sh` checks tag format, version match and a clean tree. "Run the
  full gate suite" is a manual step in RELEASING.md:108-115.
- **No tests in release builds:** they compile but never run `cargo test`. There is **no smoke
  run of any built binary**. Only npm has a smoke test.
- **Weak protection:** `main` requires only the three `check` legs. The lean, wasm, HEIC and
  lossy-WebP legs are not required, admins can bypass, and no ruleset protects tags.
- **Untested target:** x86_64-apple-darwin ships untested.
- **Integrity extras:** checksums are present (`*.sha256`, `sha256.sum` on v0.8.2). There are no
  build attestations and no SBOM.
- **Publish order:** binaries, then the GitHub Release, then Homebrew, crates.io and npm in
  parallel (DEC-111). The channels are not atomic, which DEC-111 accepts.
- **Node 20 warnings are still current:** 14 annotations on run 48223427442 (2026-12-09) for
  `actions/checkout@v4` and `actions/setup-python@v5` (ci.yml, pages.yml, scheduled-audit.yml).
  The cargo-dist and publish workflows are already on v6.
- **No dependabot or renovate.**

Recommended (S), with a caveat: `release.yml` is generated by cargo-dist, so add these through
dist's supported hooks (custom plan/build jobs, `github-build-setup`). Hand edits would be
overwritten by `dist generate`.
1. In `plan`, fail unless the tag's commit is an ancestor of `origin/main` and every `ci.yml`
   job on that SHA succeeded.
2. Run `crustyimg --version` and one `convert` on a fixture for each built archive, on its own
   runner.
3. Set `github-attestations = true`.
4. Bump the four Node-20 actions.
5. Add dependabot for `github-actions` only.

### E13 — Architecture

- **`src/cli/build.rs`** has about 1,690 implementation lines (tests start at 1,692/1,799). It
  holds:
  - format planning
  - target recipe hashing
  - destination resolution and safety
  - the per-input executor
  - lockfile I/O
  - the `--watch` loop
- **`src/cli/optimize.rs`** has about 2,044 implementation lines, including the auto-decide core
  that `build` also calls.
- **`src/wasm.rs`** re-implements the decide loop on `analysis::decide` instead of sharing it.
  That is a real duplication risk: two implementations of "which format wins".
- **The coupling is real but not yet costly.** DEC-088 has lab depend on the library *including*
  `cli`, and DEC-091 measured zero `pub` widening.

Recommendations:
- **No workspace split.** DEC-088 rejected one and the evidence supports that.
- **Two internal extractions, each only when a feature needs it:**
  - planning (`prepare_target`, `check_destinations`, cache keys) into `src/build/plan.rs`, if
    `build --plan` is approved
  - `optimize_decide_one` into the library, so wasm and CLI share one decide path; do this the
    next time either side's decide logic changes

### E14 — Footprint (D8)

| Build | Binary | Unique normal crates |
|---|---|---|
| default (`display, watch, avif, svg`) | 14.4 MB | 199 |
| default minus `svg` | 11.8 MB | — |
| lean `--no-default-features` | 8.6 MB | 132 |
| lean + `avif` / + `svg` / + `display` / + `watch` | — | 158 / 160 / 143 / 137 |
| slim wasm (read from SPEC-169) | 836,841 B brotli, CI-gated | |

- **Clean release build:** 21.9 s (207 units, fresh target dir, warm registry). That is a
  single-machine number, not CI.
- **Feature costs:** `svg` (+28 crates, ~2.6 MB) and `avif` (+26) are the big ones. Both are
  justified by decisions (DEC-054, DEC-081).
- **`display`** (viuer, +11 crates) is the only default that does not serve the asset-build
  identity. It is small, so no action unless the identity is re-centred.

---

## D. Experiments

All runs used binaries built here from `179f9cc`:
`cargo build --release --locked [--no-default-features [--features …]] --target-dir <fresh>`.
The Homebrew 0.8.2 binary was used where noted. Scripts and outputs are in the session
scratchpad (not kept). Commands below reproduce them.

**D1 — feature signature and `--check` (E03/E04).**
- Hypothesis: a no-SVG build serves SVG outputs from a cache filled by an SVG build.
- Fixtures: `tests/fixtures/svg/rect_text_40x30.svg`, `tests/fixtures/classify/grayscale_photo_leica.png`.
- Recipe: `resize`, `mode = "max"`, `width = 32`. Manifest: `version = 1`, one target, `name = "{stem}.png"`.
- Steps:
  ```sh
  nosvg build                    # exit 6
  rm -rf .crustyimg dist *.lock
  default build                  # exit 0
  rm -rf dist
  nosvg build                    # exit 0, 2 cached
  default build
  nosvg build --check            # exit 0
  nosvg build --check --no-cache # exit 6
  ```
  Builds: `nosvg` = `--no-default-features --features avif,watch,display`; `default` = default
  features.
- Result: confirmed. Lockfile `[env] features = "avif"` for both binaries.
- Limitation: macOS only.

**D2 — version-only key (E02).**
- Hypothesis: a `main` build reuses release cache entries.
- Steps: Homebrew 0.8.2 `build` cold, then `rm -rf dist`, then `main`'s `build` → "1 cached,
  0 rebuilt". `--check` exited 0; `--check --no-cache` exited 0.
- Interpretation: the mechanism is confirmed. No byte difference exists between these two
  binaries for this recipe, so no stale output was shown.
- Limitation: I did not find a recipe whose output changed between 0.8.2 and `main` (SPEC-141
  guards against exactly that).

**D3 — `--check` cost (E04).** In D7's tree:
- `build --check`: 0.01 s, 32 cached.
- `build --check --no-cache`: 2.92 s, 32 rebuilt, "lockfile is up to date".

**D4 — search vs exhaustive (E06).**
- Script: for q in 1..100, `crustyimg convert --format F -q q -o out -y IMG`, then
  `crustyimg diff IMG out --json`.
- Search: `crustyimg optimize IMG --ssim T --format F -o out -y`, timed.
- Check: `convert -q 80` bytes equal the search's q80 bytes (JPEG, 159,789 B), so both paths use
  the same encoder.
- Fixtures: `bench/corpus/photo_forest_cc0.jpg`, `bench/corpus/gradient_large.jpg`.
- Results are in the E06 table.
- Limitations:
  - Two images.
  - Lossy WebP not built (`webp-lossy` off).
  - The scorer is crustyimg's own `diff`, the same metric the search optimizes, so this measures
    search accuracy, not perceptual quality.

**D5 — unmet targets (E07).**
- `optimize bench/corpus/photo_forest_cc0.jpg --max-size 5KB --out-dir od` (auto) vs
  `-o p.jpg -y` (pinned): only the pinned run warns. Both outputs are 456×303.
- `optimize tests/fixtures/ddphotos/photo_rot.jpg --ssim 95 --out-dir ox --json`: winner
  q100, `met_target: false`, 294,683 B, exit 0.

**D6 — alpha (E08).**
- Pads: `edit graphic_large.png --pad 100 --pad-color transparent -o a.png` vs
  `--pad-color '#000000ff' -o b.png`.
- `diff a.png b.png` → 100.0.
- `convert --format jpeg -q 90 a.png` → no warning, `diff` 91.5.

**D7 — build workloads (E09/E10).**
- Corpus: 32 PNGs made from `tests/fixtures/ddphotos/photo_rot.jpg` with
  `edit --resize-max {1600..900} --rotate {0,90,180,270}`, 25 MB in total.
- Recipe: the bundled `recipes/web.toml`. Timing: `/usr/bin/time -l`.
- Limitations:
  - Synthetic near-duplicates.
  - One machine.
  - The page cache was warm.

**D8 — footprint (E14).** `ls -l` of the three release binaries;
`cargo tree -e normal --prefix none [flags] | sort -u | wc -l`.

**Untested claims (stated, not driven):**
- the SIMD-level variance on x86
- CMYK scoring
- the 14 GiB worst-case memory
- dependency drift under unlocked installs
- the watermark cached-diagnostic loss (documented by DEC-104, not re-driven)
- BENCHMARKS' cross-tool numbers

---

## E. Engineering quality assessment

- **Architecture: good, with a known seam problem.**
  - The library is cleanly layered for wasm (no `cli`/`build` in the wasm graph).
  - Planning, execution and decide logic sit in `src/cli/`, and wasm duplicates decide.
  - DEC-088/091 are careful and evidence-based.
- **Correctness: high for what is tested; recent fixes are strong.**
  - Strengths: SPEC-155/157 are thorough, and the decision records are honest about residuals.
  - Weakness: the optimizer's auto path signals less than its pinned path.
- **Maintainability:** heavy unit and integration coverage (+19k test lines since 0.8.2).
  Specs, decisions and stage files are the most complete I have seen for a solo project. The cost
  is in §G.
- **Performance:** predictable and honest. Benchmarks are stale. Incremental builds are excellent
  and unadvertised.
- **Security:** per-image hardening (decode caps, fuzz gate DEC-062, untrusted cache reads,
  symlink refusal) is above average. There is no aggregate resource model and no release
  attestation.
- **Reproducibility:** correctly scoped (DEC-059), and better documented than the reviewer
  credits. Two key-identity holes (E02/E03) and a misnamed check (E04).
- **Test effectiveness:** strong use of negative controls and per-target goldens.
  - The release pipeline itself is untested: SPEC-144's AC-18 is still open until a real tag.
  - No test compares the search against an optimum.
- **Dependency management:** `cargo deny`, scheduled audit, the MSRV leg and caret-pin policy
  are all good. There is no automated Actions bump.
- **Release engineering:** the weakest area. There is no CI-on-tag gate and no smoke test, and
  a six-week gap with data-loss fixes unreleased.
- **Technical debt:** small and well catalogued. STAGE-063's list plus ~53 carried items
  (PROJ-013). The process ledger, not the code, is where the bulk now sits.

---

## F. Core and lab boundary

**State.** Lab is a plan:
- DEC-088 sanctions a second static binary that depends one-way on the `crustyimg` library.
- DEC-091 sets two fences:
  - **parameter fence:** a parameter whose meaning survives a change of image is workhorse.
  - **surface fence:** lab emits decisions; the workhorse emits artefacts.
- No lab repo exists.
- No brief schedules anything into lab. PROJ-015, PROJ-016 and PROJ-018 all land in **core**.

| Capability | Reviewer | This review | Why |
|---|---|---|---|
| Resize, crop, rotate/flip, pad/trim | core | **core** | shipped (PROJ-017), fraction-based (DEC-112) |
| Format conversion, metadata inspect/strip | core | **core** | |
| Optimize, perceptual scoring, size/quality targets | core | **core** | the product's centre |
| Recipes, manifests, cache, lockfile | core | **core** | |
| Lint + SARIF | core | **core** | |
| Basic watermark | core | **core** | DEC-100/104/109 |
| SVG raster | optional | **default-on feature** (keep) | DEC-054; +2.6 MB |
| HEIC | optional | **opt-in feature** (keep) | patents, system lib (DEC-052) |
| Lossy WebP | optional | **opt-in feature** (keep) | C dependency |
| Embedded RAW preview | optional | **core default** (keep) | no new dependency; DEC-107 tier 1 |
| Terminal display | optional | **default-on, could be off** | +11 crates, not build-tool value |
| File watching | optional | **default-on** (keep) | small |
| WASM bindings | optional | **separate build target** (keep) | |
| Deterministic LUT | optional | **core op, after its precondition** | see below |
| Full RAW develop (irradiance) | lab | **opt-in feature, not lab** | DEC-107 tier 2; deterministic; but no demand evidence, so stays proposed |
| AI crop, upscaling, OCR, semantic analysis | lab | **out of scope entirely** | fails DEC-088 triage (pure-Rust permissive crate / file format / pipeline stage); models are neither deterministic nor small |
| Advanced grading, film simulation, darkroom (PROJ-018) | lab | **lab**, or recipe data on top of core LUT/curves | authoring is lab by DEC-091 fence B; the 65,536-entry u16 tables are artefacts the workhorse can apply as a LUT |
| GPU computation | lab | **out of scope** | wasm/static-binary story |
| Computational photography research | lab | **lab** | |

**LUT.** Plan of record: a core workhorse op with an in-house `.cube` parser of 250–350 lines, no
new dependency (STAGE-055/SPEC-136). It is gated on the linear-light / bit-depth precondition
(lab-plan F8, PROJ-015). The repo's docs still say "`lut-rs` does not exist", which is now stale:
`lut-rs` 0.0.0 exists locally and is unpublished.

Recommendation:
- Make it a **default capability, not a feature flag**. A flag adds a CI leg for about 300 lines
  and zero dependencies.
- **Only after** the working-buffer precondition is met.
- Use `lut-rs` only once it publishes with stated bit-identical numerics and passes the
  promotion criteria. Otherwise stay in-house.
- Until then it is not in core.

**Promotion criteria** (lab or proposal → core default). All must hold:
1. **Demand:** one named user other than the maintainer, or a maintainer workflow that is the
   product's stated identity (asset builds), not a personal one.
2. **Determinism:** byte-identical per release target, golden-tested on every CI leg.
3. **Stability:** recipe keys frozen, and parameters pass DEC-091's parameter fence.
4. **Footprint:** no new default dependency without a decision (`no-new-top-level-deps-without-decision`).
   Binary growth stated.
5. **Licensing:** permissive (`no-agpl-default-deps`), no patent encumbrance.
6. **Performance:** measured cost on the bench corpus, with no regression to existing workloads.
7. **Security:** survives the fuzz gate if it parses input (DEC-062). Caps are declared.
8. **Cache compatibility:** all inputs (including data files) are hashed into the key (DEC-101).
   The epoch is bumped if outputs move.
9. **Recipe serialization:** round-trips through canonical TOML (DEC-005).
10. **Tests:** negative controls; every new error path driven.
11. **WASM:** builds for wasm32 or is cleanly `cfg`-gated, within the size gate.

**One-way dependency.** This is achievable now: DEC-091 measured zero `pub` widening. The
recommendation is not to create the lab repo until the first lab-only item is scheduled.

---

## G. Product strategy

The reviewer's thesis, "reproducible image builds for software teams", is **already the repo's
own stated territory**. `docs/territory.md:9-12` says: "the pre-deploy image asset layer … for
any SSG, build step, or CI, with no service and no runtime, and safe on untrusted input". The
public surfaces do not lead with it:
- README tagline: "Make an image web-ready in one command".
- `Cargo.toml` description: "A fast Rust CLI to view and transform images".

| Identity | Fit today | Remaining work | Differentiation | Maintenance | Verdict |
|---|---|---|---|---|---|
| 1 General Rust image CLI | high | low | **low** (vs ImageMagick, vips) | high (surface grows forever) | not the identity |
| 2 Optimization engine | high | low | medium (perceptual targeting; slower than sharp) | medium | a pillar, not the identity |
| 3 **Reproducible asset build** | **high**: cache, lockfile, `--check`, recipes, Action | **low–medium** (E02–E04, E11, release) | **high**: no mainstream image tool has lockfile + content cache + drift gate | low | **lead with this** |
| 4 Policy / CI enforcement | medium (lint, SARIF, 2 Actions) | medium | medium | medium | pairs with 3 |
| 5 Embeddable engine | medium (lib, wasm) | high (API stability, seam work) | low–medium | high | consequence, not goal |
| 6 Browser toolkit | medium (npm, demo) | high | low | high | demo and on-ramp only |
| 7 Infra for other products | low evidence | high | unknown | high | no evidence |
| 8 Commercial workflow foundation | no evidence | unknown | unknown | unknown | do not plan on it |

**Commercial demand:** no evidence. The repo records no external user, issue or download signal
(`feedback/` is internal; PROJ-019's brief says almost nobody knows it exists).

**Deliberate expansion or scope creep?** Both, in sequence.
- **PROJ-017 is deliberate and principled.** Geometry steps are fraction-based, replayable
  recipes (DEC-112/113), and they serve the build identity: a crop chosen once is replayed on
  every build.
- **But its delivery vehicle is a consumer app.** STAGE-060 is the ddphotos edit page, and 4 of
  the last 9 shipped specs are about that page's UI state (SPEC-161, 164, 166, 167). Meanwhile
  the release with the data-loss fixes was put on hold. That is a sequencing error, not a
  strategy error.
- **The next queue is the scope-creep risk:**
  - PROJ-015 colour and grading
  - PROJ-016 RAW develop
  - PROJ-018 monochrome darkroom
  - PROJ-012's animated output and ICC

  Each is well argued, each lands in **core**, and each names the maintainer's own photography
  (Q2 Monochrom, ddphotos, Eleventy blog) as the beneficiary. That is building a photographer's
  darkroom into an asset build tool. DEC-088/091 already built the fence that would keep it out;
  the briefs do not use it.
- **Process cost is now the dominant cost.** Since 0.8.2: `projects/` +65,214 lines vs `src/`
  +7,824 (8.3:1), and 352 of 370 commits touched no source. Spec costs read from frontmatter are
  roughly $20–75 for an S and $45–105 for an M; these sums may double-count per-cycle and total
  fields. The process produces excellent correctness. It also means a solo maintainer ships about
  one S spec per day at best, so sequencing matters more than usual.

**Recommendation.**
- Lead every public surface with identity 3, with 2 and 4 as pillars.
- Move integration-specific UI work (`integrations/ddphotos/` page state) to the ddphotos repo.
  The engine half (the fit check, crop replay) stays.
- Put PROJ-015/016/018 behind the promotion criteria.
- Agree with the reviewer on direction. Disagree on mechanism: no new `plan`/`verify` verbs
  (§7 below), and no AI or GPU in lab.

**§7 command model.**
- `validate`: exists. `lint` for images; recipe and manifest validation happens at load
  (DEC-102). The browser's `validate()` is the same code.
- `build`: exists.
- `verify`: **exists** as `build --check --no-cache`; document it rather than add a verb.
- `explain`: exists for `optimize --explain`.
- `plan`: does not exist. Hit or miss is decided per input during execution
  (`src/cli/build.rs:1027-1039`), and a hit writes. A read-only plan needs the planning extraction
  (E13), about M. Value is moderate: the lockfile diff already answers "what changed" after the
  fact.
- Structured build report: mostly exists **as the lockfile** (`[env]` engine identity, recipe,
  key, output hash, bytes, path). Missing: cache status, timings, diagnostics, target compliance.
  A `build --json` that emits lock records plus those four fields is the cheaper and more useful
  half. Sequence it after E11's diagnostics, about S–M.

---

## H. Release decision

**Prepare a minor release candidate: 0.9.0-rc.1, then 0.9.0.**

- **Not "release immediately":**
  - The pipeline has never shipped through its tag-driven path (SPEC-144 AC-18).
  - It does not gate on CI.
  - It does not smoke-test binaries.
- **Not "corrective maintenance (0.8.3)":** the changes are library-breaking and change `edit`
  output, so RELEASING.md requires a minor bump.
- **Not "continue unchanged":** that leaves data-loss fixes unreleased behind ddphotos UI work.

**Blockers, in order:**
1. **CI-on-tag gate and per-archive smoke test** (E12). The point is that rc.1 exercises them.
2. **Cache key change:** `svg` in the signature, plus the output epoch. Both are cheap, and
   releasing them together with the version bump means users' caches are invalidated once.
3. **CHANGELOG** retitled `[0.9.0]`, with the `edit` op-order change and the `-y` changes in a
   migration note.
4. **rc.1 driven on every channel.** Prereleases skip the registries (release.yml:291,331,344),
   so registry publish is proven only at 0.9.0. Accept that, as DEC-111 does.

**Not blockers:**
- SPEC-158 (affects builds over ~17k images and a race window)
- E07/E08 messaging
- the `meta strip` orientation doc
- the TTY-binary guard

Ship them in 0.9.x.

---

## I. Prioritized backlog

Rough cost per S spec through the full frame → ship cycle is about $20–75 and 1–2 calendar days.
An M is about $45–105 and 2–3 days. These come from spec frontmatter of SPEC-141..162 and may
double-count.

| Pri | Item | Existing home | Depends on | Acceptance | Regression tests | Size | Deferral risk |
|---|---|---|---|---|---|---|---|
| P0-1 | Release gate: CI-on-tag + ancestry check, per-archive smoke, attestations, Node-24 actions, dependabot (actions) | STAGE-063 release line; DEC-111 | — | A tag on a commit with a failed/missing CI leg publishes nothing; each archive runs `--version` + one `convert` on its target | a scratch-tag dry run with a deliberately red commit (negative control) | S | High: the next release ships untested |
| P0-2 | Cache identity: `svg` in signature; `OUTPUT_EPOCH` tied to golden hash; features completeness test | new (filed here) | — | D1 cold/warm agree (both exit 6); a golden change without an epoch bump fails CI | D1 as an integration test; mutation: drop `svg` → test fails | S | Med: silent stale reuse on dev builds |
| P0-3 | 0.9.0-rc.1 → 0.9.0 | STAGE-063 | P0-1, P0-2 | every channel checked per RELEASING.md | — | S | **High**: data-loss fixes stay unreleased |
| P1-1 | `--check` honesty: docs + Action use `--check --no-cache`; `--check` reads the on-disk outputs and stops writing them | STAGE-063 filed item | P0-3 (behaviour change, ruling) | an output deleted or edited on disk fails `--check`; `--check` writes nothing | delete/edit-output controls; a cold-vs-warm `--check` agreement test | S | Med |
| P1-2 | Optimizer signalling: warn on every unmet target and dimension change; dedupe the note; JSON `target_met`/`budget_met`/`scaled_to` | DEC-019 follow-up | — | D5's two runs warn; JSON carries the fields on both paths | D5 as tests on the auto and pinned paths | S | Med: silent wrong-size outputs |
| P1-3 | SPEC-158 lockfile size contract + hash/encode snapshot | STAGE-063 | — | as reserved | as reserved | S–M | Low–Med |
| P1-4 | Persist step diagnostics in cache + lock; replay on hit (schema v2) | DEC-104 residual; STAGE-063 watermark-strict item | P0-2 (one invalidation) | warm and cold builds print the same skip lines; lock records `skipped` | cold/warm parity test on a too-small watermark | S–M | Med |
| P1-5 | Alpha-aware scoring + flattening/ICC warnings | new | — | D6's pair scores below 100; RGBA→JPEG warns | D6 as a test; a non-alpha score is unchanged (control) | S | Low–Med |
| P2-1 | Reproducibility guarantees doc + x86_64-apple-darwin leg or "uncertified" label | DEC-059 | P0-3 | a table in user docs; every release target golden-tested or labelled | per-target golden on the new leg | S | Low |
| P2-2 | Benchmarks on 0.9.0: single / cold / warm, public corpus | DEC-080 | P0-3 | three tables, a dated version | — | S | Low (but marketing-relevant) |
| P2-3 | Search doc fix ("near-smallest"); widen the D4 corpus; decide the neighbour probe | DEC-019 | — | docs match; ≥8-image sweep recorded | sweep script under `scripts/` | XS–S | Low |
| P2-4 | `--require-target` | DEC-019 "later" | P1-2 | miss → nothing written, exit 7, batch continues | per-path tests incl. `--quiet` | S–M | Low until a user asks |
| P3 | `build --json` report (lock records + cache status, timing, diagnostics) | new | P1-4 | schema `crustyimg.build/v1` | golden JSON per target | S–M | Low |
| P3 | `build --plan` (read-only) | new | planning extraction (E13) | prints rebuild/reuse/refuse with reasons; writes nothing | parity: plan says hit ⇔ build reports cached | M | Low |
| P3 | Resource note: jobs × per-image peak; Action doc | DEC-063 | — | docs only | — | XS | Low |

**Calendar.**
- P0 is about 3 S-items, realistically 4–6 working days including an rc soak.
- P1 is about 5 items, 7–10 days.
- That matches the reviewer's two sprints in calendar time, but with roughly half the items.
- PROJ-017's remaining work (STAGE-059 straighten, the STAGE-060 test-bed round) resumes after P0.
- **Recommended:** pause PROJ-017 at its current clean point (SPEC-169 shipped; SPEC-170 is only
  a frame prompt) and run P0 now.

---

## J. Stop, defer or avoid

- **Avoid: a `verify` verb.** It duplicates `build --check --no-cache`.
- **Avoid: a multi-crate workspace.** DEC-088 rejected one, and the zero-widening evidence holds.
- **Avoid: an exhaustive or wider quality search.** It costs 10–15× for under 3%.
- **Avoid: chasing sharp's single-image speed.** It would mean abandoning the single-thread,
  wasm-parity design (DEC-077/094/096).
- **Avoid: cross-arch byte identity.** DEC-059/110 are correct.
- **Avoid: a process-wide memory accountant** until hosted processing exists. DEC-063 stands.
- **Defer: `build --plan`** until after `build --json`. The lockfile diff already covers most of
  its value.
- **Defer: PROJ-015/016/018 and PROJ-012's animated output** until the promotion criteria (§F)
  are met, or the work moves to lab.
- **Move out: ddphotos page-state work** (crop box, drag state, replay UI) to the ddphotos repo.
  Keep only the engine questions in crustyimg.
- **Reject from the reviewer:**
  - **AI cropping, upscaling, OCR and semantic analysis, even in lab.** They fail DEC-088's
    triage and would break determinism.
  - **GPU work.**
  - **"Lab as a home for anything advanced".** DEC-091 shows most "advanced" items are workhorse
    once their parameters are expressed as fractions or thresholds.
- **Process (a maintainer call, not a code one):** consider a lighter cycle for XS/S
  infrastructure items like P0-1 and P0-2. Today a one-line `svg` fix would carry a full spec,
  frame, design, verify and ship.

---

## K. Handback

See `docs/reviews/2026-12-12-handback-for-external-reviewer.md`.
