//! The `build` subcommand: declared multi-target builds, the content-addressed
//! cache, the committed lockfile, and the `--watch` rebuild loop (SPEC-063,
//! SPEC-064, SPEC-066, SPEC-067; DEC-057/DEC-058/DEC-059/DEC-060). Split out of
//! `cli/mod.rs` (SPEC-097) — no behavior change.

use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};

use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;
use sha2::{Digest as _, Sha256};

use crate::error::ImageError;
use crate::operation::OperationRegistry;
use crate::recipe::{split_terminal_optimize, Recipe};
use crate::sink::{Overwrite, Sink, SinkError, SinkInput};
use crate::source::{self, OnEmpty};

use super::common::{
    encode_one, load_recipe, resolve_format, resolve_recipe_assets, warn_skipped_steps,
    BATCH_PROGRESS_TEMPLATE,
};
use super::optimize::encode_one_optimize_decided;
use super::{CliError, GlobalArgs};
use crate::pipeline::SkippedStep;

// ── Build command (SPEC-063, DEC-057) ────────────────────────────────────────

/// How a target's output format is chosen (SPEC-111). Computed ONCE per
/// target at prepare time — the name template is target-level config, known
/// before any input is touched — and applied identically to every one of the
/// target's inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OutputFormatPlan {
    /// No terminal `optimize` step, no recognised literal extension in the
    /// name template, and the recipe declares no `format`: [`encode_one`]
    /// preserves each input's own source format (AC-6).
    Preserve,
    /// Either: a recognised literal-extension name template
    /// (`name = "{stem}.png"`) on any target — on a terminal-`optimize`
    /// target the pin wins over the auto-decision, matching
    /// `apply --recipe web -o hero.png` (AC-3), and on a plain target it
    /// matches `apply --name-template '{stem}.png'`; OR (SPEC-127, Call 2)
    /// a recipe — terminal-`optimize` or plain — that declares its own
    /// `format`, which pins exactly the same way. `build` has no `--format`/
    /// `-o` (those are `apply`-only, DEC-098), so a literal template extension
    /// and `recipe.format` are its only two ways to pin; the template wins
    /// when both are present, matching `apply`'s `-o` ext > `recipe.format`
    /// ranking.
    Pinned(::image::ImageFormat),
    /// A terminal `optimize` step + `{ext}` in the name template (including
    /// the default `{stem}.{ext}`) + no recipe `format`: the fast AVIF-aware
    /// decision picks the format per input, matching `apply --recipe web`
    /// (AC-2).
    Decide,
}

/// Decision 1 (SPEC-111): a terminal-`optimize` target's name template is its
/// format pin — the `build` twin of `apply`'s pinned-format rule
/// (`optimize.rs:80-102`), so `build` and `apply` follow ONE rule rather than
/// two (the lesson SPEC-110 paid three cycles for). `{ext}` (including the
/// default `{stem}.{ext}`) means "let the fast decision choose"; any other
/// template names its extension literally and MUST resolve to a real image
/// format — an unresolvable literal extension fails the build at PREPARE
/// time, before any input is touched, rather than silently shipping
/// mismatched bytes under a name nobody asked for.
fn target_format_plan(template: &str) -> Result<OutputFormatPlan, CliError> {
    if let Some(fmt) = crate::sink::template_literal_format(template) {
        return Ok(OutputFormatPlan::Pinned(fmt));
    }
    if template.contains(EXT_SENTINEL) {
        return Ok(OutputFormatPlan::Decide);
    }
    // Neither: report why the literal extension is not an image format, with
    // the sink's own error (unsupported vs missing extension).
    let err = crate::sink::format_from_extension(Path::new(template))
        .err()
        .unwrap_or(crate::sink::SinkError::UnknownFormat);
    Err(err.into())
}

/// The format plan for a plain recipe target (no terminal `optimize` step).
///
/// The same "literal extension" rule as [`target_format_plan`], but lenient:
/// a recognised literal extension in the name pins; otherwise the recipe's own
/// `format`, if any, pins; otherwise each input keeps its source format. A
/// name with no recognised extension (`{stem}`, `{stem}.txt`) is just a name
/// here, as it always has been for plain targets.
fn plain_target_plan(
    template: &str,
    recipe_format: Option<&str>,
) -> Result<OutputFormatPlan, CliError> {
    if let Some(fmt) = crate::sink::template_literal_format(template) {
        return Ok(OutputFormatPlan::Pinned(fmt));
    }
    Ok(match resolve_format(recipe_format)? {
        Some(fmt) => OutputFormatPlan::Pinned(fmt),
        None => OutputFormatPlan::Preserve,
    })
}

/// The cache identity for one target: the canonical recipe hash, folded
/// together with the output-format PLAN when (and only when) the recipe ends
/// in the reserved terminal `optimize` step (SPEC-111), and with the content
/// of every resolved asset a watermark (or future asset-bearing) step names
/// (SPEC-129, DEC-101).
///
/// A recipe with no asset-bearing steps hashes EXACTLY as before this spec —
/// [`absorb_resolved_assets`] contributes zero bytes when there is nothing to
/// resolve, and every byte fed to the hasher ahead of it reproduces the exact
/// sequence [`crate::build::cache::recipe_hash`] (the `Preserve` case) or the
/// pre-SPEC-129 buffer (`Pinned`/`Decide`) hashed — so no prior cache entry or
/// committed lockfile line goes stale from this change alone.
///
/// A terminal-`optimize` target additionally needs the PLAN in the hash: two
/// targets can share byte-identical pixel steps (the same recipe file) but
/// choose the output format differently — one pinned via a literal-extension
/// name template, one auto-decided via `{ext}` — and their pixel steps
/// agreeing says nothing about whether the shipped BYTES will. Without this,
/// one target's cache entry could serve the other's bytes on a hit, which is
/// exactly the silent-staleness failure [`crate::build::cache`] exists to
/// prevent.
///
/// On `Pinned`/`Decide`, the TOML is itself length-prefixed ahead of the plan
/// discriminator that follows it, and [`absorb_resolved_assets`]'s own fields
/// are internally tag+length-prefixed (Call 3) — nothing there can be crafted
/// to bleed into another. **`Preserve` is the one exception, by design**: its
/// TOML is absorbed RAW, with no length prefix, so a watermark-free recipe on
/// that plan reproduces [`crate::build::cache::recipe_hash`]'s digest
/// byte-for-byte (Call 5's guarantee, pinned by
/// `target_recipe_hash_matches_recipe_hash_for_watermarkfree_recipe`). What
/// still stops a crafted recipe from forging an asset-fingerprint section on
/// THAT branch is TOML's own grammar, not this hasher: [`absorb`]'s tag byte
/// is a raw control byte, and no string a `Recipe` can serialize contains one
/// literally — TOML requires a control byte written as an escape sequence,
/// never the raw byte — so no recipe text can produce the exact bytes `absorb`
/// writes.
fn target_recipe_hash(
    recipe: &Recipe,
    plan: OutputFormatPlan,
    registry: &OperationRegistry,
) -> Result<crate::build::cache::Hash, CliError> {
    let toml = recipe.to_toml()?;
    let mut hasher = Sha256::new();

    // Reproduce, byte-for-byte, what each branch hashed before this spec —
    // ONLY appending [`absorb_resolved_assets`]'s output afterward. A recipe
    // with no resolved assets therefore finalizes to the exact same digest as
    // before, on every plan (Call 4/Call 5).
    match plan {
        OutputFormatPlan::Preserve => {
            hasher.update(toml.as_bytes());
        }
        OutputFormatPlan::Pinned(fmt) => {
            let ext = crate::sink::extension_for_format(fmt);
            hasher.update((toml.len() as u64).to_le_bytes());
            hasher.update(toml.as_bytes());
            hasher.update(1u64.to_le_bytes());
            hasher.update(ext.as_bytes());
        }
        OutputFormatPlan::Decide => {
            hasher.update((toml.len() as u64).to_le_bytes());
            hasher.update(toml.as_bytes());
            hasher.update(2u64.to_le_bytes());
        }
    }

    absorb_resolved_assets(&mut hasher, recipe, registry);

    Ok(crate::build::cache::Hash::from_hasher(hasher))
}

/// The one-byte field tag [`absorb_resolved_assets`] uses for all three of its
/// fields (step index, asset-key name, content hash). Scoped to this
/// function's own hasher stream only — it need not (and does not) avoid
/// colliding with [`crate::build::cache::compute_key`]'s tags, which are a
/// separate hash computation entirely.
const TAG_ASSET: u8 = 0;

/// Absorb every step's resolved-asset content into `hasher`, in step order,
/// tagged so no two field values can concatenate into a third (SPEC-129,
/// Call 3).
///
/// Walks `recipe.steps` in the same order `to_toml`/`resolve_recipe_assets`/
/// `build_pipeline` do, and for each step, `registry.asset_keys(&step.op)` in
/// the registry's declared (stable, source) order. For each asset key with
/// resolved bytes present, absorbs three fields — the step index, the key
/// name, and the content's own hash — which together make the composition
/// injective: two steps swapping their assets, and two assets on different
/// steps, both stay distinguishable.
///
/// **A step with NO resolved asset contributes nothing.** So a recipe with no
/// asset-bearing steps absorbs zero bytes here, which is what makes
/// [`target_recipe_hash`] reproduce its pre-SPEC-129 digest exactly (Call 5).
///
/// Reads bytes already attached by `cli::common::resolve_recipe_assets` via
/// [`crate::operation::OperationParams::resolved_bytes`] — never a fresh
/// `std::fs::read` of the asset path. A second read would be a wasted syscall
/// AND a race: a designer editing the overlay between the resolver and this
/// hasher would poison the key with bytes different from the ones the recipe
/// will actually render with (Call 3).
fn absorb_resolved_assets(hasher: &mut Sha256, recipe: &Recipe, registry: &OperationRegistry) {
    use crate::build::cache::{absorb, hash_bytes};

    for (index, step) in recipe.steps.iter().enumerate() {
        for &key in registry.asset_keys(&step.op) {
            if let Some(bytes) = step.params.resolved_bytes(key) {
                #[cfg(test)]
                tests::ASSET_HASH_CALLS.with(|c| c.set(c.get() + 1));
                absorb(hasher, TAG_ASSET, &(index as u32).to_le_bytes());
                absorb(hasher, TAG_ASSET, key.as_bytes());
                absorb(hasher, TAG_ASSET, hash_bytes(bytes).as_bytes());
            }
        }
    }
}

/// A manifest target with everything resolved that could fail before a write:
/// its recipe (parsed, pipeline-probed, terminal-`optimize` stripped when
/// present), its format plan, its inputs (sources resolved), and the
/// canonical hash of its recipe — computed once per target, not once per
/// input, since every input in a target shares it (SPEC-064).
struct PreparedTarget<'a> {
    target: &'a crate::build::Target,
    recipe: Recipe,
    recipe_hash: crate::build::cache::Hash,
    format_plan: OutputFormatPlan,
    inputs: Vec<crate::source::Input>,
    /// Where this target's outputs go: the resolved, absolute `out` folder. Set
    /// only by [`check_destinations`]; every write reads it, and nothing falls
    /// back to the `out` as spelled in the manifest.
    out_dir: PathBuf,
    /// [`out_dir`](Self::out_dir) from the build root, with `/` separators
    /// (empty for the root itself): the folder part of every lock path.
    rel_dir: String,
}

