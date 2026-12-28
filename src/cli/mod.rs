//! clap subcommand surface, dispatch, and exit-code mapping (SPEC-007).
//!
//! This module is the **binary boundary**: it owns the clap derive types
//! (`Cli`, `GlobalArgs`, `Commands`), the `CliError` enum with its exit-code
//! mapping, the `run()` entry point the thin `main.rs` calls, and `dispatch()`,
//! which routes each subcommand to its handler (DEC-012, DEC-007).
//!
//! Every subcommand is implemented. The handlers live in the sibling modules:
//! `optimize`, `ops`, `build` and `report`.
//!
//! Layering: the pixel core (`src/image/`, `src/operation/`) must NOT depend
//! on `clap`; clap is isolated here and in `main.rs` (DEC-012).
//!
//! SPEC-007 adds the [`cli`] module: the clap subcommand surface + dispatch +
//! exit-code mapping (DEC-012, DEC-007).

use std::process::ExitCode;

use clap::{Args, CommandFactory, FromArgMatches, Parser, Subcommand};
use clap_complete::generate;

use crate::error::ImageError;
use crate::operation::OperationError;
use crate::quality::{QualityError, SearchConfig};
use crate::recipe::RecipeError;
use crate::sink::SinkError;
use crate::source::SourceError;

mod build;
mod common;
mod global_flags;
mod logger;
mod ops;
mod optimize;
// `pub(crate)` (not private): `lint::report` reuses `report::escape_json`
// across the `cli`/`lint` module boundary (SPEC-097 dedup).
pub(crate) mod report;

// `optimize::WEB_DEFAULT_LONG_EDGE` was `pub` before the split; re-export it so
// `crustyimg::cli::WEB_DEFAULT_LONG_EDGE` keeps resolving.
pub use optimize::WEB_DEFAULT_LONG_EDGE;

use build::{run_build, run_build_watching};
use ops::{
    run_auto_orient, run_clean, run_copy_metadata, run_edit, run_resize, run_set, run_strip,
    run_thumbnail, run_view, run_watermark, EditFlags, ResizeModes, WatermarkSource,
};
use optimize::{run_apply, run_convert, run_optimize, run_responsive, run_web};
use report::{run_diff, run_info, run_lint, LintFlags};

// ── Parser types (clap derive) ───────────────────────────────────────────────

/// crustyimg — fast Rust image CLI.
///
/// View and transform images in the terminal via a load-once pipeline
/// and reusable TOML recipes.
#[derive(Parser, Debug)]
#[command(name = "crustyimg", version, about)]
pub struct Cli {
    #[command(flatten)]
    pub global: GlobalArgs,
    #[command(subcommand)]
    pub command: Commands,
}

/// Global options, available on every subcommand.
///
/// Flattened into [`Cli`] and marked `global = true` so clap propagates each
/// flag into subcommand contexts — allowing them to appear before OR after
/// the subcommand name on the command line.
#[derive(Args, Debug)]
pub struct GlobalArgs {
    /// Output file for single-input commands; `-` writes to stdout.
    #[arg(short = 'o', long, global = true)]
    pub output: Option<String>,

    /// Output directory for multi-input / batch commands.
    #[arg(long, global = true)]
    pub out_dir: Option<String>,

    /// Output name template, e.g. `{stem}_web.{ext}`.
    #[arg(long, global = true)]
    pub name_template: Option<String>,

    /// Number of parallel workers for batch operations.
    #[arg(short = 'j', long, global = true)]
    pub jobs: Option<usize>,

    /// Force output format (else inferred from the output name's extension — `-o` or `--name-template` — or kept).
    #[arg(long, global = true)]
    pub format: Option<String>,

    /// Encoder quality 0-100 (where the format supports it, e.g. JPEG).
    #[arg(short = 'q', long, global = true)]
    pub quality: Option<u8>,

    /// Show warnings from the SVG renderer and codecs on stderr; `-vv` adds debug detail. `-Q` silences it.
    #[arg(short = 'v', long, action = clap::ArgAction::Count, global = true)]
    pub verbose: u8,

    /// Suppress non-error output, including `-v` logging.
    #[arg(short = 'Q', long, global = true)]
    pub quiet: bool,

    /// Assume "yes" to overwrite prompts (non-interactive).
    #[arg(short = 'y', long, global = true)]
    pub yes: bool,

    /// Refused (exit 2): pixel-lane encodes drop all metadata; use `meta copy` after the encode.
    #[arg(long, global = true, hide = true)]
    pub keep_gps: bool,

    /// `build` only: bypass the cache: read no entries, write none, rebuild every
    /// input. The cache is on by default; this is the opt-out.
    #[arg(long, global = true)]
    pub no_cache: bool,

    /// `build` only: check the build against the committed `crustyimg.build.lock` instead of
    /// refreshing it: exit 7 on drift, and never modify the lockfile (outputs and the
    /// cache are still written).
    ///
    /// `--frozen` and `--locked` are aliases of `--check`: crustyimg never uses the
    /// network, so cargo's "don't update" and "don't hit the registry" mean the same
    /// thing here.
    #[arg(
        long,
        global = true,
        visible_alias = "frozen",
        visible_alias = "locked"
    )]
    pub check: bool,

    /// `build --check` only: fail, instead of only noting it, when an output's bytes
    /// differ from a lockfile written on a different platform (target triple). For a
    /// team on one pinned toolchain that wants byte-identical output everywhere.
    #[arg(long, global = true)]
    pub strict: bool,

    /// `build` only: rebuild whenever a source, recipe or the manifest changes.
    /// Debounced (an editor's burst of saves is one rebuild); the build's own outputs,
    /// `.crustyimg` and the lockfile never trigger it. Ctrl-C exits. Incompatible with
    /// `--check`/`--frozen`/`--locked`. A rebuild under `--watch` does not rewrite the
    /// committed lockfile.
    #[arg(long, global = true)]
    pub watch: bool,
}

/// A perceptual auto-quality preset for `optimize --target` (SPEC-016, DEC-019).
///
/// Each preset maps to a target SSIMULACRA2 score (higher = closer to the
/// original). clap renders the variants in kebab-case on the command line:
/// `visually-lossless`, `high`, `medium`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum QualityTarget {
    /// Indistinguishable from the original under normal viewing (score ≈ 90).
    VisuallyLossless,
    /// High quality; artifacts not noticeable at normal viewing (score ≈ 70).
    High,
    /// Medium quality; artifacts visible on close inspection (score ≈ 50).
    Medium,
}

impl QualityTarget {
    /// The target SSIMULACRA2 score this preset aims for (DEC-019 anchors).
    fn target_score(self) -> f64 {
        match self {
            QualityTarget::VisuallyLossless => 90.0,
            QualityTarget::High => 70.0,
            QualityTarget::Medium => 50.0,
        }
    }
}

/// `optimize --profile`: the format auto-decision bias (SPEC-048, DEC-048).
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum ProfileArg {
    /// Auto-decide the output format, modern-format-first (the default).
    Web,
    /// Auto-decide with a crisp-text / lossless bias for documents.
    Docs,
    /// Engine off: reproduce today's format-preserving `optimize` exactly.
    Preserve,
}

impl ProfileArg {
    /// Map to the engine's pure [`crate::analysis::decide::Profile`].
    fn to_decide(self) -> crate::analysis::decide::Profile {
        use crate::analysis::decide::Profile;
        match self {
            ProfileArg::Web => Profile::Web,
            ProfileArg::Docs => Profile::Docs,
            ProfileArg::Preserve => Profile::Preserve,
        }
    }
}

/// `optimize --explain[=json]`: render the auto-decision trace (SPEC-049).
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum ExplainFmt {
    /// Human-readable trace to stderr (the default for a bare `--explain`).
    Human,
    /// Machine-readable JSON to stdout.
    Json,
}

/// An opt-in auto-quality mode for `optimize`/`convert`: the encoder quality is
/// searched per output instead of fixed (SPEC-016 / SPEC-017). Both modes run
/// only for a format with a lossy quality knob (JPEG today; ignored otherwise,
/// DEC-019) — see [`LossyFormat::supports_lossy_quality`]. The search lives in
/// `crate::quality`.
#[derive(Debug, Clone)]
pub enum AutoQuality {
    /// The **default** `optimize` decision (SPEC-084): no search. Each candidate is
    /// encoded **once** at a fixed generous quality ([`crate::sink::FAST_LOSSY_QUALITY`]
    /// for lossy formats), AVIF is admitted for photographic content, and the
    /// smallest that beats the source wins. The perceptual/byte-budget searches
    /// below are the opt-in modes (`--target`/`--ssim`/`--max-size`).
    Fast,
    /// Lowest quality whose decoded round-trip scores ≥ the SSIMULACRA2 target
    /// (`--target`/`--ssim`, SPEC-016).
    Perceptual(SearchConfig),
    /// Highest quality whose encoded size ≤ the byte budget (`--max-size`,
    /// SPEC-017). The `u64` is the budget in bytes.
    SizeBudget(u64),
}

