//! Iconos vectoriales de la barra de comandos (dos tonos, como en el Explorador real).
//!
//! Cada función devuelve un elemento posicionado en coordenadas de la captura
//! (marco visible 1200×760). Los trazos diagonales se pintan con `canvas` +
//! `PathBuilder`; los marcos redondeados, con divs.

use gpui::{
    Div, LineJoin, PathBuilder, PathStyle, Pixels, Point, Rgba, StrokeOptions, Window, canvas, div,
    point, prelude::*, px, rgba,
};

fn gris() -> Rgba {
    rgba(0x616060FF)
}

fn azul_apagado() -> Rgba {
    rgba(0x2B566CFF)
}

fn fondo() -> Rgba {
    rgba(0x191919FF)
}

fn blanco_icono() -> Rgba {
    rgba(0xE0DFDFFF)
}

fn azul() -> Rgba {
    rgba(0x4CC2FFFF)
}

fn caja_local(x: f32, y: f32, w: f32, h: f32) -> Div {
    div().absolute().left(px(x)).top(px(y)).w(px(w)).h(px(h))
}

/// Contenedor posicionado en (x, y) cuyos hijos usan coordenadas locales.
fn contenedor(x: f32, y: f32, w: f32, h: f32) -> Div {
    div().absolute().left(px(x)).top(px(y)).w(px(w)).h(px(h))
}

struct Lienzo<'a> {
    ventana: &'a mut Window,
    origen: Point<Pixels>,
}

impl<'a> Lienzo<'a> {
    fn punto(&self, x: f32, y: f32) -> Point<Pixels> {
        point(self.origen.x + px(x), self.origen.y + px(y))
    }

    fn trazo(&mut self, puntos: &[(f32, f32)], ancho: f32, color: Rgba) {
        let mut b = PathBuilder::stroke(px(ancho));
        if let Some(&(x0, y0)) = puntos.first() {
            b.move_to(self.punto(x0, y0));
        }
        for &(x, y) in puntos.iter().skip(1) {
            b.line_to(self.punto(x, y));
        }
        if let Ok(ruta) = b.build() {
            self.ventana.paint_path(ruta, color);
        }
    }

    fn trazo_redondo(&mut self, puntos: &[(f32, f32)], ancho: f32, color: Rgba) {
        let estilo = PathStyle::Stroke(StrokeOptions {
            line_width: ancho,
            line_join: LineJoin::Round,
            ..Default::default()
        });
        let mut b = PathBuilder::stroke(px(ancho)).with_style(estilo);
        if let Some(&(x0, y0)) = puntos.first() {
            b.move_to(self.punto(x0, y0));
        }
        for &(x, y) in puntos.iter().skip(1) {
            b.line_to(self.punto(x, y));
        }
        if let Ok(ruta) = b.build() {
            self.ventana.paint_path(ruta, color);
        }
    }

    fn circulo(&mut self, cx: f32, cy: f32, radio: f32, ancho: f32, color: Rgba) {
        let mut b = PathBuilder::stroke(px(ancho));
        b.move_to(self.punto(cx + radio, cy));
        b.arc_to(
            point(px(radio), px(radio)),
            px(0.),
            false,
            false,
            self.punto(cx - radio, cy),
        );
        b.arc_to(
            point(px(radio), px(radio)),
            px(0.),
            false,
            false,
            self.punto(cx + radio, cy),
        );
        b.close();
        if let Ok(ruta) = b.build() {
            self.ventana.paint_path(ruta, color);
        }
    }
}

fn lienzo(x: f32, y: f32, w: f32, h: f32, pintar: impl Fn(&mut Lienzo) + 'static) -> Div {
    contenedor(x, y, w, h).child(canvas(
        |_, _, _| {},
        move |bounds, _, ventana, _| {
            let mut l = Lienzo {
                ventana,
                origen: bounds.origin,
            };
            pintar(&mut l);
        },
    ))
}

/// Cortar: tijeras grises con anillas azules. Caja en (127, 104), 16×18.
pub fn cortar() -> Div {
    lienzo(127., 104., 16., 18., |l| {
        l.trazo(&[(3.4, 1.2), (9.8, 11.0)], 1.15, gris());
        l.trazo(&[(12.6, 1.2), (5.2, 11.0)], 1.15, gris());
        l.circulo(3.5, 13.5, 2.55, 1.15, azul_apagado());
        l.circulo(11.5, 13.5, 2.55, 1.15, azul_apagado());
    })
}

/// Copiar: hoja trasera gris y delantera azul. Caja en (176, 106), 15×14.
pub fn copiar() -> Div {
    contenedor(176., 106., 15., 14.)
        .child(
            caja_local(0., 3., 8.3, 10.8)
                .rounded(px(2.))
                .border(px(1.))
                .border_color(gris()),
        )
        .child(
            caja_local(5., 0., 9., 11.)
                .rounded(px(2.))
                .border(px(1.))
                .border_color(azul_apagado())
                .bg(fondo()),
        )
}

