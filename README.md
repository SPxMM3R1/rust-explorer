# Rust Explorer

Clon del **Explorador de Windows 11** escrito desde cero en **Rust + GPUI** (el framework de interfaz declarativa de Zed) para Windows 11. Reproduce la interfaz oscura del Explorador (fondo Mica, pestañas, barra de direcciones con migas, panel lateral, barra de comandos y barra de estado) y es funcional: lista carpetas reales en segundo plano, navega, ordena, muestra miniaturas reales del Shell y usa el menú contextual nativo de Windows.

![Captura de Rust Explorer en C:\Windows](docs/captura.png)

## Características

- **Interfaz fiel al Explorador de Windows 11** a 1200×760 (se compara con `capturas/real.png` en desarrollo; ~3,2 % de píxeles distintos, casi todo por el suavizado del texto). Ventana redimensionable, layout adaptable y maximizable, con controles de ventana nativos y fondo Mica.
- **Mismo icono que el Explorador de Windows**: `build.rs` extrae el icono de `explorer.exe` con `PrivateExtractIconsW` (16, 24, 32, 48, 64 y 256 px) en tiempo de compilación y lo incrusta como recurso del ejecutable (ID 1, el que GPUI carga para la ventana y la barra de tareas), sin guardar ni redistribuir recursos de Microsoft.
- **Pestañas múltiples**, panel lateral (OneDrive, Descargas, Escritorio, Documentos, Imágenes, Música, Vídeos, Este equipo, unidades y Red), migas clicables, atrás/adelante/subir/actualizar y barra de dirección editable (`Ctrl+L`).
- **8 vistas** (menú **Ver**): Iconos muy grandes, Iconos grandes, Iconos medianos, Iconos pequeños, Lista, Detalles, Iconos y Contenido. En las vistas de iconos, las imágenes, vídeos, PDF y documentos de Office muestran **miniaturas reales** del Shell (respetando la proporción). **Iconos grandes** es la vista por defecto y usa la cuadrícula del Explorador real: celdas de ~113 px (15 columnas a 1920 px de ancho), miniaturas de 96 px y el nombre centrado debajo en hasta 4 líneas.
- **Panel de detalles** y **Panel de vista previa** (miniatura grande e información del elemento seleccionado); **Mostrar › Extensiones de nombre de archivo / Elementos ocultos**.
- **Vista recordada por carpeta**: al cambiar la vista de una carpeta se guarda en disco y se restaura al volver a ella o al reabrir la aplicación. Arranca en **Este equipo** con la vista **Iconos grandes** por defecto.
- **Este equipo** con el encabezado *Dispositivos y unidades* y fichas de unidad con barra de capacidad usada y espacio disponible.
- **Selección múltiple**: `Ctrl+clic`, `Mayús+clic`, `Ctrl+A`, `Mayús+flechas`, `Esc`.
- **Operaciones de archivos**: copiar, cortar, pegar, renombrar en línea (`F2`), nueva carpeta (`Ctrl+Shift+N`), eliminar a la papelera (`Supr`) o definitivamente (`Mayús+Supr`) mediante `IFileOperation`; portapapeles `CF_HDROP` compatible con el Explorador real; abrir con el programa predeterminado.
- **Menú contextual nativo del Shell** (`IContextMenu`/`IContextMenu2/3`) en el clic derecho, con sus submenús dinámicos reales (Abrir, Abrir con, Enviar a, Incluir en biblioteca, Cortar, Copiar, Propiedades…).
- **Orden por columnas** (Nombre, Fecha de modificación, Tipo, Tamaño) con orden natural de Windows y búsqueda en la carpeta actual.

### Este equipo

![Vista Este equipo](docs/este_equipo.png)

## Requisitos

- Windows 11 (x64).
- Rust `stable-x86_64-pc-windows-msvc` (fijado en `rust-toolchain.toml`).
- Visual Studio Build Tools (MSVC) y Windows SDK: hacen falta para enlazar y para `fxc.exe`, que compila los shaders de GPUI. Si no está `fxc.exe`, `herramientas/compilar_shaders.py` puede compilarlos con `d3dcompiler_47.dll`.

## Compilar y ejecutar

```powershell
cargo run --release
# o
cargo build --release
.\target\release\explorador.exe
```

Variables de entorno útiles (para pruebas y capturas):

