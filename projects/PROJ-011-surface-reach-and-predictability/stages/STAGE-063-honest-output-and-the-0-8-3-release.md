---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-063                     # stable, zero-padded within the project
  status: active                     # proposed | active | shipped | cancelled | on_hold
  priority: high                    # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-011                      # parent project
repo:
  id: crustyimg

created_at: 2026-11-05
shipped_at: null

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: >
    The predictability half of the thesis: a flag, a printed fix or an error message says what the
    tool will actually do, and the tool does it.
  delivers:
    - "Every `fix:` line `lint` prints, run verbatim, fixes the file; `gps-metadata-leak` needs a coordinate"
    - "No global flag is accepted and then ignored: each is honoured, refused or removed"
    - "Two misleading messages say what is true (an image-less folder, the browser's asset refusal)"
    - "0.8.3: the first release through SPEC-144's tag-driven pipeline, every channel verified"
  explicitly_does_not:
    - "Touch src/operation/, src/recipe/ or anything PROJ-017 owns"
    - "Add verbs, recipe operations or output formats"
---

# STAGE-063: Honest output and the 0.8.3 release

## What This Stage Is

PROJ-011's last stage. It closes the user-facing output that is wrong or misleading, then cuts
0.8.3. Seven backlog items moved here from STAGE-054 on 2026-11-05 (the maintainer approved the
triage); they group into three specs plus the release.

> **Active again since 2026-12-16 (maintainer).** The release is now **0.9.0** (`-rc.1` first), not
> 0.8.3: Unreleased carries library-breaking changes and the `edit` op-order change, which
> RELEASING.md puts in a minor bump. The file name keeps "0-8-3" so existing links still work.
>
> Until 0.9.0 ships, only the release line runs. Its five blockers and their acceptance criteria
> are in `docs/reviews/2026-12-13-revised-plan.md` §2:
> 1. CI-gated tags
> 2. packaged-artifact smoke tests
> 3. SVG cache identity and `OUTPUT_EPOCH`
> 4. version and migration notes
> 5. every channel checked
>
> Every other open item below stays unscheduled unless that plan names it. The release entry's
> prompt becomes `RELEASE-0.9.0.md`.

## Why Now

PROJ-011 has 36 unchecked items, accumulated because every spec's verify and ship files its
leftovers. Triage (2026-11-05): these seven are the only ones a user can hit as a wrong or
misleading result without touching PROJ-017's paths. 0.8.3 also exists to prove SPEC-144's
tag-driven pipeline (its AC-18 is open until a real tag), so it should carry real fixes.

## Success Criteria

- Run verbatim, every `fix:` line `lint` prints changes the file and clears its finding.
- `privacy/gps-metadata-leak` flags a file with real coordinates and does not flag a GPS block that
  holds only `GPSVersionID`.
- `--keep-gps`, `-v`/`--verbose` and `responsive --name-template` are each implemented, refused
  with exit 2, or removed with their docs, never accepted and ignored.
- A write that fails exits non-zero and leaves the previous file intact; `meta strip` leaves a JPEG
  rendering the same; `build` never overwrites a declared source, never records two outputs for one
  file, and never writes a lockfile its own `--check` refuses (the 2026-11-10 external review,
  SPEC-154 to SPEC-158).
- 0.8.3 is published on all channels (crates.io, GitHub Release, Homebrew tap, npm, jysf.org) by a
  tag push, and each channel is checked.

## Scope

### In scope
- The seven items below, grouped as SPEC-148, SPEC-149 and SPEC-150, then SPEC-154 to SPEC-158
  (the 2026-11-10 external code review: the release is held for them), then the 0.8.3 release cycle.

### Explicitly out of scope
- Every other PROJ-011 item. Dispositions: recipe, watermark and `validate()` items go to PROJ-017
  or PROJ-013; the release-pipeline items wait for 0.8.3; guard and test-gap items stay in
  STAGE-053; STAGE-041 (launch content) is parked, and moved to PROJ-019 on 2026-11-11.

## Spec Backlog

Spec ids 148 to 150 are reserved by this commit (PROJ-017 holds 147).

