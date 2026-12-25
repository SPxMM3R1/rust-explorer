//! Explorador: interfaz fiel a la captura de referencia (1200×760) y estado interactivo.
//!
//! Coordenadas: todas las medidas de `TRASPASO.md` están en píxeles del *marco
//! visible* de la captura. El cliente real de la ventana empieza 1 px a la
//! derecha del marco visible, por eso el lienzo se coloca en left(-1).

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use gpui::{
    AnyElement, ClickEvent, Context, Div, FontWeight, KeystrokeEvent, MouseButton, MouseDownEvent,
    RenderImage, Rgba, ScrollDelta, ScrollEvent, SharedString, Window, WindowControlArea, div, img,
    prelude::*, px,
};

use crate::archivos::{
    self, Columna, Entrada, ErrorListado, Orden, RutasConocidas, dentro_de, es_raiz_unidad,
    etiqueta_unidad, letra_unidad, misma_ruta, nombre_para_buscar, titulo_pestana,
};
use crate::iconos::Iconos;
use crate::tema;
use crate::vectores;

/// Filas de 28 px; caben 21 completas y una asomando en el área de 599 px.
const FILAS_VISIBLES: usize = 21;
const ALTO_FILA: f32 = 28.0;

/// Vistas del Explorador: iconos (cuatro tamaños), Lista, Detalles, Mosaicos y Contenido.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Vista {
    ExtraGrande,
    Grande,
    Mediano,
    Pequeno,
    Lista,
    Detalles,
    Mosaicos,
    Contenido,
}

impl Vista {
    /// Tamaño (en px) del icono que usa la vista.
    fn tam_icono(self) -> i32 {
        match self {
            Vista::ExtraGrande => 256,
            Vista::Grande => 96,
            Vista::Mediano => 48,
            Vista::Pequeno => 16,
            Vista::Mosaicos | Vista::Contenido => 48,
            Vista::Lista | Vista::Detalles => 16,
        }
    }

    /// ¿Es una vista de cuadrícula de iconos (no Mosaicos/Contenido)?
    fn es_iconos(self) -> bool {
        matches!(
            self,
            Vista::ExtraGrande | Vista::Grande | Vista::Mediano | Vista::Pequeno
        )
    }

    /// ¿Se desplaza como filas lineales (Detalles o Lista)?
    fn es_lineal(self) -> bool {
        matches!(self, Vista::Detalles | Vista::Lista)
    }

    /// Identificador numérico estable para guardar la vista recordada de cada carpeta.
    fn id(self) -> u8 {
        match self {
            Vista::ExtraGrande => 0,
            Vista::Grande => 1,
            Vista::Mediano => 2,
            Vista::Pequeno => 3,
            Vista::Lista => 4,
            Vista::Detalles => 5,
            Vista::Mosaicos => 6,
            Vista::Contenido => 7,
        }
    }

    fn desde_id(n: u8) -> Option<Vista> {
        Some(match n {
            0 => Vista::ExtraGrande,
            1 => Vista::Grande,
            2 => Vista::Mediano,
            3 => Vista::Pequeno,
            4 => Vista::Lista,
            5 => Vista::Detalles,
            6 => Vista::Mosaicos,
            7 => Vista::Contenido,
            _ => return None,
        })
    }

    /// Vista por nombre (para la variable de entorno `EXPLORADOR_VISTA` de pruebas/capturas).
    fn por_nombre(nombre: &str) -> Option<Vista> {
        Some(match nombre.trim().to_ascii_lowercase().as_str() {
            "muy_grandes" | "muy grandes" | "extragrande" | "extra_grande" => Vista::ExtraGrande,
            "grandes" | "iconos_grandes" | "iconos grandes" => Vista::Grande,
            "medianos" | "iconos_medianos" | "iconos medianos" => Vista::Mediano,
            "pequenos" | "pequeños" | "iconos_pequenos" | "iconos pequeños" => Vista::Pequeno,
            "lista" => Vista::Lista,
            "detalles" => Vista::Detalles,
            "iconos" | "mosaicos" => Vista::Mosaicos,
            "contenido" => Vista::Contenido,
            _ => return None,
        })
    }

    /// Vista por defecto del Explorador: «Iconos grandes» (cuadrícula de miniaturas de 96 px
    /// con el nombre debajo, como el Explorador real en carpetas con imágenes o vídeos).
    fn por_defecto() -> Vista {
        Vista::Grande
    }
}

/// Clave normalizada de una carpeta para recordar su vista (minúsculas, sin barra final).
fn clave_carpeta(ruta: &std::path::Path) -> String {
    if archivos::es_este_equipo(ruta) {
        return "::esteequipo".to_string();
    }
    let s = ruta.to_string_lossy().replace('/', "\\").to_ascii_lowercase();
    let s = s.trim_end_matches('\\');
    if s.is_empty() {
        "\\".to_string()
    } else if s.len() == 2 && s.ends_with(':') {
        format!("{s}\\")
    } else {
        s.to_string()
    }
}

/// Métricas de una celda de cuadrícula: ancho, alto, margen x, margen y.
fn celda_metricas(vista: Vista) -> (f32, f32, f32, f32) {
    match vista {
        Vista::ExtraGrande => (272., 308., 12., 10.),
        Vista::Grande => (113., 164., 0., 6.),
        Vista::Mediano => (116., 96., 14., 8.),
        Vista::Pequeno => (100., 62., 12., 6.),
        Vista::Mosaicos => (216., 62., 10., 4.),
        Vista::Contenido => (300., 68., 10., 4.),
        _ => (116., 96., 14., 8.),
    }
}

/// Métricas efectivas de una cuadrícula: columnas, ancho de celda, alto de celda y márgenes.
/// «Iconos grandes» calcula las columnas como el Explorador (celdas de ~113 px: 15 columnas a
/// 1920 px de ancho) y reparte el ancho disponible entre ellas.
fn metricas_celda(vista: Vista, ancho_lista: f32) -> (usize, f32, f32, f32, f32) {
    if vista == Vista::Grande {
        let margen_x = 0.0;
        let columnas = ((ancho_lista / 113.0).floor() as usize).max(1);
        let ancho_celda = (ancho_lista - 2.0 * margen_x) / columnas as f32;
        return (columnas, ancho_celda, 164.0, margen_x, 6.0);
    }
    let (ancho_celda, alto_celda, margen_x, margen_y) = celda_metricas(vista);
    let columnas =
        (((ancho_lista - 2.0 * margen_x) / ancho_celda).floor() as usize).max(1);
    (columnas, ancho_celda, alto_celda, margen_x, margen_y)
}

/// Tipo de menú emergente.
#[derive(Clone, Copy, PartialEq, Eq)]
enum TipoMenu {
    Contextual,
    Ordenar,
    Ver,
    Mostrar,
}

/// Icono vectorial de una fila del menú Ver.
#[derive(Clone, Copy)]
enum IconoMenu {
    Vista(Vista),
    PanelDetalles,
    PanelVistaPrevia,
}

/// Marca a la izquierda de una fila del menú (viñeta de opción activa o visto bueno).
#[derive(Clone, Copy, PartialEq, Eq)]
enum MarcaMenu {
    Ninguna,
    Vineta,
    Check,
}

/// Fila de un menú propio: separador o acción con etiqueta, icono, marca y submenú.
#[derive(Clone, Copy)]
enum FilaMenu {
    Separador,
    Item {
        accion: AccionMenu,
        etiqueta: &'static str,
        icono: Option<IconoMenu>,
        marca: MarcaMenu,
        submenu: bool,
    },
}

/// Edición en curso del nombre de una fila (F2 / Nueva carpeta).
struct Edicion {
    indice: usize,
    texto: String,
    /// El primer carácter (o retroceso) reemplaza todo el texto, como al pulsar F2 en el Explorador.
    todo: bool,
}

/// Menú contextual propio (coordenadas de la captura).
/// Edición de la barra de dirección (todo = el primer carácter reemplaza el texto).
struct EdicionRuta {
    texto: String,
    todo: bool,
}

struct MenuAbierto {
    x: f32,
    y: f32,
    /// Índice de la entrada pulsada, o `None` si es el fondo de la lista.
    indice: Option<usize>,
    tipo: TipoMenu,
}

#[derive(Clone, Copy)]
enum AccionMenu {
    Abrir,
    Copiar,
    Cortar,
    Pegar,
    Renombrar,
    Eliminar,
    NuevaCarpeta,
    Actualizar,
    OrdenarPor(Columna),
    VistaSel(Vista),
    AlternarPanelDetalles,
    AlternarPanelVistaPrevia,
    AbrirSubmenuMostrar { x: f32, y: f32 },
    AlternarExtensiones,
    AlternarOcultos,
}

/// Estado de una pestaña.
struct Pestana {
    id: u64,
    ruta: PathBuf,
    entradas: Vec<Entrada>,
    atras: Vec<PathBuf>,
    adelante: Vec<PathBuf>,
    /// Índices (en `entradas`) de los elementos seleccionados, ordenados.
    seleccion: Vec<usize>,
    /// Elemento activo (último pulsado): ancla fija para Mayús+clic y Mayús+flechas.
    ancla: Option<usize>,
    /// Extremo móvil de la selección con Mayús+flechas (se mueve al pulsar Mayús+ flecha).
    cursor: Option<usize>,
    desplazamiento: usize,
    generacion: u64,
    cargando: bool,
    error: Option<String>,
    orden: Orden,
    vista: Vista,
    renombrando: Option<Edicion>,
    filtro: Option<String>,
    /// Nombres reales a volver a seleccionar tras recargar (para conservar la selección).
    pendiente_seleccion: Vec<String>,
    pendiente_desplazamiento: Option<usize>,
    pendiente_renombrar: bool,
}

impl Pestana {
    fn es_seleccionado(&self, idx: usize) -> bool {
        self.seleccion.binary_search(&idx).is_ok()
    }

    /// Selecciona solo `idx` y lo deja como ancla.
    fn seleccionar_solo(&mut self, idx: usize) {
        self.seleccion.clear();
        self.seleccion.push(idx);
        self.ancla = Some(idx);
        self.cursor = Some(idx);
    }

    fn limpiar_seleccion(&mut self) {
        self.seleccion.clear();
        self.ancla = None;
        self.cursor = None;
    }

    /// Alterna `idx` en la selección (Ctrl+clic).
    fn alternar_seleccion(&mut self, idx: usize) {
        match self.seleccion.binary_search(&idx) {
            Ok(pos) => {
                self.seleccion.remove(pos);
                if self.ancla == Some(idx) {
                    self.ancla = self.seleccion.last().copied();
                }
                if self.cursor == Some(idx) {
                    self.cursor = self.ancla;
                }
            }
            Err(pos) => {
                self.seleccion.insert(pos, idx);
                self.ancla = Some(idx);
                self.cursor = Some(idx);
            }
        }
    }

    /// Índice del elemento activo (ancla o, si no, el primero seleccionado).
    fn item_activo(&self) -> Option<usize> {
        self.ancla.or_else(|| self.seleccion.first().copied())
    }
}

pub struct Explorador {
    iconos: Iconos,
    rutas: RutasConocidas,
    pestanas: Vec<Pestana>,
    activa: usize,
    siguiente_id: u64,
    siguiente_generacion: u64,
    /// Iconos por archivo ya resueltos (segundo plano) para las filas visibles.
    iconos_cache: HashMap<PathBuf, Option<Arc<RenderImage>>>,
    iconos_pedidos: HashSet<PathBuf>,
    /// Iconos grandes ya resueltos, por (ruta, tamaño): 48, 96 o 256 px.
    iconos_grandes: HashMap<(PathBuf, i32), Option<Arc<RenderImage>>>,
    iconos_grandes_pedidos: HashSet<(PathBuf, i32)>,
    /// Panel de detalles abierto (botón "Detalles" de la barra de comandos).
    panel_detalles: bool,
    /// Panel de vista previa abierto (menú Ver › Panel de vista previa).
    panel_vista_previa: bool,
    /// Mostrar extensiones de nombre de archivo (menú Ver › Mostrar). Por defecto no, como el Explorador.
    mostrar_extensiones: bool,
    /// Mostrar elementos ocultos y de sistema (menú Ver › Mostrar). Por defecto no.
    mostrar_ocultos: bool,
    /// Miniaturas ya resueltas para el panel de vista previa, por ruta.
    vistas_previas: HashMap<PathBuf, Option<Arc<RenderImage>>>,
    vistas_previas_pedidas: HashSet<PathBuf>,
    /// Vista recordada por carpeta (clave normalizada → id numérico de `Vista`), persistida en disco.
    vistas_carpeta: HashMap<String, u8>,
    /// Vista forzada por `EXPLORADOR_VISTA` (pruebas y capturas); `None` en uso normal.
    vista_forzada: Option<Vista>,
    /// Último tamaño del marco visible conocido (para calcular la cuadrícula).
    ancho: f32,
    alto: f32,
    /// Barra de dirección en modo edición (Ctrl+L o clic en una zona vacía).
    editando_ruta: Option<EdicionRuta>,
    /// Caja de búsqueda activa (filtra la carpeta actual por nombre).
    editando_busqueda: bool,
    menu: Option<MenuAbierto>,
    /// Último error de una operación, mostrado en la barra de estado.
    aviso: Option<String>,
}

impl Explorador {
    pub fn nuevo(iconos: Iconos, cx: &mut Context<Self>) -> Self {
        // Arranque: "Este equipo" (o la carpeta de EXPLORADOR_RUTA en pruebas/capturas).
        let inicio = std::env::var_os("EXPLORADOR_RUTA")
            .map(PathBuf::from)
            .filter(|p| p.is_dir())
            .unwrap_or_else(|| PathBuf::from(archivos::ESTE_EQUIPO));
        let guardado = crate::ajustes::cargar();
        let vista_forzada =
            std::env::var("EXPLORADOR_VISTA").ok().and_then(|v| Vista::por_nombre(&v));
        let mut explorador = Self {
            iconos,
            rutas: RutasConocidas::cargar(),
            pestanas: Vec::new(),
            activa: 0,
            siguiente_id: 0,
            siguiente_generacion: 0,
            iconos_cache: HashMap::new(),
            iconos_pedidos: HashSet::new(),
            iconos_grandes: HashMap::new(),
            iconos_grandes_pedidos: HashSet::new(),
            panel_detalles: guardado.detalles,
            panel_vista_previa: guardado.previa,
            mostrar_extensiones: guardado.extensiones,
            mostrar_ocultos: guardado.ocultos,
            vistas_previas: HashMap::new(),
            vistas_previas_pedidas: HashSet::new(),
            vistas_carpeta: guardado.vistas,
            vista_forzada,
            ancho: tema::ANCHO,
            alto: tema::ALTO,
            editando_ruta: None,
            editando_busqueda: false,
            menu: None,
            aviso: None,
        };
        explorador.abrir_pestana(inicio, cx);
        cx.observe_keystrokes(|this, ev, _window, cx| this.al_pulsar_tecla(ev, cx))
            .detach();
        explorador
    }

    fn tab(&self) -> &Pestana {
        &self.pestanas[self.activa]
    }

    fn tab_mut(&mut self) -> &mut Pestana {
        let i = self.activa;
        &mut self.pestanas[i]
    }

    /// Vista que corresponde a una carpeta: la recordada, el valor forzado por entorno o la
    /// vista por defecto («Iconos»).
    fn vista_para(&self, ruta: &std::path::Path) -> Vista {
        if let Some(v) = self.vista_forzada {
            return v;
        }
        self.vistas_carpeta
            .get(&clave_carpeta(ruta))
            .and_then(|n| Vista::desde_id(*n))
            .unwrap_or_else(Vista::por_defecto)
    }

    /// Persiste en disco las vistas por carpeta y las preferencias globales.
    fn guardar_estado(&self) {
        crate::ajustes::guardar(&crate::ajustes::EstadoGuardado {
            vistas: self.vistas_carpeta.clone(),
            extensiones: self.mostrar_extensiones,
            ocultos: self.mostrar_ocultos,
            detalles: self.panel_detalles,
            previa: self.panel_vista_previa,
        });
    }

    // ----- pestañas -------------------------------------------------------

    fn abrir_pestana(&mut self, ruta: PathBuf, cx: &mut Context<Self>) {
        self.siguiente_id += 1;
        let id = self.siguiente_id;
        let vista = self.vista_para(&ruta);
        self.pestanas.push(Pestana {
            id,
            ruta,
            entradas: Vec::new(),
            atras: Vec::new(),
            adelante: Vec::new(),
            seleccion: Vec::new(),
            ancla: None,
            cursor: None,
            desplazamiento: 0,
            generacion: 0,
            cargando: true,
            error: None,
            orden: Orden::default(),
            vista,
            renombrando: None,
            filtro: None,
            pendiente_seleccion: Vec::new(),
            pendiente_desplazamiento: None,
            pendiente_renombrar: false,
        });
        self.activa = self.pestanas.len() - 1;
        self.editando_ruta = None;
        self.editando_busqueda = false;
        self.menu = None;
        self.cargar_pestana(id, cx);
        cx.notify();
    }

    fn nueva_pestana(&mut self, cx: &mut Context<Self>) {
        let ruta = self.tab().ruta.clone();
        self.abrir_pestana(ruta, cx);
    }

    fn activar_pestana(&mut self, i: usize, cx: &mut Context<Self>) {
        if i < self.pestanas.len() && i != self.activa {
            self.activa = i;
            self.editando_ruta = None;
            self.editando_busqueda = false;
            self.menu = None;
            self.aviso = None;
            self.pedir_iconos_visibles(cx);
            cx.notify();
        }
    }

    fn cerrar_pestana(&mut self, i: usize, cx: &mut Context<Self>) {
        if self.pestanas.len() <= 1 || i >= self.pestanas.len() {
            return;
        }
        self.pestanas.remove(i);
        if i < self.activa {
            self.activa -= 1;
        } else if i == self.activa {
            self.activa = self.activa.min(self.pestanas.len() - 1);
        }
        self.menu = None;
        self.editando_ruta = None;
        self.editando_busqueda = false;
        self.pedir_iconos_visibles(cx);
        cx.notify();
    }

    // ----- listado en segundo plano ----------------------------------------

