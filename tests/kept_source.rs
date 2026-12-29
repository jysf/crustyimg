//! A source file that `optimize` keeps ships its image data and nothing else.
mod common;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ExtendedColorType, GrayAlphaImage, ImageEncoder, LumaA, RgbaImage};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_crustyimg");
type Fx = (&'static str, &'static [u8]);

#[cfg(feature = "avif")]
const APPLE_AVIF: Fx = (
    "apple.avif",
    include_bytes!("fixtures/kept_source/apple.avif"),
);
const APP5_JPG: Fx = ("app5.jpg", include_bytes!("fixtures/kept_source/app5.jpg"));
#[cfg(feature = "avif")]
const CLEAN_AVIF: Fx = (
    "clean.avif",
    include_bytes!("fixtures/kept_source/clean.avif"),
);
const CLEAN_BMP: Fx = (
    "clean.bmp",
    include_bytes!("fixtures/kept_source/clean.bmp"),
);
const CLEAN_GIF: Fx = (
    "clean.gif",
    include_bytes!("fixtures/kept_source/clean.gif"),
);
const CLEAN_JPG: Fx = (
    "clean.jpg",
    include_bytes!("fixtures/kept_source/clean.jpg"),
);
const CLEAN_PNG: Fx = (
    "clean.png",
    include_bytes!("fixtures/kept_source/clean.png"),
);
const CLEAN_TIFF: Fx = (
    "clean.tiff",
    include_bytes!("fixtures/kept_source/clean.tiff"),
);
const CLEAN_WEBP: Fx = (
    "clean.webp",
    include_bytes!("fixtures/kept_source/clean.webp"),
);
#[cfg(feature = "avif")]
const EXIF_AVIF: Fx = (
    "exif.avif",
    include_bytes!("fixtures/kept_source/exif.avif"),
);
const EXIF_JPG: Fx = ("exif.jpg", include_bytes!("fixtures/kept_source/exif.jpg"));
const EXIF_TIFF: Fx = (
    "exif.tiff",
    include_bytes!("fixtures/kept_source/exif.tiff"),
);
const EXIF_WEBP: Fx = (
    "exif.webp",
    include_bytes!("fixtures/kept_source/exif.webp"),
);
const IPTC_JPG: Fx = ("iptc.jpg", include_bytes!("fixtures/kept_source/iptc.jpg"));
const PRIVATE_PNG: Fx = (
    "private.png",
    include_bytes!("fixtures/kept_source/private.png"),
);
const TAIL_BMP: Fx = ("tail.bmp", include_bytes!("fixtures/kept_source/tail.bmp"));
const TRUNCATED_JPG: Fx = (
    "truncated.jpg",
    include_bytes!("fixtures/kept_source/truncated.jpg"),
);
const XMP_GIF: Fx = ("xmp.gif", include_bytes!("fixtures/kept_source/xmp.gif"));
const XMP_JPG: Fx = ("xmp.jpg", include_bytes!("fixtures/kept_source/xmp.jpg"));
const XMP_PNG: Fx = ("xmp.png", include_bytes!("fixtures/kept_source/xmp.png"));
const XMP_WEBP: Fx = ("xmp.webp", include_bytes!("fixtures/kept_source/xmp.webp"));
const ZERO_AREA_GIF: Fx = (
    "zero_area.gif",
    include_bytes!("fixtures/kept_source/zero_area.gif"),
);

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(BIN)
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}
fn has(bytes: &[u8], needle: &[u8]) -> bool {
    bytes.windows(needle.len()).any(|w| w == needle)
}
fn err(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}
/// Run in both modes; returns (mode, stderr, extension, bytes).
fn optimize(f: (&str, &[u8])) -> Vec<(&'static str, String, String, Vec<u8>)> {
    let d = TempDir::new().unwrap();
    std::fs::write(d.path().join(f.0), f.1).unwrap();
    let pinned = format!("p/{}", f.0);
    std::fs::create_dir(d.path().join("p")).unwrap();
    let mut got = Vec::new();
    for (mode, dir, args) in [
        ("pinned", "p", ["optimize", f.0, "-o", &pinned]),
        ("auto", "a", ["optimize", f.0, "--out-dir", "a"]),
    ] {
        let o = run(d.path(), &args);
        assert_eq!(o.status.code(), Some(0), "{} {mode}: {}", f.0, err(&o));
        let out = only_file(&d.path().join(dir));
        got.push((
            mode,
            err(&o),
            out.extension().unwrap().to_string_lossy().into_owned(),
            std::fs::read(out).unwrap(),
        ));
    }
    got
}
fn comes_out_as(dirty: Fx, clean: Fx, needle: &[u8]) {
    assert!(
        has(dirty.1, needle),
        "{}: the fixture must hold the metadata",
        dirty.0
    );
    for (mode, _, _, out) in optimize(dirty) {
        assert!(
            !has(&out, needle),
            "{} {mode}: output still contains {:?}",
            dirty.0,
            String::from_utf8_lossy(needle)
        );
        assert_eq!(
            out.len(),
            clean.1.len(),
            "{} {mode}: not the clean image data",
            dirty.0
        );
        assert!(
            out == clean.1,
            "{} {mode}: not the clean image data",
            dirty.0
        );
    }
}
/// The single file in `dir`.
fn only_file(dir: &Path) -> PathBuf {
    let files: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    assert_eq!(files.len(), 1, "expected one output, got {files:?}");
    files.into_iter().next().unwrap()
}
fn kept(f: Fx) {
    for (mode, _, _, out) in optimize(f) {
        assert!(
            out == f.1,
            "{} {mode}: clean source not kept: {} -> {} B",
            f.0,
            f.1.len(),
            out.len()
        );
    }
}
#[test]
fn kept_jpeg_drops_xmp() {
    comes_out_as(XMP_JPG, CLEAN_JPG, b"GPSLatitude");
}
#[test]
fn kept_jpeg_drops_iptc() {
    comes_out_as(IPTC_JPG, CLEAN_JPG, b"Paris");
}
#[test]
fn kept_jpeg_drops_exif() {
    comes_out_as(EXIF_JPG, CLEAN_JPG, b"Exif\0");
}
#[test]
fn kept_jpeg_drops_an_unknown_segment() {
    comes_out_as(APP5_JPG, CLEAN_JPG, b"UNKNOWNVENDOR");
}
#[test]
fn kept_png_drops_xmp() {
    comes_out_as(XMP_PNG, CLEAN_PNG, b"GPSLatitude");
}
#[test]
fn kept_png_drops_a_private_chunk() {
    comes_out_as(PRIVATE_PNG, CLEAN_PNG, b"Paris");
}
#[test]
fn kept_gif_drops_xmp() {
    comes_out_as(XMP_GIF, CLEAN_GIF, b"GPSLatitude");
}
fn webp_ends_with_the_image(f: Fx, needle: &[u8]) {
    let (_, clean) = CLEAN_WEBP;
    assert!(
        has(f.1, needle),
        "{}: the fixture must hold the metadata",
        f.0
    );
    for (mode, _, ext, out) in optimize(f) {
        assert!(
            !has(&out, needle),
            "{} {mode}: output still contains {:?}",
            f.0,
            String::from_utf8_lossy(needle)
        );
        assert_eq!(ext, "webp");
        assert_eq!(out.len(), clean.len() + 18, "{} {mode}", f.0);
        assert!(
            out.ends_with(&clean[12..]) && out[20] == 0,
            "{} {mode}",
            f.0
        );
    }
}
#[test]
fn kept_webp_drops_xmp() {
    webp_ends_with_the_image(XMP_WEBP, b"GPSLatitude");
}
#[test]
fn kept_webp_drops_exif() {
    webp_ends_with_the_image(EXIF_WEBP, b"EXIF");
}
#[test]
fn a_clean_jpeg_is_kept_byte_for_byte() {
    kept(CLEAN_JPG);
}
#[test]
fn a_clean_png_is_kept_byte_for_byte() {
    kept(CLEAN_PNG);
}
#[test]
fn a_clean_webp_is_kept_byte_for_byte() {
    kept(CLEAN_WEBP);
}
#[test]
fn a_clean_gif_is_kept_byte_for_byte() {
    kept(CLEAN_GIF);
}
#[test]
fn a_clean_bmp_is_kept_byte_for_byte() {
    kept(CLEAN_BMP);
}
#[test]
fn a_clean_tiff_is_kept_byte_for_byte() {
    kept(CLEAN_TIFF);
}
#[cfg(feature = "avif")]
#[test]
fn a_clean_avif_is_kept_byte_for_byte() {
    kept(CLEAN_AVIF);
}
/// Apple's encoder adds a box that says the image data is in this file.
#[cfg(feature = "avif")]
#[test]
fn a_clean_avif_from_apples_encoder_is_kept_byte_for_byte() {
    kept(APPLE_AVIF);
}
#[test]
fn a_jpeg_cut_off_in_its_scan_is_kept_byte_for_byte() {
    kept(TRUNCATED_JPG);
}
fn reencoded(f: Fx, needle: &[u8], a: &str) {
    assert!(
        has(f.1, needle),
        "{}: the fixture must hold the metadata",
        f.0
    );
    for (mode, stderr, _, out) in optimize(f) {
        assert!(
            !has(&out, needle),
            "{} {mode}: output still contains {:?}",
            f.0,
            String::from_utf8_lossy(needle)
        );
        assert!(
            out.len() > f.1.len(),
            "{} {mode}: the case needs a larger re-encode",
            f.0
        );
        let want = format!(
            "larger than the source: its metadata can't be removed from {a} without re-encoding"
        );
        assert_eq!(
            stderr.matches(&want).count(),
            1,
            "{} {mode}: no size note in {stderr:?}",
            f.0
        );
        assert!(!stderr.contains("could not ship unchanged"), "{stderr}");
    }
}
#[cfg(feature = "avif")]
#[test]
fn an_avif_with_exif_is_reencoded_and_says_so() {
    reencoded(EXIF_AVIF, b"Exif", "an AVIF");
}
#[test]
fn a_tiff_with_gps_is_reencoded_and_says_so() {
    reencoded(EXIF_TIFF, b"\x25\x88", "a TIFF");
}
#[test]
fn a_bmp_with_trailing_text_is_reencoded_and_says_so() {
    reencoded(TAIL_BMP, b"Paris", "a BMP");
}
#[test]
fn a_zero_area_gif_drops_its_comment() {
    assert!(has(ZERO_AREA_GIF.1, b"Paris"));
    for (mode, _, _, out) in optimize(ZERO_AREA_GIF) {
        assert!(
            !has(&out, b"Paris"),
            "zero_area.gif {mode}: output still contains \"Paris\""
        );
    }
}
/// The pixels of an output file. This build's `image` crate can't read AVIF, so
/// that one is converted first.
fn pixels_of(file: &Path) -> RgbaImage {
    if let Ok(image) = image::load_from_memory(&std::fs::read(file).unwrap()) {
        return image.into_rgba8();
    }
    let d = TempDir::new().unwrap();
    std::fs::copy(file, d.path().join("in.avif")).unwrap();
    let o = run(
        d.path(),
        &["convert", "in.avif", "--format", "png", "-o", "out.png"],
    );
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    image::open(d.path().join("out.png")).unwrap().into_rgba8()
}
/// The mean difference between two pictures of one size, per channel.
fn distance(a: &RgbaImage, b: &RgbaImage) -> f64 {
    assert_eq!(a.dimensions(), b.dimensions());
    let sum: u64 = a
        .as_raw()
        .iter()
        .zip(b.as_raw())
        .map(|(&x, &y)| u64::from(x.abs_diff(y)))
        .sum();
    sum as f64 / a.as_raw().len() as f64
}
/// Run `[step, optimize]` on a clean JPEG and PNG and hand `check` the source's
/// pixels and the output's.
fn step_is_applied(step: &str, check: impl Fn(&str, &RgbaImage, &RgbaImage)) {
    let d = TempDir::new().unwrap();
    std::fs::write(
        d.path().join("r.toml"),
        format!("version = \"1\"\n[[step]]\n{step}\n[[step]]\nop = \"optimize\"\n"),
    )
    .unwrap();
    std::fs::write(
        d.path().join("logo.png"),
        common::solid_png(40, 30, [255, 0, 0]),
    )
    .unwrap();
    for f in [CLEAN_JPG, CLEAN_PNG] {
        std::fs::write(d.path().join(f.0), f.1).unwrap();
        let out_dir = format!("o-{}", f.0);
        let o = run(
            d.path(),
            &["apply", "--recipe", "r.toml", f.0, "--out-dir", &out_dir],
        );
        assert_eq!(o.status.code(), Some(0), "{}", err(&o));
        let out = only_file(&d.path().join(&out_dir));
        assert!(
            std::fs::read(&out).unwrap() != f.1,
            "{}: output is the source, the step was lost",
            f.0
        );
        let source = image::load_from_memory(f.1).unwrap().into_rgba8();
        check(f.0, &source, &pixels_of(&out));
    }
}
/// The output must look like `expected` more than like the source.
fn assert_shows_the_step(name: &str, source: &RgbaImage, out: &RgbaImage, expected: &RgbaImage) {
    let (to_expected, to_source) = (distance(out, expected), distance(out, source));
    assert!(
        to_expected < to_source,
        "{name}: the step is not visible: {to_expected:.1} from the expected picture, \
         {to_source:.1} from the source"
    );
}
#[test]
fn a_watermark_before_optimize_is_applied() {
    step_is_applied(
        "op = \"watermark\"\nimage = \"logo.png\"\ngravity = \"center\"\nscale = 0.3",
        |name, source, out| {
            assert_eq!(out.dimensions(), source.dimensions());
            // The middle of the mark, well inside its edges.
            for y in 52..68 {
                for x in 70..90 {
                    let [r, g, b, _] = out.get_pixel(x, y).0;
                    assert!(
                        r > 200 && g < 60 && b < 60,
                        "{name}: the mark is not red at {x},{y}: {r} {g} {b}"
                    );
                }
            }
        },
    );
}
#[test]
fn a_flip_before_optimize_is_applied() {
    step_is_applied(
        "op = \"flip\"\naxis = \"horizontal\"",
        |name, source, out| {
            let expected = image::imageops::flip_horizontal(source);
            assert_shows_the_step(name, source, out, &expected);
        },
    );
}
#[test]
fn an_invert_before_optimize_is_applied() {
    step_is_applied("op = \"invert\"", |name, source, out| {
        let mut expected = source.clone();
        image::imageops::invert(&mut expected);
        assert_shows_the_step(name, source, out, &expected);
    });
}

