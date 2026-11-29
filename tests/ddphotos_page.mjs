#!/usr/bin/env node
// The ddphotos edit page, loaded in a real headless Chrome.
//
// The parity harness (tests/ddphotos_parity.mjs) runs the page's recipes in Node. What
// it cannot see is the page itself: that it loads, how many renders the worker is asked
// for, that a burst of form changes is one render, and what the CLI panel says. This
// builds a small fake ddphotos site in a temp folder (the page, the slim wasm package
// as its vendor/ folder, two photos), serves it, and drives Chrome over the DevTools
// Protocol (scripts/lib/chrome.mjs, no browser driver).
//
// The render counter is a script injected before the page's own, wrapping
// Worker.prototype.postMessage, so the page carries no test hook. So are the helpers that
// change the form just after the page sends a message, or rewrite that message (afterPost),
// and that record every state the Make button passes through (WATCH).
//
// It checks that the page shows a copy only if the form on screen is the one the copy was
// made from, that Make stays disabled while a copy is being made and comes back after a
// failed one, and that DDPHOTOS_EDIT_DIR names itself and rejects a path without the page.
//
// Run:  node tests/ddphotos_page.mjs --pkg <slim pkg dir> [--keep]
// `just ddphotos-page` builds the package and runs it; CI runs it after the parity step.
//
// There is no skip path: no Chrome, a CHROME that does not exist, a missing package, a
// failed wait or any failed row exits 1.

import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { findChrome, launchChrome } from "../scripts/lib/chrome.mjs";
import { startServer } from "../scripts/serve.mjs";

const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = resolve(HERE, "..");
// DDPHOTOS_EDIT_DIR points the run at another copy of the page, such as a scratch copy with a
// mutant in it, so a control never edits the real files. A run on another copy says so on its
// first line and in its summary line, so it cannot pass for a run on the page itself. CI never
// sets it.
const EDIT_DIR_OVERRIDE = process.env.DDPHOTOS_EDIT_DIR;
const EDIT_DIR =
  EDIT_DIR_OVERRIDE === undefined ? join(ROOT, "integrations/ddphotos/edit") : resolve(EDIT_DIR_OVERRIDE);
const OVERRIDDEN = EDIT_DIR_OVERRIDE === undefined ? "" : `; EDIT_DIR overridden: ${EDIT_DIR}`;
if (EDIT_DIR_OVERRIDE !== undefined) {
  console.log(`EDIT_DIR overridden: ${EDIT_DIR}`);
  const missing = ["edit.js", "recipe.js"].filter((f) => !existsSync(join(EDIT_DIR, f)));
  if (missing.length) {
    console.error(`FAIL DDPHOTOS_EDIT_DIR ${EDIT_DIR} has no ${missing.join(" or ")}`);
    process.exit(1);
  }
}
const FIXTURES = join(HERE, "fixtures/ddphotos");

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// ── the rows' literals ───────────────────────────────────────────────────────

const LOADED = '{"load":1,"preview":1,"make":0}';
const AFTER_BURST = '{"load":1,"preview":2,"make":0}';

// The sentence the CLI panel shows, with the web copy's upright size in the gap.
const cliNote = (size) =>
  `Run it on the original, or on a file at least as large as the web copy this page edits (${size}). ` +
  "On a smaller file the CLI makes a smaller image than this page did, and may refuse the watermark, without warning.";

// What the page says when no watermark size fits, with its whitespace collapsed. T is 64 × 1600,
// and at 400 px the copy is 16 × 400.
const BLOCKED_TEXT =
  "The watermark does not fit this copy at any size, so the copy cannot be made with it. " +
  "Make the crop or the size larger, use shorter text, or turn the watermark off.";
const PUBLISHED_T = "/albums/test/full/photo_thin.webp";

// The note the page shows in place of a copy made from a form that has since changed.
const STALE_COPY = "The form changed while the copy was being made. Make it again.";

// The CLI recipe for photo W at 800 px, JPEG, no watermark (what H3 leaves the form at).
const RECIPE_W_800 =
  'version = "2"\nformat = "jpeg"\n\n[[step]]\nop = "auto-orient"\n\n' +
  '[[step]]\nop = "resize"\nmode = "max"\nwidth = 800\n\n[[step]]\nop = "optimize"\n';

