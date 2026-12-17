---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes Claude plays every role. The context normally
# in a separate handoff doc lives in the ## Implementation Context
# section below.

task:
  id: SPEC-171
  type: bug                        # epic | story | task | bug | chore
  cycle: design  # frame | design | build | verify | ship
  blocked: false
  priority: high
  complexity: S                    # S | M | L  (L means split it)

project:
  id: PROJ-011
  stage: STAGE-063
repo:
  id: crustyimg

agents:
  architect: claude-opus-5-5
  implementer: claude-opus-4-7     # usually same Claude, different session
  created_at: 2026-12-17

references:
  decisions: [DEC-058, DEC-059, DEC-081, DEC-054]
  constraints: []
  related_specs: [SPEC-158, SPEC-123, SPEC-141]

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-063's <capability>". Optional; null is acceptable.
value_link: "0.9.0 blocker B3: one declared build gets one outcome in any cache state, and a byte-moving change moves every cache key (STAGE-063 release line)"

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
      tokens_total: 7945674
      tokens_breakdown:
        input: 130
        output: 56112
        cache_creation: 159891
        cache_read: 7729541
      estimated_usd: 6.27
      note: "measured after the frame push from the session JSONL, deduped by message.id (max output_tokens); 65 messages, no subagents; Opus $5/$25, cache_creation x1.25, cache_read x0.10"
  totals:
    tokens_total: 0
    estimated_usd: 0
    session_count: 0
---

# SPEC-171: The build cache's identity: svg and an output epoch

## Context

0.9.0 is held for five blockers (`docs/reviews/2026-12-13-revised-plan.md` §2). This is the third,
B3, in STAGE-063 (PROJ-011's release line). The 2026-12-12 reconciliation found it (E02, E03; §D,
D1 and D2).

The build cache key (`compute_key`, `src/build/cache.rs`) holds the schema version,
`CARGO_PKG_VERSION`, `feature_signature()`, the recipe hash, quality, the input's extension and
the input's content hash. Two inputs that decide an output are missing from it:

1. **`svg`.** `feature_signature()` lists `avif`, `heic` and `webp-lossy`. A no-SVG binary fails
   on an SVG source when the cache is cold, then succeeds from a cache that a default build filled.
   Both binaries write `[env] features = "avif"`.
2. **Anything that moves output bytes inside one version.** `main` says 0.8.2 until B4, so every
   commit since the release shares 0.8.2's key space. A `main` build reuses the Homebrew 0.8.2
   binary's entries.

## Goal

The same declared build gets the same outcome in any cache state. A binary that cannot decode SVG
fails on an SVG source cold or warm. A change that can move output bytes moves every cache key
through an explicit `OUTPUT_EPOCH`, which the lockfile's `[env]` records. Tests stop a new cargo
feature, or a golden change, from landing without a keying decision.

## Frame

### Verdict: GO

The acceptance bar is sound, and the fix is small. Every claim below was driven on `ef4e42a6`
(`main`, 2026-12-16), with a patched scratch copy for the "after" state. One part of the bar cannot
be met as worded. "A test fails when the golden corpus changes without an epoch bump" cannot hold
against an edit that also re-records the digest: a test that sees one tree cannot tell that edit
from the original. The design below makes that edit harmless (the recorded digest is in the key)
and catches it in CI (a base diff). This is maintainer question 1.

All results are from macOS 26 / aarch64 (`aarch64-macos`). Nothing here was run on Linux or
Windows.

### D1 and D2, reproduced on `main`

Binaries: built from `git archive ef4e42a6`, `cargo build --release --locked`, each in its own
`CARGO_TARGET_DIR`. `default` = default features; `nosvg` =
`--no-default-features --features avif,watch,display`. Fixtures:
`tests/fixtures/svg/rect_text_40x30.svg` and `tests/fixtures/classify/grayscale_photo_leica.png`.
Recipe: `resize`, `mode = "max"`, `width = 32`. Manifest: one target, `name = "{stem}.png"`. Exit
codes come from `$?` on redirected output, never from a pipe.

D1, on `main`:

