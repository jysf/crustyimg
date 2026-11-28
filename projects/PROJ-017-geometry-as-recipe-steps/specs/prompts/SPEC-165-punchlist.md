# SPEC-165 — PUNCH LIST prompt: one decision sentence and two harness comments

Cycle: **build (punch list)**. Fresh CLI session, own worktree, **Sonnet**. You did not design,
build or verify SPEC-165.

Verify found the code correct everywhere it tested it:
- 1,000 of 1,000 export answers agreed with native `apply`;
- 12,000 of 12,000 plans agreed with its own model;
- 0 of 180 edge edits were refused by the CLI;
- no unmarked output on any of five races it ran in Chrome;
- every mutant went red where expected;
- CI green on all 17 legs at `c631e7c`.

What's left is one decision sentence that claims too much, and two comments plus one error message
in the harness that describe history instead of what the code does. No item changes behaviour, so
no re-verify follows.

```
just wt fix/spec-165-punch -- --model sonnet
```

Put the worktree on the PR's code. The fresh branch has nothing on it to lose:
```
git fetch origin feat/spec-165-watermark-fit:refs/remotes/origin/feat/spec-165-watermark-fit
git reset --hard origin/feat/spec-165-watermark-fit
```
Push to the PR branch with `git push origin HEAD:feat/spec-165-watermark-fit`. Draft PR #275's head
was `c631e7c` when this was written.
- If the head has moved, stop and report.
- If a push is refused, stop and report the command. Don't work around it.
- Check `git ls-remote` before saying anything landed.

The maintainer will paste your final message back to the orchestrator, so it must stand on its
own. **Write it as plain lists, not box-drawn tables.**

## What to fix (settled; don't re-decide)
All three items are **wording**: text only, behaviour unchanged.

1. **DEC-119 rule 3 claims too much.** The file is
   `decisions/DEC-119-the-edit-page-asks-the-engine-whether-its-watermark-fits-and-blocks-make-when-no-size-does.md`.
   Rule 3's last bullet reads "no recipe is offered, and `pixelRecipe` throws on a blocked edit."
   That's false on one path, which verify drove in Chrome:
   1. a Make is still encoding;
   2. within 0–20 ms the form changes to an edit that is blocked;
   3. `#result` then shows the earlier copy and recipe, which carry the mark.

   Rewrite the bullet so it says:
   - a blocked plan offers no copy or recipe of its own, and `pixelRecipe` throws on a blocked edit;
   - a copy made from an earlier form can still show if the form changed while that copy was being
     encoded, and it carries the mark.

   Leave the paragraph after it ("The page never makes an unmarked copy on its own …") as it is: it
   holds. Don't change `affected_scope`.
2. **`forcedEdit`'s doc comment misstates the code.** It's in `tests/ddphotos_parity.mjs`, at about
   line 980. It says "`size` is then forced to the control's literal", but the function forces
   nothing: it asserts the planned size equals the literal and throws when it doesn't. Rewrite it to
   say what the function does:
   - it plans the edit with a check that accepts every size, so the mark stays at the ceiling;
   - it asserts that the ceiling is the control's literal, and throws if not, because a control
     whose literal isn't the ceiling no longer tests the page's behaviour.
3. **History in the `FIT_ROWS` comment and in the guard's message.**
   - In the `FIT_ROWS` header (about line 921), "the same edit with the mark forced to the size the
     page asked for before the check existed" describes history. Say instead that it is the same edit
     with the mark at the ceiling: the size the page plans when every size is accepted.
   - In the guard's message, change "is not the size asked for today" so that it names the ceiling.
     The new message is:
     `` `the control's size ${size} is not the ceiling, ${edit.watermark.size}` ``.
   - **Re-drive M6 once**, because ship quotes this message in the mutation table:
     1. In a scratch copy, move the start of `fitWatermark`'s descent the way the spec's M6 does.
     2. Run normal-mode parity and quote one `threw:` line with the new message.
     3. List every red row. Verify saw C29, C30, R14, R15, F1, F2, F3, F4, F5, F7, F9, F12, F14, F15,
        R18 and R19. Say whether your set matches.
     4. Restore the copy and show it green.

## Not yours
Ship does these on `main` after the merge. Don't edit them:
- the spec's Design sentence "a blocked plan never shows either panel", and AC-7's "`#result` …
  hidden";
- `## Outputs`, which gains `scripts/wasm-ci-check.sh`;
- the mutation-table cells for M6, M7c, M10 and M11, and the new M12 row;
- the Build Completion deviation about the prompt file, and `agents.implementer` in the front matter;
- `guidance/ideas.yaml` and STAGE-060.

