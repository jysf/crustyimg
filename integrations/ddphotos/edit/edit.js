// The edit page for a ddphotos site.
//
// It reads only the files a ddphotos site already publishes:
//   /albums/config.json         site name, copyright owner, encryption flag
//   /albums/albums.json         album list (absent when the whole site is encrypted)
//   /albums/<slug>/index.json   photos, with src.full (1600px WebP) and src.grid
//
// URL: /edit/index.html                          pick an album
//      /edit/index.html?album=<slug>             pick a photo
//      /edit/index.html?album=<slug>&photo=<n>   edit photo n (1-based, like permalinks)

import { cliRecipe, cropBox, cropReducer, pixelRecipe, sizeLine, toCopyDelta } from "./recipe.js";

const $ = (id) => document.getElementById(id);

// ── the engine, in a worker ──────────────────────────────────────────────────

// The worker, and so the multi-megabyte .wasm, starts only when the editor opens.
// The album and photo pickers never need it.
let worker = null;
const pending = new Map();
let nextId = 1;

/// Start the engine. Resolves once it is ready to take requests.
function startEngine() {
  $("engine").textContent = "Loading the engine…";
  worker = new Worker(new URL("./worker.js", import.meta.url), { type: "module" });
  let engineReady;
  const booted = new Promise((resolve, reject) => (engineReady = { resolve, reject }));
  worker.onmessage = ({ data }) => {
    if (data.type === "ready") {
      $("engine").textContent = "Engine ready";
      $("engine-version").textContent = `v${data.version}`;
      engineReady.resolve();
      return;
    }
    if (data.type === "failed") {
      $("engine").textContent = "Engine failed to load";
      engineReady.reject(new Error(`The image engine could not start: ${data.message}`));
      return;
    }
    const p = pending.get(data.id);
    if (!p) return;
    pending.delete(data.id);
    data.ok ? p.resolve(data) : p.reject(new Error(data.message));
  };
  return booted;
}

function ask(type, payload = {}, transfer = []) {
  const id = nextId++;
  return new Promise((resolve, reject) => {
    pending.set(id, { resolve, reject });
    worker.postMessage({ id, type, ...payload }, transfer);
  });
}

// ── reading the site ─────────────────────────────────────────────────────────

async function getJson(path) {
  const res = await fetch(path);
  if (!res.ok) throw new Error(`${path}: ${res.status} ${res.statusText}`);
  return res.json();
}

// Mirrors the site's own URL helper: files are served under /albums/ with ?v= when
// the photo has a version, because regenerated files keep their names.
function albumFileUrl(path, version) {
  const url = `/albums/${path}`;
  return version ? `${url}?v=${encodeURIComponent(version)}` : url;
}

/// Show a message above the page. `from` names what raised it, so the same thing
/// can clear it once it works again (see clearError).
function showError(text, kind = "error", from = "") {
  const el = $("error");
  el.className = kind; // "error", or "note" for information that is not a failure
  el.textContent = text;
  el.dataset.from = from;
  el.hidden = false;
}

/// Hide the message, if `from` raised it.
function clearError(from) {
  const el = $("error");
  if (el.dataset.from === from) el.hidden = true;
}

/// A picker tile. With no `href` it is shown but cannot be opened, and with no
/// `img` it gets an empty placeholder of the same shape.
function tile({ href, img, title, sub }) {
  const li = document.createElement("li");
  const a = document.createElement(href ? "a" : "div");
  if (href) a.href = href;
  else a.className = "tile-off";
  if (img) {
    const i = document.createElement("img");
    i.src = img;
    i.alt = "";
    i.loading = "lazy";
    a.append(i);
  } else {
    const blank = document.createElement("span");
    blank.className = "tile-blank";
    a.append(blank);
  }
  const t = document.createElement("span");
  t.className = "tile-title";
  t.textContent = title;
  a.append(t);
  if (sub) {
    const s = document.createElement("span");
    s.className = "tile-sub";
    s.textContent = sub;
    a.append(s);
  }
  li.append(a);
  return li;
}

