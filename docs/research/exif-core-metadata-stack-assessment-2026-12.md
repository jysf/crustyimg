# exif-core for crustyimg's metadata stack — assessment (2026-12-07)

**Verdict: adopt exif-core for `meta strip` and `meta clean --gps` only, at diamond-exif's M1,
behind a DEC that grants an exact-pin exception to DEC-079.** kamadak-exif stays for reading. img-parts
and the in-house writer (`src/metadata/tiff.rs`) stay for `set` and `copy`. Of the four options in
the question, this is **option 2 narrowed**: "replace read + strip, keep the writer for `set`",
except that reading cannot move yet.

**Two shipped bugs were found along the way.** Both are in crustyimg 0.8.2 today and do not depend
on this decision (§5):

1. **`meta clean --gps` and `meta set` destroy the MakerNote preview** on all three Nikon JPEGs in
   the test corpus. They also drop a Leica MakerNote tag. None of the four files had a GPS position.
2. **`meta strip` leaves the Multi-Picture images behind.** It removes their index but keeps the
   images after EOI: 0.29–1.0 MB of unreachable bytes per file on 5 of 13 camera JPEGs. On the
   Nikons those images carry their own Exif blocks.

exif-core does neither, and that is the strongest argument for it. The case against moving now:
the API is alpha. crustyimg is a published library, and DEC-079 requires caret ranges, which an
alpha dependency cannot use safely. Also, 5 of 1,465 tests fail on the swap (§4.3). Two of them
guard SPEC-156's colour rule, which exif-core does not yet follow.

**Status.** This is an assessment, not a backlog. No DEC is added. The draft DEC is in §8. The list
for diamond-exif is in §9. Nothing in `src/` or `Cargo.toml` changed on any branch that will merge.
Every measurement ran in throwaway worktrees at `6d444fa9`.

**Method.** The read and strip claims come from code. Behaviour claims come from runs:

- a differential harness that runs legacy and exif-core over the same bytes;
- ExifTool 13.55 as an independent reader of the outputs;
- the crustyimg test suite, run against a build that swaps strip and clean to exif-core;
- `cargo tree`, `cargo deny` and `just wasm-build` / `wasm-build-slim`, before and after.

The harness, both variant patches and the corpus generator are checked in at
[`docs/probes/exif-core-differential/`](../probes/exif-core-differential/). Each finding below is
marked **measured** or **inferred**.

**Shelf-life.** These numbers are for exif-core **0.2.0-alpha.2** (crates.io). The diamond-exif
checkout's `src/` shows no diff against the `v0.2.0-alpha.2` tag, though 25 commits have landed
since. Re-run the probe at M1 before citing any of this.

---

## 1. Every metadata touch point