```
$ nosvg build (cold)
error: …/rect_text_40x30.svg: SVG decoding isn't built into this crustyimg; … rebuild with --features svg
built 1 target, 1 output (0 cached, 1 rebuilt), 1 failed
  exit 6
$ default build (cold)               # after rm -rf .crustyimg dist crustyimg.build.lock
built 1 target, 2 outputs (0 cached, 2 rebuilt)
  exit 0
$ nosvg build (warm)                 # after rm -rf dist
built 1 target, 2 outputs (2 cached, 0 rebuilt)
  exit 0
features = "avif"                    # lockfile [env], after nosvg and after default
$ nosvg build --check
built 1 target, 2 outputs (2 cached, 0 rebuilt)
lockfile crustyimg.build.lock is up to date
  exit 0
$ nosvg build --check --no-cache
error: …/rect_text_40x30.svg: SVG decoding isn't built into this crustyimg; …
  exit 6
```

D1, on the patched copy (`svg` keyed, epoch added):

```
$ patched nosvg build (cold)   → exit 6
$ patched default build (cold) → exit 0, [env] features = "avif,svg", output_epoch = 1
$ patched nosvg build (warm)   → "1 output (0 cached, 1 rebuilt), 1 failed", exit 6
$ patched nosvg build --check  → exit 6
```

D2: the Homebrew binary (`/opt/homebrew/Cellar/crustyimg/0.8.2`, sha256 `7bdd3091…`) against
`main`'s `default` (sha256 `c95ecca6…`). Both print `crustyimg 0.8.2`.

```
$ brew 0.8.2 build (cold)            → "1 output (0 cached, 1 rebuilt)", exit 0
$ main build                         → "1 output (1 cached, 0 rebuilt)", exit 0   # after rm -rf dist
$ main build --check                 → "lockfile … is up to date", exit 0
$ main build --check --no-cache      → "(0 cached, 1 rebuilt)", "up to date", exit 0
```

As in the reconciliation, no byte difference exists between these two binaries for this recipe.
The reuse mechanism is what is confirmed.

### Feature audit

`Cargo.toml [features]` has seven entries. The evidence for each is three things:
- the `cfg(feature = …)` sites in `src/`;
- the feature's resolved dependency set, from
  `cargo metadata --no-default-features [--features F] --filter-platform aarch64-apple-darwin`,
  diffing each package's resolved features against the lean build;
- `cargo tree -e features -i image` for the `image` crate's features.

(`cargo tree -e features` without `-i` dedups lines and dropped `image`'s `avif`, so the audit uses
`cargo metadata`'s resolve.)

- `default`: not a feature of its own. It is `display`, `watch`, `avif`, `svg`. The test skips it.
- `display` (`dep:viuer`): **byte-neutral**. It is used only in the `view` sink's terminal arm
  (`src/sink/mod.rs:584`). It adds 11 crates. The one lean crate it re-features is `rustix`
  (`termios`, `stdio`), which is not on any pixel path. It adds no `image` feature.
- `watch` (`dep:notify`): **byte-neutral**. It is used only in `build --watch`
  (`src/cli/build.rs:1408` onward). It adds 5 crates and re-features no lean crate.
- `avif` (`image/avif`): **encode**. It turns on `image`'s `avif` feature (`ravif`/`rav1e`, 26
  crates) and changes what `optimize` may choose (`src/cli/optimize.rs:1225`). AVIF decode is
  `re_rav1d` and does not depend on this feature. Its other lean re-features are build-time only
  (`cc` `parallel`, `syn`). It reaches the build path through a dependency's feature, not its own
  name, and it is already keyed.
- `svg` (`dep:resvg`): **decode**. SVG input is rasterized, and without the feature an SVG is
  refused (exit 4, or 6 in a batch). It adds 28 crates. Its lean re-features (`bytemuck`
  `aarch64_simd`, `log` `std`, `read-fonts` `experimental_font_api`, `smallvec` `const_*`) touch
  only resvg's own text and casting stack. **Not keyed today: this is the bug.**