Stay in these files:
- DEC-119;
- `tests/ddphotos_parity.mjs`;
- the SPEC-165 spec, its Build Completion and `cost.sessions` only.

`git diff --stat c631e7c` must show nothing else. Nothing under `integrations/`, `src/` or `scripts/`
changes.

## Temp folders (set up before the first harness run)
The parity harness keeps its `mkdtempSync(tmpdir())` folders whenever a run fails. `--self-test`
always keeps a `ddphotos-orientation-*` folder, because N3 is red by design. The M6 run fails on
purpose.
- Before the first run, count the `ddphotos-*` folders in the system temp folder, and their size.
  Don't delete any: some belong to other sessions.
- Run every harness command with `TMPDIR` set to a folder in your scratchpad. After the first run,
  confirm the folders landed there, and stop if they didn't.
- Empty that folder after you've read each red run, and again at the end.
- At the end, count the system temp folder's `ddphotos-*` folders again. Report both counts.

## Check it
- **Parity:** run `just ddphotos-parity` in both modes, with your own `CARGO_TARGET_DIR`, stdout
  redirected, and `$?` read afterwards.
  - Both modes must exit 0.
  - Quote the normal-mode summary line. It must still read 16 table, 36 crop, 20 replay,
    26 orientation, 2 alpha, 157 crop-mode and 15 fit rows, with 0 failures.
  - Quote N5's self-test line.
- **The M6 re-drive** from item 3: red, then restored and green.
- **Grep:** `/usr/bin/grep -n 'SPEC-\|STAGE-\|DEC-\|PROJ-'` over your added lines in
  `tests/ddphotos_parity.mjs` must find nothing.
- No Rust and no page code changed, so there is no cargo matrix and no page check. CI runs on push.
  The pre-push front-matter check covers DEC-119.

## Guardrails
- Every commit uses `git commit -s` and ends with
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
- ⛔ The PR stays a **draft**. No `gh pr ready`, no merge, no version bump, no tag.
- Rebase onto `main` only if the push is rejected for being behind; `main` is ahead by docs only.
  Never force-push over someone else's commit.
- **Never poll CI.**
  - After your last push, run `gh pr checks 275 --watch` once in the background. Don't write your
    own wait loop.
  - When it exits, take one snapshot at the PR's head SHA, every leg.
  - Read the `ddphotos-parity` log once and quote its summary line.
- **Shell traps:**
  - A piped command reports the pipe's exit code, so redirect and read `$?`.
  - zsh doesn't word-split unquoted parameters.
  - `"$H:tests/…"` needs braces (`${H}:`), or zsh reads `:t` as a modifier.
- `rtk` can truncate `grep` and `git log`, so use `/usr/bin/grep` and `/usr/bin/git` for anything
  you count.
- Never share a `CARGO_TARGET_DIR` with another session, and delete yours when you're done. Write
  scratch files only in your session's scratchpad.
- Never drive the maintainer's browser.
- **Budget ~30 exchanges.**

## When you finish
- **Record the punch list.** Add a short `### Punch list (verify)` subsection to the spec's
  `## Build Completion`. It holds:
  - DEC-119's new bullet, the two comments and the new message, each as it now reads;
  - the M6 re-drive: the quoted `threw:` line, the red set, and whether it matches verify's;
  - the parity summary line and N5's line;
  - the CI snapshot.
- **Measure your own cost.**
  - Your transcript is a JSONL under `~/.claude/projects/<slug>/`. `<slug>` is your working
    directory's absolute path with every `/`, `.` and `_` replaced by `-`.
  - Find it **by content, not recency**:
    `/usr/bin/grep -l "SPEC-165 — PUNCH LIST prompt" ~/.claude/projects/<slug>/*.jsonl`.
  - Dedup by `.message.id`. Take the input and both cache counts once per id, and the **MAX**
    `output_tokens`.
  - Price at the model in `.message.model`: Sonnet $3/$15 per MTok, Opus $5/$25. cache_creation
    is ×1.25 the input rate and cache_read ×0.10.
  - Append a `punchlist` entry to the spec's `cost.sessions`. It has `tokens_total`, a
    `tokens_breakdown`, `estimated_usd` and the rate anchors.

## Report back (your final message — it is pasted to the orchestrator)
Plain lists only. The first line is
`SPEC-165 punch list: PR #275 at <head SHA> — CI <green | red: legs | pending>`.

Then, briefly:
- `git diff --stat c631e7c`;
- items 1–3, each with what changed, quoted;
- the M6 re-drive: the quoted `threw:` line, the red set, and whether it matches;
- the parity summary line and N5's line;
- the system temp folder's `ddphotos-*` counts before and after, and the space freed;
- anything that didn't go as written;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own
  line.