    fn cargar_pestana(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(pos) = self.pestanas.iter().position(|p| p.id == id) else {
            return;
        };
        self.siguiente_generacion += 1;
        let generacion = self.siguiente_generacion;
        let ruta = {
            let t = &mut self.pestanas[pos];
            t.generacion = generacion;
            t.cargando = true;
            t.error = None;
            t.ruta.clone()
        };
        let es_equipo = archivos::es_este_equipo(&ruta);
        let mostrar_ocultos = self.mostrar_ocultos;
        let tarea = cx.spawn(async move |this, cx| {
            let resultado = cx
                .background_spawn(async move {
                    if es_equipo {
                        archivos::listar_unidades()
                    } else {
                        archivos::listar(&ruta, mostrar_ocultos)
                    }
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let Some(pos) = this.pestanas.iter().position(|p| p.id == id) else {
                    return;
                };
                let activa = this.activa;
                {
                    let t = &mut this.pestanas[pos];
                    if t.generacion != generacion {
                        return;
                    }
                    t.cargando = false;
                    match resultado {
                        Ok(mut entradas) => {
                            // "Este equipo" ya llega ordenado por letra de unidad (C:, D:…).
                            if !es_equipo {
                                archivos::ordenar_por(&mut entradas, t.orden);
                            }
                            t.entradas = entradas;
                            t.error = None;
                        }
                        Err(ErrorListado::Mensaje(mensaje)) => {
                            t.entradas.clear();
                            t.error = Some(mensaje);
                        }
                        Err(ErrorListado::Cancelado) => return,
                    }
                    t.limpiar_seleccion();
                    t.desplazamiento = t.pendiente_desplazamiento.take().unwrap_or(0);
                    let nombres = std::mem::take(&mut t.pendiente_seleccion);
                    for nombre in nombres {
                        if let Some(idx) = t
                            .entradas
                            .iter()
                            .position(|e| e.nombre.eq_ignore_ascii_case(&nombre))
                        {
                            if !t.es_seleccionado(idx) {
                                t.seleccion.push(idx);
                            }
                            t.ancla = Some(idx);
                            t.cursor = Some(idx);
                            if t.pendiente_renombrar {
                                t.renombrando = Some(Edicion {
                                    indice: idx,
                                    texto: t.entradas[idx].nombre.clone(),
                                    todo: true,
                                });
                            }
                        }
                    }
                    t.seleccion.sort_unstable();
                    t.pendiente_renombrar = false;
                }
                if pos == activa {
                    this.pedir_iconos_visibles(cx);
                }
                cx.notify();
            });
        });
        tarea.detach();
    }

    fn cargar(&mut self, cx: &mut Context<Self>) {
        let id = self.tab().id;
        self.cargar_pestana(id, cx);
    }

    /// Ancho del panel derecho abierto (detalles o vista previa; 0 si están cerrados).
    fn ancho_panel(&self) -> f32 {
        if self.panel_detalles || self.panel_vista_previa {
            300.0
        } else {
            0.0
        }
    }

    /// Ancho disponible para la lista (a la derecha del panel lateral y a la izquierda del de detalles).
    fn ancho_lista(&self) -> f32 {
        (self.ancho - 222.0 - self.ancho_panel()).max(120.0)
    }

    /// Columnas y filas visibles de la cuadrícula de una vista de iconos/Mosaicos/Contenido.
    fn metricas_grid(&self, vista: Vista) -> (usize, usize) {
        let ancho_lista = self.ancho_lista();
        let alto_lista = (self.alto - 161.0).max(80.0);
        let (columnas, _ancho, alto_celda, _margen_x, margen_y) =
            metricas_celda(vista, ancho_lista);
        let filas = (((alto_lista - margen_y) / alto_celda).floor() as usize).max(1);
        (columnas, filas)
    }

    /// Filas visibles de la vista Lista (filas de 22 px).
    fn filas_lista(&self) -> usize {
        let alto_lista = (self.alto - 161.0).max(80.0);
        (((alto_lista - 6.0) / 22.0).floor() as usize).max(1)
    }

    /// Abre o cierra el panel de detalles (botón "Detalles" de la barra de comandos).
    fn alternar_panel_detalles(&mut self, cx: &mut Context<Self>) {
        self.panel_detalles = !self.panel_detalles;
        if self.panel_detalles {
            self.panel_vista_previa = false;
        }
        self.guardar_estado();
        self.menu = None;
        self.pedir_iconos_visibles(cx);
        cx.notify();
    }

    /// Abre o cierra el panel de vista previa (menú Ver › Panel de vista previa).
    fn alternar_panel_vista_previa(&mut self, cx: &mut Context<Self>) {
        self.panel_vista_previa = !self.panel_vista_previa;
        if self.panel_vista_previa {
            self.panel_detalles = false;
        }
        self.guardar_estado();
        self.menu = None;
        self.pedir_iconos_visibles(cx);
        cx.notify();
    }

    /// Alterna las extensiones visibles y recarga todas las pestañas conservando selección.
    fn alternar_extensiones(&mut self, cx: &mut Context<Self>) {
        self.mostrar_extensiones = !self.mostrar_extensiones;
        self.guardar_estado();
        self.menu = None;
        self.recargar_todas(cx);
        cx.notify();
    }

    /// Alterna los elementos ocultos y recarga todas las pestañas conservando selección.
    fn alternar_ocultos(&mut self, cx: &mut Context<Self>) {
        self.mostrar_ocultos = !self.mostrar_ocultos;
        self.guardar_estado();
        self.menu = None;
        self.recargar_todas(cx);
        cx.notify();
    }

    /// Recarga todas las pestañas conservando la selección (por nombre real) y el desplazamiento.
    fn recargar_todas(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<u64> = self.pestanas.iter().map(|p| p.id).collect();
        for id in ids {
            if let Some(p) = self.pestanas.iter_mut().find(|p| p.id == id) {
                p.renombrando = None;
                p.pendiente_seleccion = p
                    .seleccion
                    .iter()
                    .filter_map(|&i| p.entradas.get(i))
                    .map(|e| e.nombre.clone())
                    .collect();
                p.pendiente_desplazamiento = Some(p.desplazamiento);
                p.pendiente_renombrar = false;
            }
            self.cargar_pestana(id, cx);
        }
    }

    /// Primer índice de fila (en la vista actual) cuando el desplazamiento está al máximo.
    fn max_scroll(&self, t: &Pestana, total_visible: usize) -> usize {
        match t.vista {
            Vista::Detalles => total_visible.saturating_sub(FILAS_VISIBLES),
            Vista::Lista => total_visible.saturating_sub(self.filas_lista()),
            vista => {
                let (columnas, filas) = self.metricas_grid(vista);
                let total_filas = total_visible.div_ceil(columnas.max(1));
                total_filas.saturating_sub(filas)
            }
        }
    }

