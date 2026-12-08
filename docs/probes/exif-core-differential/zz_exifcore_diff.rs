//! Scratch differential: legacy (img-parts + in-house tiff) vs exif-core.
//! Not for merge. Run: CORPUS=dir1:dir2 cargo test --release --test zz_exifcore_diff -- --nocapture

use crustyimg::metadata::{clean_gps, clean_gps_legacy, ec_sanitize, strip_all, strip_all_legacy};

fn jpeg_segments(b: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 2;
    while i + 4 <= b.len() && b[i] == 0xFF {
        let m = b[i + 1];
        if m == 0xDA {
            out.push("SOS".into());
            break;
        }
        let len = u16::from_be_bytes([b[i + 2], b[i + 3]]) as usize;
        let end = (i + 2 + len).min(b.len());
        let p = &b[(i + 4).min(end)..end];
        let sig: String = p
            .iter()
            .take(6)
            .map(|c| if c.is_ascii_graphic() { *c as char } else { '.' })
            .collect();
        out.push(format!("{m:02X}:{len}:{sig}"));
        i += 2 + len;
    }
    // trailer after last FFD9
    if let Some(pos) = b.windows(2).rposition(|w| w == [0xFF, 0xD9]) {
        let t = b.len() - pos - 2;
        if t > 0 {
            out.push(format!("TRAILER:{t}"));
        }
    }
    out
}

fn png_chunks(b: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 8;
    while i + 8 <= b.len() {
        let len = u32::from_be_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) as usize;
        let ty = String::from_utf8_lossy(&b[i + 4..i + 8]).to_string();
        out.push(format!("{ty}:{len}"));
        i += 12 + len;
        if ty == "IEND" {
            if i < b.len() {
                out.push(format!("TRAILER:{}", b.len() - i));
            }
            break;
        }
    }
    out
}

fn layout(b: &[u8]) -> Vec<String> {
    if b.starts_with(&[0xFF, 0xD8]) {
        jpeg_segments(b)
    } else if b.starts_with(b"\x89PNG") {
        png_chunks(b)
    } else {
        vec![format!("len:{}", b.len())]
    }
}

fn pixels_equal(a: &[u8], b: &[u8]) -> &'static str {
    match (image::load_from_memory(a), image::load_from_memory(b)) {
        (Ok(x), Ok(y)) => {
            if x.as_bytes() == y.as_bytes() {
                "px=same"
            } else {
                "px=DIFF"
            }
        }
        _ => "px=nodecode",
    }
}

fn show<E: std::fmt::Display>(r: &Result<Vec<u8>, E>) -> String {
    match r {
        Ok(v) => format!("ok({})", v.len()),
        Err(e) => format!("ERR({e})"),
    }
}

#[test]
fn differential() {
    let Ok(dirs) = std::env::var("CORPUS") else {
        return;
    };
    let mut files = Vec::new();
    for d in dirs.split(':') {
        let mut stack = vec![std::path::PathBuf::from(d)];
        while let Some(p) = stack.pop() {
            if p.is_dir() {
                for e in std::fs::read_dir(&p).into_iter().flatten().flatten() {
                    stack.push(e.path());
                }
            } else if p.is_file() {
                files.push(p);
            }
        }
    }
    files.sort();
    for f in files {
        let Ok(input) = std::fs::read(&f) else { continue };
        let name = f.file_name().unwrap().to_string_lossy().to_string();
        let in_lay = layout(&input);
        for (op, gps) in [("strip", false), ("gps", true)] {
            let old = if gps { clean_gps_legacy(&input).map_err(|e| e.to_string()) } else { strip_all_legacy(&input).map_err(|e| e.to_string()) };
            let new = if gps { clean_gps(&input).map_err(|e| e.to_string()) } else { strip_all(&input).map_err(|e| e.to_string()) };
            let ungated = ec_sanitize(&input, gps);
            if let Ok(outdir) = std::env::var("OUT") {
                if let (Ok(a), Ok(b)) = (&old, &new) {
                    std::fs::write(format!("{outdir}/{name}.{op}.old"), a).unwrap();
                    std::fs::write(format!("{outdir}/{name}.{op}.new"), b).unwrap();
                }
            }
            let verdict = match (&old, &new) {
                (Ok(a), Ok(b)) if a == b => "IDENTICAL".to_string(),
                (Ok(a), Ok(b)) => {
                    let la = layout(a);
                    let lb = layout(b);
                    let only_old: Vec<_> = la.iter().filter(|x| !lb.contains(x)).cloned().collect();
                    let only_new: Vec<_> = lb.iter().filter(|x| !la.contains(x)).cloned().collect();
                    format!(
                        "DIFF old_only={only_old:?} new_only={only_new:?} old/new {}",
                        pixels_equal(a, b)
                    )
                }
                _ => "OUTCOME".to_string(),
            };
            println!(
                "ROW\t{name}\t{op}\tin={}\told={}\tnew={}\tungated={}\t{verdict}",
                input.len(),
                show(&old),
                show(&new),
                show(&ungated),
            );
        }
        println!("LAYOUT\t{name}\t{in_lay:?}");
    }
}
