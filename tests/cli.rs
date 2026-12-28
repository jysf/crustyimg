//! Integration tests for the `crustyimg` binary CLI (SPEC-007).
//!
//! All tests drive the real compiled binary via `env!("CARGO_BIN_EXE_crustyimg")`
//! and `std::process::Command`. Fixtures are generated in-memory with the `image`
//! crate — no committed binary files, no ImageMagick.
//!
//! Stdout is trimmed before string assertions to handle Windows `\r\n` line endings.

use std::io::Cursor;
use std::path::PathBuf;
use std::process::Command;

use image::{DynamicImage, ImageFormat, RgbImage};
use tempfile::TempDir;

mod common;

/// Path to the compiled binary, provided by Cargo.
const BIN: &str = env!("CARGO_BIN_EXE_crustyimg");

// ── Fixture helpers ───────────────────────────────────────────────────────────

/// Generate a tiny solid-color RGB PNG in memory and write it to `dir/name`.
/// Returns the full path.
fn write_test_png(dir: &TempDir, name: &str, w: u32, h: u32) -> PathBuf {
    let img = RgbImage::from_pixel(w, h, image::Rgb([42u8, 100u8, 200u8]));
    let dyn_img = DynamicImage::ImageRgb8(img);
    let mut buf = Cursor::new(Vec::new());
    dyn_img.write_to(&mut buf, ImageFormat::Png).unwrap();
    let path = dir.path().join(name);
    std::fs::write(&path, buf.into_inner()).unwrap();
    path
}

/// Write a minimal valid recipe TOML to `dir/name`.
fn write_recipe(dir: &TempDir, name: &str, content: &str) -> PathBuf {
    let path = dir.path().join(name);
    std::fs::write(&path, content).unwrap();
    path
}

/// Trim stdout bytes to a `String`, stripping leading/trailing whitespace
/// (handles Windows `\r\n`).
fn stdout_str(output: &std::process::Output) -> String {
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

/// Trim stderr bytes to a `String`.
fn stderr_str(output: &std::process::Output) -> String {
    String::from_utf8_lossy(&output.stderr).trim().to_owned()
}

// ── Tests ─────────────────────────────────────────────────────────────────────

/// `--help` exits 0 and lists every MVP subcommand name.
#[test]
fn help_lists_all_subcommands() {
    let output = Command::new(BIN)
        .arg("--help")
        .output()
        .expect("failed to run crustyimg --help");

    assert!(output.status.success(), "--help should exit 0");
    let stdout = stdout_str(&output);

    // Every subcommand name must appear in the help output.
    let expected = [
        "view",
        "info",
        "diff",
        "resize",
        "thumbnail",
        "convert",
        "web",
        "optimize",
        "responsive",
        "auto-orient",
        "watermark",
        // `strip`/`clean`/`copy-metadata` folded into the `meta` group (SPEC-087);
        // `set` folded into `meta set` (SPEC-089) — no longer a top-level entry.
        "meta",
        "edit",
        "apply",
        "completions",
    ];
    for name in expected {
        assert!(
            stdout.contains(name),
            "--help output should list subcommand '{name}', got:\n{stdout}"
        );
    }
}

/// `--version` exits 0 and contains the crate semver.
#[test]
fn version_prints_semver() {
    let output = Command::new(BIN)
        .arg("--version")
        .output()
        .expect("failed to run crustyimg --version");

    assert!(output.status.success(), "--version should exit 0");
    let stdout = stdout_str(&output);
    assert!(
        stdout.contains(env!("CARGO_PKG_VERSION")),
        "--version output {:?} should contain package version {}",
        stdout,
        env!("CARGO_PKG_VERSION")
    );
}

/// An unknown subcommand exits with code 2 (clap usage error).
#[test]
fn unknown_subcommand_is_usage_error() {
    let output = Command::new(BIN)
        .arg("frobnicate")
        .arg("x.png")
        .output()
        .expect("failed to run crustyimg frobnicate");

    assert_eq!(
        output.status.code(),
        Some(2),
        "unknown subcommand should exit 2"
    );
}

/// Every documented subcommand accepts `--help` and exits 0.
///
/// This proves each variant and its args are declared in clap and parse cleanly.
#[test]
fn each_subcommand_help_parses() {
    let subcommands = [
        "view",
        "info",
        "diff",
        "resize",
        "thumbnail",
        "convert",
        "optimize",
        "responsive",
        "auto-orient",
        "watermark",
        // `strip`/`clean`/`copy-metadata`/`set` now live under `meta` (SPEC-087,
        // SPEC-089); their `--help` is exercised via the group below.
        "edit",
        "apply",
    ];

    for cmd in subcommands {
        let output = Command::new(BIN)
            .arg(cmd)
            .arg("--help")
            .output()
            .unwrap_or_else(|e| panic!("failed to run crustyimg {cmd} --help: {e}"));

        assert!(
            output.status.success(),
            "crustyimg {cmd} --help should exit 0; stderr: {}",
            stderr_str(&output)
        );
    }
}

/// SPEC-086: `shrink` is REMOVED. Invoking it errors as an unknown subcommand
/// (clap usage error, exit 2) — the verb no longer exists (`web`/`optimize` own
/// its old jobs).
#[test]
fn shrink_subcommand_is_gone() {
    let output = Command::new(BIN)
        .args(["shrink", "x.png"])
        .output()
        .expect("failed to run crustyimg shrink");

    assert_eq!(
        output.status.code(),
        Some(2),
        "`shrink` should be an unknown subcommand (exit 2); stderr: {}",
        stderr_str(&output)
    );
}

/// SPEC-086: no `shrink` remains on the user-facing surface — not in the top-level
/// `--help` command list, nor in the help of the verbs that absorbed its jobs
/// (`web`/`optimize`/`convert`). A curated assertion over the real binary's help.
#[test]
fn no_shrink_references_remain() {
    // Top-level help lists the command set; `shrink` must be absent.
    let top = Command::new(BIN)
        .arg("--help")
        .output()
        .expect("failed to run crustyimg --help");
    assert!(top.status.success(), "--help should exit 0");
    assert!(
        !stdout_str(&top).contains("shrink"),
        "top-level --help must not mention `shrink`, got:\n{}",
        stdout_str(&top)
    );

    // The verbs that inherited shrink's jobs must not name it in their help either.
    for cmd in ["web", "optimize", "convert"] {
        let out = Command::new(BIN)
            .args([cmd, "--help"])
            .output()
            .unwrap_or_else(|e| panic!("failed to run crustyimg {cmd} --help: {e}"));
        assert!(out.status.success(), "{cmd} --help should exit 0");
        assert!(
            !stdout_str(&out).contains("shrink"),
            "`{cmd} --help` must not mention `shrink`, got:\n{}",
            stdout_str(&out)
        );
    }
}

// ── SPEC-087: metadata verbs folded into the `meta` group ─────────────────────

/// SPEC-087: the top-level metadata verbs `strip`/`clean`/`copy-metadata` are
/// GONE — folded into the `meta` group (`meta strip`/`meta clean`/`meta copy`),
/// a hard cutover with no aliases. At top level they now error as unknown
/// subcommands (clap usage error, exit 2).
#[test]
fn top_level_metadata_verbs_are_gone() {
    for verb in ["strip", "clean", "copy-metadata"] {
        let output = Command::new(BIN)
            .args([verb, "x.png"])
            .output()
            .unwrap_or_else(|e| panic!("failed to run crustyimg {verb}: {e}"));
        assert_eq!(
            output.status.code(),
            Some(2),
            "`{verb}` should be an unknown top-level subcommand (exit 2); stderr: {}",
            stderr_str(&output)
        );
    }
}

/// SPEC-089: the top-level `set` verb is GONE — folded into `meta set`
/// (hard cutover, no alias). At top level it now errors as an unknown
/// subcommand (clap usage error, exit 2).
#[test]
fn top_level_set_is_gone() {
    let output = Command::new(BIN)
        .args(["set", "x.png", "--artist", "A"])
        .output()
        .expect("failed to run crustyimg set");
    assert_eq!(
        output.status.code(),
        Some(2),
        "`set` should be an unknown top-level subcommand (exit 2); stderr: {}",
        stderr_str(&output)
    );
}

/// SPEC-087 / SPEC-089: `meta` with no subcommand prints help listing its four
/// subcommands (`strip`/`clean`/`copy`/`set`).
#[test]
fn meta_bare_lists_four_subcommands() {
    let output = Command::new(BIN)
        .arg("meta")
        .output()
        .expect("failed to run crustyimg meta");
    // With `arg_required_else_help`, clap prints the group help; whichever stream
    // it lands on, the four subcommand names must appear.
    let combined = format!("{}\n{}", stdout_str(&output), stderr_str(&output));
    for sub in ["strip", "clean", "copy", "set"] {
        assert!(
            combined.contains(sub),
            "`meta` (no subcommand) should list subcommand '{sub}', got:\n{combined}"
        );
    }
}

/// SPEC-087 / SPEC-089: each `meta` subcommand (`strip`/`clean`/`copy`/`set`)
/// accepts `--help` and exits 0 — proving each variant and its args are
/// declared in clap.
#[test]
fn meta_subcommand_help_parses() {
    for sub in ["strip", "clean", "copy", "set"] {
        let output = Command::new(BIN)
            .args(["meta", sub, "--help"])
            .output()
            .unwrap_or_else(|e| panic!("failed to run crustyimg meta {sub} --help: {e}"));
        assert!(
            output.status.success(),
            "crustyimg meta {sub} --help should exit 0; stderr: {}",
            stderr_str(&output)
        );
    }
}

/// SPEC-087 / DEC-017: `auto-orient` bakes orientation into pixels — it is an
/// image op, NOT a metadata verb — so it stays TOP-LEVEL and is NOT folded into
/// `meta`.
#[test]
fn auto_orient_still_top_level() {
    // Top-level `auto-orient --help` still parses (exit 0).
    let top = Command::new(BIN)
        .args(["auto-orient", "--help"])
        .output()
        .expect("failed to run crustyimg auto-orient --help");
    assert!(
        top.status.success(),
        "`auto-orient` must remain a top-level subcommand; stderr: {}",
        stderr_str(&top)
    );
    // ...and it is NOT reachable as a `meta` subcommand (unknown → exit 2).
    let under_meta = Command::new(BIN)
        .args(["meta", "auto-orient", "--help"])
        .output()
        .expect("failed to run crustyimg meta auto-orient --help");
    assert_eq!(
        under_meta.status.code(),
        Some(2),
        "`auto-orient` must NOT be a `meta` subcommand; stderr: {}",
        stderr_str(&under_meta)
    );
}

/// `apply --recipe r.toml in.png -o out.png` runs end-to-end:
/// exits 0, writes a non-empty decodable output image.
#[test]
fn apply_recipe_runs_end_to_end() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_png(&dir, "in.png", 4, 4);
    let recipe_path = write_recipe(
        &dir,
        "r.toml",
        "version = \"1\"\n[[step]]\nop = \"invert\"\n",
    );
    let out_path = dir.path().join("out.png");

    let output = Command::new(BIN)
        .args([
            "apply",
            "--recipe",
            recipe_path.to_str().unwrap(),
            in_path.to_str().unwrap(),
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run apply");

    assert_eq!(
        output.status.code(),
        Some(0),
        "apply should exit 0; stderr: {}",
        stderr_str(&output)
    );
    assert!(out_path.exists(), "output file should have been created");
    let metadata = std::fs::metadata(&out_path).unwrap();
    assert!(metadata.len() > 0, "output file should be non-empty");

    // The output must be a decodable image with the same dimensions.
    let decoded = image::open(&out_path).expect("output should be a decodable image");
    assert_eq!(decoded.width(), 4, "output width should match input");
    assert_eq!(decoded.height(), 4, "output height should match input");
}

/// `apply --recipe r.toml in.png -o -` writes only encoded bytes to stdout
/// (no diagnostics mixed in); stdout decodes as a valid image.
#[test]
fn apply_to_stdout_keeps_stdout_clean() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_png(&dir, "in.png", 4, 4);
    let recipe_path = write_recipe(
        &dir,
        "r.toml",
        "version = \"1\"\n[[step]]\nop = \"invert\"\n",
    );

    let output = Command::new(BIN)
        .args([
            "apply",
            "--recipe",
            recipe_path.to_str().unwrap(),
            in_path.to_str().unwrap(),
            "-o",
            "-",
            "--format",
            "png",
        ])
        .output()
        .expect("failed to run apply stdout");

    assert_eq!(
        output.status.code(),
        Some(0),
        "apply -o - should exit 0; stderr: {}",
        stderr_str(&output)
    );

    // stdout must be ONLY the encoded image bytes — decodable as PNG.
    let decoded = image::load_from_memory(&output.stdout)
        .expect("stdout bytes should decode as a valid image");
    assert_eq!(decoded.width(), 4);
    assert_eq!(decoded.height(), 4);
}

/// `edit` without any op flag exits 2 (usage error: "requires at least one
/// operation flag"). SPEC-032 wired `edit`; no commands remain as stubs.
///
/// (resize is now real — SPEC-011; thumbnail is now real — SPEC-012;
/// convert is now real — SPEC-014; auto-orient is now real — SPEC-015;
/// watermark is now real — SPEC-029; edit is now real — SPEC-032.
/// `shrink` was wired in SPEC-013 and removed in SPEC-086 — `web`/`optimize`.)
#[test]
fn stub_command_returns_not_implemented() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_png(&dir, "in.png", 4, 4);

    let output = Command::new(BIN)
        .args(["edit", in_path.to_str().unwrap()])
        .output()
        .expect("failed to run edit");

    assert_eq!(
        output.status.code(),
        Some(2),
        "edit without op flags must exit 2 (usage error)"
    );
    let stderr = stderr_str(&output);
    assert!(
        stderr.contains("requires at least one operation flag"),
        "stderr should contain 'requires at least one operation flag', got: {stderr}"
    );
}

// ── SPEC-015 auto-orient integration tests ────────────────────────────────────