/// The full subcommand surface (see `docs/cli-reference.md`).
///
/// Each variant carries that command's documented positional and named args.
#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Display an image in the terminal.
    View {
        input: String,
        #[arg(long)]
        width: Option<u32>,
        #[arg(long)]
        height: Option<u32>,
    },

    /// Print image info: dimensions, format, byte size, color type, EXIF/ICC.
    Info {
        input: String,
        #[arg(long)]
        exif: bool,
        #[arg(long)]
        json: bool,
    },

    /// Perceptual comparison: SSIMULACRA2 score of <b> vs <a>.
    /// `--fail-under <N>` exits 7 when the score is below N — a CI visual-regression
    /// gate. `--json` emits a machine-readable result.
    Diff {
        a: String,
        b: String,
        #[arg(long, value_name = "N")]
        fail_under: Option<f64>,
        #[arg(long)]
        json: bool,
    },

    /// Resize one or more images.
    #[command(group = clap::ArgGroup::new("mode")
        .required(true)
        .args(["max", "exact", "percent", "fit", "fill", "cover"]))]
    Resize {
        inputs: Vec<String>,
        #[arg(long)]
        max: Option<u32>,
        #[arg(long)]
        exact: Option<String>,
        #[arg(long)]
        percent: Option<f32>,
        #[arg(long)]
        fit: Option<String>,
        #[arg(long)]
        fill: Option<String>,
        #[arg(long)]
        cover: Option<String>,
    },

    /// Convenience resize to a small bounded size.
    Thumbnail {
        inputs: Vec<String>,
        #[arg(long)]
        size: Option<u32>,
        #[arg(long)]
        square: bool,
    },

    /// Re-encode to another core format.
    Convert {
        inputs: Vec<String>,
        /// Target format (required for this command).
        #[arg(long)]
        format: String,
        /// Auto-tune the JPEG quality to fit a byte budget, e.g. `200KB`
        /// (JPEG target only).
        #[arg(long, value_name = "SIZE")]
        max_size: Option<String>,
    },

    /// The flagship: make an image web-ready. Downscale the long edge to a
    /// web-friendly default (never upscaling), bake orientation + strip metadata,
    /// pick the smallest modern format that beats the downscaled image (AVIF for
    /// photos, lossless WebP/PNG for graphics), and report its SSIMULACRA2 score.
    /// The downscale to a dimension bound is the contract, so an already-small
    /// source above that bound can come back larger than the original — reported
    /// honestly ("N% larger", plus a `larger_than_source` flag in `--json`), never
    /// hidden. For a never-bigger guarantee that keeps dimensions,
    /// use `optimize`. A 24 MP photo finishes about as fast as a small one: the
    /// downscale happens first and the encode dominates. Large graphics that take
    /// the lossless path are the exception — there the encode is cheap, so the
    /// full-resolution content analysis is a visible share of the time.
    ///
    /// Equivalent to `apply --recipe web`. `--max` overrides the downscale bound;
    /// `-o`/`--format`, or a `--name-template` extension, pin the output format (bypassing the
    /// auto-decision); the global `--out-dir`/`--name-template`/`-j` drive batch output as
    /// elsewhere.
    Web {
        inputs: Vec<String>,
        /// Override the downscale long-edge bound (default 2048; never upscales).
        #[arg(long)]
        max: Option<u32>,
        /// Emit the machine-readable audit report (the `optimize.explain/v1`
        /// schema) to stdout — the `--json` shared across `optimize`/`web`/`apply`.
        #[arg(long)]
        json: bool,
        /// Report decode/encode/total timing per image (human to stderr; folded
        /// into `--json`).
        #[arg(long)]
        timing: bool,
    },

    /// One-button web-good: auto-orient + strip metadata + a fast fixed-quality
    /// re-encode (high quality by default), picking the smallest modern format that
    /// beats the source — and never shipping a larger file.
    /// `--target`/`--ssim` opt into a perceptual search; `--max-size` into a byte
    /// budget; `--max` optionally bounds the long edge; `-o`/`--format` pick the
    /// output format.
    Optimize {
        inputs: Vec<String>,
        /// Optional long-edge bound (no resize by default).
        #[arg(long)]
        max: Option<u32>,
        /// Opt into a perceptual quality search at a preset target (instead of the
        /// fast fixed-quality default).
        #[arg(long, value_enum)]
        target: Option<QualityTarget>,
        /// Override with a specific SSIMULACRA2 score (0-100).
        #[arg(long, conflicts_with = "target")]
        ssim: Option<f64>,
        /// Re-encode to fit a byte budget instead, e.g. `200KB`.
        #[arg(long, value_name = "SIZE", conflicts_with_all = ["target", "ssim"])]
        max_size: Option<String>,
        /// Format auto-decision bias: `web` (default) auto-picks the smallest
        /// format; `preserve` keeps the input format (today's behaviour).
        #[arg(long, value_enum, default_value_t = ProfileArg::Web)]
        profile: ProfileArg,
        /// Compute and report the winner's SSIMULACRA2 score for this run (off by
        /// default — the keep-dimensions default stays lean; `web` scores always).
        #[arg(long)]
        verify: bool,
        /// Explain the auto-decision: `--explain` (human, to stderr) or
        /// `--explain=json` (machine-readable, to stdout).
        #[arg(long, value_enum, num_args = 0..=1, default_missing_value = "human")]
        explain: Option<ExplainFmt>,
        /// Emit the machine-readable audit report to stdout — the `--json` shared
        /// across `optimize`/`web`/`apply` (equivalent to `--explain=json`).
        #[arg(long, conflicts_with = "explain")]
        json: bool,
        /// Report decode/encode/total timing per image (human to stderr; folded
        /// into `--json`).
        #[arg(long)]
        timing: bool,
    },

    /// Generate a responsive image set: width-scaled variants per format + a
    /// paste-ready <picture>/srcset snippet on stdout.
    /// Uses the global `--out-dir` (created if missing); resizes by target width,
    /// never upscaling. Output names are fixed (`{stem}-{w}w.{ext}`); `--name-template`
    /// and `--format` are refused: choose formats with `--formats`.
    Responsive {
        input: String,
        /// Comma-separated target widths in px, e.g. `320,640,1280`.
        #[arg(long, value_name = "W1,W2,...")]
        widths: String,
        /// Comma-separated output formats (default: the input's format), e.g. `webp,jpeg`.
        #[arg(long, value_name = "F1,F2,...")]
        formats: Option<String>,
        /// Suppress the <picture>/srcset snippet on stdout.
        #[arg(long)]
        no_snippet: bool,
    },

    /// Apply EXIF orientation to pixels, then clear the orientation tag.
    #[command(name = "auto-orient")]
    AutoOrient { inputs: Vec<String> },

    /// Overlay an image OR text watermark at a gravity anchor.
    ///
    /// Exactly one of `--image` or `--text` is required;
    /// they are mutually exclusive. `--scale`/`--tile` are image-only;
    /// `--font`/`--size`/`--color` are text-only.
    ///
    /// A mark that does not fit inside an image (with its margin) is refused; so
    /// is a fixed-size mark (no `--scale`, no `--tile`) that would cover more than
    /// 5% of it. That is an error on one input; over several inputs the image is
    /// written without the mark, with a warning.
    Watermark {
        inputs: Vec<String>,
        /// Overlay image path (image mode; XOR `--text`).
        #[arg(long, conflicts_with = "text")]
        image: Option<String>,
        /// Text to render; must draw at least one visible character (text mode; XOR `--image`).
        #[arg(long, required_unless_present = "image")]
        text: Option<String>,
        /// Font file (TTF/OTF) for `--text`; defaults to the bundled Go font.
        #[arg(long, conflicts_with = "image")]
        font: Option<String>,
        /// Font size in px for `--text`: above 0, at most 1024 (default 32).
        #[arg(long, conflicts_with = "image")]
        size: Option<f32>,
        /// Text color hex (RRGGBB / #RRGGBB / RRGGBBAA) for `--text` (default ffffff).
        #[arg(long, conflicts_with = "image")]
        color: Option<String>,
        #[arg(long)]
        gravity: Option<String>,
        /// Mark opacity: above 0, at most 1 (default 1).
        #[arg(long)]
        opacity: Option<f32>,
        #[arg(long, conflicts_with = "text")]
        scale: Option<f32>,
        #[arg(long)]
        margin: Option<u32>,
        #[arg(long, conflicts_with = "text")]
        tile: bool,
    },

    /// Container-level metadata operations: `strip` (remove all), `clean --gps`
    /// (remove location), `copy` (graft one file's metadata onto another), `set`
    /// (write artist/copyright/description tags).
    ///
    /// `meta` groups the commands that edit metadata without re-decoding pixels.
    /// `auto-orient` is not here: it bakes orientation into the pixels, so it is an
    /// image command.
    #[command(subcommand_required = true, arg_required_else_help = true)]
    Meta {
        #[command(subcommand)]
        command: MetaCommand,
    },

    /// One-shot multi-op on one image or a batch; optionally saves the recipe.
    ///
    /// Op flags run in the order you type them, like a recipe's steps:
    /// `--rotate 90 --crop 300x200+0+0` turns the image, then crops what it
    /// shows. EXIF orientation is always baked first, wherever `--auto-orient`
    /// is typed. Each op flag may be given once. At least one op flag is
    /// required.
    Edit {
        input: String,
        /// Normalize EXIF orientation to pixels, then clear the tag. Always runs
        /// first, wherever it is typed.
        #[arg(long)]
        auto_orient: bool,
        /// Resize to a max edge of N pixels.
        #[arg(long, value_name = "N")]
        resize_max: Option<u32>,
        /// Invert pixel colors.
        #[arg(long)]
        invert: bool,
        /// Crop to WxH+X+Y (pixels of the image at this point in the command) or
        /// to the largest W:H aspect that fits.
        #[arg(long, value_name = "WxH+X+Y|W:H")]
        crop: Option<String>,
        /// Where an aspect --crop sits: center (default), north, south, east,
        /// west, northeast, northwest, southeast, southwest.
        #[arg(long, value_name = "GRAVITY", requires = "crop")]
        crop_gravity: Option<String>,
        /// Turn an aspect --crop W:H to follow each image: "match" puts the
        /// aspect's long side along the image's long side (a square image keeps
        /// it as written).
        #[arg(long, value_name = "MATCH", requires = "crop")]
        crop_orientation: Option<String>,
        /// Rotate clockwise by DEGREES: 90, 180 or 270 (negative turns
        /// counter-clockwise).
        #[arg(long, value_name = "DEGREES", allow_negative_numbers = true)]
        rotate: Option<i64>,
        /// Mirror the image: horizontal or vertical.
        #[arg(long, value_name = "AXIS")]
        flip: Option<String>,
        /// Grow the canvas: N adds N pixels (of the image at this point in the
        /// command) on every side; W:H grows it to that aspect.
        #[arg(long, value_name = "N|W:H", requires = "pad_color")]
        pad: Option<String>,
        /// The fill for --pad: "transparent", or a hex colour RRGGBB, #RRGGBB or
        /// RRGGBBAA. Required with --pad.
        #[arg(long, value_name = "COLOR", requires = "pad")]
        pad_color: Option<String>,
        /// Where the image sits in an aspect --pad W:H: center (default), north,
        /// south, east, west, northeast, northwest, southeast, southwest.
        #[arg(long, value_name = "GRAVITY", requires = "pad")]
        pad_gravity: Option<String>,
        /// Turn an aspect --pad W:H to follow each image: "match" puts the
        /// aspect's long side along the image's long side (a square image keeps
        /// it as written).
        #[arg(long, value_name = "MATCH", requires = "pad")]
        pad_orientation: Option<String>,
        /// Remove the outer rows and columns that match the top-left pixel (or
        /// --trim-color).
        #[arg(long)]
        trim: bool,
        /// The colour --trim removes, instead of the top-left pixel:
        /// "transparent", or a hex colour RRGGBB, #RRGGBB or RRGGBBAA.
        #[arg(long, value_name = "COLOR", requires = "trim")]
        trim_color: Option<String>,
        /// How far a channel may differ from the colour and still be trimmed, in
        /// 8-bit steps, 0 to 255 (default 0).
        #[arg(long, value_name = "N", requires = "trim")]
        trim_tolerance: Option<u8>,
        /// Write the op chain as a TOML recipe to FILE after a successful edit.
        /// An existing FILE needs --yes.
        #[arg(long)]
        save_recipe: Option<String>,
        /// The op flags in the order they were typed. Filled by [`run`] from the
        /// parsed matches; clap never sets it.
        #[arg(skip)]
        order: Vec<EditOp>,
    },

    /// Run a saved recipe over one image or a batch.
    Apply {
        #[arg(long)]
        recipe: String,
        inputs: Vec<String>,
        /// Emit the machine-readable audit report to stdout for a recipe that ends
        /// in the terminal `optimize` step (the bundled web/gallery/product flows) —
        /// the `--json` shared across `optimize`/`web`/`apply`.
        #[arg(long)]
        json: bool,
        /// Report decode/encode/total timing per image (human to stderr; folded
        /// into `--json`). Requires a terminal-`optimize` recipe.
        #[arg(long)]
        timing: bool,
    },

    /// Run a declared build: every `[[target]]` in a build manifest.
    ///
    /// FILE defaults to `./crustyimg.build.toml`. Each target binds sources (a
    /// glob / dir / path, or a list) to a recipe file, an output directory, and
    /// an optional name template. Unlike `apply`, `build` overwrites its own
    /// declared outputs without `--yes` — a build must be re-runnable. It never
    /// overwrites a file the build reads, and refuses (exit 2, nothing written)
    /// outputs that collide or resolve outside the tree.
    Build { file: Option<String> },

    /// Lint an image asset tree: report problems, with a runnable fix where one exists,
    /// and exit with a CI-friendly code. Read-only: never writes an image.
    ///
    /// Resolves PATHS via the shared source fan-out (globs/dirs/files, non-images
    /// skipped), runs the default rule set per image, and exits `0` clean · `7`
    /// on any error-severity finding · `2` usage · `3` no inputs resolved.
    Lint {
        /// Image files, directories, or globs to lint (default: the current dir).
        paths: Vec<String>,
        /// Use this config file instead of auto-discovering `.crustyimg-lint.toml`.
        #[arg(long, value_name = "PATH")]
        config: Option<String>,
        /// Ignore any discovered config; use built-in defaults + CLI flags only.
        #[arg(long)]
        no_config: bool,
        /// Only run rules matching these ids/prefixes (repeatable; ruff-style).
        #[arg(long, value_name = "PREFIX")]
        select: Vec<String>,
        /// Exclude rules matching these ids/prefixes (repeatable; ruff-style).
        #[arg(long, value_name = "PREFIX")]
        ignore: Vec<String>,
        /// Fail (exit 7) when the number of `warn` findings exceeds N.
        #[arg(long, value_name = "N")]
        max_warnings: Option<usize>,
        /// Declared intended display width; enables `dims/oversized-dimensions`.
        #[arg(long, value_name = "W")]
        max_intended_width: Option<u32>,
        /// Savings gate for "could be smaller" rules, as `BYTES:PERCENT`
        /// (default `4096:10`).
        #[arg(long, value_name = "BYTES:PERCENT")]
        savings_threshold: Option<String>,
    },

    /// Generate a shell-completion script (bash, zsh, fish, powershell, elvish) to stdout.
    Completions { shell: clap_complete::Shell },
}

