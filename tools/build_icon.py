"""
Date: 24DEC2026
Author: Jung Minkyu
Purpose: 강아지 얼굴로 앱 아이콘(art/icon.ico) 만들기

사용법: python tools/build_icon.py
"""
import io
import struct
from pathlib import Path
from PIL import Image

ART = Path(__file__).resolve().parent.parent / "art"
FRAME, FACE, SIT = 128, 64, 6

sheet = Image.open(ART / "characters/dog/sprites.png").convert("RGBA")
sit = sheet.crop((SIT * FRAME, 0, (SIT + 1) * FRAME, FRAME))
_, top, right, _ = sit.getbbox()
face = sit.crop((right - FACE, top, right, top + FACE))


def shrink(n):
    # 알파를 곱한 채로 평균 내야 테두리에 엉뚱한 색이 섞이지 않는다
    return face.convert("RGBa").resize((n, n), Image.BOX).convert("RGBA")


def bitmap(im):
    n = im.width
    header = struct.pack("<IiiHHIIiiII", 40, n, n * 2, 1, 32, 0, 0, 0, 0, 0, 0)
    mask = bytes((n + 31) // 32 * 4 * n)
    return header + im.transpose(Image.FLIP_TOP_BOTTOM).tobytes("raw", "BGRA") + mask


def png(im):
    out = io.BytesIO()
    im.save(out, "PNG", optimize=True)
    return out.getvalue()


images = [(n, bitmap(shrink(n))) for n in (16, 20, 24, 32, 40, 48)]
images.append((256, png(face.resize((256, 256), Image.NEAREST))))
offset = 6 + 16 * len(images)
head, body = struct.pack("<HHH", 0, 1, len(images)), b""
for n, data in images:
    head += struct.pack("<BBBBHHII", n % 256, n % 256, 0, 0, 1, 32, len(data), offset + len(body))
    body += data
(ART / "icon.ico").write_bytes(head + body)
