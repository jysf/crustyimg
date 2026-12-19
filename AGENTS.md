# AGENTS.md — Claude-Only Variant

Instructions for Claude working across all phases of this repository. Read this file first, every session.

> This variant assumes Claude plays every role: architect, implementer, reviewer. The context normally in a handoff document lives inside each spec's `## Implementation Context` section.

> This file contains conventions only. For rules/constraints, see `/guidance/constraints.yaml`. For architectural rationale, see `/decisions/`. For waves of work against this app, see `/projects/`.

---

## 1. Repo Overview

- **Repo (the app):** `crustyimg` — a fast Rust CLI to view and transform images.
- **Purpose:** View images in the terminal and run everyday transforms
  (resize, shrink-for-web, thumbnail, convert, auto-orient, watermark, EXIF
  `meta` strip/clean/set) on a single image or a batch, via a load-once
  `Operation` pipeline and reusable TOML recipes.
- **Primary stakeholders:** Web/content developers prepping images; terminal
  power users; the maintainer (clean trait-based base to extend).
- **Active project:** ⚠ **do not read it from here — run `just status`.** This line claimed
  PROJ-001/STAGE-001 from the repo's first day until 2026-08-23, through **nine** projects, because
  nothing updates it and every session reads this file first. It now names no project on purpose:
  a pointer that goes stale silently is worse than no pointer. `just status` derives the active
  project from the `status:` field in each `projects/PROJ-*/brief.md` and cannot drift.

See `.repo-context.yaml` for structured metadata.

---

## 2. Work Hierarchy

```
REPO (the app — persists across all projects)
 └─ PROJECT (a wave of work: "MVP", "improvements", "v2 redesign")
     └─ STAGE (a coherent chunk within a project)
         └─ SPEC (an individual task)
```

- The **repo** is the app. `AGENTS.md`, `/docs/`, `/guidance/`,
  `/decisions/` live at repo level because they accumulate across all
  projects.
- A **project** (`/projects/PROJ-*/`) is a bounded wave of work.
- A **stage** is an epic-sized chunk within a project (2–5 per project).
- A **spec** is a single implementable task. Belongs to one stage in
  one project.

In this variant, Claude plays architect and implementer in **separate
sessions**. The spec file itself carries all the context — see its
`## Implementation Context` section.

**Decisions persist at repo level.** A decision made during PROJ-001
binds PROJ-002 as well.

**Specs do not cross project boundaries.**

---

## 3. Business Value

Value structure exists at project and stage levels; specs link lightly.

**Project `value:` block** states the thesis — a testable claim about
what this wave of work delivers. Beneficiaries, success signals, and
risks to the thesis make it falsifiable, not marketing copy.

**Stage `value_contribution:` block** states what this coherent chunk
of work advances, what capabilities it delivers, and what it
explicitly doesn't try to do. Helps avoid stages that seem valuable
but don't contribute to the project thesis.

**Spec `value_link:`** is a one-sentence reference back to the
stage's value. Infrastructure specs may have
`value_link: "infrastructure enabling X"`. Optional but encouraged —
it surfaces specs that don't trace back to the thesis.

**A success signal that names specific work binds the project to that work.**
If the work is later cancelled or declined, **amend the signal in the same
breath** — with the reason, visibly, the way a superseded DEC is amended. A
signal left pointing at cancelled work does not quietly lapse: it guarantees the
project can never close, and nobody chose that. Measured 2026-08-23 — PROJ-010
carried a signal requiring SPEC-092, an item deferred 2026-07-20 that no one
intended to build, and it was one of two signals keeping a delivered project
open. **Cancel the work or amend the signal. Doing neither is how a project
becomes immortal by accident.**

Reports (`just report-daily`, `just report-weekly`) aggregate these
signals: which stages advanced the thesis, which specs most directly
delivered it, and where value traceability broke down.

---

## 4. Cost Tracking Discipline

Every cycle on a spec appends a session entry to the spec's
`cost.sessions` list, with a **real** `tokens_total` for metered cycles —
so reports aggregate actual AI spend, not zeros. (This was silently empty
for SPEC-001–013; the rule below + `just cost-audit` make it stick. Full
reference: `docs/cost-tracking.md`.)

- **Schema:** a single combined `tokens_total` per session (the harness
  reports one number — `subagent_tokens` in an `Agent` result, or `/cost`
  interactively). Do NOT split input/output; there is no reliable split.
- **build / verify cycles** run as metered subagents: the ORCHESTRATOR
  reads `subagent_tokens` + `duration_ms` from the `Agent` result and
  writes the real `tokens_total` / `duration_minutes` / `estimated_usd`
  into the spec at **ship**. (If run interactively, use `/cost`.) These
  cycles must NOT be left null.
- **design / ship cycles** are orchestrator main-loop work with no clean
  per-cycle metering — leave numerics `null` with a "main-loop, not
  separately metered" note.
