---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes Claude plays every role. The context normally
# in a separate handoff doc lives in the ## Implementation Context
# section below.

task:
  id: SPEC-173
  type: bug                        # epic | story | task | bug | chore
  cycle: verify  # frame | design | build | verify | ship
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
  implementer: claude-sonnet-5-6
  created_at: 2026-12-26

references:
  decisions: [DEC-003, DEC-015, DEC-016, DEC-017, DEC-046, DEC-048, DEC-058, DEC-059, DEC-064, DEC-075, DEC-085, DEC-089]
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
    - cycle: design
      agent: claude-opus-5-6
      interface: claude-code
      tokens_total: 5704032
      tokens_breakdown:
        input: 46
        output: 92963
        cache_creation: 330135
        cache_read: 5280888
      estimated_usd: 7.03
      note: "measured after the design push from the session JSONL, deduped by message.id (max output_tokens); 23 messages, all Opus, no subagents; Opus $5/$25, cache_creation x1.25, cache_read x0.10; excludes this cost commit's own turns"
    - cycle: build
      agent: claude-sonnet-5-6
      interface: claude-code
      tokens_total: 16439022
      tokens_breakdown:
        input: 136
        output: 98343
        cache_creation: 310227
        cache_read: 16030316
      estimated_usd: 7.45
      note: "measured before the final commit from the session JSONL, deduped by message.id (max output_tokens); 66 messages, all Sonnet, no subagents; Sonnet $3/$15, cache_creation x1.25, cache_read x0.10; excludes the final commit, push, PR body edit and report"
    - cycle: build
      agent: claude-sonnet-5-6
      interface: claude-code
      tokens_total: 6184530
      tokens_breakdown:
        input: 70
        output: 46978
        cache_creation: 183032
        cache_read: 5954450
      estimated_usd: 3.18
      note: "maintainer's follow-ups, same session: its total by message.id less the entry above, so it includes that entry's final commit and report; Sonnet $3/$15, cache_creation x1.25, cache_read x0.10; measured before this record's commit, the push, the CI wait and the cycle advance"
    - cycle: build
      agent: claude-sonnet-5-6
      interface: claude-code
      tokens_total: 5303916
      tokens_breakdown:
        input: 82
        output: 23502
        cache_creation: 116852
        cache_read: 5163480
      estimated_usd: 2.34
      note: "unused allowed parts, same session: its total by message.id less the two entries above, so it includes the previous entry's tail; Sonnet $3/$15, cache_creation x1.25, cache_read x0.10; measured before this record's commit and push"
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

All four answered by the maintainer on 2026-12-26:

- **Q-M1. Fix the lost watermark/flip/invert step here?** Yes: a step before `optimize` is never dropped, and comparing
  pixels decides whether the source may be kept (2026-12-26).
- **Q-M2. Also clean and keep a JPEG or PNG whose only metadata is EXIF or ICC, with no orientation to bake?** Yes; the
  two tests are updated and renamed, not deleted (2026-12-26).
- **Q-M3. Accept a larger file for an AVIF, TIFF or BMP that has metadata?** Yes: privacy wins over size, exit 0, with a
  note giving the cause and the size difference, an equivalent `--json` field, and no new flag (2026-12-26).
- **Q-M4. A kept WebP loses its EXIF orientation tag.** Accepted, as a re-encode already does (2026-12-26).

## Design

Measured 2026-12-27 on macOS arm64 only, against a release build of `main` at `06c54323`, with a prototype of this
design in a scratch copy. Inputs came from ImageMagick, cwebp, avifenc, exiftool and Python, never from crustyimg.
Outputs were read with exiftool and a byte search, and pixels compared with ImageMagick (0 differing pixels on every
rebuilt single-frame file). Over 102 `optimize` runs, `main` leaked in 39 and the prototype in none.

### Corrections to the frame

- **The zero-area exit is reachable.** A GIF whose canvas is 0×0, 0×5 or 5×0 around a 1×1 frame decodes to a
  zero-area image. `main` prints `kept source (degenerate input)` and ships the file with its comment. Thirty other
  hand-made zero-size files (PNG, JPEG, BMP, RLE BMP, TIFF, WebP, ICO, AVIF, SVG, a GIF with a zero-size frame)
  don't reach it.
- **`tests/keep_gps_workaround.rs` also changes.** It runs the command quoted in the `--keep-gps` refusal, and the
  frame's new message no longer quotes one. The frame's file list missed it.
- **There is one library break.** The Q-M3 field sits on `ExplainTrace`, a public struct with public fields, so it
  needs a line under `### Breaking`. `ImageInfo` is still untouched.
- **`fuzz/` exists**, although the design prompt says cargo-fuzz isn't in the repo. See Call 2.
- **`docs/api-contract.md`, `docs/recipes.md`, `README.md` and `web --help`** also promise an "unconditional"
  never-bigger, which Q-M3 ends.

### Call 1: the walker's contract

`src/metadata/keep.rs`, `pub(crate)`, native only (`#[cfg(not(target_arch = "wasm32"))]` on the `mod` line, because
nothing in the wasm build calls it and `-D warnings` would report dead code):

```rust
pub(crate) enum Kept { AsIs, Rebuilt(Vec<u8>), No(NotKept) }
pub(crate) enum NotKept { CannotRemove, CannotCheck }
pub(crate) fn image_data_only(bytes: &[u8], format: ImageFormat) -> Kept
```

`AsIs` is returned exactly when the rebuilt bytes equal the input. `CannotRemove` means the file holds something
outside the list, in a format that is only checked. `CannotCheck` means it doesn't parse to its end, or has no walker.

**A chunk that may appear only once, appearing twice, is `CannotCheck`** (added at build, maintainer): in PNG, every
kept chunk but `IDAT`, `fdAT` and `fcTL`; in WebP, a second `VP8 ` or `VP8L` (either after either) or a second
`ALPH`, at the top level or inside one `ANMF` frame. `ANMF` repeats. Dropped chunks may repeat, since they are
dropped. In JPEG, a second frame header (`C0`–`C3`, `C5`–`C7`, `C9`–`CB`, `CD`–`CF`, in any combination) is refused
the same way: a JPEG this tool can decode has exactly one. `DHT`, `DAC`, `DQT`, `DRI` and `DNL` may repeat.

**These allowed parts that the rest of the file doesn't use are `CannotCheck`** (added before verify, maintainer).
The cases listed here are the whole rule:
- WebP: a file is still or animated. A top-level `VP8 `, `VP8L` or `ALPH` beside `ANIM` or `ANMF` is refused, in
  either order. So is `ANIM` or `ANMF` when the `VP8X` animation flag is off, and an `ALPH` that isn't followed by
  a `VP8 ` chunk in the same file or frame.
- PNG: `fcTL` or `fdAT` with no `acTL` earlier in the file.

**JPEG (rebuilt).**
- Kept: SOI; one frame header (SOF); DHT, DAC, DQT, DRI and DNL; SOS with its scan data (stuffed zeros and RST markers
  included); EOI; `FF` fill bytes before a kept marker.
- The first `JFIF` APP0, cut to its 14-byte body with the thumbnail size set to 0×0.
- The Adobe APP14 segment (`is_adobe_colour_transform`), cut to 12 bytes. Without it colours change.
- Dropped: every other APPn, JFXX included; COM, between scans too; everything after EOI.
- `CannotCheck`: any other marker, a nested SOI, a byte that isn't a marker between segments, a segment longer than
  the file.

**PNG (rebuilt).** Each chunk is kept only at its fixed length:
- `IHDR` 13, `PLTE` ≤768, `IDAT`, `IEND` 0, `tRNS` ≤256, `gAMA` 4, `cHRM` 32, `sRGB` 1, `cICP` 4, `cLLI` 8,
  `mDCV` 24, `sBIT` ≤4, `bKGD` ≤6, `pHYs` 9, `acTL` 8, `fcTL` 26, `fdAT`.
- Dropped: every other chunk whose name starts in lower case, and everything after `IEND`.
- `CannotCheck`: any other chunk whose name starts in upper case, or no `IEND`.

