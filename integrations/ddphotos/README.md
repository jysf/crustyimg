# An edit page for ddphotos sites (prototype)

A static page that adds **"make a copy of this photo"** to a
[ddphotos](https://github.com/dougdonohoe/ddphotos) site: resize it, add a text
watermark, re-encode it as JPEG, AVIF, WebP or PNG, and download the result. It runs
crustyimg compiled to WebAssembly, in the visitor's browser. Nothing is uploaded, and
the site still needs no server.

It does not modify ddphotos. It reads only the files a ddphotos site already
publishes, and it is installed through ddphotos' own `config/static/` folder, which
the site build copies to the web root.

```
/edit/index.html                          pick an album
/edit/index.html?album=<slug>             pick a photo
/edit/index.html?album=<slug>&photo=<n>   edit photo n (1-based, like ddphotos permalinks)
```

Always link `/edit/index.html`, never `/edit/`. The folder URL fails on all three of
ddphotos' own servers:

- **Dev server** (`./ddphotos run`, the app's Run tab): it serves only the files in
  `config/static/`, so `/edit/` falls through to the site's 404 page.
- **`./ddphotos serve`** (the Apache inside ddphotos' main Docker image, and the app's
  Serve tab): ddphotos' `.htaccess` strips trailing slashes, so `/edit/` redirects to
  `/edit`, which answers **403 Forbidden** (directory listings are off).
- **`photos-apache`** (ddphotos' optional deploy image, `web/apache.dockerfile`, plain
  `httpd`): the same redirect, but `/edit` shows a **directory listing** of the page's
  files.

An `edit.html` redirect next to the folder does not help. A plain static server maps
`/edit/` to `index.html`, but the full name works everywhere.

## Install

You need, in a crustyimg checkout:

- [`just`](https://github.com/casey/just) and Node.js (`brew install just node`)
- rustup's **stable** toolchain with the wasm target. Homebrew's own `cargo` does not
  have it; the build finds the rustup one itself, even if Homebrew's is first on
  `PATH`:
  ```
  rustup toolchain install stable
  rustup target add --toolchain stable wasm32-unknown-unknown
  ```
- `wasm-pack` (`brew install wasm-pack`). binaryen is not needed: the build turns
  `wasm-opt` off on purpose.

Then:

```
just ddphotos-edit-install ~/my-ddphotos/config
```

That builds the slim wasm package (below) and copies the page into
`config/static/edit/`. Rebuild the site (`./ddphotos build`, or `make web-npm-build`);
photogen does not need to run again. A running dev server picks the page up without a
restart. Then open `/edit/index.html`.

The page and its JavaScript are about 38 KB. The engine is a separate `.wasm`: the
**slim build**, the full browser build without SVG input, which a ddphotos site never
feeds it (`just wasm-build-slim`, into `pkg-slim/`). It downloads only when someone
opens a photo in the editor, never on the gallery pages or the album and photo
pickers.

How much a visitor downloads depends on the server:

| Server | `.wasm` transfer |
|---|---|
| Brotli (Cloudflare Pages does this) | 0.78 MB |
| gzip (`./ddphotos serve`: Debian's Apache with its stock `deflate.conf`) | 1.17 MB |
| Not compressed (`photos-apache`, ddphotos' optional deploy image; a plain static server) | 3.9 MB |

ddphotos' `nginx.conf` sets no `gzip` either, so expect 3.9 MB there too (not tested).

On an Apache that does not compress it, one line in the site config or `.htaccess`
fixes that (needs `mod_deflate`):

```
AddOutputFilterByType DEFLATE application/wasm
```

On nginx, add `application/wasm` to `gzip_types` with `gzip on;`.

Serve `.wasm` as `application/wasm`. Apache, nginx, Cloudflare Pages and S3 do this by
default. ddphotos' Vite dev server does not, so in `./ddphotos run` the browser logs a
warning and loads it more slowly, but it still works.

## With the DD Photos app

The [DD Photos app](https://github.com/dougdonohoe/ddphotos-app) runs ddphotos' commands
for you in Docker, and the page works on a site it builds (tested with app 1.0.20): its
Build tab copies the page into the site, and its Serve, Run and Export tabs (including
the Cloudflare export) all carry it. The app never creates or mentions
`config/static/`, so:

1. Build the page as above, or take a built `edit/` folder from someone who has.
2. Open your site folder (`~/my-ddphotos` by default), go into `config`, and make a
   folder named exactly `static` if there is none.
3. Copy the `edit` folder into it. Check the path: it must be
   `config/static/edit/index.html`, not `config/static/edit/edit/index.html`.
4. Press **Build** (Photogen alone is not enough), then **Serve**, and open
   `/edit/index.html`.

To update the page, replace the whole `edit` folder, then Build (and Export) again.

## What it can do

| | |
|---|---|
| **Size** | Long edge: as published, 1200, 1080, 800 or 400 px. Never upscales. |
| **Crop** | Crop shows the photo, upright, with a box over it. Drag the box or its edges and corners, or pick 1:1, 4:5, 3:2 or 16:9: a preset follows the photo's orientation, and Swap turns it. Arrow keys move the box (Shift for 10 pixels), and arrow keys on its bottom-right corner resize it. Reset goes back to the whole photo. The line under the photo gives the crop and the copy's size as you go, and the note above Make says when the watermark cannot fit. Done shows the finished preview; Make is off until then. |
| **Watermark** | Text, position, size (scaled to the output, made smaller when it would not fit the photo or would cover too much of it, and Make is blocked, with the reason, when it cannot fit at any size), colour, opacity. Uses crustyimg's bundled font. |
| **Format** | JPEG (searched for the smallest file that scores 90 for similarity), AVIF (fixed high quality), PNG, WebP (lossless only in this build), or let the engine choose (the smallest file at high, not identical, quality: usually AVIF). |
| **Preview** | Live, re-rendered by the engine about 200 ms after each change (not while you crop: Done shows it). |
| **CLI** | Every result shows the same edit as a crustyimg recipe, plus the `crustyimg apply` command to run on the original file. Optional: only for people with the crustyimg CLI installed. Run it in the folder named by the album's `base:` entry (listed under `bases:` in `albums.yaml`, relative to the site folder), with the recipe saved there as `edit.toml`: the command uses the photo's path relative to that folder. Run it on the original or on a file at least as large as the web copy: a smaller file gives a smaller image, or a refused watermark, with no warning. |

Work runs in a Web Worker, so the page stays responsive during an encode. The JPEG
quality search is the slow part in wasm: on 1200 px copies in headless Chromium on an
Apple-silicon Mac, JPEG took about 3 s and AVIF about 1.3 s. A phone or an older laptop
has not been measured.

## Limits

- **It edits the published copy, not the original.** ddphotos publishes a 1600 px lossy
  WebP. The originals stay with the site owner. The CLI recipe on each result is the way
  to make the same edit from the original.
- **No rotate, flip, pad, trim or colour on the page yet.** Recipes can rotate, flip, pad and trim
  (`op = "rotate"`, `op = "flip"`, `op = "pad"`, `op = "trim"`), but the edit page offers only crop.
  Colour grading is planned in PROJ-015.
- **Edits are not saved.** The site is static, so the page can only download files.
- **No way in from the lightbox.** ddphotos has no hook for adding a button to its
  photo viewer, so visitors reach `/edit/` by URL. A small upstream change to ddphotos
  would be needed for an "Edit" button.
- **Password-protected albums are skipped.** Their index files are encrypted.
- **The CLI does not convert colour profiles yet.** The page edits the published copy,
  which photogen has already converted to sRGB, so its download is right. Run on an
  original in Display P3 (most iPhone photos) or Adobe RGB, the CLI drops the profile
  without converting the pixels, and the copy looks duller. Use the page's download for
  those photos until this is fixed.
- **JPEG copies are large.** The published copy is already a lossy WebP, and the
  search for a similarity of 90 to it usually lands at q95 to q100: about 650 KB for a
  1200 px copy, where the CLI's fast fixed quality (q75) gives about 290 KB from the
  original. On some photos even q100 scores just under 90; the page says so when that
  happens.

## Licence

ddphotos is AGPL-3.0. This page is crustyimg's (MIT or Apache-2.0). It contains no
ddphotos code. It only reads the JSON a ddphotos site publishes
(`/albums/config.json`, `/albums/albums.json`, `/albums/<slug>/index.json`).

## How it was tested

On a stock ddphotos site (its sample albums plus our own, one of them
password-protected), built with ddphotos' own tools and served three ways: its Vite dev
server, the exported site on a plain static server, and ddphotos' own Apache Docker
image. The album and photo pickers, preview, every format choice, and the page's CLI
command on the originals were all exercised in headless Chromium, and every download
was decoded with independent decoders. The picker, editor and a JPEG export were also
run on a site built with the DD Photos app's Build and Serve tabs. Not yet tested on
nginx or on a live Cloudflare Pages deploy.

The page's recipes (`edit/recipe.js`, shared with the worker) are also checked against the
CLI: `just ddphotos-parity` runs 16 edits through the slim wasm build and through native
`crustyimg apply` on the same bytes and compares the decoded pixels (`tests/ddphotos_parity.mjs`).
No-resize edits match exactly. Resized ones may differ by 1/255 on a handful of pixels.
