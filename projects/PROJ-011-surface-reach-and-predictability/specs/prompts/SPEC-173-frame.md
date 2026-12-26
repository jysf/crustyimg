# SPEC-173 — FRAME prompt: a kept source file keeps its XMP and IPTC

Cycle: **frame**. Run it in a fresh CLI session, in its own worktree, on **Opus**:

```
just wt docs/spec-173-frame -- --model opus
```

**Reserved: SPEC-173.** Before you allocate, confirm that SPEC-173 is unused:

```
for b in $(git for-each-ref --format='%(refname)' refs/heads refs/remotes); do /usr/bin/git grep -l 'SPEC-173' "$b" -- . ; done
```

The expected hit is this prompt. If a spec file or another reservation already uses SPEC-173, stop
and report; don't pick another number. If you recommend a DEC or a DEC amendment, recommend its
content but don't write it.

## Why this spec exists
The 0.9.0 release-notes verify (2026-12-26, on `main` at `2ebc6ea5`) found a privacy bug. On
2026-12-26 the maintainer ruled it **a 0.9.0 blocker, fixed in code before the cut**. There's no
STAGE-063 backlog entry for it yet; you write one (see Landing).

**The bug.** `optimize` can ship the source file unchanged, under its never-bigger guarantee. It does
so only when `pipeline_altered_source` (`src/cli/optimize.rs`, about line 953) says the source is a
valid output:

```rust
source_info.has_exif
    || source_info.has_icc
    || (out_info.width, out_info.height) != (source_info.width, source_info.height)
```

`ImageInfo` (`src/image/mod.rs`, about line 456) records only `has_icc` and `has_exif`. So a source
whose metadata is in XMP or IPTC is "valid as is", and it ships with that metadata, a location
included. The verify drove it:
- `optimize --format jpeg x.jpg` exits 0 with "kept the 4964 B source unchanged", and the output still
  has XMP GPS 48.85;
- `optimize t.png -o t2.png` on an ordinary PNG does the same;
- 0.8.2 behaves the same, so this isn't a 0.9 regression;
- `web`, `convert` and unpinned `optimize` dropped the metadata in every case the verify ran;
- `lint`'s `privacy/gps-metadata-leak` doesn't report XMP GPS.

The function has two callers, by its own doc comment: the auto-decide passthrough fallback
(`optimize_decide_one`) and the pinned-path guard (`ops::write_pixel_output`, `src/cli/ops.rs` about
line 689). A comment at `src/cli/optimize.rs` about line 107 says the terminal-`optimize` `apply`
path is "a separate entry point". So you have to establish which paths actually reach a
verbatim-source write.

The CHANGELOG, the skill and `docs/recipes.md` now say "encoding drops all metadata". After this spec,
that has to be true, or narrowed to a sentence that is.

## Questions this frame must answer
1. **Reproduce on current `main`.** Build a release binary in your scratchpad. Make the inputs with
   Python or `exiftool`, never with crustyimg:
   - a JPEG with XMP GPS and no EXIF or ICC;
   - a JPEG with an IPTC (APP13) city and no EXIF or ICC;
   - a PNG with an XMP `iTXt` chunk;
   - a WebP with an XMP chunk, if `optimize` can keep a WebP source.

   Run `optimize --format <same>`, then plain `optimize`, and paste each exit code, the "kept the …
   source unchanged" line, and what `exiftool` reads from the output.
2. **Every path that writes source bytes verbatim.** Find every place a crustyimg command can write
   the input's bytes, or a copy of them, as an output without re-encoding. Search for the passthrough
   notes, `fs::copy`, and writes of the source buffer. Cover at least `optimize` (pinned and auto),
   `web`, `apply` and `build` with a recipe that ends in `optimize`, the build cache serving a
   passthrough output, `responsive` and the browser build (`src/wasm.rs`).
   - For each one, give the file and line, say whether it can pass metadata through, and drive the
     ones you can.
   - Say which paths a fix to `pipeline_altered_source` alone would cover, and which it would miss.
