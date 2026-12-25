param(
  [string]$Exe = "$PSScriptRoot\..\target\debug\explorador.exe",
  [string]$Salida = "$PSScriptRoot\..\capturas"
)
# Suite de pruebas EN SEGUNDO PLANO OCULTO: la ventana se abre fuera de pantalla (sin barra de
# tareas ni primer plano) y los clics/teclas/rueda se envían con PostMessage (ver oculto.ps1).
# No mueve el ratón ni pulsa el teclado real del usuario.
# Cubre: arranque en Este equipo + Iconos grandes, vista por defecto/recordada por carpeta,
# menú Ver (vistas, paneles, Mostrar), miniaturas, selección múltiple y funciones básicas.
. "$PSScriptRoot\oculto.ps1"

$hayError = $false
function Comprobar([string]$desc, [bool]$ok) {
  if (-not $ok) { $script:hayError = $true }
  Write-Output ("{0} {1}" -f $(if ($ok) { 'OK  ' } else { 'FALLO' }), $desc)
}
function Ver-Elegir([int]$k, [int]$espera = 900) {
  Clic-Oculto 556 113; Esperar 550
  Clic-Oculto 600 (151 + 32 * $k); Esperar $espera
}
function Limpiar-Cfg([string]$cfg) {
  if (Test-Path $cfg) { Remove-Item -Recurse -Force $cfg -ErrorAction SilentlyContinue }
}

# Carpetas de prueba en %TEMP%
$vistas = Join-Path $env:TEMP "explorador-vistas"
if (Test-Path $vistas) { Remove-Item -Recurse -Force $vistas }
New-Item -ItemType Directory -Force $vistas | Out-Null
New-Item -ItemType Directory "$vistas\Carpeta" | Out-Null
Set-Content "$vistas\nota.txt" "hola"
Set-Content "$vistas\secreto.txt" "oculto"
[System.IO.File]::SetAttributes("$vistas\secreto.txt", [System.IO.FileAttributes]::Hidden)
$bmp = New-Object Drawing.Bitmap 480, 320
$g = [Drawing.Graphics]::FromImage($bmp)
$g.Clear([Drawing.Color]::FromArgb(200, 60, 40))
$g.FillEllipse([Drawing.Brushes]::White, 130, 70, 220, 180)
$g.Dispose(); $bmp.Save("$vistas\foto1.png", [Drawing.Imaging.ImageFormat]::Png); $bmp.Dispose()
$bmp = New-Object Drawing.Bitmap 300, 420
$g = [Drawing.Graphics]::FromImage($bmp)
$g.Clear([Drawing.Color]::FromArgb(30, 150, 90))
$g.FillEllipse([Drawing.Brushes]::Gold, 60, 120, 180, 180)
$g.Dispose(); $bmp.Save("$vistas\foto2.jpg", [Drawing.Imaging.ImageFormat]::Jpeg); $bmp.Dispose()

# ---------------------------------------------------------------------------
# 1) Arranque por defecto: "Este equipo" con la vista "Iconos grandes"
# ---------------------------------------------------------------------------
$cfg = Join-Path $env:TEMP "explorador-cfg-oculta"
Limpiar-Cfg $cfg
Iniciar-Oculto -Exe $Exe -Config $cfg -Espera 2000
Foto-Oculto 'o01_inicio_este_equipo.png'
Comprobar 'arranca sin errores y la ventana responde' ($script:OH -ne [IntPtr]::Zero)
Detener-Oculto

