# Bundled recipes

A **recipe** is an ordered pipeline of image operations saved as TOML, optionally with the
output format and quality it should write. Tune it once,
replay it across a whole tree in parallel, and get the same bytes every time.

The three files here are compiled into the binary, so you can call them **by name** with
no file on disk:

| Name | Long edge | Pipeline | For |
|---|---|---|---|
| [`web`](web.toml) | 2048px | auto-orient → resize → optimize | The general web-prep default |
| [`gallery`](gallery.toml) | 2560px | auto-orient → resize → optimize | Full-bleed gallery / lightbox images |
| [`product`](product.toml) | 1600px | auto-orient → resize → optimize | Product cards, catalogue thumbnails |

```sh
crustyimg apply --recipe web *.jpg --out-dir out/ -j 8
```

The final `optimize` step picks the smallest modern format that beats the resized image —
AVIF for photos, lossless WebP/PNG for graphics — and reports the SSIMULACRA2 score.

> Because these recipes **resize**, a source already below the long-edge bound can come out
> larger than the original. That is reported plainly, never hidden. To keep the original
> dimensions with a never-bigger guarantee, use `crustyimg optimize` instead.

## Name or path

`--recipe <arg>` is tried as a **file path first**; only if no such file exists does it fall
back to the bundled names. So a local `web.toml` in your working directory unambiguously
shadows the bundled `web`, and existing path-based invocations keep working unchanged.

```sh
crustyimg apply --recipe web      *.jpg --out-dir out/   # bundled
crustyimg apply --recipe ./web.toml *.jpg --out-dir out/ # your file, explicitly
```

An argument that is neither a readable file nor a known bundled name exits `3`.

## Writing your own

The quickest route is to tune on one image and let `edit` write the recipe:

```sh
crustyimg edit hero.jpg --auto-orient --resize-max 1600 --save-recipe mine.toml
crustyimg apply --recipe mine.toml *.jpg --out-dir out/ -j 8
```

The round trip is **byte-stable** — replaying the saved recipe reproduces the `edit` output
byte for byte, so a recipe reviewed in a PR is exactly what runs in CI.

A saved recipe always starts with an `auto-orient` step, wherever `--auto-orient` is typed. `edit`
then records the other ops it exposes (`--resize-max`, `--invert`, `--crop`, `--rotate`, `--flip`, `--pad`, `--trim`)
in the order you typed them; a pixel `--crop` or a border `--pad N` is saved as fractions of the image at that step, so a replay scales them with the image (a 7 px border saved from a 60 px long edge replays as 14 px on a 120 px one). For
anything else — a watermark, an output format, or the terminal
`optimize` step the bundled recipes end in — write the TOML directly:

```toml
version = "1"
name = "avatar"
description = "Square 256x256 avatar, then modernize."

[[step]]
op = "auto-orient"

[[step]]
op = "resize"
mode = "fill"
width = 256
height = 256

[[step]]
op = "optimize"
```

### File format

| Key | Notes |
|---|---|
| `version` | Required. `"1"`, or `"2"` to use `format` or `quality`. Any other value is refused (exit `1`). |
| `name`, `description` | Optional, for humans. |
| `format` | Optional, needs `version = "2"`. The output format: `png`, `jpeg` (or `jpg`), `gif`, `bmp`, `tiff`, `ico`, `webp`, `avif`. |
| `quality` | Optional, needs `version = "2"`. Encoder quality, an integer `0`–`100`, for formats that take one. |
| `[[step]]` | One per operation, applied in file order. |

Operations available in a recipe:

| `op` | Params |
|---|---|
| `auto-orient` | none — bakes EXIF orientation into pixels, clears the tag |
| `resize` | `mode` + its params (below) |
| `invert` | none |
| `identity` | none — a no-op |
| `watermark` | an `image` or `text` mark and its placement (below) |
| `crop` | `x`, `y`, `width`, `height` as fractions of the image, or `aspect` + `gravity` + `orientation` (below) |
| `rotate` | `angle`, a multiple of 90 from -360 to 360, clockwise (below) |
| `flip` | `axis`, `horizontal` or `vertical` (below) |
| `pad` | `aspect` + `gravity` + `orientation`, or `border`, and a required `color` (below) |
| `trim` | an optional `color` and `tolerance` (below) |
| `optimize` | none — **terminal only**; picks the smallest modern format and scores it |

