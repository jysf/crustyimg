# crustyimg — CLI reference

The complete command reference. For a quick tour of the handy examples, see the
[README Usage section](../README.md#usage); for the design contract (stdin/stdout rules,
per-command guarantees), see [`docs/api-contract.md`](api-contract.md).

```
crustyimg [GLOBAL OPTIONS] <COMMAND> [INPUT...] [OPTIONS]
```

## Conventions

- **Inputs are positional.** Most commands accept a single file, a **glob**
  (`'*.jpg'` — quote it to let crustyimg expand it, incl. recursive `**`), a
  **directory**, or `-` (stdin).
- **Multiple inputs require `--out-dir`.** Writing many results to one `-o` file is a
  usage error (exit 2). Output names follow `--name-template` (default keeps the stem +
  the target extension).
- **Per-command fan-out is sequential;** `apply --recipe` is the parallel path (`-j N`).
- **Pipes stay clean:** with `-o -` (stdout) all diagnostics go to stderr.
- **Metadata is dropped on pixel-lane encodes,** GPS included. `--keep-gps` is refused (exit `2`); to keep metadata, run `crustyimg meta copy --from <in> --to <out> -y` after the encode (JPEG only).
- **SVG text always draws in the bundled Go font.** crustyimg never reads the fonts installed on
  your system, so `<text>` in any `font-family` (`sans-serif`, `Arial`, a family you do not
  have) draws in Go. Bold and italic draw upright in Go Regular, and characters Go does not
  contain (CJK, emoji) do not draw correctly.

## Global options

Available on every command (before or after the subcommand):