| Variable | Efecto |
|---|---|
| `EXPLORADOR_RUTA` | Carpeta inicial (por defecto abre `Este equipo`). |
| `EXPLORADOR_VISTA` | Fuerza la vista inicial: `muy_grandes`, `grandes`, `medianos`, `pequenos`, `lista`, `detalles`, `iconos`, `contenido`. |
| `EXPLORADOR_CONFIG` | Carpeta alternativa para `estado.txt` (vistas recordadas y preferencias). |

El estado se guarda en `%LOCALAPPDATA%\Explorador\estado.txt`.

## Pruebas

Las pruebas de `herramientas/` solo tocan carpetas de prueba en `%TEMP%`, usan una configuración aislada (`EXPLORADOR_CONFIG`) y guardan capturas en `capturas/` (ignorada por git).

**En segundo plano oculto** (`probar_oculto.ps1` + `oculto.ps1`): la ventana se abre fuera de pantalla y sin entrada en la barra de tareas, y los clics, la rueda y las teclas se envían con `PostMessage` (los modificadores se simulan en la cola de entrada compartida), así que no mueven el ratón ni el teclado reales:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File herramientas\probar_oculto.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File herramientas\probar_oculto.ps1 -Exe "$PWD\target\release\explorador.exe"
```

Cubre: arranque en Este equipo con Iconos grandes, vista por defecto/recordada por carpeta, menú Ver y Mostrar, miniaturas, vista previa, selección múltiple y funciones (F2, nueva carpeta, copiar/mover, Supr, pestañas, barra de dirección y búsqueda).

Pruebas que sí usan la ventana real (ratón/teclado inyectados en el escritorio):

- `probar_estado.ps1` — arranque en Este equipo/Iconos, vista por defecto y vista recordada por carpeta.
- `probar_seleccion.ps1` — selección múltiple y copiar/pegar de varios elementos.
- `probar_ver_menu.ps1` — menú Ver, miniaturas, panel de vista previa y submenú Mostrar.
- `probar_vistas.ps1` — las 8 vistas, botones de vista, ordenar y avisos.
- `probar_funciones.ps1` — renombrar, nueva carpeta, copiar/cortar/pegar, papelera, pestañas, barra de dirección, búsqueda.
- `probar_menu_nativo.ps1` — menú contextual nativo del Shell (submenús y ejecución de «Abrir»).
- `probar_ventana.ps1` — maximizar, restaurar, minimizar, cerrar y doble clic en la barra de título.
- `capturar_app.ps1`, `diferencias.py`, `analizar.py`, `grupos.py`, `analizar_dump.py` — captura, comparación con la referencia y análisis de volcados.

## Estructura

| Archivo | Contenido |
|---|---|
| `build.rs` | Genera el `.ico` del Explorador (desde `explorer.exe`) y lo compila como recurso con `rc.exe` (Windows SDK) al compilar. |
| `src/main.rs` | Arranque, ventana 1200×760 con Mica, cierre que termina el proceso. |
| `src/vista.rs` | Toda la interfaz y el estado interactivo (`Explorador`): pestañas, vistas, menús, paneles, selección, teclado. |
| `src/archivos.rs` | Listado con `FindFirstFileExW`, fechas regionales, tipos, tamaños, unidades, portapapeles, `IFileOperation` y menú contextual nativo. |
| `src/iconos.rs` | Iconos y miniaturas del Shell con `IShellItemImageFactory`. |
| `src/ajustes.rs` | Persistencia de vistas por carpeta y preferencias. |
| `src/tema.rs`, `src/vectores.rs` | Paleta/medidas y los iconos vectoriales de la barra de comandos. |
| `TRASPASO.md` | Notas de desarrollo: medidas de la interfaz de referencia, decisiones, pruebas y pendientes. |

## Créditos y licencias

Código escrito desde cero. Se tomaron ideas y usos de API de tres proyectos de código abierto (sin copiar bloques de código ni recursos de Microsoft; los iconos y miniaturas se piden al Shell de Windows en tiempo de ejecución):

- [rustyfiles](https://github.com/gelenmedya/rustyfiles) (MIT): listado con `FindFirstFileExW`, fechas regionales, hilo STA del Shell, iconos perezosos.
- [WinRust](https://github.com/HuhDept/WinRust) (MIT/Apache-2.0): formato de tamaños, `IFileOperation`, menú del Shell en hilo aparte.
- [cajonera](https://github.com/javicordero/cajonera) (MIT): orden natural y listados por generaciones.

El proyecto usa [GPUI](https://github.com/zed-industries/zed) (Apache-2.0).