| # | Touch point | Where | What reads/writes it today |
|---|---|---|---|
| T1 | `meta strip` | `src/metadata/mod.rs:190` `strip_all`; keep rule `:174`, Adobe check `:166`, PNG list `:118`; CLI `src/cli/ops.rs:971` → `run_metadata_lane` `:831` | img-parts segment/chunk removal |
| T2 | `meta clean --gps` | `src/metadata/mod.rs:286` `clean_gps` → `tiff::parse` `src/metadata/tiff.rs:189`, `remove_gps` `:349`, `serialize` `:394`; re-embed `src/metadata/mod.rs:250`; CLI `src/cli/ops.rs:978` | img-parts + in-house TIFF writer |
| T3 | `meta set` | `src/metadata/mod.rs:320` `set_tags` → `tiff::set_ascii_tag` `src/metadata/tiff.rs:325`, `minimal` `:355`, `serialize` `:394`; CLI `src/cli/ops.rs:991` | img-parts + in-house TIFF writer |
| T4 | `meta copy` | `src/metadata/mod.rs:363` `copy_metadata`, JPEG gate `:89`; CLI `src/cli/ops.rs:1028` | img-parts `ImageEXIF`/`ImageICC` |
| T5 | C2PA presence + warn | `src/metadata/mod.rs:135` `has_manifest`; diffs at `src/cli/ops.rs:853`, `:923`, `:1040` | img-parts segment/chunk lookup |
| T6 | Format gate + exit codes | `src/metadata/mod.rs:67` `sniff`; `src/cli/mod.rs:958-963` | `image::guess_format` |
| T7 | Raw-bytes write | `src/sink/mod.rs:621` `Sink::write_bytes` | none (writes what T1–T4 return) |
| T8 | `info --exif` | `src/cli/report.rs:95` `read_exif_tags`, called at `:264` | kamadak-exif: tag names + `display_value().with_unit()` |
| T9 | lint EXIF facts | `src/lint/mod.rs:459` `scan_exif` (GPS location tags `:470-478`, camera tags `:481-491`, orientation `:493`), cached at `:362` | kamadak-exif |
| T10 | lint rules on T9 | `privacy/gps-metadata-leak` `src/lint/mod.rs:668-683`; `privacy/camera-metadata` `src/lint/rules.rs:25`; `orient/orientation-not-baked` `src/lint/rules.rs:52-67` | T9 |
| T11 | lint fix suggestion | `src/lint/mod.rs:390` `meta_fix`, `:400` `meta_message` (JPEG/PNG only) | `image::guess_format` |
| T12 | lint ICC facts | `src/lint/mod.rs:383` `has_icc`, `:418` `icc_len` | T13's bundle |
| T13 | Load-time bundle | `src/image/mod.rs:302` (`Image::from_bytes`) → `MetadataBundle::capture` `:510-521`; scanners `:734`, `:742`, `:749`; PNG `eXIf`/`iCCP` `:517-518` | hand-written byte scan, JPEG + PNG only |
| T14 | Orientation for pixel ops | `src/operation/mod.rs:1171-1191` `AutoOrient`; `:1203` `orientation_from_exif_segment`; prefix `src/cli/optimize.rs:900` | `image::metadata::Orientation::from_exif_chunk` (DEC-013/017: the operation module uses only `image`) |
| T15 | optimize "may the source ship?" | `src/cli/optimize.rs:953-960` `pipeline_altered_source` | T13's `has_exif`/`has_icc` |
| T16 | Camera prior in classification | `src/analysis/mod.rs:292`, `:580` | T13's `has_exif` |
| T17 | wasm (full) | `src/wasm.rs:162`, `:243`, `:308`, `:523`: every entry decodes with `Image::from_bytes` (T13). `auto-orient` reaches T14. No container-lane call (T1–T5) is exported | T13, T14 |
| T18 | slim wasm | same surface as T17 (`justfile:237`, feature set minus `svg`) | T13, T14 |
| T19 | ddphotos edit page export | `integrations/ddphotos/edit/worker.js:54`, `:64` (`transform`), `:68` (`optimizeDetailed`); every recipe starts with `auto-orient` (`integrations/ddphotos/edit/recipe.js:207`) | T14 through the slim wasm. Pixel lane, so the export carries no metadata |
| T20 | Pixel-lane encodes | DEC-003 (amended by SPEC-110, SPEC-150): bake orientation, drop the rest | `image` encoders drop metadata. Not a metadata-stack call |

`src/wasm.rs` calls no `crate::metadata` function. `kamadak-exif` and `img-parts` still compile
into the wasm crate, because `src/metadata` is an engine module (`src/lib.rs:59`) and both crates
sit in the cross-target `[dependencies]` table (`Cargo.toml:56`, `:67`).

## 2. Coverage, touch point by touch point

| # | exif-core today | Why |
|---|---|---|
| T1 strip | **covers**, with different output (§3) | `exif_core::sanitize(b, StripPolicy::Everything)`. Also handles WebP and TIFF, which crustyimg's strip refuses today |
| T2 clean --gps | **covers**, with different output (§3) | `StripPolicy::Custom(Gps + Jumbf)` reproduces the manifest drop (measured, §3.3). Edits in place: nothing moves, the GPS IFD is zeroed |
| T3 set | **does not cover** | No tag-level `set` API. `write::exif_block` rebuilds the Exif, GPS and Interop IFDs but never IFD0, which is where Artist, Copyright and ImageDescription live |
| T4 copy | **partly** | `exif_block` can rebuild a source's sub-IFDs at a new base, in either byte order, under a policy. Grafting still needs a container writer (img-parts) and a caller-built IFD0. See §6 |
| T5 has_manifest | **covers** | An audit finding of `Category::Jumbf`. Would also extend to WebP |
| T6 gate | **covers**, if wanted | `StripError::Unsupported`/`NotJpeg`. crustyimg would keep its own wording |
| T7 | n/a | |
| T8 info --exif | **does not cover** | exif-core exposes tag ids, types and raw values (`tiff::Container::scalar`, `values`, `payload`). It has no tag-name table for display and no value formatting (rationals, units, enums). Every line of `info --exif` output would change, or crustyimg would have to write the formatter |
| T9/T10 lint | **partly** | Orientation: `Container::scalar(ifd0, ORIENTATION)`. Camera tags: by id. GPS **location**: the lint deliberately ignores GPS blocks that hold only `GPSVersionID`, refs, altitude or timestamps (`src/lint/mod.rs:465-470`). exif-core's audit puts every GPS-IFD entry in `Category::Gps`, so swapping in the audit would make `privacy/gps-metadata-leak` fire on files it deliberately passes today. Reading tag ids by hand works, but it gains nothing over kamadak |
| T11 | n/a | Would widen to WebP/TIFF if T1/T2 widen |
| T12/T13 bundle | **could cover more** | exif-core finds EXIF in WebP and TIFF too. T13 sees JPEG and PNG only, so a WebP's EXIF is invisible to T15/T16 (inferred risk, §5.3). Adopting it here puts exif-core into the wasm build (§4.2) |
| T14 orientation | **covers, but should not move** | Measured: a 6-line swap passes the 6 orientation unit tests. But DEC-013/DEC-017 keep the operation module on `image` only, and `image` already does this |
| T15/T16 | through T13 | |
| T17/T18 wasm | **not reached** unless T13/T14 move | |
| T19 ddphotos | **no change** | The export is pixel lane |