- `heic` (`dep:libheif-rs`): **decode only**. The `cfg` sites are `src/image/mod.rs` and
  `src/image/heic.rs`, and there is no encode path. Its lean re-features are a separate `toml`
  1.1.2 and `serde_spanned` 1.x/`toml_datetime` 1.x, pulled by libheif's build-time
  `system-deps`. crustyimg's own `toml` 0.8.23, which serializes the recipe that `recipe_hash`
  covers, is unchanged (`cargo tree -i toml@0.8.23`: crustyimg only). It is already keyed.
- `webp-lossy` (`dep:webp`): **encode only**. With a quality, a WebP output is lossy instead of
  lossless (`src/sink/mod.rs:807`). It also widens `optimize`'s decision space and the quality
  search (`src/quality`, `src/lint`). Its only lean re-feature is `cc` `parallel` (build-time). It
  is already keyed.

No feature reaches the pixel path through another crate's features, except `avif` → `image/avif`,
which is intended.

**Stale doc comments.** These say `""` for the default build:
- `feature_signature()` ("`\"\"` for the default build");
- `LockEnv::features` ("`\"\"` for a default build");
- the example `[env]` in the `src/build/lock.rs` header (`features = ""`).

All three are stale. `avif` has been default since SPEC-102 (DEC-081), so a default build writes
`"avif"` today, and `"avif,svg"` after this spec. DEC-058's key list also names
"(`avif`, `heic`, `webp-lossy`)".

### The completeness test: option (a), with a single table

Recommended: **(a)**. `feature_signature()` is built from one table,
`KEYED_FEATURES: &[(&str, bool)] = &[("avif", cfg!(feature = "avif")), …]`, plus
`BYTE_NEUTRAL_FEATURES = &["display", "watch"]`. A unit test in `src/build/cache.rs` parses
`include_str!("../../Cargo.toml")` with `toml` (already a normal dependency). It fails when a
`[features]` key other than `default` is in neither list, or in both, or when a listed name is
not a Cargo feature.

A typo in a `cfg!(feature = "…")` literal is caught by rustc's default `unexpected_cfgs` check.
CI's clippy runs with `-D warnings`. Expected but not driven at frame: build drives it.

Driven on the scratch copy (`cargo test --release --locked --lib`):

```
baseline: every_cargo_feature_is_keyed_or_byte_neutral ... ok
+ `fake-codec = []` in Cargo.toml:
  every_cargo_feature_is_keyed_or_byte_neutral ... FAILED
  Cargo.toml features in neither KEYED_FEATURES nor BYTE_NEUTRAL_FEATURES: ["fake-codec"]
- ("svg", …) dropped from KEYED_FEATURES:
  feature_signature_is_sorted_and_reflects_this_build ... FAILED   (left: false, right: true)
  every_cargo_feature_is_keyed_or_byte_neutral ... FAILED
  Cargo.toml features in neither KEYED_FEATURES nor BYTE_NEUTRAL_FEATURES: ["svg"]
```

(The second failure comes from adding `assert_eq!(sig.contains("svg"), cfg!(feature = "svg"))` to
the existing signature test.)

Why not (b), deriving the signature in `build.rs` from `CARGO_FEATURE_*`:
- The repo has no build script. This adds one, so every build compiles and runs it.
- It still needs the byte-neutral list, so a list still exists.
- `CARGO_FEATURE_WEBP_LOSSY` has to be mapped back to `webp-lossy`.
- It makes the required test vacuous. A feature can no longer be "in neither list", so the
  acceptance test has nothing to fail on.

Its one advantage is real: forgetting fails safe, as over-invalidation. But (a) gets a red test
for the same mistake.

Wasm and lean:
- `src/build` is `#[cfg(not(target_arch = "wasm32"))]` (`src/lib.rs:74`), and `just wasm-test`
  runs only `tests/wasm_roundtrip.rs`. Neither option compiles for wasm or changes the wasm
  bundle.
- The lean CI leg (`cargo test --no-default-features`) runs the unit test with every keyed feature
  off. The test reads names, not states, so it passes there too.

### The epoch's shape

