//! Iconos del Shell de Windows convertidos a texturas que GPUI puede pintar.
//!
//! Los iconos se piden al Shell en tiempo de ejecución (IShellItemImageFactory),
//! nunca se copian recursos de Microsoft.

use std::mem::size_of;
use std::sync::Arc;

use gpui::RenderImage;
use image::{Frame, RgbaImage};
use windows::core::{GUID, PCWSTR};
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC, GetDIBits,
    GetObjectW, HBITMAP, HGDIOBJ, ReleaseDC,
};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree};
use windows::Win32::UI::Shell::{
    IShellItemImageFactory, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY, SIIGBF_THUMBNAILONLY,
    SHCreateItemFromIDList, SHCreateItemFromParsingName, SHGetKnownFolderIDList,
    SHGetSpecialFolderLocation,
};

// Identificadores de carpetas conocidas (knownfolder.h)
const FOLDER_DESCARGAS: u128 = 0x374DE290_123F_4565_9164_39C4925E467B;
const FOLDER_DOCUMENTOS: u128 = 0xFDD39AD0_238F_46AF_ADB4_6C85480369C7;
const FOLDER_IMAGENES: u128 = 0x33E28130_4E1E_4676_835A_98395C3BC3BB;
const FOLDER_MUSICA: u128 = 0x4BD8D571_6D19_48D3_BE97_422220080E43;
const FOLDER_VIDEOS: u128 = 0x18989B1D_99B5_455B_841C_AB7C74E4DDFC;
const FOLDER_ONEDRIVE: u128 = 0xA52BBA46_E9E1_435F_B3D9_28DAA648C0F6;

// Carpetas especiales (shlobj.h)
const CSIDL_DESKTOPDIRECTORY: i32 = 0x0010;
const CSIDL_DRIVES: i32 = 0x0011;
const CSIDL_NETWORK: i32 = 0x0012;

/// Iconos del Shell (16 px) usados por el marco estático.
#[derive(Clone, Default)]
pub struct Iconos {
    pub carpeta: Option<Arc<RenderImage>>,
    /// Icono de carpeta a 48, 96 y 256 px para las vistas de iconos.
    pub carpeta_48: Option<Arc<RenderImage>>,
    pub carpeta_96: Option<Arc<RenderImage>>,
    pub carpeta_256: Option<Arc<RenderImage>>,
    pub one_drive: Option<Arc<RenderImage>>,
    pub descargas: Option<Arc<RenderImage>>,
    pub escritorio: Option<Arc<RenderImage>>,
    pub documentos: Option<Arc<RenderImage>>,
    pub imagenes: Option<Arc<RenderImage>>,
    pub musica: Option<Arc<RenderImage>>,
    pub videos: Option<Arc<RenderImage>>,
    pub equipo: Option<Arc<RenderImage>>,
    pub disco_c: Option<Arc<RenderImage>>,
    pub disco_d: Option<Arc<RenderImage>>,
    pub red: Option<Arc<RenderImage>>,
}