## 3. Behaviour differences that change crustyimg's output

Corpus, 52 files that at least one side accepts, each run through strip and clean (104 rows):

- 13 real camera JPEGs and 1 PNG from a local folder: three Nikon (two `DSC_`, one Coolpix),
  Sony, Fuji, Leica, iPhone, and four from a phone. They are not checked in (private photos); file
  names appear only in this note;
- crustyimg's own `tests/fixtures`;
- 22 crafted edge cases from `make_corpus.sh`.

Every output pair was also decoded: **pixels were identical in every row that decoded** (measured).

### 3.1 `strip` (T1): 42 identical, 10 differ (measured)

| Case | Legacy (img-parts) | exif-core `Everything` | Who is right |
|---|---|---|---|
| Multi-Picture images after EOI (Nikon ×3, iPhone, Leica) | Removes the MPF index (APP2), **keeps the images**: 0.29–1.0 MB of unreachable bytes; the Nikons' carry Exif | Removes index and images | exif-core. See §5.2 |
| Trailer after EOI (Leica 313 B; crafted 17 B) | Keeps | Removes | exif-core (the contract is "remove all") |
| JFIF APP0 **with a thumbnail** | Keeps (all APP0 kept) | Removes the whole APP0 | exif-core by contract. Decoders do not need JFIF. This drops the "APP0/JFIF is kept" sentence from `strip_all`'s doc |
| Non-JFIF APP0 (`JFXX`) | Keeps | Removes (`OtherSegment`) | exif-core |
| Adobe APP14 shorter than 12 bytes | Removes (SPEC-156: decoders ignore or refuse it) | **Keeps** (benign if it starts `Adobe\0`) | crustyimg: a strip should not keep a segment that makes zune-jpeg refuse the file. Measured: `image` cannot decode the crafted input or exif-core's output |
| Adobe APP14 whose version high byte is not `0x00` | Keeps (checks `Adobe` only) | **Removes** (needs `Adobe\0`, so it is an unrecognised APPn) | crustyimg. Removing it changes colours on CMYK/YCCK files: the SPEC-156 regression. Measured by the failing test `strip_all_keeps_an_adobe_app14_whatever_its_version_byte` (§4.3) |
| PNG `dSIG` | Keeps | Removes | exif-core by contract |
| ICC (JPEG APP2, PNG `iCCP`) | Removes | Removes | same |
| PNG `tEXt`/`zTXt`/`iTXt`/`tIME`/`caBX`/`eXIf`, after-IDAT text, trailer after IEND | Removes | Removes | same (identical bytes) |
| PNG `sRGB`/`gAMA`/`pHYs` | Keeps | Keeps | same |

### 3.2 `clean --gps` (T2): 29 identical, 23 differ (measured, policy `Gps`; `Gps + Jumbf` differs only on the C2PA files, §3.3)

