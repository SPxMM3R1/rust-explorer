//! Listado real de carpetas y formato de columnas.
//!
//! Ideas tomadas de los tres proyectos de referencia:
//! - **rustyfiles** (`crates/rf-win/src/listing.rs`, `datefmt.rs`, `fileinfo.rs`, `known.rs`):
//!   `FindFirstFileExW` con `FindExInfoBasic` + `FIND_FIRST_EX_LARGE_FETCH` y reintento en
//!   modo estándar; fechas con `GetDateFormatEx`/`GetTimeFormatEx` según el formato regional
//!   del usuario; nombres de tipo con `AssocQueryStringW`; rutas con `SHGetKnownFolderPath`.
//! - **WinRust** (`plugins/rust-explorer/src/listing/rows.rs`, `sh/fileop.rs`):
//!   formato de tamaños estilo Explorador y `SYSTEMTIME` local.
//! - **cajonera** (`crates/cajonera-core/src/fs/sort.rs`, `core/listing.rs`):
//!   orden natural con carpetas primero y listados como generaciones cancelables.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::ffi::c_void;
use std::mem::size_of;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use gpui::RenderImage;
use windows::core::{GUID, Interface, PCSTR, PCWSTR, PWSTR};
use windows::Win32::Foundation::{ERROR_NO_MORE_FILES, FILETIME, GetLastError, SYSTEMTIME};
use windows::Win32::Globalization::{
    DATE_SHORTDATE, ENUM_DATE_FORMATS_FLAGS, GetDateFormatEx, GetLocaleInfoEx, GetTimeFormatEx,
    LOCALE_SSHORTDATE, TIME_NOSECONDS,
};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::Storage::FileSystem::{
    FIND_FIRST_EX_FLAGS, FIND_FIRST_EX_LARGE_FETCH, FILE_ATTRIBUTE_DIRECTORY,
    FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_NORMAL, FILE_ATTRIBUTE_SYSTEM, FindClose,
    FindExInfoBasic, FindExInfoStandard, FindExSearchNameMatch, FileTimeToLocalFileTime,
    FindFirstFileExW, FindNextFileW, GetDiskFreeSpaceExW, GetDriveTypeW, GetVolumeInformationW,
    WIN32_FIND_DATAW,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
};
use windows::Win32::System::Time::FileTimeToSystemTime;
use windows::Win32::Foundation::{HANDLE, HGLOBAL, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, RegisterClipboardFormatW,
    SetClipboardData,
};
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{
    ASSOCF_INIT_IGNOREUNKNOWN, ASSOCSTR_FRIENDLYDOCNAME, AssocQueryStringW,
    CMF_EXPLORE, CMF_NORMAL, CMIC_MASK_PTINVOKE, CMINVOKECOMMANDINFO, CMINVOKECOMMANDINFOEX, DROPFILES,
    DragQueryFileW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOCONFIRMMKDIR, FOF_NOERRORUI,
    FOF_RENAMEONCOLLISION, FOF_WANTNUKEWARNING, FileOperation, HDROP, IContextMenu, IContextMenu2,
    IContextMenu3, IFileOperation, DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass,
    IFileOperationProgressSink, ILCreateFromPathW, ILFree, IShellFolder, IShellItem,
    KF_FLAG_DEFAULT, SHBindToObject, SHBindToParent, SHCreateItemFromParsingName, SHFILEINFOW,
    SHGFI_TYPENAME, SHGFI_USEFILEATTRIBUTES, SHGetFileInfoW, SHGetKnownFolderPath, ShellExecuteW,
    StrCmpLogicalW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreatePopupMenu, DestroyMenu, GetCursorPos, PostMessageW, SW_SHOWNORMAL, SetForegroundWindow,
    TPM_LEFTALIGN, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenuEx, WM_DRAWITEM, WM_INITMENUPOPUP,
    WM_MEASUREITEM, WM_MENUCHAR, WM_NULL,
};
use std::cell::RefCell;

use crate::iconos::icono_de_ruta;

// Carpetas conocidas usadas por el panel lateral (knownfolder.h)
const FOLDER_DESCARGAS: u128 = 0x374DE290_123F_4565_9164_39C4925E467B;
const FOLDER_ESCRITORIO: u128 = 0xB4BFCC3A_DB2C_424C_B029_7FE99A87C641;
const FOLDER_DOCUMENTOS: u128 = 0xFDD39AD0_238F_46AF_ADB4_6C85480369C7;
const FOLDER_IMAGENES: u128 = 0x33E28130_4E1E_4676_835A_98395C3BC3BB;
const FOLDER_MUSICA: u128 = 0x4BD8D571_6D19_48D3_BE97_422220080E43;
const FOLDER_VIDEOS: u128 = 0x18989B1D_99B5_455B_841C_AB7C74E4DDFC;
const FOLDER_ONEDRIVE: u128 = 0xA52BBA46_E9E1_435F_B3D9_28DAA648C0F6;

/// Una fila de la lista (carpeta o archivo).
#[derive(Clone)]
pub struct Entrada {
    pub nombre: String,
    pub ruta: PathBuf,
    pub es_carpeta: bool,
    pub fecha: String,
    pub tipo: String,
    /// Vacío en carpetas, como en el Explorador.
    pub tamano: String,
    #[allow(dead_code)]
    pub bytes: u64,
    /// En unidades: espacio libre y capacidad total (para la barra de capacidad de "Este equipo").
    pub libre: u64,
    pub total: u64,
    /// FILETIME de última modificación (para ordenar más adelante).
    #[allow(dead_code)]
    pub modificado: u64,
    /// Icono de 16 px del Shell; las carpetas lo dejan en `None` y la vista usa el genérico.
    pub icono: Option<Arc<RenderImage>>,
    /// `true` si el icono conviene pedirlo por archivo (ejecutables, accesos directos…):
    /// la vista lo hace en segundo plano y mientras tanto muestra el genérico de su extensión.
    pub propia_icono: bool,
}

/// Resultado de listar una carpeta.
#[allow(dead_code)]
pub enum ErrorListado {
    Cancelado,
    Mensaje(String),
}