`resize` modes:

| `mode` | Required params | Behavior |
|---|---|---|
| `max` | `width` | Bound the long edge. Never upscales. |
| `fit` | `width`, `height` | Fit inside the box, keeping aspect. |
| `fill` | `width`, `height` | Scale to cover the box, then crop to exactly `width`×`height`. |
| `cover` | `width`, `height` | Scale to cover the box, **no crop** — one dimension usually exceeds it. May upscale. |
| `exact` | `width`, `height` | Resize to exactly `width`×`height`, ignoring aspect. |
| `percent` | `percent` | Scale by a percentage. |

`optimize` is only valid as the **last** step — it produces encoded bytes and a format
choice, not a transformed image. Anywhere else it is rejected as `unknown operation
'optimize'` (exit `1`) rather than silently reordered. A trailing `optimize` is also what
makes `apply --recipe web` identical to the `web` verb, and what `--json` reports on.

### Output format and quality

A `version = "2"` recipe can say what it writes:

```toml
version = "2"
name = "card"
format = "webp"
quality = 80

[[step]]
op = "resize"
mode = "max"
width = 1200
```

`apply --recipe` (at one input or many) and `build` both honour it and write the same bytes.
On `apply --recipe` the flags still win, in this order:

1. `--format`;
2. the extension of `-o`, or of a `--name-template` (`'{stem}.png'` writes PNG);
3. the recipe's `format`;
4. otherwise the source's own format.

On `build`, the order is: the extension of the target's `name` (`name = "{stem}.png"` writes
PNG), then the recipe's `format`, then the source's own format. `build` refuses `--format` (exit `2`).

`-q` wins over the recipe's `quality`. On a recipe that ends in `optimize`, a `format` pins the
encode and the automatic choice is skipped. A `version = "1"` recipe that sets either key is
refused when it loads, exit `1`:

```text
error: recipe field 'format' requires `version = "2"` (found version "1")
```

crustyimg 0.7.1 and earlier cannot read a recipe that sets `format` or `quality`. Leave both out,
and keep `version = "1"`, for a recipe older binaries must run.

### The `watermark` step

A `watermark` step sets exactly one of `image` (a logo file) or `text`:

```toml
version = "1"

[[step]]
op = "resize"
mode = "max"
width = 1600

[[step]]
op = "watermark"
image = "logo.png"
gravity = "southeast"
opacity = 0.8
margin = 16

[[step]]
op = "watermark"
text = "© Studio"
size = 24
color = "ffffffcc"
gravity = "southwest"
margin = 16
```

| Key | Mode | Value |
|---|---|---|
| `image` | image | Path to the overlay file. |
| `text` | text | The text to draw. |
| `font` | text | Path to a TTF/OTF font file. Optional; the bundled font is used without it. |
| `size` | text | Font size in pixels, a finite number `> 0` and `<= 1024`. Default `32`. |
| `color` | text | Hex `RRGGBB`, `#RRGGBB` or `RRGGBBAA`. Default `ffffff`. |
| `gravity` | both | `center`, `north`, `south`, `east`, `west`, `northeast`, `northwest`, `southeast` or `southwest`. Default `southeast`. |
| `opacity` | both | Above `0`, up to `1.0`. Default `1.0`. `0` is refused: to leave images unmarked, remove the step. |
| `margin` | both | Pixels from the anchored edges, a whole number `>= 0`. Default `0`. |
| `scale` | image only | Overlay width as a fraction of the image's width (`0.1` = a tenth), aspect kept. A finite number `> 0`. Without it the overlay keeps its own size. |
| `tile` | image only | `true` repeats the overlay across the image. Default `false`. |

- `image` and `font` paths are read from the **directory you run crustyimg in**, not the
  recipe's folder.