/// A source that can't ship because a step changed it says so when the output is
/// larger.
#[test]
fn a_larger_output_after_a_step_names_the_step() {
    let d = TempDir::new().unwrap();
    let (name, bytes) = CLEAN_JPG;
    std::fs::write(d.path().join(name), bytes).unwrap();
    let o = run(
        d.path(),
        &[
            "optimize",
            name,
            "--max",
            "159",
            "--out-dir",
            "o",
            "--explain",
        ],
    );
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    let out = std::fs::read(only_file(&d.path().join("o"))).unwrap();
    assert!(out.len() > bytes.len(), "the output must be larger");
    let named = err(&o).matches("(a step changed the picture)").count();
    assert_eq!(named, 2, "the reason and the note: {}", err(&o));
}

/// A re-encode that is smaller than the file, but larger than the image inside it,
/// must not win: the image data alone ships.
#[test]
fn a_large_comment_does_not_make_a_reencode_win() {
    let (_, clean) = CLEAN_JPG;
    let body = vec![b'P'; 20_000];
    let length = u16::try_from(body.len() + 2).unwrap().to_be_bytes();
    let dirty = [&clean[..2], b"\xFF\xFE", &length, &body, &clean[2..]].concat();
    for (mode, stderr, _, out) in optimize(("comment.jpg", &dirty)) {
        assert!(out == clean, "{mode}: {} B shipped", out.len());
        assert!(stderr.contains("without its metadata"), "{mode}: {stderr}");
    }
}

