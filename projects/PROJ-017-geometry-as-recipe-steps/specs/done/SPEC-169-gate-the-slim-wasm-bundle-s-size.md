---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes Claude plays every role. The context normally
# in a separate handoff doc lives in the ## Implementation Context
# section below.

task:
  id: SPEC-169
  type: chore                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium
  complexity: S                    # S | M | L  (L means split it)

project:
  id: PROJ-017
  stage: STAGE-060
repo:
  id: crustyimg

agents:
  architect: claude-opus-5-5
  implementer: claude-opus-5-5     # usually same Claude, different session
  created_at: 2026-12-08

references:
  decisions: [DEC-066, DEC-065]
  constraints: []
  related_specs: [SPEC-161, SPEC-165]

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-060's <capability>". Optional; null is acceptable.
value_link: "STAGE-060's size criterion gets a gate on the bundle the edit page actually loads, so a slim-build regression goes red in CI instead of reaching ddphotos users unseen"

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
      date: 2026-12-08
      model: claude-opus-5-5
      interface: claude-code
      tokens_total: 6564574
      tokens_breakdown:
        input: 118
        cache_creation: 134230
        cache_read: 6388619
        output: 41607
      estimated_usd: 5.07
      rates: "Opus $5/$25 per MTok; cache_creation x1.25, cache_read x0.10 of input"
      note: "Measured at the last turn after the frame push (c222d401), from the session JSONL found by content, deduped by message.id (max output_tokens); 59 messages, all claude-opus-5-5, no subagents. Excludes this cost commit's own turn."
    - cycle: design
      date: 2026-12-08
      model: claude-opus-5-5
      interface: claude-code
      tokens_total: 1543758
      tokens_breakdown:
        input: 34
        cache_creation: 86483
        cache_read: 1438131
        output: 19110
      estimated_usd: 1.74
      rates: "Opus $5/$25 per MTok; cache_creation x1.25, cache_read x0.10 of input"
      note: "Design half of the one design+build session (maintainer ruling 1), split at the design push to main (7f7cc270, 22:0x UTC). From the session JSONL found by content, deduped by message.id (max output_tokens); 17 messages, all claude-opus-5-5, no subagents."
    - cycle: build
      date: 2026-12-08
      model: claude-opus-5-5
      interface: claude-code
      tokens_total: 3885484
      tokens_breakdown:
        input: 64
        cache_creation: 34153
        cache_read: 3826410
        output: 24857
      estimated_usd: 2.75
      rates: "Opus $5/$25 per MTok; cache_creation x1.25, cache_read x0.10 of input"
      note: "Build half of the one design+build session, re-measured at ship (was 3,030,232 tokens / $2.05, taken before the Build Completion commit; the session reported $2.51 at its last turn). From the first message after the design push (7f7cc270, 22:03:15Z) to the session's end, 30 messages, all claude-opus-5-5, no subagents; deduped by message.id (max output_tokens). The design half re-derived the same way reproduces its entry exactly (17 messages, 1,543,758 tokens)."
    - cycle: verify
      date: 2026-12-08
      model: claude-opus-5-5
      interface: claude-code
      tokens_total: 2738218
      tokens_breakdown:
        input: 54
        cache_creation: 104234
        cache_read: 2607576
        output: 26354
      estimated_usd: 2.61
      rates: "Opus $5/$25 per MTok; cache_creation x1.25, cache_read x0.10 of input"
      note: "Added at ship. Session verify-spec-169 (PUNCH LIST verdict at 3b403f1d); 27 messages, all claude-opus-5-5, no subagents; deduped by message.id (max output_tokens). The session reported $2.34 at its last turn; the transcript measures $2.61."
    - cycle: punchlist
      date: 2026-12-08
      model: claude-sonnet-5-5
      interface: claude-code
      tokens_total: 1641296
      tokens_breakdown:
        input: 44
        cache_creation: 67489
        cache_read: 1563699
        output: 10064
      estimated_usd: 0.87
      rates: "Sonnet $3/$15 per MTok; cache_creation x1.25, cache_read x0.10 of input"
      note: "Added at ship. Session punch-spec-169 (420222af + a97a1547); 21 messages, all claude-sonnet-5-5, no subagents; deduped by message.id (max output_tokens). The session reported $0.79; the transcript measures $0.87."
    - cycle: ship
      date: 2026-12-09
      model: claude-sonnet-5-5
      interface: claude-code
      tokens_total: 1357266
      tokens_breakdown:
        input: 34
        cache_creation: 72386
        cache_read: 1273810
        output: 11036
      estimated_usd: 0.82
      rates: "Sonnet $3/$15 per MTok; cache_creation x1.25, cache_read x0.10 of input"
      note: "Provisional, measured before the ship commit's push; deduped by message.id (max output_tokens), no subagents. Replaced by the figure after the last push if it moved."
  totals:
    tokens_total: 17730596
    estimated_usd: 13.86
    session_count: 6
---

# SPEC-169: Gate the slim wasm bundle's size

## Context