| Case | Legacy | exif-core | Who is right |
|---|---|---|---|
| File **with no GPS IFD** (13 of the 23) | Re-serialises the whole TIFF block anyway. 5 keep their length with different bytes; the rest shrink | Returns the input byte-for-byte | exif-core |
| EXIF whose IFD0 is walkable but holds one ASCII entry with an out-of-bounds value offset, and no GPS pointer | `Err(Exif)`, exit 1 (`tiff::parse` checks value offsets) | `Ok`, input unchanged: there is no GPS to remove | exif-core is right for a GPS clean. Measured by `malformed_exif_errors_not_panics` case 3 (§4.3). *Corrected 2026-12-08:* this row first said "IFD0 offset out of range". diamond-exif reports that case refuses with `Uneditable { reason: BlockNotClean }`. Its walk does not check value offsets, which diamond-exif has opened as a question |
| An APP11 starting `jumb` without the JPEG `JP` + En + Z packaging header | Dropped (`has_manifest` counts any APP11) | Kept as an unrecognised APPn. A properly packaged APP11 is `Jumbf` and `Gps + Jumbf` removes it (the real signed files in §3.3 agree) | A fixture difference: crustyimg's `FAKE_JUMBF` (`src/metadata/mod.rs:1819`) is not packaged. "Drop any APP11 after an edit" is crustyimg's product rule to enforce itself. Measured by `clean_gps_drops_a_present_manifest_when_it_actually_rewrites` |
| File with GPS | Rewrites and shrinks the APP1 | Deletes the pointer entry and zeroes the GPS IFD **in place**. Same length; nothing moves | exif-core: see the next two rows |
| Nikon MakerNote PreviewImage (3/3 Nikons: 95,614 / 85,285 / 69,993 B) | **Destroyed.** ExifTool: `PreviewImage is not a valid JPEG image`; extracted size 0 | Intact, byte-for-byte the input's | exif-core |
| Leica MakerNote (L1024678) | **Loses `[Leica] FocalLength`** (9 → 8 tags) | 9 tags | exif-core |
| C2PA manifest (`signed_gps.jpg`, `signed.png`) | Drops it, because the edit invalidates it | `Gps` alone **keeps** an invalidated manifest. `Custom(Gps + Jumbf)` drops it (measured) | crustyimg's rule. Use `Gps + Jumbf` |
| Output length | Shorter | Same as input | Neutral: the zeroed GPS bytes stay in the file |

No row in the corpus had one side succeed and the other refuse (0 of 104). exif-core refuses with
`Uneditable` when it cannot edit in place. The corpus never triggered that, so the refusal rate on
odd files is **unmeasured**.

### 3.3 The C2PA case (measured)

`tests/zz_custom.rs` (in the probe folder), `Custom(Gps + Jumbf)`:
`signed_gps.jpg` 204,611 → 97,715 B and `signed.png` 73,370 → 489 B, `has_manifest` false after
both. Legacy gives 97,589 and 363. The 126-byte gap is the GPS IFD, zeroed but not removed.

## 4. Measurements

### 4.1 Dependency tree and `cargo deny` (measured)

`cargo tree -e normal --prefix none | sort -u`, native and `--target wasm32-unknown-unknown`:

| Variant | Native crates | wasm32 crates | Added | Removed |
|---|---|---|---|---|
| base (`6d444fa9`) | 199 | 135 | | |
| V1: add exif-core, keep everything | 200 | 136 | exif-core | — |
| V2: replace all (drop kamadak-exif + img-parts) | 197 | 133 | exif-core | img-parts, kamadak-exif, mutate_once |
| V3: drop img-parts only | 199 | — | exif-core | img-parts |

V2 removes only two crates beyond the pair itself, so the tree saving is small. `bytes`,
`crc32fast` and `miniz_oxide` stay, because `image`/`png` use them.

`cargo deny check advisories bans sources licenses`: **identical for all three manifests** (bans ok,
licenses ok, sources ok). `advisories FAILED` in all three on the same two advisories,
**RUSTSEC-2026-0649 and RUSTSEC-2026-0650**. Both are in `serde_json`, which arrives only through the
dev-deps `criterion` and `wasm-bindgen-test`. ⚠ **`just deny` is red on `main` today**, which has
nothing to do with this question. exif-core adds no licence or ban finding: zero deps, MIT OR
Apache-2.0.

### 4.2 wasm size (measured, `just wasm-build` / `wasm-build-slim`, LTO fat, no wasm-opt)

| Variant | Full raw | Full brotli | Slim raw | Slim brotli |
|---|---|---|---|---|
| base | 6,152,592 | 1,315,241 | 4,173,568 | 837,346 |
| strip + clean on exif-core (no wasm reach) | 6,152,879 (+287) | 1,316,708 (+1,467) | 4,173,855 (+287) | 837,077 (−269) |
| `auto-orient` reads orientation through exif-core (wasm reach, `orientation-read.patch`) | 6,159,141 (+6,549) | 1,318,044 (+2,803) | 4,180,125 (+6,557) | 838,634 (+1,288) |

Bytes. The strip/clean swap is unreachable from `src/wasm.rs`, so LTO drops it. The +287 raw is
the same in both builds. The brotli moves (+1,467 / −269) are compression noise around a near-equal
input. The only realistic way exif-core enters the browser is a T13/T14 read: about **6.5 KB raw,
1.3–2.8 KB brotli**, which is 0.1–0.2% of the shipped artifact. That is the cost to weigh against
§5.3, not a reason to avoid exif-core.

### 4.3 Tests whose expectation changes (measured)

