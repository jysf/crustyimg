# SPEC-173 — DESIGN prompt: a kept source file keeps its XMP and IPTC

Cycle: **design**. Run it in a fresh CLI session, in its own worktree, on **Opus**:

```
just wt docs/spec-173-design -- --model opus
```

Start from the stub the frame session pushed to `main` (`6d1ad1f5`, cost entry `706defd0`):
`projects/PROJ-011-surface-reach-and-predictability/specs/SPEC-173-a-kept-source-file-keeps-its-xmp-and-iptc.md`.
It should already have `cycle: design`.

This is a 0.9.0 blocker, added 2026-12-26. The cut waits on it, so design tight. **Read the stub's
`## Frame` section first.** It holds the reproductions, the path audit, the prototype's sizes and the
negative controls, and it is your binding scope.

## Rulings (maintainer, 2026-12-26): settled, don't re-open
These answer the four questions in the stub's `## Frame`. Copy them into its `### Open maintainer
questions`, as answered: one line each, with the date.

1. **Q-M1: yes, fix the lost step here.** A recipe step before `optimize` (`watermark`, `flip`,
   `invert`, or any other) must never be dropped because the source was kept. "May the source be
   kept?" is decided by comparing pixels: the pipeline's output against the decoded source.
2. **Q-M2: yes, clean and keep.** A JPEG or PNG whose only metadata is EXIF or ICC, with no
   orientation to bake, is rebuilt without it and kept when that's smallest. That replaces today's
   larger re-encode. Update the two tests the frame named
   (`optimize_pinned_ships_the_larger_reencode_when_the_source_carries_metadata` and
   `spec_084_metadata_forced_fallback_is_reached` in `tests/cli.rs`) to the new behaviour. Rename
   them by behaviour; don't delete them.
3. **Q-M3: privacy wins over size, and says so.** Some sources carry metadata the walker can't remove
   from their format (AVIF, TIFF and BMP, as the frame found). For those, `optimize` writes the clean
   re-encode even when it's larger than the source, and exits 0. It never fails over this, and never
   ships the metadata. It prints a note on stderr that gives the cause and the size difference, in the
   style of the existing "kept the … source unchanged" note. For example:
   `note: wrote 3.1 KB, 1.3 KB larger than the source: its metadata can't be removed from an AVIF without re-encoding`.
   - `-Q` silences the note, like the other notes. `--json` gets an equivalent field. Design names it,
     and where it goes.
   - The never-bigger promise is narrowed in the docs to "never bigger, except when the source carries
     metadata crustyimg can't remove from that format".
   - No new flag.
4. **Q-M4: accept.** A kept WebP loses its EXIF orientation tag, as a re-encode already does today.
   Reading that tag is the separate entry the frame filed.

**Still settled, from the frame prompt:** the fix lands before the 0.9.0 cut, `meta copy` keeps its
behaviour (a docs caveat only), and the other notes-verify findings go in the orchestrator's notes-fix
PR afterwards.

