// The build-profile fingerprint (SPEC-075, DEC-066) — shared by every gate that
// has to answer "did this .wasm come through `just wasm-build`?".
//
// What actually needs proving is "this .wasm came through the size-profiled
// `just wasm-build`". Size alone is only a PROXY for that, and a weak one: the
// profiled build (~1.39 MB brotli) and a stock-profile build (1,503,485 B,
// measured) are just 7.8% apart, so a single hand-picked ceiling between them has
// ~4% of daylight on either side. It would false-trip on any legitimate 4% growth
// — and *misreport the cause* when it did ("a bare cargo build would blow this") —
// while its discriminating power erodes as the artifact grows, because a stock
// build grows with it.
//
// So the profile is asserted STRUCTURALLY, and size is asserted separately:
//
//  1. `strip = true` — one of DEC-066's three levers — is directly observable in
//     the binary: a stripped .wasm has no debug-name table. Measured: the profiled
//     artifact carries a 43 B `name` custom section, a stock-profile one carries
//     980,293 B. Four orders of magnitude — categorical rather than a threshold,
//     and immune to however much the code legitimately grows.
//  2. The wire size is then a plain REGRESSION baseline keyed to the measured
//     profiled artifact, so a real size regression is reported as a size
//     regression instead of being misdiagnosed as a bypassed recipe.
//  3. The floor still asserts the AVIF encoder is actually in (DEC-065) — a lean
//     build is hundreds of KB smaller and quietly ships an artifact that cannot do
//     the thing the demo is for.

export const WASM_NAME_SECTION_MAX = 4_096;
// Moved 1_394_631 -> 1_144_921 by SPEC-122 (2026-08-18), deliberately and
// downward. `Resize::apply` now calls `fast_image_resize`'s TYPED entry point
// (`resize_typed::<F32x4>`) instead of the dynamic `Resizer::resize`, which
// matches on PixelType and so monomorphized the convolution and alpha kernels
// for all thirteen of them. Twelve are now unreachable and the linker drops
// them. Measured on one machine, same toolchain, avif on both sides:
//
//   main    5_819_379 B raw / 1_377_233 B brotli
//   SPEC-122 5_261_547 B raw / 1_144_864 B brotli   (-9.6% raw, -16.9% brotli)
//
// The baseline is set from the CI measurement (1_144_921 B) rather than the
// local one, since CI is where the gate runs; the two agree to 57 B.
//
// (Floor note superseded by the SPEC-128 block below — 1_087_675 was the floor
// under SPEC-122's baseline and is no longer the floor.)
//
// Moved 1_144_921 -> 1_266_535 by SPEC-128 (2026-09-06), deliberately and
// upward. `watermark` is now registered in `OperationRegistry::with_builtins()`
// (DEC-100) — the ONE constructor set both native and wasm use — and a
// text-mode watermark with no `font` key must run on the wasm surface with no
// asset resolution at all (the bundled default font, compiled in). That is
// only possible if the text-rendering stack (`crate::text`, `skrifa`, `zeno`,
// the bundled Go-Regular.ttf) is linked into the .wasm, which it was not
// before this spec — `crate::text` was previously reachable only from
// `cli::ops.rs` (native-only). +121_614 B brotli (+10.6%) is the real,
// deliberate cost of that capability, not a regression to chase down.
// CI-measured (the number the gate itself reported, PR #189); independently
// rebuilt at verify as 1_265_435 B, 0.09% from this figure.
//
// ⚠ The floor still does its job, RE-DERIVED against THIS baseline (the
// SPEC-122 note above quoted the old one): floor = 1_266_535 x 0.95 =
// 1_203_208 B, and a lean build (no AVIF) measures 987_244 B — 17.9% below,
// so a missing AVIF encoder still trips it. Absolute headroom is essentially
// unchanged across the move (221_695 -> 215_964 B).
//
// The cheaper option was measured and REFUSED, not missed. A #[cfg] split in
// with_builtins() keeping the asset_keys declaration but not linking the
// native constructor on wasm recovers 117_173 B (9.26% of the delivered
// bundle) and needs no baseline move — but it costs text-only watermarks on
// the wasm surface. The demo exists to show the tool's good features, so that
// capability is the point rather than an overhead. See DEC-066's ledger.
export const WASM_BROTLI_BASELINE = 1_266_535;
export const WASM_BROTLI_TOLERANCE = 0.05;
export const WASM_BROTLI_MAX = Math.round(WASM_BROTLI_BASELINE * (1 + WASM_BROTLI_TOLERANCE));
export const WASM_BROTLI_MIN = Math.round(WASM_BROTLI_BASELINE * (1 - WASM_BROTLI_TOLERANCE));

// A SECOND baseline, not a lever: the slim build (`--no-default-features
// --features avif`, `just wasm-build-slim` → pkg-slim/), which is what the
// ddphotos edit page loads. Added by SPEC-169 (2026-12-08). The full gate above
// never reads pkg-slim/, so a regression of the slim build alone (its feature
// string, its profile variables, its two cfg(not(feature = "svg")) items) left
// every gate green. Checked by scripts/wasm-slim-gate.mjs in CI's ddphotos page
// parity job and before `just ddphotos-edit-install` copies anything.
//
// 836_841 B is CI's `brotli -q 11` figure for the slim build, identical on seven
// `main` runs (2d7f53e1 back to 5ac1834f, three runner CPUs, rustc 1.100.1). The
// Mac reads 837_346 B (+0.06%) on both brotli and node.
//
// Same tolerance as the full build. Floor = 836_841 x 0.95 = 794_999 B; a lean
// build (no AVIF) measures 558_167 B, 236_832 B under it, so a lost encoder
// trips it. The full build (1_315_997 B node) lands 437_314 B over the
// ceiling, and a stock-profile slim build trips the `name` check (897_024 B).
export const WASM_SLIM_BROTLI_BASELINE = 836_841;
export const WASM_SLIM_BROTLI_MAX = Math.round(WASM_SLIM_BROTLI_BASELINE * (1 + WASM_BROTLI_TOLERANCE));
export const WASM_SLIM_BROTLI_MIN = Math.round(WASM_SLIM_BROTLI_BASELINE * (1 - WASM_BROTLI_TOLERANCE));

/// Walk the module's sections and return the custom ones as name → payload length.
/// Id 0 is a custom section whose payload opens with a LEB128-length-prefixed
/// name; `name` is the debug symbol table that `strip` removes. This is how we see
/// the build profile in the artifact itself.
export function customSections(buf) {
  const out = new Map();
  let o = 8; // skip the magic + version words
  const leb = () => {
    let r = 0;
    let s = 0;
    let b;
    do {
      b = buf[o++];
      r |= (b & 0x7f) << s;
      s += 7;
    } while (b & 0x80);
    return r >>> 0;
  };
  while (o < buf.length) {
    const id = buf[o++];
    const len = leb();
    const end = o + len;
    if (end > buf.length) break; // malformed; nothing further is trustworthy
    if (id === 0) {
      const nameLen = leb();
      out.set(buf.toString("utf8", o, o + nameLen), len);
    }
    o = end;
  }
  return out;
}

/// The size of the `name` debug section — 0 on a stripped (profiled) artifact,
/// ~980 KB on a stock-profile one.
export function nameSectionSize(wasmBytes) {
  return customSections(wasmBytes).get("name") ?? 0;
}