- **`estimated_usd`** prices each token component separately at the list anchors
  of **the model that actually ran** — the one in `agent`, not the one a prompt
  names (Opus $5/$25, Sonnet $3/$15 per MTok) — with the standard cache
  multipliers: `cache_creation` ×1.25 input, `cache_read` ×0.10 input. Record
  the rate anchors used, next to the agent. **Do not apply a flat rate to `tokens_total`** — on a
  long agentic cycle, cache reads dominate volume and a flat rate overstates
  by more than an order of magnitude (measured: SPEC-109's build, 98.7% cache
  reads, $588 flat vs $43.21 by component). See DEC-083.
- **Other interfaces:** `interface: claude-ai` (estimate by length),
  `api` (the `usage` object), `ollama`/`other`. Only genuinely un-metered
  cycles may be null-with-note.

The cycle-prompt wording lives in
`projects/_templates/prompts/cost-snippet.md` — use it so prompts don't
re-introduce the "null numerics" loophole. **Ship computes `cost.totals`**
(sum of non-null sessions; `tokens_total` uses `0`, never `null`) and runs
`just cost-audit`, which **fails if any shipped spec lacks build/verify
cost** (constraint `cost-captured-per-cycle`; CI job `cost-data`; surfaced
in `just status` and `report-weekly`). Pre-process specs are grandfathered
via `COST_AUDIT_GRANDFATHERED` in `scripts/_lib.sh`.

Reports aggregate cost by cycle, by interface, by spec, and by stage.

---

## 5. Tech Stack

- **Language:** Rust, edition 2021, stable toolchain (DEC-009).
- **Runtime:** Native single binary. **No async runtime** — CPU-bound work,
  instant startup; batch parallelism via `rayon` (DEC-006).
- **CLI framework:** `clap` 4 (derive, subcommands).
- **Pixel core:** `image` 0.25 (the single pixel library, DEC-002);
  `fast_image_resize` 5 for the SIMD resize backend (DEC-008).
- **Terminal display:** `viuer` 0.11, behind the `display` feature which is **on by
  default** (DEC-027, supersedes DEC-011); headless builds use `--no-default-features`.
- **Serialization:** `serde` 1 + `toml` 0.8 (recipes, DEC-005).
- **Errors:** `thiserror` 2 (library) + `anyhow` 1 (binary boundary) (DEC-007).
- **Sources:** `glob` 0.3, `walkdir` 2. **Batch:** `rayon` 1, `indicatif` 0.17.
- **Metadata (container lane):** `kamadak-exif` 0.6 (read-only), `img-parts`
  0.3, `little_exif` 0.6 (DEC-003).
