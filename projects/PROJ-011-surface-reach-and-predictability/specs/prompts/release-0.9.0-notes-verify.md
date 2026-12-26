# 0.9.0 — RELEASE NOTES VERIFY prompt: draft PR #298 (B4)

Cycle: **verify** (docs). Fresh CLI session, own worktree, **Opus**, **read-only**. You did not
write these docs.

```
just wt verify/release-0-9-0-notes -- --model opus
```

Then put the worktree on the PR's code. The fresh branch has nothing on it to lose:
```
git fetch origin docs/release-0-9-0-notes:refs/remotes/origin/docs/release-0-9-0-notes
git reset --hard origin/docs/release-0-9-0-notes
```

Draft PR #298's head was `57797075` when this prompt was written. If the head has moved, stop and
report it; don't verify a head nobody named. The maintainer pasted this prompt into a fresh session
and will paste your final message back to the orchestrator, so it must stand on its own. **Write it
as plain lists, not box-drawn tables.**

## Why this verify exists
These are the words users read for 0.9.0. The CHANGELOG's `[Unreleased]` becomes the GitHub Release
body once the cut rolls it, and the skill is what agents follow. Documentation has no green, so a
sentence is checked only when someone runs the command it describes. The writing session drove most
of its claims on aarch64 macOS. Your job is to check them **independently**, starting with the
sentences no earlier verify covered: the migration section, the guarantees, the entries it wrote
itself, the library breaks and the new skill section.

Settled, don't reopen:
- the version: a minor bump, cut as `0.9.0-rc.1` and then `0.9.0`;
- the guarantees' wording is the plan's (`docs/reviews/2026-12-13-revised-plan.md` §2). Check the
  code does what they say, not whether the plan chose well;
- the rc.1 heading: the cut prompt drives it. Don't probe `dist`;
- `IntroducedAlpha { flag }` was dropped from Breaking because the type doesn't exist at `v0.8.2`.
  Confirm that with one `git grep`, and move on.

