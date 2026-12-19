---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes Claude plays every role. The context normally
# in a separate handoff doc lives in the ## Implementation Context
# section below.

task:
  id: SPEC-171
  type: bug                        # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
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
  implementer: claude-sonnet-5-5   # usually same Claude, different session
  created_at: 2026-12-17

references:
  decisions: [DEC-058, DEC-059, DEC-081, DEC-054, DEC-015, DEC-101]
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
    - cycle: design
      agent: claude-opus-5-5
      interface: claude-code
      tokens_total: 9191626
      tokens_breakdown:
        input: 126
        output: 65934
        cache_creation: 196349
        cache_read: 8929217
      estimated_usd: 7.34
      note: "measured after the design push from the session JSONL, deduped by message.id (max output_tokens); 63 messages, no subagents; Opus $5/$25, cache_creation x1.25, cache_read x0.10"
    - cycle: build
      agent: claude-sonnet-5-5
      interface: claude-code
      tokens_total: 16986260
      tokens_breakdown:
        input: 186
        output: 69070
        cache_creation: 223089
        cache_read: 16693915
      estimated_usd: 6.88
      note: "re-measured at ship over the whole session (was $6.44, taken before the last docs push); 93 messages, no subagents; deduped by message.id (max output_tokens); Sonnet $3/$15, cache_creation x1.25, cache_read x0.10"
    - cycle: verify
      agent: claude-opus-5-5
      interface: claude-code
      tokens_total: 10815410
      tokens_breakdown:
        input: 144
        output: 52894
        cache_creation: 193608
        cache_read: 10568764
      estimated_usd: 7.82
      note: "measured at ship over the whole session (the build-time figure of $7.22 was taken before its last turn); 68 messages, no subagents; deduped by message.id (max output_tokens); Opus $5/$25, cache_creation x1.25, cache_read x0.10"
    - cycle: punchlist
      agent: claude-sonnet-5-5
      interface: claude-code
      tokens_total: 4914211
      tokens_breakdown:
        input: 114
        output: 20157
        cache_creation: 86985
        cache_read: 4806955
      estimated_usd: 2.07
      note: "measured at ship over the whole session (reported $1.99); 54 messages, no subagents; deduped by message.id (max output_tokens); Sonnet $3/$15, cache_creation x1.25, cache_read x0.10"
    - cycle: ship
      agent: claude-sonnet-5-5
      interface: claude-code
      tokens_total: 1920951
      tokens_breakdown:
        input: 44
        output: 12488
        cache_creation: 80238
        cache_read: 1828181
      estimated_usd: 1.04
      note: "this session, measured after its push from the session JSONL; 22 messages, no subagents; deduped by message.id (max output_tokens); Sonnet $3/$15, cache_creation x1.25, cache_read x0.10"
  totals:
    tokens_total: 51774132
    estimated_usd: 31.42
    session_count: 6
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

All four answered by the maintainer on **2026-12-17**, each as the frame recommended:

1. **Answered 2026-12-17:** the tie is met by the pair. (A) The recorded digest goes into the key (tag 9). (B) A CI step in a required check fails when a golden changed against the base but `OUTPUT_EPOCH` did not.
2. **Answered 2026-12-17:** in scope, XS. `--check` prints one line naming a tool change (`crustyimg_version`, `features`, `output_epoch`) before the per-output drift lines, and the exit code stays 7. `--frozen` is covered if it reaches the same path (it does: a clap alias).
3. **Answered 2026-12-17:** no extra byte guards in B3. Lossy-byte goldens and a `Cargo.lock` crate list stay in the unscheduled STAGE-063 item. The AGENTS.md review duty is the guard for 0.9.0.
4. **Answered 2026-12-17:** no `CACHE_SCHEMA_VERSION` bump. Amend DEC-058: the schema is for the cache's own logic and entry frame, a key-composition change that already moves every key needs no bump, and schema 2 stays reserved for E11.
5. **Answered 2026-12-17 (design's open question):** keep the `--diff-filter=a` exemption. An added golden needs no epoch raise; a changed, deleted or renamed one does, and an added golden still moves every key through the digest.

The questions as the frame asked them:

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

## Design

Designed 2026-12-17 on `89a7a951` (`main`). Everything driven here ran on macOS 26 / aarch64. Linux
and Windows are argued, never run; each such claim says so.

The prototype that the driven rows below come from was a scratch copy of `main` (`git archive`)
with the frame's patch plus the design calls here. It lives only in the design session's
scratchpad. Nothing from it is committed.

### Call 1: the D1 tests seed "this build plus or minus `svg`", never "the default build"

The frame's plan was to seed the lean leg's cache at the key a **default** build computes. That
test cannot fail on `main`. The lean leg is `--no-default-features`, so `avif` is off there as
well as `svg`. On `main` the lean signature is `""` and the default one is `"avif"`, so the
seeded key misses even though `svg` is unkeyed, and the test passes for the wrong reason.

The condition D1 is about is two binaries that differ **only** in `svg`. So each test computes
the key of this build's own keyed features with `svg` added or removed:

- `cache::KEYED_FEATURES` is public: `(name, compiled_in)` rows.
- `cache::signature_of(names)` is public. It keeps only the names that are in `KEYED_FEATURES`,
  then sorts, dedups and comma-joins them. `feature_signature()` is
  `signature_of(the rows with compiled_in = true)`. So the signature format has one
  implementation, shared by the binary and the tests.
- The test's key is `compute_key(crustyimg::version(), &signature_of(enabled ± "svg"),
  &recipe_hash(&recipe), None, "svg", &hash_bytes(svg_bytes))`. That is the binary's own key when
  the manifest's `name` leaves the format to the source. With the default `{stem}.{ext}` and no
  `format` in the recipe, the plan is `Preserve`, so `target_recipe_hash` equals `recipe_hash`.
  `target_recipe_hash_matches_recipe_hash_for_watermarkfree_recipe` already pins that.
- No digest is hard-coded, so nothing rots. A version bump, an epoch bump or a new keyed
  feature changes both sides together.

**The reality anchor.** The required-leg test first runs a real build and asserts the derived
own key appears verbatim in the written lockfile. That proves the derivation equals what the
binary computes, so the seeded "minus `svg`" key is the real twin's key. It is not just a value
the test made up.

**Where they run.** The required checks are only the three `build / test / clippy / fmt (<os>)`
legs, all with default features (checked: `gh api …/branches/main/protection/required_status_checks`).
- FT-7 is D1 as reported: a no-`svg` build must not reuse an `svg` build's entry. It is
  `#[cfg(not(feature = "svg"))]`, so it runs only in the `lean` job. **That job is advisory, not
  required.**
- FT-8 is the closest required guard. It is `#[cfg(feature = "svg")]` and runs on all three
  required legs. An `svg` build seeds the key of its no-`svg` twin with a 3×5 marker PNG, runs,
  and asserts a miss and a real raster. It is the mirror of D1, and it fails on exactly the same
  defect: the two keys are equal.

Driven on the prototype. RED is the copy with the `("svg", …)` row removed from
`KEYED_FEATURES`, which is `main`'s keying of `svg` exactly:

```
patched, --no-default-features:  a_build_without_svg_does_not_reuse_an_svg_builds_entry ... ok
patched, default:                an_svg_build_does_not_reuse_a_no_svg_builds_entry ... ok
svg row dropped, --no-default-features:
  a_build_without_svg_does_not_reuse_an_svg_builds_entry ... FAILED
  assertion `left == right` failed: a no-svg build must fail on an SVG whatever the cache holds:
  built 1 target, 1 output (1 cached, 0 rebuilt)
svg row dropped, default:
  an_svg_build_does_not_reuse_a_no_svg_builds_entry ... FAILED
  a no-svg build's entry was reused:
  built 1 target, 1 output (1 cached, 0 rebuilt)
```

On `main` itself both tests fail to compile (`KEYED_FEATURES` and `signature_of` do not exist).
That is a wrong-reason red. The behavioural red is the dropped-row copy above.

A cold no-`svg` build of one SVG prints `built 1 target, 0 outputs (0 cached, 0 rebuilt), 1 failed`
and exits 6 (driven). The frame's "1 output … 1 failed" came from a two-source manifest.