// ── arguments ────────────────────────────────────────────────────────────────

let rows = 0;
let failed = 0;

function finish() {
  console.log(`ddphotos-page: ${rows} rows, ${failed} failed${OVERRIDDEN}`);
  return failed === 0 ? 0 : 1;
}

/// A failure that stops the run: the page never got to where the next row can read it.
class Stop extends Error {}

function parseArgs(argv) {
  const args = { keep: false };
  for (let i = 0; i < argv.length; i++) {
    if (argv[i] === "--pkg") args.pkg = argv[++i];
    else if (argv[i] === "--keep") args.keep = true;
    else throw new Stop(`unknown argument ${argv[i]}; usage: node tests/ddphotos_page.mjs --pkg <slim pkg dir> [--keep]`);
  }
  if (!args.pkg) throw new Stop("--pkg <slim pkg dir> is required (there is no default that could point at a stale build)");
  for (const f of ["crustyimg.js", "crustyimg_bg.wasm"]) {
    if (!existsSync(join(resolve(args.pkg), f))) {
      throw new Stop(`wasm package missing or incomplete: expected ${join(resolve(args.pkg), f)}`);
    }
  }
  return args;
}

// ── the fake site ────────────────────────────────────────────────────────────

// What the page reads of a ddphotos site, and no more: config.json, albums.json, one
// album's index.json (fileName, src.full, src.grid) and the photos. The photos are the
// parity fixtures: W (a 1600 × 1071 WebP), R (a JPEG stored 1600 × 1071 with an EXIF
// rotation, upright 1071 × 1600) and T (a 64 × 1600 WebP, so narrow that the watermark
// has no size that fits it at 400 px).
function buildSite(pkg) {
  const site = mkdtempSync(join(tmpdir(), "ddphotos-page-site-"));
  const json = (path, value) => {
    mkdirSync(dirname(join(site, path)), { recursive: true });
    writeFileSync(join(site, path), JSON.stringify(value));
  };
  json("albums/config.json", { siteName: "Test site", copyrightOwner: "Jane Doe", encrypted: false });
  json("albums/albums.json", [{ slug: "test", title: "Test album", count: 3, dateSpan: "2026" }]);
  const photos = ["photo.webp", "photo_rot.jpg", "photo_thin.webp"];
  json("albums/test/index.json", {
    slug: "test",
    title: "Test album",
    photos: photos.map((fileName) => ({ fileName, src: { full: `full/${fileName}`, grid: `full/${fileName}` } })),
  });
  mkdirSync(join(site, "albums/test/full"), { recursive: true });
  for (const f of photos) cpSync(join(FIXTURES, f), join(site, "albums/test/full", f));
  // The page as ddphotos-edit-install lays it out: its files, and vendor/ beside them.
  const edit = join(site, "edit");
  mkdirSync(join(edit, "vendor"), { recursive: true });
  for (const f of readdirSync(EDIT_DIR)) cpSync(join(EDIT_DIR, f), join(edit, f));
  for (const f of ["crustyimg.js", "crustyimg_bg.wasm"]) cpSync(join(pkg, f), join(edit, "vendor", f));
  return site;
}

// ── driving the page ─────────────────────────────────────────────────────────

// Runs before any page script, in every new document.
const COUNTER = `
  window.__renders = { load: 0, preview: 0, make: 0 };
  const post = Worker.prototype.postMessage;
  Worker.prototype.postMessage = function (msg, ...rest) {
    const type = msg && msg.type;
    if (Object.hasOwn(window.__renders, type)) window.__renders[type]++;
    return post.call(this, msg, ...rest);
  };
`;

const exceptions = [];
let cdp;
let baseUrl;

const q = (s) => JSON.stringify(s);
const byId = (id) => `document.getElementById(${q(id)})`;

/// The page's `#error` text while it is showing a failure, else null.
const ERROR_NOW = `(() => { const e = ${byId("error")}; return e && !e.hidden && e.className === "error" ? e.textContent : null; })()`;