#[cfg(feature = "avif")]
#[test]
fn quiet_silences_the_size_note() {
    let (name, bytes) = EXIF_AVIF;
    for args in [
        ["-Q", "optimize", name, "-o", "o/out.avif"],
        ["-Q", "optimize", name, "--out-dir", "o"],
    ] {
        let d = TempDir::new().unwrap();
        std::fs::write(d.path().join(name), bytes).unwrap();
        std::fs::create_dir(d.path().join("o")).unwrap();
        let o = run(d.path(), &args);
        assert_eq!(o.status.code(), Some(0), "{}", err(&o));
        let out = std::fs::read(only_file(&d.path().join("o"))).unwrap();
        assert!(!has(&out, b"Exif"), "{args:?}: the metadata is still there");
        assert_eq!(err(&o), "", "{args:?}");
    }
}

#[test]
fn json_says_why_the_source_was_not_kept() {
    let report = |f: Fx| {
        let d = TempDir::new().unwrap();
        std::fs::write(d.path().join(f.0), f.1).unwrap();
        let o = run(d.path(), &["optimize", f.0, "--out-dir", "o", "--json"]);
        assert_eq!(o.status.code(), Some(0), "{}", err(&o));
        String::from_utf8(o.stdout).unwrap()
    };
    #[cfg(feature = "avif")]
    {
        let json = report(EXIF_AVIF);
        assert!(
            json.contains(
                "\"larger_than_source\":true,\"source_not_kept\":\"metadata-not-removable\""
            ),
            "{json}"
        );
    }
    for f in [CLEAN_JPG, EXIF_JPG] {
        let json = report(f);
        assert!(!json.contains("source_not_kept"), "{}: {json}", f.0);
        assert!(json.contains("\"winner\":null"), "{}: {json}", f.0);
    }
}