## What the PR claims
Three commits, seven files, docs only: `b0d1c4c4` (CHANGELOG), `f7604a07` (skill) and `57797075`
(`README.md`, `docs/cli-reference.md`, `docs/github-actions.md`, `docs/recipes.md`,
`recipes/README.md`).
- **CHANGELOG `[Unreleased]`:**
  - a new `### Migrating from 0.8` with ten items, and a new `### Verification guarantees`;
  - new entries: `watermarkRefusal` in `crustyimg-wasm` (Added); "A flag the command can't use is
    refused" and "`-v` shows warnings" (Changed); "`lint` prints fixes that work as printed",
    "`lint` reports a location only when there is one" and "Error messages name the real cause"
    (Fixed);
  - narrowed entries: the crop "to within a pixel", the op order ("either flag on its own"), the
    output-is-another-target's-source entry ("still exits 3" when the source doesn't exist yet), the
    two-outputs-one-file entry, and the cache entry (0.8.2's plain `build` "rewrites the lockfile in
    the old form");
  - `### Breaking` rewritten: `ParamKind::UInt { max }`, `LockEnv.output_epoch`, `Commands::Edit`'s
    new fields, and new variants in `SinkError`, `SourceError` and `CliError`.
- **`skills/crustyimg/SKILL.md`:** a new "Crop, rotate, flip, pad, trim" section with five examples and
  a flag table, rules for `-y`, metadata and `--keep-gps`, refused flags and plain-hex colours, what
  `build --check` proves, `lint`'s `fix:`, `diff`'s same-size rule, and new exit-code rows.
- **The docs:** `docs/cli-reference.md` gains "What a passing check proves"; the others narrow "a
  runnable fix for each", the `--check` wording and `--keep-gps`.

## ⛔ Read-only, and the PR stays a draft
No merge, no `gh pr ready`, no commits and no pushes. Don't fix what you find; report it with the
replacement wording. Edit nothing outside your session's scratchpad.

## Set up
- Confirm the code equals `main`'s: `git diff origin/main...HEAD -- src/ tests/ Cargo.toml Cargo.lock
  integrations/` prints nothing, and `git diff --stat origin/main...HEAD` lists the seven files only.
- Build the PR head with `cargo build --release` in a fresh `CARGO_TARGET_DIR` in your scratchpad.
- Get **0.8.2** for the old side: `cargo install crustyimg --version 0.8.2 --root <scratch>` (its own
  target dir), or `gh release download v0.8.2` into an empty scratch folder. Show its `--version`.
- Make inputs with ImageMagick or Python, never with crustyimg. Label every run with the binary's path.

## Check, in order
1. **Scope.** Seven files, docs only, every commit signed off (`git log --format='%(trailers)'`).
   `[Unreleased]` isn't rolled, link references and version pins are untouched (`rev: v0.8.2`, `0.8.x`),
   the skill still says "Written against crustyimg 0.8.x", and no `0.9` string was added. Report the
   `Co-Authored-By` model the commits name.
2. **The commit map, recounted.** Run
   `/usr/bin/git log --oneline v0.8.2..origin/main --no-merges -- src/ Cargo.toml tests/ integrations/`
   yourself (the raw binary: a wrapped `git log` can truncate). Map each commit to an entry or to "no
   user-visible change". The writer found three specs with no entry (lint fixes and the GPS rule;
   refused flags and `-v`; error messages). Look for a fourth.
3. **The library breaks.** Run `cargo semver-checks --baseline-rev v0.8.2` in its own fresh target dir,
   output redirected to a file. Every failure must be named in `### Breaking`, and nothing in Breaking
   may be absent from the tool's output without a reason. Then check the advice each entry gives:
   - `LockEnv`: is `crustyimg::build::cache::OUTPUT_EPOCH` reachable from outside the crate? Follow
     the `pub mod` chain from `src/lib.rs` and quote each link. If any link is `pub(crate)` or private,
     the advice is false.
   - `Commands::Edit`: "adds `..`" covers a match. Is `Commands` `#[non_exhaustive]`, and does the
     entry need to say what code that *builds* one adds?
   - "A glob that matches no image is now `NoImagesMatched`, not `NotFound`": read the code that
     returns it.
4. **The migration section, item by item.** For each of the ten, drive what it says to do on the PR
   binary, and the old behaviour on 0.8.2. Record command, exit code and key line. In particular:
   - **The op order.** "Only a command that types `--invert` before `--resize-max N` gives different
     output." List every op flag `edit` had in **0.8.2** (`edit --help` on 0.8.2). For every pair of
     them in both orders, compare the PR's output with 0.8.2's (pixel compare with ImageMagick, not
     crustyimg). The sentence holds only if `--invert --resize-max N` is the only pair that differs.
   - **Refused flags.** Each one named exits 2 on the PR and wrote nothing (snapshot the folder before
     and after). On 0.8.2, show it was accepted. Is the list complete? Read the code that refuses
     them and compare.
   - **`--keep-gps` "never kept anything: encoding drops all metadata".** On 0.8.2, run `optimize` and
     `web` with `--keep-gps` on a JPEG with GPS, and read the output with `exiftool` or `exiv2`. If any
     0.8.2 command kept GPS with it, the sentence is false. Then run the suggested
     `meta copy --from in.jpg --to out.jpg -y` on the PR binary and show the metadata comes back.
   - **`-y` and `--save-recipe`.** `edit --save-recipe` over an existing recipe without `-y`: exit 5,
     nothing written; with `-y`: replaced. "`-y` also lets it replace an existing `-o` file": drive it.
   - **`-y` into a read-only folder** with a writable file in it: exit 5. And the hard-link sentence:
     link a file, replace it with `-y`, and show the other link still has the old bytes.
   - **The cache.** With a lockfile written by 0.8.2: the PR's `build --check` (exit 7, every output
     changed, and the note), then `build`, then `--check` (exit 0). Then 0.8.2's `build --check` on the
     new lockfile (exit 2), and 0.8.2's plain `build`: does it rewrite the lockfile without
     `output_epoch`, as the entry now says? Diff the lockfile.
   - **`lint`'s `fix`.** Run a printed `fix:` as printed, on a file whose name has a space, and show it
     removed the finding. Check the JSON `fix` and the SARIF text carry the same command, and that a
     WebP with GPS gives `"fix": null` with a reason.