/// Poll `expression` every 100 ms until it is truthy. Fails at once, quoting the page's
/// own error box and every page exception so far, when `#error` shows a failure, and
/// after `timeoutMs` otherwise.
async function waitFor(expression, what, timeoutMs = 60_000) {
  const deadline = Date.now() + timeoutMs;
  const stop = (lead, error) =>
    new Stop(
      `${lead} waiting for ${what}; the page's error box: ${error ?? "none"}; ` +
        `page exceptions: ${exceptions.length ? exceptions.join(" | ") : "none"}`,
    );
  while (Date.now() < deadline) {
    const state = await cdp.eval(`({ done: Boolean(${expression}), error: ${ERROR_NOW} })`);
    if (state.done) return;
    if (state.error !== null) throw stop("the page failed", state.error);
    await sleep(100);
  }
  throw stop("timed out", await cdp.eval(ERROR_NOW));
}

/// Navigate and wait until the new document is the one being read. The navigation
/// command returns before the new page exists, so without this wait the first poll can
/// run in the previous document (a blank page, or the last photo's page).
async function open(path) {
  const url = `${baseUrl}${path}`;
  // Marks the document we are leaving; the new document will not have it.
  await cdp.eval("window.__leaving = true");
  await cdp.send("Page.navigate", { url });
  const deadline = Date.now() + 30_000;
  while (Date.now() < deadline) {
    // A poll can land mid-navigation, so a throw here means "not there yet".
    const arrived = await cdp
      .eval(
        `window.__leaving !== true && location.href === ${JSON.stringify(url)} && document.readyState !== "loading"`,
      )
      .catch(() => false);
    if (arrived) return;
    await sleep(50);
  }
  throw new Stop(`timed out waiting for ${url} to load`);
}

/// Wait until the first preview is on screen: the engine's JPEG, as a blob URL.
async function waitForFirstPreview(which) {
  await waitFor(
    `${byId("preview")}.src.startsWith("blob:") && ${byId("busy")}.hidden && !${byId("make")}.disabled`,
    `the first preview on ${which}`,
  );
}

async function makeCopy(which) {
  await cdp.eval(`${byId("make")}.click()`);
  await waitFor(`!${byId("result")}.hidden`, `the copy on ${which}`, 120_000);
}

const read = (expression) => cdp.eval(expression);
const renders = () => read("JSON.stringify(window.__renders)");
const collapse = `.replace(/\\s+/g, " ").trim()`;
const readNote = () => read(`(${byId("cli-note")}?.textContent ?? "<no #cli-note>")${collapse}`);

/// One row: its name, and an error text, or null when it passed.
function row(name, problem) {
  rows++;
  if (problem === null) {
    console.log(`PASS ${name}`);
    return;
  }
  failed++;
  console.log(`FAIL ${name}: ${problem}`);
}

const expectEqual = (got, want, label = "") => (got === want ? null : `${label}${got}, expected ${want}`);

// ── helpers for the form-changed-mid-make rows ───────────────────────────────

const W_URL_PATH = "/edit/index.html?album=test&photo=1";
const setControl = (id, value) =>
  `(() => { const e = ${byId(id)}; e.value = ${q(value)}; e.dispatchEvent(new Event("input", { bubbles: true })); })()`;
const CLICK_MAKE = `${byId("make")}.click()`;

/// Open W in a new document and prove it is W's fresh document before the row reads anything
/// (a navigation can leave a poll reading the page before): the URL, a fresh render counter
/// and W's upright size.
async function openW(label) {
  await open(W_URL_PATH);
  await waitForFirstPreview(label);
  const seen = await read(
    `({ href: location.href, renders: JSON.stringify(window.__renders), size: ${byId("cli-size")}.textContent })`,
  );
  if (seen.href !== `${baseUrl}${W_URL_PATH}` || seen.renders !== LOADED || seen.size !== "1600 × 1071") {
    throw new Stop(`${label}: not W's fresh document: ${q(seen)}`);
  }
}