/// Subcommands of the `meta` group: the container-lane metadata operations
/// (SPEC-087). Each carries the same args its old top-level verb did and
/// dispatches to the identical handler — a pure surface move, no behavior change.
///
/// `arg_required_else_help` makes a bare `meta` print this group's help (listing
/// strip/clean/copy) instead of a terse "subcommand required" error.
#[derive(Subcommand, Debug)]
pub enum MetaCommand {
    /// Remove all metadata at the container level.
    Strip { inputs: Vec<String> },

    /// Remove only GPS/location metadata.
    Clean {
        inputs: Vec<String>,
        #[arg(long)]
        gps: bool,
    },

    /// Copy EXIF and the colour profile from one JPEG onto another.
    ///
    /// Use it after an encode, which drops all metadata: `crustyimg meta copy --from <in> --to <out> -y`.
    ///
    /// All of the EXIF is copied, its GPS location and orientation tag included. An encode
    /// has already turned the image upright, so if the source was tagged as rotated, viewers
    /// turn the copy a second time. XMP and IPTC are not copied.
    Copy {
        #[arg(long)]
        from: String,
        #[arg(long)]
        to: String,
    },

    /// Write specific EXIF tags; pixels untouched.
    Set {
        inputs: Vec<String>,
        #[arg(long)]
        artist: Option<String>,
        #[arg(long)]
        copyright: Option<String>,
        #[arg(long)]
        description: Option<String>,
    },
}

// ── CliError + exit-code mapping ─────────────────────────────────────────────