STAGE-060's backlog entry "Gate the slim wasm bundle's size" (PROJ-017), found at SPEC-161's frame.
The ddphotos edit page ships the slim build: `--no-default-features --features avif`, written to
`pkg-slim/` by `just wasm-build-slim`, and copied into a site by `just ddphotos-edit-install`. The
only size gate, `scripts/lib/wasm-artifact.mjs` (DEC-066's fingerprint plus a ±5% brotli band
around 1,266,535 B, with a floor for DEC-065's AVIF encoder), is asserted only on the **full** build
(`avif,svg`, `pkg/`) by `scripts/demo-assemble.mjs` (pages workflow) and `tests/npm_smoke.mjs`
(release). CI's `ddphotos page parity` job builds the slim bundle on every code PR and prints its
size through `just wasm-size`, but nothing asserts on it. So STAGE-060's Success Criterion "the wasm
bundle stays inside its size gate (`just wasm-size`), with the growth from the new ops stated" has
no gate on the bundle the page loads.

## Goal

CI fails when the slim build the edit page loads is not size-profiled, has lost its AVIF encoder,
or has moved more than 5% from a slim brotli baseline; the full build's gate is unchanged. STAGE-060
states its slim-bundle growth against that baseline.

## Frame

*Framed 2026-12-08 on `main` at `2d7f53e1`, Opus, Mac (Apple Silicon, rustc 1.100.1 `20ddd0171`,
wasm-pack 0.15.0). Every Mac build ran through `wasm-pack build --target web --release` with the
`wasm-build` recipe's three `CARGO_PROFILE_RELEASE_*` variables (except the stock-profile case), in
its own fresh `CARGO_TARGET_DIR` under the session scratchpad. "brotli" is `brotli -q 11` (what
`just wasm-size` prints) unless marked "node", which is `zlib.brotliCompressSync` with its defaults
(what the gate computes).*

### Verdict

**GO at [S], fix (a):** a slim baseline, tolerance and floor beside the full ones in
`wasm-artifact.mjs`, asserted in a new step of the `ddphotos page parity` job and in
`just ddphotos-edit-install`. Fix (b) loses on a driven negative control: a regression of the slim
build alone leaves the full gate green.

### The numbers today

- **CI, slim** (`ddphotos page parity (native vs wasm)` job, `Parity harness` step,
  `── .wasm size (features:  --no-default-features --features avif) ──`): raw **4,176,729 B**,
  brotli **836,841 B** on all of these `main` runs:
  - 47973411053 (`2d7f53e1`, 2026-12-08), 47420184942 (`424b5a76`), 47245572013 (`085859a1`),
    47143145600 (`9d43738a`), 47132430354 (`61e20b3e`), 46221010911 (`0ab9dedb`),
    46189856392 (`5ac1834f`).
  - Same bytes across three runner CPUs (EPYC 7763, 9V74, 9V45) and seven commits, rustc 1.100.1.
    The size is deterministic per commit and toolchain; no run of one commit differed.
- **CI, full:** the gate's own line is in the **pages** workflow, job `build + browser smoke`, step
  `Assemble the demo` (`just demo-build` → `demo-assemble.mjs`). It prints only MB:
  `demo-assemble: vendored crustyimg-wasm 0.8.2 → demo/vendor/ (5.87 MB raw, 1.26 MB brotli; \`name\`
  section 42 B → size-profiled ✓)`. The same step's `wasm-size` banner gives brotli **1,315,149 B**
  (raw 6,154,775 B) on pages runs 47973410843 (`2d7f53e1`), 47420185100, 47143145415, 47132430263,
  46221010956 and 46189856344. CI does not print the gate's exact node figure anywhere.
- **Mac, this session** (fresh target dirs, worktree path and a scratch path give identical bytes):
  - slim: raw 4,173,568 B, brotli 837,346 B, node 837,346 B, `name` 42 B;
  - full: raw 6,152,592 B, brotli 1,315,241 B, node **1,315,997 B**, `name` 42 B.
- **Mac vs CI:** slim +505 B brotli (+0.06%), full +92 B brotli (SPEC-122 found 57 B for the full
  build). Raw goes the other way (Mac −3,161 B slim, −2,183 B full). Node and CLI brotli agree on
  the slim build to the byte and differ by 756 B on the full one (node's default window is smaller,
  which only bites above 4 MiB raw).
- **The full gate today:** node 1,315,997 B on the Mac is **+3.91%** over the 1,266,535 B baseline,
  **13,865 B** under `WASM_BROTLI_MAX` 1,329,862 B (1.09% of baseline). On CI's CLI figure:
  +3.84%, 14,713 B of headroom. It is inside its band, with about a fifth of the upward room left.
- The Mac's slim size moved since SPEC-165's build (834,585 B then, 837,346 B now) with no source
  change: rebuilding SPEC-165's parent today gives 836,530 B, not the 833,619 B it read then, so
  the +2,911 B is the Mac toolchain (1.100.0 → 1.100.1), not code. The `serde_json` 1.0.150 → 1.0.157
  bump in `2d7f53e1` moves neither build by a byte (measured: `61e20b3e` vs `2d7f53e1`, both builds).

### The stage's growth (slim brotli)

Measured from CI logs (`brotli -q 11`, the `Parity harness` banner) unless noted:

- `c8aa9c03`, SPEC-142's merge, STAGE-060's first spec (2026-10-31, run 41275591131, rustc 1.99.1):
  **817,257 B** (raw 4,085,170 B). SPEC-142 added only a harness, so this is the stage's start.
- `ba1bc781`, just before SPEC-163 (2026-11-25, runs 45680903050 and 45645463705, rustc 1.100.0):
  836,034 B. The +18,777 B between is other stages' Rust (STAGE-057/058/059's geometry ops,
  SPEC-145 to SPEC-160) and the 1.99.1 → 1.100.0 toolchain, not STAGE-060 work. No log between
  splits the two.
- SPEC-163 `3de9f64b` (run 45863662396): 836,219 B, **+185 B**. (Quoted, Mac: +380 B, SPEC-164's
  `## Build Completion`, 833,239 → 833,619 B.)
- SPEC-161 `409f492f` (run 45915298945): 836,219 B, **0 B**.
- SPEC-164 `81905d94` (run 46057249508): 836,219 B, **0 B**.
- SPEC-165 `5ac1834f` (run 46189856392): 836,841 B, **+622 B**, but the runner's rustc moved
  1.100.0 → 1.100.1 between the two runs, so CI's delta mixes code and toolchain. Measured this
  session on one toolchain (1.100.1), `f4919e5e` → `5ac1834f`: **+816 B** (836,530 → 837,346).
  Quoted: +697 B at SPEC-165's frame (`markMetrics`), +966 B at its build (the verdict export,
  834,585 B, Mac).
- SPEC-166 `0ab9dedb`, SPEC-167 `9d43738a`, SPEC-168 `424b5a76`: 836,841 B each, **0 B** (page JS and
  tests only).
- **STAGE-060's own growth: +807 B brotli on CI (+185 SPEC-163, +622 SPEC-165), +0.10%.** The
  bundle moved +19,584 B (+2.40%) over the stage's calendar window, of which 18,777 B is other
  stages and the toolchain.

### Does the full gate stand in? No.

- **Feature graphs** (`cargo tree -e normal,features --target wasm32-unknown-unknown`): slim has
  108 crates, full 135. The 27 full-only crates are the SVG stack (`resvg`, `usvg`, `tiny-skia`,
  `harfrust`, `fontdb`, `kurbo`, `roxmltree`, …). Four shared crates get extra features in the full
  build: `bytemuck` (`aarch64_simd`), `log` (`std`), `read-fonts` (`experimental_font_api`) and `rgb`
  (`argb`, `as-bytes`, `bytemuck`, `default`, `grb`). `src/image/mod.rs` has two
  `cfg(not(feature = "svg"))` items compiled into the slim build only.
- **Measured pair 1, SPEC-165's wasm export** (`f4919e5e` → `5ac1834f`, same toolchain, Mac):
  - slim: raw +2,053 B, brotli **+816 B**, node +816 B;
  - full: raw +2,054 B, brotli **−218 B**, node **+239 B**.

  The raw growth matches to 1 B. The brotli growth does not: it differs by 577 B on the gate's own
  measure and by 1,034 B, with the sign flipped, on `wasm-size`'s. Shared code moves both builds'
  raw bytes the same, but the compressed size each gate reads moves by up to ~1 KB differently.
- **Measured pair 2, the `serde_json` bump** (`61e20b3e` → `2d7f53e1`): 0 B in both builds.
- **The decisive gap is not shared code.** The full gate reads only `pkg/`. Anything that changes the
  slim build alone, the feature string in `wasm-build-slim` or `ddphotos-parity`, the profile
  variables on the parity job's `just --set` call, or the two slim-only `cfg` items, cannot reach
  it. And on shared growth it only trips past +13,865 B, which is +1.66% of the slim build; its
  floor is 112,789 B below the full build today, so it cannot see a lost encoder in the slim build
  either.

