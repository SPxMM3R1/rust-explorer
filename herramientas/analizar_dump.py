"""Analiza un volcado de fallo (.dmp) de Minidump de Windows y recorre la pila con DbgHelp
usando el PDB que está junto al .exe (dbghelp.dll viene con Windows; no instala nada).

Uso: python herramientas/analizar_dump.py <volcado.dmp> [carpeta_del_exe]
"""
import ctypes
import os
import struct
import sys
from ctypes import wintypes

ruta = sys.argv[1]
exe_dir = sys.argv[2] if len(sys.argv) > 2 else os.path.join(
    os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "target", "release"
)
d = open(ruta, "rb").read()

sig, ver, nstreams, dir_rva, checksum, tds, flags = struct.unpack_from("<IIIIIIQ", d, 0)
assert sig == 0x504D444D, "no es un minidump"
streams = {}
for i in range(nstreams):
    st, size, rva = struct.unpack_from("<III", d, dir_rva + i * 12)
    streams[st] = (size, rva)

print("streams:", sorted(streams))
print("flags:", hex(flags), "fecha:", tds)

# --- Módulos
mods = []
if 4 in streams:
    size, rva = streams[4]
    n = struct.unpack_from("<I", d, rva)[0]
    off = rva + 4
    for i in range(n):
        base, imgsize, chk, stamp, namerva = struct.unpack_from("<QIIII", d, off)
        nl = struct.unpack_from("<I", d, namerva)[0]
        nombre = d[namerva + 4:namerva + 4 + nl].decode("utf-16le", "replace")
        mods.append((base, imgsize, nombre))
        off += 108

def modulo_de(addr):
    for base, imgsize, nombre in mods:
        if base <= addr < base + imgsize:
            return base, imgsize, nombre
    return None

# --- Memoria
mem = []
if 5 in streams:
    size, rva = streams[5]
    n = struct.unpack_from("<I", d, rva)[0]
    for i in range(n):
        start, msize, mrva = struct.unpack_from("<QII", d, rva + 4 + i * 16)
        mem.append((start, d[mrva:mrva + msize]))
if 9 in streams:
    size, rva = streams[9]
    n, baserva = struct.unpack_from("<QQ", d, rva)
    off = rva + 16
    cursor = baserva
    for i in range(n):
        start, msize = struct.unpack_from("<QQ", d, off)
        mem.append((start, d[cursor:cursor + msize]))
        cursor += msize
        off += 16
print("modulos:", len(mods), "rangos de memoria:", len(mem), "bytes:", sum(len(b) for _, b in mem))

def leer(addr, n):
    for start, datos in mem:
        if start <= addr and addr + n <= start + len(datos):
            return datos[addr - start:addr - start + n]
    return None

# --- Excepción y contexto
size, rva = streams[6]
tid, align = struct.unpack_from("<II", d, rva)
code, eflags, erec, eaddr, nparams, unused = struct.unpack_from("<IIQQII", d, rva + 8)
params = struct.unpack_from("<15Q", d, rva + 8 + 32)
csize, crva = struct.unpack_from("<II", d, rva + 8 + 32 + 120)
ctx = bytearray(d[crva:crva + csize])

def reg(nombre, off):
    return struct.unpack_from("<Q", ctx, off)[0]

rax = reg("rax", 120); rcx = reg("rcx", 128); rdx = reg("rdx", 136)
rsp = reg("rsp", 152); rbp = reg("rbp", 160); rip = reg("rip", 248)
print(f"excepción: código={hex(code)} flags={hex(eflags)} dirección={hex(eaddr)} params={[hex(x) for x in params[:nparams]]}")
print(f"tid={tid} hilo={tid}")
print(f"rip={hex(rip)} rsp={hex(rsp)} rbp={hex(rbp)} rax={hex(rax)} rcx={hex(rcx)} rdx={hex(rdx)}")
m = modulo_de(eaddr)
print("módulo de la dirección de excepción:", m)

# --- DbgHelp
dbghelp = ctypes.WinDLL("dbghelp", use_last_error=True)
dbghelp.SymSetOptions(0x00000002 | 0x00000004 | 0x00000010 | 0x80000000)  # UNDNAME|DEFERRED_LOADS|LOAD_LINES|DEBUG? (quitamos DEBUG)
dbghelp.SymSetOptions(0x00000002 | 0x00000004 | 0x00000010 | 0x00000020)  # UNDNAME|DEFERRED_LOADS|LOAD_LINES|FAIL_CRITICAL_ERRORS
ruta_busqueda = exe_dir + os.pathsep + os.environ.get("TEMP", "")
falso_proc = ctypes.c_void_p(0x1234)
dbghelp.SymInitializeW.argtypes = [ctypes.c_void_p, ctypes.c_wchar_p, wintypes.BOOL]
dbghelp.SymInitializeW.restype = wintypes.BOOL
if not dbghelp.SymInitializeW(falso_proc, ruta_busqueda, False):
    print("SymInitialize falló:", ctypes.get_last_error())

dbghelp.SymLoadModuleExW.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_wchar_p, ctypes.c_wchar_p,
                                     ctypes.c_uint64, ctypes.c_uint32, ctypes.c_void_p, ctypes.c_uint32]
dbghelp.SymLoadModuleExW.restype = ctypes.c_uint64
for base, imgsize, nombre in mods:
    r = dbghelp.SymLoadModuleExW(falso_proc, None, nombre, None, base, imgsize, None, 0)
    if nombre.lower().endswith("explorador.exe"):
        print("SymLoadModuleEx:", nombre, hex(base), "->", hex(r), "err", ctypes.get_last_error())

