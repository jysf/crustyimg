# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Migrating from 0.8

Do these when you upgrade. Each names the entry below that has the detail.

- **Your `edit` commands: check the order of the op flags.** Only a command that types `--invert`
  before `--resize-max N` gives different output. Type `--resize-max N --invert` for the old result.
  See "`edit` runs its op flags in the order you type them".
- **Scripts that pass a flag a command ignored: remove it.** `--keep-gps` on any command, `--check`,
  `--strict` or `--no-cache` on anything but `build`, `build --strict` without `--check`, and
  `responsive` with `--format` or `--name-template` now exit 2. To keep a JPEG's metadata, run
  `crustyimg meta copy --from in.jpg --to out.jpg -y` after the encode; for `responsive`, use
  `--formats`. See "A flag the command can't use is refused".
- **`edit --save-recipe` over an existing recipe: add `-y`.** Without it `edit` exits 5 and writes
  nothing. `-y` also lets it replace an existing `-o` file. See "`edit --save-recipe` needs `-y` to
  replace an existing recipe".
- **`-y` into a folder you can't create files in: make the folder writable, or write somewhere else.**
  It now exits 5 even when the file itself is writable. See "`-y` into a directory that can't take new
  files is refused".
- **Files you replace with `-y`: don't rely on hard links, owner, ACLs or extended attributes.** The
  result is a new file that keeps only the permissions. Another hard link to the old file keeps the
  old image, so link it again. See "A failed write no longer leaves a short or empty file".
- **Colours with a sign, such as `+f+f+f`: write plain hex.** See "A hex colour with a sign in it is
  refused".
- **`build` manifests: give each target an `out` of its own, inside the project.** An `out` that leads
  outside through a link, a target that reads another target's output, two outputs that differ only in
  letter case, and an output that would land on a source or be listed as one next time are refused with
  exit 2. See the `build` entries under Changed and Fixed.
- **Projects with a `crustyimg.build.lock`: run `crustyimg build` once and commit the lockfile.** Until
  you do, `build --check` exits 7 and reports every output as changed. The cache rebuilds once. Upgrade
  the crustyimg that CI runs in the same change: 0.8's `build --check` can't read the new lockfile
  (exit 2). See "`build` keys its cache on SVG support and an output epoch".
- **Tools that read `lint`'s `fix`: run it as it is.** It is now a whole command that rewrites the file
  in place; don't add an output to it. Expect `null` for more findings. See "`lint` prints fixes that
  work as printed".
- **Rust code that uses the library: see Breaking.** `ParamKind::UInt`, `LockEnv`, `Commands::Edit`
  and `ExplainTrace` have new fields, and `SinkError`, `SourceError` and `CliError` have new variants.

### Verification guarantees

What `crustyimg build --check` proves, and what it doesn't:

- **Input consistency: yes, with any `--check`.** `crustyimg build --check` exits 0 only when the
  inputs, the recipes, the crustyimg version and its features are the ones the lockfile records, so
  every output's key matches. This holds whether the cache is full or empty, and on any target. A changed
  input exits 7 with `drift: "dist/b.webp": inputs changed (key … → …)`.
- **Existing-output verification: not available yet.** `--check` does not read the output files on disk.
  It writes them again, so an output that was damaged or edited by hand is replaced, and the check still
  exits 0 with `lockfile crustyimg.build.lock is up to date`.
- **Independent regeneration: with `--no-cache`.** `crustyimg build --check --no-cache` encodes every
  output again and compares the bytes with the lockfile. On the target that wrote the lockfile (the same
  CPU architecture and OS) this is byte identity: a difference exits 7 with `same inputs, different output
  bytes on this machine`. On another target a difference is a `note:` and the exit code stays 0; add
  `--strict` to make it exit 7.

Plain `--check` uses the cache and stays the default. crustyimg does not detect CI or change what it
checks there. To verify bytes in CI, commit a lockfile written on CI's own target and run
`crustyimg build --check --no-cache --strict`.

### Added

- **A recipe can crop.** `op = "crop"` takes a rectangle (`x`, `y`, `width`, `height`) in
  fractions of the image, or an `aspect` such as `"16:9"` with a `gravity`. The same recipe
  crops the same region, to within a pixel, at any image size, so a crop made on a downscaled
  preview replays on the full-size original. 0.8.2 and earlier refuse it with `unknown operation 'crop'`.
- **A recipe can rotate and flip.** `op = "rotate"` with `angle` a multiple of 90 (positive is
  clockwise) and `op = "flip"` with `axis = "horizontal"` or `"vertical"`, exact in pixels at the
  input's colour type. 0.8.2 and earlier refuse them with `unknown operation`.
- **A recipe can pad.** `op = "pad"` with `aspect` (and `gravity`) or `border`, and a required
  `color`, hex with any alpha or `transparent`; the input's pixels are unchanged and its bit depth
  kept; a grey image with a colour fill becomes RGB, and a fill with alpha adds an alpha channel.
  A fill alpha JPEG or GIF can't store is refused for that output: exit 4, nothing written, for one input or a batch with one format; when each input keeps its own format, that input fails and the batch exits 6. 0.8.2 and earlier refuse it with `unknown operation 'pad'`.
- **A recipe can trim.** `op = "trim"` removes a uniform border, against a stated `color` or the
  top-left pixel (`color` may be `transparent`), within a `tolerance` in 8-bit steps; the kept pixels are unchanged and the colour
  type and bit depth kept. 0.8.2 and earlier refuse it with `unknown operation 'trim'`.
- **`edit --crop`.** `--crop WxH+X+Y` crops to a pixel rectangle (pixels of the image at that point
  in the command), and `--crop W:H` to the largest such aspect that fits, placed by
  `--crop-gravity`. `--save-recipe` saves a pixel crop as fractions of the image it ran on, so it
  needs one input image. A rectangle past the edge of the image the crop receives exits 1.
- **`edit --rotate`.** `--rotate DEGREES` turns the image by a multiple of 90, clockwise
  (negative is counter-clockwise), and `--save-recipe` saves it as a `rotate` step.
- **`edit --flip`.** `--flip horizontal` or `--flip vertical` mirrors the image, and
  `--save-recipe` saves it as a `flip` step.
- **`edit --pad`.** `--pad N` adds N pixels (of the image at that point in the command) on every
  side, and `--pad W:H` grows the canvas to that aspect, placed by `--pad-gravity`; `--pad-color`
  (hex with any alpha, or `transparent`) is required. `--save-recipe` saves `--pad N` as a fraction
  of the image's long edge, so it needs one input image. N wider than that long edge, or a canvas
  past the size caps, exits 1. A fill alpha JPEG or GIF can't store is refused: exit 4, nothing
  written, for one input or a batch whose format `--format` or the name template fixes; when each
  input keeps its own format, that input fails and the batch exits 6.
- **An aspect can follow each image's orientation.** `orientation = "match"` on an aspect `crop`
  or `pad` puts the aspect's long side along the image's long side, so one `aspect = "3:2"` recipe
  gives 3:2 on landscape photos and 2:3 on portrait ones; a square image keeps the aspect as
  written. It reads the image as the step receives it, so put `auto-orient` first for camera
  JPEGs. Any other value, and the key on a rectangle crop or a border pad, is refused when the
  recipe loads (exit 1).
- **`edit --crop-orientation match` and `--pad-orientation match`** do the same for an aspect
  `--crop W:H` or `--pad W:H`, and `--save-recipe` saves `orientation = "match"` only when the
  flag was typed. With a pixel `--crop` or a border `--pad N` they exit 2.
- **`edit --trim`.** `--trim` removes the border that matches the top-left pixel, or `--trim-color`,
  within `--trim-tolerance` (8-bit steps); `--save-recipe` saves a `trim` step with only the keys
  you gave. An image that matches all over exits 1; in a batch that input fails and the run exits 6.