/// How one input's output came to exist, for the build summary (SPEC-064).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Built {
    /// Materialized from a cache entry; no decode, no encode.
    Cached,
    /// Decoded, run through the pipeline, encoded — and stored for next time.
    Rebuilt,
}

/// `"1 target"` / `"2 targets"` — the build summary counts several things and
/// "1 targets" reads like a bug in the tool.
fn plural(n: usize, word: &str) -> String {
    if n == 1 {
        format!("{n} {word}")
    } else {
        format!("{n} {word}s")
    }
}

/// Size-guard, read, and parse the build manifest at `path`.
///
/// Mirrors [`load_recipe`]: the on-disk size is checked before reading, so an
/// oversized manifest is never loaded (DEC-036). A missing file — including the
/// discovered default `crustyimg.build.toml` — is `BuildManifestIo` (exit 3),
/// naming the path; malformed content is a typed `BuildError` (exit 2).
fn load_manifest(path: &str) -> Result<crate::build::BuildManifest, CliError> {
    let io_err = |source: std::io::Error| CliError::BuildManifestIo {
        path: path.to_owned(),
        source,
    };
    let meta = std::fs::metadata(path).map_err(io_err)?;
    if meta.len() > crate::build::BUILD_MANIFEST_MAX_BYTES as u64 {
        return Err(CliError::Build(crate::build::BuildError::TooLarge {
            size: meta.len() as usize,
            max: crate::build::BUILD_MANIFEST_MAX_BYTES,
        }));
    }
    let text = std::fs::read_to_string(path).map_err(io_err)?;
    Ok(crate::build::BuildManifest::from_toml(&text)?)
}

/// Resolve everything a target needs before any output is written: parse its
/// recipe, strip a reserved terminal `optimize` step and resolve the format
/// plan it implies (SPEC-111), probe the resulting pipeline (a bad op fails
/// here, exit 1), and resolve its sources (a missing path / empty glob fails
/// here, exit 3/2).
///
/// Manifest paths are relative to the process working directory (DEC-057).
/// Stdin (`-`) is rejected at manifest validation, so an empty reader suffices.
fn prepare_target<'a>(
    target: &'a crate::build::Target,
    registry: &OperationRegistry,
) -> Result<PreparedTarget<'a>, CliError> {
    let loaded = load_recipe(&target.recipe)?;

    // Every bundled recipe (web/gallery/product) ends with the reserved
    // terminal `optimize` step, which is not a registry op — probing the RAW
    // recipe here is exactly the SPEC-111 bug (`unknown operation
    // 'optimize'`). Strip it first (reusing `run_apply`'s own helper, not a
    // copy) and resolve how this target's format is chosen from its name
    // template (decision 1) — widened by SPEC-127 Call 2 to also let the
    // recipe's own `format` pin, `build`'s only other format rung (no
    // `--format`/`-o` here, DEC-098).
    let (recipe, format_plan) = match split_terminal_optimize(&loaded) {
        Some(pixel_recipe) => {
            // The template's literal extension is build's twin of `apply`'s
            // `-o` pin (DEC-087) and wins when it ALSO pins; only when the
            // template defers (`{ext}`) does `recipe.format` get a say — the
            // terminal-`optimize` carve-out (SPEC-127, Call 2): a recipe that
            // both ends in `optimize` and declares `format` skips the
            // auto-decision, matching what a `--format`/`-o` pin already does
            // on `apply`'s twin path.
            let plan = match target_format_plan(target.template())? {
                OutputFormatPlan::Decide => match resolve_format(pixel_recipe.format.as_deref())? {
                    Some(fmt) => OutputFormatPlan::Pinned(fmt),
                    None => OutputFormatPlan::Decide,
                },
                pinned => pinned,
            };
            (pixel_recipe, plan)
        }
        None => {
            // A plain pixel recipe (no terminal `optimize`): the name's
            // recognised extension pins, else `recipe.format`, else each
            // input's source format is preserved.
            let plan = plain_target_plan(target.template(), loaded.format.as_deref())?;
            (loaded, plan)
        }
    };
    // Resolve every asset the recipe's steps name (watermark's `image`/`font`)
    // BEFORE probing the pipeline — the SAME resolver `run_apply` uses
    // (SPEC-128, Call 1), so `apply` and `build` cannot independently decide
    // an asset is/isn't resolvable. A missing/unreadable asset surfaces here,
    // once per TARGET, before a single input is touched (Call 2).
    let recipe = resolve_recipe_assets(&recipe, registry)?;
    let probe = recipe.build_pipeline(registry)?;
    // A target whose format is pinned (a literal name extension or the
    // recipe's `format`) is checked once, before any input is read. A target
    // that keeps each input's format is checked per input in `encode_one`, and
    // one that auto-decides keeps any alpha a step adds.
    if let OutputFormatPlan::Pinned(fmt) = format_plan {
        if let Some(refused) = probe.unstorable_alpha(fmt) {
            return Err(refused.into());
        }
    }
    let recipe_hash = target_recipe_hash(&recipe, format_plan, registry)?;

    let inputs = source::resolve_all(
        target.source.as_slice(),
        &mut std::io::empty(),
        OnEmpty::Fail,
    )?;

    Ok(PreparedTarget {
        target,
        recipe,
        recipe_hash,
        format_plan,
        inputs,
        out_dir: PathBuf::new(),
        rel_dir: String::new(),
    })
}

/// The `{ext}` stand-in used when computing an output collision key (SPEC-065).
///
/// The real output extension is only knowable after a decode (which is why the
/// cache entry records it — DEC-058), and this check runs at prepare time. So
/// `{ext}` expands to itself: a fixed sentinel that no real extension can equal
/// (an extension never contains braces), and one that stays readable when it
/// reaches the error message. Two inputs whose remaining tokens agree therefore
/// collide **regardless** of output format — over-detection, the safe direction:
/// under-detection would silently miss `a/logo.png` + `b/logo.svg` → `logo.png`.
///
/// SPEC-111 reuses this same constant as the literal TOKEN to search for
/// (`template.contains(EXT_SENTINEL)`) when deciding whether a terminal-
/// `optimize` target's format is pinned or auto-decided (decision 1) — one
/// spelling for both "the value substituted in" and "the token being detected"
/// so the two cannot drift apart.
const EXT_SENTINEL: &str = "{ext}";

/// The build root: the working directory, canonicalized. Manifest paths resolve
/// against it, and every destination is measured from it.
fn build_root() -> Result<PathBuf, CliError> {
    let cwd = std::env::current_dir().map_err(|e| CliError::Image(ImageError::Io(e)))?;
    std::fs::canonicalize(cwd).map_err(|e| CliError::Image(ImageError::Io(e)))
}

/// The one rule for deciding two paths are the same file: compare them
/// lower-cased, on every OS. macOS and Windows merge names that differ only in
/// letter case, so a manifest relying on `a.png` and `A.png` being two files
/// would break there; refusing it everywhere keeps one manifest meaning one
/// thing. No Unicode normalization and no full case folding: that needs tables
/// `std` does not have. Names this misses (`ß`/`SS`, NFC/NFD) are caught for a
/// file that already exists by [`Reads::by_file`], which compares the file
/// itself.
fn fold_case(path: &str) -> String {
    path.to_lowercase()
}

/// Resolve a target's `out` folder to one absolute path, without creating it.
///
/// `.` components are dropped; the longest leading part that exists is
/// canonicalized (links followed, `..` after a link applied the way the kernel
/// applies it, on-disk letter case taken); the rest is appended with `..`
/// applied lexically. The lexical tail is exact: a folder that does not exist
/// yet cannot be a link, and the sink builds exactly that path.
fn resolve_out_dir(root: &Path, out: &str) -> PathBuf {
    let rest: PathBuf = Path::new(out)
        .components()
        .filter(|c| !matches!(c, Component::CurDir))
        .collect();
    let full = root.join(rest);
    let parts: Vec<Component> = full.components().collect();
    for n in (1..=parts.len()).rev() {
        let prefix: PathBuf = parts[..n].iter().collect();
        if let Ok(canonical) = std::fs::canonicalize(&prefix) {
            let mut resolved = canonical;
            for part in &parts[n..] {
                match part {
                    Component::ParentDir => {
                        resolved.pop();
                    }
                    Component::CurDir => {}
                    other => resolved.push(other.as_os_str()),
                }
            }
            return resolved;
        }
    }
    full
}

/// `path` from the build root, with `/` separators; empty for the root itself.
fn root_relative(root: &Path, path: &Path) -> String {
    to_slash(path.strip_prefix(root).unwrap_or(path))
}

/// `dir/name`, or just `name` when `dir` is the root.
fn join_rel(dir: &str, name: &str) -> String {
    if dir.is_empty() {
        name.to_owned()
    } else {
        format!("{dir}/{name}")
    }
}

/// The first leading part of `out`, as the manifest spells it, that is a link.
/// Only used to name the link in a message; falls back to `out` itself.
fn first_link(root: &Path, out: &str) -> String {
    let mut spelled = PathBuf::new();
    for part in Path::new(out).components() {
        if matches!(part, Component::CurDir) {
            continue;
        }
        spelled.push(part.as_os_str());
        let is_link = std::fs::symlink_metadata(root.join(&spelled))
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false);
        if is_link {
            return to_slash(&spelled);
        }
    }
    out.to_owned()
}

/// Every extension the sink can write: the range of
/// [`crate::sink::extension_for_format`]. A name ending in `{ext}` is checked
/// under each of these when the target's format is not pinned.
const OUTPUT_EXTENSIONS: &[&str] = &[
    "png", "jpg", "gif", "bmp", "tiff", "ico", "webp", "pnm", "tga", "dds", "hdr", "exr", "ff",
    "avif", "qoi", "bin",
];

/// The output path one input would be written to, from the build root, with
/// `{ext}` left as [`EXT_SENTINEL`]: the equality key for collision detection.
///
/// `rel_dir` is the target's resolved `out` ([`PreparedTarget::rel_dir`]), so
/// every spelling of one folder (`dist`, `./dist`, `a/../dist`, a link to it)
/// gives one key.
fn output_collision_key(rel_dir: &str, template: &str, input: &crate::source::Input) -> String {
    let file_name =
        crate::sink::expand_template(template, input.stem(), EXT_SENTINEL, input.path());
    join_rel(rel_dir, &file_name)
}

/// Reject a build whose resolved targets would write two inputs to the same
/// output path, compared by [`fold_case`].
///
/// Run **once, globally**, over every prepared target (so a collision between
/// two *different* targets writing the same folder and name is caught too) and
/// before the lockfile is read, the store opens or anything is written, so a
/// rejected build leaves the destination untouched.
fn check_output_injective(prepared: &[PreparedTarget]) -> Result<(), CliError> {
    let mut entries: Vec<(String, String)> =
        Vec::with_capacity(prepared.iter().map(|p| p.inputs.len()).sum());
    // The first claimant's output as spelled, for the message.
    let mut shown: HashMap<String, String> = HashMap::new();
    for p in prepared {
        for input in &p.inputs {
            let label = match input {
                crate::source::Input::Path(path) => path.display().to_string(),
                crate::source::Input::Stdin { stem, .. } => stem.clone(),
            };
            let output = output_collision_key(&p.rel_dir, p.target.template(), input);
            let folded = fold_case(&output);
            shown.entry(folded.clone()).or_insert(output);
            entries.push((folded, label));
        }
    }

    match crate::build::find_output_collision(&entries) {
        Some(c) => Err(CliError::OutputCollision {
            output: shown.remove(&c.output).unwrap_or(c.output),
            first: c.first,
            second: c.second,
        }),
        None => Ok(()),
    }
}

