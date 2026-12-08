#!/usr/bin/env node
// The size gate for the slim wasm build (`--no-default-features --features avif`,
// written to pkg-slim/), which is the bundle the ddphotos edit page loads.
//
// It refuses three things, and prints every one that applies:
//  - a `name` debug section over WASM_NAME_SECTION_MAX: the .wasm did not come
//    through the size-profiled `just wasm-build` recipe;
//  - a brotli size under the slim floor: most likely the AVIF encoder is missing;
//  - a brotli size over the slim ceiling: a real size regression, or the wrong
//    feature set (the full build lands far above it).
// The band and its reasoning live in scripts/lib/wasm-artifact.mjs, beside the full
// build's. Brotli is node's zlib at its defaults, the same measure as the full gate.
//
//   node scripts/wasm-slim-gate.mjs <pkg dir>     check <pkg dir>/crustyimg_bg.wasm
//   node scripts/wasm-slim-gate.mjs --self-test   drive every path on synthetic bytes
//
// Exit 0 on GREEN, 1 on RED, 2 on a usage error.

import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { brotliCompressSync } from "node:zlib";

import {
  WASM_NAME_SECTION_MAX,
  WASM_SLIM_BROTLI_BASELINE,
  WASM_SLIM_BROTLI_MAX,
  WASM_SLIM_BROTLI_MIN,
  nameSectionSize,
} from "./lib/wasm-artifact.mjs";

const self = fileURLToPath(import.meta.url);
const repoRoot = resolve(dirname(self), "..");
const USAGE = "usage: node scripts/wasm-slim-gate.mjs <pkg dir> | --self-test";

const args = process.argv.slice(2);
if (args.length !== 1) {
  console.error(USAGE);
  process.exit(2);
}
if (args[0] === "--self-test") {
  process.exit(selfTest());
}
process.exit(check(args[0]));

// ── the check ─────────────────────────────────────────────────────────────────

function check(pkgArg) {
  const file = join(pkgArg, "crustyimg_bg.wasm");
  const wasmPath = join(resolve(pkgArg), "crustyimg_bg.wasm");
  let wasm;
  try {
    wasm = readFileSync(wasmPath);
  } catch (e) {
    const why = e.code === "ENOENT" ? "no such file (run 'just wasm-build-slim' first)" : `cannot read it (${e.code})`;
    console.error(`slim-gate RED ${file}: ${why}`);
    return 1;
  }

  const name = nameSectionSize(wasm);
  const brotli = brotliCompressSync(wasm).length;
  const base = WASM_SLIM_BROTLI_BASELINE;
  const band = `${WASM_SLIM_BROTLI_MIN}..${WASM_SLIM_BROTLI_MAX}`;

  const why = reasons({ brotli, name });
  if (why.length > 0) {
    console.error(`slim-gate RED ${file}: ${why.join("; ")}`);
    return 1;
  }
  const pct = (((brotli - base) / base) * 100).toFixed(2);
  console.log(`slim-gate GREEN ${file}: ${brotli} B brotli in ${band} (${pct}% from ${base}), name ${name} B`);
  return 0;
}

// The decision itself, apart from the file and the output: every reason the sizes
// are refused, in the order they are printed. An empty array means pass.
function reasons({ brotli, name }) {
  const base = WASM_SLIM_BROTLI_BASELINE;
  const band = `${WASM_SLIM_BROTLI_MIN}..${WASM_SLIM_BROTLI_MAX}`;
  const out = [];
  if (name > WASM_NAME_SECTION_MAX) {
    out.push(`name section ${name} B > ${WASM_NAME_SECTION_MAX} B: not the size-profiled build`);
  }
  if (brotli < WASM_SLIM_BROTLI_MIN) {
    out.push(`${brotli} B brotli is under the slim floor ${WASM_SLIM_BROTLI_MIN} B (${base} B -5%): is avif missing?`);
  }
  if (brotli > WASM_SLIM_BROTLI_MAX) {
    out.push(`${brotli} B brotli is over the slim band (${band}, ${base} B +-5%)`);
  }
  return out;
}

// ── the self-test ─────────────────────────────────────────────────────────────

// A minimal module: the wasm header, an optional `name` custom section of zeros
// (brotli adds about its own size for it, and the fat-name case still lands inside
// the band), then a `filler` custom section of pseudo-random
// bytes, which brotli cannot shrink, so its length sets the brotli size to within a
// few bytes. Targets are literals on purpose: a fixture derived from the gate's own
// constants would move with them and could not catch a wrong constant.
function syntheticWasm({ namePayload = 0, filler }) {
  const leb = (n) => {
    const out = [];
    do {
      let b = n & 0x7f;
      n >>>= 7;
      if (n) b |= 0x80;
      out.push(b);
    } while (n);
    return Buffer.from(out);
  };
  const custom = (sectionName, payload) => {
    const nameBytes = Buffer.from(sectionName, "utf8");
    const body = Buffer.concat([leb(nameBytes.length), nameBytes, payload]);
    return Buffer.concat([Buffer.from([0]), leb(body.length), body]);
  };
  let s = 0x9e3779b9;
  const noise = Buffer.alloc(filler);
  for (let i = 0; i < filler; i++) {
    s ^= s << 13;
    s >>>= 0;
    s ^= s >>> 17;
    s ^= s << 5;
    s >>>= 0;
    noise[i] = s & 0xff;
  }
  const parts = [Buffer.from([0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00])];
  // The `name` section's payload opens with its own name, so payload length is the
  // name's LEB prefix plus "name" plus the zeros; size the zeros to hit namePayload.
  if (namePayload > 0) parts.push(custom("name", Buffer.alloc(namePayload - 5)));
  parts.push(custom("filler", noise));
  return Buffer.concat(parts);
}

