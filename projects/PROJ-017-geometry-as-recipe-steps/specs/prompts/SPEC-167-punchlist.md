# SPEC-167 — PUNCH LIST prompt: one stray comment, M31, and the spec's stale test code

Cycle: **build (punch list)**. Fresh CLI session, own worktree, **Sonnet**. You did not design,
build or verify SPEC-167. Its PR #277 is **already merged** (`9d43738a`, 2026-12-03). Verify ran on
`main` after the merge and found the page correct everywhere it drove it. What's left is one stray
CSS comment and three pieces of the spec's text. No item changes what the code does, so no
re-verify follows.

```
just wt fix/spec-167-punch -- --model sonnet
```

Put the worktree on `main`. The fresh branch has nothing on it to lose:
```
git fetch origin main
git reset --hard origin/main
```

`main` was `946a87d1` (docs only after the merge) when this was written. Confirm
`git diff --stat 9d43738a HEAD -- integrations tests decisions` is empty; if it isn't, stop and
report. You open a **new draft PR** from this branch. Push with
`git push -u origin HEAD:fix/spec-167-punch` the first time and `git push` after that. If a push is
refused, stop and report the exact command; don't work around it.

The maintainer will paste your final message back to the orchestrator, so it must stand on its
own. **Write it as plain lists, not box-drawn tables.**

## What to fix (settled; don't re-decide)
All four items are **wording**: text only, behaviour unchanged.

1. **The stray comment in `integrations/ddphotos/edit/edit.css`** (line ~388, just before
   `.crop-view`):
   `/* `.frame img` sets a display, which would otherwise show a hidden preview. */`
   It describes a `.frame img[hidden]` rule the design dropped, so it sits over nothing. **Delete
   the comment and the blank line after it.** The rule that does this job is `[hidden]` at
   `edit.css:45`, which already has its own comment. Delete the same line from the spec's CSS block
   in "The CSS (`edit.css`, appended)" (line ~724), so the spec and the file agree.
2. **M31 in the spec's mutation table** (line ~1078), its mention at line ~988, and the summary at
   line ~1086. As written, M31 "removes" a rule that the final page never had, so its run was an
   identical copy of the page and tested nothing. Replace it with the real removal, driven by you:
   - In a scratch copy of the page, delete the `[hidden] { display: none !important; }` rule at
     `edit.css:45` (the rule only, keep its comment or not, your call; say which). Assert the edit
     matched once and the copy differs.
   - Run the page check against it through `DDPHOTOS_EDIT_DIR`, and read its red set off the run.
     Verify read **13 red, including A1** (`the preview's display in crop mode block, expected
     none`). Quote your own A1 line and list your own red set. If yours differs from verify's, record
     yours and say so.
   - Rewrite the cell as **M31**: "the `[hidden]` rule at `edit.css:45` removed", with your red set
     and A1's line. Remove M31 from the green list and the "redundant rule" wording, at line ~988
     and in the summary. The summary then reads 30 mutants, **26 red, 4 green** (M5a, M13, M18, M18b,
     all equivalent).
3. **The spec's test code predates the scrollbar fix** (`6e0b1129`, ruled 2026-12-03). Sync the
   spec with `tests/ddphotos_page.mjs` on `main`, which is the source of truth:
   - "The helpers": the `openPhoto` block (line ~1224) lacks the `clientWidth` read and its `Stop`
     (`tests/ddphotos_page.mjs:369–380` or so). Paste the harness's `openPhoto` exactly.
   - "The rows": D7's block (line ~1500–1520) lacks the two `Emulation.setScrollbarsHidden` calls
     after its `setDeviceMetricsOverride` calls. Paste the harness's D7 exactly.
   - "The harness changes, before the rows": add one bullet for the `setScrollbarsHidden` call after
     the first metrics override (`tests/ddphotos_page.mjs:~507`), with its reason: a classic
     scrollbar takes 15 px on Linux, and the rows' literals assume none.
   - The sentence at line ~1182, "W's 1600 px is shown 823.984375 CSS px wide at 1200 × 900", gains
     "with scrollbars hidden". Add verify's measurement as one clause: with a 15 px scrollbar, W
     shows 808.984375 px wide (ratio `0.505615234375`), and the drag still moves by the CSS distance
     over that ratio, rounded once.
   - Check with a `diff` that each pasted block now equals the harness's lines. Quote the empty
     diffs.
4. **The spec's `## Build Completion`: add one subsection, change nothing else in it.** Add
   `### Punch list (verify)` at its end, holding items 1–3 as done, M31's red set and A1's line, the
   page check's last line, and the CI snapshot. Ship corrects the rest of Build Completion on
   `main` after this merges.

