---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-122
  type: decision
  confidence: 0.80
  audience:
    - developer
    - agent

agent:
  id: claude-opus-5-6
  session_id: null

project:
  id: PROJ-015
repo:
  id: crustyimg

created_at: 2026-12-31
# Accepted by the maintainer 2026-12-31, as drafted.
# Supersedes no DEC. It reverses the in-house ruling of 2026-08-10, which was recorded only in
# docs/backlog.md, STAGE-055 and SPEC-136. DEC-121 is taken by SPEC-173.
supersedes: null
superseded_by: null

affected_scope:
  - src/operation/lut.rs
  - tests/lut.rs
  - fuzz/fuzz_targets/cube_parse.rs

tags:
  - lut
  - dependency
  - colour
---

# DEC-122: The `.cube` LUT op uses `lut-rs`, and feeds the cube the encoding it expects

> **Accepted by the maintainer on 2026-12-31, as drafted.** This does not schedule the work:
> PROJ-015 still waits on the adoption experiment and the promotion criteria.

## Decision

1. **Dependency.** The `lut` op reads and evaluates `.cube` files with `lut-rs`, pinned exactly
   (`=0.2.0`). It is a default dependency, not a feature. crustyimg writes no `.cube` parser or
   interpolator of its own.
2. **`single-image-library` is not breached.** The rule forbids a second *image model* (DEC-002).
   `lut-rs` has no image type, codec or file IO: it works on slices that `Image` already owns.
   `fast_image_resize` (DEC-008) is the precedent. No `lut-rs` type appears in crustyimg's public
   API, so replacing the crate stays local to `src/operation/lut.rs`.
3. **Colour space.** The cube is evaluated in the encoding it expects, given by an `input_space`
   parameter: `srgb` (the default) or `linear`. The cube's output is read in the same encoding.
   Log and other spaces are refused, not approximated.
4. **Strength.** 0 returns the input before any conversion. 1 writes the cube's output with no
   blend. Between them, the original and graded pixels are blended in linear light by crustyimg,
   not by `lut-rs`, whose blend works in the buffer's own encoding.
5. **Interpolation is tetrahedral**, with no parameter for it.
6. **Reading is lenient, and its warnings are printed to stderr.** A file with a video-range flag is
   refused, because `lut-rs` records the flag and does not act on it. A 1D shaper followed by a 3D
   table is accepted. The 3D size limit is 65 and the file itself is capped at 64 MiB.
7. **The cache key hashes the file's bytes**, through DEC-101's existing path.
   `Cube::canonical_bytes()` is not used.
8. **A `lut-rs` version change is a codec-class change.** If any output byte moves, the same PR
   raises `OUTPUT_EPOCH`.

## Context

SPEC-136 was written on 2026-10-28 with an in-house parser and no dependency. The only candidate
then, `lut-cube` 0.2.0, had tests that could not run off its author's machine. The plan of
2026-12-13 (`docs/reviews/2026-12-13-revised-plan.md` §3) ruled that the LUT goes through `lut-rs`
once it publishes with stated numerics. It has now done so.

SPEC-136 also applied the cube in linear light. That is right for averaging samples (`Resize`,
DEC-095) and wrong for looking up a table: a cube is defined over the encoding its author worked in,
and most creative cubes are authored on display-encoded pixels. The file has no standard field that
says which.

Measured on 2026-12-31 in a scratch project (`lut-rs` 0.2.0, Apple Silicon, release build):

| Question | Result |
|---|---|
| An sRGB-authored contrast look, fed linear data | mid-grey 128 gives 114, not 128; mean error 7.3 codes, maximum 16 |
| Identity cube, 6-decimal file, sizes 2 to 65 | no mismatch in the 8-bit and 16-bit samples tested, in sRGB or linear |
| Identity cube, 5-decimal file, sizes 32 and 64, 16-bit greys | exact in sRGB; 6,810 and 30,426 of 196,608 samples differ in linear |
| 65,536 greys through a grey-preserving look | tetrahedral keeps all neutral; trilinear breaks 8 to 14 |
| Oversized declared sizes | refused with no allocation |
| 24 MP, one thread, 33-point cube | 0.18 s for `u8`, 0.24 s for `u16`, about 1 s for `u16` through crustyimg's linear round trip |
| Size | about 30.6 KB brotli in a standalone wasm module; the real bundle is not measured |

