//! Colores y medidas deducidos de las capturas del Explorador real (ver TRASPASO.md).

use gpui::{FontWeight, Rgba, rgba};

/// Marco visible de referencia para el que están tomadas las medidas.
pub const ANCHO: f32 = 1200.0;
pub const ALTO: f32 = 760.0;

pub const FUENTE: &str = "Segoe UI Variable Text";
pub const FUENTE_ICONOS: &str = "Segoe Fluent Icons";

pub const PESO_NORMAL: FontWeight = FontWeight(400.0);
pub const PESO_SEMINEGRITA: FontWeight = FontWeight(600.0);

/// Capa translúcida sobre Mica: pestaña activa y barra de navegación.
pub fn capa() -> Rgba {
    rgba(0x3A3A3A73)
}

/// Líneas horizontales que separan navegación / comandos / contenido.
pub fn linea() -> Rgba {
    rgba(0x3A3A3Aff)
}

/// Fondo opaco de la barra de comandos.
pub fn fondo_comandos() -> Rgba {
    rgba(0x191919ff)
}

/// Campo translúcido (dirección, búsqueda).
pub fn campo() -> Rgba {
    rgba(0xFFFFFF0F)
}

/// Fondo de fila seleccionada en el panel lateral.
pub fn seleccion() -> Rgba {
    rgba(0xFFFFFF10)
}

pub fn texto() -> Rgba {
    rgba(0xFFFFFFff)
}

/// Texto secundario de la lista (fecha, tipo).
pub fn texto_secundario() -> Rgba {
    rgba(0xDDDDDDff)
}

/// Texto de marcador de posición (búsqueda).
pub fn texto_tenue() -> Rgba {
    rgba(0xD2D2D2ff)
}

pub fn icono() -> Rgba {
    rgba(0xE0DFDFff)
}

pub fn icono_claro() -> Rgba {
    rgba(0xFFFFFFff)
}

pub fn icono_deshabilitado_apagado() -> Rgba {
    rgba(0x787474ff)
}

pub fn acento() -> Rgba {
    rgba(0x4CC2FFff)
}

pub fn indicador() -> Rgba {
    rgba(0x66CEFFff)
}

pub fn chevron_panel() -> Rgba {
    rgba(0x949494ff)
}

pub fn chincheta() -> Rgba {
    rgba(0xC0C0C0ff)
}

pub fn separador_panel() -> Rgba {
    rgba(0x534F4EFF)
}

pub fn separador_comandos() -> Rgba {
    rgba(0x2C2C2Cff)
}

/// Divisor vertical entre panel y lista: blanco al 14,1 %.
pub fn divisor_panel() -> Rgba {
    rgba(0xFFFFFF24)
}

/// Barra de desplazamiento: blanco al 28,6 %.
pub fn barra_desplazamiento() -> Rgba {
    rgba(0xFFFFFF49)
}

pub fn fondo_boton_vista() -> Rgba {
    rgba(0x4E4948ff)
}

pub fn placa_boton_vista() -> Rgba {
    rgba(0xFFFFFF10)
}

pub fn linea_boton_vista() -> Rgba {
    rgba(0xC8C7C7ff)
}
