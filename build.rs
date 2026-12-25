//! Genera en tiempo de compilación el icono de la aplicación —el mismo del Explorador de
//! Windows, extraído con `PrivateExtractIconsW` del `explorer.exe` del sistema— y lo incrusta
//! como recurso del ejecutable (ID 1, que es el que GPUI carga con `LoadImageW` para el icono
//! de la ventana, la barra de tareas y el archivo .exe).
//!
//! Así no se guarda ni redistribuye ningún recurso de Microsoft: el icono se lee del Windows
//! del usuario al compilar. Si no hay `rc.exe` (Windows SDK), se omite sin romper la compilación.

#![allow(non_snake_case)]

use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::path::{Path, PathBuf};
use std::process::Command;

type HICON = *mut c_void;
type HBITMAP = *mut c_void;
type HDC = *mut c_void;
type HWND = *mut c_void;
type HGDIOBJ = *mut c_void;

#[repr(C)]
struct ICONINFO {
    fIcon: i32,
    xHotspot: u32,
    yHotspot: u32,
    hbmMask: HBITMAP,
    hbmColor: HBITMAP,
}

#[repr(C)]
struct BITMAP {
    bmType: i32,
    bmWidth: i32,
    bmHeight: i32,
    bmWidthBytes: i32,
    bmPlanes: u16,
    bmBitsPixel: u16,
    bmBits: *mut c_void,
}

#[repr(C)]
struct BITMAPINFOHEADER {
    biSize: u32,
    biWidth: i32,
    biHeight: i32,
    biPlanes: u16,
    biBitCount: u16,
    biCompression: u32,
    biSizeImage: u32,
    biXPelsPerMeter: i32,
    biYPelsPerMeter: i32,
    biClrUsed: u32,
    biClrImportant: u32,
}

#[repr(C)]
struct BITMAPINFO {
    bmiHeader: BITMAPINFOHEADER,
    bmiColors: [[u8; 4]; 1],
}

#[link(name = "user32")]
unsafe extern "system" {
    fn PrivateExtractIconsW(
        lpszFile: *const u16,
        nIconIndex: i32,
        cxIcon: i32,
        cyIcon: i32,
        phicon: *mut HICON,
        piconid: *mut u32,
        nIcons: u32,
        flags: u32,
    ) -> u32;
    fn GetDC(hwnd: HWND) -> HDC;
    fn ReleaseDC(hwnd: HWND, hdc: HDC) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn GetIconInfo(hicon: HICON, piconinfo: *mut ICONINFO) -> i32;
    fn GetObjectW(h: HGDIOBJ, c: i32, pv: *mut c_void) -> i32;
    fn GetDIBits(
        hdc: HDC,
        hbm: HBITMAP,
        start: u32,
        cLines: u32,
        lpvBits: *mut c_void,
        lpbmi: *mut BITMAPINFO,
        usage: u32,
    ) -> i32;
    fn DeleteObject(ho: HGDIOBJ) -> i32;
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    let ico = out.join("explorador.ico");
    if let Err(e) = generar_ico(&ico) {
        println!("cargo:warning=No se pudo generar el icono del Explorador: {e}");
        return;
    }
    let Some(rc) = buscar_rc() else {
        println!("cargo:warning=rc.exe (Windows SDK) no encontrado: el .exe no llevará icono incrustado");
        return;
    };
    let rc_file = out.join("icono.rc");
    if std::fs::write(&rc_file, "1 ICON \"explorador.ico\"\n").is_err() {
        return;
    }
    let res = out.join("icono.res");
    let estado = Command::new(&rc)
        .current_dir(&out)
        .arg("/nologo")
        .arg("/fo")
        .arg(&res)
        .arg(&rc_file)
        .status();
    match estado {
        Ok(s) if s.success() => println!("cargo:rustc-link-arg={}", res.display()),
        _ => println!("cargo:warning=rc.exe falló al compilar el recurso del icono"),
    }
}