/// The key a read file is looked up by: its canonical absolute path, folded. A
/// file that does not exist yet (the lockfile on a first build) is placed under
/// the root.
fn identity_of(root: &Path, path: &Path) -> String {
    let abs = std::fs::canonicalize(path).unwrap_or_else(|_| root.join(path));
    fold_case(&abs.to_string_lossy())
}

/// Every file this build reads, with the clause that says who reads it. The
/// first reader of a file wins.
struct Reads {
    /// By folded canonical path.
    by_name: HashMap<String, String>,
    /// By device and inode, for the read files that exist (links followed, as
    /// the reads were). Two names for one file (a name `fold_case` does not
    /// merge but the filesystem does, or a hard link) share one entry. Unix
    /// only: on Windows NTFS's case mapping does not merge `ß` and `SS` and
    /// NTFS does not normalize, so the folded name is already the file's
    /// identity there.
    #[cfg(unix)]
    by_file: HashMap<(u64, u64), String>,
}

/// Every file this build reads, by folded canonical path, with the clause that
/// says who reads it. The first reader of a file wins. Order: the manifest, the
/// lockfile, then per target in manifest order its resolved sources, its recipe
/// file and the files its recipe names through an asset key.
fn reads_of(
    root: &Path,
    prepared: &[PreparedTarget],
    registry: &OperationRegistry,
    manifest_path: &Path,
) -> Reads {
    let mut reads = Reads {
        by_name: HashMap::new(),
        #[cfg(unix)]
        by_file: HashMap::new(),
    };
    let mut note = |path: &Path, clause: String| {
        #[cfg(unix)]
        if let Ok(meta) = std::fs::metadata(path) {
            use std::os::unix::fs::MetadataExt;
            reads
                .by_file
                .entry((meta.dev(), meta.ino()))
                .or_insert_with(|| clause.clone());
        }
        reads
            .by_name
            .entry(identity_of(root, path))
            .or_insert(clause);
    };
    note(manifest_path, "which is the build manifest".to_owned());
    note(
        Path::new(crate::build::lock::DEFAULT_LOCK_FILE),
        "which is the build lockfile".to_owned(),
    );
    for (j, p) in prepared.iter().enumerate() {
        for input in &p.inputs {
            if let crate::source::Input::Path(path) = input {
                note(path, format!("which target #{j} reads as a source"));
            }
        }
        if Path::new(&p.target.recipe).is_file() {
            note(
                Path::new(&p.target.recipe),
                format!("which is the recipe of target #{j}"),
            );
        }
        for step in &p.recipe.steps {
            for &key in registry.asset_keys(&step.op) {
                if let Some(asset) = step.params.get_str(key) {
                    note(
                        Path::new(asset),
                        format!("which target #{j}'s recipe reads as its {} {key}", step.op),
                    );
                }
            }
        }
    }
    reads
}

/// The source extensions the source filter accepts when it lists a folder or
/// expands a glob (a copy of the source module's private list, which this file
/// may not widen; `readable_extensions_match_the_source_filter` drives it against
/// the real filter so the two cannot drift apart unnoticed). A planned output
/// with one of these would be read by the next build.
const READABLE_EXTENSIONS: &[&str] = &[
    "jpg", "jpeg", "png", "gif", "bmp", "tif", "tiff", "ico", "webp", "avif", "svg", "nef", "nrw",
    "cr2", "cr3", "arw", "srf", "sr2", "dng", "raf", "rw2", "orf", "pef", "srw", "rwl", "raw",
    "heic", "heif",
];

fn is_readable_name(name: &str) -> bool {
    Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| {
            READABLE_EXTENSIONS
                .iter()
                .any(|r| e.eq_ignore_ascii_case(r))
        })
}

/// A source argument that lists files at build time rather than naming one: a
/// glob or a folder. A file it would list next time includes this build's own
/// outputs.
enum Lister {
    /// A glob. `pattern` is the argument with its literal prefix resolved the
    /// way `out` is (links followed, `.`/`..`/case normalized) and made
    /// root-relative, so it can be matched against a planned output, which is
    /// root-relative too.
    Glob {
        shown: String,
        pattern: glob::Pattern,
    },
    /// A folder, listed non-recursively: the resolved absolute folder.
    Folder { shown: String, dir: PathBuf },
}

impl Lister {
    fn shown(&self) -> &str {
        match self {
            Lister::Glob { shown, .. } | Lister::Folder { shown, .. } => shown,
        }
    }
}

/// The globs and folders among one target's source arguments. A plain file
/// source is not here: it is a read, and a read is checked by name and file.
fn listers_of(root: &Path, target: &crate::build::Target) -> Vec<Lister> {
    let mut found = Vec::new();
    for arg in target.source.as_slice() {
        if crate::source::looks_like_glob(arg) {
            // Split at the first component that holds a metacharacter: the
            // part before it is a folder path, the rest is matched as written.
            let mut literal = PathBuf::new();
            let mut rest: Vec<String> = Vec::new();
            for part in Path::new(arg).components() {
                let text = part.as_os_str().to_string_lossy().into_owned();
                if rest.is_empty() && !crate::source::looks_like_glob(&text) {
                    literal.push(part.as_os_str());
                } else {
                    rest.push(text);
                }
            }
            let dir = resolve_out_dir(root, &literal.to_string_lossy());
            if !dir.starts_with(root) {
                continue; // a pattern outside the tree cannot match an output
            }
            let rooted = root_relative(root, &dir);
            let escaped = glob::Pattern::escape(&rooted);
            let joined = join_rel(&escaped, &rest.join("/"));
            if let Ok(pattern) = glob::Pattern::new(&joined) {
                found.push(Lister::Glob {
                    shown: arg.clone(),
                    pattern,
                });
            }
        } else if Path::new(arg).is_dir() {
            found.push(Lister::Folder {
                shown: arg.clone(),
                dir: resolve_out_dir(root, arg),
            });
        }
    }
    found
}

/// Would `lister` list a file planned at `rel` (root-relative, `/` separators)
/// in the folder `dir`, named `name`, on the next build?
fn lister_reads(lister: &Lister, rel: &str, dir: &Path, name: &str) -> bool {
    if !is_readable_name(name) {
        return false;
    }
    match lister {
        // The options `glob::glob` walks with, except that `*` stops at `/`:
        // the walk matches one path component at a time.
        Lister::Glob { pattern, .. } => pattern.matches_with(
            rel,
            glob::MatchOptions {
                case_sensitive: true,
                require_literal_separator: true,
                require_literal_leading_dot: false,
            },
        ),
        Lister::Folder { dir: folder, .. } => {
            !name.contains('/')
                && fold_case(&folder.to_string_lossy()) == fold_case(&dir.to_string_lossy())
        }
    }
}

