---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-119
  type: decision
  confidence: 0.85
  audience:
    - developer
    - agent

agent:
  id: claude-sonnet-5-5
  session_id: null

project:
  id: PROJ-017
repo:
  id: crustyimg

created_at: 2026-11-28
# Stands beside DEC-045 (only the rasteriser knows the mark), DEC-104 (the refusal),
# DEC-110 (native against wasm) and DEC-118 (the box bound); none is changed. Supersedes none.
supersedes: null
superseded_by: null

affected_scope:
  - integrations/ddphotos/edit/recipe.js
  - integrations/ddphotos/edit/worker.js
  - integrations/ddphotos/edit/edit.js
  - integrations/ddphotos/edit/index.html
  - src/wasm.rs
  - src/operation/mod.rs
  - tests/ddphotos_parity.mjs
  - tests/ddphotos_page.mjs
  - tests/wasm_roundtrip.rs

tags:
  - ddphotos
  - watermark
  - wasm
  - crop
---

# DEC-119: The edit page asks the engine whether its watermark fits, and blocks Make when no size does

## Decision

1. **The ceiling.** The page's size formula (`watermarkSize`) stays, and is only the ceiling: no mark
   is ever larger than it, so every mark the engine takes today keeps its size.
2. **The engine decides.** The page takes the largest size, from that ceiling down to 1, that the
   engine's own `refusal()` accepts. It asks through the wasm export `watermarkRefusal`, on the output
   **and** on the output 2 px smaller per side (each side at least 1). The 2 px is DEC-118's box bound
   for an original under 2×, so the CLI recipe on the original takes the same mark.
3. **Blocked.** When no size of at least 1 passes, the plan is blocked:
   - the page renders nothing without the mark: the preview is the published photo;
   - Make is disabled, with a sentence naming the ways out (a larger crop or size, shorter text, or
     the watermark off);
   - a blocked plan offers no copy or recipe of its own, and `pixelRecipe` throws on a blocked edit;
   - a copy made from an earlier form can still show if the form changed while that copy was being
     encoded, and it carries the mark.

   The page never makes an unmarked copy on its own. A copy made with the watermark on always carries
   it.
4. **One owner for the rule.** The page never transcribes the engine's 5 % cap, its fit rule or its
   margin rule, and holds no glyph widths for them. The export and native `apply` agree on the same
   output size (DEC-110), in literal rows on both targets. `Watermark::refusal` is
   `refusal_at(width, height)`, the old body moved unchanged, so a mark can be checked against an
   output size without allocating an image.
5. **The guarantee.** "Run it on the original or on a file at least as large as the web copy" holds
   within DEC-118's bound, and is only as strong as that bound. Portrait originals were driven at
   3.75×, 2.5× and 1.5× (at most 1 px per side over 160 sampled boxes): measured, not proven.

## Context

`planEdit` sized the watermark itself, from the text's advance widths and a tenth of the short side.
Only the engine's rasteriser knows the mark's drawn size and visible pixel count (DEC-045), and a
cropped box can be thin or small, so the engine refused the page's own recipe (DEC-104): "Preview
failed: watermark refused: …" in pixels, naming nothing the user could change. On an original 3.75×
the copy the CLI could refuse a mark that the copy had accepted.

## Alternatives Considered

- **(a) Exact in JS.**
  - Why rejected: the ink box depends on per-glyph bearings at each size and float pen positions, and
    coverage needs the raster. It cannot be exact.
- **(b) A conservative bound in JS.**
  - Why rejected: safe, but it changes 11.9 million marks the engine accepts today, 903 of them with no
    crop, so existing outputs and goldens would move.
- **Leave the mark off, with a note.**
  - Why rejected (ruling 2026-11-28): the page would be deciding by itself to make an unmarked copy
    of a photo whose owner asked for a mark. The user gets one without the mark by turning the
    watermark off.
- **Preview the edit without the mark while blocked.**
  - Why rejected: the preview is a JPEG blob the user can save, so it would be an unmarked copy the page
    made.
- **Option chosen:** ask the engine through `watermarkRefusal` (+966 B brotli on the slim wasm on the
  Mac), and block Make when no size fits.

## Consequences

- **Positive:** the page never asks the engine for a mark it refuses, on the copy or on the original,
  and the 5 % and fit rules have one owner.
- **Negative:** a plan costs up to two engine calls per size, from the ceiling down (at most 192 at
  1600 px Large); the blocked rows ask 1–2. `planEdit` needs the engine's check when the watermark is
  on, so the plan runs in the worker.
- **Neutral:** the export has no gate on the slim bundle's size (STAGE-060's pending entry).

## Validation

`tests/ddphotos_parity.mjs`: fit rows F1–F15, replay rows R18–R20, and the N5 control. `tests/wasm_roundtrip.rs`
and the unit test in `src/operation/mod.rs`: the export's rows E1–E5 against native literals.
`tests/ddphotos_page.mjs`: H9–H11. Revisit if DEC-118's bound changes, or if the engine's refusal rule
gains a case the page would need to name.

## References

- DEC-045, DEC-104, DEC-110, DEC-118 (rule 5 and the box bound)
