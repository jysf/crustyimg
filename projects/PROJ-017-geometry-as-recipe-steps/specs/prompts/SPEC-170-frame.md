# SPEC-170 — FRAME prompt: the test-bed round with the crop control

Cycle: **frame**. Run it in a fresh CLI session, in its own worktree, on **Opus**:

```
just wt docs/spec-170-frame -- --model opus
```

**Reserved: SPEC-170.** The highest spec id on `main` is SPEC-169. Before you allocate, confirm that
SPEC-170 is unused:

```
for b in $(git for-each-ref --format='%(refname)' refs/heads refs/remotes); do /usr/bin/git grep -l 'SPEC-170' "$b" -- . ; done
```

The only expected hit is this prompt. If a spec file or another reservation already uses SPEC-170,
stop and report; don't pick another number. If you recommend a DEC or a DEC amendment, recommend its
content but don't write it.

Your item is the STAGE-060 Spec Backlog entry "**Test-bed round and README.**" Read it in full. It is
the stage's last open entry; when it ships, STAGE-060 can close. Don't touch any other item, except
where this prompt says to.

## The problem
The ddphotos test bed runs the edit page on a real ddphotos site served three ways:
- ddphotos' Vite dev server on :5173;
- the exported build on a plain static server on :8088;
- the exported build on ddphotos' own Apache image on :8089, when Docker is up.

It is a **separate local repository with no git remote**, at
`~/claudia/web/jysites/fogcityphotosandbeyond/crustyimg-ddphotos-testbed`. It is not in crustyimg.
Two rounds hardened the page before any geometry existed: #224 and #227 (green 2026-10-29, browser
checks 40/0 on each server). Its last run on disk is `results/2026-11-04-8cb5f5a.draft.md`, at a
crustyimg commit from before SPEC-161.

Since then STAGE-060 shipped crop on the page: SPEC-161, 163, 164, 165, 166, 167, 168 and 169. The
test bed's `scripts/browser-check.mjs` has **no crop check**. It knows resize, watermark, formats,
sources, theme and phone. Its `scripts/check.py` replays each download's `*.cmd.txt` and `*.toml` on
the ORIGINAL and checks the dimensions, but every recipe it has replayed so far has no `crop` step.

crustyimg's own `tests/ddphotos_page.mjs` (CI's `ddphotos page parity` job) already drives the crop
box headless, against a fake site and a fixture. The stage's criterion asks for more: "The test
bed's browser checks cover the crop control on dev, static and apache, as #227's rounds did." The
entry also asks for the README and CLI-panel wording, and the wasm size delta.

This frame finds out what the round must add, what is already covered, and whether today's `main`
passes on the test bed at all.

## Questions this frame must answer
1. **Today's baseline.** Run `just retest <path>` in the test bed against a **detached worktree of
   crustyimg `origin/main`** (see "Working in the test bed" below). Give:
   - the browser-check pass/fail/skip counts per server;
   - the download checks and the automated checks, with any `KNOWN` or `FIXED?` rows;
   - every failure, quoted.

   Before running it, compare these counts with the 2026-11-04 draft and #227's 40/0. A check that
   regressed since then is a finding in its own right, whether or not crop caused it. If apache is
   skipped because Docker isn't running, say so; don't start Docker yourself. Ask the maintainer in
   your report.
2. **What the in-repo check already proves.** List the rows in `tests/ddphotos_page.mjs` that touch
   crop (H-rows and mutants). For each crop behaviour, say whether the in-repo check covers it, and
   whether the test bed would add something real:
   - a real ddphotos site and its three servers (MIME, compression, `/edit/index.html` paths);
   - real photos: portrait, landscape, 51 MP, the 8000 px panorama, EXIF-rotated, P3, Adobe RGB, and
     the apostrophe file name;
   - the CLI replay on the original, from the same commit;
   - the phone width, touch targets and theme.

   The round should add only what the test bed proves and CI can't. Name what you would leave to
   the in-repo check, and why.