function selfTest() {
  // Each case: a fixture (or none), the expected exit code, the strings its output
  // must carry, and the strings it must not.
  const cases = [
    { id: "in-band", wasm: { filler: 836_841 }, code: 0, has: ["slim-gate GREEN", "name 0 B"], not: ["RED"] },
    {
      id: "under-floor",
      wasm: { filler: 700_000 },
      code: 1,
      has: ["slim-gate RED", "under the slim floor"],
      not: ["over the slim band", "name section"],
    },
    {
      id: "over-ceiling",
      wasm: { filler: 1_000_000 },
      code: 1,
      has: ["slim-gate RED", "over the slim band"],
      not: ["under the slim floor", "name section"],
    },
    {
      id: "fat-name",
      wasm: { namePayload: 8_192, filler: 836_841 },
      code: 1,
      has: ["slim-gate RED", "name section 8192 B > 4096 B"],
      not: ["under the slim floor", "over the slim band"],
    },
    {
      id: "fat-name-and-over",
      wasm: { namePayload: 8_192, filler: 1_000_000 },
      code: 1,
      has: ["slim-gate RED", "name section 8192 B > 4096 B", "over the slim band"],
      not: ["under the slim floor"],
    },
    { id: "missing", wasm: null, code: 1, has: ["slim-gate RED", "no such file"], not: ["GREEN"] },
    { id: "usage", argv: [], code: 2, has: ["usage:"], not: ["RED", "GREEN"] },
  ];

  const tmp = mkdtempSync(join(tmpdir(), "wasm-slim-gate-"));
  const failures = [];
  let ok = 0;
  try {
    for (const c of cases) {
      let argv = c.argv;
      if (!argv) {
        const dir = join(tmp, c.id);
        mkdirSync(dir);
        if (c.wasm) writeFileSync(join(dir, "crustyimg_bg.wasm"), syntheticWasm(c.wasm));
        argv = [dir];
      }
      const r = spawnSync(process.execPath, [self, ...argv], { cwd: repoRoot, encoding: "utf8" });
      const out = `${r.stdout}${r.stderr}`.trim();
      const why = [];
      if (r.status !== c.code) why.push(`exit ${r.status}, wanted ${c.code}`);
      for (const h of c.has) if (!out.includes(h)) why.push(`missing "${h}"`);
      for (const n of c.not) if (out.includes(n)) why.push(`unexpected "${n}"`);
      report(c.id, why, out);
    }

    // The band's edges, driven through the decision in-process. Brotli sizes are
    // passed in directly: a fixture cannot land on an exact size, so it could not pin
    // the off-by-one at either edge. The literals are on purpose, as above.
    const edge = (label, input, wantRed) => {
      const got = reasons(input).length > 0;
      const why = got === wantRed ? [] : [`${label}: wanted ${wantRed ? "red" : "green"}`];
      return why;
    };
    const inBand = 836_841;
    const why = [
      ...edge("brotli 794998", { brotli: 794_998, name: 0 }, true),
      ...edge("brotli 794999", { brotli: 794_999, name: 0 }, false),
      ...edge("brotli 878683", { brotli: 878_683, name: 0 }, false),
      ...edge("brotli 878684", { brotli: 878_684, name: 0 }, true),
      ...edge("name 4096", { brotli: inBand, name: 4_096 }, false),
      ...edge("name 4097", { brotli: inBand, name: 4_097 }, true),
    ];
    if (WASM_SLIM_BROTLI_MIN !== 794_999) why.push(`WASM_SLIM_BROTLI_MIN is ${WASM_SLIM_BROTLI_MIN}, wanted 794999`);
    if (WASM_SLIM_BROTLI_MAX !== 878_683) why.push(`WASM_SLIM_BROTLI_MAX is ${WASM_SLIM_BROTLI_MAX}, wanted 878683`);
    if (WASM_NAME_SECTION_MAX !== 4_096) why.push(`WASM_NAME_SECTION_MAX is ${WASM_NAME_SECTION_MAX}, wanted 4096`);
    report("at-edges", why, "");
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }

  const total = cases.length + 1;
  if (failures.length > 0) {
    console.error(`slim-gate self-test: ${ok}/${total} ok, FAILED: ${failures.join(", ")}`);
    return 1;
  }
  console.log(`slim-gate self-test: ${ok}/${total} ok`);
  return 0;

  function report(id, why, out) {
    if (why.length === 0) {
      ok++;
      console.log(`slim-gate self-test: ${id} ok`);
    } else {
      failures.push(id);
      console.error(`slim-gate self-test: ${id} FAILED: ${why.join("; ")}${out ? ` | output: ${out}` : ""}`);
    }
  }
}
