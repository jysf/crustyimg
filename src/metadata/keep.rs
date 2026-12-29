//! Decides whether a source file may ship in place of a re-encode, and with what bytes.
//!
//! A kept source must hold the image data and nothing else. JPEG, PNG, WebP and GIF
//! are rebuilt from an allow-list of the parts a decoder needs. BMP, TIFF and AVIF
//! hold absolute offsets, so they are only checked: clean files are kept as they are.
//!
//! An allow-list, not a deny-list: a block this module has never heard of is dropped
//! or refused, never kept. So is a second copy of a part that may appear only once.
//! Of the allowed parts a file does not use, these are refused: a still picture
//! beside animation frames, animation parts without the animation flag or control
//! chunk, and a WebP alpha plane with no lossy picture after it.
//! The input is untrusted, so every read is bounds-checked and a file that does not
//! parse to its end is never kept.
//!
//! Nothing here decodes pixels.
//!
//! The limit: It does not see data hidden on purpose inside an allowed part: in
//! the coded image data, or in a table, palette, colour field or image the file
//! holds but doesn't use.

use std::collections::{HashMap, HashSet};

use ::image::ImageFormat;

/// What may ship in place of a re-encode.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Kept {
    /// The file holds image data only: ship it byte for byte.
    AsIs,
    /// The file with everything but the image data taken out.
    Rebuilt(Vec<u8>),
    /// The file must not ship.
    No(NotKept),
}

/// Why a source file can't ship in place of a re-encode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NotKept {
    /// It holds something besides the image, in a container this module can't edit.
    CannotRemove,
    /// It is damaged, or a kind of file this module can't read to the end.
    CannotCheck,
}

use NotKept::{CannotCheck, CannotRemove};

impl NotKept {
    /// The value `--json` reports under `source_not_kept`.
    pub(crate) fn report_key(self) -> &'static str {
        match self {
            CannotRemove => "metadata-not-removable",
            CannotCheck => "container-not-checkable",
        }
    }
}

type Checked<T> = Result<T, NotKept>;

/// Check `bytes`, a file of format `format`, and rebuild it if that format allows.
pub(crate) fn image_data_only(bytes: &[u8], format: ImageFormat) -> Kept {
    let rebuilt = match format {
        ImageFormat::Jpeg => jpeg(bytes),
        ImageFormat::Png => png(bytes),
        ImageFormat::WebP => webp(bytes),
        ImageFormat::Gif => gif(bytes),
        ImageFormat::Bmp => return checked(bmp(bytes)),
        ImageFormat::Tiff => return checked(tiff(bytes)),
        ImageFormat::Avif => return checked(avif(bytes)),
        _ => Err(CannotCheck),
    };
    match rebuilt {
        Ok(out) if out == bytes => Kept::AsIs,
        Ok(out) => Kept::Rebuilt(out),
        Err(why) => Kept::No(why),
    }
}

fn checked(result: Checked<()>) -> Kept {
    match result {
        Ok(()) => Kept::AsIs,
        Err(why) => Kept::No(why),
    }
}

// ── Bounded reads ─────────────────────────────────────────────────────────────

/// `len` bytes at `at`, or `CannotCheck` when the file is too short.
fn take(b: &[u8], at: usize, len: usize) -> Checked<&[u8]> {
    let end = at.checked_add(len).ok_or(CannotCheck)?;
    b.get(at..end).ok_or(CannotCheck)
}

/// The bytes from `from` up to `to`.
fn span(b: &[u8], from: usize, to: usize) -> Checked<&[u8]> {
    take(b, from, to.checked_sub(from).ok_or(CannotCheck)?)
}

fn byte(b: &[u8], at: usize) -> Checked<u8> {
    b.get(at).copied().ok_or(CannotCheck)
}

fn be(b: &[u8], at: usize, len: usize) -> Checked<u64> {
    Ok(take(b, at, len)?
        .iter()
        .fold(0, |n, &x| (n << 8) | u64::from(x)))
}

fn le(b: &[u8], at: usize, len: usize) -> Checked<u64> {
    Ok(take(b, at, len)?
        .iter()
        .rev()
        .fold(0, |n, &x| (n << 8) | u64::from(x)))
}

fn add(a: usize, b: usize) -> Checked<usize> {
    a.checked_add(b).ok_or(CannotCheck)
}

fn size(n: u64) -> Checked<usize> {
    usize::try_from(n).map_err(|_| CannotCheck)
}

/// Every byte of `b` outside `used` must be zero: padding, not a hidden payload.
fn unused_bytes_are_zero(b: &[u8], mut used: Vec<(usize, usize)>) -> Checked<()> {
    used.sort_unstable();
    let mut at = 0;
    for (start, end) in used {
        if end > b.len() {
            return Err(CannotCheck);
        }
        if start > at && span(b, at, start)?.iter().any(|&x| x != 0) {
            return Err(CannotRemove);
        }
        at = at.max(end);
    }
    if span(b, at, b.len())?.iter().any(|&x| x != 0) {
        return Err(CannotRemove);
    }
    Ok(())
}

// ── JPEG ──────────────────────────────────────────────────────────────────────

fn jpeg(b: &[u8]) -> Checked<Vec<u8>> {
    if take(b, 0, 2)? != [0xFF, 0xD8] {
        return Err(CannotCheck);
    }
    let mut out = Vec::with_capacity(b.len());
    out.extend_from_slice(take(b, 0, 2)?);
    let mut at = 2;
    let mut scans = 0;
    let mut frame_seen = false;
    let mut jfif_seen = false;
    let mut adobe_seen = false;
    loop {
        // A cut-off file is fine once it has a scan: everything kept so far is a
        // whole allowed segment or scan data.
        if at == b.len() && scans > 0 {
            return Ok(out);
        }
        let start = at;
        if byte(b, at)? != 0xFF {
            return Err(CannotCheck);
        }
        // A marker may be padded with extra FF bytes.
        while byte(b, at)? == 0xFF {
            at += 1;
        }
        let marker = byte(b, at)?;
        at += 1;
        if marker == 0xD9 {
            // Anything after the end marker is not this image.
            out.extend_from_slice(span(b, start, at)?);
            return Ok(out);
        }
        let len = size(be(b, at, 2)?)?;
        let body = take(b, at + 2, len.checked_sub(2).ok_or(CannotCheck)?)?;
        let end = add(at, len)?;
        match marker {
            // The frame header. A picture has one, so a second is some other
            // segment under its name, which a decoder can skip over.
            0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF => {
                if frame_seen {
                    return Err(CannotCheck);
                }
                frame_seen = true;
                out.extend_from_slice(span(b, start, end)?);
            }
            // The tables decoding needs.
            0xC4 | 0xCC | 0xDB | 0xDC | 0xDD => {
                out.extend_from_slice(span(b, start, end)?);
            }
            // JFIF says the colours are YCbCr. Only its fixed part is kept, with
            // the embedded thumbnail taken out.
            0xE0 if !jfif_seen && body.len() >= 14 && body.starts_with(b"JFIF\0") => {
                jfif_seen = true;
                if body.len() == 14 && take(body, 12, 2)? == [0, 0] {
                    out.extend_from_slice(span(b, start, end)?);
                } else {
                    out.extend_from_slice(&[0xFF, 0xE0, 0, 16]);
                    out.extend_from_slice(take(body, 0, 12)?);
                    out.extend_from_slice(&[0, 0]);
                }
            }
            // Adobe's segment says how to turn the channels into colours.
            // A second one could change which colours a decoder picks, so a file
            // with two is re-encoded.
            _ if super::is_adobe_colour_transform(marker, body) => {
                if adobe_seen {
                    return Err(CannotCheck);
                }
                adobe_seen = true;
                if body.len() == super::ADOBE_APP14_MIN_LEN {
                    out.extend_from_slice(span(b, start, end)?);
                } else {
                    out.extend_from_slice(&[0xFF, 0xEE, 0, 14]);
                    out.extend_from_slice(take(body, 0, super::ADOBE_APP14_MIN_LEN)?);
                }
            }
            // Every other application segment and comment.
            0xE0..=0xEF | 0xFE => {}
            0xDA => {
                scans += 1;
                at = scan_end(b, end);
                out.extend_from_slice(span(b, start, at)?);
                continue;
            }
            _ => return Err(CannotCheck),
        }
        at = end;
    }
}