/// Ruta de `%WINDIR%\explorer.exe` en UTF-16 con NUL final.
fn ruta_explorer() -> Vec<u16> {
    let windir = std::env::var_os("WINDIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    let ruta = windir.join("explorer.exe");
    ruta.to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect()
}

/// Extrae el icono del Explorador a varios tamaños y escribe un `.ico` (entradas BMP 32 bits).
fn generar_ico(destino: &Path) -> Result<(), String> {
    let archivo = ruta_explorer();
    let mut imagenes: Vec<(i32, i32, Vec<u8>, Vec<u8>)> = Vec::new();
    for lado in [16i32, 24, 32, 48, 64, 256] {
        let mut hicon: HICON = std::ptr::null_mut();
        let mut id: u32 = 0;
        let n = unsafe {
            PrivateExtractIconsW(
                archivo.as_ptr(),
                0,
                lado,
                lado,
                &mut hicon,
                &mut id,
                1,
                0,
            )
        };
        if n == 0 || hicon.is_null() {
            continue;
        }
        if let Some(datos) = icono_a_datos(hicon) {
            imagenes.push(datos);
        }
        unsafe {
            let _ = windows_destroy_icon(hicon);
        }
    }
    if imagenes.is_empty() {
        return Err("PrivateExtractIconsW no devolvió ningún icono".to_string());
    }
    escribir_ico(destino, &imagenes).map_err(|e| e.to_string())
}

/// `DestroyIcon` vive en user32; se declara aparte para no mezclarlo con las firmas anteriores.
unsafe fn windows_destroy_icon(hicon: HICON) -> i32 {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn DestroyIcon(hicon: *mut c_void) -> i32;
    }
    unsafe { DestroyIcon(hicon) }
}

/// Convierte un `HICON` en (ancho, alto, píxeles XOR BGRA de abajo arriba, máscara AND 1bpp).
fn icono_a_datos(hicon: HICON) -> Option<(i32, i32, Vec<u8>, Vec<u8>)> {
    unsafe {
        let mut ii: ICONINFO = zeroed();
        if GetIconInfo(hicon, &mut ii) == 0 || ii.hbmColor.is_null() {
            return None;
        }
        let mut bmp: BITMAP = zeroed();
        let ok = GetObjectW(
            ii.hbmColor as HGDIOBJ,
            size_of::<BITMAP>() as i32,
            &mut bmp as *mut _ as *mut c_void,
        );
        if ok == 0 || bmp.bmWidth <= 0 || bmp.bmHeight <= 0 {
            return None;
        }
        let (w, h) = (bmp.bmWidth, bmp.bmHeight);
        let dc = GetDC(std::ptr::null_mut());

        let mut bi: BITMAPINFO = zeroed();
        bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        bi.bmiHeader.biWidth = w;
        bi.bmiHeader.biHeight = h; // de abajo arriba (formato ICO)
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        bi.bmiHeader.biCompression = 0; // BI_RGB
        let mut color = vec![0u8; w as usize * h as usize * 4];
        let lineas = GetDIBits(
            dc,
            ii.hbmColor,
            0,
            h as u32,
            color.as_mut_ptr() as *mut c_void,
            &mut bi,
            0,
        );
        if lineas == 0 {
            return None;
        }

        // Máscara AND: si el icono trae canal alfa se deriva de él (1 = transparente);
        // si no, se lee la máscara monocroma del HICON.
        let stride = (((w + 31) / 32) * 4) as usize;
        let mut mascara = vec![0u8; stride * h as usize];
        let tiene_alfa = color.chunks_exact(4).any(|p| p[3] != 0);
        if tiene_alfa {
            for y in 0..h as usize {
                for x in 0..w as usize {
                    let alfa = color[(y * w as usize + x) * 4 + 3];
                    if alfa == 0 {
                        mascara[y * stride + x / 8] |= 0x80 >> (x % 8);
                    }
                }
            }
        } else if !ii.hbmMask.is_null() {
            let mut bm: BITMAPINFO = zeroed();
            bm.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            bm.bmiHeader.biWidth = w;
            bm.bmiHeader.biHeight = h;
            bm.bmiHeader.biPlanes = 1;
            bm.bmiHeader.biBitCount = 1;
            bm.bmiHeader.biCompression = 0;
            let leidas = GetDIBits(
                dc,
                ii.hbmMask,
                0,
                h as u32,
                mascara.as_mut_ptr() as *mut c_void,
                &mut bm,
                0,
            );
            if leidas == 0 {
                mascara.fill(0);
            }
        }
        let _ = ReleaseDC(std::ptr::null_mut(), dc);
        let _ = DeleteObject(ii.hbmColor as HGDIOBJ);
        if !ii.hbmMask.is_null() {
            let _ = DeleteObject(ii.hbmMask as HGDIOBJ);
        }
        Some((w, h, color, mascara))
    }
}