## Alternatives Considered

- **Option A: build it in-house (SPEC-136 as first written)**
  - What it is: 250–350 lines in `src/operation/lut.rs`.
  - Why rejected: that budget covers a parser and one interpolator. It does not cover the dialects,
    the reference comparisons against OpenColorIO and ffmpeg, or the fuzzing `lut-rs` reports.

- **Option B: `lut-rs`, evaluated in linear light**
  - What it is: the dependency, with SPEC-136's colour rule kept.
  - Why rejected: it gives wrong colours for sRGB-authored cubes, as measured above.

- **Option C: infer the encoding from the file**
  - What it is: use the `# lut-rs v1:` comment, or guess from the title or domain.
  - Why rejected: only files written by `lut-rs` carry the comment, and a guess is a silent wrong
    grade. The comment is still used as a check: one that contradicts `input_space` is an error.

- **Option D: put `lut-rs` behind a cargo feature**
  - What it is: opt-in at build time.
  - Why rejected: a recipe would then work or fail depending on how the binary was built, and it adds
    a CI leg.

- **Option E: key the cache on `Cube::canonical_bytes()`**
  - What it is: a hash of the look, ignoring title and comments.
  - Why rejected: it needs a special case in a generic path and ties the key to a parser version.
    The gain is one avoided rebuild after a comment edit.

- **Option F (chosen): `lut-rs`, with the cube's encoding declared**
  - What it is: the Decision above.
  - Why selected: correct for the common cube, explicit for the other, and small in this repo.

## Consequences

- **Positive:** An sRGB cube at strength 1 uses `apply_u8` or `apply_u16` directly. No `powf` runs,
  so the pixels do not depend on the platform's maths library.
- **Negative:** One more top-level dependency. The `linear` space and partial strengths still use
  crustyimg's `powf`, so their pixels are deterministic per target only, as for `Resize` (DEC-110).
- **Negative:** The wasm bundle carries code it cannot reach, because `wasm::transform` refuses steps
  that read files.
- **Neutral:** `lut-rs` and crustyimg have the same maintainer. That makes fixes quick, but it is not
  independent assurance. `lut-rs` 0.2.0 was published on the day this was drafted.
- **Neutral:** Pixels are assumed to be sRGB, as in DEC-095. An embedded ICC profile is not read.
- **Amended with this decision:** STAGE-055, PROJ-015's brief, roadmap Wave 7 and the
  `docs/backlog.md` history entry. Dated review and triage documents keep their original wording.

## Validation

Right if SPEC-136 ships with its hand-derived sRGB and linear values passing on every CI target, and
real cubes match a reference tool (ffmpeg's `lut3d` or OpenColorIO) within one 8-bit code.

Revisit if:

- `lut-rs` goes unmaintained, changes licence or raises its MSRV above ours. The exit is to fork it
  or write the parser in-house; only `src/operation/lut.rs` and its tests change.
- Users bring log cubes. That needs primaries as well as a curve, so it is its own decision.
- Users bring cubes larger than 65.
- The wasm size gate fails. The first remedy is not to link the constructor on wasm.

## Rulings on the draft's open points (2026-12-31)

1. `srgb` is the default for `input_space`; the parameter is optional.
2. Video-range cubes are refused in the first version.
3. The op is linked into the wasm build, within the size gates.

## References

- Related specs: SPEC-136, SPEC-121, SPEC-122, SPEC-128, SPEC-129, SPEC-131
- Related decisions: DEC-002, DEC-008, DEC-018, DEC-062, DEC-091, DEC-095, DEC-100, DEC-101, DEC-110
- Constraints: `single-image-library`, `no-new-top-level-deps-without-decision`
- External docs: https://docs.rs/lut-rs/0.2.0
- Discussions: `docs/reviews/2026-12-13-revised-plan.md` §3;
  `docs/reviews/2026-12-12-external-review-reconciliation.md` (promotion criteria)