async function showAlbums(config) {
  $("heading").textContent = "Pick an album";
  if (config.encrypted && !(await fetch("/albums/albums.json")).ok) {
    showError("This site is password-protected. The edit page cannot open encrypted albums yet.");
    return;
  }
  const albums = await getJson("/albums/albums.json");
  const open = albums.filter((a) => !a.encrypted);
  for (const a of open) {
    // `count` includes videos, which cannot be edited. An album with no stills
    // stays listed, like on the site's home page, but cannot be opened. Older
    // sites may not publish a count; then the album is offered as usual.
    const stills = a.count === undefined ? undefined : a.count - (a.videoCount ?? 0);
    const editable = stills === undefined || stills > 0;
    $("tiles").append(
      tile({
        href: editable ? `?album=${encodeURIComponent(a.slug)}` : null,
        // albums.json cover paths already start with the album folder
        // (index.json paths do not).
        img: a.cover ? albumFileUrl(a.cover, a.coverVersion) : null,
        title: a.title,
        sub: editable ? a.dateSpan : "No photos to edit",
      }),
    );
  }
  if (open.length < albums.length) {
    showError("Password-protected albums are hidden: the edit page cannot open them yet.", "note");
  }
  $("picker").hidden = false;
}

async function loadAlbum(slug, albums) {
  const summary = albums?.find((a) => a.slug === slug);
  if (summary?.encrypted) {
    throw new Error("This album is password-protected. The edit page cannot open it yet.");
  }
  if (albums && !summary) throw new Error(`This site has no album called "${slug}".`);
  return getJson(`/albums/${encodeURIComponent(slug)}/index.json`);
}

function showPhotos(album) {
  $("heading").textContent = `${album.title}: pick a photo`;
  album.photos.forEach((p, i) => {
    if (p.kind === "video") return; // only stills can be edited
    $("tiles").append(
      tile({
        href: `?album=${encodeURIComponent(album.slug)}&photo=${i + 1}`,
        img: albumFileUrl(`${album.slug}/${p.src.grid}`, p.version),
        title: p.description ? stripHtml(p.description) : p.fileName,
      }),
    );
  });
  $("tiles").classList.add("photos");
  if (!$("tiles").children.length) showError("This album has no photos to edit.", "note");
  $("picker").hidden = false;
}

// Captions may contain HTML; show them as plain text.
function stripHtml(html) {
  return new DOMParser().parseFromString(html, "text/html").body.textContent ?? "";
}

// ── the recipe ───────────────────────────────────────────────────────────────

let photo; // { album, entry, index, width, height }
let publishedUrl = ""; // the photo as the site publishes it

/// The edit for the form as it stands, planned by the engine's thread: the watermark's size
/// comes from the engine's own check of what fits.
async function readEdit() {
  const reply = await ask("plan", {
    form: {
      size: $("size").value,
      wmOn: $("wm-on").checked,
      wmText: $("wm-text").value,
      wmGravity: $("wm-gravity").value,
      wmSize: $("wm-size").value,
      wmColor: $("wm-color").value,
      wmOpacity: $("wm-opacity").value,
      format: $("format").value,
    },
    crop: cropState.crop,
  });
  return reply.edit;
}

/// Show what the plan says about the watermark: the note when it was made smaller, or the
/// reason Make is blocked when no size fits.
function showFit(edit) {
  blocked = edit.blocked !== null;
  // A status region: written only when the fit changes, not on every plan in crop mode.
  if ($("make-blocked").hidden === blocked) $("make-blocked").hidden = !blocked;
  syncMake();
  $("wm-capped").hidden = blocked || !edit.watermark?.capped;
}

// Whether the last plan shown found no watermark size that fits.
let blocked = false;
// Whether a copy is being made: from the click until its reply has been handled.
let making = false;

/// Make is enabled only when the plan is not blocked, no copy is being made and the crop box is
/// not open. Crop is disabled while a copy is made. This is the one place that sets either
/// button's `disabled`.
function syncMake() {
  $("make").disabled = blocked || making || cropMode;
  $("crop").disabled = making;
}

