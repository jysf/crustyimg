---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes Claude plays every role. The context normally
# in a separate handoff doc lives in the ## Implementation Context
# section below.

task:
  id: SPEC-169
  type: chore                      # epic | story | task | bug | chore
  cycle: design  # frame | design | build | verify | ship
  blocked: false
  priority: medium
  complexity: S                    # S | M | L  (L means split it)

project:
  id: PROJ-017
  stage: STAGE-060
repo:
  id: crustyimg

agents:
  architect: claude-opus-4-7
  implementer: claude-opus-4-7     # usually same Claude, different session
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
  totals:
    tokens_total: 0
    estimated_usd: 0
    session_count: 0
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