### What a slim gate must catch (question 4, Mac)

- **slim** (`--no-default-features --features avif`, profiled): raw 4,173,568 B, brotli 837,346 B,
  node 837,346 B, `name` **42 B**.
- **lean** (`--no-default-features`, profiled, no AVIF): raw 2,193,628 B, brotli **558,167 B**,
  `name` 42 B. −33.3% from slim.
- **full** (slim flags dropped: `avif,svg`, profiled): raw 6,152,592 B, brotli 1,315,241 B, node
  **1,315,997 B**, `name` 42 B. +57.2% over slim.
- **slim, stock profile** (no `CARGO_PROFILE_RELEASE_*`): raw 5,611,369 B, brotli 983,309 B, node
  **983,707 B**, `name` **897,024 B**. +17.5% over slim.

Against a slim baseline of 836,841 B (CI) at ±5% (band 794,999 … 878,683 B):

- `WASM_NAME_SECTION_MAX` (4,096 B) catches the stock profile by four orders of magnitude, and
  passes the other three (42 B). Unchanged from the full build's reasoning.
- The +5% ceiling (878,683 B) catches the full build by 437,314 B and the stock profile a second
  time by 105,024 B.
- **The floor, re-derived:** 836,841 × 0.95 = **794,999 B**. The lean build is 236,832 B under it
  (29.8% below the floor), so a lost AVIF encoder still trips it, by more than the full floor's
  margin (215,964 B, SPEC-128).
- The real slim build sits +0.06% (Mac) and 0.00% (CI) from the baseline, 41,842 B from either
  edge.
- The full build lands 49.8% above the slim band's ceiling. Nothing a feature-string mistake can
  produce sits inside it.

### Where the gate runs

- **Recommended: a new step after `Parity harness` in the `ddphotos page parity` job**, reading
  `target/ddphotos-parity/pkg-slim`, with `if: ${{ !cancelled() }}` so a parity row failure still
  reports the size. The job runs on every PR and push whose files `scripts/ci-code-paths.sh`
  classifies as code (`needs.changes.outputs.code == 'true'`), the same set as the required legs.
  It is **not a required check**; today only the three `build / test / clippy / fmt` legs are
  (`gh api …/branches/main/protection`).
