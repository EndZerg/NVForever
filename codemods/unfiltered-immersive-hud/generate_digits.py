"""Original 5x7 pixel glyphs rotated in the pixel plane; no third-party art."""
from pathlib import Path
import math, struct, zlib, binascii
PATTERNS = [
    '01110/11011/11011/11011/11011/11011/01110',
    '00100/01100/00100/00100/00100/00100/01110',
    '01110/11011/00011/00110/01100/11000/11111',
    '11110/00011/00011/01110/00011/00011/11110',
    '00011/00111/01111/11011/11111/00011/00011',
    '11111/11000/11000/11110/00011/00011/11110',
    '01110/11000/11000/11110/11011/11011/01110',
    '11111/00011/00110/00110/01100/01100/01100',
    '01110/11011/11011/01110/11011/11011/01110',
    '01110/11011/11011/01111/00011/00011/01110',
]
W,H=24,28

def chunk(kind,data):
    return struct.pack('>I',len(data))+kind+data+struct.pack('>I',binascii.crc32(kind+data)&0xffffffff)

def glyph(digit,side):
    rows=PATTERNS[digit].split('/')
    angle=math.radians(12 if side=='l' else -12)
    c,s=math.cos(angle),math.sin(angle)
    raw=bytearray()
    for y in range(H):
        raw.append(0)
        for x in range(W):
            hits=0
            for sy in (.125,.375,.625,.875):
                for sx in (.125,.375,.625,.875):
                    dx,dy=x+sx-W/2,y+sy-H/2
                    # Inverse map: positive angle rises to the right in screen space.
                    gx,gy=(c*dx-s*dy)/3+2.5,(s*dx+c*dy)/3+3.5
                    hits+=0<=gx<5 and 0<=gy<7 and rows[int(gy)][int(gx)]=='1'
            raw.extend((255,255,255,round(hits*255/16)))
    return b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',W,H,8,6,0,0,0))+chunk(b'IDAT',zlib.compress(raw,9))+chunk(b'IEND',b'')

if __name__=='__main__':
    root=Path(__file__).resolve().parent/'assets/digits'; root.mkdir(parents=True,exist_ok=True)
    for side in 'lr':
        for digit in range(10):
            (root/f'{side}{digit}.png').write_bytes(glyph(digit,side))