    /// Pide en segundo plano los iconos de lo visible: a 16 px los propios de ejecutables y
    /// accesos directos, y los tamaños grandes (48/96/256) que necesiten las vistas de iconos.
    fn pedir_iconos_visibles(&mut self, cx: &mut Context<Self>) {
        let mut pendientes16: Vec<PathBuf> = Vec::new();
        let mut pendientes_grandes: Vec<(PathBuf, i32)> = Vec::new();
        let mut pendientes_previas: Vec<PathBuf> = Vec::new();
        {
            let t = self.tab();
            let vis = visibles_de(t);
            let primera = t.desplazamiento.min(self.max_scroll(t, vis.len()));
            match t.vista {
                Vista::Detalles => {
                    for pos in primera..(primera + FILAS_VISIBLES + 1).min(vis.len()) {
                        anotar_icono16(t, vis[pos], &self.iconos_cache, &self.iconos_pedidos, &mut pendientes16);
                    }
                }
                Vista::Lista => {
                    let filas = self.filas_lista();
                    for pos in primera..(primera + filas + 1).min(vis.len()) {
                        anotar_icono16(t, vis[pos], &self.iconos_cache, &self.iconos_pedidos, &mut pendientes16);
                    }
                }
                vista => {
                    let tam = vista.tam_icono();
                    if tam > 16 {
                        let (columnas, filas_visibles) = self.metricas_grid(vista);
                        let desde = primera * columnas;
                        let hasta = ((primera + filas_visibles + 1) * columnas).min(vis.len());
                        for pos in desde..hasta {
                            let e = &t.entradas[vis[pos]];
                            // Carpetas normales usan el icono genérico grande; archivos y unidades se piden.
                            let necesita = !e.es_carpeta || e.icono.is_some();
                            let clave = (e.ruta.clone(), tam);
                            if necesita
                                && !self.iconos_grandes.contains_key(&clave)
                                && !self.iconos_grandes_pedidos.contains(&clave)
                            {
                                pendientes_grandes.push(clave);
                            }
                        }
                    }
                }
            }
            // Icono de 48 px del elemento seleccionado si el panel de detalles está abierto.
            if self.panel_detalles {
                if let Some(e) = t.item_activo().and_then(|idx| t.entradas.get(idx)) {
                    let necesita = !e.es_carpeta || e.icono.is_some();
                    let clave = (e.ruta.clone(), 48);
                    if necesita
                        && !self.iconos_grandes.contains_key(&clave)
                        && !self.iconos_grandes_pedidos.contains(&clave)
                    {
                        pendientes_grandes.push(clave);
                    }
                }
            }
            // Iconos de 48 px de las unidades en la vista especial "Este equipo".
            if crate::archivos::es_este_equipo(&t.ruta) {
                for e in &t.entradas {
                    let clave = (e.ruta.clone(), 48);
                    if !self.iconos_grandes.contains_key(&clave)
                        && !self.iconos_grandes_pedidos.contains(&clave)
                    {
                        pendientes_grandes.push(clave);
                    }
                }
            }
            // Miniatura grande del elemento seleccionado si el panel de vista previa está abierto.
            if self.panel_vista_previa {
                if let Some(e) = t.item_activo().and_then(|idx| t.entradas.get(idx)) {
                    if !self.vistas_previas.contains_key(&e.ruta)
                        && !self.vistas_previas_pedidas.contains(&e.ruta)
                    {
                        pendientes_previas.push(e.ruta.clone());
                    }
                }
            }
        }
        for ruta in pendientes16 {
            self.iconos_pedidos.insert(ruta.clone());
            let ruta_trabajo = ruta.clone();
            let tarea = cx.spawn(async move |this, cx| {
                let icono = cx
                    .background_spawn(async move {
                        crate::iconos::icono_de_ruta(&ruta_trabajo.to_string_lossy(), 16)
                    })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    this.iconos_pedidos.remove(&ruta);
                    this.iconos_cache.insert(ruta, icono);
                    cx.notify();
                });
            });
            tarea.detach();
        }
        for clave in pendientes_grandes {
            self.iconos_grandes_pedidos.insert(clave.clone());
            let (ruta, tam) = clave.clone();
            let tarea = cx.spawn(async move |this, cx| {
                let icono = cx
                    .background_spawn(async move {
                        // Imágenes y vídeos: miniatura real del Shell como en el Explorador;
                        // el resto, su icono al tamaño de la vista.
                        if crate::archivos::es_multimedia(&ruta) {
                            crate::iconos::miniatura_de_ruta(&ruta.to_string_lossy(), tam)
                        } else {
                            crate::iconos::icono_de_ruta(&ruta.to_string_lossy(), tam)
                        }
                    })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    this.iconos_grandes_pedidos.remove(&clave);
                    this.iconos_grandes.insert(clave, icono);
                    cx.notify();
                });
            });
            tarea.detach();
        }
        for ruta in pendientes_previas {
            self.vistas_previas_pedidas.insert(ruta.clone());
            let ruta_trabajo = ruta.clone();
            let tarea = cx.spawn(async move |this, cx| {
                let imagen = cx
                    .background_spawn(async move {
                        crate::iconos::miniatura_de_ruta(&ruta_trabajo.to_string_lossy(), 256)
                    })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    this.vistas_previas_pedidas.remove(&ruta);
                    this.vistas_previas.insert(ruta, imagen);
                    cx.notify();
                });
            });
            tarea.detach();
        }
    }

    /// Cambia de vista (iconos, Lista, Detalles, Iconos/Mosaicos, Contenido) y la recuerda
    /// para esta carpeta (se guarda en disco para futuras ejecuciones).
    fn cambiar_vista(&mut self, vista: Vista, cx: &mut Context<Self>) {
        {
            let t = self.tab_mut();
            if t.vista == vista {
                return;
            }
            t.vista = vista;
            t.desplazamiento = 0;
            t.renombrando = None;
            t.limpiar_seleccion();
        }
        let clave = clave_carpeta(&self.tab().ruta);
        self.vistas_carpeta.insert(clave, vista.id());
        self.guardar_estado();
        self.menu = None;
        self.pedir_iconos_visibles(cx);
        cx.notify();
    }


    // ----- navegación ------------------------------------------------------

    fn navegar(&mut self, ruta: PathBuf, cx: &mut Context<Self>) {
        if !ruta.is_dir() && !archivos::es_este_equipo(&ruta) {
            self.actualizar(cx);
            return;
        }
        let activa = self.activa;
        if misma_ruta(&self.pestanas[activa].ruta, &ruta) {
            self.actualizar(cx);
            return;
        }
        let vista_destino = self.vista_para(&ruta);
        {
            let t = &mut self.pestanas[activa];
            t.atras.push(t.ruta.clone());
            t.adelante.clear();
            t.ruta = ruta;
            t.vista = vista_destino;
            t.limpiar_seleccion();
            t.desplazamiento = 0;
            t.filtro = None;
            t.error = None;
            t.renombrando = None;
            t.pendiente_seleccion.clear();
            t.pendiente_desplazamiento = None;
            t.pendiente_renombrar = false;
        }
        self.editando_ruta = None;
        self.editando_busqueda = false;
        self.menu = None;
        self.aviso = None;
        let id = self.pestanas[activa].id;
        self.cargar_pestana(id, cx);
        cx.notify();
    }

    fn ir_atras(&mut self, cx: &mut Context<Self>) {
        let activa = self.activa;
        let Some(destino) = self.pestanas[activa].atras.pop() else {
            return;
        };
        let vista_destino = self.vista_para(&destino);
        {
            let t = &mut self.pestanas[activa];
            t.adelante.push(t.ruta.clone());
            t.ruta = destino;
            t.vista = vista_destino;
            t.limpiar_seleccion();
            t.desplazamiento = 0;
            t.filtro = None;
            t.renombrando = None;
            t.pendiente_seleccion.clear();
            t.pendiente_desplazamiento = None;
        }
        self.editando_ruta = None;
        self.editando_busqueda = false;
        self.menu = None;
        self.aviso = None;
        let id = self.pestanas[activa].id;
        self.cargar_pestana(id, cx);
        cx.notify();
    }

    fn ir_adelante(&mut self, cx: &mut Context<Self>) {
        let activa = self.activa;
        let Some(destino) = self.pestanas[activa].adelante.pop() else {
            return;
        };
        let vista_destino = self.vista_para(&destino);
        {
            let t = &mut self.pestanas[activa];
            t.atras.push(t.ruta.clone());
            t.ruta = destino;
            t.vista = vista_destino;
            t.limpiar_seleccion();
            t.desplazamiento = 0;
            t.filtro = None;
            t.renombrando = None;
            t.pendiente_seleccion.clear();
            t.pendiente_desplazamiento = None;
        }
        self.editando_ruta = None;
        self.editando_busqueda = false;
        self.menu = None;
        self.aviso = None;
        let id = self.pestanas[activa].id;
        self.cargar_pestana(id, cx);
        cx.notify();
    }

    fn subir(&mut self, cx: &mut Context<Self>) {
        let activa = self.activa;
        if archivos::es_este_equipo(&self.pestanas[activa].ruta) {
            return;
        }
        let Some(padre) = self.pestanas[activa].ruta.parent() else {
            return;
        };
        if misma_ruta(padre, &self.pestanas[activa].ruta) {
            return;
        }
        let padre = padre.to_path_buf();
        let vista_destino = self.vista_para(&padre);
        {
            let t = &mut self.pestanas[activa];
            t.atras.push(t.ruta.clone());
            t.adelante.clear();
            t.ruta = padre;
            t.vista = vista_destino;
            t.limpiar_seleccion();
            t.desplazamiento = 0;
            t.filtro = None;
            t.renombrando = None;
            t.pendiente_seleccion.clear();
            t.pendiente_desplazamiento = None;
        }
        self.editando_ruta = None;
        self.editando_busqueda = false;
        self.menu = None;
        self.aviso = None;
        let id = self.pestanas[activa].id;
        self.cargar_pestana(id, cx);
        cx.notify();
    }

    /// Recarga la carpeta actual sin tocar el historial, conservando selección y desplazamiento
    /// si el elemento sigue existiendo (como al pulsar F5 o tras un comando del menú del Shell).
    fn actualizar(&mut self, cx: &mut Context<Self>) {
        {
            let t = self.tab_mut();
            t.renombrando = None;
            t.pendiente_seleccion = t
                .seleccion
                .iter()
                .filter_map(|&i| t.entradas.get(i))
                .map(|e| e.nombre.clone())
                .collect();
            t.pendiente_desplazamiento = Some(t.desplazamiento);
            t.pendiente_renombrar = false;
        }
        self.cargar(cx);
        cx.notify();
    }

    fn actualizar_y_seleccionar(&mut self, nombre: String, cx: &mut Context<Self>) {
        {
            let t = self.tab_mut();
            t.renombrando = None;
            t.pendiente_seleccion = vec![nombre];
            t.pendiente_desplazamiento = None;
            t.pendiente_renombrar = false;
        }
        self.cargar(cx);
        cx.notify();
    }

    fn rueda(&mut self, ev: &ScrollEvent, cx: &mut Context<Self>) {
        let lineas = match ev.delta {
            ScrollDelta::Lines(p) => p.y,
            ScrollDelta::Pixels(p) => f32::from(p.y) / ALTO_FILA,
        };
        let activa = self.activa;
        let maximo = self.max_scroll(&self.pestanas[activa], visibles_de(&self.pestanas[activa]).len()) as f32;
        let t = &mut self.pestanas[activa];
        let nuevo = (t.desplazamiento as f32 - lineas).clamp(0., maximo).round() as usize;
        if nuevo != t.desplazamiento {
            t.desplazamiento = nuevo;
            self.pedir_iconos_visibles(cx);
            cx.notify();
        }
    }

    fn ordenar_por_columna(&mut self, columna: Columna, cx: &mut Context<Self>) {
        let activa = self.activa;
        {
            let t = &mut self.pestanas[activa];
            if t.orden.columna == columna {
                t.orden.ascendente = !t.orden.ascendente;
            } else {
                t.orden = Orden {
                    columna,
                    ascendente: true,
                };
            }
            archivos::ordenar_por(&mut t.entradas, t.orden);
            t.limpiar_seleccion();
            t.desplazamiento = 0;
            t.renombrando = None;
        }
        self.pedir_iconos_visibles(cx);
        cx.notify();
    }

    fn abrir_entrada(&mut self, indice: usize, cx: &mut Context<Self>) {
        let Some(entrada) = self.tab().entradas.get(indice) else {
            return;
        };
        let (es_carpeta, ruta) = (entrada.es_carpeta, entrada.ruta.clone());
        if es_carpeta {
            self.navegar(ruta, cx);
        } else {
            archivos::abrir_con_sistema(&ruta);
        }
    }

    // ----- acciones (teclado y menú) ----------------------------------------

    fn copiar_seleccion(&mut self, cortar: bool, cx: &mut Context<Self>) {
        if archivos::es_este_equipo(&self.tab().ruta) {
            return;
        }
        let Some(rutas) = self.rutas_seleccionadas() else {
            return;
        };
        if !archivos::copiar_al_portapapeles(&rutas, cortar) {
            self.aviso = Some("No se pudo usar el portapapeles.".to_string());
        } else {
            self.aviso = None;
        }
        cx.notify();
    }

    fn rutas_seleccionadas(&self) -> Option<Vec<PathBuf>> {
        let t = self.tab();
        if t.seleccion.is_empty() {
            return None;
        }
        let rutas: Vec<PathBuf> = t
            .seleccion
            .iter()
            .filter_map(|&i| t.entradas.get(i))
            .map(|e| e.ruta.clone())
            .collect();
        (!rutas.is_empty()).then_some(rutas)
    }

    fn pegar(&mut self, cx: &mut Context<Self>) {
        if archivos::es_este_equipo(&self.tab().ruta) {
            return;
        }
        let Some((mut rutas, cortar)) = archivos::leer_portapapeles() else {
            self.aviso = Some("El portapapeles no tiene archivos.".to_string());
            cx.notify();
            return;
        };
        rutas.retain(|r| r.exists());
        let activa = self.activa;
        let (id, destino) = {
            let t = &self.pestanas[activa];
            (t.id, t.ruta.clone())
        };
        if cortar {
            rutas.retain(|r| r.parent().map(|p| !misma_ruta(p, &destino)).unwrap_or(true));
        }
        if rutas.is_empty() {
            return;
        }
        self.aviso = None;
        self.ejecutar_operacion(id, cx, move || {
            archivos::copiar_o_mover(&rutas, &destino, cortar)
        });
    }

    fn eliminar_seleccion(&mut self, permanente: bool, cx: &mut Context<Self>) {
        if archivos::es_este_equipo(&self.tab().ruta) {
            return;
        }
        let Some(rutas) = self.rutas_seleccionadas() else {
            return;
        };
        let id = self.tab().id;
        self.aviso = None;
        self.ejecutar_operacion(id, cx, move || {
            archivos::eliminar_elementos(&rutas, permanente)
        });
    }

    fn nueva_carpeta(&mut self, cx: &mut Context<Self>) {
        let activa = self.activa;
        let ruta = self.pestanas[activa].ruta.clone();
        if archivos::es_este_equipo(&ruta) {
            return;
        }
        match archivos::crear_nueva_carpeta(&ruta) {
            Ok(nombre) => {
                let t = &mut self.pestanas[activa];
                t.filtro = None;
                t.pendiente_seleccion = vec![nombre];
                t.pendiente_desplazamiento = None;
                t.pendiente_renombrar = true;
                let id = t.id;
                self.cargar_pestana(id, cx);
            }
            Err(mensaje) => self.aviso = Some(mensaje),
        }
        cx.notify();
    }

    fn iniciar_renombrado(&mut self, cx: &mut Context<Self>) {
        let t = self.tab_mut();
        if let Some(i) = t.item_activo() {
            if let Some(e) = t.entradas.get(i) {
                t.renombrando = Some(Edicion {
                    indice: i,
                    texto: e.nombre.clone(),
                    todo: true,
                });
                cx.notify();
            }
        }
    }

    fn ejecutar_operacion<F>(&mut self, id_pestana: u64, cx: &mut Context<Self>, op: F)
    where
        F: FnOnce() -> Result<(), String> + Send + 'static,
    {
        let tarea = cx.spawn(async move |this, cx| {
            let resultado = cx.background_spawn(async move { op() }).await;
            let _ = this.update(cx, |this, cx| {
                if let Err(mensaje) = resultado {
                    this.aviso = Some(mensaje);
                }
                this.cargar_pestana(id_pestana, cx);
                cx.notify();
            });
        });
        tarea.detach();
    }

    fn ejecutar_accion_menu(&mut self, accion: AccionMenu, cx: &mut Context<Self>) {
        let Some(menu) = self.menu.take() else {
            return;
        };
        match accion {
            AccionMenu::Abrir => {
                if let Some(i) = menu.indice {
                    self.abrir_entrada(i, cx);
                }
            }
            AccionMenu::Copiar => self.copiar_seleccion(false, cx),
            AccionMenu::Cortar => self.copiar_seleccion(true, cx),
            AccionMenu::Pegar => self.pegar(cx),
            AccionMenu::Renombrar => {
                if menu.indice.is_some() {
                    self.iniciar_renombrado(cx);
                }
            }
            AccionMenu::Eliminar => self.eliminar_seleccion(false, cx),
            AccionMenu::NuevaCarpeta => self.nueva_carpeta(cx),
            AccionMenu::Actualizar => self.actualizar(cx),
            AccionMenu::OrdenarPor(columna) => self.ordenar_por_columna(columna, cx),
            AccionMenu::VistaSel(vista) => self.cambiar_vista(vista, cx),
            AccionMenu::AlternarPanelDetalles => self.alternar_panel_detalles(cx),
            AccionMenu::AlternarPanelVistaPrevia => self.alternar_panel_vista_previa(cx),
            AccionMenu::AbrirSubmenuMostrar { x, y } => {
                self.menu = Some(MenuAbierto {
                    x,
                    y,
                    indice: None,
                    tipo: TipoMenu::Mostrar,
                });
            }
            AccionMenu::AlternarExtensiones => self.alternar_extensiones(cx),
            AccionMenu::AlternarOcultos => self.alternar_ocultos(cx),
        }
        cx.notify();
    }

    // ----- teclado -----------------------------------------------------------

    fn al_pulsar_tecla(&mut self, ev: &KeystrokeEvent, cx: &mut Context<Self>) {
        let k = &ev.keystroke;
        let ctrl = k.modifiers.control;
        let alt = k.modifiers.alt;
        let shift = k.modifiers.shift;
        let tecla = k.key.as_str();
        let caracter = || -> Option<String> {
            if ctrl || alt {
                return None;
            }
            k.key_char
                .clone()
                .filter(|c| !c.is_empty() && !c.chars().any(|ch| ch.is_control()))
        };

        // 1) Editando la barra de dirección
        if self.editando_ruta.is_some() {
            if ctrl && tecla == "v" {
                if let Some(texto) = archivos::leer_texto_portapapeles() {
                    if let Some(ed) = &mut self.editando_ruta {
                        if ed.todo {
                            ed.texto.clear();
                            ed.todo = false;
                        }
                        ed.texto.push_str(texto.trim());
                    }
                    cx.notify();
                }
                return;
            }
            if ctrl && tecla == "a" {
                if let Some(ed) = &mut self.editando_ruta {
                    ed.todo = true;
                }
                cx.notify();
                return;
            }
            match tecla {
                "escape" => {
                    self.editando_ruta = None;
                    cx.notify();
                }
                "enter" | "return" => {
                    let edicion = self
                        .editando_ruta
                        .take()
                        .unwrap_or(EdicionRuta { texto: String::new(), todo: false });
                    let ruta = PathBuf::from(edicion.texto.trim().trim_matches('"'));
                    if ruta.is_dir() {
                        self.navegar(ruta, cx);
                    } else if ruta.is_file() {
                        archivos::abrir_con_sistema(&ruta);
                    } else {
                        self.editando_ruta = Some(EdicionRuta { texto: edicion.texto, todo: false });
                    }
                    cx.notify();
                }
                "backspace" => {
                    if let Some(ed) = &mut self.editando_ruta {
                        if ed.todo {
                            ed.texto.clear();
                            ed.todo = false;
                        } else {
                            ed.texto.pop();
                        }
                    }
                    cx.notify();
                }
                _ => {
                    if let Some(c) = caracter() {
                        if let Some(ed) = &mut self.editando_ruta {
                            if ed.todo {
                                ed.texto.clear();
                                ed.todo = false;
                            }
                            ed.texto.push_str(&c);
                        }
                        cx.notify();
                    }
                }
            }
            return;
        }

        // 2) Buscando en la carpeta actual
        if self.editando_busqueda {
            let activa = self.activa;
            match tecla {
                "escape" => {
                    self.editando_busqueda = false;
                    let t = &mut self.pestanas[activa];
                    t.filtro = None;
                    t.limpiar_seleccion();
                    t.desplazamiento = 0;
                    self.pedir_iconos_visibles(cx);
                    cx.notify();
                }
                "enter" | "return" => {
                    self.editando_busqueda = false;
                    self.pedir_iconos_visibles(cx);
                    cx.notify();
                }
                "backspace" => {
                    {
                        let t = &mut self.pestanas[activa];
                        let mut s = t.filtro.clone().unwrap_or_default();
                        s.pop();
                        t.filtro = Some(s);
                        t.desplazamiento = 0;
                        t.limpiar_seleccion();
                    }
                    self.pedir_iconos_visibles(cx);
                    cx.notify();
                }
                _ => {
                    if let Some(c) = caracter() {
                        {
                            let t = &mut self.pestanas[activa];
                            let mut s = t.filtro.clone().unwrap_or_default();
                            s.push_str(&c);
                            t.filtro = Some(s);
                            t.desplazamiento = 0;
                            t.limpiar_seleccion();
                        }
                        self.pedir_iconos_visibles(cx);
                        cx.notify();
                    }
                }
            }
            return;
        }

        // 3) Renombrando una fila
        let activa = self.activa;
        if self.pestanas[activa].renombrando.is_some() {
            match tecla {
                "escape" => {
                    self.pestanas[activa].renombrando = None;
                    cx.notify();
                }
                "enter" | "return" => {
                    let edicion = self.pestanas[activa].renombrando.take();
                    if let Some(edicion) = edicion {
                        let datos = self.pestanas[activa]
                            .entradas
                            .get(edicion.indice)
                            .map(|e| (e.nombre.clone(), e.ruta.clone()));
                        if let Some((nombre_viejo, ruta)) = datos {
                            let nuevo = edicion.texto.trim().to_string();
                            if !nuevo.is_empty() && nuevo != nombre_viejo {
                                match archivos::renombrar_elemento(&ruta, &nuevo) {
                                    Ok(nombre_final) => {
                                        self.aviso = None;
                                        self.actualizar_y_seleccionar(nombre_final, cx);
                                        return;
                                    }
                                    Err(mensaje) => self.aviso = Some(mensaje),
                                }
                            }
                        }
                    }
                    cx.notify();
                }
                "backspace" => {
                    if let Some(ed) = &mut self.pestanas[activa].renombrando {
                        if ed.todo {
                            ed.texto.clear();
                            ed.todo = false;
                        } else {
                            ed.texto.pop();
                        }
                    }
                    cx.notify();
                }
                _ => {
                    if let Some(c) = caracter() {
                        if let Some(ed) = &mut self.pestanas[activa].renombrando {
                            if ed.todo {
                                ed.texto.clear();
                                ed.todo = false;
                            }
                            ed.texto.push_str(&c);
                        }
                        cx.notify();
                    }
                }
            }
            return;
        }

        // 4) Atajos generales
        if tecla == "escape" {
            {
                let t = &mut self.pestanas[activa];
                if t.filtro.is_some() {
                    t.filtro = None;
                    t.desplazamiento = 0;
                }
                t.limpiar_seleccion();
            }
            self.menu = None;
            self.pedir_iconos_visibles(cx);
            cx.notify();
            return;
        }
        if tecla == "f5" {
            self.actualizar(cx);
            return;
        }
        if tecla == "f2" && !ctrl && !alt {
            self.iniciar_renombrado(cx);
            return;
        }
        if ctrl && !alt {
            match (tecla, shift) {
                ("c", false) => {
                    self.copiar_seleccion(false, cx);
                    return;
                }
                ("x", false) => {
                    self.copiar_seleccion(true, cx);
                    return;
                }
                ("v", false) => {
                    self.pegar(cx);
                    return;
                }
                ("l", false) => {
                    self.editando_busqueda = false;
                    self.menu = None;
                    self.editando_ruta = Some(EdicionRuta { texto: self.tab().ruta.to_string_lossy().into_owned(), todo: true });
                    cx.notify();
                    return;
                }
                ("n", true) => {
                    self.nueva_carpeta(cx);
                    return;
                }
                ("a", false) => {
                    let t = self.tab_mut();
                    let vis = visibles_de(t);
                    t.seleccion = vis;
                    t.ancla = t.seleccion.first().copied();
                    self.pedir_iconos_visibles(cx);
                    cx.notify();
                    return;
                }
                _ => {}
            }
        }
        if alt && !ctrl {
            match tecla {
                "left" => {
                    self.ir_atras(cx);
                    return;
                }
                "right" => {
                    self.ir_adelante(cx);
                    return;
                }
                _ => {}
            }
        }
        match tecla {
            "backspace" if !ctrl && !alt => {
                self.subir(cx);
            }
            "delete" => {
                self.eliminar_seleccion(shift, cx);
            }
            "enter" | "return" if !ctrl && !alt => {
                if let Some(i) = self.tab().item_activo() {
                    self.abrir_entrada(i, cx);
                }
            }
            "down" | "up" | "left" | "right" => {
                let t0 = self.tab();
                let vis = visibles_de(t0);
                if vis.is_empty() {
                    return;
                }
                let vista = t0.vista;
                let lineal = vista.es_lineal();
                if lineal && (tecla == "left" || tecla == "right") {
                    return;
                }
                let sel = t0
                    .cursor
                    .or(t0.ancla)
                    .or_else(|| t0.seleccion.first().copied());
                let pos_actual = sel.and_then(|s| vis.iter().position(|&x| x == s));
                let (columnas, filas_vis) = if vista == Vista::Detalles {
                    (1usize, FILAS_VISIBLES)
                } else if vista == Vista::Lista {
                    (1usize, self.filas_lista())
                } else {
                    self.metricas_grid(vista)
                };
                let max_primera = self.max_scroll(t0, vis.len());
                let paso: isize = match tecla {
                    "down" => {
                        if lineal {
                            1
                        } else {
                            columnas as isize
                        }
                    }
                    "up" => {
                        if lineal {
                            -1
                        } else {
                            -(columnas as isize)
                        }
                    }
                    "right" => 1,
                    _ => -1,
                };
                let nueva_pos: usize = match pos_actual {
                    None => {
                        if tecla == "down" || tecla == "right" {
                            0
                        } else {
                            vis.len() - 1
                        }
                    }
                    Some(p) => {
                        let borde_der =
                            !lineal && tecla == "right" && p % columnas == columnas - 1;
                        let borde_izq = !lineal && tecla == "left" && p % columnas == 0;
                        if borde_der || borde_izq {
                            p
                        } else {
                            (p as isize + paso).clamp(0, vis.len() as isize - 1) as usize
                        }
                    }
                };
                {
                    let t = &mut self.pestanas[activa];
                    let idx_nuevo = vis[nueva_pos];
                    if shift {
                        let ancla_idx = t
                            .ancla
                            .or(t.cursor)
                            .or_else(|| t.seleccion.first().copied())
                            .unwrap_or(idx_nuevo);
                        let ancla_pos = vis
                            .iter()
                            .position(|&x| x == ancla_idx)
                            .unwrap_or(nueva_pos);
                        let (a, b) = if ancla_pos <= nueva_pos {
                            (ancla_pos, nueva_pos)
                        } else {
                            (nueva_pos, ancla_pos)
                        };
                        t.seleccion = vis[a..=b].to_vec();
                        t.seleccion.sort_unstable();
                        t.ancla = Some(ancla_idx);
                        t.cursor = Some(idx_nuevo);
                    } else {
                        t.seleccionar_solo(idx_nuevo);
                    }
                    if lineal {
                        if nueva_pos < t.desplazamiento {
                            t.desplazamiento = nueva_pos;
                        }
                        if nueva_pos >= t.desplazamiento + filas_vis {
                            t.desplazamiento = nueva_pos + 1 - filas_vis;
                        }
                    } else {
                        let fila = nueva_pos / columnas.max(1);
                        if fila < t.desplazamiento {
                            t.desplazamiento = fila;
                        }
                        if fila >= t.desplazamiento + filas_vis {
                            t.desplazamiento = fila + 1 - filas_vis;
                        }
                    }
                    if t.desplazamiento > max_primera {
                        t.desplazamiento = max_primera;
                    }
                }
                self.pedir_iconos_visibles(cx);
                cx.notify();
            }
            _ => {}
        }
    }
}

/// Nombre visible de una entrada: sin extensión si «Mostrar > Extensiones de nombre de
/// archivo» está desactivado (igual que el Explorador con la configuración del usuario).
fn nombre_visible(e: &Entrada, mostrar_extensiones: bool) -> String {
    if mostrar_extensiones || e.es_carpeta {
        return e.nombre.clone();
    }
    match std::path::Path::new(&e.nombre).file_stem() {
        Some(s) if !s.is_empty() => s.to_string_lossy().into_owned(),
        _ => e.nombre.clone(),
    }
}