| Option | Short | Description |
|---|---|---|
| `--output <PATH>` | `-o` | Output file for single-input commands. `-` = stdout. Refused by `build` (exit `2`). |
| `--out-dir <DIR>` | | Output directory for multi-input / batch commands (created if missing). Refused by `build` (exit `2`). |
| `--name-template <T>` | | Output name template, e.g. `{stem}_web.{ext}` (`{stem}`, `{ext}`). Refused by `build` (exit `2`). |
| `--format <FMT>` | | Force the output format (else inferred from the output name's extension — `-o`, or the `--name-template` — or kept). Refused by `build` (exit `2`). |
| `--quality <0-100>` | `-q` | Encoder quality where the format supports it (e.g. JPEG). |
| `--jobs <N>` | `-j` | Parallel workers for `apply` batch (default = CPU count). |
| `--yes` | `-y` | Assume "yes" to overwrite prompts (non-interactive). |
| `--quiet` | `-Q` | Suppress non-error output — except the truncated-JPEG warning, which is unconditional so a silent-corruption path can never be fully suppressed. Also silences `-v`. |
| `--verbose` | `-v` | Show warnings from the SVG renderer and codecs on stderr; `-vv` adds debug detail. Silent by default; `-Q` wins. |
| `--keep-gps` | | Refused (exit `2`): pixel-lane encodes drop all metadata. Use `meta copy` after the encode (JPEG only). Hidden from `--help`. |
| `--check` / `--strict` / `--no-cache` / `--watch` | | `build` only (see Project builds); refused with exit `2` on every other command, and `--strict` is refused without `--check`. |
| `--version` / `--help` | `-V` / `-h` | Standard. |

## Exit codes

| Code | Meaning |
|---|---|
| `0` | Success. |
| `1` | Runtime error (decode/encode/op failed; input exceeds a resource limit). |
| `2` | Usage error (bad args) — clap's standard code; also a `build` refused before it writes (a malformed manifest, or outputs that collide, replace a file the build reads, or resolve outside the tree). |
| `3` | Input not found or unreadable, or a folder or glob with no images, or a folder where one image file is expected. |
| `4` | Unsupported format / codec not built (AVIF output or SVG input on a `--no-default-features` lean build; a `.heic` input without `--features heic`), or a recipe step writes alpha the output format can't store (a `pad` with a `transparent` fill into JPEG). |
| `5` | Output write refused or failed (exists without `--yes`; path traversal; symlinked destination; a read-only destination; a directory that can't take a new file; the write itself failed, in which case the existing file is left as it was). |
| `6` | Partial batch failure (some inputs failed; summary on stderr; others still wrote). |
| `7` | A check/gate was not satisfied (e.g. `diff --fail-under` scored below the threshold). |

**Replacing a file.** crustyimg writes each output to a new file beside the destination and
renames it over the old one only when every byte is written, so a failed write keeps the old file.
With `-y` the result is a new file at that name: it keeps the old file's permissions, but not its
owner, ACLs, extended attributes (Finder tags on macOS) or hard links. The directory must allow
new files: in a read-only directory `-y` exits `5` (`6` for a batch, after the other inputs are
written). A process that is killed mid-write can leave a `.<name>.crustyimg-<…>.tmp` file beside the
destination; it is safe to delete.

---

## View & inspect

### `view <INPUT> [--width N] [--height N]`
Display an image directly in the terminal (via `viuer`). `--width`/`--height` bound the
render size. Requires a TTY; on the lean (`--no-default-features`) build, `view` is
omitted.
```sh
crustyimg view photo.jpg
crustyimg view photo.jpg --width 80
```

### `info <INPUT> [--exif] [--json]`
Print dimensions, format, byte size on disk, color type, bit depth, alpha, and EXIF/ICC
presence. `--exif` dumps EXIF tags; `--json` emits machine-readable JSON to stdout.
```sh
crustyimg info photo.jpg
crustyimg info photo.jpg --exif
crustyimg info photo.jpg --json
```

### `diff <A> <B> [--fail-under N] [--json]`
Compute an SSIMULACRA2 perceptual similarity score of `B` vs `A` (higher = more similar).
`--fail-under N` turns it into a CI visual-regression gate: a score below `N` exits `7`
(distinct from a runtime error). `--json` emits a machine-readable result.
```sh
crustyimg diff original.jpg compressed.jpg
crustyimg diff original.jpg compressed.jpg --fail-under 70
```

---

## Resize & thumbnail

### `resize <INPUT...> <MODE>`
Resize with a SIMD backend. Bakes EXIF orientation first, so the mode bounds the
visually-correct dimensions. Exactly one **mode** is required:

| Mode | Meaning |
|---|---|
| `--max <N>` | Bound the long edge to `N` px. **Never upscales.** |
| `--fit <WxH>` | Fit inside `W×H`, keeping aspect. **Never upscales.** |
| `--exact <WxH>` | Resize to exactly `W×H` (ignores aspect). |
| `--percent <P>` | Scale to `P` percent. |
| `--fill <WxH>` | Scale to cover `W×H` then **crop** to exactly `W×H`. Output is always exactly `W×H`. |
| `--cover <WxH>` | Scale until the box is covered — `s = max(W/w, H/h)`. **No crop**, so one dimension usually exceeds the box. May upscale. |

```sh
crustyimg resize photo.jpg --max 1200 -o out.jpg
crustyimg resize photo.jpg --fill 800x800 -o square.jpg   # exactly 800x800
crustyimg resize photo.jpg --cover 800x800 -o covered.jpg  # covers the box, no crop
crustyimg resize *.jpg --max 800 --out-dir web/
```

### `thumbnail <INPUT...> [--size N] [--square]`
Convenience resize to a small bounded size. Bakes EXIF orientation first. `--square`
crops to a centered square.
```sh
crustyimg thumbnail photo.jpg --size 200 --square -o thumb.jpg
crustyimg thumbnail *.png --size 150 --out-dir thumbs/
```

---

## Web optimize & convert

### `web <INPUT...> [--max N]`  *(the flagship)*
Make an image web-ready in one step: bake orientation + strip metadata, **downscale**
the long edge to a web-friendly default (≤ 2048 px, never upscaling), pick the smallest
modern format that beats the **downscaled** image (AVIF for photos, lossless WebP/PNG for
graphics), and **report its SSIMULACRA2 score** — qualified (`"(8-bit comparison; source
was N-bit)"`, and an additive `ssim_source_depth` in `--json`) when the winning format
cannot hold the source's real bit depth, since the score itself is computed at 8-bit and
would otherwise read a false-perfect match. Size-insensitive: a 24 MP photo finishes
as fast as a small one because it downscales first. The downscale to a dimension bound is
the contract, so an already-small source **above** that bound can come back **larger than
the original** — that is reported honestly (`N% larger`, and a `larger_than_source` flag in
`--json`), not hidden. For a never-bigger guarantee that keeps dimensions,
use **`optimize`**. Equivalent to `apply --recipe web`. `--max` overrides the downscale
bound; `-o`/`--format`, or a `--name-template` extension, pin the output format (bypassing the auto-decision).
```sh
crustyimg web photo.jpg -o out.avif
crustyimg web photo.jpg --max 1200 -o out.avif
crustyimg web *.jpg --out-dir web/
```

### `optimize <INPUT...> [--max N] [--verify] [--target T | --ssim S | --max-size SIZE]`
The keep-dimensions byte-primitive: auto-orient + strip metadata + a **fast
fixed-quality** re-encode that picks the smallest modern format beating the source and
**never ships a same-format file larger than the source** — the guarantee holds whether `optimize` picks the format itself or `-o`/`--format` pins one (when a re-encode would
not beat the source, the source's own image data is kept instead, with any metadata removed, and stderr says so).
Dimensions are preserved by default (`--max` optionally bounds the long edge). The default
is lean and **score-free**; opt into the perceptual searches or a proof-of-quality readout
as needed:

| Option | Meaning |
|---|---|
| *(none)* | Fast fixed-quality decision, keep dims, never bigger. |
| `--verify` | Also compute + report the winner's SSIMULACRA2 for this run (human + JSON). |
| `--target <visually-lossless\|high\|medium>` | Opt into a perceptual search at a preset target. |
| `--ssim <0-100>` | Opt into a perceptual search at a specific SSIMULACRA2 score. |
| `--max-size <SIZE>` | Fit under a byte budget (e.g. `200KB`); lowers quality, then dimensions. |

It is never bigger, except when the source can't be kept. The source can't be kept when baking the orientation, or
a step you asked for, changed the picture; when it carries metadata crustyimg can't remove from that format (AVIF,
TIFF, BMP), or can't be checked for any, in which case the clean re-encode ships even if it is larger, with a note
giving the difference (`--json` adds `source_not_kept`); and when it is
an SVG,
HEIC, or RAW input, where `source_format`/`--json`'s `source_format` name a raster stand-in
for a container `optimize` did not itself produce (SVG is XML text; HEIC is an
ISOBMFF/HEIF container; a RAW file's `source_format` names its *embedded preview's*
format, not the whole camera-RAW container on disk) — there is no sink for any of those as
an "output", so the source can never legitimately pass through unchanged. Either way the
smallest correct re-encode ships instead, reported honestly rather than hidden.
`source_format` in `--json`/`--explain` reports the real container in these three cases
(`"svg"`/`"heic"`/`"raw"`), not the raster stand-in.

`-o`/`--format` pick the output format. `--profile preserve` is the one deliberate
exception to the guarantee above: it keeps the source format **and** reproduces today's
format-preserving `optimize` exactly, byte-for-byte — the engine-off regression anchor — so
it can still grow on an already-tight source. For downscale-and-modernize, reach for
**`web`** instead.
```sh
crustyimg optimize photo.jpg -o out.avif
crustyimg optimize photo.jpg --verify -o out.avif
crustyimg optimize photo.jpg --target high -o out.jpg
crustyimg optimize photo.jpg --max-size 200KB -o out.jpg
```

### `convert <INPUT...> --format FMT [--max-size SIZE]`
Re-encode to another format. Bakes EXIF orientation first (a no-op for the
overwhelming majority of inputs — orientation 1 or no EXIF); no other pixel
transform runs. `--format` is required
(`png`/`jpeg`/`gif`/`bmp`/`tiff`/`ico`/`webp`/`avif`; `avif` ships by default —
a `--no-default-features` (lean) build needs `--features avif` to get it back).
`--max-size` fits a byte budget (JPEG target).
```sh
crustyimg convert photo.png --format webp -o out.webp
crustyimg convert *.png --format webp --out-dir out/
```

### `responsive <INPUT> --widths W1,W2,… [--formats F1,F2,…] [--no-snippet]`
Generate a width × format responsive set into `--out-dir` (never upscaling) and print a
paste-ready `<picture>`/srcset snippet to stdout. Bakes EXIF orientation first, so
requested widths are compared against the visually-correct source width (a sideways
1200×800 source measures as 800 wide; `--widths 600` on it comes back 600×900, not a
plain dimension swap). `--no-snippet` suppresses the snippet. Single input. Output names are fixed as `{stem}-{w}w.{ext}`: `--name-template` and `--format` are refused (exit `2`); choose formats with `--formats`.
```sh
crustyimg responsive hero.jpg --widths 320,640,1280 --formats webp,jpeg --out-dir web/
```

---

## Orientation & metadata

The metadata commands operate on the image **container** — pixels are not re-decoded, so
these carry no quality cost.

`strip`/`clean`/`copy`/`set` also drop any Content Credentials (C2PA) manifest the input
carries, since these commands rewrite bytes the manifest is signed over — keeping it would
produce a file whose signature no longer validates. `strip` removes it silently (removing
everything is its whole point); `clean`/`copy`/`set` print a warning naming what was
removed and still exit 0.

### `auto-orient <INPUT...>`
Bake the EXIF orientation into pixels, then clear the tag (fixes silent-rotation). A no-op
when no orientation tag is present.
```sh
crustyimg auto-orient photo.jpg -o fixed.jpg
```

### `meta strip <INPUT...>`
Remove **all** container metadata (EXIF/IPTC/XMP/ICC). JPEG and PNG. On a JPEG it keeps the two segments a
decoder needs to read the image, JFIF and Adobe's colour-transform marker, so the stripped file decodes to the
same pixels.
```sh
crustyimg meta strip photo.jpg -o clean.jpg
crustyimg meta strip *.jpg --out-dir clean/
```

### `meta clean <INPUT...> --gps`
Selectively remove **only** GPS/location tags, preserving everything else (orientation,
copyright, ICC). JPEG and PNG.
```sh
crustyimg meta clean photo.jpg --gps -o nogeo.jpg
```

### `meta copy --from SRC --to DST`
Copy EXIF + ICC from one image's container onto another (pixels untouched). JPEG in v1.
```sh
crustyimg meta copy --from original.jpg --to edited.jpg
```

### `meta set <INPUT...> [--artist S] [--copyright S] [--description S]`
Write named EXIF tags (creating a fresh EXIF block if the input has none).
```sh
crustyimg meta set photo.jpg --artist "Jane Doe" --copyright "© 2026" -o tagged.jpg
```

---

## Watermark

### `watermark <INPUT...> (--image PATH | --text STRING) [options]`
Overlay an **image** or **text** watermark at a gravity anchor. Exactly one of `--image`
or `--text` is required (mutually exclusive).

| Option | Applies to | Meaning |
|---|---|---|
| `--image <PATH>` | image | Overlay image. |
| `--text <STRING>` | text | Text to render; it must draw at least one visible character. |
| `--gravity <G>` | both | Anchor: `north`/`south`/`east`/`west`/`center`/`northeast`/… (default `southeast`). |
| `--opacity <O>` | both | Opacity above `0`, at most `1`. |
| `--margin <M>` | both | Margin from the edge, in px. |
| `--scale <S>` | image | Overlay width as a fraction of the image's width (e.g. `0.1`), aspect kept. A finite number above `0`. |
| `--tile` | image | Tile the overlay across the image. |
| `--font <PATH>` | text | TTF/OTF font (default: bundled Go font). |
| `--size <N>` | text | Font size in px, above `0` and at most `1024` (default `32`). |
| `--color <HEX>` | text | `RRGGBB` / `#RRGGBB` / `RRGGBBAA` (default `ffffff`). |

```sh
crustyimg watermark photo.jpg --image logo.png --gravity southeast --opacity 0.6 -o out.jpg
crustyimg watermark photo.jpg --text "© crustyimg" --size 32 --color FFFFFF -o out.jpg
```

A bad `--size`, `--scale`, `--opacity`, `--gravity` or `--color` exits `2` before any file
is read. So does `--opacity 0` and a `--color` with alpha `00`. A mark that would draw no
visible pixel for another reason (blank `--text`, a `--size` too small to draw the text, a
fully transparent `--image`, an opacity too small to leave any alpha) also exits `2` and
writes nothing, after the `--font` / `--image` read and before any input is read (so
`--text " " --font /no/f.ttf` exits `3`). A faint mark that still has a visible pixel is
drawn, even where it changes nothing on a particular image.

The mark must suit each image: the mark plus `--margin` must fit inside it, and a
fixed-size mark (no `--scale`, no `--tile`) may cover at most 5 % of its pixels. On one input
a mark that fails is an `error:` naming the sizes, exit `2`, nothing written. Over several
inputs that image is written without the mark, with a `warning: … watermark skipped …` line
and a closing `watermark skipped on K of N images`, at exit `0`.

---

## Recipes & batch

### `edit <INPUT> [--auto-orient] [--resize-max N] [--invert] [--crop WxH+X+Y|W:H [--crop-gravity G] [--crop-orientation match]] [--rotate DEG] [--flip AXIS] [--pad N|W:H --pad-color C [--pad-gravity G] [--pad-orientation match]] [--trim [--trim-color C] [--trim-tolerance N]] [--save-recipe FILE]`
Chain an ordered op list on one image or a batch (`--out-dir`), each in one decode → ops → encode pass. Every
`edit` invocation **bakes EXIF orientation first** — `edit --invert` and
`edit --resize-max N` are never sideways. `--auto-orient` is now an **accepted no-op**:
baking already happens unconditionally, so passing the flag changes nothing about the
output; it stays because the CLI surface is frozen (STAGE-030) and it must keep exiting
0. Op flags (`--resize-max`, `--invert`, `--crop`, `--rotate`, `--flip`, `--pad`, `--trim`) run **in the order you
type them**, like a recipe's steps: `--rotate 90 --crop 1200x800+0+100` turns the image, then
crops what it shows, while `--crop … --rotate 90` crops first. Orientation is always baked
first, wherever `--auto-orient` is typed. Each op flag may be given once (a repeat exits 2);
a recipe is the route for repeats. At least one op flag is required (`--auto-orient` alone
still satisfies this).

- `--crop WxH+X+Y` crops to a pixel rectangle; the pixels are those of the image at that point in
  the command (after an earlier `--resize-max` or `--rotate`). A rectangle past the edge of that
  image exits 1, naming the flag and the image's size. `--crop W:H` crops to the largest `W:H`
  aspect that fits, placed by `--crop-gravity` (one of the nine names; default `center`;
  aspect form only). `--crop-orientation match` turns the aspect to follow each image (its long
  side along the image's long side; a square keeps it as written); aspect form only, exit 2 with
  a pixel `--crop`.
- `--rotate DEGREES` turns clockwise by a multiple of 90 from -360 to 360 (negative turns
  counter-clockwise). `--flip horizontal|vertical` mirrors.
- `--pad N` adds N pixels on every side, in pixels of the image at that point in the command; N
  may be at most that image's long edge, and a wider N or a canvas past 50000 px a side (or
  134217728 px in all) exits 1, naming the flag and the image's size. `--pad W:H` grows the
  canvas to that aspect, placed by `--pad-gravity` (aspect form only). `--pad-orientation match`
  turns the aspect to follow each image, as for `--crop-orientation` (aspect form only, exit 2
  with a border `--pad N`). `--pad-color` is required:
  `transparent` or hex with any alpha. A fill alpha the output format can't store (any below `ff`
  into JPEG; `01`-`fe` into GIF) is refused before anything is written: exit 4 for one input or
  for a batch whose format `--format` or the name template fixes; in a batch that keeps each
  input's format, that input fails and the run exits 6.
- `--trim` removes the outer rows and columns that match the top-left pixel, or `--trim-color`,
  within `--trim-tolerance` (8-bit steps, default 0). An image that matches all over exits 1; in a
  batch that input fails, the others are written, exit 6.

`--save-recipe FILE` serializes the steps that ran to a TOML recipe: it starts with `auto-orient`
and lists the steps in the order they ran. A pixel `--crop` is saved as fractions of the image the
step received (`x`, `y`, `width`, `height`), and a border `--pad N` as `border`, N over that
image's long edge; either needs one input image when `--save-recipe` is given (a directory or
glob naming several exits 2; use an aspect `--crop W:H` or `--pad W:H`, or edit each image on its
own). A failed run writes no recipe. An existing FILE is replaced only with `-y`; without it
`edit` exits `5` before writing anything.
```sh
crustyimg edit photo.jpg --auto-orient --resize-max 1600 -o out.jpg
crustyimg edit photo.jpg --rotate 90 --crop 1200x800+0+100 -o out.jpg
crustyimg edit hero.jpg --auto-orient --resize-max 1600 --save-recipe web.toml
```