/// When the page next posts a message of `type`, optionally rewrite it with the expression
/// `edit` (the message is `m`), then run `js` in the page `ms` later. One shot: it removes itself.
/// It wraps the render counter's wrapper, so the message is still counted.
async function afterPost(type, ms, js, edit = "m") {
  await read(`(() => {
    const inner = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function (m, ...rest) {
      if (!m || m.type !== ${q(type)}) return inner.call(this, m, ...rest);
      Worker.prototype.postMessage = inner;
      window.__hookAt = performance.now();
      const out = ${edit};
      ${js ? `setTimeout(() => { ${js} }, ${ms});` : ""}
      return inner.call(this, out, ...rest);
    };
  })()`);
}

/// Record each state the Make button is in, as `idle` or `encoding` (by its text) with
/// `+enabled` when it is not disabled, with the time. A MutationObserver sees every change, so
/// a window of a few milliseconds is not missed the way a poll would miss it; it reads the button
/// once per batch of changes, so changes made in one tick are one state.
const WATCH = `(() => {
  const b = ${byId("make")};
  window.__states = [];
  const note = () => {
    const state = (b.textContent.startsWith("Encoding") ? "encoding" : "idle") + (b.disabled ? "" : "+enabled");
    window.__states.push({ state, at: performance.now() });
  };
  note();
  new MutationObserver(note).observe(b, { attributes: true, childList: true, characterData: true, subtree: true });
})()`;

const watched = async () => (await read("window.__states")).map((x) => x.state);
const journey = (states) => states.filter((st, i) => i === 0 || st !== states[i - 1]).join(" > ");

/// Wait until the copy is over and the page has gone quiet: the make is counted, the button is
/// back to "Make the copy", the preview is not busy, then 400 ms for a preview still to start.
/// It waits for neither `#result` nor `#error`: a dropped copy shows neither.
async function settle(label, makes) {
  await waitFor(
    `window.__renders.make === ${makes} && ${byId("make")}.textContent === "Make the copy" && ${byId("busy")}.hidden`,
    label,
    120_000,
  );
  await sleep(400);
}

/// What the page shows of a copy: the result's summary line (null while hidden), and the
/// error box as `class: text` (null while hidden).
const readShown = () =>
  read(
    `({ result: ${byId("result")}.hidden ? null : ${byId("result-summary")}.textContent, ` +
      `note: ${byId("error")}.hidden ? null : ${byId("error")}.className + ": " + ${byId("error")}.textContent, ` +
      `enabled: !${byId("make")}.disabled, text: ${byId("make")}.textContent })`,
  );

/// The problems with a dropped copy: the result is hidden, the box holds the stale-copy note,
/// the renders are `renders`, and Make is enabled again. Null when there are none.
async function dropped(renders) {
  const o = await readShown();
  const problems = [];
  if (o.result !== null) problems.push(`the result shows ${q(o.result)}`);
  if (o.note !== `note: ${STALE_COPY}`) problems.push(`the note is ${q(o.note)}`);
  const got = await read("JSON.stringify(window.__renders)");
  if (got !== renders) problems.push(`renders ${got}, expected ${renders}`);
  if (!o.enabled || o.text !== "Make the copy") problems.push(`Make is ${o.enabled ? "enabled" : "disabled"}, reading ${q(o.text)}`);
  return problems.length ? problems.join("; ") : null;
}

/// The problems with a copy that should be shown: the summary starts `start`, there is no note,
/// and the renders are `renders`.
async function shown(start, renders) {
  const o = await readShown();
  const problems = [];
  if (o.result === null || !o.result.startsWith(start)) problems.push(`the result is ${q(o.result)}`);
  if (o.note !== null) problems.push(`the note is ${q(o.note)}`);
  const got = await read("JSON.stringify(window.__renders)");
  if (got !== renders) problems.push(`renders ${got}, expected ${renders}`);
  return problems.length ? problems.join("; ") : null;
}

/// Run a harness with DDPHOTOS_EDIT_DIR set to `dir` and at most one argument, and return what it said.
function runHarness(file, dir, arg) {
  const r = spawnSync(process.execPath, [join(HERE, file), ...(arg ? [arg] : [])], {
    env: { ...process.env, DDPHOTOS_EDIT_DIR: dir },
    encoding: "utf8",
    timeout: 60_000,
  });
  return { status: r.status, out: r.stdout ?? "", err: r.stderr ?? "" };
}

// ── the run ──────────────────────────────────────────────────────────────────

