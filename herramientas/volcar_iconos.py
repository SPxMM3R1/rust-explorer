"""Vuelca iconos del Shell a PNG para inspeccionarlos (prueba de tamaños y renditions).

Uso: python herramientas/volcar_iconos.py carpeta_salida
"""
import ctypes
from ctypes import wintypes
import os
import sys
import uuid
from PIL import Image

shell32 = ctypes.windll.shell32
ole32 = ctypes.windll.ole32
gdi32 = ctypes.windll.gdi32
user32 = ctypes.windll.user32


class GUID(ctypes.Structure):
    _fields_ = [("Data1", wintypes.DWORD), ("Data2", wintypes.WORD), ("Data3", wintypes.WORD), ("Data4", ctypes.c_ubyte * 8)]


def guid(s):
    u = uuid.UUID(s)
    g = GUID()
    g.Data1 = u.fields[0]
    g.Data2 = u.fields[1]
    g.Data3 = u.fields[2]
    b = u.bytes[8:]
    for i in range(8):
        g.Data4[i] = b[i]
    return g


class SIZE(ctypes.Structure):
    _fields_ = [("cx", wintypes.LONG), ("cy", wintypes.LONG)]


class BITMAP(ctypes.Structure):
    _fields_ = [("bmType", wintypes.LONG), ("bmWidth", wintypes.LONG), ("bmHeight", wintypes.LONG),
                ("bmWidthBytes", wintypes.LONG), ("bmPlanes", wintypes.WORD), ("bmBitsPixel", wintypes.WORD),
                ("bmBits", ctypes.c_void_p)]


class BITMAPINFOHEADER(ctypes.Structure):
    _fields_ = [("biSize", wintypes.DWORD), ("biWidth", wintypes.LONG), ("biHeight", wintypes.LONG),
                ("biPlanes", wintypes.WORD), ("biBitCount", wintypes.WORD), ("biCompression", wintypes.DWORD),
                ("biSizeImage", wintypes.DWORD), ("biXPelsPerMeter", wintypes.LONG), ("biYPelsPerMeter", wintypes.LONG),
                ("biClrUsed", wintypes.DWORD), ("biClrImportant", wintypes.DWORD)]


class BITMAPINFO(ctypes.Structure):
    _fields_ = [("bmiHeader", BITMAPINFOHEADER), ("bmiColors", wintypes.DWORD * 3)]


def hbitmap_png(hbm, path):
    bmp = BITMAP()
    gdi32.GetObjectW(ctypes.c_void_p(hbm), ctypes.sizeof(bmp), ctypes.byref(bmp))
    w, h = bmp.bmWidth, bmp.bmHeight
    dc = user32.GetDC(None)
    bi = BITMAPINFO()
    bi.bmiHeader.biSize = ctypes.sizeof(BITMAPINFOHEADER)
    bi.bmiHeader.biWidth = w
    bi.bmiHeader.biHeight = -h
    bi.bmiHeader.biPlanes = 1
    bi.bmiHeader.biBitCount = 32
    bi.bmiHeader.biCompression = 0
    buf = (ctypes.c_ubyte * (w * h * 4))()
    gdi32.GetDIBits(dc, ctypes.c_void_p(hbm), 0, h, buf, ctypes.byref(bi), 0)
    user32.ReleaseDC(None, dc)
    img = Image.frombuffer("RGBA", (w, h), bytes(buf), "raw", "BGRA", 0, 1).copy()
    img.save(path)
    return w, h


def desde_pidl(pidl, size):
    iid = guid("bcc18b79-ba16-442f-80c4-8a59c30c463b")
    obj = ctypes.c_void_p()
    hr = shell32.SHCreateItemFromIDList(ctypes.c_void_p(pidl), ctypes.byref(iid), ctypes.byref(obj))
    if hr != 0:
        return None, f"SHCreateItemFromIDList hr={hr & 0xffffffff:08x}"
    vtbl = ctypes.cast(obj, ctypes.POINTER(ctypes.POINTER(ctypes.c_void_p))).contents
    # IUnknown: 0..2, IShellItemImageFactory::GetImage = indice 3
    GetImage = ctypes.WINFUNCTYPE(ctypes.c_long, ctypes.c_void_p, SIZE, ctypes.c_int, ctypes.POINTER(wintypes.HANDLE))(vtbl[3])
    hbm = wintypes.HANDLE()
    # SIIGBF_ICONONLY=4 | BIGGERSIZEOK=1
    hr = GetImage(obj, SIZE(size, size), 5, ctypes.byref(hbm))
    if hr != 0:
        return None, f"GetImage hr={hr & 0xffffffff:08x}"
    return hbm.value, "ok"


