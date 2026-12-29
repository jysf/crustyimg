---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-121
  type: decision
  confidence: 0.85
  audience:
    - developer
    - agent

agent:
  id: claude-opus-5-6
  session_id: null

project:
  id: PROJ-011
repo:
  id: crustyimg

created_at: 2026-12-27
# Narrows DEC-048's passthrough and restates DEC-075's forced re-encode.
supersedes: null
superseded_by: null

affected_scope:
  - src/metadata/keep.rs
  - src/cli/optimize.rs
  - src/cli/ops.rs
  - src/analysis/decide.rs

tags:
  - metadata
  - privacy
  - optimize
---

# DEC-121: a kept source ships its image data only, and equal pixels decide whether it may be kept

## Decision

When no re-encode beats the source, the source may ship only if the pipeline left every pixel unchanged and the
file is really of the format it reports. It then ships as its image data alone: rebuilt from an allow-list for
JPEG, PNG, WebP and GIF, and only if already clean for BMP, TIFF and AVIF. Otherwise the smallest re-encode ships,
even when it is larger than the source: privacy wins over never-bigger, and a note says so.

## Context

Up to 0.8.2 the test was "no EXIF or ICC found, and the same dimensions". Metadata was looked for in JPEG and PNG
only, so XMP, IPTC, comments, and EXIF in WebP and AVIF shipped with a kept source. A recipe step that kept the
dimensions, such as a watermark, was lost.

## Alternatives considered

- **A deny-list of known metadata.** Rejected: it ships any block nobody listed (driven: an unknown APP5 segment
  and a private PNG chunk).
- **Never keep a file that has metadata.** Rejected: a one-line comment would cost a file several times larger.
- **Reuse `meta strip`.** Rejected: it covers JPEG and PNG only, and keeps private chunks and trailing bytes.
- **Rebuild AVIF, TIFF and BMP too.** Not now: they hold absolute offsets, so a rebuild rewrites them all.
- **Compare metadata flags and dimensions.** Rejected: that is the bug.

## Consequences

- DEC-048's passthrough is narrowed: "keep the source" means its image data.
- DEC-075's "metadata-forced re-encode" now happens only for AVIF, TIFF, BMP and files that can't be checked.
- The size a re-encode must beat is the size of the kept file, not of the user's file.
- A new image format, or a new part of an old one, is re-encoded until someone adds it to the list.
- Orientation tags in WebP go with the rest of the metadata, as a re-encode already did.
- A second copy of a chunk that may appear only once means the file can't be checked, so it is re-encoded.
- So do these allowed parts that the rest of the file doesn't use: a still picture beside animation frames, animation
  parts without the animation flag or control chunk, and a WebP alpha plane with no lossy picture after it.
- It does not see data hidden on purpose inside an allowed part: in the coded image data, or in a table, palette,
  colour field or image the file holds but doesn't use.

## Validation

Right if no kept output holds metadata that a camera, phone or editor writes, and clean files are still kept byte for byte.
Revisit if clean files from a common encoder are re-encoded: its harmless part belongs on the list.