3. **The crop checks the round adds.** Prototype them on a **scratch copy** of
   `scripts/browser-check.mjs` and `scripts/check.py` in your scratchpad, run against the test bed's
   servers, never the working files. At least:
   - open Crop on a landscape, a portrait and the EXIF-rotated photo; the box shows the photo upright;
   - each preset (1:1, 4:5, 3:2, 16:9) and Swap; the size line reads what the copy then measures;
   - a pointer drag of the box and of a corner, then Done; one finished preview, with no render while
     dragging;
   - a crop with the watermark on, including a box small enough that the page blocks Make, with its
     sentence quoted;
   - a copy made from each kind of crop (an untouched preset that emits `aspect`, and a dragged box
     that emits four fractions), in at least two formats;
   - on the phone width (375 px), whether the box, handles and preset buttons fit and are at least
     the touch size the test bed already checks;
   - the edit page's theme in dark and light with Crop open.

   For each, give the pass/fail count per server from your scratch run, and its run time. Say which
   need a 👁 line in `CHECKLIST.md` instead, because no script can judge them.
4. **The CLI replay with crop.** `check.py` runs each download's command and recipe on the original
   and compares dimensions with the page's copy. With a `crop` step:
   - Does the replay still match? An `aspect` crop on the original then resized to the same long
     edge should match within 1 px (DEC-118); a box crop should match exactly at an integer multiple,
     and within 1 px otherwise. Drive it on the real originals, including the 51 MP photo, the
     panorama and the EXIF-rotated one.
   - What does the CLI give when it runs the recipe on a file **smaller** than the copy, which the
     CLI panel warns about since SPEC-164? Drive one case and quote the output.
   - Must `check.py`'s comparison change, and how? Give its current rule (about `:11` and `:368`)
     and the rule you would use.
5. **The negative controls.** Each new check must go red on a real break. On the scratch copy, or on
   an installed copy under the test bed's `work/`, never in crustyimg:
   - break the crop step's order in the installed `recipe.js` (crop after resize), and show the
     replay check red;
   - make the box ignore the orientation (for example skip the oriented size), and show the
     EXIF-rotated check red;
   - make a preset emit the wrong ratio, and show its size-line or dimension check red.

   Quote each red line and the green line after restoring with `just editor <path>`.
6. **The README and the CLI panel.** Read `integrations/ddphotos/README.md` and the CLI panel's text
   in `edit/index.html` and `edit/edit.js`, as they stand on `main`. SPEC-161, 164 and 167 already
   added the Crop row, the reworded "No crop …" limit and the smaller-file sentence. List what still
   reads wrong or stale now that crop shipped:
   - transfer sizes (the README quotes 0.78 MB brotli, 1.17 MB gzip, 3.9 MB uncompressed; what are
     they today?);
   - the "Testing" notes, and anything that says the page can only resize and watermark;
   - anything about straighten, which moved to STAGE-059 on 2026-12-09 and must not be promised;
   - the CLI panel's lines when a crop is in the recipe.

   Quote each line you would change and your replacement. If nothing is stale, say so; don't invent
   edits.
