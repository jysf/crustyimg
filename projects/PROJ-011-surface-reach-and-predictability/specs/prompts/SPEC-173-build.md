# SPEC-173 — BUILD prompt: a kept source file keeps its XMP and IPTC

Cycle: **build**. Run it in a fresh CLI session, in its own worktree, on **Sonnet** (verify runs on
Opus):

```
just wt fix/spec-173-kept-source -- --model sonnet
```

The spec is
`projects/PROJ-011-surface-reach-and-predictability/specs/SPEC-173-a-kept-source-file-keeps-its-xmp-and-iptc.md`,
at `cycle: build`, designed in 01ee50a0 (cost entry 439c993b). **The spec is your whole contract.** It
has 14 ACs, tests FT-1 to FT-38 plus one unnumbered sibling of FT-35, controls NC-1 to NC-14, the exact
text for the docs, CHANGELOG, help and DECs, and the file list. Build what it says. Where it's wrong,
stop and report; don't redesign it.

This is a 0.9.0 blocker: `optimize` ships some source files with their GPS location. The release is held
for it.

The maintainer pastes your final message back to the orchestrator, so it must stand on its own.
**Write it as plain lists, not box-drawn tables.**

## Settled; don't re-open
- The four maintainer rulings (2026-12-26), in the spec's `### Open maintainer questions`.
- **One library break is accepted by the design:** the public `ExplainTrace` gains `source_not_kept`. It
  gets its `### Breaking` line, as the spec words it. `ImageInfo` doesn't change.
- The walker is `pub(crate)` and native only. There is no fuzz target, no new dependency and no new flag.
- `OUTPUT_EPOCH` goes 1 → 2. `OUTPUT_EPOCH_GOLDEN_DIGEST` doesn't change. If a golden moves, stop and
  report.
- The two bugs under "Seen, and not part of this spec" (the animation warning, and `kept other`) stay as
  they are.

## Two additions to the spec
1. **FT-27 and FT-28 need the AVIF gate too.** Both read `exif.avif`, and the spec gates only FT-16 and
   FT-18. Put `#[cfg(feature = "avif")]` on every test, or part of a test, that needs an AVIF encode. Keep
   FT-28's `clean.jpg` and `exif.jpg` half running without the feature. Record this under Deviations.
2. **FT-23 runs on every CI leg in a debug build.** Report its time. If it takes more than about 20
   seconds, stop and report the time; don't cut the sweep down yourself.

## Reference: the design's prototype
The design session's scratch copy may still be at
`/private/tmp/claude-501/s/335029213143/scratchpad/proto`. It isn't committed, and a reboot can remove it.
If it's there, you may copy from it:
- `tests/fixtures/kept_source/` (21 fixtures and `make.py`) and `tests/kept_source.rs`;
- `src/metadata/keep.rs`, as a starting point.

**It's a prototype, not the contract.** Read every line you take against Calls 1 to 9. Known gaps:
- it calls `unwrap_or_default()` where nothing may be kept and no candidate was solved. The spec wants a
  typed error there, never an empty file;
- FT-22's and FT-33's extra rows (four each), FT-22's GIF-without-trailer row, FT-27 to FT-31, FT-36 and
  FT-28's unit row aren't written;
- comments may name specs or DECs. Remove those.

Don't edit that folder, and don't build in it. If it's gone, write everything from the spec.

## Step 0 — check
1. Run `git fetch origin`, then `git checkout --detach origin/main`.
2. ⛔ Go on only if all of these hold; otherwise stop and report:
   - the spec reads `cycle: build`, and `## Failing Tests` is filled in;
   - `git status` shows a worktree, not the maintainer's main checkout;
   - `gh pr list --state open --json number,title,files` lists no PR that touches a file in the spec's
     `### Files the build touches`.
3. Re-run the overlap map: `git branch -r`, then diff each branch ahead of `main` against it. The design
   left four branches unchecked; look at their commits. Record what you find, with the date and time, in
   Build Completion.
4. Read, in order:
   - the spec in full;
   - `/AGENTS.md` §12, §13, §15 (build, verify and the output-epoch duty) and §16;
   - `projects/PROJ-011-surface-reach-and-predictability/HANDOFF.md`, "Traps this wave paid for". Traps 2,
     7, 10, 11, 13 and 14 apply here;
   - every source file in the spec's list, before you change it.

## The build
1. **Branch:** `git checkout fix/spec-173-kept-source` (`just wt` made it), or `git checkout -b` if it
   doesn't exist. It must sit on `origin/main`. Set `agents.implementer` to the model you are running on.