- **Constant:** `pub const OUTPUT_EPOCH: u32 = 1;` in `src/build/cache.rs`, next to
  `CACHE_SCHEMA_VERSION`. It starts at 1, and 0 means "this lockfile predates the epoch". It never
  resets at a version bump.
- **Recorded digest:** `pub const OUTPUT_EPOCH_GOLDEN_DIGEST: &str`, the corpus digest the epoch
  was recorded against. See the next section.
- **Key tags:** tag 8 is `OUTPUT_EPOCH.to_le_bytes()` and tag 9 is the recorded digest. Both are
  absorbed inside `compute_key_with_schema`, after tag 7, so `compute_key`'s signature does not
  change. `cache_key_for` (`src/cli/build.rs:889`) and its read path are untouched, so there is
  **no overlap with SPEC-158**.
- **Lockfile:** `[env] output_epoch = 1` (`LockEnv::output_epoch: u32`, `#[serde(default)]`).
- **Compatibility, both directions (driven):**
  - **New binary, old lockfile** (0.8.2 wrote it, no `output_epoch`). The patched `--check`
    parses it (the serde default gives 0) and reports key drift:
    `drift: "dist/grayscale_photo_leica.png": inputs changed (key 3bb22c26aca1 → 9b0a36ff4972)`,
    exit 7. Without `#[serde(default)]` it would be a parse error, exit 2.
  - **Old binary, new lockfile.** Homebrew 0.8.2's `build --check` and `build --frozen` both fail:
    `error: could not parse build lockfile: TOML parse error at line 7, column 1 … unknown field
    \`output_epoch\`, expected one of \`crustyimg_version\`, \`target\`, \`features\``, exit 2.
    A plain 0.8.2 `build` rewrites the lockfile without the field, exit 0. (An earlier run that
    did a plain `build` first looked like a pass, because the rewrite removed the field before
    `--check` read it.)
- **No lockfile version bump.** `LockEnv` and `BuildLock` are `deny_unknown_fields`, and serde
  rejects the unknown field before the `version` gate runs. So `version = 2` would change nothing
  for old readers: they still exit 2 with the parse error above. New readers would gain a v1
  branch for nothing. DEC-059's revisit note says an `[env]` field is "a schema bump". The
  amendment should record why it is not one here.
- **No cache schema bump needed.** Tags 8 and 9 move every key, so every existing entry is already
  a miss. Keep the three numbers separate:
  - `CACHE_SCHEMA_VERSION` versions the cache's own logic and entry frame.
  - `SUPPORTED_LOCK_VERSION` versions the lockfile's syntax.
  - `OUTPUT_EPOCH` versions the bytes the pixel and codec path produces.

  They change for different reasons and at different rates. E11 (per-output diagnostics in the
  entry frame) does need schema 2, and it can take it later at no extra cost to users. See
  maintainer question 4.

### The golden tie

- **Digest.** It covers every committed `tests/fixtures/recipe_corpus/*.output` (all three
  targets). Files are taken sorted by name, CRLF is normalized to LF and `#` comment lines are
  dropped. Each file contributes its name and body, each length-prefixed. The test reads the
  committed files and regenerates nothing, so the digest is the same on every OS even though the
  goldens are per target. The CRLF normalization is the same as `read_text` in
  `tests/recipe_corpus_output.rs`.
  - Windows is not driven: a Windows checkout may write CRLF.
  - `.golden` files are left out on purpose: they pin canonical recipe TOML, which `recipe_hash`
    already puts in the key.
- **Test** (`golden_corpus_matches_the_recorded_epoch`): the digest equals
  `OUTPUT_EPOCH_GOLDEN_DIGEST`. On a mismatch it fails with "bump OUTPUT_EPOCH and record digest
  <new>". Driven:

  ```
  baseline (digest 9f39151a…11ec8 recorded): ... ok
  NC3: v1_resize_max.linux-x86_64.output sha256=d… → e…, nothing else:
    golden_corpus_matches_the_recorded_epoch ... FAILED
    the golden corpus changed under OUTPUT_EPOCH 1: bump OUTPUT_EPOCH and record digest d6a309e1…23ccb8
  NC4: same change, only the recorded digest updated:
    golden_corpus_matches_the_recorded_epoch ... ok        ← a one-tree test cannot see this
  ```