`cargo test --no-fail-fast` on the swap (`strip-clean-swap.patch`: strip = `Everything`, clean =
`Gps`): **1,459 passed, 6 failed, 6 ignored.** With clean = `Gps + Jumbf` (the recommended
policy), the metadata targets (`--lib`, `--test metadata`, `--test c2pa_manifest`) give **5
failed**. All 5 pass on the unmodified base: `metadata::tests` 50/50 on `6d444fa9`. Every other
test in the suite is unchanged, including the 20 in `tests/metadata.rs` and the 6 in
`tests/c2pa_manifest.rs`.

| Test (`src/metadata/mod.rs`) | Why it fails | Kind |
|---|---|---|
| `strip_all_keeps_an_adobe_app14_whatever_its_version_byte` (:849) | exif-core removes `Adobe\x01…` (§3.1) | **real regression**: colours change on CMYK/YCCK |
| `strip_all_removes_an_adobe_app14_too_short_to_hold_the_transform` (:880) | exif-core keeps a short `Adobe\0` APP14 | real difference (SPEC-156) |
| `malformed_exif_errors_not_panics` (:1620) | `clean_gps` on a block with a bad value offset and no GPS returns `Ok` instead of `Err(Exif)` | re-expect: no GPS to remove (§3.2, corrected) |
| `clean_gps_drops_a_present_manifest_when_it_actually_rewrites` (:1932) | Its fake APP11 lacks JPEG JUMBF packaging, so exif-core keeps it | fixture difference; crustyimg enforces its own APP11 rule (§3.2) |
| `meta_verbs_are_byte_identical_on_unsigned_input` (:1984) | Its expected bytes are computed with the legacy `tiff::serialize` path | re-expect |

With plain `Gps`, `tests/c2pa_manifest.rs::meta_clean_drops_a_manifest_rather_than_invalidating_it`
also fails. That is the reason for `Gps + Jumbf`.

No test asserts that the MPF images, trailers or JFIF thumbnails are kept, so those changes are
invisible to the suite. That gap is itself a finding: §5.2 shipped because no test covers it.

## 5. Bugs in shipped crustyimg found by this probe

### 5.1 `clean --gps` and `set` destroy MakerNote data (measured)

ExifTool 13.55, input versus output:

| File | PreviewImage in → `clean --gps` → `set --artist` | MakerNote tags in → clean → set |
|---|---|---|
| Nikon DSC_2011 | 95,614 → **0** → **0** | 115 → 115 → 115 |
| Nikon DSC_9952 | 85,285 → **0** (set not run) | 115 → 115 |
| Nikon Coolpix DSCN3478 | 69,993 → **0** → **0** | 71 → 71 → 71 |
| Leica L1024678 | 391,719 → 391,719 → 391,719 | 9 → **8** → **8** |
| Fuji, iPhone, Sony | unchanged | unchanged |

None of the four damaged files had a GPS position. The Nikons carry a GPS IFD without coordinates,
and the Leica has no GPS IFD. `clean --gps` rewrote them anyway.

**Cause (inferred from code, not driven).** `tiff::serialize` (`src/metadata/tiff.rs:394`)
re-lays out every IFD. It writes only the values that entries reference. Nikon's preview sits in
the APP1 outside any entry the walk models, and Leica's MakerNote uses offsets that a relocation
breaks. Since SPEC-093/DEC-076 the writer keeps byte order, but it still moves data.

### 5.2 `strip` leaves Multi-Picture images behind (measured)

`strip_all` removes APP1..APP15 **including the MPF index (APP2)**, and img-parts carries every byte
after EOI. The secondary images stay as unreachable data with no index:

| File | Embedded images left | Bytes left | Their own Exif |
|---|---|---|---|
| Nikon DSC_2011 | 640×424, 1620×1080 | 1,011,071 | yes (2 APP1s) |
| Nikon DSC_9952 | 2 | 817,244 | yes |
| Coolpix DSCN3478 | 2 | 457,402 | yes |
| iPhone IMG_3855 | 532×532, 1396×1396 | 292,317 | no |
| Leica L1024678 | 1 + 313 B trailer | 392,686 | no |

In this corpus the leftover Exif blocks hold only `ExifImageWidth`/`ExifImageHeight`. There was **no
GPS or serial in them**, so this is bloat and leftover image content, not a measured location leak.
A camera that writes GPS into its MPF previews would leak through `strip`. That is inferred and not
seen here. The iPhone's two images are most likely a depth map and a gain map, which are scene
content. That reading is inferred from the sizes.

### 5.3 optimize may ship a WebP/TIFF source with its metadata (inferred, not driven)