3. **What a source can carry, per format.** For each format the passthrough can keep (JPEG, PNG,
   WebP, GIF, AVIF, TIFF: check which ones apply), list the non-pixel data it can hold:
   - JPEG: APP1 XMP and extended XMP, APP13 IPTC or Photoshop, COM, APP2 MPF and FlashPix, and any
     other APPn;
   - PNG: `tEXt`, `zTXt`, `iTXt`, `eXIf`, `tIME`;
   - WebP: `EXIF` and `XMP ` chunks;
   - for the others, whatever their container allows.

   Then say what a re-encode keeps. ICC is re-embedded, isn't it? Check, and say which of the source's
   chunks the re-encode writes.
4. **The fix's shape.** Recommend one, and drive the recommendation on a scratch copy:
   - **(a) a deny-list:** detect XMP and IPTC and count them as "altered", like EXIF. That's small, but
     the next chunk type nobody listed leaks again;
   - **(b) an allow-list:** the source is a valid output only if it holds nothing but what decoding
     the pixels needs (and the ICC the re-encode would write anyway). Anything else counts as
     metadata;
   - **(c) strip, then keep:** run the metadata lane's lossless strip on the source bytes. Ship the
     stripped source if it is still the smallest, which keeps never-bigger with no metadata;
   - **(d)** anything better the code suggests.

   For each option, say what it does to the never-bigger guarantee (sizes on your inputs), and whether
   it holds for every format in Q3. Say whether the metadata lane's strip already parses those formats
   (`src/meta/` or wherever it lives).
5. **The public API.** `ImageInfo` is `pub`, has public fields and isn't `#[non_exhaustive]`.
   - Adding a field, such as `has_xmp`, is a library break. 0.9.0 is a minor release and can carry
     one, but only if it lands before the cut.
   - Can the fix use a `pub(crate)` check instead, and leave `ImageInfo` alone? Recommend one. If it's
     a break, give the `### Breaking` line.
   - Does `info` report XMP or IPTC today? Should it? Recommend; don't widen the scope without a reason.
6. **`lint`.** `privacy/gps-metadata-leak` doesn't see XMP GPS. Is that in this spec or a separate
   entry? Recommend, and say what it would cost. The notes already say `lint` reports a location only
   when there is one, and that sentence must stay true.
7. **The `--keep-gps` refusal message.** `src/cli/global_flags.rs` (`R6_KEEP_GPS`, about line 41) tells
   users to run `crustyimg meta copy --from <in> --to <out> -y`. The verify found that this:
   - copies the orientation tag back onto pixels the encode already turned upright, so a sideways
     original displays turned;
   - doesn't copy XMP or IPTC.

   The maintainer ruled that **`meta copy` itself stays as it is**, with a caveat in the docs. But the
   message is source text, and the docs fix can't touch it. Recommend wording for the message: drop the
   advice, or add the caveat. Fold it into this spec as a small item.
8. **Negative controls.** For each criterion you propose, name the control that must go red:
   - revert the fix → the XMP JPEG, IPTC JPEG and XMP PNG tests go red;
   - for an allow-list (b), add an unknown chunk the list doesn't name → a test goes red;
   - a control proving the never-bigger guarantee still holds for a clean source: a plain JPEG with no
     metadata is still kept unchanged.

   Drive at least the revert control on a scratch copy, and quote the red line.
9. **Size, scope and docs.**
   - Give the size (AGENTS §2) and why.
   - List the docs that state "drops all metadata" or describe the passthrough: `docs/cli-reference.md`,
     `docs/recipes.md`, `skills/crustyimg/SKILL.md`, `README.md` and the CHANGELOG.
   - Say what changes in each after the fix. The orchestrator writes the notes fix after this spec
     ships: list the sentences, but don't edit them.

## Settled; don't re-open
- **It's fixed in code before the 0.9.0 cut** (maintainer, 2026-12-26). The version stays 0.9.0, cut as
  `0.9.0-rc.1` and then `0.9.0`.
- **`meta copy` keeps its behaviour.** Its orientation and XMP/IPTC gaps get a docs caveat, not a code
  change (maintainer, 2026-12-26).
