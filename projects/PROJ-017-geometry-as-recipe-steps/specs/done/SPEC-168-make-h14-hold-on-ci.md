---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes Claude plays every role. The context normally
# in a separate handoff doc lives in the ## Implementation Context
# section below.

task:
  id: SPEC-168
  type: bug                        # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: high
  complexity: S                    # S | M | L  (L means split it)

project:
  id: PROJ-017
  stage: STAGE-060
repo:
  id: crustyimg

agents:
  architect: claude-opus-4-7
  implementer: claude-sonnet-5-5   # usually same Claude, different session
  created_at: 2026-12-04

references:
  decisions: [DEC-120]
  constraints: []
  related_specs: [SPEC-166, SPEC-167]

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-060's <capability>". Optional; null is acceptable.
value_link: "STAGE-060's page check, which proves the edit page shows only the copy of the form on screen, holds on every CI run instead of failing at random on any PR"

# Self-reported AI cost per cycle. Each cycle (design, build, verify,
# ship) appends one entry to sessions[]. Totals are computed at ship.
# Record a REAL tokens_total for metered cycles (build/verify): the
# orchestrator fills it from the Agent result's subagent_tokens at ship
# (or /cost interactively). Only un-metered cycles (design/ship main-loop)
# may be null-with-note. `just cost-audit` enforces this on shipped specs.
# See AGENTS.md §4 and docs/cost-tracking.md. interface: claude-code |
# claude-ai | api | ollama | other.
cost:
  sessions:
    - cycle: frame
      date: 2026-12-04
      model: claude-opus-5-5
      interface: claude-code
      tokens_total: 8329882
      tokens_breakdown:
        input: 132
        cache_creation: 148890
        cache_read: 8136453
        output: 44407
      estimated_usd: 6.11
      rates: "Opus $5/$25 per MTok; cache_creation x1.25, cache_read x0.10 of input"
      note: "Measured at the last turn after the frame push, from the session JSONL found by content, deduped by message.id (max output_tokens); 65 messages, all claude-opus-5-5, no subagents. Excludes this cost commit's own turn."
    - cycle: design
      date: 2026-12-04
      model: claude-opus-5-5
      interface: claude-code
      tokens_total: 8341719
      tokens_breakdown:
        input: 120
        cache_creation: 163707
        cache_read: 8128931
        output: 48961
      estimated_usd: 6.31
      rates: "Opus $5/$25 per MTok; cache_creation x1.25, cache_read x0.10 of input"
      note: "Measured at the last turn after the design push (95a0a66f), from the session JSONL found by content, deduped by message.id (max output_tokens); 60 messages, all claude-opus-5-5, no subagents. Excludes this cost commit's own turn."
    - cycle: build
      date: 2026-12-04
      model: claude-sonnet-5-5
      interface: claude-code
      tokens_total: 4514253
      tokens_breakdown:
        input: 92
        cache_creation: 95171
        cache_read: 4399480
        output: 19510
      estimated_usd: 1.97
      rates: "Sonnet $3/$15 per MTok; cache_creation x1.25, cache_read x0.10 of input"
      note: "Measured at the last turn after the code push and CI read (head dee926af), from the session JSONL found by content, deduped by message.id (max output_tokens); 40 messages, all claude-sonnet-5-5, no subagents. Excludes this cost commit's own turns. Re-measured at ship over the whole transcript (46 messages): the first entry (3,807,259 / $1.69) was taken before the build's own cost commit; the build's last-turn report was $1.86 / 4,276,182."
    - cycle: verify
      date: 2026-12-04
      model: claude-opus-5-5
      interface: claude-code
      tokens_total: 3921429
      tokens_breakdown:
        input: 70
        cache_creation: 116235
        cache_read: 3776098
        output: 29026
      estimated_usd: 3.34
      rates: "Opus $5/$25 per MTok; cache_creation x1.25, cache_read x0.10 of input"
      note: "Measured at ship over the whole transcript (found by content, `SPEC-168 — VERIFY prompt`), deduped by message.id (max output_tokens); 35 messages, all claude-opus-5-5, no subagents. Verify's own last-turn report was $3.15 / 3,777,856."
    - cycle: ship
      date: 2026-12-04
      model: claude-sonnet-5-5
      interface: claude-code
      tokens_total: 2034897
      tokens_breakdown:
        input: 50
        cache_creation: 72733
        cache_read: 1950872
        output: 11242
      estimated_usd: 1.03
      rates: "Sonnet $3/$15 per MTok; cache_creation x1.25, cache_read x0.10 of input"
      note: "Measured after the ship push (25 messages), deduped by message.id (max output_tokens); excludes this cost commit's own turns."
  totals:
    tokens_total: 27142180
    estimated_usd: 18.76
    session_count: 5
---

# SPEC-168: Make H14 hold on CI

## Context

`tests/ddphotos_page.mjs`'s row H14, "a copy that lands inside the debounce is not shown", is red on the
`ddphotos page parity` CI job about half the time, on any PR, whatever it changes. The row changes the size as a
PNG copy at 400 px of W (1600 × 1071) begins, and asserts the copy is dropped. Its guard, that the copy's reply
landed before the page's 200 ms debounce ran the preview for that change, is written as a time bound: `took`, from
the page posting `make` to the button reading idle and enabled, must be under 200 ms. The Mac reads 100–126 ms; CI
read 132–250 ms over 14 timed runs, 8 of them at 200 ms or more. The page is right (DEC-120); the row's set-up is
too slow for the runner. Part of STAGE-060 (PROJ-017); found at SPEC-167's build and verify.

## Goal

H14 passes on every CI run of `main`'s page and still goes red on the bug it guards (SPEC-166's M7b, a
`previewSeq` check in place of the form generation), with its guard stated as the order it names: the copy's reply
landed before the debounced preview started. No page file changes.

## Frame

*Frame cycle, 2026-12-04 (Opus). Everything below was driven on a scratch copy of the harness (and of the page,
through `DDPHOTOS_EDIT_DIR`) against `main` at `6f65d9cd`, or read off CI logs. No page file changes.*

### Verdict: GO, at [S]

Move H14 onto T (64 × 1600, `photo_thin.webp`) at 400 px PNG, and replace "the make took under 200 ms" with the
order the row names: the copy's reply landed before the debounced preview's `plan` was posted. On CI that order
holds by 172–178 ms (the copy takes 22–29 ms), against 1–8 ms (and once −1 ms) for today's W. M7b still turns
the row red, and a slow copy turns it red with "did not test the window".

### Where the time goes

`took` is the worker's own time. The round trip and the main thread add 0–2 ms. The `make` reply carries `r.ms`
(`worker.js`: `ms: Math.round(performance.now() - started)`, from the start of `handle`), so the harness reads it
without a page change.

- **The Mac** (scratch probe, W PNG 400, 10 runs):
  `PROBE H14 #1 took=106 r.ms=106 reply@106 roundtrip-minus-encode=0 main-after-reply=0 debounced-plan@202 preview@202 order-margin=96 row=dropped-ok`.
  All 10: took 103–111, r.ms = took ± 1, debounced plan at +201–202, order margin 91–99 ms.
