//! The `--keep-gps` refusal points at a help page, and that page gives the workaround.
//! This proves the workaround does what it says, instead of only wording it.
//!
//! Both commands are parsed out of the text the binary prints (never retyped), so a
//! reworded message that no longer leads to a runnable command fails here.

mod common;

use std::path::Path;
use std::process::{Command, Output};

use img_parts::jpeg::Jpeg;
use img_parts::{Bytes, ImageEXIF};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_crustyimg");

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(BIN)
        .current_dir(dir)
        .args(args)
        .output()
        .expect("spawn crustyimg")
}

/// The first `crustyimg ...` command in backticks in `text`, as argv after the
/// program name, with `<in>`/`<out>` replaced by the given paths. Line wrapping is
/// folded away first.
fn quoted_command(text: &str, from: &str, to: &str) -> Vec<String> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let start = text
        .find("`crustyimg ")
        .unwrap_or_else(|| panic!("no quoted command in: {text}"))
        + 1;
    let end = start + text[start..].find('`').expect("closing backtick");
    text[start..end]
        .split_whitespace()
        .skip(1) // the program name
        .map(|t| match t {
            "<in>" => from.to_owned(),
            "<out>" => to.to_owned(),
            other => other.to_owned(),
        })
        .collect()
}

/// Whether the JPEG's EXIF has a GPS `GPSLatitudeRef` field equal to "N".
fn has_gps_lat_ref_n(bytes: &[u8]) -> bool {
    let Some(tiff) = Jpeg::from_bytes(Bytes::from(bytes.to_vec()))
        .ok()
        .and_then(|j| j.exif())
    else {
        return false;
    };
    let Ok(parsed) = exif::Reader::new().read_raw(tiff.to_vec()) else {
        return false;
    };
    let found = parsed
        .fields()
        .any(|f| f.tag == exif::Tag::GPSLatitudeRef && f.display_value().to_string().contains('N'));
    found
}

fn refusal_text(dir: &Path) -> String {
    let out = run(dir, &["resize", "a.jpg", "--max", "8", "--keep-gps"]);
    assert_eq!(out.status.code(), Some(2), "--keep-gps must be refused");
    String::from_utf8(out.stderr).unwrap()
}

/// Run the help command the refusal quotes, and return what it prints.
fn help_the_refusal_points_at(dir: &Path) -> String {
    let args = quoted_command(&refusal_text(dir), "", "");
    assert_eq!(args.last().map(String::as_str), Some("--help"), "{args:?}");
    let argv: Vec<&str> = args.iter().map(String::as_str).collect();
    let out = run(dir, &argv);
    assert_eq!(out.status.code(), Some(0), "{argv:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn keep_gps_workaround_restores_gps_on_jpeg() {
    let dir = TempDir::new().unwrap();
    let d = dir.path();
    std::fs::write(d.join("a.jpg"), common::jpeg_with_gps(32, 32)).unwrap();
    let help = help_the_refusal_points_at(d);
    let flat = help.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(flat.contains("orientation"), "{help}");
    assert!(flat.contains("XMP and IPTC are not copied"), "{help}");

    // Pixel lane drops the GPS (the premise of the message).
    let out = run(
        d,
        &["resize", "a.jpg", "--max", "16", "-o", "out.jpg", "-y"],
    );
    assert!(out.status.success(), "resize: {out:?}");
    assert!(!has_gps_lat_ref_n(
        &std::fs::read(d.join("out.jpg")).unwrap()
    ));

    // The command quoted in the help puts it back.
    let args = quoted_command(&help, "a.jpg", "out.jpg");
    let argv: Vec<&str> = args.iter().map(String::as_str).collect();
    let out = run(d, &argv);
    assert_eq!(out.status.code(), Some(0), "workaround {argv:?}: {out:?}");
    assert!(has_gps_lat_ref_n(
        &std::fs::read(d.join("out.jpg")).unwrap()
    ));
}

/// If this starts failing, `meta copy` gained PNG: the "onto a JPEG" in the refusal
/// message, its help and the docs is now stale and must be reworded.
#[test]
fn keep_gps_workaround_on_png_is_exit_4() {
    let dir = TempDir::new().unwrap();
    let d = dir.path();
    std::fs::write(d.join("in.png"), common::solid_png(16, 16, [9, 9, 9])).unwrap();
    std::fs::write(d.join("out.png"), common::solid_png(16, 16, [9, 9, 9])).unwrap();
    std::fs::write(d.join("a.jpg"), common::jpeg_with_gps(32, 32)).unwrap();
    let args = quoted_command(&help_the_refusal_points_at(d), "in.png", "out.png");
    let argv: Vec<&str> = args.iter().map(String::as_str).collect();
    let out = run(d, &argv);
    assert_eq!(out.status.code(), Some(4), "PNG meta copy: {out:?}");
}
