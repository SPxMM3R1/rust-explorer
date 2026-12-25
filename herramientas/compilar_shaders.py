r"""Compila los shaders HLSL de gpui_renderer_d3d11 sin necesitar fxc.exe.

Usa D3DCompile de d3dcompiler_47.dll (presente en todo Windows) mediante ctypes,
con los mismos nombres, perfiles y banderas que build.rs del crate.

Uso:
    python herramientas/compilar_shaders.py [ruta_a_shaders.hlsl] [--release]

Por defecto escribe los .cso en la carpeta `shaders` del proyecto. Para que
cargo los use:
    $env:GPUI_SHADERS_DIR = "$PWD\shaders"
"""

from __future__ import annotations

import argparse
import ctypes
import glob
import os
import sys
from ctypes import wintypes

MODULOS = [
    "quad",
    "opaque_quad",
    "shadow",
    "path_tile",
    "underline",
    "monochrome_sprite",
    "subpixel_sprite",
    "polychrome_sprite",
]
ETAPAS = [("vertex", "vs"), ("fragment", "ps")]

# Valores de D3DCOMPILE_* en d3dcompiler.h
D3DCOMPILE_DEBUG = 0x1
D3DCOMPILE_SKIP_OPTIMIZATION = 0x10
D3DCOMPILE_OPTIMIZATION_LEVEL3 = 0x8000
D3DCOMPILE_ENABLE_STRICTNESS = 1 << 11


class ID3DBlob(ctypes.Structure):
    pass


# IUnknown: QueryInterface(0), AddRef(1), Release(2)
# ID3DBlob: GetBufferPointer(3), GetBufferSize(4)
GET_BUFFER_POINTER = ctypes.CFUNCTYPE(ctypes.c_void_p, ctypes.c_void_p)
GET_BUFFER_SIZE = ctypes.CFUNCTYPE(ctypes.c_size_t, ctypes.c_void_p)
RELEASE = ctypes.CFUNCTYPE(ctypes.c_ulong, ctypes.c_void_p)


def vtable_fn(obj: int, index: int, proto):
    vtable = ctypes.cast(ctypes.c_void_p(obj), ctypes.POINTER(ctypes.POINTER(ctypes.c_void_p))).contents
    return proto(vtable[index])


def liberar(obj: int) -> None:
    if obj:
        vtable_fn(obj, 2, RELEASE)(obj)


def blob_bytes(blob: int) -> bytes:
    ptr = vtable_fn(blob, 3, GET_BUFFER_POINTER)(blob)
    size = vtable_fn(blob, 4, GET_BUFFER_SIZE)(blob)
    return ctypes.string_at(ptr, size)


def cargar_d3dcompiler():
    rutas = [
        os.path.join(os.environ.get("SystemRoot", r"C:\Windows"), "System32", "d3dcompiler_47.dll"),
        "d3dcompiler_47.dll",
    ]
    for ruta in rutas:
        try:
            dll = ctypes.WinDLL(ruta)
            break
        except OSError:
            continue
    else:
        sys.exit("No se encontró d3dcompiler_47.dll")

    dll.D3DCompile.restype = ctypes.c_long
    dll.D3DCompile.argtypes = [
        ctypes.c_void_p,  # pSrcData
        ctypes.c_size_t,  # SrcDataSize
        ctypes.c_char_p,  # pSourceName
        ctypes.c_void_p,  # pDefines
        ctypes.c_void_p,  # pInclude
        ctypes.c_char_p,  # pEntrypoint
        ctypes.c_char_p,  # pTarget
        ctypes.c_uint,  # Flags1
        ctypes.c_uint,  # Flags2
        ctypes.POINTER(ctypes.c_void_p),  # ppCode
        ctypes.POINTER(ctypes.c_void_p),  # ppErrorMsgs
    ]
    return dll


def buscar_hlsl() -> str:
    cargo_home = os.environ.get("CARGO_HOME", os.path.join(os.path.expanduser("~"), ".cargo"))
    patron = os.path.join(cargo_home, "registry", "src", "*", "gpui_renderer_d3d11-0.3.0", "src", "shaders.hlsl")
    encontrados = glob.glob(patron)
    if not encontrados:
        sys.exit("No se encontró shaders.hlsl; pásalo como argumento")
    return encontrados[0]


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("hlsl", nargs="?", help="ruta a shaders.hlsl")
    ap.add_argument("--release", action="store_true", help="optimizar como en release (/O3)")
    ap.add_argument("--out", help="carpeta de salida (por defecto shaders/)")
    args = ap.parse_args()

    hlsl = args.hlsl or buscar_hlsl()
    raiz = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    salida = os.path.abspath(args.out or os.path.join(raiz, "shaders"))
    os.makedirs(salida, exist_ok=True)

    with open(hlsl, "rb") as f:
        fuente = f.read()

    flags = (
        D3DCOMPILE_OPTIMIZATION_LEVEL3 | D3DCOMPILE_ENABLE_STRICTNESS
        if args.release
        else D3DCOMPILE_DEBUG | D3DCOMPILE_SKIP_OPTIMIZATION | D3DCOMPILE_ENABLE_STRICTNESS
    )
    dll = cargar_d3dcompiler()
    nombre = hlsl.encode("utf-8")
    fallos = 0

    for modulo in MODULOS:
        for sufijo_etapa, sufijo_archivo in ETAPAS:
            entrada = f"{modulo}_{sufijo_etapa}".encode()
            perfil = f"{sufijo_archivo}_4_1".encode()
            codigo = ctypes.c_void_p()
            errores = ctypes.c_void_p()
            hr = dll.D3DCompile(
                fuente, len(fuente), nombre, None, None, entrada, perfil, flags, 0,
                ctypes.byref(codigo), ctypes.byref(errores),
            )
            destino = os.path.join(salida, f"{modulo}_{sufijo_archivo}.cso")
            if hr == 0 and codigo.value:
                datos = blob_bytes(codigo.value)
                with open(destino, "wb") as f:
                    f.write(datos)
                print(f"ok  {os.path.basename(destino)}  {len(datos)} bytes")
            else:
                fallos += 1
                mensaje = blob_bytes(errores.value).decode("utf-8", "replace") if errores.value else f"HRESULT 0x{hr & 0xFFFFFFFF:08X}"
                print(f"ERROR {modulo}_{sufijo_etapa}:\n{mensaje}", file=sys.stderr)
            liberar(codigo.value)
            liberar(errores.value)

    if fallos:
        sys.exit(f"{fallos} shader(s) fallaron")
    print(f"\n{len(MODULOS) * len(ETAPAS)} shaders en {salida}")


if __name__ == "__main__":
    main()
