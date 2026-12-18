# SPEC-171 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-171-<cycle>.md`.

## Instructions

- [x] **frame** — `prompts/SPEC-171-frame.md` (2026-12-17, Opus 5.5). GO, size S. D1 and D2 reproduced on `ef4e42a6`
  (cold exit 6, warm exit 0; a `main` build hits 0.8.2's entry). The scratch patch drives D1 to 6/6, the
  completeness test red on `fake-codec` and on a dropped `svg`, the tie red on a golden change, and the
  digest-only edit red only in a CI base diff. Four maintainer questions; macOS-only.
- [x] **design** — `prompts/SPEC-171-design.md` (2026-12-17, Opus 5.5; the prompt is on PR #288). 12 ACs and
  12 failing tests, size S. The D1 tests seed this build's key with `svg` added or removed (the lean leg also lacks `avif`), so FT-7
  (lean, advisory) and FT-8 (required legs) are red on the dropped-`svg` copy and green on the prototype, both driven. The CI step
  is on the required ubuntu `check` leg, with eight script rows driven. The `--check` note line is driven against a 0.8.2 lockfile. macOS-only.
- [x] **build** — `prompts/SPEC-171-build.md` (2026-12-17, Sonnet 5.5; draft PR #289, code 5551bedf, head 60d77944).
  12 FTs red then green (default 1473, lean 1407 passed); NC1/3/5/6/9/12/14a/b driven; R1–R8 identical under sh and
  dash; digest 9f39151a…11ec8 matches the design's. CI green at 5551bedf (run 50205717751). Four deviations, no
  follow-ups. Cost $6.44, measured before the last docs push.
- [x] **verify** — `prompts/SPEC-171-verify.md` (2026-12-17, Opus 5.5; at 60d77944). PUNCH LIST, no re-verify.
  Every build number reproduced (default 1473, lean 1407; seven mutant red sets equal the build's); R1–R8 under sh
  and dash; renames and copies caught or exempted; the push-to-main path fetched `before` for every ordinary push
  shape (local, protocol v2). Scratch PR #290 against `main` printed `0 -> 1: ok` (base has no epoch), so AC-8's
  CI red path is unproven. Punch: that proof, the corpus README rule, an AGENTS build-side pointer. $7.22. macOS-only.
- [ ] **punch list** — `prompts/SPEC-171-punchlist.md` (written 2026-12-17; Sonnet). Verify's 3 items plus the
  maintainer's picks: the stale-branch message, DEC-059's trigger, the CHANGELOG exit codes, and the note line only
  on drift (test first). The AC-8 scratch PR is based on the feature branch.
- [ ] **ship**