## Not yours
Ship handles these on `main` after the merge. Don't edit them:
- the rest of Build Completion (the PR line, the CI paragraph, the reflection, the deviations, the
  follow-ups, the cost note);
- the optional cleanups verify listed (16:9 on portrait, a blur row, DEC-120's line wrap, literal
  comments);
- H14: its flakiness gets its own PR. Don't touch its row or its bound;
- `guidance/ideas.yaml`, the STAGE-060 file and the timeline.

Stay in two files: `integrations/ddphotos/edit/edit.css` and the SPEC-167 spec (the sections named
above and `cost.sessions`). `git diff --stat origin/main` must show nothing else. `edit.js`,
`index.html`, `recipe.js`, `worker.js`, both harnesses and DEC-120 stay unchanged.

## Temp folders (set up before the first run)
- Before the first run, count the system temp folder's `ddphotos-*` folders and their size, with
  `/bin/ls -d "$(getconf DARWIN_USER_TEMP_DIR)"ddphotos-*`. Don't delete any of them: some belong to
  other sessions.
- Run every page check with `TMPDIR` set to a folder in your scratchpad that already exists. After the
  first run, confirm the folders landed there; stop if they didn't.
- Empty that folder after you've read each run. A page-check run leaves hundreds of MB.
- At the end, count the system temp folder's `ddphotos-*` again and report both counts.

## Check it
- `just ddphotos-page` on your branch, with your own `CARGO_TARGET_DIR`, stdout redirected, reading
  `$?`. It must exit 0 with `ddphotos-page: 58 rows, 0 failed`. Quote that line and H14's time.
- The M31 red run (item 2), showing `EDIT_DIR overridden: <copy>`.
- `git status --porcelain` empty after each run.
- `/usr/bin/grep -n 'would otherwise show a hidden' integrations/ddphotos/edit/edit.css <spec>` finds
  nothing.
- No Rust, wasm or harness changed, so no parity run and no cargo matrix. CI runs on push.

## Guardrails
- Every commit uses `git commit -s` and ends with
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
- **Push in its own plain tool call**: just the `git push` line, with nothing chained or piped
  before or after it. Rebase only before your **first** push; once the branch is on GitHub, never
  rebase it. If a later push is rejected as behind, `git pull --no-rebase` and push again. Never
  force-push.
- ⛔ The PR stays a **draft**, titled `docs(ddphotos): SPEC-167 punch list: a stray comment, M31 and
  the spec's test code`. No `gh pr ready`, no merge, no version bump, no tag.
- **Never poll CI.** After your last push, run `gh pr checks <N> --watch` once in the background,
  and don't write your own wait loop. When it exits, take one snapshot at the PR's head SHA, every
  leg. H14 is a known flaky row (143–241 ms on CI against a 200 ms bound): if the page leg fails on
  H14 alone, record it and don't re-run.
- A piped command reports the pipe's exit code, so redirect and read `$?`. zsh doesn't word-split
  unquoted parameters, and `${H}:` needs braces. macOS has no `timeout(1)`.
- `rtk` can truncate `grep` and `git log`, so use `/usr/bin/grep` and `/usr/bin/git` for anything
  you count.
- Never share a `CARGO_TARGET_DIR` with another session; delete yours when you're done, measuring it
  first. Write scratch files only in your session's scratchpad.
- **Never drive the maintainer's browser.** The page check starts its own headless Chrome.
- **Budget ~35 exchanges.**

## When you finish
- **Measure your own cost.**
  - Your transcript is a JSONL under `~/.claude/projects/<slug>/`. `<slug>` is your working
    directory's absolute path with every `/`, `.` and `_` replaced by `-`.
  - Find it **by content, not recency**:
    `/usr/bin/grep -l "SPEC-167 — PUNCH LIST prompt" ~/.claude/projects/<slug>/*.jsonl`.
  - Dedup by `.message.id`. Take the input and both cache counts once per id, and the **MAX**
    `output_tokens`.
  - Price at Sonnet: $3/$15 per MTok, cache_creation ×1.25 the input rate, cache_read ×0.10.
  - Append a `punchlist` entry to the spec's `cost.sessions` with `tokens_total`, a
    `tokens_breakdown`, `estimated_usd` and the rate anchors. Commit and push it (its own plain push)
    before your final message.

## Report back (your final message — it is pasted to the orchestrator)
Plain lists only. The first line is
`SPEC-167 punch list: draft PR #<N> at <head SHA> — CI <green | red: legs>`.

Then, briefly:
- `git diff --stat origin/main`;
- items 1–4, each with what changed, quoted where it's text;
- M31's red set and A1's line, and whether it matches verify's 13;
- the three empty `diff`s from item 3;
- the page check's last line and H14's time;
- the system temp folder's `ddphotos-*` counts before and after, and the space freed;
- anything that didn't go as written;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own
  line.
