# Traspaso: clon del Explorador de Windows 11 en Rust + GPUI

Fecha: 2026-12-24 (actualizado tras retomar el proyecto en OpenCode).
Estado: **explorador funcional que reproduce `capturas/real.png` a 1200×760**: lista carpetas reales en segundo plano, navega (panel lateral, migas, atrás/adelante/subir/actualizar, barra de dirección editable), **pestañas múltiples**, orden por columnas, búsqueda en la carpeta, atajos de teclado y **operaciones de archivos** (copiar, cortar, pegar, renombrar, nueva carpeta, eliminar a la papelera mediante `IFileOperation`), con portapapeles `CF_HDROP` compatible con el Explorador real. Además: **controles de ventana nativos** (minimizar/maximizar/restaurar/cerrar), **layout adaptable** a cualquier tamaño, **8 vistas** (Iconos muy grandes, Iconos grandes, Iconos medianos, Iconos pequeños, Lista, Detalles, Iconos, Contenido) con **miniaturas reales** de imágenes, vídeos, PDF y Office, **menú Ver completo** (iconos, vista activa, Panel de detalles, Panel de vista previa, submenú Mostrar), **extensiones ocultas por defecto** y opciones **Mostrar › Extensiones de nombre de archivo / Elementos ocultos**, **menú contextual nativo del Shell** (`IContextMenu`, con submenús dinámicos) con el botón derecho, **panel de detalles**, **panel de vista previa**, **selección múltiple** (Ctrl/Mayús+clic, Ctrl+A, Mayús+flechas), vista **"Este equipo"** con el encabezado "Dispositivos y unidades" y fichas de unidad con barra de capacidad, **arranque en "Este equipo"** con la vista **"Iconos grandes"** por defecto y **vista recordada por carpeta** (persistida en disco).
Pendiente: arrastrar y soltar, "Propiedades" propia, portapapeles al cortar se queda con rutas viejas, papelera visible, OneDrive/red/MTP, refresco automático (vigilancia de cambios), tema claro, renombrar por clic lento, agrupar por, vista previa enriquecida (zoom/reproducción), abrir varias pestañas en carpetas distintas desde el menú.

## 1. Qué pidió el usuario

- Un explorador de archivos en **Rust**, que se vea **"al píxel" como el Explorador original de Windows 11**.
- Interfaz con **GPUI** (se le explicó la alternativa Tauri y aceptó GPUI).
- Referencias que pidió revisar: rustyfiles, WinRust y cajonera 0.3.0 (sección 11).
- Habla español; responderle en español.

Alcance de la fase 1: navegación, pestañas, iconos y operaciones básicas con papelera.
Después: miniaturas, búsqueda, atajos y vista previa; luego menú contextual nativo y arrastrar y soltar; al final OneDrive, red y MTP.

Expectativa ya comunicada: se igualan medidas, colores, fuentes e iconos y se comprueba con capturas. Puede quedar una diferencia mínima en el suavizado del texto.

## 2. Equipo (actualizado)

| | |
|---|---|
| Sistema | Windows 11 Home Single Language, 10.0.26300 |
| Pantalla | 1920×1080, 96 DPI (100 %), GTX 1060 |
| Tema | Oscuro, transparencia activada |
| Idioma | Interfaz es-MX, formato regional es-CL (fechas `15-05-2026 22:29`, `05-09-2026 9:14`) |
| Explorador | Extensiones y ocultos no visibles, vista compacta desactivada |
| Rust | `stable-x86_64-pc-windows-msvc` 1.101.0 (fijado en `rust-toolchain.toml`) y `stable-x86_64-pc-windows-gnu` 1.100.1 residual |
| Instalado hoy (autorizado por el usuario) | VS 2022 Build Tools 17.14.47 (MSVC 14.44.35207) + Windows SDK 10.0.26100.0 con `fxc.exe`, vía winget; toolchain msvc vía rustup |
| Fuentes | `SegUIVar.ttf` (familias "Segoe UI Variable Text/Small/Display"…), `SegoeIcons.ttf` (Segoe Fluent Icons), `segoeui.ttf` |

### Bloqueos anteriores: resueltos

- **Ruta larga**: el proyecto se movió a `D:\Users\SP4MM3R\Documents\Proyectos IA\Rust Explorer` (antes `D:\Users\SP4MM3R\Documents\Codex\explorador`). La carpeta temporal original de Claude sigue intacta.
- **`fxc.exe`**: lo aporta el Windows SDK. Además existe `herramientas/compilar_shaders.py`, que compila los 16 `.cso` con `D3DCompile` de `d3dcompiler_47.dll` (por si se vuelve a un entorno sin SDK; con `GPUI_SHADERS_DIR` apuntando a su salida). No hace falta con MSVC + SDK.
- **GNU**: descartado. El `dlltool` de rustup para `windows-gnu` busca un `as.exe` que no viene en el componente `rust-mingw` y falla. Con MSVC compila todo sin problemas.

### Cómo se captura (importante)

`herramientas/capturar_app.ps1` arranca el ejecutable, ajusta el marco visible a 1200×760 (pone el rectángulo exterior en 1214×767), **trae la ventana al primer plano con el truco de la tecla Alt** (`keybd_event(VK_MENU)` + `SetForegroundWindow`) y captura con `PrintWindow(PW_RENDERFULLCONTENT)`.

- Sin el truco de Alt la ventana no queda activa: DWM pinta el fondo Mica como sólido `#202020`, los botones de ventana salen inactivos y la captura no sirve para comparar.
- La primera ventana visible del proceso es un `PseudoConsoleWindow` de 0×0; el script filtra por tamaño > 100 px.
- La ventana aparece unos segundos en el escritorio del usuario (OpenCode suele estar maximizado detrás).
- El `captura.ps1` original (para el Explorador real) sigue funcionando; su modo `-ProcId` no se ha retocado.

### Cómo encajan las coordenadas

El marco visible de 1200×760 no es el cliente de GPUI:

- Ventana exterior: (200,120) 1214×767; marco visible DWM: (207,120) 1200×760; **cliente GPUI: (208,120) 1198×759**.
- Es decir: `captura_x = layout_x + 1`, `captura_y = layout_y`.
- `vista.rs` coloca un lienzo raíz de 1200×760 en `left(-1)` y todo se posiciona en **coordenadas de la captura** (las de la sección 8). La columna 0 y la 1199 y la fila 759 del marco visible son borde DWM y no las pinta la app (igual que el Explorador real).

## 3. Archivos

Carpeta: `D:\Users\SP4MM3R\Documents\Proyectos IA\Rust Explorer` (repositorio git con remoto `https://github.com/SPxMM3R1/rust-explorer`; `capturas/` y `target/` en `.gitignore`).