### `apply --recipe FILE <INPUT...>`
Replay a saved recipe across a file, glob, or directory **in parallel** (rayon; `-j N`
bounds workers, default = CPU count) with a progress bar on stderr. Honors the global
`--out-dir` and `--name-template`. Per-input failures are summarized and exit `6`; other
inputs still write. The output format is the same at one input and at many: `--format`, else
the extension of `-o` or `--name-template`, else the recipe's own `format` (a
`version = "2"` recipe), else the source's format. A recipe that fails to load, including a
bad step key, exits `1` before anything is written. Recipe keys:
[`recipes/README.md`](../recipes/README.md).
```sh
crustyimg apply --recipe web.toml *.jpg --out-dir out/ --name-template "{stem}_web.{ext}" -j 8
```

### `build [FILE]`
Run a **declared build**: every `[[target]]` in a build manifest (default
`./crustyimg.build.toml`). Each target binds sources — a glob, directory, or path, or a
list of them — to a recipe file, an output directory, and an optional name template.
Paths in the manifest resolve relative to the working directory.

Every target is validated up front (recipe parsed, pipeline probed, sources resolved), so
a typo in one target aborts the build before any output is written. Targets then run
through the same parallel per-input path as `apply`: per-output failures are summarized
and exit `6`; a malformed manifest exits `2`; a missing manifest or recipe exits `3`.