- **Why NC4 is still safe.** The recorded digest is key tag 9, so re-recording it moves every key
  even when the number stays put. The cheat costs the review trail, not correctness.
- **Making NC4 red needs the base.** A CI step: if `git diff --quiet <base> --
  'tests/fixtures/recipe_corpus/*.output'` fails, the diff of `src/build/cache.rs` against the
  base must change the `pub const OUTPUT_EPOCH: u32` line. Driven in a scratch git repo:

  ```
  NC4 (golden + digest only):
    error: tests/fixtures/recipe_corpus/*.output changed since base but OUTPUT_EPOCH did not
    exit 1
  golden + digest + epoch bump:
    goldens changed, epoch bumped: ok
    exit 0
  ```

  The base is the PR's base SHA on `pull_request`, and `github.event.before` on a push to `main`.
  Design fixes the checkout depth.
- **What the tie cannot see:**
  - **Lossy JPEG, WebP and AVIF bytes.** The goldens pin pixels for all 22 recipes, and bytes only
    for the PNG and lossless-WebP rows. The review-duty clause is the only guard today. A cheap
    mechanical guard exists: `jpeg`/`webp-lossy`/`avif` byte rows pinned on **one** CI target.
    Within-machine determinism is established (STAGE-021; SPEC-123 for AVIF across thread
    counts), but a runner-hardware change could still flake it (CPU-feature dispatch). Not
    driven: question 3.
  - **A `Cargo.lock` bump of an encoder, decoder or resize crate.** The tie catches it only when a
    pinned golden moves. Otherwise only the review duty guards it. A cheap partial form exists: a
    test that records `(name, version)` from `Cargo.lock` for a named list of byte-affecting
    crates next to the epoch, and fails when one moves without a bump. It covers `--locked`
    builds only (Homebrew, cargo-dist, `cargo install --locked`). E02 rejected the full
    fingerprint because an unlocked install floats, and that limit stands. Raised only as a
    question (3), not re-opened.
  - **A decode change on any input format.** The corpus fixtures are seeded raw samples, so no
    decoder runs at all. Every decode change is invisible to the tie: zune-jpeg, png, image-webp,
    `re_rav1d`, resvg, RAW previews, libheif. Only the review duty guards it.

### The upgrade cost

- **Today, at every release.** The key holds `CARGO_PKG_VERSION`, so every release already moves
  every key. Driven with the cargo-installed 0.7.0 and Homebrew 0.8.2:
  `drift: "dist/grayscale_photo_leica.png": inputs changed (key 269dda7c61f2 → 3bb22c26aca1)`,
  `error: check not satisfied`, exit 7.
- **At 0.9.0.** `--check` exits 7 on every output on the first run after upgrading, as it already
  does at every release. `svg` and the epoch add no extra invalidation for release users. The
  one-time cache rebuild is the one the version bump already causes. For `main`-tracking users
  (the D2 class), each epoch bump now causes one too, which is the point.
- **The message is not clear.** It says "inputs changed" when only the tool changed. Both lockfiles'
  `[env]` are in hand at diff time, so `--check` could say "written by crustyimg 0.8.2 (features
  avif, epoch 0); this is 0.9.0 (features avif,svg, epoch 1): every key moves, run `crustyimg
  build` once and commit the lockfile". Question 2.
- **What B4's migration note must carry:**
  - After upgrading, run `crustyimg build` once and commit the refreshed lockfile; until then
    `build --check` exits 7 on every output.
  - The cache rebuilds once.
  - A crustyimg 0.8.x or older then refuses the new lockfile with exit 2 (`unknown field
    output_epoch`), so upgrade a CI's pinned crustyimg in the same change.
  - Use `cargo install --locked` (E02).

### Docs that state the key's composition or the `[env]` fields

- `docs/cli-reference.md:473-475`: the lockfile paragraph names `[env]` as "crustyimg version,
  `arch-os`, and features". Add the output epoch.