/// Where the scan data starting at `at` stops: the next real marker, or the end of
/// the file. A stuffed zero and a restart marker belong to the scan.
fn scan_end(b: &[u8], mut at: usize) -> usize {
    while let Some(&x) = b.get(at) {
        if x == 0xFF {
            match b.get(at + 1) {
                Some(0x00 | 0xD0..=0xD7) => at += 2,
                // The file is cut off after a lone FF.
                None => return b.len(),
                Some(_) => return at,
            }
        } else {
            at += 1;
        }
    }
    b.len()
}

// ── PNG ───────────────────────────────────────────────────────────────────────

/// Whether a PNG chunk is image data, or a fixed-size number that changes how the
/// image is drawn. A wrong length means it could carry something else.
fn png_chunk_is_image_data(kind: &[u8], len: usize) -> bool {
    match kind {
        b"IHDR" => len == 13,
        b"PLTE" => len <= 768,
        b"IDAT" | b"fdAT" => true,
        b"IEND" => len == 0,
        b"tRNS" => len <= 256,
        b"gAMA" | b"cICP" => len == 4,
        // Two 4-byte light levels.
        b"cLLI" => len == 8,
        b"cHRM" => len == 32,
        b"sRGB" => len == 1,
        b"mDCV" => len == 24,
        b"sBIT" => len <= 4,
        b"bKGD" => len <= 6,
        b"pHYs" => len == 9,
        b"acTL" => len == 8,
        b"fcTL" => len == 26,
        _ => false,
    }
}

fn png(b: &[u8]) -> Checked<Vec<u8>> {
    if take(b, 0, 8)? != b"\x89PNG\r\n\x1a\n" {
        return Err(CannotCheck);
    }
    let mut out = Vec::with_capacity(b.len());
    out.extend_from_slice(take(b, 0, 8)?);
    let mut at = 8;
    // Only the image data and the frame controls of an animation may repeat. A
    // second copy of anything else could carry bytes no decoder reads.
    let mut seen: HashSet<&[u8]> = HashSet::new();
    loop {
        let len = size(be(b, at, 4)?)?;
        let kind = take(b, at + 4, 4)?;
        let whole = take(b, at, len.checked_add(12).ok_or(CannotCheck)?)?;
        if png_chunk_is_image_data(kind, len) {
            // Frame chunks mean something only after the animation control.
            if matches!(kind, b"fcTL" | b"fdAT") && !seen.contains(b"acTL".as_slice()) {
                return Err(CannotCheck);
            }
            if !matches!(kind, b"IDAT" | b"fdAT" | b"fcTL") && !seen.insert(kind) {
                return Err(CannotCheck);
            }
            out.extend_from_slice(whole);
        } else if kind.first().is_some_and(u8::is_ascii_uppercase) {
            // An unknown chunk that a decoder may not skip, or a malformed known one.
            return Err(CannotCheck);
        }
        if kind == b"IEND" {
            return Ok(out);
        }
        at += whole.len();
    }
}

// ── WebP ──────────────────────────────────────────────────────────────────────

/// The `VP8X` flags for an ICC profile, EXIF and XMP, and its reserved bits.
const VP8X_NOT_IMAGE: u8 = 0x20 | 0x08 | 0x04 | 0xC1;

fn webp(b: &[u8]) -> Checked<Vec<u8>> {
    if take(b, 0, 4)? != b"RIFF" || take(b, 8, 4)? != b"WEBP" {
        return Err(CannotCheck);
    }
    let end = size(le(b, 4, 4)?)?.checked_add(8).ok_or(CannotCheck)?;
    let chunks = webp_chunks(span(b, 12, end)?, false)?;
    let riff = u32::try_from(chunks.len() + 4).map_err(|_| CannotCheck)?;
    let mut out = Vec::with_capacity(chunks.len() + 12);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff.to_le_bytes());
    out.extend_from_slice(b"WEBP");
    out.extend_from_slice(&chunks);
    Ok(out)
}

fn webp_chunks(b: &[u8], in_frame: bool) -> Checked<Vec<u8>> {
    let mut out = Vec::with_capacity(b.len());
    let mut at = 0;
    // A file is still or animated. An animated one is `VP8X` with its animation
    // flag, then one `ANIM`, then the frames.
    let (mut animation_flag, mut animated) = (false, false);
    // One picture and one alpha plane, here or in each frame. The alpha plane
    // belongs to the lossy picture after it.
    let (mut picture, mut alpha) = (false, false);
    while at < b.len() {
        let kind = take(b, at, 4)?;
        let len = size(le(b, at + 4, 4)?)?;
        let body = take(b, at + 8, len)?;
        let next = at + 8 + len + len % 2;
        if next > b.len() {
            return Err(CannotCheck);
        }
        let kept: Option<Vec<u8>> = match kind {
            b"VP8 " if !picture && !animated => {
                picture = true;
                Some(body.to_vec())
            }
            b"VP8L" if !picture && !alpha && !animated => {
                picture = true;
                Some(body.to_vec())
            }
            b"ALPH" if !alpha && !picture && !animated => {
                alpha = true;
                Some(body.to_vec())
            }
            b"VP8X" if !in_frame && at == 0 && len == 10 => {
                animation_flag = byte(body, 0)? & 0x02 != 0;
                let flags = byte(body, 0)? & !VP8X_NOT_IMAGE;
                let mut header = vec![flags, 0, 0, 0];
                header.extend_from_slice(take(body, 4, 6)?);
                Some(header)
            }
            b"ANIM"
                if !in_frame && animation_flag && !animated && !picture && !alpha && len == 6 =>
            {
                animated = true;
                Some(body.to_vec())
            }
            b"ANMF" if !in_frame && animated => {
                let mut frame = take(body, 0, 16)?.to_vec();
                frame.extend(webp_chunks(span(body, 16, body.len())?, true)?);
                Some(frame)
            }
            b"VP8 " | b"VP8L" | b"ALPH" | b"VP8X" | b"ANIM" | b"ANMF" => return Err(CannotCheck),
            _ => None,
        };
        if let Some(body) = kept {
            out.extend_from_slice(kind);
            let len = u32::try_from(body.len()).map_err(|_| CannotCheck)?;
            out.extend_from_slice(&len.to_le_bytes());
            out.extend_from_slice(&body);
            if body.len() % 2 == 1 {
                out.push(0);
            }
        }
        at = next;
    }
    // An alpha plane with no picture after it is never decoded.
    if alpha && !picture {
        return Err(CannotCheck);
    }
    Ok(out)
}

// ── GIF ───────────────────────────────────────────────────────────────────────

fn gif(b: &[u8]) -> Checked<Vec<u8>> {
    if !matches!(take(b, 0, 6)?, b"GIF87a" | b"GIF89a") {
        return Err(CannotCheck);
    }
    let mut at = 13 + gif_colours(byte(b, 10)?);
    let mut out = Vec::with_capacity(b.len());
    out.extend_from_slice(take(b, 0, at)?);
    let mut images = 0;
    // Where the timing block for the next image starts in `out`.
    let mut control: Option<usize> = None;
    loop {
        // A missing trailer is common, and every block kept so far is whole.
        if at == b.len() && images > 0 {
            return Ok(out);
        }
        let start = at;
        match byte(b, at)? {
            0x3B => {
                out.push(0x3B);
                return Ok(out);
            }
            0x2C => {
                let table = gif_colours(byte(b, at + 9)?);
                // The descriptor, its colours, and the code size byte.
                take(b, at, 11 + table)?;
                at = gif_blocks_end(b, add(at, 11 + table)?)?;
                out.extend_from_slice(span(b, start, at)?);
                images += 1;
                control = None;
            }
            0x21 => {
                let label = byte(b, at + 1)?;
                let data = at + 2;
                at = gif_blocks_end(b, data)?;
                let first = byte(b, data)?;
                match label {
                    0xF9 if at == add(data, 6)? && first == 4 => {
                        control = Some(out.len());
                        out.extend_from_slice(span(b, start, at)?);
                    }
                    0xFF if first == 11 && gif_is_loop_extension(take(b, data + 1, 11)?) => {
                        // Only the loop count (3 bytes) and buffer size (5 bytes).
                        out.extend_from_slice(span(b, start, data + 12)?);
                        let mut block = data + 12;
                        loop {
                            let len = byte(b, block)?;
                            if len == 0 {
                                break;
                            }
                            let next = add(block, 1 + usize::from(len))?;
                            if matches!((len, byte(b, block + 1)?), (3, 1) | (5, 2)) {
                                out.extend_from_slice(span(b, block, next)?);
                            }
                            block = next;
                        }
                        out.push(0);
                    }
                    // A plain-text block uses up the timing block before it.
                    0x01 => {
                        if let Some(from) = control.take() {
                            out.drain(from..from + 8);
                        }
                    }
                    _ => {}
                }
            }
            _ => return Err(CannotCheck),
        }
    }
}