| Archivo | Qué es |
|---|---|
| `build.rs` | genera en tiempo de compilación `explorador.ico` con el icono de `explorer.exe` (`PrivateExtractIconsW`, tamaños 16/24/32/48/64/256, entradas BMP 32 bits) y lo compila con `rc.exe` del Windows SDK como recurso ID 1 (`cargo:rustc-link-arg`), el que GPUI carga con `LoadImageW` para la ventana y la barra de tareas; si no hay `rc.exe` solo avisa |
| `Cargo.toml` | gpui / gpui_platform `=0.3.0` sin features por defecto, `image = 0.25`, `raw-window-handle = 0.6` (para el HWND), `windows = 0.62` (Foundation, Gdi, Globalization, Com, DataExchange, Memory, Ole, Time, Shell, Shell_Common, WindowsAndMessaging) |
| `rust-toolchain.toml` | fija `stable-x86_64-pc-windows-msvc` |
| `src/main.rs` | arranque, `Iconos::cargar()`, ventana 1200×760 (mínimo 900×560 con `window_min_size`) con `TitlebarOptions { appears_transparent: true }` y `WindowBackgroundAppearance::MicaBackdrop`; `cx.on_window_closed(... cx.quit())` para que cerrar termine el proceso; oculta consola en release |
| `src/ajustes.rs` | persistencia ligera: vistas recordadas por carpeta (clave normalizada → id de vista) y preferencias globales (extensiones, ocultos, paneles) en `%LOCALAPPDATA%\Explorador\estado.txt` (o `EXPLORADOR_CONFIG`); escritura atómica |
| `src/tema.rs` | colores y pesos (tokens deducidos de las capturas) |
| `src/vista.rs` | UI completa: marco fiel a la captura, layout adaptable (`viewport_size()+2/+1`), controles de ventana (`WindowControlArea::{Drag, Min, Max, Close}`), pestañas, 8 vistas, panel de detalles, menús propios (Ordenar/Ver/Más), barra de estado dinámica y estado interactivo (`Explorador`) |
| `src/archivos.rs` | listado real con `FindFirstFileExW`, fechas con el formato regional del usuario, nombres de tipo con `AssocQueryStringW`, tamaños, orden natural (`StrCmpLogicalW`), rutas de carpetas conocidas, unidades (`listar_unidades`), portapapeles `CF_HDROP`, operaciones `IFileOperation` y **menú contextual nativo del Shell** (`menu_contextual_shell` con `IContextMenu`) |
| `src/vectores.rs` | iconos vectoriales de dos tonos de la barra de comandos (cortar, copiar, pegar, renombrar, compartir, eliminar, ordenar) con `canvas` + `PathBuilder` |
| `src/iconos.rs` | iconos del Shell en tiempo de ejecución con `IShellItemImageFactory` (16, 48, 96 y 256 px), `SHGetKnownFolderIDList` y `SHGetSpecialFolderLocation`; HBITMAP → BGRA → `RenderImage` |
| `herramientas/capturar_app.ps1` | arranca, ajusta, activa y captura la app (ver arriba); respeta `EXPLORADOR_RUTA` |
| `herramientas/probar_clics.ps1` | prueba de interacción: abre la app, hace clics/rueda reales y guarda `capturas/paso*.png` |
| `herramientas/probar_ventana.ps1` | prueba de los controles nativos de ventana: maximizar, restaurar (vuelve a 1200×760), minimizar, cerrar (el proceso termina) y doble clic en la barra de título |
| `herramientas/probar_funciones.ps1` | prueba funcional en `%TEMP%\explorador-pruebas` (teclado/ratón reales): renombrar con F2, Ctrl+Shift+N, Ctrl+C/V, Ctrl+X/V, Supr, pestañas, barra de dirección, orden, menú contextual nativo (captura de pantalla + Esc) y búsqueda; guarda `capturas/f*.png` y comprueba el sistema de archivos |
| `herramientas/probar_vistas.ps1` | prueba de las 8 vistas del menú Ver, botones de vista de la barra de estado, menú Ordenar, flechas en cuadrícula, panel de detalles, "Este equipo" (unidades) y aviso de Red; guarda `capturas/g*.png` |
| `herramientas/probar_menu_nativo.ps1` | prueba del menú contextual nativo en `%TEMP%\explorador-menu`: clic derecho sobre un elemento y sobre el fondo (captura de pantalla real `n1..n3`), Esc y ejecución real de "Abrir" (abre una ventana nueva del gestor predeterminado, que se cierra al final) |
| `herramientas/probar_ver_menu.ps1` | prueba del menú Ver real (iconos, viñeta de vista activa, Panel de detalles, Panel de vista previa, submenú Mostrar), miniaturas de imágenes en Iconos muy grandes/grandes, panel de vista previa, extensiones ocultas por defecto y elementos ocultos en `%TEMP%\explorador-vistas`; guarda `capturas/h*.png` |
| `herramientas/analizar_dump.py` | lee un volcado `.dmp` de Windows (minidump) y recorre la pila con dbghelp + el PDB del `.exe`, para diagnosticar cierres como el 0xc0000409 del menú nativo |
| `herramientas/oculto.ps1` | utilidades para probar **en segundo plano oculto**: abre la ventana fuera de pantalla y con `WS_EX_TOOLWINDOW` (sin barra de tareas ni primer plano), envía clics/rueda/teclas con `PostMessage` (el estado de Ctrl/Mayús/Alt se simula con `SetKeyboardState` en la cola de entrada compartida con `AttachThreadInput`, que es lo que consulta GPUI) y captura con `PrintWindow`; no mueve el ratón ni el teclado reales |
| `herramientas/probar_oculto.ps1` | suite de pruebas ocultas (arranque, vistas recordadas, menú Ver/Mostrar, miniaturas, vista previa, selección múltiple, renombrar, nueva carpeta, copiar/mover, Supr, pestañas, dirección y búsqueda); capturas `capturas/o*.png` |
| `herramientas/probar_estado.ps1` | prueba de arranque en "Este equipo" con vista "Iconos", vista por defecto en carpetas nuevas, guardado/restauración de la vista por carpeta al reabrir la app y al volver con Atrás; guarda `capturas/k*.png` |
| `herramientas/probar_seleccion.ps1` | prueba de selección múltiple (Mayús+clic, Ctrl+clic, Ctrl+A, Mayús+flechas, Esc, Ctrl+C/V de varios elementos); guarda `capturas/s*.png` |
| `herramientas/analizar.py` | `tramos-x`, `tramos-y`, `caja`, `pixeles`: mide tramos de color de una captura |
| `herramientas/grupos.py` | agrupa píxeles por columnas (cajas de glifos, iconos, textos) |
| `herramientas/diferencias.py` | compara real vs propia por zonas y genera mapa de calor |
| `herramientas/volcar_iconos.py` | vuelca iconos del Shell a PNG para inspeccionar tamaños/renditions |
| `herramientas/compilar_shaders.py` | alternativa a `fxc.exe` con `d3dcompiler_47.dll` (no necesaria ahora) |
| `captura.ps1`, `medir.py` | utilidades heredadas para capturar/medir el Explorador real |
| `capturas/real.png` | referencia: `C:\Windows`, marco de 1200×760 |
| `capturas/real2.png` | referencia: `C:\Windows\Web` |
| `capturas/z1.png`, `z2.png` | ampliaciones de detalles de la referencia |
| `capturas/mia.png` | última captura de la app en `C:\Windows` (comparada con `real.png`) |
| `capturas/mapa_diff.png` | mapa de diferencias real vs `mia.png` |
| `capturas/mia_system32.png` | captura navegando a `C:\Windows\System32` (4944 elementos) |
| `capturas/mia_proyecto.png` | captura en la carpeta del proyecto (archivos, tipos, tamaños, iconos propios) |
| `capturas/paso1_inicio.png` … `paso7_rueda.png` | resultado de `probar_clics.ps1`: inicio, Descargas, C:\, doble clic en Program Files, atrás, doble clic en Windows, rueda |
| `capturas/f1_inicio.png` … `f15_final.png` | resultado de `probar_funciones.ps1`: selección con flechas, renombrado en línea, nueva carpeta, pegado, movimiento, borrado, dos pestañas, barra de dirección, orden por Tipo, menú contextual y búsqueda |
| `capturas/v1_inicio.png`, `v2_maximizada.png` | capturas de la app normal y maximizada (1920×1080) para comprobar el layout adaptable |
| `capturas/g0..g18*.png` | resultado de `probar_vistas.ps1`: menú Ver, cada una de las 8 vistas, botones de vista de la barra de estado, rueda y flechas en cuadrícula, menú Ordenar, panel de detalles, "Este equipo", apertura de C: y aviso de Red |
| `capturas/n1..n4*.png` | resultado de `probar_menu_nativo.ps1`: capturas de pantalla del menú contextual nativo del Shell (elemento, fondo, tras Esc y tras "Abrir") |
| `capturas/h0..h9*.png` | resultado de `probar_ver_menu.ps1`: Detalles sin extensiones, menú Ver nuevo, Iconos muy grandes y grandes con miniaturas, panel de vista previa, submenú Mostrar, extensiones visibles, elementos ocultos |
| `capturas/k1..k8*.png` | resultado de `probar_estado.ps1`: inicio en Este equipo (encabezado y fichas con barra), carpeta nueva en Iconos, cambio a Detalles guardado, reapertura en Detalles, cambio a Iconos grandes y reapertura, C:\Windows por defecto en Iconos y vuelta con la vista recordada |
| `capturas/s1..s7*.png` | resultado de `probar_seleccion.ps1`: Mayús+clic (rango), Ctrl+clic (añadir), Ctrl+C/V de 4 elementos, Ctrl+A (4 y 5), vuelta sin selección y Mayús+Abajo ×2 (3 seleccionados) |

## 4. Cómo compilar, capturar y comparar

```powershell
cargo build                      # ~5 min la primera vez; incremental 10-70 s
cargo build --release
powershell -NoProfile -ExecutionPolicy Bypass -File herramientas\capturar_app.ps1 -Out "$PWD\capturas\mia.png"
# para la build optimizada:  -Exe "$PWD\target\release\explorador.exe"
python herramientas\diferencias.py capturas\real.png capturas\mia.png --mapa capturas\mapa_diff.png
python herramientas\analizar.py tramos-y capturas\real.png 600 0 760 --tol 2
python herramientas\grupos.py capturas\real.png 202 48 898 80 --lum 70 --gap 4
```

Notas:

- `GPUI_SHADERS_DIR` sobra con MSVC + SDK (`build.rs` de `gpui_renderer_d3d11` encuentra `fxc.exe` solo).
- En `debug` la app muestra consola (útil para el aviso de iconos que no cargan); en `release` no.
- La textura Mica de la app varía unos pocos niveles según el escritorio; al comparar, las zonas translúcidas pueden diferir ~1-3 por canal.
- Para abrir la app en otra carpeta (pruebas): definir `EXPLORADOR_RUTA` antes de lanzarla; por defecto abre `C:\Windows`.
- `herramientas/probar_clics.ps1` mueve el ratón de verdad durante unos segundos y deja la ventana al frente (restaura la posición del cursor al terminar).

## 5. Qué ya está hecho (marco estático, 1200×760)

Reproducido y verificado contra `capturas/real.png` con `herramientas/diferencias.py`:

- **Título y pestañas**: pestaña activa x 9–248, y 9–39, radio superior 8, curvas inversas en la base (aprox. 1–2 px), capa `#3A3A3A` al 45 % (`0x73`); icono de carpeta del Shell 16 px idéntico (x 17, y 16); título "C:\Windows" 12 px seminegrita; X (E711) y + (E710). Los botones minimizar/maximizar/cerrar **los dibuja Windows** (estilo WS_CAPTION + tema oscuro + `hide_title_bar`); la zona de arrastre es un hitbox `WindowControlArea::Drag` de x 0–1060.
- **Navegación**: fondo capa; atrás/adelante/subir/actualizar con Segoe Fluent Icons a 12 px (E72B, E72A, E74A, E72C); atrás/adelante deshabilitados `#787474`, resto blanco. Dirección x 202–897 y búsqueda x 906–1187, y 48–79, radio 4, blanco 5,9 % (`0x0F`). Icono de PC = glifo `E7F4` (TVMonitor) a 16 px `#D6D5D5`. Migas "Este equipo", "Windows (C:)", "Windows" a **14 px** blanco; chevrones E76C (x 253, 368, 490, 588); marcador "Buscar en Windows" 14 px `#D2D2D2`; lupa E721 12 px.
- **Líneas** y 88 e y 135: `#3A3A3A` opaco; barra de comandos `#191919` opaca; separadores verticales x 108, 401, 599 (y 97–128) `#2C2C2C`.
- **Comandos**: Nuevo (círculo 15×15 `#DCDBDB` + más azul `#4CC2FF`, texto 12 px, chevron E70D 8 px); los seis botones deshabilitados y Ordenar se dibujan a vector en dos tonos (`#616060` + `#2B566C`; Ordenar blanco `#E0DFDF` + azul `#4CC2FF`); Ver = 4 líneas de 16×1 en y 108/111/114/117; Más = 3 puntos; Detalles = contorno 10×12 + columna azul 6×12 con 3 marcas; textos 12 px blanco.
- **Panel lateral** (x 0–221; divisor x 221, y 136–734, blanco 14,1 % `0x24`): filas con iconos del Shell **de 16 px pintados a 17×17** (el Explorador real los pinta así: arte de 16 escalado a 17; con 20 px se veían más grandes y distintos). Escritorio, Este equipo y Red salen de `CSIDL_DESKTOPDIRECTORY`, `CSIDL_DRIVES` y `CSIDL_NETWORK` (sus FOLDERID fallan con `0x80070002`); el resto de `SHGetKnownFolderIDList`; C: y D: de `SHCreateItemFromParsingName`. Textos a **13 px**. Selección rect x 3–218, y 524–557 (radio 4, blanco 6,3 % `0x10`); indicador x 3–6, y 531–550 (radio 2, `#66CEFF`); chinchetas E718 `#C0C0C0`; chevrones `#949494` (E76C) y blanco (E70D, "Este equipo"); separadores x 13–208 en y 198 y 464 `#534F4E`.
- **Lista** (x 222–1199, y 136–734, recortada): encabezados 12 px blanco en x 254/502/645/765 con tinta en y 144–152; flecha de orden E70E pequeña sobre Nombre (~370, 136–139). Filas de 28 px: icono de carpeta 16 px en x 241 (tinta 172–184 en la fila 1), nombre x 261 blanco, fecha x 501 y tipo x 645 en `#DDDDDD`, todo 12 px; 21 filas visibles de `C:\Windows` (la 21 solo asoma 3 px); rectángulo de foco x 237–834, y 167–190, borde blanco 2 px, radio 4; barra de desplazamiento x 1188–1192, y 153–241, blanco 28,6 % (`0x49`).
- **Estado** (y 735–759, Mica): "129 elementos" 12 px blanco en x 16 (tinta y 742–750); barra vertical x 101, y 741–752; botón Detalles activo x 1147–1170, y 735–758, fondo `#4E4948` radio 4 con placa interior x 1152–1167, y 742–753 (blanco 6,2 % `0x10`) y 4 líneas 16×1 `#C8C7C7` en y 743/746/749/752; botón "Iconos grandes": contorno 13×10 redondeado + subrayado x 1176–1189, color `#C6C2C2`.