// ── the editor ───────────────────────────────────────────────────────────────

let previewUrl = null;
let downloadUrl = null;
let previewTimer = null;
let previewSeq = 0;
// Counts the form's changes, so a copy can tell whether the form is still the one it was made from.
let formGeneration = 0;

function schedulePreview() {
  clearTimeout(previewTimer);
  $("result").hidden = true;
  previewTimer = setTimeout(runPreview, 200);
}

async function runPreview() {
  const seq = ++previewSeq;
  $("busy").hidden = false;
  try {
    const edit = await readEdit();
    if (seq !== previewSeq) return; // a newer edit superseded this one
    showFit(edit);
    if (edit.blocked) {
      // Nothing is rendered: a preview without the watermark is an image the user can save,
      // an unmarked copy the page made. The published photo is already public.
      if (previewUrl) URL.revokeObjectURL(previewUrl);
      previewUrl = null;
      $("preview").src = publishedUrl;
      clearError("preview");
      return;
    }
    const reply = await ask("preview", { recipe: pixelRecipe(edit) });
    if (seq !== previewSeq) return; // a newer edit superseded this one
    if (previewUrl) URL.revokeObjectURL(previewUrl);
    previewUrl = URL.createObjectURL(new Blob([reply.bytes], { type: "image/jpeg" }));
    $("preview").src = previewUrl;
    clearError("preview"); // an earlier preview's failure no longer applies
  } catch (e) {
    if (seq === previewSeq) showError(`Preview failed: ${e.message}`, "error", "preview");
  } finally {
    if (seq === previewSeq) $("busy").hidden = true;
  }
}

const EXT = { jpeg: "jpg", webp: "webp", avif: "avif", png: "png", gif: "gif" };

// The similarity the engine's JPEG search aims for (its default target).
const SIMILARITY_TARGET = 90;

/// Single-quote a string for a POSIX shell.
function shellQuote(s) {
  return `'${s.replace(/'/g, "'\\''")}'`;
}

function kb(n) {
  return n >= 1048576 ? `${(n / 1048576).toFixed(2)} MB` : `${Math.round(n / 1024)} KB`;
}

const STALE_COPY = "The form changed while the copy was being made. Make it again.";

async function makeCopy(event) {
  event.preventDefault();
  // A second submit while a copy is being made does nothing, even if the button lags.
  if (making || cropMode) return;
  making = true;
  syncMake();
  // The form this copy is made from: a change after this point makes the copy stale.
  const generation = formGeneration;
  const button = $("make");
  try {
    let edit;
    try {
      edit = await readEdit();
    } catch (e) {
      showError(`Could not make the copy: ${e.message}`);
      return;
    }
    if (generation !== formGeneration) {
      // The form changed while the plan was in flight: the plan is for a form no longer on
      // screen, so it draws nothing, not even its block.
      showError(STALE_COPY, "note", "make");
      return;
    }
    // The button is disabled while the plan is blocked, but it can lag the form by the preview's
    // debounce. Plan again, and make nothing from a blocked plan.
    showFit(edit);
    if (edit.blocked) return;
    button.textContent = edit.format === "avif" || edit.format === "" ? "Encoding (this can take a few seconds)…" : "Encoding…";
    $("result").hidden = true;
    $("error").hidden = true;
    try {
      const r = await ask("make", { recipe: pixelRecipe(edit), format: edit.format });
      if (generation !== formGeneration) {
        // The form changed while the copy was encoding: it is not the copy of the form on screen.
        showError(STALE_COPY, "note", "make");
        return;
      }
      const stem = photo.entry.fileName.replace(/\.[^.]+$/, "");
      const name = `${stem}-${Math.max(r.width, r.height)}.${EXT[r.format] ?? r.format}`;
      if (downloadUrl) URL.revokeObjectURL(downloadUrl);
      downloadUrl = URL.createObjectURL(new Blob([r.bytes], { type: `image/${r.format}` }));
      const link = $("download");
      link.href = downloadUrl;
      link.download = name;
      link.textContent = `Download ${name}`;

      const parts = [`${r.width} × ${r.height}`, r.format.toUpperCase(), kb(r.bytes.byteLength)];
      if (r.encoderQuality !== undefined) parts.push(`quality ${r.encoderQuality}`);
      if (r.score !== undefined) parts.push(`similarity ${r.score.toFixed(1)} / 100`);
      parts.push(`${(r.ms / 1000).toFixed(1)} s`);
      let summary = parts.join(" · ");
      // The JPEG search aims for SIMILARITY_TARGET and stops at quality 100. Say so
      // when even that could not reach it, rather than imply the target was met.
      if (r.format === "jpeg" && r.score !== undefined && r.score < SIMILARITY_TARGET) {
        summary += `. JPEG could not reach the ${SIMILARITY_TARGET} target on this photo, even at its highest quality.`;
      }
      $("result-summary").textContent = summary;

      const recipe = cliRecipe({ ...edit, format: edit.format || r.format });
      $("recipe").textContent = recipe;
      const src = photo.entry.sourcePath || photo.entry.fileName;
      // Without -o, `apply` writes the image to stdout.
      $("cli").textContent = `crustyimg apply --recipe edit.toml ${shellQuote(src)} -o ${shellQuote(name)}`;
      $("result").hidden = false;
    } catch (e) {
      showError(`Could not make the copy: ${e.message}`);
    }
  } finally {
    making = false;
    syncMake();
    button.textContent = "Make the copy";
  }
}