Unlike `apply`, `build` **overwrites its own declared outputs without `--yes`** — a build
owns its output tree and must be re-runnable. It never overwrites a file the build reads.

Before anything is written, each target's `out` is resolved inside the build tree (the working
directory), with `..` applied and links followed. The build is refused with exit `2`, and writes
nothing, when:

- two inputs resolve to one output file, however `out` is spelled (`dist`, `./dist`, `a/../dist`, or a
  link to `dist`). Letter case is ignored on every OS as `str::to_lowercase` folds it, so `a.png` and
  `A.png` in one folder collide on Linux too, while `ß` and `SS` stay two names. The check compares
  outputs with the files the build reads, never two outputs with each other by file identity, so two
  outputs whose names only a Mac's filesystem merges (`ß`/`SS`, NFC/NFD) are not caught, on any build;
- an output would replace a file the build reads: a source of any target, a recipe file, a file a
  recipe names (a watermark's image or font), the manifest, or the lockfile. So one target's output
  cannot be another target's source. An output that already exists and is the same file as one of
  these is refused too, whatever its name (a hard link; on a Mac, `ß` for `SS` or NFC for NFD);
- a target's source is a glob or a folder that would list one of its outputs on the next build
  (`source = "src/*.png"`, `out = "src"`, `name = "{stem}_w.{ext}"`), which would feed the output back in;
- an output would land in `.crustyimg/`;
- an `out` resolves outside the build tree through a link. A link to a folder inside the tree is fine;
  to publish outside the tree, build inside it and copy.

When a name ends in `{ext}` and the format is not pinned, every extension the build can write is checked.

`build` takes no `-o`/`--output`, `--out-dir`, `--name-template` or `--format`: each
target's `out` and `name` say where it writes, and the name's extension or the recipe's
`format` sets the output format. Passing one of those flags is a usage error (exit `2`) and
nothing is built.

```toml
# crustyimg.build.toml
version = 1

[[target]]
source = "assets/**/*.png"      # or ["a/*.png", "b/"]
recipe = "recipes/web.toml"
out    = "dist/img"
name   = "{stem}_web.{ext}"     # optional; default "{stem}.{ext}"
```
```sh
crustyimg build                 # discovers ./crustyimg.build.toml
crustyimg build ci.build.toml -j 8
crustyimg build --no-cache      # rebuild everything, ignore the cache
crustyimg build --check         # verify against the lockfile; exit 7 on drift
crustyimg build --watch         # rebuild on every change; Ctrl-C to stop
```

#### `--watch`

`build --watch` runs the build, then re-runs it whenever a source, a recipe, or the
manifest changes, or a file a recipe names (a watermark's image or font). A folder that
does not exist yet is picked up at the next rebuild. Edits are debounced (an editor's save
burst is one rebuild), and the build's own outputs (wherever `out` resolves, links included), `.crustyimg/`, and the lockfile
are ignored — so a rebuild never triggers itself. A change to a file the build reads still triggers a
rebuild, even inside an `out` folder. The cache makes each re-run incremental. A failing cycle is reported and
the loop keeps watching; `Ctrl-C` stops it. A `--watch` cycle does **not** rewrite the
lockfile, and `--watch` cannot be combined with `--check`/`--frozen`/`--locked` (a watch
loop refreshes outputs; those verify against a pin).

`--watch` is **`build`-only**: on any other subcommand it is a usage error (exit `2`).

#### Incremental rebuilds (the cache)

`build` is **incremental**. Before decoding an input it computes a key from everything
that can change the output — the source's bytes and extension, the resolved recipe, the
encode quality, and this binary's version, codec features and output epoch — and looks it up in a
local content-addressed store at `.crustyimg/cache/` (relative to the working
directory). On a hit it writes the cached output and skips the decode/pipeline/encode
entirely; on a miss it does the work and stores the result.

The summary reports both:

```
built 1 target, 8 outputs (0 cached, 8 rebuilt)   # a cold build
built 1 target, 8 outputs (8 cached, 0 rebuilt)   # a re-run with no changes
built 1 target, 8 outputs (7 cached, 1 rebuilt)   # one source edited
```

The cache is **local only** — a directory, no network, no cache server. It is a pure
optimization: a hit restores a deleted output byte-for-byte, and a corrupt, truncated,
or deleted entry falls back to a clean rebuild rather than serving bad bytes. Clear it
with `rm -rf .crustyimg` (there is no automatic eviction yet), and add `.crustyimg/` to
your `.gitignore`. `--no-cache` bypasses it in both directions: no entry is read, none
is written, and every input is rebuilt.

#### The lockfile (`--check` / `--frozen`)

Every build writes **`crustyimg.build.lock`** next to the manifest — commit it. It records
one entry per output: the file it wrote (its path from the build root, so `./dist`,
`a/../dist` and a link to `dist` record where the file really is), the source and recipe that produced it, the
**cache key** (an identity of the *inputs*), the **hash** of the bytes written, and their
size — plus one `[env]` block naming the crustyimg version, `arch-os`, features, and the output epoch the
build ran under. Outputs are sorted by path, so two clean builds on one machine produce a
byte-identical lockfile and a review diff shows only what actually moved.

`build --check` re-runs the build and compares what it produced against the committed lockfile instead
of refreshing it. It exits **0** when they agree and **7** on drift, naming each output that moved. It
**never modifies the lockfile**, but it does write: every output is written again and the cache is
refilled, as in a plain build, and it compares the bytes this run wrote (from the cache, or a fresh
encode), not the files already on disk. A build refused before it starts (exit `2`) writes nothing under `--check` either. `--frozen` and
`--locked` are aliases (there is no network to lock out). A missing lockfile under these flags is drift,
not an error.

When the lockfile was written by a different crustyimg version, feature set or output epoch and an
output drifted, `--check` says so in one line before the drift lines (every output drifts when the
tool's keys changed): run `crustyimg build`
once and commit the refreshed lockfile. A crustyimg that predates `output_epoch` (0.8.2 and earlier) refuses such a
lockfile under `--check` (exit 2), and its plain `build` rewrites the lockfile without it, so upgrade a CI's pinned crustyimg together with the lockfile.

```sh
crustyimg build --check           # the CI gate: exit 7 if the build drifted
crustyimg build --check --strict  # also fail on cross-environment byte differences
```

`--strict` without `--check` is refused (exit `2`).

What a passing check proves:

- **Input consistency: yes, with any `--check`.** The inputs, recipes, crustyimg version and features are
  the ones the lockfile records, so every key matches. This holds whether the cache is full or empty, and
  on any target.
- **Existing-output verification: not available yet.** `--check` does not read the output files on disk.
  It writes them again, so an output that was damaged or edited by hand is replaced and the check still
  passes.
- **Independent regeneration: with `--no-cache`.** `build --check --no-cache` encodes every output again
  and compares the bytes with the lockfile. On the target that wrote the lockfile this is byte identity.
  On another target a difference is a note, or a failure with `--strict`.

Plain `--check` uses the cache and is the default everywhere: crustyimg does not detect CI. To verify
bytes in CI, commit a lockfile written on CI's own target and run:

```sh
crustyimg build --check --no-cache --strict
```

What counts as drift is the honest part. The **key** is a function of the inputs alone, so
it reproduces on any machine: if a source, recipe, quality, or the tool's version, features or output
epoch changed, the key changes and `--check` fails — always. An **output-hash** difference is judged against
`[env]`: on the *same* `arch-os` it is a real regression (exit 7), on a *different* one it is
expected encoder variance, reported as a note but not a failure. `--strict` promotes that
note to a failure, for shops pinned to one toolchain and arch that want byte-identity
enforced. crustyimg does not promise cross-arch byte-identity, because its encoders can't.

For the review-grade question — *did the image actually change?* — compare pixels, not
encoder bytes: `crustyimg diff a.png b.png --fail-under 90` (SSIMULACRA2, also exit 7).

A malformed, oversized, or unknown-version lockfile exits **2** before anything is built.
A plain `crustyimg build` owns the file and simply regenerates it.

---

## Audit surface (`--json` / `--timing`)

Machine-readable output for "how much smaller, how fast, at what quality" — the
surface CI and the benchmark harness consume. Two schemas,
because they answer two different questions:

| Command | Flag | Schema | Answers |
|---|---|---|---|
| `optimize` / `web` / `apply --recipe web` | `--json` | `crustyimg.optimize.explain/v1` | What did the engine **decide**, and what did it cost? |
| `lint` | `--format json` | `crustyimg.lint/v1` | What is **wrong** with these files? |
| `info` | `--json` | *(inspection)* | What **is** this file? |
| `diff` | `--json` | *(comparison)* | How far apart are these two? |

### The decision report — `optimize` / `web` / `apply`
`--json` emits one line of `crustyimg.optimize.explain/v1` to stdout: the classified
`class`, every candidate format with its bytes, the `winner`, `savings_percent`, and
`ssim` when the run scored (plus `ssim_source_depth`, additive, when the score was taken
against a winner whose format narrowed the source's real bit depth — the comparison runs
at 8-bit either way, so this flags when that comparison was blind to a depth reduction).
On `optimize` it is a synonym for `--explain=json` (pass
one or the other, not both). Add `--timing` for a gated `timing` object
(`decode_ms`/`encode_ms`/`total_ms`); `--timing` alone reports to stderr instead.

```sh
crustyimg web photo.jpg --json --timing --out-dir out/
crustyimg optimize photo.jpg --json --verify --out-dir out/     # adds "ssim"
```

Two deliberate rules keep the surface honest rather than quietly useless:

* **The report needs a decision to report.** With a pinned `-o`/`--format` (or a `--name-template` extension),
  `--profile preserve`, or a plain (non-`optimize`) recipe, the engine never
  auto-decides, so `--json`/`--timing` is a **usage error (exit 2)** — not a flag
  that silently does nothing.
* **stdout stays pipe-clean.** Whenever the image sink is stdout, the report and the
  image bytes both target it, so asking for both is a **usage error (exit 2)** rather
  than a stream with JSON glued to the front of an image. Two spellings reach that
  sink and both are refused: an explicit `-o -`, and the **default** with no `-o` and
  no `--out-dir` (`optimize photo.jpg --json`). Send the image elsewhere (`-o FILE`,
  `--out-dir DIR`) and stdout carries the report alone; or drop `--json` and pipe the
  image. (`--timing` and the human `--explain` render to stderr and stay compatible
  with a stdout image.)

### The findings report — `lint`
`crustyimg lint --format json` emits `crustyimg.lint/v1`: a `findings` array plus a
`summary` (`files_scanned`, `errors`, `warnings`, `infos`, `potential_bytes_saved`,
`passed`). It is **deliberately a separate schema, not a fork of the decision
report** — findings about many files are a different shape from one file's encode
decision, and forcing them into one object would serve neither. It keeps its own
`--format json` spelling (it predates the `--json` audit flags, and `--format` there
selects between three reports — `human` (default), `json`, and `sarif` for GitHub
code-scanning — where a boolean `--json` could not); the schema string tells
consumers which report they hold.

```sh
crustyimg lint assets/ --format json
crustyimg lint assets/ --format sarif > results.sarif
```

---

## Shell

### `completions <bash|zsh|fish|powershell|elvish>`
Print a shell-completion script to stdout. Installing it into your shell's completion
directory is your (or your package manager's) step.
```sh
crustyimg completions zsh > "${fpath[1]}/_crustyimg"
crustyimg completions bash >> ~/.bash_completion
crustyimg completions fish > ~/.config/fish/completions/crustyimg.fish
```
