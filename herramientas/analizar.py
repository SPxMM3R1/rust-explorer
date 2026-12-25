"""Utilidades para medir capturas del Explorador (real o propio).

Uso:
    python herramientas/analizar.py tramos-x capturas/real.png y [x0 x1] [--tol N]
    python herramientas/analizar.py tramos-y capturas/real.png x [y0 y1] [--tol N]
    python herramientas/analizar.py caja capturas/real.png x0 y0 x1 y1 --lum 100
"""
from __future__ import annotations

import argparse
from PIL import Image


def hexc(c):
    return "%02X%02X%02X" % c[:3]


def tramos(valores, tol):
    """Agrupa una secuencia de colores en tramos contiguos parecidos."""
    out = []
    ini = 0
    ref = valores[0]
    acc = list(ref)
    for i in range(1, len(valores)):
        v = valores[i]
        d = max(abs(v[k] - ref[k]) for k in range(3))
        if d <= tol:
            acc = [(acc[k] * (i - ini) + v[k]) / (i - ini + 1) for k in range(3)]
        else:
            out.append((ini, i - 1, tuple(int(round(a)) for a in acc)))
            ini = i
            ref = v
            acc = list(v)
    out.append((ini, len(valores) - 1, tuple(int(round(a)) for a in acc)))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("cmd", choices=["tramos-x", "tramos-y", "caja", "pixeles"])
    ap.add_argument("img")
    ap.add_argument("args", nargs="+")
    ap.add_argument("--tol", type=int, default=3)
    ap.add_argument("--lum", type=int, default=90)
    a = ap.parse_args()
    im = Image.open(a.img).convert("RGB")
    W, H = im.size
    px = im.load()

    if a.cmd == "tramos-x":
        y = int(a.args[0])
        x0 = int(a.args[1]) if len(a.args) > 1 else 0
        x1 = int(a.args[2]) if len(a.args) > 2 else W
        vals = [px[x, y] for x in range(x0, x1)]
        for i, j, c in tramos(vals, a.tol):
            print(f"x {x0+i:4d}..{x0+j:4d} ({j-i+1:4d})  #{hexc(c)}  {c}")
    elif a.cmd == "tramos-y":
        x = int(a.args[0])
        y0 = int(a.args[1]) if len(a.args) > 1 else 0
        y1 = int(a.args[2]) if len(a.args) > 2 else H
        vals = [px[x, y] for y in range(y0, y1)]
        for i, j, c in tramos(vals, a.tol):
            print(f"y {y0+i:4d}..{y0+j:4d} ({j-i+1:4d})  #{hexc(c)}  {c}")
    elif a.cmd == "caja":
        x0, y0, x1, y1 = map(int, a.args[:4])
        xs, ys, n = [], [], 0
        best = (0, None)
        for y in range(y0, y1):
            for x in range(x0, x1):
                r, g, b = px[x, y]
                lum = 0.299 * r + 0.587 * g + 0.114 * b
                if lum >= a.lum:
                    xs.append(x)
                    ys.append(y)
                    n += 1
                    if lum > best[0]:
                        best = (lum, (x, y, (r, g, b)))
        if xs:
            print(f"caja x {min(xs)}..{max(xs)} y {min(ys)}..{max(ys)} n={n} max={best[0]:.0f} en {best[1]} #{hexc(best[2])}")
        else:
            print("sin píxeles sobre el umbral")
    elif a.cmd == "pixeles":
        for par in a.args:
            x, y = map(int, par.split(","))
            print(f"({x},{y}) #{hexc(px[x, y])} {px[x, y]}")


if __name__ == "__main__":
    main()