function fillSizes(longEdge) {
  const sel = $("size");
  sel.replaceChildren();
  const add = (value, label) => sel.append(new Option(label, String(value)));
  add(longEdge, `As published (${longEdge}px)`);
  for (const s of [1200, 1080, 800, 400]) if (s < longEdge) add(s, `${s}px`);
}

async function showEditor(album, index, config) {
  const entry = album.photos[index];
  if (!entry) throw new Error(`This album has no photo ${index + 1}.`);
  if (entry.kind === "video") throw new Error("That item is a video. Only photos can be edited.");

  $("heading").textContent = album.title;
  $("back").href = `/albums/${encodeURIComponent(album.slug)}/${index + 1}`;
  $("back").textContent = "← Back to the photo";
  $("caption").textContent = entry.description ? stripHtml(entry.description) : entry.fileName;
  $("editor").hidden = false;

  const year = new Date().getFullYear();
  $("wm-text").value = config.copyrightOwner ? `© ${year} ${config.copyrightOwner}` : `© ${year}`;

  // Show the published image straight away; the engine replaces it with a preview.
  const url = albumFileUrl(`${album.slug}/${entry.src.full}`, entry.version);
  publishedUrl = url;
  $("preview").src = url;
  $("preview").alt = $("caption").textContent;

  const [bytes] = await Promise.all([
    fetch(url).then((r) => {
      if (!r.ok) throw new Error(`${url}: ${r.status}`);
      return r.arrayBuffer();
    }),
    startEngine(),
  ]);
  // The crop box's base image: the published photo, made before the bytes are transferred to the
  // worker (a transfer empties them). It is reused on every entry and freed with the document.
  $("crop-base").src = URL.createObjectURL(new Blob([bytes]));
  const meta = await ask("load", { bytes }, [bytes]);
  photo = { album, entry, index, width: meta.width, height: meta.height };
  // The web copy's upright size, which the CLI panel names: the size to run the recipe
  // on or above. It is the copy's, so a size or crop change never touches it.
  $("cli-size").textContent = `${photo.width} × ${photo.height}`;
  fillSizes(Math.max(meta.width, meta.height));

  const form = $("controls");
  form.addEventListener("input", (e) => {
    // Every form control fires this, so a copy being made can tell its form has changed.
    formGeneration++;
    if (e.target.id === "wm-opacity") {
      $("wm-opacity-out").textContent = `${Math.round(e.target.value * 100)}%`;
    }
    $("wm-fields").classList.toggle("off", !$("wm-on").checked);
    if (cropMode) planLive();
    else if (e.target.id !== "format") schedulePreview();
    else $("result").hidden = true;
  });
  form.addEventListener("submit", makeCopy);
  listenCrop();
  $("wm-fields").classList.add("off");
  syncMake();
  runPreview();
}