/// Resolve every target's `out` once and refuse the build, before anything is
/// written, when a destination is not safe. First failure wins, in this order:
/// an `out` that resolves outside the build tree through a link, two outputs
/// that are one file, then per output (target order, input order) a path under
/// `.crustyimg/` and a file the build reads.
///
/// Fills in each target's `out_dir` and `rel_dir`, which the sink and the lock
/// use from here on.
fn check_destinations(
    prepared: &mut [PreparedTarget],
    registry: &OperationRegistry,
    manifest_path: &Path,
) -> Result<(), CliError> {
    let root = build_root()?;

    for (i, p) in prepared.iter_mut().enumerate() {
        let dir = resolve_out_dir(&root, &p.target.out);
        if !dir.starts_with(&root) {
            return Err(CliError::OutputOutsideTree {
                target: i,
                out: p.target.out.clone(),
                link: first_link(&root, &p.target.out),
            });
        }
        p.rel_dir = root_relative(&root, &dir);
        p.out_dir = dir;
    }

    check_output_injective(prepared)?;

    let reads = reads_of(&root, prepared, registry, manifest_path);
    let listers: Vec<Vec<Lister>> = prepared
        .iter()
        .map(|p| listers_of(&root, p.target))
        .collect();
    for (i, p) in prepared.iter().enumerate() {
        for input in &p.inputs {
            let file_name = crate::sink::expand_template(
                p.target.template(),
                input.stem(),
                EXT_SENTINEL,
                input.path(),
            );
            let planned = join_rel(&p.rel_dir, &file_name);
            let first = Path::new(&planned)
                .components()
                .next()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .unwrap_or_default();
            if fold_case(&first) == ".crustyimg" {
                return Err(CliError::OutputInCacheDir {
                    target: i,
                    output: planned,
                });
            }

            // The extension is only known after a decode, so an `{ext}` name is
            // compared under every extension the sink can write, or just the
            // pinned one.
            let pinned;
            let exts: &[&str] = match p.format_plan {
                OutputFormatPlan::Pinned(fmt) => {
                    pinned = [crate::sink::extension_for_format(fmt)];
                    &pinned
                }
                _ => OUTPUT_EXTENSIONS,
            };
            for ext in exts {
                let name = file_name.replace(EXT_SENTINEL, ext);
                let abs = p.out_dir.join(&name);
                let rel = join_rel(&p.rel_dir, &name);
                let overlap = |what: &str| {
                    let chained =
                        what.ends_with("reads as a source") && !what.contains(&format!("#{i} "));
                    let what = if chained {
                        format!("{what}; one target's output cannot be another target's source")
                    } else {
                        what.to_owned()
                    };
                    CliError::OutputOverlap {
                        target: i,
                        output: rel.clone(),
                        what,
                    }
                };
                if let Some(what) = reads.by_name.get(&fold_case(&abs.to_string_lossy())) {
                    return Err(overlap(what));
                }
                // The same file under a name `fold_case` does not merge (`ß` and
                // `SS`, NFC and NFD on APFS, a hard link): compare the file.
                #[cfg(unix)]
                if let Ok(meta) = std::fs::metadata(&abs) {
                    use std::os::unix::fs::MetadataExt;
                    if let Some(what) = reads.by_file.get(&(meta.dev(), meta.ino())) {
                        return Err(overlap(what));
                    }
                }
                // A glob or folder source that would list this output next time.
                for (j, listed) in listers.iter().enumerate() {
                    for lister in listed {
                        if lister_reads(lister, &rel, &p.out_dir, &name) {
                            let kind = match lister {
                                Lister::Glob { .. } => "pattern",
                                Lister::Folder { .. } => "folder",
                            };
                            let what = format!(
                                "which target #{j}'s source {kind} `{}` would read on the next build",
                                lister.shown()
                            );
                            return Err(if j == i {
                                overlap(&what)
                            } else {
                                overlap(&format!(
                                    "{what}; one target's output cannot be another target's source"
                                ))
                            });
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

/// Write one encoded output into its target's resolved folder.
///
/// Creates the folder, resolves it again, and refuses the write if it is no
/// longer where planning put it (a folder swapped for a link in between). The
/// file name is joined with `safe_join`, which refuses a name that holds a
/// separator (planning joins the name as written, so `src/a.{ext}` is compared
/// as `<out>/src/a.png` and may be refused as an overlap first); a link at the
/// file itself is refused by the sink even with `--yes`.
fn write_planned(
    bytes: &[u8],
    ext: &str,
    input: &crate::source::Input,
    out_dir: &Path,
    template: &str,
    overwrite: Overwrite,
) -> Result<(), CliError> {
    let create_error = |source: std::io::Error| SinkError::OutDirCreate {
        path: out_dir.display().to_string(),
        source,
    };
    std::fs::create_dir_all(out_dir).map_err(create_error)?;
    let now = std::fs::canonicalize(out_dir).map_err(create_error)?;
    if fold_case(&now.to_string_lossy()) != fold_case(&out_dir.to_string_lossy()) {
        return Err(SinkError::Traversal(out_dir.display().to_string()).into());
    }

    let file_name = crate::sink::expand_template(template, input.stem(), ext, input.path());
    let path = crate::sink::safe_join(out_dir, &file_name)?;
    let sink_input = SinkInput {
        stem: input.stem(),
        path: input.path(),
    };
    // `format` is unused by `write_bytes` (the extension is passed explicitly).
    Sink::File { path, format: None }.write_bytes(
        bytes,
        &sink_input,
        ext,
        overwrite,
        &mut std::io::sink(),
    )?;
    Ok(())
}

/// The cache key for one input of a prepared target, plus the input's bytes.
///
/// Returns `Ok(None)` for a stdin input — the manifest rejects `-` sources
/// (DEC-057), so this is unreachable in practice, but a stdin input has no file
/// to hash and simply falls through to an uncached rebuild rather than a panic.
///
/// The file is read here (once) so its content can be hashed *before* any decode
/// — that pre-decode read is exactly what a cache hit exists to make sufficient.
fn cache_key_for(
    prepared: &PreparedTarget,
    input: &crate::source::Input,
    quality: Option<u8>,
) -> Result<Option<crate::build::cache::CacheKey>, CliError> {
    use crate::build::cache;

    let path = match input {
        crate::source::Input::Path(p) => p,
        crate::source::Input::Stdin { .. } => return Ok(None),
    };

    let bytes = std::fs::read(path).map_err(|e| CliError::Image(ImageError::Io(e)))?;
    let input_ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    Ok(Some(cache::compute_key(
        crate::version(),
        &cache::feature_signature(),
        &prepared.recipe_hash,
        quality,
        &input_ext,
        &cache::hash_bytes(&bytes),
    )))
}

/// Render a path with `/` separators, whatever the host uses.
///
/// A lockfile is committed and read on every OS, so the paths inside it must not
/// carry a Windows `\`. Only the *lock's* strings are normalized; the bytes are
/// still written through the sink's own platform-native join.
fn to_slash(path: &Path) -> String {
    path.components()
        .filter(|c| !matches!(c, std::path::Component::CurDir))
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

/// The output path a lock entry names: the target's resolved folder from the
/// build root (`rel_dir`) + the expanded name template, with the **real** output
/// extension (known only after the encode, or from the cache entry on a hit).
///
/// The same composition [`write_planned`] uses, so a lock entry names exactly
/// the file that was written, however `out` was spelled. It is the post-decode
/// twin of `output_collision_key`, which must leave `{ext}` unexpanded because it
/// runs before any decode.
fn lock_output_path(
    rel_dir: &str,
    template: &str,
    input: &crate::source::Input,
    ext: &str,
) -> String {
    let file_name = crate::sink::expand_template(template, input.stem(), ext, input.path());
    join_rel(rel_dir, &file_name)
}

/// The lock entry for one written output.
fn lock_record(
    prepared: &PreparedTarget,
    input: &crate::source::Input,
    key: &crate::build::cache::CacheKey,
    ext: &str,
    bytes: &[u8],
) -> Option<crate::build::lock::LockOutput> {
    // A build's inputs are always `Input::Path` (the manifest rejects `-`,
    // DEC-057), which is also why `cache_key_for` can hand us a key at all.
    let source = match input {
        crate::source::Input::Path(p) => to_slash(p),
        crate::source::Input::Stdin { .. } => return None,
    };
    Some(crate::build::lock::LockOutput {
        path: lock_output_path(&prepared.rel_dir, prepared.target.template(), input, ext),
        source,
        recipe: prepared.target.recipe.clone(),
        key: key.to_hex(),
        hash: crate::build::cache::hash_bytes(bytes).to_hex(),
        bytes: bytes.len() as u64,
    })
}

/// What every input of a build shares: the operation registry, the (optional)
/// cache, and the global flags the per-input worker reads. Built once in
/// `run_build` and borrowed across the rayon fan-out — all `Sync`.
struct BuildCtx<'a> {
    registry: &'a OperationRegistry,
    /// `None` under `--no-cache`: the store is neither read nor written.
    cache: Option<&'a crate::build::cache::Cache>,
    quality: Option<u8>,
    quiet: bool,
}

/// One built output: how it was produced, and what the lockfile records of it.
///
/// `record` is `None` only for a stdin input, which a build manifest cannot
/// declare (DEC-057) — the same unreachable branch `cache_key_for` guards.
struct BuildOutcome {
    built: Built,
    record: Option<crate::build::lock::LockOutput>,
    /// Steps left out of this output because they declined the image (a
    /// watermark it could not take). Always empty on a cache hit: a hit never
    /// runs the pipeline, so it cannot know.
    skipped: Vec<SkippedStep>,
}

/// Build one input: a cache hit materializes the stored bytes, a miss runs the
/// shipped worker and stores the result. Either way it returns the lock record
/// for the bytes it wrote.
///
/// The cache key is computed **unconditionally**, not just when the store is
/// open: every build writes or checks a lockfile, and the key is what the
/// lockfile pins (DEC-058/DEC-059). A `--no-cache` build therefore still reads
/// and hashes each source once — the cost of being lockable.
///
/// Cache failures never fail a build. A `lookup` that errors is treated as a
/// miss (it cannot error by construction, but the executor does not rely on
/// that); a `store` that errors costs the next run a rebuild and is warned about.
fn build_one(
    ctx: &BuildCtx,
    prepared: &PreparedTarget,
    input: &crate::source::Input,
) -> Result<BuildOutcome, CliError> {
    let out_dir = prepared.out_dir.as_path();
    let template = prepared.target.template();
    // A build owns its declared outputs and overwrites them (DEC-057) — which is
    // also what lets a hit restore an output the user deleted.
    let overwrite = Overwrite::Allow;

    // Quality precedence (SPEC-127, Call 2): `-q` (global, if any) > this
    // target's `recipe.quality` — the same ranking `apply` follows. Resolved
    // per target (not once for the whole build) because `quality` lives on
    // each TARGET's own recipe, and different targets can declare different
    // values.
    let quality = ctx.quality.or(prepared.recipe.quality);

    let key = cache_key_for(prepared, input, quality)?;

    if let (Some(cache), Some(key)) = (ctx.cache, key.as_ref()) {
        if let Ok(Some(hit)) = cache.lookup(key) {
            // The entry is self-describing: it carries the extension the output
            // was encoded as, so no decode is needed to write it to the right path.
            write_planned(&hit.bytes, &hit.ext, input, out_dir, template, overwrite)?;
            return Ok(BuildOutcome {
                built: Built::Cached,
                record: lock_record(prepared, input, key, &hit.ext, &hit.bytes),
                skipped: Vec::new(),
            });
        }
    }

    // SPEC-111: the format is either preserved (unchanged, AC-6), pinned by
    // the target's literal-extension template (AC-3), or chosen per input by
    // the same fast decision `apply --recipe web` uses (AC-2) — decided once
    // per target at prepare time (`format_plan`), applied here per input.
    let (ext, bytes, skipped): (String, Vec<u8>, Vec<SkippedStep>) = match prepared.format_plan {
        OutputFormatPlan::Preserve => {
            let (ext, bytes, skipped) =
                encode_one(&prepared.recipe, ctx.registry, input, None, quality)?;
            (ext.to_owned(), bytes, skipped)
        }
        OutputFormatPlan::Pinned(fmt) => {
            let (ext, bytes, skipped) =
                encode_one(&prepared.recipe, ctx.registry, input, Some(fmt), quality)?;
            (ext.to_owned(), bytes, skipped)
        }
        OutputFormatPlan::Decide => {
            let super::optimize::DecidedEncode {
                ext,
                bytes,
                truncated_jpeg,
                animated_input,
                skipped,
            } = encode_one_optimize_decided(&prepared.recipe, ctx.registry, input)?;
            // F1 (SPEC-107, DEC-085): unconditional, not gated on `--quiet` — see
            // `report.rs`'s `run_info` for why. Matches the sibling emit in
            // `optimize.rs`'s `run_optimize_autodecide`, NOT the cache-store
            // warning four lines below, which IS `--quiet`-gated for a
            // different (recoverable-failure) reason.
            if truncated_jpeg || animated_input {
                let label = match input {
                    crate::source::Input::Path(path) => path.display().to_string(),
                    crate::source::Input::Stdin { stem, .. } => stem.clone(),
                };
                if truncated_jpeg {
                    eprintln!("warning: {label}: {}", crate::image::TRUNCATED_JPEG_WARNING);
                }
                // SPEC-119: same reasoning as the truncated-JPEG warning.
                if animated_input {
                    eprintln!("warning: {label}: {}", crate::image::ANIMATED_INPUT_WARNING);
                }
            }
            (ext, bytes, skipped)
        }
    };
    write_planned(&bytes, &ext, input, out_dir, template, overwrite)?;

    if let (Some(cache), Some(key)) = (ctx.cache, key.as_ref()) {
        if let Err(e) = cache.store(key, &ext, &bytes) {
            if !ctx.quiet {
                eprintln!("warning: could not cache output: {e}");
            }
        }
    }

    Ok(BuildOutcome {
        built: Built::Rebuilt,
        record: key
            .as_ref()
            .and_then(|k| lock_record(prepared, input, k, &ext, &bytes)),
        skipped,
    })
}

/// Read and parse the committed lockfile.
///
/// `Ok(None)` when the file does not exist — under `--check` that is drift, not
/// an error, and the caller says so with an actionable message. Every other I/O
/// failure is `LockIo` (exit 3); a malformed/oversize/over-version lockfile is a
/// typed `LockError` (exit 2). Size is checked on disk before the read, so an
/// oversized lockfile is never brought into memory (DEC-036).
fn load_lock(path: &str) -> Result<Option<crate::build::lock::BuildLock>, CliError> {
    use crate::build::lock::{BuildLock, LockError, LOCK_MAX_BYTES};

    let io_err = |source: std::io::Error| CliError::LockIo {
        path: path.to_owned(),
        source,
    };
    let meta = match std::fs::metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(io_err(e)),
    };
    if meta.len() > LOCK_MAX_BYTES as u64 {
        return Err(CliError::Lock(LockError::TooLarge {
            size: meta.len().min(usize::MAX as u64) as usize,
            max: LOCK_MAX_BYTES,
        }));
    }
    let text = std::fs::read_to_string(path).map_err(io_err)?;
    Ok(Some(BuildLock::from_toml(&text)?))
}

/// Write the lockfile atomically: staged beside it and renamed into place, like
/// every file output.
///
/// A reader (a concurrent `--check`, a `git status`) therefore never sees a
/// half-written lockfile, and a failed write keeps the old one.
fn write_lock(path: &str, contents: &str) -> Result<(), CliError> {
    crate::sink::publish_file_io(Path::new(path), contents.as_bytes()).map_err(|source| {
        CliError::LockWrite {
            path: path.to_owned(),
            source,
        }
    })
}

/// The `build` path: run every `[[target]]` in a declared build manifest.
///
/// `run_apply` generalized from one (recipe, inputs, out) to N declared targets.
/// Two phases, deliberately:
///
/// 1. **Prepare every target** — parse each recipe, probe each pipeline, resolve
///    each source set, then check that the resolved targets map sources to outputs
///    **injectively** (SPEC-065). Any failure here aborts the build having written
///    nothing, so target #2's typo can't leave target #1's half-built outputs on disk.
/// 2. **Execute** — for each target, fan its inputs out over rayon into
///    [`build_one`], writing to that target's `out` dir under its name template.
///    The registry is built ONCE and shared (fn ptrs → `Sync`).
///
/// Each input goes through the **content-addressed cache** (SPEC-064): its key
/// is computed from the source bytes + extension, the canonical recipe, the
/// quality, and this binary's version, features and output epoch; a hit materializes the stored
/// output and skips decode→pipeline→encode entirely, a miss runs the worker and
/// stores the result. `--no-cache` bypasses the store in both directions.
///
/// Every build ends at the **lockfile** (SPEC-066): by default it writes
/// `crustyimg.build.lock`, pinning each output's cache key and recording its
/// observed bytes + the env they were observed under. Under
/// `--check`/`--frozen`/`--locked` it instead diffs the build against the
/// committed lockfile and returns [`CliError::CheckFailed`] (exit 7) on drift,
/// without ever writing the lockfile. The committed lockfile is loaded in phase
/// 1, so a malformed one fails before any output is written.
///
/// A build **owns its declared outputs**, so it writes with [`Overwrite::Allow`]
/// and needs no `--yes` (the deliberate difference from `apply`; the sink still
/// blocks name-template escapes, so it only ever writes inside `out`). Per-output
/// decode/encode failures are collected and reported → exit 6 (DEC-015), not a
/// hard abort. `--jobs` bounds the pool and `--quiet` hides progress + summary,
/// exactly as in `run_apply`.
pub(super) fn run_build(file: Option<&str>, global: &GlobalArgs) -> Result<(), CliError> {
    use crate::build::lock::{self, DEFAULT_LOCK_FILE};

    let path = file.unwrap_or(crate::build::DEFAULT_MANIFEST_FILE);
    let manifest = load_manifest(path)?;

    let registry = OperationRegistry::with_builtins();

    // ── Phase 1: prepare all targets (nothing is written yet) ────────────────
    let mut prepared: Vec<PreparedTarget> = Vec::with_capacity(manifest.target.len());
    for (i, target) in manifest.target.iter().enumerate() {
        match prepare_target(target, &registry) {
            Ok(p) => prepared.push(p),
            Err(e) => {
                // Name the offending target; `run()` prints the error itself.
                eprintln!(
                    "error: target #{i} (recipe {}, out {})",
                    target.recipe, target.out
                );
                return Err(e);
            }
        }
    }

    // Every destination is resolved once, here, and refused if it is not safe: two
    // inputs racing one file, an output over a file the build reads, an `out` that
    // leaves the tree through a link. After every target is resolved and before the
    // lockfile is read, the store opens or anything is written, so a refusal costs
    // nothing on disk, `--check` included.
    check_destinations(&mut prepared, &registry, Path::new(path))?;

    // Load the committed lockfile before anything is written, so a malformed one
    // (or, under `--check`, a missing one) costs nothing on disk. `None` here is
    // "no lockfile"; only `--check` cares.
    let committed = if global.check {
        let Some(committed) = load_lock(DEFAULT_LOCK_FILE)? else {
            eprintln!(
                "error: no lockfile \"{DEFAULT_LOCK_FILE}\"; run `crustyimg build` to create one"
            );
            return Err(CliError::CheckFailed);
        };
        Some(committed)
    } else {
        None
    };

    let total: usize = prepared.iter().map(|p| p.inputs.len()).sum();

    // Open the store once, before anything is written. This is the only cache
    // error that can reach the boundary (exit 5); `--no-cache` skips it entirely,
    // so a bypassed build creates no `.crustyimg/` directory at all.
    let cache = if global.no_cache {
        None
    } else {
        Some(crate::build::cache::Cache::open(
            crate::build::cache::DEFAULT_CACHE_DIR,
        )?)
    };

    // ── Phase 2: execute ─────────────────────────────────────────────────────
    let bar = if global.quiet {
        ProgressBar::hidden()
    } else {
        let pb = ProgressBar::new(total as u64);
        let style = ProgressStyle::with_template(BATCH_PROGRESS_TEMPLATE)
            .unwrap_or_else(|_| ProgressStyle::default_bar());
        pb.set_style(style);
        pb
    };

    let ctx = BuildCtx {
        registry: &registry,
        cache: cache.as_ref(),
        quality: global.quality,
        quiet: global.quiet,
    };

    let execute = || {
        let mut outcomes: Vec<Result<BuildOutcome, CliError>> = Vec::with_capacity(total);
        for p in &prepared {
            let results: Vec<Result<BuildOutcome, CliError>> = p
                .inputs
                .par_iter()
                .map(|input| {
                    let r = build_one(&ctx, p, input);
                    let label = match input {
                        crate::source::Input::Path(path) => path.display().to_string(),
                        crate::source::Input::Stdin { stem, .. } => stem.clone(),
                    };
                    match &r {
                        Err(e) => eprintln!("error: {label}: {e}"),
                        Ok(o) => warn_skipped_steps(&label, &o.skipped),
                    }
                    bar.inc(1);
                    r
                })
                .collect();
            outcomes.extend(results);
        }
        outcomes
    };

    let outcomes = if let Some(n) = global.jobs {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(n)
            .build()
            .map_err(|e| CliError::Usage(format!("could not build thread pool: {e}")))?;
        pool.install(execute)
    } else {
        execute()
    };

    bar.finish_and_clear();

    let failed = outcomes.iter().filter(|r| r.is_err()).count();
    let cached = outcomes
        .iter()
        .filter(|r| matches!(r, Ok(o) if o.built == Built::Cached))
        .count();
    let rebuilt = outcomes
        .iter()
        .filter(|r| matches!(r, Ok(o) if o.built == Built::Rebuilt))
        .count();
    // A skipped watermark is not a failure: the output was written and is
    // locked like any other.
    let skipped = outcomes
        .iter()
        .filter(|r| matches!(r, Ok(o) if !o.skipped.is_empty()))
        .count();

    // ── Summary (stderr; stdout stays clean for pipes) ───────────────────────
    if !global.quiet {
        for (i, p) in prepared.iter().enumerate() {
            eprintln!(
                "target #{i}: {} × {} → {}",
                plural(p.inputs.len(), "input"),
                p.target.recipe,
                p.target.out
            );
        }
        // A no-change re-run reads "(N cached, 0 rebuilt)" — the zero-work signal.
        let mut summary = format!(
            "built {}, {} ({cached} cached, {rebuilt} rebuilt)",
            plural(prepared.len(), "target"),
            plural(cached + rebuilt, "output")
        );
        if skipped > 0 {
            summary.push_str(&format!(", watermark skipped on {skipped}"));
        }
        if failed > 0 {
            eprintln!("{summary}, {failed} failed");
        } else {
            eprintln!("{summary}");
        }
    }

    // A partial build has nothing coherent to lock or check: some outputs are
    // missing, so a lock written now would pin a half-built tree and a `--check`
    // would report the failures twice. Exit 6 (DEC-015), lockfile untouched.
    if failed > 0 {
        return Err(CliError::PartialBatch { failed, total });
    }

    // ── Phase 3: the lockfile (SPEC-066, DEC-059) ────────────────────────────
    let records: Vec<crate::build::lock::LockOutput> = outcomes
        .into_iter()
        .filter_map(|o| o.ok().and_then(|o| o.record))
        .collect();

    // The lockfile's second line of defense against a non-injective build. The
    // prepare-phase check (SPEC-065) cannot expand `{ext}` before a decode, so a
    // target naming a *literal* extension (`{stem}.png`) can still collide with
    // one naming `{stem}.{ext}` — undetectably, pre-decode. Here the real
    // extensions are known, so two outputs claiming one path are rejected rather
    // than pinned. The outputs are already written (the collision raced), but the
    // build fails loudly with the same typed error and exit 2, and no lockfile
    // records the ambiguity.
    let entries: Vec<(String, String)> = records
        .iter()
        .map(|r| (fold_case(&r.path), r.source.clone()))
        .collect();
    if let Some(c) = crate::build::find_output_collision(&entries) {
        let output = records
            .iter()
            .find(|r| fold_case(&r.path) == c.output)
            .map_or(c.output, |r| r.path.clone());
        return Err(CliError::OutputCollision {
            output,
            first: c.first,
            second: c.second,
        });
    }

    let current = lock::BuildLock::new(lock::current_env(), records);

    match committed {
        // `--check` / `--frozen` / `--locked`: assert, never write.
        Some(committed) => {
            let d = lock::diff(&committed, &current, global.strict);
            // A tool change moves every key; say so once, before the per-output lines.
            // Only when something drifted: an env difference that moved no key is not news.
            if !d.changes.is_empty() {
                if let Some(note) = lock::tool_change(&committed.env, &current.env) {
                    eprintln!("{note}");
                }
            }
            for change in &d.changes {
                eprintln!("{change}");
            }
            if d.drifted {
                return Err(CliError::CheckFailed);
            }
            if !global.quiet && d.is_clean() {
                eprintln!("lockfile {DEFAULT_LOCK_FILE} is up to date");
            }
        }
        // The default: refresh the lockfile from what this build produced —
        // UNLESS this is a `--watch` cycle. A dev loop is pre-commit iteration, not
        // a commit; silently rewriting the committed `crustyimg.build.lock` in the
        // working tree mid-edit is exactly what a watching author does not want
        // (SPEC-067, DEC-060). `--watch` is incompatible with `--check`, so under
        // watch `committed` is always `None` and this is the only branch reached.
        None if global.watch => {}
        None => write_lock(DEFAULT_LOCK_FILE, &current.to_toml()?)?,
    }

    Ok(())
}

// ── Build --watch (SPEC-067, DEC-060) ────────────────────────────────────────

/// The debounce quiet-window. An editor's save burst (an atomic temp-write, a
/// rename, and metadata touches) fires many events within a few milliseconds;
/// 200 ms coalesces them into one rebuild while staying responsive (DEC-060).
#[cfg(feature = "watch")]
const WATCH_DEBOUNCE: std::time::Duration = std::time::Duration::from_millis(200);

/// `crustyimg build --watch`: an initial build, then a debounced rebuild loop over
/// the shipped [`run_build`] on any change to a source, recipe, or the manifest
/// (SPEC-067). The STAGE-021 cache makes each full re-run incremental (DEC-058), so
/// there is no dependency graph — just a resilient loop.
///
/// This entry handles the two decisions that must hold in *every* build (including
/// the lean `--no-default-features` one, where the watcher is not compiled in): the
/// `--watch` + verify-mode usage error, and the "built without watch support"
/// message. The real loop is [`watch_impl`], behind the `watch` feature.
pub(super) fn run_build_watching(file: Option<&str>, global: &GlobalArgs) -> Result<(), CliError> {
    // A watch loop *refreshes* outputs; `--check`/`--frozen`/`--locked` is a
    // one-shot lockfile assertion. The two are incompatible — reject before any
    // watching begins, and before the lean-build check, so the message is the same
    // on every build (`--frozen`/`--locked` are clap aliases of `--check`, so this
    // one field covers all three). Exit 2 (usage), never a leaked check-mode code.
    if global.check {
        return Err(CliError::Usage(
            "--watch cannot be combined with --check/--frozen/--locked: a watch loop \
             refreshes outputs, while --check is a one-shot lockfile assertion"
                .to_owned(),
        ));
    }

    #[cfg(not(feature = "watch"))]
    {
        let _ = file;
        Err(CliError::Usage(
            "this binary was built --no-default-features, so `--watch` is not compiled \
             in; rebuild with the `watch` feature (e.g. `cargo build --features watch`)"
                .to_owned(),
        ))
    }

    #[cfg(feature = "watch")]
    {
        watch_impl(file, global)
    }
}

/// Create a fresh OS watcher whose events are forwarded (path by path) over `tx`.
///
/// The `tx` is cloned so the caller can re-create the watcher on a manifest change
/// without losing the receiver. A watcher-init failure is a typed [`WatchError`].
#[cfg(feature = "watch")]
fn make_watcher(
    tx: &std::sync::mpsc::Sender<PathBuf>,
) -> Result<notify::RecommendedWatcher, CliError> {
    use crate::build::watch::WatchError;

    let tx = tx.clone();
    let watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
        // A watch error mid-run (e.g. a transient backend hiccup) is dropped rather
        // than crashing the loop; a real edit fires another event. Each event's
        // paths are forwarded for the debounce + exclusion filter to judge.
        if let Ok(event) = res {
            // Reading a watched file (the build opens the manifest, recipes and
            // assets every cycle) is not a change. inotify reports opens and
            // read-closes, which would wake the loop on its own build forever.
            if is_read_only_access(&event.kind) {
                return;
            }
            for p in event.paths {
                let _ = tx.send(p);
            }
        }
    })
    .map_err(|e| CliError::from(WatchError::Watcher(e.to_string())))?;
    Ok(watcher)
}

/// Whether `kind` only reports a file being read (opened, read, or closed after a
/// read), which changes nothing. A write-close still counts as a change.
#[cfg(feature = "watch")]
fn is_read_only_access(kind: &notify::EventKind) -> bool {
    use notify::event::{AccessKind, AccessMode};
    use notify::EventKind;
    matches!(
        kind,
        EventKind::Access(
            AccessKind::Open(_) | AccessKind::Read | AccessKind::Close(AccessMode::Read)
        )
    )
}

/// Register every root in `set` with `watcher`: source roots recursively, the
/// manifest/recipe/asset dirs non-recursively (so the sibling output/cache tree is
/// not recursively watched — see `WatchSet`). A root that cannot be watched (e.g. it
/// does not exist yet) is a warning, not a failure — the others still watch. The
/// roots that failed are returned so the loop can retry them once they exist.
#[cfg(feature = "watch")]
fn register_roots(
    watcher: &mut notify::RecommendedWatcher,
    set: &crate::build::watch::WatchSet,
) -> Vec<PathBuf> {
    use notify::{RecursiveMode, Watcher};
    let mut unwatched = Vec::new();
    for (roots, mode) in [
        (&set.recursive, RecursiveMode::Recursive),
        (&set.shallow, RecursiveMode::NonRecursive),
    ] {
        for root in roots {
            if let Err(e) = watcher.watch(root, mode) {
                eprintln!("warning: cannot watch {}: {e}", root.display());
                unwatched.push(root.clone());
            }
        }
    }
    unwatched
}

/// Every file a target's recipe names through an asset key (a watermark's `image` or
/// `font`), spelled as the recipe wrote it. Reads recipes, never the assets
/// themselves, so a file that does not exist yet is still listed. A recipe that does
/// not load contributes nothing: the build reports that error, and the recipe's own
/// directory is watched anyway, so fixing it brings its assets into the watch set.
#[cfg(feature = "watch")]
fn recipe_asset_paths(
    manifest: &crate::build::BuildManifest,
    registry: &OperationRegistry,
) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for target in &manifest.target {
        let Ok(recipe) = load_recipe(&target.recipe) else {
            continue;
        };
        for step in &recipe.steps {
            for &key in registry.asset_keys(&step.op) {
                if let Some(value) = step.params.get_str(key) {
                    paths.push(PathBuf::from(value));
                }
            }
        }
    }
    paths
}

/// The watch set for `manifest`, including the directories of the files its recipes
/// name. Used at start and after every rebuild so both compute it the same way.
#[cfg(feature = "watch")]
fn watch_set_for(
    manifest: &crate::build::BuildManifest,
    manifest_path: &Path,
    registry: &OperationRegistry,
) -> crate::build::watch::WatchSet {
    let assets = recipe_asset_paths(manifest, registry);
    let mut set = crate::build::watch::watch_roots(manifest, manifest_path, &assets);
    // `watch_roots` only knows each `out` as spelled. The watcher reports real
    // paths, so a link or an `a/../dist` spelling would let the build's own
    // writes wake it: exclude where each `out` really resolves too.
    if let Ok(root) = build_root() {
        for target in &manifest.target {
            let dir = resolve_out_dir(&root, &target.out);
            if !set.excluded.contains(&dir) {
                set.excluded.push(dir);
            }
        }
    }
    set
}

/// Every file the build reads, by folded canonical path: the manifest, each
/// target's resolved sources, recipe files and recipe assets. A change to one
/// always rebuilds, even inside an excluded `out` folder.
///
/// The build refuses an output that is one of these files, so its own writes
/// never match. Errors are ignored: the build reports them, and a source that
/// does not resolve yet is not a read yet.
#[cfg(feature = "watch")]
fn watch_reads(
    manifest: &crate::build::BuildManifest,
    manifest_path: &Path,
    registry: &OperationRegistry,
) -> Vec<String> {
    let Ok(root) = build_root() else {
        return Vec::new();
    };
    let mut reads = vec![identity_of(&root, manifest_path)];
    for target in &manifest.target {
        if let Ok(inputs) = source::resolve_all(
            target.source.as_slice(),
            &mut std::io::empty(),
            OnEmpty::Skip,
        ) {
            for input in inputs {
                if let crate::source::Input::Path(path) = input {
                    reads.push(identity_of(&root, &path));
                }
            }
        }
        reads.push(identity_of(&root, Path::new(&target.recipe)));
    }
    for asset in recipe_asset_paths(manifest, registry) {
        reads.push(identity_of(&root, &asset));
    }
    reads
}

/// Whether a watcher event on `path` is a change to a file the build reads.
#[cfg(feature = "watch")]
fn is_read(path: &Path, reads: &[String]) -> bool {
    match build_root() {
        Ok(root) => reads.contains(&identity_of(&root, path)),
        Err(_) => false,
    }
}

/// The real `--watch` loop (behind the `watch` feature): set up the watcher, run an
/// initial build, then rebuild on each debounced, non-self-triggered change.
#[cfg(feature = "watch")]
fn watch_impl(file: Option<&str>, global: &GlobalArgs) -> Result<(), CliError> {
    use crate::build::watch;

    let path = file.unwrap_or(crate::build::DEFAULT_MANIFEST_FILE);
    let registry = OperationRegistry::with_builtins();

    // A missing/unparseable manifest at start is a HARD exit — there is nothing to
    // derive a watch set from. (A *build* failure with a valid manifest is NOT a
    // hard exit; see the initial build below.)
    let manifest = load_manifest(path)?;
    let mut set = watch_set_for(&manifest, Path::new(path), &registry);
    let mut reads = watch_reads(&manifest, Path::new(path), &registry);

    let (tx, rx) = std::sync::mpsc::channel::<PathBuf>();
    let mut watcher = make_watcher(&tx)?;
    let mut unwatched = register_roots(&mut watcher, &set);

    // Initial build. A build FAILURE (bad recipe, undecodable input) with a valid
    // manifest still enters the loop — print and wait so the user can fix it and
    // watch it recover (the first cycle is not special). `run_build` suppresses the
    // lockfile write because `global.watch` is set.
    if let Err(e) = run_build(file, global) {
        eprintln!("error: {e}");
    }
    if !global.quiet {
        eprintln!("watching for changes (Ctrl-C to stop)…");
    }

    // The debounced rebuild loop. `debounce` returns `None` when the watcher hangs
    // up (its thread died), which ends the loop. Ctrl-C exits via the default SIGINT
    // (exit 130) — no `ctrlc` dependency (DEC-060).
    while let Some(batch) = watch::debounce(&rx, WATCH_DEBOUNCE) {
        // Drop a batch that is entirely the build's OWN writes, so a build never
        // wakes itself (the correctness crux; see `watch::is_excluded`).
        // A change to a file the build reads still counts inside an excluded `out`
        // folder; the build refuses to write one, so its own writes never match.
        if batch
            .iter()
            .all(|p| watch::is_excluded(p, &set.excluded) && !is_read(p, &reads))
        {
            continue;
        }

        if let Err(e) = run_build(file, global) {
            eprintln!("error: {e}");
        }

        // The manifest or a recipe may have changed what is watched (a new target, a
        // recipe now naming another logo), and a directory that was missing may exist
        // now. `run_build` already re-reads everything, so the BUILD is always
        // current; this only refreshes WHICH directories are watched. Re-register
        // only when the set differs or a root that failed can be watched now, so a
        // still-missing root is not re-warned about on every rebuild.
        if let Ok(m) = load_manifest(path) {
            reads = watch_reads(&m, Path::new(path), &registry);
            let next = watch_set_for(&m, Path::new(path), &registry);
            let retry = unwatched.iter().any(|root| root.is_dir());
            if next != set || retry {
                set = next;
                watcher = make_watcher(&tx)?;
                unwatched = register_roots(&mut watcher, &set);
            }
        }
    }

    Ok(())
}

// Two attributes, not `cfg(all(test, ...))`: clippy only treats a plain
// `cfg(test)` module as test code, where unwrap is allowed.
#[cfg(test)]
#[cfg(feature = "watch")]
mod watch_tests {
    use super::*;

    /// A manifest with one target per recipe path; the recipes are referenced by
    /// absolute path so no test changes the process working directory.
    fn manifest_for(recipes: &[&Path]) -> crate::build::BuildManifest {
        let mut toml = String::from("version = 1\n");
        for (i, r) in recipes.iter().enumerate() {
            toml.push_str(&format!(
                "\n[[target]]\nsource = \"src/*.png\"\nrecipe = {:?}\nout = \"dist{i}\"\n",
                r.to_str().unwrap()
            ));
        }
        crate::build::BuildManifest::from_toml(&toml).expect("a valid manifest")
    }

    fn write(dir: &Path, name: &str, text: &str) -> PathBuf {
        let p = dir.join(name);
        std::fs::write(&p, text).unwrap();
        p
    }

    #[test]
    fn reads_are_not_changes_but_writes_are() {
        use notify::event::{AccessKind, AccessMode, CreateKind, DataChange, ModifyKind};
        use notify::EventKind;
        let open = EventKind::Access(AccessKind::Open(AccessMode::Any));
        let read_close = EventKind::Access(AccessKind::Close(AccessMode::Read));
        let write_close = EventKind::Access(AccessKind::Close(AccessMode::Write));
        let modify = EventKind::Modify(ModifyKind::Data(DataChange::Any));
        let create = EventKind::Create(CreateKind::File);
        assert!(is_read_only_access(&open));
        assert!(is_read_only_access(&read_close));
        assert!(!is_read_only_access(&write_close));
        assert!(!is_read_only_access(&modify));
        assert!(!is_read_only_access(&create));
    }

    #[test]
    fn recipe_asset_paths_lists_image_and_font_in_order() {
        let dir = tempfile::TempDir::new().unwrap();
        let first = write(
            dir.path(),
            "a.toml",
            "version = \"1\"\n\n[[step]]\nop = \"watermark\"\nimage = \"brand/logo.png\"\n\n\
             [[step]]\nop = \"resize\"\nmode = \"max\"\nwidth = 16\n",
        );
        let second = write(
            dir.path(),
            "b.toml",
            "version = \"1\"\n\n[[step]]\nop = \"watermark\"\ntext = \"x\"\nfont = \"fonts/Go.ttf\"\n",
        );
        let m = manifest_for(&[&first, &second]);
        let got = recipe_asset_paths(&m, &OperationRegistry::with_builtins());
        assert_eq!(
            got,
            vec![
                PathBuf::from("brand/logo.png"),
                PathBuf::from("fonts/Go.ttf")
            ]
        );
    }

    #[test]
    fn recipe_asset_paths_skips_a_recipe_that_does_not_load() {
        let dir = tempfile::TempDir::new().unwrap();
        let broken = write(dir.path(), "broken.toml", "this is not valid {{{\n");
        let missing = dir.path().join("missing.toml");
        let good = write(
            dir.path(),
            "good.toml",
            "version = \"1\"\n\n[[step]]\nop = \"watermark\"\nimage = \"brand/logo.png\"\n",
        );
        let m = manifest_for(&[&broken, &missing, &good]);
        let got = recipe_asset_paths(&m, &OperationRegistry::with_builtins());
        assert_eq!(got, vec![PathBuf::from("brand/logo.png")]);
    }

    #[test]
    fn recipe_asset_paths_lists_an_asset_that_does_not_exist() {
        let dir = tempfile::TempDir::new().unwrap();
        let r = write(
            dir.path(),
            "r.toml",
            "version = \"1\"\n\n[[step]]\nop = \"watermark\"\nimage = \"nowhere/at/all.png\"\n",
        );
        let m = manifest_for(&[&r]);
        let got = recipe_asset_paths(&m, &OperationRegistry::with_builtins());
        assert_eq!(got, vec![PathBuf::from("nowhere/at/all.png")]);
    }

    #[test]
    fn recipe_asset_paths_skips_a_non_string_value() {
        let dir = tempfile::TempDir::new().unwrap();
        let r = write(
            dir.path(),
            "r.toml",
            "version = \"1\"\n\n[[step]]\nop = \"watermark\"\nimage = 5\nfont = \"f.ttf\"\n",
        );
        let m = manifest_for(&[&r]);
        let got = recipe_asset_paths(&m, &OperationRegistry::with_builtins());
        // Only the string value comes back; an empty result must not pass.
        assert_eq!(got, vec![PathBuf::from("f.ttf")]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plural_agrees_with_its_count() {
        assert_eq!(plural(0, "target"), "0 targets");
        assert_eq!(plural(1, "target"), "1 target");
        assert_eq!(plural(2, "output"), "2 outputs");
    }

    /// A `Target` writing `out` under `name` (or the default template).
    fn target(out: &str, name: Option<&str>) -> crate::build::Target {
        crate::build::Target {
            source: crate::build::SourceSpec::One("src/*.png".into()),
            recipe: "r.toml".into(),
            out: out.into(),
            name: name.map(str::to_owned),
        }
    }

    /// The collision key for `out` resolved under a fresh, canonical root, the way
    /// planning does it.
    fn key(out: &str, name: Option<&str>, path: &str) -> String {
        let tmp = tempfile::TempDir::new().unwrap();
        let root = std::fs::canonicalize(tmp.path()).unwrap();
        let rel = root_relative(&root, &resolve_out_dir(&root, out));
        let t = target(out, name);
        output_collision_key(
            &rel,
            t.template(),
            &crate::source::Input::Path(PathBuf::from(path)),
        )
    }

    #[test]
    fn collision_key_ignores_output_ext_but_not_the_rest() {
        // Same stem, different input format → the SAME key: the output ext is
        // unknowable pre-decode, so this must over-detect (both may → logo.png).
        assert_eq!(
            key("dist", None, "a/logo.png"),
            key("dist", None, "b/logo.svg")
        );

        // {parent} disambiguates; distinct stems and distinct out dirs do too.
        let tpl = Some("{parent}_{stem}.{ext}");
        assert_ne!(
            key("dist", tpl, "a/logo.png"),
            key("dist", tpl, "b/logo.png")
        );
        assert_ne!(
            key("dist", None, "a/one.png"),
            key("dist", None, "a/two.png")
        );
        assert_ne!(
            key("dist", None, "a/logo.png"),
            key("other", None, "a/logo.png")
        );
    }

    #[test]
    fn collision_key_normalizes_the_out_dir() {
        // `dist`, `dist/`, and `./dist` are one directory — two targets naming it
        // differently still collide. (Not canonicalized: it may not exist yet.)
        let expected = "dist/logo.{ext}";
        assert_eq!(key("dist", None, "a/logo.png"), expected);
        assert_eq!(key("dist/", None, "a/logo.png"), expected);
        assert_eq!(key("./dist", None, "a/logo.png"), expected);
    }

    // ── the lockfile's output path (SPEC-066) ────────────────────────────────

    #[test]
    fn lock_output_path_expands_the_real_ext_and_slashes() {
        let input = crate::source::Input::Path(PathBuf::from("src/a.png"));

        // The real output extension is substituted — the post-decode twin of the
        // collision key, which must leave `{ext}` as a sentinel.
        assert_eq!(
            lock_output_path("dist", "{stem}.{ext}", &input, "webp"),
            "dist/a.webp"
        );
        assert_eq!(
            lock_output_path("dist/img", "{stem}_web.{ext}", &input, "jpg"),
            "dist/img/a_web.jpg"
        );

        // `./dist` normalizes; a bare `.` out dir leaves just the file name. The
        // separator is always `/`, so a lockfile committed on one OS reads on another.
        assert_eq!(
            lock_output_path("dist", "{stem}.{ext}", &input, "png"),
            "dist/a.png"
        );
        assert_eq!(lock_output_path("", "{stem}.{ext}", &input, "png"), "a.png");
    }

    #[test]
    fn to_slash_normalizes_separators_and_drops_cur_dir() {
        assert_eq!(to_slash(&PathBuf::from("src").join("a.png")), "src/a.png");
        assert_eq!(to_slash(Path::new("./src/a.png")), "src/a.png");
        assert_eq!(to_slash(Path::new("a.png")), "a.png");
    }

    #[test]
    fn lock_record_carries_key_hash_and_size() {
        use crate::build::cache;

        let recipe = Recipe::from_toml("version = \"1\"\n").expect("empty recipe parses");
        let t = target("dist", None);
        let prepared = PreparedTarget {
            target: &t,
            recipe_hash: cache::recipe_hash(&recipe).expect("recipe hashes"),
            recipe,
            format_plan: OutputFormatPlan::Preserve,
            inputs: Vec::new(),
            out_dir: PathBuf::from("dist"),
            rel_dir: "dist".to_owned(),
        };
        let input = crate::source::Input::Path(PathBuf::from("src/a.png"));
        let key = cache::compute_key(
            "0.0.0",
            "",
            &prepared.recipe_hash,
            None,
            "png",
            &cache::hash_bytes(b"in"),
        );

        let rec = lock_record(&prepared, &input, &key, "png", b"out-bytes")
            .expect("a path input always records");
        assert_eq!(rec.path, "dist/a.png");
        assert_eq!(rec.source, "src/a.png");
        assert_eq!(rec.recipe, "r.toml");
        assert_eq!(rec.key, key.to_hex());
        assert_eq!(rec.hash, cache::hash_bytes(b"out-bytes").to_hex());
        assert_eq!(rec.bytes, 9);

        // A stdin input has no lock record — a manifest cannot declare one (DEC-057).
        let stdin = crate::source::Input::Stdin {
            bytes: Vec::new(),
            stem: "x".into(),
        };
        assert!(lock_record(&prepared, &stdin, &key, "png", b"").is_none());
    }

    // ── destinations: the resolver and the sink's re-check ──────────────────

    #[test]
    fn fold_case_lowers_every_letter_not_only_ascii() {
        assert_eq!(fold_case("DIST/A.png"), "dist/a.png");
        assert_eq!(fold_case("\u{c9}t\u{c9}.PNG"), "\u{e9}t\u{e9}.png");
    }

    /// `READABLE_EXTENSIONS` is a copy of the source filter's list. Probe the
    /// real filter with a literal list of the extensions it accepts (so an
    /// extension dropped from the copy is still probed), the copy's own members
    /// (so one added to the copy is probed too) and the sink's, and require the
    /// filter and the copy to agree on each.
    #[test]
    fn readable_extensions_match_the_source_filter() {
        const SOURCE_EXTENSIONS: &[&str] = &[
            "jpg", "jpeg", "png", "gif", "bmp", "tif", "tiff", "ico", "webp", "avif", "svg", "nef",
            "nrw", "cr2", "cr3", "arw", "srf", "sr2", "dng", "raf", "rw2", "orf", "pef", "srw",
            "rwl", "raw", "heic", "heif",
        ];
        let dir = tempfile::TempDir::new().unwrap();
        let mut probed: Vec<&str> = SOURCE_EXTENSIONS.to_vec();
        probed.extend(READABLE_EXTENSIONS);
        probed.extend(OUTPUT_EXTENSIONS);
        probed.sort_unstable();
        probed.dedup();
        for ext in &probed {
            std::fs::write(dir.path().join(format!("f.{ext}")), b"x").unwrap();
        }
        let listed: std::collections::BTreeSet<String> = crate::source::resolve_all(
            &[dir.path().to_string_lossy().into_owned()],
            &mut std::io::empty(),
            OnEmpty::Fail,
        )
        .unwrap()
        .iter()
        .map(|i| {
            i.path()
                .unwrap()
                .extension()
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
        for ext in &probed {
            assert_eq!(
                listed.contains(*ext),
                is_readable_name(&format!("f.{ext}")),
                "the source filter and READABLE_EXTENSIONS disagree on `.{ext}`"
            );
        }
    }

    #[test]
    fn output_extensions_cover_every_format_the_sink_names() {
        for fmt in ::image::ImageFormat::all() {
            let ext = crate::sink::extension_for_format(fmt);
            assert!(
                OUTPUT_EXTENSIONS.contains(&ext),
                "{fmt:?} writes `.{ext}`, which OUTPUT_EXTENSIONS lacks"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn write_planned_refuses_a_dir_that_became_a_link_after_planning() {
        let tmp = tempfile::TempDir::new().unwrap();
        let root = std::fs::canonicalize(tmp.path()).unwrap();
        let other = tempfile::TempDir::new().unwrap();

        // Planning: `dist` does not exist yet.
        let planned = resolve_out_dir(&root, "dist");
        assert_eq!(planned, root.join("dist"));

        // Then `dist` becomes a link to somewhere else.
        std::os::unix::fs::symlink(other.path(), root.join("dist")).unwrap();

        let input = crate::source::Input::Path(PathBuf::from("src/a.png"));
        let result = write_planned(
            b"bytes",
            "png",
            &input,
            &planned,
            "{stem}.{ext}",
            Overwrite::Allow,
        );
        let err = result.expect_err("a moved folder must refuse the write");
        assert_eq!(err.code(), 5, "the sink's refusal exits 5");
        assert_eq!(
            std::fs::read_dir(other.path()).unwrap().count(),
            0,
            "the folder it moved to stays empty"
        );
    }

    #[cfg(windows)]
    #[test]
    fn resolve_out_dir_on_windows() {
        let tmp = tempfile::TempDir::new().unwrap();
        let root = std::fs::canonicalize(tmp.path()).unwrap();
        assert!(root.to_string_lossy().starts_with(r"\\?\"));
        let dir = resolve_out_dir(&root, "dist\\");
        assert_eq!(dir, root.join("dist"));
        assert_eq!(root_relative(&root, &dir), "dist");
    }

    // ── SPEC-111: the format plan a target's name template implies ──────────

    #[test]
    fn plain_target_plan_pins_on_a_recognised_extension_only() {
        use ::image::ImageFormat;
        assert_eq!(
            plain_target_plan("{stem}.png", None).unwrap(),
            OutputFormatPlan::Pinned(ImageFormat::Png)
        );
        // No recognised literal extension: the name is just a name.
        for template in ["{stem}", "{stem}.txt", "{stem}.{ext}"] {
            assert_eq!(
                plain_target_plan(template, None).unwrap(),
                OutputFormatPlan::Preserve,
                "{template}"
            );
        }
        // The recipe's own format pins when the name does not ...
        assert_eq!(
            plain_target_plan("{stem}.txt", Some("webp")).unwrap(),
            OutputFormatPlan::Pinned(ImageFormat::WebP)
        );
        // ... and the name's extension beats it when both pin.
        assert_eq!(
            plain_target_plan("{stem}.png", Some("webp")).unwrap(),
            OutputFormatPlan::Pinned(ImageFormat::Png)
        );
    }

    #[test]
    fn target_format_plan_reads_the_template() {
        // `{ext}` anywhere in the template → let the decision choose.
        assert_eq!(
            target_format_plan("{stem}.{ext}").unwrap(),
            OutputFormatPlan::Decide
        );
        assert_eq!(
            target_format_plan("{parent}_{stem}.{ext}").unwrap(),
            OutputFormatPlan::Decide
        );

        // A literal extension pins the format.
        assert_eq!(
            target_format_plan("{stem}.png").unwrap(),
            OutputFormatPlan::Pinned(::image::ImageFormat::Png)
        );
        assert_eq!(
            target_format_plan("{parent}_{stem}.jpg").unwrap(),
            OutputFormatPlan::Pinned(::image::ImageFormat::Jpeg)
        );

        // A literal extension that is not a real image format fails clearly,
        // at prepare time, rather than silently shipping mismatched bytes.
        assert!(target_format_plan("{stem}.txt").is_err());
    }

    #[test]
    fn target_recipe_hash_distinguishes_pinned_from_decided() {
        use crate::build::cache;

        // Two targets that would share byte-identical PIXEL recipe TOML but
        // choose the output format differently must NOT collide in the
        // content-addressed cache (a hit for one must never serve the other's
        // bytes).
        let registry = OperationRegistry::with_builtins();
        let recipe = Recipe::from_toml("version = \"1\"\n").expect("empty recipe parses");

        let preserved = target_recipe_hash(&recipe, OutputFormatPlan::Preserve, &registry).unwrap();
        let pinned_png = target_recipe_hash(
            &recipe,
            OutputFormatPlan::Pinned(::image::ImageFormat::Png),
            &registry,
        )
        .unwrap();
        let pinned_jpg = target_recipe_hash(
            &recipe,
            OutputFormatPlan::Pinned(::image::ImageFormat::Jpeg),
            &registry,
        )
        .unwrap();
        let decided = target_recipe_hash(&recipe, OutputFormatPlan::Decide, &registry).unwrap();

        assert_ne!(preserved.to_hex(), pinned_png.to_hex());
        assert_ne!(preserved.to_hex(), decided.to_hex());
        assert_ne!(pinned_png.to_hex(), pinned_jpg.to_hex());
        assert_ne!(pinned_png.to_hex(), decided.to_hex());

        // `Preserve` hashes EXACTLY as the pre-SPEC-111 formula did — no prior
        // cache entry or committed lockfile line goes stale from this change.
        assert_eq!(
            preserved.to_hex(),
            cache::recipe_hash(&recipe).unwrap().to_hex()
        );
    }

    // ── SPEC-129: the resolved-asset fingerprint ─────────────────────────────

    /// AC-4: a recipe with no asset-bearing steps must hash EXACTLY as before
    /// this spec. The single line that decides whether existing cache entries
    /// and committed lockfiles stay valid.
    #[test]
    fn target_recipe_hash_matches_recipe_hash_for_watermarkfree_recipe() {
        use crate::build::cache;

        let registry = OperationRegistry::with_builtins();
        let recipe = Recipe::from_toml(
            "version = \"1\"\n\n[[step]]\nop = \"resize\"\nmode = \"max\"\nwidth = 16\n",
        )
        .expect("resize-only recipe parses");

        let hash = target_recipe_hash(&recipe, OutputFormatPlan::Preserve, &registry).unwrap();
        assert_eq!(
            hash.to_hex(),
            cache::recipe_hash(&recipe).unwrap().to_hex(),
            "a watermark-free recipe must hash identically to the pre-SPEC-129 formula"
        );
    }

    /// AC-4's complement: a step's resolved bytes are load-bearing in the
    /// hash, and changing them changes the digest — the direct unit-test twin
    /// of the integration tests in `tests/build_watermark_cache.rs`.
    #[test]
    fn target_recipe_hash_changes_when_resolved_asset_bytes_change() {
        let registry = OperationRegistry::with_builtins();
        let recipe_toml = "version = \"1\"\n\n[[step]]\nop = \"watermark\"\nimage = \"logo.png\"\n";

        let unresolved = Recipe::from_toml(recipe_toml).unwrap();
        let hash_unresolved =
            target_recipe_hash(&unresolved, OutputFormatPlan::Preserve, &registry).unwrap();

        let mut resolved_a = Recipe::from_toml(recipe_toml).unwrap();
        resolved_a.steps[0]
            .params
            .set_resolved_bytes("image", b"AAAA".to_vec());
        let hash_a =
            target_recipe_hash(&resolved_a, OutputFormatPlan::Preserve, &registry).unwrap();

        let mut resolved_b = Recipe::from_toml(recipe_toml).unwrap();
        resolved_b.steps[0]
            .params
            .set_resolved_bytes("image", b"BBBB".to_vec());
        let hash_b =
            target_recipe_hash(&resolved_b, OutputFormatPlan::Preserve, &registry).unwrap();

        assert_ne!(
            hash_a.to_hex(),
            hash_unresolved.to_hex(),
            "resolving an asset must change the hash relative to an unresolved recipe"
        );
        assert_ne!(
            hash_a.to_hex(),
            hash_b.to_hex(),
            "different resolved bytes under the same key must hash differently"
        );
    }

    // Counts real invocations of the per-asset hashing work inside
    // `absorb_resolved_assets` (SPEC-129 verify punch-list #1). A prior version
    // of `target_recipe_hash_hashes_each_asset_once_per_target` asserted this
    // property by counting a literal call-site STRING in this file's own
    // source via `include_str!` — which not only broke on a CRLF (Windows)
    // checkout (it self-matched its own search-string literal, a separate bug
    // fixed earlier), but the independent SPEC-129 verify cycle proved it
    // wouldn't even catch the regression it was meant to guard: moving the one
    // call site into a per-input loop left the source-text count at 1,
    // invisible to the check. A REAL counter, driven by a REAL multi-input
    // build, is not fooled by where the call happens to sit in the file.
    thread_local! {
        pub(super) static ASSET_HASH_CALLS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    }

    /// AC-7, the perf property, driven end-to-end: `prepare_target` (called
    /// once per TARGET, never per input — SPEC-064) must hash a target's
    /// resolved overlay exactly ONCE, regardless of how many inputs that
    /// target has. A target whose source glob resolves to N=10 files sharing
    /// one watermark overlay must still trigger exactly one overlay hash: if
    /// the call were ever moved inside the per-input fan-out instead of
    /// staying in `prepare_target`, this counter would read 10, not 1.
    #[test]
    fn target_recipe_hash_hashes_each_asset_once_per_target() {
        let dir = tempfile::TempDir::new().unwrap();
        let root = dir.path();

        let overlay_path = root.join("logo.png");
        std::fs::write(&overlay_path, {
            let img = ::image::RgbImage::from_pixel(4, 4, ::image::Rgb([1, 2, 3]));
            let mut buf = std::io::Cursor::new(Vec::new());
            ::image::DynamicImage::ImageRgb8(img)
                .write_to(&mut buf, ::image::ImageFormat::Png)
                .unwrap();
            buf.into_inner()
        })
        .unwrap();

        let recipe_path = root.join("r.toml");
        std::fs::write(
            &recipe_path,
            format!(
                "version = \"1\"\n\n[[step]]\nop = \"watermark\"\nimage = {:?}\n",
                overlay_path.to_str().unwrap()
            ),
        )
        .unwrap();

        let src_dir = root.join("src");
        std::fs::create_dir_all(&src_dir).unwrap();
        const N_INPUTS: usize = 10;
        for i in 0..N_INPUTS {
            let img = ::image::RgbImage::from_pixel(2, 2, ::image::Rgb([i as u8, 0, 0]));
            let mut buf = std::io::Cursor::new(Vec::new());
            ::image::DynamicImage::ImageRgb8(img)
                .write_to(&mut buf, ::image::ImageFormat::Png)
                .unwrap();
            std::fs::write(src_dir.join(format!("{i}.png")), buf.into_inner()).unwrap();
        }

        let target = crate::build::Target {
            source: crate::build::SourceSpec::One(
                src_dir.join("*.png").to_str().unwrap().to_owned(),
            ),
            recipe: recipe_path.to_str().unwrap().to_owned(),
            out: root.join("dist").to_str().unwrap().to_owned(),
            name: None,
        };

        ASSET_HASH_CALLS.with(|c| c.set(0));
        let registry = OperationRegistry::with_builtins();
        let prepared = prepare_target(&target, &registry).expect("target should prepare");

        assert_eq!(
            prepared.inputs.len(),
            N_INPUTS,
            "sanity: the glob must have actually resolved all {N_INPUTS} inputs"
        );
        assert_eq!(
            ASSET_HASH_CALLS.with(|c| c.get()),
            1,
            "one target with {N_INPUTS} inputs sharing one overlay must hash that overlay \
             EXACTLY ONCE, not once per input"
        );
    }
}