2. **Fixtures and tests first.** Add `tests/fixtures/kept_source/` with `make.py`, then the tests.
   - Fixtures never come from crustyimg. If you regenerate them, record the tool versions.
   - Check with `git diff --cached --numstat` that git treats every image as binary (`-  -`), so that a
     Windows checkout can't change line endings inside one.
   - Run the tests and **quote each red row's failure message**. Compare it with the spec's. A test that
     is red for another reason isn't red.
   - Record which assertion fails first in FT-7; the design didn't.
   - FT-10 to FT-17 and FT-36 are green on `main` by design. The walker's unit tests don't compile yet.
   - No test may skip silently. None of them needs a tool on `PATH`.
3. **Checkpoint:** commit the fixtures and tests with `git commit -s`, push (see Pushing), and open a
   **draft** PR:
   - title `fix(SPEC-173): ship a kept source without its metadata`;
   - the body names the spec and the blocker, lists the files, and ends with
     `🤖 Generated with [Claude Code](https://claude.com/claude-code)`.
4. **The walker,** `src/metadata/keep.rs`, to Call 1 and Call 2.
   - Every read goes through the one bounded helper. No `unwrap`, `expect`, `panic` or unchecked slice.
   - When a file doesn't fit the contract, return `No`. Don't widen an allow-list to make a test pass: if
     a clean file from a common encoder is refused, stop and report it.
   - The module comment states the limit: bytes hidden inside the coded image data aren't seen.
5. **The rest of the code,** to Calls 3 to 9: the pixel comparison at both sites, the size to beat, the
   zero-area exit, the epoch, the notes, `source_not_kept`, `R6_KEEP_GPS` and the `meta copy` help.
   - Delete `pipeline_altered_source`. Then grep for its name, and for the stale comments the spec lists.
     Show zero hits, and cite the grep.
   - Existing tests change only where the spec's "Existing tests that change" says so. If any other test
     goes red, stop and report it; don't edit it.
6. **The text.** Make every edit under `### The text build writes`, word for word: the docs, the
   CHANGELOG, the new DEC-121, and one pointer line each in DEC-048 and DEC-075. Use the block-list
   `affected_scope` form (trap 7). First confirm that DEC-120 is still the highest on `main`. Then run
   AC-14's grep and show that it prints nothing.
7. **Local gates,** each feature set with its own `CARGO_TARGET_DIR` in your scratchpad. Redirect output,
   then read `$?`, never through a pipe:
   - `cargo fmt --check`;
   - `cargo clippy --all-targets -- -D warnings`, and the same with `--no-default-features` and with
     `--features webp-lossy`;
   - `cargo test`, `cargo test --no-default-features`, and `cargo test --features webp-lossy`;
   - `just wasm-check`, `just wasm-test` and `just wasm-test-slim`. The design never ran the last two;
   - `scripts/ci-code-paths.sh --self-test`, if you add an `include_bytes!` or `include_str!`.
8. **Drive a release build by hand,** and paste the output:
   - the pinned and auto "kept" notes, the size note for an AVIF, a TIFF and a BMP, the `CannotCheck`
     note, `-Q`, `--json`, and the `--keep-gps` refusal;
   - `[watermark, optimize]` on `clean.jpg`, showing that the output has the mark;
   - `exiftool -a -G1 -s` on the kept outputs of `xmp.jpg`, `iptc.jpg`, `xmp.png` and `exif.webp`;
   - a build cache filled by `main`'s binary and then read by yours: 0 cached, and clean outputs.