/// Run `args` on each of two tagged sources and check the one output holds the
/// clean file's bytes.
fn surface_ships_clean(args: impl Fn(&str) -> Vec<String>) {
    for (dirty, clean, needle) in [
        (IPTC_JPG, CLEAN_JPG, b"Paris".as_slice()),
        (XMP_PNG, CLEAN_PNG, b"GPSLatitude".as_slice()),
    ] {
        assert!(has(dirty.1, needle), "{}: the fixture", dirty.0);
        let d = TempDir::new().unwrap();
        std::fs::write(d.path().join(dirty.0), dirty.1).unwrap();
        std::fs::write(
            d.path().join("r.toml"),
            "version = \"1\"\n[[step]]\nop = \"optimize\"\n",
        )
        .unwrap();
        let args = args(dirty.0);
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let o = run(d.path(), &args);
        assert_eq!(o.status.code(), Some(0), "{}", err(&o));
        let out = std::fs::read(only_file(&d.path().join("o"))).unwrap();
        assert!(!has(&out, needle), "{}: the metadata shipped", dirty.0);
        assert!(out == clean.1, "{}: not the clean image data", dirty.0);
    }
}

#[test]
fn web_ships_a_kept_source_without_its_metadata() {
    surface_ships_clean(|name| ["web", name, "--out-dir", "o"].map(String::from).to_vec());
}

