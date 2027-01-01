---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-055                     # stable, zero-padded within the project
  status: proposed                  # proposed | active | shipped | cancelled | on_hold
  priority: medium                  # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-015                      # parent project
repo:
  id: crustyimg

created_at: 2026-10-28
shipped_at: null

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: >
    The surface-reach half of the thesis: a recipe can express a colour grade,
    which is the one operation STAGE-050's asset seam was explicitly built to
    carry and the only one it never got.
  delivers:
    - "A `lut` operation, on the CLI and in a recipe, taking a `.cube` file and a strength"
    - "A grade evaluated in the encoding the cube expects, at the source's own bit depth, with partial strength blended in linear light"
    - "The `.cube` file's CONTENT in the build cache key, so changing a grade invalidates exactly the affected outputs and `build --check` catches an accidental grade change in review"
  explicitly_does_not:
    - "Interpret ICC profiles — the transfer function stays assumed-sRGB (DEC-095)"
    - "Change crustyimg's working buffer type, or add a float working path"
    - "Add a dependency on `irradiance`, or on any crate other than `lut-rs` (DEC-122)"
    - "Author or edit LUTs — this applies a file someone else made"
---

# STAGE-055: Grading Reach — the `.cube` LUT op

> **Amended 2026-12-31 by DEC-122.** Two rules changed: the `.cube` reader and
> interpolator come from `lut-rs` instead of being written here, and the cube is
> evaluated in the encoding it expects (`input_space`, sRGB by default) instead of
> always in linear light. The stage is still `proposed` and unscheduled.

## What This Stage Is

