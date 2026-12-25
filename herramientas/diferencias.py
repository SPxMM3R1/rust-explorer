"""Compara dos capturas (referencia vs propia) y resume las diferencias.

Uso:
    python herramientas/diferencias.py capturas/real.png capturas/mia.png [--mapa salida.png]

Umbral: diferencia máxima por canal > 24 cuenta como píxel distinto (ignora
ruido de Mica y suavizado de texto).
"""
from __future__ import annotations

import argparse
from PIL import Image, ImageChops

ZONAS = {
    "titulo": (0, 0, 1200, 40),
    "navegacion": (0, 40, 1200, 89),
    "comandos": (0, 89, 1200, 136),
    "panel": (0, 136, 222, 735),
    "lista": (222, 136, 1200, 735),
    "estado": (0, 735, 1200, 760),
}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("real")
    ap.add_argument("mia")
    ap.add_argument("--mapa", help="guarda un mapa de calor de diferencias")
    ap.add_argument("--umbral", type=int, default=24)
    a = ap.parse_args()
    r = Image.open(a.real).convert("RGB")
    m = Image.open(a.mia).convert("RGB")
    if r.size != m.size:
        print("tamaños distintos", r.size, m.size)
        return
    pr, pm = r.load(), m.load()
    W, H = r.size
    mapa = Image.new("RGB", (W, H), (0, 0, 0))
    pmp = mapa.load()

    def analiza(x0, y0, x1, y1):
        n = dif = fuertes = 0
        suma = 0
        xs, ys = [], []
        for y in range(y0, y1):
            for x in range(x0, x1):
                c, q = pr[x, y], pm[x, y]
                d = max(abs(c[0] - q[0]), abs(c[1] - q[1]), abs(c[2] - q[2]))
                n += 1
                suma += d
                if d > a.umbral:
                    dif += 1
                    xs.append(x)
                    ys.append(y)
                    pmp[x, y] = (min(255, d * 3), 40, 255 - min(255, d))
                if d > 72:
                    fuertes += 1
        return n, dif, fuertes, suma / n, (min(xs), min(ys), max(xs), max(ys)) if xs else None

    tot = [0, 0, 0]
    for nombre, (x0, y0, x1, y1) in ZONAS.items():
        n, dif, fuertes, media, bb = analiza(x0, y0, x1, y1)
        tot[0] += n
        tot[1] += dif
        tot[2] += fuertes
        print(f"{nombre:11s} distintos={dif:6d} ({100*dif/n:5.1f}%)  fuertes={fuertes:5d}  media={media:5.1f}  bbox={bb}")
    print(f"TOTAL       distintos={tot[1]:6d} ({100*tot[1]/tot[0]:5.1f}%)  fuertes={tot[2]:5d}")
    if a.mapa:
        mapa.save(a.mapa)


if __name__ == "__main__":
    main()