dbghelp.SymFunctionTableAccess64.argtypes = [ctypes.c_void_p, ctypes.c_uint64]
dbghelp.SymFunctionTableAccess64.restype = ctypes.c_uint64
dbghelp.SymGetModuleBase64.argtypes = [ctypes.c_void_p, ctypes.c_uint64]
dbghelp.SymGetModuleBase64.restype = ctypes.c_uint64
dbghelp.SymFromAddrW.argtypes = [ctypes.c_void_p, ctypes.c_uint64, ctypes.POINTER(ctypes.c_uint64), ctypes.c_void_p]
dbghelp.SymFromAddrW.restype = wintypes.BOOL
dbghelp.SymGetLineFromAddrW64.argtypes = [ctypes.c_void_p, ctypes.c_uint64, ctypes.POINTER(ctypes.c_uint32), ctypes.c_void_p]
dbghelp.SymGetLineFromAddrW64.restype = wintypes.BOOL

@ctypes.WINFUNCTYPE(wintypes.BOOL, ctypes.c_void_p, ctypes.c_uint64, ctypes.c_void_p, ctypes.c_uint32, ctypes.POINTER(ctypes.c_uint32))
def lector(h, addr, buf, n, leidos):
    datos = leer(addr, n)
    if datos is None:
        leidos[0] = 0
        return 0
    ctypes.memmove(buf, datos, n)
    leidos[0] = n
    return 1

dbghelp.StackWalk64.argtypes = [wintypes.DWORD, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p,
                                ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p]
dbghelp.StackWalk64.restype = wintypes.BOOL
mfta = ctypes.cast(dbghelp.SymFunctionTableAccess64, ctypes.c_void_p)
gmba = ctypes.cast(dbghelp.SymGetModuleBase64, ctypes.c_void_p)
rmr = ctypes.cast(lector, ctypes.c_void_p)

marco = ctypes.create_string_buffer(1024)
for off, val in ((0, rip), (32, rbp), (48, rsp)):
    struct.pack_into("<Q", marco, off, val)
for off in (8, 24, 40, 56):
    struct.pack_into("<H", marco, off, 0)
for off in (12, 28, 44, 60):
    struct.pack_into("<I", marco, off, 3)  # AddrModeFlat
ctx_buf = ctypes.create_string_buffer(bytes(ctx), len(ctx) + 16)

sym_buf = ctypes.create_string_buffer(2048)
line_buf = ctypes.create_string_buffer(64)

print("\n=== PILA ===")
for i in range(64):
    ok = dbghelp.StackWalk64(0x8664, falso_proc, ctypes.c_void_p(tid), marco, ctx_buf, rmr, mfta, gmba, None)
    if not ok:
        print("  (fin de pila, err", ctypes.get_last_error(), ")")
        break
    pc = struct.unpack_from("<Q", marco, 0)[0]
    if pc == 0:
        break
    m = modulo_de(pc)
    desc = f"{m[2]}+{hex(pc - m[0])}" if m else "??"
    sym = ""
    struct.pack_into("<I", sym_buf, 0, 88)
    struct.pack_into("<I", sym_buf, 80, 500)
    desp = ctypes.c_uint64(0)
    if dbghelp.SymFromAddrW(falso_proc, pc, ctypes.byref(desp), sym_buf):
        namelen = struct.unpack_from("<I", sym_buf, 76)[0]
        nombre = sym_buf.raw[84:84 + namelen * 2].decode("utf-16le", "replace")
        sym = nombre
    linea = ""
    struct.pack_into("<I", line_buf, 0, 40)
    despl = ctypes.c_uint32(0)
    if dbghelp.SymGetLineFromAddrW64(falso_proc, pc, ctypes.byref(despl), line_buf):
        numlinea = struct.unpack_from("<I", line_buf, 16)[0]
        fname_ptr = struct.unpack_from("<Q", line_buf, 24)[0]
        try:
            fname = ctypes.wstring_at(fname_ptr)
        except Exception:
            fname = "?"
        linea = f" [{fname}:{numlinea}]"
    print(f"  {i:02d} {pc:016x} {desc}  {sym}{linea}")

# --- Volcado manual de la pila: palabras que apuntan a código
print("\n=== PILA (palabras que caen en módulos) ===")
datos = leer(rsp, 0x3000)
if datos:
    for off in range(0, len(datos), 8):
        val = struct.unpack_from("<Q", datos, off)[0]
        m = modulo_de(val)
        if not m:
            continue
        sym = ""
        struct.pack_into("<I", sym_buf, 0, 88)
        struct.pack_into("<I", sym_buf, 80, 500)
        desp = ctypes.c_uint64(0)
        if dbghelp.SymFromAddrW(falso_proc, val, ctypes.byref(desp), sym_buf):
            namelen = struct.unpack_from("<I", sym_buf, 76)[0]
            sym = sym_buf.raw[84:84 + namelen * 2].decode("utf-16le", "replace")
        linea = ""
        struct.pack_into("<I", line_buf, 0, 40)
        despl = ctypes.c_uint32(0)
        if dbghelp.SymGetLineFromAddrW64(falso_proc, val, ctypes.byref(despl), line_buf):
            numlinea = struct.unpack_from("<I", line_buf, 16)[0]
            fname_ptr = struct.unpack_from("<Q", line_buf, 24)[0]
            try:
                fname = ctypes.wstring_at(fname_ptr)
            except Exception:
                fname = "?"
            linea = f" [{fname}:{numlinea}]"
        print(f"  rsp+{off:04x} {val:016x} {os.path.basename(m[2])}+{hex(val - m[0])}  {sym}{linea}")