/// Escribe un archivo ICO con las imágenes dadas (BMP DIB de 32 bits + máscara AND).
fn escribir_ico(ruta: &Path, imagenes: &[(i32, i32, Vec<u8>, Vec<u8>)]) -> std::io::Result<()> {
    let mut datos: Vec<u8> = Vec::new();
    datos.extend_from_slice(&0u16.to_le_bytes()); // reservado
    datos.extend_from_slice(&1u16.to_le_bytes()); // tipo icono
    datos.extend_from_slice(&(imagenes.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * imagenes.len();
    let mut blobs: Vec<Vec<u8>> = Vec::new();
    for (w, h, color, mascara) in imagenes {
        let mut blob: Vec<u8> = Vec::new();
        let biSize = 40u32;
        let biHeight = *h * 2; // XOR + AND
        let tam_imagen = color.len() as u32 + mascara.len() as u32;
        blob.extend_from_slice(&biSize.to_le_bytes());
        blob.extend_from_slice(&w.to_le_bytes());
        blob.extend_from_slice(&biHeight.to_le_bytes());
        blob.extend_from_slice(&1u16.to_le_bytes());
        blob.extend_from_slice(&32u16.to_le_bytes());
        blob.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
        blob.extend_from_slice(&tam_imagen.to_le_bytes());
        for _ in 0..4 {
            blob.extend_from_slice(&0i32.to_le_bytes()); // resolución y colores
        }
        blob.extend_from_slice(color);
        blob.extend_from_slice(mascara);

        datos.push(if *w >= 256 { 0 } else { *w as u8 });
        datos.push(if *h >= 256 { 0 } else { *h as u8 });
        datos.push(0); // colores de paleta
        datos.push(0); // reservado
        datos.extend_from_slice(&1u16.to_le_bytes()); // planos
        datos.extend_from_slice(&32u16.to_le_bytes()); // bits por píxel
        datos.extend_from_slice(&(blob.len() as u32).to_le_bytes());
        datos.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += blob.len();
        blobs.push(blob);
    }
    for blob in blobs {
        datos.extend_from_slice(&blob);
    }
    std::fs::write(ruta, datos)
}

/// Busca `rc.exe` en el Windows SDK (la versión más nueva) o en el PATH.
fn buscar_rc() -> Option<PathBuf> {
    let mut bases: Vec<PathBuf> = Vec::new();
    if let Some(p) = std::env::var_os("ProgramFiles(x86)") {
        bases.push(PathBuf::from(p).join("Windows Kits").join("10").join("bin"));
    }
    if let Some(p) = std::env::var_os("ProgramFiles") {
        bases.push(PathBuf::from(p).join("Windows Kits").join("10").join("bin"));
    }
    let mut mejor: Option<(Vec<u32>, PathBuf)> = None;
    for base in bases {
        let Ok(entradas) = std::fs::read_dir(&base) else {
            continue;
        };
        for entrada in entradas.flatten() {
            let rc = entrada.path().join("x64").join("rc.exe");
            if !rc.is_file() {
                continue;
            }
            let version: Vec<u32> = entrada
                .file_name()
                .to_string_lossy()
                .split('.')
                .filter_map(|s| s.parse::<u32>().ok())
                .collect();
            if mejor.as_ref().map(|(v, _)| version > *v).unwrap_or(true) {
                mejor = Some((version, rc));
            }
        }
    }
    mejor.map(|(_, rc)| rc).or_else(|| {
        std::env::var_os("PATH").and_then(|paths| {
            std::env::split_paths(&paths)
                .map(|d| d.join("rc.exe"))
                .find(|p| p.is_file())
        })
    })
}