# ---------------------------------------------------------------------------
# 2) Vista recordada por carpeta (Iconos grandes por defecto; cambiar a Detalles y reabrir)
# ---------------------------------------------------------------------------
$prueba = Join-Path $env:TEMP "explorador-oculta-estado"
if (Test-Path $prueba) { Remove-Item -Recurse -Force $prueba }
New-Item -ItemType Directory -Force $prueba | Out-Null
New-Item -ItemType Directory "$prueba\Carpeta" | Out-Null
Set-Content "$prueba\uno.txt" "uno"
Set-Content "$prueba\dos.txt" "dos"
$estado = Join-Path $cfg "estado.txt"
$clave = ($prueba.ToLower() -replace '/', '\').TrimEnd('\')

Iniciar-Oculto -Exe $Exe -Ruta $prueba -Config $cfg -Espera 1300
Foto-Oculto 'o02_carpeta_iconos_grandes.png'
Ver-Elegir 5 1000            # Ver › Detalles
Foto-Oculto 'o03_detalles.png'
Detener-Oculto
$texto = if (Test-Path $estado) { Get-Content $estado -Raw -Encoding UTF8 } else { '' }
Comprobar 'guarda la vista de la carpeta (Detalles=5)' ($texto -match ("vista\t" + [regex]::Escape($clave) + "\t5"))

Iniciar-Oculto -Exe $Exe -Ruta $prueba -Config $cfg -Espera 1100
Foto-Oculto 'o04_reabierta_detalles.png'
Ver-Elegir 1 1000            # Ver › Iconos grandes
Foto-Oculto 'o05_iconos_grandes.png'
Detener-Oculto
$texto = if (Test-Path $estado) { Get-Content $estado -Raw -Encoding UTF8 } else { '' }
Comprobar 'actualiza la vista recordada a Iconos grandes (1)' ($texto -match ("vista\t" + [regex]::Escape($clave) + "\t1"))

Iniciar-Oculto -Exe $Exe -Ruta $prueba -Config $cfg -Espera 1100
Foto-Oculto 'o06_reabierta_grandes.png'
# Ir a C:\Windows escribiendo la ruta con Ctrl+L y volver con Alt+Izquierda
Tecla-Oculto 'l' -Ctrl; Esperar 350
Escribir-Oculto 'C:\Windows'; Esperar 300
Tecla-Oculto 'enter'; Esperar 1400
Foto-Oculto 'o07_windows.png'
Tecla-Oculto 'left' -Alt; Esperar 1300
Foto-Oculto 'o08_vuelta.png'
Comprobar 'la app sigue viva tras navegar' (-not $script:OP.HasExited)
Detener-Oculto

# ---------------------------------------------------------------------------
# 3) Menú Ver, miniaturas y panel de vista previa (carpeta con fotos)
# ---------------------------------------------------------------------------
$cfg2 = Join-Path $env:TEMP "explorador-cfg-oculta2"
Limpiar-Cfg $cfg2
Iniciar-Oculto -Exe $Exe -Ruta $vistas -Config $cfg2 -Espera 1500
Clic-Oculto 556 113; Esperar 550
Foto-Oculto 'o10_menu_ver.png'
Clic-Oculto 600 151; Esperar 2200                  # Iconos muy grandes
Foto-Oculto 'o11_muy_grandes.png'
Ver-Elegir 1 1500                                   # Iconos grandes
Foto-Oculto 'o12_grandes.png'
Clic-Oculto 556 113; Esperar 500
Clic-Oculto 600 448; Esperar 700                    # Panel de vista previa
Clic-Oculto 432 216; Esperar 1500                   # seleccionar foto1
Foto-Oculto 'o13_vista_previa.png'
Clic-Oculto 556 113; Esperar 500
Clic-Oculto 600 448; Esperar 700                    # cerrar panel de vista previa
Clic-Oculto 556 113; Esperar 500
Clic-Oculto 600 489; Esperar 600                    # submenú Mostrar
Foto-Oculto 'o14_submenu_mostrar.png'
Clic-Oculto 846 489; Esperar 1000                   # extensiones de nombre de archivo
Foto-Oculto 'o15_extensiones.png'
Ver-Elegir 5 900                                    # Detalles con extensiones
Foto-Oculto 'o16_detalles_extensiones.png'
Clic-Oculto 556 113; Esperar 500
Clic-Oculto 600 489; Esperar 600
Clic-Oculto 846 489; Esperar 800                    # apagar extensiones
Clic-Oculto 556 113; Esperar 500
Clic-Oculto 600 489; Esperar 600
Clic-Oculto 846 521; Esperar 900                    # elementos ocultos
Foto-Oculto 'o17_ocultos.png'
Detener-Oculto

# ---------------------------------------------------------------------------
# 4) Selección múltiple y copiar/pegar (vista Detalles forzada)
# ---------------------------------------------------------------------------
$sel = Join-Path $env:TEMP "explorador-oculta-sel"
if (Test-Path $sel) { Remove-Item -Recurse -Force $sel }
New-Item -ItemType Directory -Force $sel | Out-Null
New-Item -ItemType Directory "$sel\Alfa" | Out-Null
Set-Content "$sel\aaa.txt" "a"; Set-Content "$sel\bbb.txt" "b"
Set-Content "$sel\ccc.txt" "c"; Set-Content "$sel\ddd.txt" "d"
$cfg3 = Join-Path $env:TEMP "explorador-cfg-oculta3"
Limpiar-Cfg $cfg3
Iniciar-Oculto -Exe $Exe -Ruta $sel -Vista 'detalles' -Config $cfg3 -Espera 1300
Clic-Oculto 300 207; Esperar 350                    # aaa
Clic-Oculto 300 263 -Shift; Esperar 450             # Mayús+clic ccc → aaa..ccc (3)
Foto-Oculto 'o20_rango_shift.png'
Clic-Oculto 300 291 -Ctrl; Esperar 450              # Ctrl+clic ddd → 4
Foto-Oculto 'o21_ctrl_agrega.png'
Tecla-Oculto 'c' -Ctrl; Esperar 400
Clic-Oculto 300 179 2; Esperar 1300                 # doble clic Alfa
Tecla-Oculto 'v' -Ctrl; Esperar 1600
$copiados = @('aaa.txt','bbb.txt','ccc.txt','ddd.txt') | Where-Object { Test-Path "$sel\Alfa\$_" }
Comprobar "Ctrl+C / Ctrl+V copia los 4 seleccionados a Alfa ($($copiados.Count)/4)" ($copiados.Count -eq 4)
Foto-Oculto 'o22_pegado.png'
Tecla-Oculto 'a' -Ctrl; Esperar 450
Foto-Oculto 'o23_ctrl_a.png'
Tecla-Oculto 'escape'; Esperar 400
Tecla-Oculto 'left' -Alt; Esperar 1300              # atrás
Tecla-Oculto 'a' -Ctrl; Esperar 450
Foto-Oculto 'o24_ctrl_a_todo.png'
Tecla-Oculto 'escape'; Esperar 400
Clic-Oculto 300 235; Esperar 350                    # bbb (fila 3)
Tecla-Oculto 'down' -Shift -Veces 2; Esperar 500    # bbb..ddd
Foto-Oculto 'o25_shift_flechas.png'
Detener-Oculto

# ---------------------------------------------------------------------------
# 5) Funciones: renombrar (F2), nueva carpeta, copiar/mover, Supr, pestañas, dirección, búsqueda
# ---------------------------------------------------------------------------
$fn = Join-Path $env:TEMP "explorador-oculta-fn"
if (Test-Path $fn) { Remove-Item -Recurse -Force $fn }
New-Item -ItemType Directory -Force $fn | Out-Null
New-Item -ItemType Directory "$fn\Alfa" | Out-Null
New-Item -ItemType Directory "$fn\Beta" | Out-Null
Set-Content "$fn\Alfa\nota.txt" "hola"
Set-Content "$fn\archivo1.txt" ("a" * 1500)
Set-Content "$fn\archivo2.txt" ("b" * 300)
Set-Content "$fn\datos.bin" ("c" * 10)
$cfg4 = Join-Path $env:TEMP "explorador-cfg-oculta4"
Limpiar-Cfg $cfg4
Iniciar-Oculto -Exe $Exe -Ruta $fn -Vista 'detalles' -Config $cfg4 -Espera 1300
# Renombrar Beta (fila 2) → Gamma
Clic-Oculto 300 207; Esperar 300
Tecla-Oculto 'f2'; Esperar 350
Escribir-Oculto 'Gamma'; Esperar 200
Tecla-Oculto 'enter'; Esperar 1200
Comprobar 'F2 renombra Beta a Gamma' ((Test-Path "$fn\Gamma") -and -not (Test-Path "$fn\Beta"))
# Nueva carpeta
Tecla-Oculto 'n' -Ctrl -Shift; Esperar 1200
Comprobar 'Ctrl+Shift+N crea Nueva carpeta' (Test-Path "$fn\Nueva carpeta")
Tecla-Oculto 'escape'; Esperar 400
# Orden ahora: Alfa, Gamma, Nueva carpeta, archivo1, archivo2, datos.bin (filas 1..6)
Clic-Oculto 300 262; Esperar 350                    # archivo1
Tecla-Oculto 'c' -Ctrl; Esperar 350
Clic-Oculto 300 179 2; Esperar 1300                 # abrir Alfa
Tecla-Oculto 'v' -Ctrl; Esperar 1400
Comprobar 'Ctrl+C / Ctrl+V copia archivo1.txt a Alfa' (Test-Path "$fn\Alfa\archivo1.txt")
Tecla-Oculto 'left' -Alt; Esperar 1300
Clic-Oculto 300 290; Esperar 350                    # archivo2
Tecla-Oculto 'x' -Ctrl; Esperar 350
Clic-Oculto 300 207 2; Esperar 1300                 # abrir Gamma
Tecla-Oculto 'v' -Ctrl; Esperar 1400
Comprobar 'Ctrl+X / Ctrl+V mueve archivo2.txt a Gamma' ((Test-Path "$fn\Gamma\archivo2.txt") -and -not (Test-Path "$fn\archivo2.txt"))
Tecla-Oculto 'left' -Alt; Esperar 1300
Clic-Oculto 300 290; Esperar 400                    # datos.bin (fila 5: archivo2 ya se movió)
Foto-Oculto 'o28_antes_supr.png'
Tecla-Oculto 'delete'; Esperar 2600
Foto-Oculto 'o29_despues_supr.png'
Comprobar 'Supr envía datos.bin a la papelera' (-not (Test-Path "$fn\datos.bin"))
# Pestañas: nueva (+), cambiar a la primera, cerrar la segunda
Clic-Oculto 272 25; Esperar 1000
Clic-Oculto 100 24; Esperar 500
Clic-Oculto 468 24; Esperar 600
Comprobar 'pestañas: nueva, cambiar y cerrar' (-not $script:OP.HasExited)
# Barra de dirección: Ctrl+L, escribir C:\Windows y Enter
Tecla-Oculto 'l' -Ctrl; Esperar 400
Escribir-Oculto 'C:\Windows'; Esperar 300
Foto-Oculto 'o30_direccion.png'
Tecla-Oculto 'enter'; Esperar 1500
Foto-Oculto 'o31_windows.png'
# Búsqueda: clic en la caja y escribir "al"
Clic-Oculto 1000 64; Esperar 400
Escribir-Oculto 'al'; Esperar 600
Foto-Oculto 'o32_busqueda.png'
Tecla-Oculto 'escape'; Esperar 350
Comprobar 'la app sigue viva al final' (-not $script:OP.HasExited)
Detener-Oculto

if ($hayError) { 'CON FALLOS' } else { 'TODO OK' }