/// Rutas reales de las carpetas conocidas (para navegar desde el panel lateral).
#[derive(Clone, Default)]
pub struct RutasConocidas {
    pub one_drive: Option<PathBuf>,
    pub descargas: Option<PathBuf>,
    pub escritorio: Option<PathBuf>,
    pub documentos: Option<PathBuf>,
    pub imagenes: Option<PathBuf>,
    pub musica: Option<PathBuf>,
    pub videos: Option<PathBuf>,
}

impl RutasConocidas {
    pub fn cargar() -> Self {
        Self {
            one_drive: ruta_conocida(FOLDER_ONEDRIVE).or_else(|| {
                let perfil = std::env::var_os("USERPROFILE")?;
                let p = PathBuf::from(perfil).join("OneDrive");
                p.is_dir().then_some(p)
            }),
            descargas: ruta_conocida(FOLDER_DESCARGAS),
            escritorio: ruta_conocida(FOLDER_ESCRITORIO),
            documentos: ruta_conocida(FOLDER_DOCUMENTOS),
            imagenes: ruta_conocida(FOLDER_IMAGENES),
            musica: ruta_conocida(FOLDER_MUSICA),
            videos: ruta_conocida(FOLDER_VIDEOS),
        }
    }
}

fn ruta_conocida(id: u128) -> Option<PathBuf> {
    let guid = GUID::from_u128(id);
    unsafe {
        let p = SHGetKnownFolderPath(&guid, KF_FLAG_DEFAULT, None).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const _));
        s.filter(|s| !s.is_empty()).map(PathBuf::from)
    }
}

/// Lista `ruta` en un hilo de trabajo. Llama a `cancelado` entre entradas.
///
/// Usa `FindFirstFileExW` con registros básicos y lectura en bloque; si el volumen no
/// admite esa forma rápida (códigos 18, 87, 50 o 1) reintenta con la forma estándar.
pub fn listar(ruta: &Path, mostrar_ocultos: bool) -> Result<Vec<Entrada>, ErrorListado> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    let patron = patron_busqueda(ruta);
    let mut datos = WIN32_FIND_DATAW::default();
    let mut handle = unsafe {
        FindFirstFileExW(
            PCWSTR(patron.as_ptr()),
            FindExInfoBasic,
            &mut datos as *mut _ as *mut c_void,
            FindExSearchNameMatch,
            None,
            FIND_FIRST_EX_LARGE_FETCH,
        )
    };
    if handle.is_err() {
        let err = unsafe { GetLastError() };
        if matches!(err.0, 18 | 87 | 50 | 1) {
            handle = unsafe {
                FindFirstFileExW(
                    PCWSTR(patron.as_ptr()),
                    FindExInfoStandard,
                    &mut datos as *mut _ as *mut c_void,
                    FindExSearchNameMatch,
                    None,
                    FIND_FIRST_EX_FLAGS(0),
                )
            };
        }
        if handle.is_err() {
            let err = unsafe { GetLastError() };
            if cfg!(debug_assertions) {
                let patron_txt: Vec<u16> = patron[..patron.len().saturating_sub(1)].to_vec();
                eprintln!(
                    "listar: fallo {} con patron {:?} (codigo {})",
                    ruta.display(),
                    String::from_utf16_lossy(&patron_txt),
                    err.0
                );
            }
            return Err(ErrorListado::Mensaje(mensaje_error(err.0)));
        }
    }
    let handle = handle.unwrap();

    let mut salida: Vec<Entrada> = Vec::new();
    // Caché de iconos por extensión para no preguntar al Shell cien veces por lo mismo
    // (los ejecutables, accesos directos e iconos sí llevan icono propio).
    let mut iconos_por_ext: HashMap<String, Option<Arc<RenderImage>>> = HashMap::new();
    loop {
        let nombre = utf16_hasta_nulo(&datos.cFileName);
        let attrs = datos.dwFileAttributes;
        // Como el Explorador con la configuración del usuario: ocultos y sistema no se muestran
        // salvo que «Mostrar > Elementos ocultos» esté activado.
        let oculto = attrs & (FILE_ATTRIBUTE_HIDDEN.0 | FILE_ATTRIBUTE_SYSTEM.0) != 0;
        if nombre != "." && nombre != ".." && (mostrar_ocultos || !oculto) {
            let es_carpeta = attrs & FILE_ATTRIBUTE_DIRECTORY.0 != 0;
            let ft = ((datos.ftLastWriteTime.dwHighDateTime as u64) << 32)
                | datos.ftLastWriteTime.dwLowDateTime as u64;
            let bytes = ((datos.nFileSizeHigh as u64) << 32) | datos.nFileSizeLow as u64;
            let ruta_hijo = ruta.join(&nombre);
            let (tipo, icono, propia_icono) = if es_carpeta {
                (tipo_carpeta().to_string(), None, false)
            } else {
                let ext = Path::new(&nombre)
                    .extension()
                    .map(|e| e.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let propia = matches!(
                    ext.to_ascii_lowercase().as_str(),
                    "exe" | "lnk" | "ico" | "cur" | "url" | "msi" | "cpl" | "scr" | "appref-ms"
                );
                // Un solo icono por extensión en el listado; los propios se refinan luego
                // en la vista, solo para las filas visibles (como el pool de miniaturas de rustyfiles).
                let icono = iconos_por_ext
                    .entry(ext.to_ascii_lowercase())
                    .or_insert_with(|| icono_de_ruta(&ruta_hijo.to_string_lossy(), 16))
                    .clone();
                (tipo_archivo(&ext), icono, propia)
            };
            salida.push(Entrada {
                nombre,
                ruta: ruta_hijo,
                es_carpeta,
                fecha: fecha_local(ft),
                tipo,
                tamano: if es_carpeta { String::new() } else { texto_tamano(bytes) },
                bytes,
                libre: 0,
                total: 0,
                modificado: ft,
                icono,
                propia_icono,
            });
        }
        if unsafe { FindNextFileW(handle, &mut datos) }.is_err() {
            let err = unsafe { GetLastError() };
            unsafe {
                let _ = FindClose(handle);
            }
            if err != ERROR_NO_MORE_FILES {
                return Err(ErrorListado::Mensaje(mensaje_error(err.0)));
            }
            break;
        }
    }
    ordenar(&mut salida);
    Ok(salida)
}