9. **Negative controls,** each on a scratch copy, one at a time, never on the file under test.
   - Drive NC-1 (with `main`'s code put back exactly), NC-2, NC-4 and NC-7, and the undriven NC-10 to
     NC-14. Verify repeats the rest.
   - Before each run, show that the copy differs (`cmp`) and that the edit matched exactly once.
   - Paste the red set and one failure message, read off the run. Where a set differs from the spec's
     cell, correct the cell and name the edit.
   - NC-10 needs a source with a candidate between the two sizes. Find one and add it as a test row, or
     record the search that found none.
   - Reverting source doesn't rebuild the binary: rebuild after every revert.
10. **Commit and push the code** as a second checkpoint. Then start `gh pr checks <N> --watch` **once, in
    the background**, and don't wait on it.
11. **CI.** When the watch exits, read each leg's log once:
    - the three `build / test / clippy / fmt` legs. The `kept_source` tests, the walker's unit tests and
      FT-32 run on Linux and Windows for the first time here, so quote their result lines from those legs;
    - `lean`, `webp-lossy`, `msrv`, the wasm round trip and the slim wasm size gate;
    - the ubuntu leg's `Output epoch moves with the goldens` line.

    If any leg fails, paste the FAIL lines with the run and job ids, and stop; don't re-run it. A green
    macOS run is not the matrix.
12. **Build Completion.** Fill it in:
    - the branch and the PR;
    - every file, from `git diff --name-only origin/main...HEAD`, with a phrase on each;
    - each AC ticked with its evidence (tick them in `## Acceptance Criteria` too);
    - each FT's red, then green;
    - the controls' red sets, FT-23's time, and the CI lines with run and job ids;
    - deviations and follow-ups, or "none", and the three reflection answers.
13. **Cost and cycle.** Measure your cost (below), add a `build` entry to `cost.sessions`, run
    `just advance-cycle SPEC-173 verify`, commit, and push. **The PR stays a draft.**

## Pushing
- Each push is its own plain tool call, with nothing chained before it and nothing piped after it
  (AGENTS §13). The first one is `git push -u origin HEAD:fix/spec-173-kept-source`.
- ⛔ On a refusal, stop and report the commits and the exact command. Don't retry it in another form.
  Check `git ls-remote` before saying that anything landed.
- Never rebase the branch once it is on GitHub, and never force-push. If a push is rejected as behind, run
  `git pull --no-rebase origin fix/spec-173-kept-source` and push again.
- Every commit uses `git commit -s` (DCO), and a `Co-Authored-By: Claude <model> <noreply@anthropic.com>`
  trailer that names the model you are actually running on.

## Guardrails
- ⛔ **Nothing on `main`.** All work is on the branch. The orchestrator keeps the timeline and the stage
  file. Don't edit either.
- ⛔ **On the branch, only these:** the files in the spec's `### Files the build touches`, plus the spec
  itself (its front matter, Build Completion, AC ticks, corrected control cells and cost). No
  `Cargo.toml`, no workflow, no other DEC, no version bump, no tag. In `src/build/`, only `cache.rs`'s
  epoch and FT-32.
- Everything in the spec's `### Out of scope` and `### Left for the notes fix` stays as it is.
- No `gh pr ready`, and no merge.
- **Never poll CI,** and never write your own wait loop. The one background `--watch` is enough.
- Don't run `decisions-audit`: it takes over 3 minutes.
- **Shell traps:**
  - a piped command reports the pipe's exit code;
  - zsh doesn't word-split unquoted parameters, and `${R}:` needs braces;
  - macOS has no `timeout(1)`;
  - use `/usr/bin/grep`, `/bin/ls` and `/usr/bin/git` for anything you count;
  - a manifest wants integer `version = 1`, a recipe wants string `version = "1"`;
  - `exiftool` pads XMP unless you pass the spec's `Compact` option, and then FT-1 can't fail on `main`.
- Comments and user-facing text are behaviour-first, with no spec or DEC ids. DEC-121 and the two pointer
  lines are the exception.
- Keep scratch files and target dirs in your scratchpad. A target dir shared between worktrees or feature
  sets serves a stale library. At the end, measure and delete every target dir and scratch copy you made,
  and report their sizes.
- **Budget ~100 exchanges.** If you reach it before CI, push what you have, fill in Build Completion with
  what's done and what's left, and report.

## Measure your own cost
Your transcript is a JSONL under `~/.claude/projects/<slug>/`. `<slug>` is your working directory's
absolute path with every `/`, `.` and `_` replaced by `-`. Find it by your worktree's slug
(`fix-spec-173-kept-source`), and confirm it contains `SPEC-173 — BUILD prompt`.
- Dedup by `.message.id`: count the input and both cache counts once per id, and take the **MAX**
  `output_tokens`. Include any subagent transcripts.
- Price at `.message.model`: Sonnet $3/$15 per MTok, Opus $5/$25. cache_creation costs ×1.25 the input
  rate, and cache_read ×0.10.
- Measure just before the final commit, and say in the entry's note what it leaves out.

## Report back (your final message, which is pasted to the orchestrator)
Plain lists only. The first line is
`SPEC-173 build: draft PR #<N> at <head SHA> — CI <green | red: legs>`. Then:
- each AC on one line, with its evidence;
- each FT's red and green, one line each, with FT-7's first failing assertion;
- the controls driven, each with its red set and proof that its copy differed, and what NC-10 found;
- the messages as driven, pasted, and the `--json` line;
- FT-23's time, locally and on the slowest CI leg;
- the CI lines from Linux and Windows, `lean`, `webp-lossy`, `msrv`, wasm, and the epoch step, with run
  and job ids;
- what you took from the prototype, and what you changed in it;
- what the overlap re-check found, the four unchecked branches included;
- deviations, follow-ups, and the three reflection answers;
- target dirs measured and deleted;
- any push that was refused, with its exact command;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own line.
