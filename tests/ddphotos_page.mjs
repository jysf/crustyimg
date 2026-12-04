#!/usr/bin/env node
// The ddphotos edit page, loaded in a real headless Chrome.
//
// The parity harness (tests/ddphotos_parity.mjs) runs the page's recipes in Node. What
// it cannot see is the page itself: that it loads, how many renders the worker is asked
// for, that a burst of form changes is one render, and what the CLI panel says. This
// builds a small fake ddphotos site in a temp folder (the page, the slim wasm package
// as its vendor/ folder, five photos), serves it, and drives Chrome over the DevTools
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
// It also drives the crop box: mouse, touch and keys, the presets, the size line, that crop mode
// renders nothing and disables Make, and that a plan for a form no longer on screen is never drawn.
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
// has no size that fits it at 400 px), P (a 1071 × 1600 portrait WebP) and S (a 1071 × 1071
// square WebP), appended as photos 4 and 5.
function buildSite(pkg) {
  const site = mkdtempSync(join(tmpdir(), "ddphotos-page-site-"));
  const json = (path, value) => {
    mkdirSync(dirname(join(site, path)), { recursive: true });
    writeFileSync(join(site, path), JSON.stringify(value));
  };
  json("albums/config.json", { siteName: "Test site", copyrightOwner: "Jane Doe", encrypted: false });
  json("albums/albums.json", [{ slug: "test", title: "Test album", count: 5, dateSpan: "2026" }]);
  const photos = ["photo.webp", "photo_rot.jpg", "photo_thin.webp", "photo_portrait.webp", "photo_square.webp"];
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
  // Plans for the size line and the fit are counted apart, so the render counts stay as they are.
  window.__plans = 0;
  const post = Worker.prototype.postMessage;
  Worker.prototype.postMessage = function (msg, ...rest) {
    const type = msg && msg.type;
    if (Object.hasOwn(window.__renders, type)) window.__renders[type]++;
    if (type === "plan") window.__plans++;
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

// ── helpers for the crop rows ────────────────────────────────────────────────

// The photos on the fake site, by their number in the album, with their upright sizes.
const PHOTOS = {
  W: { n: 1, size: "1600 × 1071" },
  R: { n: 2, size: "1071 × 1600" },
  T: { n: 3, size: "64 × 1600" },
  P: { n: 4, size: "1071 × 1600" },
  S: { n: 5, size: "1071 × 1071" },
};
const photoPath = (which) => `/edit/index.html?album=test&photo=${PHOTOS[which].n}`;

/// Open a photo in a new document and prove it is that photo's fresh document before the row
/// reads anything: the URL, a fresh render counter and the photo's upright size.
async function openPhoto(which, label) {
  await open(photoPath(which));
  await waitForFirstPreview(label);
  const seen = await read(
    `({ href: location.href, renders: JSON.stringify(window.__renders), size: ${byId("cli-size")}.textContent })`,
  );
  if (seen.href !== `${baseUrl}${photoPath(which)}` || seen.renders !== LOADED || seen.size !== PHOTOS[which].size) {
    throw new Stop(`${label}: not ${which}'s fresh document: ${q(seen)}`);
  }
  const width = await read("document.documentElement.clientWidth");
  if (width !== 1200) throw new Stop(`${label}: layout width ${width}, expected 1200 (a scrollbar takes width)`);
}

const click = (id) => read(`${byId(id)}.click()`);
const clickPreset = (label) =>
  read(`[...document.querySelectorAll("#crop-controls .preset")].find((b) => b.textContent === ${q(label)}).click()`);
const line = () => read(`${byId("crop-size")}.textContent`);
const plans = () => read("window.__plans");

/// The box as the page drew it, in photo pixels: its inline style's percentages of the base
/// image's natural size, rounded. Read from the DOM, never from the page's code.
const readBox = () =>
  read(`(() => {
    const s = ${byId("crop-box")}.style;
    const b = ${byId("crop-base")};
    const f = (v, n) => Math.round((parseFloat(v) / 100) * n);
    return JSON.stringify({ x: f(s.left, b.naturalWidth), y: f(s.top, b.naturalHeight), w: f(s.width, b.naturalWidth), h: f(s.height, b.naturalHeight) });
  })()`);
const box = (x, y, w, h) => JSON.stringify({ x, y, w, h });

/// The base image's shown width over its natural width, and the box's rectangle on screen.
const ratio = () => read(`${byId("crop-base")}.getBoundingClientRect().width / ${byId("crop-base")}.naturalWidth`);
const rect = (id) =>
  read(`(() => { const r = ${byId(id)}.getBoundingClientRect(); return { l: r.left, t: r.top, r: r.right, b: r.bottom, w: r.width, h: r.height }; })()`);

/// Press Crop and wait for the size line.
async function enterCrop(label) {
  await click("crop");
  await waitFor(`!${byId("crop-view")}.hidden && ${byId("crop-size")}.textContent !== ""`, `crop mode on ${label}`);
  await sleep(150);
}

/// Let the plans in flight land: a plan's round trip is under 2 ms.
const quiet = () => sleep(150);

/// A mouse press, moves and release, in CSS pixels on the page.
const mouse = (type, x, y, down) =>
  cdp.send("Input.dispatchMouseEvent", {
    type,
    x,
    y,
    button: type === "mouseMoved" && !down ? "none" : "left",
    buttons: down ? 1 : 0,
    clickCount: 1,
  });
const press = (x, y) => mouse("mousePressed", x, y, true);
const moveTo = (x, y) => mouse("mouseMoved", x, y, true);
const release = (x, y) => mouse("mouseReleased", x, y, false);

/// `n` mouse moves of (`dx`, `dy`) CSS pixels each from (`x`, `y`), with the button down.
async function moves(x, y, n, dx, dy) {
  for (let i = 1; i <= n; i++) await moveTo(x + dx * i, y + dy * i);
  return [x + dx * n, y + dy * n];
}

const touch = (type, points) => cdp.send("Input.dispatchTouchEvent", { type, touchPoints: points });

const KEY_CODES = { ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40, Tab: 9, Enter: 13 };
// CDP's modifier bits.
const ALT = 1;
const CTRL = 2;
const SHIFT = 8;
async function key(k, modifiers = 0) {
  const base = { key: k, code: k, windowsVirtualKeyCode: KEY_CODES[k], modifiers };
  if (k === "Enter") await cdp.send("Input.dispatchKeyEvent", { type: "keyDown", text: "\r", ...base });
  else await cdp.send("Input.dispatchKeyEvent", { type: "rawKeyDown", ...base });
  await cdp.send("Input.dispatchKeyEvent", { type: "keyUp", ...base });
}
const focused = () =>
  read(`(() => { const a = document.activeElement; return a.id || a.dataset.handle || a.textContent.trim(); })()`);

/// Problems as one message, or null.
const problemsOf = (list) => (list.length ? list.join("; ") : null);
function check(list, got, want, label) {
  if (got !== want) list.push(`${label}${got}, expected ${want}`);
}

/// T at 400 px with the watermark on in the bottom-right corner: no size fits (H9's state).
async function blockT(label) {
  await read(
    `(() => { ${byId("wm-on")}.checked = true; ${byId("size")}.value = "400"; ` +
      `for (const id of ["wm-on", "size"]) document.getElementById(id).dispatchEvent(new Event("input", { bubbles: true })); })()`,
  );
  await waitFor(`!${byId("make-blocked")}.hidden && ${byId("busy")}.hidden`, `the blocked message on ${label}`);
}

/// What the blocked state shows: "BLOCKED" or "fits", then the size line.
const fitLine = async () => `${(await read(`${byId("make-blocked")}.hidden`)) ? "fits" : "BLOCKED"} | ${await line()}`;

/// Set the size to `v` and wait for its preview to land (the second preview on a fresh page).
async function sizeTo(v, previews = 2) {
  await read(setControl("size", v));
  await waitFor(
    `window.__renders.preview === ${previews} && ${byId("busy")}.hidden && ${byId("preview")}.src.startsWith("blob:")`,
    `the preview at ${v} px`,
  );
  await sleep(100);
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
    // A classic scrollbar takes width on Linux; the rows' literals assume none.
    await cdp.send("Emulation.setScrollbarsHidden", { hidden: true });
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
    row(
      `H14 a copy that lands inside the debounce is not shown${problem === null ? ` (the make took ${Math.round(took)} ms)` : ""}`,
      problem,
    );

    // ── SPEC-168 CI probe (DO NOT MERGE): H14's scenario PROBE_N times, logging its time split ──
    {
      const VARIANTS = [
        { N: 10, WHICH: "W", SIZE: "400", HOLD: "" },
        { N: 10, WHICH: "T", SIZE: "400", HOLD: "" },
        { N: 5, WHICH: "W", SIZE: "100", HOLD: "", ADDOPT: true },
        { N: 5, WHICH: "W", SIZE: "400", HOLD: "timer" },
      ];
      const FMT = "png", SIZE2 = "800";
      const LOG = `(() => {
        window.__posts = []; window.__reply = null;
        const inner = Worker.prototype.postMessage;
        Worker.prototype.postMessage = function (m, ...rest) {
          if (m && m.type) window.__posts.push({ type: m.type, at: performance.now() });
          if (m && m.type === "make") {
            const id = m.id;
            this.addEventListener("message", (e) => { if (e.data && e.data.id === id) window.__reply = { at: performance.now(), ms: e.data.ms }; });
          }
          return inner.call(this, m, ...rest);
        };
      })()`;
      // (c1) hold the debounced preview's posts (plan, preview) until the make reply has landed.
      const HOLD_POSTS = `(() => {
        const inner = Worker.prototype.postMessage;
        Worker.prototype.postMessage = function (m, ...rest) {
          if (m && (m.type === "plan" || m.type === "preview") && window.__hookAt && !window.__reply) {
            const w = this; const t = setInterval(() => { if (window.__reply) { clearInterval(t); inner.call(w, m, ...rest); } }, 1); return;
          }
          return inner.call(this, m, ...rest);
        };
      })()`;
      // (c2) hold the page's 200 ms debounce timer: its callback runs only once the make reply has landed.
      const HOLD_TIMER = `(() => {
        const st = window.setTimeout;
        window.setTimeout = function (fn, ms, ...a) {
          if (ms === 200 && typeof fn === "function" && window.__hookAt && !window.__reply) {
            return st.call(window, function held() { if (window.__reply) fn(...a); else st.call(window, held, 1); }, ms);
          }
          return st.call(window, fn, ms, ...a);
        };
      })()`;
      for (const { N, WHICH, SIZE, HOLD, ADDOPT } of VARIANTS) {
      console.log(`PROBE photo=${WHICH} format=${FMT} size=${SIZE}->${SIZE2} hold=${HOLD || "none"} n=${N}`);
      for (let i = 1; i <= N; i++) {
        await open(photoPath(WHICH));
        await waitForFirstPreview(`probe ${i}`);
        await read(setControl("format", FMT));
        if (ADDOPT) await read(`${byId("size")}.append(new Option("100px", "100"))`);
        await read(setControl("size", SIZE));
        await waitFor(`window.__renders.preview === 2 && ${byId("busy")}.hidden && !${byId("make")}.disabled`, `probe ${i} preview`);
        await read(LOG);
        if (HOLD === "posts") await read(HOLD_POSTS);
        if (HOLD === "timer") await read(HOLD_TIMER);
        await read(WATCH);
        await afterPost("make", 0, setControl("size", SIZE2));
        await read(CLICK_MAKE);
        await settle(`probe ${i} copy`, 1);
        const problem = await dropped('{"load":1,"preview":3,"make":1}');
        const d = await read(`({ hookAt: window.__hookAt, reply: window.__reply, posts: window.__posts, states: window.__states })`);
        const back = d.states.find((x) => x.at > d.hookAt && x.state === "idle+enabled");
        const plan = d.posts.find((x) => x.at > d.hookAt && x.type === "plan");
        const prev = d.posts.find((x) => x.at > d.hookAt && x.type === "preview");
        const r = (x) => (x == null ? "?" : Math.round(x));
        const took = back ? back.at - d.hookAt : null;
        const rt = d.reply ? d.reply.at - d.hookAt : null;
        console.log(
          `PROBE H14 #${i} took=${r(took)} r.ms=${d.reply?.ms ?? "?"} reply@${r(rt)} roundtrip-minus-encode=${r(rt - (d.reply?.ms ?? NaN))} ` +
            `main-after-reply=${r(back && d.reply ? back.at - d.reply.at : null)} debounced-plan@${r(plan ? plan.at - d.hookAt : null)} ` +
            `preview@${r(prev ? prev.at - d.hookAt : null)} order-margin=${r(plan && d.reply ? plan.at - d.reply.at : null)} ` +
            `row=${problem === null ? "dropped-ok" : "RED: " + problem}`,
        );
      }
      }
    }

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

    // ── the crop box ───────────────────────────────────────────────────────────
    // Every row opens its own document and proves it (openPhoto). Boxes are read from the box's
    // inline style, lines from #crop-size, and both are compared with literals worked out by hand.

    const W_RATIO = 0.514990234375; // W's 1600 px shown 823.984375 CSS px wide at 1200 x 900
    const TALL_RATIO = 0.421875; // R, P and T: 1600 px shown 675 CSS px tall (75vh of 900)

    // D1 a mouse drag moves the box by the CSS distance over the ratio, rounded once.
    {
      await openPhoto("W", "D1");
      await sizeTo("800");
      await enterCrop("D1");
      await clickPreset("4:5");
      await quiet();
      const p = [];
      check(p, await ratio(), W_RATIO, "ratio ");
      check(p, await readBox(), box(130, 0, 1339, 1071), "4:5 box ");
      const r = await rect("crop-box");
      const [cx, cy] = [r.l + r.w / 2, r.t + r.h / 2];
      await press(cx, cy);
      await moves(cx, cy, 10, -6, 0);
      await release(cx - 60, cy);
      await quiet();
      // -60 / 0.514990234375 = -116.51, rounded to 117: 130 - 117 = 13.
      check(p, await readBox(), box(13, 0, 1339, 1071), "");
      check(p, await line(), "Crop 1339 × 1071 of 1600 × 1071 · the copy will be 800 × 640", "line ");
      row("D1 a mouse drag moves the box by the distance over the ratio", problemsOf(p));
    }

    // D2 mid-drag, before the pointer is up, the box and the line already show the move, and
    // the move sent one plan and no render.
    {
      await openPhoto("W", "D2");
      await enterCrop("D2");
      await clickPreset("4:5");
      await quiet();
      const r = await rect("crop-box");
      const [cx, cy] = [r.l + r.w / 2, r.t + r.h / 2];
      await press(cx, cy);
      const before = await plans();
      await moveTo(cx - 30, cy);
      await quiet();
      const p = [];
      // -30 / 0.514990234375 = -58.25, rounded to 58: 130 - 58 = 72.
      check(p, await readBox(), box(72, 0, 1339, 1071), "");
      check(p, await line(), "Crop 1339 × 1071 of 1600 × 1071 · the copy will be 1339 × 1071", "line ");
      check(p, (await plans()) - before, 1, "plans for one move ");
      check(p, await renders(), LOADED, "renders ");
      await release(cx - 30, cy);
      row("D2 mid-drag the box and the line show the move", problemsOf(p));
    }

    // D2b a drag renders nothing: not while the pointer is held still, and not after it is up.
    {
      await openPhoto("W", "D2b");
      await sizeTo("800");
      await enterCrop("D2b");
      await clickPreset("4:5");
      await quiet();
      const r = await rect("crop-box");
      const [cx, cy] = [r.l + r.w / 2, r.t + r.h / 2];
      await press(cx, cy);
      await moves(cx, cy, 5, -10, 0);
      await sleep(700);
      const p = [];
      check(p, await renders(), AFTER_BURST, "renders while held ");
      await release(cx - 50, cy);
      await sleep(700);
      check(p, await renders(), AFTER_BURST, "renders after the pointer is up ");
      // -50 / 0.514990234375 = -97.09, rounded to 97: 130 - 97 = 33.
      check(p, await readBox(), box(33, 0, 1339, 1071), "");
      row("D2b a drag renders nothing", problemsOf(p));
    }

    // D3 thirty moves of 1 CSS px are rounded once, from where the pointer went down.
    {
      await openPhoto("W", "D3");
      await enterCrop("D3");
      await clickPreset("4:5");
      await quiet();
      const r = await rect("crop-box");
      const [cx, cy] = [r.l + r.w / 2, r.t + r.h / 2];
      await press(cx, cy);
      await moves(cx, cy, 30, -1, 0);
      await release(cx - 30, cy);
      await quiet();
      // -30 / 0.514990234375 = -58.25, rounded once to 58: 72. Per move it would be 30 x 2 = 60: 70.
      row("D3 thirty 1 px moves are rounded once", expectEqual(await readBox(), box(72, 0, 1339, 1071)));
    }

    // D4 entering renders nothing; Done renders one finished preview, of the crop; a second
    // Done another.
    {
      await openPhoto("W", "D4");
      await sizeTo("800");
      await enterCrop("D4");
      const p = [];
      check(p, await renders(), AFTER_BURST, "renders in crop mode ");
      await clickPreset("4:5");
      await quiet();
      await click("crop-done");
      await waitFor(`window.__renders.preview === 3 && ${byId("busy")}.hidden`, "the preview after Done");
      await sleep(400);
      const shownSize = () => read(`${byId("preview")}.naturalWidth + " × " + ${byId("preview")}.naturalHeight`);
      check(p, await renders(), '{"load":1,"preview":3,"make":0}', "after Done ");
      // 1339 x 1071 at 800 px: 1071 x 800 / 1339 = 639.88, rounded to 640.
      check(p, await shownSize(), "800 × 640", "preview ");
      check(p, await focused(), "crop", "focus after Done ");
      await enterCrop("D4 again");
      await click("crop-done");
      await waitFor(`window.__renders.preview === 4 && ${byId("busy")}.hidden`, "the preview after a second Done");
      await sleep(400);
      check(p, await renders(), '{"load":1,"preview":4,"make":0}', "after a second Done ");
      row("D4 Done renders one finished preview of the crop", problemsOf(p));
    }

    // D5 Done mid-drag ends the drag: a move after it, with the button still down, changes
    // nothing and plans nothing.
    {
      await openPhoto("W", "D5");
      await enterCrop("D5");
      await clickPreset("4:5");
      await quiet();
      const r = await rect("crop-box");
      const [cx, cy] = [r.l + r.w / 2, r.t + r.h / 2];
      await press(cx, cy);
      await moveTo(cx - 30, cy);
      await quiet();
      await click("crop-done");
      await waitFor(`window.__renders.preview === 2 && ${byId("busy")}.hidden`, "the preview after Done");
      await sleep(300);
      const before = await plans();
      await moves(cx - 30, cy, 6, -10, 0);
      await release(cx - 90, cy);
      await sleep(700);
      const p = [];
      check(p, await readBox(), box(72, 0, 1339, 1071), "");
      check(p, (await plans()) - before, 0, "plans after Done ");
      check(p, await renders(), AFTER_BURST, "renders ");
      row("D5 a move after Done mid-drag changes nothing", problemsOf(p));
    }

    // D6 the box stops at the photo's edge, and keeps following a pointer that has left it.
    // The press is 14 CSS px inside the leading edge, and the first move takes the pointer
    // past it before the box has moved: only pointer capture delivers that move.
    {
      await openPhoto("W", "D6");
      await enterCrop("D6");
      await clickPreset("4:5");
      await quiet();
      const r = await rect("crop-box");
      const [x0, y0] = [r.r - 14, r.t + r.h / 2];
      await press(x0, y0);
      await moves(x0, y0, 45, 20, 0);
      await release(x0 + 900, y0);
      await quiet();
      // 1600 - 1339 = 261.
      row("D6 the box stops at the edge and follows a pointer that left it", expectEqual(await readBox(), box(261, 0, 1339, 1071)));
    }

    // D7 D1 at a device pixel ratio of 2: both sides of the ratio are CSS px, so the box is the same.
    {
      await cdp.send("Emulation.setDeviceMetricsOverride", { width: 1200, height: 900, deviceScaleFactor: 2, mobile: false });
      await cdp.send("Emulation.setScrollbarsHidden", { hidden: true });
      const p = [];
      try {
        await openPhoto("W", "D7");
        check(p, await read("window.devicePixelRatio"), 2, "devicePixelRatio ");
        await sizeTo("800");
        await enterCrop("D7");
        await clickPreset("4:5");
        await quiet();
        check(p, await ratio(), W_RATIO, "ratio ");
        const r = await rect("crop-box");
        const [cx, cy] = [r.l + r.w / 2, r.t + r.h / 2];
        await press(cx, cy);
        await moves(cx, cy, 10, -6, 0);
        await release(cx - 60, cy);
        await quiet();
        check(p, await readBox(), box(13, 0, 1339, 1071), "");
      } finally {
        await cdp.send("Emulation.setDeviceMetricsOverride", { width: 1200, height: 900, deviceScaleFactor: 1, mobile: false });
        await cdp.send("Emulation.setScrollbarsHidden", { hidden: true });
      }
      row("D7 a drag at a device pixel ratio of 2", problemsOf(p));
    }

    // D8 a lost pointer capture ends the drag: later moves, with the button still down and the
    // pointer over the box, change nothing.
    {
      await openPhoto("W", "D8");
      await enterCrop("D8");
      await clickPreset("4:5");
      await quiet();
      const r = await rect("crop-box");
      const [cx, cy] = [r.l + r.w / 2, r.t + r.h / 2];
      await press(cx, cy);
      await moveTo(cx - 30, cy);
      await quiet();
      const p = [];
      check(p, await read(`${byId("crop-box")}.hasPointerCapture(1)`), true, "captured ");
      await read(`${byId("crop-box")}.releasePointerCapture(1)`);
      await moves(cx - 30, cy, 6, -10, 0);
      await release(cx - 90, cy);
      await quiet();
      check(p, await readBox(), box(72, 0, 1339, 1071), "");
      check(p, await renders(), LOADED, "renders ");
      row("D8 a lost pointer capture ends the drag", problemsOf(p));
    }

    // D9 Reset then Done: no crop, and the finished preview is the whole photo.
    {
      await openPhoto("W", "D9");
      await sizeTo("800");
      await enterCrop("D9");
      await clickPreset("4:5");
      await quiet();
      await click("crop-reset");
      await quiet();
      const p = [];
      // 1071 x 800 / 1600 = 535.5, rounded to 536.
      check(p, await line(), "The whole photo, 1600 × 1071 · the copy will be 800 × 536", "line ");
      await click("crop-done");
      await waitFor(`window.__renders.preview === 3 && ${byId("busy")}.hidden`, "the preview after Done");
      await sleep(400);
      check(p, await read(`${byId("preview")}.naturalWidth + " × " + ${byId("preview")}.naturalHeight`), "800 × 536", "preview ");
      row("D9 Reset then Done previews the whole photo", problemsOf(p));
    }

    // The pointer events the box receives, as type:pointerType, recorded by the check.
    const RECORD_POINTERS = `(() => {
      window.__pointers = [];
      for (const t of ["pointerdown", "pointermove", "pointerup", "pointercancel"]) {
        ${byId("crop-box")}.addEventListener(t, (e) => window.__pointers.push(e.type + ":" + e.pointerType), true);
      }
    })()`;
    const pointerKinds = async () => [...new Set(await read("window.__pointers"))].sort().join(" ");

    // T1 a touch drag moves the box as a mouse drag does.
    {
      await openPhoto("W", "T1");
      await enterCrop("T1");
      await clickPreset("1:1");
      await quiet();
      await read(RECORD_POINTERS);
      const r = await rect("crop-box");
      const [cx, cy] = [r.l + r.w / 2, r.t + r.h / 2];
      await touch("touchStart", [{ x: cx, y: cy, id: 1 }]);
      for (let i = 1; i <= 10; i++) await touch("touchMove", [{ x: cx - 5 * i, y: cy, id: 1 }]);
      await touch("touchEnd", []);
      await quiet();
      const p = [];
      // 1:1 on W is 1071 x 1071 at x = (1600 - 1071) / 2 = 264.5, floored. -50 / 0.514990234375
      // = -97.09, rounded to 97: 264 - 97 = 167.
      check(p, await readBox(), box(167, 0, 1071, 1071), "");
      check(p, await line(), "Crop 1071 × 1071 of 1600 × 1071 · the copy will be 1071 × 1071", "line ");
      check(p, await pointerKinds(), "pointerdown:touch pointermove:touch pointerup:touch", "events ");
      row("T1 a touch drag moves the box", problemsOf(p));
    }

    // T2 a cancelled touch keeps the box where the last move put it, and renders nothing.
    {
      await openPhoto("W", "T2");
      await enterCrop("T2");
      await clickPreset("1:1");
      await quiet();
      await read(RECORD_POINTERS);
      const r = await rect("crop-box");
      const [cx, cy] = [r.l + r.w / 2, r.t + r.h / 2];
      await touch("touchStart", [{ x: cx, y: cy, id: 1 }]);
      for (let i = 1; i <= 4; i++) await touch("touchMove", [{ x: cx - 5 * i, y: cy, id: 1 }]);
      await touch("touchCancel", []);
      await sleep(700);
      const p = [];
      // -20 / 0.514990234375 = -38.84, rounded to 39: 264 - 39 = 225.
      check(p, await readBox(), box(225, 0, 1071, 1071), "");
      check(p, (await read("window.__pointers")).includes("pointercancel:touch"), true, "pointercancel seen ");
      check(p, await renders(), LOADED, "renders ");
      row("T2 a cancelled touch keeps its last move", problemsOf(p));
    }

    // T3 a second pointer is ignored while one is dragging.
    {
      await openPhoto("W", "T3");
      await enterCrop("T3");
      await clickPreset("1:1");
      await quiet();
      const r = await rect("crop-box");
      const [cx, cy] = [r.l + r.w / 2, r.t + r.h / 2];
      await press(cx, cy);
      const before = await plans();
      await touch("touchStart", [{ x: cx, y: cy + 40, id: 1 }]);
      for (let i = 1; i <= 10; i++) await touch("touchMove", [{ x: cx - 5 * i, y: cy + 40, id: 1 }]);
      await touch("touchEnd", []);
      await quiet();
      const p = [];
      check(p, await readBox(), box(264, 0, 1071, 1071), "");
      check(p, (await plans()) - before, 0, "plans ");
      await release(cx, cy);
      row("T3 a second pointer is ignored", problemsOf(p));
    }

    // T4 the box takes touch from the browser: a vertical touch drag moves the box and does not
    // scroll the page.
    {
      await openPhoto("W", "T4");
      await enterCrop("T4");
      await clickPreset("16:9");
      await quiet();
      await read(RECORD_POINTERS);
      const p = [];
      // 16:9 on W: 1600 x (2 x 1600 x 9 + 16) / 32 floored = 900, at y = (1071 - 900) / 2 = 85.5, floored.
      check(p, await readBox(), box(0, 85, 1600, 900), "16:9 box ");
      const r = await rect("crop-box");
      const [cx, cy] = [r.l + r.w / 2, r.t + r.h / 2];
      await touch("touchStart", [{ x: cx, y: cy, id: 1 }]);
      for (let i = 1; i <= 10; i++) await touch("touchMove", [{ x: cx, y: cy - 5 * i, id: 1 }]);
      await touch("touchEnd", []);
      await quiet();
      // -50 / 0.514990234375 = -97: 85 - 97 stops at 0.
      check(p, await readBox(), box(0, 0, 1600, 900), "");
      check(p, await read("window.scrollY"), 0, "scrollY ");
      check(p, (await read("window.__pointers")).includes("pointercancel:touch"), false, "pointercancel seen ");
      row("T4 a vertical touch drag moves the box, not the page", problemsOf(p));
    }

    // K1-K5: keys on the box and on its bottom-right corner. Each press is read from the box.
    const focusBox = () => read(`${byId("crop-box")}.focus()`);
    const focusCorner = () => read(`document.querySelector('#crop-box [data-handle="se"]').focus()`);

    // K1 an arrow moves the box by 1 photo pixel, each way.
    {
      await openPhoto("W", "K1");
      await enterCrop("K1");
      await clickPreset("4:5");
      await quiet();
      await focusBox();
      const p = [];
      await key("ArrowLeft");
      await quiet();
      check(p, await readBox(), box(129, 0, 1339, 1071), "Left ");
      check(p, await line(), "Crop 1339 × 1071 of 1600 × 1071 · the copy will be 1339 × 1071", "line ");
      await key("ArrowRight");
      await key("ArrowRight");
      await quiet();
      check(p, await readBox(), box(131, 0, 1339, 1071), "Right twice ");
      row("K1 an arrow moves the box 1 pixel", problemsOf(p));
    }

    // K2 Shift and an arrow moves it 10, each way.
    {
      await openPhoto("W", "K2");
      await enterCrop("K2");
      await clickPreset("4:5");
      await quiet();
      await focusBox();
      const p = [];
      await key("ArrowLeft", SHIFT);
      await quiet();
      check(p, await readBox(), box(120, 0, 1339, 1071), "Shift+Left ");
      await key("ArrowRight", SHIFT);
      await key("ArrowRight", SHIFT);
      await quiet();
      check(p, await readBox(), box(140, 0, 1339, 1071), "Shift+Right twice ");
      row("K2 Shift and an arrow moves the box 10 pixels", problemsOf(p));
    }

    // K3 arrows on the focused bottom-right corner resize the box, by 1 and by 10, each way.
    {
      await openPhoto("W", "K3");
      await enterCrop("K3");
      await clickPreset("4:5");
      await quiet();
      await focusCorner();
      const p = [];
      await key("ArrowLeft");
      await key("ArrowUp");
      await quiet();
      check(p, await readBox(), box(130, 0, 1338, 1070), "Left, Up ");
      await key("ArrowLeft", SHIFT);
      await key("ArrowUp", SHIFT);
      await quiet();
      check(p, await readBox(), box(130, 0, 1328, 1060), "Shift+Left, Shift+Up ");
      await key("ArrowRight", SHIFT);
      await key("ArrowDown");
      await quiet();
      check(p, await readBox(), box(130, 0, 1338, 1061), "Shift+Right, Down ");
      check(p, await line(), "Crop 1338 × 1061 of 1600 × 1071 · the copy will be 1338 × 1061", "line ");
      row("K3 arrows on the corner resize the box", problemsOf(p));
    }

    // K4 a key with nothing to move sends no plan and leaves the line.
    {
      await openPhoto("W", "K4");
      await enterCrop("K4");
      await focusBox();
      const before = await plans();
      for (const k of ["ArrowLeft", "ArrowUp", "ArrowRight", "ArrowDown"]) await key(k);
      await focusCorner();
      for (const k of ["ArrowRight", "ArrowDown"]) await key(k, SHIFT);
      await quiet();
      const p = [];
      check(p, (await plans()) - before, 0, "plans ");
      check(p, await line(), "The whole photo, 1600 × 1071 · the copy will be 1600 × 1071", "line ");
      check(p, await readBox(), box(0, 0, 1600, 1071), "");
      row("K4 a key with nothing to move plans nothing", problemsOf(p));
    }

    // K5 Alt or Ctrl with an arrow is the browser's: the box does not move, and the key's default
    // is not prevented.
    {
      await openPhoto("W", "K5");
      await enterCrop("K5");
      await clickPreset("4:5");
      await quiet();
      await focusBox();
      await read(`(() => { window.__prevented = []; window.addEventListener("keydown", (e) => window.__prevented.push(e.defaultPrevented)); })()`);
      await key("ArrowLeft", ALT);
      await key("ArrowLeft", CTRL);
      await key("ArrowLeft");
      await quiet();
      const p = [];
      check(p, JSON.stringify(await read("window.__prevented")), "[false,false,true]", "defaultPrevented ");
      check(p, await readBox(), box(129, 0, 1339, 1071), "after Alt+Left, Ctrl+Left, Left ");
      row("K5 Alt or Ctrl with an arrow is left to the browser", problemsOf(p));
    }

    // O1-O4: a preset follows the photo's orientation. Each photo takes a preset written landscape
    // (3:2), Swap, then one written portrait (4:5) and 1:1.
    async function orientationRow(which, name, steps) {
      await openPhoto(which, name);
      await enterCrop(name);
      const p = [];
      check(p, await read(`${byId("crop-base")}.naturalWidth + " × " + ${byId("crop-base")}.naturalHeight`), PHOTOS[which].size, "base ");
      for (const [act, wantBox, wantLine] of steps) {
        if (act === "Swap") await click("crop-swap");
        else await clickPreset(act);
        await quiet();
        check(p, await readBox(), wantBox, `${act}: `);
        check(p, await line(), wantLine, `${act}: line `);
      }
      row(name, problemsOf(p));
    }
    // A portrait 1071 x 1600: 3:2 follows to 2:3, (2 x 1600 x 2 + 3) / 6 floored = 1067 wide at
    // x 2; Swap is 3:2 as shown, 1071 x 714 at y (1600 - 714) / 2 = 443; 4:5 is 1071 x 1339 at
    // y 130; 1:1 is 1071 x 1071 at y 264.
    const portrait = (of) => [
      ["3:2", box(2, 0, 1067, 1600), `Crop 2:3, 1067 × 1600 of ${of} · the copy will be 1067 × 1600`],
      ["Swap", box(0, 443, 1071, 714), `Crop 3:2, 1071 × 714 of ${of} · the copy will be 1071 × 714`],
      ["4:5", box(0, 130, 1071, 1339), `Crop 4:5, 1071 × 1339 of ${of} · the copy will be 1071 × 1339`],
      ["1:1", box(0, 264, 1071, 1071), `Crop 1:1, 1071 × 1071 of ${of} · the copy will be 1071 × 1071`],
    ];
    await orientationRow("R", "O1 presets follow R's upright orientation", portrait("1071 × 1600"));
    await orientationRow("P", "O2 presets follow P's orientation", portrait("1071 × 1600"));
    // A square 1071: a preset keeps the order it is written in. 3:2 is 1071 x 714 at y 178, Swap
    // 714 x 1071 at x 178, 4:5 is (2 x 1071 x 4 + 5) / 10 floored = 857 x 1071 at x 107.
    await orientationRow("S", "O3 presets on the square S keep their written order", [
      ["3:2", box(0, 178, 1071, 714), "Crop 3:2, 1071 × 714 of 1071 × 1071 · the copy will be 1071 × 714"],
      ["Swap", box(178, 0, 714, 1071), "Crop 2:3, 714 × 1071 of 1071 × 1071 · the copy will be 714 × 1071"],
      ["4:5", box(107, 0, 857, 1071), "Crop 4:5, 857 × 1071 of 1071 × 1071 · the copy will be 857 × 1071"],
      ["1:1", box(0, 0, 1071, 1071), "Crop 1:1, 1071 × 1071 of 1071 × 1071 · the copy will be 1071 × 1071"],
    ]);
    // Landscape W 1600 x 1071: 3:2 is 1600 x 1067 at y 2; Swap is 2:3, 714 x 1071 at x 443; 4:5
    // follows to 5:4, 1339 x 1071 at x 130.
    await orientationRow("W", "O4 presets follow W's orientation", [
      ["3:2", box(0, 2, 1600, 1067), "Crop 3:2, 1600 × 1067 of 1600 × 1071 · the copy will be 1600 × 1067"],
      ["Swap", box(443, 0, 714, 1071), "Crop 2:3, 714 × 1071 of 1600 × 1071 · the copy will be 714 × 1071"],
      ["4:5", box(130, 0, 1339, 1071), "Crop 5:4, 1339 × 1071 of 1600 × 1071 · the copy will be 1339 × 1071"],
      ["1:1", box(264, 0, 1071, 1071), "Crop 1:1, 1071 × 1071 of 1600 × 1071 · the copy will be 1071 × 1071"],
    ]);

    // E1 the corner handle is reachable on the photo's own corner: a press 2 CSS px inside it
    // resizes the box.
    {
      await openPhoto("W", "E1");
      await enterCrop("E1");
      const r = await rect("crop-box");
      const [x0, y0] = [r.r - 2, r.b - 2];
      const p = [];
      check(p, await read(`document.elementFromPoint(${x0}, ${y0})?.dataset?.handle ?? document.elementFromPoint(${x0}, ${y0})?.tagName`), "se", "under the press ");
      await press(x0, y0);
      await moves(x0, y0, 10, -5, -5);
      await release(x0 - 50, y0 - 50);
      await quiet();
      // -50 / 0.514990234375 = -97.09, rounded to 97 each way: 1503 x 974.
      check(p, await readBox(), box(0, 0, 1503, 974), "");
      row("E1 the corner handle works on the photo's corner", problemsOf(p));
    }

    // E2 on the thin T (27 CSS px wide) the handles shrink with the box: its middle still moves it,
    // and its corners still resize it.
    {
      await openPhoto("T", "E2");
      await enterCrop("E2");
      const p = [];
      check(p, await ratio(), TALL_RATIO, "ratio ");
      const handle = (h) =>
        read(`(() => { const r = document.querySelector('#crop-box [data-handle="${h}"]').getBoundingClientRect(); return Math.round(r.width * 100) / 100 + " × " + Math.round(r.height * 100) / 100; })()`);
      // 64 x 0.421875 = 27 CSS px wide, 675 tall: a corner is min(24, 33% of 27 = 8.91) wide and
      // 24 tall; a side handle is min(12, 17% of 27 = 4.59) wide, which Chrome lays out in 1/64 px
      // as 4.578125; it runs from 24 below the top to 24 above the bottom, 675 - 48 = 627.
      check(p, await handle("nw"), "8.91 × 24", "corner ");
      check(p, await handle("w"), "4.58 × 627", "west side ");
      const r = await rect("crop-box");
      check(p, await read(`document.elementFromPoint(${r.l + r.w / 2}, ${r.t + r.h / 2}).id`), "crop-box", "under the middle ");
      await press(r.l + 4, r.t + 4);
      await moves(r.l + 4, r.t + 4, 10, 0, 10);
      await release(r.l + 4, r.t + 104);
      await quiet();
      // 100 / 0.421875 = 237.04, rounded to 237: the top edge moves down 237.
      check(p, await readBox(), box(0, 237, 64, 1363), "nw corner ");
      const m = await rect("crop-box");
      const [mx, my] = [m.l + m.w / 2, m.t + m.h / 2];
      await press(mx, my);
      await moves(mx, my, 5, 0, -10);
      await release(mx, my - 50);
      await quiet();
      // -50 / 0.421875 = -118.52, rounded to 119: 237 - 119 = 118.
      check(p, await readBox(), box(0, 118, 64, 1363), "move ");
      const s = await rect("crop-box");
      await press(s.r - 3, s.b - 4);
      await moves(s.r - 3, s.b - 4, 5, 0, -10);
      await release(s.r - 3, s.b - 54);
      await quiet();
      // The bottom edge moves up 119: 1363 - 119 = 1244.
      check(p, await readBox(), box(0, 118, 64, 1244), "se corner ");
      check(p, await line(), "Crop 64 × 1244 of 64 × 1600 · the copy will be 64 × 1244", "line ");
      row("E2 on a thin box the middle moves it and the corners resize it", problemsOf(p));
    }

    // NF1 a box where no watermark size fits, during a drag: blocked, then fits, then blocked again;
    // Done then shows the published photo with the reason and renders nothing.
    {
      await openPhoto("T", "NF1");
      await blockT("NF1");
      await enterCrop("NF1");
      const p = [];
      check(p, await fitLine(), "BLOCKED | The whole photo, 64 × 1600 · the copy will be 16 × 400", "on entry: ");
      check(p, await read(`${byId("make")}.disabled && ${byId("wm-capped")}.hidden`), true, "Make disabled, no made-smaller note: ");
      const r = await rect("crop-box");
      const [x0, y0] = [r.l + 4, r.t + 4];
      await press(x0, y0);
      await moves(x0, y0, 10, 0, 10);
      await quiet();
      // 237 down: 64 x 1363 is 400 x 64 / 1363 = 18.78, rounded to 19 wide at 400.
      check(p, await fitLine(), "fits | Crop 64 × 1363 of 64 × 1600 · the copy will be 19 × 400", "step 1: ");
      await moveTo(x0, y0);
      await quiet();
      check(p, await fitLine(), "BLOCKED | Crop 64 × 1600 of 64 × 1600 · the copy will be 16 × 400", "step 2: ");
      await release(x0, y0);
      await click("crop-done");
      await sleep(700);
      const after = await read(
        `({ blocked: !${byId("make-blocked")}.hidden, disabled: ${byId("make")}.disabled, path: new URL(${byId("preview")}.src).pathname })`,
      );
      check(p, JSON.stringify(after), JSON.stringify({ blocked: true, disabled: true, path: PUBLISHED_T }), "after Done ");
      check(p, await renders(), LOADED, "renders ");
      row("NF1 a box where no size fits blocks live, and Done shows the published photo", problemsOf(p));
    }

    // A1 the ARIA state: Crop, the box, the corner, the presets, Swap, the status and the tab order.
    {
      await openPhoto("W", "A1");
      const p = [];
      const pressed = () =>
        read(`[...document.querySelectorAll("#crop-controls .preset")].filter((b) => b.getAttribute("aria-pressed") === "true").map((b) => b.textContent).join(",")`);
      const swapOff = () => read(`${byId("crop-swap")}.disabled`);
      check(p, await read(`${byId("crop")}.getAttribute("aria-pressed")`), "false", "Crop before ");
      await enterCrop("A1");
      check(p, await read(`${byId("crop")}.getAttribute("aria-pressed")`), "true", "Crop in crop mode ");
      check(p, await focused(), "crop-box", "focus on entry ");
      // The preview is out of the layout and the accessibility tree, not just squeezed to no width
      // beside the box: its alt is the caption, which would otherwise be read twice.
      check(p, await read(`getComputedStyle(${byId("preview")}).display`), "none", "the preview's display in crop mode ");
      const attrs = await read(`(() => {
        const b = ${byId("crop-box")};
        const a = (e, n) => e.getAttribute(n);
        const hs = [...b.querySelectorAll(".handle")];
        const se = b.querySelector('[data-handle="se"]');
        return [a(b, "role"), a(b, "aria-roledescription"), a(b, "aria-label"), a(b, "aria-describedby"), a(b, "tabindex"),
          a(se, "tabindex"), a(se, "aria-label"), a(se, "aria-describedby"),
          hs.filter((h) => h !== se && (h.hasAttribute("tabindex") || h.hasAttribute("role"))).length, hs.length,
          a(${byId("crop-base")}, "alt"), a(${byId("crop-status")}, "role"),
          ${byId("crop-help")}.textContent.replace(/\\s+/g, " ").trim()].join(" | ");
      })()`);
      check(
        p,
        attrs,
        "group | crop box | Crop box | crop-help | 0 | 0 | Bottom-right corner | crop-help | 0 | 8 |  | status | " +
          "Arrow keys move the box, Shift for 10 pixels. Arrow keys on its bottom-right corner resize it.",
        "attributes ",
      );
      check(p, `${await pressed()}|${await swapOff()}`, "|true", "no crop: pressed, Swap disabled ");
      await clickPreset("3:2");
      await quiet();
      check(p, `${await pressed()}|${await swapOff()}`, "3:2|false", "3:2: ");
      await focusBox();
      await key("ArrowUp");
      await sleep(450);
      check(p, `${await pressed()}|${await swapOff()}`, "|true", "after a key: ");
      check(p, await readBox(), box(0, 1, 1600, 1067), "after Up ");
      check(p, await read(`${byId("crop-status")}.textContent`), "Crop 1600 × 1067 of 1600 × 1071 · the copy will be 1600 × 1067", "status after the key settles ");
      await clickPreset("1:1");
      await quiet();
      check(p, `${await pressed()}|${await swapOff()}`, "1:1|true", "1:1: ");
      await click("crop-reset");
      await quiet();
      check(p, `${await pressed()}|${await swapOff()}`, "|true", "Reset: ");
      await focusBox();
      const order = [];
      for (let i = 0; i < 8; i++) {
        await key("Tab");
        order.push(await focused());
      }
      check(p, order.join(" "), "se crop 1:1 4:5 3:2 16:9 crop-reset crop-done", "Tab order ");
      await key("Tab");
      check(p, await focused(), "size", "Tab after Done ");
      await click("crop-done");
      check(p, await read(`${byId("crop")}.getAttribute("aria-pressed")`), "false", "Crop after Done ");
      row("A1 the ARIA state of the crop controls", problemsOf(p));
    }

    // A2 #make-blocked (a status region) changes only when the fit does: once for a drag that
    // crosses from blocked to fits.
    {
      await openPhoto("T", "A2");
      await blockT("A2");
      await enterCrop("A2");
      await read(`(() => { window.__blockedChanges = 0; new MutationObserver((rs) => (window.__blockedChanges += rs.length)).observe(${byId("make-blocked")}, { attributes: true, childList: true, subtree: true, characterData: true }); })()`);
      const r = await rect("crop-box");
      const [x0, y0] = [r.l + 4, r.t + 4];
      await press(x0, y0);
      // 15 moves of 10 CSS px: blocked at first, fits from 64 x 1363 (the 10th), and fits for five more.
      const fits = [];
      for (let i = 1; i <= 15; i++) {
        await moveTo(x0, y0 + 10 * i);
        await quiet();
        fits.push((await fitLine()).split(" |")[0] === "fits" ? "F" : "B");
      }
      await release(x0, y0 + 150);
      await quiet();
      const p = [];
      // 150 / 0.421875 = 355.56, rounded to 356: 64 x 1244, 400 x 64 / 1244 = 20.58, so 21 wide.
      check(p, await fitLine(), "fits | Crop 64 × 1244 of 64 × 1600 · the copy will be 21 × 400", "");
      check(p, fits.join(""), "BBBBBBBBBFFFFFF", "fit per move ");
      check(p, await read("window.__blockedChanges"), 1, "changes to #make-blocked over the drag ");
      row("A2 the blocked message changes only when the fit does", problemsOf(p));
    }

    // C1 Crop is disabled while a copy is being made, and comes back after it.
    {
      await openPhoto("W", "C1");
      await read(setControl("format", "avif"));
      await afterPost(
        "make",
        50,
        `window.__c1 = ${byId("crop")}.disabled; ${byId("crop")}.click(); window.__c1view = ${byId("crop-view")}.hidden;`,
      );
      await read(CLICK_MAKE);
      await settle("the AVIF copy to end on W", 1);
      const p = [];
      check(p, await read("window.__c1"), true, "Crop disabled at +50 ms: ");
      check(p, await read("window.__c1view"), true, "crop view hidden after a click at +50 ms: ");
      check(p, await read(`${byId("crop")}.disabled`), false, "Crop disabled after the copy: ");
      check(p, await read(`${byId("result")}.hidden`), false, "result hidden: ");
      row("C1 Crop is disabled while a copy is made", problemsOf(p));
    }

    // C2 a preview scheduled just before Crop does not render in crop mode.
    {
      await openPhoto("W", "C2");
      await read(`(() => { ${setControl("size", "800")}; setTimeout(() => ${byId("crop")}.click(), 20); })()`);
      await sleep(700);
      const p = [];
      check(p, await renders(), LOADED, "renders in crop mode ");
      await click("crop-done");
      await waitFor(`window.__renders.preview === 2 && ${byId("busy")}.hidden`, "the preview after Done");
      row("C2 a preview scheduled before Crop does not render in crop mode", problemsOf(p));
    }

    // C3 Make is disabled in crop mode, and a click on it there makes nothing even if the
    // button lags; after Done it comes back.
    {
      await openPhoto("W", "C3");
      await enterCrop("C3");
      const p = [];
      check(p, await read(`${byId("make")}.disabled`), true, "in crop mode disabled=");
      await read(`(() => { ${byId("make")}.disabled = false; ${byId("make")}.click(); })()`);
      await sleep(1000);
      check(p, await renders(), LOADED, "a click in crop mode: renders ");
      check(p, await read(`${byId("result")}.hidden && ${byId("error")}.hidden && !${byId("crop-view")}.hidden`), true, "a click in crop mode: result hidden, no error, still cropping: ");
      await click("crop-done");
      await sleep(100);
      check(p, await read(`${byId("make")}.disabled`), false, "after Done disabled=");
      row("C3 Make is disabled in crop mode", problemsOf(p));
    }

    // C4 control: Make pressed straight after Done copies the crop on screen, and shows it.
    {
      await openPhoto("W", "C4");
      await read(setControl("format", "png"));
      await enterCrop("C4");
      await clickPreset("4:5");
      await quiet();
      await read(`(() => { ${byId("crop-done")}.click(); ${CLICK_MAKE}; })()`);
      await settle("the PNG copy after Done", 1);
      row("C4 a copy made straight after Done is the crop's", await shown("1339 × 1071 · PNG", '{"load":1,"preview":2,"make":1}'));
    }

    // C5 a form change in crop mode updates the line, with one plan and no render.
    {
      await openPhoto("W", "C5");
      await enterCrop("C5");
      await clickPreset("4:5");
      await quiet();
      const before = await plans();
      await read(setControl("size", "800"));
      await quiet();
      const p = [];
      check(p, await line(), "Crop 5:4, 1339 × 1071 of 1600 × 1071 · the copy will be 800 × 640", "line ");
      check(p, (await plans()) - before, 1, "plans ");
      await sleep(600);
      check(p, await renders(), LOADED, "renders ");
      row("C5 a form change in crop mode updates only the line", problemsOf(p));
    }

    // C6 Enter in a text field submits nothing in crop mode (Make, the form's default button, is
    // disabled); out of crop mode the same Enter makes a copy.
    {
      await openPhoto("W", "C6");
      await read(setControl("format", "png"));
      await sizeTo("400");
      await read(`(() => { window.__submits = 0; ${byId("controls")}.addEventListener("submit", () => window.__submits++, true); })()`);
      await enterCrop("C6");
      await read(`${byId("wm-text")}.focus()`);
      await key("Enter");
      await sleep(700);
      const p = [];
      check(p, `${await read("window.__submits")} ${await renders()}`, `0 ${AFTER_BURST}`, "in crop mode: submits, renders ");
      await click("crop-done");
      await waitFor(`window.__renders.preview === 3 && ${byId("busy")}.hidden && !${byId("make")}.disabled`, "the preview after Done");
      await read(`${byId("wm-text")}.focus()`);
      await key("Enter");
      await settle("the PNG copy from Enter", 1);
      check(p, await read("window.__submits"), 1, "out of crop mode: submits ");
      const o = await readShown();
      check(p, o.result?.startsWith("400 × 268 · PNG") ?? false, true, `out of crop mode: the result ${q(o.result)} starts 400 × 268 · PNG: `);
      row("C6 Enter in a text field submits nothing in crop mode", problemsOf(p));
    }

    // C7 a preview whose plan is in flight when Crop is pressed renders nothing in crop mode.
    {
      await openPhoto("W", "C7");
      // On the preview's own plan: post it, then press Crop in the same task, so its reply lands
      // in crop mode.
      await read(`(() => {
        const inner = Worker.prototype.postMessage;
        Worker.prototype.postMessage = function (m, ...rest) {
          if (!m || m.type !== "plan") return inner.call(this, m, ...rest);
          Worker.prototype.postMessage = inner;
          const out = inner.call(this, m, ...rest);
          ${byId("crop")}.click();
          return out;
        };
      })()`);
      await read(setControl("size", "800"));
      await sleep(1000);
      const p = [];
      check(p, await read(`!${byId("crop-view")}.hidden`), true, "in crop mode: ");
      check(p, await renders(), LOADED, "renders ");
      check(p, await read(`${byId("busy")}.hidden`), true, "busy hidden: ");
      row("C7 a preview in flight at Crop renders nothing", problemsOf(p));
    }

    // H22 and H23: Make's own plan is for a form that changed while it was in flight. T at 400 with
    // the watermark centred fits; bottom right does not. In one tick the position goes to bottom
    // right and Make is clicked; as Make's plan is posted, the form changes again. The plan's block
    // is never drawn, and the stale-copy note shows.
    async function stalePlanRow(name, change, wantRenders, blockAfterMs) {
      await openPhoto("T", name);
      await blockT(name);
      await read(setControl("wm-gravity", "center"));
      await waitFor(`${byId("make-blocked")}.hidden && !${byId("make")}.disabled && ${byId("busy")}.hidden && window.__renders.preview === 2`, `the centred mark on ${name}`);
      await sleep(300);
      await read(`(() => {
        const el = ${byId("make-blocked")};
        window.__blockShown = [];
        new MutationObserver(() => { if (!el.hidden) window.__blockShown.push(Math.round(performance.now() - window.__clickAt)); }).observe(el, { attributes: true });
        const inner = Worker.prototype.postMessage;
        Worker.prototype.postMessage = function (m, ...rest) {
          if (!m || m.type !== "plan") return inner.call(this, m, ...rest);
          Worker.prototype.postMessage = inner;
          const out = inner.call(this, m, ...rest);
          ${change};
          return out;
        };
      })()`);
      await read(`(() => { window.__clickAt = performance.now(); ${setControl("wm-gravity", "southeast")}; ${CLICK_MAKE}; })()`);
      await sleep(1500);
      const p = [];
      const o = await readShown();
      check(p, o.note, `note: ${STALE_COPY}`, "the note is ");
      check(p, await renders(), wantRenders, "renders ");
      const early = (await read("window.__blockShown")).filter((t) => t < blockAfterMs);
      if (early.length) p.push(`the block was shown at +${early.join(", +")} ms`);
      row(name, problemsOf(p));
    }
    await stalePlanRow("H22 a stale plan's block is never shown", setControl("wm-gravity", "center"), '{"load":1,"preview":3,"make":0}', Infinity);
    // A format change schedules no preview: the block the debounced preview draws for bottom right
    // (correct for the form on screen) is at about +200 ms; Make's own plan lands within a few ms.
    await stalePlanRow("H23 a stale plan's block is not drawn after a format change", setControl("format", "png"), '{"load":1,"preview":2,"make":0}', 150);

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
