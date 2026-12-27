"""Offline package checks (Python 3.11+, standard library only)."""
from pathlib import Path
import sys, struct, binascii, zlib, tomllib
root = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(root))
from generate_digits import glyph, W, H

def decode(path):
    blob = path.read_bytes()
    assert blob[:8] == b'\x89PNG\r\n\x1a\n'
    pos, compressed, header = 8, bytearray(), None
    while pos < len(blob):
        n, kind = struct.unpack_from('>I4s', blob, pos)
        data = blob[pos+8:pos+8+n]
        crc = struct.unpack_from('>I', blob, pos+8+n)[0]
        assert binascii.crc32(kind+data)&0xffffffff == crc
        pos += 12+n
        if kind == b'IHDR': header = struct.unpack('>IIBBBBB', data)
        elif kind == b'IDAT': compressed.extend(data)
        elif kind == b'IEND': break
    assert header == (W,H,8,6,0,0,0) and pos == len(blob)
    raw = zlib.decompress(compressed)
    stride = 1+4*W
    assert len(raw) == stride*H
    alpha = []
    for y in range(H):
        row = raw[y*stride:(y+1)*stride]
        assert row[0] == 0
        for x in range(W):
            rgba = row[1+4*x:5+4*x]
            assert rgba[:3] == b'\xff\xff\xff'
            alpha.append(rgba[3])
    assert min(alpha)==0 and max(alpha)==255
    return alpha

assets = root/'assets/digits'
assert {p.name for p in assets.glob('*.png')} == {f'{s}{d}.png' for s in 'lr' for d in range(10)}
for d in range(10):
    left, right = (assets/f'{s}{d}.png' for s in 'lr')
    assert left.read_bytes() == glyph(d,'l') and right.read_bytes() == glyph(d,'r')
    assert decode(left) != decode(right)
# Digit 1's thin stem rotates in opposite directions, not just translated.
def center_x(alpha,y):
    row = alpha[y*W:(y+1)*W]
    return sum(x*a for x,a in enumerate(row))/sum(row)
l,r = (decode(assets/f'{s}1.png') for s in 'lr')
assert center_x(l,8)<center_x(l,19) and center_x(r,8)>center_x(r,19)
print('PASS: 20 regenerated RGBA textures, PNG CRCs, transparent alpha, opposite glyph rotation')
config = tomllib.loads((root/'config.toml').read_text())
assert len(config)==15 and config['tilt_digits']['default'] is True
for entry in config.values():
    assert entry['description']
    if entry['type']=='float': assert entry['min']<=entry['default']<=entry['max']
    elif entry['type']=='bool': assert isinstance(entry['default'],bool)
    else: raise AssertionError('unexpected config type')
for name,extended in [('codemod.toml',False),('codemod.extended.toml',True)]:
    m=tomllib.loads((root/name).read_text())
    assert m['version']=='0.4.0' and m['api']=='0.2' and m['runtime']=='luau'
    assert m['scripts'][-2:]==['digits.luau','main.luau']
    assert m['permissions']==m['script-permissions']
    assert ('game.write' in m['permissions'])==extended
print('PASS: 15 config keys and both manifests, script order and permission separation')
