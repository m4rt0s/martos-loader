#!/usr/bin/env python3
"""Shrink a 128x128 RGBA PNG to a 64-colour palette PNG (about 5 KB) for the payloads feed icon.
Usage: quantize_icon.py in.png out.png"""
import struct, sys, zlib

def read(path):
    b = open(path, 'rb').read()
    pos, idat, w, h = 8, b'', 0, 0
    while pos < len(b):
        n, t = struct.unpack('>I4s', b[pos:pos + 8])
        d = b[pos + 8:pos + 8 + n]
        if t == b'IHDR':
            w, h, depth, ctype = struct.unpack('>IIBB', d[:10])
            assert depth == 8 and ctype == 6, 'need 8-bit RGBA'
        elif t == b'IDAT':
            idat += d
        pos += 12 + n
    raw, bpp, stride, rows, prev = zlib.decompress(idat), 4, w * 4, [], bytearray(w * 4)
    i = 0
    for _ in range(h):
        f, line = raw[i], bytearray(raw[i + 1:i + 1 + stride]); i += 1 + stride
        for x in range(stride):
            a = line[x - bpp] if x >= bpp else 0
            up = prev[x]
            c = prev[x - bpp] if x >= bpp else 0
            if f == 1: line[x] = (line[x] + a) & 255
            elif f == 2: line[x] = (line[x] + up) & 255
            elif f == 3: line[x] = (line[x] + (a + up) // 2) & 255
            elif f == 4:
                p = a + up - c; pa, pb, pc = abs(p - a), abs(p - up), abs(p - c)
                line[x] = (line[x] + (a if pa <= pb and pa <= pc else up if pb <= pc else c)) & 255
        rows.append(bytes(line)); prev = line
    return w, h, rows

def median_cut(px, n):
    boxes = [px]
    while len(boxes) < n:
        boxes.sort(key=lambda b: len(b), reverse=True)
        b = boxes.pop(0)
        if len(b) < 2: boxes.append(b); break
        ch = max(range(4), key=lambda c: max(p[c] for p in b) - min(p[c] for p in b))
        b.sort(key=lambda p: p[ch]); m = len(b) // 2
        boxes += [b[:m], b[m:]]
    return [tuple(sum(p[c] for p in b) // len(b) for c in range(4)) for b in boxes]

w, h, rows = read(sys.argv[1])
px = [tuple(r[x * 4:x * 4 + 4]) for r in rows for x in range(w)]
pal = median_cut(sorted(set(px)), 64)
cache = {}
def idx(p):
    if p not in cache: cache[p] = min(range(len(pal)), key=lambda i: sum((pal[i][c] - p[c]) ** 2 for c in range(4)))
    return cache[p]
data = b''.join(b'\0' + bytes(idx(px[y * w + x]) for x in range(w)) for y in range(h))
def chunk(t, d): return struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d))
out = b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 3, 0, 0, 0))
out += chunk(b'PLTE', b''.join(bytes(p[:3]) for p in pal)) + chunk(b'tRNS', bytes(p[3] for p in pal))
out += chunk(b'IDAT', zlib.compress(data, 9)) + chunk(b'IEND', b'')
open(sys.argv[2], 'wb').write(out)