5. **The guarantees.** Drive each on the PR binary and quote command, exit code and line:
   - Input consistency: change one input, `--check` exits 7 with the `drift:` line quoted in the
     CHANGELOG. Do it with the cache full and with it emptied.
   - **Existing-output verification, "not available yet".** Damage an output by hand (truncate it, and
     separately overwrite it with another valid image), then run plain `--check` with a warm cache, and
     `--check --no-cache`. The CHANGELOG says the output "is replaced, and the check still exits 0 with
     `lockfile crustyimg.build.lock is up to date`". Show the exit code, the printed line, and whether
     the file on disk is now the right bytes. Also try a **deleted** output. If any case exits non-zero
     or leaves the damaged file, the sentence is false.
   - Independent regeneration: `--check --no-cache` re-encodes (prove it: time it, or show the cache
     isn't read) and a byte difference exits 7 with `same inputs, different output bytes on this
     machine`. Make one honestly, for example by editing an output hash in the lockfile, and say how.
   - Another target: you can't drive it from a Mac. Read the code that decides "same target" and quote
     it. Does it compare the CPU architecture and OS only, as the docs say ("the same CPU architecture
     and OS"), or the full target triple, or something else? Simulate it as the writer did (edit the
     lockfile's target) and show exit 0 with a `note:`, and exit 7 with `--strict`.
6. **The entries the writer added.** Check each against the code and drive it:
   - `watermarkRefusal(text, size, gravity, margin, color, width, height)`: compare the argument list
     and order with the `#[wasm_bindgen(js_name = watermarkRefusal)]` function in `src/wasm.rs`, and quote it. If `wasm-pack` or a wasm test runs
     here in under 5 minutes, call it once with a mark that fits and one that doesn't; if not, say "read,
     not driven".
   - `-v` shows warnings, and "it used to print nothing": an SVG input that makes the renderer warn, with
     `-v` on both binaries, and `-Q` on the PR.
   - `lint` GPS location: a JPEG with an empty GPS block (no coordinate, no area name) exits 0 on the PR
     and 7 on 0.8.2.
   - Error messages: drive each of the five cases the entry lists on both binaries. The exit code must
     be the same on both, as the entry says.
   - "When the source file doesn't exist yet, `build` still exits 3": drive it.
   - The crop "to within a pixel": crop a fraction rectangle from a large image and from a half-size copy,
     and compare the scaled rectangles.
7. **The skill's new section and rules.** Run all five examples in the new section, plus every rule that
   states an exit code: `--crop-orientation match` with pixels (exit 2), a crop past the edge (exit 1),
   `--trim` on a single-colour image (exit 1), `--pad` without `--pad-color`, a transparent pad to JPEG
   (exit 4), a pixel `--crop` with `--save-recipe` on two inputs, and `diff` on two sizes (exit 2). Then
   check "EXIF orientation is always applied first" on an image with orientation 6, and "`--rotate 90
   --crop 200x150+0+20` turns first, then crops" against the reverse order. Every flag the skill names
   must be in that verb's `--help`.
8. **Every other skill example**, and the `README.md` and `docs/` lines this PR changed. Run each command
   line, each in a fresh directory, and record its exit code against what the text says.
9. **The overclaim pass.** Grep `[Unreleased]`, the skill's diff and the docs diff yourself for `never`,
   `always`, `every`, `all`, `any`, `only`, `whatever` and `no longer`. For each hit, say whether it is
   true on the binary or in cited evidence. Start with "encoding drops all metadata", "on every OS",
   "every output as changed" and "This holds whether the cache is full or empty, and on any target".
10. **No spec or DEC ids** in the text this PR adds: grep the diff for `SPEC-` and `DEC-`.
11. **CI.** Run `gh pr checks 298` **once**, at the head you verify. Don't poll.

## Guardrails
- A piped command reports the pipe's exit code, so redirect output to a file and read `$?`.
- zsh does not word-split unquoted parameters; loop with `while IFS= read -r`. macOS has no
  `timeout(1)`. `convert` needs `--format`.
- If a binary you drive no longer exists, the shell exits **127**. That is not a result. Check each
  binary exists before you record its output.
- A target dir shared across worktrees serves a stale library: use a fresh one per binary, and never
  run two differently-featured builds at once.
- `cargo test` fails `display_sink_refuses_non_tty` in an interactive terminal; you shouldn't need it.
- Keep scratch files in your session's scratchpad, never in `~`, `/tmp` or the system temp folder.
  Write nothing to your home folder's dotfiles (the writer created and deleted `~/.bash_completion`
  while testing completions; don't). Delete scratch target dirs and installs at the end.
- Every result here runs on this Mac. Say so; don't claim another OS.
- **Budget ~80 exchanges.** If you run short, finish items 1–5 and say which later items you skipped.

## Measure your own cost
- Your transcript is a JSONL under `~/.claude/projects/<slug>/`. `<slug>` is your working
  directory's absolute path with every `/`, `.` and `_` replaced by `-`; your worktree slug is
  `verify-release-0-9-0-notes`.
- Identify it **by content, not recency**: it contains `RELEASE NOTES VERIFY prompt: draft PR #298`.
- ⚠ **Dedup by `.message.id`.** Claude Code writes one JSONL line per content block. Take the three
  input counts once per id and the **MAX** `output_tokens`. Include any subagent transcripts under the
  session's `subagents/` folder.
- Price at `.message.model`: Opus $5/$25 per MTok, Sonnet $3/$15, Haiku $1/$5. cache_creation is
  ×1.25 the input rate and cache_read ×0.10.
- Report `tokens_total`, the breakdown and `estimated_usd`.

## Report back (your final message — it is pasted to the orchestrator)
Plain lists only. First line, exactly one of:
- `✅ APPROVED — merge PR #298 at commit <SHA>.`
- `⚠ PUNCH LIST — PR #298 at <SHA> needs: <one-line summary>.`
- `❌ REJECTED — <reason>.`

Then:
- items 1–11, one or two lines each, with the evidence inline (command, exit code, key line);
- every false or unverifiable sentence: the file, the line, what the binary does, and the exact
  replacement wording you'd use;
- anything that is "read, not driven", and why;
- optional wording cleanups, listed separately;
- which results are macOS-only;
- target dirs and installs deleted;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own line.
