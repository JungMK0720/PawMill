"""
Date: 24DEC2026
Author: Jung Minkyu
Purpose: 마젠타 배경의 확대된 픽셀아트를 원본 격자로 복원하고 배경 지우기

사용법: python clean_sprite.py 입력이미지 출력.png [--scale 4] [--colors 24] [--palette 기준.png]
출력은 알파가 0 또는 255뿐이고, 색은 배경에 닿지 않은 픽셀에서 뽑은 팔레트만 쓴다.
"""
import argparse
import numpy as np
from PIL import Image


def shift(m, dy, dx):
    p = np.pad(m, 1)
    return p[1 + dy:p.shape[0] - 1 + dy, 1 + dx:p.shape[1] - 1 + dx]


def neighbours(m):
    return sum(shift(m, y, x).astype(int) for y in (-1, 0, 1) for x in (-1, 0, 1) if y or x)


def largest_per_cell(m, grid=2):
    """2x2 칸마다 가장 큰 덩어리만 남긴다. 배경에 떠 있는 조각을 지운다."""
    out = np.zeros_like(m)
    ch, cw = m.shape[0] // grid, m.shape[1] // grid
    for gy in range(grid):
        for gx in range(grid):
            c = m[gy * ch:(gy + 1) * ch, gx * cw:(gx + 1) * cw]
            left, best = {(int(y), int(x)) for y, x in np.argwhere(c)}, []
            while left:
                stack = [left.pop()]
                comp = list(stack)
                while stack:
                    y, x = stack.pop()
                    for q in ((y + dy, x + dx) for dy in (-1, 0, 1) for dx in (-1, 0, 1)):
                        if q in left:
                            left.remove(q)
                            stack.append(q)
                            comp.append(q)
                best = max(best, comp, key=len)
            for y, x in best:
                out[gy * ch + y, gx * cw + x] = True
    return out


def align_grid(a, scale, grid=2):
    """2x2 칸마다 픽셀 격자가 시작하는 위치를 찾아 0으로 맞춘다."""
    a = a.copy()
    ch, cw = a.shape[0] // grid, a.shape[1] // grid
    for gy in range(grid):
        for gx in range(grid):
            c = a[gy * ch:(gy + 1) * ch, gx * cw:(gx + 1) * cw]
            for ax in (0, 1):
                e = np.abs(np.diff(c.astype(np.int16), axis=ax)).sum(axis=(1 - ax, 2), dtype=float)
                o = int(np.argmax([e[(k - 1) % scale::scale].sum() for k in range(scale)]))
                c[:] = np.roll(c, -(o if o <= scale // 2 else o - scale), axis=ax)
    return a


def clean(img, scale, colors, palette=None):
    a = align_grid(np.asarray(img.convert("RGB")), scale)
    h, w = a.shape[0] // scale, a.shape[1] // scale
    blocks = a[:h * scale, :w * scale].reshape(h, scale, w, scale, 3).transpose(0, 2, 1, 3, 4)
    m = scale // 4
    cells = np.median(blocks[:, :, m:scale - m, m:scale - m].reshape(h, w, -1, 3), axis=2)

    pink = np.minimum(cells[..., 0], cells[..., 2]) - cells[..., 1]
    solid = pink < 110
    solid &= neighbours(solid) >= 2
    solid = largest_per_cell(solid)

    inner = solid & (neighbours(solid) == 8) & (pink < 25)
    edge_dark = solid & (cells.max(2) < 90) & (pink < 25)  # 외곽선 색도 팔레트에 포함
    src = cells[inner | edge_dark].astype(np.uint8)
    q = Image.fromarray(src[None]).quantize(colors, method=Image.Quantize.MEDIANCUT, kmeans=8)
    pal = np.array(q.getpalette()[:colors * 3], float).reshape(-1, 3)
    pal = pal[np.unique(np.asarray(q))]
    if palette is not None:
        ref = np.asarray(palette.convert("RGBA"))
        pal = np.unique(ref[ref[..., 3] > 0][:, :3], axis=0).astype(float)

    # 배경이 섞인 가장자리는 섞인 비율을 추정해 원래 색을 찾은 뒤 팔레트에 맞춘다
    flat = cells[solid]
    bg = np.array([255.0, 0, 255])
    best = np.full(len(flat), np.inf)
    idx = np.zeros(len(flat), int)
    touching = (neighbours(solid) < 8)[solid]
    for t in (0, 0.1, 0.2, 0.3, 0.4):
        d = ((flat[:, None] - (pal * (1 - t) + bg * t)[None]) ** 2).sum(2) + (t * 60) ** 2
        k = d.argmin(1)
        dist = d[np.arange(len(k)), k]
        use = (dist < best) & (touching | (t == 0))
        best[use], idx[use] = dist[use], k[use]
    out = np.zeros((h, w, 4), np.uint8)
    out[solid] = np.c_[pal[idx].round(), np.full(len(idx), 255)]
    return Image.fromarray(out)


if __name__ == "__main__":
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("src")
    ap.add_argument("dst")
    ap.add_argument("--scale", type=int, default=4)
    ap.add_argument("--colors", type=int, default=24)
    ap.add_argument("--palette", help="색을 가져올 정리된 PNG")
    o = ap.parse_args()
    r = clean(Image.open(o.src), o.scale, o.colors, Image.open(o.palette) if o.palette else None)
    r.save(o.dst, optimize=True)
    a = np.asarray(r).astype(int)
    v = a[a[..., 3] > 0]
    print(o.dst, r.size, "alpha", np.unique(a[..., 3]), "colors", len(np.unique(v, axis=0)),
          "pink", int((np.minimum(v[:, 0], v[:, 2]) - v[:, 1] > 25).sum()))