/// Índices reales de las entradas que se ven con el filtro de búsqueda actual.
fn visibles_de(t: &Pestana) -> Vec<usize> {
    match &t.filtro {
        Some(f) if !f.trim().is_empty() => {
            let aguja = f.to_lowercase();
            t.entradas
                .iter()
                .enumerate()
                .filter(|(_, e)| e.nombre.to_lowercase().contains(&aguja))
                .map(|(i, _)| i)
                .collect()
        }
        _ => (0..t.entradas.len()).collect(),
    }
}

/// Si la entrada visibles idx necesita su icono propio de 16 px y aún no se ha pedido, lo anota.
fn anotar_icono16(
    t: &Pestana,
    idx: usize,
    cache: &HashMap<PathBuf, Option<Arc<RenderImage>>>,
    pedidos: &HashSet<PathBuf>,
    salida: &mut Vec<PathBuf>,
) {
    if let Some(e) = t.entradas.get(idx) {
        if e.propia_icono && !cache.contains_key(&e.ruta) && !pedidos.contains(&e.ruta) {
            salida.push(e.ruta.clone());
        }
    }
}

impl Render for Explorador {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // El marco visible mide 2 px más de ancho y 1 px más de alto que el cliente de GPUI
        // (bordes invisibles de DWM): con 1198×759 de cliente da 1200×760, como la captura.
        let vista = window.viewport_size();
        let w = f32::from(vista.width) + 2.0;
        let h = f32::from(vista.height) + 1.0;
        let cambio_tamano = (self.ancho - w).abs() > 0.5 || (self.alto - h).abs() > 0.5;
        self.ancho = w;
        self.alto = h;
        // Al cambiar el tamaño de la ventana (p. ej. maximizar) cambian las columnas y filas
        // visibles: hay que pedir las miniaturas de los elementos que ahora se ven.
        if cambio_tamano {
            self.pedir_iconos_visibles(cx);
        }
        div()
            .relative()
            .size_full()
            .overflow_hidden()
            .child(
                div()
                    .absolute()
                    .left(px(-1.0))
                    .top_0()
                    .w(px(w))
                    .h(px(h))
                    .relative()
                    .children(zona_titulo(self, cx, w))
                    .children(zona_navegacion(self, cx, w))
                    .children(zona_comandos(self, cx, w))
                    .children(panel_lateral(self, cx, h))
                    .children(lista(self, cx, w, h))
                    .children(panel_detalles(self, cx, w, h))
                    .children(panel_vista_previa(self, cx, w, h))
                    .children(barra_estado(self, cx, w, h))
                    .children(menu_contextual(self, cx, w, h)),
            )
    }
}

// ---------------------------------------------------------------------------
// Utilidades de colocación
// ---------------------------------------------------------------------------

fn caja(x: f32, y: f32, w: f32, h: f32) -> Div {
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(w))
        .h(px(h))
}

fn con_icono(icono: &Option<Arc<RenderImage>>, x: f32, y: f32, lado: f32) -> Option<Div> {
    icono
        .as_ref()
        .map(|i| caja(x, y, lado, lado).child(img(i.clone()).w(px(lado)).h(px(lado))))
}

/// Texto cuya tinta superior (mayúsculas/ascendentes) debe quedar en `y_tinta`.
fn rotulo(
    texto: impl Into<SharedString>,
    x: f32,
    y_tinta: f32,
    tam: f32,
    peso: FontWeight,
    color: Rgba,
) -> Div {
    div()
        .absolute()
        .left(px(x))
        .top(px(y_tinta - 0.25 * tam))
        .font_family(tema::FUENTE)
        .text_size(px(tam))
        .font_weight(peso)
        .text_color(color)
        .line_height(px(tam))
        .whitespace_nowrap()
        .child(texto.into())
}

fn rotulo_nombre(texto: impl Into<SharedString>, x: f32, y_tinta: f32, ancho: f32) -> Div {
    rotulo(texto, x, y_tinta, 12., tema::PESO_NORMAL, tema::texto())
        .w(px(ancho))
        .overflow_hidden()
}

/// Glifo de Segoe Fluent Icons centrado en (cx, cy) dentro de una caja de `lado`.
fn glifo(caracter: char, cx: f32, cy: f32, lado: f32, tam: f32, color: Rgba) -> Div {
    div()
        .absolute()
        .left(px(cx - lado / 2.0))
        .top(px(cy - lado / 2.0))
        .w(px(lado))
        .h(px(lado))
        .flex()
        .items_center()
        .justify_center()
        .font_family(tema::FUENTE_ICONOS)
        .text_size(px(tam))
        .text_color(color)
        .line_height(px(tam))
        .child(caracter.to_string())
}

/// Título de la pestaña: ruta completa si es corta (C:\Windows), si no solo la carpeta.
fn titulo_de_pestana(ruta: &std::path::Path) -> String {
    let completo = titulo_pestana(ruta);
    // Como el Explorador: nombre de la carpeta; para la raíz de una unidad o una carpeta
    // directamente en la raíz (p. ej. C:\Windows) se muestra la ruta completa o la etiqueta.
    if archivos::es_este_equipo(ruta) || archivos::es_raiz_unidad(ruta) {
        return completo;
    }
    let en_raiz = ruta
        .parent()
        .map(archivos::es_raiz_unidad)
        .unwrap_or(false);
    if en_raiz {
        return completo;
    }
    ruta.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or(completo)
}

fn blanco_tenue() -> Rgba {
    gpui::rgba(0xE0DEDEFF)
}

fn linea_boton_detalle() -> Rgba {
    gpui::rgba(0xC6C2C2FF)
}

fn hover_suave() -> Rgba {
    gpui::rgba(0xFFFFFF0D)
}

fn seleccion_fila() -> Rgba {
    gpui::rgba(0xFFFFFF1F)
}

fn color_texto_inactivo() -> Rgba {
    gpui::rgba(0xFFFFFFC8)
}


// ---------------------------------------------------------------------------
// Título y pestañas (y 0..39)
// ---------------------------------------------------------------------------

fn zona_titulo(this: &Explorador, cx: &mut Context<Explorador>, w: f32) -> Vec<AnyElement> {
    let mut v: Vec<Div> = Vec::new();
    let mut hits: Vec<AnyElement> = Vec::new();

    let n = this.pestanas.len();
    let ancho_tab = if n <= 1 {
        240.0_f32
    } else {
        240.0_f32.min(((w - 9.0 - 140.0 - 40.0) / n as f32).max(120.0))
    };

    for i in 0..n {
        let x = 9.0 + i as f32 * ancho_tab;
        let activa = i == this.activa;
        let ruta = this.pestanas[i].ruta.clone();
        if activa {
            // pestaña activa: fondo con esquinas superiores y curvas inversas en la base
            v.push(caja(x, 9., ancho_tab, 31.).rounded_t(px(8.)).bg(tema::capa()));
            v.push(caja(x - 1., 38., 1.5, 2.).bg(tema::capa()));
            v.push(caja(x - 2., 39., 2., 1.).bg(tema::capa()));
            v.push(caja(x + ancho_tab - 0.5, 38., 1.5, 2.).bg(tema::capa()));
            v.push(caja(x + ancho_tab - 1., 39., 2., 1.).bg(tema::capa()));
        }
        // cambiar de pestaña
        hits.push(
            caja(x, 9., ancho_tab, 31.)
                .id(("tab", i))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| this.activar_pestana(i, cx)))
                .into_any_element(),
        );
        if let Some(ic) = con_icono(&this.iconos.carpeta, x + 8., 16., 16.) {
            v.push(ic);
        }
        let color = if activa { tema::texto() } else { color_texto_inactivo() };
        let peso = if activa {
            tema::PESO_SEMINEGRITA
        } else {
            tema::PESO_NORMAL
        };
        v.push(
            rotulo(titulo_de_pestana(&ruta), x + 34., 21., 12., peso, color)
                .w(px((ancho_tab - 70.).max(20.)))
                .overflow_hidden(),
        );
        // cerrar pestaña
        let cx_cerrar = x + ancho_tab - 21.;
        v.push(glifo('\u{E711}', cx_cerrar, 24.5, 12., 12., color));
        hits.push(
            caja(cx_cerrar - 9., 24.5 - 9., 18., 18.)
                .id(("cerrar-tab", i))
                .cursor_pointer()
                .rounded(px(4.))
                .hover(|s| s.bg(gpui::rgba(0xFFFFFF14)))
                .on_click(cx.listener(move |this, _, _, cx| this.cerrar_pestana(i, cx)))
                .into_any_element(),
        );
    }

    // nueva pestaña (+)
    let centro_mas = 9.0 + n as f32 * ancho_tab + 23.0;
    v.push(glifo('\u{E710}', centro_mas, 25., 14., 14., blanco_tenue()));
    hits.push(
        caja(centro_mas - 13., 12., 26., 26.)
            .id("nueva-pestana")
            .cursor_pointer()
            .rounded(px(4.))
            .hover(|s| s.bg(hover_suave()))
            .on_click(cx.listener(|this, _, _, cx| this.nueva_pestana(cx)))
            .into_any_element(),
    );

    // Zona arrastrable de la barra de título (entre las pestañas y los botones de Windows)
    let x_arrastre = 9.0 + n as f32 * ancho_tab + 46.0;
    let fin_arrastre = w - 140.0;
    if x_arrastre < fin_arrastre {
        hits.push(
            caja(x_arrastre, 0., fin_arrastre - x_arrastre, 40.)
                .id("title-drag")
                .window_control_area(WindowControlArea::Drag)
                .into_any_element(),
        );
    }

    // Botones nativos de la ventana (minimizar, maximizar/restaurar, cerrar): se avisa a
    // Windows con WindowControlArea para que WM_NCHITTEST devuelva HTMINBUTTON/HTMAXBUTTON/
    // HTCLOSE y los clics funcionen de verdad (maximizar cambia además el glifo a restaurar).
    hits.push(
        caja(w - 138., 0., 46., 32.)
            .id("wc-min")
            .window_control_area(WindowControlArea::Min)
            .into_any_element(),
    );
    hits.push(
        caja(w - 92., 0., 46., 32.)
            .id("wc-max")
            .window_control_area(WindowControlArea::Max)
            .into_any_element(),
    );
    hits.push(
        caja(w - 46., 0., 46., 32.)
            .id("wc-close")
            .window_control_area(WindowControlArea::Close)
            .into_any_element(),
    );

    hits.into_iter()
        .chain(v.into_iter().map(|d| d.into_any_element()))
        .collect()
}

// ---------------------------------------------------------------------------
// Barra de navegación (y 40..88)
// ---------------------------------------------------------------------------

fn miga_chevron(ml: f32) -> Div {
    div()
        .ml(px(ml))
        .w(px(10.))
        .h(px(10.))
        .flex()
        .items_center()
        .justify_center()
        .font_family(tema::FUENTE_ICONOS)
        .text_size(px(10.))
        .text_color(tema::texto())
        .line_height(px(10.))
        .child("\u{E76C}")
}

fn miga_texto(
    texto: String,
    ml: f32,
    indice: usize,
    destino: Option<PathBuf>,
    cx: &mut Context<Explorador>,
) -> AnyElement {
    let base = div()
        .ml(px(ml))
        .mb(px(2.))
        .h(px(32.))
        .flex()
        .items_center()
        .font_family(tema::FUENTE)
        .text_size(px(14.))
        .font_weight(tema::PESO_NORMAL)
        .text_color(tema::texto())
        .line_height(px(14.))
        .whitespace_nowrap()
        .child(texto);
    match destino {
        Some(destino) => base
            .id(("miga", indice))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| this.navegar(destino.clone(), cx)))
            .into_any_element(),
        None => base.into_any_element(),
    }
}

fn zona_navegacion(this: &Explorador, cx: &mut Context<Explorador>, w: f32) -> Vec<AnyElement> {
    let fondo = caja(0., 40., w, 48.).bg(tema::capa());
    let mut v: Vec<Div> = Vec::new();
    let t = this.tab();

    // La búsqueda va pegada al borde derecho y la dirección ocupa lo que queda.
    let buscar_x = w - 294.0;
    let dir_w = w - 504.0;

    let atras_activo = !t.atras.is_empty();
    let adelante_activo = !t.adelante.is_empty();
    let subir_activo = t.ruta.parent().is_some()
        && !es_raiz_unidad(&t.ruta)
        && !archivos::es_este_equipo(&t.ruta);

    // Zonas de clic (con hover) debajo de los glifos.
    let mut hits: Vec<AnyElement> = Vec::new();
    hits.push(
        caja(4., 40., 48., 48.)
            .id("nav-atras")
            .cursor_pointer()
            .rounded(px(4.))
            .hover(|s| s.bg(hover_suave()))
            .on_click(cx.listener(|this, _, _, cx| this.ir_atras(cx)))
            .into_any_element(),
    );
    hits.push(
        caja(52., 40., 48., 48.)
            .id("nav-adelante")
            .cursor_pointer()
            .rounded(px(4.))
            .hover(|s| s.bg(hover_suave()))
            .on_click(cx.listener(|this, _, _, cx| this.ir_adelante(cx)))
            .into_any_element(),
    );
    hits.push(
        caja(100., 40., 48., 48.)
            .id("nav-subir")
            .cursor_pointer()
            .rounded(px(4.))
            .hover(|s| s.bg(hover_suave()))
            .on_click(cx.listener(|this, _, _, cx| this.subir(cx)))
            .into_any_element(),
    );
    hits.push(
        caja(148., 40., 48., 48.)
            .id("nav-actualizar")
            .cursor_pointer()
            .rounded(px(4.))
            .hover(|s| s.bg(hover_suave()))
            .on_click(cx.listener(|this, _, _, cx| this.actualizar(cx)))
            .into_any_element(),
    );

    // Clic en la barra de dirección (zona vacía) para editarla; clic en la búsqueda.
    if this.editando_ruta.is_none() {
        hits.push(
            caja(202., 48., dir_w, 32.)
                .id("editar-ruta")
                .cursor(gpui::CursorStyle::IBeam)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.editando_busqueda = false;
                    this.menu = None;
                    this.editando_ruta = Some(EdicionRuta {
                        texto: this.tab().ruta.to_string_lossy().into_owned(),
                        todo: true,
                    });
                    cx.notify();
                }))
                .into_any_element(),
        );
    }
    hits.push(
        caja(buscar_x, 48., 282., 32.)
            .id("caja-buscar")
            .cursor(gpui::CursorStyle::IBeam)
            .on_click(cx.listener(|this, _, _, cx| {
                if !this.editando_busqueda {
                    this.editando_busqueda = true;
                    this.editando_ruta = None;
                    this.menu = None;
                    let t = this.tab_mut();
                    if t.filtro.is_none() {
                        t.filtro = Some(String::new());
                    }
                    this.pedir_iconos_visibles(cx);
                    cx.notify();
                }
            }))
            .into_any_element(),
    );

    // Atrás, adelante, subir, actualizar
    let color_atras = if atras_activo {
        tema::icono_claro()
    } else {
        tema::icono_deshabilitado_apagado()
    };
    let color_adelante = if adelante_activo {
        tema::icono_claro()
    } else {
        tema::icono_deshabilitado_apagado()
    };
    let color_subir = if subir_activo {
        tema::icono_claro()
    } else {
        tema::icono_deshabilitado_apagado()
    };
    v.push(glifo('\u{E72B}', 28.3, 64.5, 14., 12., color_atras));
    v.push(glifo('\u{E72A}', 76.3, 64.5, 14., 12., color_adelante));
    v.push(glifo('\u{E74A}', 124.3, 64.5, 14., 12., color_subir));
    v.push(glifo('\u{E72C}', 172.3, 64.5, 14., 12., tema::icono_claro()));

    // Barra de dirección
    v.push(caja(202., 48., dir_w, 32.).rounded(px(4.)).bg(tema::campo()));

    if let Some(edicion) = &this.editando_ruta {
        let mut fila: Vec<AnyElement> = Vec::new();
        fila.push(
            div()
                .font_family(tema::FUENTE)
                .text_size(px(14.))
                .text_color(tema::texto())
                .line_height(px(14.))
                .whitespace_nowrap()
                .child(edicion.texto.clone())
                .into_any_element(),
        );
        fila.push(
            div()
                .w(px(1.5))
                .h(px(16.))
                .ml(px(1.))
                .bg(tema::texto())
                .into_any_element(),
        );
        v.push(
            div()
                .absolute()
                .left(px(214.))
                .top(px(56.))
                .h(px(16.))
                .flex()
                .items_center()
                .children(fila),
        );
    } else {
        let mut migas: Vec<AnyElement> = Vec::new();
        migas.push(
            div()
                .w(px(22.))
                .h(px(22.))
                .flex()
                .items_center()
                .justify_center()
                .font_family(tema::FUENTE_ICONOS)
                .text_size(px(16.))
                .text_color(gpui::rgba(0xD6D5D5FF))
                .line_height(px(16.))
                .child("\u{E7F4}")
                .into_any_element(),
        );
        migas.push(miga_chevron(13.7).into_any_element());
        let es_equipo = archivos::es_este_equipo(&t.ruta);
        let destino_equipo = if es_equipo {
            None
        } else {
            Some(PathBuf::from(archivos::ESTE_EQUIPO))
        };
        migas.push(miga_texto("Este equipo".to_string(), 17., 0, destino_equipo, cx));

        let mut indice = 1usize;
        if es_equipo {
            migas.push(miga_chevron(15.).into_any_element());
        } else if let Some(letra) = letra_unidad(&t.ruta) {
            let raiz = PathBuf::from(format!("{letra}:\\"));
            migas.push(miga_chevron(15.).into_any_element());
            migas.push(miga_texto(
                etiqueta_unidad(letra),
                16.,
                indice,
                Some(raiz.clone()),
                cx,
            ));
            indice += 1;
            // Componentes con su ruta acumulada
            let mut todas: Vec<(String, PathBuf)> = Vec::new();
            let mut acumulada = raiz;
            for c in t.ruta.components() {
                if let std::path::Component::Normal(s) = c {
                    let nombre = s.to_string_lossy().into_owned();
                    acumulada = acumulada.join(&nombre);
                    todas.push((nombre, acumulada.clone()));
                }
            }
            // En rutas largas se colapsan los tramos intermedios con "…".
            let mut mostradas: Vec<(String, Option<PathBuf>)> = Vec::new();
            if todas.len() > 3 {
                if let Some((nombre, ruta)) = todas.first() {
                    mostradas.push((nombre.clone(), Some(ruta.clone())));
                }
                mostradas.push(("…".to_string(), None));
                if let Some((nombre, ruta)) = todas.last() {
                    mostradas.push((nombre.clone(), Some(ruta.clone())));
                }
            } else {
                for (nombre, ruta) in &todas {
                    mostradas.push((nombre.clone(), Some(ruta.clone())));
                }
            }
            for (pos, (componente, destino)) in mostradas.into_iter().enumerate() {
                migas.push(miga_chevron(15.).into_any_element());
                let ml = if pos == 0 { 16. } else { 15. };
                migas.push(miga_texto(componente, ml, indice, destino, cx));
                indice += 1;
            }
            migas.push(miga_chevron(15.).into_any_element());
        } else {
            migas.push(miga_chevron(15.).into_any_element());
            migas.push(miga_texto(
                t.ruta.to_string_lossy().into_owned(),
                17.,
                indice,
                None,
                cx,
            ));
            migas.push(miga_chevron(15.).into_any_element());
        }
        v.push(
            div()
                .absolute()
                .left(px(212.3))
                .top(px(48.))
                .w(px(dir_w - 14.))
                .h(px(32.))
                .overflow_hidden()
                .flex()
                .items_center()
                .children(migas),
        );
    }

    // Búsqueda
    v.push(caja(buscar_x, 48., 282., 32.).rounded(px(4.)).bg(tema::campo()));
    if this.editando_busqueda || t.filtro.is_some() {
        let texto = t.filtro.clone().unwrap_or_default();
        let mut fila: Vec<AnyElement> = Vec::new();
        if !texto.is_empty() {
            fila.push(
                div()
                    .font_family(tema::FUENTE)
                    .text_size(px(14.))
                    .text_color(tema::texto())
                    .line_height(px(14.))
                    .whitespace_nowrap()
                    .child(texto)
                    .into_any_element(),
            );
        }
        if this.editando_busqueda {
            fila.push(
                div()
                    .w(px(1.5))
                    .h(px(16.))
                    .ml(px(1.))
                    .bg(tema::texto())
                    .into_any_element(),
            );
        }
        v.push(
            div()
                .absolute()
                .left(px(buscar_x + 16.))
                .top(px(56.))
                .h(px(16.))
                .flex()
                .items_center()
                .children(fila),
        );
    } else {
        v.push(rotulo(
            format!("Buscar en {}", nombre_para_buscar(&t.ruta)),
            buscar_x + 15.,
            60.,
            14.,
            tema::PESO_NORMAL,
            tema::texto_tenue(),
        ));
    }
    v.push(glifo('\u{E721}', buscar_x + 263., 64.5, 16., 12., tema::texto()));

    // Línea inferior
    v.push(caja(0., 88., w, 1.).bg(tema::linea()));

    // Orden de pintado: fondo → zonas de clic → glifos, migas y textos.
    std::iter::once(fondo.into_any_element())
        .chain(hits)
        .chain(v.into_iter().map(|d| d.into_any_element()))
        .collect()
}