fn gif_is_loop_extension(name: &[u8]) -> bool {
    matches!(name, b"NETSCAPE2.0" | b"ANIMEXTS1.0")
}

/// The size of the colour table a GIF flags byte declares.
fn gif_colours(flags: u8) -> usize {
    if flags & 0x80 == 0 {
        0
    } else {
        3 << ((flags & 7) + 1)
    }
}

/// The end of the run of data blocks at `at`, its zero terminator included.
fn gif_blocks_end(b: &[u8], mut at: usize) -> Checked<usize> {
    loop {
        let len = usize::from(byte(b, at)?);
        take(b, at + 1, len)?;
        at += 1 + len;
        if len == 0 {
            return Ok(at);
        }
    }
}

// ── BMP ───────────────────────────────────────────────────────────────────────

fn bmp(b: &[u8]) -> Checked<()> {
    if take(b, 0, 2)? != b"BM" {
        return Err(CannotCheck);
    }
    if le(b, 6, 4)? != 0 {
        return Err(CannotRemove);
    }
    let pixels = size(le(b, 10, 4)?)?;
    let header = size(le(b, 14, 4)?)?;
    let core = header == 12;
    if !matches!(header, 12 | 40 | 52 | 56 | 108 | 124) {
        return Err(CannotCheck);
    }
    let field = |at: usize| le(b, 14 + at, 4);
    let (width, height, bits) = if core {
        (le(b, 18, 2)?, le(b, 20, 2)?, le(b, 24, 2)?)
    } else {
        let height = i64::from(field(8)? as u32 as i32);
        (field(4)?, height.unsigned_abs(), le(b, 28, 2)?)
    };
    let (compression, colours) = if core {
        (0, 0)
    } else {
        (field(16)?, field(32)?)
    };
    // The newest header can point at a colour profile, or name a file with one.
    if header == 124 && (field(112)? != 0 || field(116)? != 0) {
        return Err(CannotRemove);
    }
    let masks = match (header, compression) {
        (40, 3) => 12,
        (40, 6) => 16,
        _ => 0,
    };
    let colours = match (colours, bits) {
        (0, 1..=8) => 1 << bits,
        (n, _) if n <= 256 => size(n)?,
        _ => return Err(CannotCheck),
    };
    let front = 14 + header + masks + colours * if core { 3 } else { 4 };
    let len = match compression {
        0 | 3 | 6 => {
            let stride = width
                .checked_mul(bits)
                .and_then(|n| n.checked_add(31))
                .map(|n| n / 32 * 4)
                .ok_or(CannotCheck)?;
            size(stride.checked_mul(height).ok_or(CannotCheck)?)?
        }
        1 | 2 => bmp_rle_len(b, pixels, compression == 2)?,
        _ => return Err(CannotCheck),
    };
    take(b, pixels, len)?;
    unused_bytes_are_zero(b, vec![(0, front), (pixels, pixels + len)])
}

/// The length of the run-length data at `start`, up to its end-of-image code.
fn bmp_rle_len(b: &[u8], start: usize, nibbles: bool) -> Checked<usize> {
    let mut at = start;
    loop {
        let code = take(b, at, 2)?;
        at += match code {
            [0, 1] => return Ok(at + 2 - start),
            [0, 0] => 2,
            [0, 2] => 4,
            // Literal pixels, padded to an even length.
            &[0, n] => {
                let len = usize::from(n);
                let bytes = if nibbles { len.div_ceil(2) } else { len };
                2 + bytes + bytes % 2
            }
            _ => 2,
        };
    }
}

// ── TIFF ──────────────────────────────────────────────────────────────────────

/// More pages than this is not a file worth walking.
const TIFF_MAX_PAGES: usize = 4096;

/// The TIFF fields that describe the pixels. All hold numbers, never text.
fn tiff_tag_is_image_data(tag: u64) -> bool {
    matches!(
        tag,
        254..=259 | 262 | 266 | 273 | 274 | 277..=284 | 290..=293 | 296 | 297 | 301 | 317..=325
            | 338..=341 | 529..=532
    )
}

fn tiff(b: &[u8]) -> Checked<()> {
    let little = match take(b, 0, 4)? {
        b"II*\0" => true,
        b"MM\0*" => false,
        _ => return Err(CannotCheck),
    };
    let num = |at: usize, len: usize| {
        if little {
            le(b, at, len)
        } else {
            be(b, at, len)
        }
    };
    let mut used = vec![(0, 8)];
    let mut ifd = size(num(4, 4)?)?;
    let mut pages = 0;
    while ifd != 0 {
        pages += 1;
        if pages > TIFF_MAX_PAGES {
            return Err(CannotCheck);
        }
        let entries = size(num(ifd, 2)?)?;
        let first_entry = add(ifd, 2)?;
        // A page names each field once. This also bounds the work per page.
        let mut seen = HashSet::new();
        let mut offsets = Vec::new();
        let mut lengths = Vec::new();
        for i in 0..entries {
            let entry = add(first_entry, i * 12)?;
            let tag = num(entry, 2)?;
            if !tiff_tag_is_image_data(tag) {
                return Err(CannotRemove);
            }
            if !seen.insert(tag) {
                return Err(CannotCheck);
            }
            let width = match num(entry + 2, 2)? {
                1 => 1,
                3 => 2,
                4 => 4,
                5 => 8,
                // Text, raw bytes and signed numbers describe no pixel field here.
                _ => return Err(CannotRemove),
            };
            let count = size(num(entry + 4, 4)?)?;
            let len = count.checked_mul(width).ok_or(CannotCheck)?;
            let values = if len <= 4 {
                add(entry, 8)?
            } else {
                let at = size(num(add(entry, 8)?, 4)?)?;
                take(b, at, len)?;
                used.push((at, at + len));
                at
            };
            match tag {
                // A reduced copy of the image: a thumbnail.
                254 if num(values, width)? & 1 != 0 => return Err(CannotRemove),
                255 if num(values, width)? == 2 => return Err(CannotRemove),
                // JPEG data inside a TIFF has segments of its own.
                259 if matches!(num(values, width)?, 6 | 7) => return Err(CannotCheck),
                // Where the strips or tiles start, and how long each one is.
                273 | 279 | 324 | 325 => {
                    let list = if matches!(tag, 273 | 324) {
                        &mut offsets
                    } else {
                        &mut lengths
                    };
                    for n in 0..count {
                        list.push(size(num(add(values, n * width)?, width)?)?);
                    }
                }
                _ => {}
            }
        }
        if offsets.is_empty() || offsets.len() != lengths.len() {
            return Err(CannotCheck);
        }
        for (at, len) in offsets.into_iter().zip(lengths) {
            take(b, at, len)?;
            used.push((at, at + len));
        }
        let next = add(first_entry, entries * 12)?;
        used.push((ifd, add(next, 4)?));
        // Pages that point at each other's data could otherwise build a list far
        // longer than the file.
        if used.len() > b.len() {
            return Err(CannotCheck);
        }
        ifd = size(num(next, 4)?)?;
    }
    unused_bytes_are_zero(b, used)
}

// ── AVIF ──────────────────────────────────────────────────────────────────────

/// One ISO media box: its type, its contents, and where the contents start.
struct MediaBox<'a> {
    kind: &'a [u8],
    body: &'a [u8],
    at: usize,
}

