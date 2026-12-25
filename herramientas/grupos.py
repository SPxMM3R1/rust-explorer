"""Agrupa píxeles 'interesantes' (luminancia o color) en columnas contiguas.

Uso:
    python herramientas/grupos.py IMG x0 y0 x1 y1 [--lum 100] [--gap 1] [--sat 0] [--color RRGGBB] [--tol 40]
Imprime, para cada grupo de columnas con píxeles que cumplen el criterio, el rango x,
el rango y y el color más brillante encontrado.
"""
from __future__ import annotations

import argparse
from PIL import Image


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("img")
    ap.add_argument("box", nargs=4, type=int)
    ap.add_argument("--lum", type=int, default=-1, help="luminancia mínima")
    ap.add_argument("--sat", type=int, default=0, help="saturación mínima (max-min de canales)")
    ap.add_argument("--diff", type=int, default=0, help="diferencia mínima respecto al color de fondo --bg")
    ap.add_argument("--bg", default="", help="color de fondo RRGGBB para --diff")
    ap.add_argument("--color", default="", help="buscar píxeles cercanos a RRGGBB")
    ap.add_argument("--tol", type=int, default=40, help="tolerancia para --color")
    ap.add_argument("--gap", type=int, default=2, help="columnas vacías permitidas dentro de un grupo")
    ap.add_argument("--min", type=int, default=1, help="píxeles mínimos por grupo")
    a = ap.parse_args()
    im = Image.open(a.img).convert("RGB")
    px = im.load()
    x0, y0, x1, y1 = a.box
    bg = tuple(int(a.bg[i:i + 2], 16) for i in (0, 2, 4)) if a.bg else None
    col = tuple(int(a.color[i:i + 2], 16) for i in (0, 2, 4)) if a.color else None

    def ok(c):
        r, g, b = c
        if a.lum >= 0:
            lum = 0.299 * r + 0.587 * g + 0.114 * b
            if lum < a.lum:
                return False
        if a.sat > 0 and (max(c) - min(c)) < a.sat:
            return False
        if bg is not None and max(abs(c[k] - bg[k]) for k in range(3)) < a.diff:
            return False
        if col is not None and max(abs(c[k] - col[k]) for k in range(3)) > a.tol:
            return False
        return True

    cols = {}
    for y in range(y0, y1):
        for x in range(x0, x1):
            if ok(px[x, y]):
                cols.setdefault(x, []).append(y)

    if not cols:
        print("nada")
        return

    xs = sorted(cols)
    grupos = []
    ini = prev = xs[0]
    for x in xs[1:]:
        if x - prev <= a.gap + 1:
            prev = x
        else:
            grupos.append((ini, prev))
            ini = prev = x
    grupos.append((ini, prev))

    for gx0, gx1 in grupos:
        ys = [y for x in range(gx0, gx1 + 1) for y in cols.get(x, [])]
        n = len(ys)
        if n < a.min:
            continue
        # color más brillante / promedio del núcleo
        best = (0, None)
        for x in range(gx0, gx1 + 1):
            for y in cols.get(x, []):
                c = px[x, y]
                lum = 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]
                if lum > best[0]:
                    best = (lum, (x, y, c))
        print(f"x {gx0:4d}..{gx1:4d} (w {gx1-gx0+1:3d})  y {min(ys):4d}..{max(ys):4d} (h {max(ys)-min(ys)+1:2d})  n={n:4d}  max #{best[1][2][0]:02X}{best[1][2][1]:02X}{best[1][2][2]:02X} @({best[1][0]},{best[1][1]})")


if __name__ == "__main__":
    main()