// ---------------------------------------------------------------------------
// Barra de comandos (y 89..135)
// ---------------------------------------------------------------------------

fn zona_comandos(this: &Explorador, cx: &mut Context<Explorador>, w: f32) -> Vec<AnyElement> {
    let mut hits: Vec<AnyElement> = Vec::new();
    hits.push(
        caja(303., 97., 48., 32.)
            .id("cmd-compartir")
            .cursor_pointer()
            .rounded(px(4.))
            .hover(|s| s.bg(hover_suave()))
            .on_click(cx.listener(|this, _, _, cx| {
                this.aviso = Some("Compartir todavía no está disponible.".to_string());
                cx.notify();
            }))
            .into_any_element(),
    );
    hits.push(
        caja(405., 97., 100., 32.)
            .id("cmd-ordenar")
            .cursor_pointer()
            .rounded(px(4.))
            .hover(|s| s.bg(hover_suave()))
            .on_click(cx.listener(|this, _, _, cx| {
                this.menu = Some(MenuAbierto {
                    x: 408.,
                    y: 131.,
                    indice: None,
                    tipo: TipoMenu::Ordenar,
                });
                cx.notify();
            }))
            .into_any_element(),
    );
    hits.push(
        caja(520., 97., 72., 32.)
            .id("cmd-ver")
            .cursor_pointer()
            .rounded(px(4.))
            .hover(|s| s.bg(hover_suave()))
            .on_click(cx.listener(|this, _, _, cx| {
                this.menu = Some(MenuAbierto {
                    x: 524.,
                    y: 131.,
                    indice: None,
                    tipo: TipoMenu::Ver,
                });
                cx.notify();
            }))
            .into_any_element(),
    );
    hits.push(
        caja(606., 97., 40., 32.)
            .id("cmd-mas")
            .cursor_pointer()
            .rounded(px(4.))
            .hover(|s| s.bg(hover_suave()))
            .on_click(cx.listener(|this, _, _, cx| {
                this.menu = Some(MenuAbierto {
                    x: 602.,
                    y: 131.,
                    indice: None,
                    tipo: TipoMenu::Contextual,
                });
                cx.notify();
            }))
            .into_any_element(),
    );
    hits.push(
        caja(w - 104., 97., 92., 32.)
            .id("cmd-detalles")
            .cursor_pointer()
            .rounded(px(4.))
            .hover(|s| s.bg(hover_suave()))
            .on_click(cx.listener(|this, _, _, cx| this.alternar_panel_detalles(cx)))
            .into_any_element(),
    );
    hits.push(
        caja(10., 95., 96., 36.)
            .id("cmd-nuevo")
            .cursor_pointer()
            .rounded(px(4.))
            .hover(|s| s.bg(hover_suave()))
            .on_click(cx.listener(|this, _, _, cx| this.nueva_carpeta(cx)))
            .into_any_element(),
    );
    hits.push(
        caja(111., 97., 48., 32.)
            .id("cmd-cortar")
            .cursor_pointer()
            .rounded(px(4.))
            .hover(|s| s.bg(hover_suave()))
            .on_click(cx.listener(|this, _, _, cx| this.copiar_seleccion(true, cx)))
            .into_any_element(),
    );
    hits.push(
        caja(159., 97., 48., 32.)
            .id("cmd-copiar")
            .cursor_pointer()
            .rounded(px(4.))
            .hover(|s| s.bg(hover_suave()))
            .on_click(cx.listener(|this, _, _, cx| this.copiar_seleccion(false, cx)))
            .into_any_element(),
    );
    hits.push(
        caja(207., 97., 48., 32.)
            .id("cmd-pegar")
            .cursor_pointer()
            .rounded(px(4.))
            .hover(|s| s.bg(hover_suave()))
            .on_click(cx.listener(|this, _, _, cx| this.pegar(cx)))
            .into_any_element(),
    );
    hits.push(
        caja(255., 97., 48., 32.)
            .id("cmd-renombrar")
            .cursor_pointer()
            .rounded(px(4.))
            .hover(|s| s.bg(hover_suave()))
            .on_click(cx.listener(|this, _, _, cx| this.iniciar_renombrado(cx)))
            .into_any_element(),
    );
    hits.push(
        caja(351., 97., 48., 32.)
            .id("cmd-eliminar")
            .cursor_pointer()
            .rounded(px(4.))
            .hover(|s| s.bg(hover_suave()))
            .on_click(cx.listener(|this, _, _, cx| this.eliminar_seleccion(false, cx)))
            .into_any_element(),
    );
    let mut v = vec![caja(0., 89., w, 46.).bg(tema::fondo_comandos())];

    for x in [108., 401., 599.] {
        v.push(caja(x, 97., 1., 32.).bg(tema::separador_comandos()));
    }

    // Nuevo: círculo gris claro con más azul
    v.push(
        caja(19., 105., 15., 15.)
            .rounded_full()
            .border(px(1.))
            .border_color(gpui::rgba(0xDCDBDBFF)),
    );
    v.push(caja(22.5, 111.25, 8., 1.5).bg(tema::acento()));
    v.push(caja(25.75, 108., 1.5, 8.).bg(tema::acento()));
    v.push(rotulo("Nuevo", 43., 110., 12., tema::PESO_NORMAL, tema::texto()));
    v.push(glifo('\u{E70D}', 88.5, 114., 9., 8., tema::texto()));

    // Cortar, copiar, pegar, cambiar nombre, compartir, eliminar (deshabilitados, dos tonos)
    v.push(vectores::cortar());
    v.push(vectores::copiar());
    v.push(vectores::pegar());
    v.push(vectores::renombrar());
    v.push(vectores::compartir());
    v.push(vectores::eliminar());

    // Ordenar
    v.push(vectores::ordenar());
    v.push(rotulo("Ordenar", 442., 110., 12., tema::PESO_NORMAL, tema::texto()));
    v.push(glifo('\u{E70D}', 496.5, 114., 9., 8., tema::texto()));

    // Ver: cuatro líneas
    for y in [108., 111., 114., 117.] {
        v.push(caja(528., y, 16., 1.).bg(tema::icono()));
    }
    v.push(rotulo("Ver", 552., 110., 12., tema::PESO_NORMAL, tema::texto()));
    v.push(glifo('\u{E70D}', 579.5, 114., 9., 8., tema::texto()));

    // Más (…)
    for x in [616., 622., 628.] {
        v.push(caja(x, 112., 3.5, 3.5).rounded_full().bg(tema::texto()));
    }

    // Detalles: rectángulo con contorno + columna azul con marcas (pegado al borde derecho)
    if this.panel_detalles {
        v.push(
            caja(w - 104., 97., 92., 32.)
                .rounded(px(4.))
                .bg(tema::fondo_boton_vista()),
        );
    }
    let det_x = w - 91.;
    v.push(
        caja(det_x, 107., 10., 12.)
            .rounded(px(2.))
            .border(px(1.))
            .border_color(tema::icono()),
    );
    v.push(caja(det_x + 10., 107., 6., 12.).rounded_r(px(2.)).bg(tema::acento()));
    for y in [111., 113., 115.] {
        v.push(caja(det_x + 12., y, 2.5, 1.).bg(gpui::rgba(0x2F7FA6FF)));
    }
    v.push(rotulo("Detalles", det_x + 24., 110., 12., tema::PESO_NORMAL, tema::texto()));

    // Línea inferior
    v.push(caja(0., 135., w, 1.).bg(tema::linea()));

    hits.into_iter()
        .chain(v.into_iter().map(|d| d.into_any_element()))
        .collect()
}

// ---------------------------------------------------------------------------
// Panel lateral (x 0..221)
// ---------------------------------------------------------------------------

/// Fila del panel que corresponde a la carpeta actual (para la selección).
fn fila_lateral_activa(this: &Explorador) -> Option<usize> {
    let r = &this.tab().ruta;
    if archivos::es_este_equipo(r) {
        return Some(7);
    }
    let c = &this.rutas;
    if let Some(p) = &c.one_drive {
        if dentro_de(r, p) {
            return Some(0);
        }
    }
    let iguales: [(usize, &Option<PathBuf>); 6] = [
        (1, &c.descargas),
        (2, &c.escritorio),
        (3, &c.documentos),
        (4, &c.imagenes),
        (5, &c.musica),
        (6, &c.videos),
    ];
    for (fila, ruta) in iguales {
        if let Some(p) = ruta {
            if misma_ruta(r, p) {
                return Some(fila);
            }
        }
    }
    if let Some(letra) = letra_unidad(r) {
        match letra {
            'C' => return Some(8),
            'D' => return Some(9),
            _ => {}
        }
    }
    None
}