/// The boxes that fill `b[at..end]` exactly.
fn boxes(b: &[u8], mut at: usize, end: usize) -> Checked<Vec<MediaBox<'_>>> {
    let b = b.get(..end).ok_or(CannotCheck)?;
    let mut found = Vec::new();
    while at < end {
        let (head, len) = match be(b, at, 4)? {
            0 => (8, end - at),
            1 => (16, size(be(b, at + 8, 8)?)?),
            n => (8, size(n)?),
        };
        let kind = take(b, at + 4, 4)?;
        let whole = take(b, at, len)?;
        let body = whole.get(head..).ok_or(CannotCheck)?;
        found.push(MediaBox {
            kind,
            body,
            at: at + head,
        });
        at += len;
    }
    Ok(found)
}

fn avif(b: &[u8]) -> Checked<()> {
    let mut data = Vec::new();
    let mut items = None;
    let mut file_type_seen = false;
    for top in boxes(b, 0, b.len())? {
        let end = top.at + top.body.len();
        match top.kind {
            b"ftyp" if !file_type_seen => file_type_seen = true,
            b"meta" if items.is_none() => items = Some(avif_meta(b, top.at, end)?),
            b"mdat" => data.push((top.at, end)),
            b"free" | b"skip" if top.body.iter().all(|&x| x == 0) => {}
            _ => return Err(CannotRemove),
        }
    }
    let items = items.ok_or(CannotCheck)?;
    // Each stretch of media data must belong to an image item.
    for (start, end) in data {
        let mut inside: Vec<(usize, usize)> = items
            .iter()
            .filter(|&&(from, to)| from >= start && to <= end)
            .map(|&(from, to)| (from - start, to - start))
            .collect();
        inside.push((0, 0));
        unused_bytes_are_zero(span(b, start, end)?, inside)?;
    }
    Ok(())
}

/// The whole body of a `dinf` box that says "the data is in this file": one `url `
/// entry with the self-contained flag and no address. Apple's encoder writes it.
const DATA_IN_THIS_FILE: &[u8] = b"\0\0\0\x1cdref\0\0\0\0\0\0\0\x01\0\0\0\x0curl \0\0\0\x01";

/// Check the `meta` box and return the file ranges its image items use.
fn avif_meta(b: &[u8], at: usize, end: usize) -> Checked<Vec<(usize, usize)>> {
    let mut locations = None;
    // Item id to whether it is AV1 data (a grid item is only a layout).
    let mut coded = HashMap::new();
    let mut item_data = None;
    for part in boxes(b, at + 4, end)? {
        let body = part.body;
        match part.kind {
            b"hdlr" => {
                // The name is free text, so only the ones encoders write are allowed.
                let name = body.get(24..).ok_or(CannotCheck)?;
                let known: [&[u8]; 4] = [b"", b"\0", b"libavif\0", b"PictureHandler\0"];
                if take(body, 8, 4)? != b"pict" || !known.contains(&name) {
                    return Err(CannotRemove);
                }
            }
            // Any other data reference could carry text, so it is refused.
            b"dinf" if body == DATA_IN_THIS_FILE => {}
            b"pitm" | b"iref" => {
                if part.kind == b"iref" {
                    for link in boxes(b, part.at + 4, part.at + body.len())? {
                        if !matches!(link.kind, b"auxl" | b"dimg" | b"prem") {
                            return Err(CannotRemove);
                        }
                    }
                }
            }
            b"iinf" => {
                let head = if byte(body, 0)? == 0 { 6 } else { 8 };
                for info in boxes(b, part.at + head, part.at + body.len())? {
                    let wide = match byte(info.body, 0)? {
                        2 => 0,
                        3 => 2,
                        _ => return Err(CannotCheck),
                    };
                    let id = be(info.body, 4, 2 + wide)?;
                    let kind = take(info.body, 8 + wide, 4)?;
                    let name = info.body.get(12 + wide..).ok_or(CannotCheck)?;
                    let known: [&[u8]; 5] = [b"", b"\0", b"Color\0", b"Alpha\0", b"Image\0"];
                    if !matches!(kind, b"av01" | b"grid") || !known.contains(&name) {
                        return Err(CannotRemove);
                    }
                    coded.entry(id).or_insert(kind == b"av01");
                }
            }
            b"iprp" => {
                for group in boxes(b, part.at, part.at + body.len())? {
                    match group.kind {
                        b"ipma" => {}
                        b"ipco" => {
                            let end = group.at + group.body.len();
                            for property in boxes(b, group.at, end)? {
                                avif_property(&property)?;
                            }
                        }
                        _ => return Err(CannotRemove),
                    }
                }
            }
            b"iloc" => locations = Some(avif_locations(body)?),
            b"idat" => item_data = Some((part.at, body.len())),
            b"free" | b"skip" if body.iter().all(|&x| x == 0) => {}
            _ => return Err(CannotRemove),
        }
    }
    let mut ranges = Vec::new();
    // Grid cells may share data, so each stretch is read once, and overlapping
    // stretches can't make the work grow far past the size of the file.
    let mut scanned = HashSet::new();
    let mut budget = b.len().saturating_mul(4);
    let mut inside_meta = vec![(0, 0)];
    for (id, in_meta, from, len) in locations.ok_or(CannotCheck)? {
        let is_av1 = *coded.get(&id).ok_or(CannotRemove)?;
        let from = if in_meta {
            let (start, available) = item_data.ok_or(CannotCheck)?;
            let to = from.checked_add(len).ok_or(CannotCheck)?;
            if to > available {
                return Err(CannotCheck);
            }
            inside_meta.push((from, to));
            add(start, from)?
        } else {
            from
        };
        let payload = take(b, from, len)?;
        if is_av1 && scanned.insert((from, len)) {
            budget = budget.checked_sub(len).ok_or(CannotCheck)?;
            av1_has_no_side_data(payload)?;
        }
        ranges.push((from, add(from, len)?));
    }
    if let Some((start, len)) = item_data {
        unused_bytes_are_zero(take(b, start, len)?, inside_meta)?;
    }
    Ok(ranges)
}

fn avif_property(property: &MediaBox<'_>) -> Checked<()> {
    let body = property.body;
    let clean = match property.kind {
        b"ispe" => body.len() == 12,
        b"pixi" => body.len() <= 9,
        b"av1C" => {
            av1_has_no_side_data(body.get(4..).ok_or(CannotCheck)?)?;
            true
        }
        // The numeric kind of colour description; the other kinds hold a profile.
        b"colr" => body.starts_with(b"nclx") && body.len() == 11,
        b"auxC" => matches!(
            body.get(4..),
            Some(
                b"urn:mpeg:mpegB:cicp:systems:auxiliary:alpha\0" | b"urn:mpeg:hevc:2015:auxid:1\0"
            )
        ),
        b"irot" | b"imir" | b"a1op" => body.len() == 1,
        b"clap" => body.len() == 32,
        b"pasp" => body.len() == 8,
        b"clli" => body.len() == 4,
        b"mdcv" => body.len() == 24,
        b"lsel" => body.len() == 2,
        b"a1lx" => body.len() <= 13,
        _ => false,
    };
    if clean {
        Ok(())
    } else {
        Err(CannotRemove)
    }
}

/// One stored piece of an item: its id, whether it sits in `idat`, offset, length.
type Extent = (u64, bool, usize, usize);

fn avif_locations(b: &[u8]) -> Checked<Vec<Extent>> {
    let version = byte(b, 0)?;
    let sizes = [
        byte(b, 4)? >> 4,
        byte(b, 4)? & 15,
        byte(b, 5)? >> 4,
        byte(b, 5)? & 15,
    ];
    if version > 2 || sizes.iter().any(|n| !matches!(n, 0 | 4 | 8)) {
        return Err(CannotCheck);
    }
    let [offset, length, base, index] = sizes.map(usize::from);
    let index = if version == 0 { 0 } else { index };
    let id_len = if version == 2 { 4 } else { 2 };
    let mut at = 6;
    let mut next = |len: usize| {
        let n = be(b, at, len);
        at += len;
        n
    };
    let count = next(id_len)?;
    let mut extents = Vec::new();
    for _ in 0..count {
        let id = next(id_len)?;
        let method = if version == 0 { 0 } else { next(2)? & 15 };
        if method > 1 || next(2)? != 0 {
            return Err(CannotCheck);
        }
        let from = next(base)?;
        for _ in 0..next(2)? {
            next(index)?;
            let start = from.checked_add(next(offset)?).ok_or(CannotCheck)?;
            let len = size(next(length)?)?;
            // Zero means "to the end of the file", which nothing here can bound.
            if len == 0 {
                return Err(CannotCheck);
            }
            extents.push((id, method == 1, size(start)?, len));
        }
    }
    Ok(extents)
}