async function run(args, chromePath) {
  const pkg = resolve(args.pkg);
  const site = buildSite(pkg);
  const profile = mkdtempSync(join(tmpdir(), "ddphotos-page-chrome-"));
  let server;
  let chrome;
  let exited;
  try {
    ({ server, url: baseUrl } = await startServer({ root: site }));
    try {
      ({ chrome, cdp, exited } = await launchChrome(chromePath, profile));
    } catch (e) {
      throw new Stop(e.message);
    }

    cdp.on("Runtime.exceptionThrown", (p) => {
      exceptions.push(p.exceptionDetails.exception?.description ?? p.exceptionDetails.text);
    });
    await cdp.send("Page.enable");
    await cdp.send("Runtime.enable");
    await cdp.send("Emulation.setDeviceMetricsOverride", {
      width: 1200,
      height: 900,
      deviceScaleFactor: 1,
      mobile: false,
    });
    await cdp.send("Page.addScriptToEvaluateOnNewDocument", { source: COUNTER });

    // W: a landscape WebP.
    await open("/edit/index.html?album=test&photo=1");
    await waitForFirstPreview("W");

    // H1 the page loads.
    const state = await read(
      `({ error: ${byId("error")}.hidden ? "hidden" : ${byId("error")}.textContent, ` +
        `editor: ${byId("editor")}.hidden ? "hidden" : "shown", engine: ${byId("engine")}.textContent })`,
    );
    const loaded = state.error === "hidden" && state.editor === "shown" && state.engine === "Engine ready";
    row("H1 page loads", loaded ? null : `error ${q(state.error)}, editor ${state.editor}, engine ${q(state.engine)}`);

    // H2 the worker is asked for one load and one preview.
    row("H2 renders at load", expectEqual(await renders(), LOADED, "renders "));

    // H3 three size changes in one tick are one more preview, once the debounce passes.
    const before = await read(`${byId("preview")}.src`);
    await read(
      `(() => { for (const v of ["1200", "1080", "800"]) { ${byId("size")}.value = v; ` +
        `${byId("size")}.dispatchEvent(new Event("input", { bubbles: true })); } })()`,
    );
    await waitFor(
      `${byId("preview")}.src !== ${q(before)} && ${byId("preview")}.src.startsWith("blob:") && ${byId("busy")}.hidden`,
      "the preview after three size changes",
    );
    await sleep(600);
    row("H3 three quick size changes add one preview", expectEqual(await renders(), AFTER_BURST, "renders "));

    // H4 the CLI panel's sentence, with W's size. (Make runs the form as H3 left it.)
    await makeCopy("W");
    row("H4 the CLI sentence on W", expectEqual(`"${await readNote()}"`, `"${cliNote("1600 × 1071")}"`));

    // H5 the panel's recipe on W: 800 px, JPEG, no crop, no watermark.
    const recipe = await read(`${byId("recipe")}.textContent`);
    row("H5 the panel's recipe on W", expectEqual(JSON.stringify(recipe), JSON.stringify(RECIPE_W_800)));

    // R: a JPEG stored sideways, upright 1071 × 1600. A new document, so a new counter.
    await open("/edit/index.html?album=test&photo=2");
    await waitForFirstPreview("R");
    row("H6 renders at load on R", expectEqual(await renders(), LOADED, "renders "));

    // H7 the sentence names the upright size, not the stored one.
    await makeCopy("R");
    row("H7 the CLI sentence on R", expectEqual(`"${await readNote()}"`, `"${cliNote("1071 × 1600")}"`));

    // T: 64 × 1600. A new document, so a new counter.
    await open("/edit/index.html?album=test&photo=3");
    await waitForFirstPreview("T");

    // H9 with the watermark on at 400 px the copy is 16 × 400 and no mark fits: Make is blocked,
    // with the reason, and nothing is rendered. The watermark and the size change in one tick.
    await read(
      `(() => { ${byId("wm-on")}.checked = true; ${byId("size")}.value = "400"; ` +
        `for (const id of ["wm-on", "size"]) document.getElementById(id).dispatchEvent(new Event("input", { bubbles: true })); })()`,
    );
    await waitFor(`!${byId("make-blocked")}.hidden && ${byId("busy")}.hidden`, "the blocked message on T");
    const held = await read(
      `({ text: ${byId("make-blocked")}.textContent${collapse}, disabled: ${byId("make")}.disabled, ` +
        `described: ${byId("make")}.getAttribute("aria-describedby"), ` +
        `error: ${byId("error")}.hidden ? null : ${byId("error")}.textContent, ` +
        `result: ${byId("result")}.hidden, capped: ${byId("wm-capped")}.hidden, ` +
        `path: new URL(${byId("preview")}.src).pathname })`,
    );
    const problems = [];
    if (held.text !== BLOCKED_TEXT) problems.push(`the message is ${q(held.text)}`);
    if (!held.disabled) problems.push("Make is enabled");
    if (held.described !== "make-blocked") problems.push(`Make's aria-describedby is ${q(held.described)}`);
    if (held.error !== null) problems.push(`error box ${q(held.error)}`);
    if (!held.result) problems.push("the result panel is shown");
    if (!held.capped) problems.push("the made-smaller note is shown");
    if (held.path !== PUBLISHED_T) problems.push(`the preview is ${held.path}, not the published photo`);
    const counted = await renders();
    if (counted !== LOADED) problems.push(`renders ${counted}, expected ${LOADED}`);
    // Make fails closed. The button is disabled, but it can lag the form by the preview's debounce,
    // so a click on a stale enabled button must plan again and make nothing.
    await read(`(() => { ${byId("make")}.disabled = false; ${byId("make")}.click(); })()`);
    await sleep(1000);
    const stale = await read(
      `({ result: ${byId("result")}.hidden, disabled: ${byId("make")}.disabled, ` +
        `error: ${byId("error")}.hidden ? null : ${byId("error")}.textContent })`,
    );
    if (!stale.result) problems.push("a click on a stale enabled Make showed a copy");
    if (stale.error !== null) problems.push(`a click on a stale enabled Make raised ${q(stale.error)}`);
    if (!stale.disabled) problems.push("Make is enabled after a click while blocked");
    const clicked = await renders();
    if (clicked !== LOADED) problems.push(`a click on a stale enabled Make changed renders to ${clicked}`);
    row("H9 T at 400: Make is blocked, with the reason", problems.length ? problems.join("; ") : null);

    // H10 the position set to the centre leaves the block (the centre has no margin): the copy
    // is made, and it carries the watermark.
    await read(
      `(() => { ${byId("wm-gravity")}.value = "center"; ` +
        `${byId("wm-gravity")}.dispatchEvent(new Event("input", { bubbles: true })); })()`,
    );
    await waitFor(
      `${byId("make-blocked")}.hidden && !${byId("make")}.disabled && ${byId("preview")}.src.startsWith("blob:") && ${byId("busy")}.hidden`,
      "the block to clear on T",
    );
    await makeCopy("T");
    const marked = await read(`${byId("recipe")}.textContent`);
    const carries = marked.includes('op = "watermark"') && marked.includes('gravity = "center"\nsize = 1\n');
    row(
      "H10 T at the centre: the block clears and the copy carries the mark",
      carries ? null : `the panel's recipe has no centred size-1 watermark: ${JSON.stringify(marked)}`,
    );

    // H11 back to the corner blocks again, and turning the watermark off clears it.
    await read(
      `(() => { ${byId("wm-gravity")}.value = "southeast"; ` +
        `${byId("wm-gravity")}.dispatchEvent(new Event("input", { bubbles: true })); })()`,
    );
    await waitFor(
      `!${byId("make-blocked")}.hidden && ${byId("make")}.disabled && ${byId("busy")}.hidden`,
      "the block again on T",
    );
    await read(
      `(() => { ${byId("wm-on")}.checked = false; ` +
        `${byId("wm-on")}.dispatchEvent(new Event("input", { bubbles: true })); })()`,
    );
    await waitFor(
      `${byId("make-blocked")}.hidden && !${byId("make")}.disabled && ${byId("busy")}.hidden`,
      "the block to clear on T",
    );
    row("H11 T: turning the watermark off clears the block", null);

    // H12-H21: the copy shown is the one made from the form on screen. Each row opens its own W
    // document, so a change made in one never reaches the next.

    // H12 and H15 an AVIF copy is encoding when the size changes 20 ms after the make is sent. The
    // plan the change schedules waits in the worker's queue until the encode's first await, and
    // its reply used to re-enable Make while the button still read "Encoding".
    await openW("H12");
    await read(setControl("format", "avif"));
    await read(WATCH);
    await afterPost("make", 20, setControl("size", "400"));
    await read(CLICK_MAKE);
    await settle("the AVIF copy to end on W", 1);
    row("H12 an AVIF copy made from an earlier form is not shown", await dropped('{"load":1,"preview":2,"make":1}'));
    const avifStates = await watched();
    row(
      "H15 Make stays disabled while an AVIF copy encodes",
      avifStates.includes("encoding+enabled") || !avifStates.includes("encoding")
        ? `the button went ${journey(avifStates)}`
        : null,
    );

    // H13 the same with a JPEG copy.
    await openW("H13");
    await afterPost("make", 20, setControl("size", "400"));
    await read(CLICK_MAKE);
    await settle("the JPEG copy to end on W", 1);
    row("H13 a JPEG copy made from an earlier form is not shown", await dropped('{"load":1,"preview":2,"make":1}'));

    // H14 a PNG copy at 400 px is made in about 110 ms, so its reply lands before the 200 ms
    // debounce has run the preview for a change made as it began. The row fails if the copy took
    // 200 ms or more: then it did not test that window.
    await openW("H14");
    await read(setControl("format", "png"));
    await read(setControl("size", "400"));
    await waitFor(
      `window.__renders.preview === 2 && ${byId("busy")}.hidden && !${byId("make")}.disabled`,
      "the preview at 400 px on W",
    );
    await read(WATCH);
    await afterPost("make", 0, setControl("size", "800"));
    await read(CLICK_MAKE);
    await settle("the PNG copy to end on W", 1);
    let problem = await dropped('{"load":1,"preview":3,"make":1}');
    const hookAt = await read("window.__hookAt");
    const back = (await read("window.__states")).find((x) => x.at > hookAt && x.state === "idle+enabled");
    const took = back ? back.at - hookAt : null;
    if (took === null || took >= 200) {
      const slow = `the make took ${took === null ? "an unknown time" : `${Math.round(took)} ms`}, not under 200 ms, so the row did not test the window before the preview's debounce`;
      problem = problem ? `${problem}; ${slow}` : slow;
    }
    row("H14 a copy that lands inside the debounce is not shown", problem);

    // H20 a format change schedules no preview, so only the form's own `input` can mark the copy stale.
    await openW("H20");
    await afterPost("make", 20, setControl("format", "png"));
    await read(CLICK_MAKE);
    await settle("the JPEG copy to end on W", 1);
    row("H20 a copy made before a format change is not shown", await dropped('{"load":1,"preview":1,"make":1}'));

    // H16 the size changes while Make's own plan is in flight: the plan is stale, so nothing is made.
    await openW("H16");
    await read(`(() => { ${CLICK_MAKE}; ${setControl("size", "400")}; })()`);
    // Nothing is made, so there may be no end to wait for: a timeout here is not a failure.
    await waitFor(
      `!${byId("error")}.hidden && ${byId("make")}.textContent === "Make the copy"`,
      "the stale plan's note on W",
      15_000,
    ).catch(() => {});
    await sleep(1500);
    row("H16 a change during Make's plan makes nothing", await dropped('{"load":1,"preview":2,"make":0}'));

    // H17 control: the size changes in the same tick as Make, and the preview's debounce runs out while
    // the copy is encoding. Nothing changed after the click, so the copy is shown.
    await openW("H17");
    await read(`(() => { ${setControl("size", "400")}; ${CLICK_MAKE}; })()`);
    await settle("the control JPEG copy to end on W", 1);
    row("H17 a copy made while the preview's debounce runs out is shown", await shown("400 × 268 · JPEG", '{"load":1,"preview":2,"make":1}'));

    // H18 control: Make is pressed as the preview's message is sent, so a preview is in flight.
    await openW("H18");
    await afterPost("preview", 0, CLICK_MAKE);
    await read(setControl("size", "400"));
    await settle("the control JPEG copy to end on W", 1);
    row("H18 a copy made while a preview is in flight is shown", await shown("400 × 268 · JPEG", '{"load":1,"preview":2,"make":1}'));

    // H19 a failed make brings Make back: the make's recipe is spoilt on its way to the worker.
    await openW("H19");
    await afterPost("make", 0, "", '({ ...m, recipe: "not a recipe" })');
    await read(WATCH);
    await read(CLICK_MAKE);
    // A plain loop, not waitFor: waitFor stops at once on an error box, which is what this waits for.
    const failDeadline = Date.now() + 30_000;
    while (Date.now() < failDeadline) {
      const o = await readShown();
      if (o.note !== null && o.text === "Make the copy") break;
      await sleep(100);
    }
    const failed19 = await readShown();
    const problems19 = [];
    if (failed19.note === null || !failed19.note.startsWith("error: Could not make the copy:")) {
      problems19.push(`the error box is ${q(failed19.note)}`);
    }
    if (!failed19.enabled) problems19.push(`Make is disabled after the failure (${journey(await watched())})`);
    if (failed19.result !== null) problems19.push(`the result shows ${q(failed19.result)}`);
    row("H19 a failed make brings Make back", problems19.length ? problems19.join("; ") : null);

    // H21 DDPHOTOS_EDIT_DIR names itself first, and a path without the page exits 1.
    const emptyDir = mkdtempSync(join(tmpdir(), "ddphotos-page-empty-"));
    const problems21 = [];
    try {
      for (const file of ["ddphotos_parity.mjs", "ddphotos_page.mjs"]) {
        const empty = runHarness(file, emptyDir);
        const want = `FAIL DDPHOTOS_EDIT_DIR ${emptyDir} has no edit.js or recipe.js`;
        if (empty.status !== 1 || !empty.err.includes(want)) {
          problems21.push(`${file} on an empty dir: exit ${empty.status}, ${q(empty.err.trim().split("\n")[0])}`);
        }
        const named = runHarness(file, EDIT_DIR, "--no-such-flag");
        const first = named.out.split("\n")[0];
        if (first !== `EDIT_DIR overridden: ${EDIT_DIR}`) problems21.push(`${file} first line ${q(first)}`);
      }
    } finally {
      rmSync(emptyDir, { recursive: true, force: true });
    }
    row(
      "H21 DDPHOTOS_EDIT_DIR names itself, and a path without the page exits 1",
      problems21.length ? problems21.join("; ") : null,
    );

    // H8 nothing threw on the page.
    row("H8 no page errors", exceptions.length === 0 ? null : exceptions.join(" | "));
  } finally {
    // Close the socket, stop Chrome and wait for it to be gone before its profile goes:
    // deleting a profile Chrome is still writing into fails with ENOTEMPTY.
    try {
      cdp?.close();
    } catch {
      /* already closed */
    }
    if (chrome) {
      chrome.kill();
      await exited;
    }
    if (server) {
      server.closeAllConnections?.();
      await new Promise((r) => server.close(r));
    }
    // Chrome's helper processes can still be flushing into the profile just after the
    // browser itself has exited, so a delete that fails is retried for about 15 s.
    let deleteError = null;
    for (let attempt = 0; attempt < 60; attempt++) {
      try {
        rmSync(profile, { recursive: true, force: true });
        deleteError = null;
        break;
      } catch (e) {
        deleteError = e;
        await sleep(250);
      }
    }
    if (deleteError) console.log(`warning: could not delete ${profile}: ${deleteError.message}`);
    if (args.keep) console.log(`fake site kept in ${site}`);
    else rmSync(site, { recursive: true, force: true });
  }
}

let code;
try {
  const args = parseArgs(process.argv.slice(2));
  const chromePath = findChrome();
  if (!chromePath) {
    const at = process.env.CHROME ? ` at CHROME=${process.env.CHROME}` : "";
    throw new Stop(`no Chrome or Chromium found${at}; install one or set CHROME=/path/to/chrome`);
  }
  await run(args, chromePath);
} catch (e) {
  failed++;
  console.log(`FAIL ${e instanceof Stop ? e.message : (e.stack ?? e)}`);
} finally {
  code = finish();
}
process.exit(code);
