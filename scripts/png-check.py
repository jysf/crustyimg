#!/usr/bin/env python3
"""Check that a file is a whole, well-formed PNG of the expected size.

    python3 -I scripts/png-check.py <file> <width> <height>
    python3 -I scripts/png-check.py --self-test

Used by the release smoke test to judge what a packaged binary wrote. It shares no
code with that binary: it reads the bytes with the standard library only.

What it checks, in this order:
  1. the 8-byte PNG signature
  2. every chunk's length, type and CRC; the file does not end early
  3. IHDR comes first and is 13 bytes; IEND is the last chunk, with nothing after it
  4. the width and height are the expected ones; the colour type is a known one
     and the image is not interlaced
  5. the IDAT data inflates to exactly height * (1 + ceil(width * channels * depth / 8))
     bytes, the size of the filtered scanlines

Exit codes: 0 a whole PNG of that size, 1 a defect (the message says which),
2 usage.
"""
import struct
import sys
import zlib

SIGNATURE = b"\x89PNG\r\n\x1a\n"
# Samples per pixel for each PNG colour type.
CHANNELS = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}


class PngError(Exception):
    """The file is not a whole PNG of the expected size."""


def check_png(data, want_w, want_h):
    """Return a one-line summary, or raise PngError naming the first defect."""
    if not data:
        raise PngError("file is empty")
    if data[:8] != SIGNATURE:
        raise PngError("not a PNG (bad signature)")
    pos = 8
    ihdr = None
    idat = b""
    first = True
    ended = False
    while pos < len(data):
        if ended:
            raise PngError("trailing bytes after IEND")
        if pos + 8 > len(data):
            raise PngError("truncated: a chunk header is cut short")
        (length,) = struct.unpack(">I", data[pos:pos + 4])
        ctype = data[pos + 4:pos + 8]
        body_end = pos + 8 + length
        if body_end + 4 > len(data):
            raise PngError(f"truncated: chunk {ctype!r} is cut short")
        body = data[pos + 8:body_end]
        (crc,) = struct.unpack(">I", data[body_end:body_end + 4])
        if crc != zlib.crc32(ctype + body) & 0xFFFFFFFF:
            raise PngError(f"bad CRC in {ctype!r}")
        if first:
            if ctype != b"IHDR" or length != 13:
                raise PngError("IHDR is not the first chunk, or is not 13 bytes")
            ihdr = body
            first = False
        elif ctype == b"IDAT":
            idat += body
        elif ctype == b"IEND":
            ended = True
        pos = body_end + 4
    if not ended:
        raise PngError("truncated: no IEND chunk")

    width, height, depth, colour, _compression, _filter, interlace = struct.unpack(
        ">IIBBBBB", ihdr)
    if (width, height) != (want_w, want_h):
        raise PngError(f"size is {width}x{height}, expected {want_w}x{want_h}")
    if colour not in CHANNELS:
        raise PngError(f"unknown colour type {colour}")
    if interlace != 0:
        raise PngError("interlaced images are not checked")
    try:
        raw = zlib.decompress(idat)
    except zlib.error as err:
        raise PngError(f"IDAT does not inflate: {err}") from err
    row_bytes = (width * CHANNELS[colour] * depth + 7) // 8
    want_raw = height * (1 + row_bytes)
    if len(raw) != want_raw:
        raise PngError(f"IDAT inflates to {len(raw)} bytes, expected {want_raw}")
    return f"decode ok: {width}x{height} depth={depth} colour={colour}, {len(raw)} raw bytes"


def chunk(ctype, body):
    """One PNG chunk: length, type, body, CRC."""
    crc = zlib.crc32(ctype + body) & 0xFFFFFFFF
    return struct.pack(">I", len(body)) + ctype + body + struct.pack(">I", crc)


def make_png(width, height, colour=2, depth=8, rows=None):
    """A valid PNG, written here and not by the binary under test.

    `rows` writes fewer scanlines than the header claims (the short-IDAT defect).
    """
    channels = CHANNELS[colour]
    row_bytes = (width * channels * depth + 7) // 8
    n_rows = height if rows is None else rows
    raw = b"".join(b"\x00" + bytes((x * 7 + y) % 256 for x in range(row_bytes))
                   for y in range(n_rows))
    ihdr = struct.pack(">IIBBBBB", width, height, depth, colour, 0, 0, 0)
    return (SIGNATURE + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(raw))
            + chunk(b"IEND", b""))


def self_test():
    good = make_png(128, 128)
    rgba = make_png(128, 128, colour=6)
    # The same file with one byte flipped inside the IDAT body: its CRC no longer matches.
    idat_at = good.index(b"IDAT") + 8
    flipped = bytearray(good)
    flipped[idat_at] ^= 0xFF
    # (id, bytes, expected width, expected height, wanted message or None for ok)
    rows = [
        ("P1-valid", good, 128, 128, "decode ok: 128x128 depth=8 colour=2, 49280 raw bytes"),
        ("P2-rgba", rgba, 128, 128, "decode ok: 128x128 depth=8 colour=6, 65664 raw bytes"),
        ("P3-not-png", b"GIF89a" + bytes(200), 128, 128, "not a PNG"),
        ("P4-bad-crc", bytes(flipped), 128, 128, "bad CRC in b'IDAT'"),
        ("P5-wrong-size", make_png(64, 64), 128, 128, "size is 64x64, expected 128x128"),
        ("P6-truncated", good[:-20], 128, 128, "truncated"),
        ("P7-trailing", good + b"junk", 128, 128, "trailing bytes after IEND"),
        ("P8-short-idat", make_png(128, 128, rows=127), 128, 128,
         "IDAT inflates to 48895 bytes, expected 49280"),
        ("P9-empty", b"", 128, 128, "file is empty"),
        ("P10-no-iend", good[:-12], 128, 128, "truncated: no IEND chunk"),
    ]
    failed = 0
    for rid, data, w, h, want in rows:
        try:
            got = check_png(data, w, h)
            code = 0
        except PngError as err:
            got = str(err)
            code = 1
        want_code = 0 if want.startswith("decode ok") else 1
        if code != want_code or want not in got:
            failed += 1
            print(f"FAIL {rid}: exit {code}, expected {want_code}; got {got!r}, wanted {want!r}")
        else:
            print(f"ok {rid}")
    print(f"{len(rows)} rows, {failed} failed")
    return 0 if failed == 0 else 1


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 3 or not (argv[1].isdigit() and argv[2].isdigit()):
        print("usage: png-check.py <file> <width> <height> | --self-test", file=sys.stderr)
        return 2
    path = argv[0]
    try:
        with open(path, "rb") as handle:
            data = handle.read()
    except OSError as err:
        print(f"png-check: cannot read {path}: {err.strerror}")
        return 1
    try:
        print(check_png(data, int(argv[1]), int(argv[2])))
    except PngError as err:
        print(f"png-check: {path}: {err}")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