fn panel_lateral(this: &Explorador, cx: &mut Context<Explorador>, h: f32) -> Vec<AnyElement> {
    let ic = &this.iconos;
    let r = &this.rutas;
    let mut v: Vec<Div> = Vec::new();
    let mut hits: Vec<AnyElement> = Vec::new();

    // Destinos de cada fila del panel (None = recargar; Red = aviso).
    let destinos: [Option<PathBuf>; 11] = [
        r.one_drive.clone(),
        r.descargas.clone(),
        r.escritorio.clone(),
        r.documentos.clone(),
        r.imagenes.clone(),
        r.musica.clone(),
        r.videos.clone(),
        Some(PathBuf::from(archivos::ESTE_EQUIPO)),
        Some(PathBuf::from(r"C:\")),
        Some(PathBuf::from(r"D:\")),
        None,
    ];
    // Parte superior del rectángulo de 34 px de cada fila (para la selección).
    let rects: [f32; 11] = [144., 220., 258., 296., 334., 372., 410., 486., 524., 562., 600.];
    let activa = fila_lateral_activa(this);

    // Zonas de clic con hover (debajo de iconos y textos).
    for i in 0..11 {
        let destino = destinos[i].clone();
        let es_red = i == 10;
        let mut zona = caja(3., rects[i], 216., 34.)
            .id(("lateral", i))
            .cursor_pointer()
            .rounded(px(4.))
            .on_click(cx.listener(move |this, _, _, cx| match &destino {
                Some(d) if d.is_dir() || archivos::es_este_equipo(d) => this.navegar(d.clone(), cx),
                Some(_) => this.actualizar(cx),
                None => {
                    if es_red {
                        this.aviso = Some("La exploración de red todavía no está disponible.".to_string());
                        cx.notify();
                    } else {
                        this.actualizar(cx);
                    }
                }
            }));
        if activa != Some(i) {
            zona = zona.hover(|s| s.bg(hover_suave()).rounded(px(4.)));
        }
        hits.push(zona.into_any_element());
    }

    // Fila seleccionada
    if let Some(i) = activa {
        v.push(caja(3., rects[i], 216., 34.).rounded(px(4.)).bg(tema::seleccion()));
        v.push(caja(3., rects[i] + 7., 4., 20.).rounded_full().bg(tema::indicador()));
    }

    // Divisor con la lista y separadores
    v.push(caja(221., 136., 1., h - 161.).bg(tema::divisor_panel()));
    v.push(caja(13., 198., 196., 1.).bg(tema::separador_panel()));
    v.push(caja(13., 464., 196., 1.).bg(tema::separador_panel()));

    // Iconos del Shell: bitmap de 16 px pintado a 17×17, centrado en la tinta real.
    let filas: [(&Option<Arc<RenderImage>>, f32, f32); 11] = [
        (&ic.one_drive, 50., 161.),
        (&ic.descargas, 50., 237.),
        (&ic.escritorio, 50., 275.),
        (&ic.documentos, 50., 313.),
        (&ic.imagenes, 50., 351.),
        (&ic.musica, 50., 389.),
        (&ic.videos, 50., 427.),
        (&ic.equipo, 50., 502.5),
        (&ic.disco_c, 57.5, 541.),
        (&ic.disco_d, 58., 578.5),
        (&ic.red, 50., 617.),
    ];
    for (icono, cx_icono, cy_icono) in filas {
        if let Some(i) = con_icono(icono, cx_icono - 8.5, cy_icono - 8.5, 17.) {
            v.push(i);
        }
    }

    // Flechas de expansión
    v.push(glifo('\u{E76C}', 20.5, 163., 12., 12., tema::chevron_panel()));
    v.push(glifo('\u{E70D}', 21.5, 504.5, 12., 12., tema::texto()));
    v.push(glifo('\u{E76C}', 28.5, 542., 12., 12., tema::chevron_panel()));
    v.push(glifo('\u{E76C}', 28.5, 581., 12., 12., tema::chevron_panel()));
    v.push(glifo('\u{E76C}', 20.5, 619., 12., 12., tema::chevron_panel()));

    // Chinchetas
    for cy in [238., 276., 314., 352., 390., 428.] {
        v.push(glifo('\u{E718}', 211.5, cy, 12., 12., tema::chincheta()));
    }

    // Textos (13 px)
    let textos: [(&str, f32, f32); 11] = [
        ("OneDrive", 71., 157.),
        ("Descargas", 71., 233.),
        ("Escritorio", 71., 271.),
        ("Documentos", 71., 309.),
        ("Imágenes", 71., 346.),
        ("Music", 71., 385.),
        ("Videos", 71., 423.),
        ("Este equipo", 71., 497.),
        ("Windows (C:)", 79., 537.),
        ("Disco local (D:)", 79., 575.),
        ("Red", 71., 612.),
    ];
    for (texto, x, y) in textos {
        v.push(rotulo(texto, x, y, 13., tema::PESO_NORMAL, tema::texto()));
    }

    hits.into_iter()
        .chain(v.into_iter().map(|d| d.into_any_element()))
        .collect()
}

// ---------------------------------------------------------------------------
// Lista en vista Detalles (x 222..1199, y 136..734)
// ---------------------------------------------------------------------------

/// Caja de edición del nombre (renombrar en línea) usada en las vistas.
fn caja_edicion(x: f32, y: f32, w: f32, h: f32, edicion: &Edicion) -> Div {
    let mut fila_ed: Vec<AnyElement> = Vec::new();
    fila_ed.push(
        div()
            .font_family(tema::FUENTE)
            .text_size(px(12.))
            .font_weight(tema::PESO_NORMAL)
            .text_color(tema::texto())
            .line_height(px(12.))
            .whitespace_nowrap()
            .child(edicion.texto.clone())
            .into_any_element(),
    );
    fila_ed.push(
        div()
            .w(px(1.))
            .h(px(14.))
            .ml(px(1.))
            .bg(tema::texto())
            .into_any_element(),
    );
    caja(x, y, w, h)
        .rounded(px(4.))
        .bg(gpui::rgba(0x1C1C1CFF))
        .border(px(1.5))
        .border_color(tema::acento())
        .child(
            div()
                .ml(px(5.))
                .h_full()
                .flex()
                .items_center()
                .children(fila_ed),
        )
}

/// Nombre de una celda de «Iconos grandes»: centrado, ajusta en varias líneas y corta con
/// puntos suspensivos a las 4 líneas (como el Explorador real).
fn nombre_celda_grande(
    texto: impl Into<SharedString>,
    x: f32,
    y: f32,
    ancho: f32,
    alto: f32,
) -> Div {
    caja(x, y, ancho, alto)
        .overflow_hidden()
        .font_family(tema::FUENTE)
        .text_size(px(12.))
        .font_weight(tema::PESO_NORMAL)
        .text_color(tema::texto())
        .line_height(px(15.))
        .whitespace_normal()
        .text_center()
        .line_clamp(4)
        .child(texto.into())
}

/// Texto de una celda de cuadrícula (nombre o línea secundaria), con recorte.
fn texto_celda(
    texto: impl Into<SharedString>,
    x: f32,
    y: f32,
    ancho: f32,
    alto: f32,
    centrado: bool,
    color: Rgba,
    ajusta: bool,
) -> Div {
    let mut d = caja(x, y, ancho, alto)
        .overflow_hidden()
        .font_family(tema::FUENTE)
        .text_size(px(12.))
        .font_weight(tema::PESO_NORMAL)
        .text_color(color)
        .line_height(px(15.));
    d = if ajusta {
        d.whitespace_normal().text_center()
    } else {
        d.whitespace_nowrap()
    };
    if centrado && !ajusta {
        d = d.text_center();
    }
    d.child(texto.into())
}

fn lista(this: &Explorador, cx: &mut Context<Explorador>, w: f32, h: f32) -> Vec<AnyElement> {
    if archivos::es_este_equipo(&this.tab().ruta) {
        return lista_este_equipo(this, cx, w, h);
    }
    let mut cabecera: Vec<Div> = Vec::new();
    let mut objetivos: Vec<AnyElement> = Vec::new();
    let mut visuales: Vec<Div> = Vec::new();
    let mut extras: Vec<Div> = Vec::new();

    let t = this.tab();
    let visibles = visibles_de(t);
    let total_visible = visibles.len();
    let ancho_lista = (w - 222.0 - this.ancho_panel()).max(120.0);
    let alto_lista = h - 161.0;
    let maximo = this.max_scroll(t, total_visible);
    let primera = t.desplazamiento.min(maximo);

    let total_unidades: usize;
    let vista_unidades: usize;
    let vista_alto: f32;
    let vista_top: f32;
    let contenido_unidad: f32;

    match t.vista {
        Vista::Detalles => {
            // Encabezados de columna (coordenadas relativas a la lista, origen en 222,136)
            cabecera.push(rotulo("Nombre", 31., 9., 12., tema::PESO_NORMAL, tema::texto()));
            cabecera.push(rotulo("Fecha de modificación", 279., 9., 12., tema::PESO_NORMAL, tema::texto()));
            cabecera.push(rotulo("Tipo", 423., 9., 12., tema::PESO_NORMAL, tema::texto()));
            cabecera.push(rotulo("Tamaño", 543., 9., 12., tema::PESO_NORMAL, tema::texto()));

            // Zonas de clic de los encabezados (para ordenar) y flecha sobre la columna activa
            let columnas: [(f32, f32, f32, Columna, &'static str); 4] = [
                (15., 236., 148.5, Columna::Nombre, "cab-nombre"),
                (260., 130., 406., Columna::Fecha, "cab-fecha"),
                (400., 130., 453., Columna::Tipo, "cab-tipo"),
                (540., 260., 591., Columna::Tamano, "cab-tamano"),
            ];
            for (hx, hancho, ax, columna, id) in columnas {
                if t.orden.columna == columna {
                    let flecha = if t.orden.ascendente { '\u{E70E}' } else { '\u{E70D}' };
                    cabecera.push(glifo(flecha, ax, 1.5, 9., 9., gpui::rgba(0xC8C8C8FF)));
                }
                objetivos.push(
                    caja(hx, 2., hancho, 22.)
                        .id(id)
                        .cursor_pointer()
                        .rounded(px(4.))
                        .hover(|s| s.bg(gpui::rgba(0xFFFFFF0A)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.ordenar_por_columna(columna, cx)
                        }))
                        .into_any_element(),
                );
            }

            let ancho_fila = ancho_lista - 16.0;
            for r in 0..(FILAS_VISIBLES + 1) {
                let Some(&idx) = visibles.get(primera + r) else {
                    break;
                };
                let Some(entrada) = t.entradas.get(idx) else {
                    break;
                };
                let dy = ALTO_FILA * r as f32;

                // Objetivo de clic de la fila (el fondo de hover/selección va aquí, debajo del texto)
                let mut fila = caja(15., 30. + dy, ancho_fila, 28.)
                    .id(("fila", idx))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, ev: &ClickEvent, _, cx| {
                        this.clic_en_entrada(idx, ev.click_count(), ev.modifiers().control, ev.modifiers().shift, cx);
                    }))
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                            this.clic_derecho_en_entrada(idx, ev, window, cx);
                        }),
                    );
                if t.es_seleccionado(idx) {
                    fila = fila.bg(seleccion_fila()).rounded(px(4.));
                } else {
                    fila = fila.hover(|s| s.bg(hover_suave()).rounded(px(4.)));
                }
                objetivos.push(fila.into_any_element());

                // Icono: el propio de una unidad, la carpeta genérica, la caché de 16 px o el de la extensión
                let icono = if entrada.es_carpeta {
                    entrada.icono.clone().or_else(|| this.iconos.carpeta.clone())
                } else {
                    this.iconos_cache
                        .get(&entrada.ruta)
                        .cloned()
                        .flatten()
                        .or_else(|| entrada.icono.clone())
                };
                if let Some(ic) = icono {
                    visuales.push(caja(19., 35. + dy, 16., 16.).child(img(ic).w(px(16.)).h(px(16.))));
                }

                // Nombre (o caja de edición si se está renombrando), fecha, tipo y tamaño
                let editando_esta = t.renombrando.as_ref().filter(|ed| ed.indice == idx);
                if let Some(edicion) = editando_esta {
                    visuales.push(caja_edicion(36., 33. + dy, 232., 24., edicion));
                } else {
                    visuales.push(rotulo_nombre(
                        nombre_visible(entrada, this.mostrar_extensiones),
                        39.,
                        39. + dy,
                        226.,
                    ));
                }
                visuales.push(rotulo(
                    entrada.fecha.clone(),
                    279.,
                    39. + dy,
                    12.,
                    tema::PESO_NORMAL,
                    tema::texto_secundario(),
                ));
                visuales.push(
                    rotulo(
                        entrada.tipo.clone(),
                        423.,
                        40. + dy,
                        12.,
                        tema::PESO_NORMAL,
                        tema::texto_secundario(),
                    )
                    .w(px(112.))
                    .overflow_hidden(),
                );
                if !entrada.tamano.is_empty() {
                    visuales.push(
                        rotulo(
                            entrada.tamano.clone(),
                            543.,
                            39. + dy,
                            12.,
                            tema::PESO_NORMAL,
                            tema::texto_secundario(),
                        )
                        .w(px(200.))
                        .overflow_hidden(),
                    );
                }
            }

            // Rectángulo de foco sobre la primera fila cuando no hay selección
            if t.seleccion.is_empty()
                && primera == 0
                && !t.entradas.is_empty()
                && t.renombrando.is_none()
            {
                extras.push(
                    caja(15., 31., 598., 24.)
                        .rounded(px(4.))
                        .border(px(2.))
                        .border_color(tema::texto()),
                );
            }

            total_unidades = total_visible;
            vista_unidades = FILAS_VISIBLES;
            vista_alto = 565.0;
            vista_top = 17.0;
            contenido_unidad = ALTO_FILA;
        }
        Vista::Lista => {
            // Lista compacta: filas de 22 px con icono de 16 y nombre
            let filas = this.filas_lista();
            let ancho_fila = ancho_lista - 16.0;
            for r in 0..(filas + 1) {
                let Some(&idx) = visibles.get(primera + r) else {
                    break;
                };
                let Some(entrada) = t.entradas.get(idx) else {
                    break;
                };
                let y = 3. + 22. * r as f32;
                let mut fila = caja(15., y, ancho_fila, 22.)
                    .id(("filal", idx))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, ev: &ClickEvent, _, cx| {
                        this.clic_en_entrada(idx, ev.click_count(), ev.modifiers().control, ev.modifiers().shift, cx);
                    }))
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                            this.clic_derecho_en_entrada(idx, ev, window, cx);
                        }),
                    );
                if t.es_seleccionado(idx) {
                    fila = fila.bg(seleccion_fila()).rounded(px(4.));
                } else {
                    fila = fila.hover(|s| s.bg(hover_suave()).rounded(px(4.)));
                }
                objetivos.push(fila.into_any_element());

                let icono = if entrada.es_carpeta {
                    entrada.icono.clone().or_else(|| this.iconos.carpeta.clone())
                } else {
                    this.iconos_cache
                        .get(&entrada.ruta)
                        .cloned()
                        .flatten()
                        .or_else(|| entrada.icono.clone())
                };
                if let Some(ic) = icono {
                    visuales.push(caja(19., y + 3., 16., 16.).child(img(ic).w(px(16.)).h(px(16.))));
                }
                let editando_esta = t.renombrando.as_ref().filter(|ed| ed.indice == idx);
                if let Some(edicion) = editando_esta {
                    visuales.push(caja_edicion(36., y - 1., 232., 22., edicion));
                } else {
                    visuales.push(rotulo_nombre(
                        nombre_visible(entrada, this.mostrar_extensiones),
                        39.,
                        y + 5.,
                        (ancho_lista - 62.).max(80.),
                    ));
                }
            }
            total_unidades = total_visible;
            vista_unidades = filas;
            vista_alto = (alto_lista - 6.0).max(44.0);
            vista_top = 3.0;
            contenido_unidad = 22.0;
        }
        vista => {
            // Cuadrícula: iconos (16/48/96/256), Mosaicos y Contenido
            let (columnas, ancho_celda, alto_celda, margen_x, margen_y) =
                metricas_celda(vista, ancho_lista);
            let filas_visibles =
                (((alto_lista - margen_y) / alto_celda).floor() as usize).max(1);
            let total_filas = total_visible.div_ceil(columnas.max(1));
            let tam_ico = vista.tam_icono();
            let tam_f = tam_ico as f32;

            for r in 0..(filas_visibles + 1) {
                let fila_grid = primera + r;
                if fila_grid >= total_filas {
                    break;
                }
                for col in 0..columnas {
                    let pos = fila_grid * columnas + col;
                    let Some(&idx) = visibles.get(pos) else {
                        break;
                    };
                    let Some(entrada) = t.entradas.get(idx) else {
                        break;
                    };
                    let x = margen_x + col as f32 * ancho_celda;
                    let y = margen_y + r as f32 * alto_celda;

                    let mut celda = caja(x, y, ancho_celda, alto_celda)
                        .id(("celda", idx))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, ev: &ClickEvent, _, cx| {
                            this.clic_en_entrada(idx, ev.click_count(), ev.modifiers().control, ev.modifiers().shift, cx);
                        }))
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                                this.clic_derecho_en_entrada(idx, ev, window, cx);
                            }),
                        );
                    if t.es_seleccionado(idx) {
                        celda = celda.bg(seleccion_fila()).rounded(px(4.));
                    } else {
                        celda = celda.hover(|s| s.bg(hover_suave()).rounded(px(4.)));
                    }
                    objetivos.push(celda.into_any_element());

                    // Icono
                    let es_carpeta_normal = entrada.es_carpeta && entrada.icono.is_none();
                    let icono: Option<Arc<RenderImage>> = if es_carpeta_normal {
                        match tam_ico {
                            48 => this.iconos.carpeta_48.clone(),
                            96 => this.iconos.carpeta_96.clone(),
                            256 => this.iconos.carpeta_256.clone(),
                            _ => this.iconos.carpeta.clone(),
                        }
                        .or_else(|| this.iconos.carpeta.clone())
                    } else if tam_ico == 16 {
                        this.iconos_cache
                            .get(&entrada.ruta)
                            .cloned()
                            .flatten()
                            .or_else(|| entrada.icono.clone())
                    } else {
                        this.iconos_grandes
                            .get(&(entrada.ruta.clone(), tam_ico))
                            .cloned()
                            .flatten()
                            .or_else(|| entrada.icono.clone())
                    };

                    let es_iconos = vista.es_iconos();
                    let editando_esta = t.renombrando.as_ref().filter(|ed| ed.indice == idx);

                    if es_iconos {
                        let y_icono = match vista {
                            Vista::ExtraGrande => 10.,
                            Vista::Grande => 0.,
                            Vista::Mediano => 8.,
                            _ => 6.,
                        };
                        if let Some(ic) = icono {
                            visuales.push(
                                caja(
                                    x + (ancho_celda - tam_f) / 2.,
                                    y + y_icono,
                                    tam_f,
                                    tam_f,
                                )
                                .child(img(ic).w(px(tam_f)).h(px(tam_f)).object_fit(gpui::ObjectFit::Contain)),
                            );
                        }
                        let y_nombre = y + y_icono + tam_f + 4.;
                        if let Some(edicion) = editando_esta {
                            let y_ed = if vista == Vista::Grande {
                                y + y_icono + tam_f + 2.
                            } else {
                                y + alto_celda - 28.
                            };
                            visuales.push(caja_edicion(
                                x + 4.,
                                y_ed,
                                ancho_celda - 8.,
                                24.,
                                edicion,
                            ));
                        } else if vista == Vista::Grande {
                            // Nombre debajo de la miniatura: centrado, hasta 4 líneas con «…»
                            visuales.push(nombre_celda_grande(
                                nombre_visible(entrada, this.mostrar_extensiones),
                                x + 7.,
                                y + y_icono + tam_f + 1.,
                                ancho_celda - 14.,
                                60.,
                            ));
                        } else {
                            visuales.push(texto_celda(
                                nombre_visible(entrada, this.mostrar_extensiones),
                                x + 3.,
                                y_nombre,
                                ancho_celda - 6.,
                                30.,
                                true,
                                tema::texto(),
                                true,
                            ));
                        }
                    } else if vista == Vista::Mosaicos {
                        // Icono de 48 a la izquierda, nombre (2 líneas) y tipo a la derecha
                        if let Some(ic) = icono {
                            visuales.push(
                                caja(x + 6., y + 7., 48., 48.).child(
                                img(ic)
                                    .w(px(48.))
                                    .h(px(48.))
                                    .object_fit(gpui::ObjectFit::Contain),
                            ),
                            );
                        }
                        if let Some(edicion) = editando_esta {
                            visuales.push(caja_edicion(x + 60., y + 4., 150., 24., edicion));
                        } else {
                            visuales.push(texto_celda(
                                nombre_visible(entrada, this.mostrar_extensiones),
                                x + 60.,
                                y + 6.,
                                ancho_celda - 66.,
                                30.,
                                false,
                                tema::texto(),
                                true,
                            ));
                        }
                        visuales.push(texto_celda(
                            entrada.tipo.clone(),
                            x + 60.,
                            y + 38.,
                            ancho_celda - 66.,
                            16.,
                            false,
                            tema::texto_secundario(),
                            false,
                        ));
                    } else {
                        // Contenido: icono de 48 + nombre, fecha y tipo/tamaño
                        if let Some(ic) = icono {
                            visuales.push(
                                caja(x + 6., y + 9., 48., 48.).child(
                                img(ic)
                                    .w(px(48.))
                                    .h(px(48.))
                                    .object_fit(gpui::ObjectFit::Contain),
                            ),
                            );
                        }
                        let ancho_txt = ancho_celda - 68.;
                        if let Some(edicion) = editando_esta {
                            visuales.push(caja_edicion(x + 62., y + 3., 160., 24., edicion));
                        } else {
                            visuales.push(texto_celda(
                                nombre_visible(entrada, this.mostrar_extensiones),
                                x + 62.,
                                y + 5.,
                                ancho_txt,
                                16.,
                                false,
                                tema::texto(),
                                false,
                            ));
                        }
                        visuales.push(texto_celda(
                            entrada.fecha.clone(),
                            x + 62.,
                            y + 22.,
                            ancho_txt,
                            16.,
                            false,
                            tema::texto_secundario(),
                            false,
                        ));
                        let tercera = if entrada.tipo.is_empty() {
                            entrada.tamano.clone()
                        } else if entrada.tamano.is_empty() {
                            entrada.tipo.clone()
                        } else {
                            format!("{} · {}", entrada.tipo, entrada.tamano)
                        };
                        visuales.push(texto_celda(
                            tercera,
                            x + 62.,
                            y + 39.,
                            ancho_txt,
                            16.,
                            false,
                            tema::texto_secundario(),
                            false,
                        ));
                    }
                }
            }

            // Rectángulo de foco alrededor del primer elemento (como el Explorador real en
            // Iconos grandes cuando no hay nada seleccionado).
            if vista == Vista::Grande
                && t.seleccion.is_empty()
                && primera == 0
                && !visibles.is_empty()
                && t.renombrando.is_none()
            {
                extras.push(
                    caja(
                        margen_x + 2.,
                        margen_y,
                        ancho_celda - 4.,
                        alto_celda - 2.,
                    )
                    .rounded(px(5.))
                    .border(px(1.5))
                    .border_color(gpui::rgba(0xFFFFFFD8)),
                );
            }

            total_unidades = total_filas;
            vista_unidades = filas_visibles;
            vista_alto = (alto_lista - margen_y).max(50.0);
            vista_top = margen_y;
            contenido_unidad = alto_celda;
        }
    }

    // Estado vacío / error / filtro sin resultados
    if let Some(error) = &t.error {
        extras.push(rotulo(error.clone(), 28., 44., 12., tema::PESO_NORMAL, tema::texto()));
    } else if !t.cargando && t.entradas.is_empty() {
        extras.push(rotulo(
            "Esta carpeta está vacía.",
            28.,
            44.,
            12.,
            tema::PESO_NORMAL,
            tema::texto_tenue(),
        ));
    } else if !t.cargando && total_visible == 0 {
        extras.push(rotulo(
            "No hay elementos que coincidan con la búsqueda.",
            28.,
            44.,
            12.,
            tema::PESO_NORMAL,
            tema::texto_tenue(),
        ));
    }

    // Barra de desplazamiento proporcional
    if total_unidades > vista_unidades {
        let contenido = total_unidades as f32 * contenido_unidad;
        let pulgar = (vista_alto * vista_alto / contenido).clamp(24., vista_alto);
        let fraccion = if maximo > 0 {
            primera as f32 / maximo as f32
        } else {
            0.0
        };
        let top = vista_top + (vista_alto - pulgar) * fraccion.clamp(0., 1.);
        extras.push(
            caja(ancho_lista - 12., top, 5., pulgar)
                .rounded_full()
                .bg(tema::barra_desplazamiento()),
        );
    }

    let hijos: Vec<AnyElement> = cabecera
        .into_iter()
        .map(|d| d.into_any_element())
        .chain(objetivos)
        .chain(visuales.into_iter().map(|d| d.into_any_element()))
        .chain(extras.into_iter().map(|d| d.into_any_element()))
        .collect();

    vec![caja(222., 136., ancho_lista, alto_lista)
        .id("lista")
        .overflow_hidden()
        .on_scroll(cx.listener(|this, ev: &ScrollEvent, _window, cx| this.rueda(ev, cx)))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                this.clic_derecho_en_fondo(ev, window, cx);
            }),
        )
        .children(hijos)
        .into_any_element()]
}