`pipeline_altered_source` (`src/cli/optimize.rs:953`) lets the source ship unchanged when it has no
EXIF or ICC. It learns that from T13, which reads only JPEG and PNG (`src/image/mod.rs:521`). A
WebP or TIFF with GPS, where no candidate beats the source, would ship with its GPS. Tried on
`tests/fixtures/lint/gps_16x16.webp`: a re-encode won, so the output had no GPS. **Not
reproduced**. Needs a fixture where the source wins.

## 6. Can `exif_block` lift `meta copy`'s JPEG-only limit (DEC-030)?

**The limit no longer has its stated cause, and `exif_block` is not what removes it.**

- DEC-030's reason was `little_exif` writing PNG EXIF as `zTXt` while img-parts used `eXIf`.
  DEC-046 removed `little_exif`. Today both `set` and `clean` write PNG EXIF through img-parts'
  native `eXIf`. img-parts 0.4.0 implements `ImageEXIF` + `ImageICC` for `Png`
  (`png/image.rs:125`, `:159`) **and for `WebP`** (`webp/mod.rs:222`, `:253`). PNG and WebP
  `meta copy` need no new dependency, only a spec. This is inferred from the trait impls, not
  driven.
- `exif_block` builds the **Exif, GPS and Interop IFDs only**. IFD0 is never in the block, and
  MakerNote is left out. To put a source's EXIF into a **TIFF** output, crustyimg would still write
  IFD0 itself: Make, Model, Orientation, Artist, Copyright, plus the two pointers. It would then
  splice IFD0 and the block into the `image`-written TIFF. The in-house writer can write IFD0, so
  TIFF `copy` becomes possible with `exif_block` + `tiff.rs`.
- What `exif_block` does add to `copy`: a policy while copying (`copy --strip-gps` in one pass), and
  byte-order conversion. MakerNote is **left out**, so a copy would lose MakerNotes, which
  `copy` keeps today. ICC is not in the block either. For PNG it needs `iCCP` zlib framing; for WebP
  it needs `ICCP` + `VP8X` flags (img-parts does both).

Recommendation for DEC-030: amend its rationale now (the blocker is gone). Widen to PNG and WebP on
img-parts when someone wants it. Consider `exif_block` only for TIFF outputs.

## 7. Recommendation and migration order

**Option 2, narrowed, at diamond-exif M1.** Move strip and clean to exif-core. Keep kamadak-exif
for reads. Keep img-parts + `tiff.rs` for `set`/`copy`, and **fix §5.1 in `tiff.rs` now,
independently**.

Why not the others:

- **Replace all.** Not possible: no `set`, and no tag names or values for `info --exif`. The prize is
  also small: −2 crates net (§4.1).
- **Adopt only for new formats.** Two engines for one verb. `meta strip a.jpg` and `meta strip
  a.webp` would follow different rules (JFIF thumbnail, trailers, MPF), and the JPEG path keeps
  §5.2.
- **Not now.** Defensible while the API is alpha. But §5.2 is fixed by adoption and costs more to
  re-derive in-house: a correct MPF strip needs the MPF parser exif-core already has. So the
  recommendation is to **schedule** it at M1, not to drop it.

Migration order, one spec each, each behind its own parity tests:

1. **Fix §5.1 in `tiff.rs`** (no exif-core). Make `set` edit in place: append the new ASCII values
   at the end of the TIFF block and patch IFD0's table, never moving existing data. Proof: the §5.1
   table re-run is all "in = out" for PreviewImage and MakerNote counts, plus a fixture with a
   MakerNote whose offsets are absolute.
2. **`clean --gps` → `exif_core::strip(Custom(Gps + Jumbf))`**, gated to JPEG + PNG as today.
   Parity proofs: (a) the 29 identical rows stay identical; (b) a no-GPS file comes back
   byte-identical (new assertion); (c) GPS gone per ExifTool and kamadak-exif; (d) PreviewImage and
   MakerNote counts unchanged (§5.1 table); (e) the C2PA warn path still fires (`src/cli/ops.rs:853`);
   (f) every tests/metadata.rs `clean` test, re-expected where §4.3 says so.
3. **`strip` → `exif_core::strip(Everything)` plus a crustyimg guard for SPEC-156.** Before calling
   exif-core, refuse or patch for the two APP14 cases in §3.1, or get diamond-exif to adopt
   SPEC-156's rule (§9, item 2). Parity proofs: every SPEC-156 APP14 test unchanged
   (`src/metadata/mod.rs:787-880`); MPF images and trailers gone (new test, on a fixture with an
   MPF index and two embedded JPEGs); pixels identical (`assert_same_render`, existing); the PNG rows
   that are identical today stay identical.