- **The never-bigger guarantee stays.** The fix must not make `optimize` write a larger file than the
  source when a clean, smaller-or-equal candidate exists.
- The other notes-verify findings are wording only, and go in the orchestrator's notes-fix PR after this
  spec:
  - the refused-flags sentence is too broad;
  - byte identity needs the same crustyimg build;
  - a `meta copy` example lacks `-y`.

  Don't fix them here.

## Rules every frame session follows
**You are the frame cycle only.** Your job is a go/no-go verdict plus a spec stub that is sized and
scoped correctly. You don't write acceptance criteria, failing tests, Implementation Context or any DEC.

The maintainer will paste this prompt into a fresh CLI session and paste your final message back to the
orchestrator, so your final message must stand on its own. **Write it as plain lists, not box-drawn
tables.**

### Step 0 — get onto current `main`
Run `git fetch origin`, then `git checkout --detach origin/main`. If `git status` shows you are in the
maintainer's main checkout rather than a worktree, stop and say so.

### Read first
1. `/AGENTS.md`: §2 sizing, §8 cycles, §10 backlog, §13 git, §15 and §16.
2. STAGE-063 (`projects/PROJ-011-surface-reach-and-predictability/stages/STAGE-063-honest-output-and-the-0-8-3-release.md`):
   the SPEC-171 and SPEC-172 entries for the house style, and the `**Count:**` line.
3. `pipeline_altered_source` and both callers; `run_optimize_autodecide` and `optimize_decide_one`;
   `ops::write_pixel_output`.
4. `ImageInfo`, and the code that sets `has_exif` and `has_icc` at load.
5. The metadata lane: `meta strip` and `meta clean`, and what they parse per format.
6. `src/lint/`'s GPS rule.
7. Any DEC that `src/cli/optimize.rs` or the metadata lane cites for never-bigger or for metadata
   (start with DEC-003 and the SPEC-084 and SPEC-113 references).

### Builds and temp folders
- Use your own `CARGO_TARGET_DIR` in your scratchpad, one per feature set, never shared. Measure each
  and delete it at the end.
- Run every experiment in a scratch tree in your scratchpad, never in the repo.
- Run release builds in the background if they may exceed 2 minutes.
- Say which results are macOS-only. Don't claim another OS from a Mac run.

### Allocate the id
Run `just new-spec "A kept source file keeps its XMP and IPTC" STAGE-063 PROJ-011`.
- If it gives anything other than SPEC-173, `git mv` the spec and its timeline to SPEC-173, and fix the
  id inside both.
- Then run `just advance-cycle SPEC-173 frame`.

### What to write into the stub
- **Front matter:** `type`, `priority` and `complexity` (your sizing); `value_link`; `references`: any
  DEC you cited; `cycle: frame`.
- **`## Context` and `## Goal`:** what leaks today, and what holds when this ships.
- **A `## Frame` section directly after `## Goal`**, containing:
  - the verdict;
  - the reproductions, pasted;
  - the verbatim-write path audit;
  - the per-format metadata table, as a list;
  - the fix options, with your recommendation and its sizes;
  - the API decision;
  - the `lint` and `--keep-gps` message recommendations;
  - the negative controls, with their red lines;
  - sizing;
  - scope in and out;
  - the docs sentences for the notes fix;
  - the rough build file list;
  - the open maintainer questions, each with your recommendation.
- **`### Out of scope (for this spec specifically)`**, filled in from your scope boundary.
- Leave Acceptance Criteria, Failing Tests and Implementation Context as template placeholders.
- **The timeline:** mark **frame** `[x]` with a 2–4 line summary. Add `[ ]` lines for design
  (`prompts/SPEC-173-design.md`), build, verify and ship. If design and build look small enough to be
  one cycle, ask the maintainer; don't merge the cycles yourself.

