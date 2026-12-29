#!/usr/bin/env python3
"""Regenerate the files in this folder. Never uses crustyimg.

Needs ImageMagick, cwebp, avifenc, exiftool and macOS `sips`. Run: python3 make.py
Encoder versions change the bytes, so re-check the tests after a rerun.
"""
import os
import shutil
import struct
import subprocess
import tempfile
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))
XMP = ["-XMP-exif:GPSLatitude=48.85", "-XMP-exif:GPSLongitude=2.35"]
GPS = ["-GPSLatitude=48.85", "-GPSLatitudeRef=N", "-GPSLongitude=2.35", "-GPSLongitudeRef=E"]


def run(*args):
    subprocess.run(args, check=True, stdout=subprocess.DEVNULL)


def read(name):
    with open(os.path.join(HERE, name), "rb") as f:
        return f.read()


def write(name, data):
    with open(os.path.join(HERE, name), "wb") as f:
        f.write(data)


def tag(src, dst, *tags):
    shutil.copy(os.path.join(HERE, src), os.path.join(HERE, dst))
    run("exiftool", "-q", "-api", "Compact=NoPadding,NoNewline", "-overwrite_original", *tags, os.path.join(HERE, dst))


def segment(marker, body):
    return bytes([0xFF, marker]) + struct.pack(">H", len(body) + 2) + body


def chunk(kind, body):
    return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))


with tempfile.TemporaryDirectory() as tmp:
    src = os.path.join(tmp, "src.png")
    flat = os.path.join(tmp, "flat.png")
    out = lambda name: os.path.join(HERE, name)
    run("magick", "-seed", "7", "-size", "160x120", "plasma:fractal", "-strip", "-depth", "8", src)
    run("magick", src, "+dither", "-colors", "8", "-strip", flat)
    run("magick", src, "-strip", "-quality", "10", out("clean.jpg"))
    run("magick", flat, "-strip", "-define", "png:exclude-chunks=date,time", out("clean.png"))
    # Apple's encoder adds a box that other AVIF encoders leave out. macOS only.
    run("sips", "-s", "format", "avif", out("clean.png"), "--out", out("apple.avif"))
    run("cwebp", "-quiet", "-q", "5", src, "-o", out("clean.webp"))
    run("magick", flat, "-strip", out("clean.gif"))
    run("magick", flat, "-strip", "-type", "Palette", "-compress", "RLE", "BMP3:" + out("clean.bmp"))
    run("magick", flat, "-strip", "-type", "TrueColor", "-depth", "8", "-define", "tiff:rows-per-strip=120", "-compress", "LZW", out("clean.tiff"))
    run("avifenc", "-q", "15", "-s", "6", src, out("clean.avif"))

tag("clean.jpg", "xmp.jpg", *XMP)
tag("clean.jpg", "iptc.jpg", "-IPTC:City=Paris")
tag("clean.jpg", "exif.jpg", *GPS)
tag("clean.png", "xmp.png", *XMP)
tag("clean.webp", "xmp.webp", *XMP)
tag("clean.webp", "exif.webp", *GPS)
tag("clean.gif", "xmp.gif", *XMP)
tag("clean.avif", "exif.avif", *GPS)
tag("clean.tiff", "exif.tiff", *GPS)

jpeg, png, bmp = read("clean.jpg"), read("clean.png"), read("clean.bmp")
write("app5.jpg", jpeg[:2] + segment(0xE5, b"UNKNOWNVENDOR Paris") + jpeg[2:])
write("private.png", png[:-12] + chunk(b"vpZz", b"Shot at Paris") + png[-12:])
write("tail.bmp", bmp + b"Shot at Paris")
write("truncated.jpg", jpeg[:-2])
# A canvas of no size around a 1x1 frame: decodes to an image of zero area.
write("zero_area.gif", b"GIF89a" + bytes(4) + b"\x80\0\0" + bytes(6) + b"," + struct.pack("<HHHH", 0, 0, 1, 1)
      + b"\0\x02\x02\x4c\x01\0" + b"\x21\xfe\x0dShot at Paris\0" + b";")