/// Typed CLI error: wraps each library error module plus a `NotImplemented`
/// stub variant. The `code()` method maps each variant to the api-contract
/// exit code (DEC-007).
///
/// Only ONE place keeps the mapping — here — so unit tests catch any drift.
#[derive(Debug, thiserror::Error)]
pub enum CliError {
    /// A source-resolution error: file not found, glob empty, stdin I/O.
    #[error(transparent)]
    Source(#[from] SourceError),

    /// An image load / decode error.
    #[error(transparent)]
    Image(#[from] ImageError),

    /// An image-analysis error (SPEC-046) — only the degenerate zero-area
    /// case. Surfaced (SPEC-115) when a degenerate SVG/HEIC/RAW source has no
    /// shippable container to fall back to.
    #[error(transparent)]
    Analysis(#[from] crate::analysis::AnalysisError),

    /// A recipe parse / version / unknown-op error.
    #[error(transparent)]
    Recipe(#[from] RecipeError),

    /// A pipeline operation failed.
    #[error(transparent)]
    Operation(#[from] OperationError),

    /// A sink write error.
    #[error(transparent)]
    Sink(#[from] SinkError),

    /// The subcommand is not yet implemented (STAGE-002+ stubs).
    #[error("{0} is not yet implemented")]
    NotImplemented(&'static str),

    /// Recipe file I/O error (reading the recipe path itself).
    #[error("could not read recipe file")]
    RecipeIo(std::io::Error),

    /// A recipe step names a file (an asset param — e.g. watermark's
    /// `image`/`font`) that could not be read, resolved ONCE before any
    /// output is written (SPEC-128, Call 1/2) — a bad asset is a bad recipe,
    /// not a bad input, so this is `1` (generic runtime error), never `3`
    /// (which names the PRIMARY input) or `6` (which implies some inputs
    /// could have succeeded — an unreadable recipe-level asset dooms every
    /// input in the batch identically).
    #[error("recipe step {step} ('{op}'): could not read '{key}' file {}: {source}", quoted(.path))]
    RecipeAssetUnreadable {
        /// 0-based index of the offending step in the recipe.
        step: usize,
        /// The step's operation name.
        op: String,
        /// Which of the op's params named the unreadable file.
        key: &'static str,
        /// The path that could not be read.
        path: String,
        /// The underlying I/O failure.
        source: std::io::Error,
    },

    /// A `watermark --font` or `--image` file that could not be read (SPEC-149).
    /// Names the file; an unreadable CLI input is exit 3 (DEC-007).
    #[error("could not read {what} {}: {source}", quoted(.path))]
    WatermarkAssetUnreadable {
        /// `"font file"` or `"watermark image"`.
        what: &'static str,
        /// The path that could not be read.
        path: String,
        /// The underlying I/O failure.
        source: std::io::Error,
    },

    /// A command that reads one image file was given a folder (exit 3).
    #[error("'{0}' is a folder, not an image file")]
    InputIsAFolder(String),

    /// A build-manifest parse / version / invalid-target error (SPEC-063).
    /// Every variant is a manifest *content* error → exit 2 (usage).
    #[error(transparent)]
    Build(#[from] crate::build::BuildError),

    /// Build-manifest file I/O (including "no `crustyimg.build.toml` here").
    /// Names the path, since `build` discovers a default file (exit 3).
    #[error("could not read build manifest {path}: {source}")]
    BuildManifestIo {
        path: String,
        source: std::io::Error,
    },

    /// A build-lockfile parse / version / oversize error (SPEC-066, DEC-059).
    /// A lockfile *content* error → exit 2, like a malformed manifest.
    #[error(transparent)]
    Lock(#[from] crate::build::lock::LockError),

    /// The committed lockfile exists but could not be read (exit 3). A *missing*
    /// lockfile under `--check` is not this: it is drift → `CheckFailed`.
    #[error("could not read build lockfile {path}: {source}")]
    LockIo {
        path: String,
        source: std::io::Error,
    },

    /// The lockfile could not be written (exit 5 — an output write was refused,
    /// the same code the sink and the cache store use).
    #[error("could not write build lockfile {path}: {source}")]
    LockWrite {
        path: String,
        source: std::io::Error,
    },

    /// The build cache could not be opened or written (SPEC-064, DEC-058).
    /// Only `Cache::open` reaches here — a lookup degrades to a miss, and a
    /// failed `store` is warned about, not raised. Exit 5 (write refused);
    /// `--no-cache` is the way past it.
    #[error(transparent)]
    Cache(#[from] crate::build::cache::CacheError),

    /// One or more inputs in a multi-input batch failed (others may have
    /// succeeded). A per-failure summary is printed to stderr before this is
    /// returned. (api-contract exit code 6.)
    #[error("{failed} of {total} inputs failed")]
    PartialBatch { failed: usize, total: usize },

    /// A usage error detected at runtime (malformed WxH, multi-input without
    /// --out-dir). Mirrors clap's exit 2. Diagnostics go to stderr.
    #[error("{0}")]
    Usage(String),

    /// A perceptual scoring / quality-search failure (SPEC-016). Generic runtime
    /// error → exit 1.
    #[error(transparent)]
    Quality(#[from] QualityError),

    /// A check/gate computed successfully but was NOT satisfied — e.g. `diff
    /// --fail-under` scored below the threshold (SPEC-023, DEC-025). Mapped to exit
    /// 7, distinct from a runtime error so CI can tell "regression detected" from
    /// "couldn't run". Reusable by the future EXIF audit-linter.
    #[error("check not satisfied")]
    CheckFailed,

    /// A container-lane metadata error (`meta strip` / `meta clean --gps`, SPEC-026).
    /// `UnsupportedFormat` → exit 4; `Container`/`Exif` → exit 1 (DEC-029).
    #[error(transparent)]
    Metadata(#[from] crate::metadata::MetadataError),

    /// A recipe step writes alpha the output format can't store (a `pad`
    /// filled with `transparent` into JPEG). Checked once the format is known
    /// and before the pipeline runs; nothing is written. Exit 4, like an
    /// unsupported format. In a batch that keeps each input's format, this is
    /// that input's failure (exit 6).
    #[error(transparent)]
    UnstorableAlpha(#[from] crate::operation::UnstorableAlpha),

    /// `meta` keeps each input's own container, so it refuses, before writing
    /// anything, when the output's name (`-o`, or the `--out-dir` name
    /// template) asks for a different format: writing the source's bytes under
    /// that name would mislabel the file. Exit 4, like an unsupported format.
    #[error(
        "{input}: {via} names a {wanted} file, but meta keeps the input's own format \
         ({found}); convert it first, e.g. crustyimg convert --format {suggest}"
    )]
    MetaFormatMismatch {
        /// The input whose container differs.
        input: String,
        /// Which name asked for the format: `-o` or the name template.
        via: &'static str,
        /// The format the name asks for, e.g. `PNG`.
        wanted: String,
        /// The input's own container format, e.g. `JPEG`.
        found: String,
        /// The `--format` value that would convert it, e.g. `png`.
        suggest: String,
    },

    /// A `build --watch` setup failure: the OS filesystem watcher could not be
    /// created or a root could not be registered (SPEC-067, DEC-060). A generic
    /// runtime failure of the watch machinery → exit 1.
    #[error(transparent)]
    Watch(#[from] crate::build::watch::WatchError),

    /// A build's resolved targets would write two inputs to one output path
    /// (SPEC-065, DEC-057). A *config* error found before execution → exit 2,
    /// deliberately not the per-output partial-batch 6 (DEC-015).
    ///
    /// `output` may carry a literal `{ext}` — the output extension is only known
    /// after a decode (DEC-058), so the prepare-phase check leaves it unexpanded.
    ///
    /// Paths are quoted literally, not with `{:?}`: `Debug` escapes a Windows
    /// separator into `"a\\logo.png"`, which is not a path the user can act on.
    #[error(
        "output collision: \"{output}\" written by both \"{first}\" and \"{second}\" \
         — two inputs map to one output (disambiguate the name template, e.g. {{parent}}_{{stem}})"
    )]
    OutputCollision {
        /// The shared output path; `{ext}` is left unexpanded (pre-decode).
        output: String,
        /// The earlier of the two colliding sources.
        first: String,
        /// The later of the two colliding sources.
        second: String,
    },

    /// A build output would replace a file the build itself reads: a source, a
    /// recipe, a watermark image or font, the manifest or the lockfile. Found at
    /// planning, before anything is written → exit 2, like a malformed manifest.
    ///
    /// `what` is the clause that says which file it is and who reads it. Paths are
    /// printed with `Display`, never `{:?}`, for the same Windows reason as
    /// [`CliError::OutputCollision`].
    #[error("target #{target} would overwrite \"{output}\", {what}")]
    OutputOverlap {
        target: usize,
        output: String,
        what: String,
    },

    /// A build output would land under `.crustyimg/`, the build's own cache
    /// directory. Exit 2, nothing written.
    #[error(
        "target #{target} would write \"{output}\" inside .crustyimg/, the build's cache directory"
    )]
    OutputInCacheDir { target: usize, output: String },

    /// A target's `out` resolves outside the build tree through a link. Exit 2,
    /// nothing written.
    #[error(
        "target #{target}'s out \"{out}\" resolves outside the build tree through the link \"{link}\"; \
         build inside the tree and copy the outputs where you need them"
    )]
    OutputOutsideTree {
        target: usize,
        out: String,
        link: String,
    },
}

impl CliError {
    /// Map this error to its api-contract exit code (DEC-007, `docs/api-contract.md`).
    ///
    /// | Code | Meaning |
    /// |------|---------|
    /// | 1 | Generic runtime error |
    /// | 2 | Usage error (clap owns this; also returned by Usage/InvalidPattern) |
    /// | 3 | Input not found / unreadable |
    /// | 4 | Unsupported or undeterminable format |
    /// | 5 | Output write failed / refused |
    /// | 6 | Partial batch failure (multi-input; some/all inputs failed) |
    /// | 7 | A check/gate was not satisfied (e.g. `diff --fail-under`, DEC-025) |
    pub fn code(&self) -> u8 {
        match self {
            // Source errors
            CliError::Source(SourceError::NotFound(_)) => 3,
            CliError::Source(SourceError::NoImagesInFolder(_)) => 3,
            CliError::Source(SourceError::NoImagesMatched(_)) => 3,
            CliError::Source(SourceError::Stdin(_)) => 3,
            CliError::Source(SourceError::InvalidPattern { .. }) => 2,
            // Image errors
            CliError::Image(ImageError::Io(_)) => 3,
            CliError::Image(ImageError::Decode(_)) => 1,
            CliError::Image(ImageError::UnsupportedFormat) => 4,
            CliError::Image(ImageError::LimitsExceeded(_)) => 1,
            // A recognized format whose DECODER is feature-gated and off (HEIC
            // without `--features heic`, DEC-052) → 4, like the sink-side twin.
            CliError::Image(ImageError::CodecNotBuilt { .. }) => 4,
            // A degenerate (zero-area) image with no shippable output → generic
            // runtime error, like the analogous decode/limits failures above.
            CliError::Analysis(_) => 1,
            // Recipe / operation errors → generic runtime error
            CliError::Recipe(_) => 1,
            // A watermark the image cannot take, on one explicit input: the
            // input asked for something unusable, like a bad flag value.
            CliError::Operation(OperationError::Refused { .. }) => 2,
            CliError::Operation(_) => 1,
            // Sink errors: format/codec errors → 4; everything else → 5
            CliError::Sink(SinkError::UnsupportedExtension(_)) => 4,
            CliError::Sink(SinkError::UnknownFormat) => 4,
            CliError::Sink(SinkError::CodecNotBuilt { .. }) => 4,
            CliError::Sink(_) => 5,
            // Stub commands → generic runtime error
            CliError::NotImplemented(_) => 1,
            // Recipe file read I/O → input not found / unreadable
            CliError::RecipeIo(_) => 3,
            // An unreadable recipe ASSET (watermark's image/font) is a bad
            // recipe, not a bad input → generic runtime error, like other
            // recipe/operation errors (SPEC-128, Call 2).
            CliError::RecipeAssetUnreadable { .. } => 1,
            // The CLI's own `--font` / `--image` file: an unreadable input → 3.
            CliError::WatermarkAssetUnreadable { .. } => 3,
            // A folder where one image file is expected: the input is unusable → 3.
            CliError::InputIsAFolder(_) => 3,
            // A malformed build manifest is a usage error, like a bad flag → 2.
            // (Reading the manifest file is CliError::BuildManifestIo → 3.)
            CliError::Build(_) => 2,
            // A non-injective source→output mapping is a manifest *config* error
            // caught before execution → 2, like a malformed manifest (SPEC-065).
            CliError::OutputCollision { .. } => 2,
            // The other planning-time refusals of a build destination: a manifest
            // *config* error, found before anything is written → 2.
            CliError::OutputOverlap { .. }
            | CliError::OutputInCacheDir { .. }
            | CliError::OutputOutsideTree { .. } => 2,
            // A watcher setup failure is a generic runtime error → 1.
            CliError::Watch(_) => 1,
            CliError::BuildManifestIo { .. } => 3,
            // A malformed lockfile is a broken committed contract, not a failed
            // check → 2, like a malformed manifest (SPEC-066).
            CliError::Lock(_) => 2,
            CliError::LockIo { .. } => 3,
            CliError::LockWrite { .. } => 5,
            // The build cache could not be created/written → an output write was
            // refused → 5, the same code the sink's write failures use.
            CliError::Cache(_) => 5,
            // Partial batch failure → 6 (DEC-015)
            CliError::PartialBatch { .. } => 6,
            // Runtime usage error → 2 (mirrors clap)
            CliError::Usage(_) => 2,
            // Perceptual scoring / quality-search failure → 1 (generic runtime)
            CliError::Quality(_) => 1,
            // A check/gate was not satisfied (diff --fail-under) → 7 (DEC-025)
            CliError::CheckFailed => 7,
            // Container-lane metadata errors (SPEC-026, DEC-029):
            // unsupported format → 4; container/exif parse/rewrite → 1.
            CliError::Metadata(crate::metadata::MetadataError::UnsupportedFormat(_)) => 4,
            // `meta` cannot change the format an output name asks for → 4.
            CliError::MetaFormatMismatch { .. } => 4,
            CliError::UnstorableAlpha(_) => 4,
            CliError::Metadata(crate::metadata::MetadataError::Container(_)) => 1,
            CliError::Metadata(crate::metadata::MetadataError::Exif(_)) => 1,
        }
    }
}

/// One op flag of `edit`, for the order they were typed in.
///
/// `--auto-orient` is not here: orientation is always baked first, so the flag
/// has no position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditOp {
    /// `--resize-max`
    ResizeMax,
    /// `--invert`
    Invert,
    /// `--crop`
    Crop,
    /// `--rotate`
    Rotate,
    /// `--flip`
    Flip,
    /// `--pad`
    Pad,
    /// `--trim`
    Trim,
}

/// The op flags of an `edit` invocation, in the order they were typed.
///
/// Only flags typed on the command line count: clap also gives an index to an
/// unset flag that has a default (the `--invert` switch), and that must not
/// become a step. The position is the flag's own, wherever the input path and
/// the other flags sit and whichever spelling (`--rotate 90`, `--rotate=90`) was
/// used.
pub(crate) fn edit_op_order(m: &clap::ArgMatches) -> Vec<EditOp> {
    let known = [
        ("resize_max", EditOp::ResizeMax),
        ("invert", EditOp::Invert),
        ("crop", EditOp::Crop),
        ("rotate", EditOp::Rotate),
        ("flip", EditOp::Flip),
        ("pad", EditOp::Pad),
        ("trim", EditOp::Trim),
    ];
    let mut typed: Vec<(usize, EditOp)> = known
        .iter()
        .filter(|(id, _)| m.value_source(id) == Some(clap::parser::ValueSource::CommandLine))
        .filter_map(|(id, op)| m.index_of(id).map(|i| (i, *op)))
        .collect();
    typed.sort_by_key(|(i, _)| *i);
    typed.into_iter().map(|(_, op)| op).collect()
}

// ── Entry point ──────────────────────────────────────────────────────────────

/// Binary entry point: parse args, dispatch, map errors to `ExitCode`.
///
/// clap owns exit code 2 (usage errors) via `Cli::parse()`. This function
/// maps typed library errors to codes 1/3/4/5 and prints diagnostics to
/// stderr, keeping stdout clean for `-o -` pipe use.
pub fn run() -> ExitCode {
    // Keep the `ArgMatches`: they record the position each flag was typed at,
    // which `edit` runs its op flags in. Errors exit 2, as `Cli::parse()` does.
    let matches = Cli::command().get_matches();
    let mut cli = match Cli::from_arg_matches(&matches) {
        Ok(cli) => cli,
        Err(e) => e.format(&mut Cli::command()).exit(),
    };
    if let (Commands::Edit { order, .. }, Some(("edit", sub))) =
        (&mut cli.command, matches.subcommand())
    {
        *order = edit_op_order(sub);
    }
    logger::init(cli.global.verbose, cli.global.quiet);
    match dispatch(&cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(e.code())
        }
    }
}

/// The output flags `build` refuses that were given, one message each, in the order
/// `GlobalArgs` declares them. None of the four has a clap default, so `is_some()`
/// means the user typed the flag, whatever its value. clap does not record which
/// spelling matched, so `-o` names both (`-o/--output`), as `--help` lists it.
fn refused_build_flags(global: &GlobalArgs) -> Vec<&'static str> {
    let mut refused = Vec::new();
    if global.output.is_some() {
        refused.push(
            "build does not take -o/--output: the manifest says where a build writes; \
             set the target's out and name instead",
        );
    }
    if global.out_dir.is_some() {
        refused.push(
            "build does not take --out-dir: the manifest says where a build writes; \
             set the target's out instead",
        );
    }
    if global.name_template.is_some() {
        refused.push(
            "build does not take --name-template: the manifest names a build's outputs; \
             set the target's name instead",
        );
    }
    if global.format.is_some() {
        refused.push(
            "build does not take --format: the manifest sets a build's output format; \
             give the target's name an extension (name = \"{stem}.png\") or set format \
             in its recipe instead",
        );
    }
    refused
}

// ── Dispatch ─────────────────────────────────────────────────────────────────

/// Route the parsed CLI to its subcommand's handler.
fn dispatch(cli: &Cli) -> Result<(), CliError> {
    // A global flag a subcommand would accept and ignore is refused (exit 2) with a
    // reason: `--watch` and the build-only flags off `build`, `--keep-gps` everywhere,
    // `responsive`'s fixed names. Every row is reported, in table order (SPEC-071,
    // SPEC-149; `ergonomic-defaults`).
    let refused = global_flags::refused_global_flags(cli);
    if !refused.is_empty() {
        // `run` prefixes the first line with `error: `; the join prefixes the rest.
        return Err(CliError::Usage(refused.join("\nerror: ")));
    }

    // `build` takes its outputs from the manifest, so a global flag that would set an
    // output's path, name or format is refused rather than ignored: exit 0 with the
    // wrong output is the worse failure. This runs before the manifest, the lockfile
    // or any input is read, and ahead of both `run_build` and `run_build_watching`.
    if matches!(cli.command, Commands::Build { .. }) {
        let refused = refused_build_flags(&cli.global);
        if !refused.is_empty() {
            // `run` prefixes the first line with `error: `; the join prefixes the rest.
            return Err(CliError::Usage(refused.join("\nerror: ")));
        }
    }

    match &cli.command {
        Commands::Web {
            inputs,
            max,
            json,
            timing,
        } => run_web(inputs, *max, *json, *timing, &cli.global),
        Commands::Apply {
            recipe,
            inputs,
            json,
            timing,
        } => run_apply(recipe, inputs, *json, *timing, &cli.global),
        Commands::Build { file } => {
            if cli.global.watch {
                run_build_watching(file.as_deref(), &cli.global)
            } else {
                run_build(file.as_deref(), &cli.global)
            }
        }

        Commands::View {
            input,
            width,
            height,
        } => run_view(input, *width, *height, &cli.global),
        Commands::Info { input, exif, json } => run_info(input, *exif, *json, &cli.global),
        Commands::Diff {
            a,
            b,
            fail_under,
            json,
        } => run_diff(a, b, *fail_under, *json, &cli.global),
        Commands::Resize {
            inputs,
            max,
            exact,
            percent,
            fit,
            fill,
            cover,
        } => run_resize(
            inputs,
            &ResizeModes {
                max: *max,
                exact: exact.as_deref(),
                percent: *percent,
                fit: fit.as_deref(),
                fill: fill.as_deref(),
                cover: cover.as_deref(),
            },
            &cli.global,
        ),
        Commands::Thumbnail {
            inputs,
            size,
            square,
        } => run_thumbnail(inputs, *size, *square, &cli.global),
        Commands::Convert {
            inputs,
            format,
            max_size,
        } => run_convert(inputs, format, max_size.as_deref(), &cli.global),
        Commands::Optimize {
            inputs,
            max,
            target,
            ssim,
            max_size,
            profile,
            verify,
            explain,
            json,
            timing,
        } => run_optimize(
            inputs,
            *max,
            *target,
            *ssim,
            max_size.as_deref(),
            *profile,
            *verify,
            *explain,
            *json,
            *timing,
            &cli.global,
        ),
        Commands::Responsive {
            input,
            widths,
            formats,
            no_snippet,
        } => run_responsive(input, widths, formats.as_deref(), *no_snippet, &cli.global),
        Commands::AutoOrient { inputs } => run_auto_orient(inputs, &cli.global),
        Commands::Watermark {
            inputs,
            image,
            text,
            font,
            size,
            color,
            gravity,
            opacity,
            scale,
            margin,
            tile,
        } => run_watermark(
            inputs,
            &WatermarkSource {
                image: image.as_deref(),
                text: text.as_deref(),
                font: font.as_deref(),
                size: *size,
                color: color.as_deref(),
            },
            gravity.as_deref(),
            *opacity,
            *scale,
            *margin,
            *tile,
            &cli.global,
        ),
        Commands::Meta { command } => match command {
            MetaCommand::Strip { inputs } => run_strip(inputs, &cli.global),
            MetaCommand::Clean { inputs, gps } => run_clean(inputs, *gps, &cli.global),
            MetaCommand::Copy { from, to } => run_copy_metadata(from, to, &cli.global),
            MetaCommand::Set {
                inputs,
                artist,
                copyright,
                description,
            } => run_set(
                inputs,
                artist.clone(),
                copyright.clone(),
                description.clone(),
                &cli.global,
            ),
        },
        Commands::Edit {
            input,
            auto_orient,
            resize_max,
            crop,
            crop_gravity,
            crop_orientation,
            rotate,
            flip,
            pad,
            pad_color,
            pad_gravity,
            pad_orientation,
            trim_color,
            trim_tolerance,
            save_recipe,
            order,
            ..
        } => run_edit(
            input,
            &EditFlags {
                auto_orient: *auto_orient,
                resize_max: *resize_max,
                crop: crop.clone(),
                crop_gravity: crop_gravity.clone(),
                crop_orientation: crop_orientation.clone(),
                rotate: *rotate,
                flip: flip.clone(),
                pad: pad.clone(),
                pad_color: pad_color.clone(),
                pad_gravity: pad_gravity.clone(),
                pad_orientation: pad_orientation.clone(),
                trim_color: trim_color.clone(),
                trim_tolerance: *trim_tolerance,
                order: order.clone(),
            },
            save_recipe.as_deref(),
            &cli.global,
        ),
        Commands::Lint {
            paths,
            config,
            no_config,
            select,
            ignore,
            max_warnings,
            max_intended_width,
            savings_threshold,
        } => run_lint(
            paths,
            &LintFlags {
                config: config.as_deref(),
                no_config: *no_config,
                select,
                ignore,
                max_warnings: *max_warnings,
                max_intended_width: *max_intended_width,
                savings_threshold: savings_threshold.as_deref(),
            },
            &cli.global,
        ),
        Commands::Completions { shell } => run_completions(*shell),
    }
}

// ── Shell completions ─────────────────────────────────────────────────────────

/// Print a clap-generated completion script for `shell` to stdout (SPEC-040, DEC-039).
///
/// Reflects over the full `Cli` command tree so completions stay in sync with
/// the subcommand surface automatically. Takes no input path and touches no
/// file system — the user (or a packager) redirects the output.
fn run_completions(shell: clap_complete::Shell) -> Result<(), CliError> {
    let mut cmd = Cli::command();
    generate(shell, &mut cmd, "crustyimg", &mut std::io::stdout());
    Ok(())
}

/// A path in double quotes, with any `"` inside it escaped, so the reader can see
/// where the path ends. Only `"` is escaped: a Windows path's backslashes are shown
/// as typed (`{:?}` would double each one).
fn quoted(path: &str) -> String {
    format!("\"{}\"", path.replace('"', "\\\""))
}

// ── Unit tests ────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// `edit_op_order` returns the flags in the order typed, and leaves out a
    /// flag clap defaults without being typed (`--invert`).
    #[test]
    fn edit_op_order_follows_indices() {
        let order = |args: &[&str]| {
            let m = Cli::command()
                .try_get_matches_from(args)
                .expect("args parse");
            let (_, sub) = m.subcommand().expect("a subcommand");
            edit_op_order(sub)
        };
        assert_eq!(
            order(&[
                "crustyimg",
                "edit",
                "in",
                "--flip",
                "vertical",
                "--resize-max",
                "3",
                "--crop=1:1"
            ]),
            [EditOp::Flip, EditOp::ResizeMax, EditOp::Crop]
        );
        assert_eq!(
            order(&["crustyimg", "edit", "in", "--resize-max", "3"]),
            [EditOp::ResizeMax]
        );
        // A switch typed before the input path keeps its position, and the
        // modifiers (`--pad-color`, `--trim-tolerance`) have none.
        assert_eq!(
            order(&[
                "crustyimg",
                "edit",
                "--trim",
                "--rotate=90",
                "in",
                "--pad",
                "4:5",
                "--pad-color",
                "000000",
                "--trim-tolerance",
                "2"
            ]),
            [EditOp::Trim, EditOp::Rotate, EditOp::Pad]
        );
    }

    #[test]
    fn new_source_and_folder_errors_exit_3() {
        assert_eq!(
            CliError::Source(SourceError::NoImagesInFolder("d".into())).code(),
            3
        );
        assert_eq!(
            CliError::Source(SourceError::NoImagesMatched("d/*".into())).code(),
            3
        );
        assert_eq!(CliError::InputIsAFolder("d".into()).code(), 3);
    }

    #[test]
    fn quoted_escapes_double_quotes_only() {
        assert_eq!(quoted("a\"b"), "\"a\\\"b\"");
        assert_eq!(quoted(r"C:\d\f"), r#""C:\d\f""#);
        assert_eq!(quoted("plain"), "\"plain\"");
    }

    #[test]
    fn watermark_asset_unreadable_is_exit_3_and_names_the_file() {
        let err = CliError::WatermarkAssetUnreadable {
            what: "font file",
            path: "a b.ttf".to_owned(),
            source: std::io::Error::from(std::io::ErrorKind::NotFound),
        };
        assert_eq!(err.code(), 3);
        assert!(
            err.to_string()
                .starts_with("could not read font file \"a b.ttf\": "),
            "{err}"
        );
    }

    // ── cli_parses_global_and_apply ──────────────────────────────────────────

    #[test]
    fn cli_parses_global_and_apply() {
        let cli = Cli::try_parse_from([
            "crustyimg",
            "apply",
            "--recipe",
            "r.toml",
            "in.png",
            "-o",
            "out.png",
        ])
        .expect("should parse without error");

        // The subcommand must be the Apply variant.
        match &cli.command {
            Commands::Apply { recipe, inputs, .. } => {
                assert_eq!(recipe, "r.toml");
                assert_eq!(inputs, &["in.png"]);
            }
            other => panic!("expected Apply variant, got {other:?}"),
        }

        // The global `-o` must be captured.
        assert_eq!(cli.global.output.as_deref(), Some("out.png"));
    }

    // ── cli_unknown_subcommand_is_err ────────────────────────────────────────

    #[test]
    fn cli_unknown_subcommand_is_err() {
        let result = Cli::try_parse_from(["crustyimg", "frobnicate"]);
        assert!(
            result.is_err(),
            "expected a parse error for unknown subcommand"
        );
        let err = result.unwrap_err();
        // clap signals usage errors with exit code 2.
        assert_eq!(
            err.exit_code(),
            2,
            "clap should signal exit code 2 for usage errors"
        );
    }

    // ── exit_code_mapping_is_total ────────────────────────────────────────────

    #[test]
    fn exit_code_mapping_is_total() {
        // Source variants.
        assert_eq!(
            CliError::Source(SourceError::NotFound("x".into())).code(),
            3
        );
        assert_eq!(
            CliError::Source(SourceError::Stdin(std::io::Error::new(
                std::io::ErrorKind::BrokenPipe,
                "pipe"
            )))
            .code(),
            3
        );
        assert_eq!(
            CliError::Source(SourceError::InvalidPattern {
                pattern: "x".into(),
                reason: "bad".into()
            })
            .code(),
            2
        );

        // Image variants.
        assert_eq!(
            CliError::Image(ImageError::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "no"
            )))
            .code(),
            3
        );
        assert_eq!(CliError::Image(ImageError::Decode("bad".into())).code(), 1);
        assert_eq!(CliError::Image(ImageError::UnsupportedFormat).code(), 4);
        assert_eq!(
            CliError::Image(ImageError::LimitsExceeded("big".into())).code(),
            1
        );
        // Decode-side CodecNotBuilt (HEIC without `--features heic`) → 4 (SPEC-062).
        assert_eq!(
            CliError::Image(ImageError::CodecNotBuilt {
                codec: "HEIC",
                feature: "heic"
            })
            .code(),
            4
        );

        // Recipe error → 1.
        assert_eq!(CliError::Recipe(RecipeError::Parse("bad".into())).code(), 1);

        // Operation error → 1.
        assert_eq!(
            CliError::Operation(OperationError::Apply {
                op: "x",
                reason: "fail".into()
            })
            .code(),
            1
        );
        // A refused watermark on one explicit input → 2 (the user's input
        // asked for something the image cannot take).
        assert_eq!(
            CliError::Operation(OperationError::Refused {
                op: "watermark",
                refusal: crate::operation::Refusal::DoesNotFit {
                    mark: (50, 10),
                    margin: 0,
                    image: (24, 24),
                },
            })
            .code(),
            2
        );

        // Sink UnsupportedExtension / UnknownFormat → 4; others → 5.
        assert_eq!(
            CliError::Sink(SinkError::UnsupportedExtension("xyz".into())).code(),
            4
        );
        assert_eq!(CliError::Sink(SinkError::UnknownFormat).code(), 4);
        // CodecNotBuilt (a recognized but feature-gated codec, e.g. AVIF without
        // the feature) → exit 4 (DEC-004 / SPEC-018).
        assert_eq!(
            CliError::Sink(SinkError::CodecNotBuilt {
                codec: "avif",
                feature: "avif"
            })
            .code(),
            4
        );
        assert_eq!(
            CliError::Sink(SinkError::AlreadyExists("f".into())).code(),
            5
        );

        // NotImplemented → 1.
        assert_eq!(CliError::NotImplemented("view").code(), 1);

        // RecipeIo → 3.
        assert_eq!(
            CliError::RecipeIo(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "no recipe"
            ))
            .code(),
            3
        );

        // Build manifest: content errors → 2 (usage); reading the file → 3 (SPEC-063).
        assert_eq!(
            CliError::Build(crate::build::BuildError::UnsupportedVersion {
                found: 999,
                supported: crate::build::SUPPORTED_VERSION,
            })
            .code(),
            2
        );
        assert_eq!(
            CliError::Build(crate::build::BuildError::Parse("bad".into())).code(),
            2
        );
        assert_eq!(
            CliError::BuildManifestIo {
                path: "crustyimg.build.toml".into(),
                source: std::io::Error::new(std::io::ErrorKind::NotFound, "no manifest"),
            }
            .code(),
            3
        );

        // A `build --watch` watcher setup failure → 1 (generic runtime, SPEC-067).
        assert_eq!(
            CliError::Watch(crate::build::watch::WatchError::Watcher(
                "no backend".into()
            ))
            .code(),
            1
        );

        // The build cache: only `Cache::open` reaches the boundary → 5, the code
        // the sink's write failures use (SPEC-064; this assertion is SPEC-066's,
        // closing a gap the SPEC-064 build note wrongly believed closed).
        assert_eq!(
            CliError::Cache(crate::build::cache::CacheError::Open {
                path: ".crustyimg/cache".into(),
                source: std::io::Error::other("read-only"),
            })
            .code(),
            5
        );
        assert_eq!(
            CliError::Cache(crate::build::cache::CacheError::Io(std::io::Error::other(
                "full"
            )))
            .code(),
            5
        );

        // The build lockfile (SPEC-066): content error → 2, read → 3, write → 5.
        // A *missing* lockfile under `--check` is none of these — it is drift,
        // reported as CheckFailed → 7.
        assert_eq!(
            CliError::Lock(crate::build::lock::LockError::Parse("bad".into())).code(),
            2
        );
        assert_eq!(
            CliError::Lock(crate::build::lock::LockError::UnsupportedVersion {
                found: 999,
                supported: crate::build::lock::SUPPORTED_LOCK_VERSION,
            })
            .code(),
            2
        );
        assert_eq!(
            CliError::Lock(crate::build::lock::LockError::TooLarge {
                size: crate::build::lock::LOCK_MAX_BYTES + 1,
                max: crate::build::lock::LOCK_MAX_BYTES,
            })
            .code(),
            2
        );
        assert_eq!(
            CliError::Lock(crate::build::lock::LockError::Serialize("no".into())).code(),
            2
        );
        assert_eq!(
            CliError::LockIo {
                path: "crustyimg.build.lock".into(),
                source: std::io::Error::other("unreadable"),
            }
            .code(),
            3
        );
        assert_eq!(
            CliError::LockWrite {
                path: "crustyimg.build.lock".into(),
                source: std::io::Error::other("read-only"),
            }
            .code(),
            5
        );

        // PartialBatch → 6 (DEC-015).
        assert_eq!(
            CliError::PartialBatch {
                failed: 1,
                total: 3
            }
            .code(),
            6
        );

        // Usage → 2 (mirrors clap exit 2).
        assert_eq!(CliError::Usage("bad".into()).code(), 2);

        // Quality (scoring/search failure) → 1 (generic runtime).
        assert_eq!(
            CliError::Quality(QualityError::Score("scoring failed".into())).code(),
            1
        );

        // CheckFailed (diff --fail-under gate not met) → 7 (DEC-025).
        assert_eq!(CliError::CheckFailed.code(), 7);

        // A non-injective build is a config error → 2, not partial-batch 6 (SPEC-065).
        assert_eq!(
            CliError::OutputCollision {
                output: "dist/logo.{ext}".into(),
                first: "a/logo.png".into(),
                second: "b/logo.png".into(),
            }
            .code(),
            2
        );

        // The planning-time refusals of a build destination are config errors → 2.
        assert_eq!(
            CliError::OutputOverlap {
                target: 0,
                output: "src/a.png".into(),
                what: "which target #0 reads as a source".into(),
            }
            .code(),
            2
        );
        assert_eq!(
            CliError::OutputInCacheDir {
                target: 0,
                output: ".crustyimg/x/a.{ext}".into(),
            }
            .code(),
            2
        );
        assert_eq!(
            CliError::OutputOutsideTree {
                target: 0,
                out: "link/x".into(),
                link: "link".into(),
            }
            .code(),
            2
        );

        // Metadata variants (SPEC-026, DEC-029): unsupported format → 4; a
        // container/EXIF parse or rewrite failure → 1 (generic runtime).
        assert_eq!(
            CliError::Metadata(crate::metadata::MetadataError::UnsupportedFormat(
                "x".into()
            ))
            .code(),
            4
        );
        assert_eq!(
            CliError::Metadata(crate::metadata::MetadataError::Container(
                "bad chunk".into()
            ))
            .code(),
            1
        );
        assert_eq!(
            CliError::Metadata(crate::metadata::MetadataError::Exif("bad tag".into())).code(),
            1
        );
        // A step writing alpha the output format can't store → 4.
        assert_eq!(
            CliError::UnstorableAlpha(crate::operation::UnstorableAlpha {
                step: 0,
                op: "pad",
                introduced: crate::operation::IntroducedAlpha {
                    alpha: 0,
                    key: "color",
                    written: "transparent".into(),
                    flag: None,
                },
                format: ::image::ImageFormat::Jpeg,
            })
            .code(),
            4
        );
        // `meta` refusing an output name that asks for another format → 4.
        assert_eq!(
            CliError::MetaFormatMismatch {
                input: "in.jpg".into(),
                via: "the name template",
                wanted: "PNG".into(),
                found: "JPEG".into(),
                suggest: "png".into(),
            }
            .code(),
            4
        );
    }

