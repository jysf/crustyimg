# exif-core differential probe

Evidence for [`docs/research/exif-core-metadata-stack-assessment-2026-12.md`](../../research/exif-core-metadata-stack-assessment-2026-12.md).
None of this is built by the crate. Apply it in a throwaway worktree only.

| File | What it is |
|---|---|
| `strip-clean-swap.patch` | Adds `exif-core = "=0.2.0-alpha.2"`. Renames the current `strip_all`/`clean_gps` to `*_legacy` and adds exif-core versions behind the same JPEG/PNG gate (strip = `Everything`, clean = `Gps + Jumbf`) |
| `orientation-read.patch` | Separate variant: `auto-orient` reads the tag through exif-core, so the wasm build reaches it. Used only for the wasm size row |
| `zz_exifcore_diff.rs` | Integration test. With `CORPUS=dir1:dir2` it prints one `ROW` per file and op (legacy vs exif-core, segment-level diff, pixel check). With `OUT=dir` it writes both outputs for ExifTool |
| `zz_custom.rs` | The `Gps + Jumbf` check on the two C2PA fixtures |
| `make_corpus.sh` | Builds the 22-file crafted corpus (needs python3 + exiftool) |

The camera corpus (13 JPEGs, 1 PNG) is private and not checked in.
