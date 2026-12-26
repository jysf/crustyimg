---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes Claude plays every role. The context normally
# in a separate handoff doc lives in the ## Implementation Context
# section below.

task:
  id: SPEC-173
  type: bug                        # epic | story | task | bug | chore
  cycle: design  # frame | design | build | verify | ship
  blocked: false
  priority: high
  complexity: M                    # S | M | L  (L means split it)

project:
  id: PROJ-011
  stage: STAGE-063
repo:
  id: crustyimg

agents:
  architect: claude-opus-5-6
  implementer: null                # usually same Claude, different session
  created_at: 2026-12-26

references:
  decisions: [DEC-003, DEC-017, DEC-048, DEC-058, DEC-075, DEC-089]
  constraints: [untrusted-input-hardening, metadata-not-via-pixel-encode, no-new-top-level-deps-without-decision]
  related_specs: [SPEC-084, SPEC-113, SPEC-115, SPEC-156, SPEC-171]

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-063's <capability>". Optional; null is acceptable.
value_link: "0.9.0 blocker: `optimize`, `web`, `apply` and `build` never ship a source file with its metadata still in it (STAGE-063: a message says what the tool will do, and the tool does it)"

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
      agent: claude-opus-5-6
      interface: claude-code
      tokens_total: 4129885
      tokens_breakdown:
        input: 44
        output: 47364
        cache_creation: 237636
        cache_read: 3844841
      estimated_usd: 4.59
      note: "measured after the frame push from the session JSONL, deduped by message.id (max output_tokens); 22 messages, all Opus, no subagents; Opus $5/$25, cache_creation x1.25, cache_read x0.10; excludes this cost commit's own turns"
  totals:
    tokens_total: 0
    estimated_usd: 0
    session_count: 0
---

# SPEC-173: A kept source file keeps its XMP and IPTC

## Context

`optimize` keeps the source file when no re-encode is smaller (never-bigger, SPEC-084 and SPEC-113). It decides
whether the source is a valid output with `pipeline_altered_source` (`src/cli/optimize.rs:953`), which looks at
`has_exif`, `has_icc` and the dimensions. Those two flags are set for JPEG and PNG only, and nothing looks for XMP,
IPTC, comments or any other block. So a kept source ships with its metadata, a location included, while the docs
say encoding drops all metadata. The 0.9.0 notes verify found it (2026-12-26); the maintainer ruled it a 0.9.0
blocker, fixed in code before the cut. Parent: `STAGE-063`, project `PROJ-011`.

## Goal

When `optimize`, `web`, `apply` or `build` keeps a source instead of re-encoding it, the output holds the source's
pixels and nothing else that isn't needed to decode them. A source with nothing to remove is still kept byte for
byte, so never-bigger holds.

## Frame

All results are from macOS arm64 only, on `main` at `9b21a47e`, default features, release build. Fixtures came from
ImageMagick, cwebp, avifenc, exiftool and Python, never from crustyimg.

### Verdict: GO, sized M, and wider than the report

- The leak is not limited to a pinned `--format`: plain `optimize`, `web`, `apply` and `build` leak by default.
- It is not limited to XMP and IPTC: **EXIF GPS in a WebP or AVIF ships too**, because
  `MetadataBundle::capture` (`src/image/mod.rs:510`) returns nothing for any format but JPEG and PNG.
- 0.8.2 has the same function, so this is not a 0.9 regression.

### Q1. Reproductions

`pinned` is `optimize --format <same>`; `auto` is plain `optimize`. Every run exited 0. "Kept" means the output is
byte-identical to the source.

- `xmp.jpg` (4292 B): kept in both modes; exiftool reads `[XMP-exif] GPSLatitude : 48.85`.
- `iptc.jpg` (3971 B): kept in both; `[IPTC] City : Paris`.
- `xmp.png` (27173 B, `iTXt`): kept in both; `[XMP-exif] GPSLatitude : 48.85`.
- `xmp.webp` (2412 B): kept in both; `[XMP-exif] GPSLatitude : 48.85`.
- `exif.webp` (2212 B) and `exif.avif` (1808 B): kept in both; `[GPS] GPSLatitude : 48.85`.
- `xmp.gif` (20620 B): kept in auto, with the XMP GPS; pinned re-encoded it (20026 B).
- A JPEG comment, an unknown APP5, a PNG `tEXt`, a private PNG chunk and bytes after `IEND`: kept in both, text intact.
- `trailer.jpg`, a JPEG with a second GPS-tagged JPEG after its end marker (the shape of a phone's preview or motion
  photo): kept in pinned with the second EXIF block; auto re-encoded it.