def desde_ruta(ruta, size):
    iid = guid("bcc18b79-ba16-442f-80c4-8a59c30c463b")
    obj = ctypes.c_void_p()
    hr = shell32.SHCreateItemFromParsingName(ctypes.c_wchar_p(ruta), None, ctypes.byref(iid), ctypes.byref(obj))
    if hr != 0:
        return None, f"SHCreateItemFromParsingName hr={hr & 0xffffffff:08x}"
    vtbl = ctypes.cast(obj, ctypes.POINTER(ctypes.POINTER(ctypes.c_void_p))).contents
    GetImage = ctypes.WINFUNCTYPE(ctypes.c_long, ctypes.c_void_p, SIZE, ctypes.c_int, ctypes.POINTER(wintypes.HANDLE))(vtbl[3])
    hbm = wintypes.HANDLE()
    hr = GetImage(obj, SIZE(size, size), 5, ctypes.byref(hbm))
    if hr != 0:
        return None, f"GetImage hr={hr & 0xffffffff:08x}"
    return hbm.value, "ok"


def main():
    salida = sys.argv[1] if len(sys.argv) > 1 else "."
    os.makedirs(salida, exist_ok=True)
    ole32.CoInitializeEx(None, 2)
    carpetas = {
        "descargas": "374DE290-123F-4565-9164-39C4925E467B",
        "escritorio": "B4BFCC3A-DB2C-424C-B029-7FE99A87C641",
        "documentos": "FDD39AD0-238F-46AF-ADB4-6C85480369C7",
        "imagenes": "33E28130-4E1E-4676-835A-98395C3BC3BB",
        "musica": "4BD8D571-6D19-48D3-BE97-422220080E43",
        "videos": "18989B1D-99B5-455B-841C-AB7C74E4DDFC",
        "onedrive": "A52BBA46-E9E1-435F-B3D9-28DAA648C0F6",
        "equipo": "20D04FE0-3AEA-1069-A2D8-08002B30309D",
        "red": "208D2C60-3AEA-1069-A2D7-08002B30309D",
    }
    for nombre, s in carpetas.items():
        g = guid(s)
        pidl = ctypes.c_void_p()
        hr = shell32.SHGetKnownFolderIDList(ctypes.byref(g), 0, None, ctypes.byref(pidl))
        if hr != 0:
            print(f"{nombre}: SHGetKnownFolderIDList hr={hr & 0xffffffff:08x}")
            continue
        for size in (16, 20, 24, 32):
            hbm, msg = desde_pidl(pidl.value, size)
            if hbm:
                hbitmap_png(hbm, os.path.join(salida, f"{nombre}_{size}.png"))
            print(f"{nombre} {size}: {msg}")
        ole32.CoTaskMemFree(pidl)
    for nombre, ruta in {"c": "C:\\", "d": "D:\\", "carpeta": "C:\\Windows"}.items():
        for size in (16, 20, 24, 32):
            hbm, msg = desde_ruta(ruta, size)
            if hbm:
                hbitmap_png(hbm, os.path.join(salida, f"{nombre}_{size}.png"))
            print(f"{nombre} {size}: {msg}")
    # CSIDL alternativos para equipo y red
    for nombre, csidl in {"csidl_equipo": 0x11, "csidl_red": 0x12}.items():
        pidl = ctypes.c_void_p()
        hr = shell32.SHGetSpecialFolderLocation(None, csidl, ctypes.byref(pidl))
        if hr != 0:
            print(f"{nombre}: SHGetSpecialFolderLocation hr={hr & 0xffffffff:08x}")
            continue
        for size in (16, 20):
            hbm, msg = desde_pidl(pidl.value, size)
            if hbm:
                hbitmap_png(hbm, os.path.join(salida, f"{nombre}_{size}.png"))
            print(f"{nombre} {size}: {msg}")
        ole32.CoTaskMemFree(pidl)


if __name__ == "__main__":
    main()