/// Pegar: portapapeles gris con hoja azul. Caja en (224, 105), 14×16.
pub fn pegar() -> Div {
    contenedor(224., 105., 14., 16.)
        .child(
            caja_local(0., 0., 12., 16.)
                .rounded(px(2.))
                .border(px(1.))
                .border_color(gris()),
        )
        .child(
            caja_local(3., 0., 6., 3.2)
                .rounded(px(1.6))
                .border(px(1.))
                .border_color(gris())
                .bg(fondo()),
        )
        .child(
            caja_local(6., 5., 8., 11.)
                .rounded(px(2.))
                .border(px(1.))
                .border_color(azul_apagado())
                .bg(fondo()),
        )
}

/// Cambiar nombre: marco gris, letra A y cursor azules. Caja en (271, 105), 16×16.
pub fn renombrar() -> Div {
    contenedor(271., 105., 16., 16.)
        .child(
            caja_local(0., 2., 16., 12.)
                .rounded(px(2.))
                .border(px(1.))
                .border_color(gris()),
        )
        .child(lienzo(0., 0., 16., 16., |l| {
            // Letra A
            l.trazo(&[(5.5, 4.4), (2.2, 10.9)], 1.2, azul_apagado());
            l.trazo(&[(5.5, 4.4), (8.8, 10.9)], 1.2, azul_apagado());
            l.trazo(&[(3.3, 8.45), (7.8, 8.45)], 1.2, azul_apagado());
            // Cursor de texto
            l.trazo(&[(10.5, 0.5), (10.5, 15.5)], 1.2, azul_apagado());
            l.trazo(&[(8., 0.5), (13., 0.5)], 1.2, azul_apagado());
            l.trazo(&[(8., 15.5), (13., 15.5)], 1.2, azul_apagado());
        }))
}

/// Compartir: caja gris con flecha azul. Caja en (320, 106), 14×14.
pub fn compartir() -> Div {
    contenedor(320., 106., 15., 14.)
        .child(
            caja_local(0., 1., 13., 13.)
                .rounded(px(2.))
                .border(px(1.))
                .border_color(gris()),
        )
        // borra el borde superior derecho para abrir la caja
        .child(caja_local(5.5, 0., 8., 10.).bg(fondo()))
        .child(lienzo(0., 0., 15., 14., |l| {
            // Punta de flecha (chevron hacia la derecha)
            l.trazo(&[(9.6, 0.4), (13.6, 5.0), (9.5, 9.2)], 1.2, azul_apagado());
            // Palo superior
            l.trazo(&[(9.6, 0.4), (9.6, 2.3)], 1.2, azul_apagado());
            // Curva de la cola
            l.trazo(&[(9.6, 2.3), (6.4, 3.3), (4.7, 5.4), (3.6, 7.7), (3.6, 9.2)], 1.2, azul_apagado());
            l.trazo(&[(4.9, 7.4), (7.6, 6.6), (9.6, 6.5)], 1.2, azul_apagado());
        }))
}

/// Eliminar: papelera gris. Caja en (368, 105), 14×16.
pub fn eliminar() -> Div {
    contenedor(368., 105., 14., 16.)
        // asa
        .child(
            caja_local(5., 0., 4.2, 2.6)
                .rounded_t(px(2.))
                .border(px(1.))
                .border_color(gris()),
        )
        // tapa
        .child(caja_local(0., 2., 14., 1.).bg(gris()))
        // cuerpo
        .child(
            caja_local(1., 3., 12., 13.)
                .rounded_b(px(2.5))
                .border_l(px(1.))
                .border_r(px(1.))
                .border_b(px(1.))
                .border_color(gris()),
        )
        // ranuras
        .child(caja_local(5., 6., 1., 6.).bg(gris()))
        .child(caja_local(8., 6., 1., 6.).bg(gris()))
}

/// Ordenar: flecha ascendente blanca y descendente azul. Caja en (417, 106), 18×13.
pub fn ordenar() -> Div {
    lienzo(417.5, 106., 18., 13., |l| {
        // Flecha arriba (blanca)
        l.trazo(&[(5.0, 1.5), (5.0, 12.3)], 1.1, blanco_icono());
        l.trazo_redondo(&[(1.3, 4.9), (5.0, 1.3), (8.8, 4.9)], 1.45, blanco_icono());
        // Flecha abajo (azul)
        l.trazo(&[(12.0, 1.3), (12.0, 12.0)], 1.15, azul());
        l.trazo_redondo(&[(8.3, 8.3), (12.0, 12.1), (15.7, 8.3)], 1.7, azul());
    })
}