/// Patrón `\\?\ruta\*` en UTF-16 con NUL final (rutas largas incluidas).
fn patron_busqueda(ruta: &Path) -> Vec<u16> {
    let texto = ruta.to_string_lossy();
    let mut base: Vec<u16> = if texto.starts_with(r"\\?\") {
        texto.encode_utf16().collect()
    } else if let Some(unc) = texto.strip_prefix(r"\\") {
        format!(r"\\?\UNC\{unc}").encode_utf16().collect()
    } else {
        format!(r"\\?\{texto}").encode_utf16().collect()
    };
    if base.last() != Some(&(b'\\' as u16)) {
        base.push(b'\\' as u16);
    }
    base.push(b'*' as u16);
    base.push(0);
    base
}

fn a_utf16(texto: &str) -> Vec<u16> {
    texto.encode_utf16().chain(std::iter::once(0)).collect()
}

fn utf16_hasta_nulo(buf: &[u16]) -> String {
    let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..n])
}

/// Ruta virtual de la vista "Este equipo" (lista de unidades).
/// ¿Es una imagen o un vídeo? El Shell suele darles miniatura (thumbnail) en las vistas.
pub fn es_multimedia(ruta: &Path) -> bool {
    let Some(ext) = ruta.extension() else {
        return false;
    };
    let ext = ext.to_string_lossy().to_ascii_lowercase();
    matches!(
        ext.as_str(),
        "jpg" | "jpeg" | "jfif" | "png" | "gif" | "bmp" | "webp" | "tif" | "tiff" | "heic"
            | "heif" | "avif" | "mp4" | "m4v" | "mkv" | "avi" | "mov" | "wmv" | "webm" | "mpg"
            | "mpeg" | "flv" | "3gp" | "ts" | "mts" | "m2ts" | "pdf" | "docx" | "xlsx" | "pptx"
    )
}

pub const ESTE_EQUIPO: &str = "::EsteEquipo";

/// ¿Es la ruta virtual "Este equipo"?
pub fn es_este_equipo(ruta: &Path) -> bool {
    ruta.as_os_str() == ESTE_EQUIPO
}

/// Lista las unidades locales disponibles (vista "Este equipo").
pub fn listar_unidades() -> Result<Vec<Entrada>, ErrorListado> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    let mut salida: Vec<Entrada> = Vec::new();
    for i in 0..26u8 {
        let letra = (b'A' + i) as char;
        let root = format!("{letra}:\\");
        let rw = a_utf16(&root);
        let tipo = unsafe { GetDriveTypeW(PCWSTR(rw.as_ptr())) };
        // 2 = extraíble, 3 = fijo, 6 = RAM; se omiten red, CD y desconocidas
        if !matches!(tipo, 2 | 3 | 6) {
            continue;
        }
        let mut libre = 0u64;
        let mut total = 0u64;
        let lista = unsafe {
            GetDiskFreeSpaceExW(PCWSTR(rw.as_ptr()), Some(&mut libre), Some(&mut total), None)
        }
        .is_ok();
        if !lista {
            continue;
        }
        let nombre = if letra == 'C' || letra == 'D' {
            etiqueta_unidad(letra)
        } else {
            let mut etiqueta = [0u16; 64];
            let hay = unsafe {
                GetVolumeInformationW(PCWSTR(rw.as_ptr()), Some(&mut etiqueta), None, None, None, None)
            }
            .is_ok();
            let s = if hay { utf16_hasta_nulo(&etiqueta) } else { String::new() };
            if s.trim().is_empty() {
                format!("{letra}:")
            } else {
                format!("{} ({letra}:)", s.trim())
            }
        };
        let tipo_txt = match tipo {
            2 => "Disco extraíble".to_string(),
            6 => "Unidad de RAM".to_string(),
            _ => "Disco local".to_string(),
        };
        salida.push(Entrada {
            nombre,
            ruta: PathBuf::from(&root),
            es_carpeta: true,
            fecha: String::new(),
            tipo: tipo_txt,
            tamano: format!(
                "{} disponibles de {}",
                texto_capacidad(libre),
                texto_capacidad(total)
            ),
            bytes: total,
            libre,
            total,
            modificado: 0,
            icono: icono_de_ruta(&root, 16),
            propia_icono: false,
        });
    }
    Ok(salida)
}

/// Columna por la que se ordena la lista.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Columna {
    Nombre,
    Fecha,
    Tipo,
    Tamano,
}

/// Criterio de orden: columna y sentido.
#[derive(Clone, Copy)]
pub struct Orden {
    pub columna: Columna,
    pub ascendente: bool,
}

impl Default for Orden {
    fn default() -> Self {
        Self {
            columna: Columna::Nombre,
            ascendente: true,
        }
    }
}

/// Orden del Explorador: carpetas primero y, dentro de cada grupo, la columna pedida
/// con el nombre en orden lógico de Windows como desempate.
pub fn ordenar_por(entradas: &mut [Entrada], orden: Orden) {
    entradas.sort_by(|a, b| {
        b.es_carpeta
            .cmp(&a.es_carpeta)
            .then_with(|| {
                let c = match orden.columna {
                    Columna::Nombre => comparar_nombres(&a.nombre, &b.nombre),
                    Columna::Fecha => a.modificado.cmp(&b.modificado),
                    Columna::Tipo => a
                        .tipo
                        .to_lowercase()
                        .cmp(&b.tipo.to_lowercase()),
                    Columna::Tamano => a.bytes.cmp(&b.bytes),
                };
                if orden.ascendente {
                    c
                } else {
                    c.reverse()
                }
            })
            .then_with(|| comparar_nombres(&a.nombre, &b.nombre))
    });
}

/// Orden por defecto del listado: nombre ascendente.
fn ordenar(entradas: &mut [Entrada]) {
    ordenar_por(entradas, Orden::default());
}

