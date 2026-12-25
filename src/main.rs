#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ajustes;
mod archivos;
mod iconos;
mod tema;
mod vectores;
mod vista;

use gpui::{
    App, Bounds, TitlebarOptions, WindowBackgroundAppearance, WindowBounds, WindowOptions, point,
    prelude::*, px, size,
};
use gpui_platform::application;

use crate::iconos::Iconos;
use crate::vista::Explorador;

fn main() {
    let iconos = Iconos::cargar();

    application().run(move |cx: &mut App| {
        // Al cerrar la última ventana (botón X nativo, Alt+F4…) se termina el proceso.
        cx.on_window_closed(|cx, _ventana| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::new(point(px(200.), px(120.)), size(px(tema::ANCHO), px(tema::ALTO)));
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Explorador".into()),
                    appears_transparent: true,
                    ..Default::default()
                }),
                window_background: WindowBackgroundAppearance::MicaBackdrop,
                window_min_size: Some(size(px(900.), px(560.))),
                ..Default::default()
            },
            move |_, cx| cx.new(|cx| Explorador::nuevo(iconos.clone(), cx)),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