**WebP (rebuilt).**
- Kept: `VP8 `, `VP8L`, `ALPH`; `VP8X` (10 bytes) with the ICC, EXIF, XMP and reserved bits cleared; `ANIM`
  (6 bytes); `ANMF`, whose own chunks go through the same list. The RIFF size is written again.
- Dropped: every other chunk, and bytes past the RIFF size.
- `CannotCheck`: a chunk or RIFF size past the file, or a misplaced or wrong-sized `VP8X`, `ANIM` or `ANMF`.
- An emptied `VP8X` stays, so `exif.webp` ends 18 B above its clean twin.

**GIF (rebuilt).**
- Kept: the header, screen descriptor and colour tables; images; the 4-byte graphic control block; a `NETSCAPE2.0`
  or `ANIMEXTS1.0` block with only its loop (3-byte, id 1) and buffer (5-byte, id 2) parts; the trailer.
- Dropped: every other extension; a plain-text block together with the control block before it; bytes after the trailer.
- A file that ends at a block boundary after at least one image, with no trailer, is kept. Any other cut is
  `CannotCheck`.

**BMP (checked).** Clean means all of:
- header size 12, 40, 52, 56, 108 or 124; reserved fields zero; no colour profile offset or size;
- at most 256 palette entries; compression 0–3 or 6;
- every byte outside the headers, palette and pixel data is zero. An RLE file's end is found by walking its codes.

**TIFF (checked).** Clean means all of:
- classic TIFF, at most 4096 pages, each page's fields all in 254–259, 262, 266, 273, 274, 277–284, 290–293, 296,
  297, 301, 317–325, 338–341 or 529–532, with type BYTE, SHORT, LONG or RATIONAL;
- no page marked as a reduced copy (a thumbnail); strips or tiles inside the file;
- every byte outside the header, fields, values and strips is zero.
- JPEG-in-TIFF and BigTIFF are `CannotCheck`. A clean multi-page TIFF is kept whole: a re-encode would drop pages.

**AVIF (checked).** Clean means all of:
- top level: `ftyp`, one `meta`, `mdat`, and `free`/`skip` that hold only zeros;
- in `meta`: `hdlr` with type `pict` and the name empty, `libavif` or `PictureHandler`; `pitm`; `iloc`; `iinf` with
  only `av01` and `grid` items named empty, `Color`, `Alpha` or `Image`; `iref` with only `auxl`, `dimg`, `prem`;
  `idat`; `iprp`; `dinf` only when it says the data is in this file (one `url ` entry, self-contained, no address);
- in `ipco`, at their fixed sizes: `ispe`, `pixi`, `av1C`, `colr` of kind `nclx`, `auxC` for alpha, `irot`, `imir`,
  `clap`, `pasp`, `clli`, `mdcv`, `a1op`, `lsel`, `a1lx`;
- every `mdat` and `idat` byte outside an image item is zero;
- no AV1 metadata unit except the two HDR brightness kinds.

**Every other format** (ICO included) is `CannotCheck`, so it is never kept.

**The limit, which the module comment and the DEC state:** It does not see data hidden on purpose inside an allowed
part: in the coded image data, or in a table, palette, colour field or image the file holds but doesn't use.

**A truncated JPEG is kept byte for byte** when the cut falls in scan data, or between segments after the first scan.
Every byte kept is then either a whole allowed segment or scan data by position, which is the same proof a complete
JPEG gets, so re-encoding it would protect nothing more. A cut inside a segment is `CannotCheck`. Driven: 2393 → 2393
B (no EOI) and 1995 → 1995 B (400 B missing), each with the existing truncation warning.

### Call 2: untrusted bytes

- Every read goes through one bounded helper that returns `CannotCheck` when the file is too short. Additions on
  file-supplied values are checked. No `unwrap`, no unchecked slice of a file-supplied range.
- Loops end: each JPEG, PNG, WebP, GIF, BMP and AVIF step moves forward, and TIFF pages are capped at 4096.
- The proof is FT-23: every prefix of one file per format, plus zero, one and maximum values written over 1, 2, 4
  and 8 bytes at each of the first 1200 offsets. A wider scratch sweep (about 458,000 damaged files, 16 inputs,
  every offset) also ran without a panic.
- **No fuzz target.** `fuzz/` links the public library, and the walker is `pub(crate)`. Exporting it only for a
  fuzzer isn't worth a public API; FT-23 runs on every PR and on all three OSes.

### Call 3: the pixel predicate

- Compare `DynamicImage` values: the decoded source against the pipeline's output, before encoding. Equality covers
  the colour type and bit depth, the size and every sample.
- `pipeline_altered_source` is deleted. Both call sites use the comparison, `source_container().is_native()` and the
  walker, in that order.
- **16-bit:** compared at 16 bits. **Alpha:** compared as a channel, so a change under full transparency counts.
  **Palette PNG:** compared as decoded, RGB or RGBA; the kept file stays a palette PNG.
- **Orientation:** a baked turn changes the pixels, so the re-encode ships. A turn that leaves the pixels identical
  may keep the source, without its tag, which is right.
- **A recipe without `auto-orient`** keeps a tagged JPEG without its tag (driven: 2495 → 2395 B). Today's re-encode
  drops the tag too, so the picture is the same as today.
- **A step that changes only the colour type** counts as a change. That can only cause a re-encode, never a leak.
- **Animation:** only the first frame is decoded, so an unchanged animation is kept whole, as today.
- In `ops.rs` the source image is still in hand. In `optimize.rs` clone the pixels before the pipeline takes them.

**Cost on 24 MP** (6000×4000, three runs each):
- RGB8: the comparison takes 1.3–2.8 ms, and the walker 0.07–0.08 ms on a 209 KB JPEG.
- RGBA16: the comparison takes 7.1–8.3 ms, and the walker 2.4–3.4 ms on a 65 MB PNG.
- Whole run, `main` against the prototype: pinned 0.17–0.18 s against 0.16 s; auto 27.8–28.3 s against 27.6–28.2 s.
- Peak memory: pinned unchanged at 155 MB; auto 594 → 666 MB, the 72 MB clone.

### Call 4: what a re-encode must beat

- The size to beat is the size of what would be kept: `raw.len()` for `AsIs`, the rebuilt size for `Rebuilt`. Pass
  it to `pick_winner` in place of `source_bytes`, and use it in the pinned `>=` test. When nothing may be kept it
  stays the source size.