/// Refuse AV1 data with a metadata unit other than HDR brightness numbers.
fn av1_has_no_side_data(b: &[u8]) -> Checked<()> {
    let mut at = 0;
    while at < b.len() {
        let header = byte(b, at)?;
        at += 1 + usize::from(header & 0x04 != 0);
        let len = if header & 0x02 != 0 {
            let mut len = 0u64;
            let mut shift = 0;
            loop {
                let n = byte(b, at)?;
                at += 1;
                len |= u64::from(n & 0x7F) << shift;
                shift += 7;
                if n & 0x80 == 0 {
                    break;
                }
                if shift > 49 {
                    return Err(CannotCheck);
                }
            }
            size(len)?
        } else {
            b.len().checked_sub(at).ok_or(CannotCheck)?
        };
        let body = take(b, at, len)?;
        match (header >> 3) & 15 {
            1..=4 | 6 | 7 => {}
            5 if matches!(body.first(), Some(1 | 2)) && len <= 26 => {}
            15 if body.iter().all(|&x| x == 0 || x == 0x80) => {}
            _ => return Err(CannotRemove),
        }
        at += len;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const JPEG: &[u8] = include_bytes!("../../tests/fixtures/kept_source/clean.jpg").as_slice();
    const PNG: &[u8] = include_bytes!("../../tests/fixtures/kept_source/clean.png").as_slice();
    const WEBP: &[u8] = include_bytes!("../../tests/fixtures/kept_source/clean.webp").as_slice();
    const GIF: &[u8] = include_bytes!("../../tests/fixtures/kept_source/clean.gif").as_slice();
    const BMP: &[u8] = include_bytes!("../../tests/fixtures/kept_source/clean.bmp").as_slice();
    const TIFF: &[u8] = include_bytes!("../../tests/fixtures/kept_source/clean.tiff").as_slice();
    const AVIF: &[u8] = include_bytes!("../../tests/fixtures/kept_source/clean.avif").as_slice();

    const APPLE_AVIF: &[u8] =
        include_bytes!("../../tests/fixtures/kept_source/apple.avif").as_slice();

    fn insert(b: &[u8], at: usize, extra: &[u8]) -> Vec<u8> {
        [&b[..at], extra, &b[at..]].concat()
    }

    #[test]
    fn extra_parts_are_taken_out() {
        let jfif_end = 20;
        assert_eq!(&JPEG[2..4], [0xFF, 0xE0]);
        let mut thumb = JPEG.to_vec();
        thumb[4..6].copy_from_slice(&[0, 19]);
        thumb[18..20].copy_from_slice(&[1, 1]);
        let thumb = insert(&thumb, jfif_end, b"RGB");
        let first_scan = JPEG.windows(2).position(|w| w == [0xFF, 0xDA]).unwrap();
        let riff = |b: Vec<u8>| {
            let n = (b.len() as u32 - 8).to_le_bytes();
            [&b[..4], &n, &b[8..]].concat()
        };
        let gif_end = GIF.len() - 1;
        for (what, dirty, clean, format) in [
            (
                "jpeg comment",
                insert(JPEG, 2, b"\xFF\xFE\0\x07Paris"),
                JPEG,
                ImageFormat::Jpeg,
            ),
            (
                "jpeg jfxx",
                insert(JPEG, jfif_end, b"\xFF\xE0\0\x08JFXX\0\x10"),
                JPEG,
                ImageFormat::Jpeg,
            ),
            ("jpeg jfif thumbnail", thumb, JPEG, ImageFormat::Jpeg),
            (
                "jpeg late comment",
                insert(JPEG, first_scan, b"\xFF\xFE\0\x07Paris"),
                JPEG,
                ImageFormat::Jpeg,
            ),
            (
                "jpeg second image",
                [JPEG, JPEG].concat(),
                JPEG,
                ImageFormat::Jpeg,
            ),
            (
                "png text",
                insert(PNG, PNG.len() - 12, b"\0\0\0\x05tEXtParis\0\0\0\0"),
                PNG,
                ImageFormat::Png,
            ),
            ("png tail", [PNG, b"Paris"].concat(), PNG, ImageFormat::Png),
            (
                "webp unknown chunk",
                riff([WEBP, b"ZZZZ\x05\0\0\0Paris\0"].concat()),
                WEBP,
                ImageFormat::WebP,
            ),
            (
                "webp tail",
                [WEBP, b"Paris"].concat(),
                WEBP,
                ImageFormat::WebP,
            ),
            (
                "gif comment",
                insert(GIF, gif_end, b"\x21\xFE\x05Paris\0"),
                GIF,
                ImageFormat::Gif,
            ),
            (
                "gif plain text",
                insert(GIF, gif_end, b"\x21\xF9\x04\0\0\0\0\0\x21\x01\x05Paris\0"),
                GIF,
                ImageFormat::Gif,
            ),
            ("gif tail", [GIF, b"Paris"].concat(), GIF, ImageFormat::Gif),
        ] {
            assert_eq!(
                image_data_only(&dirty, format),
                Kept::Rebuilt(clean.to_vec()),
                "{what}"
            );
        }
    }

    #[test]
    fn extra_parts_that_cannot_be_taken_out_are_refused() {
        let mut gap = BMP.to_vec();
        let pixels = u32::from_le_bytes(BMP[10..14].try_into().unwrap()) as usize;
        gap.splice(pixels..pixels, *b"Shot at Paris!!!");
        gap[10..14].copy_from_slice(&(pixels as u32 + 16).to_le_bytes());
        for (what, dirty, format) in [
            ("bmp gap", gap, ImageFormat::Bmp),
            ("bmp tail", [BMP, b"Paris"].concat(), ImageFormat::Bmp),
            ("tiff tail", [TIFF, b"Paris"].concat(), ImageFormat::Tiff),
            (
                "tiff gps",
                include_bytes!("../../tests/fixtures/kept_source/exif.tiff")
                    .as_slice()
                    .to_vec(),
                ImageFormat::Tiff,
            ),
            (
                "avif uuid",
                [AVIF, b"\0\0\0\x0DuuidParis"].concat(),
                ImageFormat::Avif,
            ),
            (
                "avif free",
                [AVIF, b"\0\0\0\x0DfreeParis"].concat(),
                ImageFormat::Avif,
            ),
            (
                "avif exif",
                include_bytes!("../../tests/fixtures/kept_source/exif.avif")
                    .as_slice()
                    .to_vec(),
                ImageFormat::Avif,
            ),
        ] {
            assert_eq!(
                image_data_only(&dirty, format),
                Kept::No(CannotRemove),
                "{what}"
            );
        }
        assert_eq!(
            image_data_only(b"\0\0\x01\0", ImageFormat::Ico),
            Kept::No(CannotCheck)
        );
    }

    /// A JPEG segment: the marker, a length, and `body`.
    fn segment(marker: u8, body: &[u8]) -> Vec<u8> {
        let len = u16::try_from(body.len() + 2).unwrap().to_be_bytes();
        [&[0xFF, marker], &len[..], body].concat()
    }

    /// A PNG chunk. The walker does not read the checksum.
    fn chunk(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
        let len = u32::try_from(body.len()).unwrap().to_be_bytes();
        [&len[..], kind, body, &[0; 4]].concat()
    }

    /// A RIFF chunk, padded to an even length.
    fn riff_chunk(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
        let len = u32::try_from(body.len()).unwrap().to_le_bytes();
        let mut out = [&kind[..], &len, body].concat();
        out.resize(out.len() + body.len() % 2, 0);
        out
    }

    fn webp_file(chunks: &[Vec<u8>]) -> Vec<u8> {
        let chunks = chunks.concat();
        let len = u32::try_from(chunks.len() + 4).unwrap().to_le_bytes();
        [&b"RIFF"[..], &len, b"WEBP", &chunks].concat()
    }

    /// An animated WebP of one frame, with `inside` after the frame's image chunk.
    fn animated_webp(inside: &[u8]) -> Vec<u8> {
        let frame = [&[0; 16][..], &riff_chunk(b"VP8L", b"pixels"), inside].concat();
        webp_file(&[
            riff_chunk(b"VP8X", &[0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            riff_chunk(b"ANIM", &[0; 6]),
            riff_chunk(b"ANMF", &frame),
        ])
    }

    const ADOBE: &[u8] = b"Adobe\0\x64\0\0\0\0\x01";

    #[test]
    fn more_extra_parts_are_taken_out() {
        // A 14-byte Adobe segment is cut to its 12 fixed bytes.
        let long = [ADOBE, b"hi"].concat();
        // Two scans, with a comment between them.
        let scan = [segment(0xDA, b""), b"\x12\x34".to_vec()].concat();
        let body = &JPEG[..JPEG.len() - 2];
        let two_scans = [body, &scan, b"\xFF\xD9"].concat();
        let comment = segment(0xFE, b"Paris");
        let between = [body, &comment, &scan, b"\xFF\xD9"].concat();
        for (what, dirty, clean, format) in [
            (
                "jpeg long adobe segment",
                insert(JPEG, 2, &segment(0xEE, &long)),
                insert(JPEG, 2, &segment(0xEE, ADOBE)),
                ImageFormat::Jpeg,
            ),
            (
                "jpeg comment between scans",
                between,
                two_scans,
                ImageFormat::Jpeg,
            ),
            (
                "webp chunk inside a frame",
                animated_webp(&riff_chunk(b"ZZZZ", b"Paris")),
                animated_webp(b""),
                ImageFormat::WebP,
            ),
            (
                "png acTL of the wrong length",
                // 33 is the end of the signature and `IHDR`.
                insert(PNG, 33, &chunk(b"acTL", b"Shot at Pari")),
                PNG.to_vec(),
                ImageFormat::Png,
            ),
        ] {
            assert_eq!(
                image_data_only(&dirty, format),
                Kept::Rebuilt(clean),
                "{what}"
            );
        }
    }

    #[test]
    fn a_gif_with_no_trailer_is_kept_as_it_is() {
        assert_eq!(
            image_data_only(&GIF[..GIF.len() - 1], ImageFormat::Gif),
            Kept::AsIs
        );
    }

    /// A one-pixel 24-bit BMP with the newest header.
    fn v5_bmp(profile_offset: u32) -> Vec<u8> {
        let mut b = vec![0; 14 + 124 + 4];
        b[..2].copy_from_slice(b"BM");
        b[10..14].copy_from_slice(&138u32.to_le_bytes());
        b[14..18].copy_from_slice(&124u32.to_le_bytes());
        b[18..22].copy_from_slice(&1u32.to_le_bytes());
        b[22..26].copy_from_slice(&1u32.to_le_bytes());
        b[26] = 1;
        b[28] = 24;
        b[126..130].copy_from_slice(&profile_offset.to_le_bytes());
        b
    }

    /// A one-pixel grey TIFF whose page has the "new subfile type" `kind`.
    fn one_pixel_tiff(kind: u32) -> Vec<u8> {
        // Header, one pixel and its padding, then the page at offset 10.
        let mut b = b"II*\0\x0A\0\0\0\x80\0".to_vec();
        let fields: [(u16, u32); 5] = [(254, kind), (256, 1), (257, 1), (273, 8), (279, 1)];
        b.extend_from_slice(&5u16.to_le_bytes());
        for (tag, value) in fields {
            b.extend_from_slice(&tag.to_le_bytes());
            b.extend_from_slice(&4u16.to_le_bytes());
            b.extend_from_slice(&1u32.to_le_bytes());
            b.extend_from_slice(&value.to_le_bytes());
        }
        b.extend_from_slice(&[0; 4]);
        b
    }

    /// `AVIF` with its colour description relabelled as `kind`.
    fn avif_colour_kind(kind: &[u8; 4]) -> Vec<u8> {
        let at = AVIF.windows(8).position(|w| w == b"colrnclx").unwrap() + 4;
        let mut b = AVIF.to_vec();
        b[at..at + 4].copy_from_slice(kind);
        b
    }

    /// `AVIF` with an AV1 metadata unit of `kind` added to the end of its image
    /// data, which is the end of the file.
    fn avif_with_av1_metadata(kind: u8) -> Vec<u8> {
        let unit = [0x2A, 2, kind, 0];
        let grow = |b: &mut [u8], at: usize| {
            let n = u32::from_be_bytes(b[at..at + 4].try_into().unwrap());
            b[at..at + 4].copy_from_slice(&(n + 4).to_be_bytes());
        };
        let mdat = AVIF.windows(4).position(|w| w == b"mdat").unwrap() - 4;
        let payload = u32::try_from(AVIF.len() - mdat - 8).unwrap().to_be_bytes();
        // The one place the item table holds that length.
        let lengths: Vec<usize> = (0..mdat).filter(|&i| AVIF[i..i + 4] == payload).collect();
        assert_eq!(lengths.len(), 1, "the image item's length");
        let mut b = [AVIF, &unit].concat();
        grow(&mut b, mdat);
        grow(&mut b, lengths[0]);
        b
    }

    /// Apple's AVIF with the flag "the data is in this file" cleared.
    fn apple_avif_pointing_elsewhere() -> Vec<u8> {
        let flags = APPLE_AVIF.windows(8).position(|w| w == b"url \0\0\0\x01");
        let mut b = APPLE_AVIF.to_vec();
        b[flags.unwrap() + 7] = 0;
        b
    }

    #[test]
    fn more_parts_that_cannot_be_taken_out_are_refused() {
        // Each refused file has a twin that differs only in the refused part.
        for (what, clean, dirty, format) in [
            ("bmp profile", v5_bmp(0), v5_bmp(138), ImageFormat::Bmp),
            (
                "tiff thumbnail page",
                one_pixel_tiff(0),
                one_pixel_tiff(1),
                ImageFormat::Tiff,
            ),
            (
                "avif colour profile",
                avif_colour_kind(b"nclx"),
                avif_colour_kind(b"prof"),
                ImageFormat::Avif,
            ),
            (
                "av1 metadata unit",
                avif_with_av1_metadata(1),
                avif_with_av1_metadata(4),
                ImageFormat::Avif,
            ),
            (
                "avif data reference",
                APPLE_AVIF.to_vec(),
                apple_avif_pointing_elsewhere(),
                ImageFormat::Avif,
            ),
        ] {
            assert_eq!(image_data_only(&clean, format), Kept::AsIs, "{what}");
            assert_eq!(
                image_data_only(&dirty, format),
                Kept::No(CannotRemove),
                "{what}"
            );
        }
    }

    #[test]
    fn a_file_whose_parts_are_out_of_place_cannot_be_checked() {
        let header = riff_chunk(b"VP8X", &[0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        let image = riff_chunk(b"VP8L", b"pixels");
        let anim = riff_chunk(b"ANIM", &[0; 6]);
        let adobe = segment(0xEE, ADOBE);
        let mut twice = one_pixel_tiff(0);
        // The second field becomes a repeat of the first.
        twice[24..26].copy_from_slice(&254u16.to_le_bytes());
        // A page that names itself as the next one.
        let mut looped = one_pixel_tiff(0);
        let end = looped.len() - 4;
        looped[end..].copy_from_slice(&10u32.to_le_bytes());
        for (what, dirty, format) in [
            (
                "late VP8X",
                webp_file(&[image.clone(), header.clone()]),
                ImageFormat::WebP,
            ),
            (
                "ANIM with no VP8X",
                webp_file(&[anim.clone(), image]),
                ImageFormat::WebP,
            ),
            (
                "second ANIM",
                webp_file(&[header, anim.clone(), anim]),
                ImageFormat::WebP,
            ),
            (
                "second Adobe segment",
                insert(JPEG, 2, &[adobe.clone(), adobe].concat()),
                ImageFormat::Jpeg,
            ),
            ("tiff field twice", twice, ImageFormat::Tiff),
            ("tiff page loop", looped, ImageFormat::Tiff),
        ] {
            assert_eq!(
                image_data_only(&dirty, format),
                Kept::No(CannotCheck),
                "{what}"
            );
        }
    }

    /// A frame of an animated WebP holding `chunks`.
    fn webp_frame(chunks: &[Vec<u8>]) -> Vec<u8> {
        riff_chunk(b"ANMF", &[&[0; 16][..], &chunks.concat()].concat())
    }

    /// A WebP or PNG chunk that may appear once, appearing twice.
    #[test]
    fn a_second_copy_of_a_one_time_chunk_cannot_be_checked() {
        let header = riff_chunk(b"VP8X", &[0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        let anim = riff_chunk(b"ANIM", &[0; 6]);
        let lossy = riff_chunk(b"VP8 ", b"pixels");
        let lossless = riff_chunk(b"VP8L", b"pixels");
        let alpha = riff_chunk(b"ALPH", b"alpha!");
        let animated =
            |chunks: &[Vec<u8>]| webp_file(&[header.clone(), anim.clone(), webp_frame(chunks)]);
        let still = |chunks: &[Vec<u8>]| webp_file(chunks);
        for (what, twice, after) in [
            ("VP8 twice", [&lossy, &lossy], None),
            ("VP8L twice", [&lossless, &lossless], None),
            ("VP8 and VP8L", [&lossy, &lossless], None),
            // An alpha plane needs its lossy picture.
            ("ALPH twice", [&alpha, &alpha], Some(&lossy)),
        ] {
            let once: Vec<Vec<u8>> = [Some(twice[0]), after]
                .into_iter()
                .flatten()
                .cloned()
                .collect();
            let twice: Vec<Vec<u8>> = [Some(twice[0]), Some(twice[1]), after]
                .into_iter()
                .flatten()
                .cloned()
                .collect();
            for (place, one, two) in [
                ("top level", still(&once), still(&twice)),
                ("in a frame", animated(&once), animated(&twice)),
            ] {
                let format = ImageFormat::WebP;
                assert_eq!(image_data_only(&one, format), Kept::AsIs, "{what}, {place}");
                assert_eq!(
                    image_data_only(&two, format),
                    Kept::No(CannotCheck),
                    "{what}, {place}"
                );
            }
        }

        // 33 is the end of the signature and `IHDR`; `PNG` has its own `PLTE`.
        let header = &PNG[8..33];
        let no_palette = [&PNG[..33], &PNG[69..]].concat();
        for (what, base, one) in [
            ("IHDR", PNG.to_vec(), header.to_vec()),
            ("PLTE", no_palette, chunk(b"PLTE", &[0; 3])),
        ] {
            let once = if what == "IHDR" {
                base.clone()
            } else {
                insert(&base, 33, &one)
            };
            let twice = insert(&once, 33, &one);
            assert_eq!(
                image_data_only(&once, ImageFormat::Png),
                Kept::AsIs,
                "{what}"
            );
            assert_eq!(
                image_data_only(&twice, ImageFormat::Png),
                Kept::No(CannotCheck),
                "{what}"
            );
        }
        for (kind, len) in [
            (b"tRNS", 3),
            (b"gAMA", 4),
            (b"cICP", 4),
            (b"cLLI", 8),
            (b"cHRM", 32),
            (b"sRGB", 1),
            (b"mDCV", 24),
            (b"sBIT", 3),
            (b"bKGD", 1),
            (b"pHYs", 9),
            (b"acTL", 8),
        ] {
            let one = chunk(kind, &vec![0; len]);
            let once = insert(PNG, 33, &one);
            let twice = insert(&once, 33, &one);
            let what = String::from_utf8_lossy(kind);
            assert_eq!(
                image_data_only(&once, ImageFormat::Png),
                Kept::AsIs,
                "{what}"
            );
            assert_eq!(
                image_data_only(&twice, ImageFormat::Png),
                Kept::No(CannotCheck),
                "{what}"
            );
        }
    }

    /// The content light level chunk is two 4-byte numbers.
    #[test]
    fn a_png_light_level_chunk_is_kept_only_at_its_real_length() {
        for (len, expected) in [(8, Kept::AsIs), (4, Kept::Rebuilt(PNG.to_vec()))] {
            let file = insert(PNG, 33, &chunk(b"cLLI", &vec![0; len]));
            assert_eq!(
                image_data_only(&file, ImageFormat::Png),
                expected,
                "{len} B"
            );
        }
    }

    /// A JPEG has one frame header. A second one is a segment under another name,
    /// which a decoder can skip over.
    #[test]
    fn a_second_jpeg_frame_header_cannot_be_checked() {
        let header = JPEG.windows(2).position(|w| w == [0xFF, 0xC0]).unwrap();
        let after =
            header + 2 + usize::from(u16::from_be_bytes([JPEG[header + 2], JPEG[header + 3]]));
        let kept: Vec<&str> = [
            ("same type, after the real one", 0xC0, after),
            ("unsupported type", 0xC3, after),
            ("before the real one", 0xC1, header),
        ]
        .into_iter()
        .filter(|&(_, marker, at)| {
            let file = insert(JPEG, at, &segment(marker, b"Paris"));
            image_data_only(&file, ImageFormat::Jpeg) != Kept::No(CannotCheck)
        })
        .map(|(what, ..)| what)
        .collect();
        assert!(kept.is_empty(), "not refused: {kept:?}");
    }

    /// A progressive JPEG has one frame header and several scans.
    #[test]
    fn a_progressive_jpeg_with_several_scans_is_kept() {
        let header = JPEG.windows(2).position(|w| w == [0xFF, 0xC0]).unwrap();
        let mut progressive = JPEG[..JPEG.len() - 2].to_vec();
        progressive[header + 1] = 0xC2;
        let scan = [segment(0xDA, b""), b"\x12\x34".to_vec()].concat();
        let file = [progressive, scan.clone(), scan, b"\xFF\xD9".to_vec()].concat();
        assert_eq!(image_data_only(&file, ImageFormat::Jpeg), Kept::AsIs);
    }

    /// A loop block keeps its two numbers and nothing else.
    #[test]
    fn extra_text_in_a_gif_loop_block_is_taken_out() {
        let block = |extra: &[u8]| {
            let head = b"\x21\xFF\x0BNETSCAPE2.0\x03\x01\0\0";
            insert(GIF, GIF.len() - 1, &[&head[..], extra, b"\0"].concat())
        };
        assert_eq!(
            image_data_only(&block(b"\x05Paris"), ImageFormat::Gif),
            Kept::Rebuilt(block(b""))
        );
        assert_eq!(image_data_only(&block(b""), ImageFormat::Gif), Kept::AsIs);
    }

    /// `AVIF`, whose handler name is empty, with `name` in its place. The boxes
    /// around it grow, and the image data moves along.
    fn avif_named(name: &[u8]) -> Vec<u8> {
        let find = |kind: &[u8]| AVIF.windows(4).position(|w| w == kind).unwrap() - 4;
        let number = |at: usize| u32::from_be_bytes(AVIF[at..at + 4].try_into().unwrap());
        let (meta, hdlr, mdat) = (find(b"meta"), find(b"hdlr"), find(b"mdat"));
        let grow = u32::try_from(name.len() - 1).unwrap();
        // The one place the item table holds where the image data starts.
        let data = u32::try_from(mdat + 8).unwrap().to_be_bytes();
        let offsets: Vec<usize> = (0..mdat).filter(|&i| AVIF[i..i + 4] == data).collect();
        assert_eq!(offsets.len(), 1, "the image item's offset");
        let mut b = AVIF.to_vec();
        for at in [meta, hdlr, offsets[0]] {
            b[at..at + 4].copy_from_slice(&(number(at) + grow).to_be_bytes());
        }
        let end = hdlr + number(hdlr) as usize;
        b.splice(end - 1..end, name.iter().copied());
        b
    }

    /// The handler name in an AVIF is free text, so other text is refused.
    #[test]
    fn an_avif_handler_name_with_other_text_is_refused() {
        let format = ImageFormat::Avif;
        assert_eq!(
            image_data_only(&avif_named(b"libavif\0"), format),
            Kept::AsIs
        );
        assert_eq!(
            image_data_only(&avif_named(b"Paris\0"), format),
            Kept::No(CannotRemove)
        );
    }

    /// Allowed parts that the rest of the file does not use, each holding text.
    #[test]
    fn an_allowed_part_the_file_does_not_use_cannot_be_checked() {
        let header = |flags: u8| riff_chunk(b"VP8X", &[flags, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        let (moving, still) = (header(0x02), header(0));
        let anim = riff_chunk(b"ANIM", &[0; 6]);
        let image = riff_chunk(b"VP8L", b"pixels");
        let frame = webp_frame(std::slice::from_ref(&image));
        let lossy = riff_chunk(b"VP8 ", b"pixels");
        let lossy_text = riff_chunk(b"VP8 ", b"Paris");
        let lossless_text = riff_chunk(b"VP8L", b"Paris");
        let alpha_text = riff_chunk(b"ALPH", b"Paris");
        let mut rows: Vec<(String, Vec<u8>, ImageFormat)> = Vec::new();
        let mut webp = |what: &str, chunks: &[&Vec<u8>]| {
            let chunks: Vec<Vec<u8>> = chunks.iter().map(|&c| c.clone()).collect();
            rows.push((what.to_string(), webp_file(&chunks), ImageFormat::WebP));
        };
        // A file is either still or animated.
        webp("VP8 after frames", &[&moving, &anim, &frame, &lossy_text]);
        webp("VP8 before frames", &[&moving, &lossy_text, &anim, &frame]);
        webp(
            "VP8L after frames",
            &[&moving, &anim, &frame, &lossless_text],
        );
        webp(
            "VP8L before frames",
            &[&moving, &lossless_text, &anim, &frame],
        );
        webp(
            "ALPH and VP8 after frames",
            &[&moving, &anim, &frame, &alpha_text, &lossy],
        );
        webp(
            "ALPH and VP8 before frames",
            &[&moving, &alpha_text, &lossy, &anim, &frame],
        );
        // Animation parts need the animation flag.
        let text_anim = riff_chunk(b"ANIM", b"Paris!");
        let text_frame = webp_frame(std::slice::from_ref(&lossless_text));
        webp("ANIM with the flag off", &[&still, &text_anim, &image]);
        webp("ANMF with the flag off", &[&still, &anim, &text_frame]);
        // Alpha belongs to the lossy picture that follows it.
        for (what, chunks) in [
            ("ALPH alone", vec![&alpha_text]),
            ("ALPH before VP8L", vec![&alpha_text, &image]),
            ("ALPH after VP8", vec![&lossy, &alpha_text]),
        ] {
            let parts: Vec<Vec<u8>> = chunks.iter().map(|&c| c.clone()).collect();
            webp(what, &chunks);
            let inside = webp_frame(&parts);
            webp(&format!("{what}, in a frame"), &[&moving, &anim, &inside]);
        }
        // Frame chunks need the animation control before them.
        let mut control = [0; 26];
        control[..5].copy_from_slice(b"Paris");
        for (kind, body) in [(b"fcTL", &control[..]), (b"fdAT", b"\0\0\0\x01Paris")] {
            let part = chunk(kind, body);
            let name = String::from_utf8_lossy(kind);
            let end = PNG.len() - 12;
            rows.push((
                format!("{name} with no acTL"),
                insert(PNG, end, &part),
                ImageFormat::Png,
            ));
            let late = [part, chunk(b"acTL", &[0; 8])].concat();
            rows.push((
                format!("{name} before acTL"),
                insert(PNG, end, &late),
                ImageFormat::Png,
            ));
        }
        let kept: Vec<String> = rows
            .into_iter()
            .filter(|(_, file, format)| image_data_only(file, *format) != Kept::No(CannotCheck))
            .map(|(what, file, format)| format!("{what}: {:?}", verdict(&file, format)))
            .collect();
        assert!(kept.is_empty(), "not refused:\n{}", kept.join("\n"));
    }

    /// The verdict without the bytes, and whether the text survived it.
    fn verdict(file: &[u8], format: ImageFormat) -> (&'static str, bool) {
        let holds = |b: &[u8]| b.windows(5).any(|w| w == b"Paris");
        match image_data_only(file, format) {
            Kept::AsIs => ("AsIs", holds(file)),
            Kept::Rebuilt(out) => ("Rebuilt", holds(&out)),
            Kept::No(_) => ("No", false),
        }
    }

    /// The chunks an animation repeats stay allowed.
    #[test]
    fn repeated_frame_chunks_are_kept() {
        let idat = &PNG[69..PNG.len() - 12];
        let control = chunk(b"fcTL", &[0; 26]);
        let data = chunk(b"fdAT", b"\0\0\0\x01pixels");
        let animated_png = [
            &PNG[..33],
            &chunk(b"acTL", &[0; 8]),
            &PNG[33..69],
            &control,
            idat,
            idat,
            &control,
            &data,
            &data,
            &control,
            &data,
            &PNG[PNG.len() - 12..],
        ]
        .concat();
        assert_eq!(image_data_only(&animated_png, ImageFormat::Png), Kept::AsIs);

        let frame = webp_frame(&[
            riff_chunk(b"ALPH", b"alpha!"),
            riff_chunk(b"VP8 ", b"pixels"),
        ]);
        let animated_webp = webp_file(&[
            riff_chunk(b"VP8X", &[0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            riff_chunk(b"ANIM", &[0; 6]),
            frame.clone(),
            frame,
        ]);
        assert_eq!(
            image_data_only(&animated_webp, ImageFormat::WebP),
            Kept::AsIs
        );
    }

    /// Every cut and a wide set of corrupt lengths: no panic, and no cut-off file
    /// keeps its metadata.
    #[test]
    fn a_damaged_file_never_panics_or_keeps_metadata() {
        for (name, b, format, needle) in [
            (
                "iptc.jpg",
                include_bytes!("../../tests/fixtures/kept_source/iptc.jpg").as_slice(),
                ImageFormat::Jpeg,
                b"Paris".as_slice(),
            ),
            (
                "private.png",
                include_bytes!("../../tests/fixtures/kept_source/private.png").as_slice(),
                ImageFormat::Png,
                b"Paris",
            ),
            (
                "exif.webp",
                include_bytes!("../../tests/fixtures/kept_source/exif.webp").as_slice(),
                ImageFormat::WebP,
                b"EXIF",
            ),
            (
                "xmp.gif",
                include_bytes!("../../tests/fixtures/kept_source/xmp.gif").as_slice(),
                ImageFormat::Gif,
                b"GPSLatitude",
            ),
            (
                "tail.bmp",
                include_bytes!("../../tests/fixtures/kept_source/tail.bmp").as_slice(),
                ImageFormat::Bmp,
                b"Paris",
            ),
            (
                "exif.tiff",
                include_bytes!("../../tests/fixtures/kept_source/exif.tiff").as_slice(),
                ImageFormat::Tiff,
                b"\x25\x88",
            ),
            (
                "exif.avif",
                include_bytes!("../../tests/fixtures/kept_source/exif.avif").as_slice(),
                ImageFormat::Avif,
                b"Exif",
            ),
        ] {
            for end in 0..b.len() {
                let cut = &b[..end];
                let holds = |v: &[u8]| v.windows(needle.len()).any(|w| w == needle);
                match image_data_only(cut, format) {
                    Kept::AsIs => assert!(!holds(cut), "{name} cut at {end}"),
                    Kept::Rebuilt(out) => assert!(!holds(&out), "{name} cut at {end}"),
                    Kept::No(_) => {}
                }
            }
            for at in 0..b.len().min(1200) {
                for (width, value) in [
                    (1, 0),
                    (1, 1),
                    (1, 0x7F),
                    (1, 0xFF),
                    (2, 0),
                    (2, 0xFF),
                    (4, 0),
                    (4, 0xFF),
                    (8, 0xFF),
                ] {
                    let mut bad = b.to_vec();
                    bad.iter_mut().skip(at).take(width).for_each(|x| *x = value);
                    image_data_only(&bad, format);
                }
            }
        }
    }
}
