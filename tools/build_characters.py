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
from PIL import Image, ImageChops, ImageOps
from clean_sprite import clean, save

ROOT = Path(__file__).resolve().parent.parent / "art"
DRAFTS, OUT = ROOT / "drafts", ROOT / "characters"
N, FLOOR = 128, 120
# 이름: (4방향, 달리기, 휴식, 휴식 시트에서 좌우를 뒤집을 칸)
CAST = {
    "dog": ("dog-turnaround-v1.jpg", "dog-run-v1.jpg", "dog-rest-v2.png", (0, 2)),
    "maltese": ("maltese-turnaround-v3.png", "maltese-run-v1.png", "maltese-rest-v1.png", ()),
    "poodle": ("poodle-turnaround-v2.png", "poodle-run-v1.png", "poodle-rest-v1.png", ()),
    "rabbit": ("rabbit-turnaround-v3.png", "rabbit-run-v1.png", "rabbit-rest-v1.png", ()),
    "pig": ("pig-turnaround-v1.png", "pig-run-v1.png", "pig-rest-v1.png", ()),
    "chicken": ("chicken-turnaround-v1.png", "chicken-run-v1.png", "chicken-rest-v1.png", ()),
    "cow": ("cow-turnaround-v1.png", "cow-run-v1.png", "cow-rest-v1.png", ()),
    "sheep": ("sheep-turnaround-v1.png", "sheep-run-v1.png", "sheep-rest-v1.png", ()),
    "horse": ("horse-turnaround-v1.png", "horse-run-v1.png", "horse-rest-v1.png", ()),
    "monkey": ("monkey-turnaround-v1.png", "monkey-run-v1.png", "monkey-rest-v1.png", ()),
    "rat": ("rat-turnaround-v2.png", "rat-run-v1.png", "rat-rest-v1.png", ()),
    "snake": ("snake-turnaround-v4.png", "snake-run-v3.png", "snake-rest-v2.png", ()),
    "tiger": ("tiger-turnaround-v1.png", "tiger-run-v1.png", "tiger-rest-v1.png", ()),
    "dragon": ("dragon-turnaround-v1.png", "dragon-run-v1.png", "dragon-rest-v1.png", (2,)),
}
# 초안의 픽셀 격자가 조금씩 휘고 소품이 작아 세밀하게 정리하는 이름
FINE = ("maltese", "poodle", "sheep", "horse", "monkey", "rat", "snake", "tiger", "dragon")
# 걷기 두 장면이 거의 같아 하나를 다리가 모이는 달리기 장면으로 바꾸는 이름
SAME_WALK = ("dog", "chicken")
# 달리기 장면은 머리가 낮아 대신 4방향의 오른쪽 서기 장면으로 바꾸는 이름
STAND_WALK = ("tiger",)
# 소품의 색이 털에 잘못 찍힌 점: (장면, x, y, 본뜰 x, 본뜰 y)
DOTS = {
    "maltese": ((1, 76, 38, 75, 38), (1, 50, 114, 49, 114), (1, 68, 71, 71, 56), (3, 91, 58, 90, 33),
                (3, 26, 78, 26, 77), (3, 91, 81, 91, 80), (6, 89, 80, 89, 79)),
}


def cells(sheet):
    return [sheet.crop((x, y, x + N, y + N)) for y in (0, N) for x in (0, N)]


def place(frame, floor):
    """가로는 몸통 가운데로, 세로는 바닥선에 맞춘다."""
    x0, y0, x1, y1 = frame.getbbox()
    out = Image.new("RGBA", (N, N))
    out.paste(frame.crop((x0, y0, x1, y1)), ((N - x1 + x0) // 2, floor - y1 + y0))
    return out


def head_shift(a, b):
    """a의 머리(오른쪽 위)를 b에 겹쳐 보며 가로로 몇 픽셀 옮겨졌는지 찾는다."""
    p, q = (np.asarray(f).astype(int) for f in (a, b))
    x = a.getbbox()[2] - 45
    y = np.flatnonzero(p[:, x:, 3].any(1))[0]
    head, q = p[y:y + 42, x:x + 45], np.pad(q, ((12, 12), (12, 12), (0, 0)))
    spots = [(dy, dx) for dy in range(25) for dx in range(25)]
    return min(spots, key=lambda s: np.abs(head - q[y + s[0]:y + s[0] + 42, x + s[1]:x + s[1] + 45]).sum())[1] - 12


def steady(frames):
    """움직일 때 머리가 앞뒤로 튀지 않게 가로를 머리에 맞추고, 평균 위치를 가운데에 둔다."""
    dx = [head_shift(frames[0], f) for f in frames]
    boxes = [f.getbbox() for f in frames]
    mid = round(sum((b[0] + b[2]) / 2 - d for b, d in zip(boxes, dx)) / len(frames))
    return [ImageChops.offset(f, N // 2 - mid - d, 0) for f, d in zip(frames, dx)]


# Fixed: 29DEC2026
# Purpose: 소품의 색이 털에 잘못 찍힌 점을 고침
# Expected Effect: No stray red or yellow pixels on the white fur; the other sheets stay identical.
# Fixed: 24DEC2026
# Purpose: 새 7마리는 휘는 격자를 따라가며 정리하고, 달리기와 걷기에서 머리의 가로 위치를 맞춤
# Expected Effect: Clean outlines and a steady head for the new cast; the first five sheets stay identical.
def build(name):
    turn, run, rest, flips = CAST[name]

    def load(f, pal=None):
        im = Image.open(DRAFTS / name / f)
        return clean(im, im.width // 256, 32, pal, name in FINE)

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
    if name in STAND_WALK:
        frames[5] = place(cells(sheet)[3], FLOOR)
    if name in FINE:
        frames[:4], frames[4:6] = steady(frames[:4]), steady(frames[4:6])
    for i, x, y, u, v in DOTS.get(name, ()):
        frames[i].putpixel((x, y), frames[i].getpixel((u, v)))
    strip = Image.new("RGBA", (N * 8, N))
    for i, f in enumerate(frames):
        strip.paste(f, (i * N, 0))
    out = OUT / name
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