**The fixture is written by the test.** Both committed SVG fixtures contain `<text>`, and text
depends on fonts, which differ by OS (`svg_font_family`'s CI step installs one on Linux). The
D1 tests write a text-free SVG instead:
`<svg xmlns="http://www.w3.org/2000/svg" width="40" height="30"><rect width="40" height="30" fill="#3a7"/></svg>`.
The prototype used `rect_text_40x30.svg`. The inline SVG was not driven.

### Call 2: the digest, its normalization, and the bless path

**`corpus_digest(files: &[(String, String)]) -> String`** is a function in
`tests/recipe_corpus_output.rs`. Its input is `(file name, file text)` pairs, so the
normalization can be tested without touching the disk:

1. Sort the pairs by file name, compared as bytes.
2. Normalize each text: split it with `str::lines()`, which strips one `\n` or `\r\n` per line;
   drop every line that starts with `#`; then join each remaining line with a trailing `\n`.
3. SHA-256 over, for each file in order: `u64 LE len(name) ‖ name ‖ u64 LE len(body) ‖ body`.
   Lowercase hex.

`corpus_files()` reads every `*.output` directly in `tests/fixtures/recipe_corpus/` with
`read_dir`. That list is derived, never literal, so a new target's file is in the digest
automatically.

- **Windows.** No `.gitattributes` exists, and `windows-latest` checks out with
  `core.autocrlf=true`, so the goldens arrive with CRLF there. Step 2 makes CRLF and LF digest
  the same. FT-6 proves it on any OS by digesting the same files with every `\n` turned into
  `\r\n`. Not run on Windows.
- **Comment lines** are dropped because the bless header names the bless command. Rewording it
  must not move every cache key.
- **Driven** (macOS, a Python model of the three steps): 66 files, digest
  `9f39151a002a99f8ae27b608579ec5000e401915a8147c59219a89dd0cc11ec8`. The CRLF-converted copy
  gives the same value. This equals the frame's recorded digest, so the frame used this layout.
  Build records whatever the Rust test computes. If that differs from this value, build reports
  why.

**The bless path.** The tie test's failure message is the path. Libtest prints a failing test's
output and hides a passing one's (HANDOFF trap 11), so a message printed by the `--ignored bless`
run would be invisible without `--nocapture`. The flow:

1. Run `CRUSTYIMG_BLESS=1 cargo test --test recipe_corpus_output -- --ignored bless` (unchanged).
   It writes this target's goldens. After writing, it also prints
   `golden corpus digest is now <hex>; record it in OUTPUT_EPOCH_GOLDEN_DIGEST and raise OUTPUT_EPOCH to <N+1>`.
   That line is a convenience only, and is visible with `--nocapture`.
2. Run `cargo test --test recipe_corpus_output`. FT-5 fails with
   `the golden corpus changed under OUTPUT_EPOCH <N>: raise OUTPUT_EPOCH to <N+1> and set OUTPUT_EPOCH_GOLDEN_DIGEST to "<hex>" in src/build/cache.rs`.
   The same failure appears after pasting another target's file from a CI dump block, so every way
   a golden changes ends at the same message.
3. Edit both constants, and the test goes green.

Adding a recipe adds `.output` files, so the digest moves. FT-5 then asks for the new digest, and
the message asks for an epoch raise too. The CI step does **not** require that raise for an added
file (Call 3), so raising it is the author's choice. An unraised epoch is safe: tag 9 still moves
every key.

**Build drives the next user's path** (HANDOFF trap 14): change one `sha256=` in one golden by hand,
run step 2, paste the message into Build Completion, apply it, and record the green run.

### Call 3: the CI step

- **Job and leg.** The step goes in the `check` job of `.github/workflows/ci.yml`, named
  `Output epoch moves with the goldens`, with `if: matrix.os == 'ubuntu-latest'`. That leg is
  `build / test / clippy / fmt (ubuntu-latest)`, which is a **required** check. The step reads
  only committed files, so one leg is enough. It is not gated on `needs.changes.outputs.code`
  and runs on every push and PR, because it costs one `git diff`.
- **Checkout depth.** The `check` job's `Checkout` step gains `with: fetch-depth: 2`, on all three
  legs. That fetches one more commit and leaves `Swatinem/rust-cache` unaffected.
- **The base:**
  - On `pull_request`, `actions/checkout` checks out the merge commit, whose first parent is the
    base branch's tip. The base is `HEAD^1`. The step first requires `HEAD^2` to exist, so a
    non-merge checkout errors instead of diffing the wrong pair. Using `HEAD^1` rather than
    `github.event.pull_request.base.sha` matters: the event's base SHA can be older than the tip
    the merge was made on. Then a `main` commit that raised the epoch would show in the diff and
    hide a PR that changed a golden without raising it.
  - On a `push` to `main`, **compare against `github.event.before`**. The step fetches it with
    `git fetch --no-tags --depth=1 origin "$BEFORE"`. Why compare rather than skip: design and
    ship bookkeeping push straight to `main` with no PR (AGENTS §13), so a push is the only place
    such a change is seen. It **skips, printing the reason**, only when `before` is empty, is all
    zeros (a branch creation), or can't be fetched (a force-push removed it). A red result on a
    push is after the fact, but it marks `main` red where everyone sees it.
- **Step-level env:** `EVENT: ${{ github.event_name }}` and `BEFORE: ${{ github.event.before }}`.
  Every command in the step reads them, and neither changes any command's behaviour (trap 16).
- **The script**, `scripts/check-output-epoch.sh <base>`, is POSIX `sh`. It is driven below, and
  build commits it as prototyped:
  - Changed goldens are `git diff --name-only --diff-filter=a <base> HEAD -- 'tests/fixtures/recipe_corpus/*.output'`,
    which is every change except an added file. An added golden is a new recipe and moves no
    existing output (the corpus README already says a new file "is not a re-bless"). A
    modification, deletion or rename does need the raise.
  - The output is assigned first and then checked (trap 15), so a failed diff errors and never
    reads as "nothing changed".
  - The epoch at each revision is read with
    `git show <rev>:src/build/cache.rs | sed -n 's/^pub const OUTPUT_EPOCH: u32 = \([0-9][0-9]*\);$/\1/p'`.
    HEAD's value must be all digits, or the step errors. A missing base value reads as 0, since
    the base predates the epoch. The step passes only if HEAD's epoch is **greater than** the
    base's, so lowering the epoch fails too.
  - It does not read the digest. A golden change that re-records only the digest (NC4) is exactly
    the case this step exists for.

Script rows, driven in a scratch git repo (macOS `/bin/sh`):

```
R1 nothing changed                 → "no existing recipe golden changed since <base>", exit 0
R2 golden changed, no raise        → "error: recipe goldens changed, so OUTPUT_EPOCH in src/build/cache.rs must be above the base's: it is 1 here and 1 at the base." then "       If the base raised it since this branch was cut, merge the base first. Then set it to 2.", exit 1
R3 golden + raise 1→2              → "OUTPUT_EPOCH 1 -> 2: ok", exit 0
R4 golden + epoch lowered 1→0      → "… it is 0 here and 1 at the base." … "Then set it to 2.", exit 1
R5 new golden file only            → "no existing recipe golden changed", exit 0
R6 golden + `= 1 + 1;` (unparsable) → "error: cannot read OUTPUT_EPOCH from src/build/cache.rs at HEAD (got '')", exit 1
R7 base not a revision             → "fatal: bad revision 'deadbeef'" + "error: could not diff against deadbeef", exit 1
R8 golden deleted, no raise        → "… it is 1 here and 1 at the base." … "Then set it to 2.", exit 1
```

Linux `dash` was not run. Build runs R1–R8 with `dash` if it has one, or verify runs them on the CI
log's runner.

The workflow step (build writes it as given):

```yaml
      - name: Output epoch moves with the goldens
        if: matrix.os == 'ubuntu-latest'
        shell: bash
        env:
          EVENT: ${{ github.event_name }}
          BEFORE: ${{ github.event.before }}
        run: |
          set -euo pipefail
          if [ "$EVENT" = "pull_request" ]; then
            if ! git rev-parse -q --verify HEAD^2 >/dev/null; then
              echo "::error::expected the pull request's merge commit at HEAD"
              exit 1
            fi
            base=$(git rev-parse HEAD^1)
          else
            if [ -z "$BEFORE" ] || [ "$BEFORE" = "0000000000000000000000000000000000000000" ]; then
              echo "no previous commit for this push ('$BEFORE'): skipping the output-epoch check"
              exit 0
            fi
            if ! git fetch -q --no-tags --depth=1 origin "$BEFORE"; then
              echo "previous commit $BEFORE cannot be fetched (force-push?): skipping the output-epoch check"
              exit 0
            fi
            base=$BEFORE
          fi
          scripts/check-output-epoch.sh "$base"
```

### Call 4: the `--check` line

`lock::tool_change(committed: &LockEnv, current: &LockEnv) -> Option<String>` names the fields
among `crustyimg_version`, `features` and `output_epoch` that differ, in that order. It returns
`None` when none do. A `target` difference is not a tool change: the cross-env rule already
handles it. `run_build` prints the line just after `lock::diff` and before the per-output lines.
`--frozen` and `--locked` are clap `visible_alias`es of `--check` (`src/cli/mod.rs:125-131`), so
they reach the same code. The exit code is unchanged: drift still returns `CheckFailed` (7). An
empty `features` prints as `none`, so a lean build's `""` reads as a word.

Driven: a lockfile written by Homebrew 0.8.2, checked by the prototype's default build. The
version is the same on both sides (`main` still says 0.8.2), so it is not listed:

```
$ crustyimg build --check            # prototype, against the 0.8.2-written lockfile
target #0: 1 input × r.toml → dist
built 1 target, 1 output (0 cached, 1 rebuilt)
note: the lockfile was written by a different crustyimg build (features avif → avif,svg, output epoch 0 → 1), so every output's key changed. If nothing else changed, run `crustyimg build` once and commit crustyimg.build.lock to refresh it.
drift: "dist/grayscale_photo_leica.png": inputs changed (key 3bb22c26aca1 → 9b0a36ff4972)
error: check not satisfied
  exit 7
$ crustyimg build --frozen           → the same note line, exit 7
$ (only [env] target edited to x86_64-linux) crustyimg build --check
built 1 target, 1 output (1 cached, 0 rebuilt)
lockfile crustyimg.build.lock is up to date
  exit 0                              # no note line
```

"If nothing else changed" is deliberate. A tool change moves every key, so it hides any real input
change behind it, and the line must not tell anyone to accept the drift blindly.

### Call 5: compatibility, both directions

- **New binary, old lockfile.** `LockEnv::output_epoch` is `#[serde(default)]`, so a lockfile with
  no `output_epoch` parses as epoch 0 and then drifts on every key (exit 7, with the note line).
  Driven above. FT-9 (parse) and FT-12 (drift and the line) guard it.
- **Old binary, new lockfile.** 0.8.2 refuses it:
  `unknown field \`output_epoch\`, expected one of \`crustyimg_version\`, \`target\`, \`features\``,
  exit 2 (driven with Homebrew 0.8.2's `build --check`). **No test in this repo can guard this**,
  because it is the behaviour of a binary already shipped. A fixture of the error text would be a
  description, not a guard (AGENTS §15, "a test that asserts a property of the defect"). So it is
  not an AC. It is recorded as a doc fact (Implementation Context, the docs list), and verify
  re-drives it with Homebrew 0.8.2 (macOS).
- **The guard that is in this repo:** FT-10 pins `deny_unknown_fields` on `LockEnv`. An unknown
  `[env]` field is still a parse error (exit 2). It is green on `main`, because it pins behaviour
  this spec keeps. It is listed because the next `[env]` field will rely on it.

### Call 6: `CACHE_SCHEMA_VERSION` stays 1; the epoch and digest are parameters of the inner function

`compute_key_with_schema` gains two parameters, `epoch: u32` and `golden_digest: &str`.
`compute_key` passes `OUTPUT_EPOCH` and `OUTPUT_EPOCH_GOLDEN_DIGEST`, so its signature and every
caller stay as they are, and `cache_key_for` is untouched. With the parameters, FT-3 can show that
each constant is load-bearing, the same way the existing schema row does (`at_schema`). Tags 8 and
9 are absorbed after tag 7.

## Acceptance Criteria

Each AC names its surface. "Lean" means `--no-default-features`.

- [x] **AC-1 (`build`, lean leg).** A no-`svg` build fails on an SVG source even when the cache
      holds an `svg` build's entry for it. It exits 6 and reports
      `0 outputs (0 cached, 0 rebuilt), 1 failed`. → FT-7
- [x] **AC-2 (`build`, required legs).** An `svg` build does not reuse its no-`svg` twin's entry.
      It reports `(0 cached, 1 rebuilt)` and writes the real raster, not the seeded marker. The
      key the test derives equals the key the real build writes to the lockfile. → FT-8
- [x] **AC-3 (test suite).** Every `Cargo.toml` `[features]` key except `default` is in exactly
      one of `KEYED_FEATURES` or `BYTE_NEUTRAL_FEATURES`. Every name in either list is a real
      Cargo feature. `svg` is keyed. → FT-1, FT-2
- [x] **AC-4 (test suite).** `signature_of` keeps only keyed names, sorted, deduped and
      comma-joined, and `feature_signature()` is `signature_of` over this build's compiled-in
      rows. → FT-4, FT-2
- [x] **AC-5 (test suite).** The cache key changes when `OUTPUT_EPOCH` changes, and when
      `OUTPUT_EPOCH_GOLDEN_DIGEST` changes, and `compute_key` folds in both constants. → FT-3
      (three rows)
- [x] **AC-6 (test suite).** The committed golden corpus's digest equals
      `OUTPUT_EPOCH_GOLDEN_DIGEST`. On a mismatch the failure names the epoch to raise to and the
      new digest. → FT-5
- [x] **AC-7 (test suite).** The digest ignores line endings and comment lines. It changes when a
      body line, a file name or the set of files changes, and the order the files are listed in
      does not matter. → FT-6
- [x] **AC-8 (CI).** On the required `build / test / clippy / fmt (ubuntu-latest)` leg, a change
      to an existing `tests/fixtures/recipe_corpus/*.output` (modified, deleted or renamed)
      without a raise of `OUTPUT_EPOCH` fails the check. An added golden, or a raise, passes. A
      push to `main` compares against `github.event.before`, and skips with a printed reason only
      when there is no previous commit to compare. → the script rows R1–R8 and one scratch PR
      (Failing Tests, "CI")
      Proved red on CI: scratch PR #291 against the feature branch, run 50427629142, job
      155593092553 (see Failing Tests, "CI").
- [x] **AC-9 (`build`).** The lockfile's `[env]` records `output_epoch = 1`. A lockfile without
      it parses as epoch 0. → FT-9, FT-12
- [x] **AC-10 (`build --check`, `build --frozen`).** When the committed `[env]` differs from the
      current one in `crustyimg_version`, `features` or `output_epoch`, one `note:` line names
      each changed field and the refresh command. It prints before the first per-output line,
      and the exit code stays 7. A `target`-only difference prints no such line. → FT-11 (each
      field alone, all three, `target` only, identical), FT-12 (placement, exit code, `--frozen`,
      `target` only)
- [x] **AC-11 (`build --check`).** An unknown `[env]` field is still refused (exit 2). This pins
      behaviour `main` already has. → FT-10
- [x] **AC-12 (docs).** Every place listed under "Docs and records this build edits" states the
      key as nine fields and `[env]` as four. No `""`-for-default-build comment remains.
      `grep -rnE '""`? for (a|the) default build|^//! features = ""' src/build` prints nothing (today it hits `feature_signature`, `LockEnv::features` and the `lock.rs` header). (The
      `lock.rs` test fixtures keep `features = ""` as a lean build's value.) → verify reads the
      diff against the list

## Failing Tests

Build writes these first (AGENTS §12: design specifies them, build commits them). "RED on
`main`" says why each fails today. A test that only fails to compile on `main` also names its
behavioural red, the negative control that flips it.

**`src/build/cache.rs` (unit, `mod tests`)**

- **FT-1 `every_cargo_feature_is_keyed_or_byte_neutral`.** Parses
  `include_str!("../../Cargo.toml")` with `toml`, then takes `[features]` keys minus `default`.
  It fails listing the names that are in neither list, the names in both, and any listed name
  that is not a feature. RED on `main`: it does not compile (no tables). Behavioural red: drop
  `svg` from `KEYED_FEATURES` gives `["svg"]`, and add `fake-codec = []` gives `["fake-codec"]`
  (both driven by the frame).
- **FT-2 `feature_signature_is_sorted_and_reflects_this_build`** (the existing test, extended).
  Adds `assert_eq!(sig.split(',').any(|f| f == "svg"), cfg!(feature = "svg"))`, and asserts
  `sig == signature_of(KEYED_FEATURES.iter().filter(|r| r.1).map(|r| r.0))`. RED on `main` in a
  default build: the signature is `"avif"`, which has no `svg` (the frame drove `left: false,
  right: true`).
- **FT-3 `key_changes_with_each_output_affecting_input`** (existing, extended with the
  `at_schema`-style closure over the two new parameters). Three new rows:
  - `epoch + 1` gives a different key;
  - a different digest string gives a different key;
  - `compute_key(..) == compute_key_with_schema(CACHE_SCHEMA_VERSION, OUTPUT_EPOCH, OUTPUT_EPOCH_GOLDEN_DIGEST, ..)`.

  RED on `main`: it does not compile. Behavioural red: remove the tag 8 absorb (the epoch row goes
  red), or the tag 9 absorb (the digest row goes red).
- **FT-4 `signature_of_keeps_only_keyed_names_sorted_and_deduped`.** Literal rows:
  - `["webp-lossy", "avif"]` gives `"avif,webp-lossy"`, an order the mutant "no sort" would keep;
  - `["svg", "svg"]` gives `"svg"`;
  - `["display", "watch", "nonsense"]` gives `""`;
  - `[]` gives `""`;
  - `["heic", "svg", "avif"]` gives `"avif,heic,svg"`.

  These literals are what catch a mutant in `signature_of`. FT-7 and FT-8 call the same function
  on both sides, so they cannot (HANDOFF trap 19). RED on `main`: it does not compile.

**`tests/recipe_corpus_output.rs`**

- **FT-5 `golden_corpus_matches_the_recorded_epoch`.**
  `corpus_digest(&corpus_files()) == crustyimg::build::cache::OUTPUT_EPOCH_GOLDEN_DIGEST`. It also
  asserts `corpus_files().len() == 66`, a literal per the corpus README's rule, so a `read_dir`
  that finds nothing cannot pass. On a mismatch it fails with the message in Call 2. RED on
  `main`: it does not compile. Behavioural red: NC3 (frame-driven, with the message quoted in
  `## Frame`).
- **FT-6 `corpus_digest_ignores_line_endings_and_comments`.** On two small in-memory files:
  - the same files with `\n` turned into `\r\n` give an equal digest;
  - a changed `#` line gives an equal digest;
  - one changed body character gives a different digest;
  - a renamed file gives a different digest;
  - a third file added gives a different digest;
  - the input order reversed gives an equal digest.

  RED on `main`: it does not compile. Behavioural red: replace `lines()` with `split('\n')` (the
  CRLF row goes red), or drop the `#` filter (the comment row goes red).

**`tests/build_cache.rs`**

- **FT-7 `a_build_without_svg_does_not_reuse_an_svg_builds_entry`** (`#[cfg(not(feature = "svg"))]`;
  runs in the lean job only). The project is the inline SVG from Call 1, saved as `src/a.svg`,
  with `RESIZE_16` and the manifest's default name. The test stores a marker PNG at the key from
  `signature_of(enabled + "svg")` through `Cache::open(..).store(..)`, runs `build`, and asserts
  exit 6 and `0 outputs (0 cached, 0 rebuilt), 1 failed`. RED on `main`: it does not compile.
  Behavioural red, driven: with the svg row dropped, it gets exit 0 and
  `1 output (1 cached, 0 rebuilt)`.
- **FT-8 `an_svg_build_does_not_reuse_a_no_svg_builds_entry`** (`#[cfg(feature = "svg")]`; the
  three required legs). Same project. First it builds and asserts
  `key = "<signature_of(enabled) key>"` is in the lockfile (the reality anchor). Then it removes
  `.crustyimg` and `dist`, seeds the marker at `signature_of(enabled − "svg")`'s key, rebuilds,
  and asserts exit 0, `(0 cached, 1 rebuilt)`, and that the output is not 3×5. RED on `main`: it
  does not compile. Behavioural red, driven: with the svg row dropped, it reports `a no-svg build's
  entry was reused … (1 cached, 0 rebuilt)`.

**`src/build/lock.rs` (unit)**

- **FT-9 `lockfile_without_output_epoch_reads_as_epoch_zero`.** `VALID` (no `output_epoch`)
  parses with `env.output_epoch == 0`. `current_env().output_epoch == OUTPUT_EPOCH`. And
  `to_toml` of a lock at epoch 1 contains `output_epoch = 1`. RED on `main`: it does not compile.
  Behavioural red: remove `#[serde(default)]`, and the parse is a `LockError` (the frame drove
  exit 2 at the binary).
- **FT-10 `rejects_an_unknown_env_field`.** `[env]` plus `codec = "x"` is a `LockError` that names
  `codec`. **Green on `main`**: a pin, not a red. Behavioural red: remove `deny_unknown_fields`
  from `LockEnv`.
- **FT-11 `tool_change_names_each_changed_field_only`.** Rows:
  - the version alone (`0.8.2 → 0.9.0`) is named alone;
  - features alone with `""` on one side prints `none → avif,svg`. The naive rendering would
    print an empty word; this row tells the two apart (trap 10);
  - the epoch alone prints `0 → 1`;
  - all three print in the order version, features, epoch;
  - `target` alone gives `None`;
  - identical envs give `None`.

  Every `Some` row contains `run \`crustyimg build\` once and commit crustyimg.build.lock`. RED
  on `main`: it does not compile. Behavioural red: drop the features clause (the features row goes
  red).

**`tests/build_lock.rs`**

- **FT-12 `check_names_a_tool_change_before_the_drift_lines`.** A two-PNG project:
  1. Run `build`, and assert the lockfile text contains `output_epoch = 1`. This shows the next
     edit applies.
  2. Remove that line, run `build --check`, and assert:
     - exit 7;
     - exactly one line starts with `note: the lockfile was written by a different crustyimg build`,
       and it contains `output epoch 0 → 1`;
     - its index is lower than every `drift:` line's;
     - there are 2 `drift:` lines.
  3. Repeat step 2 with `--frozen`: the same line, exit 7.
  4. Rewrite the lockfile with only `target` changed. `build --check` gives exit 0 and no `note:`
     line.

  RED on `main`, behaviourally: step 1 fails with `lockfile has no output_epoch`. That is the AC-9
  half, and it fails for its own reason. Behavioural red for the AC-10 half: remove the
  `eprintln!` in `run_build`, and step 2 goes red on the missing line.

**CI (not a cargo test)**

- **The output-epoch step.** It cannot be red in a unit test. Verify proves it two ways:
  1. Re-run R1–R8 above against the committed `scripts/check-output-epoch.sh` in a scratch repo,
     and paste the output.
  2. Open one scratch PR (draft, closed after) that changes one `sha256=` in one golden **and**
     updates `OUTPUT_EPOCH_GOLDEN_DIGEST`, without raising the epoch. That is NC4.
     `build / test / clippy / fmt (ubuntu-latest)` must fail at `Output epoch moves with the
     goldens` with the R2 message, and FT-5 must be green on it. Quote the job log line.
     **Proved (punch list):** scratch PR #291, based on `feat/spec-171-cache-identity` (whose epoch
     is already 1, so the step read base 1, not 0), run 50427629142, job 155593092553. The step's
     log: `error: recipe goldens changed, so OUTPUT_EPOCH in src/build/cache.rs must be above the
     base's: it is 1 here and 1 at the base.` then `If the base raised it since this branch was cut,
     merge the base first. Then set it to 2.` and `changed:
     tests/fixtures/recipe_corpus/v1_resize_max.linux-x86_64.output`. FT-5's green was shown
     locally on that commit, because a red step ends the leg before its Test step. The PR was
     closed and its branch deleted.

### Negative controls (one per independent condition)

Each is applied to a scratch copy, never the file under test (trap 14). Each is read off a full
`cargo test --no-fail-fast` run on the relevant feature set. "Driven" means the design or frame
session ran it and quoted the result.

- **NC1. Drop `("svg", …)` from `KEYED_FEATURES`.** Red: FT-1, FT-2 (the frame drove both), FT-7
  (lean) and FT-8 (default), both driven here.
- **NC2. Add `fake-codec = []` to `[features]`.** Red: FT-1 (frame-driven).
- **NC3. Change one golden line, and nothing else.** Red: FT-5 (frame-driven); CI R2.
- **NC4. Change one golden line and `OUTPUT_EPOCH_GOLDEN_DIGEST` only.** FT-5 stays green
  (frame-driven). Red: the CI step (R2's shape; the scratch PR). The key still moves through FT-3's
  digest row.
- **NC5. Remove the tag 8 absorb.** Red: FT-3, the epoch row. Not driven.
- **NC6. Remove the tag 9 absorb.** Red: FT-3, the digest row. Not driven.
- **NC7. Remove `#[serde(default)]` on `output_epoch`.** Red: FT-9, and FT-12 (exit 2, not 7). The
  frame drove the exit 2.
- **NC8. Remove the `tool_change` print in `run_build`.** Red: FT-12, step 2. FT-11 stays green.
  Not driven.
- **NC9. `tool_change` ignores `features`.** Red: FT-11, the features row. Not driven.
- **NC10. The digest uses `split('\n')` instead of `lines()`.** Red: FT-6, the CRLF row. Not driven.
- **NC11. The digest keeps `#` lines.** Red: FT-6, the comment row. Not driven.
- **NC12. Remove `deny_unknown_fields` from `LockEnv`.** Red: FT-10. Not driven.
- **NC13. `signature_of` skips the sort.** Red: FT-4, the first row. Not driven.
- **NC14a. The CI script drops `--diff-filter=a`, so an added golden needs a raise.** Red: R5.
- **NC14b. The CI script compares with `-ge` instead of `-gt`.** Red: R2.
- **`corpus_digest` drops the file-name length prefix (added at ship).** Only FT-5 red, with the new
  digest `c79f2247…`; FT-6 stays green (verify).
- **The `--check` note's drift condition reverted to always print (added at ship).** Only
  `check_prints_no_note_when_the_env_differs_but_nothing_drifted` red; 13 of 14 in `build_lock` pass
  (punch list).
- **NC4 on CI (added at ship).** Green against `main` (scratch PR #290, base epoch 0, printed
  `0 -> 1: ok`); red against the feature branch (scratch PR #291, run 50427629142, job 155593092553).
  A red step ends the leg before its Test step, so FT-5's green on the same commit was shown locally
  (verify and punch list).

### Coverage map (shapes × reads)

- **`[env]` as read by `from_toml` and `tool_change`:**
  - the field is absent: FT-9 and FT-12;
  - it is present and equal: FT-11 (identical envs);
  - each of the three fields differs alone: FT-11;
  - all three differ: FT-11;
  - only `target` differs: FT-11 and FT-12 step 4;
  - an unknown field: FT-10;
  - `features = ""`: FT-11.
- **`[features]` as read by FT-1:**
  - a feature in neither list (NC1, NC2);
  - a feature in both lists: an FT-1 row that builds its own table;
  - a listed name that is not a feature: the same;
  - `default`: skipped by name;
  - CRLF in `Cargo.toml`: the `toml` parser accepts it, so it needs no row.
- **The corpus files as read by `corpus_digest`:**
  - LF, CRLF, a comment change, a body change, a rename, an added file and the listing order: FT-6;
  - an empty directory: the `len() == 66` literal in FT-5.
- **The base as read by the CI step:**
  - a PR merge commit: R1–R8 and the scratch PR;
  - a non-merge PR checkout: the step's `HEAD^2` guard errors (read, not driven);
  - a push with `before` set: R1–R8;
  - `before` empty, all zeros, or not fetchable: printed skip (read, not driven);
  - a bad revision: R7.
- **Fail-closed ACs and the row that drives the closed path:** AC-1 (FT-7, exit 6), AC-8 (R2, R4,
  R6, R7, R8, and the scratch PR), AC-11 (FT-10).
- **Must-not rows next to each refusal:** FT-12 step 4 (a `target`-only change prints nothing);
  R3 and R5 (a raise or an added file passes); FT-8's first build (an `svg` build still builds).

## Implementation Context

### Decisions that apply

- `DEC-058`: the key composition. This spec adds fields 8 and 9 and amends the schema rule (text
  below).
- `DEC-059`: the lockfile. `[env]` gains `output_epoch`, and the "a schema bump" note needs a
  correction (text below).
- `DEC-081`: `avif` is on by default, which is why the `""` comments are stale.
- `DEC-015`: exit codes. Drift is 7, a parse error 2, a partial batch 6. None of them changes.
- `DEC-101` (SPEC-129): `target_recipe_hash` and `absorb`. They are untouched, and Call 1 relies on
  the `Preserve` equality it pins.
- `DEC-007`: typed errors. No new error type: `tool_change` returns `Option<String>`.

No new DEC. Both decisions fit as amendments to the records they change.

### Constraints that apply

- `test-before-implementation`: write FT-1 to FT-12 first, then run them red.
- `every-public-fn-tested`: `signature_of` (FT-4) and `tool_change` (FT-11). `KEYED_FEATURES`,
  `BYTE_NEUTRAL_FEATURES`, `OUTPUT_EPOCH` and `OUTPUT_EPOCH_GOLDEN_DIGEST` are pub constants,
  covered by FT-1 to FT-3 and FT-5.
- `clippy-fmt-clean`: `cfg!(feature = …)` literals are checked by rustc's `unexpected_cfgs`, which
  is a warning and so an error under `-D warnings`. Build drives it with a typo'd literal and
  quotes the error.
- `no-unwrap-on-recoverable-paths`: `tool_change` and `signature_of` cannot fail. `unwrap` appears
  only in tests.

### Files the build touches

- `src/build/cache.rs`:
  - `feature_signature` (body and doc);
  - new `KEYED_FEATURES`, `BYTE_NEUTRAL_FEATURES`, `signature_of`, `OUTPUT_EPOCH` and
    `OUTPUT_EPOCH_GOLDEN_DIGEST`;
  - `compute_key` (passes the two constants; doc);
  - `compute_key_with_schema` (two parameters, tags 8 and 9);
  - the `CACHE_SCHEMA_VERSION` doc;
  - the module doc's "What is in the key";
  - tests FT-1 to FT-4.
- `src/build/lock.rs`:
  - `LockEnv` (the `output_epoch` field; docs);
  - `current_env` (sets it);
  - new `tool_change`;
  - the doc text of `current_target` and `LockChangeKind::KeyChanged` ("or the output epoch"), and
    the `diff` doc's "env differences alone" paragraph;
  - the module header's example `[env]` and the "Pin the robust" paragraph;
  - the test helper `env()` (`output_epoch: 0`);
  - tests FT-9 to FT-11.

  `from_toml`, `to_toml` and `diff`'s logic are **not** touched.
- `src/cli/build.rs`: **`run_build` only**, about three lines after `lock::diff` in the
  `Some(committed)` arm. Its doc paragraph gains "and the output epoch". `cache_key_for` is **not**
  touched, and neither is `target_recipe_hash` or anything on SPEC-158's read path.
- `tests/build_cache.rs`: FT-7 and FT-8, with their helpers, and the header note: the epoch, like
  the version, is a compiled-in constant proven at the unit level.
- `tests/build_lock.rs`: FT-12.
- `tests/recipe_corpus_output.rs`:
  - `corpus_files` and `corpus_digest`;
  - FT-5 and FT-6;
  - `bless_all` prints the digest line after writing;
  - the module doc's bless sentence.
- `scripts/check-output-epoch.sh` (new; mode 755).
- `.github/workflows/ci.yml`: in the `check` job, the `Checkout` step (`fetch-depth: 2`) and the
  new `Output epoch moves with the goldens` step. Put it right after `Checkout`, so it runs before
  the toolchain install.
- `tests/fixtures/recipe_corpus/README.md`: "Running and blessing" gains the step 2–3 flow; "Rules"
  gains "a changed existing golden raises `OUTPUT_EPOCH` and re-records the digest in the same PR;
  CI fails it otherwise; a new golden file needs the new digest only".
- `docs/cli-reference.md`:
  - lines 473-475: `[env]` names the version, `arch-os`, features **and the output epoch**;
  - in the `--check` paragraph, one sentence: when the lockfile was written by a different
    crustyimg version, feature set or output epoch, `--check` says so in one line before the drift
    lines, and every output drifts; refresh with `crustyimg build` and commit;
  - one sentence on the old-binary direction: a crustyimg older than this release refuses a
    lockfile that has `output_epoch` (exit 2), so upgrade a CI's pinned crustyimg together with
    the lockfile.
- `AGENTS.md`: the text below.
- `CHANGELOG.md`: one `Unreleased` entry (below).
- `RELEASING.md`: one checklist line (below).
- `decisions/DEC-058-build-cache-hasher-key-and-store.md`: the amendment, plus `affected_scope`
  gains `src/cli/build.rs`, `tests/recipe_corpus_output.rs` and `scripts/check-output-epoch.sh`.
- `decisions/DEC-059-build-lockfile-format-and-check-policy.md`: the amendment, plus
  `affected_scope` gains `src/cli/build.rs`. Both in the block-list form (HANDOFF trap 7).

`docs/specs-index.md` carries no DEC-058 text (checked with `grep -n DEC-058`), so it is unchanged. `Cargo.toml` is not edited; FT-1 only reads it. No wasm module is touched: `src/build` is
`#[cfg(not(target_arch = "wasm32"))]` (`src/lib.rs:74`), so `just wasm-check` and `wasm-test` are
not needed. Build still runs `scripts/ci-code-paths.sh --self-test`, because FT-1 adds an
`include_str!`.

### The text build writes

**DEC-058:** edit in place, and append an amendment.
- In place:
  - "exactly seven output-affecting inputs" becomes "exactly nine";
  - item 1 becomes "`CACHE_SCHEMA_VERSION` — bump it when the cache's own logic or entry frame
    changes (see the 2026-12 amendment)";
  - item 3's list becomes "(`avif`, `heic`, `svg`, `webp-lossy`, listed in `KEYED_FEATURES`; the
    byte-neutral `display` and `watch` are in `BYTE_NEUTRAL_FEATURES`, and a test fails on a feature
    in neither)";
  - new item 8: "**Output epoch** (`OUTPUT_EPOCH`): raised by any change that can move output bytes
    within one crustyimg version. Never reset at a release";
  - new item 9: "**Recorded golden-corpus digest** (`OUTPUT_EPOCH_GOLDEN_DIGEST`): the digest the
    epoch was recorded against, so a golden change moves every key even if the epoch raise is
    skipped";
  - the Negative bullet "The schema version is the escape hatch" becomes "The output epoch is the
    escape hatch for bytes; the schema version is the one for the cache's own format".
- Append:

  > ## Amendment (2026-12, SPEC-171)
  >
  > **`svg` and an output epoch join the key, and the schema version's role narrows.**
  > A no-`svg` build reused an `svg` build's entry for an SVG source, and a `main` build reused a
  > released binary's entries, because nothing in the key moved within one version. The key now
  > holds `svg` and two new fields, the output epoch and the recorded golden-corpus digest.
  >
  > `CACHE_SCHEMA_VERSION` is bumped when the cache's own logic or entry frame changes. A change
  > to the key's composition that already moves every key (as fields 8 and 9 do) needs no bump,
  > because every existing entry is already a miss. Schema 2 stays reserved for per-output
  > diagnostics in the entry frame (reconciliation E11). Three numbers, three reasons:
  > `CACHE_SCHEMA_VERSION` for the cache's format, `SUPPORTED_LOCK_VERSION` for the lockfile's
  > syntax, and `OUTPUT_EPOCH` for the bytes the pixel and codec path produces.

**DEC-059:** edit in place, and append an amendment.
- In place:
  - line 44's `{crustyimg_version, target, features}` becomes
    `{crustyimg_version, target, features, output_epoch}`;
  - the revisit trigger "(a schema bump)" gains "(see the 2026-12 amendment: an added `[env]`
    field is not a `version` bump)".
- Append:

  > ## Amendment (2026-12, SPEC-171)
  >
  > **`[env]` gains `output_epoch`, with no lockfile `version` bump.** A lockfile without it
  > reads as epoch 0 (`#[serde(default)]`), so this binary reads every older lockfile and reports
  > its drift (exit 7). A crustyimg that predates the field refuses the new lockfile (exit 2,
  > `unknown field output_epoch`): `deny_unknown_fields` rejects the field before the `version`
  > gate runs. So `version = 2` would change nothing for old readers, and would give new readers
  > a v1 branch for nothing. `--check` now names a tool change (version, features, epoch) in one
  > line before the drift lines. `[env]` is still never drift by itself.

**AGENTS.md:** a new subsection in §15 "During **verify**", right after the "Check:" paragraph.
Verify is the reviewer's checklist, and the duty is a review duty.

> #### Output epoch
>
> Any change that can move an output's bytes raises `OUTPUT_EPOCH` in `src/build/cache.rs` in
> the same PR, whether or not a golden catches it. That includes codec settings, pixel maths, and
> a `Cargo.lock` bump of a codec, resize or SVG crate. The goldens see pixels and two lossless
> encoders, never lossy bytes or decoders. CI fails a PR that changes an existing recipe golden
> without the raise; nothing else checks it. A reviewer who cannot rule a byte change out asks for
> the raise: a needless one costs one cache rebuild, and a missed one serves stale outputs.

**CHANGELOG.md**, under `## [Unreleased]`, in a `### Fixed` subsection (add it if absent):

> - `build` no longer serves an output from the cache when the binary that wrote it differs in
>   SVG support, or in a change to output bytes within one version. The cache key now includes
>   `svg` and an output epoch, which the lockfile records as `[env] output_epoch`. After
>   upgrading, `build --check` reports every output as changed and says why. Run `crustyimg build`
>   once and commit the lockfile. A crustyimg older than this release refuses the new lockfile.

**RELEASING.md:** one checklist line, next to the version bump:
"`OUTPUT_EPOCH` (`src/build/cache.rs`) is never reset at a release; leave it as it is."

### Overlap with other open work

Taken **2026-12-17 16:23 PST** from `gh pr list --state open --json number,title,files` and
`git branch -r` (each branch ahead of `main` diffed against it):

- `PR #288` (`docs/spec-171-design-prompt`) touches this spec's `-timeline.md`. It carries the
  design prompt and edits the timeline's design line. This design commit rewrites the same line,
  so #288 conflicts there once this lands. Resolve it by keeping this commit's line.
- Stale branches that touch shared files, none with an open PR:
  - `ci/spec-169-slim-wasm-gate` and `docs/agents-rules-spec-165-168` (both merged as #284 and #282);
  - `docs/agents-signoff` (2026-08-18, `AGENTS.md`);
  - `verify/spec-110-orientation` (`AGENTS.md`, `docs/cli-reference.md`);
  - `verify/spec-111-build-recipes` (`src/cli/build.rs`).

  These are not live work.
- **SPEC-158** (reserved, not designed): `src/build/` and `src/cli/build.rs`. This spec touches
  `run_build` (three lines), `LockEnv`, `current_env`, `tool_change` and doc comments in `lock.rs`.
  It does not touch `cache_key_for`, `target_recipe_hash`, `from_toml`, `to_toml` or `diff`.
- **B1+B2** (the release gate, not yet a spec) will touch `.github/workflows/`. This spec touches
  `ci.yml`'s `check` job only: its `Checkout` step (`fetch-depth: 2`) and the new step
  `Output epoch moves with the goldens`.

Build re-runs both commands at its Step 0 and records any file this map missed.

### Prior related work

- SPEC-064 (the cache), SPEC-066 (the lockfile), SPEC-102 (`avif` default), SPEC-129 (asset content
  in the key; the shape this spec follows), SPEC-141 (the recipe corpus goldens), SPEC-123 (AVIF
  determinism across thread counts).

### Out of scope (for this spec specifically)

- `--check` reading the tree, or not writing outputs (the separate STAGE-063 entry). The
  cache-backed `--check` stays the default, and nothing detects CI (maintainer, 2026-12-13).
- SPEC-158: the lockfile size contract and hash-one-read-encode-another. `cache_key_for`'s read
  path is not touched; the epoch is absorbed inside `compute_key_with_schema`.
- A git revision or a full dependency fingerprint in the key (reconciliation E02). A
  `Cargo.lock` crate-list pin and lossy-byte goldens: ruling 3, filed separately.
- Cross-target byte identity: it stays per target, and `--strict` behaviour does not change.
- `CACHE_SCHEMA_VERSION` 2 and E11's per-output diagnostics in the entry frame.
- The version bump, the CHANGELOG `[0.9.0]` section and the migration note (B4).
- A lockfile `version` bump (Call 5).
- A self-test mode for `scripts/check-output-epoch.sh`. The rows are run by hand at build and
  verify. If a later spec touches the script, it adds one.

## Notes for the Implementer

- **Write the tests first and run them red.** Record each one's failure message in Build
  Completion. FT-10 is green on `main` by design.
- **Driven results here are macOS / aarch64 only.** Linux and Windows run FT-8, FT-5 and FT-6 in
  CI for the first time at the build's PR. Read those legs (and the lean job for FT-7) before
  calling it green. A green macOS run is not the matrix.
- **FT-7 runs only in the advisory `lean` job.** Quote its `ok` line from that job's log. Libtest
  prints the `test … ok` lines without `--show-output`, so they reach the log.
- **Drive `--check` before a plain `build`** whenever you test an old lockfile. A plain `build`
  rewrites the lockfile and fakes a pass (the frame paid for this).
- **Isolate `CARGO_TARGET_DIR`** for the lean and default runs, a separate one each.
- **The digest literal:** record what FT-5 computes. Call 2's value is from a Python model.
- **Comments and user-facing text are behaviour-first, with no spec or DEC ids** (the drift
  line, the CI messages, the doc comments). DEC amendments may name the spec.

---

## Build Completion

- **Branch:** `feat/spec-171-cache-identity`
- **PR (if applicable):** #289 (draft)
- **All acceptance criteria met?** yes. AC-8's scratch PR is verify's; its script rows are below.
- **New decisions emitted:** none (DEC-058 and DEC-059 amended in place)
- **Step 0:** `HEAD` was `origin/main` (4b473af4); the spec read `cycle: build` with FT-1 to FT-12; PR #288 touches only the timeline and the two prompts. Overlap re-check, 2026-12-17 17:46 PST: the same stale branches the spec listed (`ci/spec-169-slim-wasm-gate`, `docs/agents-rules-spec-165-168`, `docs/agents-signoff`, `verify/spec-110-orientation`, `verify/spec-111-build-recipes`), nothing new, no open PR on a file this build touches.
- **Files this diff touches** (from `git diff --name-only origin/main HEAD`):
  - `src/build/cache.rs`: `KEYED_FEATURES`, `BYTE_NEUTRAL_FEATURES`, `signature_of`, `OUTPUT_EPOCH`, `OUTPUT_EPOCH_GOLDEN_DIGEST`; tags 8 and 9 in `compute_key_with_schema`; docs; FT-1 to FT-4
  - `src/build/lock.rs`: `LockEnv::output_epoch` (serde default), `current_env`, `tool_change`; docs and header; FT-9 to FT-11
  - `src/cli/build.rs`: `run_build` prints the `tool_change` line before the drift lines; doc paragraph
  - `tests/build_cache.rs`: FT-7, FT-8 and helpers; header note
  - `tests/build_lock.rs`: FT-12
  - `tests/recipe_corpus_output.rs`: `corpus_files`, `corpus_digest`, FT-5, FT-6; `bless_all` prints the digest line; module doc
  - `scripts/check-output-epoch.sh`: new, mode 755
  - `.github/workflows/ci.yml`: `check` job `fetch-depth: 2` and the `Output epoch moves with the goldens` step
  - `tests/fixtures/recipe_corpus/README.md`: bless flow and rules
  - `docs/cli-reference.md`: `[env]` fields, the tool-change line, the old-binary sentence
  - `AGENTS.md`: §15 verify, "Output epoch"
  - `CHANGELOG.md`: Unreleased `### Fixed` entry
  - `RELEASING.md`: one checklist line
  - `decisions/DEC-058-build-cache-hasher-key-and-store.md`, `decisions/DEC-059-build-lockfile-format-and-check-policy.md`: edits in place, amendments, `affected_scope` (block list)
  - this spec: implementer, fifth ruling line, AC ticks, Build Completion, cost
- **Recorded digest:** FT-5 computes `9f39151a002a99f8ae27b608579ec5000e401915a8147c59219a89dd0cc11ec8` for 66 files. It equals the spec's Python value.
- **Tests first (reds on `main`):**
  - FT-1, FT-2, FT-3, FT-4, FT-9, FT-10, FT-11: the lib test target failed to compile (30 errors), e.g. `error[E0425]: cannot find value `KEYED_FEATURES` in this scope`, `error[E0061]: this function takes 7 arguments but 9 arguments were supplied`, `error[E0609]: no field `output_epoch` on type `lock::LockEnv``. FT-10 therefore did not run; its green-on-main pin is shown by NC12 below.
  - FT-5, FT-6: `error[E0432]: unresolved imports `crustyimg::build::cache::OUTPUT_EPOCH`, `...OUTPUT_EPOCH_GOLDEN_DIGEST`` (tests/recipe_corpus_output.rs).
  - FT-7, FT-8: `error[E0425]: cannot find value `KEYED_FEATURES` in module `crustyimg::build::cache`` and `error[E0432]: unresolved import `crustyimg::build::cache::signature_of``.
  - FT-12 failed at runtime: `lockfile has no output_epoch: version = 1` (tests/build_lock.rs:497).
  - Green: default `cargo test` 1473 passed, 0 failed; `--no-default-features` 1407 passed, 0 failed.
- **Behavioural reds (each on an exported copy, every file touched so cargo rebuilds; edit matched once; `cmp` differs):**
  - NC1 (svg row dropped), default: FT-1 `Cargo.toml features in neither KEYED_FEATURES nor BYTE_NEUTRAL_FEATURES: ["svg"]`, FT-2, FT-4, FT-8 (`an_svg_build_does_not_reuse_a_no_svg_builds_entry`). 50026 to 49990 bytes.
  - NC1, lean: FT-1, FT-4, FT-7 (`a_build_without_svg_does_not_reuse_an_svg_builds_entry`: `built 1 target, 1 output (1 cached, 0 rebuilt)`, `left: Some(0) right: Some(6)`).
  - NC3 (one `sha256=` in one macOS golden, 600 to 600 bytes): `every_recipe_output_matches_its_golden` and `golden_corpus_matches_the_recorded_epoch` only. Its first run was contaminated: the copy kept old mtimes, so cargo reused NC1's library and the svg tests showed red too. Re-run with every file touched gave the two-test set.
  - NC5 (tag 8 removed): FT-3 `output epoch must affect the key`. NC6 (tag 9 removed): FT-3 `recorded golden digest must affect the key`.
  - NC9 (`tool_change` ignores features): FT-11 only. NC12 (`deny_unknown_fields` off `LockEnv`): FT-10 only.
  - NC14a (script drops `--diff-filter=a`, 1927 to 1911 bytes): R5 exits 1 (should be 0). NC14b (`-gt` to `-ge`, same byte count, differs at char 1656): R2 and R8 exit 0 (should be 1).
- **Bless path (trap 14), on a copy:** after the NC3 edit, FT-5 said `the golden corpus changed under OUTPUT_EPOCH 1: raise OUTPUT_EPOCH to 2 and set OUTPUT_EPOCH_GOLDEN_DIGEST to "97f4f76c881330c924b3f08491f6a83e4742d4399a6e87ec097e019f36c03d70" in src/build/cache.rs`. Applying both made `golden_corpus_matches_the_recorded_epoch ... ok`.
- **`unexpected_cfgs`:** `cfg!(feature = "sv")` under `clippy -D warnings`: `error: unexpected `cfg` condition value: `sv`` ... `help: there is a expected value with a similar name: `"svg"``.
- **Script rows R1 to R8, `/bin/sh` and `/bin/dash`:** identical output under both. R1 exit 0 "no existing recipe golden changed since <sha>"; R2 exit 1 "it is 1 here and 1 at the base" (message reworded by the punch list; R1–R8 re-driven there); R3 exit 0 "OUTPUT_EPOCH 1 -> 2: ok"; R4 exit 1 "it is 0 here and 1 at the base"; R5 exit 0; R6 exit 1 "cannot read OUTPUT_EPOCH ... (got '')"; R7 exit 1 "fatal: bad revision 'deadbeef'" then "could not diff against deadbeef"; R8 exit 1 "it is 1 here and 1 at the base". `scripts/ci-code-paths.sh --self-test`: 89 rows, 0 failed.
- **`--check` against a Homebrew 0.8.2 lockfile (release build, `--check` before any plain `build`):** exit 7. Output matches the spec's Call 4 text, with this build's key values:
  `note: the lockfile was written by a different crustyimg build (features avif → avif,svg, output epoch 0 → 1), so every output's key changed. If nothing else changed, run `crustyimg build` once and commit crustyimg.build.lock to refresh it.` then `drift: "dist/grayscale_photo_leica.png": inputs changed (key 43a3dc7c11e1 → cef920d18f7f)`, `error: check not satisfied`. `--frozen`: the same, exit 7, lockfile byte-identical. Reverse direction: Homebrew 0.8.2 `build --check` on the new lockfile exits 2, `unknown field `output_epoch``.
- **CI (head 5551bedf, run 50205717751):**
  - ubuntu job 154837719002: `no existing recipe golden changed since 4b473af42681730e5fd6c4d8a28239427fe59a89`; FT-5, FT-6, FT-8 `ok`
  - windows job 154837719004: FT-5, FT-6, FT-8 `ok`
  - macos job 154837719625: FT-5, FT-6, FT-8 `ok`
  - lean job 154837718877: FT-7 `a_build_without_svg_does_not_reuse_an_svg_builds_entry ... ok`
  - all 3 required legs and every other job: pass
- **Deviations from spec:**
  - FT-1 reads `Cargo.toml` at run time (`CARGO_MANIFEST_DIR`) and does not use `include_str!`. `tests/help_has_no_internal_ids.rs` scans every `include_str!` under `src/` as shipped text and went red on `Cargo.toml`'s comments. No test file outside the list was edited.
  - FT-12 step 2 as written (remove the `output_epoch` line only) exits 0, because the lockfile's keys came from this binary and already include the epoch. The test also rewrites each `key` to zeros, standing in for the keys an older binary wrote. Everything else in the step is as specified.
  - `compute_key_with_schema` carries `#[allow(clippy::too_many_arguments)]` (9 parameters, limit 7), with a comment. The spec asked for the two parameters.
  - `check-output-epoch.sh` also prints the changed file names on failure (stderr), after the specified message.
- **Follow-up work identified:** none.

### Build-phase reflection (3 questions, short answers)

Process-focused: how did the build go? What friction did the spec create?

1. **What was unclear in the spec that slowed you down?**
   — Two rows were driven on a prototype but not on the shape the spec asks build to write. FT-12 step 2 ("remove the `output_epoch` line, expect exit 7") cannot hold when the lockfile was written by this binary, since its keys already carry the epoch; the prototype used a real 0.8.2 lockfile. And the `include_str!` for FT-1 collides with the internal-id scan over `src/`. Both showed up only on the first full `cargo test`.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — `tests/help_has_no_internal_ids.rs` scans every `include_str!` under `src/` as shipped text. A spec that adds an `include_str!` should list it. The 7-argument clippy limit on `compute_key_with_schema` was foreseeable too.

3. **If you did this task again, what would you do differently?**
   — Run the whole default suite once right after the first compile, before the docs and the mutants, so the two surprises surface early. Touch every file of an exported mutant copy from the start: a fixture-only mutant (NC3) reused an earlier mutant's compiled library and printed unrelated reds until I did.

---

- **Punch list (build, second pass):**
  1. Corpus README: a new `.output` needs the digest only; any edit to an existing one, comments
     included, also raises `OUTPUT_EPOCH`.
  2. AGENTS.md: one sentence under "During build" pointing to "Output epoch".
  3. `check-output-epoch.sh` message now gives both epochs, "must be above the base's", "merge the
     base first" and `base + 1`; R2, R4, R8 and the Build Completion row quotes updated; R1–R8
     re-driven under `/bin/sh` and `/bin/dash` with unchanged exit codes.
  4. DEC-059 revisit bullet no longer says "a schema bump".
  5. CHANGELOG now says first `--check` exits 7, an older crustyimg exits 2, the cache rebuilds
     once (each driven against Homebrew 0.8.2).
  6. `build --check` prints the tool-change note only when an output drifted. New test
     `check_prints_no_note_when_the_env_differs_but_nothing_drifted`: red on the old code, green
     after. Mutant (`if !d.changes.is_empty()` to `if true`, copy differed by 17 bytes): only that
     test fails. Default 1474 and lean 1408 passed. `docs/cli-reference.md` reworded to match.
  7. Scratch PR #291 proved the epoch step red on CI: job 155593092553, "it is 1 here and 1 at
     the base."

## Reflection (Ship)

*Appended during the **ship** cycle. Outcome-focused reflection, distinct
from the process-focused build reflection above.*

1. **What would I do differently next time?**
   — Four things, three of them about asking CI for a result the base cannot give.
   (a) **The scratch PR's base.** The design's Failing Tests "CI" block and the verify prompt both asked for a
   scratch PR without naming a base that could fail. Verify's PR #290 targeted `main`, which had no epoch line;
   the base read as 0 and the step printed `0 -> 1: ok`, so AC-8's red path stayed unproven until the punch
   list stacked PR #291 on the feature branch (run 50427629142, job 155593092553). The design had already driven
   the script's rows locally (R1-R8), so the one thing left to prove on CI was the wiring; a single line in the
   design, "the base must already contain the guard, or the step cannot go red", would have caught it before
   verify spent the run. (b) **"FT-5 green on the same leg"** was asked for, and can never hold when the step is
   red: the epoch step sits at `ci.yml` line 218, before "Install stable toolchain" (245) and "Test" (271), so a
   red step ends the leg first. Before a design asks one CI run for two results, it should check the step
   order and whether the first result stops the second; here the companion result had to be shown locally.
   (c) **The vacuous D1 seeding plan at frame** (seed the cache from a default build, then run the lean one)
   was caught at design, because the lean leg lacks `avif` too and so its key differs anyway. It was caught
   cheaply, in the next cycle and before any code, but the frame had called the plan driven; the frame's own
   check should have been to confirm the seed's key differs from the key under test in the dimension being
   tested. (d) **Cost.** $30.38 through the punch list ($31.42 with this ship session) (frame $6.27, design $7.34, build $6.88, verify $7.82,
   punch list $2.07), against SPEC-169's $14.18 and SPEC-162's $11.24. Build and verify were each about a
   quarter (23% and 26%); frame and design together were 45%. The money went where the spec's risk was: a
   cache key has many ways to be wrong, and each of the eight mutants and the CI proof took a full build.
   Verify's extra spend over the build's measured figure ($7.22 to $7.82) was its last turn.

2. **Does any template, constraint, or decision need updating?**
   — Two proposals, neither applied. (1) The idea `scratch-pr-base-must-carry-the-guard` (filed in
   `guidance/ideas.yaml`) for the verify-prompt and design templates: a scratch PR that proves a base-diff
   guard red must target a base that already has the guard. I searched AGENTS.md, `guidance/` and the
   decisions for "scratch" and "base-diff" and found nothing that covers it. (2) A line beside it: a CI step
   that can end a leg makes same-leg results unavailable, so ask for them locally. Nothing in AGENTS §15-16
   states it; AGENTS line 685 (a vacuous test shipped as green) is about a different failure. No HANDOFF file
   exists in the repo root or `docs/`, so there was nothing to check there. DEC-058 and DEC-059 were
   amended in place by the build, and no new decision is needed.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. The byte-guards item is already filed in STAGE-063. FT-6's pinned literal-digest row was
   declined by ruling, and the evidence does not argue for reopening it: verify's mutant (`corpus_digest`
   dropping the file-name length prefix) went red in FT-5 alone, with the new digest `c79f2247...`, so a
   normalization change is caught by FT-5's recorded value and FT-6 only adds a second place to bless. The
   next 0.9.0 blockers (B1+B2, B4) are the orchestrator's to schedule.