4. **Widen strip/clean to WebP and TIFF.** Change `sniff` (`src/metadata/mod.rs:67`), `meta_fix`
   (`src/lint/mod.rs:390`) and the refusal tests. Proofs: ExifTool reads no category the policy
   removes on WebP/TIFF fixtures (`tests/fixtures/lint/gps_16x16.{webp,tif}`); decode-identical
   pixels.
5. **`has_manifest` → audit `Jumbf`** (gains WebP). Optional.
6. **Later, only if needed:** T13's bundle for WebP/TIFF (§5.3), measured against the §4.2 wasm
   cost first.

Do not move T8 (`info --exif`), T9/T10 (lint) or T14 (orientation).

## 8. Draft DEC (not added to `decisions/`)

```markdown
# DEC-1NN: `meta strip` and `meta clean --gps` use exif-core; reads and `set` stay

insight:
  confidence: 0.75
  affected_scope: ["src/metadata/**", "Cargo.toml", "src/lint/mod.rs"]

## Decision
`meta strip` calls `exif_core::strip(data, StripPolicy::Everything)` and `meta clean --gps` calls
`exif_core::strip(data, StripPolicy::Custom(Gps + Jumbf))`. kamadak-exif stays the reader for
`info --exif` and lint (DEC-013). img-parts and the in-house TIFF writer stay for `set` and `copy`
(DEC-046). exif-core is declared `exif-core = "=X.Y.Z"` with an exact pin: an exception to DEC-079,
because a pre-1.0 alpha may break its API in any release. The exception ends when exif-core
publishes a non-pre-release `0.N.0` with a semver promise (planned for M1); it then becomes the
caret requirement `"0.N"`.

## Context
- The current strip leaves Multi-Picture images after EOI (0.29–1.0 MB on 5 of 13 camera JPEGs).
- exif-core edits GPS in place and keeps MakerNote data byte-for-byte.
- exif-core self-checks every output and adds WebP/TIFF.
- Cost: one zero-dependency crate. `cargo deny` is unchanged. wasm size: +287 B raw, because
  strip/clean are unreachable from `src/wasm.rs`.

## Alternatives
- Replace everything: blocked (no `set`, no tag display).
- New formats only: two rule sets for one verb.
- In-house MPF strip: duplicates exif-core's MPF parser.

## Consequences
- Output changes:
  - JFIF APP0 with a thumbnail and non-JFIF APP0 are removed;
  - trailers and MPF images are removed;
  - `clean --gps` keeps the file length (the GPS IFD is zeroed in place).
- SPEC-156's APP14 rule is enforced by crustyimg before the call, until exif-core matches it.
- The amended `strip_all` doc no longer promises APP0 is kept.
- A new refusal: `StripError::Uneditable`/`Unstrippable` map to `MetadataError::Container` (exit
  1) where legacy succeeded. diamond-exif reports 13/13 for `Gps` on its camera corpus, and
  `Everything` cannot raise `Uneditable`.

## Validation
Right if: the differential probe (docs/probes/exif-core-differential/) shows no row where
legacy succeeds and exif-core refuses on the camera corpus; the SPEC-156 tests pass unchanged; the
MakerNote table is all in = out.
Revisit if: exif-core's API changes at M1, or a refusal shows up on real files.
```

## 9. What crustyimg needs from diamond-exif

Ordered by what blocks the recommendation:

1. **A stable release** (M1), so the exact pin can become a caret range under DEC-079.
2. **SPEC-156's APP14 rule.** Treat APP14 as Adobe's colour transform when the payload starts with
   `Adobe` and is ≥ 12 bytes, **whatever the version byte**. Today exif-core requires `Adobe\0` and
   keeps short ones. crustyimg removes short ones and keeps any version (`src/metadata/mod.rs:166`).
   An `Adobe` APP14 with version ≥ 0x100 is removed by exif-core's `Everything`, which changes
   CMYK/YCCK colours. Measured: `strip_all_keeps_an_adobe_app14_whatever_its_version_byte` fails.
3. **Tag-level `set` for IFD0 ASCII tags** (Artist, Copyright, ImageDescription), with the same
   in-place discipline as the strip. Append and patch, never move, and keep MakerNote data. Also
   **create a minimal EXIF block** when the file has none (crustyimg's `tiff::minimal`, DEC-029 edge
   case). This would let crustyimg drop `tiff.rs` and img-parts' EXIF path.
4. **A container-level "put this EXIF/ICC" writer** for JPEG APP1/APP2, PNG `eXIf`/`iCCP` and WebP
   `EXIF`/`ICCP` + `VP8X`. This replaces img-parts for `copy` and `set`, and with item 3 removes
   img-parts entirely.
5. **IFD0 in `exif_block`, or a companion IFD0 builder under the same policy** (the open question
   `exif-block-ifd0-identity-tags`), so a TIFF output can carry a source's EXIF without crustyimg
   writing IFD0.