#[test]
fn apply_ships_a_kept_source_without_its_metadata() {
    surface_ships_clean(|name| {
        ["apply", "--recipe", "r.toml", name, "--out-dir", "o"]
            .map(String::from)
            .to_vec()
    });
}

#[test]
fn build_ships_a_kept_source_without_its_metadata_and_again_from_its_cache() {
    for (dirty, clean, needle) in [
        (IPTC_JPG, CLEAN_JPG, b"Paris".as_slice()),
        (XMP_PNG, CLEAN_PNG, b"GPSLatitude".as_slice()),
    ] {
        assert!(has(dirty.1, needle), "{}: the fixture", dirty.0);
        let d = TempDir::new().unwrap();
        std::fs::write(d.path().join(dirty.0), dirty.1).unwrap();
        std::fs::write(
            d.path().join("r.toml"),
            "version = \"1\"\n[[step]]\nop = \"optimize\"\n",
        )
        .unwrap();
        std::fs::write(
            d.path().join("crustyimg.build.toml"),
            format!(
                "version = 1\n[[target]]\nsource = \"{}\"\nrecipe = \"r.toml\"\nout = \"o\"\n",
                dirty.0
            ),
        )
        .unwrap();
        for cached in [false, true] {
            if cached {
                std::fs::remove_dir_all(d.path().join("o")).unwrap();
            }
            let o = run(d.path(), &["build"]);
            assert_eq!(o.status.code(), Some(0), "{}", err(&o));
            if cached {
                let report = format!("{}{}", String::from_utf8_lossy(&o.stdout), err(&o));
                assert!(report.contains("1 cached"), "{report}");
            }
            let out = std::fs::read(only_file(&d.path().join("o"))).unwrap();
            assert!(!has(&out, needle), "{}: the metadata shipped", dirty.0);
            assert!(out == clean.1, "{}: not the clean image data", dirty.0);
        }
    }
}