- `tightexif.tiff` (LZW, 11918 B): kept in pinned with its GPS; auto picked WebP.
- Pinned prints `note: kept the 4292 B source unchanged`; auto prints `kept jpeg (4292 B, already optimal)`.

The notes verify reported that `web` and unpinned `optimize` always dropped the metadata. They do so only when a
re-encode beats the source; on a tight source they leak.

### Q2. Every path that writes source bytes

- **Pinned `optimize`**, `src/cli/ops.rs:689-710` (`write_pixel_output`): leaks. Covered by a predicate fix.
- **Auto `optimize`**, `src/cli/optimize.rs:1288` (`OptimizeOutput::Passthrough`): leaks, stdin included. Covered.
- **`web`** and **`apply` with a recipe ending in `optimize`**: the same function; both leak (driven, four formats).
  Covered.
- **`build`** with such a recipe, through `encode_one_optimize_decided` (`src/cli/optimize.rs:1454`): leaks. Covered.
- **The build cache**, `src/cli/build.rs` (`build_one`, a hit): serves the stored leaking bytes again (driven:
  `2 cached, 0 rebuilt`, GPS intact). **A predicate fix alone misses it** within one version: the fix must raise
  `OUTPUT_EPOCH` (AGENTS §15), which also changes `tests/build_lock.rs:498`.
- **The degenerate-image exit**, `src/cli/optimize.rs:1186-1204`: ships `raw` before the predicate runs. Only a
  zero-area image reaches it, and I could not make one that decodes. **A predicate fix misses it**; return the
  error there instead.
- **`web`/`apply`/`build` with a pinned format:** no never-bigger guard, so they always re-encode. No leak (driven).
- **`responsive`:** always re-encodes. No leak (driven, JPEG and WebP).
- **The browser build**, `src/wasm.rs`: takes the first shortlist entry and encodes it; it has no passthrough. No
  leak (read, not driven).
- **`meta strip`, `clean`, `set`, `copy`:** write edited source bytes by design. Two have their own gaps, filed below.

### Q3. What a source can carry, and what a re-encode keeps

A re-encode keeps **none** of it. ICC is **not** re-embedded: `src/sink/mod.rs:31` says so, and `iCCP`/APP2 never
reach an output. So the kept source needs no ICC exception either.

- **JPEG:** APP1 EXIF, XMP and extended XMP; APP2 ICC, MPF, FlashPix; APP11 C2PA; APP13 Photoshop/IPTC; any other
  APPn; COM; JFXX thumbnails in APP0; segments between scans; anything after the end marker.
- **PNG:** `eXIf`, `iCCP`, `tEXt`, `zTXt`, `iTXt`, `tIME`, `caBX`, private chunks, anything after `IEND`.
- **WebP:** `EXIF`, `XMP `, `ICCP`, unknown RIFF chunks, bytes past the RIFF size.
- **GIF:** comment and plain-text extensions, application extensions (XMP lives in one), bytes after the trailer.
- **AVIF:** `Exif`, `mime` (XMP) and `uri` items, `uuid` boxes, `free`/`skip` payloads, ICC in `colr`.
- **TIFF:** EXIF, GPS, XMP, IPTC and Photoshop tags, text tags, extra IFDs. Reachable only when pinned.
- **BMP:** a V5 ICC profile, gaps and trailing bytes. Reachable only when pinned.
- **ICO:** PNG chunks inside an entry. The one ICO driven was re-encoded, not kept.

### Q4. The fix's shape: (c) strip, then keep, built from an allow-list (b)

Rebuild the source container from an allow-list of what decoding needs. If the rebuilt file is still no larger than
the best re-encode, ship it. If the walker can't rebuild or vouch for the file, re-encode.

Sizes, source → output:

- **`xmp.jpg` 4292:** (a) and (b) alone force a re-encode, 10853 pinned or 6392 auto. (c) ships **3931**.
- **`iptc.jpg` 3971:** 10853 / 6392 against **3931**.
- **`xmp.png` 27173:** 123097 pinned / 40622 auto against **26811**.
- **`exif.webp` 2212:** 98850 (lossless re-encode) against **2076**.
- (The (a)/(b) figures were measured on the same pixels: `exif.jpg`, which `main` already forces to re-encode, a
  pinned `web`, and the never-keep control.)
- **Clean JPEG, PNG, WebP, GIF and AVIF:** kept byte for byte.
- Every rebuilt file decoded to the same pixels as its source (ImageMagick `compare`, 0 differing pixels),
  progressive, CMYK and animated inputs included.

Why not the others:

- **(a) deny-list:** still leaks an unknown APPn and a private PNG chunk (driven, below).
- **(b) alone:** safe, but a harmless comment then costs a 2–3x larger file, which breaks the spirit of never-bigger.
- **`meta strip` as it stands:** handles JPEG and PNG only, keeps private PNG chunks, and keeps everything after a
  JPEG's first scan header, because `img-parts` treats the rest of the file as scan data. A new walker is needed
  (prototype: about 150 lines, no new dependency).

What design must settle; the prototype got the first two wrong:

- **Clean BMP and TIFF sources must still be kept.** With no walker they grew: RLE BMP 22302 → 360054 B, LZW TIFF
  11840 → 360210 B, both pinned. They need a check-only allow-list: keep if clean, re-encode if not.
- **A truncated JPEG** (no end marker) is kept today; the prototype re-encoded it, 3929 → 10853 B.
- **AVIF** can't be cheaply stripped, since item offsets move. Check-only: `exif.avif` 1808 → 3512 pinned, 4424
  auto. The prototype's byte search must become a real box walk.
- The kept-size bar is the rebuilt size, and the "kept … unchanged" note needs new wording when bytes were removed.

**The predicate should compare pixels, not flags and dimensions.** "Did the pipeline change the pixels?" covers
orientation, resizing and every other step. Today a recipe such as `[watermark, optimize]` on a tight source ships
the source **without the watermark**, exit 0 (driven; `flip` and `invert` too). See Q-M1.

Existing suite on the prototype: 1472 passed, 2 failed, 6 ignored. Both failures pin the behaviour Q-M2 would change:
`optimize_pinned_ships_the_larger_reencode_when_the_source_carries_metadata` and
`spec_084_metadata_forced_fallback_is_reached` (`tests/cli.rs`).

### Q5. API: leave `ImageInfo` alone

- Use a `pub(crate)` function in `src/metadata/`. No library break, so no `### Breaking` line.
- `info` reports `exif: yes/no` and no XMP or IPTC. It also says `exif: no` for a WebP or AVIF that has EXIF. Not
  needed for this fix; filed.

### Q6. `lint` and XMP GPS: a separate entry

`privacy/gps-metadata-leak` misses XMP GPS and an IPTC city. Adding them needs an XMP reader, and the fix `lint`
prints, `meta clean --gps`, **leaves XMP GPS in place** (driven, exit 0). Both must change together, about one S
spec. "`lint` reports a location only when there is one" stays true either way.

### Q7. The `--keep-gps` message: drop the command

Most phone photos carry an orientation tag, so the advice often produces a turned image. Recommended text:

> --keep-gps is not supported yet: pixel-lane encodes drop all metadata, GPS included; `crustyimg meta copy --help`
> says what can be copied back onto a JPEG