- **AVIF encode:** `ravif` (via `image`'s `avif` feature), **on by default**
  (SPEC-102, DEC-081, supersedes DEC-020); headless/lean builds use
  `--no-default-features`.
- **Native codecs (off by default, cargo features):** `mozjpeg`, `rexiv2`
  (DEC-004) — not yet added; reserved for future codec work.
- **Database:** none (no persistent store; recipes are user TOML files).
- **Testing:** `cargo test` — unit tests in `#[cfg(test)]` modules,
  integration tests under `tests/`, native-generated image fixtures
  (no shell-out to ImageMagick).
- **Linter / Formatter:** `cargo clippy --all-targets -- -D warnings`, `cargo fmt`.
- **Hosting:** release artifacts (GitHub Releases); published to Homebrew
  (`jysf/tap/crustyimg`) and crates.io (`crustyimg`) on every tag.
- **CI:** GitHub Actions, three-OS matrix (Linux/macOS/Windows) (DEC-009).

> Runtime dependency requirements in `Cargo.toml` are caret (`^x.y.z`, written as
> the bare version) — crustyimg is a published crates.io library, and caret lets
> consumers unify versions. Reproducibility comes from the committed
> `Cargo.lock`, not from manifest pins (DEC-079, supersedes DEC-078).
> `[dev-dependencies]` may stay exactly pinned — they never constrain a
> consumer's resolution. Adding any new top-level crate requires a `DEC-*`
> (constraint `no-new-top-level-deps-without-decision`).

---

## 6. Commands (exact)

These are the APP's commands. For template/workflow commands, see `justfile`.

```bash
# install / build
cargo build                         # debug build
cargo build --release               # optimized binary (target/release/crustyimg)

# dev (run the CLI)
cargo run -- --help                 # see subcommands
cargo run -- view path/to/image.jpg # run a subcommand

# test
cargo test                          # all tests (unit + integration)
cargo test <name>                   # single test or module, e.g. `cargo test recipe_round_trip`
just wasm-test && just wasm-test-slim   # wasm round-trip in Node; needs wasm-bindgen-test-runner; not in just check, CI's wasm-roundtrip job runs both

# lint / format ("typecheck" = clippy; Rust type-checks as part of build)
cargo clippy --all-targets -- -D warnings         # lint, warnings are errors
cargo fmt --check                   # formatting gate (CI); `cargo fmt` to fix

# off-by-default feature builds (each has its own CI job)
cargo build --features webp-lossy   # lossy WebP via libwebp (C)
cargo build --features heic         # HEIC decode, needs system libheif
cargo build --no-default-features   # lean / headless build

# wasm engine target
just wasm-check                     # run after touching any engine module
```

**`just check` is a weaker gate than CI.** `just lint` runs clippy without
`--all-targets` (use `just lint-all` for CI's version), and `just check` builds
only the default features. Besides the three required `check` legs, CI runs
jobs for `--features webp-lossy`, `--features heic`, `--no-default-features`,
MSRV, `cargo-deny`, the cost and front-matter audits, the wasm round-trip
(`just wasm-check` plus both wasm test sets) and the ddphotos page parity. A
path classifier skips the heavy steps when a push changes only docs. A green
`just check` can still fail CI: run the job your change affects. The feature jobs test different behaviour, not just
different dependencies. For example, the lean build rejects
`convert --format avif` with exit 4.

**Builds with different features must not share a `target/` at the same time.**
Give each build its own `CARGO_TARGET_DIR`, or run them one after another.

---

## 7. Directory Structure

```
/
├── AGENTS.md                          # This file
├── CLAUDE.md                          # Pointer to AGENTS.md
├── README.md                          # Human-facing readme
├── GETTING_STARTED.md                 # First-project walkthrough
├── FIRST_SESSION_PROMPTS.md           # Phase prompts
├── .repo-context.yaml                 # Repo (app) metadata
├── .variant                           # "claude-only"
├── justfile                           # Commands: just status, just new-spec, etc.
├── scripts/                           # Shell scripts powering justfile
├── docs/                              # Architecture, data model, API contract
├── guidance/                          # Repo-level rules (across all projects)
│   ├── constraints.yaml
│   ├── questions.yaml
│   └── license-watchlist.yaml         # capabilities declined for license (+ gaps)
├── decisions/                         # Repo-level DEC-* (across all projects)
├── feedback/                          # Downstream user feedback captures
├── reports/                           # Daily + weekly report outputs
├── projects/                          # Waves of work
│   ├── _templates/                    # Shared templates
│   │   ├── spec.md
│   │   ├── stage.md
│   │   └── project-brief.md
│   ├── PROJ-001-<slug>/
│   │   ├── brief.md
│   │   ├── stages/
│   │   └── specs/
│   │       └── done/
│   └── PROJ-002-<slug>/
├── Cargo.toml                         # crate manifest + deps (pinned at SPEC-001)
├── tests/                             # integration tests + image fixtures
└── src/                               # the crustyimg crate (lib + binary)
    ├── lib.rs                         # module list; splits engine from shell by target
    ├── main.rs                        # parse args, dispatch, map errors → exit codes
    ├── wasm.rs                        # wasm-bindgen surface over the engine
    │   # engine: compiles for native AND wasm32-unknown-unknown
    ├── error.rs                       # crate-wide error/result aliases (thiserror)
    ├── analysis/                      # image analysis + the pure format-decision core (decide.rs)
    ├── image/                         # canonical Image (wraps image::DynamicImage), load, ImageInfo
    ├── metadata/                      # container lane: read/edit EXIF/ICC (separate from pixel lane)
    ├── operation/                     # Operation trait, params, registry (extension point)
    ├── pipeline/                      # Pipeline executor: decode once → ops → result
    ├── quality/                       # perceptual scoring
    ├── recipe/                        # Recipe struct + TOML (de)serialization
    ├── sink/                          # encoders + outputs (only the viuer display arm is native-only)
    ├── text/                          # text rendering for `watermark --text`
    │   # shell: native only, bound to the filesystem and argv
    ├── build/                         # declared multi-target builds, cache, lockfile
    ├── cli/                           # clap types, subcommand surface, arg → pipeline wiring
    ├── lint/                          # the `lint` verb's rules
    └── source/                        # Source: file | glob | dir | stdin
```

> **The crate splits by target** (DEC-064). Shell modules sit behind
> `#[cfg(not(target_arch = "wasm32"))]` in `src/lib.rs`; engine modules must
> compile for wasm, so adding `std::fs` or `clap` to one breaks the wasm
> target. Run `just wasm-check` after touching an engine module.
> `docs/architecture.md` predates this split. Read it for the layer rationale,
> not the module list.

---

## 8. Cycle Model

Every spec moves through five cycles. **Cycles are tags, not gates**.

| Cycle | Purpose |
|---|---|
| **frame** | Go/no-go on the spec |
| **design** | Write the spec + failing tests + implementation context |
| **build** | Make failing tests pass |
| **verify** | Review + validation in one pass |
| **ship** | Merge, deploy, reflect, archive |

Valid transitions:
```
frame → design → build → verify → ship
                   ↑       │
                   └───────┘ (verify sends back on punch list)
```

**In this variant**, use **separate Claude sessions** for each cycle.
A fresh session prevents design-phase context from contaminating build
decisions, and a fresh verify session catches drift a continuation
session wouldn't.

Project and stage lifecycles are lighter:
- **Project status:** `proposed | active | shipped | cancelled`
- **Stage status:** `proposed | active | shipped | cancelled | on_hold`

---

## 9. Instruction Timeline

Every spec has a timeline file at
`projects/*/specs/SPEC-NNN-<slug>-timeline.md` listing cycle
instructions in order with status markers.

Status markers:

- `[ ]` not started — no one has picked this up yet
- `[~]` in progress — an executor is currently running this
- `[x]` complete — cycle finished; see the prompt file for what was run
- `[?]` blocked — needs a human decision or external unblock before
  proceeding. Include a one-line reason after the marker.

Cycle prompts live at `projects/*/specs/prompts/SPEC-NNN-<cycle>.md`.
The architect writes them; executors read and run them.

**Discipline for executors:**

- When you start a cycle, mark it `[~]`.
- When you finish, mark it `[x]` with a one-line result (PR number,
  cost, completion date).
- If you hit a real blocker — constraint ambiguous, dependency
  missing, verify surfaced something needing architect judgment —
  mark `[?]` with a one-line reason. Do NOT use `[?]` as a "I don't
  know what to do" dumping ground. Blocked means the next move
  requires someone else; everything else is in-progress or a
  question to resolve in the current session.

This is a convention, not a mechanism. No tooling enforces it; the
discipline lives in the prompt set. Skip it and nothing breaks, but
you lose the history artifact and the next executor has to hunt for
the right prompt.

---

## 10. Cross-Reference Rules

Every spec has these relationships, encoded in front-matter:
- `project.id` → the project it belongs to
- `project.stage` → the stage within that project
- `references.decisions` → DEC-* it was designed against
- `references.constraints` → constraints that apply

DECs are stable; specs come and go. DECs don't reciprocally list specs.

### A decision that survives its session gets a `- [ ]`, or it is not decided

**Adopted 2026-08-23, after the fourth instance in one week.**

> **A decision that outlives the session that made it gets a `- [ ]` in a stage's
> `## Spec Backlog` — where `just backlog` reads it — or it does not count as decided.**

**The only machine-readable home for work in this repo is a stage's `## Spec Backlog`.** Verified:
`just backlog` and `just roadmap` both read **stage files**. `docs/backlog.md`, `docs/roadmap.md`
and every `docs/*-triage-*.md` are read by **no command** — `scripts/lifetime-report.sh` lists
them by size and nothing else parses them. A decision recorded only in one of those does not exist
as far as the framework is concerned.

**This is not hypothetical. Measured, all in one week:**

| what was lost | where it sat | for how long |
|---|---|---|
| 358 lines of measured animated-image research, incl. a live data-loss finding | `docs/backlog.md` | days, until re-derived by hand |
| 4 CLI-surface findings | an earlier audit, filed nowhere | **found and lost at least twice** |
| 3 items incl. a resource-cap gap | `feedback/` and a verify readout | until a set-wide triage |
| **A decided `.cube` LUT feature with its dependency ruling** | `docs/feature-set-triage-2026-08.md` | **13 days**, until the maintainer asked where it was |

⚠ **The corollary is the useful half.** If no stage's backlog is the right home for a decision,
that is a signal — the work has no project, so **it is a proposal, not a decision.** Say so
plainly rather than recording it as settled in a document nothing reads. "Decided but homeless" is
the state that goes missing.

**When you make a call that outlives the session:** file the `- [ ]` first, then run
`just backlog` and **read it back**. A file you wrote is not a file the tooling sees.

**A proposal with no stage goes in `guidance/ideas.yaml`, and `just ideas` lists it.** (Added
2026-10-30.) That file is the register for ideas, proposals and declined features that have no
stage yet. It is not a decision and not a schedule. Its header defines the statuses. Promote an
idea by filing its `- [ ]` in a stage first, then set it to `homed` with the stage named. Keep
declined entries, with the reason, so they are not re-proposed. ⚠ `just backlog` reads only the
**active** project's stages, so a `- [ ]` in a proposed project is tracked but not listed there.
Read the stage, or `just backlog --all` once that project is active.


---

## 11. Coding Conventions

- **Naming:** Rust standard — `snake_case` for fns/modules/files,
  `CamelCase` for types/traits, `SCREAMING_SNAKE_CASE` for consts. One
  module per concern under `src/<area>/` (see Section 7). The pixel
  extension point is the `Operation` trait; new transforms are new impls.
- **File organization:** Library-first. The library (`image`, `operation`,
  `pipeline`, `recipe`, `source`, `sink`, `metadata`, `cli`) holds the
  logic; `main.rs` is a thin shell that parses args and maps errors to exit
  codes. The pixel core (`image/`, `operation/`) must not depend on `clap`,
  files, or terminals.
- **Imports:** Group std / external crates / local (`crate::`); prefer
  explicit `use` paths over glob imports (`use foo::*`) except in test
  modules and preludes.
- **Error handling (DEC-007):** Library code returns typed `thiserror`
  enums; **no `unwrap()`/`expect()`/`panic!()` on recoverable paths**
  (constraint `no-unwrap-on-recoverable-paths`). Only `main.rs`/`cli` use
  `anyhow` to add context and map to the exit codes in
  `docs/api-contract.md`.
- **Logging:** Diagnostics go to **stderr** (so `-o -` / stdout pipes stay
  clean), gated by `-v/--verbose` / `--quiet`. Do not `println!` diagnostic
  output to stdout. No `tokio`/async (constraint `no-async-runtime`).
- **Comments:** Explain *why*, not *what*.
- **No dead code.** Delete, don't comment out. Code must pass
  `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` (constraint
  `clippy-fmt-clean`).
- **Diagrams:** author them as Mermaid fenced blocks in markdown
  (`/docs/`, `/decisions/`, specs) so they render on GitHub and you can
  keep them current as part of the work. Update the relevant diagram in
  the same change, not afterward. See `/guidance/recommended-tools.md`.

---

## 12. Testing Conventions

- Every new public function gets at least one test (constraint
  `every-public-fn-tested`). The prototype had zero tests; we don't.
- **Unit tests** live in a `#[cfg(test)] mod tests { ... }` block at the
  bottom of the module they test.
- **Integration tests** live under `tests/` (one file per area, e.g.
  `tests/recipe_round_trip.rs`, `tests/pipeline.rs`); they exercise the
  public crate API and the binary.
- **Fixtures:** generate test images natively (solid/gradient/noise) — do
  **not** shell out to ImageMagick (the prototype's mistake). Prefer
  deterministic encoders so golden/byte-size assertions are stable.
- **What to assert:** behavior, not just exit-0 — dimensions, byte sizes,
  recipe round-trip equality, typed error variants, SSIM/tolerance where
  pixel-exactness isn't guaranteed (e.g. resize backend parity, DEC-008).
- **Coverage expectations:** every acceptance criterion in a spec maps to a
  test; new public functions are covered. No hard percentage gate.
- **TDD:** Tests live in the spec's `## Failing Tests` section, written
  during **design**, made to pass during **build** (constraint
  `test-before-implementation`).
- **Paths in assertions:** compare a path after normalising separators
  (or build the expected value with `Path::join`), never as a `/` literal.
  CI runs Windows; SPEC-160's `/in/a.jpg` asserts failed only there.

---

## 13. Git and PR Conventions

- **Branch:** `feat/spec-NNN-<slug>` for spec builds; `chore/<slug>`,
  `fix/<slug>`, `docs/<slug>`, `ci/<slug>` for non-spec work. Base `main`.
- **One spec per branch, one PR per branch** (constraint `one-spec-per-pr`).
- **Design/specs commit to `main` directly** (no PR — they are the contract
  the build branches off). **Build work goes through a PR.**
- **Verify + ship bookkeeping lands on `main`, not the feature branch.** The
  feature branch carries only the build's code + the spec's `## Build
  Completion`. Verify/ship edits (timeline marks, ship prompt, reflections,
  cost totals, stage backlog, archiving to `done/`) are made on `main` after
  the PR merges — so ship is a clean fast-forward with no spec-file
  divergence between the branch and `main`. (Lesson from SPEC-001 ship.)
- **Commits:** Conventional Commits — `<type>(<scope>): <summary>`. Types:
  `feat`, `fix`, `docs`, `refactor`, `test`, `chore`, `perf`, `ci`. Scope is
  the module/area (e.g. `feat(pipeline): fold ordered ops over Image`,
  `test(recipe): assert TOML round-trip`, `ci(matrix): add windows`).
  Imperative mood, lowercase summary, no trailing period. End commit
  messages with the Co-Authored-By trailer for the model that wrote them.
- **Each push is its own plain tool call:** the `git push …` line alone,
  nothing chained before it and nothing piped after it (`| tail` reports the
  pipe's exit code, not the push's). If a permission check refuses the push,
  stop and report the exact command; never retry it in another form.
- **PR title:** conventional-commit form **carrying the spec id**, e.g.
  `feat(pipeline): decode-once executor (SPEC-003)` or
  `feat(SPEC-001): cargo project + multi-OS CI`.
- **PR body** (template — match `bragfile000`'s shape):

  ```
  ## Summary
  - <bullet per user-visible / structural change>

  ## Spec metadata
  - **Project:** PROJ-001
  - **Stage:** STAGE-NNN
  - **Spec:** SPEC-NNN

  ## Decisions referenced
  DEC-NNN (why it applied here), …

  ## Constraints checked
  - `constraint-id` ✅ — <one-line evidence>

  ## New decisions
  - DEC-NNN — <title> (or "No new DEC")
  ```
  End the PR body with the Claude Code generated-with footer.

---

## 14. Domain Glossary

- **Operation** — A named, parameterized, pure pixel transform implementing
  the `Operation` trait (`name`, `params`, `apply(Image) -> Result<Image>`).
  The single extension point for new image transforms (DEC-002).
- **Recipe** — An ordered, versioned list of operations serialized as TOML.
  The same recipe runs on one image or a whole batch; it round-trips via the
  operation registry (DEC-005).
- **Registry** — The map `operation name + params -> Operation`. Both the
  CLI and the recipe loader construct operations through it, which is what
  makes recipes round-trip.
- **Pipeline** — The executor that decodes an image **once**, folds an
  ordered `Vec<Operation>` over it in memory, and hands the result to a
  sink. No per-operation disk round-trips (DEC-002).
- **Source** — The input abstraction: resolves a CLI argument into inputs —
  a single file, a glob, a directory, or `-` (stdin).
- **Sink** — The output abstraction: a file, a directory plus a
  name-template (`{stem}_web.{ext}`), stdout (`-`), or terminal display
  (viuer).
- **Image** — The one canonical in-memory model, wrapping
  `image::DynamicImage` (plus source format and optional metadata bundle).
- **Pixel lane** — decode → operations → encode. Drops metadata by nature
  (the `image` crate discards it on encode).
- **Container lane** — Container-level metadata read/edit/preserve
  (`kamadak-exif`, `img-parts`, `little_exif`) that never re-decodes pixels.
  Separate from the pixel lane (DEC-003).
- **Default-preserve policy** — On pixel-lane encodes: **bake** orientation
  into pixels (SPEC-110, amending DEC-003) and drop all other metadata, ICC and
  copyright/artist included (DEC-003, amended by SPEC-150). `--keep-gps` is
  refused (SPEC-149); `meta copy` (JPEG only) copies metadata back.
- **Gravity** — A compass anchor (north/south/east/west/center and
  combinations) for placing a watermark or crop region within an image.

---

## 15. Cycle-Specific Rules

### During **design**

Before handing off, list what this change makes false and sweep for it:
re-read every DEC the spec writes or amends against the spec's own design
corrections, and grep DECs, code comments and docs for the old rule.
SPEC-159's DEC-115 contradicted its own correction 2; SPEC-160 fixed the
DEC and missed the same rule in `run_pixel_op`'s comment.

Before writing the mutation table, build its coverage map and put it in
the spec:
- **Shapes × reads.** List every shape of input the change reads (for a
  path: missing, regular file, symlink to a file, dangling symlink,
  symlink to a directory, read-only, and another spelling of the same
  file: case, Unicode normalization, a hard link) against every step or
  clause that reads it. For a predicate, take each clause in turn with an
  input that passes every *other* clause.
- **Between steps.** For an ordering that matters (create, set mode,
  write, rename), list what an observer or a killed process sees between
  each pair of steps, not only at the end. The next run is an observer
  too: list what it sees of this run's output (a folder source that now
  lists the file this run wrote).

Each cell gets a test row or a one-line reason it needs none. A mutation
table only tests the rows someone thought to write: SPEC-156 missed the
one clause of its APP14 check without a row, and SPEC-155's two verify
claims (a symlinked destination, a mode applied after the write) were
cells no row covered. SPEC-157's two verify claims were the two cells
added above: `ß`/`SS` overwriting a source on APFS, and a glob source
that built once and then refused every later build.

A refusal added at a punch list gets the map too, and at least one
"must not refuse" row: an input next to the refused one that must still
build. A new refusal is a new claim, and its false positives are the
half no fix row tests.

Every acceptance criterion that fails closed (refuses, disables, shows
nothing, keeps the old value) has a row that drives the closed path and
asserts what the user sees there. A row that only drives the open path
passes on a page that never closes. SPEC-165, 166 and 167 each found such a
criterion with no row driving it.

A row whose expected literal depends on layout (a width, a pixel count, a
DPR) first asserts the layout fact it rests on, such as
`clientWidth === 1200`, so a different layout fails as "wrong layout" and
not as a wrong number. SPEC-167's crop rows assumed a 1200 px editor; on
Linux CI a scrollbar narrowed it, and the red run took a ruling to explain.

A test does not bound CPU work by wall-clock time unless the margin has been
measured on CI, on every leg that runs it. Prefer an order (this event came
before that one) over a duration. H14 asserted "the make took under 200 ms",
passed on the Mac and failed 8 of 14 CI runs; SPEC-168 replaced it with an
order guard.

### During **build**

Start a **new Claude session**. Do not continue from the design session.

Before writing code:
1. Read the spec's `## Implementation Context` section.
2. Read every `DEC-*` it references.
3. Read the parent `STAGE-*.md` and project `brief.md`.
4. Read `/guidance/constraints.yaml`.
5. If anything is ambiguous, add to `/guidance/questions.yaml` and stop.

A change that compiles for wasm (`src/wasm.rs`, or any module the wasm
build pulls in) runs `just wasm-check` and `just wasm-test` before the
push, and its file list includes what they touch (`tests/wasm_roundtrip.rs`,
`scripts/wasm-ci-check.sh`). SPEC-159's wasm leg found both after the push.

A change that can move an output's bytes raises `OUTPUT_EPOCH` in
`src/build/cache.rs` in the same PR; see "Output epoch" below.

A build that reports a fact about the repo (a file is or isn't on `main`,
a count, a line's history) or explains a mismatch with the spec shows the
command that established it. Without one, it reports the mismatch as
unexplained. SPEC-165's and SPEC-166's builds both said their prompt was not
on `main` when it was; SPEC-168's build explained its +52 lines against the
spec's "about 50" with a blank line the diff does not show.

When done:
1. Fill in spec's `## Build Completion` (including reflection).
   Drive each doc sentence the build wrote that states behaviour, on every
   exit path the spec names (one input, a batch, a batch with one failing
   input), and quote the result. This catches a wrong sentence, not a
   missing one; verify still reads the docs for an omitted consequence.
2. Append a build cost session entry to `cost.sessions`.
3. `just advance-cycle SPEC-NNN verify`.
4. Create `DEC-*` files for non-trivial build decisions. When a
   decision is tied to specific code, fill in its `affected_scope`
   with the path globs it governs (e.g. `src/lib/log.ts`,
   `src/api/**`). This is required for file-bound decisions — it's
   what lets `just decisions-audit --changed` surface the decision
   when those paths change later. Leave `affected_scope: []` only for
   decisions not tied to particular files (e.g. a process choice).
5. Open PR.

### During **verify**

Start **another new Claude session**. Do not reuse build session.

Check: acceptance criteria met? tests pass? no decision drift? no
constraint violations? non-trivial choices have DEC-*? build reflection
answered honestly? `cost.sessions` has entries for prior cycles
(flag if missing, don't block)?

For the "decision drift" check, run
`./scripts/decisions-audit.sh --changed main` — it flags which `DEC-*`
records govern the files this spec touched, so you can confirm the build
stayed consistent with them. **Pass the base ref.** A verify cycle works
from a clean checkout of the branch under review, and a bare `--changed`
scopes to *uncommitted* changes — of which a clean checkout has none, so it
reports "No changed files in scope" and exits 0. That green cannot go red.
The script now falls back to the default branch and says so when it detects
this, but naming the base is the reliable form. `just decisions-audit`
(no flag) lints the records themselves. See
`/guidance/recommended-tools.md` for optional, heavier verify tooling
(e.g. LineSpec for protocol-level integration tests).

#### Output epoch

Any change that can move an output's bytes raises `OUTPUT_EPOCH` in `src/build/cache.rs` in
the same PR, whether or not a golden catches it. That includes codec settings, pixel maths, and
a `Cargo.lock` bump of a codec, resize or SVG crate. The goldens see pixels and two lossless
encoders, never lossy bytes or decoders. CI fails a PR that changes an existing recipe golden
without the raise; nothing else checks it. A reviewer who cannot rule a byte change out asks for
the raise: a needless one costs one cache rebuild, and a missed one serves stale outputs.

#### Negative controls: one revert per condition, and the flip is the evidence

A spec's negative control is what separates a real test from one that cannot
fail. Two rules, both **measured** in PROJ-010 rather than assumed:

**1. One revert per independent condition, not one per guard.** Reverting a
whole guard also removes any predicate inside it, so a test that depended on
the inner predicate stays green on *both* sides and the control reports
success. SPEC-113 shipped a vacuous RAW test exactly this way — the guard
short-circuited on size and never reached the sniff the test existed to
protect. SPEC-115 (per format family), SPEC-117 (per verb) and SPEC-119 (per
detected format) all did it correctly afterwards; each reverted one condition
at a time and confirmed the *other* families stayed green, which is what
proves the tests are independent rather than co-dependent.

**2. The evidence is the BEHAVIOURAL FLIP, not a binary hash.** A changed
hash proves only that a relink happened. Measured on this repo 2026-08-16: in
the debug profile, rebuilding from **byte-identical source produced a
different binary**, so the hash cannot distinguish "my edit reached the
artifact" from "cargo relinked." The test going RED can, because the reverted
code is observed executing. Cite the flip; a hash or a `Compiling crustyimg`
line is corroborating at best.

> A corollary worth stating, from SPEC-119's verify: a test that asserts a
> **property of the defect** (e.g. "the output has one frame") is not a
> regression guard — it stays green through a total regression of the fix.
> Know which of your tests prove the behaviour and which merely describe it.

#### An acceptance criterion may not transfer between verbs

Write ACs against the surface the verb actually has. SPEC-117's AC-4 said
"the summary/`--json` names the real container" — written from
`optimize`/`web`'s surface, while `build` has **neither**: no `--json`, and
aggregate-only stderr. Verify had to rule whether that was a deviation or an
imprecise AC. Prefer "the verb's report, defined here as …" over naming a
channel that may not exist.

#### A bound or "can't happen" is a claim until its worst input is driven

A spec, prompt or DEC that states a bound, a maximum or "no case exists" says
whether it was driven, by whom, and over what range, and names the input that
maximises it (for a rounding bound, a search around each tie). An undriven bound
is written as "measured over this sweep", never as the maximum. SPEC-145's
"0.4 px analytic maximum" was 0.6 at `f64` near-ties, and that cost a second
punch list and re-verify.

The same holds for a mutation row marked **expected all green**. A green row
proves no *test* tells the mutant apart, not that no *input* does, so the row
names the search that found no input where the mutant and the code differ.
SPEC-151's M14 (`border` read as `f32`) was reasoned all green and confirmed
green at build; verify found `0.01` on a 50 px edge gives 1 px in `f64` and 0 px
in `f32`.

A mutation row's red set is read off one run of **every** test target
(`cargo test --no-fail-fast`), not off the Failing Tests list. When the
mutant does not compile, `cargo test` stops before any integration target
runs, so the row says so and runs the targets separately. SPEC-160's four
missed reds all sat outside the four targets its table re-ran.

The same holds outside cargo: a red set is pasted from one complete run of
the mutated copy, every harness included, never predicted from the rows the
mutant was written for. SPEC-165, 166 and 167 each had a predicted red set
that a full run contradicted, and SPEC-168 found M7b's red set had grown
from 4 rows to 7.

A mutant's run is read only after the mutated copy is shown to differ from
the original (`cmp`, or a byte count) and the edit is shown to have matched
exactly once. An identical copy runs green and looks like a surviving
mutant. SPEC-167's M31 was an unchanged copy reported green twice.

#### Classify every finding; only a claim needs a re-verify

Each punch item and optional cleanup is one of:
- **wording** — a doc, comment or table cell that misstates what the code
  already does;
- **assert** — a missing or loose assertion where the behaviour is right;
- **claim** — a fix that changes what a doc, DEC or test claims is true, or the
  code's behaviour.

All of a verify's items go into **one** punch list. If none is a claim, the
orchestrator reads the punch list's diff and CI itself and marks the PR ready;
a re-verify runs only for a claim, because a new claim is unproven. SPEC-145's
four optional cleanups took two punch lists and two re-verifies (about $5 on a
$9.37 build); SPEC-147 and SPEC-151 used this rule and needed none.

Append a verify cost session entry to `cost.sessions`.

Output: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

### During **ship**

Append `## Reflection` to spec. Three answers. Append a ship cost
session entry, then compute `cost.totals`. Then
`just archive-spec SPEC-NNN`. If stage backlog is complete, run the
Stage Ship prompt.

The orchestration handoff is
`projects/PROJ-011-surface-reach-and-predictability/HANDOFF.md`; a ship
reflection that checks "HANDOFF" reads that file. Four ship reflections
(SPEC-152, 153, 159, 160) said the repo had none.

---

## 16. Session Hygiene (claude-only specific)

Because one agent plays multiple roles, context contamination is a real
risk. Six habits keep it at bay:

1. **New session per cycle where possible.** Especially design → build
   and build → verify.
2. **Never reference "as I said earlier"** in later cycles. The spec
   is the source of truth.
3. **Weekly review is non-optional.** Without a second agent pushing
   back, drift compounds silently. Run `just weekly-review`.
4. **Honest confidence values on decisions.** See Section 17.
5. **One git worktree per concurrent session.** If more than one session
   works on this repo at once, each MUST run in its own `git worktree`,
   not the shared checkout — two agents writing one working tree corrupt
   each other (a parallel build once clobbered an uncommitted edit and a
   commit landed on the wrong branch). `git worktree add <path> <branch>`,
   work there, commit + push, then `git worktree remove`. Always check
   `git branch --show-current` before any commit.
6. **Never poll CI, and never write your own wait loop.** Run
   `gh pr checks <N> --watch` in the background, and when it exits take one
   snapshot at the PR's true head SHA. If it exits at once with "no checks",
   wait for CI to register and start it again. A hand-written loop fails
   silently: SPEC-151's build stored a run id and SHA in one variable, zsh did
   not split it, `gh run view` failed on every pass, and the loop polled for
   3.5 hours after CI had finished green.

---

## 17. Confidence Discipline

Decisions have an `insight.confidence` field (0.0–1.0). Honest values drive:

- **Design:** decisions at confidence < 0.7 also create a question in
  `/guidance/questions.yaml`.
- **Verify:** specs referencing decisions at confidence < 0.6 get a
  yellow flag.
- **Weekly review:** all decisions < 0.8 are listed with strength/weakness trend.

Most decisions should land between 0.7 and 0.95. 1.0 only for truly locked choices.

---

## 18. Pointers

- Constraints: `/guidance/constraints.yaml`
- Open questions: `/guidance/questions.yaml`
- License watchlist (capabilities declined for license + gaps to revisit): `/guidance/license-watchlist.yaml` (`just watchlist`)
- Decisions: `/decisions/` (audit with `just decisions-audit`)
- Recommended (optional) tools: `/guidance/recommended-tools.md`
- Projects: `/projects/`
- Templates: `/projects/_templates/`
- Architecture: `/docs/architecture.md`
- Feedback: `/feedback/`
- Reports: `/reports/` (daily, weekly)
- Timelines: `/projects/*/specs/SPEC-NNN-*-timeline.md` (per-spec)
- Cycle prompts: `/projects/*/specs/prompts/`
- Phase prompts: `/FIRST_SESSION_PROMPTS.md`
- First walkthrough: `/GETTING_STARTED.md`
- Daily commands: run `just --list`