#[test]
fn a_jpeg_with_an_orientation_to_bake_is_still_reencoded() {
    let tagged = common::wrap_with_orientation_app1(CLEAN_JPG.1, 6);
    for (mode, stderr, _, out) in optimize(("turned.jpg", &tagged)) {
        let size = image::load_from_memory(&out).map(|i| (i.width(), i.height()));
        // The auto path may pick a format this build cannot read back.
        if let Ok(size) = size {
            assert_eq!(size, (120, 160), "{mode}");
        } else {
            let d = TempDir::new().unwrap();
            std::fs::write(d.path().join("out.avif"), &out).unwrap();
            let o = run(d.path(), &["info", "out.avif", "--json"]);
            let json = String::from_utf8_lossy(&o.stdout);
            assert!(
                json.contains("\"width\":120") && json.contains("\"height\":160"),
                "{mode}: {json}"
            );
        }
        // Neither of the two "the source was kept" lines.
        assert!(
            !stderr.contains("kept the") && !stderr.contains("already optimal"),
            "{mode}: {stderr}"
        );
    }
}

/// An SVG is never kept, and the reason is not that it can't be checked.
#[cfg(feature = "svg")]
#[test]
fn a_small_svg_is_not_reported_as_uncheckable() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="150"><circle cx="100" cy="75" r="60" fill="#c33"/></svg>"##;
    let d = TempDir::new().unwrap();
    std::fs::write(d.path().join("dot.svg"), svg).unwrap();
    for (dir, args) in [
        ("p", ["optimize", "dot.svg", "-o", "p/dot.png"]),
        ("a", ["optimize", "dot.svg", "--out-dir", "a"]),
    ] {
        std::fs::create_dir_all(d.path().join(dir)).unwrap();
        let o = run(d.path(), &args);
        assert_eq!(o.status.code(), Some(0), "{}", err(&o));
        let out = std::fs::read(only_file(&d.path().join(dir))).unwrap();
        assert!(
            out.len() > svg.len(),
            "{dir}: the case needs a larger output"
        );
        assert!(
            !err(&o).contains("can't be checked for metadata"),
            "{dir}: {}",
            err(&o)
        );
    }
    let o = run(
        d.path(),
        &["optimize", "dot.svg", "--out-dir", "j", "--json"],
    );
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    let json = String::from_utf8_lossy(&o.stdout);
    assert!(json.contains("\"larger_than_source\":true"), "{json}");
    assert!(!json.contains("source_not_kept"), "{json}");
}

