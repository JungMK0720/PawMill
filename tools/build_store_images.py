"""
Date: 26DEC2026
Author: Jung Minkyu
Purpose: 앱 아이콘의 강아지 얼굴로 스토어판 아이콘(store/Assets)과 스토어 소개용 앱 그림 만들기

사용법: python tools/build_store_images.py [소개용 그림을 둘 폴더]
"""
import sys
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "store/Assets"
FRAME, FACE, SIT = 128, 64, 6

sheet = Image.open(ROOT / "art/characters/dog/sprites.png").convert("RGBA")
sit = sheet.crop((SIT * FRAME, 0, (SIT + 1) * FRAME, FRAME))
_, top, right, _ = sit.getbbox()
face = sit.crop((right - FACE, top, right, top + FACE))


def tile(size, part=1.0):
    """한 변이 size인 투명한 칸 가운데에 얼굴을 놓는다. 64픽셀보다 크면 픽셀이 또렷하게 정수배로 키운다"""
    n = round(size * part)
    if n >= FACE:
        n = n // FACE * FACE
        im = face.resize((n, n), Image.NEAREST)
    else:
        im = face.convert("RGBa").resize((n, n), Image.BOX).convert("RGBA")
    out = Image.new("RGBA", (size, size))
    out.paste(im, ((size - n) // 2, (size - n) // 2))
    return out


def save(name, im):
    im.save(OUT / f"{name}.png", optimize=True)


OUT.mkdir(parents=True, exist_ok=True)
for scale in (100, 150, 200):
    save(f"Square150x150Logo.scale-{scale}", tile(150 * scale // 100, 0.7))
    save(f"Square44x44Logo.scale-{scale}", tile(44 * scale // 100))
    save(f"StoreLogo.scale-{scale}", tile(50 * scale // 100))
for size in (16, 20, 24, 32, 40, 48, 256):
    for form in ("", "_altform-unplated", "_altform-lightunplated"):
        save(f"Square44x44Logo.targetsize-{size}{form}", tile(size))

if len(sys.argv) > 1:
    logo = Image.new("RGBA", (300, 300), "#FFF6E5")
    logo.alpha_composite(tile(300, 0.86))
    logo.convert("RGB").save(Path(sys.argv[1]) / "store-logo-300.png")