// ── the crop mode ────────────────────────────────────────────────────────────

// The crop and its controls' state (`cropReducer`'s `{ crop, preset, drag }`).
let cropState = cropReducer(null, { type: "reset" });
// Whether the crop box is on screen in place of the preview.
let cropMode = false;
// The pointer that is dragging the box: its id, where it went down, and the shown image's
// width over the photo's, read once at the press. Null when no pointer is down.
let gesture = null;
// Plans for the size line still in flight, and whether the status should repeat the line
// once they have all landed.
let livePlans = 0;
let announcePending = false;
let keyTimer = null;

/// Apply a crop action. A new crop is a change to the form: it bumps the generation, redraws
/// the box and asks for a plan. An action that changes nothing does nothing.
function cropDispatch(action) {
  const next = cropReducer(cropState, action, photo);
  if (next === cropState) return;
  const cropChanged = next.crop !== cropState.crop;
  cropState = next;
  drawCrop();
  if (cropChanged) {
    formGeneration++;
    planLive();
  }
}

/// Draw the box, as fractions of the shown photo, and the buttons' state.
function drawCrop() {
  const { x, y, w, h } = cropBox(cropState.crop, photo);
  const s = $("crop-box").style;
  s.left = `${(x / photo.width) * 100}%`;
  s.top = `${(y / photo.height) * 100}%`;
  s.width = `${(w / photo.width) * 100}%`;
  s.height = `${(h / photo.height) * 100}%`;
  const p = cropState.preset;
  for (const b of document.querySelectorAll("#crop-controls .preset")) {
    const on = p !== null && p[0] === Number(b.dataset.a) && p[1] === Number(b.dataset.b);
    b.setAttribute("aria-pressed", String(on));
  }
  $("crop-swap").disabled = cropReducer(cropState, { type: "swap" }, photo) === cropState;
}

/// Plan the crop on screen, for the size line and the watermark's fit. The one worker replies
/// in order, so the last reply to land is for the latest crop.
async function planLive() {
  const crop = cropState.crop;
  livePlans++;
  try {
    const edit = await readEdit();
    showFit(edit);
    $("crop-size").textContent = sizeLine(edit, photo, crop);
    clearError("crop");
  } catch (e) {
    showError(`Could not plan the crop: ${e.message}`, "error", "crop");
  } finally {
    livePlans--;
    if (livePlans === 0 && announcePending) announce();
  }
}

/// Repeat the size line in the status, once the plans in flight have landed.
function announce() {
  if (livePlans > 0) {
    announcePending = true;
    return;
  }
  announcePending = false;
  $("crop-status").textContent = $("crop-size").textContent;
}

function enterCrop() {
  // A preview scheduled or in flight before Crop would render in crop mode.
  clearTimeout(previewTimer);
  previewSeq++;
  $("busy").hidden = true;
  cropMode = true;
  syncMake();
  $("crop").setAttribute("aria-pressed", "true");
  $("frame").classList.add("cropping");
  $("preview").hidden = true;
  $("result").hidden = true;
  $("crop-view").hidden = false;
  $("crop-controls").hidden = false;
  $("crop-size").hidden = false;
  drawCrop();
  planLive();
  $("crop-box").focus();
}

function leaveCrop() {
  gesture = null;
  clearTimeout(keyTimer);
  cropDispatch({ type: "done" });
  cropMode = false;
  // The crop on screen is the one the next copy is made from.
  formGeneration++;
  syncMake();
  $("crop").setAttribute("aria-pressed", "false");
  $("frame").classList.remove("cropping");
  $("crop-view").hidden = true;
  $("crop-controls").hidden = true;
  $("crop-size").hidden = true;
  $("preview").hidden = false;
  schedulePreview();
  $("crop").focus();
}