/// Vista especial de "Este equipo", como el Explorador real: encabezado de grupo
/// «Dispositivos y unidades» y fichas de unidad con icono de 48 px, nombre, barra de
/// capacidad usada (azul) y «X GB disponibles de Y GB».
fn lista_este_equipo(
    this: &Explorador,
    cx: &mut Context<Explorador>,
    w: f32,
    h: f32,
) -> Vec<AnyElement> {
    let t = this.tab();
    let visibles = visibles_de(t);
    let ancho_lista = (w - 222.0 - this.ancho_panel()).max(120.0);
    let alto_lista = h - 161.0;

    let mut objetivos: Vec<AnyElement> = Vec::new();
    let mut visuales: Vec<Div> = Vec::new();
    let mut extras: Vec<Div> = Vec::new();

    // Encabezado de grupo
    visuales.push(glifo('\u{E70D}', 21., 13., 14., 9., gpui::rgba(0xC8C8C8FF)));
    visuales.push(rotulo(
        "Dispositivos y unidades",
        38.,
        6.,
        13.,
        tema::PESO_SEMINEGRITA,
        tema::texto(),
    ));

    // Fichas de unidad
    const ANCHO_TILE: f32 = 262.0;
    const ALTO_TILE: f32 = 62.0;
    const GAP_X: f32 = 14.0;
    const GAP_Y: f32 = 10.0;
    const X0: f32 = 16.0;
    const Y0: f32 = 32.0;
    let columnas = (((ancho_lista - X0 - GAP_X) / (ANCHO_TILE + GAP_X)).floor() as usize).max(1);
    let filas_vis = (((alto_lista - Y0 - GAP_Y) / (ALTO_TILE + GAP_Y)).floor() as usize).max(1);
    let total_filas = visibles.len().div_ceil(columnas);
    let max_primera = total_filas.saturating_sub(filas_vis);
    let primera = t.desplazamiento.min(max_primera);

    for pos in (primera * columnas)..visibles.len() {
        let fila = pos / columnas;
        if fila >= primera + filas_vis {
            break;
        }
        let col = pos % columnas;
        let idx = visibles[pos];
        let Some(e) = t.entradas.get(idx) else {
            break;
        };
        let tx = X0 + col as f32 * (ANCHO_TILE + GAP_X);
        let ty = Y0 + (fila - primera) as f32 * (ALTO_TILE + GAP_Y);

        let mut tile = caja(tx, ty, ANCHO_TILE, ALTO_TILE)
            .id(("celda", idx))
            .cursor_pointer()
            .on_click(cx.listener(move |this, ev: &ClickEvent, _, cx| {
                this.clic_en_entrada(
                    idx,
                    ev.click_count(),
                    ev.modifiers().control,
                    ev.modifiers().shift,
                    cx,
                );
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                    this.clic_derecho_en_entrada(idx, ev, window, cx);
                }),
            );
        if t.es_seleccionado(idx) {
            tile = tile.bg(seleccion_fila()).rounded(px(4.));
        } else {
            tile = tile.hover(|s| s.bg(hover_suave()).rounded(px(4.)));
        }
        objetivos.push(tile.into_any_element());

        // Icono de 48 px de la unidad
        let icono = this
            .iconos_grandes
            .get(&(e.ruta.clone(), 48))
            .cloned()
            .flatten()
            .or_else(|| e.icono.clone());
        if let Some(ic) = icono {
            visuales.push(
                caja(tx + 6., ty + 7., 48., 48.).child(
                    img(ic)
                        .w(px(48.))
                        .h(px(48.))
                        .object_fit(gpui::ObjectFit::Contain),
                ),
            );
        }
        // Nombre, barra de capacidad y texto de espacio libre
        visuales.push(rotulo_nombre(e.nombre.clone(), tx + 60., ty + 6., ANCHO_TILE - 66.));
        let ancho_barra = ANCHO_TILE - 66.0;
        let fraccion = if e.total > 0 {
            (e.total.saturating_sub(e.libre) as f32 / e.total as f32).clamp(0., 1.)
        } else {
            0.0
        };
        visuales.push(
            caja(tx + 60., ty + 26., ancho_barra, 4.)
                .rounded(px(2.))
                .bg(gpui::rgba(0xFFFFFF2E)),
        );
        if fraccion > 0.0 {
            visuales.push(
                caja(tx + 60., ty + 26., (ancho_barra * fraccion).max(2.), 4.)
                    .rounded(px(2.))
                    .bg(gpui::rgba(0x4CC2FFF2)),
            );
        }
        visuales.push(rotulo(
            e.tamano.clone(),
            tx + 60.,
            ty + 38.,
            12.,
            tema::PESO_NORMAL,
            tema::texto_secundario(),
        ));
    }

    // Barra de desplazamiento proporcional (si hay más filas de fichas de las visibles)
    if total_filas > filas_vis {
        let vista_top = Y0;
        let vista_alto = (alto_lista - Y0 - GAP_Y).max(40.0);
        let contenido = total_filas as f32 * (ALTO_TILE + GAP_Y);
        let pulgar = (vista_alto * vista_alto / contenido).clamp(24., vista_alto);
        let fraccion = if max_primera > 0 {
            primera as f32 / max_primera as f32
        } else {
            0.0
        };
        let top = vista_top + (vista_alto - pulgar) * fraccion.clamp(0., 1.);
        extras.push(
            caja(ancho_lista - 12., top, 5., pulgar)
                .rounded_full()
                .bg(tema::barra_desplazamiento()),
        );
    }

    let hijos: Vec<AnyElement> = objetivos
        .into_iter()
        .chain(visuales.into_iter().map(|d| d.into_any_element()))
        .chain(extras.into_iter().map(|d| d.into_any_element()))
        .collect();

    vec![caja(222., 136., ancho_lista, alto_lista)
        .id("lista")
        .overflow_hidden()
        .on_scroll(cx.listener(|this, ev: &ScrollEvent, _window, cx| this.rueda(ev, cx)))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                this.clic_derecho_en_fondo(ev, window, cx);
            }),
        )
        .children(hijos)
        .into_any_element()]
}

impl Explorador {
    /// Selecciona solo `idx` (y lo deja como ancla), limpiando el renombrado en curso.
    fn seleccionar_solo(&mut self, idx: usize, cx: &mut Context<Self>) {
        let t = self.tab_mut();
        t.seleccionar_solo(idx);
        t.renombrando = None;
        if self.panel_detalles || self.panel_vista_previa {
            self.pedir_iconos_visibles(cx);
        }
    }

    /// Clic izquierdo en una fila/celda: selección simple, Ctrl+clic alterna, Mayús+clic
    /// selecciona el rango desde el ancla y doble clic abre.
    fn clic_en_entrada(
        &mut self,
        idx: usize,
        veces: usize,
        ctrl: bool,
        shift: bool,
        cx: &mut Context<Self>,
    ) {
        self.editando_ruta = None;
        self.editando_busqueda = false;
        self.menu = None;
        self.aviso = None;
        if veces == 2 && !ctrl && !shift {
            self.seleccionar_solo(idx, cx);
            self.abrir_entrada(idx, cx);
            cx.notify();
            return;
        }
        let activa = self.activa;
        {
            let t = &mut self.pestanas[activa];
            t.renombrando = None;
            if shift {
                let vis = visibles_de(t);
                let ancla_idx = t.ancla.or_else(|| t.seleccion.first().copied());
                let pos_hasta = vis.iter().position(|&x| x == idx);
                let pos_desde = ancla_idx.and_then(|a| vis.iter().position(|&x| x == a));
                match (pos_desde, pos_hasta) {
                    (Some(a), Some(b)) => {
                        let (a, b) = if a <= b { (a, b) } else { (b, a) };
                        t.seleccion = vis[a..=b].to_vec();
                        t.seleccion.sort_unstable();
                        if t.ancla.is_none() {
                            t.ancla = Some(idx);
                        }
                        t.cursor = Some(idx);
                    }
                    _ => t.seleccionar_solo(idx),
                }
            } else if ctrl {
                t.alternar_seleccion(idx);
            } else {
                t.seleccionar_solo(idx);
            }
        }
        if self.panel_detalles || self.panel_vista_previa {
            self.pedir_iconos_visibles(cx);
        }
        cx.notify();
    }

    /// Clic derecho sobre una fila/celda: menú contextual nativo del Shell.
    fn clic_derecho_en_entrada(
        &mut self,
        idx: usize,
        ev: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.editando_ruta = None;
        self.editando_busqueda = false;
        self.aviso = None;
        {
            let t = self.tab_mut();
            t.renombrando = None;
            if t.es_seleccionado(idx) {
                t.ancla = Some(idx);
                t.cursor = Some(idx);
            } else {
                t.seleccionar_solo(idx);
            }
        }
        if self.panel_detalles || self.panel_vista_previa {
            self.pedir_iconos_visibles(cx);
        }
        let x = f32::from(ev.position.x) + 1.;
        let y = f32::from(ev.position.y);
        let Some(entrada) = self.tab().entradas.get(idx) else {
            return;
        };
        let ruta = entrada.ruta.clone();
        cx.stop_propagation();
        let hwnd = hwnd_de_ventana(window);
        if hwnd == 0 || !self.lanzar_menu_nativo(hwnd, ruta, x, y, false, cx) {
            self.menu = Some(MenuAbierto {
                x,
                y,
                indice: Some(idx),
                tipo: TipoMenu::Contextual,
            });
            cx.notify();
        }
    }

    /// Clic derecho en el fondo de la lista: menú contextual nativo de la carpeta.
    fn clic_derecho_en_fondo(
        &mut self,
        ev: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.editando_ruta = None;
        self.editando_busqueda = false;
        self.aviso = None;
        let x = f32::from(ev.position.x) + 1.;
        let y = f32::from(ev.position.y);
        let ruta = self.tab().ruta.clone();
        if archivos::es_este_equipo(&ruta) {
            self.menu = Some(MenuAbierto {
                x,
                y,
                indice: None,
                tipo: TipoMenu::Contextual,
            });
            cx.notify();
            return;
        }
        let hwnd = hwnd_de_ventana(window);
        if hwnd == 0 || !self.lanzar_menu_nativo(hwnd, ruta, x, y, true, cx) {
            self.menu = Some(MenuAbierto {
                x,
                y,
                indice: None,
                tipo: TipoMenu::Contextual,
            });
            cx.notify();
        }
    }

    /// Muestra el menú contextual nativo del Shell. Se encola en una tarea de primer plano
    /// para ejecutarlo cuando GPUI ya no tiene prestado el estado de la app (el bucle modal
    /// de TrackPopupMenuEx puede repintar la ventana); al cerrarse recarga la carpeta solo
    /// si se ejecutó un comando.
    fn lanzar_menu_nativo(
        &mut self,
        hwnd: isize,
        ruta: PathBuf,
        x: f32,
        y: f32,
        es_fondo: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        if hwnd == 0 {
            return false;
        }
        let tarea = cx.spawn(async move |this, cx| {
            // Ceder el turno para salir del listener de GPUI (donde el App está prestado).
            cx.background_spawn(async {}).await;
            let ejecuto =
                archivos::menu_contextual_shell_sync(hwnd, &ruta, Some((x, y)), es_fondo);
            let _ = this.update(cx, |this, cx| {
                if ejecuto {
                    this.actualizar(cx);
                } else {
                    cx.notify();
                }
            });
        });
        tarea.detach();
        true
    }
}

fn hwnd_de_ventana(window: &Window) -> isize {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let Ok(manejador) = HasWindowHandle::window_handle(window) else {
        return 0;
    };
    match manejador.as_raw() {
        RawWindowHandle::Win32(w) => w.hwnd.get() as isize,
        _ => 0,
    }
}

// ---------------------------------------------------------------------------
// Menú contextual propio
// ---------------------------------------------------------------------------

/// Franja transparente alrededor del menú para cerrarlo al pulsar fuera.
fn franja_fondo(x: f32, y: f32, w: f32, h: f32, k: usize, cx: &mut Context<Explorador>) -> AnyElement {
    caja(x, y, w.max(0.5), h.max(0.5))
        .id(("menu-fondo", k))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.menu = None;
                cx.notify();
            }),
        )
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(|this, _, _, cx| {
                this.menu = None;
                cx.notify();
            }),
        )
        .into_any_element()
}

/// Alto de una fila de menú y de un separador.
const ALTO_ITEM_MENU: f32 = 32.0;
const ALTO_SEP_MENU: f32 = 9.0;

/// Filas de cada menú propio (Ver, Mostrar, Ordenar y el contextual de respaldo).
fn filas_de_menu(this: &Explorador, menu: &MenuAbierto) -> Vec<FilaMenu> {
    let item = |accion, etiqueta| FilaMenu::Item {
        accion,
        etiqueta,
        icono: None,
        marca: MarcaMenu::Ninguna,
        submenu: false,
    };
    match menu.tipo {
        TipoMenu::Contextual => {
            if menu.indice.is_some() {
                vec![
                    item(AccionMenu::Abrir, "Abrir"),
                    FilaMenu::Separador,
                    item(AccionMenu::Copiar, "Copiar"),
                    item(AccionMenu::Cortar, "Cortar"),
                    FilaMenu::Separador,
                    item(AccionMenu::Renombrar, "Cambiar nombre"),
                    item(AccionMenu::Eliminar, "Eliminar"),
                ]
            } else {
                vec![
                    item(AccionMenu::Pegar, "Pegar"),
                    FilaMenu::Separador,
                    item(AccionMenu::NuevaCarpeta, "Nueva carpeta"),
                    FilaMenu::Separador,
                    item(AccionMenu::Actualizar, "Actualizar"),
                ]
            }
        }
        TipoMenu::Ordenar => vec![
            item(AccionMenu::OrdenarPor(Columna::Nombre), "Nombre"),
            item(AccionMenu::OrdenarPor(Columna::Fecha), "Fecha de modificación"),
            item(AccionMenu::OrdenarPor(Columna::Tipo), "Tipo"),
            item(AccionMenu::OrdenarPor(Columna::Tamano), "Tamaño"),
        ],
        TipoMenu::Ver => {
            let vista_actual = this.tab().vista;
            let vista = |v: Vista, etiqueta: &'static str| FilaMenu::Item {
                accion: AccionMenu::VistaSel(v),
                etiqueta,
                icono: Some(IconoMenu::Vista(v)),
                marca: if vista_actual == v {
                    MarcaMenu::Vineta
                } else {
                    MarcaMenu::Ninguna
                },
                submenu: false,
            };
            vec![
                vista(Vista::ExtraGrande, "Iconos muy grandes"),
                vista(Vista::Grande, "Iconos grandes"),
                vista(Vista::Mediano, "Iconos medianos"),
                vista(Vista::Pequeno, "Iconos pequeños"),
                vista(Vista::Lista, "Lista"),
                vista(Vista::Detalles, "Detalles"),
                vista(Vista::Mosaicos, "Iconos"),
                vista(Vista::Contenido, "Contenido"),
                FilaMenu::Separador,
                FilaMenu::Item {
                    accion: AccionMenu::AlternarPanelDetalles,
                    etiqueta: "Panel de detalles",
                    icono: Some(IconoMenu::PanelDetalles),
                    marca: if this.panel_detalles {
                        MarcaMenu::Vineta
                    } else {
                        MarcaMenu::Ninguna
                    },
                    submenu: false,
                },
                FilaMenu::Item {
                    accion: AccionMenu::AlternarPanelVistaPrevia,
                    etiqueta: "Panel de vista previa",
                    icono: Some(IconoMenu::PanelVistaPrevia),
                    marca: if this.panel_vista_previa {
                        MarcaMenu::Vineta
                    } else {
                        MarcaMenu::Ninguna
                    },
                    submenu: false,
                },
                FilaMenu::Separador,
                FilaMenu::Item {
                    accion: AccionMenu::AbrirSubmenuMostrar { x: 0., y: 0. },
                    etiqueta: "Mostrar",
                    icono: None,
                    marca: MarcaMenu::Ninguna,
                    submenu: true,
                },
            ]
        }
        TipoMenu::Mostrar => vec![
            FilaMenu::Item {
                accion: AccionMenu::AlternarExtensiones,
                etiqueta: "Extensiones de nombre de archivo",
                icono: None,
                marca: if this.mostrar_extensiones {
                    MarcaMenu::Check
                } else {
                    MarcaMenu::Ninguna
                },
                submenu: false,
            },
            FilaMenu::Item {
                accion: AccionMenu::AlternarOcultos,
                etiqueta: "Elementos ocultos",
                icono: None,
                marca: if this.mostrar_ocultos {
                    MarcaMenu::Check
                } else {
                    MarcaMenu::Ninguna
                },
                submenu: false,
            },
        ],
    }
}