Resultado de `diferencias.py` (umbral 24 por canal): **3,2 % de píxeles distintos** en total (título 0,6 %, navegación 0,6 %, comandos 1,5 %, panel 2,7 %, lista 4,0 %, estado 1,4 %). Casi todas las diferencias son bordes de glifos por suavizado de texto; los iconos del panel alinean a (0,0) con diferencia media de 3–10 por canal.

### Interactividad (hecho después del marco estático)

- **Listado real en segundo plano** (`src/archivos.rs`): `FindFirstFileExW` con `FindExInfoBasic` + `FIND_FIRST_EX_LARGE_FETCH` y reintento estándar (códigos 18/87/50/1); se saltan `.`/`..`, ocultos y sistema (como el Explorador configurado); orden natural `StrCmpLogicalW` con carpetas primero; fecha regional con `GetLocaleInfoEx(LOCALE_SSHORTDATE)` + `GetDateFormatEx` + `GetTimeFormatEx(TIME_NOSECONDS)` (da `15-05-2026 22:29`, `05-09-2026 9:14`); tipo con `AssocQueryStringW(ASSOCSTR_FRIENDLYDOCNAME, ".ext")` y respaldo `SHGetFileInfoW(SHGFI_TYPENAME)`; tamaño estilo Explorador (`KB`/`MB`/`GB` con coma decimal); rutas de Descargas/Escritorio/Documentos/Imágenes/Music/Videos/OneDrive con `SHGetKnownFolderPath`.
- **Hilo de interfaz sin bloqueos**: cada listado es una *generación* (`generacion: u64`); `cx.spawn` + `cx.background_spawn` listan fuera del hilo de UI y, si llega tarde un listado viejo, se descarta. El estado de la vista (`Explorador` en `vista.rs`) guarda ruta, entradas, historial atrás/adelante, selección, desplazamiento, error y la caché de iconos propios.
- **Iconos**: un icono por extensión en el listado (rápido aun con miles de archivos, p. ej. System32 con 4944); los iconos propios de `.exe`, `.lnk`, `.ico`, `.msi`… se piden de forma perezosa solo para las filas visibles (`pedir_iconos_visibles`) y se guardan en `iconos_cache` (misma idea que el pool de miniaturas de rustyfiles).
- **Navegación**: clic en Descargas, Escritorio, Documentos, Imágenes, Music, Videos, OneDrive, Windows (C:) y Disco local (D:) en el panel (la fila seleccionada y su indicador se mueven solos según la ruta; "Este equipo" y "Red" recargan); migas de la barra de dirección clicables (con colapso `…` en rutas de más de 3 tramos); atrás/adelante con historial (se atenúan cuando no hay); subir; actualizar; doble clic en carpeta; rueda del ratón (3 filas por muesca, como Windows); barra de desplazamiento proporcional al número de elementos.
- **Selección y hover**: las filas de la lista se seleccionan con clic (fondo translúcido) y muestran hover; el rectángulo de foco de la primera fila desaparece al seleccionar; hover suave en botones de navegación, filas del panel y de la lista. La barra de estado muestra `N elementos` / `1 elemento`; errores típicos (acceso denegado, unidad ausente) se muestran en la lista.
- **Probado con `herramientas/probar_clics.ps1`** (clics y rueda reales sobre la ventana): inicio en `C:\Windows`, clic en Descargas, clic en Windows (C:), doble clic en `Program Files`, atrás, doble clic en `Windows`, rueda: ver `capturas/paso*.png`.
### Funciones de explorador (segunda pasada, ya hecho)

