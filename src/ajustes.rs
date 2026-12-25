//! Persistencia ligera del estado del Explorador: vista recordada por carpeta y preferencias
//! globales (extensiones, ocultos, paneles). Se guarda en `%LOCALAPPDATA%\Explorador\estado.txt`
//! (o en la carpeta que indique la variable de entorno `EXPLORADOR_CONFIG`, usada por las pruebas).

use std::collections::HashMap;
use std::path::PathBuf;

/// Estado guardado en disco entre ejecuciones.
#[derive(Default, Clone)]
pub struct EstadoGuardado {
    /// Vista (id numérico de `Vista::id`) recordada para cada carpeta (clave normalizada).
    pub vistas: HashMap<String, u8>,
    pub extensiones: bool,
    pub ocultos: bool,
    pub detalles: bool,
    pub previa: bool,
}

/// Carpeta de datos de la aplicación (`%LOCALAPPDATA%\Explorador` o `EXPLORADOR_CONFIG`).
fn dir_datos() -> PathBuf {
    if let Some(dir) = std::env::var_os("EXPLORADOR_CONFIG") {
        return PathBuf::from(dir);
    }
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("Explorador")
}

fn archivo() -> PathBuf {
    dir_datos().join("estado.txt")
}

/// Lee el estado guardado; si no existe o está dañado devuelve el estado por defecto.
pub fn cargar() -> EstadoGuardado {
    let mut estado = EstadoGuardado::default();
    let Ok(texto) = std::fs::read_to_string(archivo()) else {
        return estado;
    };
    for linea in texto.lines() {
        if let Some(resto) = linea.strip_prefix("vista\t") {
            if let Some((clave, numero)) = resto.rsplit_once('\t') {
                if let Ok(n) = numero.trim().parse::<u8>() {
                    estado.vistas.insert(clave.to_string(), n);
                }
            }
        } else if let Some((clave, valor)) = linea.split_once('=') {
            let activo = valor.trim() == "1";
            match clave.trim() {
                "extensiones" => estado.extensiones = activo,
                "ocultos" => estado.ocultos = activo,
                "detalles" => estado.detalles = activo,
                "previa" => estado.previa = activo,
                _ => {}
            }
        }
    }
    estado
}

/// Guarda el estado de forma atómica (archivo temporal + renombrado).
pub fn guardar(estado: &EstadoGuardado) {
    let dir = dir_datos();
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let mut texto = String::new();
    texto.push_str("# Explorador: vistas por carpeta y preferencias\n");
    let mut pares: Vec<(&String, &u8)> = estado.vistas.iter().collect();
    pares.sort_by(|a, b| a.0.cmp(b.0));
    for (clave, numero) in pares {
        texto.push_str(&format!("vista\t{clave}\t{numero}\n"));
    }
    texto.push_str(&format!("extensiones={}\n", estado.extensiones as u8));
    texto.push_str(&format!("ocultos={}\n", estado.ocultos as u8));
    texto.push_str(&format!("detalles={}\n", estado.detalles as u8));
    texto.push_str(&format!("previa={}\n", estado.previa as u8));
    let temporal = dir.join("estado.txt.tmp");
    if std::fs::write(&temporal, texto).is_ok() {
        let _ = std::fs::rename(&temporal, archivo());
    }
}