/// Two Adobe colour segments could disagree, so the file is re-encoded and the
/// note gives that as the cause.
#[test]
fn a_jpeg_that_cannot_be_checked_is_reencoded_and_says_so() {
    let adobe = b"\xFF\xEE\0\x0eAdobe\0\x64\0\0\0\0\x01";
    let dirty = [&CLEAN_JPG.1[..2], adobe, adobe, &CLEAN_JPG.1[2..]].concat();
    let want = "the source can't be checked for metadata, so it was re-encoded";
    for (mode, stderr, _, out) in optimize(("two.jpg", &dirty)) {
        assert!(
            out.len() > dirty.len(),
            "{mode}: the case needs a larger output"
        );
        assert_eq!(stderr.matches(want).count(), 1, "{mode}: {stderr:?}");
    }
    let d = TempDir::new().unwrap();
    std::fs::write(d.path().join("two.jpg"), &dirty).unwrap();
    let o = run(
        d.path(),
        &["optimize", "two.jpg", "--out-dir", "o", "--json"],
    );
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    let json = String::from_utf8_lossy(&o.stdout);
    assert!(
        json.contains("\"source_not_kept\":\"container-not-checkable\""),
        "{json}"
    );
}

/// A step that changes only the alpha channel changes the picture, so the source
/// can't ship in its place.
#[test]
fn a_change_to_transparency_alone_is_not_lost() {
    // Black everywhere. The shape is only in the alpha channel: a lopsided mark,
    // repeated, which a PNG stores far more tightly than the other candidates.
    let alpha = |x: u32, y: u32| {
        let (x, y) = (x % 16, y % 16);
        if x < 4 && y < 12 || x < 10 && y < 3 {
            255
        } else {
            0
        }
    };
    let source = GrayAlphaImage::from_fn(160, 120, |x, y| LumaA([0, alpha(x, y)]));
    let mut png = Vec::new();
    PngEncoder::new_with_quality(&mut png, CompressionType::Best, FilterType::Adaptive)
        .write_image(source.as_raw(), 160, 120, ExtendedColorType::La8)
        .unwrap();

    let d = TempDir::new().unwrap();
    std::fs::write(d.path().join("shape.png"), &png).unwrap();
    let recipe = |steps: &str| format!("version = \"1\"\n{steps}[[step]]\nop = \"optimize\"\n");
    std::fs::write(d.path().join("keep.toml"), recipe("")).unwrap();
    std::fs::write(
        d.path().join("flip.toml"),
        recipe("[[step]]\nop = \"flip\"\naxis = \"horizontal\"\n"),
    )
    .unwrap();
    let apply = |recipe: &str, dir: &str| {
        let o = run(
            d.path(),
            &["apply", "--recipe", recipe, "shape.png", "--out-dir", dir],
        );
        assert_eq!(o.status.code(), Some(0), "{}", err(&o));
        only_file(&d.path().join(dir))
    };
    // With no step the source is kept: no re-encode beats it. So after the flip,
    // only comparing the alpha channel stops it shipping again.
    let kept = std::fs::read(apply("keep.toml", "kept")).unwrap();
    assert!(kept == png, "the source must be too tight to beat");

    let out = pixels_of(&apply("flip.toml", "flipped"));
    assert_eq!(out.dimensions(), (160, 120));
    for (x, y, pixel) in out.enumerate_pixels() {
        assert_eq!(pixel.0[3], alpha(159 - x, y), "alpha at {x},{y}");
    }
}