- **The Mac, inside `r.ms`** (scratch `worker.js` with two extra timestamps; scratch only):
  `PROBE H14 #1 took=105 r.ms=104 (transform=47 optimize=5) ...`. Over 5 runs: `transform` 46–48 ms (decoding the
  1600 × 1071 WebP and resizing), `optimizeDetailed` 5 ms (the PNG encode), and the remaining ~52 ms is the score
  against the edit plus `info()`. The PNG encode itself is 5 ms.
- **CI** (probe PR #280, run 47368496776, job 145164803330, `ubuntu-latest`):
  `PASS H14 a copy that lands inside the debounce is not shown (the make took 192 ms)` (the real row), then
  `PROBE H14 #3 took=201 r.ms=200 reply@201 roundtrip-minus-encode=1 main-after-reply=0 debounced-plan@200 preview@201 order-margin=-1 row=dropped-ok`.
  All 10: took 193–201, r.ms = took ± 1, the debounced plan at +200–201, order margin −1 to 8 ms. CI runs the
  same work at about 1.9× the Mac's time, and today's row sits on the bound.
- **CI history** (the `ddphotos page parity` job's H14 line, 15 runs from 2026-11-29 to 2026-12-04): 132, 141, 143,
  171, 181, 181 ms PASS; 200, 231, 234, 235, 236, 241, 241, 250 ms FAIL; and one PASS before the time was printed
  (job 141212255883). 8 of 14 timed runs red. No other row went red for timing in those logs: the only other FAIL
  lines are the scrollbar rows of 2026-12-03 (D1–D8, E1, T1, T2; settled) and one harness `TypeError` in a build
  commit (job 143994101987).

### What H14 proves

DEC-120 rule 1: a `make` reply is shown only while its form generation is current. H14 is the one row whose make
**reply** lands after an input that schedules a preview and before the debounced preview starts (`runPreview`
bumps `previewSeq` and posts its `plan`). That is the window SPEC-166's frame named for rejecting `previewSeq` as
the check. The neighbours:
- H12, H13: the reply lands long after the debounced preview has run (AVIF, JPEG). They stay green under M7b.
- H16: the same window, but for Make's own **plan**, not its reply. Nothing is made.
- H20: a format change, which schedules no preview at all.
- H17: a control. It changes the size before the click, so the preview runs during the make.

H14 is not the only row that catches M7b today. SPEC-166's verify recorded M7b red on H14, H20, H16 and H17. H17
catches it only as a side effect (a control's copy is dropped), and H20 only because the format path happens not
to touch `previewSeq`. No mutant in SPEC-166's table is caught by H14 alone. **Recommendation: keep H14.** It is
the only row that drives the window DEC-120 rule 1 was written against, and the prompt keeps it required.

### The candidate fixes, with their margins

Margin = the debounced `plan` post minus the copy's reply, from the same run.
- **Today (W PNG 400, `took < 200`):** Mac 91–99 ms; CI −1 to 8 ms. Red on 8 of 14 CI runs.
- **(a) A smaller copy of W (PNG at 100 px, through an `<option>` the harness adds):** Mac took 43–49 ms, margin
  152–159 ms; CI took 77–84 ms, margin 117–123 ms. M7b is red (`the result shows "100 × 67 · PNG · 8 KB · ..."`).
  It loses: the floor is decoding W's 1600 × 1071 source (about 37 ms on the Mac), and the size is one the page
  never offers, so the row drives a form no user can reach.
- **(b) Assert order, not time (alone, on W):** the same CI margin as today, −1 to 8 ms. It keeps the guard (a
  late reply reports "did not test the window", driven below) but only renames the flake: on CI the order flips
  about one run in ten in the probe, and more on a slower runner. Kept as the **guard** in the recommendation.
- **(c1) Hold the debounced preview's posts (`plan`, `preview`) until the reply:** loses the guard. `runPreview`
  bumps `previewSeq` before it posts, so with a slow copy (W at 1600 px PNG, about 860 ms) M7b stays green:
  `PROBE H14 #1 took=865 ... order-margin=1 row=dropped-ok` under M7b. It tests the harness, not the page.
- **(c2) Hold the page's 200 ms timer (a `window.setTimeout` wrapper that runs a 200 ms callback only after the
  reply):** keeps the guard at any speed. With the 860 ms copy, M7b is red
  (`the result shows "1600 × 1071 · PNG · 440 KB · similarity 100.0 / 100 · 1.0 s"; the note is null`) and the
  page is green. On CI it engaged in 2 of 5 runs (plan pushed to +207 and +209 ms). It loses to the recommendation
  because it rewrites the page's own timer: the window is built by the harness, not raced, and it matches the
  timer by its literal 200, so a debounce change makes the hold match nothing (it would need an "engaged once"
  assertion of its own). It is the fallback if T's margin ever thins.
- **(d) A small photo (T at 400 px PNG, 16 × 400), real options only:** Mac took 12–23 ms, margin 180–190 ms; CI
  took 22–29 ms, margin 172–178 ms. Reading the debounce constant instead of typing 200 isn't possible without a
  test hook in the page (`schedulePreview`'s `200` is a literal), and the order guard makes the number unnecessary.

**Recommendation: (d) with (b)'s guard.** H14 runs on T at 400 px PNG, and its guard is "the reply landed before
the debounced preview's plan was posted", read from a post log and a reply listener the harness adds, like
`afterPost`. On the scratch fix, 5 of 5 Mac runs:
`PASS H14 a copy that lands inside the debounce is not shown (the reply landed 190 ms before the debounced preview)`.
CI headroom is about 6× the copy's own time (172 ms margin on a 29 ms copy), so a runner would have to be about 7×
slower than today's CI to flip it, and then the row says so.

### Other wall-clock bounds

Grep: `/usr/bin/grep -c -E 'ms|took|Date\.now|performance\.now|setTimeout|200'` gives 114 lines in
`tests/ddphotos_page.mjs` and 51 in `tests/ddphotos_parity.mjs` (mostly `ms` in names and literals). The narrower
`/usr/bin/grep -c -E 'took|Date\.now|performance\.now|setTimeout|sleep\('` gives 47 and 0. Its scope is those two
files only. What they are:
- **H14's `took >= 200`** (`ddphotos_page.mjs:681`): the only assertion on elapsed time. This spec.
- **H23's `blockAfterMs = 150`**: the block must not show before +150 ms. The correct block comes from the 200 ms
  timer, which never fires early, so a slow runner can't turn the fixed page red. It can make the stale draw
  (a few ms on the bug) land after 150 ms and the row miss its mutant (a false green). No CI run went red on it.
- **`waitFor` and `open` deadlines (`Date.now()`, 15–120 s):** timeouts, far above any CI time seen.
- **28 fixed `sleep`s (100–1500 ms)** used as "wait for nothing else to happen" before a count. A slow runner can
  only delay a render past the sleep, which makes a "renders nothing" row miss (false green); a row that expects
  a debounced preview by then (H16's 1500 ms, H22's 1500 ms, C2's 700 ms) needs only the 200 ms timer and a
  few-ms plan. **C2** (`setTimeout(..., 20)` then Crop) races the 200 ms debounce with 180 ms to spare and no
  CPU work in between. None of these went red in the 15 CI logs.
- `ddphotos_parity.mjs` has none: it runs in Node with no timers.

### Negative controls (driven on the scratch fix, Mac)

- **SPEC-166's M7b** (`const generation = previewSeq;`, both checks compare `previewSeq`; scratch copy of
  `edit.js` through `DDPHOTOS_EDIT_DIR`), T at 400: red, 2 of 2:
  `FAIL H14 a copy that lands inside the debounce is not shown: the result shows "16 × 400 · PNG · 9 KB · similarity 100.0 / 100 · 0.0 s"; the note is null`.
- **The fix's own failure mode, a copy that lands after the preview** (the same row forced onto W at 1600 px PNG,
  about 900 ms), on the page:
  `FAIL H14 a copy that lands inside the debounce is not shown: the copy's reply landed at +904 ms, after the debounced preview's plan at +202 ms, so the row did not test the window before the preview's debounce`.
- **The same slow copy under M7b:** the drop check alone passes there (the plan has bumped `previewSeq`), and the
  guard is what keeps it red:
  `FAIL H14 ...: the copy's reply landed at +916 ms, after the debounced preview's plan at +202 ms, so the row did not test the window before the preview's debounce`.

### Size and scope

**[S], one cycle's worth of harness change.** One row's set-up and guard in one test file, with a driven
prototype, three driven controls and CI margins already in hand.
- **In:** H14's photo, size and guard in `tests/ddphotos_page.mjs`; its comment; a reply listener and post log
  (or `afterPost` extended to record the reply time); the row's pass line printing the margin.
- **Out:** see "Out of scope" below.

### Rough build file list

- `tests/ddphotos_page.mjs`: H14's block (about 25 lines) and its comment; maybe a small helper next to
  `afterPost`.
- This spec and its timeline. DEC-120 rule 5 lists H14 by name and needs no change.

### Maintainer questions

1. **Take (d) with (b)'s guard (T at 400 px PNG, order not time)?** Recommend yes. (c2) is the fallback.
2. **Design and build as one cycle?** The fix is prototyped and driven here; design would re-derive the row text
   and the three controls above. Recommend yes, one build cycle with a Sonnet builder and an Opus verify, if the
   orchestrator agrees. Not merged here.
3. **Keep H14 though M7b is also caught by H16, H17 and H20?** Recommend keep (above).

### Maintainer rulings (2026-12-04)

1. **(d) with (b)'s guard.** H14 runs on T at 400 px PNG, and its guard is the order the row names: the copy's
   reply landed before the debounced preview's `plan` was posted. (c2) stays the fallback, not built.
2. **A separate design cycle** (Opus), then a Sonnet build. Not folded.
3. **Keep H14.**

## Design

*Design cycle, 2026-12-04 (Opus). Every number and message below was read off a run on a scratch copy of the
harness (laid out as the repo: `tests/` holding the copy and `ddphotos_parity.mjs`, with `scripts`, `integrations`
and `tests/fixtures` linked to the worktree) and, for page mutants, a scratch copy of `integrations/ddphotos/edit`
through `DDPHOTOS_EDIT_DIR`. `main` at `bf19f6a8`; slim wasm built from it into the scratchpad. `git status
--porcelain` read 0 lines throughout. Each mutant copy was checked against its original with `cmp` and a byte
count before its run was read; one attempt that came out identical was caught that way, discarded and redone.*

### The six calls

1. **How the harness records the two times: a new injected script, `ORDER`, beside `WATCH`, read in H14's
   document only.** It wraps `Worker.prototype.postMessage` (over the counter's wrapper) and logs every post as
   `{ type, id, at }` into `window.__posts`; on its first post it adds a `message` listener to the worker, beside
   the page's own `onmessage`, that logs each reply as `{ id, at }` into `window.__replies`. A helper,
   `replyBeforePlan()`, reads both. `afterPost` is unchanged (it still wraps on top and still writes
   `__hookAt`), and **`COUNTER` gets nothing**: `ORDER` is installed after the preview at 400 px, in H14's own
   document, and every later row opens a new document. Evidence that no other literal moved: the prototype reads
   `ddphotos-page: 58 rows, 0 failed`, so `LOADED`, every renders literal (H14's own
   `{"load":1,"preview":3,"make":1}` included) and the `__plans` counts read as on `main`.
2. **How H14 opens T: `openPhoto("T", "H14")`.** It already proves the URL, a fresh counter (`LOADED`),
   `#cli-size` = `64 × 1600` and `clientWidth === 1200`. No T variant of `openW` is added. Driven: with the
   navigation skipped (mutant HN below) the run stops at H14 with `H14: not T's fresh document: {..."photo=1"...}`.
3. **The row's text: the pass line prints both the margin and the make time, on one line.** The margin is the
   guard; the make time keeps SPEC-167's AC15 (a time on a pass) and shows how far a runner is from the bound.
   - Pass: `H14 a copy that lands inside the debounce is not shown (the reply landed <margin> ms before the debounced preview's plan; the make took <took> ms)`.
   - Fail, late reply: `the copy's reply landed at +<reply> ms, after the debounced preview's plan at +<plan> ms, so the row did not test the window before the preview's debounce`.
   - Fail, no plan after the make: `no plan was posted after the make, so no debounced preview ran`.
   - Fail, no reply logged: `the copy's reply never came back`.
   - Fail, no make logged: `no make was posted`.
   - `dropped()`'s own messages are unchanged and come first, joined with `; `.
   - All times are from the make's post, on the page's clock (`performance.now()`), rounded to the millisecond;
     `<margin>` is plan − reply and `<took>` is reply − make post.
4. **"The debounced preview's plan" is the first `plan` posted after the `make`, by position in the post log.**
   The size change (`afterPost("make", 0, setControl("size", "800"))`) fires the form's `input` listener, which
   calls `schedulePreview`; 200 ms later `runPreview` bumps `previewSeq` and calls `readEdit`, which posts that
   `plan`. Make's own plan can't be taken for it: `makeCopy` awaits `readEdit()` (Make's plan and its reply)
   before it posts the `make`, so Make's plan is always before the make in the log. The earlier previews' plans
   are before `ORDER` is installed. Position, not `at`, decides "after", so a tie in time can't pick Make's plan.
   Driven: pointing the guard at Make's own plan (HW) turns the fixed page red.
5. **The comment above H14:**
   ```
   // H14 a copy whose reply lands while the preview's debounce is still waiting is not shown. The
   // size changes as the make is sent, and the preview for that change starts 200 ms later. T at
   // 400 px as a PNG (16 × 400) is made in a few tens of milliseconds, so its reply comes back first.
   // The row fails unless the reply landed before the debounced preview posted its plan: otherwise
   // it did not test that window.
   ```
   No spec, DEC or project id. "200 ms" is the page's debounce, which the row no longer asserts on.
6. **Size of the build: [S], `claude-sonnet-5-5`.** One helper pair and one block, pasted; the controls are
   scripted edits with their expected lines below. Nothing is left to decide.

### The change, exactly as the build pastes it

In `tests/ddphotos_page.mjs`, insert this immediately **before** the line
`const watched = async () => (await read("window.__states")).map((x) => x.state);` (after `WATCH`):

```js
/// Record each message the page posts to the worker (its type and id) and each reply (its id),
/// with the time, in order. It wraps the render counter's wrapper, so every count is unchanged. The
/// first post adds a reply listener beside the page's own.
const ORDER = `(() => {
  window.__posts = [];
  window.__replies = [];
  const inner = Worker.prototype.postMessage;
  let listening = false;
  Worker.prototype.postMessage = function (m, ...rest) {
    if (!listening) {
      listening = true;
      this.addEventListener("message", (e) => window.__replies.push({ id: e.data?.id, at: performance.now() }));
    }
    window.__posts.push({ type: m?.type, id: m?.id, at: performance.now() });
    return inner.call(this, m, ...rest);
  };
})()`;

/// Whether the make's reply landed before the debounced preview's plan: the first plan posted after
/// the make (Make's own plan is posted before it). Times are from the make's post. Returns
/// { problem: null, margin, took } when it did, else { problem }.
async function replyBeforePlan() {
  const { posts, replies } = await read("({ posts: window.__posts, replies: window.__replies })");
  const i = posts.findIndex((p) => p.type === "make");
  if (i === -1) return { problem: "no make was posted" };
  const make = posts[i];
  const reply = replies.find((r) => r.id === make.id);
  const plan = posts.slice(i + 1).find((p) => p.type === "plan");
  const at = (x) => Math.round(x.at - make.at);
  if (!reply) return { problem: "the copy's reply never came back" };
  if (!plan) return { problem: "no plan was posted after the make, so no debounced preview ran" };
  if (reply.at >= plan.at) {
    return {
      problem: `the copy's reply landed at +${at(reply)} ms, after the debounced preview's plan at +${at(plan)} ms, so the row did not test the window before the preview's debounce`,
    };
  }
  return { problem: null, margin: Math.round(plan.at - reply.at), took: at(reply) };
}
```

Replace H14's block — from `    // H14 a PNG copy at 400 px is made in about 110 ms, so its reply lands before the 200 ms`
through the `row(` call that ends `      problem,\n    );` just before `    // H20 a format change schedules no
preview` — with:

```js
    // H14 a copy whose reply lands while the preview's debounce is still waiting is not shown. The
    // size changes as the make is sent, and the preview for that change starts 200 ms later. T at
    // 400 px as a PNG (16 × 400) is made in a few tens of milliseconds, so its reply comes back first.
    // The row fails unless the reply landed before the debounced preview posted its plan: otherwise
    // it did not test that window.
    await openPhoto("T", "H14");
    await read(setControl("format", "png"));
    await read(setControl("size", "400"));
    await waitFor(
      `window.__renders.preview === 2 && ${byId("busy")}.hidden && !${byId("make")}.disabled`,
      "the preview at 400 px on T",
    );
    await read(ORDER);
    await afterPost("make", 0, setControl("size", "800"));
    await read(CLICK_MAKE);
    await settle("the PNG copy to end on T", 1);
    const dropped14 = await dropped('{"load":1,"preview":3,"make":1}');
    const order = await replyBeforePlan();
    const problem = [dropped14, order.problem].filter((p) => p !== null).join("; ") || null;
    row(
      `H14 a copy that lands inside the debounce is not shown${problem === null ? ` (the reply landed ${order.margin} ms before the debounced preview's plan; the make took ${order.took} ms)` : ""}`,
      problem,
    );
```

Nothing else in the file changes: `WATCH` stays (H12/H15 and H19 use it), `afterPost` stays, and the header
comment already names `afterPost` and `WATCH` generically. The whole diff against `main` is two hunks, 52 lines added (39 in the helper's hunk, 13 in H14's) (corrected at ship) and
16 removed: the 39-line helper, and H14's comment and block rewritten in place.

### Frame claims, re-driven

- **T's margin on the Mac.** 12 runs of the fixed row in a loop (scratch probe: the block run 12 times after H1),
  plus 2 whole-check runs: margin 182–189 ms, make 12–20 ms, 14 of 14 PASS. Loop lines read
  `PASS H14 ... (the reply landed 185 ms before the debounced preview's plan; the make took 18 ms)` and so on
  (185/18, 188/15, 184/18, 184/18, 182/20, 183/19, 186/15, 185/17, 182/20, 186/16, 186/16, 184/17); whole check
  189/12 and, behind the delayed body, 186/15. The frame's 12–23 ms and 180–190 ms over 5 runs hold.
- **M7b on T is red**, message identical to the frame's:
  `FAIL H14 a copy that lands inside the debounce is not shown: the result shows "16 × 400 · PNG · 9 KB · similarity 100.0 / 100 · 0.0 s"; the note is null`.
- **The guard turns a late reply red** (H14 forced onto W at 1600 px PNG, mutant HL). Page:
  `...: the copy's reply landed at +882 ms, after the debounced preview's plan at +202 ms, so the row did not test the window before the preview's debounce`.
  Under M7b: `+890 ms ... +201 ms`, same text. The frame read +904/+202 and +916/+202; the timing differs by run,
  the message does not.
- **The CI margin, 172–178 ms (make 22–29 ms)**, is not re-runnable here. Source: probe PR #280 (closed), run
  47368496776, job 145164803330, read with `gh run view 47368496776 --log --job 145164803330`. Its second block of
  ten lines reads `PROBE H14 #1 took=22 ... order-margin=178` through `#10 took=29 ... order-margin=172`; the
  first block (W, today's row) `took=193`–`201`, `order-margin=-1` to `8`; the real row on that job read
  `PASS ... (the make took 192 ms)`.
- **"H14 is the only row that drives DEC-120 rule 1's window": agreed**, after reading H12, H13, H16, H17, H20,
  and also C4, H22 and H23 (today's M7b red set has seven rows, not the frame's four; C4, H22 and H23 were added by
  SPEC-167). H12/H13: the reply lands seconds after the debounced preview (AVIF 1.7 s, JPEG 5–6 s). H16, H22,
  H23: the change lands during Make's own **plan**; nothing is made. H20: a format change, which schedules no
  preview. H17 and C4: controls whose copy is for the form on screen; they go red under M7b only because the
  preview or Done bumps `previewSeq` during the make. No other row's **make reply** lands between a
  preview-scheduling input and the debounced preview.
- **Trap 22 on T holds**: HN below stops the run at H14 before any poll is read.

### Coverage map (the guard's clauses × the inputs that reach them)

- **Reply before the debounced plan** (the fixed page): PASS, 14 of 14 runs.
- **Reply after the debounced plan**: HL, driven on the page and under M7b, red with the late-reply message.
- **No plan after the make** (the size change removed from `afterPost`, so nothing schedules a preview): HP,
  driven, red.
- **The wrong plan chosen** (Make's own): HW, driven, red.
- **No make posted / no reply logged** (corrected at ship): No reply logged: reachable when the listener is
  attached after the make (verify's HA: `the copy's reply never came back`); on the real row it can't happen,
  because the listener is attached on Make's own plan, which `makeCopy` always posts before the make. No make
  posted: not driven.
- **Reply and plan at the same instant**: counted as late (`>=`). Not driven; the clock is sub-millisecond, and a
  tie would read as a red naming both times, not as a false green.
- **Between steps:** `ORDER` is installed after the preview at 400 px is idle, so the first post it logs is
  Make's plan; its listener is attached on that post, before any reply it needs. The next observer is H20, which
  opens a new document; every later row is green on the prototype, so nothing leaks.
- **The document H14 reads**: HN, driven (stale W document), stops.

### Mutation table (whole page check, fixed harness unless named)

Page mutants are scratch copies of `integrations/ddphotos/edit` run through `DDPHOTOS_EDIT_DIR`; harness mutants
are scratch copies of the prototype. Each edit was applied by a script that requires exactly one match, then
checked with `cmp` and a byte count (shown) before the run was read.

- **M7, no generation check** (`edit.js`: both `if (generation !== formGeneration) {` lines, after the plan and
  after the make, become `if (false) {`; 24742 → 24694 bytes). Red, 7: H12, H13, H14, H20, H16, H22, H23
  (`58 rows, 7 failed`). H14: `the result shows "16 × 400 · PNG · 9 KB · similarity 100.0 / 100 · 0.0 s"; the note is null`.
  Today's harness on the same copy: the same 7, H14 reading `"400 × 268 · PNG · 88 KB · similarity 100.0 / 100 · 0.1 s"`.
  Against SPEC-166's M7 (H12, H13, H14, H20, H16): H22 and H23 are SPEC-167's rows; nothing else moved.
- **M7b, `previewSeq` in place of the generation** (`const generation = formGeneration;` → `const generation =
  previewSeq;`, and both checks compare `previewSeq`; 24742 → 24730 bytes). Red, 7: H14, H20, H16, H17, C4, H22,
  H23. H14 as M7's. Today's harness: the same 7 (H14 at `400 × 268`). Against SPEC-166's (H14, H20, H16, H17): C4,
  H22, H23 are SPEC-167's rows. H14 stays red on T: what moved is its photo, not its red.
- **M7e, a dropped reply shows no note** (the after-make check becomes `if (generation !== formGeneration)
  return;`; 24742 → 24578 bytes). Red, 4: H12, H13, H14, H20, each `the note is null`. Today's harness and
  SPEC-166: the same 4.
- **HL, a late reply** (harness: `openPhoto("T", "H14")` → `openPhoto("W", "H14")` and H14's
  `setControl("size", "400")` → `"1600"`; 81226 → 81227 bytes). Page: red, H14 only:
  `the copy's reply landed at +882 ms, after the debounced preview's plan at +202 ms, so the row did not test the window before the preview's debounce`.
  Under M7b: H14 (`+890 ms`, `+201 ms`) and M7b's other six.
- **HGL, the guard removed, with a late reply** (HL plus `const problem = [dropped14, order.problem].filter` →
  `const problem = [dropped14].filter`; 81226 → 81212 bytes). Page: **green**, 58 rows 0 failed. Under M7b: H14
  **PASS** (the plan has bumped `previewSeq` before the reply, so the drop looks right), six red (H20, H16, H17, C4,
  H22, H23). This is why the guard exists: on a slow copy, M7b escapes H14 without it.
- **HW, the guard compares against Make's own plan** (`const plan = posts.slice(i + 1).find((p) => p.type ===
  "plan");` → `const plan = posts.slice(0, i).findLast((p) => p.type === "plan");`; 81226 → 81229 bytes). Page:
  red, H14 only: `the copy's reply landed at +13 ms, after the debounced preview's plan at +0 ms, so the row did not test the window before the preview's debounce`.
- **HP, no change at the make** (`afterPost("make", 0, setControl("size", "800"))` → `afterPost("make", 0,
  "")`; 81226 → 81203 bytes). Page: red, H14 only:
  `the result shows "16 × 400 · PNG · 9 KB · similarity 100.0 / 100 · 0.0 s"; the note is null; renders {"load":1,"preview":2,"make":1}, expected {"load":1,"preview":3,"make":1}; no plan was posted after the make, so no debounced preview ran`.
- **HN, a stale document** (`await openPhoto("T", "H14");` → `{ const realOpen = open; open = async () => {};
  try { await openPhoto("T", "H14"); } finally { open = realOpen; } }`; 81226 → 81313 bytes). The run stops:
  `FAIL H14: not T's fresh document: {"href":"http://127.0.0.1:<port>/edit/index.html?album=test&photo=1","renders":"{\"load\":1,\"preview\":2,\"make\":1}","size":"1600 × 1071"}`,
  `ddphotos-page: 13 rows, 1 failed`.
- **HWW, the row back on W** (`openPhoto("T", "H14")` → `openPhoto("W", "H14")` only; same byte count, `cmp`
  differs). Not a red: a measurement. 10 runs in the loop probe: margin 97–100 ms, make 102–104 ms, against T's
  182–189 ms and 12–20 ms. On CI (job 145164803330) W's margin was −1 to 8 ms against T's 172–178 ms. W loses about
  85 ms of margin on the Mac and about 170 ms on CI.
- **HF, the last plan after the make instead of the first** (`posts.slice(i + 1).find(` →
  `posts.slice(i + 1).findLast(`): green, 58 rows, H14 187/14 ms. Equivalent on this row: exactly one plan
  follows the make. (added at ship, driven by verify)
- **HA, the listener added on the first post after the make**: red, H14 only, `the copy's reply never came
  back`. (added at ship, driven by verify)

### The whole page check

- Prototype, on the page: `ddphotos-page: 58 rows, 0 failed`, 87 s; H14
  `PASS H14 a copy that lands inside the debounce is not shown (the reply landed 189 ms before the debounced preview's plan; the make took 12 ms)`.
- Behind a scratch `serve.mjs` that flushes headers and holds every `.html` body 1,500 ms (measured: headers at
  8 ms, body at 1512 ms): `ddphotos-page: 58 rows, 0 failed`, 154 s; H14 186/15.
- Today's harness on the page, for comparison: 58 rows, 0 failed, H14 `(the make took 108 ms)`.
- Today's row on CI, red: run 47128672113, job 144332117243 (PR #278, a `Cargo.lock`-only change):
  `FAIL H14 a copy that lands inside the debounce is not shown: the make took 241 ms, not under 200 ms, so the row did not test the window before the preview's debounce`.

### What this change makes false (swept)

`/usr/bin/grep -rn -E 'H14' decisions docs guidance integrations/ddphotos README.md` and
`/usr/bin/grep -rn -E 'under 200|110 ms|make took' tests/*.mjs decisions guidance docs`: the only hits that
state the old row are H14's own comment and messages in `tests/ddphotos_page.mjs` (lines 663, 682, 686), which
the change replaces. DEC-120 names H14 only by number (rule 5) and its alternatives' "a PNG copy at 400 px" is
a past driving, still true. No DEC, doc or other comment changes.

## Inputs

- **Files to read:** `tests/ddphotos_page.mjs` (`COUNTER`, `afterPost`, `WATCH`, `settle`, `dropped`,
  `openPhoto`, H12–H23); `integrations/ddphotos/edit/edit.js` (`schedulePreview`, `runPreview`, `makeCopy`, the
  form's `input` listener); `integrations/ddphotos/edit/worker.js` (`make`); DEC-120.
- **External APIs:** none.
- **Related code paths:** `scripts/serve.mjs` and `scripts/lib/chrome.mjs` (read only, for the delayed-body control).

## Outputs

- **Files modified:** `tests/ddphotos_page.mjs` — `ORDER` and `replyBeforePlan()` added after `WATCH`; H14's
  comment and block replaced (T at 400 px PNG, order guard, new pass line).
- **Files modified:** this spec (Build Completion, cost) and its timeline.
- **Unchanged (the diff must not list them):** `integrations/ddphotos/edit/*` (`edit.js`, `worker.js`,
  `index.html`, `edit.css`, `recipe.js`), `tests/ddphotos_parity.mjs`, `scripts/*`, `.github/workflows/*`,
  `justfile`, DEC-120 and every other DEC, `CHANGELOG.md`.
- **New exports:** none. **Database changes:** none.

## Acceptance Criteria

- [x] **AC1 H14 passes on the Mac with its margin.** `just ddphotos-page` (or `node tests/ddphotos_page.mjs --pkg
  <slim pkg>`) reads `ddphotos-page: 58 rows, 0 failed`, and H14's line is
  `PASS H14 a copy that lands inside the debounce is not shown (the reply landed <m> ms before the debounced preview's plan; the make took <t> ms)`.
  Evidence: the line pasted. Design read m = 182–189, t = 12–20.
- [x] **AC2 H14 passes on CI with its margin printed**, on every CI run of the build PR's `ddphotos page parity`
  job. Evidence: each run's H14 line pasted with its run and job id. Expected about 170 ms margin; a margin under
  100 ms is reported as a finding, not passed silently.
- [x] **AC3 the guard is red on a late reply.** HL on the page: `FAIL H14 ...: the copy's reply landed at +<r> ms,
  after the debounced preview's plan at +<p> ms, so the row did not test the window before the preview's debounce`,
  H14 the only red. Evidence: the line and the summary pasted, the copy's `cmp`/byte count shown.
- [x] **AC4 M7b is red on T.** M7b through `DDPHOTOS_EDIT_DIR`: H14 reads
  `the result shows "16 × 400 · PNG · 9 KB · similarity 100.0 / 100 · 0.0 s"; the note is null`, and the red set
  is H14, H20, H16, H17, C4, H22, H23. Evidence: the FAIL lines pasted.
- [x] **AC5 the guard is what catches a slow M7b, and it reads the right plan.** HGL under M7b leaves H14 PASS
  (the other six red); HW on the page turns H14 red with `... at +<r> ms, after the debounced preview's plan at
  +0 ms ...` (or a small negative). Evidence: both lines pasted.
- [x] **AC6 trap 22 holds.** HN stops the run with `FAIL H14: not T's fresh document: ...`; and the whole check
  behind a 1,500 ms delayed body reads `58 rows, 0 failed`. Evidence: both pasted, with the measured header and
  body times.
- [x] **AC7 the other 57 rows are unchanged.** `git diff origin/main -- tests/ddphotos_page.mjs` touches only the
  inserted helper and H14's comment and block; every other row's name and literal is byte-identical; the run
  reads 58 rows. Evidence: the diff's hunk headers (two hunks).
- [x] **AC8 parity unchanged.** `tests/ddphotos_parity.mjs` is not in the diff, and the CI job's parity summary
  line reads as on `main`. Evidence: both lines pasted.
- [x] **AC9 no page file changed.** `git diff --name-only origin/main...HEAD` lists only `tests/ddphotos_page.mjs`
  and files under `projects/PROJ-017-geometry-as-recipe-steps/specs/`. Evidence: the list pasted.
- [x] **AC10 the comment is plain.** H14's comment is the one in Design call 5, with no spec, DEC or project id.
  Evidence: `/usr/bin/grep -n -E 'SPEC-|DEC-|PROJ-' tests/ddphotos_page.mjs` shows no new line.

## Failing Tests

The page is correct today, so the fixed row passes on it. The red-first evidence is three reds, each with the
command that produces it and its first FAIL line:

- **`tests/ddphotos_page.mjs`**
  - `"H14 a copy that lands inside the debounce is not shown"` — asserts: the copy is dropped
    (`{"load":1,"preview":3,"make":1}`, the stale-copy note, Make back), **and** the make's reply landed before
    the first `plan` posted after the make.
  - **Red 1, today's row on CI** (before the change; not reproducible on the Mac, where it reads ~108 ms):
    `gh run view 47128672113 --log --job 144332117243` →
    `FAIL H14 a copy that lands inside the debounce is not shown: the make took 241 ms, not under 200 ms, so the row did not test the window before the preview's debounce`.
  - **Red 2, the new guard on a late reply** (after pasting; scratch copy with HL's two edits):
    `node <scratch>/tests/ddphotos_page.mjs --pkg <slim pkg>` → first FAIL line
    `FAIL H14 a copy that lands inside the debounce is not shown: the copy's reply landed at +8xx ms, after the debounced preview's plan at +20x ms, so the row did not test the window before the preview's debounce`.
  - **Red 3, M7b on T** (after pasting; the real harness, page copy with M7b's three edits):
    `DDPHOTOS_EDIT_DIR=<scratch edit copy> node tests/ddphotos_page.mjs --pkg <slim pkg>` → first FAIL line
    `FAIL H14 a copy that lands inside the debounce is not shown: the result shows "16 × 400 · PNG · 9 KB · similarity 100.0 / 100 · 0.0 s"; the note is null`.
  - Then green: the real harness, no override: `ddphotos-page: 58 rows, 0 failed`.

## Implementation Context

*Read this section (and the files it points to) before starting the build cycle.*

### Decisions that apply

- `DEC-120` — rule 1 (a `make` reply is shown only while its form generation is current) is what H14 guards;
  rule 5 names H14 among the rows. Unchanged: H14 keeps its name, so rule 5 needs no edit.

### Constraints that apply

- `one-spec-per-pr` — this build's PR carries SPEC-168 only.
- DCO: every commit `git commit -s`.

### Overlap with other open work

Taken 2026-12-04 12:29 EST: `gh pr list --state open` returned no open PRs; of the 78 remote branches, none
differs from `main` in `tests/ddphotos_page.mjs`, this spec or STAGE-060 (`git diff --name-only
origin/main...<branch>` on each). The build re-runs both at its Step 0.

### Prior related work

- `SPEC-166` (shipped) — wrote H14 and the form generation; its M7, M7b and M7e are the page mutants here.
- `SPEC-167` (shipped) — printed H14's time on a pass (AC15); added C4, H22, H23 (now in M7b's red set); found
  H14 red on CI.
- `PR #280` (closed, unmerged) — the frame's CI probe; run 47368496776, job 145164803330.
- `PR #278` — today's row red on CI at 241 ms; run 47128672113, job 144332117243.

### Out of scope (for this spec specifically)

- Any page change: `edit.js`, `worker.js`, `index.html`, `edit.css` and `recipe.js` stay as they are (DEC-120;
  the debounce stays 200 ms).
- Any other row of the page check, and the scrollbar ruling of 2026-12-03.
- Skipping H14 on CI, or retrying it until it passes.
- Holding the page's timer (c2): the ruled fallback, not built.
- Skipping the score for a lossless copy (filed as the idea `edit-page-png-make-scores-a-lossless-copy`).
- The 28 fixed `sleep`s and H23's 150 ms bound: none can turn the fixed page red on a slow runner (Frame).
- Any DEC edit, CHANGELOG entry, version bump or tag.

## Notes for the Implementer

- **Paste, don't retype.** The two code blocks under "The change, exactly as the build pastes it" are cut from
  the file the design ran. Insert the helper before `const watched = ...`; replace H14's block in place. Then
  `diff` against `main` should show two hunks, 52 lines added (39 in the helper's hunk, 13 in H14's) (corrected at ship) and 16 removed.
- **Order of the build's evidence:** paste; run the real check (AC1); then the three reds of Failing Tests and the
  controls of AC5 and AC6 on scratch copies; then push and read CI (AC2).
- **Scratch layout for harness mutants.** H21 spawns `ddphotos_parity.mjs` and `ddphotos_page.mjs` from the
  harness's own folder, and the harness imports `../scripts/...` and reads `../integrations/...` and
  `fixtures/`. So each harness mutant lives at `<scratch>/<name>/tests/ddphotos_page.mjs`, with
  `ddphotos_parity.mjs` copied beside it and `<scratch>/<name>/scripts`, `<scratch>/<name>/integrations` and
  `<scratch>/<name>/tests/fixtures` linked to the worktree's. For the delayed body, `scripts` is a real copy with
  `serve.mjs` edited (below).
- **Apply each edit with a script that requires exactly one match**, then show `cmp` (and a byte count) against
  the original **before** reading the run. Write the edit's JSON from Python or a file, not zsh `echo`: zsh's
  `echo` turns `\n` into a newline, the JSON fails to parse, and the copy stays identical (the design hit this
  once; `cmp` caught it). An identical copy is not a mutant.
- **The mutant edits, quoted** (each must match once):
  - M7: `    if (generation !== formGeneration) {\n      // The form changed while the plan` and
    `      if (generation !== formGeneration) {\n        // The form changed while the copy` → `if (false) {` in
    each.
  - M7b: `  const generation = formGeneration;` → `  const generation = previewSeq;`, and the same two lines →
    `generation !== previewSeq`.
  - M7e: the five-line after-make block (`if (generation !== formGeneration) {` … `}` around
    `// The form changed while the copy was encoding`) → `      if (generation !== formGeneration) return;`.
  - HL: `    await openPhoto("T", "H14");` → `"W"`, and in H14 `await read(setControl("size", "400"));` (the one
    followed by the wait for `"the preview at 400 px on T"`) → `"1600"`.
  - HGL: HL plus `const problem = [dropped14, order.problem].filter` → `const problem = [dropped14].filter`.
  - HW: `const plan = posts.slice(i + 1).find((p) => p.type === "plan");` →
    `const plan = posts.slice(0, i).findLast((p) => p.type === "plan");`.
  - HN: `    await openPhoto("T", "H14");` → `    { const realOpen = open; open = async () => {}; try { await
    openPhoto("T", "H14"); } finally { open = realOpen; } }`.
  - Delayed body (scratch `serve.mjs`): `    createReadStream(target).pipe(res);\n  });` →
    `    res.flushHeaders();\n    if (extname(target).toLowerCase() === ".html") setTimeout(() =>
    createReadStream(target).pipe(res), 1500);\n    else createReadStream(target).pipe(res);\n  });`. Measure it
    once with a `fetch` (design: headers 8 ms, body 1512 ms).
- **Temp folders.** Count `/bin/ls -d "$(getconf DARWIN_USER_TEMP_DIR)"ddphotos-*` before the first run (design:
  0). Run every harness with `TMPDIR` set to an existing scratchpad folder; prove it once with `--keep` (the run
  prints `fake site kept in <that folder>/ddphotos-page-site-...`); empty it after each run read.
- **Parallel runs** are fine for red sets (design ran three at a time; T's margin stayed above 180 ms). Run the
  W measurement (HWW), if repeated, alone.
- **The slim wasm.** `just ddphotos-page` builds it into `target/ddphotos-parity/`; a build with
  `CARGO_TARGET_DIR` in the scratchpad (design: ~300 MB) is the other way. Never share a target dir; measure and
  delete it at the end.
- **CI:** run `gh pr checks <N> --watch` in the background, never a poll loop. Paste H14's line from every run of
  the `ddphotos page parity` job (AC2).
- **Push** in its own plain call; on a refusal, stop and report the exact command.
- Comments stay plain and behaviour-first, with no spec, DEC or project ids.

---

## Build Completion

*Filled in at the end of the **build** cycle, before advancing to verify.*

- **Branch:** `test/spec-168-h14-order-guard`
- **PR (if applicable):** #281 (draft)
- **All acceptance criteria met?** yes
- **New decisions emitted:**
  - none
- **Files this diff touches** — built from `git diff --name-only origin/main...HEAD`:
  - `tests/ddphotos_page.mjs` — `ORDER` and `replyBeforePlan()` added before `watched`; H14's comment and block replaced (T at 400 px PNG, order guard, new pass line)
  - `projects/PROJ-017-geometry-as-recipe-steps/specs/SPEC-168-make-h14-hold-on-ci.md` — this Build Completion, ticked ACs, cost entry, cycle
- **Evidence (Mac):**
  - AC1: `PASS H14 a copy that lands inside the debounce is not shown (the reply landed 186 ms before the debounced preview's plan; the make took 15 ms)`, `ddphotos-page: 58 rows, 0 failed`.
  - AC3 (HL, 81226 -> 81227 bytes, `cmp` differs): `FAIL H14 ...: the copy's reply landed at +869 ms, after the debounced preview's plan at +202 ms, so the row did not test the window before the preview's debounce`; `58 rows, 1 failed`.
  - AC4 (M7b, edit.js 24742 -> 24730 bytes): `FAIL H14 ...: the result shows "16 × 400 · PNG · 9 KB · similarity 100.0 / 100 · 0.0 s"; the note is null`; red set H14, H20, H16, H17, C4, H22, H23 (`58 rows, 7 failed`).
  - AC5: HGL under M7b (81226 -> 81212) leaves H14 PASS, six red (H20, H16, H17, C4, H22, H23; `6 failed`). HW (81226 -> 81229) turns H14 red: `the copy's reply landed at +11 ms, after the debounced preview's plan at +0 ms ...`.
  - AC6: HN (81226 -> 81313) stops at `FAIL H14: not T's fresh document: ...`, `13 rows, 1 failed`; behind a 1,500 ms delayed body (measured: headers 9 ms, body 1517 ms) `58 rows, 0 failed`, H14 186/16.
  - Also HP (81226 -> 81203): red H14 only, `...; no plan was posted after the make, so no debounced preview ran`.
  - AC2 (CI, run 47395362860, job 145259472712, head dee926af): `PASS H14 a copy that lands inside the debounce is not shown (the reply landed 178 ms before the debounced preview's plan; the make took 22 ms)`, `ddphotos-page: 58 rows, 0 failed`. Margin 178 ms, above the 100 ms bar. All 17 non-skipped PR checks green.
  - AC8: parity summary on CI `16 table rows, 36 crop rows, 20 replay rows, 26 orientation rows, 2 alpha rows, 173 crop-mode rows, 15 fit rows; 0 row failures, 0 other failures, K=1 (cap 78)`, identical to run 47128672113 on main; `tests/ddphotos_parity.mjs` is not in the diff.
  - Red 1 (before the change): run 47128672113, job 144332117243: `FAIL H14 ...: the make took 241 ms, not under 200 ms, so the row did not test the window before the preview's debounce`.
  - AC7: two hunks, `@@ -293,6 +293,45 @@` and `@@ -660,30 +699,27 @@`; 52 added, 16 removed.
  - AC9: `git diff --name-only origin/main...HEAD` (code commit) lists only `tests/ddphotos_page.mjs`. AC10: no `SPEC-|DEC-|PROJ-` line in the file.
- **Deviations from spec:**
  - none. The diff reads 52 added / 16 removed against the spec's "50 / 16" (the spec's own "about"); the hunks are the two the spec names. HGL's pass line prints "undefined" for margin and make time because that mutant removes the guard's result from `problem` but not from the pass text; it is a mutant, not the row.
  - `just ddphotos-page` sets its own `CARGO_TARGET_DIR`, so the wasm was built with the recipe's own `wasm-build` step into a scratchpad target dir and the harness run on that package; the same two commands.
- **Follow-up work identified:**
  - none

### Build-phase reflection (3 questions, short answers)

Process-focused: how did the build go? What friction did the spec create?

1. **What was unclear in the spec that slowed you down?**
   — Only that the diff-size line (50 added) ~~is 52 once the blank line before H20 is kept~~ (corrected at ship: verify found the blocks pasted byte for byte and no blank line added; the spec's 50 was a miscount); the pasted blocks and the quoted mutant edits otherwise applied first time.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That `just ddphotos-page` fixes its own target dir, so a per-session `CARGO_TARGET_DIR` needs the recipe's inner `wasm-build` call.

3. **If you did this task again, what would you do differently?**
   — Nothing material; the byte counts and red sets all matched the design, so the scripted edits plus `cmp` checks were the right shape.

---

## Reflection (Ship)

*Appended during the **ship** cycle. Outcome-focused reflection, distinct
from the process-focused build reflection above.*

1. **What would I do differently next time?**
   — Five things, from the evidence. (a) The separate design cycle. The frame had already prototyped and driven the
   fix and recommended folding design into build; the maintainer ruled a separate design. Design cost $6.31 and the
   build then cost $1.97 with every mutant matching the table and no deviation. What the design bought, on the
   record: M7b's red set was seven rows, not four (C4, H22, H23 are SPEC-167's); the `ORDER` log is injected only in
   H14's document; and a mutant copy that came out identical (zsh's `echo` broke the JSON) was caught by `cmp`. The
   evidence does not show whether a folded build would have found those; it shows the design found them and the
   build was cheap. (b) The probe PR. The frame pushed #280 (closed unmerged) because the Mac could not say what CI
   does; it measured CI at about 1.9x the Mac and a margin of -1 to 8 ms on W, which decided the fix. It was the
   right tool for a question only CI could answer. A frame prompt should say so: one draft probe PR, closed
   unmerged, named in the frame. (c) The "50 lines added" miscount. The spec said 50; the real diff is 39 + 13 = 52.
   The build explained the gap as a blank line before H20 that it restored; verify found the blocks pasted byte for
   byte and no blank line added, so the story was false and unchecked. A build that finds a mismatch should paste
   the diff of the blocks against the file, as verify did, or report the gap unexplained. (d) SPEC-167's three
   proposals. Layout fact first: followed (`openPhoto` asserts it; it did not fire here). `cmp` before reading a
   mutant: followed, and it caught a real identical copy. A measured margin on CI before a time bound: followed,
   and it is the whole fix (CI margin 172-178 ms, read 178 and 176). (e) Cost. Through verify $17.73 (frame $6.11,
   design $6.31, build $1.97, verify $3.34), against SPEC-167's [M] at $44.84 through its punch list and SPEC-166's
   [S] at about $24.7 through verify. Verify's $3.34 is the largest per-cycle share after the two Opus frame and design cycles; it found
   two wording items and two extra mutants, no defect.

2. **Does any template, constraint, or decision need updating?**
   — Proposed, not applied. I grepped AGENTS §15-16, `guidance/constraints.yaml` and both earlier reflections.
   SPEC-166's (i)-(vi) stay unapplied; this spec adds evidence to (i) mechanical red set (M7b's set grew from four
   to seven rows and the design had to re-drive it) and to SPEC-167's three, each followed here and each useful
   (above). New: "A build that finds a mismatch with the spec shows the check that explains it, or reports it
   unexplained" (the 50-vs-52 story); nothing in AGENTS §15-16 or the earlier reflections covers it. New: "A frame
   may push one probe branch, as a draft PR closed unmerged, when the question can only be answered on CI"; nothing
   covers it, and #280 is one case. No DEC changes.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. Filed: the idea `page-check-margin-warnings` in `guidance/ideas.yaml` (a thin margin passes
   silently; the "few tens of ms" comment), alongside the frame's `edit-page-png-make-scores-a-lossless-copy`. The
   next STAGE-060 entries are Straighten (waits for STAGE-059), the test-bed round and the slim-wasm gate. Nothing in
   the evidence names a gap they don't cover.