- `src/build/cache.rs`:
  - module doc, "What is in the key" (lines 22-27);
  - `compute_key` doc (lines 247-259);
  - `feature_signature` doc (`""` is stale);
  - `CACHE_SCHEMA_VERSION` doc (what it is for, versus the epoch).
- `src/build/lock.rs`:
  - header example `[env]` (lines 9-13, `features = ""` is stale);
  - "Pin the robust" prose (lines 26-29);
  - `LockEnv` doc and field docs (`""` is stale);
  - `current_target` doc ("the tool version and feature set live in the pinned key").
- DEC-058:
  - the key list (lines 112-124: add `svg`, the epoch and the digest; "(`avif`, `heic`,
    `webp-lossy`)");
  - the summary at line 46;
  - the "Negative" bullet that names the schema version as the escape hatch (line 224). The epoch
    is now that hatch for bytes.
- DEC-059:
  - line 44 (`{crustyimg_version, target, features}`);
  - the revisit trigger at line 195 ("a schema bump"), which needs a note that this field is not
    one, and why.
- `tests/fixtures/recipe_corpus/README.md` "Running and blessing" and "Rules": a re-bless bumps
  `OUTPUT_EPOCH` and re-records the digest.
- `RELEASING.md` states neither the key nor `[env]` (`grep -n -iE 'cache|lockfile|epoch'`: no
  hits). Recommend one checklist line: the epoch is not reset at a release.
- `docs/api-contract.md:716` mentions only that the key covers asset content. It does not list the
  composition, so no change is needed.
- Not docs, but stale with the rest: the DEC-058 summary in `docs/specs-index.md`, if the
  generator copies it. Design checks.

**Drafted AGENTS.md sentence** (a recommendation for design; §11 or §15 "During build"):

> **Output epoch.** Any change that can move an output's bytes bumps `OUTPUT_EPOCH` in
> `src/build/cache.rs` in the same PR, whether or not a golden catches it. That includes an encoder
> or decoder setting, a pixel step's maths, and a `Cargo.lock` bump of a codec, resize or SVG
> crate. The goldens see pixels and two lossless encoders, never lossy bytes or decoders. A
> reviewer who cannot rule a byte change out asks for the bump: a needless bump costs one cache
> rebuild, and a missed one serves stale outputs.

### Negative controls (each must go red)