fn comparar_nombres(a: &str, b: &str) -> Ordering {
    let aw: Vec<u16> = a.encode_utf16().chain(std::iter::once(0)).collect();
    let bw: Vec<u16> = b.encode_utf16().chain(std::iter::once(0)).collect();
    let r = unsafe { StrCmpLogicalW(PCWSTR(aw.as_ptr()), PCWSTR(bw.as_ptr())) };
    r.cmp(&0)
}

/// Formato regional del usuario para la fecha corta (p. ej. `dd-MM-yyyy`).
fn patron_fecha_corto() -> Option<Vec<u16>> {
    static PATRON: OnceLock<Option<Vec<u16>>> = OnceLock::new();
    PATRON
        .get_or_init(|| {
            let mut buf = [0u16; 80];
            let n = unsafe { GetLocaleInfoEx(PCWSTR::null(), LOCALE_SSHORTDATE, Some(&mut buf)) };
            if n <= 1 {
                None
            } else {
                let n = n as usize;
                Some(buf[..n.min(buf.len())].to_vec())
            }
        })
        .clone()
}

/// Fecha y hora local con el formato regional del sistema, sin segundos
/// (en es-CL: `15-05-2026 22:29`, `05-09-2026 9:14`).
pub fn fecha_local(ft: u64) -> String {
    if ft == 0 {
        return String::new();
    }
    let filetime = FILETIME {
        dwLowDateTime: ft as u32,
        dwHighDateTime: (ft >> 32) as u32,
    };
    let mut local = FILETIME::default();
    let mut st = SYSTEMTIME::default();
    unsafe {
        if FileTimeToLocalFileTime(&filetime, &mut local).is_err() {
            return String::new();
        }
        if FileTimeToSystemTime(&local, &mut st).is_err() {
            return String::new();
        }
    }
    let mut fecha = [0u16; 80];
    let dn = match patron_fecha_corto() {
        Some(patron) => unsafe {
            GetDateFormatEx(
                PCWSTR::null(),
                ENUM_DATE_FORMATS_FLAGS(0),
                Some(&st),
                PCWSTR(patron.as_ptr()),
                Some(&mut fecha),
                PCWSTR::null(),
            )
        },
        None => unsafe {
            GetDateFormatEx(
                PCWSTR::null(),
                DATE_SHORTDATE,
                Some(&st),
                PCWSTR::null(),
                Some(&mut fecha),
                PCWSTR::null(),
            )
        },
    };
    let mut hora = [0u16; 80];
    let tn = unsafe {
        GetTimeFormatEx(
            PCWSTR::null(),
            TIME_NOSECONDS,
            Some(&st),
            PCWSTR::null(),
            Some(&mut hora),
        )
    };
    if dn <= 1 || tn <= 1 {
        return String::new();
    }
    let f = String::from_utf16_lossy(&fecha[..dn as usize - 1]);
    let t = String::from_utf16_lossy(&hora[..tn as usize - 1]);
    format!("{f} {t}")
}

/// Nombre de tipo que da Windows a una carpeta ("Carpeta de archivos" en es-MX).
fn tipo_carpeta() -> &'static str {
    static TIPO: OnceLock<String> = OnceLock::new();
    TIPO.get_or_init(|| {
        let mut info = SHFILEINFOW::default();
        let muestra: Vec<u16> = "x".encode_utf16().chain(std::iter::once(0)).collect();
        let r = unsafe {
            SHGetFileInfoW(
                PCWSTR(muestra.as_ptr()),
                FILE_ATTRIBUTE_DIRECTORY,
                Some(&mut info),
                size_of::<SHFILEINFOW>() as u32,
                SHGFI_TYPENAME | SHGFI_USEFILEATTRIBUTES,
            )
        };
        if r != 0 {
            let s = utf16_hasta_nulo(&info.szTypeName);
            if !s.is_empty() {
                return s;
            }
        }
        "Carpeta de archivos".to_string()
    })
}

/// Nombre de tipo que Windows da a los archivos con esa extensión.
fn tipo_archivo(ext: &str) -> String {
    static CACHE: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let clave = ext.to_ascii_lowercase();
    if let Some(v) = cache.lock().unwrap().get(&clave) {
        return v.clone();
    }
    let mut valor = String::new();
    if !ext.is_empty() {
        let consulta: Vec<u16> = format!(".{ext}").encode_utf16().chain(std::iter::once(0)).collect();
        let mut buf = [0u16; 512];
        let mut len = buf.len() as u32;
        let hr = unsafe {
            AssocQueryStringW(
                ASSOCF_INIT_IGNOREUNKNOWN,
                ASSOCSTR_FRIENDLYDOCNAME,
                PCWSTR(consulta.as_ptr()),
                PCWSTR::null(),
                Some(PWSTR(buf.as_mut_ptr())),
                &mut len,
            )
        };
        if hr.is_ok() {
            valor = utf16_hasta_nulo(&buf);
        }
    }
    if valor.is_empty() {
        // Respaldo con el nombre de tipo del Shell para un archivo genérico con esa extensión.
        let mut info = SHFILEINFOW::default();
        let muestra: Vec<u16> = format!("x.{}", ext.to_ascii_lowercase())
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let r = unsafe {
            SHGetFileInfoW(
                PCWSTR(muestra.as_ptr()),
                FILE_ATTRIBUTE_NORMAL,
                Some(&mut info),
                size_of::<SHFILEINFOW>() as u32,
                SHGFI_TYPENAME | SHGFI_USEFILEATTRIBUTES,
            )
        };
        if r != 0 {
            valor = utf16_hasta_nulo(&info.szTypeName);
        }
    }
    if valor.is_empty() {
        valor = if ext.is_empty() {
            "Archivo".to_string()
        } else {
            format!("Archivo {}", ext.to_ascii_uppercase())
        };
    }
    cache.lock().unwrap().insert(clave, valor.clone());
    valor
}

/// Capacidad de una unidad al estilo del Explorador: `254 GB`, `928 GB` (redondeado a GB).
fn texto_capacidad(bytes: u64) -> String {
    const GB: u64 = 1024 * 1024 * 1024;
    if bytes >= GB {
        format!("{:.0} GB", bytes as f64 / GB as f64)
    } else {
        texto_tamano(bytes)
    }
}