- A red reads as the `ddphotos page parity (native vs wasm)` job failing on its own named step, with
  one line saying which check failed and its numbers (the scratch gate's lines below are the shape).
  The parity and page steps stay green, so the cause is unambiguous.
- The other options lose. Folding it into the `Parity harness` step hides it inside a long harness
  log, and a parity red masks it. `tests/ddphotos_page.mjs --pkg` mixes a size assertion into the
  page check. `scripts/ddphotos-edit-install.mjs` takes any package dir (`[pkg]`, default `pkg/`), so
  a slim band there would refuse a deliberate full-build install.
- **Locally:** `just ddphotos-edit-install` should run the same check on `pkg-slim/` between
  `wasm-build-slim` and the copy, and refuse the same three cases, as `demo-assemble.mjs` refuses
  before vendoring. Mac sits 0.06% from the CI baseline, so a user never trips it by building on a
  Mac. The hand-run script with a named package stays unchecked.

### The candidate fixes

- **(a) A slim baseline, tolerance and floor in `wasm-artifact.mjs`, asserted in CI.** Margins: real
  slim +0.06% / 0.00% (41,842 B each way); lean 236,832 B under the floor; full 437,314 B over;
  stock profile caught by `name` (897,024 B vs 4,096 B) and by 105,024 B over. It reuses
  `WASM_BROTLI_TOLERANCE` and `nameSectionSize`, and costs no build time (the job already builds
  `pkg-slim`). **Recommended.**
- **(b) A Success Criteria amendment saying the full gate stands in.** Loses. The full gate never
  reads `pkg-slim` (negative control below), its brotli delta on shared code differs from the slim
  build's by up to 1,034 B and can flip sign (pair 1), and its upward headroom is 13,865 B, so it
  would catch at best a +1.66% slim regression and only when the code is shared.
- **(c1) Assert the full − slim brotli difference.** CI today: 1,315,149 − 836,841 = 478,308 B (Mac,
  node 478,651 B). It catches dropped slim flags (difference → 0) and a lost encoder (difference
  +279,179 B) but is blind to growth both builds share, which is most growth. It also needs both
  builds in one job; the parity job builds only the slim one, so it adds a ~6 MB-raw full wasm build
  to CI. Loses to (a), which catches everything (c1) does without the second build.
- **(c2) Fingerprint only (`name` section on `pkg-slim`), no band.** Catches the stock profile, misses
  the lost encoder and dropped flags. Loses.
- **(c3) Point the existing full gate at `pkg-slim`.** Red at once: 837,346 B is −33.89% from the
  full baseline (driven: `full-gate RED pkg-slim/crustyimg_bg.wasm: 837346 B brotli vs
  1203208..1329862 (-33.89% from 1266535), name 42 B`). Not a fix.
- **DEC-066 holds the size ledger** (its ablation table carries the SPEC-122 and SPEC-128 baseline
  moves, and `wasm-artifact.mjs` points to it). Recommendation: add a slim-baseline row there at
  ship, stating 836,841 B, its source run, and that it is a second baseline, not a lever. Whether
  that is a DEC-066 amendment or a new DEC is the design's call; the frame writes neither.

### The negative controls

Driven with a scratch copy of `wasm-artifact.mjs` plus three slim constants
(`WASM_SLIM_BROTLI_BASELINE = 836_841`, ±`WASM_BROTLI_TOLERANCE`) and a 20-line checker using the
module's own `nameSectionSize` and node brotli. No working file was touched.

Under (a):

- `slim-gate GREEN …/pkg-slim/crustyimg_bg.wasm: 837346 B brotli in 794999..878683 (0.06% from 836841), name 42 B`
- `slim-gate RED …/pkg-lean/crustyimg_bg.wasm: 558167 B brotli is under the slim floor 794999 B (836841 B -5%): is avif missing?`
- `slim-gate RED …/pkg-full/crustyimg_bg.wasm: 1315997 B brotli is over the slim band (794999..878683, 836841 B +-5%)`
- `slim-gate RED …/pkg-slimstock/crustyimg_bg.wasm: name section 897024 B > 4096 B: not the size-profiled build; 983707 B brotli is over the slim band (794999..878683, 836841 B +-5%)`
- Both of pair 1's slim builds pass: `-0.04%` (`f4919e5e`) and `0.06%` (`5ac1834f`).

Against (b), with the real full gate's constants imported from `scripts/lib/wasm-artifact.mjs`:

- Dropping the slim flags grows the page's bundle from 837,346 B to 1,315,997 B (+57.2%). The full
  gate's input, `pkg/`, is the same build either way, so it reads:
  `full-gate GREEN pkg-full/crustyimg_bg.wasm: 1315997 B brotli vs 1203208..1329862 (3.91% from 1266535), name 42 B`.
- Pair 1 through the full gate: `GREEN … 1315758 B … (3.89% …)` before, `GREEN … 1315997 B …
  (3.91% …)` after, while the slim build grew +816 B.
- No change that grows only the slim build trips the full gate, so (b) loses.

### Sizing

**[S].** One constant block and its note in `wasm-artifact.mjs`, one small checker (or a slim mode
on a shared function factored from `demo-assemble.mjs`), one CI step, one justfile line, a self-test
for the checker's red paths, and the ledger and stage text at ship. No Rust, no page change, no
new build in CI. The numbers above are already measured, so design has little left to find.

### Scope

- **In:** slim constants and their note in `scripts/lib/wasm-artifact.mjs`; a checker for `pkg-slim`;
  a `ddphotos page parity` step running it; `just ddphotos-edit-install` running it before the
  copy; a negative control proving each red path; STAGE-060's size criterion naming the slim gate
  and stating the growth above; the DEC-066 ledger row (recommended).
- **Out:** see `### Out of scope` below.

### Rough build file list

- `scripts/lib/wasm-artifact.mjs`: slim baseline and min/max, a note in the SPEC-122/128 style.
- `scripts/wasm-slim-gate.mjs` (new; or a shared check factored out of `demo-assemble.mjs`).
- `.github/workflows/ci.yml`: one step in `ddphotos-parity`.
- `justfile`: `ddphotos-edit-install` runs the check between `wasm-build-slim` and the copy.
- A self-test for the checker (a `--self-test` flag on it, or a `tests/*.mjs`), wired into the same
  CI step.
- At ship: STAGE-060's Success Criteria text; DEC-066's ledger (or a new DEC).

### Open maintainer questions

1. **Can design and build be one cycle?** The fix is S and every number is measured here. The
   baseline should come from the gate's own CI figure (node brotli, which CI prints nowhere yet),
   and only the build's PR can produce that, as SPEC-122 and SPEC-128 did. *Recommendation: yes, one
   design+build cycle on Sonnet, with the baseline taken from the new step's first CI line and
   checked against 836,841 B.*
2. **Should `just ddphotos-edit-install` refuse, or only warn, outside the band?** *Recommendation:
   refuse all three cases, like `demo-assemble.mjs`. The Mac reads 0.06% from the CI baseline, so a
   refusal means a real regression on `main`, and installing an encoder-less page is worse than not
   installing.*
3. **Should the full gate's shrinking headroom be looked at?** It is 13,865 B (1.09%) under its
   ceiling, and this spec leaves it alone, as settled. *Recommendation: no action now; the next spec
   that adds Rust to the wasm surface measures against it at frame.*
4. **Making `ddphotos page parity` a required check** is the maintainer's call and out of this spec.
   *Recommendation: leave it non-required. The gate's red is visible on every code PR, and the job
   needs a browser and a Python venv, so it is the flakiest place to put a merge block.*

### Maintainer rulings (2026-12-08)

1. **Design and build run as one cycle, on Opus** (not Sonnet). The session writes the design into
   this spec on `main` first, then builds on its own branch. The baseline starts at CI's 836,841 B
   (`brotli -q 11`, seven `main` runs). If the new step's first CI line, which uses the gate's node
   brotli, reads a different figure, the baseline moves to that figure in its own commit, as
   SPEC-122 and SPEC-128 did.
2. **`just ddphotos-edit-install` refuses** all three cases outside the band, as `demo-assemble.mjs`
   does. It does not merely warn.
3. **The full gate's headroom: no action now.** The next spec that adds Rust to the wasm build
   measures against it at its frame.
4. **`ddphotos page parity` stays a non-required check.**

## Design

*Designed 2026-12-08 on `main` at `36cd4ca7`, Opus, in the same session as the build (maintainer
ruling 1). Open-PR map taken 2026-12-08 14:01 PST (below).*

### D1. The checker's shape: a new `scripts/wasm-slim-gate.mjs`

A standalone script, not a slim mode factored out of `demo-assemble.mjs`. `demo-assemble.mjs` and
`tests/npm_smoke.mjs` are not touched, so their output and exit codes cannot change and need no
proof beyond `git diff --name-only` not listing them. The shared parts are already shared: the
checker imports `WASM_NAME_SECTION_MAX`, `WASM_BROTLI_TOLERANCE` (through the new slim constants)
and `nameSectionSize` from `scripts/lib/wasm-artifact.mjs`, and measures with node's
`zlib.brotliCompressSync` at its defaults, as both full-gate callers do.

- `node scripts/wasm-slim-gate.mjs <pkg dir>` reads `<pkg dir>/crustyimg_bg.wasm`, resolved against
  the current directory. The argument is required: no default, so no caller can silently read
  `pkg/`.
- `node scripts/wasm-slim-gate.mjs --self-test` drives every path on synthetic bytes (D3).
- No argument, or more than one: a usage line on stderr, exit 2.

New constants in `wasm-artifact.mjs`, beside the full ones and with a note in the SPEC-122/128
ledger style:

```js
export const WASM_SLIM_BROTLI_BASELINE = 836_841;
export const WASM_SLIM_BROTLI_MAX = Math.round(WASM_SLIM_BROTLI_BASELINE * (1 + WASM_BROTLI_TOLERANCE));
export const WASM_SLIM_BROTLI_MIN = Math.round(WASM_SLIM_BROTLI_BASELINE * (1 - WASM_BROTLI_TOLERANCE));
```

That is 878,683 and 794,999. The note says what the slim build is, where the figure came from
(CI, `brotli -q 11`, seven `main` runs, until the gate's own node line replaces it), the re-derived
floor (lean 558,167 B, 236,832 B under it), and that it is a second baseline, not a lever.

### D2. Its lines (stdout on GREEN, stderr on RED)

`<file>` is the path as given plus `/crustyimg_bg.wasm`, e.g.
`target/ddphotos-parity/pkg-slim/crustyimg_bg.wasm`.

- Pass, exit 0:
  `slim-gate GREEN <file>: 837346 B brotli in 794999..878683 (0.06% from 836841), name 42 B`
- Fail, exit 1, one line, every failing reason joined by `; ` in this order (name, floor,
  ceiling):
  `slim-gate RED <file>: <reason>[; <reason>]`
  - name: `name section 897024 B > 4096 B: not the size-profiled build`
  - floor: `558167 B brotli is under the slim floor 794999 B (836841 B -5%): is avif missing?`
  - ceiling: `1315997 B brotli is over the slim band (794999..878683, 836841 B +-5%)`
- Missing file, exit 1: `slim-gate RED <file>: no such file (run 'just wasm-build-slim' first)`
- Usage, exit 2: `usage: node scripts/wasm-slim-gate.mjs <pkg dir> | --self-test`

The floor and ceiling cannot both fire; the name check is independent of both, so the reachable
multi-reason lines are name + floor and name + ceiling. The percentage is
`((brotli - base) / base * 100).toFixed(2)`, signed as the frame's lines were.

### D3. The self-test: `--self-test`, called first in the same CI step

It writes synthetic modules into a fresh `mkdtemp` directory under `os.tmpdir()` (one subdirectory
per case, removed in a `finally`), then **spawns the script itself** on each subdirectory
(`process.execPath`, the script's own path, the subdirectory, `cwd` the repo root), so it drives the
real CLI path: argument, path join, read, measure, print, exit code.

A synthetic module is the 8-byte wasm header, then an optional custom section named `name` with a
chosen payload of zeros (compressible, so it adds almost no brotli), then a custom section named
`filler` of xorshift32 bytes (incompressible: node brotli of n such bytes measured n + 5 B, about
200 ms for 1 MB). The brotli target is set by the filler size. **Every target is a literal**, not
derived from the slim constants, so a mutant that moves the constants cannot move the fixture with
them.

The cases, each asserting the exit code and that its output line carries each expected reason (and
no other):

1. `in-band`: filler 836,841 B, no `name` → exit 0, `slim-gate GREEN`, `name 0 B`.
2. `under-floor`: filler 700,000 B → exit 1, `under the slim floor`, not `over`, not `name section`.
3. `over-ceiling`: filler 1,000,000 B → exit 1, `over the slim band`, not `under`, not `name
   section`.
4. `fat-name`: `name` payload 8,192 B of zeros, filler 836,841 B → exit 1, `name section 8192 B >
   4096 B`, not `under`, not `over`.
5. `fat-name-and-over`: `name` 8,192 B, filler 1,000,000 B → exit 1, both `name section` and `over
   the slim band` (every reason printed).
6. `missing`: an empty subdirectory → exit 1, `no such file`.
7. `usage`: no argument → exit 2, `usage:`.
8. `at-edges` (in-process, not spawned): `WASM_SLIM_BROTLI_MIN` is 794,999 and `WASM_SLIM_BROTLI_MAX`
   is 878,683, asserted as literals against the module's exports. This pins the band itself;
   cases 1–3 pin which side each check fires on.

It prints `slim-gate self-test: <name> ok` per case and `slim-gate self-test: 8/8 ok`, exit 0; on a
failure, `slim-gate self-test: <name> FAILED: <why>` for every failing case and exit 1 at the end
(all cases run, so one run gives the whole red set).

Case 8 means a deliberate baseline move edits two literals in the self-test as well as the
constant. That is the point: the move is visible in the diff twice.

### D4. Coverage map (AGENTS §15, shapes × reads)

The one input is the path argument; the reads are "exists", "read bytes", "walk sections",
"brotli".

- Argument missing → usage, exit 2 (case 7).
- Directory missing, or file missing in an existing directory → `no such file`, exit 1 (case 6
  covers the file; a missing directory takes the same `readFileSync` ENOENT branch, no row needed).
- Regular file → cases 1–5.
- Symlink to a file → `readFileSync` follows it; that is the wanted behaviour (no row: no branch
  differs).
- Dangling symlink → ENOENT, same as missing (no row).
- Directory where the file should be (`crustyimg_bg.wasm/`) → EISDIR. The script reports any read
  error as RED with the error's code, exit 1; no row, since it cannot be green.
- Truncated or non-wasm bytes → the section walker stops at the first malformed section
  (`end > buf.length`) and the size check still runs on the bytes; a short file is far under the
  floor, so it cannot be green (no row).
- Predicate clauses, each with an input passing the other two: name (case 4), floor (case 2),
  ceiling (case 3).
- Between steps: the check runs before any copy, so a refusal leaves the destination as it was
  (verified by the build's install refusal, AC-6). No write happens in the checker except the
  self-test's temp dir, removed in `finally`.

### D5. The real negative controls (build, each in its own `CARGO_TARGET_DIR` in the scratchpad)

Through the `wasm-build` recipe, which carries the `justfile`'s `_wasm_profile`
(`CARGO_PROFILE_RELEASE_LTO=fat CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 CARGO_PROFILE_RELEASE_STRIP=true`),
with `S` the scratchpad:

- slim (green): `CARGO_TARGET_DIR=$S/t-slim just --set _wasm_features " --no-default-features --features avif" --set _wasm_out $S/pkg-slim wasm-build`, then `node scripts/wasm-slim-gate.mjs $S/pkg-slim`
- lean (red, under the floor): `CARGO_TARGET_DIR=$S/t-lean just --set _wasm_features " --no-default-features" --set _wasm_out $S/pkg-lean wasm-build`, then the checker on `$S/pkg-lean`
- full (red, over the ceiling): `CARGO_TARGET_DIR=$S/t-full just --set _wasm_out $S/pkg-full wasm-build`, then the checker on `$S/pkg-full`

No profile variable is hand-copied. The stock profile is not
built: case 4 drives the fat-name path.

### D6. The `justfile` line

```
ddphotos-edit-install dir: wasm-build-slim
    @node scripts/wasm-slim-gate.mjs pkg-slim
    @node scripts/ddphotos-edit-install.mjs "{{dir}}" pkg-slim
```

`just` stops at the first line that exits non-zero, and the checker writes nothing, so a refusal
leaves the destination untouched: no half-copied install. A GREEN line is printed before the copy.
The hand-run `node scripts/ddphotos-edit-install.mjs <dir> [pkg]` stays unchecked (Out of scope).

### D7. The CI step

Placed **after `Edit page in headless Chrome`**, before `Clippy (wasm32 library)`: still after
`Parity harness`, as ruled, but a slim-gate red then cannot skip the page step (whose implicit
`if: success()` would skip it if the gate came first), so the parity and page steps report on their
own.

```yaml
      # The slim bundle's size gate: the self-test drives the checker's red paths on
      # synthetic bytes, then the real check reads the bundle the parity step built. It
      # runs even after a failed step; after a failed build pkg-slim may be an older
      # commit's (target/ comes back from the cache), so read it beside the parity step.
      - name: Slim wasm size gate
        if: ${{ !cancelled() }}
        run: |
          node scripts/wasm-slim-gate.mjs --self-test
          node scripts/wasm-slim-gate.mjs target/ddphotos-parity/pkg-slim
```

The default `bash -e` shell stops at a red self-test, so a broken checker never reports on the
real bundle.

### D8. Mutants (each a one-match edit on a scratch copy of the file named; red set from one full `--self-test` run)

- **M1 drop the floor check** (`scripts/wasm-slim-gate.mjs`):
  `if (brotli < WASM_SLIM_BROTLI_MIN)` → `if (false)`. Expected killers: `under-floor`.
- **M2 drop the ceiling check**: `if (brotli > WASM_SLIM_BROTLI_MAX)` → `if (false)`. Expected
  killers: `over-ceiling`, `fat-name-and-over`.
- **M3 drop the name check**: `if (name > WASM_NAME_SECTION_MAX)` → `if (false)`. Expected killers:
  `fat-name`, `fat-name-and-over`.
- **M4 compare against the full baseline** (`scripts/lib/wasm-artifact.mjs`):
  `export const WASM_SLIM_BROTLI_BASELINE = 836_841;` →
  `export const WASM_SLIM_BROTLI_BASELINE = WASM_BROTLI_BASELINE;`. Expected killers: `in-band`,
  `over-ceiling`, `fat-name`, `at-edges` (and others whose reason sets change).
- **M5 read `pkg/` instead of the path given** (`scripts/wasm-slim-gate.mjs`):
  `resolve(pkgArg)` → `resolve(repoRoot, "pkg")`. Expected killers: every spawned case whose fixture
  differs from whatever `pkg/` holds (in CI and a clean checkout `pkg/` is absent, so all of 1–5
  read `no such file`).
- **V1 floor `<` → `<=`** (added at ship): survived 8/8 at `3b403f1d` (verify); red at `at-edges`, 7/8, after the punch list.
- **V2 ceiling `>` → `>=`** (added at ship): survived 8/8 at `3b403f1d` (verify); red at `at-edges`, 7/8, after the punch list.
- **Name `>` → `>=`** (added at ship): red at `at-edges`, 7/8, after the punch list (punch list).
- **`justfile` gate line moved after the copy, or removed** (added at ship): uncaught by any check (verify).
- **CI step's `--self-test` line dropped** (added at ship): uncaught (verify).
- **CI step pointed at `pkg/`** (added at ship): caught by the gate itself, `no such file` (verify).

The expected killers are predictions; the build pastes the actual red set from the run.

## Inputs

- **Files to read:** `scripts/lib/wasm-artifact.mjs` (constants, `nameSectionSize`);
  `scripts/demo-assemble.mjs` and `tests/npm_smoke.mjs` (the full gate's callers, for the message
  shape; not edited); `justfile` (`wasm-build`, `_wasm_profile`, `wasm-build-slim`,
  `ddphotos-parity`, `ddphotos-edit-install`); `.github/workflows/ci.yml` (`ddphotos-parity` job);
  `decisions/DEC-066-wasm-bundle-size-levers.md`.
- **External APIs:** none.
- **Related code paths:** `scripts/`, `.github/workflows/ci.yml`.

## Outputs

- **Files created:** `scripts/wasm-slim-gate.mjs`: the checker and its `--self-test`.
- **Files modified:**
  - `scripts/lib/wasm-artifact.mjs`: `WASM_SLIM_BROTLI_BASELINE`/`_MAX`/`_MIN` and their note;
    nothing else moves.
  - `.github/workflows/ci.yml`: one step, `Slim wasm size gate`, in `ddphotos-parity` (D7).
  - `justfile`: one line in `ddphotos-edit-install` (D6).
- **New exports:** `WASM_SLIM_BROTLI_BASELINE`, `WASM_SLIM_BROTLI_MAX`, `WASM_SLIM_BROTLI_MIN`
  (numbers).
- **Database changes:** none.

## Acceptance Criteria

- [x] **AC-1** Nothing guards the slim build before the change: `/usr/bin/grep` over `ci.yml` and
  `scripts/` finds no reader of `pkg-slim`'s size, and a lean build in `pkg-slim/` is copied by
  `node scripts/ddphotos-edit-install.mjs <scratch> pkg-slim` without complaint. *Evidence: the
  quoted grep and copy lines (red first).*
- [x] **AC-2** `node scripts/wasm-slim-gate.mjs --self-test` prints `8/8 ok`, exit 0. *Evidence:
  the run's output and `$?`.*
- [x] **AC-3** The real slim build is GREEN, lean is RED under the floor, full is RED over the
  ceiling, each through the real checker on its own target dir. *Evidence: the three lines and exit
  codes (D5).*
- [x] **AC-4** Each mutant M1–M5 turns at least one self-test case red, on a copy shown to differ
  (`cmp`, byte count) with the edit matched once. *Evidence: each red set, pasted from one full run.*
- [x] **AC-5** `just ddphotos-edit-install <scratch>` on the real slim build prints the GREEN line
  and copies. *Evidence: the output and a listing of `<scratch>/vendor/`.*
- [x] **AC-6** With a lean `pkg-slim`, `just ddphotos-edit-install <scratch2>` prints the RED line,
  exits non-zero, and `<scratch2>` is unchanged. *Evidence: the output, `$?`, and a before/after
  listing (empty both times).* The recipe's `wasm-build-slim` dependency rebuilds `pkg-slim/`
  first, so this control runs the recipe's two body lines by hand on a lean `pkg-slim/`
  (`node scripts/wasm-slim-gate.mjs pkg-slim && node scripts/ddphotos-edit-install.mjs …`, the
  same `&&` semantics `just` gives), or with `just --set` pointing the dependency at a lean build;
  the build states which.
- [x] **AC-7** CI's `ddphotos page parity` job runs `Slim wasm size gate` and it is green, with the
  self-test's `8/8 ok` and a GREEN line for `target/ddphotos-parity/pkg-slim`. *Evidence: the line
  with run and job ids. If its brotli figure is not 836,841 B, the baseline moves to it in its own
  commit with a ledger note quoting the run and job ids, and that run's line is quoted too.*
- [x] **AC-8** The full gate is unchanged: `git diff origin/main --name-only` lists only the five
  files in Outputs plus the spec and timeline; the full constants' lines are untouched in the diff.
  *Evidence: the name list and `git diff -U0` of `wasm-artifact.mjs` showing additions only.*

## Failing Tests

- **`scripts/wasm-slim-gate.mjs --self-test`** (new; no file exists before the build, so every case
  is red by absence)
  - `"in-band"` — asserts: exit 0, `slim-gate GREEN`, `name 0 B`.
  - `"under-floor"` — asserts: exit 1, `under the slim floor` only.
  - `"over-ceiling"` — asserts: exit 1, `over the slim band` only.
  - `"fat-name"` — asserts: exit 1, `name section 8192 B > 4096 B` only.
  - `"fat-name-and-over"` — asserts: exit 1, both `name section` and `over the slim band`.
  - `"missing"` — asserts: exit 1, `no such file`.
  - `"usage"` — asserts: exit 2, `usage:`.
  - `"at-edges"` — asserts: `WASM_SLIM_BROTLI_MIN === 794999`, `WASM_SLIM_BROTLI_MAX === 878683`.
    (at ship: since the punch list it also drives `reasons()` at 794998, 794999, 878683 and 878684, and name 4096 and 4097.)

## Implementation Context

*Read this section (and the files it points to) before starting
the build cycle. It is the equivalent of a handoff document, folded
into the spec since there is no separate receiving agent.*

### Decisions that apply

- `DEC-066` — the size ledger and the profile fingerprint (`strip` → no `name` section). The slim
  baseline is a second baseline in its ledger, not a lever. Its row and `affected_scope` (which
  should gain `scripts/wasm-slim-gate.mjs` and `.github/workflows/ci.yml`) are **ship's** job; the
  build touches no DEC.
- `DEC-065` — the AVIF encoder is in the wasm build; the floor exists to catch its loss.

### Constraints that apply

- `one-spec-per-pr` — this branch carries SPEC-169 only.
- No Rust, page, DEC or required-check change (Settled in the build prompt).

### Overlap with other open work

- none, as of 2026-12-08 14:01 PST (`gh pr list --state open --json number,title,files` returned no
  open PR).

### Prior related work

- `SPEC-075` — the profile fingerprint in `wasm-artifact.mjs`.
- `SPEC-122`, `SPEC-128` — the full baseline's two deliberate moves, each from the gate's own CI
  figure; the style this spec's note and any baseline move follow.
- `SPEC-161` — the slim build and `just ddphotos-edit-install`; found this gap at its frame.

### Out of scope (for this spec specifically)

Explicit list of what this spec does NOT include. If any of these feel
necessary during build, create a new spec rather than expanding this one.

- Shrinking the slim build, changing its feature set (`--no-default-features --features avif`), or
  any page change.
- The full build's gate: its baseline, tolerance, floor and fingerprint stay as they are, even with
  13,865 B of upward headroom left.
- `wasm-opt` (stays off, DEC-066).
- Making `ddphotos page parity` (or any job but the three `build / test / clippy / fmt` legs) a
  required check.
- A gate in `scripts/ddphotos-edit-install.mjs` itself: it takes any package dir, and a slim band
  there would refuse a deliberate full-build install.
- Asserting the full − slim difference, or building the full wasm in the parity job.
- Printing the gate's exact node-brotli figure from `demo-assemble.mjs` (it prints MB only); a
  separate nicety if wanted.

## Notes for the Implementer

- Comments plain: no SPEC/STAGE/DEC/PROJ ids in the checker's comments. The constant note in
  `wasm-artifact.mjs` follows the file's existing ledger style, which does name specs.
- What this makes false (AGENTS §15 sweep): `wasm-artifact.mjs`'s header says the fingerprint is
  shared "by every gate"; still true. `ddphotos-edit-install.mjs`'s header doesn't mention a check
  and stays unchanged (the check is in the recipe, not the script). The `ddphotos-parity` job's
  page-step comment says it "runs only after a green parity step"; still true, since the new step
  goes after it.
- Brotli on the real slim build takes several seconds at node's default quality; that is fine in
  CI (no new build) and on install.
- If the node figure CI prints differs from 836,841 B, move the constant **and** the two `at-edges`
  literals in one commit, with the ledger note.

---

## Build Completion

*Filled in at the end of the **build** cycle, before advancing to verify.*

- **Branch:** `ci/spec-169-slim-wasm-gate` (from the design commit `7f7cc270` on `main`)
- **PR (if applicable):** #284 (draft), code at `e20bc66c`
- **All acceptance criteria met?** yes
  - AC-1 (red first): `/usr/bin/grep -rn "pkg-slim" .github/workflows/ci.yml scripts/` finds only the page step's `--pkg` argument, its comment, and `ddphotos-edit-install.mjs`'s usage comments; `/usr/bin/grep -rn "brotliCompressSync\|wasm-artifact\|WASM_BROTLI"` finds only `demo-assemble.mjs` (reads `pkg/`) and the module itself. A lean build (2,193,628 B raw) copied into `pkg-slim/` was installed by `node scripts/ddphotos-edit-install.mjs <scratch> pkg-slim` (unchanged from `main`): `edit page installed in …/dest-redfirst`, exit 0, `vendor/crustyimg_bg.wasm` 2193628 B.
  - AC-2: `node scripts/wasm-slim-gate.mjs --self-test` → `slim-gate self-test: 8/8 ok`, exit 0 (Mac and CI).
  - AC-3 (real builds, `just … wasm-build`, own `CARGO_TARGET_DIR` each, Mac):
    - slim: `slim-gate GREEN …/pkg-slim/crustyimg_bg.wasm: 837346 B brotli in 794999..878683 (0.06% from 836841), name 42 B`, exit 0
    - lean: `slim-gate RED …/pkg-lean/crustyimg_bg.wasm: 558167 B brotli is under the slim floor 794999 B (836841 B -5%): is avif missing?`, exit 1
    - full: `slim-gate RED …/pkg-full/crustyimg_bg.wasm: 1315997 B brotli is over the slim band (794999..878683, 836841 B +-5%)`, exit 1
  - AC-4: every mutant killed; red sets below.
  - AC-5: `CARGO_TARGET_DIR=<scratch>/t-slim just ddphotos-edit-install <scratch>/dest-ok` → `slim-gate GREEN pkg-slim/crustyimg_bg.wasm: 837346 B brotli in 794999..878683 (0.06% from 836841), name 42 B` then `edit page installed in …/dest-ok`, exit 0; `vendor/` holds `crustyimg_bg.wasm` 4173568 B and `crustyimg.js`.
  - AC-6: with the lean build in `pkg-slim/`, the recipe's two body lines by hand (`node scripts/wasm-slim-gate.mjs pkg-slim && node scripts/ddphotos-edit-install.mjs <scratch>/dest-refuse pkg-slim`; the recipe's `wasm-build-slim` dependency hard-codes the avif features, so `just --set` cannot feed it a lean build) → `slim-gate RED pkg-slim/crustyimg_bg.wasm: 558167 B brotli is under the slim floor 794999 B (836841 B -5%): is avif missing?`, exit 1; `dest-refuse` had 0 entries before and 0 after.
  - AC-7: run 48172880580, job 147855274899 (`ddphotos page parity (native vs wasm)`, pass): `slim-gate self-test: 8/8 ok` and `slim-gate GREEN target/ddphotos-parity/pkg-slim/crustyimg_bg.wasm: 836841 B brotli in 794999..878683 (0.00% from 836841), name 42 B`. The node figure equals the CLI baseline (`brotli: 0.80 MB (836841 B)` in the same job's `Parity harness`), so **the baseline did not move**. Every other check on the PR passed or skipped.
  - AC-8: `git diff --name-only origin/main` at `e20bc66c`: `.github/workflows/ci.yml`, `justfile`, `scripts/lib/wasm-artifact.mjs`, `scripts/wasm-slim-gate.mjs`; `wasm-artifact.mjs`'s diff is 20 added lines, 0 removed (full constants untouched).
- **Mutants** (each a one-match edit on a scratch copy of `scripts/` (gate + `lib/`), `cmp` showing the difference, red set pasted from one full `--self-test` run of the copy):
  - M1 drop floor, `if (brotli < WASM_SLIM_BROTLI_MIN)` → `if (false)`: matches=1; differ at char 2839, line 71; 8236 → 8212 B. Red: `under-floor` (exit 0, wanted 1). 7/8.
  - M2 drop ceiling, `if (brotli > WASM_SLIM_BROTLI_MAX)` → `if (false)`: matches=1; char 3006, line 74; 8236 → 8212 B. Red: `over-ceiling`, `fat-name-and-over`. 6/8.
  - M3 drop name, `if (name > WASM_NAME_SECTION_MAX)` → `if (false)`: matches=1; char 2695, line 68; 8236 → 8213 B. Red: `fat-name`, `fat-name-and-over`. 6/8.
  - M4 full baseline, `export const WASM_SLIM_BROTLI_BASELINE = 836_841;` → `= WASM_BROTLI_BASELINE;` in `wasm-artifact.mjs`: matches=1; char 5697, line 90; 7047 → 7060 B. Red: `in-band`, `over-ceiling`, `fat-name`, `fat-name-and-over`, `at-edges`. 3/8.
  - M5 read `pkg/`, `resolve(pkgArg)` → `resolve(repoRoot, "pkg")`: matches=1; char 2176, line 52; 8236 → 8245 B. Red: `in-band`, `under-floor`, `over-ceiling`, `fat-name`, `fat-name-and-over`. 3/8.
- **New decisions emitted:**
  - none (DEC-066's ledger row and `affected_scope` are ship's)
- **Files this diff touches** (from `git diff --name-only origin/main`):
  - `scripts/wasm-slim-gate.mjs` — new: the checker and its `--self-test`
  - `scripts/lib/wasm-artifact.mjs` — `WASM_SLIM_BROTLI_BASELINE`/`_MAX`/`_MIN` and their ledger note
  - `.github/workflows/ci.yml` — `Slim wasm size gate` step in `ddphotos-parity`
  - `justfile` — gate line in `ddphotos-edit-install`
  - `projects/PROJ-017-geometry-as-recipe-steps/specs/SPEC-169-gate-the-slim-wasm-bundle-s-size.md` — this Build Completion, AC ticks, cost entries, cycle
- **Deviations from spec:**
  - The self-test's `usage` case first asserted the output did not contain `slim-gate`; the usage line names `wasm-slim-gate.mjs`, so it failed on the first run. Changed to `not: ["RED", "GREEN"]` before the commit.
  - AC-6 ran the recipe's two body lines by hand, as the AC allowed (the dependency rebuilds with avif).
  - The timeline's `design + build` line stays `[~]` on `main`; per AGENTS §13 the mark lands on `main` at verify/ship, not on this branch.
- **Follow-up work identified:**
  - At ship: DEC-066's ledger row for the slim baseline, and its `affected_scope` gaining `scripts/wasm-slim-gate.mjs` and `.github/workflows/ci.yml`; STAGE-060's size criterion naming the slim gate (already in scope for ship).

- **Punch list** (commit `420222af`, on the PR's branch):
  - Both CI comments about a stale bundle were wrong: the cache action deletes the regular files it restores under `target/ddphotos-parity/`, so a failed parity step leaves a `pkg-slim/` with no `.wasm`. The gate step's comment now says it reports "no such file" then; the page step's comment keeps its conclusion (it runs only after a green parity step) with the reason "a failed build leaves no bundle to test".
  - The decision is now a pure `reasons({ brotli, name })` that `check()` calls; the CLI's output and exit codes are unchanged (three inputs, before/after diff empty).
  - `at-edges` keeps its name and now drives `reasons` in-process: brotli 794998 red, 794999 green, 878683 green, 878684 red; name 4096 green, 4097 red; plus the three constants as literals.
  - The self-test's comment on the zeroed `name` section now says brotli adds about its own size for it (8,192 B adds 8,195 B), not "almost nothing".
  - Killed: verify's survivors V1 (`<` to `<=` at the floor) and V2 (`>` to `>=` at the ceiling) go red at `at-edges` (7/8); the name `>` to `>=` goes red at `at-edges` (7/8); M1 (floor dropped) goes red at `under-floor` and `at-edges` (6/8).
  - CI lines: see the PR; filled in below if the run had finished when this was written.

### Build-phase reflection (3 questions, short answers)

Process-focused: how did the build go? What friction did the spec create?

1. **What was unclear in the spec that slowed you down?**
   — Little. "A new step after `Parity harness`" left open whether directly after; directly after would let a gate red skip the page step, so it went after the page step (D7).

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That `wasm-build-slim` hard-codes its features, so the install refusal cannot be driven through `just` with a lean build; the design caught it in AC-6, but the frame's "refuses" control assumed it could.

3. **If you did this task again, what would you do differently?**
   — Write the self-test's negative string assertions against the actual usage text before running it; a `not` that matches the script's own name is a self-inflicted red.

---

## Reflection (Ship)

*Appended during the **ship** cycle. Outcome-focused reflection, distinct
from the process-focused build reflection above.*

1. **What would I do differently next time?**
   — Four things, from the evidence. (a) One design+build cycle on Opus, by ruling: design $1.74 plus build $2.75 (re-measured; the build's own report said $2.51) is $4.49 in one session, against SPEC-168's separate design ($6.31) and build ($1.97). Build raised no spec question and matched the design, with one self-inflicted red; but verify then found the unpinned edges the design's `at-edges` should have pinned, so the evidence shows one cycle was cheap and does not show it was riskier or safer. (b) The CI comments' false reason. Both comments said a failed build could leave an older commit's `pkg-slim` in the cache; verify showed rust-cache deletes the regular files and saves only on success, so the gate reads `no such file`. §15's rule, "a build that reports a fact about the repo ... shows the command that established it", is worded for repo facts and spec mismatches; a claim about another tool's behaviour in a comment is neither, so it would not have caught this as written. (c) The unpinned edges. The design's coverage map counted the floor and ceiling as covered because `at-edges` asserted the two constants, but no input was driven at 794,998/794,999 or 878,683/878,684, so `<` to `<=` and `>` to `>=` moved freely (survived 8/8). At design, listing each mutant of each comparison operator beside the case that kills it would have shown the empty cell. (d) Cost. Through the punch list $13.04 (frame $5.07, design $1.74, build $2.75, verify $2.61, punch list $0.87), against SPEC-168's $17.73 through verify and SPEC-167's $44.84 through its punch list. Reported figures ran under the transcripts for build, verify and punch list ($2.51/$2.34/$0.79 against $2.75/$2.61/$0.87), always from measuring before the session's last turns.

2. **Does any template, constraint, or decision need updating?**
   — Proposed, not applied. I read AGENTS §15-16, `guidance/constraints.yaml`, HANDOFF and SPEC-168's reflection. (i) "A comment that explains why states only what the build drove or cites": §15's repo-fact rule does not cover it (a comment about a cache action is not a repo fact or a spec mismatch), and nothing else does; propose widening that rule to "a fact about the repo or about a tool the repo relies on, in a report or in a comment that gives a reason". (ii) "A boundary check in a self-test drives the value on each side of each edge, not just the constant": nothing in §15-16 or the constraints covers it; propose it as a design-cycle rule for coverage maps (a comparison's edge is covered only by a case that drives both neighbours). No DEC changes; DEC-066's note for the slim baseline is applied.

3. **Is there a follow-up spec I should write now before I forget?**
   — No spec. One idea is filed, `slim-gate-wiring-is-unchecked` (proposed): three mutants verify drove that nothing catches, the `justfile` gate line moved or removed and the CI step's `--self-test` line dropped. STAGE-060's remaining entries stay Straighten (waits for STAGE-059) and the test-bed round. The full gate's 13,865 B headroom stays as ruled: the next spec that adds Rust to the wasm build measures against it at frame.