impl Iconos {
    pub fn cargar() -> Self {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        let conocido = |id: u128| icono_conocida(id, 16);
        let iconos = Self {
            carpeta: icono_de_ruta(r"C:\Windows", 16),
            carpeta_48: icono_de_ruta(r"C:\Windows", 48),
            carpeta_96: icono_de_ruta(r"C:\Windows", 96),
            carpeta_256: icono_de_ruta(r"C:\Windows", 256),
            one_drive: conocido(FOLDER_ONEDRIVE),
            descargas: conocido(FOLDER_DESCARGAS),
            escritorio: icono_csidl(CSIDL_DESKTOPDIRECTORY, 16),
            documentos: conocido(FOLDER_DOCUMENTOS),
            imagenes: conocido(FOLDER_IMAGENES),
            musica: conocido(FOLDER_MUSICA),
            videos: conocido(FOLDER_VIDEOS),
            equipo: icono_csidl(CSIDL_DRIVES, 16),
            disco_c: icono_de_ruta(r"C:\", 16),
            disco_d: icono_de_ruta(r"D:\", 16),
            red: icono_csidl(CSIDL_NETWORK, 16),
        };
        if cfg!(debug_assertions) {
            let faltan: Vec<&str> = [
                ("carpeta", &iconos.carpeta),
                ("one_drive", &iconos.one_drive),
                ("descargas", &iconos.descargas),
                ("escritorio", &iconos.escritorio),
                ("documentos", &iconos.documentos),
                ("imagenes", &iconos.imagenes),
                ("musica", &iconos.musica),
                ("videos", &iconos.videos),
                ("equipo", &iconos.equipo),
                ("disco_c", &iconos.disco_c),
                ("disco_d", &iconos.disco_d),
                ("red", &iconos.red),
            ]
            .into_iter()
            .filter(|(_, i)| i.is_none())
            .map(|(n, _)| n)
            .collect();
            if !faltan.is_empty() {
                eprintln!("iconos no cargados: {}", faltan.join(", "));
            }
        }
        iconos
    }
}

fn a_utf16(texto: &str) -> Vec<u16> {
    texto.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Pide al Shell el icono de una ruta al tamaño pedido.
///
/// Puede llamarse desde el hilo de interfaz o desde un hilo de trabajo en segundo plano:
/// inicializa COM (STA) en el hilo actual si hace falta.
pub fn icono_de_ruta(ruta: &str, lado: i32) -> Option<Arc<RenderImage>> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    let ruta_w = a_utf16(ruta);
    unsafe {
        let fabrica: IShellItemImageFactory =
            SHCreateItemFromParsingName(PCWSTR(ruta_w.as_ptr()), None).ok()?;
        imagen_de_fabrica(&fabrica, lado)
    }
}

/// Pide al Shell una miniatura (thumbnail) de `ruta` a `lado` px, como las que muestran las
/// vistas de iconos y el panel de vista previa del Explorador. Si el archivo no tiene
/// proveedor de miniaturas (texto, ejecutables…), devuelve su icono del Shell al mismo tamaño.
pub fn miniatura_de_ruta(ruta: &str, lado: i32) -> Option<Arc<RenderImage>> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    let ruta_w = a_utf16(ruta);
    let fabrica: IShellItemImageFactory = match unsafe {
        SHCreateItemFromParsingName(PCWSTR(ruta_w.as_ptr()), None)
    } {
        Ok(f) => f,
        Err(_) => return icono_de_ruta(ruta, lado),
    };
    // Varios intentos: miniatura ajustada al tamaño; si el proveedor falla (algunos vídeos
    // grandes no admiten BIGGERSIZEOK o tardan en generar la miniatura), se prueba sin ese
    // flag y a 256 px antes de caer al icono genérico.
    let intentos: [(i32, windows::Win32::UI::Shell::SIIGBF); 3] = [
        (lado, SIIGBF_THUMBNAILONLY | SIIGBF_BIGGERSIZEOK),
        (lado, SIIGBF_THUMBNAILONLY),
        (lado.max(256), SIIGBF_THUMBNAILONLY | SIIGBF_BIGGERSIZEOK),
    ];
    for (lado_intento, flags) in intentos {
        let resultado = unsafe {
            fabrica.GetImage(SIZE { cx: lado_intento, cy: lado_intento }, flags)
        };
        if let Ok(hbm) = resultado {
            let imagen = unsafe { hbitmap_a_imagen(hbm) };
            let _ = unsafe { DeleteObject(HGDIOBJ(hbm.0)) };
            if imagen.is_some() {
                return imagen;
            }
        }
    }
    icono_de_ruta(ruta, lado)
}

/// Pide al Shell el icono de una carpeta conocida al tamaño pedido.
fn icono_conocida(id: u128, lado: i32) -> Option<Arc<RenderImage>> {
    let guid = GUID::from_u128(id);
    unsafe {
        let pidl = SHGetKnownFolderIDList(&guid, 0, None).ok()?;
        let resultado = SHCreateItemFromIDList::<IShellItemImageFactory>(pidl)
            .ok()
            .and_then(|fabrica| imagen_de_fabrica(&fabrica, lado));
        CoTaskMemFree(Some(pidl as *const _));
        resultado
    }
}

/// Pide al Shell el icono de una carpeta especial (CSIDL_*) al tamaño pedido.
fn icono_csidl(csidl: i32, lado: i32) -> Option<Arc<RenderImage>> {
    unsafe {
        let pidl = SHGetSpecialFolderLocation(None, csidl).ok()?;
        let resultado = SHCreateItemFromIDList::<IShellItemImageFactory>(pidl)
            .ok()
            .and_then(|fabrica| imagen_de_fabrica(&fabrica, lado));
        CoTaskMemFree(Some(pidl as *const _));
        resultado
    }
}

unsafe fn imagen_de_fabrica(
    fabrica: &IShellItemImageFactory,
    lado: i32,
) -> Option<Arc<RenderImage>> {
    unsafe { imagen_con_flags(fabrica, lado, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK) }
}

unsafe fn imagen_con_flags(
    fabrica: &IShellItemImageFactory,
    lado: i32,
    flags: windows::Win32::UI::Shell::SIIGBF,
) -> Option<Arc<RenderImage>> {
    unsafe {
        let hbm = fabrica
            .GetImage(SIZE { cx: lado, cy: lado }, flags)
            .ok()?;
        let imagen = hbitmap_a_imagen(hbm);
        let _ = DeleteObject(HGDIOBJ(hbm.0));
        imagen
    }
}

/// Convierte un HBITMAP de 32 bits a BGRA con alfa recto (formato de RenderImage).
unsafe fn hbitmap_a_imagen(hbm: HBITMAP) -> Option<Arc<RenderImage>> {
    unsafe {
        let mut bmp = BITMAP::default();
        let copiado = GetObjectW(
            HGDIOBJ(hbm.0),
            size_of::<BITMAP>() as i32,
            Some(&mut bmp as *mut _ as *mut _),
        );
        let (ancho, alto) = (bmp.bmWidth, bmp.bmHeight);
        if copiado == 0 || ancho <= 0 || alto <= 0 {
            return None;
        }

        let dc = GetDC(None);
        let mut bmi = BITMAPINFO::default();
        bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = ancho;
        bmi.bmiHeader.biHeight = -alto; // de arriba abajo
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB.0;

        let mut pixeles = vec![0u8; (ancho * alto * 4) as usize];
        let lineas = GetDIBits(
            dc,
            hbm,
            0,
            alto as u32,
            Some(pixeles.as_mut_ptr() as *mut _),
            &mut bmi,
            DIB_RGB_COLORS,
        );
        let _ = ReleaseDC(None, dc);
        if lineas == 0 {
            return None;
        }

        // IShellItemImageFactory devuelve alfa premultiplicado: se pasa a alfa recto.
        let mut tiene_alfa = false;
        for p in pixeles.chunks_exact(4) {
            if p[3] != 0 {
                tiene_alfa = true;
                break;
            }
        }
        if tiene_alfa {
            for p in pixeles.chunks_exact_mut(4) {
                let a = p[3] as u32;
                if a == 255 {
                    continue;
                }
                if a == 0 {
                    p[0] = 0;
                    p[1] = 0;
                    p[2] = 0;
                } else {
                    p[0] = ((p[0] as u32 * 255) / a).min(255) as u8;
                    p[1] = ((p[1] as u32 * 255) / a).min(255) as u8;
                    p[2] = ((p[2] as u32 * 255) / a).min(255) as u8;
                }
            }
        } else {
            for p in pixeles.chunks_exact_mut(4) {
                p[3] = 255;
            }
        }

        let buffer = RgbaImage::from_raw(ancho as u32, alto as u32, pixeles)?;
        Some(Arc::new(RenderImage::new(vec![Frame::new(buffer)])))
    }
}