and put the caveat (orientation comes back too; XMP and IPTC don't) in `meta copy`'s help. Touches
`src/cli/global_flags.rs:41`, `src/cli/mod.rs` and `tests/cli_flags_honest.rs:32`.

### Q8. Negative controls (all driven on a scratch copy, 18 checks each)

- **The fix:** 0 red.
- **Revert** (the unmodified `main` binary): 13 red, including
  `RED xmp.jpg pinned: output still contains ['GPSLatitude']`,
  `RED iptc.jpg pinned: output still contains ['Paris']`,
  `RED xmp.png pinned: output still contains ['GPSLatitude']`.
- **Deny-list instead of allow-list:** 4 red, `RED app5.jpg pinned: output still contains ['UNKNOWNVENDOR']` and
  `RED unk.png pinned: output still contains ['Shot at']`.
- **Never keep a source:** 4 red, `RED clean.jpg pinned: clean source not kept: 3931 -> 10853 B`.
- **Compare dimensions instead of pixels:** 2 red, `RED wm+optimize: output is the source, the step was lost`.
- **Still to write:** a stale cache entry under the old epoch; clean BMP, TIFF and truncated-JPEG rows.

### Sizing, scope and files

**M:** one parser module over untrusted bytes with several formats, two call sites, an epoch bump and one message.
Not S because of the parser; not L because no API, dependency or encoder changes.

In scope: the walker, both call sites, the degenerate exit, the epoch, the kept-source wording, the `--keep-gps`
message, and the lost-step fix if Q-M1 is accepted.

Rough build file list:

- `src/metadata/keep.rs` (new) and `src/metadata/mod.rs`
- `src/cli/optimize.rs`, `src/cli/ops.rs`, `src/analysis/decide.rs` (the wording)
- `src/cli/global_flags.rs`, `src/cli/mod.rs`
- `src/build/cache.rs` (epoch 1 → 2), `tests/build_lock.rs`
- `tests/cli.rs`, `tests/cli_flags_honest.rs`, a new test file with its fixtures
- `docs/cli-reference.md` if Q-M2 is accepted
- `src/metadata` also compiles for wasm, where nothing calls the walker: run `just wasm-check` and gate it to native.

A DEC is worth writing at design: "a kept source is rebuilt from an allow-list, and pixel equality decides whether it
may be kept". It narrows DEC-048's passthrough and restates DEC-075's "metadata-forced re-encode".

### Docs sentences for the notes fix (listed, not edited)

These become **true** and can stay: `CHANGELOG.md:132` ("encoding drops all metadata"), `README.md:199`,
`docs/cli-reference.md:21` and `:42`, `docs/recipes.md:194`, `skills/crustyimg/SKILL.md:71`. Each also carries the
`meta copy` advice, which needs the orientation and XMP/IPTC caveat, as does `CHANGELOG.md:19-20`.

These **change**:

- `docs/cli-reference.md:158-159`, "keeps the source bytes instead": now the source's image data, with any metadata
  removed.
- `docs/cli-reference.md:171-174`, "stripping metadata … forces a re-encode": after Q-M2, only baked orientation, a
  changed image, or a container crustyimg can't clean (AVIF, TIFF, BMP) does.
- `CHANGELOG.md`, `[Unreleased]`: add a fix entry that says 0.8.2 and earlier kept the metadata, and names the
  commands.

### Open maintainer questions

- **Q-M1. Fix the lost watermark/flip/invert step here?** Recommend **yes**. It is the same predicate, the pixel
  comparison fixes it at no extra cost, and shipping an unwatermarked image silently is as bad as this bug. If no, it
  stays as its own entry.
- **Q-M2. Also clean and keep a JPEG or PNG whose only metadata is EXIF or ICC, with no orientation to bake?**
  Recommend **yes**. Today it is re-encoded larger (4069 → 10853 B pinned); the same code ships 3931 B. It changes
  two tests. The colours match today's output, which already drops the ICC profile.
- **Q-M3. Accept a larger file for an AVIF, TIFF or BMP that has metadata?** Recommend **yes**: privacy over size.
- **Q-M4. A kept WebP loses its EXIF orientation tag, which `auto-orient` never reads for WebP.** A re-encode already
  loses it today. Recommend **accept it here**, and fix the reading in the filed entry.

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

- `lint` reading XMP or IPTC locations, and `meta clean --gps` removing them (filed in STAGE-063).
- `meta strip`'s leftovers: private PNG chunks and anything after a JPEG's first scan header (filed).
- `info` and `auto-orient` reading EXIF from WebP and AVIF (filed).
- `meta copy`'s behaviour (settled: a docs caveat only).
- Re-embedding ICC, and any new field on `ImageInfo`.
- The other notes-verify wording fixes, and every CHANGELOG edit.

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