When this stage ships, a recipe can carry a colour grade. `crustyimg apply
--recipe look.toml photo.jpg` applies a `.cube` LUT at a declared strength, in
the encoding the cube expects, preserving the input's bit depth; `crustyimg
build` treats the `.cube` file as a hashed input, so changing the grade rebuilds exactly the
affected outputs and `build --check` fails on an unintended one.

The operation itself is small. What makes it worth a stage is that it is the
missing consumer of four pieces of infrastructure that already shipped, and
that the reproducible-build framing — not the grade — is the differentiator.

## Why Now

**Because the infrastructure was built for it and it never arrived.** Four
shipped specs each named the `.cube` LUT as their second consumer:

| Shipped | What it already gives this stage |
|---|---|
| SPEC-128 / DEC-100 | `register_with_assets` + `asset_keys` + the `OperationParams` resolved-bytes side channel + `resolve_recipe_assets` at the recipe IO boundary. DEC-100 states the seam was built "generalized enough for a SECOND parameter-rich, asset-bearing op (the `.cube` LUT, a decided but unscheduled STAGE-050 backlog item) to register through it with no further change to `registry.rs`" — and proves it with `tests/registry_seam.rs`'s `a_lut_shaped_op_is_strict_and_resolvable_through_one_table()`, a fixture op shaped as "a file to read plus a 0..=1 strength". |
| SPEC-129 / DEC-101 | Asset **content** in the cache key. `cache::absorb` is `pub(crate)` precisely so a resolved-asset fingerprint composes into `target_recipe_hash` with the same tag+length discipline. |
| SPEC-122 / DEC-095 | `srgb_to_linear` / `linear_to_srgb` / `encode_srgb8` / `encode_srgb16`, in the module this op will live in, with the round trip **measured exact for all 256 8-bit and all 65,536 16-bit values**. |
| SPEC-121 / DEC-095 | Every op preserves the input's colour type and bit depth, so a 16-bit source reaches the grade at 16 bits. |
| SPEC-132 | `build --watch` already watches recipe asset paths, so a `.cube` edit triggers a rebuild for free. |

**Because its stated blocker has cleared.** `docs/backlog.md`'s entry carried
"⚠ Blocked on the colour-space question below — a `.cube` applied in a
non-linear pipeline is baked against the wrong transfer function." Amended
2026-08-18 to make the 8-bit half conditional on an 8-bit source (SPEC-121),
that left the transfer-function half live. SPEC-122 then shipped the linear
machinery. Both halves are now answered. **Corrected 2026-12-31 (DEC-122):** the
right space for the lookup is the one the cube was authored in, usually sRGB, so
the linearize → transform → re-encode round trip `Resize` uses applies to the
strength blend and to cubes authored in linear light, not to every lookup.

**Because it was homed nowhere and nothing could see it.** The entry sits under
`docs/backlog.md`'s own heading "Open — workhorse items with no home", and
`just backlog` reads stage files rather than that document, so no command in
this repo could surface it. Three separate records call it decided; none
scheduled it. This stage is that fix.

## Success Criteria

- A recipe carrying a `lut` step applies a real `.cube` file and produces a
  visibly graded image; the same grade is reachable from the CLI verb
- A 16-bit input is graded at 16 bits, in the cube's declared input space, and
  narrows back per DEC-095's rules — not flattened to 8-bit
- Editing the `.cube` file changes the cache key and rebuilds exactly the
  outputs that used it; `build --check` fails on an unintended grade change
- A malformed, truncated or hostile `.cube` is a typed error at exit 1, never a
  panic and never a silently wrong grade
- `strength = 0.0` is a byte-exact no-op, and `strength = 1.0` is the full grade
- No new top-level dependency except `lut-rs` (DEC-122), and
  `--no-default-features` still builds
- The op registers through the existing seam with **no change to
  `registry.rs`** beyond its one registration — the claim DEC-100 made and tested with a fixture, now
  discharged against the real op

## Scope

### In scope
- Reading `.cube` files through `lut-rs`: 1D, 3D and shaper + 3D tables, domains
  and comments, with its errors mapped to our own typed errors
- Tetrahedral interpolation for 3D tables, and the 1D path, both from `lut-rs`
- A `Lut` operation implementing `Operation`, registered via
  `register_with_params`, with the `.cube` path as its one `Asset` key
  (`register_with_assets` would read `strength` as a file)
- A `strength` parameter in `0.0..=1.0`, blended in linear
- An `input_space` parameter, `srgb` (the default) or `linear`: the encoding the
  cube is evaluated in
- Application at the input's own bit depth, reusing the SPEC-122 helpers for the
  blend and for `linear` cubes
- The resolved `.cube` bytes folded into the build cache key through SPEC-129's
  fingerprint path
- Fuzzing our wrapper around `lut-rs`, on the existing `fuzz/` harness pattern

### Explicitly out of scope
- **ICC-aware conversion.** The transfer function stays assumed-sRGB, as
  DEC-095 made explicit. Log and wide-gamut input spaces are not offered, and a
  file whose encoding comment contradicts `input_space` is refused. A cube with no
  such comment cannot be detected, so say so in the docs.
- **Changing the working buffer type.** See Design Notes — the `F32x4`-versus-
  `U16x4` question is open and inherited, not opened here.
- **A float working path end to end.** `Rgb32F` / `Rgba32F` sources still take
  the 8-bit route (`src/operation/mod.rs`'s `is_sixteen_bit` comment). That is
  its own project.
- **`irradiance`.** It does not host the LUT engine; `lut-rs` does (DEC-122).
  Depending on a RAW develop library to grade a JPEG would collide with the blocking
  `single-image-library` constraint, and for an 8-bit source would buy nothing
  — the quantization is in the source, not the call site. See Design Notes.
- **The develop tone curve.** A curve applied to 14-bit linear sensor data
  before an output depth is chosen belongs to `irradiance`'s own develop stage,
  not here.
- **LUT authoring, curve editing, or a preview UI.** Per DEC-091's Fence B,
  authoring is lab.
- **The wasm surface.** The op compiles engine-side, but `wasm::transform`
  cannot resolve a path (DEC-100, AC-6), so a browser grade needs bytes handed
  in through a different entry point. A follow-on, not this stage.

## Spec Backlog

Ordered.

- [ ] **SPEC-136** (design) — [M] A recipe can express a `.cube` LUT: read
  it with `lut-rs`, apply it in the cube's input space at the source's depth, and
  hash the file's content into the build cache key.

**Count:** 0 shipped / 1 active / 0 pending

> The bold spec id above is load-bearing, not styling: `scripts/_lib.sh`'s
> `extract_unpromoted_bullets` keys on structure, and an open bullet that does
> **not** lead with `**SPEC-NNN**` is counted as un-promoted backlog. Written
> unbolded, this spec is reported twice — once in flight and once as not-yet-
> specced.

Candidates deliberately left unwritten until SPEC-136 measures:

- **A working-type change** (`F32x4` → `U16x4` on the grading path), only if
  SPEC-136's benchmark shows the linear round trip costs more than the grade.
  Its own spec, because it would move `Resize` too.
- **A wasm LUT entry point**, if the recipe playground (roadmap Wave 6) wants a
  grade in the browser.

## Design Notes

**Interpolation: tetrahedral, settled by DEC-122.** Over all 65,536 greys,
tetrahedral kept every one neutral and trilinear broke 8 to 14. The original note
follows. Trilinear is 8 taps and the
obvious first implementation; tetrahedral is 4 taps, closer to what colour
tools actually ship, and avoids trilinear's characteristic error on the cube
diagonals — which is where neutral greys live, so the artifact lands exactly
where it is most visible. Pick one in design with a measured comparison on a
real `.cube`, and record which and why. Do not ship both.

**The working type is an inherited open question, not this stage's to settle.**
SPEC-122's own benchmark found `resize` went 169.27 µs → 648.52 µs (+283.5%,
Apple M4 Pro, criterion, 100 measurements/arm) and decomposed it: the same
`F32x4` pipeline with **no transfer function at all** still cost 515.88 µs, so
**72% of the added time is the `F32x4` working type, not the maths**. The
backlog records that "a faster path means changing the working type (`U16x4`
has SIMD kernels `F32x4` does not), which is a design call, not a build one."
A LUT is more arithmetic per pixel than a resample, so SPEC-136 should
**measure and report** rather than assume, and leave the working-type change to
its own spec if the number is bad.

**Why the engine is not `irradiance`'s.** (DEC-122 later placed the engine in
`lut-rs`. Reasons 1 and 2 do not apply to it: it has no image type and works on
`Image`'s own buffers. Its size in the wasm build is reason 3's concern, and is
gated. Reason 4's last point, that a third crate is too much for 40 lines, is
overruled: the parser, dialects and reference tests are the larger part.) Reviewed 2026-10-28
against irradiance's proposed DEC-028, which asked for the engine to live there.
Four reasons it stays here: (1) `single-image-library` is **blocking** and
forbids a second pixel-processing library — `irradiance` as a *decoder* is
precedented (`re_rav1d`, `libheif-rs`), as a *transformer of pixels crustyimg
already holds* it is not; (2) the recorded integration seam is bytes-in /
pixels-out one way only, and `irradiance` has no `image` dependency by design,
so every grade would cost two buffer conversions; (3) the wasm build is
`--no-default-features --features avif`, so a feature-gated engine could never
reach the browser; (4) the shared kernel is ~40 lines of grid interpolation —
a DCP `HueSatMap` is indexed in HSV and returns hue/sat/value scales, a `.cube`
is indexed in RGB and returns RGB, and `irradiance` needs no `.cube` parser at
all. A third crate for 40 lines would add a top-level dependency to both repos.
Precedent for in-housing at this size is `little_exif` → `src/metadata/tiff.rs`
at 718 lines.

**Budget (superseded by DEC-122; kept as the evidence for the in-house plan).**
`docs/backlog.md` measured the closest real comparable —
`lut-cube` 0.2.0 — at 329 lines (`lib.rs` 53 + `cube.rs` 59 + `lut.rs` 217) and
budgets **250–350 lines** for parse + interpolate + typed errors. The crate is
plain MIT (`license-file`, which is why crates.io reports "non-standard"), and
the better independent reason to decline it is that its only tests hardcode
absolute paths into the author's local DaVinci Resolve install — a
supply-chain quality signal, not a licence problem.

**`strength` is blended in linear, not in sRGB.** Blending a graded and
ungraded pixel is a weighted average, and the same argument that put `Resize`
in linear light applies: averaging non-linear samples is arithmetic on values
not proportional to the physical quantity. `strength = 0.0` must be byte-exact,
which is a test, not an aspiration. This rule covers the blend only; the lookup
happens in `input_space` (DEC-122).

## Dependencies

### Depends on
- **PROJ-011 / STAGE-050** (shipped) — the asset-op registry seam
  (SPEC-128/DEC-100) and asset-content cache hashing (SPEC-129/DEC-101). This
  stage is that stage's continuation **across a project boundary**: STAGE-050
  is closed in place and is not reopened, and its project went on to ship
  without waiting for this. The cross-project dependency is the point of the
  re-home — a post-1.0 grading feature should not hold PROJ-011 open.
- **STAGE-046 / SPEC-121 + SPEC-122** (shipped, DEC-095) — depth preservation
  and the linear-light helpers
- **SPEC-131** (shipped) — typed per-operation parameter structs, which the
  `lut` params will use
- **`lut-rs`**, pinned `=0.2.0` (DEC-122). No other external dependency.

### Enables
- **Brand consistency as a build gate** — the one commercial angle in
  `docs/feature-set-triage-2026-08.md`'s set, and the reason the reproducible
  build rather than the grade is the framing
- **Roadmap Wave 7** — the grading surface that wave names
- A **wasm grade** in the recipe playground (Wave 6), once an entry point
  exists that can hand LUT bytes in

## Stage-Level Reflection

*Filled in when status moves to shipped. Run Prompt 1c (Stage Ship) in
FIRST_SESSION_PROMPTS.md to draft this.*

- **Did we deliver the outcome in "What This Stage Is"?** <yes/no + notes>
- **How many specs did it actually take?** <number vs. plan>
- **What changed between starting and shipping?** <one sentence>
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - <one-line updates>
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - <one-line items>