## Scope (from the frame, as ruled; binding)
- **In:**
  - the allow-list walker, `src/metadata/keep.rs`: rebuild for JPEG, PNG, WebP and GIF;
    check-only for BMP, TIFF and AVIF, which means keep if clean and re-encode if not;
  - the pixel-equality predicate, replacing `pipeline_altered_source` at both call sites;
  - the zero-area exit (`src/cli/optimize.rs` about line 1186);
  - `OUTPUT_EPOCH` 1 → 2, so the cache stops serving the leaking bytes;
  - the "kept" note's wording, and the new Q-M3 note;
  - the `--keep-gps` message, with the caveat in `meta copy --help` (the frame's Q7 text);
  - the lost-step fix (Q-M1);
  - the Q-M2 behaviour, with the two tests updated;
  - one CHANGELOG `[Unreleased]` Fixed entry;
  - the docs sentences this spec makes false (below).
- **Out:** everything the stub's `### Out of scope` lists. That includes `lint` and `meta clean` for XMP,
  `meta strip`'s leftovers, reading EXIF from WebP and AVIF, `meta copy`'s behaviour, ICC handling,
  and the notes-fix wording. Leave the filed STAGE-063 entries alone.

## Design calls that are yours
- **The walker's contract, per format.** For each of JPEG, PNG, WebP and GIF, write the allow-list as
  the exact segments, chunks or blocks it keeps, and what it does with anything else, trailing bytes
  included. For BMP, TIFF and AVIF, write what "clean" means.
  - **When in doubt, don't keep.** A file the walker can't parse fully, or can't vouch for, is
    re-encoded. Say how a truncated JPEG is handled: the prototype re-encoded one, 3929 → 10853 B.
    Choose, and justify it. Keeping it is only safe if the walker can prove that the bytes it keeps
    hold no metadata.
  - **It parses untrusted bytes.** Bound every length and offset, and never panic. Name the test that
    shows it: truncated, oversized-length and zero-length inputs for each format. Say whether a fuzz
    target is worth adding (`cargo fuzz` isn't in the repo; don't add a dependency without a ruling).
- **The pixel predicate.** Name what is compared: the decoded source against the pipeline's output
  buffer before encode, at the same colour type and bit depth.
  - Say what happens with 16-bit sources, alpha, palette PNGs and the orientation bake.
  - Say what the comparison costs on a large image. The frame didn't measure it: drive it on a 24 MP
    input, and paste the time with and without the comparison.
- **The clean BMP, LZW TIFF and truncated-JPEG rows.** The prototype made them larger (22302 → 360054 B,
  11840 → 360210 B, 3929 → 10853 B). Design the check-only path so that clean ones are still kept
  byte for byte. Each needs a test.
- **The zero-area exit.** The frame couldn't build an input that reaches it. Either prove it's
  unreachable and put the walker in front of it anyway, or give the input that reaches it. Don't leave
  it shipping raw source bytes unchecked.
- **The epoch bump and SPEC-171's tie.** `OUTPUT_EPOCH = 1` has never been released. Bump it anyway,
  per the AGENTS.md review duty. Check what SPEC-171's golden tie and its CI base-diff step expect when
  the epoch moves, and whether any golden changes. Name the test that shows a cache entry written under
  epoch 1, holding the leaking bytes, is not served under epoch 2.
- **The notes' wording.** Draft the "kept" note, the Q-M3 note and the `--keep-gps` message,
  behaviour-first, with no spec or DEC ids. Drive each on a scratch build, and paste the output.
- **`--json`.** Say which existing field reports a kept source, and what is added for the Q-M3 case.
  Adding a field to a JSON object isn't a break; renaming one is.
- **The DEC.** The frame recommends a new DEC: "a kept source is rebuilt from an allow-list, and pixel
  equality decides whether it may be kept". It narrows DEC-048's passthrough, restates DEC-075's
  "metadata-forced re-encode", and records the Q-M3 rule that privacy wins over never-bigger. Decide
  whether amendments to DEC-048 and DEC-075 can hold it, or it needs DEC-121. Specify the exact text;
  build writes it.
- **Size.** The frame says M. Re-size and report before writing if either of these happens:
  - the walker needs a new dependency;
  - an AC must be tested separately on every OS.

## Negative controls (AGENTS §15)
Start from the frame's five, and add one per independent condition:
- revert the fix → the XMP JPEG, IPTC JPEG, XMP PNG, XMP WebP and EXIF WebP/AVIF tests go red;
- swap the allow-list for a deny-list → the unknown APP5 and private PNG chunk tests go red;
- never keep a source → the clean JPEG, PNG, WebP, GIF, BMP and TIFF tests go red;
- compare dimensions instead of pixels → the watermark, flip and invert tests go red;
- keep the old epoch → the stale-cache test goes red;
- drop the Q-M3 note → its test goes red;
- make the walker panic on a short read → the truncated-input test goes red (it must fail, not crash
  the suite).

Drive the first and the fourth on a scratch copy, and quote the red lines.

## Docs this spec changes (build edits them; specify the text)
- `docs/cli-reference.md:158-159`, "keeps the source bytes instead": the source's image data, with any
  metadata removed.
- `docs/cli-reference.md:171-174`, "stripping metadata … forces a re-encode": now only baked
  orientation, a changed image, or a container crustyimg can't clean (AVIF, TIFF, BMP). Add the Q-M3
  sentence and the narrowed never-bigger promise.
- `meta copy --help` (`src/cli/mod.rs`): the orientation and XMP/IPTC caveat.
- **The CHANGELOG Fixed entry:**
  - what leaked, and in which commands (`optimize`, `web`, `apply` and `build` with a recipe ending in
    `optimize`);
  - that 0.8.2 and earlier kept it;
  - that the lost-step fix is part of it;
  - the Q-M3 behaviour.

  Draft it in the house style.
- **Leave everything else** in the frame's "docs sentences" list for the notes fix. List it in the spec
  so the orchestrator can find it.

## Overlap the orchestrator needs to know about
- No other spec is open in `src/cli/optimize.rs`, `src/cli/ops.rs` or `src/metadata/`. Confirm with
  `gh pr list --state open --json number,title,files` and `git branch -r`, and write the `### Overlap
  with other open work` map with the date and time, as the template says.
- SPEC-158 (reserved) lives in `src/build/`. This spec touches only `OUTPUT_EPOCH` there. Keep it
  that way.

## DECs to read
- DEC-048 (decision engine and passthrough) and DEC-075 (never-bigger baseline).
- DEC-003 (raw metadata captured at load).
- DEC-058 and DEC-059, plus SPEC-171's epoch rule in AGENTS.md.
- DEC-015 (exit codes).
- Any DEC that `src/cli/optimize.rs`, `src/cli/ops.rs` or `src/metadata/` cites. Find them with
  `grep -rn 'DEC-' src/cli/optimize.rs src/cli/ops.rs src/metadata`.

The highest DEC on `main` is DEC-120.

---

## Rules every design session follows

**You are the design cycle only.** Write the spec; don't build it. The maintainer will paste this
prompt into a fresh CLI session and paste your final message back to the orchestrator, so that
message must stand on its own. **Write it as plain lists, not box-drawn tables.**

### Step 0 — get onto current `main`
Run `git fetch origin`, then `git checkout --detach origin/main`. The stub must be at SPEC-173 with
`cycle: design`. If it's missing or still says `cycle: frame`, stop and report; don't create it. If
`git status` shows you are in the maintainer's main checkout rather than a worktree, stop and say so.

### Read first
1. `/AGENTS.md`: §2 sizing, §8 cycles, §10 cross-refs, §12 tests, §13 git, §15 and §16, and the
   output-epoch review duty.
2. `projects/PROJ-011-surface-reach-and-predictability/HANDOFF.md`: its "Read first" and "Traps this
   wave paid for". The traps are binding.
3. STAGE-063's SPEC-173 entry, and the four entries the frame filed.
4. The stub in full, including `## Frame`.
5. The code:
   - `pipeline_altered_source` and both its callers;
   - `optimize_decide_one`, `run_optimize_autodecide` and the zero-area exit in `src/cli/optimize.rs`;
   - `ops::write_pixel_output` in `src/cli/ops.rs`;
   - `src/analysis/decide.rs`'s kept-source wording;
   - `src/metadata/`;
   - `src/cli/global_flags.rs`;
   - `OUTPUT_EPOCH` in `src/build/cache.rs`.
6. The tests: `tests/cli.rs` (the two Q-M2 tests), `tests/cli_flags_honest.rs` and `tests/build_lock.rs`.
7. A recent shipped spec as the shape to match: `specs/done/SPEC-171-*.md`.

### How to design well here
- **Read the code before writing the spec.** Cite `file:line`.
- **Drive the current behaviour** on a release build of `main` before you describe it, using your own
  `CARGO_TARGET_DIR` in your scratchpad. Give every measurement a negative control, and say what it is.
- **Make inputs with Python or `exiftool`, never with crustyimg.** Read outputs with `exiftool` and
  compare pixels with ImageMagick. A fixture made by the code under test can't fail.
- **Every AC names its surface** (`optimize`, `web`, `apply`, `build`, the build cache, `--json`, the
  test suite), and the Failing Tests section lists each test by name with why it is RED on `main` today.
- **Count the nouns in every AC against the Failing Tests list.** An AC that names five formats needs
  a test for each.
- **Name the negative control for each independent condition** (above), so verify knows what to revert.
- **Fixtures are committed, and small.** Say how each is made: a script under `tests/fixtures/` that
  regenerates it, not a binary nobody can rebuild. Say how large each is.
- List **every source file the build will touch** in Implementation Context.
- Write comments and user-facing text behaviour-first, with no spec or DEC ids.
- `src/metadata` also compiles for wasm. Say how the walker is gated, and include `just wasm-check` in
  the build's gates.
- Say which of your results are macOS-only. Don't claim another OS from a Mac run.

### What to write
- Fill Acceptance Criteria, Failing Tests and Implementation Context. Keep `## Frame`, with the rulings
  added.
- Write the failing tests themselves on `main` only if AGENTS §13 says design commits them there;
  otherwise specify them fully in the spec, so build writes them first.
- The DEC text, the CHANGELOG entry and the docs edits are build-cycle edits. Specify their exact text
  in the spec.
- **The timeline:** mark **design** `[x]` with a 2–4 line summary, and point the build line at
  `prompts/SPEC-173-build.md` (the orchestrator writes it).

### Landing the design
Design commits go straight to `main` (AGENTS §13), with no PR.
1. Run `just advance-cycle SPEC-173 build`.
2. Commit with `git commit -s`; the DCO sign-off is mandatory. Use the message
   `docs(SPEC-173): design the kept-source metadata fix`, with the trailer
   `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
3. **Push in separate tool calls:**
   1. Run `git fetch origin`, then `git rebase origin/main`.
   2. Run `git push origin HEAD:main` on its own, with nothing chained before it and nothing piped
      after it. If it's rejected for being behind, repeat step 1 and then this step.
   3. A "Changes must be made through a pull request" notice can still mean the push landed. Check
      with `git ls-remote origin refs/heads/main`.
   4. ⛔ **If a permission check refuses the push, stop and report** the commits and the exact
      command. Don't retry it in another form.
4. Read back what you pushed: `git show --stat HEAD`.

### Guardrails
- ⛔ No production code, test, script or workflow change on `main`, beyond what AGENTS §13 lets design
  commit. No version bump, no tag, no CHANGELOG edit. No DEC edit at design: specify the text instead.
- Don't move or close any other STAGE-063 entry. Don't touch PROJ-017: it's on hold.
- Don't run `decisions-audit`: it takes over 3 minutes.
- **Never poll CI,** and never write your own wait loop.
- **Shell traps:**
  - a piped command reports the pipe's exit code, so redirect output and read `$?`;
  - zsh doesn't word-split unquoted parameters;
  - macOS has no `timeout(1)`;
  - use `/usr/bin/grep`, `/bin/ls` and `/usr/bin/git` for anything you count;
  - `convert` needs `--format`;
  - if a binary you drive no longer exists, the shell exits 127. That is not a result.
- A target dir shared across worktrees serves a stale library: use a fresh one per binary, and never
  run two differently-featured builds at once.
- Keep scratch files in your session's scratchpad, never in `~`, `/tmp` or the system temp folder.
  Delete your target dirs at the end and report their sizes.
- **Budget ~60 exchanges.**

### Measure your own cost
Your transcript is a JSONL under `~/.claude/projects/<slug>/`. `<slug>` is your working directory's
absolute path with every `/`, `.` and `_` replaced by `-`. Find it by your worktree's slug
(`docs-spec-173-design`), and confirm it contains `SPEC-173 — DESIGN prompt`.
- ⚠ **Dedup by `.message.id`.** Count the input and both cache counts once per id, and take the **MAX**
  `output_tokens`. Include any subagent transcripts.
- **Price** at `.message.model`: Opus $5/$25 per MTok, Sonnet $3/$15. cache_creation costs ×1.25 the
  input rate, and cache_read ×0.10.
- Measure **after** the push. Append a `design` entry to the spec's `cost.sessions` in a final small
  commit, and push it the same way.

### Report back (your final message, which is pasted to the orchestrator)
Plain lists only. The first line is `SPEC-173 design: DONE | BLOCKED`, then the commit SHA on `main`.
Then, short:
- the ACs, one line each, with their surface;
- the failing tests by name, and why each is RED on `main`;
- the walker's contract per format, and the truncated-JPEG decision;
- the pixel predicate, and its measured cost on a 24 MP input;
- the clean BMP, TIFF and truncated-JPEG rows;
- the zero-area exit;
- the epoch bump, and how it meets SPEC-171's tie;
- the three messages as driven, pasted, and the `--json` field;
- the negative controls, one per condition, with the two driven red lines;
- the DEC decision and its text, summarised;
- the build file list, and the fixtures with their sizes;
- the overlap map, with the date and time;
- size, and whether it stayed M;
- anything you found wrong in the frame, and any maintainer questions;
- which results are macOS-only;
- target dirs measured and deleted;
- any push that was refused, with its exact command;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own line.