### Landing the frame
Frame commits go straight to `main` (AGENTS §13), with no PR.
1. On **go**, run `just advance-cycle SPEC-173 design`. On no-go, leave `cycle: frame`.
2. In STAGE-063's backlog, add an entry after SPEC-172's, in its house style:
   `- [ ] **SPEC-173** (framed <date>) — [size] **0.9.0 blocker (added 2026-12-26): a kept source file
   keeps its XMP and IPTC.**`, then two or three lines on the bug and where it was found.
   - File any finding outside this spec as a new `- [ ] (not yet written)` entry in the stage it belongs
     to, or in `guidance/ideas.yaml` if it has no stage (AGENTS §10).
   - Re-derive the `**Count:**` line from greps you've just run, and show them. Count only the
     checkboxes above `### Items carried`, as its note says.
3. Commit with `git commit -s`; the DCO sign-off is mandatory. Use the message
   `docs(SPEC-173): frame the kept-source metadata leak`, with the trailer
   `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
4. **Push in separate tool calls**, per AGENTS §13:
   1. Run `git fetch origin`, then `git rebase origin/main`. The rebase is safe because you push only to
      `main`.
   2. Run `git push origin HEAD:main` on its own, with nothing chained before it and nothing piped after
      it. If it's rejected for being behind, repeat step 1 and then this step.
   3. A "Changes must be made through a pull request" notice can still mean the push landed. Check with
      `git ls-remote origin refs/heads/main`.
   4. ⛔ **If a permission check refuses the push, stop and report.** Name the commits and give the exact
      command for the maintainer to run. Don't retry it in another form, and don't claim the push
      happened.
5. Read back what you pushed: `git show --stat HEAD` and the STAGE-063 diff.

### Guardrails
- ⛔ No code, test, script or workflow change on `main`. No DEC, no version bump, no tag, no CHANGELOG
  edit. Nothing leaves your scratchpad except the spec, its timeline and the stage file.
- Don't move or close any other STAGE-063 entry, and don't change STAGE-063's status.
- Don't touch PROJ-017: it's on hold.
- Don't run `decisions-audit`: it takes over 3 minutes.
- **Never poll CI,** and never write your own wait loop.
- **Shell traps:**
  - a piped command reports the pipe's exit code, so redirect output and read `$?`;
  - zsh doesn't word-split unquoted parameters, and `${R}:` needs braces;
  - macOS has no `timeout(1)`;
  - use `/usr/bin/grep`, `/bin/ls` and `/usr/bin/git` for anything you count;
  - `convert` needs `--format`;
  - if a binary you drive no longer exists, the shell exits 127. That is not a result.
- Keep scratch files in your session's scratchpad, never in `~`, `/tmp` or the system temp folder.
- **Budget ~60 exchanges.**

### Measure your own cost
Your transcript is a JSONL under `~/.claude/projects/<slug>/`. `<slug>` is your working directory's
absolute path with every `/`, `.` and `_` replaced by `-`. Find it by your worktree's slug
(`docs-spec-173-frame`), and confirm it contains `SPEC-173 — FRAME prompt`.
- ⚠ **Dedup by `.message.id`.** Count the input and both cache counts once per id, and take the **MAX**
  `output_tokens`. Include any subagent transcripts under the session's `subagents/` folder.
- **Price** at `.message.model`: Opus $5/$25 per MTok, Sonnet $3/$15. cache_creation costs ×1.25 the
  input rate, and cache_read ×0.10.
- Measure at your last turn, **after** the push. Append a `frame` entry to the spec's `cost.sessions` in a
  final small commit, and push it the same way.

### Report back (your final message, which is pasted to the orchestrator)
Plain lists only. The first line is `SPEC-173 frame: GO | NO-GO`, then the commit SHA on `main`. Then,
short:
- the reproductions, with exit codes and what `exiftool` read;
- the verbatim-write path audit, one line per path;
- the per-format metadata list, and what a re-encode keeps;
- the fix options, your recommendation, and the sizes that back it;
- the API decision, and any `### Breaking` line;
- the `lint` and `--keep-gps` message recommendations;
- the negative controls, with their lines;
- size and why, scope in and out;
- the docs sentences the notes fix must change;
- the rough build file list;
- maintainer questions, each with your recommendation;
- any findings outside this spec, and where you filed them;
- which results are macOS-only;
- target dirs measured and deleted;
- any push that was refused, with its exact command;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own line.