/// Tamaño con el estilo del Explorador: `0 KB`, `12 KB`, `1,5 MB`, `2,13 GB`.
pub fn texto_tamano(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;
    if bytes < MB {
        format!("{} KB", bytes.div_ceil(KB))
    } else if bytes < GB {
        format!("{:.1} MB", bytes as f64 / MB as f64).replace('.', ",")
    } else {
        format!("{:.2} GB", bytes as f64 / GB as f64).replace('.', ",")
    }
}

fn mensaje_error(codigo: u32) -> String {
    match codigo {
        5 => "No se puede tener acceso a esta carpeta.".to_string(),
        2 | 3 => "No se encuentra la ruta.".to_string(),
        15 | 21 | 1112 => "No hay ningún disco en la unidad.".to_string(),
        123 | 161 | 267 => "El nombre de la carpeta no es válido.".to_string(),
        otro => format!("Error de listado (código {otro})."),
    }
}

/// Compara rutas de Windows sin distinguir mayúsculas ni la barra final.
pub fn misma_ruta(a: &Path, b: &Path) -> bool {
    let na = normalizar(a);
    let nb = normalizar(b);
    na.eq_ignore_ascii_case(&nb)
}

fn normalizar(ruta: &Path) -> String {
    let s = ruta.to_string_lossy();
    let s = s.strip_prefix(r"\\?\").unwrap_or(&s);
    if s.len() > 3 {
        s.trim_end_matches(['\\', '/']).to_string()
    } else {
        s.to_string()
    }
}

/// `true` si `ruta` está dentro de `base` (o es la misma).
pub fn dentro_de(ruta: &Path, base: &Path) -> bool {
    let r = normalizar(ruta).to_ascii_lowercase();
    let b = normalizar(base).to_ascii_lowercase();
    r == b || r.starts_with(&format!("{b}\\"))
}

/// Letra de unidad de una ruta (`C:\...`), en mayúscula.
pub fn letra_unidad(ruta: &Path) -> Option<char> {
    let s = ruta.to_string_lossy();
    let s = s.strip_prefix(r"\\?\").unwrap_or(&s);
    let b = s.as_bytes();
    if b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':' {
        Some((b[0] as char).to_ascii_uppercase())
    } else {
        None
    }
}

/// Nombre amigable de una unidad raíz ("Windows (C:)", "Disco local (D:)"), como en las migas.
pub fn etiqueta_unidad(letra: char) -> String {
    match letra.to_ascii_uppercase() {
        'C' => "Windows (C:)".to_string(),
        'D' => "Disco local (D:)".to_string(),
        otra => format!("{otra}:"),
    }
}

/// ¿Es la raíz de una unidad (`C:\`)?
pub fn es_raiz_unidad(ruta: &Path) -> bool {
    let s = normalizar(ruta);
    let b = s.as_bytes();
    b.len() == 2 && b[0].is_ascii_alphabetic() && b[1] == b':'
}

/// Nombre que usa el Explorador para "Buscar en ...".
pub fn nombre_para_buscar(ruta: &Path) -> String {
    if es_este_equipo(ruta) {
        return "Este equipo".to_string();
    }
    if es_raiz_unidad(ruta) {
        return letra_unidad(ruta)
            .map(etiqueta_unidad)
            .unwrap_or_else(|| ruta.to_string_lossy().into_owned());
    }
    if let Some(nombre) = ruta.file_name() {
        return nombre.to_string_lossy().into_owned();
    }
    if let Some(letra) = letra_unidad(ruta) {
        return etiqueta_unidad(letra);
    }
    ruta.to_string_lossy().into_owned()
}

/// Título de la pestaña: la ruta completa (como en la captura) o la etiqueta de la unidad.
pub fn titulo_pestana(ruta: &Path) -> String {
    if es_este_equipo(ruta) {
        return "Este equipo".to_string();
    }
    if es_raiz_unidad(ruta) {
        return letra_unidad(ruta)
            .map(etiqueta_unidad)
            .unwrap_or_else(|| ruta.to_string_lossy().into_owned());
    }
    let s = ruta.to_string_lossy().into_owned();
    let s = s.strip_prefix(r"\\?\").unwrap_or(&s).to_string();
    s.trim_end_matches('\\').to_string()
}

// ---------------------------------------------------------------------------
// Abrir con el programa predeterminado
// ---------------------------------------------------------------------------

/// Abre `ruta` con el programa predeterminado de Windows en un hilo aparte
/// (como el doble clic del Explorador).
pub fn abrir_con_sistema(ruta: &Path) {
    let ruta = ruta.to_path_buf();
    std::thread::spawn(move || {
        let archivo = a_utf16(&ruta.to_string_lossy());
        let verbo = a_utf16("open");
        unsafe {
            let _ = ShellExecuteW(
                None,
                PCWSTR(verbo.as_ptr()),
                PCWSTR(archivo.as_ptr()),
                PCWSTR::null(),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            );
        }
    });
}

// ---------------------------------------------------------------------------
// Portapapeles: CF_HDROP + "Preferred DropEffect" (compatible con el Explorador real)
// ---------------------------------------------------------------------------

fn abrir_portapapeles() -> bool {
    for _ in 0..12 {
        if unsafe { OpenClipboard(None) }.is_ok() {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
    false
}

/// Copia (o marca para cortar) rutas al portapapeles como archivos, igual que el Explorador:
/// `CF_HDROP` + el formato `Preferred DropEffect` (1 = copiar, 2 = mover).
pub fn copiar_al_portapapeles(rutas: &[PathBuf], cortar: bool) -> bool {
    if rutas.is_empty() {
        return false;
    }
    unsafe {
        if !abrir_portapapeles() {
            return false;
        }
        let resultado = (|| -> bool {
            if EmptyClipboard().is_err() {
                return false;
            }
            // Lista doble-NUL de rutas UTF-16
            let mut lista: Vec<u16> = Vec::new();
            for r in rutas {
                lista.extend(r.to_string_lossy().encode_utf16());
                lista.push(0);
            }
            lista.push(0);
            let cabecera = size_of::<DROPFILES>();
            let total = cabecera + lista.len() * 2;
            let Ok(hmem) = GlobalAlloc(GMEM_MOVEABLE, total) else {
                return false;
            };
            let destino = GlobalLock(hmem) as *mut u8;
            if destino.is_null() {
                return false;
            }
            let df = DROPFILES {
                pFiles: cabecera as u32,
                pt: POINT { x: 0, y: 0 },
                fNC: false.into(),
                fWide: true.into(),
            };
            std::ptr::copy_nonoverlapping(&df as *const DROPFILES as *const u8, destino, cabecera);
            std::ptr::copy_nonoverlapping(
                lista.as_ptr() as *const u8,
                destino.add(cabecera),
                lista.len() * 2,
            );
            let _ = GlobalUnlock(hmem);
            if SetClipboardData(15, Some(HANDLE(hmem.0))).is_err() {
                return false;
            }
            // Efecto preferido (cortar o copiar)
            let nombre = a_utf16("Preferred DropEffect");
            let formato = RegisterClipboardFormatW(PCWSTR(nombre.as_ptr()));
            if formato != 0 {
                if let Ok(hmem2) = GlobalAlloc(GMEM_MOVEABLE, 4) {
                    let p = GlobalLock(hmem2) as *mut u32;
                    if !p.is_null() {
                        // DROPEFFECT_COPY = 1, DROPEFFECT_MOVE = 2
                        *p = if cortar { 2 } else { 1 };
                        let _ = GlobalUnlock(hmem2);
                        let _ = SetClipboardData(formato, Some(HANDLE(hmem2.0)));
                    }
                }
            }
            true
        })();
        let _ = CloseClipboard();
        resultado
    }
}

/// Lee archivos del portapapeles (`CF_HDROP`). Devuelve las rutas y si venían marcadas para cortar.
pub fn leer_portapapeles() -> Option<(Vec<PathBuf>, bool)> {
    unsafe {
        if !abrir_portapapeles() {
            return None;
        }
        let resultado = (|| -> Option<(Vec<PathBuf>, bool)> {
            let handle = GetClipboardData(15).ok()?;
            let hdrop = HDROP(handle.0);
            let cantidad = DragQueryFileW(hdrop, 0xFFFF_FFFF, None);
            let mut rutas: Vec<PathBuf> = Vec::new();
            for i in 0..cantidad {
                let largo = DragQueryFileW(hdrop, i, None) as usize;
                if largo == 0 {
                    continue;
                }
                let mut buf = vec![0u16; largo + 1];
                let copiado = DragQueryFileW(hdrop, i, Some(&mut buf)) as usize;
                let s = String::from_utf16_lossy(&buf[..copiado.min(largo)]);
                if !s.is_empty() {
                    rutas.push(PathBuf::from(s));
                }
            }
            let mut cortar = false;
            let nombre = a_utf16("Preferred DropEffect");
            let formato = RegisterClipboardFormatW(PCWSTR(nombre.as_ptr()));
            if formato != 0 {
                if let Ok(hmem) = GetClipboardData(formato) {
                    let p = GlobalLock(HGLOBAL(hmem.0)) as *const u32;
                    if !p.is_null() {
                        let efecto = *p;
                        let _ = GlobalUnlock(HGLOBAL(hmem.0));
                        if efecto & 2 != 0 && efecto & 1 == 0 {
                            cortar = true;
                        }
                    }
                }
            }
            if rutas.is_empty() {
                None
            } else {
                Some((rutas, cortar))
            }
        })();
        let _ = CloseClipboard();
        resultado
    }
}

/// Lee texto Unicode del portapapeles (`CF_UNICODETEXT`), p. ej. para pegarlo en la barra de dirección.
pub fn leer_texto_portapapeles() -> Option<String> {
    unsafe {
        if !abrir_portapapeles() {
            return None;
        }
        let resultado = (|| -> Option<String> {
            let handle = GetClipboardData(13).ok()?; // CF_UNICODETEXT
            let puntero = GlobalLock(HGLOBAL(handle.0)) as *const u16;
            if puntero.is_null() {
                return None;
            }
            let mut n = 0usize;
            while n < 32768 && *puntero.add(n) != 0 {
                n += 1;
            }
            let texto = String::from_utf16_lossy(std::slice::from_raw_parts(puntero, n));
            let _ = GlobalUnlock(HGLOBAL(handle.0));
            (!texto.is_empty()).then_some(texto)
        })();
        let _ = CloseClipboard();
        resultado
    }
}

// ---------------------------------------------------------------------------
// Operaciones de archivos con IFileOperation (mismo patrón que WinRust sh/fileop.rs)
// ---------------------------------------------------------------------------

fn item_shell(ruta: &Path) -> Option<IShellItem> {
    let w = a_utf16(&ruta.to_string_lossy());
    unsafe { SHCreateItemFromParsingName(PCWSTR(w.as_ptr()), None).ok() }
}

fn nueva_operacion(flags: windows::Win32::UI::Shell::FILEOPERATION_FLAGS) -> Result<IFileOperation, String> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let fo: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)
            .map_err(|_| "No se pudo iniciar la operación del Shell.".to_string())?;
        fo.SetOperationFlags(flags)
            .map_err(|e| e.message().to_string())?;
        Ok(fo)
    }
}

fn terminar_operacion(fo: &IFileOperation) -> Result<(), String> {
    unsafe {
        fo.PerformOperations()
            .map_err(|e| e.message().to_string())?;
        if fo
            .GetAnyOperationsAborted()
            .map_err(|e| e.message().to_string())?
            .as_bool()
        {
            return Err("Operación cancelada.".to_string());
        }
    }
    Ok(())
}

/// Envía a la papelera de reciclaje (o borra definitivamente si `permanente`), con `IFileOperation`:
/// con `FOF_ALLOWUNDO` va a la papelera sin preguntar, como el Explorador.
pub fn eliminar_elementos(rutas: &[PathBuf], permanente: bool) -> Result<(), String> {
    if rutas.is_empty() {
        return Ok(());
    }
    let flags = if permanente {
        FOF_WANTNUKEWARNING
    } else {
        FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI
    };
    let fo = nueva_operacion(flags)?;
    for ruta in rutas {
        let item = item_shell(ruta).ok_or_else(|| format!("No se encuentra: {}", ruta.display()))?;
        unsafe {
            fo.DeleteItem(&item, None::<&IFileOperationProgressSink>)
                .map_err(|e| e.message().to_string())?;
        }
    }
    terminar_operacion(&fo)
}

/// Copia o mueve `origenes` a la carpeta `destino`; en colisiones el Shell renombra solo.
pub fn copiar_o_mover(origenes: &[PathBuf], destino: &Path, mover: bool) -> Result<(), String> {
    if origenes.is_empty() {
        return Ok(());
    }
    let fo = nueva_operacion(FOF_ALLOWUNDO | FOF_NOCONFIRMMKDIR | FOF_RENAMEONCOLLISION)?;
    let destino_item =
        item_shell(destino).ok_or_else(|| "La carpeta de destino no es válida.".to_string())?;
    let mut algo = false;
    for origen in origenes {
        let Some(item) = item_shell(origen) else {
            continue;
        };
        unsafe {
            let resultado = if mover {
                fo.MoveItem(
                    &item,
                    &destino_item,
                    PCWSTR::null(),
                    None::<&IFileOperationProgressSink>,
                )
            } else {
                fo.CopyItem(
                    &item,
                    &destino_item,
                    PCWSTR::null(),
                    None::<&IFileOperationProgressSink>,
                )
            };
            resultado.map_err(|e| e.message().to_string())?;
        }
        algo = true;
    }
    if !algo {
        return Err("No hay nada que pegar.".to_string());
    }
    terminar_operacion(&fo)
}

/// Cambia el nombre de un elemento dentro de su misma carpeta. Devuelve el nombre nuevo.
pub fn renombrar_elemento(ruta: &Path, nuevo_nombre: &str) -> Result<String, String> {
    let nombre = nuevo_nombre.trim();
    if nombre.is_empty() {
        return Err("El nombre no puede estar vacío.".to_string());
    }
    if nombre.contains(['<', '>', ':', '"', '/', '\\', '|', '?', '*'])
        || nombre.chars().any(|c| (c as u32) < 32)
    {
        return Err("El nombre no es válido.".to_string());
    }
    let padre = ruta
        .parent()
        .ok_or_else(|| "No se puede cambiar el nombre aquí.".to_string())?;
    let destino = padre.join(nombre);
    if destino.exists() && !misma_ruta(&destino, ruta) {
        return Err("Ya existe un elemento con ese nombre.".to_string());
    }
    std::fs::rename(ruta, &destino).map_err(|e| match e.kind() {
        std::io::ErrorKind::PermissionDenied => "No se pudo cambiar el nombre (acceso denegado).".to_string(),
        std::io::ErrorKind::AlreadyExists => "Ya existe un elemento con ese nombre.".to_string(),
        _ => "No se pudo cambiar el nombre.".to_string(),
    })?;
    Ok(nombre.to_string())
}

/// Crea "Nueva carpeta" (o "Nueva carpeta (2)", …) en `carpeta` y devuelve su nombre.
pub fn crear_nueva_carpeta(carpeta: &Path) -> Result<String, String> {
    for n in 0..1000 {
        let nombre = if n == 0 {
            "Nueva carpeta".to_string()
        } else {
            format!("Nueva carpeta ({})", n + 1)
        };
        let destino = carpeta.join(&nombre);
        if destino.exists() {
            continue;
        }
        std::fs::create_dir(&destino)
            .map_err(|_| "No se pudo crear la carpeta.".to_string())?;
        return Ok(nombre);
    }
    Err("No se pudo crear la carpeta.".to_string())
}

// ---------------------------------------------------------------------------
// Menú contextual nativo del Shell (IContextMenu)
//
// Se muestra con TrackPopupMenuEx en el hilo de interfaz, pero NO desde dentro de un
// listener de GPUI: `vista.rs` lo encola en una tarea de primer plano, de modo que cuando
// corre el bucle modal del menú no hay ninguna préstamo (borrow) activo del App. Llamarlo
// dentro de un listener hacía que un WM_PAINT llegado durante el menú reentrara en GPUI
// con el App prestado y provocara un pánico que abortaba el proceso (0xc0000409).
//
// Mientras el menú está abierto se subclasea la ventana principal para reenviar
// WM_INITMENUPOPUP / WM_DRAWITEM / WM_MEASUREITEM / WM_MENUCHAR a IContextMenu2/3 (así
// aparecen los submenús dinámicos y los comandos modernos, como en el Explorador real).
// ---------------------------------------------------------------------------

const SUBCLASE_MENU: usize = 0x4D45_4E55;

thread_local! {
    static MENU_CM2: RefCell<Option<IContextMenu2>> = const { RefCell::new(None) };
    static MENU_CM3: RefCell<Option<IContextMenu3>> = const { RefCell::new(None) };
}

/// Reenvía los mensajes que el Shell necesita para rellenar submenús dinámicos y dibujar
/// ítems (se clona la interfaz fuera del RefCell para que un callback anidado no reentre).
fn reenviar_mensaje_menu(msg: u32, wparam: WPARAM, lparam: LPARAM) -> Option<LRESULT> {
    let manejado: isize = if matches!(msg, WM_DRAWITEM | WM_MEASUREITEM) {
        1
    } else {
        0
    };
    let cm3 = MENU_CM3.with(|c| c.borrow().clone());
    if let Some(cm) = cm3 {
        let mut resultado = LRESULT(manejado);
        if unsafe { cm.HandleMenuMsg2(msg, wparam, lparam, Some(&mut resultado)) }.is_ok() {
            return Some(if manejado != 0 {
                LRESULT(manejado)
            } else {
                resultado
            });
        }
    }
    if msg != WM_MENUCHAR {
        let cm2 = MENU_CM2.with(|c| c.borrow().clone());
        if let Some(cm) = cm2 {
            if unsafe { cm.HandleMenuMsg(msg, wparam, lparam) }.is_ok() {
                return Some(LRESULT(manejado));
            }
        }
    }
    None
}

/// Subclase temporal de la ventana principal mientras el menú está abierto.
unsafe extern "system" fn menu_subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    uid: usize,
    _refdata: usize,
) -> LRESULT {
    if uid == SUBCLASE_MENU
        && matches!(
            msg,
            WM_INITMENUPOPUP | WM_DRAWITEM | WM_MEASUREITEM | WM_MENUCHAR
        )
    {
        if let Some(resultado) = reenviar_mensaje_menu(msg, wparam, lparam) {
            return resultado;
        }
    }
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}

fn pidl_de_ruta(ruta: &Path) -> Option<*mut ITEMIDLIST> {
    let w = a_utf16(&ruta.to_string_lossy());
    let pidl = unsafe { ILCreateFromPathW(PCWSTR(w.as_ptr())) };
    (!pidl.is_null()).then_some(pidl)
}

/// Muestra el menú contextual nativo del Shell para `ruta` (un elemento) o, si `es_fondo`,
/// para el fondo de esa carpeta. `pos_rel` es la posición dentro del cliente de la ventana
/// (píxeles lógicos de GPUI); sin ella se usa la posición del cursor.
///
/// Bloquea en `TrackPopupMenuEx` hasta que el menú se cierra y ejecuta el comando elegido
/// con `IContextMenu::InvokeCommand`. Debe llamarse en el hilo de interfaz SIN tener
/// prestado el estado de GPUI (ver la nota de arriba). Devuelve `true` si ejecutó un comando.
pub fn menu_contextual_shell_sync(
    hwnd: isize,
    ruta: &Path,
    pos_rel: Option<(f32, f32)>,
    es_fondo: bool,
) -> bool {
    let mut ejecuto_comando = false;
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let owner = HWND(hwnd as *mut core::ffi::c_void);
        if owner.0.is_null() {
            return false;
        }
        let Some(pidl) = pidl_de_ruta(ruta) else {
            return false;
        };
        struct GuardPidl(*mut ITEMIDLIST);
        impl Drop for GuardPidl {
            fn drop(&mut self) {
                unsafe { ILFree(Some(self.0 as *const _)) };
            }
        }
        let _pidl = GuardPidl(pidl);

        let menu_obj: Option<IContextMenu> = if es_fondo {
            // Fondo de la carpeta: IShellFolder::CreateViewObject(IID_IContextMenu)
            SHBindToObject::<_, _, IShellFolder>(None, pidl, None)
                .ok()
                .and_then(|carpeta| carpeta.CreateViewObject::<IContextMenu>(owner).ok())
        } else {
            // Un elemento: carpeta padre + PIDL del elemento → GetUIObjectOf
            let mut ultimo: *mut ITEMIDLIST = std::ptr::null_mut();
            SHBindToParent::<IShellFolder>(pidl, Some(&mut ultimo))
                .ok()
                .and_then(|padre| {
                    let hijos = [ultimo as *const ITEMIDLIST];
                    padre.GetUIObjectOf::<IContextMenu>(owner, &hijos, None).ok()
                })
        };
        let Some(menu_obj) = menu_obj else {
            return false;
        };
        let Ok(hmenu) = CreatePopupMenu() else {
            return false;
        };
        let _ = menu_obj.QueryContextMenu(hmenu, 0, 1, 0x7FFF, CMF_NORMAL | CMF_EXPLORE);

        let mut pt = POINT { x: 0, y: 0 };
        match pos_rel {
            Some((rx, ry)) => {
                pt.x = rx.round() as i32;
                pt.y = ry.round() as i32;
                let _ = ClientToScreen(owner, &mut pt);
            }
            None => {
                let _ = GetCursorPos(&mut pt);
            }
        }

        MENU_CM3.with(|c| *c.borrow_mut() = menu_obj.cast::<IContextMenu3>().ok());
        MENU_CM2.with(|c| *c.borrow_mut() = menu_obj.cast::<IContextMenu2>().ok());
        struct GuardTls;
        impl Drop for GuardTls {
            fn drop(&mut self) {
                MENU_CM3.with(|c| *c.borrow_mut() = None);
                MENU_CM2.with(|c| *c.borrow_mut() = None);
            }
        }
        let guard_tls = GuardTls;

        let subclase = SetWindowSubclass(owner, Some(menu_subclass_proc), SUBCLASE_MENU, 0);
        let _ = SetForegroundWindow(owner);
        let id = TrackPopupMenuEx(
            hmenu,
            TPM_RETURNCMD.0 | TPM_RIGHTBUTTON.0 | TPM_LEFTALIGN.0,
            pt.x,
            pt.y,
            owner,
            None,
        )
        .0;
        let _ = PostMessageW(Some(owner), WM_NULL, WPARAM(0), LPARAM(0));
        if subclase.as_bool() {
            let _ = RemoveWindowSubclass(owner, Some(menu_subclass_proc), SUBCLASE_MENU);
        }
        drop(guard_tls);

        if id > 0 {
            ejecuto_comando = true;
            // El comando es el desplazamiento respecto a idCmdFirst (1), pasado como RECURSO
            // (lpVerb/lpVerbW con el valor como puntero, como manda la documentación del Shell).
            let offset = (id as u32).wrapping_sub(1);
            let info = CMINVOKECOMMANDINFOEX {
                cbSize: size_of::<CMINVOKECOMMANDINFOEX>() as u32,
                fMask: 0x0000_4000 | 0x0000_0100 | CMIC_MASK_PTINVOKE, // UNICODE | NOASYNC | PTINVOKE
                hwnd: owner,
                lpVerb: PCSTR(offset as usize as *const u8),
                nShow: SW_SHOWNORMAL.0,
                lpVerbW: PCWSTR(offset as usize as *const u16),
                ptInvoke: pt,
                ..Default::default()
            };
            let _ = menu_obj.InvokeCommand(
                &info as *const CMINVOKECOMMANDINFOEX as *const CMINVOKECOMMANDINFO,
            );
        }
        let _ = DestroyMenu(hmenu);
    }
    ejecuto_comando
}