- **Drop `svg` from the signature table:**
  - the completeness test goes red (driven, quoted above);
  - the signature test goes red (driven);
  - the D1 integration test goes red. Not driven at frame; the binary-level equivalent was:
    unpatched binaries give warm exit 0, patched ones exit 6.

  Design note for that test: two binaries cannot run in one `cargo test`. The test can be
  `#[cfg(not(feature = "svg"))]` in `tests/build_cache.rs`, so it runs in the lean CI leg. It
  seeds `.crustyimg/cache` at the key a default build computes (the signature from the table with
  `Cargo.toml`'s `default` set), runs the binary on the SVG fixture, and asserts exit 6 and
  "0 cached". With `svg` dropped, the seeded key equals the lean binary's own key, so it hits and
  exits 0. Design must prove the seeded key equals what a real default build writes: a
  default-leg companion that reads a real build's lockfile `key`.
- **Add a fake feature to `Cargo.toml`:** the completeness test goes red (driven: `["fake-codec"]`).
- **Change a golden without an epoch bump:** the tie goes red (driven, NC3).
- **Change a golden and only the recorded digest:** the one-tree tie stays green (driven, NC4).
  The base-diff CI step goes red (driven), and the key moves through tag 9. Design adds a unit
  row: flip `OUTPUT_EPOCH_GOLDEN_DIGEST` and the key changes, like the existing schema-version
  row.
- **Extra rows for design:**
  - flip `OUTPUT_EPOCH` and the key changes;
  - an old lockfile without `output_epoch` parses (serde default) and drifts with exit 7;
  - a lockfile with an unknown `[env]` field still fails (`deny_unknown_fields` is kept).

### Sizing

**S.** The code change is about 40 lines in `src/build/cache.rs` and `src/build/lock.rs`, which the
scratch patch shows. Most of the work is tests and docs:
- the completeness test;
- the tie test and its CI base-diff step;
- the D1 lean-leg integration test;
- the lockfile compatibility rows;
- two DEC amendments, the AGENTS sentence, cli-reference and the corpus README.

The CI step is the only workflow change. Question 2, the drift message, adds XS if taken. Design
and build are separate cycles: the DEC amendments and the D1 test's seeded-key proof need a design
pass.

### Scope

In:
- `svg` in the signature, through a `KEYED_FEATURES` table;
- `BYTE_NEUTRAL_FEATURES`;
- `OUTPUT_EPOCH` and the recorded corpus digest in the key (tags 8 and 9);
- `[env] output_epoch` with a serde default;
- the completeness test;
- the golden tie test and the CI base-diff step;
- the D1 integration test;
- lockfile compatibility tests;
- the doc list above, the DEC-058 and DEC-059 amendments (recommended content, written at design),
  and the AGENTS.md sentence;
- the CHANGELOG Unreleased line (design).

Out: see "Out of scope" below.

### Rough build file list

- `src/build/cache.rs`
- `src/build/lock.rs`
- `src/cli/build.rs`, only if question 2 is taken (the drift message; not `cache_key_for`)
- `tests/output_epoch.rs` (new), or a section of `tests/recipe_corpus_output.rs`
- `tests/build_cache.rs` (the D1 lean-leg test)
- `tests/build_lock.rs` (compatibility rows)
- `.github/workflows/ci.yml` and a small `scripts/check-output-epoch.sh` (the base-diff step)
- `tests/fixtures/recipe_corpus/README.md`
- `docs/cli-reference.md`
- `AGENTS.md`
- `CHANGELOG.md` (Unreleased)
- `decisions/DEC-058-…`, `decisions/DEC-059-…` (amendments)
- `RELEASING.md` (one line)

### Open maintainer questions

1. **The tie as worded cannot be met by a one-tree test.** "Change a golden, update only the
   digest" passes any test that reads only the current tree (driven: NC4 green).
   **Recommend:** both of these, and accept the bar as met by the pair:
   - (A) put the recorded digest in the key (tag 9), so the cheat still invalidates every cache;
   - (B) the CI base-diff step, which goes red on it (driven).
2. **Should `--check` name a tool change as one?** Today a version, feature or epoch change prints
   "inputs changed (key a → b)" on every output, and this is the first thing every 0.9.0 user
   sees. **Recommend:** in scope, XS. When the two `[env]` blocks differ in `crustyimg_version`,
   `features` or `output_epoch`, print one line naming the change and the refresh command, before
   the per-output drift lines. The exit code is unchanged.
3. **Guards for what the tie cannot see.**
   - (a) Lossy-byte rows pinned on one CI target.
   - (b) A recorded `(crate, version)` list from `Cargo.lock` for byte-affecting crates.

   **Recommend:** neither in B3, which keeps the blocker tight. File both as one unscheduled
   STAGE-063 item (filed by this frame). (b) is the cheaper and the more valuable, since a
   `cargo update` is the likeliest silent byte change.
4. **`CACHE_SCHEMA_VERSION`.** DEC-058 says to bump it when the key's composition changes, but
   tags 8 and 9 already invalidate every entry. **Recommend:** no bump in B3. Amend DEC-058: the
   bump is for the cache's own logic and frame, and a composition change that moves every key
   needs no bump. E11 takes schema 2 when its entry-frame change lands.

### Findings outside this spec

- Filed in STAGE-063 (unscheduled): byte guards the output epoch cannot see (question 3).
- Not filed, because they are in this spec's scope: the stale `""` doc comments (doc list) and the
  drift message (question 2; file it if declined).
- Not filed, for B4: the migration note content above. B4's row already lists "a one-time cache
  invalidation".

## Inputs

- **Files to read:** `path/to/file.ext` — why
- **External APIs:** <name, docs link, auth>
- **Related code paths:** `src/some/module/`

## Outputs

- **Files created:** `path/to/new.ext` — purpose
- **Files modified:** `path/to/existing.ext` — what changes
- **New exports:** <names and signatures>
- **Database changes:** <migrations>

## Acceptance Criteria

Testable outcomes. Cover happy path, error cases, edge cases.

- [ ] Criterion 1 (testable)
- [ ] Criterion 2 (testable)

## Failing Tests

Written during **design**, BEFORE build. The implementer's job in
**build** is to make these pass.

- **`path/to/test.file`**
  - `"test description 1"` — asserts: ...

## Implementation Context

*Read this section (and the files it points to) before starting
the build cycle. It is the equivalent of a handoff document, folded
into the spec since there is no separate receiving agent.*

### Decisions that apply

- `DEC-NNN` — <one-line summary of why this matters here>
- `DEC-MMM` — <one-line summary>

### Constraints that apply

These constraints apply to the paths touched by this task (see
`/guidance/constraints.yaml` for full text):

- `constraint-id-1` — <one-line summary>
- `constraint-id-2` — <one-line summary>

### Overlap with other open work

Design writes this map from the other work's actual file lists, never from their specs or from
memory: `gh pr list --state open --json number,title,files` and `git branch -r` (diff each pushed
feature branch against `main`). Record the date and time it was taken. Open PRs keep changing, so
the build re-runs both commands at its Step 0 and records any file the map missed.

- `PR #NNN` (`<branch>`) — touches `<file>` that this spec also touches; <how they meet>
- (or: none, as of <date time>)

### Prior related work

- `SPEC-YYY` (shipped) — <one-line summary, if relevant>
- `PR #NNN` — <link, if relevant>

### Out of scope (for this spec specifically)

- `--check` reading the tree, or not writing outputs (the separate STAGE-063 entry). The
  cache-backed `--check` stays the default, and nothing detects CI (maintainer, 2026-12-13).
- SPEC-158: the lockfile size contract and hash-one-read-encode-another. `cache_key_for`'s read
  path is not touched; the epoch is absorbed inside `compute_key_with_schema`.
- A git revision or a full dependency fingerprint in the key (reconciliation E02). A
  `Cargo.lock` crate-list pin and lossy-byte goldens are question 3, filed separately.
- Cross-target byte identity: it stays per target, and `--strict` behaviour does not change.
- `CACHE_SCHEMA_VERSION` 2 and E11's per-output diagnostics in the entry frame.
- The version bump, the CHANGELOG `[0.9.0]` section and the migration note (B4).
- A lockfile `version` bump (see "The epoch's shape").

## Notes for the Implementer

Gotchas, style preferences, reuse opportunities.

---

## Build Completion

*Filled in at the end of the **build** cycle, before advancing to verify.*

- **Branch:**
- **PR (if applicable):**
- **All acceptance criteria met?** yes/no
- **New decisions emitted:**
  - `DEC-NNN` — <title> (if any)
- **Files this diff touches** — **list every one**, with a phrase on what changed
  in each. Not "src/foo and tests": the enumeration is what a verify cycle diffs
  the real change against, and what tells you whether every affected `DEC-*` has
  the path in its `affected_scope`. SPEC-122's Deviations claimed "`src/operation`
  and `tests/` only" and was wrong by two `scripts/` files, which left
  `affected_scope` blind; SPEC-124's build added this section by hand after that
  lesson and still listed 8 of its 9 files. It is a checklist because it is easy
  to get wrong from memory — build it from `git diff --name-only`, not recall.
  - `path/to/file` — <what changed>
- **Deviations from spec:**
  - [list]
- **Follow-up work identified:**
  - [any new specs for the stage's backlog]

### Build-phase reflection (3 questions, short answers)

Process-focused: how did the build go? What friction did the spec create?

1. **What was unclear in the spec that slowed you down?**
   — <answer>

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — <answer>

3. **If you did this task again, what would you do differently?**
   — <answer>

---

## Reflection (Ship)

*Appended during the **ship** cycle. Outcome-focused reflection, distinct
from the process-focused build reflection above.*

1. **What would I do differently next time?**
   — <answer>

2. **Does any template, constraint, or decision need updating?**
   — <answer>

3. **Is there a follow-up spec I should write now before I forget?**
   — <answer>