- A step with both `image` and `text`, or neither, is refused when the recipe loads (exit `1`).
- An `image` or `font` file that cannot be read stops the run before anything is written
  (exit `1`), naming the step and the file.
- `build` caches by the file's content as well as its path, so editing `logo.png` rebuilds
  every output that uses it.

### The crop step

A crop is a rectangle or an aspect, never both. A rectangle:

```toml
[[step]]
op = "crop"
x = 0.25
y = 0.1
width = 0.5
height = 0.6
```

An aspect, anchored at one side of the frame:

```toml
[[step]]
op = "crop"
aspect = "16:9"
gravity = "north"
```

| Key | Form | Value |
|---|---|---|
| `x`, `y` | rectangle | where the top-left corner sits, a number from `0` to `1` |
| `width`, `height` | rectangle | the size, a number above `0` and at most `1` |
| `aspect` | aspect | two whole numbers from 1 to 65535 as `"W:H"` |
| `gravity` | aspect | one of the nine compass names; `center` when left out |
| `orientation` | aspect | `"match"`: the aspect's long side follows the image's long side; a square image keeps it as written |

- Lengths are **fractions of the image, 0 to 1, not pixels**. `width = 1` is the full width, and
  `width = 800` is refused. The same recipe therefore crops the same region of a 1200 px copy and
  a 6000 px original.
- Each edge rounds to the nearest pixel (halves up), so a recipe agrees within a pixel at any
  size. `x + width` and `y + height` must not pass `1`; a rectangle that does is refused when the
  recipe loads.
- `aspect` takes whole numbers: write `"239:100"`, not `"2.39:1"`. A decimal is refused, and the
  message shows the whole-number spelling.
- A crop that rounds to 0 px on an image fails instead of being widened, so a recipe that is fine
  on a 6000 px original can be refused on a 40 px thumbnail. For one input that is exit `1`. In a
  batch, each failed image is reported and exits `6`, whether some or all inputs failed; the
  images that did not fail are still written.
- The fractions are of the image as the step receives it. Put `op = "auto-orient"` first when they
  are meant as the photo is displayed.
- With `orientation = "match"`, a portrait image (taller than wide) gets the aspect turned, so
  `"3:2"` cuts a 2:3 region from it; a landscape image gets the larger side as the width; a square
  image gets the aspect as written. One pixel decides: 1071×1072 is portrait. `"1:1"` is unchanged
  by the key. The key is refused on a rectangle crop, and a value other than `"match"` is refused
  when the recipe loads.

### The rotate and flip steps

```toml
[[step]]
op = "rotate"
angle = 90
```

```toml
[[step]]
op = "flip"
axis = "horizontal"
```

- A positive `angle` turns the image clockwise as it is displayed after any earlier step; `-90`
  turns it anticlockwise.
- `horizontal` mirrors left and right; `vertical` mirrors top and bottom.
- `0`, `360` and `-360` are accepted and change nothing.
- Any angle that is not a multiple of 90 is refused when the recipe loads.
- Both act on the image as the step receives it, so put `op = "auto-orient"` first when the recipe
  is meant as the photo is displayed.
- Neither changes a pixel's value or the colour type, only its place.

### The pad step

```toml
[[step]]
op = "pad"
aspect = "1:1"
gravity = "center"
color = "#ffffff"
```

```toml
[[step]]
op = "pad"
border = 0.05
color = "#000000"
```

- The canvas grows to the smallest `W:H` shape that holds the image. An image already at the
  aspect is unchanged.
- `gravity` places the image (default `center`). With `center`, an odd leftover pixel goes on the
  right or bottom.
- `border` is a fraction of the long edge, the same width on every side. A border that rounds to
  0 px on an image fails that image (a batch exits `6`).
- A canvas past 50,000 px on a side or 134,217,728 px in all fails the same way.
- `color` is required: hex with any alpha (`#RRGGBBAA`), or `transparent` (alpha 0 over black). A
  fill alpha JPEG can't store (anything below `ff`) or GIF can't (anything but `00` and `ff`) is
  refused for that output: exit `4` (nothing written) for one input or a batch with one format, and
  when each input keeps its own format that input fails and the batch exits `6`. Write PNG, WebP or
  AVIF.