/// `auto-orient` on a JPEG with Orientation=6 rotates the pixels (4×2 →
/// 2×4) and the re-encoded output carries no EXIF (`info --json` reports
/// `"has_exif":false`).
#[test]
fn auto_orient_cli_rotates_and_clears_tag() {
    let dir = tempfile::tempdir().expect("tempdir");

    // Write a 4×2 JPEG with Orientation=6 (Rotate90).
    let jpg_bytes = common::jpeg_with_orientation(4, 2, 6);
    let in_path = dir.path().join("in.jpg");
    std::fs::write(&in_path, &jpg_bytes).unwrap();

    let out_path = dir.path().join("out.jpg");

    // Run auto-orient.
    let output = Command::new(BIN)
        .args([
            "auto-orient",
            in_path.to_str().unwrap(),
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run auto-orient");

    assert_eq!(
        output.status.code(),
        Some(0),
        "auto-orient should exit 0; stderr: {}",
        stderr_str(&output)
    );

    // Verify output dimensions are rotated: 4×2 → 2×4.
    let decoded = image::open(&out_path).expect("output should be a decodable JPEG");
    assert_eq!(
        decoded.width(),
        2,
        "auto-orient rotate90: width should be 2"
    );
    assert_eq!(
        decoded.height(),
        4,
        "auto-orient rotate90: height should be 4"
    );

    // Run `info --json` on the output and assert has_exif:false.
    let info_output = Command::new(BIN)
        .args(["info", out_path.to_str().unwrap(), "--json"])
        .output()
        .expect("failed to run info");

    let info_stdout = stdout_str(&info_output);
    assert!(
        info_stdout.contains("\"has_exif\":false"),
        "output JPEG should have no EXIF after auto-orient; got: {info_stdout}"
    );
}

/// `auto-orient` on a plain PNG (no EXIF) exits 0 with unchanged dimensions.
#[test]
fn auto_orient_cli_noop_without_exif() {
    let dir = tempfile::tempdir().expect("tempdir");

    let png_bytes = common::solid_png(8, 4, [100, 150, 200]);
    let in_path = dir.path().join("in.png");
    std::fs::write(&in_path, &png_bytes).unwrap();

    let out_path = dir.path().join("out.png");

    let output = Command::new(BIN)
        .args([
            "auto-orient",
            in_path.to_str().unwrap(),
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run auto-orient noop");

    assert_eq!(
        output.status.code(),
        Some(0),
        "auto-orient on no-EXIF PNG should exit 0; stderr: {}",
        stderr_str(&output)
    );

    let decoded = image::open(&out_path).expect("output should be decodable");
    assert_eq!(decoded.width(), 8, "no-op auto-orient: width unchanged");
    assert_eq!(decoded.height(), 4, "no-op auto-orient: height unchanged");
}

/// Multi-input `auto-orient` with `--out-dir` rotates all inputs and writes
/// them as JPEG files to the output directory.
#[test]
fn auto_orient_cli_multi_input_fan_out() {
    let dir = tempfile::tempdir().expect("tempdir");
    let out_dir = dir.path().join("out");
    std::fs::create_dir(&out_dir).unwrap();

    // Two 4×2 JPEGs with Orientation=6.
    let jpg_bytes = common::jpeg_with_orientation(4, 2, 6);
    let in_a = dir.path().join("a.jpg");
    let in_b = dir.path().join("b.jpg");
    std::fs::write(&in_a, &jpg_bytes).unwrap();
    std::fs::write(&in_b, &jpg_bytes).unwrap();

    let output = Command::new(BIN)
        .args([
            "auto-orient",
            in_a.to_str().unwrap(),
            in_b.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run auto-orient multi");

    assert_eq!(
        output.status.code(),
        Some(0),
        "auto-orient multi-input should exit 0; stderr: {}",
        stderr_str(&output)
    );

    // Both outputs should be 2×4 JPEG.
    for name in &["a.jpg", "b.jpg"] {
        let out_path = out_dir.join(name);
        assert!(out_path.exists(), "{name} should exist in out-dir");
        let decoded = image::open(&out_path).expect("output should be decodable");
        assert_eq!(
            decoded.width(),
            2,
            "{name}: width should be 2 after rotate90"
        );
        assert_eq!(
            decoded.height(),
            4,
            "{name}: height should be 4 after rotate90"
        );
    }
}

/// `auto-orient` with a missing input file exits 3.
#[test]
fn auto_orient_cli_missing_input_exits_3() {
    let dir = tempfile::tempdir().expect("tempdir");
    let missing = dir.path().join("nope.jpg");
    let out_path = dir.path().join("out.jpg");

    let output = Command::new(BIN)
        .args([
            "auto-orient",
            missing.to_str().unwrap(),
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run auto-orient with missing input");

    assert_eq!(
        output.status.code(),
        Some(3),
        "auto-orient with missing input should exit 3"
    );
}

/// `auto-orient` with multiple inputs but no `--out-dir` exits 2 and the
/// stderr mentions `out-dir`.
#[test]
fn auto_orient_cli_multi_without_out_dir_is_usage_error() {
    let dir = tempfile::tempdir().expect("tempdir");

    let jpg_bytes = common::jpeg_with_orientation(4, 2, 6);
    let in_a = dir.path().join("a.jpg");
    let in_b = dir.path().join("b.jpg");
    std::fs::write(&in_a, &jpg_bytes).unwrap();
    std::fs::write(&in_b, &jpg_bytes).unwrap();

    let output = Command::new(BIN)
        .args([
            "auto-orient",
            in_a.to_str().unwrap(),
            in_b.to_str().unwrap(),
            // No --out-dir
        ])
        .output()
        .expect("failed to run auto-orient without out-dir");

    assert_eq!(
        output.status.code(),
        Some(2),
        "auto-orient multi without --out-dir should exit 2"
    );
    let stderr = stderr_str(&output);
    assert!(
        stderr.to_ascii_lowercase().contains("out-dir"),
        "stderr should mention 'out-dir'; got: {stderr}"
    );
}

/// `apply` with a missing input file exits 3 (input not found).
#[test]
fn apply_missing_input_exits_3() {
    let dir = tempfile::tempdir().expect("tempdir");
    let recipe_path = write_recipe(
        &dir,
        "r.toml",
        "version = \"1\"\n[[step]]\nop = \"invert\"\n",
    );
    let out_path = dir.path().join("out.png");
    let missing = dir.path().join("nope.png");

    let output = Command::new(BIN)
        .args([
            "apply",
            "--recipe",
            recipe_path.to_str().unwrap(),
            missing.to_str().unwrap(),
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run apply");

    assert_eq!(
        output.status.code(),
        Some(3),
        "missing input should exit 3; stderr: {}",
        stderr_str(&output)
    );
}

// ── SPEC-008 view tests ───────────────────────────────────────────────────────

/// `view <png>` with a piped (non-tty) stdout exits 5 and reports a
/// terminal/tty requirement on stderr; stdout must be empty (no image bytes).
#[test]
fn view_non_tty_refuses_exit_5() {
    let dir = tempfile::tempdir().expect("tempdir");
    let png = write_test_png(&dir, "view_input.png", 4, 4);

    let output = Command::new(BIN)
        .args(["view", png.to_str().unwrap()])
        .output()
        .expect("failed to run view");

    assert_eq!(
        output.status.code(),
        Some(5),
        "view on non-tty should exit 5; stderr: {}",
        stderr_str(&output)
    );
    let stderr = stderr_str(&output).to_ascii_lowercase();
    assert!(
        stderr.contains("tty") || stderr.contains("terminal"),
        "stderr should mention tty or terminal requirement, got: {stderr}"
    );
    assert!(
        output.stdout.is_empty(),
        "stdout must be empty — no image bytes should leak on non-tty"
    );
}

/// `view <missing>` exits 3 (input not found).
#[test]
fn view_missing_input_exits_3() {
    let dir = tempfile::tempdir().expect("tempdir");
    let missing = dir.path().join("nope.png");

    let output = Command::new(BIN)
        .args(["view", missing.to_str().unwrap()])
        .output()
        .expect("failed to run view missing");

    assert_eq!(
        output.status.code(),
        Some(3),
        "view of missing file should exit 3; stderr: {}",
        stderr_str(&output)
    );
}

/// `view <dir>` resolves the first image in the directory and reaches the
/// non-tty refusal (exit 5). This pins the MVP "display the first resolved
/// input" decision and confirms no panic / usage error on a directory input.
#[test]
fn view_directory_uses_first_input() {
    let dir = tempfile::tempdir().expect("tempdir");
    // Write exactly one PNG into the dir so source::resolve finds it.
    write_test_png(&dir, "only.png", 4, 4);

    let output = Command::new(BIN)
        .args(["view", dir.path().to_str().unwrap()])
        .output()
        .expect("failed to run view on directory");

    assert_eq!(
        output.status.code(),
        Some(5),
        "view on directory should resolve first image and exit 5 on non-tty; \
         stderr: {}",
        stderr_str(&output)
    );
}

/// `view --width 80 <png>` parses --width and, under non-tty, still exits 5.
/// Proves the flag is wired into the Sink without changing the tty-refusal behavior.
#[test]
fn view_width_flag_still_refuses_non_tty() {
    let dir = tempfile::tempdir().expect("tempdir");
    let png = write_test_png(&dir, "sized.png", 4, 4);

    let output = Command::new(BIN)
        .args(["view", "--width", "80", png.to_str().unwrap()])
        .output()
        .expect("failed to run view --width");

    assert_eq!(
        output.status.code(),
        Some(5),
        "view --width on non-tty should exit 5; stderr: {}",
        stderr_str(&output)
    );
    let stderr = stderr_str(&output).to_ascii_lowercase();
    assert!(
        stderr.contains("tty") || stderr.contains("terminal"),
        "stderr should mention tty or terminal requirement, got: {stderr}"
    );
}

/// `apply` with a recipe whose version is not "1" exits 1 (generic runtime error).
#[test]
fn apply_bad_recipe_version_exits_1() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_png(&dir, "in.png", 4, 4);
    let recipe_path = write_recipe(&dir, "bad.toml", "version = \"999\"\n");
    let out_path = dir.path().join("out.png");

    let output = Command::new(BIN)
        .args([
            "apply",
            "--recipe",
            recipe_path.to_str().unwrap(),
            in_path.to_str().unwrap(),
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run apply");

    assert_eq!(
        output.status.code(),
        Some(1),
        "bad recipe version should exit 1; stderr: {}",
        stderr_str(&output)
    );
}

// ── SPEC-009 info tests ───────────────────────────────────────────────────────

/// `info <png>` exits 0 and reports core facts on stdout (human output).
///
/// AC1: dimensions (8x8), format label (png), color-type label (rgb8), and
/// both an `icc` and an `exif` presence line appear on stdout; stderr is empty.
#[test]
fn info_human_output_reports_core_facts() {
    let dir = tempfile::tempdir().expect("tempdir");
    let png = write_test_png(&dir, "info_human.png", 8, 8);

    let output = Command::new(BIN)
        .args(["info", png.to_str().unwrap()])
        .output()
        .expect("failed to run info");

    assert_eq!(
        output.status.code(),
        Some(0),
        "info should exit 0; stderr: {}",
        stderr_str(&output)
    );
    let stdout = stdout_str(&output).to_ascii_lowercase();
    assert!(
        stdout.contains("8x8"),
        "stdout should contain '8x8': {stdout}"
    );
    assert!(
        stdout.contains("png"),
        "stdout should contain 'png': {stdout}"
    );
    assert!(
        stdout.contains("rgb8"),
        "stdout should contain 'rgb8': {stdout}"
    );
    assert!(
        stdout.contains("icc"),
        "stdout should contain 'icc': {stdout}"
    );
    assert!(
        stdout.contains("exif"),
        "stdout should contain 'exif': {stdout}"
    );
    assert!(
        output.stderr.is_empty(),
        "stderr must be empty on success, got: {}",
        stderr_str(&output)
    );
}

/// `info --json <png>` exits 0; stdout is valid JSON with all documented fields.
///
/// AC2: single JSON object; width/height/format/color_type/bit_depth/has_alpha/
/// has_icc/has_exif are correct; file_size_bytes > 0; decoded_bytes > 0;
/// the `exif` key is absent (no --exif); stderr is empty.
#[test]
fn info_json_is_parseable_and_complete() {
    let dir = tempfile::tempdir().expect("tempdir");
    let png = write_test_png(&dir, "info_json.png", 8, 8);

    let output = Command::new(BIN)
        .args(["info", "--json", png.to_str().unwrap()])
        .output()
        .expect("failed to run info --json");

    assert_eq!(
        output.status.code(),
        Some(0),
        "info --json should exit 0; stderr: {}",
        stderr_str(&output)
    );
    assert!(
        output.stderr.is_empty(),
        "stderr must be empty on --json success, got: {}",
        stderr_str(&output)
    );

    let obj: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("stdout must parse as JSON");
    assert!(obj.is_object(), "JSON output must be an object");
    assert_eq!(obj["width"], 8u64, "width must be 8");
    assert_eq!(obj["height"], 8u64, "height must be 8");
    assert_eq!(obj["format"], "png", "format must be 'png'");
    assert_eq!(obj["color_type"], "rgb8", "color_type must be 'rgb8'");
    assert_eq!(obj["bit_depth"], 8u64, "bit_depth must be 8");
    assert_eq!(obj["has_alpha"], false, "has_alpha must be false");
    assert_eq!(obj["has_icc"], false, "has_icc must be false");
    assert_eq!(obj["has_exif"], false, "has_exif must be false");
    assert!(
        obj["file_size_bytes"].as_u64().unwrap_or(0) > 0,
        "file_size_bytes must be > 0"
    );
    assert!(
        obj["decoded_bytes"].as_u64().unwrap_or(0) > 0,
        "decoded_bytes must be > 0"
    );
    assert!(
        obj.get("exif").is_none(),
        "exif key must be absent when --exif not passed"
    );
}

/// `info --json --exif <plain png>` exits 0; `exif` is an empty array.
///
/// AC3: no EXIF in the PNG → empty array (not an error); has_exif is false.
#[test]
fn info_json_exif_empty_array_on_plain_png() {
    let dir = tempfile::tempdir().expect("tempdir");
    let png = write_test_png(&dir, "info_json_exif.png", 8, 8);

    let output = Command::new(BIN)
        .args(["info", "--json", "--exif", png.to_str().unwrap()])
        .output()
        .expect("failed to run info --json --exif");

    assert_eq!(
        output.status.code(),
        Some(0),
        "info --json --exif on plain PNG should exit 0; stderr: {}",
        stderr_str(&output)
    );

    let obj: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("stdout must parse as JSON");
    assert!(
        obj["exif"].as_array().unwrap().is_empty(),
        "exif must be an empty array for a plain PNG"
    );
    assert_eq!(
        obj["has_exif"], false,
        "has_exif must be false for plain PNG"
    );
}

/// `info --exif <plain png>` (no --json) exits 0 and reports no EXIF gracefully.
///
/// AC5: stdout contains "exif" and indicates absence ("no" or "(none)").
#[test]
fn info_exif_on_plain_png_reports_none() {
    let dir = tempfile::tempdir().expect("tempdir");
    let png = write_test_png(&dir, "info_exif_none.png", 8, 8);

    let output = Command::new(BIN)
        .args(["info", "--exif", png.to_str().unwrap()])
        .output()
        .expect("failed to run info --exif on plain PNG");

    assert_eq!(
        output.status.code(),
        Some(0),
        "info --exif on plain PNG should exit 0; stderr: {}",
        stderr_str(&output)
    );
    let stdout = stdout_str(&output).to_ascii_lowercase();
    assert!(
        stdout.contains("exif"),
        "stdout should contain 'exif': {stdout}"
    );
    // Must indicate absence: "exif: no" line OR "(none)" in the tag block.
    let has_no = stdout.contains("exif:       no") || stdout.contains("(none)");
    assert!(
        has_no,
        "stdout should indicate no EXIF ('no' on exif line or '(none)'): {stdout}"
    );
}

// ── SPEC-011 resize integration tests ────────────────────────────────────────

/// Generate a small gradient JPEG in memory and write it to `dir/name`.
/// Returns the full path. Mirrors `write_test_png` for JPEG fixtures.
fn write_test_jpeg(dir: &TempDir, name: &str, w: u32, h: u32) -> PathBuf {
    use image::RgbImage;

    // Simple horizontal gradient so the image is non-trivial.
    let img = RgbImage::from_fn(w, h, |x, _y| {
        image::Rgb([(x * 255 / w.max(1)) as u8, 100u8, 150u8])
    });
    let dyn_img = image::DynamicImage::ImageRgb8(img);
    let mut buf = std::io::Cursor::new(Vec::new());
    dyn_img.write_to(&mut buf, ImageFormat::Jpeg).unwrap();
    let path = dir.path().join(name);
    std::fs::write(&path, buf.into_inner()).unwrap();
    path
}

/// `resize <png> --max 20 -o out.png` exits 0; output decodes to 20×10
/// (long edge == 20, aspect preserved from a 100×50 source). (AC1)
#[test]
fn resize_max_single_input_writes_scaled() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_png(&dir, "in.png", 100, 50);
    let out_path = dir.path().join("out.png");

    let output = Command::new(BIN)
        .args([
            "resize",
            in_path.to_str().unwrap(),
            "--max",
            "20",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run resize --max");

    assert_eq!(
        output.status.code(),
        Some(0),
        "resize --max should exit 0; stderr: {}",
        stderr_str(&output)
    );
    assert!(out_path.exists(), "output file should exist");
    let decoded = image::open(&out_path).expect("output should be decodable");
    // Long edge must be 20; short edge must be 10 (aspect preserved).
    assert_eq!(decoded.width(), 20, "width should be 20 (long edge)");
    assert_eq!(
        decoded.height(),
        10,
        "height should be 10 (aspect preserved)"
    );
}

/// `resize <png> --exact 33x77 -o out.png` exits 0; output is exactly 33×77. (AC2)
#[test]
fn resize_exact_single_input_exact_dims() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_png(&dir, "in.png", 100, 50);
    let out_path = dir.path().join("out.png");

    let output = Command::new(BIN)
        .args([
            "resize",
            in_path.to_str().unwrap(),
            "--exact",
            "33x77",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run resize --exact");

    assert_eq!(
        output.status.code(),
        Some(0),
        "resize --exact should exit 0; stderr: {}",
        stderr_str(&output)
    );
    assert!(out_path.exists(), "output file should exist");
    let decoded = image::open(&out_path).expect("output should be decodable");
    assert_eq!(decoded.width(), 33, "width should be exactly 33");
    assert_eq!(decoded.height(), 77, "height should be exactly 77");
}

/// Multi-input `resize a.png b.jpg --max 20 --out-dir D` exits 0; each output
/// exists in D scaled to the expected dims AND preserves the source format
/// (a.png stays PNG, b.jpg stays JPEG). (AC3, DEC-015)
#[test]
fn resize_multi_input_fan_out_preserves_format() {
    let dir = tempfile::tempdir().expect("tempdir");
    let out_dir = tempfile::tempdir().expect("out tempdir");

    let png_path = write_test_png(&dir, "a.png", 100, 50);
    let jpg_path = write_test_jpeg(&dir, "b.jpg", 100, 50);

    let output = Command::new(BIN)
        .args([
            "resize",
            png_path.to_str().unwrap(),
            jpg_path.to_str().unwrap(),
            "--max",
            "20",
            "--out-dir",
            out_dir.path().to_str().unwrap(),
        ])
        .output()
        .expect("failed to run resize multi-input");

    assert_eq!(
        output.status.code(),
        Some(0),
        "resize multi-input should exit 0; stderr: {}",
        stderr_str(&output)
    );

    // a.png → out_dir/a.png, scaled 20×10, and must decode as PNG.
    let out_png = out_dir.path().join("a.png");
    assert!(out_png.exists(), "a.png output should exist in out-dir");
    let decoded_png = image::open(&out_png).expect("a.png output should be decodable");
    assert_eq!(decoded_png.width(), 20, "a.png output width should be 20");
    assert_eq!(decoded_png.height(), 10, "a.png output height should be 10");
    // Verify format is actually PNG by reading the magic bytes.
    let png_bytes = std::fs::read(&out_png).unwrap();
    assert_eq!(
        &png_bytes[..4],
        b"\x89PNG",
        "a.png output should be PNG format"
    );

    // b.jpg → out_dir/b.jpg, scaled 20×10, and must decode as JPEG.
    let out_jpg = out_dir.path().join("b.jpg");
    assert!(out_jpg.exists(), "b.jpg output should exist in out-dir");
    let decoded_jpg = image::open(&out_jpg).expect("b.jpg output should be decodable");
    assert_eq!(decoded_jpg.width(), 20, "b.jpg output width should be 20");
    assert_eq!(decoded_jpg.height(), 10, "b.jpg output height should be 10");
    // JPEG magic: starts with FF D8.
    let jpg_bytes = std::fs::read(&out_jpg).unwrap();
    assert_eq!(
        &jpg_bytes[..2],
        b"\xFF\xD8",
        "b.jpg output should be JPEG format"
    );
}

/// `resize <jpg> --max 20 --format png -o out.png` exits 0; output is PNG
/// (--format override wins over source JPEG format). (AC11)
#[test]
fn resize_format_override_changes_format() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_jpeg(&dir, "in.jpg", 100, 50);
    let out_path = dir.path().join("out.png");

    let output = Command::new(BIN)
        .args([
            "resize",
            in_path.to_str().unwrap(),
            "--max",
            "20",
            "--format",
            "png",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run resize --format png");

    assert_eq!(
        output.status.code(),
        Some(0),
        "resize --format png should exit 0; stderr: {}",
        stderr_str(&output)
    );
    assert!(out_path.exists(), "output file should exist");
    // Verify format is PNG by magic bytes.
    let bytes = std::fs::read(&out_path).unwrap();
    assert_eq!(&bytes[..4], b"\x89PNG", "output should be PNG format");
}

/// `resize <png>` (no mode flag) → exit 2 (clap ArgGroup required). (AC4)
#[test]
fn resize_no_mode_is_usage_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_png(&dir, "in.png", 4, 4);
    let out_path = dir.path().join("out.png");

    let output = Command::new(BIN)
        .args([
            "resize",
            in_path.to_str().unwrap(),
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run resize no-mode");

    assert_eq!(
        output.status.code(),
        Some(2),
        "resize with no mode flag should exit 2"
    );
    assert!(
        !out_path.exists(),
        "output must not be created on usage error"
    );
}

/// `resize <png> --max 20 --exact 10x10` → exit 2 (two mode flags conflict). (AC5)
#[test]
fn resize_two_modes_is_usage_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_png(&dir, "in.png", 4, 4);
    let out_path = dir.path().join("out.png");

    let output = Command::new(BIN)
        .args([
            "resize",
            in_path.to_str().unwrap(),
            "--max",
            "20",
            "--exact",
            "10x10",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run resize two-modes");

    assert_eq!(
        output.status.code(),
        Some(2),
        "resize with two mode flags should exit 2"
    );
}

/// `resize <png> --exact abc` and `resize <png> --exact 800x` → exit 2
/// (malformed WxH string). (AC6)
#[test]
fn resize_bad_wxh_is_usage_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_png(&dir, "in.png", 4, 4);
    let out_path = dir.path().join("out.png");

    // --exact abc: no 'x' separator.
    let output = Command::new(BIN)
        .args([
            "resize",
            in_path.to_str().unwrap(),
            "--exact",
            "abc",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run resize --exact abc");

    assert_eq!(
        output.status.code(),
        Some(2),
        "resize --exact abc should exit 2"
    );

    // --exact 800x: missing height.
    let output2 = Command::new(BIN)
        .args([
            "resize",
            in_path.to_str().unwrap(),
            "--exact",
            "800x",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run resize --exact 800x");

    assert_eq!(
        output2.status.code(),
        Some(2),
        "resize --exact 800x should exit 2"
    );
}

/// `resize <missing.png> --max 20 -o out.png` → exit 3. (AC7)
#[test]
fn resize_missing_input_exits_3() {
    let dir = tempfile::tempdir().expect("tempdir");
    let missing = dir.path().join("missing.png");
    let out_path = dir.path().join("out.png");

    let output = Command::new(BIN)
        .args([
            "resize",
            missing.to_str().unwrap(),
            "--max",
            "20",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run resize missing");

    assert_eq!(
        output.status.code(),
        Some(3),
        "resize of missing file should exit 3; stderr: {}",
        stderr_str(&output)
    );
}

/// Batch of one valid PNG + one `.png` file with garbage bytes → `--max 20
/// --out-dir D` → exit 6; the valid input's output IS written and decodes;
/// stderr mentions the failing file. (AC8)
#[test]
fn resize_partial_batch_exits_6() {
    let dir = tempfile::tempdir().expect("tempdir");
    let out_dir = tempfile::tempdir().expect("out tempdir");

    let good_path = write_test_png(&dir, "good.png", 100, 50);
    // Write garbage bytes to a .png path (undecodable).
    let bad_path = dir.path().join("bad.png");
    std::fs::write(&bad_path, b"this is not an image at all").unwrap();

    let output = Command::new(BIN)
        .args([
            "resize",
            good_path.to_str().unwrap(),
            bad_path.to_str().unwrap(),
            "--max",
            "20",
            "--out-dir",
            out_dir.path().to_str().unwrap(),
        ])
        .output()
        .expect("failed to run resize partial batch");

    assert_eq!(
        output.status.code(),
        Some(6),
        "partial batch should exit 6; stderr: {}",
        stderr_str(&output)
    );

    // The valid input's output must exist and decode.
    let good_out = out_dir.path().join("good.png");
    assert!(
        good_out.exists(),
        "valid input's output should still be written on partial batch failure"
    );
    let decoded = image::open(&good_out).expect("good output should be decodable");
    assert_eq!(decoded.width(), 20, "good output width should be 20");
    assert_eq!(decoded.height(), 10, "good output height should be 10");

    // stderr must mention the failing file.
    let stderr = stderr_str(&output);
    assert!(
        stderr.contains("bad.png"),
        "stderr should mention the failing file 'bad.png'; got: {stderr}"
    );
}

/// `resize <png> --max 20 -o -` exits 0; stdout is ONLY the encoded image bytes
/// (decodes to 20×10); stderr is empty. A known PNG source preserves PNG on `-o -`.
/// (AC9)
#[test]
fn resize_stdout_keeps_stdout_clean() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_png(&dir, "in.png", 100, 50);

    let output = Command::new(BIN)
        .args([
            "resize",
            in_path.to_str().unwrap(),
            "--max",
            "20",
            "-o",
            "-",
            "--format",
            "png",
        ])
        .output()
        .expect("failed to run resize stdout");

    assert_eq!(
        output.status.code(),
        Some(0),
        "resize -o - should exit 0; stderr: {}",
        stderr_str(&output)
    );
    // stdout must be ONLY the encoded image bytes — decodable.
    let decoded = image::load_from_memory(&output.stdout)
        .expect("stdout bytes should decode as a valid image");
    assert_eq!(decoded.width(), 20, "stdout image width should be 20");
    assert_eq!(decoded.height(), 10, "stdout image height should be 10");
    // stderr must be empty.
    assert!(
        output.stderr.is_empty(),
        "stderr must be empty on clean stdout run, got: {}",
        stderr_str(&output)
    );
}

/// Two PNG inputs with no `--out-dir` (and no `-o`) → exit 2 (usage error);
/// stderr mentions `--out-dir`. (AC10)
#[test]
fn resize_multi_without_out_dir_is_usage_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in1 = write_test_png(&dir, "a.png", 4, 4);
    let in2 = write_test_png(&dir, "b.png", 4, 4);

    let output = Command::new(BIN)
        .args([
            "resize",
            in1.to_str().unwrap(),
            in2.to_str().unwrap(),
            "--max",
            "2",
        ])
        .output()
        .expect("failed to run resize multi-no-out-dir");

    assert_eq!(
        output.status.code(),
        Some(2),
        "multi-input without --out-dir should exit 2; stderr: {}",
        stderr_str(&output)
    );
    let stderr = stderr_str(&output);
    assert!(
        stderr.contains("out-dir") || stderr.contains("out_dir"),
        "stderr should mention --out-dir; got: {stderr}"
    );
}

/// `info <missing>` exits 3 (input not found).
///
/// AC6: non-existent file → exit code 3.
#[test]
fn info_missing_input_exits_3() {
    let dir = tempfile::tempdir().expect("tempdir");
    let missing = dir.path().join("nope.png");

    let output = Command::new(BIN)
        .args(["info", missing.to_str().unwrap()])
        .output()
        .expect("failed to run info on missing file");

    assert_eq!(
        output.status.code(),
        Some(3),
        "info on missing file should exit 3; stderr: {}",
        stderr_str(&output)
    );
}

// ── PATCH-001 out-dir auto-create end-to-end test (DEC-044) ─────────────────

/// `resize <png> --max N --out-dir <fresh-dir>` exits 0 and writes the output
/// even when `<fresh-dir>` does not exist yet. Previously this exited 5 with
/// "could not write output"; the Sink::Dir write path now auto-creates the
/// directory (DEC-044).
#[test]
fn batch_out_dir_created_end_to_end() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_png(&dir, "photo.png", 80, 40);

    // Point --out-dir at a path that does NOT exist yet.
    let fresh_out_dir = dir.path().join("patch001_new_dir");
    assert!(
        !fresh_out_dir.exists(),
        "out-dir must not exist before the test"
    );

    let output = Command::new(BIN)
        .args([
            "resize",
            in_path.to_str().unwrap(),
            "--max",
            "20",
            "--out-dir",
            fresh_out_dir.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run resize --out-dir <fresh>");

    assert_eq!(
        output.status.code(),
        Some(0),
        "resize into a non-existent --out-dir should exit 0; stderr: {}",
        stderr_str(&output)
    );
    assert!(fresh_out_dir.is_dir(), "out-dir should have been created");
    assert!(
        fresh_out_dir.join("photo.png").exists(),
        "output file should exist in the auto-created dir"
    );
}

// ── SPEC-012 thumbnail integration tests ─────────────────────────────────────

/// `thumbnail <png>` (no `--size`) exits 0; the long edge == 256 (default),
/// aspect preserved. Source: 1000×500 → 256×128. (AC1)
#[test]
fn thumbnail_default_size_bounds_long_edge() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_png(&dir, "in.png", 1000, 500);
    let out_path = dir.path().join("out.png");

    let output = Command::new(BIN)
        .args([
            "thumbnail",
            in_path.to_str().unwrap(),
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run thumbnail default size");

    assert_eq!(
        output.status.code(),
        Some(0),
        "thumbnail (no --size) should exit 0; stderr: {}",
        stderr_str(&output)
    );
    assert!(out_path.exists(), "output file should exist");
    let decoded = image::open(&out_path).expect("output should be decodable");
    assert_eq!(decoded.width(), 256, "long edge should be 256 (default)");
    assert_eq!(
        decoded.height(),
        128,
        "short edge should be 128 (aspect preserved)"
    );
}

/// `thumbnail <png> --size 64` exits 0; long edge == 64, aspect preserved.
/// Source: 100×50 → 64×32. (AC2)
#[test]
fn thumbnail_size_bounds_long_edge() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_png(&dir, "in.png", 100, 50);
    let out_path = dir.path().join("out.png");

    let output = Command::new(BIN)
        .args([
            "thumbnail",
            in_path.to_str().unwrap(),
            "--size",
            "64",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run thumbnail --size 64");

    assert_eq!(
        output.status.code(),
        Some(0),
        "thumbnail --size 64 should exit 0; stderr: {}",
        stderr_str(&output)
    );
    assert!(out_path.exists(), "output file should exist");
    let decoded = image::open(&out_path).expect("output should be decodable");
    assert_eq!(decoded.width(), 64, "long edge should be 64");
    assert_eq!(
        decoded.height(),
        32,
        "short edge should be 32 (aspect preserved)"
    );
}

/// `thumbnail <png> --size 64 --square` exits 0; output is exactly 64×64
/// (cover + center-crop). Source: 100×50. (AC3)
#[test]
fn thumbnail_square_is_exact_square() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_png(&dir, "in.png", 100, 50);
    let out_path = dir.path().join("out.png");

    let output = Command::new(BIN)
        .args([
            "thumbnail",
            in_path.to_str().unwrap(),
            "--size",
            "64",
            "--square",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run thumbnail --square");

    assert_eq!(
        output.status.code(),
        Some(0),
        "thumbnail --size 64 --square should exit 0; stderr: {}",
        stderr_str(&output)
    );
    assert!(out_path.exists(), "output file should exist");
    let decoded = image::open(&out_path).expect("output should be decodable");
    assert_eq!(decoded.width(), 64, "square output must be exactly 64 wide");
    assert_eq!(
        decoded.height(),
        64,
        "square output must be exactly 64 tall"
    );
}

/// `thumbnail` does NOT upscale: a 40×30 source with `--size 64` stays 40×30. (AC4)
#[test]
fn thumbnail_does_not_upscale() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_png(&dir, "in.png", 40, 30);
    let out_path = dir.path().join("out.png");

    let output = Command::new(BIN)
        .args([
            "thumbnail",
            in_path.to_str().unwrap(),
            "--size",
            "64",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run thumbnail no-upscale");

    assert_eq!(
        output.status.code(),
        Some(0),
        "thumbnail (no upscale) should exit 0; stderr: {}",
        stderr_str(&output)
    );
    assert!(out_path.exists(), "output file should exist");
    let decoded = image::open(&out_path).expect("output should be decodable");
    assert_eq!(decoded.width(), 40, "width must stay 40 (no upscale)");
    assert_eq!(decoded.height(), 30, "height must stay 30 (no upscale)");
}

/// Multi-input fan-out: `thumbnail a.png b.jpg --size 64 --out-dir D` exits 0;
/// a.png stays PNG, b.jpg stays JPEG (format preserved, DEC-015). (AC5)
#[test]
fn thumbnail_multi_input_fan_out_preserves_format() {
    let dir = tempfile::tempdir().expect("tempdir");
    let out_dir = tempfile::tempdir().expect("out tempdir");

    let png_path = write_test_png(&dir, "a.png", 100, 50);
    let jpg_path = write_test_jpeg(&dir, "b.jpg", 100, 50);

    let output = Command::new(BIN)
        .args([
            "thumbnail",
            png_path.to_str().unwrap(),
            jpg_path.to_str().unwrap(),
            "--size",
            "64",
            "--out-dir",
            out_dir.path().to_str().unwrap(),
        ])
        .output()
        .expect("failed to run thumbnail multi-input");

    assert_eq!(
        output.status.code(),
        Some(0),
        "thumbnail multi-input should exit 0; stderr: {}",
        stderr_str(&output)
    );

    // a.png → out_dir/a.png, scaled 64×32, must be PNG.
    let out_png = out_dir.path().join("a.png");
    assert!(out_png.exists(), "a.png output should exist in out-dir");
    let decoded_png = image::open(&out_png).expect("a.png output should be decodable");
    assert_eq!(decoded_png.width(), 64, "a.png output width should be 64");
    assert_eq!(decoded_png.height(), 32, "a.png output height should be 32");
    let png_bytes = std::fs::read(&out_png).unwrap();
    assert_eq!(
        &png_bytes[..4],
        b"\x89PNG",
        "a.png output should be PNG format"
    );

    // b.jpg → out_dir/b.jpg, scaled 64×32, must be JPEG.
    let out_jpg = out_dir.path().join("b.jpg");
    assert!(out_jpg.exists(), "b.jpg output should exist in out-dir");
    let decoded_jpg = image::open(&out_jpg).expect("b.jpg output should be decodable");
    assert_eq!(decoded_jpg.width(), 64, "b.jpg output width should be 64");
    assert_eq!(decoded_jpg.height(), 32, "b.jpg output height should be 32");
    let jpg_bytes = std::fs::read(&out_jpg).unwrap();
    assert_eq!(
        &jpg_bytes[..2],
        b"\xFF\xD8",
        "b.jpg output should be JPEG format"
    );
}

/// `thumbnail <missing.png> --size 64 -o out` → exit 3. (AC6)
#[test]
fn thumbnail_missing_input_exits_3() {
    let dir = tempfile::tempdir().expect("tempdir");
    let missing = dir.path().join("missing.png");
    let out_path = dir.path().join("out.png");

    let output = Command::new(BIN)
        .args([
            "thumbnail",
            missing.to_str().unwrap(),
            "--size",
            "64",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run thumbnail missing");

    assert_eq!(
        output.status.code(),
        Some(3),
        "thumbnail of missing file should exit 3; stderr: {}",
        stderr_str(&output)
    );
    assert!(!out_path.exists(), "no output should be created");
}

/// Two PNG inputs with no `--out-dir` → exit 2; stderr mentions `--out-dir`. (AC7)
#[test]
fn thumbnail_multi_without_out_dir_is_usage_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in1 = write_test_png(&dir, "a.png", 4, 4);
    let in2 = write_test_png(&dir, "b.png", 4, 4);

    let output = Command::new(BIN)
        .args([
            "thumbnail",
            in1.to_str().unwrap(),
            in2.to_str().unwrap(),
            "--size",
            "2",
        ])
        .output()
        .expect("failed to run thumbnail multi-no-out-dir");

    assert_eq!(
        output.status.code(),
        Some(2),
        "thumbnail multi without --out-dir should exit 2; stderr: {}",
        stderr_str(&output)
    );
    let stderr = stderr_str(&output);
    assert!(
        stderr.contains("out-dir") || stderr.contains("out_dir"),
        "stderr should mention --out-dir; got: {stderr}"
    );
}

/// `thumbnail <png> --size 64 -o -` exits 0; stdout is ONLY encoded image
/// bytes (decodes, long edge == 64); stderr is empty. (AC8)
#[test]
fn thumbnail_stdout_keeps_stdout_clean() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_png(&dir, "in.png", 100, 50);

    let output = Command::new(BIN)
        .args([
            "thumbnail",
            in_path.to_str().unwrap(),
            "--size",
            "64",
            "-o",
            "-",
            "--format",
            "png",
        ])
        .output()
        .expect("failed to run thumbnail stdout");

    assert_eq!(
        output.status.code(),
        Some(0),
        "thumbnail -o - should exit 0; stderr: {}",
        stderr_str(&output)
    );
    let decoded = image::load_from_memory(&output.stdout)
        .expect("stdout bytes should decode as a valid image");
    assert_eq!(decoded.width(), 64, "stdout image width should be 64");
    assert_eq!(decoded.height(), 32, "stdout image height should be 32");
    assert!(
        output.stderr.is_empty(),
        "stderr must be empty on clean stdout run, got: {}",
        stderr_str(&output)
    );
}

/// Partial batch: one valid PNG + one garbage-bytes `.png` → `--size 64
/// --out-dir D` → exit 6; valid output written; stderr names the failure. (AC9)
#[test]
fn thumbnail_partial_batch_exits_6() {
    let dir = tempfile::tempdir().expect("tempdir");
    let out_dir = tempfile::tempdir().expect("out tempdir");

    let good_path = write_test_png(&dir, "good.png", 100, 50);
    let bad_path = dir.path().join("bad.png");
    std::fs::write(&bad_path, b"this is not an image at all").unwrap();

    let output = Command::new(BIN)
        .args([
            "thumbnail",
            good_path.to_str().unwrap(),
            bad_path.to_str().unwrap(),
            "--size",
            "64",
            "--out-dir",
            out_dir.path().to_str().unwrap(),
        ])
        .output()
        .expect("failed to run thumbnail partial batch");

    assert_eq!(
        output.status.code(),
        Some(6),
        "partial batch should exit 6; stderr: {}",
        stderr_str(&output)
    );

    // Valid input's output must exist and decode.
    let good_out = out_dir.path().join("good.png");
    assert!(
        good_out.exists(),
        "valid input's output should still be written on partial batch failure"
    );
    let decoded = image::open(&good_out).expect("good output should be decodable");
    assert_eq!(decoded.width(), 64, "good output width should be 64");
    assert_eq!(decoded.height(), 32, "good output height should be 32");

    let stderr = stderr_str(&output);
    assert!(
        stderr.contains("bad.png"),
        "stderr should mention the failing file 'bad.png'; got: {stderr}"
    );
}

/// `thumbnail <png> --size 0` → exit 2 (op rejects width 0 → `Usage`). (AC10)
#[test]
fn thumbnail_size_zero_is_usage_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_png(&dir, "in.png", 100, 50);
    let out_path = dir.path().join("out.png");

    let output = Command::new(BIN)
        .args([
            "thumbnail",
            in_path.to_str().unwrap(),
            "--size",
            "0",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run thumbnail --size 0");

    assert_eq!(
        output.status.code(),
        Some(2),
        "thumbnail --size 0 should exit 2; stderr: {}",
        stderr_str(&output)
    );
    assert!(
        !out_path.exists(),
        "no output should be created on usage error"
    );
}

// ── SPEC-014 convert integration tests ───────────────────────────────────────

/// `convert <png> --format jpg -o out.jpg` → exit 0; output is JPEG (FF D8 magic),
/// decodes, and dims are preserved. (AC1)
#[test]
fn convert_png_to_jpeg_changes_format() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_png(&dir, "in.png", 40, 30);
    let out_path = dir.path().join("out.jpg");

    let output = Command::new(BIN)
        .args([
            "convert",
            in_path.to_str().unwrap(),
            "--format",
            "jpg",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run convert png→jpg");

    assert_eq!(
        output.status.code(),
        Some(0),
        "convert png→jpg should exit 0; stderr: {}",
        stderr_str(&output)
    );
    assert!(out_path.exists(), "output file should exist");
    let bytes = std::fs::read(&out_path).unwrap();
    assert_eq!(
        &bytes[..2],
        b"\xFF\xD8",
        "output should be JPEG (FF D8 magic)"
    );
    let decoded = image::load_from_memory(&bytes).expect("output should be decodable");
    assert_eq!(decoded.width(), 40, "width must be preserved (40)");
    assert_eq!(decoded.height(), 30, "height must be preserved (30)");
}

/// `convert <jpg> --format png -o out.png` → exit 0; output is PNG, decodes at
/// original dims. (AC2)
#[test]
fn convert_jpeg_to_png_changes_format() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_jpeg(&dir, "in.jpg", 32, 16);
    let out_path = dir.path().join("out.png");

    let output = Command::new(BIN)
        .args([
            "convert",
            in_path.to_str().unwrap(),
            "--format",
            "png",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run convert jpg→png");

    assert_eq!(
        output.status.code(),
        Some(0),
        "convert jpg→png should exit 0; stderr: {}",
        stderr_str(&output)
    );
    assert!(out_path.exists(), "output file should exist");
    let bytes = std::fs::read(&out_path).unwrap();
    assert_eq!(
        &bytes[..8],
        b"\x89PNG\r\n\x1a\n",
        "output should be PNG (8-byte PNG signature)"
    );
    let decoded = image::load_from_memory(&bytes).expect("output should be decodable");
    assert_eq!(decoded.width(), 32, "width must be 32");
    assert_eq!(decoded.height(), 16, "height must be 16");
}

/// `convert <png> --format gif -o out.png` → exit 0; output is actually GIF
/// (`GIF8` magic) even though the `-o` extension is `.png`. Forced `--format`
/// overrides the output extension. (AC3)
#[test]
fn convert_format_overrides_output_extension() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_png(&dir, "in.png", 8, 8);
    // Intentionally use a `.png` output path but request GIF format.
    let out_path = dir.path().join("out.png");

    let output = Command::new(BIN)
        .args([
            "convert",
            in_path.to_str().unwrap(),
            "--format",
            "gif",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run convert --format gif -o out.png");

    assert_eq!(
        output.status.code(),
        Some(0),
        "convert --format gif should exit 0; stderr: {}",
        stderr_str(&output)
    );
    assert!(out_path.exists(), "output file should exist");
    let bytes = std::fs::read(&out_path).unwrap();
    // GIF magic: "GIF8" (either GIF87a or GIF89a).
    assert_eq!(
        &bytes[..4],
        b"GIF8",
        "--format gif must win over .png extension (output must be GIF)"
    );
}

/// `convert <png> --format avif` → exit 4 (codec not built, DEC-004) without the
/// feature. (WebP is no longer an unbuilt codec — it is a pure-Rust default since
/// SPEC-019; see `convert_to_webp_produces_lossless_webp`.) (AC4)
#[test]
fn convert_unbuilt_codec_exits_4() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_png(&dir, "in.png", 4, 4);
    let out_path = dir.path().join("out.avif");

    // AVIF — not built.
    let avif_out = Command::new(BIN)
        .args([
            "convert",
            in_path.to_str().unwrap(),
            "--format",
            "avif",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run convert --format avif");

    // AVIF exits 4 only when the codec is NOT built; with `--features avif` the
    // same convert succeeds (exit 0). The dedicated cfg(avif) tests below assert
    // the success path's AVIF output.
    let expected_avif = if cfg!(feature = "avif") { 0 } else { 4 };
    assert_eq!(
        avif_out.status.code(),
        Some(expected_avif),
        "convert --format avif expected exit {expected_avif}; stderr: {}",
        stderr_str(&avif_out)
    );
}

/// Multi-input convert to an unbuilt codec → exit 4 (NOT 6), because the target
/// codec is resolved up front before the per-input fan-out. (AC5)
#[test]
fn convert_unbuilt_codec_multi_input_exits_4_not_6() {
    let dir = tempfile::tempdir().expect("tempdir");
    let out_dir = tempfile::tempdir().expect("out tempdir");

    let a = write_test_png(&dir, "a.png", 4, 4);
    let b = write_test_png(&dir, "b.png", 4, 4);

    let output = Command::new(BIN)
        .args([
            "convert",
            a.to_str().unwrap(),
            b.to_str().unwrap(),
            "--format",
            "avif",
            "--out-dir",
            out_dir.path().to_str().unwrap(),
        ])
        .output()
        .expect("failed to run convert multi-input --format avif");

    // Without the feature: exit 4 (codec failure resolved UP FRONT via
    // ensure_codec_built), NOT 6 (partial batch). With `--features avif`: both
    // inputs convert successfully → exit 0. Either way it must NEVER be 6.
    let expected = if cfg!(feature = "avif") { 0 } else { 4 };
    assert_eq!(
        output.status.code(),
        Some(expected),
        "multi-input convert to avif expected exit {expected} (never partial-batch 6); stderr: {}",
        stderr_str(&output)
    );
}

// ── SPEC-019: WebP (lossless output + decode) ───────────────────────────────────

/// `convert <png> --format webp -o out.webp` → exit 0; output magic-detects as
/// WebP AND round-trips losslessly (decoded pixels exactly equal the source).
#[test]
fn convert_to_webp_produces_lossless_webp() {
    let dir = tempfile::tempdir().expect("tempdir");
    // Solid-color source so a lossless round-trip is bit-exact.
    let in_path = write_test_png(&dir, "in.png", 8, 6);
    let out_path = dir.path().join("out.webp");

    let output = Command::new(BIN)
        .args([
            "convert",
            in_path.to_str().unwrap(),
            "--format",
            "webp",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run convert --format webp");

    assert_eq!(
        output.status.code(),
        Some(0),
        "convert --format webp should exit 0; stderr: {}",
        stderr_str(&output)
    );
    let bytes = std::fs::read(&out_path).expect("WebP output file");
    assert_eq!(
        image::guess_format(&bytes).expect("guess format"),
        ImageFormat::WebP,
        "output should be WebP"
    );
    // Lossless: decode the output and confirm dims + exact pixels vs the source.
    let decoded = image::load_from_memory(&bytes)
        .expect("decode webp")
        .to_rgb8();
    assert_eq!(decoded.dimensions(), (8, 6), "dims must be preserved");
    let src = image::open(&in_path).expect("open source").to_rgb8();
    assert_eq!(
        decoded.as_raw(),
        src.as_raw(),
        "lossless WebP must round-trip pixels exactly"
    );
}

/// `.webp` is a readable INPUT: convert a lossless-WebP fixture to PNG → exit 0;
/// output is PNG at the source dimensions. (Proves WebP decode works by default.)
#[test]
fn webp_input_decodes() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = dir.path().join("in.webp");
    std::fs::write(&in_path, common::webp_lossless(10, 7)).unwrap();
    let out_path = dir.path().join("out.png");

    let output = Command::new(BIN)
        .args([
            "convert",
            in_path.to_str().unwrap(),
            "--format",
            "png",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run convert <webp> --format png");

    assert_eq!(
        output.status.code(),
        Some(0),
        "convert from .webp input should exit 0; stderr: {}",
        stderr_str(&output)
    );
    let bytes = std::fs::read(&out_path).expect("PNG output file");
    assert_eq!(
        image::guess_format(&bytes).expect("guess format"),
        ImageFormat::Png,
        "output should be PNG"
    );
    let decoded = image::load_from_memory(&bytes).expect("decode png");
    assert_eq!(
        (decoded.width(), decoded.height()),
        (10, 7),
        "dims from the .webp input must be preserved"
    );
}

/// `-q` is ignored for (lossless) WebP output, like PNG (DEC-016): the command
/// still succeeds and produces WebP — the quality value has no effect.
#[test]
fn webp_quality_is_ignored() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_png(&dir, "in.png", 8, 8);
    let out_path = dir.path().join("out.webp");

    let output = Command::new(BIN)
        .args([
            "convert",
            in_path.to_str().unwrap(),
            "--format",
            "webp",
            "-q",
            "50",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run convert --format webp -q 50");

    assert_eq!(
        output.status.code(),
        Some(0),
        "-q on lossless WebP should be ignored, not an error; stderr: {}",
        stderr_str(&output)
    );
    let bytes = std::fs::read(&out_path).expect("WebP output file");
    assert_eq!(
        image::guess_format(&bytes).expect("guess format"),
        ImageFormat::WebP,
        "output should be WebP"
    );
}

// ── SPEC-020: lossy WebP (feature-gated webp-lossy) ─────────────────────────────

/// FEATURE build: `convert <detailed png> --format webp -q 20` is LOSSY and
/// smaller than the same source as lossless WebP (`convert --format webp`, no -q).
#[cfg(feature = "webp-lossy")]
#[test]
fn convert_to_lossy_webp_is_smaller() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = dir.path().join("in.png");
    std::fs::write(&in_path, common::detailed_png(96, 96)).unwrap();
    let lossy_path = dir.path().join("lossy.webp");
    let lossless_path = dir.path().join("lossless.webp");

    // Lossy (with -q).
    let lossy = Command::new(BIN)
        .args([
            "convert",
            in_path.to_str().unwrap(),
            "--format",
            "webp",
            "-q",
            "20",
            "-o",
            lossy_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run convert --format webp -q 20");
    assert_eq!(
        lossy.status.code(),
        Some(0),
        "lossy convert should exit 0; stderr: {}",
        stderr_str(&lossy)
    );

    // Lossless (no -q) — the SPEC-019 default path.
    let lossless = Command::new(BIN)
        .args([
            "convert",
            in_path.to_str().unwrap(),
            "--format",
            "webp",
            "-o",
            lossless_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run convert --format webp (lossless)");
    assert_eq!(
        lossless.status.code(),
        Some(0),
        "lossless convert should exit 0"
    );

    let lossy_bytes = std::fs::read(&lossy_path).unwrap();
    let lossless_bytes = std::fs::read(&lossless_path).unwrap();
    assert_eq!(
        image::guess_format(&lossy_bytes).expect("guess format"),
        ImageFormat::WebP,
        "lossy output should be WebP"
    );
    assert_eq!(
        image::guess_format(&lossless_bytes).expect("guess format"),
        ImageFormat::WebP,
        "lossless output should be WebP"
    );
    assert!(
        lossy_bytes.len() < lossless_bytes.len(),
        "lossy q20 ({}) should be smaller than lossless ({})",
        lossy_bytes.len(),
        lossless_bytes.len()
    );
}

/// FEATURE build: the PERCEPTUAL search drives WebP — `optimize --target high -o
/// out.webp` → exit 0, valid WebP, and (unlike AVIF) NO "needs a decoder" warning.
#[cfg(feature = "webp-lossy")]
#[test]
fn webp_target_high() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = dir.path().join("in.png");
    std::fs::write(&in_path, common::detailed_png(64, 64)).unwrap();
    let out_path = dir.path().join("out.webp");

    let output = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "--target",
            "high",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run optimize --target high -o out.webp");

    assert_eq!(
        output.status.code(),
        Some(0),
        "perceptual WebP should exit 0; stderr: {}",
        stderr_str(&output)
    );
    let bytes = std::fs::read(&out_path).expect("WebP output file");
    assert_eq!(
        image::guess_format(&bytes).expect("guess format"),
        ImageFormat::WebP,
        "output should be WebP"
    );
    let stderr = stderr_str(&output);
    assert!(
        !stderr.contains("decoder"),
        "perceptual WebP must NOT warn about a missing decoder (the AVIF contrast); got: {stderr}"
    );
}

/// FEATURE build: `convert <detailed png> --format webp --max-size 4KB` → exit 0;
/// the byte budget drives the lossy WebP quality and the output fits (≤ 4000).
#[cfg(feature = "webp-lossy")]
#[test]
fn webp_max_size_fits() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = dir.path().join("in.png");
    std::fs::write(&in_path, common::detailed_png(96, 96)).unwrap();
    let out_path = dir.path().join("out.webp");

    let output = Command::new(BIN)
        .args([
            "convert",
            in_path.to_str().unwrap(),
            "--format",
            "webp",
            "--max-size",
            "4KB",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run convert --format webp --max-size 4KB");

    assert_eq!(
        output.status.code(),
        Some(0),
        "convert --format webp --max-size 4KB should exit 0; stderr: {}",
        stderr_str(&output)
    );
    let bytes = std::fs::read(&out_path).expect("WebP output file");
    assert_eq!(
        image::guess_format(&bytes).expect("guess format"),
        ImageFormat::WebP,
        "output should be WebP"
    );
    assert!(
        bytes.len() <= 4000,
        "WebP output should fit the 4KB budget, got {} bytes",
        bytes.len()
    );
}

// ── SPEC-018: AVIF output ──────────────────────────────────────────────────────

/// DEFAULT build: `convert <png> --format avif -o out.avif` → exit 4 with a
/// "rebuild with --features avif" hint (codec recognized but not built, DEC-004).
/// Gated `not(feature = "avif")`: in the feature build the same convert succeeds,
/// which the cfg(avif) tests below cover.
#[cfg(not(feature = "avif"))]
#[test]
fn convert_avif_without_feature_exits_4() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_png(&dir, "in.png", 8, 8);
    let out_path = dir.path().join("out.avif");

    let output = Command::new(BIN)
        .args([
            "convert",
            in_path.to_str().unwrap(),
            "--format",
            "avif",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run convert --format avif");

    assert_eq!(
        output.status.code(),
        Some(4),
        "convert --format avif (no feature) should exit 4; stderr: {}",
        stderr_str(&output)
    );
    let stderr = stderr_str(&output);
    assert!(
        stderr.contains("avif"),
        "stderr should mention the avif codec; got: {stderr}"
    );
    assert!(
        stderr.contains("--features avif"),
        "stderr should hint `--features avif`; got: {stderr}"
    );
    assert!(
        !out_path.exists(),
        "no AVIF file should be written on exit 4"
    );
}

/// FEATURE build: `convert <png> --format avif -o out.avif` → exit 0; the output
/// magic-detects as AVIF (decode is NOT built, so we use `guess_format`).
#[cfg(feature = "avif")]
#[test]
fn convert_to_avif_produces_avif() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = dir.path().join("in.png");
    std::fs::write(&in_path, common::detailed_png(64, 64)).unwrap();
    let out_path = dir.path().join("out.avif");

    let output = Command::new(BIN)
        .args([
            "convert",
            in_path.to_str().unwrap(),
            "--format",
            "avif",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run convert --format avif");

    assert_eq!(
        output.status.code(),
        Some(0),
        "convert --format avif (feature) should exit 0; stderr: {}",
        stderr_str(&output)
    );
    let bytes = std::fs::read(&out_path).expect("AVIF output file");
    assert_eq!(
        image::guess_format(&bytes).expect("guess format"),
        ImageFormat::Avif,
        "output should be AVIF"
    );
}

/// Score `b` against `a` with `crustyimg diff --json`. This decodes the files as
/// written to disk, so it checks what was shipped, not what the quality search
/// reported about itself.
#[cfg(feature = "avif")]
fn diff_score(a: &std::path::Path, b: &std::path::Path) -> f64 {
    let output = Command::new(BIN)
        .args(["diff", a.to_str().unwrap(), b.to_str().unwrap(), "--json"])
        .output()
        .expect("failed to run diff --json");
    assert_eq!(
        output.status.code(),
        Some(0),
        "diff --json should exit 0; stderr: {}",
        stderr_str(&output)
    );
    let json: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("diff --json must print JSON");
    json["score"]
        .as_f64()
        .unwrap_or_else(|| panic!("diff --json must carry a score: {json}"))
}

/// FEATURE build: a perceptual target (`--ssim`) on an AVIF output runs the real
/// SSIMULACRA2 search. Each candidate is decoded back with the native AVIF decoder
/// to score it. Three checks, each catching a different way to get this wrong:
/// - the WRITTEN file, scored independently with `diff`, meets the target (catches
///   a search that scores wrongly or a final write at a different quality);
/// - a higher target gives a strictly larger file (the encoder-default fallback
///   writes both at the same quality, so they would be identical);
/// - no "no decoder" warning appears.
///
/// `optimize` with a pinned `-o out.avif`, since `--target`/`--ssim` are the opt-in
/// perceptual searches; `convert` carries only `--max-size`.
#[cfg(feature = "avif")]
#[test]
fn avif_ssim_target_runs_the_perceptual_search() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = dir.path().join("in.png");
    std::fs::write(&in_path, common::detailed_png(96, 96)).unwrap();

    let run = |ssim: u8| -> Vec<u8> {
        let out_path = dir.path().join(format!("out-{ssim}.avif"));
        let output = Command::new(BIN)
            .args([
                "optimize",
                in_path.to_str().unwrap(),
                "--format",
                "avif",
                "--ssim",
                &ssim.to_string(),
                "-o",
                out_path.to_str().unwrap(),
            ])
            .output()
            .expect("failed to run optimize --format avif --ssim");
        let stderr = stderr_str(&output);
        assert_eq!(
            output.status.code(),
            Some(0),
            "optimize --format avif --ssim {ssim} should exit 0; stderr: {stderr}"
        );
        assert!(
            !stderr.contains("decoder"),
            "native AVIF has a decoder, so --ssim must not warn about one; got: {stderr}"
        );
        let bytes = std::fs::read(&out_path).expect("AVIF output file");
        assert_eq!(
            image::guess_format(&bytes).expect("guess format"),
            ImageFormat::Avif,
            "output should be AVIF"
        );
        let score = diff_score(&in_path, &out_path);
        assert!(
            score >= f64::from(ssim),
            "the written AVIF must meet --ssim {ssim}; it scores {score}"
        );
        bytes
    };

    let low = run(50);
    let high = run(90);
    assert!(
        high.len() > low.len(),
        "a higher --ssim target must pick a higher AVIF quality (larger file): \
         --ssim 50 = {} B, --ssim 90 = {} B",
        low.len(),
        high.len()
    );
}

/// FEATURE build: `optimize` with NO `--format` on a lossy AVIF source that
/// classifies as a graphic, re-encoded because `--max` resizes it. The graphic
/// shortlist is lossless only, every lossless candidate is larger than the source,
/// so `optimize` adds one compact lossy re-encode in the source's own family:
/// AVIF. Under `--ssim` that AVIF candidate is searched. Before native AVIF
/// candidates could be decoded for scoring, this exited 1 with "The image format
/// Avif is not supported". It must now write an AVIF that meets the target.
#[cfg(feature = "avif")]
#[test]
fn optimize_ssim_on_resized_avif_graphic_searches_the_avif_fallback() {
    let dir = tempfile::tempdir().expect("tempdir");

    // A flat four-colour checkerboard: classifies as a graphic, and a lossy AVIF
    // of it is smaller than any lossless re-encode of the resized image.
    let palette = [[255, 255, 255], [0, 0, 0], [200, 30, 30], [30, 160, 60]];
    let png_path = dir.path().join("graphic.png");
    RgbImage::from_fn(256, 256, |x, y| {
        image::Rgb(palette[((x / 16 + y / 16) % 4) as usize])
    })
    .save(&png_path)
    .expect("write graphic png");

    let src_path = dir.path().join("graphic.avif");
    let made = Command::new(BIN)
        .args([
            "convert",
            png_path.to_str().unwrap(),
            "--format",
            "avif",
            "-q",
            "30",
            "-o",
            src_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run convert --format avif");
    assert_eq!(made.status.code(), Some(0), "{}", stderr_str(&made));

    let out_dir = dir.path().join("out");
    let output = Command::new(BIN)
        .args([
            "optimize",
            src_path.to_str().unwrap(),
            "--max",
            "128",
            "--ssim",
            "80",
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run optimize --max --ssim");
    let stderr = stderr_str(&output);
    assert_eq!(
        output.status.code(),
        Some(0),
        "optimize <avif graphic> --max 128 --ssim 80 should exit 0; stderr: {stderr}"
    );
    let (out_path, bytes) = optimize_single_output(&out_dir);
    assert_eq!(
        image::guess_format(&bytes).expect("guess format"),
        ImageFormat::Avif,
        "the compact lossy fallback for an AVIF source is AVIF; got {out_path:?}"
    );

    // Reference: the same resize, written losslessly, so `diff` compares the
    // shipped AVIF with the exact pixels the search scored against.
    let ref_path = dir.path().join("ref.png");
    let reference = Command::new(BIN)
        .args([
            "optimize",
            src_path.to_str().unwrap(),
            "--max",
            "128",
            "--format",
            "png",
            "-o",
            ref_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to write the resized reference");
    assert_eq!(
        reference.status.code(),
        Some(0),
        "{}",
        stderr_str(&reference)
    );
    let score = diff_score(&ref_path, &out_path);
    assert!(
        score >= 80.0,
        "the written AVIF must meet --ssim 80; it scores {score}"
    );
}

/// FEATURE build: `convert <detailed png> --format avif --max-size 4KB` → exit 0;
/// the byte budget drives the AVIF quality and the output fits (≤ 4000 bytes).
#[cfg(feature = "avif")]
#[test]
fn avif_max_size_fits() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = dir.path().join("in.png");
    std::fs::write(&in_path, common::detailed_png(96, 96)).unwrap();
    let out_path = dir.path().join("out.avif");

    let output = Command::new(BIN)
        .args([
            "convert",
            in_path.to_str().unwrap(),
            "--format",
            "avif",
            "--max-size",
            "4KB",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run convert --format avif --max-size 4KB");

    assert_eq!(
        output.status.code(),
        Some(0),
        "convert --format avif --max-size 4KB should exit 0; stderr: {}",
        stderr_str(&output)
    );
    let bytes = std::fs::read(&out_path).expect("AVIF output file");
    assert_eq!(
        image::guess_format(&bytes).expect("guess format"),
        ImageFormat::Avif,
        "output should be AVIF"
    );
    assert!(
        bytes.len() <= 4000,
        "AVIF output should fit the 4KB budget, got {} bytes",
        bytes.len()
    );
}

/// `convert a.png b.png --format jpg --out-dir D` → exit 0; D/a.jpg and D/b.jpg
/// both exist and are JPEG. (AC6)
#[test]
fn convert_multi_input_fan_out() {
    let dir = tempfile::tempdir().expect("tempdir");
    let out_dir = tempfile::tempdir().expect("out tempdir");

    let a = write_test_png(&dir, "a.png", 20, 10);
    let b = write_test_png(&dir, "b.png", 20, 10);

    let output = Command::new(BIN)
        .args([
            "convert",
            a.to_str().unwrap(),
            b.to_str().unwrap(),
            "--format",
            "jpg",
            "--out-dir",
            out_dir.path().to_str().unwrap(),
        ])
        .output()
        .expect("failed to run convert multi-input fan-out");

    assert_eq!(
        output.status.code(),
        Some(0),
        "convert multi-input should exit 0; stderr: {}",
        stderr_str(&output)
    );

    // D/a.jpg must exist and be JPEG.
    let out_a = out_dir.path().join("a.jpg");
    assert!(out_a.exists(), "D/a.jpg should exist");
    let a_bytes = std::fs::read(&out_a).unwrap();
    assert_eq!(&a_bytes[..2], b"\xFF\xD8", "D/a.jpg should be JPEG format");

    // D/b.jpg must exist and be JPEG.
    let out_b = out_dir.path().join("b.jpg");
    assert!(out_b.exists(), "D/b.jpg should exist");
    let b_bytes = std::fs::read(&out_b).unwrap();
    assert_eq!(&b_bytes[..2], b"\xFF\xD8", "D/b.jpg should be JPEG format");
}

/// Same gradient source at `-q 20` vs `-q 90`: low-quality JPEG output is smaller;
/// both decode to the same dims. Uses a gradient source so quality affects size. (AC7)
#[test]
fn convert_quality_lower_is_smaller() {
    let dir = tempfile::tempdir().expect("tempdir");
    // Use the gradient JPEG fixture (multi-color detail so quality matters).
    let in_path = write_test_jpeg(&dir, "in.jpg", 200, 100);
    let out_lo = dir.path().join("lo.jpg");
    let out_hi = dir.path().join("hi.jpg");

    // Low quality.
    let lo_out = Command::new(BIN)
        .args([
            "convert",
            in_path.to_str().unwrap(),
            "--format",
            "jpg",
            "-q",
            "20",
            "-o",
            out_lo.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run convert -q 20");

    assert_eq!(
        lo_out.status.code(),
        Some(0),
        "convert -q 20 should exit 0; stderr: {}",
        stderr_str(&lo_out)
    );

    // High quality.
    let hi_out = Command::new(BIN)
        .args([
            "convert",
            in_path.to_str().unwrap(),
            "--format",
            "jpg",
            "-q",
            "90",
            "-o",
            out_hi.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run convert -q 90");

    assert_eq!(
        hi_out.status.code(),
        Some(0),
        "convert -q 90 should exit 0; stderr: {}",
        stderr_str(&hi_out)
    );

    let lo_size = std::fs::metadata(&out_lo).unwrap().len();
    let hi_size = std::fs::metadata(&out_hi).unwrap().len();
    assert!(
        lo_size < hi_size,
        "low quality ({lo_size} bytes) should be smaller than high quality ({hi_size} bytes)"
    );

    // Both must decode at the same dims.
    let lo_img = image::open(&out_lo).expect("lo output should be decodable");
    let hi_img = image::open(&out_hi).expect("hi output should be decodable");
    assert_eq!(lo_img.width(), hi_img.width(), "widths must match");
    assert_eq!(lo_img.height(), hi_img.height(), "heights must match");
}

/// `convert <missing> --format png` → exit 3 (input not found). (AC8)
#[test]
fn convert_missing_input_exits_3() {
    let dir = tempfile::tempdir().expect("tempdir");
    let missing = dir.path().join("no_such.png");
    let out_path = dir.path().join("out.png");

    let output = Command::new(BIN)
        .args([
            "convert",
            missing.to_str().unwrap(),
            "--format",
            "png",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run convert missing");

    assert_eq!(
        output.status.code(),
        Some(3),
        "convert with missing input should exit 3; stderr: {}",
        stderr_str(&output)
    );
}

/// Two inputs with no `--out-dir` and `--format png` → exit 2; stderr mentions
/// `--out-dir`. (AC9)
#[test]
fn convert_multi_without_out_dir_is_usage_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in1 = write_test_png(&dir, "a.png", 4, 4);
    let in2 = write_test_png(&dir, "b.png", 4, 4);

    let output = Command::new(BIN)
        .args([
            "convert",
            in1.to_str().unwrap(),
            in2.to_str().unwrap(),
            "--format",
            "png",
        ])
        .output()
        .expect("failed to run convert multi without --out-dir");

    assert_eq!(
        output.status.code(),
        Some(2),
        "convert multi without --out-dir should exit 2; stderr: {}",
        stderr_str(&output)
    );
    let stderr = stderr_str(&output);
    assert!(
        stderr.contains("out-dir") || stderr.contains("out_dir"),
        "stderr should mention --out-dir; got: {stderr}"
    );
}

/// `convert <png>` with NO `--format` → exit 2 (clap required-arg error); stderr
/// mentions `--format`. (AC10)
#[test]
fn convert_requires_format_flag() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_png(&dir, "in.png", 4, 4);

    let output = Command::new(BIN)
        .args(["convert", in_path.to_str().unwrap()])
        .output()
        .expect("failed to run convert without --format");

    assert_eq!(
        output.status.code(),
        Some(2),
        "convert without --format should exit 2 (clap required); stderr: {}",
        stderr_str(&output)
    );
    let stderr = stderr_str(&output);
    assert!(
        stderr.contains("--format") || stderr.contains("format"),
        "stderr should mention --format; got: {stderr}"
    );
}

/// `convert <png> --format jpg -o -` → exit 0; stdout decodes as JPEG; stderr
/// empty. (AC11)
#[test]
fn convert_stdout_keeps_stdout_clean() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_png(&dir, "in.png", 20, 10);

    let output = Command::new(BIN)
        .args([
            "convert",
            in_path.to_str().unwrap(),
            "--format",
            "jpg",
            "-o",
            "-",
        ])
        .output()
        .expect("failed to run convert to stdout");

    assert_eq!(
        output.status.code(),
        Some(0),
        "convert -o - should exit 0; stderr: {}",
        stderr_str(&output)
    );
    // stdout must be ONLY the encoded JPEG bytes.
    assert_eq!(
        &output.stdout[..2],
        b"\xFF\xD8",
        "stdout must begin with JPEG magic (FF D8)"
    );
    let decoded = image::load_from_memory(&output.stdout)
        .expect("stdout bytes should decode as a valid JPEG image");
    assert_eq!(decoded.width(), 20, "decoded width should be 20");
    assert_eq!(decoded.height(), 10, "decoded height should be 10");
    // stderr must be empty.
    assert!(
        output.stderr.is_empty(),
        "stderr must be empty on clean stdout run, got: {}",
        stderr_str(&output)
    );
}

/// Write raw fixture bytes to `dir/name` and return the path.
fn write_bytes(dir: &TempDir, name: &str, bytes: &[u8]) -> PathBuf {
    let path = dir.path().join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

/// A deterministic high-frequency pseudo-noise JPEG. Unlike the smooth
/// `detailed_*` fixtures, JPEG cannot reproduce this even at quality 100, so an
/// SSIMULACRA2 target near 100 is genuinely unreachable — exactly what the
/// best-effort/warning path needs.
fn noisy_jpeg(w: u32, h: u32) -> Vec<u8> {
    let mut img = RgbImage::new(w, h);
    for (x, y, px) in img.enumerate_pixels_mut() {
        let n = x
            .wrapping_mul(2_654_435_761)
            .wrapping_add(y.wrapping_mul(40_503))
            ^ x.wrapping_mul(y).wrapping_add(0x9E37_79B9);
        *px = image::Rgb([
            (n & 0xFF) as u8,
            ((n >> 8) & 0xFF) as u8,
            ((n >> 16) & 0xFF) as u8,
        ]);
    }
    let mut buf = Cursor::new(Vec::new());
    DynamicImage::ImageRgb8(img)
        .write_to(&mut buf, ImageFormat::Jpeg)
        .unwrap();
    buf.into_inner()
}

// ── SPEC-021: --max-size dimension-reduction fallback ───────────────────────────

/// `convert <big detailed png> --format png --max-size 8KB` DOWNSCALES to fit —
/// lossless PNG has no quality knob, so dimensions are the only lever (the new
/// capability). Output is PNG, ≤ the budget, smaller than the source, and warns.
#[test]
fn convert_png_max_size_downscales() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_bytes(&dir, "in.png", &common::detailed_png(256, 256));
    let out_path = dir.path().join("out.png");

    let output = Command::new(BIN)
        .args([
            "convert",
            in_path.to_str().unwrap(),
            "--format",
            "png",
            "--max-size",
            "8KB",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run convert --format png --max-size 8KB");

    assert_eq!(
        output.status.code(),
        Some(0),
        "lossless --max-size should exit 0; stderr: {}",
        stderr_str(&output)
    );
    let bytes = std::fs::read(&out_path).expect("PNG output file");
    assert_eq!(
        image::guess_format(&bytes).expect("guess format"),
        ImageFormat::Png,
        "output should be PNG"
    );
    assert!(
        bytes.len() <= 8000,
        "PNG output should fit the 8KB budget, got {} bytes",
        bytes.len()
    );
    let decoded = image::load_from_memory(&bytes).expect("decode png");
    assert!(
        decoded.width() < 256 && decoded.height() < 256,
        "output should be downscaled from 256x256, got {}x{}",
        decoded.width(),
        decoded.height()
    );
    assert!(
        stderr_str(&output).contains("scal"),
        "a downscale should warn; stderr: {}",
        stderr_str(&output)
    );
}

/// A budget the full-size output already fits → no downscale (dimensions kept).
#[test]
fn max_size_keeps_dims_when_it_fits() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_test_png(&dir, "in.png", 32, 32);
    let out_path = dir.path().join("out.png");

    let output = Command::new(BIN)
        .args([
            "convert",
            in_path.to_str().unwrap(),
            "--format",
            "png",
            "--max-size",
            "1MB",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run convert --format png --max-size 1MB");

    assert_eq!(
        output.status.code(),
        Some(0),
        "feasible --max-size should exit 0; stderr: {}",
        stderr_str(&output)
    );
    let bytes = std::fs::read(&out_path).expect("PNG output file");
    let decoded = image::load_from_memory(&bytes).expect("decode png");
    assert_eq!(
        (decoded.width(), decoded.height()),
        (32, 32),
        "a met budget must not resize"
    );
}

// ── SPEC-017: --max-size byte budget (optimize + convert) ──────────────────────

/// `convert --format jpeg --max-size <feasible>` fits the budget.
#[test]
fn convert_max_size_to_jpeg_fits() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_bytes(&dir, "in.png", &common::detailed_png(160, 160));
    let out_path = dir.path().join("out.jpg");
    let output = Command::new(BIN)
        .args([
            "convert",
            in_path.to_str().unwrap(),
            "--format",
            "jpeg",
            "--max-size",
            "6KB",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("run");
    assert_eq!(
        output.status.code(),
        Some(0),
        "convert --max-size should exit 0; stderr: {}",
        stderr_str(&output)
    );
    let bytes = std::fs::read(&out_path).expect("output should exist");
    assert_eq!(
        image::guess_format(&bytes).expect("guess format"),
        ImageFormat::Jpeg,
        "output should be a JPEG"
    );
    assert!(
        bytes.len() as u64 <= 6000,
        "output ({} bytes) should fit the 6KB budget",
        bytes.len()
    );
}

/// `convert --max-size … -q …` → exit 2 (runtime usage).
#[test]
fn convert_max_size_conflicts_with_quality_exits_2() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_bytes(&dir, "in.png", &common::detailed_png(128, 128));
    let output = Command::new(BIN)
        .args([
            "convert",
            in_path.to_str().unwrap(),
            "--format",
            "jpeg",
            "--max-size",
            "6KB",
            "-q",
            "80",
            "-o",
            dir.path().join("o.jpg").to_str().unwrap(),
        ])
        .output()
        .expect("run");
    assert_eq!(
        output.status.code(),
        Some(2),
        "stderr: {}",
        stderr_str(&output)
    );
}

// ── SPEC-022: optimize (one-button web-good command) ───────────────────────────

/// `optimize` bakes EXIF orientation into pixels (dims swap on a 90° rotate) AND
/// strips metadata — the correctness + privacy half of the command.
#[test]
fn optimize_reorients_and_strips_metadata() {
    let dir = tempfile::tempdir().expect("tempdir");
    // 128×96 JPEG with Orientation=6 (Rotate90) → output should be 96×128.
    let in_path = write_bytes(&dir, "in.jpg", &common::jpeg_with_orientation(128, 96, 6));
    let out_path = dir.path().join("out.jpg");

    let output = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run optimize");
    assert_eq!(
        output.status.code(),
        Some(0),
        "optimize should exit 0; stderr: {}",
        stderr_str(&output)
    );

    let decoded = image::open(&out_path).expect("output should decode as JPEG");
    assert_eq!(
        decoded.width(),
        96,
        "rotate90: width should be input height"
    );
    assert_eq!(
        decoded.height(),
        128,
        "rotate90: height should be input width"
    );

    // Metadata stripped: info --json reports has_exif:false.
    let info = Command::new(BIN)
        .args(["info", out_path.to_str().unwrap(), "--json"])
        .output()
        .expect("failed to run info");
    assert!(
        stdout_str(&info).contains("\"has_exif\":false"),
        "optimize output should carry no EXIF; got: {}",
        stdout_str(&info)
    );
}

/// `optimize -o out.jpg` with no other flags does a fast fixed-quality re-encode
/// (SPEC-084): a valid JPEG, smaller than a max-quality encode, dimensions preserved.
#[test]
fn optimize_default_is_smaller_valid_jpeg() {
    let dir = tempfile::tempdir().expect("tempdir");
    let src = common::detailed_jpeg(96, 96);
    let in_path = write_bytes(&dir, "in.jpg", &src);
    let out_path = dir.path().join("out.jpg");

    // Baseline: the same decoded pixels re-encoded at quality 100.
    let baseline_len = {
        let img = image::load_from_memory(&src).expect("decode src");
        let mut c = Cursor::new(Vec::new());
        let enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut c, 100);
        img.write_with_encoder(enc).expect("encode q100");
        c.into_inner().len()
    };

    let output = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run optimize");
    assert_eq!(
        output.status.code(),
        Some(0),
        "optimize should exit 0; stderr: {}",
        stderr_str(&output)
    );

    let bytes = std::fs::read(&out_path).expect("output file");
    assert_eq!(
        image::guess_format(&bytes).expect("guess format"),
        ImageFormat::Jpeg,
        "output should be a JPEG"
    );
    assert!(
        bytes.len() < baseline_len,
        "visually-lossless output ({} bytes) should be smaller than a q100 encode ({} bytes)",
        bytes.len(),
        baseline_len
    );
    let decoded = image::load_from_memory(&bytes).expect("decode output");
    assert_eq!(
        (decoded.width(), decoded.height()),
        (96, 96),
        "dims preserved"
    );
}

/// `optimize` preserves the input format and dimensions by default (no resize,
/// no container change).
#[test]
fn optimize_preserves_format_and_dims_by_default() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_bytes(&dir, "in.jpg", &common::detailed_jpeg(128, 96));
    let out_path = dir.path().join("out.jpg");

    let output = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run optimize");
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        stderr_str(&output)
    );

    let bytes = std::fs::read(&out_path).expect("output file");
    assert_eq!(
        image::guess_format(&bytes).expect("guess format"),
        ImageFormat::Jpeg,
        "format preserved (JPEG)"
    );
    let decoded = image::load_from_memory(&bytes).expect("decode output");
    assert_eq!(
        (decoded.width(), decoded.height()),
        (128, 96),
        "no default resize"
    );
}

/// `optimize --max N` bounds the long edge (the only way it resizes).
#[test]
fn optimize_max_bounds_long_edge() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_bytes(&dir, "in.jpg", &common::detailed_jpeg(256, 192));
    let out_path = dir.path().join("out.jpg");

    let output = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "--max",
            "128",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run optimize --max");
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        stderr_str(&output)
    );

    let decoded = image::open(&out_path).expect("decode output");
    assert!(
        decoded.width().max(decoded.height()) <= 128,
        "long edge should be ≤ 128, got {}x{}",
        decoded.width(),
        decoded.height()
    );
    assert_eq!(
        (decoded.width(), decoded.height()),
        (128, 96),
        "256x192 bounded to 128 long-edge → 128x96"
    );
}

/// `optimize -o out.png` honors the output format; the perceptual target is
/// silently ignored for the lossless format (no error).
#[test]
fn optimize_format_change_to_png() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_bytes(&dir, "in.jpg", &common::detailed_jpeg(128, 96));
    let out_path = dir.path().join("out.png");

    let output = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run optimize -o png");
    assert_eq!(
        output.status.code(),
        Some(0),
        "optimize to PNG should exit 0 (target ignored for lossless); stderr: {}",
        stderr_str(&output)
    );
    let bytes = std::fs::read(&out_path).expect("output file");
    assert_eq!(
        image::guess_format(&bytes).expect("guess format"),
        ImageFormat::Png,
        "output should be PNG"
    );
}

/// `optimize --max-size <budget>` fits the byte budget (reuses the SPEC-017/021 fit).
#[test]
fn optimize_max_size_fits_budget() {
    let dir = tempfile::tempdir().expect("tempdir");
    let src = common::detailed_jpeg(128, 128);
    let in_path = write_bytes(&dir, "in.jpg", &src);
    let out_path = dir.path().join("out.jpg");

    // A budget a third of the q100 size: feasible by lowering quality alone.
    let baseline_len = {
        let img = image::load_from_memory(&src).expect("decode src");
        let mut c = Cursor::new(Vec::new());
        let enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut c, 100);
        img.write_with_encoder(enc).expect("encode q100");
        c.into_inner().len()
    };
    let budget = (baseline_len / 3).max(1);

    let output = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "--max-size",
            &format!("{budget}B"),
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run optimize --max-size");
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        stderr_str(&output)
    );

    let bytes = std::fs::read(&out_path).expect("output file");
    assert!(
        bytes.len() <= budget,
        "output ({} bytes) should fit the {budget}B budget",
        bytes.len()
    );
}

/// A fixed `-q` with `optimize` is a usage error (optimize always auto-tunes).
#[test]
fn optimize_quality_flag_is_usage_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_bytes(&dir, "in.jpg", &common::detailed_jpeg(96, 96));
    let out_path = dir.path().join("out.jpg");

    let output = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "-q",
            "80",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run optimize -q");
    assert_eq!(
        output.status.code(),
        Some(2),
        "-q with optimize should exit 2; stderr: {}",
        stderr_str(&output)
    );
}

/// Multi-input `optimize` with `--out-dir` writes every output.
#[test]
fn optimize_multi_input_fan_out() {
    let dir = tempfile::tempdir().expect("tempdir");
    let a = write_bytes(&dir, "a.jpg", &common::detailed_jpeg(96, 96));
    let b = write_bytes(&dir, "b.jpg", &common::detailed_jpeg(112, 96));
    let out_dir = dir.path().join("out");
    std::fs::create_dir(&out_dir).unwrap();

    let output = Command::new(BIN)
        .args([
            "optimize",
            a.to_str().unwrap(),
            b.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run optimize multi");
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        stderr_str(&output)
    );

    for name in &["a.jpg", "b.jpg"] {
        assert!(
            out_dir.join(name).exists(),
            "{name} should exist in out-dir"
        );
    }
}

/// `optimize` with a missing input exits 3.
#[test]
fn optimize_missing_input_exits_3() {
    let dir = tempfile::tempdir().expect("tempdir");
    let missing = dir.path().join("nope.jpg");
    let out_path = dir.path().join("out.jpg");

    let output = Command::new(BIN)
        .args([
            "optimize",
            missing.to_str().unwrap(),
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run optimize missing");
    assert_eq!(output.status.code(), Some(3), "missing input should exit 3");
}

/// Multi-input `optimize` without `--out-dir` is a usage error (exit 2).
#[test]
fn optimize_multi_without_out_dir_is_usage_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    let a = write_bytes(&dir, "a.jpg", &common::detailed_jpeg(96, 96));
    let b = write_bytes(&dir, "b.jpg", &common::detailed_jpeg(96, 96));

    let output = Command::new(BIN)
        .args(["optimize", a.to_str().unwrap(), b.to_str().unwrap()])
        .output()
        .expect("failed to run optimize multi no out-dir");
    assert_eq!(
        output.status.code(),
        Some(2),
        "multi-input without --out-dir should exit 2"
    );
}

// ── SPEC-023: diff (perceptual comparison + CI gate) ───────────────────────────

/// Encode the decoded pixels of `src` to a JPEG at the given quality (test helper
/// for building a degraded copy of the same dimensions).
fn jpeg_at_quality(src: &[u8], q: u8) -> Vec<u8> {
    let img = image::load_from_memory(src).expect("decode src");
    let mut c = Cursor::new(Vec::new());
    let enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut c, q);
    img.write_with_encoder(enc).expect("encode jpeg");
    c.into_inner()
}

/// Parse the score from a `ssimulacra2: <N>` stdout line.
fn parse_score(stdout: &str) -> f64 {
    stdout
        .lines()
        .find_map(|l| l.strip_prefix("ssimulacra2:"))
        .unwrap_or_else(|| panic!("no ssimulacra2 line in stdout:\n{stdout}"))
        .trim()
        .parse()
        .expect("score should parse as f64")
}

/// `diff a a` (identical) scores near 100 and exits 0.
#[test]
fn diff_identical_scores_high() {
    let dir = tempfile::tempdir().expect("tempdir");
    let a = write_bytes(&dir, "a.png", &common::detailed_png(96, 96));

    let output = Command::new(BIN)
        .args(["diff", a.to_str().unwrap(), a.to_str().unwrap()])
        .output()
        .expect("failed to run diff");
    assert_eq!(
        output.status.code(),
        Some(0),
        "diff identical should exit 0; stderr: {}",
        stderr_str(&output)
    );
    let score = parse_score(&stdout_str(&output));
    assert!(
        score >= 90.0,
        "identical images should score ≥ 90, got {score}"
    );
}

/// `diff` of an image vs a heavily-degraded copy scores below the identical score
/// (and below 90), exit 0.
#[test]
fn diff_degraded_scores_lower() {
    let dir = tempfile::tempdir().expect("tempdir");
    let src = common::detailed_png(96, 96);
    let a = write_bytes(&dir, "a.png", &src);
    let b = write_bytes(&dir, "b.jpg", &jpeg_at_quality(&src, 5));

    let output = Command::new(BIN)
        .args(["diff", a.to_str().unwrap(), b.to_str().unwrap()])
        .output()
        .expect("failed to run diff");
    assert_eq!(
        output.status.code(),
        Some(0),
        "diff should exit 0; stderr: {}",
        stderr_str(&output)
    );
    let score = parse_score(&stdout_str(&output));
    assert!(
        score < 90.0,
        "a quality-5 degraded copy should score below 90, got {score}"
    );
}

/// `--fail-under 90` on a below-90 pair exits 7, with the score still on stdout.
#[test]
fn diff_fail_under_gate_fails() {
    let dir = tempfile::tempdir().expect("tempdir");
    let src = common::detailed_png(96, 96);
    let a = write_bytes(&dir, "a.png", &src);
    let b = write_bytes(&dir, "b.jpg", &jpeg_at_quality(&src, 5));

    let output = Command::new(BIN)
        .args([
            "diff",
            a.to_str().unwrap(),
            b.to_str().unwrap(),
            "--fail-under",
            "90",
        ])
        .output()
        .expect("failed to run diff --fail-under");
    assert_eq!(
        output.status.code(),
        Some(7),
        "below-threshold gate should exit 7; stderr: {}",
        stderr_str(&output)
    );
    assert!(
        stdout_str(&output).contains("ssimulacra2:"),
        "the score line should still be printed; stdout: {}",
        stdout_str(&output)
    );
}

/// `--fail-under 90` on an at/above-90 pair (identical) exits 0.
#[test]
fn diff_fail_under_gate_passes() {
    let dir = tempfile::tempdir().expect("tempdir");
    let a = write_bytes(&dir, "a.png", &common::detailed_png(96, 96));

    let output = Command::new(BIN)
        .args([
            "diff",
            a.to_str().unwrap(),
            a.to_str().unwrap(),
            "--fail-under",
            "90",
        ])
        .output()
        .expect("failed to run diff --fail-under");
    assert_eq!(
        output.status.code(),
        Some(0),
        "identical pair clears the gate; stderr: {}",
        stderr_str(&output)
    );
}

/// `--fail-under` outside 0..=100 is a usage error (exit 2).
#[test]
fn diff_fail_under_out_of_range_exits_2() {
    let dir = tempfile::tempdir().expect("tempdir");
    let a = write_bytes(&dir, "a.png", &common::detailed_png(96, 96));

    let output = Command::new(BIN)
        .args([
            "diff",
            a.to_str().unwrap(),
            a.to_str().unwrap(),
            "--fail-under",
            "150",
        ])
        .output()
        .expect("failed to run diff");
    assert_eq!(
        output.status.code(),
        Some(2),
        "--fail-under 150 should exit 2"
    );
}

/// Comparing images of different dimensions is a usage error (exit 2).
#[test]
fn diff_dimension_mismatch_exits_2() {
    let dir = tempfile::tempdir().expect("tempdir");
    let a = write_bytes(&dir, "a.png", &common::detailed_png(64, 64));
    let b = write_bytes(&dir, "b.png", &common::detailed_png(32, 32));

    let output = Command::new(BIN)
        .args(["diff", a.to_str().unwrap(), b.to_str().unwrap()])
        .output()
        .expect("failed to run diff mismatch");
    assert_eq!(
        output.status.code(),
        Some(2),
        "dimension mismatch should exit 2; stderr: {}",
        stderr_str(&output)
    );
}

/// `--json` emits a machine-readable object with score + passed.
#[test]
fn diff_json_output() {
    let dir = tempfile::tempdir().expect("tempdir");
    let a = write_bytes(&dir, "a.png", &common::detailed_png(96, 96));

    let output = Command::new(BIN)
        .args(["diff", a.to_str().unwrap(), a.to_str().unwrap(), "--json"])
        .output()
        .expect("failed to run diff --json");
    assert_eq!(
        output.status.code(),
        Some(0),
        "diff --json identical should exit 0; stderr: {}",
        stderr_str(&output)
    );
    let stdout = stdout_str(&output);
    assert!(
        stdout.contains("\"score\":"),
        "json should carry score; got: {stdout}"
    );
    assert!(
        stdout.contains("\"passed\":true"),
        "identical with no gate should be passed:true; got: {stdout}"
    );
}

/// A missing input path exits 3.
#[test]
fn diff_missing_input_exits_3() {
    let dir = tempfile::tempdir().expect("tempdir");
    let a = write_bytes(&dir, "a.png", &common::detailed_png(96, 96));
    let missing = dir.path().join("missing.png");

    let output = Command::new(BIN)
        .args(["diff", missing.to_str().unwrap(), a.to_str().unwrap()])
        .output()
        .expect("failed to run diff missing");
    assert_eq!(output.status.code(), Some(3), "missing input should exit 3");
}

// ── SPEC-024: responsive (<picture>/srcset set generator) ──────────────────────

/// `responsive --widths 320,640` writes width-scaled JPEG variants + an <img srcset>.
#[test]
fn responsive_writes_width_variants() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_bytes(&dir, "in.jpg", &common::detailed_jpeg(800, 600));
    let out_dir = dir.path().join("dist");

    let output = Command::new(BIN)
        .args([
            "responsive",
            in_path.to_str().unwrap(),
            "--widths",
            "320,640",
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run responsive");
    assert_eq!(
        output.status.code(),
        Some(0),
        "responsive should exit 0; stderr: {}",
        stderr_str(&output)
    );
    for (name, want_w) in [("in-320w.jpg", 320), ("in-640w.jpg", 640)] {
        let p = out_dir.join(name);
        assert!(p.exists(), "{name} should exist");
        let decoded = image::open(&p).expect("variant should decode");
        assert_eq!(decoded.width(), want_w, "{name} width");
    }
    let stdout = stdout_str(&output);
    assert!(
        stdout.contains("srcset="),
        "snippet should have srcset; got: {stdout}"
    );
    assert!(
        stdout.contains("320w") && stdout.contains("640w"),
        "descriptors: {stdout}"
    );
}

/// `--formats webp,jpeg` writes both per width and emits a <picture> block.
#[test]
fn responsive_multi_format_emits_picture() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_bytes(&dir, "hero.jpg", &common::detailed_jpeg(800, 600));
    let out_dir = dir.path().join("dist");

    let output = Command::new(BIN)
        .args([
            "responsive",
            in_path.to_str().unwrap(),
            "--widths",
            "320,640",
            "--formats",
            "webp,jpeg",
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run responsive multi-format");
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        stderr_str(&output)
    );

    for name in [
        "hero-320w.webp",
        "hero-640w.webp",
        "hero-320w.jpg",
        "hero-640w.jpg",
    ] {
        assert!(out_dir.join(name).exists(), "{name} should exist");
    }
    let stdout = stdout_str(&output);
    assert!(
        stdout.contains("<picture>"),
        "should emit <picture>: {stdout}"
    );
    assert!(
        stdout.contains("type=\"image/webp\""),
        "webp source: {stdout}"
    );
    assert!(
        stdout.contains("type=\"image/jpeg\""),
        "jpeg source: {stdout}"
    );
    assert!(stdout.contains("<img "), "img fallback: {stdout}");
}

/// A width greater than the source width is skipped (no upscaling), with a warning.
#[test]
fn responsive_no_upscale_skips_wide() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_bytes(&dir, "in.jpg", &common::detailed_jpeg(400, 300));
    let out_dir = dir.path().join("dist");

    let output = Command::new(BIN)
        .args([
            "responsive",
            in_path.to_str().unwrap(),
            "--widths",
            "320,800",
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run responsive");
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        stderr_str(&output)
    );
    assert!(
        out_dir.join("in-320w.jpg").exists(),
        "320 variant should exist"
    );
    assert!(
        !out_dir.join("in-800w.jpg").exists(),
        "800 must be skipped (no upscale)"
    );
    assert!(
        stderr_str(&output).contains("800") && stderr_str(&output).to_lowercase().contains("skip"),
        "should warn about skipping 800; stderr: {}",
        stderr_str(&output)
    );
}

/// If every requested width exceeds the source width → exit 2.
#[test]
fn responsive_all_widths_exceed_source_exits_2() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_bytes(&dir, "in.jpg", &common::detailed_jpeg(200, 150));
    let out_dir = dir.path().join("dist");

    let output = Command::new(BIN)
        .args([
            "responsive",
            in_path.to_str().unwrap(),
            "--widths",
            "320,640",
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run responsive");
    assert_eq!(
        output.status.code(),
        Some(2),
        "all-too-wide should exit 2; stderr: {}",
        stderr_str(&output)
    );
}

/// `--formats avif` without the feature exits 4 before writing anything.
#[cfg(not(feature = "avif"))]
#[test]
fn responsive_avif_without_feature_exits_4() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_bytes(&dir, "in.jpg", &common::detailed_jpeg(800, 600));
    let out_dir = dir.path().join("dist");

    let output = Command::new(BIN)
        .args([
            "responsive",
            in_path.to_str().unwrap(),
            "--widths",
            "320",
            "--formats",
            "avif",
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run responsive avif");
    assert_eq!(
        output.status.code(),
        Some(4),
        "avif without feature should exit 4; stderr: {}",
        stderr_str(&output)
    );
    // Nothing should have been written.
    assert!(
        !out_dir.join("in-320w.avif").exists(),
        "no file should be written on the up-front codec failure"
    );
}

/// `--no-snippet` suppresses the HTML on stdout but still writes the files.
#[test]
fn responsive_no_snippet_suppresses_html() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_bytes(&dir, "in.jpg", &common::detailed_jpeg(800, 600));
    let out_dir = dir.path().join("dist");

    let output = Command::new(BIN)
        .args([
            "responsive",
            in_path.to_str().unwrap(),
            "--widths",
            "320",
            "--no-snippet",
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run responsive --no-snippet");
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        stderr_str(&output)
    );
    assert!(
        out_dir.join("in-320w.jpg").exists(),
        "variant still written"
    );
    assert!(
        !stdout_str(&output).contains("srcset"),
        "stdout should be empty of HTML; got: {}",
        stdout_str(&output)
    );
}

/// `--out-dir` is created if it does not exist.
#[test]
fn responsive_creates_out_dir() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_bytes(&dir, "in.jpg", &common::detailed_jpeg(800, 600));
    let out_dir = dir.path().join("a/b/dist"); // nested, not pre-created

    let output = Command::new(BIN)
        .args([
            "responsive",
            in_path.to_str().unwrap(),
            "--widths",
            "320",
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run responsive");
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        stderr_str(&output)
    );
    assert!(
        out_dir.join("in-320w.jpg").exists(),
        "out-dir should be created"
    );
}

/// Malformed `--widths` is a usage error (exit 2).
#[test]
fn responsive_malformed_widths_exits_2() {
    let dir = tempfile::tempdir().expect("tempdir");
    let in_path = write_bytes(&dir, "in.jpg", &common::detailed_jpeg(800, 600));
    let out_dir = dir.path().join("dist");

    for bad in ["0", "abc"] {
        let output = Command::new(BIN)
            .args([
                "responsive",
                in_path.to_str().unwrap(),
                "--widths",
                bad,
                "--out-dir",
                out_dir.to_str().unwrap(),
            ])
            .output()
            .expect("failed to run responsive");
        assert_eq!(
            output.status.code(),
            Some(2),
            "--widths {bad} should exit 2; stderr: {}",
            stderr_str(&output)
        );
    }
}

// ── SPEC-033 decode resource limits integration test ──────────────────────────

/// Running `crustyimg info` on a 70 000×1 PNG (width > MAX_IMAGE_DIMENSION=65535)
/// must exit 1 and print a non-empty error to stderr — not panic, not hang, not
/// OOM, not exit 4 (format) or exit 3 (io). (SPEC-033, DEC-034)
#[test]
fn info_on_oversized_image_exits_1_not_panic() {
    use image::{DynamicImage, RgbImage};

    // Build a real 70 000×1 PNG (~210 KB encoded). `RgbImage::new` creates all
    // zero pixels; encoding succeeds. The decoder hits MAX_IMAGE_DIMENSION at the
    // IHDR check before any pixel data is read, so this fixture never OOMs.
    let img = RgbImage::new(70_000, 1);
    let mut buf = Cursor::new(Vec::new());
    DynamicImage::ImageRgb8(img)
        .write_to(&mut buf, ImageFormat::Png)
        .expect("encode 70_000×1 PNG");

    let dir = tempfile::tempdir().expect("tempdir");
    let bomb_path = dir.path().join("bomb.png");
    std::fs::write(&bomb_path, buf.into_inner()).expect("write bomb.png");

    let output = Command::new(BIN)
        .args(["info", bomb_path.to_str().unwrap()])
        .output()
        .expect("failed to run crustyimg info bomb.png");

    assert_eq!(
        output.status.code(),
        Some(1),
        "oversized PNG must exit 1 (LimitsExceeded); stderr: {}",
        stderr_str(&output)
    );
    let stderr = stderr_str(&output);
    assert!(
        !stderr.is_empty(),
        "stderr must be non-empty (error message expected)"
    );
}

// ── SPEC-048: optimize format auto-decision ("local f_auto") ──────────────────

/// Read the single output file produced under an `--out-dir` (fails if not exactly one).
fn optimize_single_output(dir: &std::path::Path) -> (PathBuf, Vec<u8>) {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .expect("read out-dir")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file())
        .collect();
    files.sort();
    assert_eq!(
        files.len(),
        1,
        "expected exactly one output file, got {files:?}"
    );
    let bytes = std::fs::read(&files[0]).expect("read output");
    (files[0].clone(), bytes)
}

/// `--profile preserve` is the regression anchor: it keeps the input's format
/// (engine off), reproducing today's format-preserving `optimize`.
#[test]
fn optimize_preserve_keeps_source_format() {
    let dir = tempfile::tempdir().unwrap();
    let in_path = write_bytes(&dir, "in.png", &common::detailed_png(96, 96));
    let out = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "--profile",
            "preserve",
            "-o",
            "-",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
    assert_eq!(
        image::guess_format(&out.stdout).ok(),
        Some(ImageFormat::Png),
        "preserve must keep the source PNG format"
    );
}

/// The core guarantee: `optimize` (web, auto-decide) NEVER emits a file larger
/// than the source — it ships a smaller candidate or passes the source through.
#[test]
fn optimize_web_never_larger_than_source() {
    let dir = tempfile::tempdir().unwrap();
    let src = common::detailed_png(128, 128);
    let in_path = write_bytes(&dir, "in.png", &src);
    let out_dir = dir.path().join("out");
    let out = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
    let (path, bytes) = optimize_single_output(&out_dir);
    assert!(
        image::load_from_memory(&bytes).is_ok(),
        "output {path:?} must decode"
    );
    assert!(
        bytes.len() <= src.len(),
        "web optimize must never emit a larger file: {} vs source {}",
        bytes.len(),
        src.len()
    );
}

/// Auto-decide reports its choice: a one-line summary on stderr, stdout clean.
#[test]
fn optimize_web_prints_summary_to_stderr() {
    let dir = tempfile::tempdir().unwrap();
    let in_path = write_bytes(&dir, "in.jpg", &common::detailed_jpeg(96, 96));
    let out_dir = dir.path().join("out");
    let out = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
    let err = stderr_str(&out);
    assert!(
        err.contains('\u{2192}') || err.contains("kept"),
        "expected a one-line summary on stderr, got: {err:?}"
    );
    assert!(out.stdout.is_empty(), "stdout must be clean with --out-dir");
}

/// `--quiet` suppresses the summary.
#[test]
fn optimize_web_quiet_suppresses_summary() {
    let dir = tempfile::tempdir().unwrap();
    let in_path = write_bytes(&dir, "in.png", &common::detailed_png(80, 80));
    let out_dir = dir.path().join("out");
    let out = Command::new(BIN)
        .args([
            "--quiet",
            "optimize",
            in_path.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
    assert!(
        stderr_str(&out).is_empty(),
        "--quiet must silence the summary, got: {:?}",
        stderr_str(&out)
    );
}

/// SPEC-086: the DEFAULT `optimize` (no `--verify`) stays lean — no SSIMULACRA2
/// score in the summary or the JSON explain (scoring a full-resolution winner is
/// too costly to run unconditionally — SPEC-084 acceptance #4).
#[test]
fn optimize_default_has_no_score() {
    let dir = tempfile::tempdir().unwrap();
    let in_path = write_bytes(&dir, "photo.jpg", &common::jpeg_with_exif(256, 256));
    let out_dir = dir.path().join("out");

    // Default summary (stderr) carries no ssim readout.
    let summary = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(
        summary.status.code(),
        Some(0),
        "stderr: {}",
        stderr_str(&summary)
    );
    assert!(
        !stderr_str(&summary).contains("ssim"),
        "the default summary must not carry a score, got: {}",
        stderr_str(&summary)
    );

    // The JSON explain schema is unchanged: no `ssim` field without `--verify`.
    let json = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "--out-dir",
            dir.path().join("out2").to_str().unwrap(),
            "--explain=json",
        ])
        .output()
        .unwrap();
    assert_eq!(json.status.code(), Some(0), "stderr: {}", stderr_str(&json));
    assert!(
        !stdout_str(&json).contains("\"ssim\""),
        "the default JSON explain must not carry an ssim field, got: {}",
        stdout_str(&json)
    );
}

/// SPEC-086: `optimize --verify` opts the score back on for one run — the winner's
/// SSIMULACRA2 appears on the summary and in the JSON explain, is in `(0, 100]`, and
/// matches an independent `diff` of the input against the shipped output (the readout
/// is the real metric, not a fabricated number). `jpeg_with_exif` classifies as a
/// photograph (lossy winner in both build configs) and keeps its dimensions, so the
/// input/output `diff` is dimension-matched.
#[test]
fn optimize_verify_reports_score() {
    // Pull `"<key>":<number>` out of a flat JSON object.
    fn json_number(json: &str, key: &str) -> Option<f64> {
        let needle = format!("\"{key}\":");
        let start = json.find(&needle)? + needle.len();
        let rest = &json[start..];
        let end = rest
            .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
            .unwrap_or(rest.len());
        rest[..end].parse().ok()
    }

    let dir = tempfile::tempdir().unwrap();
    // Two Adobe segments force a re-encode: a source that can be kept is, and
    // there is nothing to score. The pixels stay put, so `diff` below compares the
    // same picture; it would not apply an Orientation tag.
    let src = with_two_adobe_segments(&common::jpeg_with_exif(256, 256));
    let in_path = write_bytes(&dir, "photo.jpg", &src);
    let out_dir = dir.path().join("out");

    // Human summary (default reporter) must carry the ssim readout.
    let summary = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
            "--verify",
        ])
        .output()
        .unwrap();
    assert_eq!(
        summary.status.code(),
        Some(0),
        "stderr: {}",
        stderr_str(&summary)
    );
    assert!(
        stderr_str(&summary).contains("ssim"),
        "`--verify` summary must report a score, got: {}",
        stderr_str(&summary)
    );

    assert!(
        !stderr_str(&summary).contains("kept jpeg"),
        "the source must not be kept: {}",
        stderr_str(&summary)
    );

    // JSON explain must carry the score too; capture the machine-readable value.
    let json_out = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "--out-dir",
            dir.path().join("out2").to_str().unwrap(),
            "--verify",
            "--explain=json",
        ])
        .output()
        .unwrap();
    assert_eq!(
        json_out.status.code(),
        Some(0),
        "stderr: {}",
        stderr_str(&json_out)
    );
    let json = stdout_str(&json_out);
    assert!(
        !json.contains("\"winner\":null"),
        "a re-encode must ship: {json}"
    );
    let ssim = json_number(&json, "ssim")
        .unwrap_or_else(|| panic!("`--verify --explain=json` must carry an ssim field: {json}"));
    assert!(
        ssim > 0.0 && ssim <= 100.0,
        "the reported ssim must be in (0, 100], got {ssim}"
    );

    // Independently score the shipped output against the input via `diff` — the
    // `--verify` readout must match it within tolerance (they measure the same
    // degradation; the tolerance covers the decode/rounding paths).
    let (out_path, bytes) = optimize_single_output(&out_dir);
    assert_ne!(bytes, src, "the source must not be kept");
    let diff = Command::new(BIN)
        .args([
            "diff",
            in_path.to_str().unwrap(),
            out_path.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(diff.status.code(), Some(0), "stderr: {}", stderr_str(&diff));
    let diff_score = json_number(&stdout_str(&diff), "score")
        .unwrap_or_else(|| panic!("diff --json must carry a score: {}", stdout_str(&diff)));
    assert!(
        (ssim - diff_score).abs() <= 6.0,
        "the --verify ssim ({ssim}) must match the input↔output diff ({diff_score}) within tolerance"
    );
}

/// SPEC-108: a document-shaped scan carrying a REAL orientation tag classifies
/// `photograph`, not `document` — the accepted consequence of classifying the
/// source image.
///
/// This is a **recorded decision, not a latent bug**. Classifying pre-pipeline
/// means rule 2's decisive EXIF prior (DEC-047) is now visible where the old
/// post-pipeline analysis never saw it: `AutoOrient` drops the metadata bundle,
/// so `has_exif` was always false by the time the classifier ran. The prior
/// firing is the designed behaviour; what changed is that `web` finally reaches
/// it.
///
/// Measured cost on **this fixture** (`scan_jpeg(1200, 1600)` + orientation 6,
/// 78,670 B): this branch ships a lossy AVIF at 6,261 B / SSIMULACRA2 **88.3**;
/// the pre-SPEC-108 build shipped a lossless WebP at 6,748 B / **100.0**.
///
/// So the trade is **real quality loss in exchange for a real size win** — 7.2%
/// here, and 46.6% / 62.2% on two other document sources measured alongside it
/// (on one of which the *old* lossless path shipped 49% **larger than source**).
/// It is a trade, not a strict loss. Accepted because reordering the cascade is
/// out of SPEC-108's scope; if it is ever revisited, this test is what must
/// change, and DEC-084 records the reasoning.
///
/// **Why a bespoke fixture.** The suite's `jpeg_with_exif` carries a ZERO-ENTRY
/// IFD, and `orientation_from_exif_segment` returns `None` for it, so
/// `AutoOrient` no-ops and metadata survives the pipeline either way — that
/// fixture cannot express this case despite its name. Orientation 1 is a no-op
/// for the same reason. Only a genuine non-identity tag reproduces it.
#[test]
fn scan_with_real_orientation_tag_classifies_photograph() {
    fn class_of(dir: &tempfile::TempDir, name: &str, bytes: &[u8]) -> String {
        let in_path = write_bytes(dir, name, bytes);
        let out = Command::new(BIN)
            .args([
                "optimize",
                in_path.to_str().unwrap(),
                "--out-dir",
                dir.path().join(format!("out_{name}")).to_str().unwrap(),
                "--explain=json",
            ])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
        stdout_str(&out)
    }

    let dir = tempfile::tempdir().unwrap();
    let scan = common::scan_jpeg(1200, 1600);

    // CONTROL. Without EXIF the same pixels must reach the Document rule. If
    // this fails the fixture is not document-shaped and the assertion below is
    // vacuous — it would pass for a reason that has nothing to do with EXIF.
    let plain = class_of(&dir, "scan_plain.jpg", &scan);
    assert!(
        plain.contains("\"class\":\"document\""),
        "control failed: the scan fixture must classify as a document without EXIF, got: {plain}"
    );

    // The accepted flip: a real orientation tag routes it to rule 2 instead.
    let tagged = common::wrap_with_orientation_app1(&scan, 6);
    let flipped = class_of(&dir, "scan_orient6.jpg", &tagged);
    assert!(
        flipped.contains("\"class\":\"photograph\""),
        "a scan with a real orientation tag reaches rule 2's EXIF prior: {flipped}"
    );

    // Sanity only: the suite's zero-entry gradient fixture is not document-shaped,
    // which is why it could never have exercised the case above.
    //
    // It does NOT test the zero-entry IFD's effect on classification, and must not
    // be read as doing so — this assertion is sensitive to document-shapedness and
    // insensitive to EXIF, and a single-binary test cannot observe a pre/post delta
    // anyway. For the record, measured separately: splicing a zero-entry APP1 onto
    // this scan gives `has_exif: true` → `photograph` on BOTH builds — no delta,
    // which is exactly why DEC-084's argument rests on the non-identity tag.
    let zero_entry = common::jpeg_with_exif(64, 64);
    let ze = class_of(&dir, "zero_entry.jpg", &zero_entry);
    assert!(
        !ze.contains("\"class\":\"document\""),
        "sanity: the zero-entry gradient fixture is not document-shaped: {ze}"
    );
}

/// SPEC-105: a real EXIF-stripped grayscale photograph (≤256 RGB colours, so it
/// tripped the ≤256-colour palette gate → `graphic-logo` → 13× oversized lossless
/// WebP) now classifies as `photograph` and re-encodes to a **lossy AVIF**, not a
/// lossless WebP. Driven through the real CLI on the committed fixture (the probe's
/// method: conclude from `--explain=json`, not from unit-level introspection).
#[test]
fn optimize_grayscale_photo_is_photograph_lossy_avif() {
    // The committed real grayscale crop the maintainer owns (the Leica B&W subject).
    const FIXTURE: &[u8] = include_bytes!("fixtures/classify/grayscale_photo_leica.png");

    let dir = tempfile::tempdir().unwrap();
    let in_path = write_bytes(&dir, "gray_photo.png", FIXTURE);
    let out = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "--out-dir",
            dir.path().join("out").to_str().unwrap(),
            "--explain=json",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
    let json = stdout_str(&out);

    // The class flipped from graphic-logo to photograph…
    assert!(
        json.contains("\"class\":\"photograph\""),
        "a real grayscale photo must classify as a photograph, got: {json}"
    );
    assert!(
        !json.contains("\"class\":\"graphic-logo\""),
        "the ≤256-colour palette gate must no longer claim it: {json}"
    );
    // …and the shipped winner is a LOSSY re-encode (AVIF where built, else JPEG /
    // lossy WebP), never the lossless WebP blow-up the bug produced. Codec-agnostic
    // so it holds on every feature leg — the fast decision emits a single candidate,
    // so its disposition is the winner's.
    assert!(
        json.contains("\"winner\":0"),
        "the fast decision's single candidate must win at index 0, got: {json}"
    );
    assert!(
        json.contains("\"disposition\":\"lossy\""),
        "the winner must be a lossy re-encode, got: {json}"
    );
    assert!(
        !json.contains("\"disposition\":\"lossless\""),
        "a real photo must never ship the lossless blow-up, got: {json}"
    );
    // Where AVIF is built (the shipped default), it is specifically the AVIF candidate.
    #[cfg(feature = "avif")]
    assert!(
        json.contains("\"candidates\":[{\"format\":\"avif\",\"disposition\":\"lossy\""),
        "with avif built, the winner must be the lossy AVIF candidate, got: {json}"
    );
}

/// Pinning the format (`-o x.webp`, a recognized extension) bypasses the engine.
#[test]
fn optimize_pinned_format_bypasses_engine() {
    let dir = tempfile::tempdir().unwrap();
    let in_path = write_bytes(&dir, "in.png", &common::detailed_png(96, 96));
    let out_path = dir.path().join("out.webp");
    let out = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
    let bytes = std::fs::read(&out_path).unwrap();
    assert_eq!(
        image::guess_format(&bytes).ok(),
        Some(ImageFormat::WebP),
        "a pinned -o .webp must produce WebP (engine bypassed)"
    );
}

/// The decision is deterministic: two web runs on the same input are byte-identical.
#[test]
fn optimize_web_is_deterministic() {
    let dir = tempfile::tempdir().unwrap();
    let in_path = write_bytes(&dir, "in.png", &common::detailed_png(100, 80));
    let run = |sub: &str| -> Vec<u8> {
        let out_dir = dir.path().join(sub);
        let out = Command::new(BIN)
            .args([
                "optimize",
                in_path.to_str().unwrap(),
                "--out-dir",
                out_dir.to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
        optimize_single_output(&out_dir).1
    };
    assert_eq!(
        run("a"),
        run("b"),
        "two web optimize runs must be byte-identical"
    );
}

/// Multi-input fan-out: every input yields an output; exit 0.
#[test]
fn optimize_web_multi_input_fanout() {
    let dir = tempfile::tempdir().unwrap();
    let a = write_bytes(&dir, "a.png", &common::detailed_png(64, 64));
    let b = write_bytes(&dir, "b.png", &common::solid_png(64, 64, [10, 200, 120]));
    let out_dir = dir.path().join("out");
    let out = Command::new(BIN)
        .args([
            "optimize",
            a.to_str().unwrap(),
            b.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
    let count = std::fs::read_dir(&out_dir)
        .unwrap()
        .filter(|e| e.as_ref().unwrap().path().is_file())
        .count();
    assert_eq!(count, 2, "both inputs should produce an output");
}

// ── SPEC-084: fast default decision (AVIF-aware, single-encode, opt-in searches) ─

/// The DEFAULT `optimize` (no flags) **admits AVIF** as a candidate for a
/// photographic input and ships a modern re-encode that beats the source — the
/// fast decision's headline. With `--features avif` the engine offers AVIF at a
/// fixed quality (single encode, no byte-budget search) alongside the other
/// bucket-appropriate candidates, and `pick_winner` ships whichever admitted
/// candidate is smallest.
///
/// Asserts admission + the contract, not which candidate wins the byte race: with
/// the off-by-default `webp-lossy` feature also built, a lossy-WebP candidate
/// enters the same fixed-quality shortlist and can legitimately out-encode AVIF's
/// fixed-quality candidate on this tiny synthetic gradient (measured on this exact
/// fixture: WebP 372 B vs AVIF 525 B, both q85, source 3621 B) — a real,
/// deterministic difference in which optional codecs are compiled in, not
/// flakiness. Hard-coding "AVIF must win" bakes in a shortlist membership that
/// SPEC-102 changed (AVIF becoming default made this test compile into the
/// `webp-lossy` feature leg for the first time). What the fast decision (SPEC-084)
/// actually promises: AVIF is admitted for a photographic source, and the shipped
/// output is a modern re-encode — never a bare JPEG passthrough — that beats the
/// source.
#[cfg(feature = "avif")]
#[test]
fn optimize_default_photo_picks_avif_single_encode() {
    let dir = tempfile::tempdir().unwrap();
    // A photographic source: the EXIF camera prior classifies it as Photograph →
    // Lossy bucket, where the fast decision admits AVIF at a fixed quality.
    let src = common::jpeg_with_exif(256, 256);
    let in_path = write_bytes(&dir, "photo.jpg", &src);
    let out_dir = dir.path().join("out");

    let start = std::time::Instant::now();
    let out = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    let elapsed = start.elapsed();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));

    let report = String::from_utf8_lossy(&out.stdout);
    assert!(
        report.contains("\"format\":\"avif\""),
        "the default decision must admit AVIF as a candidate for a photo, got: {report}"
    );

    let (path, bytes) = optimize_single_output(&out_dir);
    let ext = path.extension().and_then(|e| e.to_str());
    let expected_fmt = match ext {
        Some("avif") => ImageFormat::Avif,
        Some("webp") => ImageFormat::WebP,
        _ => panic!(
            "the fast decision must pick a modern lossy format (avif/webp) for a \
             photo, not a bare JPEG passthrough: {path:?}"
        ),
    };
    assert_eq!(
        image::guess_format(&bytes).ok(),
        Some(expected_fmt),
        "output bytes must match the {ext:?} extension"
    );
    assert!(
        bytes.len() < src.len(),
        "the modern re-encode must beat the source: {} vs {}",
        bytes.len(),
        src.len()
    );
    // A single fixed-quality encode at speed 6 — NOT the 9–74 s byte-budget search
    // that re-encodes rav1e many times. This is a generous ceiling (the search would
    // blow far past it); it exists to catch a regression back to the search path.
    assert!(
        elapsed.as_secs() < 20,
        "the default must be a single fixed-quality encode, not the budget search \
         (took {elapsed:?})"
    );
}

/// `optimize --target high` still runs the **perceptual search** (opt-in), which
/// never admits AVIF (no decoder to score it) — so the output is a searched JPEG,
/// NOT the AVIF the fast default would have picked. Proves the flag selects a
/// different, unchanged path.
#[test]
fn optimize_target_flag_still_searches() {
    let dir = tempfile::tempdir().unwrap();
    let src = common::jpeg_with_exif(128, 128);
    let in_path = write_bytes(&dir, "photo.jpg", &src);
    let out_dir = dir.path().join("out");

    let out = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "--target",
            "high",
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));

    let (path, bytes) = optimize_single_output(&out_dir);
    assert_ne!(
        path.extension().and_then(|e| e.to_str()),
        Some("avif"),
        "the perceptual search must not emit AVIF (it cannot score it): {path:?}"
    );
    // The searched JPEG must still beat the source (visually-lossy-family win).
    assert!(
        bytes.len() < src.len(),
        "perceptual search should still reduce bytes: {} vs {}",
        bytes.len(),
        src.len()
    );
}

/// An unreachable perceptual target degrades to BEST EFFORT, not an error: on a
/// high-frequency noise JPEG that even quality 100 cannot match, `optimize --ssim
/// 100 -o out.jpg` exits 0, writes the highest-quality JPEG, and warns that the
/// target was not reached (the opt-in perceptual search's best-effort contract,
/// SPEC-016 — inherited by `optimize`).
#[test]
fn optimize_unreachable_target_warns_best_effort() {
    let dir = tempfile::tempdir().expect("tempdir");
    let src = noisy_jpeg(64, 64);
    let in_path = write_bytes(&dir, "noise.jpg", &src);
    let out_path = dir.path().join("out.jpg");

    let output = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "--ssim",
            "100",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run optimize --ssim 100");
    assert_eq!(
        output.status.code(),
        Some(0),
        "an unreachable target must degrade to best-effort (exit 0); stderr: {}",
        stderr_str(&output)
    );
    let bytes = std::fs::read(&out_path).expect("output file");
    assert_eq!(
        image::guess_format(&bytes).expect("guess format"),
        ImageFormat::Jpeg,
        "best-effort output should still be a valid JPEG"
    );
    let stderr = stderr_str(&output);
    assert!(
        stderr.contains("could not reach") || stderr.contains("best effort"),
        "an unreachable target should warn best-effort; got: {stderr}"
    );
}

/// `optimize --max-size N` still runs the **byte-budget search** (opt-in): the
/// output fits the budget. Proves the size path is intact after the default moved
/// to the fast decision.
#[test]
fn optimize_max_size_still_budget() {
    let dir = tempfile::tempdir().unwrap();
    let src = common::jpeg_with_exif(160, 160);
    let in_path = write_bytes(&dir, "photo.jpg", &src);
    let out_dir = dir.path().join("out");
    let budget = (src.len() / 2).max(2_000);

    let out = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "--max-size",
            &format!("{budget}"),
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));

    let (_path, bytes) = optimize_single_output(&out_dir);
    assert!(
        (bytes.len() as u64) <= budget as u64,
        "byte-budget search must fit the {budget}-byte budget, got {}",
        bytes.len()
    );
}

/// A gradient saved at a low quality, with an ICC profile and Orientation 2 (a
/// mirror). Baking the mirror forces a re-encode, and the higher quality it is
/// re-encoded at makes it larger than this source.
#[cfg(not(any(feature = "avif", feature = "webp-lossy")))]
fn mirrored_low_quality_jpeg_with_icc() -> Vec<u8> {
    let pixels = image::load_from_memory(&common::gradient_jpeg(200, 150)).unwrap();
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 50)
        .encode_image(&pixels)
        .unwrap();
    common::wrap_with_orientation_app1(&common::jpeg_with_icc(&jpeg), 2)
}

/// `jpeg` with two Adobe colour segments, both saying `YCbCr`, so it decodes to
/// the same pixels.
fn with_two_adobe_segments(jpeg: &[u8]) -> Vec<u8> {
    let adobe = b"\xFF\xEE\x00\x0EAdobe\x00\x64\x00\x00\x00\x00\x01";
    [&jpeg[..2], adobe, adobe, &jpeg[2..]].concat()
}

/// A metadata-carrying, detailed LOSSY source must ship a compact LOSSY re-encode —
/// never a lossless WebP/PNG blow-up (SPEC-084 never-bigger, Finding 1). The source is
/// a detailed gradient JPEG carrying an ICC profile, so the raw bytes can't pass
/// through (the ICC must be stripped). SPEC-105 now classifies this detailed content
/// as the **photograph** it is (the gradient/EXIF-stripped-colour exposure the probe
/// found), so its bucket is `Lossy` and the shipped candidate is a lossy AVIF (default
/// build) or JPEG (`--no-default-features`) — either way a compact lossy encode, never
/// the lossless blow-up. Before SPEC-105 the same guarantee held via the metadata-
/// forced JPEG fallback out of the (mis-assigned) graphic bucket; the corrected
/// classification reaches it more directly, and the never-a-lossless-blow-up + ICC-
/// stripped guarantees are unchanged.
///
/// The disposition is read from `--explain=json`, not sniffed from the output bytes.
/// `guess_format` cannot tell a lossy WebP from a lossless one — and it accepted AVIF,
/// JPEG *and* WebP here, so it could not fail for any format this test admits. The
/// decision engine states what it shipped; assert that (SPEC-109 AC-4).
#[test]
fn optimize_detailed_icc_source_ships_lossy_disposition() {
    let dir = tempfile::tempdir().unwrap();
    // Two Adobe segments mean the file can't be checked, so it is never kept. An
    // Orientation tag would force the re-encode too, but any EXIF classifies the
    // source as a camera photo, and this must get there from its content.
    let src = with_two_adobe_segments(&common::detailed_jpeg_with_icc(256, 256));
    assert_eq!(common::orientation_of(&src), None, "no EXIF in the source");
    let in_path = write_bytes(&dir, "detailed_icc.jpg", &src);
    let out_dir = dir.path().join("out");

    let out = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
            "--explain=json",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
    let json = stdout_str(&out);

    // The engine's own verdict: something shipped, and every candidate it considered
    // was lossy — so the winner is lossy whichever index it landed on. (The shortlist
    // size is leg-dependent: one candidate on the lean build, three with
    // `webp-lossy`, where the winner is index 1. Asserting a fixed winner index here
    // would pin the codec set, not the guarantee.)
    assert!(
        !json.contains("\"winner\":null"),
        "a source that can't be checked cannot pass through — something must ship: {json}"
    );
    assert!(
        json.contains("\"class\":\"photograph\""),
        "the detailed content must classify as a photograph: {json}"
    );
    assert!(
        json.contains("\"disposition\":\"lossy\""),
        "the metadata-carrying detailed source must ship a LOSSY re-encode, got: {json}"
    );
    assert!(
        !json.contains("\"disposition\":\"lossless\""),
        "no lossless candidate may even be on the shortlist — that is the blow-up: {json}"
    );

    let (out_path, bytes) = optimize_single_output(&out_dir);
    assert_ne!(bytes, src, "the source must not be kept");

    // The byte-level guard is the report's HONESTY, checked against the file on disk
    // (SPEC-109 AC-5). The bound this replaces was self-referential — a lossless WebP
    // this test encoded itself with the `image` crate at default effort, which a
    // shipped lossless WebP at higher effort satisfies — and the obvious replacement,
    // "smaller than the source", is not a guarantee SPEC-084 makes: stripping the ICC
    // forces a re-encode that an already-tight JPEG source can beat, and on the lean
    // leg it does (7231 B out for 6101 B in). What is promised is that the report says
    // so rather than clamping to a break-even "0% smaller" — so assert exactly that,
    // in both directions, on whichever leg is running.
    assert_eq!(
        json.contains("\"larger_than_source\":true"),
        bytes.len() > src.len(),
        "the report must agree with the bytes on disk: shipped {} B for a {} B source ({}), report: {json}",
        bytes.len(),
        src.len(),
        out_path.display()
    );
    // Kept as a supplement, not as the proof — the disposition assertion above is what
    // rules out the lossless blow-up. A lossless WebP of the same pixels is the shape
    // of the blow-up the bug produced.
    let pixels = image::load_from_memory(&src).unwrap();
    let mut lossless_webp = std::io::Cursor::new(Vec::new());
    pixels
        .write_to(&mut lossless_webp, ImageFormat::WebP)
        .unwrap();
    let blowup = lossless_webp.into_inner().len();
    assert!(
        bytes.len() < blowup,
        "shipped {} B; a lossless blow-up would be {} B — the compact lossy re-encode must beat it",
        bytes.len(),
        blowup
    );

    // The ICC metadata must be gone (the whole reason we couldn't raw-passthrough).
    let info = Command::new(BIN)
        .args(["info", "--json", out_path.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(info.status.code(), Some(0), "stderr: {}", stderr_str(&info));
    let info_stdout = String::from_utf8_lossy(&info.stdout);
    assert!(
        info_stdout.contains("\"has_icc\":false"),
        "ICC must be stripped from the fallback output: {info_stdout}"
    );
}

/// A graphic JPEG whose only extra is a colour profile is kept without it: there
/// is nothing to re-encode, so the file that ships is the graphic itself.
#[test]
fn optimize_keeps_a_graphic_jpeg_without_its_icc_profile() {
    const GRAPHIC: &[u8] = include_bytes!("fixtures/classify/checker_graphic.jpg");

    let dir = tempfile::tempdir().unwrap();
    let src = common::jpeg_with_icc(GRAPHIC);
    let in_path = write_bytes(&dir, "graphic_icc.jpg", &src);
    let out_dir = dir.path().join("out");

    let out = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
            "--explain=json",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
    let json = stdout_str(&out);
    assert!(json.contains("\"winner\":null"), "{json}");

    let (out_path, bytes) = optimize_single_output(&out_dir);
    assert!(
        bytes == GRAPHIC,
        "{} B shipped, not the graphic",
        bytes.len()
    );

    let info = Command::new(BIN)
        .args(["info", "--json", out_path.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(info.status.code(), Some(0), "stderr: {}", stderr_str(&info));
    let info_stdout = String::from_utf8_lossy(&info.stdout);
    assert!(info_stdout.contains("\"has_icc\":false"), "{info_stdout}");
}

/// A graphic is offered lossless candidates only. When the picture was changed, so
/// the source cannot ship, a lossy source also gets one lossy candidate, so that a
/// lossless blow-up is not the only choice. The proof the branch ran is the
/// shortlist: a lossy candidate here can only have been appended by it.
#[test]
fn a_changed_graphic_jpeg_is_offered_a_lossy_candidate() {
    const GRAPHIC: &[u8] = include_bytes!("fixtures/classify/checker_graphic.jpg");

    let dir = tempfile::tempdir().unwrap();
    let in_path = write_bytes(&dir, "graphic.jpg", GRAPHIC);
    let recipe = write_bytes(
        &dir,
        "r.toml",
        b"version = \"1\"\n[[step]]\nop = \"flip\"\naxis = \"horizontal\"\n\
          [[step]]\nop = \"optimize\"\n",
    );
    let out_dir = dir.path().join("out");

    let out = Command::new(BIN)
        .args([
            "apply",
            "--recipe",
            recipe.to_str().unwrap(),
            in_path.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
    let json = stdout_str(&out);
    assert!(json.contains("\"class\":\"graphic-logo\""), "{json}");
    assert!(json.contains("\"disposition\":\"lossy\""), "{json}");
    assert!(json.contains("\"winner\":0"), "{json}");
    assert!(json.contains("\"larger_than_source\":true"), "{json}");
}

// ── SPEC-085: `web` flagship verb + bundled-recipe registry ───────────────────

/// Decode an output image's dimensions via the binary's `info --json` — the robust
/// path for AVIF, which the `image` test crate cannot decode (crustyimg decodes it
/// natively via `re_rav1d`, but the `image` crate's `avif` feature is encode-only).
fn info_dims(path: &std::path::Path) -> (u32, u32) {
    let out = Command::new(BIN)
        .args(["info", "--json", path.to_str().unwrap()])
        .output()
        .expect("run info --json");
    assert_eq!(out.status.code(), Some(0), "info: {}", stderr_str(&out));
    let json = String::from_utf8_lossy(&out.stdout);
    // Minimal field extraction (no JSON dep in the test crate): find `"key":<int>`.
    let field = |key: &str| -> u32 {
        let needle = format!("\"{key}\":");
        let start = json.find(&needle).expect("field present") + needle.len();
        let rest = &json[start..];
        let end = rest
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len());
        rest[..end].parse().expect("integer field")
    };
    (field("width"), field("height"))
}

/// A flat, few-color "logo" graphic (4 solid vertical bands): classifies as
/// `graphic-logo` → the lossless bucket, so the `web`/optimize decision keeps it
/// lossless (WebP/PNG) and never picks AVIF. `400×300` stays under the 2048 default,
/// so `web` does not downscale it — a lossless WebP of the same pixels round-trips
/// bit-exactly.
fn banded_graphic_png(w: u32, h: u32) -> Vec<u8> {
    let bands = [
        image::Rgb([200u8, 30, 30]),
        image::Rgb([30, 200, 30]),
        image::Rgb([30, 30, 200]),
        image::Rgb([240, 240, 240]),
    ];
    let mut img = RgbImage::new(w, h);
    for (x, _y, px) in img.enumerate_pixels_mut() {
        *px = bands[((x * 4 / w.max(1)) % 4) as usize];
    }
    let mut c = Cursor::new(Vec::new());
    DynamicImage::ImageRgb8(img)
        .write_to(&mut c, ImageFormat::Png)
        .unwrap();
    c.into_inner()
}

/// The headline: `web <photo>` downscales the long edge to the bound, ADMITS
/// **AVIF** as a candidate via the fast decision (SPEC-084), ships something
/// smaller than the source, strips metadata, and **reports an SSIMULACRA2
/// score** on the (downscaled) output.
///
/// Asserts admission, not the winner: a debug-build, multithreaded `rav1e` encode's
/// measured bytes can vary under heavy concurrent CPU load (CI runs a 3-OS matrix in
/// parallel), so hard-coding "AVIF must be the smallest candidate" for a tiny
/// synthetic image is a race, not a property — it flipped under load even though the
/// engine's decision (admit AVIF for this photographic bucket) never changed. The
/// `--json` explain report names every admitted candidate regardless of which one's
/// measured bytes happened to win.
///
/// Uses `--max 128` so the AVIF encode is on a tiny image — the debug-build encoder
/// is far too slow to AVIF-encode a 2048px image inside a unit test. The 2048 default
/// downscale is validated on the real corpus in the build report; here we prove the
/// downscale *mechanism* + modernize + score end to end.
#[cfg(feature = "avif")]
#[test]
fn web_photo_downscales_modernizes_scores() {
    let dir = tempfile::tempdir().unwrap();
    // A photographic source (EXIF camera prior → Photograph → the AVIF-admitting
    // lossy bucket), 384×288 so `--max 128` actually downscales it.
    let src = common::jpeg_with_exif(384, 288);
    let in_path = write_bytes(&dir, "photo.jpg", &src);
    let out_dir = dir.path().join("out");

    let out = Command::new(BIN)
        .args([
            "web",
            in_path.to_str().unwrap(),
            "--max",
            "128",
            "--out-dir",
            out_dir.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));

    let report = String::from_utf8_lossy(&out.stdout);
    assert!(
        report.contains("\"format\":\"avif\""),
        "web must admit AVIF as a candidate for a photographic source, got: {report}"
    );

    let (path, bytes) = optimize_single_output(&out_dir);
    // Downscaled: the long edge is the 128 bound (384×288 → 128×96), whichever
    // admitted candidate won the byte race.
    assert_eq!(
        info_dims(&path),
        (128, 96),
        "web must downscale the long edge to the --max bound"
    );
    assert!(
        bytes.len() < src.len(),
        "web output ({}) must be smaller than the source ({})",
        bytes.len(),
        src.len()
    );
    // The score rides the `--json` report (`web` always scores the winner).
    assert!(
        report.contains("\"ssim\":"),
        "web must report an SSIMULACRA2 score, got: {report}"
    );
    // Metadata stripped (the EXIF is gone).
    let info = Command::new(BIN)
        .args(["info", "--json", path.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        String::from_utf8_lossy(&info.stdout).contains("\"has_exif\":false"),
        "web must strip metadata: {}",
        String::from_utf8_lossy(&info.stdout)
    );
}

/// `web <graphic>` keeps a flat few-color logo **lossless** — the content branch
/// (DEC-048) holds through the `web` flow: never AVIF, and the pixels round-trip
/// bit-exactly. Feature-independent (a graphic never admits AVIF).
#[test]
fn web_graphic_stays_lossless() {
    let dir = tempfile::tempdir().unwrap();
    let src = banded_graphic_png(400, 300);
    let in_path = write_bytes(&dir, "logo.png", &src);
    let out_dir = dir.path().join("out");

    let out = Command::new(BIN)
        .args([
            "web",
            in_path.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));

    let (path, bytes) = optimize_single_output(&out_dir);
    let fmt = image::guess_format(&bytes).ok();
    assert_ne!(
        fmt,
        Some(ImageFormat::Avif),
        "a graphic must not become AVIF"
    );
    assert!(
        matches!(fmt, Some(ImageFormat::WebP) | Some(ImageFormat::Png)),
        "a graphic must stay in a lossless format (WebP/PNG), got {fmt:?} ({path:?})"
    );
    // Lossless: the decoded output equals the source pixels bit-for-bit (400×300 is
    // under the 2048 default, so there is no downscale to change them).
    let out_pixels = image::load_from_memory(&bytes).unwrap().to_rgb8();
    let src_pixels = image::load_from_memory(&src).unwrap().to_rgb8();
    assert_eq!(
        (out_pixels.width(), out_pixels.height()),
        (400, 300),
        "no downscale for a sub-2048 graphic"
    );
    assert_eq!(
        out_pixels.into_raw(),
        src_pixels.into_raw(),
        "the graphic must be re-encoded losslessly (pixels unchanged)"
    );
}

/// `web` never upscales a source already smaller than the downscale default: a
/// 200×150 image keeps its dimensions. Feature-independent (a graphic source).
#[test]
fn web_never_upscales_small_source() {
    let dir = tempfile::tempdir().unwrap();
    let in_path = write_bytes(&dir, "small.png", &banded_graphic_png(200, 150));
    let out_dir = dir.path().join("out");

    let out = Command::new(BIN)
        .args([
            "web",
            in_path.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));

    let (_path, bytes) = optimize_single_output(&out_dir);
    let decoded = image::load_from_memory(&bytes).expect("output must decode");
    assert_eq!(
        (decoded.width(), decoded.height()),
        (200, 150),
        "web must not upscale a sub-default source"
    );
}

/// `web <inputs>` == `apply --recipe web <inputs>`: the verb and the bundled recipe
/// reach the identical engine, land on the same candidate set, and produce
/// **byte-identical** output (same format, dims, bytes) — checked by comparing the
/// two runs to EACH OTHER, not against a hard-coded expected format. A debug-build,
/// multithreaded `rav1e` encode's measured bytes can vary under heavy concurrent CPU
/// load (CI's parallel 3-OS matrix), so "AVIF must win the byte race" is a race, not
/// a property, even though "both paths admit AVIF and agree with each other" holds
/// regardless. Uses a 256×256 photo (under 2048, so neither path downscales) to keep
/// the debug AVIF encode small.
#[cfg(feature = "avif")]
#[test]
fn web_equals_apply_recipe_web() {
    let dir = tempfile::tempdir().unwrap();
    let src = common::jpeg_with_exif(256, 256);
    let in_path = write_bytes(&dir, "photo.jpg", &src);
    let verb_dir = dir.path().join("verb");
    let recipe_dir = dir.path().join("recipe");

    let verb = Command::new(BIN)
        .args([
            "web",
            in_path.to_str().unwrap(),
            "--out-dir",
            verb_dir.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(verb.status.code(), Some(0), "stderr: {}", stderr_str(&verb));

    let recipe = Command::new(BIN)
        .args([
            "apply",
            "--recipe",
            "web",
            in_path.to_str().unwrap(),
            "--out-dir",
            recipe_dir.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(
        recipe.status.code(),
        Some(0),
        "stderr: {}",
        stderr_str(&recipe)
    );

    // Both paths must admit AVIF as a candidate for this photo (SPEC-084) —
    // independent of which candidate's measured bytes happened to win the race.
    let verb_report = String::from_utf8_lossy(&verb.stdout);
    let recipe_report = String::from_utf8_lossy(&recipe.stdout);
    assert!(
        verb_report.contains("\"format\":\"avif\""),
        "web must admit AVIF as a candidate, got: {verb_report}"
    );
    assert!(
        recipe_report.contains("\"format\":\"avif\""),
        "apply --recipe web must admit AVIF as a candidate, got: {recipe_report}"
    );

    let (verb_path, verb_bytes) = optimize_single_output(&verb_dir);
    let (recipe_path, recipe_bytes) = optimize_single_output(&recipe_dir);
    assert_eq!(
        verb_path.extension(),
        recipe_path.extension(),
        "web and apply --recipe web must agree on format"
    );
    assert_eq!(
        verb_bytes, recipe_bytes,
        "web and apply --recipe web must produce byte-identical output"
    );
}

/// `web <in> -o out.png` == `apply --recipe web <in> -o out.png`: a pinned format
/// (`-o` extension) is honored on BOTH paths. The terminal-`optimize` apply path
/// diverts to the same plain re-encode the `web` verb does, so the output is a real
/// PNG of the downscaled image — NOT AVIF bytes written to a `.png` — and the two
/// paths are byte-identical. Feature-independent: the pin skips the AVIF decision.
#[test]
fn web_pinned_format_equals_apply_recipe_web_pinned() {
    let dir = tempfile::tempdir().unwrap();
    let src = common::jpeg_with_exif(256, 256);
    let in_path = write_bytes(&dir, "photo.jpg", &src);
    let verb_out = dir.path().join("verb.png");
    let recipe_out = dir.path().join("recipe.png");

    let verb = Command::new(BIN)
        .args([
            "web",
            in_path.to_str().unwrap(),
            "-o",
            verb_out.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(verb.status.code(), Some(0), "stderr: {}", stderr_str(&verb));

    let recipe = Command::new(BIN)
        .args([
            "apply",
            "--recipe",
            "web",
            in_path.to_str().unwrap(),
            "-o",
            recipe_out.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(
        recipe.status.code(),
        Some(0),
        "stderr: {}",
        stderr_str(&recipe)
    );

    let verb_bytes = std::fs::read(&verb_out).unwrap();
    let recipe_bytes = std::fs::read(&recipe_out).unwrap();
    // The pin is honored on both paths: a real PNG, not AVIF-in-a-`.png`.
    assert_eq!(
        image::guess_format(&verb_bytes).ok(),
        Some(ImageFormat::Png),
        "web -o .png must write a real PNG (pin honored)"
    );
    assert_eq!(
        image::guess_format(&recipe_bytes).ok(),
        Some(ImageFormat::Png),
        "apply --recipe web -o .png must write a real PNG, not AVIF-in-a-.png"
    );
    assert_eq!(
        verb_bytes, recipe_bytes,
        "the pinned web verb and apply --recipe web must be byte-identical"
    );
}

/// `web` reads a RAW input end to end (the embedded preview, PROJ-009) — a
/// "sharp can't do this" path. The 64×48 preview stays under the 2048 default (no
/// downscale); the output just has to decode. Feature-independent.
#[test]
fn web_reads_raw_input() {
    const RAW_FIXTURE: &[u8] = include_bytes!("fixtures/raw/synthetic_preview.nef");
    let dir = tempfile::tempdir().unwrap();
    let in_path = dir.path().join("in.nef");
    std::fs::write(&in_path, RAW_FIXTURE).unwrap();
    let out_dir = dir.path().join("out");

    let out = Command::new(BIN)
        .args([
            "web",
            in_path.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));

    let (path, _bytes) = optimize_single_output(&out_dir);
    assert_eq!(
        info_dims(&path),
        (64, 48),
        "the RAW preview (64×48) flows through web unscaled"
    );
}

// ── SPEC-090: reconcile `web`'s never-bigger claim with its baseline (DEC-075) ──

/// The spec's central case: `web` must re-encode (ICC forces a strip, DEC-017) an
/// already near-optimally-compressed source, and the re-encode comes back LARGER
/// than the ORIGINAL — `web` cannot ship the raw source (it would leak the ICC
/// profile) and it cannot also promise "never bigger" once nothing beats it. The
/// output is shipped, and the fact is SURFACED, never hidden: an explicit
/// `larger_than_source` flag in the `--json` audit report AND a `note:` on stderr,
/// with savings read honestly as "N% larger" (SPEC-084 not regressed).
///
/// Gated to the **lossless-only** codec build (`not(any(avif, webp-lossy))`): the
/// case only exists when NO lossy encoder can beat the tiny source. On this leg a
/// JPEG source (`has_alpha` correctly `false`, SPEC-108/DEC-084) shortlists a single
/// fixed-quality JPEG re-encode with no search — enough headroom loss on an already
/// simple, small image to land larger. Add any lossy encoder built for real search
/// (`avif`, `webp-lossy`) and it beats the source, so the reproduction no longer
/// holds. The signal itself is codec-independent (a byte comparison) and is
/// unit-tested in `analysis::decide` for every feature build
/// (`larger_than_source_flag_only_when_output_exceeds_source`).
#[cfg(not(any(feature = "avif", feature = "webp-lossy")))]
#[test]
fn web_output_larger_than_original_is_surfaced() {
    let dir = tempfile::tempdir().unwrap();
    // A small, simple, already tightly compressed JPEG carrying an ICC profile
    // and Orientation 2: `web` must bake the mirror, so the source can't be kept,
    // and the fixed-quality re-encode this leg's lossless-only shortlist falls
    // back to (no lossy codec is built) can't get down to the source's size.
    let src = mirrored_low_quality_jpeg_with_icc();
    let in_path = write_bytes(&dir, "tiny_big.jpg", &src);
    let out_dir = dir.path().join("out");

    let out = Command::new(BIN)
        .args([
            "web",
            in_path.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));

    // The fixture must actually reproduce the case (else the test proves nothing).
    let (_path, bytes) = optimize_single_output(&out_dir);
    assert!(
        bytes.len() > src.len(),
        "fixture must reproduce web-larger-than-original: out {} vs source {}",
        bytes.len(),
        src.len()
    );

    // Signal 1 — the machine-readable audit flag (additive, gated), plus honest
    // negative savings (SPEC-084 not regressed: "N% larger", never a clamped 0).
    let json = stdout_str(&out);
    assert!(
        json.contains("\"larger_than_source\":true"),
        "the --json report must flag the larger-than-source output: {json}"
    );
    assert!(
        json.contains("\"savings_percent\":-"),
        "savings must read honestly negative (larger): {json}"
    );

    // Signal 2 — the stderr note (present even under --json, whose report owns
    // stdout), so a human is told the flagship shrink verb shipped a bigger file.
    let err = stderr_str(&out);
    assert!(
        !json.contains("\"winner\":null")
            && !err.contains("without its metadata")
            && err.contains("orientation baked"),
        "the source must not be kept: {json} {err}"
    );
    assert!(
        err.contains("note:") && err.contains("larger than the"),
        "stderr must carry an explicit larger-than-source note: {err}"
    );
    // stdout stays pipe-clean JSON (the note is not leaked onto it).
    assert!(
        !json.contains("note:"),
        "the note belongs on stderr, not the JSON stdout: {json}"
    );
}

/// The default channel (no `--json`) also surfaces the larger case: the one-line
/// summary reads "N% larger" (SPEC-084) AND the explicit `note:` follows. Gated to
/// the lossless-only codec build (`not(any(avif, webp-lossy))`) for the same reason
/// as above — any lossy encoder built for real search beats the tiny source, so the
/// case disappears.
#[cfg(not(any(feature = "avif", feature = "webp-lossy")))]
#[test]
fn web_larger_than_original_noted_on_default_channel() {
    let dir = tempfile::tempdir().unwrap();
    let src = mirrored_low_quality_jpeg_with_icc();
    let in_path = write_bytes(&dir, "tiny_big.jpg", &src);
    let out_dir = dir.path().join("out");

    let out = Command::new(BIN)
        .args([
            "web",
            in_path.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
    let err = stderr_str(&out);
    assert!(
        !err.contains("kept jpeg")
            && !err.contains("without its metadata")
            && err.contains("orientation baked"),
        "the source must not be kept: {err}"
    );
    assert!(err.contains("larger"), "summary must read 'larger': {err}");
    assert!(
        err.contains("note:"),
        "the default channel must also carry the note: {err}"
    );
    assert!(out.stdout.is_empty(), "stdout stays clean with --out-dir");
}

/// `optimize` (the keep-dimensions byte-primitive) is UNCHANGED and out of scope:
/// on a metadata-free source it never ships a larger file. The same large,
/// heavily-compressed content that makes `web` grow (because `web` downscales)
/// leaves `optimize` at ≤ source (because it keeps dimensions) — no
/// `larger_than_source` flag, no note. Feature-independent and fast.
#[test]
fn optimize_never_bigger_still_unconditional() {
    let dir = tempfile::tempdir().unwrap();
    // Metadata-free: no forced re-encode. A detailed PNG re-encodes to a smaller
    // format OR passes through — never larger.
    let src = common::detailed_png(400, 300);
    let in_path = write_bytes(&dir, "in.png", &src);
    let out_dir = dir.path().join("out");

    let out = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
    let (_path, bytes) = optimize_single_output(&out_dir);
    assert!(
        bytes.len() <= src.len(),
        "optimize keep-dims must never ship larger: {} vs source {}",
        bytes.len(),
        src.len()
    );
    let json = stdout_str(&out);
    assert!(
        !json.contains("larger_than_source"),
        "a never-bigger optimize run must not flag larger-than-source: {json}"
    );
    assert!(
        !stderr_str(&out).contains("note:"),
        "no larger-than-source note when optimize did not grow: {}",
        stderr_str(&out)
    );
}

/// `optimize` byte-identity anchor for the keep-dims primitive (untouched by this
/// spec): a metadata-free source that no candidate can beat passes through
/// BYTE-FOR-BYTE — the output equals the input exactly. (The cross-binary pre-spec
/// oracle diff is run at build/verify; this pins the invariant in-suite.)
#[test]
fn optimize_metadata_free_passthrough_is_byte_identical() {
    let dir = tempfile::tempdir().unwrap();
    // A committed metadata-free JPEG of a fine checkerboard: a genuine low-entropy
    // graphic (`graphic-logo`, entropy well under `PHOTO_ENTROPY_STRONG`, so SPEC-105
    // leaves it lossless), whose high spatial frequency makes every lossless candidate
    // LARGER than the compact JPEG source — so nothing beats it and the raw source
    // ships verbatim. (Was `detailed_jpeg`, a gradient that SPEC-105 now correctly
    // classifies as a photograph — for which AVIF *does* beat the source, so it is no
    // longer a passthrough fixture.)
    let src: Vec<u8> = include_bytes!("fixtures/classify/checker_graphic.jpg").to_vec();
    let in_path = write_bytes(&dir, "in.jpg", &src);
    let out_dir = dir.path().join("out");

    let out = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
    let (_path, bytes) = optimize_single_output(&out_dir);
    assert_eq!(
        bytes, src,
        "a non-beatable metadata-free source must pass through byte-identically"
    );
}

/// The common path is unchanged (the additive/gated discipline): a normal photo
/// `web` shrinks emits NO `larger_than_source` flag and NO note — the field rides
/// the report only when the output is actually larger. Feature-independent.
///
/// This case is deliberately the EXIF one; `web_classifies_a_no_exif_source` below
/// covers the other side. Note what this test does *not* pin: the 3000px source forces
/// a downscale, so "web shrinks" here is guaranteed by resampling, not by the encoder
/// decision.
#[test]
fn web_normal_case_no_larger_flag() {
    let dir = tempfile::tempdir().unwrap();
    // A large JPEG-with-EXIF photograph (3000px): the EXIF camera-prior classifies it
    // as a photograph directly (independent of SPEC-105), and at 3000px `web`'s
    // downscale to the 2048 max-edge shrinks it on EVERY feature leg regardless of the
    // lossy codec (AVIF where built, else JPEG). (Synthetic `detailed_png` — a smooth
    // gradient plus a mild 8px checker, `tests/common/mod.rs` — BLOWS UP under lossy
    // re-encode, and the small committed photo crops hit the never-bigger passthrough.)
    let src = common::jpeg_with_exif(3000, 2000);
    let in_path = write_bytes(&dir, "photo.jpg", &src);
    let out_dir = dir.path().join("out");

    let out = Command::new(BIN)
        .args([
            "web",
            in_path.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
    let (_path, bytes) = optimize_single_output(&out_dir);
    assert!(
        bytes.len() < src.len(),
        "normal web must shrink: {} vs {}",
        bytes.len(),
        src.len()
    );
    let json = stdout_str(&out);
    assert!(
        !json.contains("larger_than_source"),
        "a shrinking run must not carry the flag (schema byte-identical): {json}"
    );
    assert!(
        !stderr_str(&out).contains("note:"),
        "no note on a shrinking run: {}",
        stderr_str(&out)
    );
}

/// `web` classifies a source with **no EXIF** — the path the demo and RAW-preview
/// extraction actually take, since both strip EXIF.
///
/// The test above uses `jpeg_with_exif`, whose camera prior returns at rule 2 before
/// the entropy rule ever runs, so between them the `web` verb had zero coverage of the
/// no-EXIF classification path. Two committed real fixtures pin both answers on that
/// path: a photo that must reach `photograph` on entropy alone, and a graphic that must
/// stay `graphic-logo` (SPEC-109 AC-7).
#[test]
fn web_classifies_a_no_exif_source() {
    const PHOTO: &[u8] = include_bytes!("fixtures/classify/grayscale_photo_leica.png");
    const GRAPHIC: &[u8] = include_bytes!("fixtures/classify/dithered_graphic.png");

    for (name, bytes, want) in [
        ("photo.png", PHOTO, "photograph"),
        ("graphic.png", GRAPHIC, "graphic-logo"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let in_path = write_bytes(&dir, name, bytes);
        let out = Command::new(BIN)
            .args([
                "web",
                in_path.to_str().unwrap(),
                "--out-dir",
                dir.path().join("out").to_str().unwrap(),
                "--json",
            ])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
        let json = stdout_str(&out);

        // No EXIF in either source, so rule 2 cannot be what decided this.
        let info = Command::new(BIN)
            .args(["info", "--json", in_path.to_str().unwrap()])
            .output()
            .unwrap();
        assert!(
            String::from_utf8_lossy(&info.stdout).contains("\"has_exif\":false"),
            "{name} must carry no EXIF, else this tests rule 2 instead: {}",
            String::from_utf8_lossy(&info.stdout)
        );
        assert!(
            json.contains(&format!("\"class\":\"{want}\"")),
            "{name}: web must classify a no-EXIF source as {want}, got: {json}"
        );
    }
}

/// Bundled-vs-path precedence: a **real recipe file always wins**. Passing the path
/// to a file (an `invert` recipe) runs THAT recipe — a plain pixel op, format
/// preserved, no auto-decision — proving a file path is honored and shadows any
/// bundled name. Separately, a bare bundled name (`gallery`) resolves to the shipped
/// flow and reaches the optimize decision (an `ssim` report). Feature-independent.
#[test]
fn apply_prefers_real_path_over_bundled_name() {
    let dir = tempfile::tempdir().unwrap();
    let in_path = write_bytes(&dir, "in.png", &common::detailed_png(64, 64));

    // A real file recipe (invert), passed by path → runs the file, not any bundle.
    let recipe_path = write_recipe(
        &dir,
        "web.toml",
        "version = \"1\"\n[[step]]\nop = \"invert\"\n",
    );
    let out_path = dir.path().join("out.png");
    let file_run = Command::new(BIN)
        .args([
            "apply",
            "--recipe",
            recipe_path.to_str().unwrap(),
            in_path.to_str().unwrap(),
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(
        file_run.status.code(),
        Some(0),
        "stderr: {}",
        stderr_str(&file_run)
    );
    // The file recipe is a plain pixel pipeline: format preserved (PNG), and NO
    // optimize-flow report (no `ssim`) — proving the bundled `web` flow did NOT run.
    let bytes = std::fs::read(&out_path).unwrap();
    assert_eq!(
        image::guess_format(&bytes).ok(),
        Some(ImageFormat::Png),
        "the file's invert recipe preserves the PNG format"
    );
    assert!(
        !stderr_str(&file_run).contains("ssim"),
        "the file recipe must not trigger the bundled web/optimize flow"
    );

    // A bare bundled name resolves and DOES reach the optimize decision.
    let out_dir = dir.path().join("bundled");
    let bundled_run = Command::new(BIN)
        .args([
            "apply",
            "--recipe",
            "gallery",
            in_path.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(
        bundled_run.status.code(),
        Some(0),
        "bundled gallery must resolve and run; stderr: {}",
        stderr_str(&bundled_run)
    );
    assert!(
        stderr_str(&bundled_run).contains("ssim") || stderr_str(&bundled_run).contains('\u{2192}'),
        "the bundled recipe must reach the optimize flow (a report), got: {}",
        stderr_str(&bundled_run)
    );
}

// ── SPEC-049: --explain trace ─────────────────────────────────────────────────

/// `--explain` writes the human trace to stderr; stdout stays clean.
#[test]
fn optimize_explain_human_to_stderr() {
    let dir = tempfile::tempdir().unwrap();
    let in_path = write_bytes(&dir, "in.png", &common::detailed_png(96, 96));
    let out_dir = dir.path().join("out");
    let out = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
            "--explain",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
    let err = stderr_str(&out);
    assert!(
        err.contains("class="),
        "human trace missing features: {err:?}"
    );
    assert!(
        err.contains("reason:"),
        "human trace missing reason: {err:?}"
    );
    assert!(
        out.stdout.is_empty(),
        "stdout must stay clean for --explain"
    );
}

/// `--explain=json` emits deterministic machine-readable JSON to stdout.
#[test]
fn optimize_explain_json_to_stdout_deterministic() {
    let dir = tempfile::tempdir().unwrap();
    let in_path = write_bytes(&dir, "in.png", &common::detailed_png(100, 80));
    let run = |sub: &str| -> Vec<u8> {
        let out_dir = dir.path().join(sub);
        let out = Command::new(BIN)
            .args([
                "optimize",
                in_path.to_str().unwrap(),
                "--out-dir",
                out_dir.to_str().unwrap(),
                "--explain=json",
            ])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
        out.stdout
    };
    let a = run("a");
    let json = String::from_utf8(a.clone()).unwrap();
    assert!(
        json.contains("\"schema\":\"crustyimg.optimize.explain/v1\""),
        "json missing schema: {json}"
    );
    assert!(
        json.contains("\"candidates\":["),
        "json missing candidates: {json}"
    );
    assert!(json.contains("\"winner\":"), "json missing winner: {json}");
    assert!(
        json.contains("\"savings_percent\":"),
        "json missing savings: {json}"
    );
    assert_eq!(
        a,
        run("b"),
        "explain=json must be byte-identical across runs"
    );
}

// ── SPEC-071 fix 4: `--watch` is build-only ──────────────────────────────────

/// `--watch` is a GLOBAL clap flag, but only `build` has a rebuild loop. On every
/// other subcommand it used to parse fine and be silently ignored — the user asks
/// to watch and gets one quiet one-shot run. It is now a usage error (exit 2).
///
/// Driven on the real binary: the value here is the exit code and the message a
/// user sees, which a type-level test on `CliError` never exercises.
#[test]
fn watch_on_non_build_subcommand_is_usage_error() {
    let dir = TempDir::new().unwrap();
    let png = write_test_png(&dir, "in.png", 8, 8);
    let out = dir.path().join("out.png");

    let cases: Vec<Vec<String>> = vec![
        vec![
            "info".into(),
            png.to_string_lossy().into_owned(),
            "--watch".into(),
        ],
        vec![
            "convert".into(),
            png.to_string_lossy().into_owned(),
            "--format".into(),
            "png".into(),
            "-o".into(),
            out.to_string_lossy().into_owned(),
            "--watch".into(),
        ],
    ];

    for args in &cases {
        let output = Command::new(BIN)
            .args(args)
            .output()
            .expect("binary should run");
        assert_eq!(
            output.status.code(),
            Some(2),
            "`{}` must be a usage error (exit 2), got {:?}",
            args.join(" "),
            output.status.code()
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("--watch is only valid with `build`"),
            "the message must name the restriction, got: {stderr}"
        );
    }

    // The guard rejects, it does not run the command: `convert --watch` wrote nothing.
    assert!(
        !out.exists(),
        "a rejected --watch run must not have executed the command"
    );
}

// ── SPEC-108: classify the source image, not the resize output ────────────────

/// AC-1: the committed dithered/halftone fixture stays `graphic-logo` (and takes
/// a lossless disposition) at every `--max` — not just the sizes where the old
/// post-resize classifier happened to agree. `--max 256` was the headline defect
/// (post-resize entropy crossed into `photograph`, an 18.5× lossy AVIF); `--max
/// 128` is the trap — it returns `icon` (lossless too, but via the Icon rule
/// firing on SIZE, not because the classifier read the content correctly), so
/// the class is asserted explicitly rather than just "lossless".
#[test]
fn dithered_graphic_stays_graphic_at_every_max() {
    const FIXTURE: &[u8] = include_bytes!("fixtures/classify/dithered_graphic.png");
    let dir = tempfile::tempdir().unwrap();
    let in_path = write_bytes(&dir, "dithered_graphic.png", FIXTURE);

    for (i, max) in [4096, 512, 256, 128].into_iter().enumerate() {
        let out = Command::new(BIN)
            .args([
                "web",
                in_path.to_str().unwrap(),
                "--max",
                &max.to_string(),
                "--out-dir",
                dir.path().join(format!("out{i}")).to_str().unwrap(),
                "--json",
            ])
            .output()
            .unwrap();
        assert_eq!(
            out.status.code(),
            Some(0),
            "--max {max}: stderr: {}",
            stderr_str(&out)
        );
        let json = stdout_str(&out);
        assert!(
            json.contains("\"class\":\"graphic-logo\""),
            "--max {max}: must classify graphic-logo (the source, not the resized \
             output), got: {json}"
        );
        assert!(
            !json.contains("\"disposition\":\"lossy\""),
            "--max {max}: a graphic must never be offered a lossy candidate, \
             got: {json}"
        );
    }
}

/// AC-2: the `features` block — computed from the SOURCE image — is identical
/// across `--max` values for the same input, because it no longer describes a
/// resize-dependent derived buffer. The structural counterpart to AC-1's
/// behavioural assertion: this stays meaningful even if the class thresholds
/// are retuned later.
#[test]
fn classification_is_independent_of_max() {
    const FIXTURE: &[u8] = include_bytes!("fixtures/classify/dithered_graphic.png");
    let dir = tempfile::tempdir().unwrap();
    let in_path = write_bytes(&dir, "dithered_graphic.png", FIXTURE);

    let run_at = |max: u32, tag: &str| -> String {
        let out = Command::new(BIN)
            .args([
                "web",
                in_path.to_str().unwrap(),
                "--max",
                &max.to_string(),
                "--out-dir",
                dir.path().join(tag).to_str().unwrap(),
                "--json",
            ])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
        stdout_str(&out)
    };

    // Extract the flat `"features":{...}` object (no nested braces in this
    // schema, so the first closing brace after the opener closes it).
    let features = |json: &str| -> String {
        let start = json
            .find("\"features\":{")
            .expect("features object present");
        let rest = &json[start..];
        let end = rest.find('}').expect("features object closes") + 1;
        rest[..end].to_owned()
    };

    let small = run_at(256, "small");
    let large = run_at(4096, "large");
    assert_eq!(
        features(&small),
        features(&large),
        "the features block must not depend on --max: small={small} large={large}"
    );
}

/// AC-4 mirror guard for AC-1: a real photograph must NOT be pushed into the
/// lossless path by fixing the graphic-side defect. Checked at two very
/// different `--max` values so the placement fix isn't just moving "--max
/// decides the class" around instead of removing it.
#[test]
fn real_photo_stays_photograph_at_every_max() {
    for fixture in [
        &include_bytes!("fixtures/classify/color_photo_fuji.png")[..],
        &include_bytes!("fixtures/classify/grayscale_photo_leica.png")[..],
    ] {
        let dir = tempfile::tempdir().unwrap();
        let in_path = write_bytes(&dir, "photo.png", fixture);
        for (i, max) in [4096, 256].into_iter().enumerate() {
            let out = Command::new(BIN)
                .args([
                    "web",
                    in_path.to_str().unwrap(),
                    "--max",
                    &max.to_string(),
                    "--out-dir",
                    dir.path().join(format!("out{i}")).to_str().unwrap(),
                    "--json",
                ])
                .output()
                .unwrap();
            assert_eq!(
                out.status.code(),
                Some(0),
                "--max {max}: stderr: {}",
                stderr_str(&out)
            );
            let json = stdout_str(&out);
            assert!(
                json.contains("\"class\":\"photograph\""),
                "--max {max}: a real photo must stay photograph, got: {json}"
            );
            assert!(
                json.contains("\"disposition\":\"lossy\""),
                "--max {max}: must offer a lossy candidate, got: {json}"
            );
        }
    }
}

/// AC-3: SPEC-109's committed graphic-side boundary specimen
/// (`dither_32color.png`, entropy 3.6414, right at the edge of the calibration
/// gap) produces a lossless-or-smaller output through PLAIN `web` (the default
/// long edge, no `--max` override) — not the 18.5× lossy AVIF blow-up a resize
/// crossing the photograph floor used to produce under the pipeline-output
/// classifier.
#[test]
fn boundary_specimen_stays_lossless_or_smaller_through_default_web() {
    const FIXTURE: &[u8] = include_bytes!("fixtures/classify/dither_32color.png");
    let dir = tempfile::tempdir().unwrap();
    let in_path = write_bytes(&dir, "dither_32color.png", FIXTURE);
    let out = Command::new(BIN)
        .args([
            "web",
            in_path.to_str().unwrap(),
            "--out-dir",
            dir.path().join("out").to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
    let json = stdout_str(&out);
    assert!(
        json.contains("\"class\":\"graphic-logo\""),
        "the boundary specimen must classify graphic-logo, got: {json}"
    );
    assert!(
        !json.contains("\"larger_than_source\":true"),
        "must not ship a larger-than-source output, got: {json}"
    );
    assert!(
        !json.contains("\"disposition\":\"lossy\""),
        "must not offer a lossy candidate, got: {json}"
    );
}

/// AC-8: `--profile docs`'s "crisp-text bias: widen the lossless/graphic
/// preference" (its own doc comment) now also covers a confidently-classified
/// photograph, not just the ambiguous `MixedSafe` bucket — a docs-oriented
/// corpus would rather keep everything lossless than risk a lossy artifact on
/// content adjacent to text/line-art. Default `optimize` (no `--profile`) is
/// the contrast: the same input stays lossy.
#[test]
fn docs_profile_downgrades_a_promoted_image() {
    let dir = tempfile::tempdir().unwrap();
    let in_path = write_bytes(
        &dir,
        "photo.png",
        include_bytes!("fixtures/classify/color_photo_fuji.png"),
    );

    let run = |profile: Option<&str>, tag: &str| -> String {
        let out_dir = dir.path().join(tag);
        let mut cmd = Command::new(BIN);
        cmd.args([
            "optimize",
            in_path.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
            "--json",
        ]);
        if let Some(p) = profile {
            cmd.args(["--profile", p]);
        }
        let out = cmd.output().unwrap();
        assert_eq!(
            out.status.code(),
            Some(0),
            "{tag}: stderr: {}",
            stderr_str(&out)
        );
        stdout_str(&out)
    };

    let default_json = run(None, "default");
    assert!(
        default_json.contains("\"class\":\"photograph\""),
        "must classify photograph, got: {default_json}"
    );
    assert!(
        default_json.contains("\"disposition\":\"lossy\""),
        "default profile: a photograph must stay lossy, got: {default_json}"
    );

    let docs_json = run(Some("docs"), "docs");
    assert!(
        docs_json.contains("\"class\":\"photograph\""),
        "class is unaffected by profile, got: {docs_json}"
    );
    assert!(
        !docs_json.contains("\"disposition\":\"lossy\""),
        "--profile docs must downgrade a promoted image to lossless, got: {docs_json}"
    );
}

/// AC-7: on the lean leg (no avif, no webp-lossy), a promoted photograph
/// (`OptBucket::Lossy`) with alpha previously shortlisted only `lossless(Png)`
/// — a several-fold blow-up of a lossy-family source with no smaller candidate
/// to fall back to (`src/analysis/decide.rs:150`). Lossless WebP has no Cargo
/// feature gate and compresses photographic content well below PNG, so it must
/// now also be offered. `--max` forces a resize (`pipeline_altered`), which is
/// exactly the branch that previously had no escape but the PNG blow-up.
#[cfg(not(any(feature = "avif", feature = "webp-lossy")))]
#[test]
fn promoted_alpha_photo_gets_a_webp_fallback_on_the_lean_leg() {
    let dir = tempfile::tempdir().unwrap();
    let in_path = write_bytes(
        &dir,
        "photo_alpha.png",
        &common::detailed_rgba_png(1600, 1200),
    );
    let out = Command::new(BIN)
        .args([
            "web",
            in_path.to_str().unwrap(),
            "--max",
            "400",
            "--out-dir",
            dir.path().join("out").to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
    let json = stdout_str(&out);
    assert!(
        json.contains("\"class\":\"photograph\""),
        "fixture must classify as a photograph, got: {json}"
    );
    assert!(
        json.contains("\"has_alpha\":true"),
        "fixture must carry alpha, got: {json}"
    );
    assert!(
        json.contains("\"format\":\"webp\""),
        "the lean leg must offer a lossless WebP fallback for a promoted alpha \
         photo, not just PNG, got: {json}"
    );
}

// ── SPEC-113: `optimize` never silently grows a PINNED same-format output ─────

/// An already-compressed JPEG (256x256), generated with ImageMagick — an
/// INDEPENDENT tool, never crustyimg itself: a fixture produced by the code
/// under test cannot fail
/// ([[fixtures-from-the-code-under-test-cannot-fail]]). `sips -s formatOptions
/// 15` (the driven reproducer in the spec) embeds a small EXIF segment by
/// default, which a kept file would not carry, defeating the very
/// scenario this fixture exists to cover — so this fixture was made with
/// `magick -size 256x256 plasma:fractal -depth 8 base.png` then
/// `magick base.png -strip -quality 15 already_compressed.jpg` (`-strip` drops
/// any EXIF/ICC ImageMagick would otherwise add). 1807 bytes; re-encoding it
/// through `optimize`'s pinned path at the encoder default JPEG quality ships
/// ~6.3 KB (3.5x larger) on `HEAD` before SPEC-113's guard.
const ALREADY_COMPRESSED_JPEG: &[u8] = include_bytes!("fixtures/optimize/already_compressed.jpg");

/// AC-1. `optimize <already-compressed.jpg> -o out.jpg` must keep the source
/// bytes UNCHANGED — byte-identity, not merely "smaller than before" (the whole
/// claim is that the original was already the correct answer). FAILED on `HEAD`
/// before the fix: it wrote a re-encode 3.5x the source size.
#[test]
fn optimize_keeps_the_source_when_a_same_format_reencode_would_grow_it() {
    let dir = tempfile::tempdir().unwrap();
    let in_path = write_bytes(&dir, "already_compressed.jpg", ALREADY_COMPRESSED_JPEG);
    let out_path = dir.path().join("out.jpg");
    let out = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
    let written = std::fs::read(&out_path).unwrap();
    assert_eq!(
        written,
        ALREADY_COMPRESSED_JPEG,
        "the pinned path must keep the source bytes byte-for-byte unchanged \
         (got {} B, source is {} B)",
        written.len(),
        ALREADY_COMPRESSED_JPEG.len()
    );
}

/// AC-2. Keeping the source is not silent: stderr names what happened, and exit
/// stays 0. Asserts on the actual message content, not just "stderr non-empty"
/// ([[test-the-guard-where-the-criterion-applies]]). FAILED on `HEAD`: stderr
/// was completely empty.
#[test]
fn optimize_says_so_when_it_keeps_the_source() {
    let dir = tempfile::tempdir().unwrap();
    let in_path = write_bytes(&dir, "already_compressed.jpg", ALREADY_COMPRESSED_JPEG);
    let out_path = dir.path().join("out.jpg");
    let out = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
    let err = stderr_str(&out);
    let source_len = ALREADY_COMPRESSED_JPEG.len().to_string();
    assert!(
        err.contains("kept") && err.contains(&source_len) && err.contains("not smaller"),
        "expected a note naming that the source was kept and the re-encode was \
         not smaller (with the {source_len} B source byte count), got: {err:?}"
    );
}

/// AC-3. Cross-format is untouched: `-o out.png` from a JPEG is a deliberate
/// conversion and may legitimately grow. Pinned by asserting the output
/// actually decodes as PNG — a size-only guard (comparing PNG bytes to the
/// tiny JPEG source and "winning" by keeping the JPEG under a `.png` name)
/// would fail this by producing an undecodable-as-PNG file.
#[test]
fn optimize_cross_format_may_still_grow() {
    let dir = tempfile::tempdir().unwrap();
    let in_path = write_bytes(&dir, "already_compressed.jpg", ALREADY_COMPRESSED_JPEG);
    let out_path = dir.path().join("out.png");
    let out = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
    let written = std::fs::read(&out_path).unwrap();
    assert_eq!(
        image::guess_format(&written).ok(),
        Some(ImageFormat::Png),
        "a cross-format pin must produce a real PNG, not the raw JPEG source \
         written under a .png name"
    );
}

/// AC-4. `--profile preserve` still grows, deliberately: it is the engine-off
/// regression anchor (DEC-048) and must NOT get the never-bigger guard — pinned
/// by a test rather than left to a comment
/// ([[a-criterion-nobody-claims-is-a-criterion-nobody-checks]]), so a future
/// "make preserve consistent with the pin" change fails loudly here.
#[test]
fn optimize_profile_preserve_still_grows() {
    let dir = tempfile::tempdir().unwrap();
    let in_path = write_bytes(&dir, "already_compressed.jpg", ALREADY_COMPRESSED_JPEG);
    let out_path = dir.path().join("out.jpg");
    let out = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "--profile",
            "preserve",
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
    let written = std::fs::read(&out_path).unwrap();
    assert!(
        written.len() > ALREADY_COMPRESSED_JPEG.len(),
        "--profile preserve is the engine-off regression anchor: expected it to \
         still grow ({} B source), got {} B",
        ALREADY_COMPRESSED_JPEG.len(),
        written.len()
    );
    assert!(
        !stderr_str(&out).contains("kept the"),
        "preserve must not emit the pinned-path keep-source note: {:?}",
        stderr_str(&out)
    );
}

/// AC-5. `--format jpeg` is the other spelling of a pin (both reach `pinned` at
/// `optimize.rs:616`) and must get the SAME never-bigger guard as an `-o`
/// extension pin (AC-1) — a fix applied to only one spelling is the
/// unenumerated-cell defect this project keeps finding. FAILED on `HEAD` for
/// the same reason as AC-1.
#[test]
fn optimize_format_flag_pin_behaves_like_output_extension_pin() {
    let dir = tempfile::tempdir().unwrap();
    let in_path = write_bytes(&dir, "already_compressed.jpg", ALREADY_COMPRESSED_JPEG);
    let out = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "--format",
            "jpeg",
            "-o",
            "-",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
    assert_eq!(
        out.stdout, ALREADY_COMPRESSED_JPEG,
        "--format jpeg must reach the same never-bigger guard as an -o \
         extension pin"
    );
}

/// AC-6. The guard does not fire when it should not: an ordinary same-format
/// pin where the re-encode is genuinely smaller still writes the NEW bytes.
/// Without this the fix could be "always keep the source", which would pass
/// AC-1 and destroy the verb
/// ([[a-harness-that-exercises-nothing-reports-green]]). The source here is
/// encoded at quality 100 — well above the pinned path's encoder-default
/// re-encode quality — so the re-encode reliably wins.
#[test]
fn optimize_still_writes_the_smaller_reencode_when_it_wins() {
    let dir = tempfile::tempdir().unwrap();
    let source = common::detailed_jpeg_at_quality(256, 256, 100);
    let in_path = write_bytes(&dir, "hi_quality.jpg", &source);
    let out_path = dir.path().join("out.jpg");
    let out = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
    let written = std::fs::read(&out_path).unwrap();
    assert_ne!(
        written, source,
        "a genuinely smaller re-encode must write the NEW bytes, not the source"
    );
    assert!(
        written.len() < source.len(),
        "expected the re-encode to be smaller: {} B vs {} B source",
        written.len(),
        source.len()
    );
}

/// AC-7. The auto-decide path (no `-o`) already had the never-bigger guarantee
/// before SPEC-113 and must be byte-identical after it — this change touches
/// only the pinned branch. Uses the SAME fixture as AC-1/2/5 so the auto and
/// pinned paths are directly comparable on identical input.
#[test]
fn optimize_auto_path_is_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let in_path = write_bytes(&dir, "already_compressed.jpg", ALREADY_COMPRESSED_JPEG);
    let out_dir = dir.path().join("out");
    let out = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));
    let (_, written) = optimize_single_output(&out_dir);
    assert_eq!(
        written, ALREADY_COMPRESSED_JPEG,
        "the auto-decide path's pre-existing never-bigger guarantee must be \
         unperturbed by the pinned-path guard"
    );
}

/// The metadata carve-out on the pinned path — SPEC-113's own named trap, and
/// the one inner condition its seven tests never exercised.
///
/// A kept source ships without its metadata (GPS included), so a JPEG whose only
/// extra is EXIF is smaller afterwards and needs no re-encode.
///
/// The fixture is a `plasma:fractal` at quality 15, made with ImageMagick and then
/// given Artist/Copyright/GPS by exiftool, both independent of crustyimg.
#[test]
fn optimize_pinned_keeps_a_jpeg_without_its_exif() {
    const EXIF_COMPRESSED_JPEG: &[u8] =
        include_bytes!("fixtures/optimize/exif_already_compressed.jpg");

    let dir = tempfile::tempdir().unwrap();
    let in_path = write_bytes(&dir, "exif_compressed.jpg", EXIF_COMPRESSED_JPEG);
    let out_path = dir.path().join("out.jpg");
    let out = Command::new(BIN)
        .args([
            "optimize",
            in_path.to_str().unwrap(),
            "-o",
            out_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr_str(&out));

    let written = std::fs::read(&out_path).unwrap();
    assert!(
        written.len() < EXIF_COMPRESSED_JPEG.len(),
        "{} B source, {} B shipped",
        EXIF_COMPRESSED_JPEG.len(),
        written.len()
    );
    // The privacy property, asserted on bytes rather than inferred.
    let text = String::from_utf8_lossy(&written);
    assert!(
        !text.contains("crustyimg fixture") && !text.contains("GPS"),
        "the shipped output must carry no EXIF Artist/GPS from the source"
    );
    assert!(
        stderr_str(&out).contains("kept the source without its metadata"),
        "{:?}",
        stderr_str(&out)
    );
}

/// SPEC-130: a batch verb over a directory holding only `.webp` files processes
/// every file. Before the fix this exited 3 ("input not found") because
/// directory discovery skipped the `.webp` extension.
#[test]
fn resize_batch_over_webp_only_directory() {
    let input_dir = TempDir::new().unwrap();
    let out_dir = TempDir::new().unwrap();
    for name in ["a.webp", "b.webp"] {
        std::fs::write(input_dir.path().join(name), common::webp_lossless(8, 4)).unwrap();
    }

    let out = Command::new(BIN)
        .args(["resize"])
        .arg(input_dir.path())
        .args(["--max", "2", "--out-dir"])
        .arg(out_dir.path())
        .output()
        .unwrap();

    assert_eq!(
        out.status.code(),
        Some(0),
        "resize over a WebP-only directory must succeed; stderr: {}",
        stderr_str(&out)
    );
    let mut written: Vec<PathBuf> = std::fs::read_dir(out_dir.path())
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    written.sort();
    assert_eq!(written.len(), 2, "one output per input; got {written:?}");
    for path in &written {
        let (w, h) = image::image_dimensions(path).unwrap();
        assert!(
            w <= 2 && h <= 2,
            "{} is {w}x{h}, not bounded by --max 2",
            path.display()
        );
    }
}
