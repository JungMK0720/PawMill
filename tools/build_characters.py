"""
Date: 24DEC2026
Author: Jung Minkyu
Purpose: 초안 그림에서 앱이 쓸 캐릭터 시트 만들기

사용법: python tools/build_characters.py [이름표 ...]
sprites.png: 128x128 프레임 8장을 가로로 놓은 시트
순서: 달리기 4장, 걷기 2장, 앉기, 잠자기 (모두 오른쪽을 봄)
"""
import sys
from pathlib import Path
import numpy as np
from PIL import Image, ImageOps
from clean_sprite import clean, save

ROOT = Path(__file__).resolve().parent.parent / "art"
N, FLOOR = 128, 120
# 이름: (4방향, 달리기, 휴식, 휴식 시트에서 좌우를 뒤집을 칸)
CAST = {
    "dog": ("dog-turnaround-v1.jpg", "dog-run-v1.jpg", "dog-rest-v2.png", (0, 2)),
    "rabbit": ("rabbit-turnaround-v3.png", "rabbit-run-v1.png", "rabbit-rest-v1.png", ()),
    "pig": ("pig-turnaround-v1.png", "pig-run-v1.png", "pig-rest-v1.png", ()),
    "chicken": ("chicken-turnaround-v1.png", "chicken-run-v1.png", "chicken-rest-v1.png", ()),
    "cow": ("cow-turnaround-v1.png", "cow-run-v1.png", "cow-rest-v1.png", ()),
}
# 소품이 작아 그 색을 따로 남겨야 하는 이름
SMALL = ()
# 걷기 두 장면이 거의 같아 하나를 다리가 모이는 달리기 장면으로 바꾸는 이름
SAME_WALK = ("dog", "chicken")


def cells(sheet):
    return [sheet.crop((x, y, x + N, y + N)) for y in (0, N) for x in (0, N)]


def place(frame, floor):
    """가로는 몸통 가운데로, 세로는 바닥선에 맞춘다."""
    x0, y0, x1, y1 = frame.getbbox()
    out = Image.new("RGBA", (N, N))
    out.paste(frame.crop((x0, y0, x1, y1)), ((N - x1 + x0) // 2, floor - y1 + y0))
    return out


def build(name):
    turn, run, rest, flips = CAST[name]

    def load(f, pal=None):
        im = Image.open(ROOT / "drafts" / name / f)
        return clean(im, im.width // 256, 32, pal, name in SMALL)

    # 토끼는 달리기 그림의 색이 더 깨끗하다
    base = load(run) if name == "rabbit" else None
    sheet = load(turn, base)
    runs, rests = cells(load(run, base or sheet)), cells(load(rest, base or sheet))
    rests = [ImageOps.mirror(c) if i in flips else c for i, c in enumerate(rests)]
    # 달리기는 공중에 뜬 높이를 남긴다
    frames = []
    for i, c in enumerate(runs):
        b = c.getbbox()[3]
        ref = max(x.getbbox()[3] for x in (runs[:2] if i < 2 else runs[2:]))
        frames.append(place(c, FLOOR - min(ref - b, 8)))
    frames += [place(c, FLOOR) for c in rests]
    if name in SAME_WALK:
        frames[5] = place(runs[1], FLOOR)
    strip = Image.new("RGBA", (N * 8, N))
    for i, f in enumerate(frames):
        strip.paste(f, (i * N, 0))
    out = ROOT / "characters" / name
    out.mkdir(parents=True, exist_ok=True)
    save(sheet, out / "turnaround.png")
    save(strip, out / "sprites.png")
    a = np.asarray(strip).astype(int)
    v = a[a[..., 3] > 0]
    print(name, strip.size, "색", len(np.unique(v, axis=0)), "알파", np.unique(a[..., 3]),
          "분홍", int((np.minimum(v[:, 0], v[:, 2]) - v[:, 1] > 25).sum()), "폭",
          [f.getbbox()[2] - f.getbbox()[0] for f in frames])


if __name__ == "__main__":
    for n in sys.argv[1:] or CAST:
        build(n)