/// Dibuja a vector el icono de 16×16 de una fila del menú Ver en (x, y) relativo a la fila.
fn icono_menu(icono: IconoMenu, x: f32, y: f32) -> Vec<Div> {
    let mut v: Vec<Div> = Vec::new();
    let claro = gpui::rgba(0xE0DFDFFF);
    let azul = tema::acento();
    match icono {
        IconoMenu::Vista(vista) => match vista {
            Vista::Lista => {
                for i in 0..3 {
                    let yy = y + 2.5 + i as f32 * 4.5;
                    v.push(caja(x + 1., yy, 3., 3.).rounded(px(0.5)).bg(claro));
                    v.push(caja(x + 6., yy + 0.75, 9.5, 1.5).bg(claro));
                }
            }
            Vista::Detalles => {
                for i in 0..3 {
                    let yy = y + 2.5 + i as f32 * 4.5;
                    v.push(caja(x, yy, 3.5, 3.5).rounded(px(0.5)).bg(claro));
                    let ancho = if i == 1 { 8. } else { 10.5 };
                    v.push(caja(x + 5.5, yy + 1., ancho, 1.5).bg(claro));
                }
            }
            Vista::Contenido => {
                for i in 0..3 {
                    let yy = y + 2.5 + i as f32 * 4.5;
                    v.push(caja(x + 1., yy, 2., 3.).bg(claro));
                    v.push(caja(x + 5., yy + 0.75, 10.5, 1.5).bg(claro));
                }
            }
            _ => {
                // Cuadrícula de 4 cuadraditos: su tamaño representa el de los iconos.
                let lado: f32 = match vista {
                    Vista::ExtraGrande => 7.0,
                    Vista::Grande => 6.0,
                    Vista::Mediano => 5.0,
                    Vista::Mosaicos => 5.0,
                    _ => 3.0,
                };
                let hueco = ((16.0 - 2.0 * lado) / 3.0).max(2.0);
                let total = lado * 2.0 + hueco;
                let x0 = x + (16.0 - total) / 2.0;
                let y0 = y + (16.0 - total) / 2.0;
                for (dx, dy) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                    v.push(
                        caja(
                            x0 + dx * (lado + hueco),
                            y0 + dy * (lado + hueco),
                            lado,
                            lado,
                        )
                        .rounded(px(if lado >= 5.0 { 1.0 } else { 0.5 }))
                        .bg(claro),
                    );
                }
            }
        },
        IconoMenu::PanelDetalles => {
            v.push(
                caja(x + 1., y + 2., 14., 12.)
                    .rounded(px(2.))
                    .border(px(1.))
                    .border_color(claro),
            );
            v.push(
                caja(x + 8.5, y + 2.5, 6., 11.)
                    .rounded(px(1.5))
                    .bg(azul),
            );
            for i in 0..3 {
                v.push(caja(x + 10.5, y + 5. + i as f32 * 2.5, 2.5, 1.).bg(gpui::rgba(0x2F7FA6FF)));
            }
        }
        IconoMenu::PanelVistaPrevia => {
            v.push(
                caja(x + 1., y + 2., 14., 12.)
                    .rounded(px(2.))
                    .border(px(1.))
                    .border_color(claro),
            );
            v.push(
                caja(x + 1.5, y + 2.5, 5., 11.)
                    .rounded(px(1.5))
                    .bg(azul),
            );
            for i in 0..3 {
                v.push(
                    caja(
                        x + 8.,
                        y + 4.5 + i as f32 * 2.5,
                        if i == 2 { 4. } else { 5.5 },
                        1.,
                    )
                    .bg(claro),
                );
            }
        }
    }
    v
}

fn menu_contextual(this: &Explorador, cx: &mut Context<Explorador>, w: f32, h: f32) -> Vec<AnyElement> {
    let Some(menu) = &this.menu else {
        return Vec::new();
    };
    let mut out: Vec<AnyElement> = Vec::new();

    let filas_menu = filas_de_menu(this, menu);
    let con_iconos = matches!(menu.tipo, TipoMenu::Ver);
    let con_marcas = matches!(menu.tipo, TipoMenu::Ver | TipoMenu::Mostrar);
    let ancho: f32 = match menu.tipo {
        TipoMenu::Ver => 228.0,
        TipoMenu::Mostrar => 248.0,
        _ => 204.0,
    };
    let alto: f32 = filas_menu
        .iter()
        .map(|f| match f {
            FilaMenu::Separador => ALTO_SEP_MENU,
            FilaMenu::Item { .. } => ALTO_ITEM_MENU,
        })
        .sum::<f32>()
        + 8.0;
    let x = menu.x.min(w - ancho - 4.).max(4.);
    let y = menu.y.min(h - alto - 4.).max(4.);
    let x_label = if con_iconos {
        48.0
    } else if con_marcas {
        32.0
    } else {
        14.0
    };

    // El fondo para cerrar son cuatro franjas que rodean el menú (no lo tapan: si lo taparan,
    // se quedarían con los clics de las opciones).
    out.push(franja_fondo(0., 0., w, y, 0, cx));
    out.push(franja_fondo(0., y + alto, w, h - (y + alto), 1, cx));
    out.push(franja_fondo(0., y, x, alto, 2, cx));
    out.push(franja_fondo(x + ancho, y, w - (x + ancho), alto, 3, cx));

    let mut filas: Vec<AnyElement> = Vec::new();
    let mut k = 0usize;
    let mut y_fila = y + 4.0;
    for fila in filas_menu {
        match fila {
            FilaMenu::Separador => {
                filas.push(
                    div()
                        .h(px(ALTO_SEP_MENU))
                        .w_full()
                        .flex()
                        .items_center()
                        .child(
                            div()
                                .h(px(1.))
                                .w_full()
                                .ml(px(10.))
                                .mr(px(10.))
                                .bg(gpui::rgba(0xFFFFFF14)),
                        )
                        .into_any_element(),
                );
                y_fila += ALTO_SEP_MENU;
            }
            FilaMenu::Item {
                accion,
                etiqueta,
                icono,
                marca,
                submenu,
            } => {
                let accion = match accion {
                    AccionMenu::AbrirSubmenuMostrar { .. } => AccionMenu::AbrirSubmenuMostrar {
                        x: (x + ancho - 6.0).min(w - 256.0).max(4.0),
                        y: (y_fila - 4.0).min(h - 84.0).max(4.0),
                    },
                    otra => otra,
                };
                let mut hijos: Vec<AnyElement> = Vec::new();
                if con_marcas {
                    match marca {
                        MarcaMenu::Vineta => hijos.push(
                            caja(10., (ALTO_ITEM_MENU - 4.0) / 2.0, 4., 4.)
                                .rounded_full()
                                .bg(tema::texto())
                                .into_any_element(),
                        ),
                        MarcaMenu::Check => hijos.push(
                            glifo(
                                '\u{E73E}',
                                15.,
                                ALTO_ITEM_MENU / 2.0,
                                14.,
                                11.,
                                tema::texto(),
                            )
                            .into_any_element(),
                        ),
                        MarcaMenu::Ninguna => {}
                    }
                }
                if let Some(ic) = icono {
                    hijos.extend(
                        icono_menu(ic, 28., (ALTO_ITEM_MENU - 16.0) / 2.0)
                            .into_iter()
                            .map(|d| d.into_any_element()),
                    );
                }
                hijos.push(
                    caja(x_label, 0., ancho - x_label - 26., ALTO_ITEM_MENU)
                        .flex()
                        .items_center()
                        .child(
                            div()
                                .font_family(tema::FUENTE)
                                .text_size(px(13.))
                                .font_weight(tema::PESO_NORMAL)
                                .text_color(tema::texto())
                                .line_height(px(13.))
                                .whitespace_nowrap()
                                .child(etiqueta),
                        )
                        .into_any_element(),
                );
                if submenu {
                    hijos.push(
                        glifo(
                            '\u{E76C}',
                            ancho - 16.,
                            ALTO_ITEM_MENU / 2.0,
                            12.,
                            10.,
                            tema::texto(),
                        )
                        .into_any_element(),
                    );
                }
                filas.push(
                    div()
                        .id(("menu", k))
                        .relative()
                        .h(px(ALTO_ITEM_MENU))
                        .w_full()
                        .rounded(px(5.))
                        .cursor_pointer()
                        .hover(|s| s.bg(gpui::rgba(0xFFFFFF14)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.ejecutar_accion_menu(accion, cx)
                        }))
                        .children(hijos)
                        .into_any_element(),
                );
                k += 1;
                y_fila += ALTO_ITEM_MENU;
            }
        }
    }

    out.push(
        div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(ancho))
            .pt(px(4.))
            .pb(px(4.))
            .pl(px(4.))
            .pr(px(4.))
            .rounded(px(8.))
            .bg(gpui::rgba(0x2B2B2BFF))
            .border(px(1.))
            .border_color(gpui::rgba(0xFFFFFF1A))
            .flex()
            .flex_col()
            .id("menu-caja")
            .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| cx.stop_propagation()))
            .children(filas)
            .into_any_element(),
    );
    out
}

// Panel de detalles (a la derecha de la lista; botón "Detalles" de la barra de comandos)
// ---------------------------------------------------------------------------

fn panel_detalles(this: &Explorador, _cx: &mut Context<Explorador>, w: f32, h: f32) -> Vec<AnyElement> {
    if !this.panel_detalles {
        return Vec::new();
    }
    let x0 = w - 300.0;
    let mut v: Vec<Div> = Vec::new();
    v.push(caja(x0, 136., 1., h - 161.).bg(tema::divisor_panel()));
    let t = this.tab();
    if let Some(e) = t.item_activo().and_then(|idx| t.entradas.get(idx)) {
        // Icono de 48 px (carpeta genérica, caché grande o el de 16 como respaldo)
        let icono: Option<Arc<RenderImage>> = if e.es_carpeta && e.icono.is_none() {
            this.iconos
                .carpeta_48
                .clone()
                .or_else(|| this.iconos.carpeta.clone())
        } else {
            this.iconos_grandes
                .get(&(e.ruta.clone(), 48))
                .cloned()
                .flatten()
                .or_else(|| e.icono.clone())
        };
        if let Some(ic) = icono {
            v.push(caja(x0 + 16., 152., 48., 48.).child(img(ic).w(px(48.)).h(px(48.))));
        }
        // Nombre (dos líneas como máximo)
        v.push(
            caja(x0 + 16., 212., 268., 38.)
                .overflow_hidden()
                .font_family(tema::FUENTE)
                .text_size(px(13.))
                .font_weight(tema::PESO_SEMINEGRITA)
                .text_color(tema::texto())
                .line_height(px(18.))
                .whitespace_normal()
                .child(nombre_visible(e, this.mostrar_extensiones)),
        );
        // Datos: etiqueta y valor
        let mut datos: Vec<(String, String)> = Vec::new();
        if !e.tipo.is_empty() {
            datos.push(("Tipo:".into(), e.tipo.clone()));
        }
        if !e.tamano.is_empty() {
            datos.push(("Tamaño:".into(), e.tamano.clone()));
        }
        if !e.fecha.is_empty() {
            datos.push(("Fecha de modificación:".into(), e.fecha.clone()));
        }
        if !archivos::es_este_equipo(&e.ruta) {
            datos.push(("Ruta:".into(), e.ruta.to_string_lossy().to_string()));
        }
        let mut y = 264.0;
        for (etiqueta, valor) in datos {
            v.push(rotulo(
                etiqueta,
                x0 + 16.,
                y,
                12.,
                tema::PESO_NORMAL,
                tema::texto_secundario(),
            ));
            y += 18.;
            v.push(
                caja(x0 + 16., y - 4., 268., 40.)
                    .overflow_hidden()
                    .font_family(tema::FUENTE)
                    .text_size(px(12.))
                    .font_weight(tema::PESO_NORMAL)
                    .text_color(tema::texto())
                    .line_height(px(16.))
                    .whitespace_normal()
                    .child(valor),
            );
            y += 38.;
        }
    } else {
        v.push(rotulo(
            "Selecciona un elemento para ver sus detalles.",
            x0 + 16.,
            156.,
            12.,
            tema::PESO_NORMAL,
            tema::texto_tenue(),
        ));
    }
    v.into_iter().map(|d| d.into_any_element()).collect()
}

// ---------------------------------------------------------------------------
// Panel de vista previa (a la derecha de la lista; menú Ver › Panel de vista previa)
// ---------------------------------------------------------------------------

fn panel_vista_previa(
    this: &Explorador,
    _cx: &mut Context<Explorador>,
    w: f32,
    h: f32,
) -> Vec<AnyElement> {
    if !this.panel_vista_previa {
        return Vec::new();
    }
    let x0 = w - 300.0;
    let mut v: Vec<Div> = Vec::new();
    v.push(caja(x0, 136., 1., h - 161.).bg(tema::divisor_panel()));
    let t = this.tab();
    if let Some(e) = t.item_activo().and_then(|idx| t.entradas.get(idx)) {
        // Miniatura (imágenes, vídeos…) o icono grande del elemento seleccionado.
        match this.vistas_previas.get(&e.ruta) {
            Some(Some(ic)) => {
                v.push(
                    caja(x0 + 16., 148., 268., 208.)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            img(ic.clone())
                                .w(px(268.))
                                .h(px(208.))
                                .object_fit(gpui::ObjectFit::Contain),
                        ),
                );
            }
            Some(None) => {
                v.push(rotulo(
                    "No hay vista previa disponible.",
                    x0 + 16.,
                    200.,
                    12.,
                    tema::PESO_NORMAL,
                    tema::texto_tenue(),
                ));
            }
            None => {
                v.push(rotulo(
                    "Cargando vista previa…",
                    x0 + 16.,
                    200.,
                    12.,
                    tema::PESO_NORMAL,
                    tema::texto_tenue(),
                ));
            }
        }
        v.push(
            caja(x0 + 16., 372., 268., 38.)
                .overflow_hidden()
                .font_family(tema::FUENTE)
                .text_size(px(13.))
                .font_weight(tema::PESO_SEMINEGRITA)
                .text_color(tema::texto())
                .line_height(px(18.))
                .whitespace_normal()
                .child(nombre_visible(e, this.mostrar_extensiones)),
        );
        let mut linea = String::new();
        if !e.tipo.is_empty() {
            linea.push_str(&e.tipo);
        }
        if !e.tamano.is_empty() {
            if !linea.is_empty() {
                linea.push_str(" · ");
            }
            linea.push_str(&e.tamano);
        }
        if !linea.is_empty() {
            v.push(rotulo(
                linea,
                x0 + 16.,
                418.,
                12.,
                tema::PESO_NORMAL,
                tema::texto_secundario(),
            ));
        }
        if !e.fecha.is_empty() {
            v.push(rotulo(
                e.fecha.clone(),
                x0 + 16.,
                440.,
                12.,
                tema::PESO_NORMAL,
                tema::texto_secundario(),
            ));
        }
    } else {
        v.push(rotulo(
            "Selecciona un archivo para obtener una vista previa.",
            x0 + 16.,
            156.,
            12.,
            tema::PESO_NORMAL,
            tema::texto_tenue(),
        ));
    }
    v.into_iter().map(|d| d.into_any_element()).collect()
}

// ---------------------------------------------------------------------------
// Barra de estado (anclada abajo: y H-25 .. H)
// ---------------------------------------------------------------------------

fn barra_estado(this: &Explorador, cx: &mut Context<Explorador>, w: f32, h: f32) -> Vec<AnyElement> {
    let t = this.tab();
    let vis = visibles_de(t).len();
    let sin_cargar = t.cargando && t.entradas.is_empty();
    let texto = if let Some(aviso) = &this.aviso {
        aviso.clone()
    } else if t.error.is_some() || sin_cargar {
        String::new()
    } else if t.seleccion.len() == 1 {
        "1 elemento seleccionado".to_string()
    } else if t.seleccion.len() > 1 {
        format!("{} elementos seleccionados", t.seleccion.len())
    } else if vis == 1 {
        "1 elemento".to_string()
    } else {
        format!("{vis} elementos")
    };
    let mostrar_barra =
        this.aviso.is_none() && t.error.is_none() && t.seleccion.is_empty() && !sin_cargar;
    let base = h - 25.0;

    // Zonas de clic de los dos botones de vista (debajo del dibujo)
    let mut hits: Vec<AnyElement> = Vec::new();
    hits.push(
        caja(w - 53., base, 24., 24.)
            .id("vista-detalles")
            .cursor_pointer()
            .rounded(px(4.))
            .hover(|s| s.bg(hover_suave()))
            .on_click(cx.listener(|this, _, _, cx| this.cambiar_vista(Vista::Detalles, cx)))
            .into_any_element(),
    );
    hits.push(
        caja(w - 25., base, 24., 24.)
            .id("vista-iconos")
            .cursor_pointer()
            .rounded(px(4.))
            .hover(|s| s.bg(hover_suave()))
            .on_click(cx.listener(|this, _, _, cx| this.cambiar_vista(Vista::Grande, cx)))
            .into_any_element(),
    );

    let mut v: Vec<Div> = vec![rotulo(texto, 16., h - 17., 12., tema::PESO_NORMAL, tema::texto())];
    if mostrar_barra {
        v.push(caja(101., h - 19., 1., 12.).bg(tema::texto()));
    }

    // Botón "Detalles"
    if t.vista == Vista::Detalles {
        v.push(caja(w - 53., base, 24., 24.).rounded(px(4.)).bg(tema::fondo_boton_vista()));
        v.push(caja(w - 48., base + 7., 16., 12.).bg(tema::placa_boton_vista()));
        for dy in [1., 4., 7., 10.] {
            v.push(caja(w - 48., base + 7. + dy, 16., 1.).bg(tema::linea_boton_vista()));
        }
    } else {
        for dy in [1., 4., 7., 10.] {
            v.push(caja(w - 48., base + 7. + dy, 16., 1.).bg(gpui::rgba(0xC8C7C780)));
        }
    }

    // Segundo botón de vista (contorno redondeado con subrayado)
    if t.vista != Vista::Detalles {
        v.push(caja(w - 25., base, 24., 24.).rounded(px(4.)).bg(tema::fondo_boton_vista()));
    }
    v.push(
        caja(w - 23.5, base + 5.5, 13., 10.)
            .rounded(px(3.))
            .border(px(1.))
            .border_color(linea_boton_detalle()),
    );
    v.push(caja(w - 24., base + 17., 14., 1.5).bg(linea_boton_detalle()));

    hits.into_iter()
        .chain(v.into_iter().map(|d| d.into_any_element()))
        .collect()
}