- **`crustyimg-wasm` can say whether a text watermark fits.** `watermarkRefusal(text, size, gravity,
  margin, color, width, height)` returns `undefined` when the engine would draw that mark on an image of
  that size, or the reason it would refuse. Nothing is drawn.

### Changed

- **`-y` into a directory that can't take new files is refused.** It exits 5 (6 for a batch,
  after the other inputs are written) with
  `could not write output <file>: cannot create a new file in <dir>: …`. 0.8.2 and earlier rewrote
  the file in place, which is the write that could destroy it.
- **`edit --save-recipe` needs `-y` to replace an existing recipe.** Without it `edit` exits 5 with
  `output file already exists (use --yes to overwrite): <file>` before writing anything. 0.8.2 and
  earlier replaced the recipe silently.
- **`edit` runs its op flags in the order you type them.** `edit --invert --resize-max N` now
  inverts, then resizes (0.8.2 resized first whatever the order), so its output changes;
  `--resize-max N --invert`, and either flag on its own, give the output they gave in 0.8.2. Each op
  flag may be given once.
- **A flag the command can't use is refused.** These were accepted and ignored, and now exit 2 with a
  message that says why, before anything is written: `--check` (`--frozen`, `--locked`), `--strict` and
  `--no-cache` on any command but `build`; `--strict` on `build` without `--check`; `--name-template` and
  `--format` on `responsive`, whose names are fixed and whose formats come from `--formats`; and
  `--keep-gps` on any command. `--keep-gps` never kept anything: encoding drops all metadata. To keep it
  on a JPEG, run `crustyimg meta copy --from in.jpg --to out.jpg -y` afterwards.
- **`-v` shows warnings.** It prints warnings from the SVG renderer and the codecs on stderr, and `-vv`
  adds debug detail; it used to print nothing. `-Q` silences both.
- **A hex colour with a sign in it is refused.** `+f+f+f` used to load as `#0f0f0f`, and
  `+f+f+f+f` as a translucent `#0f0f0f0f`. A recipe's `color` (`pad`, `trim`, `watermark`) with a
  sign now fails to load (`apply` and `build` exit 1), and `watermark --color` exits 2, with the
  colour message.
- **`build` refuses an `out` that resolves outside the project through a link** (exit 2). Build inside
  the project and copy the outputs.
- **`build` refuses one target's output being another target's source** (exit 2). Before, it silently
  overwrote that source. When the source file doesn't exist yet, `build` still exits 3, as before.
- **`build` ignores letter case when it checks that outputs are distinct,** on every OS: `a.png` and `A.png`
  written to one folder are refused on Linux too. Only what `str::to_lowercase` folds counts as one name
  (`ß` and `SS` do not). The check compares outputs with the files the build reads, never two outputs with
  each other by file identity: an output that is already a file the build reads is caught that way, but two
  outputs whose names only a Mac's filesystem merges (`ß`/`SS`, NFC/NFD) are not caught, on any build.
- **`crustyimg.build.lock` records each output's path from the build root.** A lockfile written with an `out`
  spelled through `..`, a link, or a case that differs from the folder on disk reports path drift once
  under `build --check`; run `crustyimg build` once to refresh it.

### Fixed

- **`optimize` no longer ships a source file with its metadata, or without a step you asked for.** When no re-encode
  was smaller, `optimize`, `web`, and `apply` or `build` with a recipe ending in `optimize` kept the source file as
  it was. XMP, IPTC, comments, and the EXIF of a WebP or AVIF, a GPS location included, went out with it. 0.8.2 and
  earlier do this, so check files they reported as `kept`. A kept file now holds only its image data. A recipe step
  before `optimize` that left the size unchanged, such as `watermark`, `flip` or `invert`, was dropped the same way;
  it is now always applied. A JPEG or PNG whose only metadata is EXIF or a colour profile is now kept without it,
  where it used to be re-encoded larger. Metadata can't be removed from an AVIF, TIFF or BMP without re-encoding, so
  those are re-encoded even when that is larger, with a note that gives the difference. `build` caches are rebuilt
  once.
- **A failed write no longer leaves a short or empty file.** Every file crustyimg writes (image
  outputs on every verb, `build` outputs, `meta` writing in place, `edit --save-recipe` and the build
  lockfile) now goes to a new file beside the destination and is renamed over it only when every
  byte is written. A write that fails (a full disk, a file-size limit) exits 5 (6 for a batch, after
  the other inputs are written), names the file and the cause, and leaves the file that was there as
  it was. 0.8.2 and earlier exited 0 over a truncated output under 8 KiB, and destroyed the old file
  on a larger one. `-y` now makes a new file: it keeps the old file's permissions, but not its owner,
  ACLs, extended attributes (Finder tags on macOS) or hard links, and replacing a file needs room for
  both at once.
- **A colour with a non-ASCII character is refused, not a crash.** `color = "aéaaa"` in a recipe
  and `--color "aéaaa"` on `watermark` now fail with the colour message instead of panicking
  (`pad`, `watermark`).
- **`meta strip` keeps a JPEG's colours.** It removed Adobe's APP14 segment along with the
  metadata, and that segment tells a decoder how the scan's colours are coded: an Adobe CMYK
  JPEG came back with orange turned green, and some RGB JPEGs changed colour too. Strip now keeps
  that segment (and JFIF, as before), so the stripped file decodes to the same pixels; it is
  16 bytes larger than before for a typical file. Any other APP14 is still removed.