7. **The wasm size delta.** STAGE-060's Success Criteria now read "slim brotli +807 B on CI from this
   stage's own specs (+185 SPEC-163, +622 SPEC-165), +0.10%; later specs add theirs." Did SPEC-166,
   167, 168 or 169 change the slim bundle? Read the size banner from the `ddphotos page parity` job's
   `Parity harness` step (and `scripts/wasm-slim-gate.mjs`'s line) on the CI runs of those specs'
   merge commits, and on the latest `main`. Give the stage's total growth with run ids. Say which
   numbers you measured and which you quoted.
8. **Where each change lands, and how it is proved.** The round touches two repositories:
   - **crustyimg:** README and CLI-panel wording, the stage's size line. This lands through a PR.
   - **the test bed:** new checks in `browser-check.mjs`, `check.py`, `CHECKLIST.md`, `README.md`,
     and a results file. It has no remote; its commits are local, and the maintainer commits its
     results.

   Say what the spec's acceptance should rest on, given that CI can't run the test bed. For
   example: a results file committed in the test bed at the build's crustyimg commit, with its
   counts quoted in the spec's Build Completion. Say whether verify can re-run `just retest`, and how
   long one run takes.
9. **The DD Photos app.** #227 also checked the page inside the DD Photos desktop app (1.0.20). Is
   that worth a crop check in this round, or a 👁 checklist line? Don't install or upgrade the app;
   if it's present, say which version.

## Settled; don't re-open
- **Crop only.** Straighten moved to STAGE-059 on 2026-12-09 (maintainer). No straighten checks, no
  angle control, no promise of it in the README.
- **No page behaviour change.** This round tests and documents the page. If the test bed finds a real
  bug in the page, report it with its evidence and recommend where it goes (a fix in this spec if
  it's a few lines, or a new backlog entry); don't fix it in the frame.
- **No ddphotos change.** `vendor/ddphotos/` stays a pinned, unmodified submodule, and no Edit
  button. That is Doug's call.
- **The prebuilt edit-page zip stays out** (`guidance/ideas.yaml`, #225's proposal).
- The slim gate (SPEC-169) and the full gate don't move.

## Working in the test bed
Read the test bed's own `CLAUDE.md`, `README.md`, `CHECKLIST.md`, `justfile` and `scripts/` first.
Its hard rules bind you:
- never edit `vendor/ddphotos/`; `git -C vendor/ddphotos status --short` must be empty at the end;
- browser checks run only in Playwright's headless Chromium with a throwaway profile, **never the
  maintainer's browser**;
- Python stays stdlib-only and runs under `python3 -I`.

For the frame:
- **Don't edit the test bed's tracked files and don't commit there.** Prototype in your scratchpad.
  The only things you may create in it are what its own recipes write: `work/` (generated) and a
  `results/<date>-<sha>/` run with its `.draft.md`. Leave those uncommitted, and leave the
  untracked files already present (`CLAUDE.md` and the earlier results directories) untouched.
  Record `git status --short` at the start and at the end.
- **crustyimg's code** comes from a **detached worktree** of `origin/main` in your scratchpad
  (`git worktree add --detach <scratch>/crustyimg-main origin/main`), passed to `just editor` or
  `just retest` as a path. `just editor main` would instead check out into the test bed's own
  `work/crustyimg/` clone; either is acceptable, but say which you used. Remove your worktree at
  the end with `git worktree remove`.
- `just editor` builds the slim wasm and the CLI. Set `CARGO_TARGET_DIR` to a folder in your
  scratchpad when you can, and say whether the test bed's script honours it. Run builds and
  `just retest` in the background if they may exceed 2 minutes.
- **Leave no servers running.** End with `just stop`, and confirm with
  `pgrep -fl 'serve-static.py|vite|testbed-apache'` that nothing of the test bed's is left.
- If any harness writes to the system temp folder, count `"$(getconf DARWIN_USER_TEMP_DIR)"` entries
  it created before and after, and delete none of the existing ones.

## Rules every frame session follows
**You are the frame cycle only.** Your job is a go/no-go verdict plus a spec stub that is sized and
scoped correctly. You don't write acceptance criteria, failing tests, Implementation Context or any
DEC.

The maintainer will paste this prompt into a fresh CLI session and paste your final message back to
the orchestrator, so your final message must stand on its own. **Write it as plain lists, not
box-drawn tables.**

### Step 0 — get onto current `main`
Run `git fetch origin`, then `git checkout --detach origin/main`. If `git status` shows you are in
the maintainer's main checkout rather than a worktree, stop and say so.

### Read first
1. `/AGENTS.md`: §2 sizing, §8 cycles, §10 backlog, §13 git, §15 and §16.
2. STAGE-060
   (`projects/PROJ-017-geometry-as-recipe-steps/stages/STAGE-060-ddphotos-edit-page-crops-and-straightens.md`):
   your item, the Success Criteria, the re-scope note, and the `**Count:**` line.
3. `integrations/ddphotos/README.md`, `edit/index.html`, `edit/edit.js`, `edit/recipe.js` and
   `edit/worker.js`.
4. `tests/ddphotos_page.mjs` and `tests/ddphotos_parity.mjs`, and the `justfile` recipes
   `ddphotos-edit-install`, `ddphotos-parity` and `ddphotos-page`.
5. DEC-118 and DEC-120, and the `## Frame` sections of SPEC-161, SPEC-164 and SPEC-167 in
   `specs/done/`.
6. PRs #224 and #227 (`gh pr view <n>`), for what each round checked and how it reported.
7. The test bed's files, as above, and its latest draft results.

### The CI evidence
Read logs; don't push anything. Use `gh run list --workflow CI --branch main --limit 30`, then
`gh run view <id> --log`. Read each run you need once.

### Allocate the id
Run `just new-spec "Test-bed round with the crop control" STAGE-060 PROJ-017`.
- If it gives anything other than SPEC-170, `git mv` the spec and its timeline to SPEC-170, and fix
  the id inside both.
- Then run `just advance-cycle SPEC-170 frame`.

### What to write into the stub
- **Front matter:** `type`, `priority` and `complexity` (your sizing); `value_link`; `references`:
  DEC-118, DEC-120, SPEC-161, SPEC-164, SPEC-167, SPEC-169; `cycle: frame`.
- **`## Context` and `## Goal`:** what the test bed doesn't cover today, and what holds when this
  ships.
- **A `## Frame` section directly after `## Goal`**, containing:
  - the verdict;
  - today's baseline per server, with the run's results directory and crustyimg SHA;
  - the in-repo check versus the test bed, behaviour by behaviour;
  - the crop checks prototyped, with their counts and times;
  - the CLI replay with crop, and the rule `check.py` should use;
  - the negative controls with their lines;
  - the README and CLI-panel lines to change, quoted;
  - the size delta, with run ids;
  - where each change lands, and what acceptance rests on;
  - sizing;
  - scope in and out;
  - the rough build file list, per repository;
  - the open maintainer questions, each with your recommendation.
- **`### Out of scope (for this spec specifically)`**, filled in from your scope boundary.
- Leave Acceptance Criteria, Failing Tests and Implementation Context as template placeholders.
- **The timeline:** mark **frame** `[x]` with a 2–4 line summary. Add `[ ]` lines for design
  (`prompts/SPEC-170-design.md`), build, verify and ship.
  - If the round is small enough that design and build could be one cycle, ask the maintainer; don't
    merge the cycles yourself.
  - If the test-bed work and the crustyimg wording should be two specs, say so as a question; don't
    split it yourself.

### Landing the frame
Frame commits go straight to `main` (AGENTS §13), with no PR.
1. On **go**, run `just advance-cycle SPEC-170 design`. On no-go, leave `cycle: frame`.
2. In STAGE-060's backlog, change your item's `- [ ] (not yet written)` marker to
   `- [ ] **SPEC-170** (framed <date>)`.
   - File any finding outside this spec as a new `- [ ] (not yet written)` entry in the stage it
     belongs to, or in `guidance/ideas.yaml` if it has no stage (AGENTS §10). A page bug found by the
     baseline belongs in STAGE-060 only if it blocks closing the stage; say which.
   - Update the `**Count:**` line from greps you've just run, and show them. Today it reads
     `11 resolved (9 shipped specs, 1 folded, 1 moved) / 0 active / 1 pending`. Expect
     `11 resolved (9 shipped specs, 1 folded, 1 moved) / 1 active / 0 pending`, plus any entries you
     file.
3. Commit with `git commit -s`; the DCO sign-off is mandatory. Use the message
   `docs(SPEC-170): frame the test-bed round with the crop control`, with the trailer
   `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
4. **Push in separate tool calls**, per AGENTS §13:
   1. Run `git fetch origin`, then `git rebase origin/main`. The rebase is safe because you push only
      to `main`.
   2. Run `git push origin HEAD:main` on its own, with nothing chained before it and nothing piped
      after it. If it's rejected for being behind, repeat step 1 and then this step.
   3. A "Changes must be made through a pull request" notice can still mean the push landed. Check
      with `git ls-remote origin refs/heads/main`.
   4. ⛔ **If a permission check refuses the push, stop and report.** Name the commits and give the
      exact command for the maintainer to run. Don't retry it in another form, and don't claim the
      push happened.
5. Read back what you pushed: `git show --stat HEAD` and the STAGE-060 diff.

### Guardrails
- ⛔ No code, test, script or workflow change on crustyimg's `main`. No DEC, no version bump, no tag,
  no CHANGELOG edit. Nothing leaves your scratchpad except the spec, its timeline and the stage file.
- ⛔ No commit in the test bed, and no edit to its tracked files.
- Don't move or close any other STAGE-060 entry, and don't change STAGE-060's status.
- **Never drive the maintainer's browser.** Headless Playwright Chromium only, as the test bed's
  rules say.
- Don't run `decisions-audit`: it takes over 3 minutes.
- **Never poll CI,** and never write your own wait loop.
- **Shell traps:**
  - a piped command reports the pipe's exit code, so redirect output and read `$?`;
  - zsh doesn't word-split unquoted parameters, and `${R}:` needs braces;
  - macOS has no `timeout(1)`;
  - use `/usr/bin/grep`, `/bin/ls` and `/usr/bin/git` for anything you count.
- Keep scratch files in your session's scratchpad, never in `~`, `/tmp` or the system temp folder
  (the test bed's own `work/` and `results/` are the exception, as above).
- **Budget ~60 exchanges.**

### Measure your own cost
Your transcript is a JSONL under `~/.claude/projects/<slug>/`. `<slug>` is your working directory's
absolute path with every `/`, `.` and `_` replaced by `-`. Your first message is a short paste line,
so find the transcript by your worktree's slug (`docs-spec-170-frame`), and confirm it contains
`SPEC-170 — FRAME prompt`.
- ⚠ **Dedup by `.message.id`.** Count the input and both cache counts once per id, and take the
  **MAX** `output_tokens`. Include any subagent transcripts under the session's `subagents/` folder.
- **Price** at `.message.model`: Opus $5/$25 per MTok, Sonnet $3/$15. cache_creation costs ×1.25 the
  input rate, and cache_read ×0.10.
- Measure at your last turn, **after** the push. Append a `frame` entry to the spec's `cost.sessions`
  in a final small commit, and push it the same way.

### Report back (your final message, which is pasted to the orchestrator)
Plain lists only. The first line is `SPEC-170 frame: GO | NO-GO`, then the commit SHA on `main`.
Then, short:
- today's baseline per server (browser, download and automated counts), with the results directory
  and crustyimg SHA, and every failure quoted;
- what the in-repo check already covers, and what only the test bed can prove;
- the crop checks prototyped, with counts and times per server;
- the CLI replay with crop, and the `check.py` rule you recommend;
- the negative controls, with their lines;
- the README and CLI-panel lines to change;
- the stage's size delta, with run ids;
- where each change lands, and what acceptance rests on;
- size and why, scope in and out;
- the rough build file list, per repository;
- maintainer questions, each with your recommendation (including Docker for apache, if it was down);
- any page bug the round found, and where you filed it;
- the test bed's `git status --short` at start and end, the results directories you created, and
  confirmation that no server is left running;
- any push that was refused, with its exact command;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own
  line.