- [x] SPEC-148 (shipped 2026-11-06, S; PR #253, bb78fa1) — **`lint` fixes what it names:** the `fix:` stdout item and the
  gps-leak item, framed together (both are `lint` rules). The frame also found both `convert --format`
  fixes malformed (exit 3), unquoted paths, `optimize` ignoring the budget, and a 16-bit PNG fix that
  cannot clear; all in scope. Complexity S.
- [x] SPEC-149 (shipped 2026-11-06, M; PR #256, 302afba) — **No flag is accepted and ignored:** `--keep-gps` and `-v`,
  `responsive --name-template` (and `--format`, found by the frame), `build --strict` alone and `--check`/`--strict`/
  `--no-cache` off `build`, and the missing-`--font` (and `--image`) message. Recommended: refuse `--keep-gps`, a
  minimal `-v` logger, refuse the rest (done as recommended). Complexity M.
- [x] SPEC-150 (shipped 2026-11-07, M; PR #257, b8b2a04e1a7b4f6bea5d85487802ee9837134b28) — **Two messages tell the truth:** a folder with only
  subfolders (driven wider: any folder with no top-level image, 13 verbs, `build` targets too), and the browser's asset refusal plus every user-facing `SPEC-`/`DEC-` id in rendered
  `--help`, including `lint --help`'s "(each with a runnable fix)" line (SPEC-148's design asks SPEC-150 to reword it with its spec ids). Complexity S; framed M with fold-ins B, C
  (docs-only, pending ruling) and leftovers (1), (3), (5) ruled in, (4) out.

Spec ids 154 to 158 are reserved (2026-11-10) for the external code review's findings
(`docs/reviews/2026-11-10-external-code-review.md`, which holds the evidence and the fix each finding
asked for). PROJ-017 holds 153. The review recommended holding 0.8.3 for the four P1 findings; the
release line below waits for SPEC-154 to SPEC-157. Land SPEC-154 first and alone: it decides which
gates later PRs run. Its frame prompt is `specs/prompts/SPEC-154-frame.md`; the other four get theirs
when SPEC-154 is framed. A frame may re-size, split or merge them.

- [x] **SPEC-154** (merged 2026-11-22, PR #266) — [S] **CI runs the gates for every path not provably docs-only (review P2).**
  `scripts/ci-code-paths.sh` is now a docs-only allow-list (`DOCS` plus the `EXCEPT` list: `README.md`,
  `docs/github-actions.md`, `docs/data-model.md`), so an unknown path runs the full gates; a derived include check
  and a `pages.yml` drift check sit in the 88-row self-test, and `pages.yml` triggers on `recipes/**` and
  `assets/**`. Proved on Actions by a draft `recipes/gallery.toml`-only PR (#267, closed unmerged). Out of spec,
  filed below: the rename hole, quoted non-ASCII paths, the include floor's drift.
- [x] **SPEC-155** (merged 2026-11-23, PR #268) — [M] **A write that fails must not report success or destroy the old file (review P1).**
  One helper, `src/sink/publish.rs`, now sits under the four sink arms, `--save-recipe` and the build lockfile: it stages
  the bytes beside the destination, flushes and syncs, then renames. A failed write exits non-zero (5, or 6 for a batch)
  and leaves the old bytes or no file; before, outputs under 8 KiB exited 0 with a truncated file and larger ones
  destroyed the old one. `--save-recipe` now needs `-y` to overwrite. The symlink and overwrite guards run first, a
  destination this user can't write is still refused under `-y`, and the mode is set before the first byte is written.
  New DEC-116 (narrowed at ship: the lockfile has neither guard). Verify's two claims (a symlinked or dangling lockfile
  link; a killed `-y` leaving a `0644` staged file) and two asserts were fixed at the punch list. Out of spec, filed:
  `optimize`'s "kept the source unchanged" note in `guidance/ideas.yaml`.
- [x] **SPEC-156** (merged 2026-11-23, PR #269) — [S] **`meta strip` keeps the Adobe APP14 colour-transform marker (review P1).**
  `strip_all`'s JPEG sweep now keeps APP0 and an APP14 whose payload starts with `Adobe` and is at least 12 bytes
  (`ADOBE_APP14_MIN_LEN`); any other APP14 and every other `0xE1..=0xEF`/`0xFE` segment is still removed. The stripped
  `cmyk_16x16.jpg` renders `srgb(191,64,32)` again (was `srgb(93,134,30)`, SSIMULACRA2 41.94), and a new reproducible
  fixture, `tests/fixtures/metadata/rgb_adobe_t0_ids123.jpg`, covers the 3-component ids-1,2,3 case. Verify's one assert
  (nothing pinned the marker clause) became FT-10. DEC-003 amended, DEC-029 noted. Out of spec, filed: the orientation
  entry below, and `guidance/ideas.yaml` `decode-unknown-adobe-transform`.
- [ ] (not yet written) — [S] **`meta strip` drops EXIF orientation, and no doc says so.** Filed by the SPEC-156
  frame (2026-11-22). Strip removes APP1 (JPEG) and `eXIf` (PNG), so a phone photo tagged `Orientation=6` can display
  rotated after a strip that promises not to touch pixels. `docs/cli-reference.md:231`, `README.md:193` and
  `skills/crustyimg/SKILL.md:148` list what is removed but not that it can change how a viewer shows the image (ICC
  is the same class, owned by the DEC-003 entry folded into SPEC-150). Decide: a docs warning that points at
  `auto-orient` first, or have strip refuse/warn on a non-identity orientation.
- [x] **SPEC-157** (merged 2026-11-25, PR #270) — [M] **`build` destinations have one identity: no overwritten sources, no aliased collisions (review P1 x2).**
  Each target's `out` is now resolved once at planning (links followed, `..` applied as the kernel applies it,
  on-disk case taken) and that identity drives the collision check, the overlap check, the sink, the lockfile and
  the `--watch` exclusion. `out = "src"` and `alias/../dist` are refused with exit 2 before anything is written, as
  is an `out` that resolves outside the tree through a link, one target's output being another target's source, and
  a glob or folder source that would list its own output on the next build. An existing output that is the same
  file as one the build reads (device and inode, Unix) is refused whatever its name. Verify's two claims (the
  `ß`/`SS` and NFC/NFD overwrite on APFS, and the glob source that built once then refused every later build) and
  two asserts were fixed at the punch list; re-verify found no claims and two asserts, fixed at punch list 2.
  DEC-117 written, DEC-061's symlinked-out-dir residual closed. Still open, filed above: two outputs whose names
  only a Mac's filesystem merges (the NFC/NFD and `ß`/`SS` entry, with `--check` passing over it).
- [ ] **SPEC-158** (reserved 2026-11-10) — [S–M] **`build` integrity: a lockfile its own verifier refuses, and a hash of one read with an encode of another (review P2 x2).**
  A 22,000-image build wrote a 5.2 MB lockfile that `build --check` then refused (`LOCK_MAX_BYTES` is 4 MiB and is
  enforced only on read, `src/build/lock.rs`). Give writer and reader one contract, or refuse before publishing.
  And `cache_key_for` reads the file to hash it while `encode_one` reopens the path (`src/cli/common.rs`), so an edit
  between the two stores new pixels under the old key: decode the bytes that were hashed, including on the
  auto-optimize path. Same pass: record the source format before moving the image into the pipeline in `encode_one`
  instead of cloning the decoded pixel buffer. May split into two specs at frame.
- [ ] (not yet written) — [S] **`build --check` rewrites every output and the cache, and never reads the outputs on disk.**
  Filed by the SPEC-157 frame (2026-11-22), driven on `main` (0.8.2 release): an output deleted and `.crustyimg/`
  removed before `--check` were both back after it (exit 0, lockfile unchanged); with two targets aliasing one
  file, `--check` passed while the file on disk did not match its lock record. `--check` compares the bytes the
  run produced, not the tree. SPEC-157 documents this; decide whether a verify-mode build should be read-only
  and/or hash the files on disk (a behaviour change, so a maintainer call).
- [ ] (not yet written) — [S] **`build`'s destination identity ignores Unicode normalization and full case
  folding.** Filed by the SPEC-157 design (2026-11-22), driven on its prototype on macOS APFS: `s1/café.png`
  (NFC) and `s2/café.png` (NFD) built into one `out` exit 0 with one file on disk and two lock records, because
  APFS treats the two spellings as one name and the identity compares them as two. SPEC-157's verify found the
  same for `ß`/`SS` (`to_lowercase` keeps them apart). SPEC-157's punch list closed the overwrite of a file the
  build reads by a same-file (device + inode) check, so only the output-to-output collision is left, on any
  build, not only a fresh one; its re-verify found `--check` exits 0 while the lock holds two paths for that
  one file. Closing it needs NFC/NFD and case-folding tables (`unicode-normalization` or hand-rolled), which `std`
  lacks: a dependency decision first.
- [ ] (not yet written) — [S] **A rename out of code into a docs-only folder skips the CI gates.** Filed by the
  SPEC-154 verify (2026-11-22), driven in a scratch repo with the `changes` job's own diff forms. `git diff
  --name-only` detects renames by default, so moving `src/x.rs` to `docs/x.rs` lists only `docs/x.rs`, which
  classifies docs-only: the gates skip and a PR that breaks the build merges green. Pre-existing: `main`'s
  classifier says the same. The likely fix is `--no-renames` on both `git diff` calls in `ci.yml`'s `changes`
  job, a control-flow change SPEC-154 scoped out. Drive a rename, a rename with an edit, and a copy, and add a
  self-test or workflow-level row that can fail.
  Also, in the same file: the script header's sentence "A file a build or a test includes with
  include_str!/include_bytes! is checked by the self-test below" claims more than the scan reads (only a plain
  string literal; SPEC-154's punch list narrowed `docs/development.md` and AC-9 but left the script verbatim).
  Narrow it here.
- [ ] (not yet written) — [S] **Diagnose the `build_watch` timeouts (review verification note).** On the review's
  macOS arm64 run, 10 of 14 `build_watch` tests timed out waiting for a rebuild; the cause is unexplained. Rerun
  `cargo test --test build_watch` locally and in CI first. A spec only if it is a real bug.
- [x] **SPEC-162** (merged 2026-11-25, PR #271) — [S] **CI runs each test once.**
  The `avif` job (a duplicate of the Ubuntu `check` leg, 11.7 runner-minutes a run) is gone. `avif_tile_pin` now builds
  its probe into `<target>/tmp/avif-probe` under `CARGO_TARGET_TMPDIR` and is skipped on the `webp-lossy` and `heic`
  legs, so it no longer leaves a 150 s cold build and a temp folder per process (179 folders, 229 GB on 2026-11-24).
  `check` keeps `Swatinem/rust-cache@v2`, gated on the code classifier; the Build step fell 70-90% on every warm leg.
  Run total 102.6 -> 66.9 runner-minutes (62.3 on the best warm run). Verify's two claims (a Build + Test bar that
  measured noise, and an ungated cache restore on docs-only runs) and the probe hash that protected nothing were fixed
  at the punch list; re-verify found none. A shared `CARGO_TARGET_DIR` between checkouts is documented as unsupported.
  Three out-of-spec findings filed in `guidance/ideas.yaml`.
- [ ] (not yet written) — [S] **Strict mode for watermark builds (review, product view).** Out of this stage: the
  watermark and recipe items go to PROJ-017 or PROJ-013. Filed here only so the review's point has an owner: a warm
  build hides the skipped-watermark warning, so "every image is marked or the build fails" is not expressible.
- [ ] (not yet written) — [S] **Verify's optional findings on SPEC-148 (2026-11-05).** (O-1) `optimize --max-size` with an
  unreachable budget exits 0 and rewrites the file larger (159 to 331 B) with a "best effort" note; decide whether
  that is a failure. (O-2) config `max_bytes = 0` prints `optimize --max-size 0`, which exits 2; config validation
  should reject 0. (O-3) FT-1 has no `$` or backtick row, so double-quote POSIX quoting would not be caught
  end to end (FT-4 and the goldens do catch it). (O-4) `common::jpeg_with_gps` is unused and its doc still calls it
  a GPS leak; it is in `tests/common/mod.rs`, so leave it until SPEC-147 merges. (O-5) the lint fixture README does
  not state the CMYK fixture's size (296 B).
- [ ] (not yet written) — [S] **Image-writing verbs dump binary into a terminal.** Maintainer ruling
  (2026-10-29, the `jysf/crustyimg-example` follow-up session): fix the lint `fix:` bug "both ways",
  i.e. print `-o <f> -y` **and** refuse image bytes to a terminal. SPEC-148 shipped only the first,
  and its frame said the refusal should be its own item. This is that item. On `main` (2026-11-28),
  with no `-o`/`--out-dir`, every image-writing verb falls back to stdout (`src/cli/ops.rs:464`,
  `:884`, the optimize lane and `build_sink`), and the only terminal check is `view`'s display sink
  (`src/sink/mod.rs:566`). So `crustyimg resize --max 10 photo.jpg` on a terminal prints raw JPEG
  bytes (seen on 0.8.0 under `script -q /dev/null`). Proposed shape: one guard in `dispatch` before
  any input is read; exit 2 with a hint naming `-o FILE`, `-o <input> -y`, `--out-dir` and piping.
  Pipes, redirects and an explicit `-o -` keep working. Not guarded: `meta copy` (no `-o` writes
  DST in place), `responsive` (stdout is the snippet), `view`/`info`/`diff`/`lint`/`build`/
  `completions`. Same shape as the `optimize --json` × stdout refusal (`image_sink_is_stdout`).
  Test under a real pty (`script`, `#[cfg(unix)]`, no runtime skip), plus a pure routing unit test
  for Windows. A pipe control shows the bytes still flow. Decide at frame whether it is `Changed`
  or `Breaking`.
- [ ] (release, not a spec) — **Cut 0.8.3** through the tag-driven pipeline; drive and verify
  every channel. Writes `projects/PROJ-011-surface-reach-and-predictability/specs/prompts/RELEASE-0.8.3.md`.
- [ ] (not yet written) — [S] **`optimize` to stdout picks a larger JPEG than `optimize -o x.jpg`.**
  Filed by the SPEC-148 frame (2026-11-05), driven on `main` (0.8.2 debug): the same 2000×1500
  JPEG gives 679,355 B with `optimize in.jpg > a.out` (stderr: `jpeg → jpeg · … (60% smaller)`) and
  459,577 B with `optimize in.jpg -o b.jpg` (no summary line), the same as `-o c.out --format jpeg`.
  Same output format, 48 % larger on the unpinned path, and the summary line prints on one path
  only. Find why the unpinned search lands on a worse JPEG than the pinned encode (`src/cli/optimize.rs`),
  and whether "never ship a larger file" / "smallest format" still holds there.

- [ ] (not yet written) — [S–M] **More global flags are accepted and ignored (finding A).** Filed by the SPEC-149
  frame (2026-11-06), from a driven 20-verb × 13-flag matrix on `main` (0.8.2 debug). Exit 0, output identical to
  not passing the flag: `meta strip|clean|set gps.jpg --format webp -o x.jpg` (writes JPEG) and `-q 5`;
  `resize gps.jpg -o a.jpg --out-dir od` (`od` never created); `info gps.jpg -o x.txt` (no file; also
  `lint`, `diff`, `view` take `-o`/`--out-dir`/`-y`); an unknown template token is written literally
  (`resize --out-dir t --name-template '{stem}-{w}w.{ext}'` → `t/gps-{w}w.jpg`). SPEC-149 builds its refusal as a
  per-verb table; this item extends it. Decide per combination: refuse (exit 2) or document.
- [x] (folded into SPEC-150, shipped 2026-11-07, PR #257) — [S] **`optimize -q` and `web -q` blame flags the user did not pass (finding B).** Filed by
  the SPEC-149 frame (2026-11-06): `optimize gps.jpg -q 10 -o o.jpg` exits 2 with `-q/--quality cannot be combined
  with --target/--ssim/--max-size`, though none was given; the default `AutoQuality::Fast`
  (`src/cli/optimize.rs:837-838`, `:691-693`) trips `reject_quality_with_auto`. Exit 2 may be right; the message
  is not. May fold into SPEC-150.
- [x] (folded into SPEC-150 as docs-only, shipped 2026-11-07, PR #257: DEC-003 amended to "pixel-lane encodes
  drop all metadata", and `meta copy` corrected to JPEG only) — [S] **DEC-003's pixel-lane preserve claim is false (finding C).** Filed by the SPEC-149
  frame (2026-11-06): DEC-003 says pixel-lane encodes keep ICC and copyright/artist and drop only GPS. Driven:
  `resize` of a JPEG with exiftool-written `Artist`, `Copyright` and GPS keeps 0 of them (ICC not driven).
  Either amend DEC-003 (and `AGENTS.md:503`, `SECURITY.md:50`) to "drops all metadata", or build the selective
  preserve, which is also what a real `--keep-gps` would need (`meta copy` restores both today, JPEG/PNG).
- [x] ((1), (3), (5) folded into SPEC-150, shipped 2026-11-07, PR #257; (4) ruled out: clap's message is true and the
  exit is the same; (2) split out to its own line below, 2026-11-25) — [S] **Leftovers from SPEC-149's build and verify (2026-11-06).** (1) a `"` in a path prints
  unescaped in `could not read font file "a"b.ttf": …` (`src/cli/ops.rs`, `watermark_overlay`). (2) FT-1's `meta copy`
  row copies PNG to PNG so it exits 4 even without the flag, so it proves only that the guard runs first; the real
  workaround is covered by `tests/keep_gps_workaround.rs`. (3) the existing message `metadata lane does not support
  meta copy supports JPEG only in v1 yet` is garbled (SPEC-150). (4) `--keep-gps=false` gets clap's
  `unexpected value 'false'` (exit 2) instead of the R6 line; it is still refused. (5) rendered `--help` still carries
  spec/DEC ids for `--no-cache` (SPEC-064), `--check` (SPEC-066), the `--frozen`/`--locked` note and `--strict`
  (DEC-059), `--watch` (SPEC-067), and the `build` (SPEC-063, DEC-057), `lint` (SPEC-050, DEC-050) and `meta`
  (SPEC-087, SPEC-089) descriptions; SPEC-150 owns this sweep.

- [ ] (not yet written) — [S] **FT-1's `meta copy` row proves only that the guard runs first.** Split out of
  SPEC-149's build and verify leftovers (item 2) on 2026-11-25. The row copies PNG to PNG, so it exits 4 even
  without the flag; the real workaround is covered by `tests/keep_gps_workaround.rs`. Make the row use a JPEG
  source so the flag is what it tests, or drop it.

- [ ] (not yet written) — [S] **`docs/recipes.md:148` mirrors `lint`'s "each with a runnable fix" line.** Filed by the
  SPEC-150 frame (2026-11-06). SPEC-148 made `fix: null` real (stdin, 16-bit PNG, formats the metadata lane cannot write),
  so "each" is false; SPEC-150 rewords `lint --help` but cannot edit `docs/recipes.md`, which PROJ-017 owns. Reword it to
  match after PROJ-017's current spec merges.

- [ ] (not yet written) — [S] **Verify's optional findings on SPEC-150 (2026-11-06).** Seven small items, none blocking:
  (1) user docs still carry ids the SPEC/DEC rule did not cover: `docs/cli-reference.md:305` (STAGE-030) and
  `README.md:125` (`decisions/DEC-052`). (2) the hidden `--keep-gps` flag appears in every completion script (zsh 22
  lines, fish 23, bash 22), same on `main`. (3) `MANIFEST_DROPPED_WARNING` (`src/metadata/mod.rs`) warns as unused on
  wasm32, on `main` too; PR #240 (wasm clippy) may trip on it if it uses `-D warnings`. (4) a path containing `[`
  (folder `a[1]`) is treated as a glob and cannot be escaped (older behaviour). (5) no test sends a `\` path through
  the folder message or uses a `C:\` glob (only `folder_name(r"d\")` is unit-tested), and a single-quoted hint does
  not paste into `cmd.exe`. (6) `quoted()` is ambiguous when a `\` comes right before a `"` (contrived; `"` is
  illegal in Windows filenames). (7) `SourceError` and `CliError` are not `#[non_exhaustive]`, so the new variants
  break downstream exhaustive matches (the CHANGELOG says so); whether to add `#[non_exhaustive]` before 1.0 is a
  maintainer call.

- [x] **SPEC-171** (merged 2026-12-19, PR #289) — [S] **0.9.0 blocker 3:
  the build cache's identity misses `svg` and has no output epoch.** From the 2026-12-12 external review (E02, E03;
  `docs/reviews/2026-12-13-revised-plan.md` §2). `feature_signature()` (`src/build/cache.rs`) lists `avif`, `heic`
  and `webp-lossy` but not `svg`, so a no-SVG binary exits 6 on a cold build and exit 0 once a default build has
  filled the cache (D1). And nothing in the key moves when an encoder's output changes inside one version: a `main`
  build reused 0.8.2's cache entries (D2). Add `svg`, add an explicit `OUTPUT_EPOCH` to the key and the lockfile
  `[env]`, tie it to the golden corpus by a test, and state the bump as a review duty in AGENTS.md.

- [ ] (not yet written) — [S] **Byte guards that the output epoch cannot see.** Filed by the SPEC-171 frame
  (2026-12-17, its question 3). The golden tie pins pixels for 22 recipes but bytes only for PNG and lossless
  WebP, and no decoder runs on its seeded fixtures. Three kinds of change move output bytes with only
  AGENTS.md's review duty to catch them: lossy JPEG, WebP and AVIF bytes; a `Cargo.lock` bump of a codec, resize
  or SVG crate; and any decode change. Two cheap guards: (a) lossy byte rows pinned on one CI target (the
  flake risk is CPU-feature dispatch on new runner hardware); (b) a recorded `(crate, version)` list from
  `Cargo.lock` for the byte-affecting crates, which fails when one moves without an `OUTPUT_EPOCH` bump. (b)
  covers `--locked` builds only, and the full dependency fingerprint stays rejected (reconciliation E02).
  Unscheduled: not a 0.9.0 blocker.

- [x] **SPEC-172** (merged 2026-12-24, PR #294) — [M] **0.9.0 blockers 1 and 2:
  a tag publishes only a verified revision, and every packaged archive is run before it ships.** From the
  2026-12-12 external review (E12; `docs/reviews/2026-12-13-revised-plan.md` §2, rows B1 and B2, one spec by that
  plan). `release.yml` neither waits on nor checks the tagged commit's `ci.yml` run, and no built archive is ever
  executed; x86_64-apple-darwin ships with no CI leg at all. Gate publishing on the tag's commit being on `main`
  with every `ci.yml` job green, smoke-run each of the four archives on its own OS and arch, and do both through
  cargo-dist's supported hooks so `dist generate` keeps them. The Node-20 action bumps ride in the same PR (plan §8).
  Frame: GO; `plan-jobs` cannot stop `host`, so the gate goes in `local-artifacts-jobs` (maintainer question Q-M1).

- [ ] (not yet written) — [S] **rc.1 needs `Cargo.toml` at `0.9.0-rc.1`, not `0.9.0`.** Filed by the SPEC-172 frame
  (2026-12-19, its Q-M5). cargo-dist refuses a tag whose version no package has: `dist plan --tag=v0.9.0-rc.1` on a
  0.8.2 tree exits 255. The plan's B4 row sets `Cargo.toml` to 0.9.0 while §1 tags `v0.9.0-rc.1` first, so B4 must
  bump to `0.9.0-rc.1` and 0.9.0 needs a second bump after rc.1. A note for B4's and B5's frames, not a spec of its
  own unless they make it one.
  **Accepted by the maintainer 2026-12-19 (SPEC-172's Q-M5):** B4 bumps `Cargo.toml` to `0.9.0-rc.1`, and 0.9.0 gets a second bump after rc.1.

- [ ] (not yet written) — [S] **A `ci.yml` test leg for x86_64-apple-darwin.** Filed by the SPEC-172 frame
  (2026-12-19, its Q6). The target is built on `macos-15-intel` and, after SPEC-172, smoke-run there, but the test
  suite never runs on it. A leg on `macos-15-intel` costs ~10 min per code push; that runner image is planned for
  retirement on 2027-11-29 (runner-images issue #15456). Unscheduled: not a 0.9.0 blocker.

- [ ] (not yet written) — [S] **Build attestations for the release archives.** Filed by the SPEC-172 frame
  (2026-12-19, its Q9; reconciliation E12 item 3). `github-attestations = true` in `dist-workspace.toml` plus a
  regenerate; it adds `id-token` and `attestations` permissions to the build jobs, which
  `scripts/check-release-pipeline.sh` must then accept. Not in the approved B1/B2 rows; a ride-along that never
  holds the release (plan §2). Unscheduled.

- [ ] **SPEC-173** (framed 2026-12-26) — [M] **0.9.0 blocker (added 2026-12-26): a kept source file
  keeps its XMP and IPTC.** Found by the 0.9.0 release-notes verify (2026-12-26). When no re-encode beats the source,
  `optimize`, `web`, `apply` and `build` ship it verbatim, with XMP, IPTC, comments, or the EXIF GPS of a WebP or AVIF
  still in it. Frame: GO; rebuild the kept source from an allow-list (maintainer questions Q-M1..Q-M4).

- [ ] (not yet written) — [S] **A recipe step before `optimize` can be silently lost, a watermark included.** Filed by
  the SPEC-173 frame (2026-12-26). `pipeline_altered_source` (`src/cli/optimize.rs:953`) compares only dimensions and
  metadata flags, so `[watermark, optimize]`, `[flip, optimize]` or `[invert, optimize]` on a tightly compressed source
  ships the source without the step, exit 0, "already optimal" (driven on a 3931 B JPEG; `watermark` on a PNG too).
  SPEC-173's Q-M1 recommends folding it in; close this if the maintainer accepts.

- [ ] (not yet written) — [S] **`meta strip` leaves some metadata behind.** Filed by the SPEC-173 frame (2026-12-26).
  It promises to remove all metadata, but keeps private PNG chunks, comments between a JPEG's scans, and everything
  after a JPEG's end marker, such as a second image with its own EXIF GPS (all driven, exit 0). `img-parts` treats
  everything after the first scan header as scan data. SPEC-173's walker could be reused.

- [ ] (not yet written) — [S] **`lint` and `meta clean --gps` don't see a location in XMP or IPTC.** Filed by the
  SPEC-173 frame (2026-12-26). `lint --select privacy` reports nothing for XMP GPS or an IPTC city, and
  `meta clean --gps` exits 0 with the XMP GPS still in the file. Fix both together: a finding whose printed fix does
  not remove the location would be worse than none.

- [ ] (not yet written) — [S] **EXIF in WebP and AVIF is not read.** Filed by the SPEC-173 frame (2026-12-26).
  `MetadataBundle::capture` (`src/image/mod.rs`) handles JPEG and PNG only, so `info` prints `exif: no` for a WebP or
  AVIF that has it, while `lint` finds its GPS, and `auto-orient` leaves a WebP tagged `Orientation=6` unturned
  (driven: 400x300 in and out; the JPEG twin becomes 300x400).

**Count:** 10 shipped + 3 folded into SPEC-150 / 0 active / **24 pending**. Re-derived 2026-12-26 from grep counts of the backlog checkboxes above `### Items carried`: 37 in total, 13 ticked, 24 open. Five items were added since 2026-12-24: SPEC-173 and four items filed by its frame (all 2026-12-26).

### Items carried from STAGE-054 (full text, unchanged)

- [ ] (not yet written) — [S] **`lint`'s suggested `fix:` commands write the image to stdout.**
  Filed by the orchestrator (2026-10-30), from the `jysf/crustyimg-example` demo site
  (2026-10-29). `lint` names a runnable fix for each finding, such as `meta clean --gps <f>`,
  `optimize <f>`, `auto-orient <f>` or a `resize`. Run exactly as printed, each writes the
  encoded image to **stdout**, even on a TTY, so the file is not fixed. The form that works is
  `-o <f> -y`. Not yet driven on 0.8.1. Decide whether the printed fix should carry
  `-o <f> -y`, or whether these verbs should refuse to write binary to a TTY. Then test that
  every printed `fix:` line, run verbatim in a shell, changes the file and clears the finding.

- [ ] (not yet written) — [S] **`privacy/gps-metadata-leak` fires on a GPS block with no
  coordinates.** Filed by the orchestrator (2026-10-30), from the `jysf/crustyimg-example` demo
  site (2026-10-29). A Nikon P1100 JPEG writes a GPS IFD holding only `GPSVersionID`, with no
  latitude or longitude, and `lint` flags it as a location leak. Not yet driven on 0.8.1. Decide
  whether the rule keys on coordinate tags (`GPSLatitude`/`GPSLongitude`) rather than on the IFD's
  presence, and keep a positive control: a file with real coordinates must still be flagged.

- [ ] (not yet written) — [S] **A folder that holds only subfolders reports "input not found or
  unreadable".** Filed by the orchestrator (2026-10-30), from the 0.8.1 release-notes verify. A
  directory input reads only its top-level images (documented in the skill since 0.8.1). For
  `lint d/` or `optimize d/` where `d/` has only subfolders, both exit 3 with "input not found
  or unreadable", which is misleading: the folder exists and is readable. Say instead that the
  folder has no images at its top level, and suggest a recursive glob (`'d/**/*'`). Keep exit 3
  unless a ruling changes it.

- [ ] (not yet written) — [S] **`responsive` accepts `--name-template` and silently ignores it.**
  Filed by SPEC-134's design (2026-10-25), driven on `main`: `responsive in.jpg --widths 32
  --out-dir rp --name-template '{stem}.png'` writes `rp/in-32w.jpg`, exit 0 — the flag is a global
  arg (`src/cli/mod.rs:80-82`) that `responsive` never reads. Open: refuse it (exit 2, the flag
  means nothing here) or honour it (it would need a `{w}` token). SPEC-134 makes the template pin
  the format on every other encoding verb, so `responsive` is now the one verb where it does
  nothing.

- [ ] (not yet written) — [S] **`--keep-gps` and `-v`/`--verbose` are read by no verb.** Filed by
  the SPEC-137/138 frame (2026-10-28), from `build`'s global-flag sweep. Both are `GlobalArgs`
  fields (`src/cli/mod.rs:98`, `:110`), but `grep -rn 'keep_gps\|verbose' src` finds them only in
  that struct and two test fixtures that set them (`src/cli/ops.rs:1600-1603`,
  `src/cli/common.rs:454-457`). Driven on `main`: `convert signed_gps.jpg --format jpeg --keep-gps`
  exits 0 and the output has **0 EXIF keys** (the source has `GPSLatitude 50/1,29/1,1113/25`).
  The pixel lane drops all metadata (`metadata-not-via-pixel-encode`), so the flag cannot do what
  `docs/cli-reference.md:21,38`, `README.md:193` and `CHANGELOG.md:711` promise. `-vv` changes no
  output either; no logger is installed, so usvg's own `log::warn!`s are never shown. Released
  versions not driven. Decide per flag: implement it, refuse it, or remove it and its docs. Sibling,
  minor: `build --strict` without `--check` exits 0 and does nothing (its help says "With
  `--check`").

- [ ] (not yet written) — [S] **A missing `--font` reports "could not read image input".**
  Filed by SPEC-135's frame (2026-10-27): `watermark in.png --text hi --font /no/font.ttf` exits 3
  with `error: could not read image input`; the file is a font. The font read maps to
  `ImageError::Io` (`src/cli/ops.rs:1369`). Pre-existing. Name the font in the message.

- [ ] (not yet written) — [S] **The browser's asset refusal shows a spec id to users.** Filed by
  the 0.8.0 release-notes verify (2026-10-27). The wasm `transform` error for a recipe that needs
  an image or font file ends with `… is out of scope (SPEC-128)` (`src/wasm.rs:237`).
  User-facing text carries no spec or DEC ids. Reword it to say what to do instead, and check
  every other user-facing string for the same: `grep -rn 'SPEC-\|DEC-' src/` outside comments.
  ⚠ **"Outside comments" misses `--help`.** clap builds help text from `///` doc comments, and
  `crustyimg --help` shows `build … (SPEC-063, DEC-057)` and `lint … (SPEC-050, DEC-050)` today
  (seen by the orchestrator on 0.7.1, 2026-10-28). Check every verb's `--help` output, not the
  source: loop over the verbs and grep the rendered help for `SPEC-` and `DEC-`.

## Design Notes

Item (1) of SPEC-148 needs a ruling: carry `-o <f> -y` in the printed fix, or make these verbs
refuse to write binary to a TTY. The frame should recommend, not leave it open.

## Dependencies

### Depends on
- SPEC-144 (shipped): the tag-driven release pipeline 0.8.3 will exercise.

### Enables
- The release-pipeline check tightening and crates.io OIDC (STAGE-054), which need a real tag first.
- Closing PROJ-011.

## Stage-Level Reflection

*Filled in when status moves to shipped.*