6. **A "location" predicate distinct from `Category::Gps`**: lat/long, dest lat/long, area
   information. crustyimg's lint deliberately ignores GPS blocks that name no place
   (`src/lint/mod.rs:465-470`).
7. **Tag names and display values** (a name table, plus rational/enum/unit formatting). This is
   what `info --exif` needs before kamadak-exif can go. A smaller ask is just the name table.
8. **An option to keep JFIF APP0 with its thumbnail under `Everything`**, or confirm that
   removing it is intended. crustyimg has always kept APP0.
9. **A way to tell "nothing to remove" from "edited"** without comparing bytes, so `clean --gps` can
   report no-op files. `Stripped::removals().is_empty() && entries().is_empty()` may already do
   this. Needs confirming.
10. **Refusal-rate data on real camera files** for `Uneditable`. crustyimg would turn each into an
    exit 1 where it succeeds today.
11. **A ruling on an APP11 / `caBX` that is not a parseable JUMBF box.** crustyimg drops any APP11
    once it has rewritten the file, since a manifest it cannot read is still invalidated. exif-core
    keeps one under `Gps + Jumbf`. A `Jumbf`-by-marker option would let crustyimg keep its rule.
12. ~~**Clean on unwalkable EXIF.**~~ Withdrawn 2026-12-08: the premise was wrong (§3.2, corrected).
    An unwalkable IFD0 refuses with `Uneditable`. The remaining gap, unchecked value offsets, is
    diamond-exif's open question.
13. **HEIC/AVIF** read/strip: lowest priority. crustyimg's metadata lane does not take them either.

### 9.1 diamond-exif's response (2026-12-08, checked on diamond-exif `main` 149a862)

diamond-exif ruled on all 13 asks. The ones that change this note:

| Ask | Ruling | Effect on crustyimg's plan |
|---|---|---|
| 1 stable release | Leaning to a non-pre-release `0.N.0` at M1, with minor = breaking | Enough. DEC-079 asks for a caret requirement, and `"0.N"` is one Cargo honours. The draft DEC's exact-pin exception becomes "exact pin until `0.N.0`, then caret" |
| 2 APP14 | Accepted as an exif-core bug; fix proposed (STAGE-018) | Keep the crustyimg guard until a release carries the fix, then delete it |
| 3, 4 set + insertion | Planned for M1 (STAGE-019): IFD0 ASCII set by append-and-patch, minimal block, Exif/ICC insertion for JPEG/PNG/WebP | Migration step 1 (fix `tiff.rs` in place) still ships first: it is a bug in 0.8.2 today. Retiring `tiff.rs` becomes a later step |
| 5 IFD0 in `exif_block` | Not planned; offered a read-only, policy-filtered IFD0 entry list | Not needed today: no crustyimg verb writes EXIF into a TIFF output (§6) |
| 8 JFIF APP0 | Intended: JFIF without a thumbnail is kept; with one, the whole APP0 goes | Accepted. No crustyimg code reads JFIF density (`grep -i 'density\|jfif\|dpi' src` hits only the strip keep-rule and one test, `src/metadata/mod.rs:780`, whose fixture has no thumbnail and passes on the swap) |
| 9 no-op detection | `removals().is_empty() && patches().is_empty()` today; a named method planned | Use it for a "nothing to remove" report |
| 10 refusal rate | 13/13 for `Gps` on diamond-exif's own camera corpus; `Everything` cannot raise `Uneditable` | Removes the main unmeasured risk in the draft DEC |
| 11 non-JUMBF APP11 | exif-core keeps its rule | crustyimg drops any APP11/`caBX` itself after a rewrite, as it does today |
| 6, 7, 13 | After M1; HEIC read at M1e, strip at M2 | Reads stay on kamadak-exif, as planned |

The migration order in §7 is unchanged.

## Appendix: how to re-run

```bash
# scratch worktree at the commit under test, then:
git apply docs/probes/exif-core-differential/strip-clean-swap.patch
cp docs/probes/exif-core-differential/zz_exifcore_diff.rs docs/probes/exif-core-differential/zz_custom.rs tests/
sh docs/probes/exif-core-differential/make_corpus.sh "$PWD" /tmp/exif-corpus
CORPUS=/tmp/exif-corpus:tests/fixtures:<camera dir> OUT=/tmp/exif-out \
  cargo test --release --test zz_exifcore_diff -- --nocapture | grep ^ROW
cargo test --no-fail-fast        # the §4.3 count
```

For wasm, apply `orientation-read.patch` in a second worktree and run `just wasm-build` and `just
wasm-build-slim`, each with its own `CARGO_TARGET_DIR`.