- `ExplainTrace::source_bytes` stays the size of the user's file, and `out_bytes` is what shipped.
- If nothing may be kept and no candidate was solved, return a typed error. Never write an empty file. (The
  prototype used `unwrap_or_default()` there. Don't copy that.)

### Call 5: clean BMP, TIFF and truncated JPEG

Kept byte for byte, pinned and auto, all driven:
- RLE BMP 48002 → 48002 B (the re-encode is 360054 B).
- LZW TIFF 29140 → 29140 B (360210 B); two pages, pinned, 58336 → 58336 B.
- Truncated JPEG 2393 → 2393 B (8660 B).
- Clean JPEG (baseline, progressive, CMYK), PNG, 16-bit PNG, WebP, GIF, and AVIF from avifenc, ImageMagick and
  crustyimg: kept too.

### Call 6: the zero-area exit

The walker goes in front of it. `AsIs` and `Rebuilt` ship; `No`, or a source that isn't native, returns the typed
analysis error that SVG, HEIC and RAW already get. Driven: the 52 B GIF ships as 35 B without its comment.

### Call 7: the epoch

- `OUTPUT_EPOCH` 1 → 2. `OUTPUT_EPOCH_GOLDEN_DIGEST` doesn't change: no golden moved, and
  `golden_corpus_matches_the_recorded_epoch` passes on the prototype.
- `scripts/check-output-epoch.sh` prints `no existing recipe golden changed since …` and exits 0, because it only
  acts on a changed golden (read, not run).
- `tests/build_lock.rs` holds two literals: `output_epoch = 1` becomes `2`, and `output epoch 0 → 1` becomes `0 → 2`.
- Driven end to end, both binaries reporting 0.8.2: `main` built six leaking outputs, then `6 cached`. The prototype
  on that same cache printed `0 cached, 6 rebuilt`, all clean, then `6 cached, 0 rebuilt`, still clean.

### Call 8: the messages, as driven

Pinned, kept unchanged (as today):
`clean.jpg: note: kept the 2395 B source unchanged — the jpeg re-encode would have shipped 8660 B, not smaller`

Pinned, metadata removed:
`xmp.jpg: note: kept the source without its metadata (5279 → 2395 B) — the jpeg re-encode would have shipped 8660 B, not smaller`

Auto, kept unchanged (as today): `clean.jpg: kept jpeg (2395 B, already optimal)`

Auto, metadata removed: `xmp.jpg: kept jpeg without its metadata (5279 → 2395 B, already optimal)`

`--explain`, metadata removed: `reason: kept the source without its metadata — no candidate beat it`

Q-M3, auto:
`exif.avif: note: wrote 5.6 KB, 3.7 KB larger than the source: its metadata can't be removed from an AVIF without re-encoding`

Q-M3, pinned:
`exif.avif: note: wrote 4.5 KB, 2.5 KB larger than the source: its metadata can't be removed from an AVIF without re-encoding`

(`a TIFF` and `a BMP` for the other two; sizes from the existing `common::fmt_bytes`.)

`CannotCheck`:
`<file>: note: wrote …, … larger than the source: the source can't be checked for metadata, so it was re-encoded`

`--keep-gps` (exit 2):
`error: --keep-gps is not supported yet: pixel-lane encodes drop all metadata, GPS included; `crustyimg meta copy --help` says what can be copied back onto a JPEG`

Rules:
- The Q-M3 note prints only when the output is larger, and **replaces** the existing "shipped … larger than" note.
- `-Q` silences all of them (driven, both paths, exit 0).
- The existing larger-than note and `win_reason` drop "metadata stripped" from their causes; it is no longer one.
- Changed at build (maintainer): when a step changed the picture beyond baking its orientation, both name that,
  `(a step changed the picture)`, a resize included. Otherwise the note reads `(orientation baked / the source is
  not an image file of the format being written)`. `ExplainTrace::step_changed_picture` carries it; not in the JSON.
- `build` prints none of these, as it prints no size note today. Its report stays per-target and total counts.

### Call 9: `--json`

- A kept source is reported as today: `"winner":null`. When metadata was removed, `out_bytes` is below
  `source_bytes` and `savings_percent` is positive (driven: 2609 → 2395, `8`). No new field for that.
- Q-M3 adds `"source_not_kept":"metadata-not-removable"`, or `"container-not-checkable"`, right after
  `"larger_than_source":true` and only when the note would print. Every other run's JSON has the same keys as today.
- It comes from a new `ExplainTrace::source_not_kept: Option<&'static str>`.
- The pinned path has no `--json` (exit 2), so there the note is the only signal.

### Call 10: the DEC

A new one, **DEC-121**. DEC-048 and DEC-075 are about choosing a format and reporting a size; neither can hold a
per-format allow-list. Each gets one pointer line. The text is under "The text build writes".

### Size

Still **M**, at its top end. Neither re-size trigger fired: no new dependency, and no AC needs a separate test per
OS. The formatted prototype walker is 850 lines without its tests, against the frame's "about 150", because of the
three checked formats.

## Acceptance Criteria

- [x] **AC-1 (`optimize`, pinned and auto).** A kept JPEG ships without XMP, IPTC, EXIF or an unknown segment, and
      its bytes equal the clean file's. → FT-1 to FT-4
      *Build:* FT-1 to FT-4 green; driven: `xmp.jpg` 1100 → 645 B, pinned and auto.
- [x] **AC-2 (`optimize`, pinned and auto).** The same for a kept PNG with XMP or a private chunk, and a kept GIF
      with XMP. → FT-5, FT-6, FT-7
      *Build:* FT-5, FT-6, FT-7 green.
- [x] **AC-3 (`optimize`, pinned and auto).** A kept WebP ships without XMP or EXIF, its image chunk unchanged.
      → FT-8, FT-9
      *Build:* FT-8, FT-9 green; driven: `exif.webp` → 506 B.
- [x] **AC-4 (`optimize`, pinned and auto).** A clean JPEG, PNG, WebP, GIF, BMP, TIFF and AVIF, and a JPEG cut off
      in its scan, are kept byte for byte. → FT-10 to FT-17
      *Build:* FT-10 to FT-17 green on the three OS legs (FT-16 where AVIF is built).
- [x] **AC-5 (`optimize`, pinned and auto; stderr).** An AVIF, TIFF or BMP with metadata ships as a larger clean
      re-encode, exit 0, with exactly one note giving the cause and the size difference. `-Q` prints nothing.
      → FT-18, FT-19, FT-20, FT-27
      *Build:* FT-18, FT-19, FT-20, FT-27 green; notes driven for AVIF, TIFF, BMP.
- [x] **AC-6 (`--json`).** That case adds `source_not_kept`; a clean kept source and a rebuilt one don't have it.
      → FT-28
      *Build:* FT-28 and the `decide.rs` row green; `--json` driven.
- [x] **AC-7 (`apply`).** A `watermark`, `flip` or `invert` step before `optimize` is never lost, on a JPEG and a
      PNG. → FT-24, FT-25, FT-26
      *Build:* FT-24, FT-25, FT-26 green; `[watermark, optimize]` driven, the output has the mark.
- [x] **AC-8 (`web`, `apply`, `build`).** Each ships a kept source without its metadata, and `build` does so again
      from its own cache. → FT-29, FT-30, FT-31
      *Build:* FT-29, FT-30, FT-31 green.
- [x] **AC-9 (build cache).** An entry written under epoch 1 is not served. → FT-32
      *Build:* FT-32 green; `main`'s cache read by this binary: `0 cached, 6 rebuilt`, all clean.
- [x] **AC-10 (`optimize`, zero-area source).** The file ships without its metadata. → FT-21
      *Build:* FT-21 green.
- [x] **AC-11 (test suite).** Every part Call 1 names as dropped or refused is dropped or refused, and damaged files
      never panic or keep metadata. → FT-22, FT-23, FT-33
      *Build:* FT-22, FT-23, FT-33 and the added walker rows green on every leg.
- [x] **AC-12 (`optimize`).** A JPEG whose only metadata is EXIF or ICC, with nothing to bake, is kept without it.
      One with an orientation to bake is still re-encoded upright. → FT-34, FT-35, FT-36
      *Build:* FT-34, FT-35, FT-36 green; its four unlisted `lean` tests are in Deviations.
- [x] **AC-13 (`--keep-gps`, `meta copy --help`).** The refusal points at the help. The help gives a command that
      works as printed, and says that orientation comes back and XMP and IPTC don't. → FT-37, FT-38
      *Build:* FT-37, FT-38 green; help and refusal driven.
- [x] **AC-14 (docs).** Every text under "The text build writes" is in place, and
      `grep -rn 'unconditional\*\? never-bigger' README.md docs/cli-reference.md docs/api-contract.md docs/recipes.md src/cli/mod.rs`
      prints nothing (today it prints 5 lines). → verify reads the diff
      *Build:* the grep prints nothing (exit 1).

## Failing Tests

Build writes these first (AGENTS §12). **Driven** means the test ran in the scratch copy: green with the fix, and the
stated result with `main`'s code. FT-1 to FT-21 and FT-24 to FT-26 are one new file, `tests/kept_source.rs`. Each runs
`optimize` twice, pinned (`-o same.ext`) and auto (`--out-dir`), and asserts the fixture really holds what it looks for.

**Metadata is gone (RED on `main`, all driven)**
- **FT-1 `kept_jpeg_drops_xmp`**: `xmp.jpg pinned: output still contains "GPSLatitude"`
- **FT-2 `kept_jpeg_drops_iptc`**: `iptc.jpg pinned: output still contains "Paris"`
- **FT-3 `kept_jpeg_drops_exif`**: red because `main` ships a re-encode, not `clean.jpg`'s bytes. Not a leak.
- **FT-4 `kept_jpeg_drops_an_unknown_segment`**: `app5.jpg pinned: output still contains "UNKNOWNVENDOR"`
- **FT-5 `kept_png_drops_xmp`**: `xmp.png pinned: output still contains "GPSLatitude"`
- **FT-6 `kept_png_drops_a_private_chunk`**: `private.png pinned: output still contains "Paris"`
- **FT-7 `kept_gif_drops_xmp`**: red; which assertion fails first on `main` wasn't recorded
- **FT-8 `kept_webp_drops_xmp`**: `xmp.webp pinned: output still contains "GPSLatitude"`
- **FT-9 `kept_webp_drops_exif`**: `exif.webp pinned: output still contains "EXIF"`

FT-1 to FT-7 compare the output with the clean fixture's bytes. FT-8 and FT-9 assert that the output ends with
`clean.webp`'s image chunk, is 18 B longer, and has zero `VP8X` flags.

**Clean files are kept (GREEN on `main`: guards; red under NC-3, driven)**
- **FT-10** to **FT-16 `a_clean_{jpeg,png,webp,gif,bmp,tiff,avif}_is_kept_byte_for_byte`**
- **FT-17 `a_jpeg_cut_off_in_its_scan_is_kept_byte_for_byte`**
- FT-16 and FT-18 need `#[cfg(feature = "avif")]`: a build without it can't encode AVIF.

**Re-encoded, and says so (RED on `main`, driven)**
- **FT-18 `an_avif_with_exif_is_reencoded_and_says_so`**: `exif.avif pinned: output still contains "Exif"`
- **FT-19 `a_tiff_with_gps_is_reencoded_and_says_so`**: red on the GPS tag id bytes `25 88`
- **FT-20 `a_bmp_with_trailing_text_is_reencoded_and_says_so`**: `tail.bmp pinned: output still contains "Paris"`
- Each asserts the output is larger, exactly one Q-M3 note, and no "could not ship unchanged".

**The zero-area exit (RED on `main`, driven)**
- **FT-21 `a_zero_area_gif_drops_its_comment`**: `zero_area.gif auto: output still contains "Paris"`

**The walker (unit tests in `src/metadata/keep.rs`; on `main` they don't compile)**
- **FT-22 `extra_parts_are_taken_out`** (driven): a table spliced by hand, each row equal to the clean file.
  - JPEG: a comment, JFXX, a JFIF thumbnail, a comment just before the scan, a second image after the end.
  - PNG: `tEXt`, trailing text. WebP: an unknown chunk, trailing text.
  - GIF: a comment, a plain-text block with its control block, trailing text.
  - Build adds four rows, not driven: a 14-byte Adobe segment cut to 12; a comment between the scans of a
    progressive JPEG; an unknown chunk inside an `ANMF` frame; an `acTL` of the wrong length.
- **FT-33 `extra_parts_that_cannot_be_taken_out_are_refused`** (driven): BMP gap and tail; TIFF tail and GPS; AVIF
  `uuid`, `free` with text, and EXIF; an ICO. Build adds four rows, not driven: a V5 BMP with a profile; a TIFF
  thumbnail page; an AVIF `colr` of kind `prof`; an AV1 metadata unit of kind 4.
- **FT-23 `a_damaged_file_never_panics_or_keeps_metadata`** (driven): the sweep in Call 2 on `iptc.jpg`,
  `private.png`, `exif.webp`, `xmp.gif`, `tail.bmp`, `exif.tiff` and `exif.avif`. No prefix may come back holding the
  metadata.

**Lost steps (RED on `main`, driven)**
- **FT-24 `a_watermark_before_optimize_is_applied`**
- **FT-25 `a_flip_before_optimize_is_applied`**
- **FT-26 `an_invert_before_optimize_is_applied`**
- All three: `clean.jpg: output is the source, the step was lost`. Each covers `clean.jpg` and `clean.png`. Use a
  40×30 opaque red mark at `scale = 0.3`.

**The other surfaces (behaviour driven by hand on both binaries; the tests themselves were not written)**
- **FT-27 `quiet_silences_the_size_note`** (`tests/kept_source.rs`): `-Q` on `exif.avif`, pinned and auto. Stderr is
  empty, exit 0, the metadata is gone. RED on `main`: the metadata is still there.
- **FT-28 `json_says_why_the_source_was_not_kept`** (`tests/kept_source.rs`): `exif.avif` has
  `"larger_than_source":true,"source_not_kept":"metadata-not-removable"`; `clean.jpg` and `exif.jpg` have no
  `source_not_kept`, and `"winner":null`. RED on `main`: no such field. A unit row in `src/analysis/decide.rs` covers
  `container-not-checkable`.
- **FT-29 `web_ships_a_kept_source_without_its_metadata`**, **FT-30 `apply_…`** (a recipe of only `optimize`) and
  **FT-31 `build_…_and_again_from_its_cache`** (`tests/kept_source.rs`): `iptc.jpg` and `xmp.png`. FT-31 deletes the
  output folder, builds again, asserts `1 cached` per target and reads the output again. RED on `main`: the metadata
  ships.
- **FT-32 `an_entry_written_under_epoch_1_is_not_served`** (unit, `src/build/cache.rs`, driven): store
  `GPSLatitude` under a key made with epoch 1, prove that key finds it, then look up `compute_key(..)` for the same
  inputs and expect nothing. RED at epoch 1: `a leaking epoch 1 entry was served`.

**Existing tests that change.** The full suite on the prototype: 1495 passed, 7 failed, 6 ignored. The seven are:
- `tests/cli.rs` `optimize_pinned_ships_the_larger_reencode_when_the_source_carries_metadata` → **FT-34
  `optimize_pinned_keeps_a_jpeg_without_its_exif`**. The output is smaller than the source, holds neither
  `crustyimg fixture` nor `GPS`, and stderr has `kept the source without its metadata`.
- `tests/cli.rs` `spec_084_metadata_forced_fallback_is_reached` → **FT-35
  `optimize_keeps_a_graphic_jpeg_without_its_icc_profile`**. The output equals `checker_graphic.jpg` byte for byte
  (driven with an exiftool-added sRGB profile: 18307 → 15145 B), `"winner":null`, `"has_icc":false`.
  - That test was the only cover for the lossy fallback, so add **`a_changed_graphic_jpeg_is_offered_a_lossy_candidate`**:
    `apply --json` with `[flip, optimize]` on `checker_graphic.jpg`. Driven: lossless WebP 28494, PNG 35564, and an
    added lossy JPEG 33355; `"winner":0`, `"larger_than_source":true`. RED on `main`: `"winner":null` and no lossy
    candidate.
- `tests/build_lock.rs` `check_names_a_tool_change_before_the_drift_lines`: the two epoch literals.
- `tests/cli_flags_honest.rs` `keep_gps_is_hidden_from_help_but_still_parsed` and
  `every_leaf_command_refuses_build_only_flags_and_keep_gps`: the `R6_KEEP_GPS` literal.
- `tests/keep_gps_workaround.rs`, both tests → **FT-37** (JPEG) and **FT-38** (PNG, exit 4). Run the command the
  refusal quotes, `crustyimg meta copy --help`, take the command in backticks from that help, and run it. FT-37 also
  asserts the help contains `orientation` and `XMP and IPTC are not copied`.

**New:** **FT-36 `a_jpeg_with_an_orientation_to_bake_is_still_reencoded`** (`tests/kept_source.rs`): splice an EXIF
`Orientation = 6` into `clean.jpg` in the test. The output is 120×160 and stderr has no `kept`. GREEN on `main`: a
guard.

**Punch list (2026-12-28)**
- **FT-39 `a_clean_avif_from_apples_encoder_is_kept_byte_for_byte`** (`tests/kept_source.rs`, gated on `avif`). Red
  first: `apple.avif pinned: clean source not kept: 3361 -> 3778 B`
- **FT-40 `a_small_svg_is_not_reported_as_uncheckable`** (gated on `svg`): pinned PNG and auto, output larger than the
  SVG, no "can't be checked" note and no `source_not_kept`.
- **FT-41 `a_jpeg_that_cannot_be_checked_is_reencoded_and_says_so`**: `clean.jpg` with two Adobe segments.
- **FT-42 `a_change_to_transparency_alone_is_not_lost`**: a shape only in the alpha channel, through `[flip, optimize]`.
  The test first checks that the source is kept when there is no step.
- FT-24 to FT-26 now assert that the step is visible: the output is nearer the flipped or inverted picture than the
  source, and the watermark's area is red.
- Walker rows in `keep.rs`: a `dinf` with its flag cleared (beside `apple.avif` as its clean twin); an 8-byte and a
  4-byte `cLLI`; a second frame header (same type, `C3`, and one before the real one); a progressive JPEG with several
  scans; extra text in a GIF loop block; other text as the AVIF handler name. Rows in `decide.rs`: an SVG, HEIC or RAW
  source, and an output the size of the source.

### Negative controls (one per independent condition)

Each edits a scratch copy (AGENTS §15). NC-1 to NC-9 are driven, with red sets read off `--lib --test kept_source`,
not off every test target. Verify reads its sets off a full run.

- **NC-1. `main`'s code under the new tests.** Build: the seven changed sources restored from `origin/main` and
  `keep.rs` removed; `--lib --test kept_source`. 22 of 31 red: FT-1 to FT-9, FT-18 to FT-21, FT-24 to FT-31 and
  `a_large_comment_does_not_make_a_reencode_win`. FT-10 to FT-17 and FT-36 stay green. FT-32 isn't in this set,
  because restoring `cache.rs` removes it (NC-5 covers it). `iptc.jpg pinned: output still contains "Paris"`
  A full run (verify, at `d9d51aaa`): 31 red, 23 of them in `kept_source`.
- **NC-2. A deny-list for JPEG segments and PNG chunks.** Red: FT-4, FT-6, FT-22.
  `private.png pinned: output still contains "Paris"`
- **NC-3. Never keep a source.** Red: FT-1 to FT-22 and FT-33. `clean.tiff pinned: clean source not kept: 6168 -> 57810 B`
  A full run (verify, at `d9d51aaa`): 43 red.
- **NC-4. Compare dimensions instead of pixels, at both sites.** Red: FT-24, FT-25, FT-26 only.
  `clean.jpg: output is the source, the step was lost`
  A full run (verify, at `d9d51aaa`) also turns `a_changed_graphic_jpeg_is_offered_a_lossy_candidate` red.
- **NC-5. `OUTPUT_EPOCH` back to 1.** Red: FT-32. `a leaking epoch 1 entry was served`
  A full run (verify, at `d9d51aaa`) also turns `check_names_a_tool_change_before_the_drift_lines` red.
- **NC-6a. Drop the auto Q-M3 note.** Red: FT-18, FT-19, FT-20 on `auto`.
- **NC-6b. Drop the pinned Q-M3 note.** Red: the same three on `pinned`. `tail.bmp pinned: no size note in ""`
- **NC-7. Index instead of a bounded read.** Red: FT-23 only, as a failed test and not a crashed run.
  `range end index 2 out of range for slice of length 0`
- **NC-8. Take the walker away from the zero-area exit only.** Red: FT-21. `zero_area.gif auto: output still contains "Paris"`
- **NC-9.** NC-6a and NC-6b also show the two paths are tested apart: each leaves the other path's row green.
- **Driven at build** (NC-5, NC-6a, NC-6b, NC-8, NC-9 were not re-driven):
  - NC-10: `pick_winner` gets `source_bytes`, and the pinned test compares `encoded.len() >= raw.len()`. Red:
    `a_large_comment_does_not_make_a_reencode_win` (`pinned: 2203 B shipped`) and FT-7 (`xmp.gif pinned: not the
    clean image data`).
  - NC-11: both `is_native()` clauses dropped. **Nothing went red** at build (FT-40 now does, NC-19),
    `input_svg` and `input_raw` included. The walker's magic-byte checks refuse those bytes anyway. So no test then failed without `is_native()`. It stays
    (maintainer): it states the rule where the walker only happens to enforce it.
  - NC-12: the `source_not_kept` write removed from `write_json`. Red: FT-28 and
    `source_not_kept_is_reported_only_when_set`.
  - NC-13: `-Q` ignored for the new note at both sites. Red: FT-27 only.
  - NC-14: both "bytes outside are zero" checks removed. Red: FT-33 (first failing row `bmp gap`) and FT-20
    (`tail.bmp pinned: output still contains "Paris"`).

- **Punch list** (2026-12-28). Each on its own `git archive` copy of `8817f632` with its own target dir, one full
  default `cargo test --no-fail-fast` each. An unchanged copy: 1531 passed, 0 failed.
  - NC-15: the `dinf` rule removed. Red: FT-39, and `more_parts_that_cannot_be_taken_out_are_refused`, whose
    `apple.avif` twin is then refused (`avif data reference`).
  - NC-16: the `dinf` body check removed. Red: the same walker row, on the changed byte.
  - NC-17: the label and equal-size branches removed from `win_reason`. Red: the two `decide.rs` rows.
  - NC-18: the second-frame-header check removed. Red: `a_second_jpeg_frame_header_cannot_be_checked`.
  - NC-19: both `is_native()` clauses removed (NC-11's edit). Red: FT-40.
  - NC-20: the keep comparison ignores alpha, at both sites. Red: FT-42 (`alpha at 0,0`).
  - NC-21: the GIF loop block keeps any sub-block. Red: `extra_text_in_a_gif_loop_block_is_taken_out`.
  - NC-22: the AVIF handler name accepts any text. Red: `an_avif_handler_name_with_other_text_is_refused`.

### Coverage map (shapes × reads)

- **The pixel comparison:** same pixels (FT-10 to FT-17); changed pixels at the same size (FT-24 to FT-26); a changed
  size (existing `--max` tests); a baked turn (FT-36); a changed colour type (Call 3: can only cause a re-encode, no row).
- **The container check:** native (all of `kept_source.rs`); adopted, SVG and RAW (existing tests in
  `tests/input_svg.rs` and `tests/input_raw.rs`, green on the prototype).
- **The walker's result:** `AsIs` (FT-10 to FT-17), `Rebuilt` (FT-1 to FT-9), `CannotRemove` (FT-18 to FT-20),
  `CannotCheck` (FT-33's ICO row, FT-28's unit row).
- **Against the re-encode:** the kept file is smaller (all of the above); a candidate is smaller than both (existing
  tests); a candidate is between the two sizes (NC-10).
- **File damage:** cut anywhere, zero, one and maximum lengths (FT-23); no JPEG end marker (FT-17); no GIF trailer
  (driven, kept; build adds it to FT-22 as an `AsIs` assertion).
- **Between steps:** nothing new is written in stages. The next run sees the cache (FT-31, FT-32).
- **Fail-closed rows:** AC-5 (FT-18 to FT-20) and AC-9 (FT-32). **Must-not rows beside them:** FT-14 to FT-16 and FT-31.

### Fixtures

`tests/fixtures/kept_source/`, committed, 22 files, 57 KB. `make.py` there regenerates them and needs
ImageMagick, cwebp, avifenc, exiftool and macOS `sips`. All are 160×120 except the last. Encoder versions change the
bytes, so the
tests compare fixtures with each other and never with a size literal.

- `clean.*` (B): jpg 645, png 2885, webp 488, gif 2972, bmp 8194 (RLE), tiff 6168 (LZW), avif 591.
  - Source: `magick -seed 7 -size 160x120 plasma:fractal -strip -depth 8`. Lossless formats use an 8-colour version
    (`+dither -colors 8`), so that a re-encode is larger.
  - Settings: JPEG quality 10; `cwebp -q 5`; `avifenc -q 15 -s 6`; `BMP3:` with `-compress RLE`; TIFF with
    `-type TrueColor -depth 8 -define tiff:rows-per-strip=120 -compress LZW`. Without `-depth 8` the decoder refuses it.
- From the clean files with `exiftool -api Compact=NoPadding,NoNewline`: `xmp.jpg` 1100, `iptc.jpg` 693, `exif.jpg`
  859, `xmp.png` 3341, `xmp.webp` 936, `exif.webp` 674, `xmp.gif` 3666, `exif.tiff` 6294, `exif.avif` 814.
  - **Keep the `Compact` option.** Without it exiftool pads the XMP by about 2.4 KB, the re-encode beats the source,
    and FT-1 can't fail on `main`.
- Spliced in Python: `app5.jpg` 668, `private.png` 2910, `tail.bmp` 8207, `truncated.jpg` 643 (the last 2 B cut), and
  `zero_area.gif` 52 (a 0×0 canvas, a 1×1 frame, a comment).
- `apple.avif` 3361 is `sips -s format avif` of `clean.png`: Apple's encoder, which writes a `dinf` box.
- Text markers: `GPSLatitude`, `Paris` or `UNKNOWNVENDOR`.

## Implementation Context

*Read this section (and the files it points to) before starting the build cycle.*

### Decisions that apply

- `DEC-121` (new, this spec) — a kept source holds its image data only; pixels decide whether it may be kept.
- `DEC-048` — the format decision and its passthrough, which DEC-121 narrows.
- `DEC-075` — an output larger than the source is reported. The Q-M3 note is a more exact form of that note.
- `DEC-003` / `DEC-046` — the container lane never decodes pixels. The walker reads bytes only.
- `DEC-015` — exit codes: the Q-M3 case is exit 0.
- `DEC-016` — the bytes measured are the bytes shipped. Write the rebuilt bytes that were compared.
- `DEC-017` — orientation is baked and metadata dropped. This makes the second half true for kept files.
- `DEC-058` / `DEC-059` — the cache key and the lockfile; the epoch is in both.
- `DEC-064` — `src/metadata` compiles for wasm; the walker is gated to native.
- `DEC-085` — the truncated-JPEG warning stays as it is.
- `DEC-089` — an adopted source (SVG, HEIC, RAW) is never kept.

### Constraints that apply

- `untrusted-input-hardening` — Call 2, FT-23.
- `metadata-not-via-pixel-encode` — the walker never decodes.
- `no-new-top-level-deps-without-decision` — none added.
- `no-unwrap-on-recoverable-paths` — the crate denies `unwrap`, `expect` and `panic`.
- `clippy-fmt-clean`, `one-spec-per-pr`, `test-before-implementation`.

### Files the build touches

- `src/metadata/keep.rs` (new), `src/metadata/mod.rs` (the gated `mod` line)
- `src/cli/optimize.rs`: remove `pipeline_altered_source`; the clone, comparison and walker; the size to beat; the
  zero-area exit; the notes; stale comments at about lines 748, 951, 1172–1176, 1217 and 1556–1565
- `src/cli/ops.rs`: `write_pixel_output` takes the source `&Image` in place of `&ImageInfo`, with its doc comment
- `src/analysis/decide.rs`: `source_not_kept`, `summary_line`, `win_reason`, `write_json`, unit rows
- `src/cli/global_flags.rs`: `R6_KEEP_GPS`
- `src/cli/mod.rs`: the `meta copy` help; line 310, `web`'s "unconditional never-bigger guarantee"
- `src/build/cache.rs`: `OUTPUT_EPOCH`, FT-32. Nothing else in `src/build/` (SPEC-158 is reserved there).
- `tests/kept_source.rs` (new), `tests/fixtures/kept_source/` (new, with `make.py`)
- `tests/cli.rs`, `tests/cli_flags_honest.rs`, `tests/keep_gps_workaround.rs`, `tests/build_lock.rs`
- `CHANGELOG.md`, `docs/cli-reference.md`, `docs/api-contract.md`, `docs/recipes.md`, `README.md`
- `decisions/DEC-121-*.md` (new), one line each in `DEC-048` and `DEC-075`

### Gates

The three CI feature sets, one target dir each: default, `--no-default-features`, `--features webp-lossy`. Then
`cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, `just wasm-check` and `just wasm-test`.
On the prototype: default as above; lean `--lib --test kept_source` 610 + 22 passed; webp-lossy `--test kept_source`
24 passed; clippy and `just wasm-check` clean. `just wasm-test` wasn't run.

### The text build writes

**`docs/cli-reference.md`, about lines 156–159.** Replace "the guarantee holds whether … and says so on stderr)" with:

> the guarantee holds whether `optimize` picks the format itself or `-o`/`--format` pins one (when a re-encode would
> not beat the source, the source's own image data is kept instead, with any metadata removed, and stderr says so)

**`docs/cli-reference.md`, the "Two cases it can still ship larger" paragraph.** Replace its opening, up to "and an
SVG, HEIC, or RAW input", with:

> It is never bigger, except when the source can't be kept. The source can't be kept when baking the orientation, or
> a step you asked for, changed the picture; when it carries metadata crustyimg can't remove from that format (AVIF,
> TIFF, BMP), or can't be checked for any, in which case the clean re-encode ships even if it is larger, with a note
> giving the difference (`--json` adds `source_not_kept`); and when it is

and join the rest of the paragraph on from "an SVG, HEIC, or RAW input".

**The word "unconditional"** in `README.md:164`, `docs/cli-reference.md:145`, `docs/api-contract.md:250`,
`docs/recipes.md:23` and `src/cli/mod.rs:310`: delete it, so each says "a never-bigger guarantee". In
`docs/api-contract.md:261`, after "**never ships a larger file**", add "(except when the source carries metadata
crustyimg can't remove from that format, or its orientation is baked)".

**`meta copy --help`** (doc comment on `Copy`):

> Copy EXIF and the colour profile from one JPEG onto another.
>
> Use it after an encode, which drops all metadata: `crustyimg meta copy --from <in> --to <out> -y`.
>
> All of the EXIF is copied, its GPS location and orientation tag included. An encode has already turned the image
> upright, so if the source was tagged as rotated, viewers turn the copy a second time. XMP and IPTC are not copied.

**`CHANGELOG.md`, `[Unreleased]` → `### Fixed`, first entry:**

> - **`optimize` no longer ships a source file with its metadata, or without a step you asked for.** When no re-encode
>   was smaller, `optimize`, `web`, and `apply` or `build` with a recipe ending in `optimize` kept the source file as
>   it was. XMP, IPTC, comments, and the EXIF of a WebP or AVIF, a GPS location included, went out with it. 0.8.2 and
>   earlier do this, so check files they reported as `kept`. A kept file now holds only its image data. A recipe step
>   before `optimize` that left the size unchanged, such as `watermark`, `flip` or `invert`, was dropped the same way;
>   it is now always applied. A JPEG or PNG whose only metadata is EXIF or a colour profile is now kept without it,
>   where it used to be re-encoded larger. Metadata can't be removed from an AVIF, TIFF or BMP without re-encoding, so
>   those are re-encoded even when that is larger, with a note that gives the difference. `build` caches are rebuilt
>   once.

**`CHANGELOG.md`, `### Breaking`, and the "Rust code that uses the library" migration line, which names it too:**

> - **Library only: `ExplainTrace` has a `source_not_kept` field.** Code that builds one adds `source_not_kept: None`.

**`decisions/DEC-121-a-kept-source-ships-its-image-data-only.md`**, confidence 0.85, project PROJ-011,
`affected_scope` in block-list form: `src/metadata/keep.rs`, `src/cli/optimize.rs`, `src/cli/ops.rs`,
`src/analysis/decide.rs`.

> # DEC-121: a kept source ships its image data only, and equal pixels decide whether it may be kept
>
> ## Decision
>
> When no re-encode beats the source, the source may ship only if the pipeline left every pixel unchanged and the
> file is really of the format it reports. It then ships as its image data alone: rebuilt from an allow-list for
> JPEG, PNG, WebP and GIF, and only if already clean for BMP, TIFF and AVIF. Otherwise the smallest re-encode ships,
> even when it is larger than the source: privacy wins over never-bigger, and a note says so.
>
> ## Context
>
> Up to 0.8.2 the test was "no EXIF or ICC found, and the same dimensions". Metadata was looked for in JPEG and PNG
> only, so XMP, IPTC, comments, and EXIF in WebP and AVIF shipped with a kept source. A recipe step that kept the
> dimensions, such as a watermark, was lost.
>
> ## Alternatives considered
>
> - **A deny-list of known metadata.** Rejected: it ships any block nobody listed (driven: an unknown APP5 segment
>   and a private PNG chunk).
> - **Never keep a file that has metadata.** Rejected: a one-line comment would cost a file several times larger.
> - **Reuse `meta strip`.** Rejected: it covers JPEG and PNG only, and keeps private chunks and trailing bytes.
> - **Rebuild AVIF, TIFF and BMP too.** Not now: they hold absolute offsets, so a rebuild rewrites them all.
> - **Compare metadata flags and dimensions.** Rejected: that is the bug.
>
> ## Consequences
>
> - DEC-048's passthrough is narrowed: "keep the source" means its image data.
> - DEC-075's "metadata-forced re-encode" now happens only for AVIF, TIFF, BMP and files that can't be checked.
> - The size a re-encode must beat is the size of the kept file, not of the user's file.
> - A new image format, or a new part of an old one, is re-encoded until someone adds it to the list.
> - Orientation tags in WebP go with the rest of the metadata, as a re-encode already did.
> - A second copy of a chunk that may appear only once means the file can't be checked, so it is re-encoded.
> - So do these allowed parts that the rest of the file doesn't use: a still picture beside animation frames, animation
>   parts without the animation flag or control chunk, and a WebP alpha plane with no lossy picture after it.
> - It does not see data hidden on purpose inside an allowed part: in the coded image data, or in a table, palette,
>   colour field or image the file holds but doesn't use.
>
> ## Validation
>
> Right if no kept output holds metadata that a camera, phone or editor writes, and clean files are still kept byte for byte.
> Revisit if clean files from a common encoder are re-encoded: its harmless part belongs on the list.

**One pointer line each,** after the title of `DEC-048` and `DEC-075`:

> *Amended by DEC-121 (2026-12): a kept source ships its image data only.*

### Left for the notes fix

True after this spec, and each still needs the `meta copy` caveat (orientation comes back; XMP and IPTC don't):
`CHANGELOG.md:19-20` and `:132`, `README.md:199`, `docs/cli-reference.md:21` and `:42`, `docs/recipes.md:194-195`,
`skills/crustyimg/SKILL.md:71-73`. `docs/USAGE.md:164`, `docs/api-contract.md:39` and `docs/data-model.md:122` give
the same advice; the frame's list didn't have them. Short "never bigger" claims stay too: `README.md:29` and `:168`,
`docs/recipes.md:26`, `skills/crustyimg/SKILL.md:35`, `:94` and `:98`, `recipes/web.toml`.

### Overlap with other open work

Taken 2026-12-27 17:51 PST with `gh pr list --state open --json number,title,files` and `git branch -r`, each branch
diffed against `main`. Build re-runs both at its Step 0.

- No open PRs.
- Six remote branches differ from `main` in files this spec touches: `feat/spec-171-cache-identity`,
  `verify/spec-171-nc4-scratch`, `docs/release-0-9-0-notes`, `verify/spec-107-cost-and-timeline`,
  `verify/spec-110-orientation` and `verify/spec-111-build-recipes`. The first and third are the heads of merged PRs
  (#289, #298). The other four have no PR; they are named for shipped specs, and I didn't check their commits.
- SPEC-158 (reserved) lives in `src/build/`; this spec touches only `src/build/cache.rs`'s epoch and one test there.

### Prior related work

- `SPEC-084` and `SPEC-113` (shipped) — the auto and pinned never-bigger guards this changes.
- `SPEC-115` (shipped) — an adopted source is never kept.
- `SPEC-156` (shipped) — the Adobe APP14 rule the walker reuses.
- `SPEC-171` (shipped) — the output epoch.

### Out of scope (for this spec specifically)

Explicit list of what this spec does NOT include. If any of these feel
necessary during build, create a new spec rather than expanding this one.

- `lint` reading XMP or IPTC locations, and `meta clean --gps` removing them (filed in STAGE-063).
- `meta strip`'s leftovers: private PNG chunks and anything after a JPEG's first scan header (filed).
- `info` and `auto-orient` reading EXIF from WebP and AVIF (filed).
- `meta copy`'s behaviour (settled: a docs caveat only).
- Re-embedding ICC, and any new field on `ImageInfo`.
- The other notes-verify wording fixes, and every CHANGELOG line other than the ones above.
- Keeping a clean ICO, and rebuilding AVIF, TIFF or BMP.

## Notes for the Implementer

- **Write the tests and fixtures first,** and read each red row's message against the list above.
- **`hdlr`'s name starts at byte 24 of its body,** not 20. The prototype got that wrong first, and every AVIF was
  re-encoded. FT-16 catches it.
- **The two Q-M3 notes are separate code paths.** Share the wording in one function, and test both.
- **Don't add "metadata removed" to a note when nothing was removed.** `AsIs` and `Rebuilt` differ in length.
- User-facing text and comments carry no spec or DEC ids.
- **Seen, and not part of this spec:** a kept animation still prints "flattened to a single frame … every frame but
  the first was discarded", although the whole file ships. And a kept BMP or TIFF is reported as `kept other`.

---

## Build Completion

*Filled in at the end of the **build** cycle, before advancing to verify.*

- **Branch:** `fix/spec-173-kept-source` (`0af5c8c8` tests, `6bd278bf` fix, `f5f13cfa` maintainer's follow-ups)
- **PR (if applicable):** #303, draft
- **All acceptance criteria met?** yes
- **New decisions emitted:**
  - `DEC-121` — a kept source ships its image data only, and equal pixels decide whether it may be kept
- **Files this diff touches** (`git diff --name-only origin/main...HEAD`, plus this spec):
  - `CHANGELOG.md` — the Fixed entry, the Breaking line, the migration line
  - `README.md` — "unconditional" removed
  - `decisions/DEC-048-…md`, `decisions/DEC-075-…md` — one pointer line each
  - `decisions/DEC-121-a-kept-source-ships-its-image-data-only.md` — new
  - `docs/api-contract.md` — "unconditional" removed, the larger-file exception
  - `docs/cli-reference.md` — the two kept-source paragraphs, "unconditional" removed
  - `docs/recipes.md` — "unconditional" removed
  - `src/analysis/decide.rs` — `source_not_kept`, summary and reason wording, JSON key, two unit rows
  - `src/build/cache.rs` — `OUTPUT_EPOCH` 2, FT-32
  - `src/cli/global_flags.rs` — `R6_KEEP_GPS`
  - `src/cli/mod.rs` — `meta copy` help, `web` doc comment
  - `src/cli/ops.rs` — `write_pixel_output` compares pixels and writes what the walker allows
  - `src/cli/optimize.rs` — comparison, walker, size to beat, zero-area exit, notes; `pipeline_altered_source` removed
  - `src/metadata/keep.rs` — new: the walker and its unit tests
  - `src/metadata/mod.rs` — the gated `mod` line
  - `tests/kept_source.rs` — new, 36 tests
  - `tests/fixtures/kept_source/` — `make.py` and `app5.jpg`, `clean.{avif,bmp,gif,jpg,png,tiff,webp}`,
    `apple.avif`, `exif.{avif,jpg,tiff,webp}`, `iptc.jpg`, `private.png`,
    `tail.bmp`, `truncated.jpg`, `xmp.{gif,jpg,png,webp}`,
    `zero_area.gif` (git counts every image as binary)
  - `tests/cli.rs` — FT-34, FT-35 and its sibling, one stale comment
  - `tests/cli_flags_honest.rs`, `tests/build_lock.rs` — the literals the spec names
  - `tests/common/mod.rs`, `tests/audit_bench.rs` — one comment each
  - `tests/keep_gps_workaround.rs` — FT-37, FT-38
  - this spec — implementer, AC ticks, control cells, this section, cost

**Red, then green.** On `main`'s code each row failed as the spec says. FT-7's first failing assertion is the
length check, `xmp.gif pinned: not the clean image data` (2978 vs 2972 B): pinned `main` re-encodes, so the needle
check passes first. FT-10 to FT-17 and FT-36 were green, by design. FT-32: `a leaking epoch 1 entry was served`.
FT-34, FT-35, its sibling, FT-37, FT-38 and the three literal rows were red. All are green now, except as below.

**Gates, local.** fmt, and clippy for default, `--no-default-features` and `webp-lossy`: clean. Tests: default
1516/0 (6 ignored), `webp-lossy` 1520/0, lean 1443/**4**. `just wasm-check`, `wasm-test` 57/0, `wasm-test-slim` 55/0.
`ci-code-paths.sh --self-test` 110 rows, 0 failed.

**CI, run 52234495083 on `6bd278bf`.**
- ubuntu (job 161529740401): `kept_source` 31 passed (2.45 s), lib 640 passed with the walker tests and FT-32;
  `no existing recipe golden changed since 81995f5c…`.
- windows (job 161529740409): `kept_source` 31 passed (2.04 s), lib 630 passed.
- macos (job 161529740430): `kept_source` 31 passed (1.84 s), lib 640 passed.
- webp-lossy (161529740315), msrv (161529740299), wasm (161529740406, 57 and 55 passed): pass.
- ddphotos parity (161529740344): `slim-gate GREEN … 834392 B brotli in 794999..878683 (-0.29% from 836841)`.
- **lean (job 161529740371): FAIL**, 140 passed, 4 failed in `tests/cli.rs`.

**FT-23 time.** Locally the seven walker tests together take 0.10 s. On CI the whole lib test binary takes at most
2.2 s.

**Overlap re-check, 2026-12-27 21:27 PST.** No open PRs. The four branches the design left unchecked are old:
`verify/spec-107-cost-and-timeline` (8 commits, 2026-07-29), `verify/spec-110-orientation` (3, 2026-08-05),
`verify/spec-111-build-recipes` (3, 2026-08-08), none with a PR, and `verify/spec-171-nc4-scratch` (4, 2026-12-17,
PR #290 closed).

**Maintainer's follow-ups, 2026-12-28 (`f5f13cfa`).**
- The four `lean` tests below now use a source that still forces a re-encode, and each asserts it wasn't kept. No
  renames. `optimize_detailed_icc_…` and `optimize_verify_reports_score` use two Adobe segments: any EXIF
  classifies a source as a camera photo, so an Orientation tag would have reached the lossy path without the
  content classification the first test is for, and `diff` doesn't apply the tag, which broke the second (-388).
  The two `web_…` tests use a quality-50 gradient with ICC and Orientation 2 (2128 → 2188 B): under Orientation 6
  the gradient re-encodes smaller (2070 from 2308 B).
- A repeated single-use chunk is `CannotCheck` (Call 1). Red first: all 21 doubled cases read `AsIs`. Animated
  PNG and WebP files from ffmpeg, ImageMagick and img2webp are still `AsIs`.
- The larger-than note and `--explain` name a step. Driven with `[watermark, optimize]`:
  `note: shipped 1625 B, larger than the 645 B source (152% larger) — the source could not ship unchanged (a step
  changed the picture), so the smallest correct output was kept`. `apply` has no `--explain`, so the reason was
  driven with `optimize --max 159`: `…no candidate beat the source, but the source could not ship unchanged (a step
  changed the picture)`.
- The two "metadata-forced" test comments are rewritten (`tests/common/mod.rs`, `tests/audit_bench.rs`, both
  outside the spec's file list).
- Local, final code: fmt, three clippy sets, `wasm-check`, `wasm-test`, `wasm-test-slim`, path self-test clean.
  Tests: default 1519/0, `lean` 1450/0, `webp-lossy` 1523/0 (6 ignored each).

**Unused allowed parts, 2026-12-28.**
- Call 1's unused-part rule. Red first: all 18 rows read `AsIs`, each still holding its text.
- Two existing rows changed: "ALPH twice" now has a `VP8 ` after it, and "second ANIM" sets the animation flag, so
  each still tests its own rule.
- Old and new walkers give the same verdict on 28 files from ffmpeg, ImageMagick, img2webp, cwebp and avifenc.
  Two aren't kept by either: an ffmpeg TIFF, which carries a `Software` tag, and an animated AVIF, whose `avis`
  brand isn't recognised as an image, so no walker sees it.
- Local: fmt, three clippy sets, `wasm-check`, `wasm-test`, `wasm-test-slim`, path self-test clean. Tests: default
  1520/0, `lean` 1451/0, `webp-lossy` 1524/0 (6 ignored each).
- CI green on `8cf918dd`, `lean` job 162145164607 included.

**CI green on `6e60f1b7`**, run 52400178874: ubuntu (job 162086854520), macos (162086854434), windows
(162086854516), `lean` (162086854451), `webp-lossy` (162086854344), msrv (162086854377), wasm (162086854357), both
heic legs, parity and cargo-deny. The CI and gate lines above this block are from `6bd278bf`.

**Punch list, 2026-12-28** (`7c5524eb` behaviour, `8817f632` tests and wording).
- Behaviour: Apple's `dinf` box is allowed in its one form; a second JPEG frame header is `CannotCheck`; PNG `cLLI`
  is 8 bytes; `--explain` names an adopted source, or no cause at equal size, instead of "orientation baked".
- Wording: the unused-part rule and the stated limit say what the walker does; one false test comment removed; eight
  record ids removed from comments and docs; one doc line re-wrapped.
- New tests: FT-39 to FT-42 and the walker and reason rows. FT-24 to FT-26 now check the step is visible. The tests
  for behaviour that already worked were green on the unchanged code.
- Mutants NC-15 to NC-22: each red set as expected (Negative controls).
- Local: fmt, three clippy sets, `wasm-check`, path self-test clean. Tests: default 1531/0, `lean` 1460/0,
  `webp-lossy` 1535/0 (6 ignored each).
- Real files: clean JPEG (baseline, progressive, gray, CMYK, restart markers, `sips`), MPF, PNG, WebP, GIF, BMP and
  AVIF from `sips`, ImageMagick, cwebp, avifenc and cjpeg are kept, or kept without their metadata.

- **Deviations from spec:**
  - Four `lean` tests the spec didn't list had to change (above). The design ran only `--lib --test kept_source`
    on `lean`.
  - `ExplainTrace` has a second new public field, `step_changed_picture` (CHANGELOG `### Breaking`).
  - FT-27, FT-28 (its AVIF half) and the two AVIF fixture constants are gated on `avif`.
  - The walker is stricter than the prototype: `VP8X` only first, one `ANIM` after it, `ANMF` only after `ANIM`; a
    second Adobe APP14 is `CannotCheck` (dropping it could change colours); a TIFF page that names a field twice,
    or more data ranges than the file has bytes, is `CannotCheck`; one AVIF `ftyp`; bounded AV1 scanning.
  - With `source_not_kept` set, `win_reason` names no cause: "(orientation baked)" would be false there.
  - "Nothing may be kept and nothing was encoded" returns `SinkError::Encode` (exit 5).
  - Extra tests: the NC-10 row, two `decide.rs` rows, walker rows for the stricter checks.
  - Fixtures use literal `include_bytes!` paths, which the CI path self-test requires.
  - A test comment in `tests/cli.rs` and a test heading in `optimize.rs` were reworded.
- **Follow-up work identified:**
  - NC-11's gap, that no test failed without the `is_native()` clause, is closed by FT-40.
  - None for the walker's unused parts: a picture beside the frames of an animated WebP, and the other cases in
    Call 1's unused-part rule, are now refused (above).

### Build-phase reflection (3 questions, short answers)

1. **What was unclear in the spec that slowed you down?**
   — Little. "Misplaced" `VP8X`/`ANIM`/`ANMF` wasn't defined, and Call 1 says "the" Adobe segment without saying
   what a second one is.
2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The CI path self-test's literal-path rule for `include_bytes!`. And the existing-test list needed a full run
   of the `lean` leg.
3. **If you did this task again, what would you do differently?**
   — Run all three feature sets before the second checkpoint's controls, and not edit a test file while a
   background run is compiling it.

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