- **`build` no longer overwrites a file it reads, or writes two outputs to one file** (except names that
  only a Mac's filesystem merges; see Changed). An `out` that pointed at a
  source folder (`out = "src"`), at the recipe or a watermark file by name, or that reached another
  target's `out` through `..` or a link replaced that file or recorded one file twice in
  `crustyimg.build.lock`, and exited 0. Each target's `out` is now resolved before anything is written, and
  such a build is refused with exit 2. So is a source that would list its own output on the next build:
  `source = "src/*.png"` or `"src"` with `out = "src"` and `name = "{stem}_w.{ext}"` built once and then
  exited 2 on every later run; it is now refused on the first.
- `build --watch` no longer rebuilds in a loop when `out` is a link into a watched source folder, and no
  longer misses an edit to a source that sits inside an `out` folder.
- **`build` keys its cache on SVG support and an output epoch.** A cached output is no longer served to a
  binary that differs from the one that wrote it in SVG support, or in the output epoch: a number this
  project raises when a change can alter output bytes within one version. The lockfile records it as
  `[env] output_epoch`. After upgrading, the first `build --check` against an older lockfile exits 7,
  reports every output as changed and says why, and the cache rebuilds once. Run `crustyimg build` once
  and commit the lockfile. `build --check` from a crustyimg older than this release exits 2 on the new
  lockfile; its plain `build` rewrites the lockfile in the old form. The note about a different crustyimg
  build prints only when an output drifted.
- **`lint` prints fixes that work as printed.** Each `fix:` command (the `fix` in `--format json` and the
  text in SARIF too) now rewrites the file in place, as in
  `crustyimg meta clean --gps a.jpg -o a.jpg -y`, with the file name quoted for your shell when it needs
  it. 0.8.2's printed no output file, so a pasted fix left the image unchanged. A finding crustyimg can't
  fix (GPS in a WebP, or 16-bit channels) prints no command and says why.
- **`lint` reports a location only when there is one.** `privacy/gps-metadata-leak` needs a coordinate or
  an area name in the GPS data. A photo whose camera wrote an empty GPS block no longer fails `lint` with
  exit 7.
- **Error messages name the real cause.** Exit codes are the same. A folder with no images says so and
  shows the glob that reaches its subfolders; a glob that matches nothing says that; a folder given where
  one image is expected (`diff`, `responsive`, `meta copy`) is called a folder; an unreadable `watermark`
  `--font` or `--image` file is named; and `-q` with `optimize`, `web` or `--max-size` names the option
  that already chooses the quality.

### Breaking

These affect Rust code that uses the library. The CLI is unchanged by them.

- **Library only: `ParamKind::UInt` has a `max` field.** Code that builds `ParamKind::UInt { min }` adds
  `max: None`, and code that matches on it adds `max` or `..`.
- **Library only: `LockEnv` has an `output_epoch` field.** Code that builds one adds
  `output_epoch: crustyimg::build::cache::OUTPUT_EPOCH`.
- **Library only: `Commands::Edit` has a field for each new `edit` flag, and `order`.** Code that matches
  on it adds `..`.
- **Library only: three error enums have new variants.** An exhaustive `match` needs arms for
  `SinkError::{WriteFailed, DirNotWritable}`, `SourceError::{NoImagesInFolder, NoImagesMatched}` and
  `CliError::{WatermarkAssetUnreadable, InputIsAFolder, UnstorableAlpha, OutputOverlap,
  OutputInCacheDir, OutputOutsideTree}`. A glob that matches no image is now `NoImagesMatched`, not
  `NotFound`.
- **Library only: `ExplainTrace` has `source_not_kept` and `step_changed_picture` fields.** Code that builds one
  adds `source_not_kept: None` and `step_changed_picture: false`.

## [0.8.2] - 2026-10-31

### Breaking

- **`watermark` refuses a mark that would draw nothing** (exit `2`; in a recipe, `apply` and
  `build` exit `1`; nothing is written). This covers `--opacity 0` / `opacity = 0`, an opacity
  too small to leave any visible pixel, text with no visible characters (`--text " "`), text too
  small to draw at its `--size`, a fully transparent `--color` (alpha `00`) and a fully
  transparent `--image`. These used to exit `0` and write the image without a mark. To leave
  images unmarked, remove the watermark step, or do not run `watermark`. A faint mark that still
  has a visible pixel is drawn as before, even where it changes nothing on a particular image
  (white text on a white photo, or a very low opacity on an 8-bit image).

## [0.8.1] - 2026-10-30

### Added

- **A slim browser build.** `just wasm-build-slim` builds the wasm package without SVG
  input into `pkg-slim/`, for pages that never see an SVG. See
  `integrations/ddphotos/` for the first user.

### Breaking

- **`build` now refuses `--format`, `-o`/`--output`, `--out-dir` and `--name-template`**
  (exit `2`, nothing written), including with `--watch` and `--check`. A build's outputs are
  declared in its manifest, and these flags used to be accepted and silently ignored:
  `build --format png` exited `0` and wrote no PNG. Set the format with the target's `name`
  extension (`name = "{stem}.png"`) or the recipe's `format`, and the location with the
  target's `out` and `name`. Drop these flags from any script that passes them to `build`.

### Changed

- **SVG input is now the `svg` feature, on by default.** Release binaries, `cargo install`,
  the npm package and the browser demo all still read SVG. A `--no-default-features` build
  no longer does: an SVG input there exits `4` with "rebuild with --features svg", the
  same answer a HEIC input gets without `heic`. Add it back with `--features svg`.

### Fixed

- **`optimize --ssim` and `--target` now search for AVIF output.** In 0.8.0, an AVIF output
  (`--format avif` or `-o x.avif`) skipped the quality search: `optimize` exited `0`, warned
  "no avif decoder is built", and wrote the file at the encoder's default quality, so `--ssim 50`
  and `--ssim 90` wrote the same file. It now searches as it does for JPEG, with no
  warning: on an 800×532 photo, `--ssim 50` writes 52 KB scoring 50.7 and `--ssim 90` writes
  177 KB scoring 90.2. An AVIF graphic input resized with `--max` and given `--ssim` but no `--format`
  could exit `1` with "The image format Avif is not supported"; it now writes the file. The
  browser build has no AVIF decoder, so its `optimize` still writes AVIF at a fixed quality when asked for
  a score.
- **SVG text in any font family draws again.** Every release with SVG input (0.5.0 through
  0.8.0) drew no text at all for `<text>` whose `font-family` named only families other than
  `Go`, such as `sans-serif`, `serif`, `Arial`, `Helvetica` or `Arial, Helvetica`. It exited 0
  with no warning. (Text with no `font-family` did draw.) That text now draws in the bundled Go
  font, on the command line and in the browser build. System fonts are still never read, and
  bold and italic draw upright in Go Regular. A `build` cache written by 0.8.0 holds the blank
  outputs; the next `build` with this release re-renders them once.

## [0.8.0] - 2026-10-28

### Added

- **A recipe can watermark.** A `[[step]]` with `op = "watermark"` takes either
  `image = "logo.png"` or `text = "© Studio"` (with optional `font`, `size` and `color`), plus
  `gravity`, `opacity` and `margin`; an image mark also takes `scale` and `tile`. It runs
  through `apply --recipe` and `build`, and writes the same bytes as the `watermark` command
  with the same flags. `image` and `font` paths are read from the directory you run
  crustyimg in, not the recipe's own folder. A step that sets both `image` and `text`, or
  neither, is refused when the recipe loads (exit `1`), and an `image` or `font` file that
  cannot be read fails before any output is written (exit `1`), naming the step and the file.
  crustyimg 0.7.1 and earlier refuse such a recipe with `unknown operation 'watermark'`.

- **`build` rebuilds when a watermark's image or font file changes.** The cache key covers
  the file's content, not only its path, so editing `logo.png` in place rebuilds every output
  that uses it on the next `build` (`0 cached, N rebuilt`). An unchanged re-run is still served
  from the cache, and recipes without a watermark keep the cache keys they had.

- **A recipe can set its output `format` and `quality`.** Declare `version = "2"` and add
  `format = "webp"` and/or `quality = 80` at the top of the file. `apply --recipe` (at one
  input or many) and `build` both honour them and write the same bytes. On `apply --recipe`,
  `--format` still wins, then an `-o` or `--name-template` extension, then the recipe's
  `format`, then the source's own format. On `build`, the target's name extension wins, then
  the recipe's `format`, then the source's own format; `--format` has no effect on `build`.
  `-q` wins over the recipe's `quality`. On a recipe ending in `optimize`, a
  `format` pins the encode and skips the automatic choice. A `version = "1"` recipe that sets
  either key is refused when it loads (exit `1`):
  ``recipe field 'format' requires `version = "2"` (found version "1")``. Recipes that use
  neither key are unchanged, and `edit --save-recipe` still writes `version = "1"`.
  crustyimg 0.7.1 and earlier cannot read a recipe that uses them (``unknown field `format`, expected one of …``).

### Breaking

- **A recipe step with a key its op does not take, a wrong-typed value, or a key its mode
  never reads is now refused when the recipe is loaded** (exit `1`, nothing written), on
  `apply --recipe`, `build` and wasm `transform`. Such a recipe used to run ignoring the
  key, or fail with a message that did not name it; this includes keys on a recipe's final
  `optimize` step. The error names the step (numbered from 0), the op and the key:
  `recipe step 0 ('resize'): unknown key 'widht'; expected one of: mode, width, height, percent`.

- **A file extension in `--name-template` now sets the output format**, as an `-o`
  extension already did. `--name-template '{stem}.png'` used to write the source format
  (or, on `web`/`optimize`/`apply --recipe web`, the automatically chosen AVIF) into a file
  named `.png`; it now writes a real PNG, on `resize`, `thumbnail`, `auto-orient`,
  `watermark`, `edit`, `apply`, `optimize`, `web` and `apply --recipe web`, at one input and
  at many. A plain-recipe `build` target's `name = "{stem}.png"` does the same. On the verbs
  that take `--format`, it still wins over the extension (it does not apply to `build`), and
  the extension wins over a recipe's `format`. Templates
  with `{ext}` (including the default `{stem}.{ext}`), or with an extension that is not an
  image format (`{stem}.txt`), are unchanged. Output bytes change for any such template whose
  extension differs from what was written before; on `web`, `optimize` and
  `apply --recipe web` they change for **every** literal-extension template, even one that
  matches the automatic choice (`--name-template '{stem}.avif'` now takes the pinned encode,
  not the automatic one). What else you may notice:
  - On `web`, `optimize` and `apply --recipe web`, a template extension skips the automatic
    choice, so no `jpeg → avif …` summary line is printed for those files, and `--json` or
    `--timing` with such a template is now a usage error (exit `2`), as with `-o x.png`.
  - `optimize --profile preserve` with `--name-template '{stem}.png'` now writes PNG, as it
    already did with `-o x.png`.
  - `meta strip`, `meta clean` and `meta set` keep the input's own format, so they now refuse
    (exit `4`, nothing written) when `-o` or the template names a different format —
    `meta strip in.jpg -o out.png` used to write JPEG into `out.png`. A batch is refused
    whole, before any file is written. Convert first, then edit the metadata.
  - A `build` target whose `name` now pins gets a new cache key, so it rebuilds once.

- **A text watermark's `size` is now at most 1024**, on the CLI (`--size`) and in a recipe
  (`size = …`). A larger value is refused: exit `2` on the CLI, exit `1` when the recipe
  loads. Before, it was accepted; a mark that size only fits an image of about 34 megapixels
  or more, and much larger sizes could exhaust memory or crash.

### Changed

- **`apply --recipe` keeps the source format at every input count, as `build` does.** With
  one input and no `--format`, `apply` wrote PNG (`--out-dir d` turned `hero.jpg` into
  `d/hero.png`), and with `-o -`, an `-o` with no extension or an unrecognised one it exited
  `4` (now exit `0`, in the source format); with several inputs it ignored `--format`. Now the same rule applies at one input and at
  many: `--format`, else the output name's extension, else the recipe's `format`, else the
  source's own format. `apply` and `build` write the same bytes for the same recipe and input.
  Output changes for a one-input `apply` that relied on the PNG default; pass `--format png`
  to keep it.

- **`watermark` refuses a mark that would damage the image.** A mark that does not fit
  inside the image (after `--scale`, plus `--margin` on the edges it is anchored to), or a
  fixed-size mark whose visible pixels would cover more than 5 % of it, is now refused
  before anything is drawn. On one input — `watermark`, `apply --recipe` and wasm
  `transform` — that is an `error:` naming the sizes, exit `2`, nothing written. Over several
  inputs, and in `build`, that image is written without the mark (the recipe's other steps
  still apply) with a `warning: … watermark skipped, image written without it: …` line, a
  closing `watermark skipped on K of N images` (on `build`, `, watermark skipped on K` in the
  summary), and exit `0`: a skip is not a failure, and `build` still writes its lockfile.
  `--scale` and `--tile` marks are not held to the 5 %, but a tile must fit. A cached `build`
  re-run does not repeat the skip line (`--no-cache` does).

- **SVG rendering updated to resvg 0.49.** Text in SVGs is now laid out by the maintained
  `skrifa` + `harfrust` font stack instead of `ttf-parser` + `rustybuzz`, which are no longer
  maintained and are now gone from the dependency tree, along with the two advisory
  exceptions they needed. It also picks up resvg's SVG fixes. A hostile SVG with an
  `feComposite` filter (`operator="arithmetic"`) whose region extends past the image no
  longer crashes `crustyimg`; 0.7.1 panicked and wrote no file. Also fixed: filters inside
  rotated or skewed groups, clipping when a filter region is smaller than its input, gradients
  and patterns that inherit `gradientTransform` or `patternTransform` through `href`,
  `text-anchor` combined with `dx`, and nested `<tspan>` baselines under
  `dominant-baseline`. SVGs that use these features render differently from 0.7.1, now as the
  SVG specification describes. The native binary grows by about 440 KB and the WebAssembly
  module by about 21 KB compressed.

### Fixed

- **A text watermark too big for its image is no longer clipped or reduced to a few stray
  pixels.** A run wider than the image lost its right side (`© 2026 crustyimg all rights
  reserved` on a 256 px image wrote `© 2026 crustyimg` flush left), a `--margin` larger than
  the room left was silently ignored, and `--size 200` on a 24 px image changed 6 pixels — all
  at exit `0`. These are now refused (see Changed). A mark that is simply very small or faint
  (`--size 0.01`, `--opacity 0`) is still drawn as asked, even when that leaves no visible
  mark. A recipe `text` step refuses `scale` and `tile = true` at load
  (exit `1`), as the CLI's `--text` already does.

- **With several inputs, `web`, `optimize` and `apply --recipe web` no longer let `-o` pick
  the output format.** `-o` is ignored at several inputs and the template names the files, but
  the format check still read `-o`, so `apply --recipe web a.jpg b.jpg -o x.jpg --out-dir d
  --name-template '{stem}.png'` wrote JPEG bytes into `a.png`, and an unrecognised `-o x.bin`
  wrote AVIF into it. The files now hold the format their names say.

- **`build --watch` no longer rebuilds itself in a loop on Linux.** Its own reads of the
  manifest, recipes and watermark files were reported as changes, so the loop re-ran
  continuously while idle.

- **`build --watch` now rebuilds when a watermark's image or font changes.** A recipe's
  `image` or `font` file was never watched, so editing a logo under `--watch` did nothing
  until a source changed, unless the file happened to sit beside the recipe or among the
  sources. The file's folder is now watched wherever it is, including a file the recipe is
  changed to point at mid-session and a folder created after the watch started.

- **Watermark recipe keys no longer silently fall back to their defaults.** A wrong-typed
  `opacity = "0.5"`, `margin = 5.0` or `tile = "yes"`, or a negative `margin`, used to run
  with the default at exit `0`; it is now refused. `nan`/`inf` are refused on every number
  key — `size = nan` used to drop the watermark entirely and `percent = nan` wrote 1×1
  images, both at exit `0`.

- **Directory and glob inputs now include `.webp` files.** `crustyimg resize photos/ …`
  or `'photos/*.webp'` skipped WebP files — silently in a mixed folder, and with exit `3`
  "input not found" in a folder of only WebP — although a single named `.webp` worked.
  Every batch verb, `apply` and `build` now pick them up. `lint <dir>` now scans `.webp`
  too, so `lint --max-warnings 0` catches an animated WebP in a directory, and a CI job
  linting a tree with WebP assets may see new findings on them.

- **`watermark --size nan`, `--size inf` and `--scale nan` no longer write the image with no
  visible mark.** They exited `0` with the mark missing (or one pixel); they are now refused
  with exit `2` before any file is read, as the same values in a recipe already were.

- **`watermark --text "© crustyimg" --size 100000`, and the same `size` in a recipe, no longer
  crash** (exit `101` in 0.7.1). It is now refused before any text is drawn.

- **A watermark scaled far past the image reports a meaningful refusal.** `--scale 4294967296`
  (or `scale = 4294967296` in a recipe) was refused with a meaningless size,
  `the 4294967295×2147483648 px mark …`. It now reads
  `the scaled mark does not fit inside the W×H px image`.

- **A bad `watermark` flag is now reported before a missing file.** A bad `--size`, `--scale`,
  `--opacity`, `--gravity` or `--color` is reported before a missing `--font` or `--image`
  (exit `2`, was `3`), and before any input is read.

## [0.7.1] - 2026-08-22

### Fixed

- **`resize`, `thumbnail`, `edit`, `watermark` and `web` no longer add an unused alpha
  channel, flatten grayscale to colour, or halve 16-bit input.** Every verb that ran a
  real operation converted the image to 8-bit RGBA and never converted back, so an RGB
  photo came out RGBA, a grayscale scan came out RGB(A), and a 16-bit PNG or TIFF came
  out 8-bit — silently, on the default path, including the flagship `web`. These verbs
  now return the colour type and bit depth you gave them whenever that is lossless.
  A real alpha channel, real transparency and a genuinely colour result are all kept:
  the output is never narrower than the input declared.

- **Resizing now happens in linear light, so downscaled images stop coming out
  wrong.** Every resample — `resize`, `thumbnail`, `web`, and any recipe that
  scales — averaged pixels in gamma-encoded sRGB, which is not a linear space, so
  the averages were wrong: fine detail shifted in brightness and high-contrast
  edges darkened. Scored against an independent reference renderer on the same
  images, a synthetic high-contrast case goes from **−63.85 to 100.00**, a
  flat-colour graphic from **70.45 to 100.00**, and a photograph from **84.45 to
  99.41** (SSIMULACRA2, where 100 is a perfect match); mean brightness error against
  that reference is now **0.000000** on all three. Soft edges over transparency were
  affected too — worst-case error there drops from **27/255 to 0**. The cost is
  speed: `resize` itself is **3.8× slower** (169 → 649 µs on a small image), which
  is **1.5–2.5× end to end** once decode and encode are counted. Output bytes change
  for every resize.

- **`convert`/`web`/`optimize` now warn on stderr for every format that cannot hold a
  >8-bit source, not only JPEG and lossy WebP.** Lossless WebP, BMP, and AVIF have no
  16-bit mode either and were silently narrowing a 16-bit source to 8 bits with no
  diagnostic — the exact defect the JPEG/lossy-WebP warning was meant to catch, on
  three more formats. PNG and TIFF hold the full depth and stay silent, as before. GIF
  and ICO stay unwarned too, for unrelated reasons: GIF already rejects a >8-bit source
  outright with a clear error rather than narrowing it silently, and ICO has a
  pre-existing round-trip defect of its own (tracked separately) that a depth warning
  would only misdescribe.

- **`web`/`optimize`'s reported SSIMULACRA2 score no longer claims a perfect match when
  it can't see the change that just happened.** The score is computed on 8-bit
  renderings, so a 16-bit source re-encoded to one of the formats above could read
  `ssim 100.0` — a "pixel-perfect" verdict at the exact moment half the depth was
  thrown away. The line now says so: `ssim 100.0 (8-bit comparison; source was
  16-bit)`, on the default summary, `--explain human`, and `--explain json`/`--json`
  alike (the JSON gains an additive `ssim_source_depth` field, present only then).
  No output bytes change; this is a reporting fix only.

- **Animated GIF, APNG and animated WebP are never silently flattened.** Feeding
  an animation to `optimize`/`web` kept the first frame, threw away the rest, and
  reported the loss as a large size win with a perfect quality score — and `lint`
  recommended the command that did it. These verbs now refuse to discard frames
  silently; `lint` no longer suggests a flattening command for an animated input.

- **`optimize` no longer hands back a file bigger than the one you gave it.** On
  its most natural invocation against an already-compressed source, it could
  return an output larger than the input while reporting success. It now keeps the
  source when nothing it can produce is smaller.

- **`meta set` no longer emits a Content Credentials manifest that validates as
  TAMPERED.** Editing metadata on a file carrying C2PA credentials kept the
  manifest and invalidated it, which attributes a forgery to the file's signer —
  strictly worse than dropping the credentials. Handled honestly now.

- **`build` warns on a truncated JPEG, exactly as `apply` does.** `apply --recipe
  web` warned that a truncated JPEG had decoded only partially; `build` on the
  identical input was silent, so moving from one to the other quietly lost the
  warning.

- **`optimize`/`web`/`apply --recipe web`/`build` no longer ship an SVG, HEIC, or RAW
  source's raw bytes under a raster label they never produced.** For these three
  families, `optimize`'s auto-decide passthrough (no candidate beats the source on
  bytes) could ship the ORIGINAL file — vector XML, a HEIF container, or a whole
  camera-RAW container — labeled `png`/`jpeg` because the source's format is a
  stand-in the decoder adopts (there is no `ImageFormat::Svg`/`Heic`, and a RAW
  file's format names its extracted *preview*, not the container on disk). Piped
  through stdin this wrote XML into a `.jpg`. Now the smallest correct re-encode
  ships instead, honestly reported as larger when it is.

### Changed

- **Output bytes change for these verbs, in both directions — and that is the point.**
  Measured on 32×32 gradients: an 8-bit RGB source through `edit --invert` is
  **1,580 → 1,323 B (−16.3 %)**; an 8-bit grayscale source **2,705 → 906 B (−66.5 %)**;
  a 16-bit grayscale source **2,511 → 2,075 B (−17.4 %)** *and* keeps its 16 bits.
  A **16-bit colour source gets materially bigger** — `edit --invert`
  **1,644 → 3,510 B (+113.5 %)**, `resize --max 16` **566 → 895 B (+58.1 %)** — because
  the previous output had thrown half the data away. That is restored fidelity, not
  bloat. If you feed 16-bit sources to a web pipeline and want the old size, convert to
  8-bit explicitly, or target a lossy format (JPEG and lossy WebP are 8-bit only, and
  now say so on stderr instead of downgrading silently).

- **AVIF output no longer depends on the machine's core count, and gets smaller.**
  The encoder split every AVIF into as many tiles as the building machine had CPU
  cores — a 4-core laptop and a 32-core CI box could emit different bytes for the
  same input — without any speed benefit, since the encode itself has always run on
  a single thread. It now always *asks for* one tile — an image too large for a
  single AV1 tile is still split, but by its own dimensions rather than by the
  machine — and on content that fits in one, measured on a 14-core host,
  `photo_forest_cc0.jpg` at the default quality goes **100,344 → 98,847 B (−1.5 %)**
  and a flat-colour graphic goes **1,272 → 860 B (−32.4 %)**, for a wall-clock
  difference within a few percent either way, because tiling costs compression
  proportionally more on simple/graphic content.

- **Reproducible builds: regenerate your `*.build.lock` once for this release.** This is
  a byte-changing release for the pixel pipeline — including the AVIF change above —
  and the changes are deliberately batched so you pay the migration once rather than
  per fix. `build --check` / `--frozen` will report drift against a lockfile recorded
  before it; re-run `build` to regenerate. The build cache key already includes the
  crate version, so old and new renders cannot collide — nothing to clear by hand.

- **`optimize --explain`'s `--json` `source_format` reports the real container**
  (`"svg"` / `"heic"` / `"raw"`) for these three families, instead of the raster
  stand-in it used to report. The `crustyimg.optimize.explain/v1` schema is
  unchanged; only this field's value set widens.

## [0.7.0] - 2026-08-10

A correctness release. Several commands were returning the wrong file — a much
larger one, a sideways one, or none at all — on ordinary inputs. If you use
`web`, `convert`, `resize`, `thumbnail`, `responsive`, `edit` or `build`, the
output for the same command and input may change, and in each case the new
output is the correct one. Also opens RAW files in the browser demo.

### Added

- **RAW files open in the browser demo.** Drop a `.dng`, `.cr2`, `.nef` or
  `.arw` on the demo page and it extracts the camera's embedded preview, the
  same way the CLI does. Previews above 60 megapixels are declined with a note
  pointing at the CLI, rather than risking the tab on a decode a phone may not
  survive.

### Changed

- **Every command that re-encodes pixels now applies EXIF orientation.** This is
  a **behavior change**. `convert`, `resize`, `thumbnail`, `responsive` and
  `edit` previously discarded the orientation tag without applying the rotation
  it described, so a phone photo came out sideways — and `resize --max` applied
  the bound to the wrong edge, so the output was also the wrong size. They now
  rotate the pixels first, matching what `web`, `optimize` and `auto-orient`
  already did. For an image carrying a rotation tag, output dimensions will
  differ from previous releases. Images with no orientation tag, or the default
  one, are unaffected and produce byte-identical output.
- **`edit --save-recipe` now records the auto-orient step.** Recipes saved by
  `edit` gained an explicit `auto-orient` step, so replaying one with `apply`
  reproduces what `edit` did. Previously the replay could differ from the
  original on any image carrying a rotation tag.
- **A truncated JPEG now says so.** Decoding one still succeeds — every image
  viewer tolerates a partial JPEG, and so does crustyimg — but it now prints a
  warning to stderr instead of handing back a partially-grey image silently. The
  exit code is unchanged.

### Fixed

- **Downscaling no longer turns a graphic into a much larger file.** Dithered
  and halftoned images — scans, print artifacts, archival material — were being
  classified from the *resized* image rather than the original, so `--max` could
  flip an image's content type and route it to lossy AVIF. One 45 KB halftone
  came back at 845 KB, 18.5 times larger and visibly degraded, through the
  default `web` path with no flags. Content is now judged from the source image,
  so the same file is classified the same way at every size.
- **Photographs are no longer mistaken for graphics.** A black-and-white frame
  or a photo whose metadata had been stripped could trip the palette-graphic
  test and come out as a lossless file many times larger than a correct lossy
  encode. High-detail images are now always treated as photographs.
- **`build` can run the recipes crustyimg ships with.** A manifest target bound
  to `web`, `gallery` or `product` failed outright with `unknown operation
  'optimize'`. It now runs them, picking the output format the same way
  `apply --recipe` does — or honouring the format when the target's name
  template names one.
- **The wasm `transform()` binding can run them too.** The same defect on the
  browser and npm surface: handing `transform()` a bundled `web`, `gallery` or
  `product` recipe failed with `unknown operation 'optimize'`, although the
  README points readers at exactly that. It now runs the recipe and encodes to
  the format the caller asked for. The browser demo was never affected — it
  builds its own recipe — and a recipe without the terminal `optimize` step,
  which is the shape the demo sends, produces byte-identical output to before.
- **`docs/data-model.md`'s example recipe used operations that do not exist.**
  Three of its five steps would have failed. Rewritten against the real
  operations, and a test now keeps it that way.

### Security

- No advisories. Hostile and malformed inputs — truncated, zero-byte,
  mislabelled, and decompression bombs — are now driven against a committed
  corpus on every build, on both the CLI and the WebAssembly library. None hangs,
  panics or exhausts memory; each produces a clear message and a documented exit
  code.

---

## [0.6.0] - 2026-07-24

A small release with one behavior change: AVIF now works out of the box. Also
adds published benchmarks and the WebAssembly library on npm.

### Added

- **`crustyimg-wasm` on npm** — the engine compiled to WebAssembly, installable
  with `npm install crustyimg-wasm`. It runs client-side in the browser or in
  Node: no native addon, no postinstall build step, and no dependencies. Same
  engine as the CLI, so a recipe behaves the same in both.
- **`BENCHMARKS.md`** — an equal-quality comparison against sharp, ImageMagick,
  `@squoosh/cli`, and cwebp over real photographs, with the machine, the pinned
  tool versions, and the exact commands stated so you can check it. Every tool's
  output is scored with the same perceptual metric rather than compared at
  whatever quality it happened to produce. crustyimg is neither the smallest nor
  the fastest, and the document says where it loses and why. Re-run it on your
  own images with `just bench-compare --corpus /path/to/photos`.

### Changed

- **AVIF encode is now in the default build.** Every distributed binary
  (Homebrew, the Releases-page downloads, the shell/PowerShell installers,
  and a plain `cargo install crustyimg`) now includes the AVIF encoder with
  no extra flag — previously it needed a `--features avif` build from
  source. This is a **behavior change**: `web` and `optimize` can now pick
  AVIF for lossy-family photos where they couldn't before, so upgrading may
  change the output file for the same command and input. A
  `--no-default-features` (lean) build still leaves AVIF out.

### Fixed

- The README quoted a median saving of 98%; re-measuring the same corpus with
  the same command gives 97%. Corrected.

---

## [0.5.0] - 2026-07-20

A large release: a faster, smarter default engine and the `web` flagship command,
broad new input-format support, a reproducible incremental build system, a
WebAssembly build with a client-side browser demo, and a frozen CLI surface.

**This release has breaking CLI changes.** While the version is `0.x`, a minor bump
may rename or remove commands — see Removed and Changed before upgrading.

### Added

- **`web`** — make an image web-ready in one command: downscale, re-encode to the
  smallest modern format that beats the downscaled image (AVIF for photos, lossless
  WebP or PNG for graphics), strip metadata, auto-orient, and report an SSIMULACRA2
  quality score. Size-insensitive — a 24 MP photo is about as fast as a small one.
- **Declarative, reusable recipes** — `apply --recipe` with bundled `web`, `gallery`,
  and `product` recipes; tune settings on one image, save the recipe, and replay it
  across a batch. The same recipe file runs in the browser via the WebAssembly build.
- **New input formats, pure Rust and on by default** — AVIF decode, SVG rasterize,
  and RAW embedded-preview extraction (reads `.DNG`/`.CR2`/etc. by pulling the
  embedded JPEG preview, not a full RAW develop). HEIC decode is available behind an
  off-by-default `heic` feature (system libheif, local builds only).
- **`crustyimg build`** — a declared, incremental build from a `crustyimg.build.toml`
  manifest, with a content-addressed cache and `--watch`. A no-change re-run is a full
  cache hit that skips every decode/encode; `--no-cache` bypasses it.
- **`optimize --verify`** — opt in to computing the SSIMULACRA2 score for a run
  (added to the JSON report as `ssim`).
- **Machine-readable output** — `--json` and `--timing` on `optimize`/`web`/`apply`,
  `lint --format json`, and a committed offline benchmark (`just bench`, `--corpus`).
- **WebAssembly build** — the pure-Rust engine compiles to wasm. A client-side demo
  (drop an image, convert to AVIF, read the score — entirely in your browser, nothing
  uploaded) runs at https://jysf.github.io/crustyimg/.
- **CI integration** — two GitHub Actions wrap the binary: `jysf/setup-crustyimg`
  (install in CI) and `jysf/crustyimg-action` (lint or optimize with inline PR
  annotations).

### Changed

- **The default optimization is now fast and AVIF-aware.** The default decision does a
  single fixed-quality encode to the smallest modern format that beats the source,
  with a first-class "kept, already optimal" passthrough — instead of the slower
  quality search that ran by default before.
- **`optimize` is now a keep-dimensions byte primitive** — best format at good quality,
  never larger than the source. The perceptual and byte-budget searches are opt-in via
  `--target` / `--ssim` / `--max-size`.
- **Metadata commands moved into a `meta` group** — `strip` → `meta strip`, `clean` →
  `meta clean`, `copy-metadata` → `meta copy`, `set` → `meta set`. (`auto-orient` stays
  top-level.)
- **Dependency requirements use caret ranges instead of exact pins**, so crustyimg is
  friendlier to depend on as a library; reproducible builds come from the committed
  `Cargo.lock` (use `cargo install --locked`).

### Removed

- **`shrink`** — its behavior is folded into `web` (and upgraded with AVIF).

### Fixed

- The metadata write path corrupted numeric EXIF tags (orientation, GPS) on big-endian
  input; the writer now preserves the input's byte order.
- AVIF decode: a data race under load and an empty-stream abort, both fixed.
- `web`'s "never larger than the source" guarantee is now reconciled with the
  downscaled baseline.

### Security

- Peak decode memory is bounded before allocation by a declared-pixel budget, and a
  hardening pass tightened decode limits and error handling.

---

## [0.4.0] - 2026-07-06

Image **linting** (PROJ-004). `crustyimg lint` is a format-aware, no-URL,
per-file CI linter for an image asset tree ("clippy for image assets"): it flags
privacy / format / size / colorspace problems, names a runnable `crustyimg` fix
for each, and exits `7` on an error finding. Plus a GitHub Actions on-ramp. Zero
new default dependencies; the default build stays pure-Rust / zero-system-deps.

### Added

- **`crustyimg lint [PATHS]…`** — a read-only, advisory image-asset linter:
  source-resolution fan-out (globs / dirs / files, non-images skipped), a
  `Rule` / `Finding` / `Severity` framework, grouped-by-file output, and
  CI-native exit codes (`0` clean · `7` error finding · `2` usage · `3` no
  inputs) reusing the exit-7 `CheckFailed` gate.
- **Rule catalog** (each names a runnable fix): `privacy/gps-metadata-leak`,
  `privacy/camera-metadata`, `orient/orientation-not-baked`,
  `size/oversized-bytes`, `size/truncated-or-corrupt`,
  `dims/oversized-dimensions`, `color/wrong-colorspace`, `color/missing-icc`,
  `color/unexpected-icc`, `format/animated-gif`.
- **`.crustyimg-lint.toml` config** (auto-discovered): ruff-style
  `select` / `ignore` + `per-file-ignores`, eslint-style per-rule severity,
  per-glob `[[budget]]`, and a savings threshold; plus the CLI flags
  `--config` / `--no-config` / `--select` / `--ignore` / `--max-warnings` /
  `--max-intended-width` / `--savings-threshold`.
- **`lint --format json|sarif`** — hand-rolled reports, no new dependency: a
  stable `crustyimg.lint/v1` JSON report and SARIF 2.1.0 for GitHub
  code-scanning (`github/codeql-action/upload-sarif`).
- **CI on-ramp:** the [`setup-crustyimg`](https://github.com/jysf/setup-crustyimg)
  and [`crustyimg-action`](https://github.com/jysf/crustyimg-action) GitHub
  Actions (their own repos), a `.pre-commit-hooks.yaml` hook, and a
  `just lint-images` recipe — drop image linting into any CI in three lines.

---

## [0.3.1] - 2026-07-06

Dependency-hygiene patch: no user-facing behavior change.

### Security

- Bumped `crossbeam-epoch` 0.9.18 → 0.9.20 to clear **RUSTSEC-2026-0204** — an
  invalid pointer dereference in its `fmt::Display` impl for `Atomic`/`Shared`
  on a null pointer. It reaches crustyimg only as a deep transitive of
  `rayon`/`ravif` and is never `Display`-formatted, so real exposure was nil;
  this restores a green `cargo deny` supply-chain gate.

---

## [0.3.0] - 2026-07-06

The optimization engine (PROJ-002). `optimize` now looks at the image and picks
the best output format for you — the "local `f_auto`" — and explains why. Built
on a new shared image-analysis layer. Zero new default dependencies; the default
build stays pure-Rust / zero-system-deps.

### Added

- **`optimize` auto-decides the output format** (the "local `f_auto`"). With no
  `--format`, it analyzes the image, shortlists up to three candidate formats,
  drives the existing SSIMULACRA2 perceptual search (or the `--max-size` byte
  budget) across them, and ships the smallest artifact that beats the source —
  never a larger file (SPEC-048).
- **`optimize --profile <web|docs|preserve>`** selects the bias: `web` (default)
  auto-picks the format; `docs` widens the lossless/crisp-text bias; `preserve`
  keeps the input's format (the previous behavior) (SPEC-048).
- **`optimize --explain` / `--explain=json`** print an auditable trace of the
  decision — detected features, class, every candidate tried
  (format/quality/bytes/met-target), the winner, and the savings — human-readable
  to stderr or JSON to stdout (schema `crustyimg.optimize.explain/v1`) (SPEC-049).
- A new internal **image-analysis layer** (`src/analysis/`): a computed-once
  `Analysis` context (histogram, entropy, edge density, alpha coverage, capped
  unique-color count, dominant color) plus deterministic, no-ML classification
  (photograph / graphic-logo / icon / document / ui-screenshot) that biases the
  format decision (SPEC-046, SPEC-047).

### Changed

- **`optimize`'s default now auto-decides the output format** instead of
  preserving the input format — e.g. a photographic PNG may be shipped as a
  smaller JPEG or WebP. Pass `--profile preserve` (or pin `--format` / `-o
  <ext>`) for the previous format-preserving behavior. The chosen format and
  savings are always reported on stderr (silence with `--quiet`). **Breaking**
  for scripts that relied on `optimize` keeping the input format.

### Notes

- AVIF appears as an auto-decision candidate only in `--max-size` (byte-budget)
  mode and only when built with `--features avif` — it has no decoder, so it
  cannot be perceptually scored (DEC-020).
- Indexed/lossy-PNG output is still deferred (it needs a permissive quantizer);
  few-color graphics use lossless WebP in the interim.

---

## [0.2.1] - 2026-07-05

Maintenance release: dependency currency + a scheduled advisory audit. No
user-facing behavior change.

### Changed

- Updated the `fast_image_resize` SIMD resize backend 5.5.0 → 6.0.0 and
  `indicatif` 0.18.4 → 0.18.6. Resize output and behavior are unchanged
  (PATCH-003).

### Security

- Added a weekly scheduled `cargo-deny` advisory audit
  (`.github/workflows/scheduled-audit.yml`) so newly-published RustSec
  advisories against existing dependencies are caught between commits, not just
  on push (PATCH-003).

---

## [0.2.0] - 2026-07-05

Dependency-hygiene release. The advisory-bearing dependencies behind the three
accepted `deny.toml` ignores were eliminated **at the source** (behavior-preserving
swaps), and the `--help` text was cleaned up for end users. `cargo deny` now carries
a single documented residual ignore, down from three.

### Changed

- `--help` text now reads for end users: internal stage/spec/decision references
  and stale "stub"/"placeholder" wording were removed from command and option
  descriptions (PATCH-002).
- Text-watermark glyph rasterization now uses `skrifa` + `zeno` (the Google
  `fontations` stack) instead of `ab_glyph`. Behavior-preserving — same rendered
  output, minus legacy `kern`-table kerning (a nil change for the bundled font)
  (SPEC-044).
- EXIF writing (`set`, `clean --gps`) now uses an in-house binary TIFF-IFD writer
  instead of `little_exif`. Behavior-preserving, and the parser is hardened against
  malformed/untrusted EXIF (bounds-checked, no panics) (SPEC-045).

### Removed

- Dropped the `ab_glyph`, `ttf-parser`, `little_exif`, `quick-xml`, and `brotli`
  dependencies from the tree.

### Security

- Eliminated three `deny.toml` advisory ignores at the source:
  **RUSTSEC-2026-0192** (`ttf-parser`, unmaintained) via the `skrifa`+`zeno` swap,
  and **RUSTSEC-2026-0194** / **-0195** (`quick-xml` memory-DoS) via the in-house
  EXIF writer. One documented ignore remains — **RUSTSEC-2024-0436** (`paste`, an
  unmaintained build-time proc-macro reached only via `rav1e`/`avif`; no upstream
  fix; revisit when `rav1e` drops `paste`).

---

## [0.1.1] - 2026-07-04

### Fixed

- `--out-dir` now creates the target directory (and parents) if missing,
  consistently across all batch commands; genuine creation failures return a
  clear error. Output-name path/symlink guards unchanged (DEC-035).

---

## [0.1.0] - 2026-07-03

This is the initial MVP release: a single static Rust binary that turns image
prep from *guess-a-quality-knob* to *declare-an-intent*. Zero system dependencies
by default; all formats handled in pure Rust.

### Added

**Inspect and view**
- `view <INPUT>` — display an image directly in the terminal via `viuer` (the
  `display` feature is on by default; headless builds omit it with
  `--no-default-features`).
- `info <INPUT> [--exif] [--json]` — print dimensions, format, file size on disk,
  color type, bit depth, alpha presence, and ICC/EXIF presence. `--exif` dumps EXIF
  tags; `--json` emits machine-readable output to stdout.

**Geometry / transform**
- `resize <INPUT...>` — resize with a SIMD backend in six modes: `--max` (long-edge
  bound, never upscales), `--exact WxH`, `--percent P`, `--fit WxH` (letterbox,
  never upscales), `--cover WxH` (fill box, may upscale), `--fill WxH`
  (cover + center-crop to exact dimensions). Batch-ready with `--out-dir`.
- `thumbnail <INPUT...> [--size N] [--square]` — convenience resize: bounds the
  longest edge to N (default 256), or produces an exact N×N square via cover +
  center-crop.
- `shrink <INPUT...>` — optimize for web: resize to a long-edge bound (default 1600),
  re-encode at quality 80, drop metadata. Accepts `--target
  visually-lossless|high|medium` or `--ssim <0-100>` for perceptual auto-quality
  (binary-searches SSIMULACRA2; see below), or `--max-size <KB/MB>` for a byte
  budget with automatic dimension-reduction fallback.
- `convert <INPUT...> --format FMT` — pure re-encode to another format with no pixel
  transform. Supports all core formats plus WebP (default build) and AVIF (opt-in
  feature). `--max-size <SIZE>` fits the output under a byte budget for every format.
- `auto-orient <INPUT...>` — bake the EXIF orientation into pixels and clear the tag,
  fixing the common silent-rotation bug. A no-op when no orientation tag is present.

**Optimize, diff, and responsive web delivery (STAGE-009)**
- `optimize <INPUT...>` — one-command web prep: auto-orient + strip metadata +
  perceptual visually-lossless re-encode in a single pass. The "just make this
  web-good" default.
- `diff <A> <B> [--fail-under N] [--json]` — compute an SSIMULACRA2 perceptual
  similarity score between two images. `--fail-under N` turns it into a CI
  visual-regression gate: a score below N exits with code 7 (distinct from a
  runtime error), so CI can tell "regression detected" from "couldn't run".
- `responsive <INPUT> --widths W1,W2,… --out-dir DIR [--formats …]` — generate a
  width × format responsive image set and print a paste-ready `<picture>`/srcset
  HTML snippet to stdout.

**Perceptual auto-quality and byte budgets (STAGE-008)**
- SSIMULACRA2-driven quality search: binary-searches the encoder quality against a
  perceptual target — the smallest file that still clears a visual quality level.
  Available via `--target visually-lossless|high|medium` or `--ssim <score>` on
  `shrink` and `optimize`.
- Byte-budget mode (`--max-size <SIZE>`) on `shrink` and `convert`: lowers quality
  first, then progressively downscales dimensions as a fallback when quality alone
  cannot meet the budget. Works for every output format, including lossless ones.
- Modern formats: **WebP** is the pure-Rust default (lossless; lossy via opt-in
  `webp-lossy` feature); **AVIF** is a pure-Rust opt-in feature (`--features avif`,
  via `ravif`). Both are available as output targets for all quality/budget modes.

**Compositing and text overlays (STAGE-004 / SPEC-029-030)**
- `watermark <INPUT...> --image LOGO [--gravity G] [--opacity O] [--scale S]
  [--margin M] [--tile]` — overlay an image watermark at a compass gravity anchor
  (default `southeast`); supports tiling, opacity, and proportional scaling.
- `watermark <INPUT...> --text STRING [--font PATH] [--size N] [--color HEX]` —
  rasterize text (via `ab_glyph`) and composite it as an overlay. Default font is
  the bundled BSD-3 Go font.

**Metadata lane — container-level ops, no pixel re-encode (STAGE-004)**

All four commands operate on the image container directly — pixels are never
re-decoded, so privacy ops carry no quality cost and no recompression.

- `strip <INPUT...>` — remove all container metadata (EXIF/IPTC/XMP/ICC). Supports
  JPEG and PNG.
- `clean <INPUT...> --gps` — selectively remove GPS/location tags while preserving
  all other metadata (orientation, copyright, ICC). Supports JPEG and PNG.
- `set <INPUT...> [--artist S] [--copyright S] [--description S]` — write named
  EXIF tags, creating a fresh EXIF block when the input has none.
- `copy-metadata --from SRC --to DST` — copy EXIF + ICC from one image onto another
  without touching pixels or XMP. JPEG only in v1.
- Default drop-GPS policy on all pixel-lane encodes (`--keep-gps` to opt out).

**Recipes and parallel batch (STAGE-005)**
- `edit <INPUT> [--auto-orient] [--resize-max N] [--invert] [--save-recipe FILE]` —
  chain an ordered op list on a single image in one decode→ops→encode pass. Ops
  apply in a fixed canonical order regardless of flag order, so the result is
  deterministic. `--save-recipe FILE` serializes the chain to a TOML recipe.
- `apply --recipe FILE <INPUT...> [--out-dir DIR] [-j N]` — replay a saved recipe
  across a file, glob, or directory in parallel (rayon, `-j N` bounds workers) with
  an `indicatif` progress bar on stderr. The recipe that tuned one image runs
  unchanged across thousands. Per-input failures are summarized and exit with
  code 6; other inputs still write.
- Recipe round-trip is byte-pinned: `edit` output equals `apply`-of-the-saved-recipe
  output on the same input.

**Global options and exit-code contract**
- Global flags across all subcommands: `--output / -o`, `--out-dir`, `--format`,
  `--quality / -q`, `--verbose / -v`, `--quiet / -Q`, `--yes / -y`, `--keep-gps`,
  `--jobs / -j`.
- Stdin/stdout piping: `-` as input or output keeps diagnostic output on stderr so
  pipes stay clean.
- Typed exit codes: 0 success, 1 runtime error, 2 usage error, 3 input not found,
  4 unsupported format/codec not built, 5 output write refused, 6 partial batch
  failure, 7 check/gate not satisfied.
- `completions <bash|zsh|fish|powershell|elvish>` — print a clap-generated shell
  completion script to stdout (e.g. `crustyimg completions zsh > _crustyimg`).

### Security

- **Decode resource limits** — every image load is bounded via `image::Limits`:
  per-dimension ≤ 65 535 px, decoded allocation ≤ 512 MiB. Decompression bombs and
  forged-dimension inputs are rejected with a typed error (exit 1) before pixels are
  produced; never a panic or OOM.
- **Recipe resource limits** — untrusted recipe files over 64 KiB or with more than
  1024 steps are rejected before being read into memory.
- **Resize output cap** — a resize whose output buffer would exceed 512 MiB (upscale
  bomb via exact/percent/cover/fill, from CLI or recipe) is rejected before
  allocation.
- **Path and symlink guards** — `..`, separator characters, and absolute paths in
  output names are rejected; symlinked destinations are refused even with `--yes`.
- **Supply-chain CI** — `cargo deny check` (advisories, bans, sources, licenses)
  runs in CI on every push.
- A recorded threat model (`SECURITY.md`) maps each untrusted-input surface to its
  mitigation and the spec/decision that built it; an adversarial review over the
  cumulative diff found no unresolved finding.

---

[Unreleased]: https://github.com/jysf/crustyimg/compare/v0.8.2...HEAD
[0.8.2]: https://github.com/jysf/crustyimg/compare/v0.8.1...v0.8.2
[0.8.1]: https://github.com/jysf/crustyimg/compare/v0.8.0...v0.8.1
[0.8.0]: https://github.com/jysf/crustyimg/compare/v0.7.1...v0.8.0
[0.7.1]: https://github.com/jysf/crustyimg/compare/v0.7.0...v0.7.1
[0.7.0]: https://github.com/jysf/crustyimg/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/jysf/crustyimg/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/jysf/crustyimg/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/jysf/crustyimg/compare/v0.3.1...v0.4.0
[0.3.1]: https://github.com/jysf/crustyimg/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/jysf/crustyimg/compare/v0.2.1...v0.3.0
[0.2.1]: https://github.com/jysf/crustyimg/releases/tag/v0.2.1
[0.2.0]: https://github.com/jysf/crustyimg/releases/tag/v0.2.0
[0.1.1]: https://github.com/jysf/crustyimg/releases/tag/v0.1.1
[0.1.0]: https://github.com/jysf/crustyimg/releases/tag/v0.1.0