/// The shown photo's width over the photo's, for turning a pointer's CSS pixels into photo pixels.
function cropRatio() {
  return $("crop-base").getBoundingClientRect().width / photo.width;
}

function endGesture(e) {
  if (!gesture || e.pointerId !== gesture.id) return;
  gesture = null;
  cropDispatch({ type: "drag-end" });
  announce();
}

// An arrow key moves the box, or resizes it on the focused bottom-right corner, by 1 photo
// pixel, or 10 with Shift. Alt, Ctrl and Meta are left to the browser.
const ARROWS = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };

function listenCrop() {
  const box = $("crop-box");
  $("crop").addEventListener("click", () => (cropMode ? leaveCrop() : enterCrop()));
  $("crop-done").addEventListener("click", leaveCrop);
  $("crop-swap").addEventListener("click", () => {
    cropDispatch({ type: "swap" });
    announce();
  });
  $("crop-reset").addEventListener("click", () => {
    cropDispatch({ type: "reset" });
    announce();
  });
  $("crop-controls").addEventListener("click", (e) => {
    const b = e.target.closest(".preset");
    if (!b) return;
    cropDispatch({ type: "preset", a: Number(b.dataset.a), b: Number(b.dataset.b) });
    announce();
  });
  box.addEventListener("pointerdown", (e) => {
    if (gesture || e.button !== 0) return; // one gesture at a time
    e.preventDefault();
    box.setPointerCapture(e.pointerId);
    gesture = { id: e.pointerId, x0: e.clientX, y0: e.clientY, ratio: cropRatio() };
    cropDispatch({ type: "drag-start", handle: e.target.dataset.handle ?? "move" });
  });
  box.addEventListener("pointermove", (e) => {
    if (!gesture || e.pointerId !== gesture.id) return;
    // From where the pointer went down, so the rounding happens once, not per move.
    const dx = toCopyDelta(e.clientX - gesture.x0, gesture.ratio);
    const dy = toCopyDelta(e.clientY - gesture.y0, gesture.ratio);
    cropDispatch({ type: "drag-move", dx, dy });
  });
  box.addEventListener("pointerup", endGesture);
  box.addEventListener("pointercancel", endGesture);
  box.addEventListener("lostpointercapture", endGesture);
  window.addEventListener("blur", () => {
    if (!gesture) return;
    gesture = null;
    cropDispatch({ type: "drag-end" });
  });
  box.addEventListener("keydown", (e) => {
    const step = ARROWS[e.key];
    if (!step || e.altKey || e.ctrlKey || e.metaKey) return;
    e.preventDefault();
    const n = e.shiftKey ? 10 : 1;
    const type = e.target.dataset.handle === "se" ? "key-resize" : "key-move";
    cropDispatch({ type, dx: step[0] * n, dy: step[1] * n });
    clearTimeout(keyTimer);
    keyTimer = setTimeout(announce, 300);
  });
}

$("copy").addEventListener("click", async () => {
  try {
    await navigator.clipboard.writeText($("recipe").textContent);
    $("copy").textContent = "Copied";
  } catch {
    $("copy").textContent = "Copy failed: select the text instead";
  }
  setTimeout(() => ($("copy").textContent = "Copy recipe"), 2000);
});

// ── start ────────────────────────────────────────────────────────────────────

async function main() {
  const params = new URLSearchParams(location.search);
  const slug = params.get("album");
  const n = Number.parseInt(params.get("photo") ?? "", 10);

  const config = await getJson("/albums/config.json");
  $("site-name").textContent = config.siteName ?? "";
  document.title = `Edit a copy · ${config.siteName ?? "Photos"}`;

  if (!slug) return showAlbums(config);

  const albums = await fetch("/albums/albums.json").then((r) => (r.ok ? r.json() : null));
  const album = await loadAlbum(slug, albums);
  $("back").href = `/albums/${encodeURIComponent(slug)}`;
  $("back").textContent = `← ${album.title}`;

  if (!Number.isInteger(n) || n < 1) return showPhotos(album);
  return showEditor(album, n - 1, config);
}

main().catch((e) => showError(e.message));
