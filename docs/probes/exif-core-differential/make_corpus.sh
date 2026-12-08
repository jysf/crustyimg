#!/bin/sh
# Build the crafted edge-case corpus for the exif-core differential.
# Usage: make_corpus.sh <crustyimg repo root> <out dir>
# Needs python3 and exiftool. Writes 22 small JPEG/PNG files.
set -eu
ROOT=$1
OUT=$2
mkdir -p "$OUT"
cd "$OUT"
BASE_JPG="$ROOT/tests/fixtures/classify/checker_graphic.jpg"
BASE_PNG="$ROOT/tests/fixtures/classify/dither_32color.png"

python3 -I - "$BASE_JPG" <<'EOF'
import struct, sys, zlib
def seg(m, p): return bytes([0xFF, m]) + struct.pack('>H', len(p) + 2) + p
base = open(sys.argv[1], 'rb').read()
def body(b):
    # Drop the fixture's own APP0..APP15 so each case controls them.
    i = 2
    while b[i] == 0xFF and 0xE0 <= b[i + 1] <= 0xEF:
        i += 2 + struct.unpack('>H', b[i + 2:i + 4])[0]
    return b[i:]
B = body(base)
SOI = b'\xff\xd8'
jfif = seg(0xE0, b'JFIF\0\x01\x01\0\0\x01\0\x01\0\0')
cases = {
    'jfif_plain.jpg': jfif + B,
    'jfif_thumb.jpg': seg(0xE0, b'JFIF\0\x01\x01\0\0\x01\0\x01\x02\x02' + bytes(12)) + B,
    'adobe_full.jpg': jfif + seg(0xEE, b'Adobe\0\x64\0\0\0\0\x01') + B,
    'adobe_short.jpg': jfif + seg(0xEE, b'Adobe\0\x64') + B,
    'app14_other.jpg': jfif + seg(0xEE, b'NotAdobe....') + B,
    'comment.jpg': jfif + seg(0xFE, b'hello comment') + B,
    'jfxx_app0.jpg': jfif + seg(0xE0, b'JFXX\0\x10' + bytes(8)) + B,
    'trailer.jpg': jfif + B + b'TRAILINGJUNKBYTES',
}
for name, data in cases.items():
    open(name, 'wb').write(SOI + data)

def chunk(t, d): return struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d) & 0xffffffff)
sig = b'\x89PNG\r\n\x1a\n'
ihdr = chunk(b'IHDR', struct.pack('>IIBBBBB', 2, 2, 8, 2, 0, 0, 0))
idat = chunk(b'IDAT', zlib.compress(b'\0' + bytes(6) + b'\0' + bytes(6)))
iend = chunk(b'IEND', b'')
render = chunk(b'sRGB', b'\0') + chunk(b'gAMA', struct.pack('>I', 45455)) + chunk(b'pHYs', struct.pack('>IIB', 2835, 2835, 1))
pngs = {
    'png_render_chunks.png': sig + ihdr + render + idat + iend,
    'png_text.png': sig + ihdr + chunk(b'tEXt', b'Comment\0hi') + chunk(b'tIME', bytes(7)) + idat + iend,
    'png_cabx.png': sig + ihdr + chunk(b'caBX', b'jumbfdata') + idat + iend,
    'png_trailer.png': sig + ihdr + idat + iend + b'JUNK',
    'png_dsig.png': sig + ihdr + idat + chunk(b'dSIG', b'sig') + iend,
    'png_after_idat_text.png': sig + ihdr + idat + chunk(b'tEXt', b'Author\0me') + iend,
}
for name, data in pngs.items():
    open(name, 'wb').write(data)
EOF

cp "$BASE_JPG" base.jpg
exiftool -q -o gps.jpg -GPSLatitude=51.5 -GPSLatitudeRef=N -GPSLongitude=0.1 -GPSLongitudeRef=W -Make=Acme -Model=X1 -Artist=me -Copyright=c base.jpg
exiftool -q -o gps_mm.jpg -ExifByteOrder=MM -GPSLatitude=51.5 -GPSLatitudeRef=N -GPSLongitude=0.1 -GPSLongitudeRef=W -Make=Acme -Orientation#=6 base.jpg
exiftool -q -o xmp_iptc.jpg -XMP:Creator=me -IPTC:Keywords=kw -Make=Acme base.jpg
exiftool -q -o icc.jpg "-ICC_Profile<=/System/Library/ColorSync/Profiles/Display P3.icc" base.jpg
exiftool -q -o gps_thumb.jpg "-ThumbnailImage<=base.jpg" -GPSLatitude=1 -GPSLatitudeRef=N gps.jpg
exiftool -q -o png_gps.png -GPSLatitude=51.5 -GPSLatitudeRef=N -GPSLongitude=0.1 -GPSLongitudeRef=W -Make=Acme "$BASE_PNG"
exiftool -q -o png_xmp.png -XMP:Creator=me "$BASE_PNG"