- A grey image with a colour fill becomes RGB, a translucent fill adds alpha (grey plus alpha for a
  grey fill), and the bit depth is kept.
- For an exact pixel box, `resize` with `mode = "fit"` first, then pad to the box's aspect.
- `orientation = "match"` turns the aspect to follow each image, as for `crop`: a portrait image
  gets the aspect's larger side as its height, a square image gets the aspect as written. It is
  refused with `border`, and a value other than `"match"` is refused when the recipe loads.
- Put `op = "auto-orient"` first when the recipe is meant as the photo is displayed.

### The trim step

```toml
[[step]]
op = "trim"
```

```toml
[[step]]
op = "trim"
color = "#ffffff"
tolerance = 8
```

- Each pixel is compared with one colour, the stated `color` or the top-left pixel, and the outer
  rows and columns that match are removed, each side on its own.
- `tolerance` is 0 to 255 (default 0) in 8-bit steps per channel: × 257 at 16 bits, and a float
  sample is read as its nearest 16-bit value.
- A pixel with alpha 0 matches a `color` with alpha 0 whatever is hidden under it.
- An image with nothing to trim is written unchanged.
- An image that matches everywhere fails that image (a batch exits `6`).
- `color` is hex or `transparent`, and may be translucent.
- The colour type and bit depth are kept.
- Put `op = "auto-orient"` first when the recipe is meant as the photo is displayed.

### Step keys are checked

A step key its op does not take, a value of the wrong type or out of range (`nan`/`inf`
included), or a key the step's mode never reads (`height` with `mode = "max"`) refuses the
recipe when it is loaded — exit `1`, nothing written — rather than being ignored. The error
names the step, **numbered from 0**, the op and the key:

```text
error: recipe step 1 ('resize'): unknown key 'widht'; expected one of: mode, width, height, percent
```

An integer is fine where a number is expected (`percent = 50`). Every key's type and range
is listed in [`docs/data-model.md`](../docs/data-model.md).

A `watermark` step's `scale` and `tile = true` apply only to an image mark (`image = …`);
a `text` step that sets either is refused the same way. So is an `image` step that sets
`font`, `size` or `color`.

### A watermark that does not fit is left off

A `watermark` step is checked against each image before it is drawn: the mark (after
`scale`) plus its `margin` must fit inside the image, and a mark of fixed size (no `scale`,
no `tile`) may cover at most 5 % of the image's pixels. On one input a mark that fails is an
error (exit 2); the input count is taken after globs and directories resolve, so one
resulting image is refused and two or more are skipped. Over several inputs, or in `build`, that image is written **without** the
mark — every other step still applies — and stderr says so:

```text
warning: in/small.png: watermark skipped, image written without it: the 169×31 px mark does not fit inside the 24×24 px image
```

The other refusals read:

```text
the mark would cover 100.00 % of the 800×532 px image (425600 of 425600 px); the limit is 5 %
the scaled mark does not fit inside the 800×532 px image
```

The second is for a `scale` so large the mark could never fit. A mark that would draw no
visible pixel at all is refused before any image is read: `opacity = 0`, an opacity too small
to leave any alpha, text with no visible characters, a `size` too small to draw the text, a
`color` with alpha `00`, or a fully transparent `image`. A faint mark that still has a visible
pixel is drawn as asked, even where it changes nothing on a particular image (white text on a
white photo, or a very low opacity on an 8-bit image).

## Beyond one recipe

- **Many source → output pairs in one file:** `crustyimg build` reads a
  `crustyimg.build.toml` manifest where each `[[target]]` binds sources to a recipe and an
  output directory — plus a content-addressed cache, a lockfile, and `--watch`.
- **In the browser:** the same TOML runs through the wasm `transform()` binding, which is
  what the demo page executes.
- **A catalog of workflows:** [`docs/recipes.md`](../docs/recipes.md) — the copy-paste
  cookbook (web prep, responsive sets, privacy, CI gates, bulk photography).
- **Every flag and exit code:** [`docs/cli-reference.md`](../docs/cli-reference.md).