- **Pestañas reales**: `Explorador` guarda `Vec<Pestana>` (cada una con ruta, entradas, historial, selección, scroll, orden, filtro, generación); clic para cambiar, X para cerrar (la última no se cierra), `+` abre una pestaña nueva en la carpeta actual. Con una sola pestaña el dibujo coincide con la captura; con varias se reparten el ancho (máx. 240 px, mín. 120 px).
- **Orden por columnas**: clic en los encabezados Nombre / Fecha / Tipo / Tamaño; segundo clic invierte; la flecha (E70E/E70D) se dibuja sobre la columna activa. Carpetas siempre primero; empate por nombre natural (`StrCmpLogicalW`).
- **Abrir**: doble clic o Enter en carpeta navega; en archivo lo abre con el programa predeterminado (`ShellExecuteW("open")` en un hilo aparte).
- **Teclado** (`cx.observe_keystrokes`; ojo: GPUI nombra las flechas `"up"/"down"/"left"/"right"`, no `"arrow*"`): flechas arriba/abajo mueven la selección y hacen scroll; Enter abre; Retroceso sube; Alt+←/→ atrás/adelante; F5 actualizar; F2 renombrar; Supr → papelera; Mayús+Supr → borrado definitivo (pide confirmación el Shell); Ctrl+C/X/V; Ctrl+Shift+N nueva carpeta; Ctrl+L editar dirección (el primer carácter reemplaza todo el texto; Ctrl+V pega texto del portapapeles); Esc cancela/limpia; Intro/Esc también en edición y búsqueda.
- **Renombrar en línea**: caja de edición sobre la fila (borde azul #4CC2FF, texto + cursor); Enter confirma con `std::fs::rename`, Esc cancela; nombres vacíos o con caracteres inválidos se rechazan con aviso; al terminar se recarga y se vuelve a seleccionar el nombre nuevo. F2/Nueva carpeta entran con "todo seleccionado" (el primer carácter reemplaza el nombre).
- **Nueva carpeta** (Ctrl+Shift+N, botón Nuevo, menú): crea `Nueva carpeta`, `Nueva carpeta (2)`… y entra en modo renombrado.
- **Portapapeles de archivos** (`archivos::copiar_al_portapapeles` / `leer_portapapeles`): `CF_HDROP` (lista doble-NUL UTF-16) + formato `Preferred DropEffect` (1 copiar, 2 cortar) → interoperable con el Explorador real.
- **Operaciones con `IFileOperation`** en hilo de trabajo (`archivos::copiar_o_mover`, `eliminar_elementos`): `CoCreateInstance(&FileOperation)`; copiar/mover usan `FOF_ALLOWUNDO | FOF_NOCONFIRMMKDIR | FOF_RENAMEONCOLLISION` y `CopyItem`/`MoveItem` por elemento contra `SHCreateItemFromParsingName`; eliminar usa `FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI` (papelera de reciclaje, sin diálogo, como el Explorador) o `FOF_WANTNUKEWARNING` para permanente. Al terminar se recarga la pestaña; los errores se muestran en la barra de estado. Falta `SetOwnerWindow` y los avisos de progreso/conflicto del Shell.
- **Barra de dirección editable**: clic en ella o Ctrl+L; se pinta el texto con cursor; Enter navega si es carpeta, abre si es archivo, y si no existe sigue editando.
- **Búsqueda**: clic en la caja, se escribe y la lista se filtra por nombre (sin distinguir mayúsculas, solo la carpeta actual); Esc limpia; Enter deja el filtro aplicado; la barra de estado cuenta los elementos filtrados.
- **Barra de estado**: `N elementos`, `1 elemento`, `1 elemento seleccionado` o el aviso de error de la última operación (en ese caso sin el separador vertical).
- **Probado con `herramientas/probar_funciones.ps1`** (pasa `TODO OK` en debug y release): F2 renombra Beta→Gamma; Ctrl+Shift+N crea "Nueva carpeta"; Ctrl+C/Ctrl+V copia `archivo1.txt` a `Alfa`; Ctrl+X/Ctrl+V mueve `archivo2.txt` a `Gamma`; Supr manda `datos.bin` a la papelera; pestañas; Ctrl+L + pegar ruta + Enter navega a `C:\Windows`; orden por Tipo; menú contextual nativo (captura real + Esc); búsqueda "al" → 4 resultados. Capturas `capturas/f*.png`. El script solo toca `%TEMP%\explorador-pruebas`.

### Tercera pasada: ventana nativa, layout adaptable, 8 vistas, panel de detalles y "Este equipo"

- **Controles de ventana**: los botones minimizar/maximizar/cerrar los dibuja DWM; encima hay hitboxes nativos `WindowControlArea::{Drag, Min, Max, Close}` (arrastrar la barra mueve la ventana; doble clic maximiza/restaura). `src/main.rs` registra `cx.on_window_closed(|_, cx| cx.quit())` para que cerrar termine el proceso y fija `window_min_size(900×560)` (900×560 de cliente). `herramientas/probar_ventana.ps1` → `TODO OK`: maximizar, restaurar (vuelve a 1200×760), minimizar, cerrar (el proceso termina) y doble clic en la barra de título.
- **Layout adaptable**: `render` lee `window.viewport_size()` y usa `w = ancho + 2`, `h = alto + 1` (el marco visible mide 2 px más de ancho y 1 px más de alto que el cliente GPUI; con 1198×759 de cliente salen 1200×760). Todo lo anclado a la derecha se calcula con `w`/`h`: búsqueda `w-294`, dirección `w-504`, botón Detalles `w-91`, botones de estado `w-53`/`w-25`, lista `w-222 × h-161`, scrollbar `ancho_lista-12`, cuadrículas `metricas_grid`/`filas_lista`. Captura maximizada 1920×1080 en `capturas/v2_maximizada.png`; captura normal `v1_inicio.png`.
- **8 vistas** (`enum Vista`): `ExtraGrande` (256 px, celdas 272×308), `Grande` (96 px, 132×144), `Mediano` (48 px, 116×96), `Pequeno` (16 px, 100×62), `Lista` (filas de 22 px con icono de 16), `Detalles` (columnas), `Mosaicos` (icono 48 + nombre en dos líneas + tipo, celdas 216×62) y `Contenido` (icono 48 + nombre, fecha y tipo·tamaño, celdas 300×68). Se eligen desde el menú **Ver** (las 8 opciones con sus nombres en español) o con los botones de la barra de estado: el botón de lista (icono de líneas) → Detalles y el segundo (contorno + subrayado) → Iconos grandes; el fondo del botón activo se mueve según la vista actual. `cambiar_vista` reinicia desplazamiento/selección/renombrado y pide iconos.
- **Iconos grandes con caché**: `iconos_grandes: HashMap<(PathBuf, i32), Option<Arc<RenderImage>>>` con `iconos_grandes_pedidos` (misma idea perezosa que los de 16 px; solo lo visible). Carpetas normales usan el icono genérico del Shell a 48/96/256 (`iconos.carpeta_48`, `carpeta_96`, `carpeta_256`); archivos, accesos directos y unidades se piden con `IShellItemImageFactory` al tamaño de la vista. En todas las vistas hay selección, hover, doble clic/Enter, renombrar en línea, scrollbar proporcional, rueda y flechas (en cuadrícula: izquierda/derecha mueven una celda con tope en el borde de fila; arriba/abajo saltan una fila de celdas). En Mosaicos/Contenido la celda lleva icono de 48 a la izquierda y texto a la derecha.
- **Menús propios (Ordenar / Ver / Más)**: `MenuAbierto { x, y, indice, tipo: Contextual|Ordenar|Ver }`. El menú se dibuja como caja redondeada `#2B2B2B` con borde `#FFFFFF1A`, padding 4, filas de 30 px con hover y separadores de 9 px. Para cerrar al pulsar fuera se usan **cuatro franjas** (`franja_fondo`, arriba/abajo/izquierda/derecha del menú) en lugar de una capa encima: una capa encima tapaba los ítems y se quedaba con el clic (por eso antes "Ver → Iconos grandes" no cambiaba de vista). La caja del menú hace `stop_propagation` en mouse_down y cada ítem ejecuta `ejecutar_accion_menu`. Ordenar: Nombre / Fecha de modificación / Tipo / Tamaño; Ver: las 8 vistas; Más: Pegar / Nueva carpeta / Actualizar.
- **Panel de detalles**: el botón "Detalles" de la barra de comandos (extremo derecho) ya no es decorativo: `alternar_panel_detalles` abre/cierra un panel de 300 px a la derecha de la lista (`panel_detalles`), con icono de 48 px, nombre (seminegrita, hasta dos líneas), Tipo, Tamaño (si hay), Fecha de modificación y Ruta del elemento seleccionado; sin selección muestra "Selecciona un elemento para ver sus detalles.". La lista se estrecha con `ancho_lista()` y la cuadrícula recalcula columnas; el botón se marca con fondo cuando está activo. Captura `capturas/g18_panel_detalles.png`.
- **"Este equipo"**: ruta virtual `archivos::ESTE_EQUIPO = "::EsteEquipo"`; `listar_unidades()` enumera las unidades con letra (A:..Z:), tipo "Disco local" y tamaño "X libre de Y" (`GetDiskFreeSpaceExW`). En `cargar_pestana` no se reordena por nombre cuando `es_equipo` (se respeta C:, D:…). El panel lateral y las migas enlazan a "Este equipo"; el título de la pestaña muestra "Este equipo". Las operaciones de archivo están bloqueadas en esa ruta virtual (aviso). "Red" muestra en la barra de estado "La exploración de red todavía no está disponible." y "Compartir" "Compartir todavía no está disponible.".
- **Menú contextual nativo del Shell** (`archivos::menu_contextual_shell`): en clic derecho sobre una fila/celda o sobre el fondo de la lista se muestra el `IContextMenu` real de Windows:
  - Obtener el HWND: `HasWindowHandle::window_handle(window)` (rasgo de `raw-window-handle`; ojo: el método inherente `Window::window_handle()` de GPUI devuelve `AnyWindowHandle`, hay que llamar al del rasgo).
  - Elemento: `ILCreateFromPathW(ruta)` → `SHBindToParent::<IShellFolder>(pidl, &mut ultimo)` → `padre.GetUIObjectOf::<IContextMenu>(owner, &[ultimo], None)`.
  - Fondo: `SHBindToObject::<_, _, IShellFolder>(None, pidl, None)` → `carpeta.CreateViewObject::<IContextMenu>(owner)`.
  - `QueryContextMenu(hmenu, 0, 1, 0x7FFF, CMF_NORMAL | CMF_EXPLORE)`, posición del clic convertida de cliente a pantalla con `ClientToScreen` (GPUI da el punto del evento; se suma 1 px por el desfase del lienzo), `SetForegroundWindow(owner)`, `TrackPopupMenuEx(hmenu, TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_LEFTALIGN, x, y, owner, None)` y `PostMessageW(WM_NULL)` (patrón recomendado tras TrackPopupMenu).
  - Si el id devuelto > 0: `InvokeCommand` con `CMINVOKECOMMANDINFOEX` (`cbSize`, `fMask = CMIC_MASK_UNICODE`, `lpVerb`/`lpVerbW` con `id - 1` como valor de puntero, `nShow = SW_SHOWNORMAL`, `ptInvoke`), y luego `DestroyMenu` + `ILFree`.
  - Se ejecuta en el hilo de interfaz (COM STA ya inicializado por GPUI); `TrackPopupMenuEx` corre su propio bucle de mensajes modal mientras el menú está abierto. En `::EsteEquipo` (o si no hay HWND) se usa el menú propio de respaldo.
  - Probado con `herramientas/probar_menu_nativo.ps1` en `%TEMP%\explorador-menu` → `TODO OK`: capturas de pantalla reales `n1_menu_item.png` (menú de una carpeta con las opciones reales: Abrir, Anclar a Acceso rápido, Abrir con Visual Studio, …, Cortar, Copiar…), `n2_menu_fondo.png` (menú del fondo: Abrir con Visual Studio, Dar acceso a, Nuevo, …), `n3_menu_archivo.png`, cierre con Esc y ejecución real de "Abrir" (se abre una ventana nueva del gestor predeterminado del sistema en `CarpetaUno`, que el script detecta y cierra; en este equipo el gestor predeterminado es rustyfiles, por eso la ventana nueva se tituló "CarpetaUno - rustyfiles").
- **Probado con `herramientas/probar_vistas.ps1`** → `TODO OK`: capturas `g4_menu_ver.png` (menú Ver con las 8 opciones), `g5_iconos_por_menu.png` (Iconos grandes elegido del menú), `g1_iconos.png`, `g2_iconos_rueda.png`, `g3_detalles.png`, `g10_extra_grandes.png`, `g11_grandes.png`, `g12_medianos.png`, `g12b_medianos_flechas.png`, `g13_pequenos.png`, `g14_lista.png`, `g15_detalles_menu.png`, `g16_mosaicos.png`, `g17_contenido.png`, `g6_menu_ordenar.png`, `g15b_detalles.png`, `g18_panel_detalles.png`, `g7_este_equipo.png` (C: antes que D:), `g8_unidad.png` (C:\), `g9_red.png` (aviso). Para ejecutarse necesita `IsZoomed` declarado en la clase `PVi` (ya añadido).

### Cuarta pasada: menú Ver real, miniaturas, vista previa, extensiones/ocultos y arreglo del cierre del menú nativo

- **Arreglo del crash 0xc0000409 al abrir el menú contextual nativo**: el volcado (`%LOCALAPPDATA%\CrashDumps\explorador.exe.*.dmp`, analizado con `herramientas/analizar_dump.py` usando dbghelp + el PDB) mostraba un pánico de Rust lanzado durante el bucle modal de `TrackPopupMenuEx` y abortado al no poder desenrollar a través del WndProc. Causa: el menú se llamaba dentro de un listener de GPUI (con el `App` prestado); un `WM_PAINT` que llegaba mientras el menú estaba abierto reentraba en GPUI y provocaba el pánico. Solución (`archivos::menu_contextual_shell_sync` + `Explorador::lanzar_menu_nativo`): el clic derecho encola el menú en una tarea de primer plano (`cx.spawn` + `cx.background_spawn(async {}).await`) y lo llama cuando GPUI ya no tiene prestado el estado; el bucle modal repinta la ventana sin problema. Se probó antes un hilo STA dedicado (patrón rustyfiles/WinRust): evitaba el crash pero en este Windows el teclado (flechas, Enter, Esc) no llegaba al menú de otro hilo, así que se descartó.
- **Submenús dinámicos del menú nativo**: mientras el menú está abierto se subclasea la ventana principal con `SetWindowSubclass` (`menu_subclass_proc`, `SUBCLASE_MENU`) para reenviar `WM_INITMENUPOPUP`, `WM_DRAWITEM`, `WM_MEASUREITEM` y `WM_MENUCHAR` a `IContextMenu3::HandleMenuMsg2` / `IContextMenu2::HandleMenuMsg` (clonando la interfaz fuera del `RefCell` y llamando a `DefSubclassProc` si no lo atiende). Así aparecen los comandos modernos y los submenús reales ("Incluir en biblioteca >", "Enviar a >", "WinRAR >", "Eraser >", etc.). `TrackPopupMenuEx` usa `TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_LEFTALIGN`; `InvokeCommand` con `CMINVOKECOMMANDINFOEX` (`CMIC_MASK_UNICODE | CMIC_MASK_NOASYNC | CMIC_MASK_PTINVOKE`). Al cerrarse, si se ejecutó un comando se recarga la carpeta conservando selección y desplazamiento (`actualizar` guarda `pendiente_seleccion`/`pendiente_desplazamiento`).
- **Menú Ver como el del Explorador real (es-MX)**: filas de 32 px con icono vectorial de 16×16 (`icono_menu`), viñeta en la vista activa, separador y opciones: **Iconos muy grandes**, Iconos grandes, Iconos medianos, Iconos pequeños, Lista, Detalles, **Iconos** (la vista de mosaicos; antes "Mosaicos"), Contenido; separador; **Panel de detalles** (viñeta si está abierto), **Panel de vista previa** (viñeta si está abierto); separador; **Mostrar >** (submenú `TipoMenu::Mostrar`, ancho 248, abierto a la derecha de la fila con `AccionMenu::AbrirSubmenuMostrar { x, y }`) con **Extensiones de nombre de archivo** y **Elementos ocultos** (visto bueno `E73E` cuando están activos). El menú mide 228×… y se coloca en (524,131) bajo el botón Ver.
- **Extensiones de nombre de archivo ocultas por defecto**, como el Explorador configurado: `nombre_visible(entrada, mostrar_extensiones)` quita la última extensión en las vistas y paneles (las carpetas no); renombrar (F2), filtrar, seleccionar y las operaciones siguen usando el nombre real (`Entrada::nombre`). Al activar/desactivar extensiones u ocultos, `recargar_todas` recarga todas las pestañas conservando selección y desplazamiento.
- **Elementos ocultos**: `archivos::listar(ruta, mostrar_ocultos)`; con `false` se saltan ocultos y sistema; con `true` se muestran (incluido `desktop.ini` etc.).
- **Miniaturas reales en las vistas**: `iconos::miniatura_de_ruta(ruta, lado)` pide `IShellItemImageFactory::GetImage` con `SIIGBF_THUMBNAILONLY | SIIGBF_BIGGERSIZEOK` y, si el archivo no tiene proveedor de miniaturas, cae al icono del Shell al mismo tamaño (`icono_de_ruta`). `archivos::es_multimedia(ruta)` reconoce imágenes (`jpg, jpeg, jfif, png, gif, bmp, webp, tif, tiff, heic, heif, avif`) y vídeos (`mp4, m4v, mkv, avi, mov, wmv, webm, mpg, mpeg, flv, 3gp, ts, mts, m2ts`). En las vistas de iconos/Mosaicos/Contenido las miniaturas se piden en segundo plano para lo visible (misma caché `iconos_grandes` por `(ruta, tamaño)`); al pintarlas se usa `img(...).object_fit(ObjectFit::Contain)` para conservar la proporción (una foto 4:3 o vertical queda centrada en la caja del icono, como en el Explorador).
- **Panel de vista previa** (`panel_vista_previa`, menú Ver › Panel de vista previa): panel derecho de 300 px mutuamente excluyente con el de detalles (`ancho_panel`); muestra la miniatura de 256 px del elemento seleccionado (`vistas_previas`, en segundo plano; cae a icono grande si no hay miniatura) en una caja de 268×208, el nombre, `Tipo · Tamaño` y la fecha; sin selección, "Selecciona un archivo para obtener una vista previa.". El botón "Detalles" de la barra de comandos sigue abriendo/cerrando el panel de detalles (y ahora cierra el de vista previa si estaba abierto).
- **Probado**:
  - `herramientas/probar_menu_nativo.ps1` → `TODO OK` (capturas `n1..n4`): menú real con submenús dinámicos, Esc, flechas+Enter y "Abrir" ejecutado de verdad. `_estres_menu.ps1` (temporal): menú del fondo abierto mientras cargan iconos, hover por los ítems abriendo submenús ("Incluir en biblioteca >" con sus entradas e iconos), varios menús seguidos → sin caídas.
  - `herramientas/probar_ver_menu.ps1` (nuevo, carpeta `%TEMP%\explorador-vistas` con `foto1.png` 480×320, `foto2.jpg` 300×420, `nota.txt`, `secreto.txt` oculto y `Carpeta`) → `TODO OK`: `h0_detalles.png` (sin extensiones ni ocultos), `h1_menu_ver.png` (menú Ver con iconos y viñeta en Detalles), `h2_muy_grandes.png` (miniaturas 256 con proporción), `h3_grandes.png` (miniaturas 96), `h4_vista_previa.png` (panel de vista previa con la foto y sus datos), `h5_sin_panel.png`, `h6_submenu_mostrar.png`, `h7_extensiones.png` (`foto1.png`, `nota.txt`…), `h8_ocultos.png` (aparece `secreto.txt`), `h9_final.png`.
  - `probar_vistas.ps1` (coordenadas del menú Ver actualizadas: `y = 151 + 32·k`), `probar_funciones.ps1`, `probar_ventana.ps1` → `TODO OK`; captura por defecto contra `real.png` sigue en **3,2 %**.

### Quinta pasada: arranque en "Este equipo", vista "Iconos" por defecto, vista recordada por carpeta, selección múltiple y "Este equipo" real

- **Arranque**: `Explorador::nuevo` abre `archivos::ESTE_EQUIPO` (`::EsteEquipo`) si no hay `EXPLORADOR_RUTA`; la vista por defecto de toda carpeta sin preferencia es **Iconos** (`Vista::Mosaicos`, `Vista::por_defecto()`); las pestañas nuevas (`+`) usan la vista que corresponde a su carpeta. Para la captura de referencia y pruebas se añadió `EXPLORADOR_VISTA` (nombre de vista) que fuerza la vista inicial solo si está definido.
- **Vista recordada por carpeta** (`src/ajustes.rs`): archivo `%LOCALAPPDATA%\Explorador\estado.txt` (la variable `EXPLORADOR_CONFIG` cambia la carpeta, usada por las pruebas para no tocar la configuración real). Líneas `vista<TAB>clave<TAB>id` (0 ExtraGrande … 7 Contenido) y preferencias globales `extensiones=`, `ocultos=`, `detalles=`, `previa=`. `clave_carpeta(ruta)` normaliza la ruta (minúsculas, sin barra final; `::esteequipo` para Este equipo); `Explorador::vista_para(ruta)` devuelve la guardada o la de por defecto; `cambiar_vista` guarda la vista de la carpeta actual y `guardar_estado()` escribe de forma atómica (tmp + rename). `navegar`, `ir_atras`, `ir_adelante` y `subir` aplican `vista_para(destino)`, así al volver a una carpeta conserva su vista (también entre ejecuciones). Los toggles de paneles/extensiones/ocultos también guardan su preferencia.
- **"Este equipo" con el diseño del Explorador real** (`lista_este_equipo`, se usa en cualquier vista, como el Explorador real): encabezado de grupo con chevron `E70D` y "Dispositivos y unidades" (13 px seminegrita) y fichas de unidad de 262×62 con icono de 48 px (pedido en segundo plano para todas las unidades), nombre, barra de capacidad usada azul `#4CC2FF` sobre pista `#FFFFFF2E` y texto "X GB disponibles de Y GB" (`texto_capacidad`, campos `Entrada::libre`/`total`). Selección/hover/doble clic/clic derecho/rueda funcionan igual; la selección múltiple también se pinta en las fichas. Captura `capturas/k1_inicio_este_equipo.png`.
- **Selección múltiple** (`Pestana::seleccion: Vec<usize>`, `ancla`, `cursor`):
  - Clic normal: solo ese elemento (ancla = cursor = él); Ctrl+clic alterna; Mayús+clic selecciona el rango desde el ancla hasta el pulsado en el orden visible (con filtro); doble clic abre; clic derecho conserva la selección si el elemento ya estaba seleccionado (y el menú nativo se abre para ese elemento).
  - Teclado: flechas mueven el cursor (ancla = cursor); Mayús+flechas extienden/encogen desde el ancla usando `cursor` como extremo móvil (se aleja y, al invertir el sentido, se encoge y luego cruza el ancla); Ctrl+A selecciona todo lo visible; Esc limpia.
  - Operaciones con varios: `rutas_seleccionadas()` devuelve todas las seleccionadas → Ctrl+C/X, Supr/Mayús+Supr, botones Cortar/Copiar/Eliminar y menús propios operan sobre todas; F2 renombra el elemento activo (ancla); los paneles de detalles/vista previa muestran el elemento activo; la barra de estado muestra "N elementos seleccionados".
  - `pendiente_seleccion: Vec<String>` conserva toda la selección al recargar (F5, operaciones, menú del Shell, cambio de extensiones/ocultos); se limpia en navegación, atrás/adelante, subir y Ctrl+A ya no deja selección pendiente (se corrigió una selección fantasma al volver atrás).
- **Miniaturas también para PDF y Office**: `es_multimedia` incluye `pdf`, `docx`, `xlsx`, `pptx` (si el Shell tiene proveedor de miniaturas; si no, icono).
- **Probado**:
  - `herramientas/probar_estado.ps1` → `TODO OK`: `k1_inicio_este_equipo.png` (arranque por defecto), `k2_carpeta_default_iconos.png` (carpeta nueva en Iconos), `k3_cambiada_detalles.png`, `k4_reabierta_detalles.png` (recordada al reabrir), `k5_cambiada_grandes.png`, `k6_reabierta_grandes.png`, `k7_windows_default_iconos.png` (C:\Windows sin vista guardada → Iconos), `k8_vuelta_grandes.png` (Alt+Izquierda restaura Iconos grandes). Comprueba además `estado.txt` (`vista<TAB>clave<TAB>5` y luego `…<TAB>1`).
  - `herramientas/probar_seleccion.ps1` → `TODO OK` (3 pasadas seguidas): `s1_rango_shift.png`, `s2_ctrl_agrega.png` (4 seleccionados), `s3_pegado_en_alfa.png` (Ctrl+C/V copia los 4 a Alfa), `s4_ctrl_a_alfa.png`, `s5_vuelta_sin_seleccion.png`, `s6_ctrl_a_todo.png` (5 seleccionados), `s7_shift_flechas.png` (Mayús+Abajo ×2 → 3). El script usa códigos de escaneo reales al inyectar Ctrl/Mayús (con `scan=0` a veces no llegaba el modificador).
  - `probar_vistas.ps1`, `probar_funciones.ps1`, `probar_ver_menu.ps1`, `probar_menu_nativo.ps1`, `probar_ventana.ps1` → `TODO OK`. `capturar_app.ps1` ahora acepta `-Ruta` (por defecto `C:\Windows`) y `-Vista` (por defecto `detalles`) y usa configuración aislada; la comparación con `real.png` sigue en **3,2 %**.

### Sexta pasada: icono del Explorador

- **Icono de la app = icono del Explorador de Windows**: `build.rs` extrae el icono incrustado en `%WINDIR%\explorer.exe` con `PrivateExtractIconsW` a 16, 24, 32, 48, 64 y 256 px (con `GetIconInfo` + `GetDIBits` para los píxeles BGRA y la máscara AND derivada del alfa), escribe `explorador.ico` en `OUT_DIR` y lo compila con `rc.exe` (se busca la versión más nueva en `%ProgramFiles(x86)%\Windows Kits\10\bin\*\x64\rc.exe` o en el PATH) como recurso `1 ICON` en `icono.res`, que se pasa al enlazador con `cargo:rustc-link-arg`. GPUI (`gpui_platform_windows::platform::load_icon`) carga el recurso ID 1 de la imagen del ejecutable al registrar la clase de ventana (`hIcon`/`hIconSm`), así que el icono aparece en la barra de tareas, Alt+Tab y en el propio `.exe` sin tocar código de la app. No se guarda ni redistribuye ningún recurso de Microsoft: el icono se lee del Windows del usuario al compilar. Verificado con `ExtractAssociatedIcon` (muestra la carpeta amarilla con bandeja azul del Explorador) y consultando `GetClassLongPtr(hwnd, GCLP_HICON/GCLP_HICONSM)` en la ventana (ambos no nulos).

### Séptima pasada: «Iconos grandes» como vista por defecto, con el diseño del Explorador real

- **Vista por defecto = Iconos grandes** (`Vista::por_defecto()` → `Vista::Grande`): es la vista de cuadrícula de miniaturas de 96 px con el nombre debajo, como el Explorador real en carpetas con imágenes o vídeos (Vídeos, Imágenes…). Sustituye a Mosaicos («Iconos») como vista por defecto; Mosaicos/Contenido siguen disponibles en el menú Ver.
- **Cuadrícula de Iconos grandes como el Explorador** (`metricas_celda(vista, ancho_lista)`): columnas = `floor(ancho_lista / 113)` (15 columnas a 1920 px de ancho, 8 a 1200 px), ancho de celda = ancho disponible / columnas, alto de celda 164 px, margen y 6 px. Icono de 96 px con `object_fit(Contain)` (los vídeos 16:9 quedan centrados en la caja de 96×96) y el nombre debajo centrado (`nombre_celda_grande`: 12 px, alto 15, ancho de celda − 14, `whitespace_normal().text_center().line_clamp(4)` para hasta 4 líneas). `metricas_grid` y `max_scroll` usan las mismas métricas.
- **Rectángulo de foco**: en Iconos grandes, si no hay selección, se dibuja un contorno redondeado fino (1,5 px, `#FFFFFFD8`) alrededor de la primera celda, como en la captura del Explorador (allí el ítem enfocado no está seleccionado).
- **Miniaturas que faltaban al maximizar**: `pedir_iconos_visibles` solo se llamaba al listar, cambiar de vista, hacer scroll o seleccionar; al maximizar la ventana crecían las columnas/filas visibles y las celdas nuevas (los dos últimos vídeos grandes en la prueba con la carpeta Vídeos) nunca pedían su miniatura y quedaban con el icono genérico de 16 px escalado. Ahora `render` detecta el cambio de tamaño (`cambio_tamano`) y llama a `pedir_iconos_visibles(cx)`.
- **`miniatura_de_ruta` con reintentos**: prueba `SIIGBF_THUMBNAILONLY | SIIGBF_BIGGERSIZEOK` al tamaño pedido; si falla, `SIIGBF_THUMBNAILONLY` sin BIGGERSIZEOK; y luego a 256 px antes de caer al icono del Shell.
- **Título de pestaña como el Explorador** (`titulo_de_pestana`): nombre de la carpeta (`Videos`), salvo en la raíz de una unidad o en carpetas directamente bajo la raíz (`C:\Windows`), que muestran la ruta completa / etiqueta de la unidad.
- **Comprobado** con la carpeta Vídeos real maximizada (1920×1032) frente a la captura del Explorador real: 15 columnas en las mismas posiciones, 34 elementos con miniatura real (incluidos los dos vídeos grandes), nombres centrados en varias líneas, rectángulo de foco en el primer elemento, título «Videos» y barra de estado «34 elementos |». La captura de prueba se borró después por contener archivos personales del usuario.

### Octava pasada: pruebas en segundo plano oculto

- **Motivo**: las pruebas anteriores movían el ratón/teclado reales y ponían la ventana en primer plano (molestaban al usuario mientras usaba el escritorio). Ahora las pruebas se ejecutan sin mostrar nada.
- **`herramientas/oculto.ps1`** (se usa con dot-sourcing):
  - `Iniciar-Oculto` arranca el `.exe` con las variables de entorno indicadas (`Ruta`, `Vista`, `Config`), espera la ventana, le añade `WS_EX_TOOLWINDOW` (no sale en la barra de tareas ni en Alt+Tab), la coloca **fuera de pantalla** (a la derecha de todo el escritorio virtual) con el marco visible del tamaño pedido y adjunta la cola de entrada del hilo de la prueba a la del hilo de la app con `AttachThreadInput`.
  - `Clic-Oculto`, `Mover-Oculto`, `Rueda-Oculto`, `Tecla-Oculto`, `Escribir-Oculto` envían `WM_MOUSEMOVE`/`WM_LBUTTONDOWN/UP`/`WM_RBUTTONDOWN/UP`/`WM_MOUSEWHEEL`/`WM_KEYDOWN/UP` con `PostMessage` a la ventana. Los modificadores (Ctrl/Mayús/Alt) y el texto de `Escribir-Oculto` se simulan con `SetKeyboardState` + `VkKeyScanW`/`MapVirtualKeyW` (GPUI lee `GetKeyState`/`GetKeyboardState` y `ToUnicode`, que ven la tabla de teclado compartida). Las coordenadas de los scripts siguen siendo las de la captura (se convierten a cliente con `ScreenToClient`).
  - `Foto-Oculto` captura con `PrintWindow(PW_RENDERFULLCONTENT)` y recorta el marco visible; funciona con la ventana fuera de pantalla. `Detener-Oculto` suelta la cola de entrada, cierra con `WM_CLOSE` y mata el proceso si hace falta.
- **`herramientas/probar_oculto.ps1`**: suite consolidada oculta (debug y release → `TODO OK`): arranque en Este equipo con Iconos grandes (`o01`), vista por defecto y recordada por carpeta con reapertura y navegación (`o02..o08`), menú Ver/miniaturas/panel de vista previa/submenú Mostrar/extensiones/ocultos (`o10..o17`), selección múltiple con Mayús+clic, Ctrl+clic, Ctrl+C/V, Ctrl+A, Esc y Mayús+Abajo (`o20..o25`), y funciones: F2, Ctrl+Shift+N, copiar/mover, Supr, pestañas, Ctrl+L escribiendo `C:\Windows` y búsqueda (`o28..o32`).
- **Límites**: `probar_ventana.ps1` (botones no cliente dibujados por DWM: minimizar/maximizar/cerrar y doble clic en la barra de título) y `probar_menu_nativo.ps1` (menú emergente nativo del Shell, que exige primer plano) siguen siendo presenciales; el resto ya no toca el escritorio del usuario.

## 6. Diferencias conocidas

- **Fechas de la lista** ~4–5 px más anchas que en la referencia (p. ej. 93 vs 88 px en "20-02-2026 22:20"). Se probaron `tnum`, "Segoe UI Variable Small", "Segoe UI Variable Display" y "Segoe UI" clásica sin coincidencia exacta; se dejó "Segoe UI Variable Text" 12 px. Los nombres y el tipo "Carpeta de archivos" sí coinciden en ancho.
- Texto de GPUI ligeramente más grueso que el ClearType de la referencia en algunos rótulos.
- El icono de PC del breadcrumb (glifo E7F4) y la flecha de Compartir (trazos vectoriales) son aproximaciones; a 1× se ven bien pero no son idénticos píxel a píxel.
- Algunos AA de los iconos vectoriales (p. ej. asa de la papelera, punta de Compartir) difieren en 1 px.
- El layout ya se adapta al tamaño de ventana, pero la geometría interna de las vistas de iconos/Iconos/Contenido (tamaños de celda, iconos, tipografía) y del menú Ver propio es una aproximación a las capturas reales; los nombres de las opciones sí son los del Explorador es-MX. No se ha comparado píxel a píxel contra capturas reales de esas vistas (sí la vista Detalles a 1200×760).
- El panel de detalles y el panel de vista previa son versiones básicas propias (icono/miniatura, nombre, tipo, tamaño, fecha y ruta o `Tipo · Tamaño`); el Explorador real muestra más secciones, zoom y reproducción de vídeo.
- Las miniaturas se piden por extensión de imagen o vídeo (`es_multimedia`); documentos como PDF u Office muestran su icono. En Detalles y Lista se usa el icono de 16 px (como el Explorador en Detalles).
- El renombrado en línea (F2) selecciona el nombre completo incluido la extensión, mientras el Explorador selecciona solo la parte sin extensión.
- La vista "Este equipo" reproduce el encabezado "Dispositivos y unidades" y las fichas con barra de capacidad, pero es una recreación propia (medidas y tipografía aproximadas); las barras usan el espacio usado/total real de cada unidad.
- La vista recordada por carpeta guarda solo el tipo de vista (Iconos muy grandes… Contenido), no el orden ni la posición de desplazamiento de cada carpeta.
- En Iconos grandes el nombre se corta a 4 líneas con `line_clamp(4)` de GPUI (recorte sin puntos suspensivos en algunos casos; el Explorador muestra «…»). El título de pestaña muestra el nombre de la carpeta salvo en la raíz de unidad o hijos directos de la raíz.
- El menú contextual de "Este equipo" y el de "Más" siguen siendo menús propios, no el `IContextMenu` del Shell.
- El menú contextual nativo se muestra en el hilo de interfaz con `TrackPopupMenuEx` (modal) desde una tarea de primer plano, no desde el listener del clic; no hay hilo STA aparte ni tiempo límite para extensiones lentas (como sí hacen rustyfiles/WinRust). El menú moderno de Windows 11 con «Mostrar más opciones» no se reproduce: se abre directamente el menú clásico del Shell, con submenús dinámicos reales.
- En `C:\Windows` la app cuenta 125 elementos y la captura de referencia 129: el Explorador cuenta también ocultos/sistema aunque no los muestre.
- El título de la pestaña muestra la ruta completa si es corta (`C:\Windows`, como en la referencia) y solo el nombre de la carpeta si es larga; el Explorador real puede comportarse distinto con nombres especiales.
- La columna Tipo se recorta al ancho de la columna sin puntos suspensivos; Tamaño va alineado a la izquierda (sin valores en la captura de referencia para comparar).
- En la vista de prueba en Descargas aparecen los nombres reales de la carpeta del usuario (son datos suyos, no de ejemplo).

## 7. Medidas del Explorador real (siguen siendo la referencia; capturas real.png / real2.png)

Píxeles desde la esquina superior izquierda del marco visible. Valores con `~` leídos a ojo; el resto con `analizar.py`/`grupos.py`.

### Bandas verticales

| Zona | y | Alto | Color |
|---|---|---|---|
| Título y pestañas | 0–39 | 40 | Mica |
| Barra de navegación | 40–87 | 48 | Capa sobre Mica (`#3A3A3A` al 45 %) |
| Línea | 88 | 1 | `#3A3A3A` |
| Barra de comandos | 89–134 | 46 | `#191919` opaco |
| Línea | 135 | 1 | `#3A3A3A` |
| Contenido | 136–734 | 599 | Mica |
| Barra de estado | 735–759 | 25 | Mica |

### Color

El fondo es Mica y varía según el escritorio (`#231F1E` a `#2B1C1A`). **No fijar esos valores**: usar Mica y capas translúcidas.

| Elemento | Medido | Capa deducida |
|---|---|---|
| Pestaña activa y barra de navegación | `#2E2A2A` sobre `#241E1E` | `#3A3A3A` al 45 % (`0x73`) |
| Dirección y búsqueda | `#3A3737` sobre `#2E2A2A` | blanco al 5,9 % (`0x0F`) |
| Selección del panel lateral | `#362B29` sobre `#291C1A` | blanco al ~6,3 % (`0x10`) |
| Divisor panel/lista (x 221) | `#423F3E` | blanco al 14,1 % (`0x24`) |
| Barra de desplazamiento | `#645E5E` | blanco al 28,6 % (`0x49`) |
| Acento de iconos | `#4CC2FF` | |
| Indicador del panel lateral | `#66CEFF` | |
| Iconos deshabilitados | `#616060`, parte azul `#2B566C` | |
| Atrás/adelante deshabilitados | `#787474` | |
| Separadores de la barra de comandos | `#2C2C2C` | |
| Separadores del panel lateral | `#534F4E` | |
| Botón de vista activo (Detalles) | `#4E4948`; placa interior blanco 6,2 % (`0x10`); líneas `#C8C7C7` | |
| Texto secundario de la lista | `#DDDDDD` | |
| Marcador de búsqueda | `#D2D2D2` | |

### Pestañas y navegación

- Pestaña activa: x 9–248, y 9–39 (radio superior 8; curva inversa en la base: y 38 ensancha a 8–249, y 39 a 7–250). Icono 16 px en x 17, y 16. Título en x 43, tinta y 19–30, 12 px seminegrita. Cerrar X centro (228, 23.5). Nueva pestaña centro (271, 24).
- Minimizar, maximizar, cerrar (dibujados por Windows): centros x ~1085, ~1130, ~1176, y ~15.
- Atrás, adelante, subir, actualizar: tinta 12×12 en x 22/70/118/166, y 58 (paso 48).
- Dirección: x 202–897, y 48–79. Icono PC tinta 215–230 × 56–70. Migas: "Este equipo" x 276, "Windows (C:)" x 389, "Windows" x 511 (14 px). Chevrones en x 251–255, 366–370, 488–492, 586–590 (y 60–67). Búsqueda: x 906–1187; texto x 922–1040 (14 px); lupa x 1163–1174, y 58–69.

### Barra de comandos (centro y ~113)

- Nuevo: círculo 15×15 en (19,105); texto x 44–77; chevron x 85–90. Separadores x 108, 401, 599 (y 97–128).
- Cortar, copiar, pegar, renombrar, compartir, eliminar: cajas de ~14–16 px centradas en x 135, 183, 231, 279, 327, 375 (y 105–120).
- Ordenar: icono x 418–433, y 107–118; texto x 442–486; chevron x 493–498. Ver: icono x 528–543, y 108–117; texto x 552–569; chevron x 576–581. Más: puntos x 616–631, y 112–114. Detalles: icono x 1109–1124, y 107–118; texto x 1134–1175.

### Panel lateral

- Ancho 221; divisor x 221 desde y 136 hasta y 734. Paso entre filas 38.
- Fila seleccionada: x 3–218, y 524–557 (34 de alto, radio 4). Indicador: x 3–6, y 531–550.
- Nivel 1: flecha centro x ~20.5, icono centro x 49, texto x 71–72. Nivel 2: +8 px (icono centro x 57, texto x 79–80).
- Separadores: x 13–208, y 198 y 464. Chinchetas: centro x ~210.5 (caja 205–216), en los centros de fila 237/275/313/351/389/427.
- Centros de fila: OneDrive ~160; Descargas 236, Escritorio 274, Documentos 312, Imágenes 350, Music 388, Videos 426; Este equipo ~502.5; C: ~538; D: ~578.5; Red ~616. Textos 13 px; tinta superior medida por fila está en `vista.rs`.

### Lista en vista Detalles

- Encabezado: tinta y 144–152; texto en x 254, 502, 645, 765; flecha de orden x 367–373, y 136–139.
- Filas de 28 px; tinta del icono de la fila 1 en y 172–184, x 241–256; nombre x 261; fecha x 501; tipo x 645; tinta de fecha/tipo y 203–211 en la fila 2 (la fila 2 empieza en y 193).
- Rectángulo de foco (fila 1): x 237–834, y 167–190, borde blanco 2 px, radio 4.
- Barra de desplazamiento: x 1188–1192, y 153–241 (radio 2.5).

### Barra de estado

- Texto "129 elementos" x 16–90, tinta y 742–750; barra vertical x 101, y 741–752.
- Botón Detalles x 1147–1170, y 735–758; líneas x 1152–1167 en y 743/746/749/752. Botón icono grande: contorno x 1177–1188, y 741–750; subrayado x 1176–1189 en y 752.

### Sin medir

Estados hover y pulsado, selección de filas, ventana inactiva o maximizada, tema claro, otras escalas, menús, "Este equipo", vistas de iconos y panel de detalles.

## 8. Ideas y bibliotecas de los tres proyectos de referencia (revisado en el código)

Se clonaron superficialmente en `C:\Users\SP4MM3R\AppData\Local\Temp\opencode\refs\{rustyfiles,winrust,cajonera}` (sparse checkout) y se leyó su código. **Lo aplicado ya está en `src/archivos.rs`, `src/vista.rs` e `src/iconos.rs`.**

### rustyfiles (`crates/rf-win/src/`, GPUI + capa Windows) — lo más aprovechable

- **`listing.rs` — listado rápido**: `FindFirstFileExW(FindExInfoBasic, FIND_FIRST_EX_LARGE_FETCH)`; si falla con códigos 18/87/50/1 (volúmenes que no admiten la forma rápida) reintenta con `FindExInfoStandard` y sin flag; todo sale de `WIN32_FIND_DATAW` (nombre, tamaño, `ftLastWriteTime`, atributos); ignora `.`/`..`; devuelve lotes y consulta una función de cancelación entre lotes; clasifica errores (acceso denegado, sin medio, ruta de red…); `RtlSetThreadPlaceholderCompatibilityMode` para ver marcadores de OneDrive. *Aplicado*: listado con fallback, filtro de ocultos/sistema, mensajes de error; falta el troceado en lotes y la cancelación activa (hoy se descarta el resultado por generación).
- **`datefmt.rs` — fechas como el usuario**: lee el patrón con `GetLocaleInfoEx(LOCALE_SSHORTDATE)` y formatea con `GetDateFormatEx` usando ese patrón (si no, `DATE_SHORTDATE`) + `GetTimeFormatEx(TIME_NOSECONDS)`. *Aplicado* en `fecha_local`.
- **`fileinfo.rs` — nombre de tipo**: `AssocQueryStringW(ASSOCF_INIT_IGNOREUNKNOWN, ASSOCSTR_FRIENDLYDOCNAME, ".ext", …)` da el nombre que muestra Explorer (localizado); `SHGetFileInfoW(SHGFI_TYPENAME | SHGFI_USEFILEATTRIBUTES)` como respaldo. *Aplicado* en `tipo_archivo`/`tipo_carpeta` con caché por extensión.
- **`known.rs` — carpetas conocidas**: `SHGetKnownFolderPath(&FOLDERID_*, KF_FLAG_DEFAULT, None)` + `CoTaskMemFree`; explica cómo "Este equipo" nombra las carpetas con `::{20D04FE0-…}\::{GUID}` (útil si se quieren iconos nativos de esas entradas). *Aplicado* para Descargas/Escritorio/Documentos/Imágenes/Música/Vídeos/OneDrive.
- **`thumbs.rs` — iconos y miniaturas**: `SHCreateItemFromParsingName` → `IShellItemImageFactory::GetImage(SIZE, SIIGBF_ICONONLY|SIIGBF_BIGGERSIZEOK)` (ya usado en nuestro `iconos.rs` desde antes); su `ThumbPool` pide imágenes en hilos de trabajo con clave y caché, y solo para lo visible. *Aplicado en versión simple*: icono por extensión en el listado + petición perezosa del icono propio de las filas visibles con `iconos_cache`.
- **`sta.rs` — hilo STA dedicado**: un hilo de larga vida con `OleInitialize`, ventana oculta propia y bomba de mensajes donde se ejecutan trabajos (menús contextuales, hojas de propiedades, arrastrar). Los menús con extensión lenta se aíslan incluso en otro STA si el actual tarda > 3 s. *Aplicado en parte*: el menú contextual nativo (`ctxmenu.rs` como guía de `GetUIObjectOf`/`CreateViewObject` + `QueryContextMenu`/`TrackPopupMenuEx`/`InvokeCommand`) se ejecuta hoy en el hilo de interfaz; pasar a un STA dedicado queda como mejora.
- Otras piezas de `rf-win`: `fastcopy.rs`, `fastdelete.rs`, `fastrecycle.rs`, `fileops.rs` (operaciones masivas), `recycle.rs`, `ctxmenu.rs` (IContextMenu2/3 y forwarding de mensajes en el hilo STA), `dnd.rs`, `watch.rs`/`tree_watch.rs` (notify), `shellfolder.rs` (bind de ítems virtuales/MTP), `drives.rs`/`volume.rs`, `path`, `wide` y `localized` (nombres localizados de carpetas del sistema). Dependencias interesantes de su `Cargo.toml`: `notify`, `crossbeam-channel`, `parking_lot`, `rayon`, `chrono`, `windows-registry`, `resvg`, `kamadak-exif`, `fast_image_resize`.

### WinRust (`plugins/rust-explorer/src/`, Win32 nativo)

- **`sh/fileop.rs` — operaciones con el Shell**: `SHCreateItemFromParsingName` → `IShellItem`; `CoCreateInstance(&FileOperation)` → `IFileOperation::SetOwnerWindow(hwnd)` + `SetOperationFlags(FOF_ALLOWUNDO | FOF_NOCONFIRMMKDIR…)` + `CopyItems`/`MoveItems`/`DeleteItems` + `PerformOperations` + `GetAnyOperationsAborted`; pegar desde el portapapeles con `OleGetClipboard` → `IDataObject`; reenvío de nombres duplicados en `rename_sink.rs`. Es la guía directa para nuestra fase 3.
- **`listing/rows.rs` — formato**: `size_text` (`< 1 MB`: `KB` redondeado hacia arriba; `< 1 GB`: `X.Y MB`; si no `X.XX GB`), `date_text` con `FileTimeToSystemTime` + `SystemTimeToTzSpecificLocalTime`, `type_text` y `type_key` (ordenar por nombre de tipo localizado y extensión).
- **`listing/`**: `load.rs`/`reader.rs` cargan filas en hilo aparte y responden por canal; `group.rs` agrupa por fecha/tipo/tamaño como el Explorador; `select.rs` maneja selección y columnas; `ui/columns.rs` define columnas y anchos; `sh/menu.rs` usa tiempo límite al pedir el menú contextual; `shellwin.rs` implementa "Mostrar en carpeta".

### cajonera (`crates/cajonera-core/`, núcleo sin interfaz)

- **`core/listing.rs` + `fs/cancel.rs`**: un *slot* por panel con `TaskGuard`/generación: cada listado nuevo cancela el anterior y los trabajos viejos mueren entre entradas; el orden se hace en un trabajador sobre la lista ya reunida. *Aplicado* el concepto de generación en `Explorador::cargar` (sin token de cancelación compartido aún; se puede añadir `Arc<AtomicBool>` por generación si se listan redes).
- **`fs/sort.rs` — orden natural puro**: `name_cmp` con runs de dígitos numéricos (`file2` < `file10`), sin distinguir mayúsculas ASCII, con desempate sensible; comparador de una pasada con la clave pedida y nombre como desempate; metadatos pendientes al final. Nosotros usamos `StrCmpLogicalW` (el orden exacto de Windows) pero la idea de "carpetas primero, nombre natural como desempate" es la misma.
- **`fs/entry.rs`/`model.rs`/`events.rs`**: modelo de entrada y eventos separados de la UI (contrato comando/evento). **`fsops/trash.rs`**: usa el crate `trash` para la papelera (alternativa rápida si no se quiere `IFileOperation`); `fsops/` completo para copiar/mover/renombrar/conflictos; `thumb/` cola y caché de miniaturas; `nav/history.rs` historial de navegación; `watch` con `notify` + debounce; `filesize`, `bstr`, `same-file`, `rayon`, `infer`/`mime_guess` como dependencias útiles.

> Licencias: rustyfiles MIT, WinRust MIT/Apache-2.0, cajonera MIT. El código de este proyecto se escribe desde cero; de ellos se toman ideas, nombres de API y como mucho fragmentos mínimos de uso de Win32, no bloques enteros.

## 9. Diseño y siguientes pasos

- **Capas:** interfaz GPUI separada de la lógica y de la capa de Windows. Ninguna llamada a disco o al Shell en el hilo de interfaz (ya se cumple: listado e iconos propios van en segundo plano).
- **Lista:** hoy se dibujan 22 filas visibles con `desplazamiento`; para listas enormes conviene `uniform_list`.
- **Listado:** ya con `FindFirstFileExW` + fallback; falta cancelación activa por generación (estilo cajonera) y lotes para mostrar lo primero cuanto antes.
- **Iconos de archivos:** `IShellItemImageFactory` ya usado; miniaturas más adelante (thumbnail de `IShellItemImageFactory`, `SIIGBF_THUMBNAILONLY`, con cola/caché como `ThumbPool`).
- **Iconos de la barra:** Segoe Fluent Icons; los de dos tonos, vectoriales en `vectores.rs`.
- **Operaciones:** `IFileOperation` con `FOF_ALLOWUNDO` en un hilo STA propio (patrón `sta.rs` de rustyfiles; llamadas como `sh/fileop.rs` de WinRust); probar solo en carpeta de prueba.
- **Fondo:** Mica con `WindowBackgroundAppearance::MicaBackdrop` ya funcionando.
- **Ejemplos útiles** en `gpui-0.3.0/examples`: `uniform_list.rs`, `data_table.rs`, `input.rs`, `drag_drop.rs`, `painting.rs` (para `canvas`/`PathBuilder`).

Orden sugerido para continuar:

1. Pestañas reales (varias rutas/estado por pestaña, cerrar/nueva), orden por columnas (Nombre/Fecha/Tipo/Tamaño con flecha), abrir archivos con el programa predeterminado y barra de estado con seleccionados; cancelación de listados con `AtomicBool`.
2. Copiar, mover, renombrar, nueva carpeta y papelera con `IFileOperation` en hilo STA (y `IFileOperationProgressSink` si se quiere progreso). Probar solo en una carpeta de prueba.
3. Miniaturas, búsqueda, atajos (F2, F5, Supr, Ctrl+C/X/V, Enter, Alt+←/→), vista previa; menú contextual nativo y arrastrar y soltar; OneDrive, red y MTP.
4. Medir y agregar ventana inactiva, maximizada, tema claro y otras escalas (el lienzo fijo de 1200×760 habrá que hacerlo flexible o anclar).

**Fase 1 lista cuando:** compila en release, navega carpetas reales sin bloquear la ventana, las operaciones funcionan en la carpeta de prueba y la comparación con la captura no muestra desplazamientos de posición, salvo el suavizado del texto.

## 10. Método de trabajo que funcionó

- Medir con `analizar.py` / `grupos.py` sobre `real.png`, colocar en `vista.rs` con coordenadas de la captura, capturar con `capturar_app.ps1`, comparar cajas con `grupos.py` sobre `mia.png` y ajustar de 1 en 1 px; `diferencias.py` para ver el panorama.
- La pestaña, la barra de navegación, la barra de comandos y la barra de estado quedaron casi exactas así; los iconos del Shell de 16 px de la lista y la pestaña son idénticos al píxel con `IShellItemImageFactory` a 16.
- Para los iconos del panel, el hallazgo clave fue que el Explorador real pinta el arte de 16 px a 17×17 (comparado con `volcar_iconos.py` a 16/20/24/32).

## 11. Referencias

Solo se leyeron partes del código y la documentación; no se compiló ni ejecutó ninguno (ver sección 8 para lo aprendido en cada uno).

| | [rustyfiles](https://github.com/gelenmedya/rustyfiles) | [WinRust](https://github.com/HuhDept/WinRust) | [cajonera v0.3.0](https://github.com/javicordero/cajonera/releases/tag/v0.3.0) |
|---|---|---|---|
| Interfaz | GPUI 0.3.0 (fork propio, `rf-gpui`) | Win32, lista nativa | Rune |
| Licencia | MIT | MIT o Apache-2.0 | MIT |
| Lo más útil | `crates/rf-win/src`: `listing`, `fastcopy`, `fileops`, `ctxmenu`, `sta`, `thumbs`, `dnd` | `plugins/rust-explorer/src`: `sh/menu.rs` (tiempo límite), `shellwin.rs` ("Mostrar en carpeta") | Núcleo sin interfaz y listado progresivo |

- rustyfiles es la referencia más cercana por usar GPUI en Windows.
- "rusty" se interpretó como rustyfiles; el usuario no lo ha corregido.
- rustyfiles y WinRust ejecutan el menú contextual en un hilo aparte, no en otro proceso.
- WinRust incluye `ANTHROPIC-AI-TRAINING-REFUSAL.md`, que rechaza que Anthropic use su código para entrenar o evaluar modelos. Al usuario se le dijo que el código se escribiría desde cero y que WinRust quedaría solo como referencia.