    // ── SPEC-065: injective source→output ────────────────────────────────────

    #[test]
    fn output_collision_maps_to_exit_2() {
        let err = CliError::OutputCollision {
            output: "dist/logo.{ext}".into(),
            first: "a/logo.png".into(),
            second: "b/logo.png".into(),
        };
        assert_eq!(err.code(), 2);

        // The message names the shared output and both sources, and points at the fix.
        let msg = err.to_string();
        assert!(msg.contains("dist/logo.{ext}"), "{msg}");
        assert!(
            msg.contains("a/logo.png") && msg.contains("b/logo.png"),
            "{msg}"
        );
        assert!(msg.contains("{parent}_{stem}"), "{msg}");

        // Paths are quoted literally. `{:?}` would render a Windows separator as
        // `a\\logo.png` — not a path the user can copy back into the manifest.
        let windows = CliError::OutputCollision {
            output: r"dist\logo.{ext}".into(),
            first: r"a\logo.png".into(),
            second: r"b\logo.png".into(),
        };
        let msg = windows.to_string();
        assert!(msg.contains(r#""a\logo.png""#), "{msg}");
        assert!(
            !msg.contains(r"a\\logo.png"),
            "must not double-escape: {msg}"
        );
    }

    // ── SPEC-022: optimize ────────────────────────────────────────────────────

    #[test]
    fn optimize_parses_args() {
        let cli = Cli::try_parse_from([
            "crustyimg",
            "optimize",
            "a.jpg",
            "--max",
            "800",
            "-o",
            "out.jpg",
        ])
        .expect("should parse");
        match &cli.command {
            Commands::Optimize { inputs, max, .. } => {
                assert_eq!(inputs, &["a.jpg"]);
                assert_eq!(*max, Some(800));
            }
            other => panic!("expected Optimize variant, got {other:?}"),
        }
        assert_eq!(cli.global.output.as_deref(), Some("out.jpg"));
    }

    // ── SPEC-023: diff ────────────────────────────────────────────────────────

    #[test]
    fn diff_parses_args() {
        let cli =
            Cli::try_parse_from(["crustyimg", "diff", "a.png", "b.png", "--fail-under", "90"])
                .expect("should parse");
        match &cli.command {
            Commands::Diff {
                a,
                b,
                fail_under,
                json,
            } => {
                assert_eq!(a, "a.png");
                assert_eq!(b, "b.png");
                assert_eq!(*fail_under, Some(90.0));
                assert!(!*json);
            }
            other => panic!("expected Diff variant, got {other:?}"),
        }
    }

    // ── SPEC-024: responsive ──────────────────────────────────────────────────

    #[test]
    fn responsive_parses_args() {
        let cli = Cli::try_parse_from([
            "crustyimg",
            "responsive",
            "in.jpg",
            "--widths",
            "320,640",
            "--out-dir",
            "d",
            "--formats",
            "webp,jpeg",
        ])
        .expect("should parse");
        match &cli.command {
            Commands::Responsive {
                input,
                widths,
                formats,
                no_snippet,
            } => {
                assert_eq!(input, "in.jpg");
                assert_eq!(widths, "320,640");
                assert_eq!(formats.as_deref(), Some("webp,jpeg"));
                assert!(!*no_snippet);
            }
            other => panic!("expected Responsive variant, got {other:?}"),
        }
        // --out-dir is the GLOBAL flag.
        assert_eq!(cli.global.out_dir.as_deref(), Some("d"));
    }

    // ── SPEC-033 exit-code mapping for LimitsExceeded ────────────────────────

    /// A `LimitsExceeded` image error must map to exit code 1 (generic runtime
    /// error, DEC-034 / DEC-007 — same as an ordinary decode failure, distinct
    /// from format-not-found exit 4 and file-not-found exit 3).
    #[test]
    fn limits_exceeded_maps_to_exit_1() {
        assert_eq!(
            CliError::Image(ImageError::LimitsExceeded("x".into())).code(),
            1
        );
    }

    // ── refused_build_flags ──────────────────────────────────────────────────

    /// The guard reads `Option::is_some()`, which is exact only while none of the four
    /// flags has a clap default: a default would make a bare `build` look like it was
    /// given the flag. The bare-`build` row below goes red if one is added.
    #[test]
    fn refused_build_flags_lists_only_the_given_flags_in_order() {
        const OUTPUT: &str = "-o/--output: the manifest says where a build writes; set the target's out and name instead";
        const OUT_DIR: &str =
            "--out-dir: the manifest says where a build writes; set the target's out instead";
        const NAME_TEMPLATE: &str =
            "--name-template: the manifest names a build's outputs; set the target's name instead";
        const FORMAT: &str = "--format: the manifest sets a build's output format; give the target's name an extension (name = \"{stem}.png\") or set format in its recipe instead";
        let refused = |args: &[&str]| {
            let cli = Cli::try_parse_from(args).expect("should parse");
            refused_build_flags(&cli.global)
                .into_iter()
                .map(|line| {
                    line.strip_prefix("build does not take ")
                        .unwrap()
                        .to_owned()
                })
                .collect::<Vec<_>>()
        };

        let bare = Cli::try_parse_from(["crustyimg", "build"]).unwrap();
        assert!(bare.global.output.is_none());
        assert!(bare.global.out_dir.is_none());
        assert!(bare.global.name_template.is_none());
        assert!(bare.global.format.is_none());
        assert!(refused(&["crustyimg", "build"]).is_empty());

        assert_eq!(
            refused(&["crustyimg", "build", "--format", "png"]),
            [FORMAT]
        );
        assert_eq!(
            refused(&[
                "crustyimg",
                "build",
                "--format",
                "png",
                "--name-template",
                "{stem}.png",
                "--out-dir",
                "d",
                "-o",
                "x.png",
            ]),
            [OUTPUT, OUT_DIR, NAME_TEMPLATE, FORMAT]
        );
        // `build`'s own flags are not refused.
        assert!(refused(&["crustyimg", "build", "-q", "50", "--no-cache"]).is_empty());
    }
}
