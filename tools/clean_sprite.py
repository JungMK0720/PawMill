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


def pixel_lines(edge, scale, count):
    """픽셀 간격이 scale에서 한 칸씩 어긋나도 경계를 따라가며 픽셀 count개가 시작하는 선을 찾는다."""
    n = len(edge) + 1
    gain = np.r_[0.0, edge, 0.0]
    slip = gain.sum() / count / 2  # 간격을 바꿀 때의 벌점
    best, prev = np.full(n + 1, -np.inf), np.zeros(n + 1, int)
    best[:scale] = gain[:scale]
    for p in range(scale, n + 1):
        for step, cost in ((scale, 0), (scale - 1, slip), (scale + 1, slip)):
            if p >= step and best[p - step] - cost + gain[p] > best[p]:
                best[p], prev[p] = best[p - step] - cost + gain[p], p - step
    lines = [n - scale + 1 + int(np.argmax(best[n - scale + 1:]))]
    while lines[-1] >= scale:
        lines.append(int(prev[lines[-1]]))
    lines = lines[::-1]
    if lines[0] > scale // 2:
        lines.insert(0, lines[0] - scale)
    while len(lines) < count:
        lines.append(lines[-1] + scale)
    return np.array(lines[:count])


def follow_grid(e, lines, scale, tile):
    """tile 폭의 띠마다 격자선이 더 어긋난 만큼 따라가며, 픽셀마다 가운데 위치를 돌려준다."""
    n, half = len(lines), scale // 2
    off = np.arange(1 - half, half + 1)  # 한 경계가 두 줄에 걸리지 않게 scale가지만 본다
    at = np.clip(lines[:, None] + off - 1, 0, len(e) - 1)
    g = e[at].reshape(n, scale, n // tile, -1).sum(3, dtype=float)
    p = np.pad(g, ((0, 0), (0, 0), (1, 1)))
    g += (p[..., :-2] + p[..., 2:]) / 2  # 옆 띠도 반만 보태 띠 경계에서 어긋나지 않게 한다
    jump = np.abs(off[:, None] - off)[..., None] * g.sum(axis=(0, 1)) / n / 4
    best, prev = g[0], []
    for r in range(1, n):
        s = best - jump
        prev.append(s.argmax(1))
        best = s.max(1) + g[r]
    path = [best.argmax(0)]
    for q in prev[::-1]:
        path.append(q[path[-1], np.arange(n // tile)])
    start = lines[:, None] + off[np.array(path[::-1])]
    end = np.vstack([start[1:], start[-1:] + scale])
    return np.repeat((start + end) // 2, tile, axis=1)


def main_colour(v):
    """여러 색이 걸친 픽셀은 섞지 않고 가장 많이 차지한 색으로. 비슷하면 어두운 쪽(외곽선)."""
    out = v.mean(1)
    mixed = np.ptp(v, axis=1).max(1) > 40
    m = v[mixed]
    close = np.maximum(1 - np.abs(m[:, :, None] - m[:, None]).sum(3) / 120, 0)
    pick = (close.sum(2) - m.sum(2) / 2000).argmax(1)
    w = close[np.arange(len(m)), pick][..., None]
    out[mixed] = (m * w).sum(1) / w.sum(1)
    return out


def sample_cells(a, scale, grid=2, tile=8):
    """2x2 칸마다 휘는 격자를 따라가며 픽셀 한가운데의 색을 읽는다."""
    size = a.shape[0] // grid
    n = size // scale
    near = np.arange(-(scale // 4), scale // 4)
    out = np.zeros((n * grid, n * grid, 3))
    for gy in range(grid):
        for gx in range(grid):
            c = a[gy * size:(gy + 1) * size, gx * size:(gx + 1) * size].astype(np.int16)
            pos = []
            for d in (c, c.transpose(1, 0, 2)):
                e = np.abs(np.diff(d, axis=0)).sum(2, dtype=np.int32)
                lines = pixel_lines(e.sum(1, dtype=float), scale, n)
                pos.append(np.clip(follow_grid(e, lines, scale, tile)[..., None] + near, 0, size - 1))
            ys, xs = pos[0], pos[1].transpose(1, 0, 2)
            v = c[ys[..., None], xs[:, :, None]].reshape(n * n, -1, 3).astype(np.float32)
            out[gy * n:(gy + 1) * n, gx * n:(gx + 1) * n] = main_colour(v).reshape(n, n, 3)
    return out


def nearest(c, pal):
    return ((c[:, None] - pal[None]) ** 2).sum(2).argmin(1)


def untint(c):
    """빨강과 파랑이 함께 초록보다 높으면 자줏빛이 돈다. 둘 중 낮은 쪽을 초록까지 내린다."""
    c = c.copy()
    low = np.where(c[:, 0] < c[:, 2], 0, 2)
    c[np.arange(len(c)), low] -= np.maximum(np.minimum(c[:, 0], c[:, 2]) - c[:, 1], 0)
    return c


def pick_palette(src, colors, fine):
    """대표색 고르기. fine이면 작은 소품 색도 남기고 마젠타 기운도 뺀다."""
    if not fine:
        q = Image.fromarray(src[None]).quantize(colors, method=Image.Quantize.MEDIANCUT, kmeans=8)
        pal = np.array(q.getpalette()[:colors * 3], float).reshape(-1, 3)
        return pal[np.unique(np.asarray(q))]
    # 비슷한 색을 묶어 제곱근만큼만 센다. 넓은 면이 팔레트를 다 차지하지 않는다
    _, inv, cnt = np.unique(src // 8, axis=0, return_inverse=True, return_counts=True)
    inv = inv.reshape(-1)
    mean = np.stack([np.bincount(inv, src[:, i].astype(float)) / cnt for i in range(3)], axis=1)
    tint = np.minimum(mean[:, 0], mean[:, 2]) - mean[:, 1]
    mean = untint(mean)
    pal = pick_palette(np.repeat(mean.round().astype(np.uint8), np.ceil(np.sqrt(cnt)).astype(int), axis=0),
                       colors - 4, False)
    # 거의 같은 색은 하나로 합쳐 쓰인 만큼 평균을 낸다. 넓은 면과 외곽선이 얼룩지지 않는다
    used = np.bincount(nearest(mean, pal), cnt, len(pal))
    keep = []
    for i in np.argsort(-used):
        if used[i] and all(((pal[i] - pal[k]) ** 2).sum() > 16 ** 2 for k in keep):
            keep.append(i)
    near = nearest(mean, pal[keep])
    pal = np.stack([np.bincount(near, cnt * mean[:, i]) / np.bincount(near, cnt) for i in range(3)], axis=1)
    # 남은 자리에는 아직 없는 색(말 안장의 별처럼)을 넣는다. 배경이 스민 붉은 기는 뺀다
    while len(pal) < colors:
        far = ((mean[:, None] - pal[None]) ** 2).sum(2).min(1) * (cnt >= 4) * (tint < 6)
        if far.max() < 25 ** 2:
            break
        pal = np.vstack([pal, mean[far.argmax()]])
    return untint(pal)


# Fixed: 24DEC2026
# Purpose: 픽셀 간격이 조금씩 어긋난 그림에서도 외곽선이 안 끊기고, 작은 소품의 명암이 남고, 자줏빛이 안 남게 fine 선택을 더함
# Expected Effect: Crisp outlines, shaded accessories and no magenta lean with fine=True; default output stays identical.
def clean(img, scale, colors, palette=None, fine=False):
    a = np.asarray(img.convert("RGB"))
    h, w = a.shape[0] // scale, a.shape[1] // scale
    if fine:
        cells = sample_cells(a, scale)
    else:
        a = align_grid(a, scale)
        blocks = a[:h * scale, :w * scale].reshape(h, scale, w, scale, 3).transpose(0, 2, 1, 3, 4)
        m = scale // 4
        cells = np.median(blocks[:, :, m:scale - m, m:scale - m].reshape(h, w, -1, 3), axis=2)

    pink = np.minimum(cells[..., 0], cells[..., 2]) - cells[..., 1]
    solid = pink < 110
    solid &= neighbours(solid) >= 2
    solid = largest_per_cell(solid)

    inner = solid & (neighbours(solid) == 8) & (pink < 25)
    edge_dark = solid & (cells.max(2) < 90) & (pink < 25)  # 외곽선 색도 팔레트에 포함
    pal = pick_palette(cells[inner | edge_dark].astype(np.uint8), colors, fine)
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


def save(im, path):
    """색 번호를 쓰는 PNG로 저장한다. 보이는 것은 그대로이고 크기는 절반 이하다."""
    a = np.asarray(im.convert("RGBA")).copy()
    a[a[..., 3] == 0] = 0
    colors, index = np.unique(a.reshape(-1, 4), axis=0, return_inverse=True)
    out = Image.fromarray(index.reshape(a.shape[:2]).astype(np.uint8))
    out.putpalette(colors[:, :3].tobytes())
    out.save(path, optimize=True, transparency=bytes(colors[:, 3].tolist()))


if __name__ == "__main__":
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("src")
    ap.add_argument("dst")
    ap.add_argument("--scale", type=int, default=4)
    ap.add_argument("--colors", type=int, default=24)
    ap.add_argument("--palette", help="색을 가져올 정리된 PNG")
    o = ap.parse_args()
    r = clean(Image.open(o.src), o.scale, o.colors, Image.open(o.palette) if o.palette else None)
    save(r, o.dst)
    a = np.asarray(r).astype(int)
    v = a[a[..., 3] > 0]
    print(o.dst, r.size, "alpha", np.unique(a[..., 3]), "colors", len(np.unique(v, axis=0)),
          "pink", int((np.minimum(v[:, 0], v[:, 2]) - v[:, 1] > 25).sum()))
