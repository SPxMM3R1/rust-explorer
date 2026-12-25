param(
  [string]$Exe = "$PSScriptRoot\..\target\debug\explorador.exe",
  [string]$Salida = "$PSScriptRoot\..\capturas",
  [int]$Ancho = 1200,
  [int]$Alto = 760,
  [int]$X = 200,
  [int]$Y = 120
)
# Prueba funcional: crea una carpeta de prueba en %TEMP%, abre la app allí y ejercita
# teclado/ratón reales (renombrar, nueva carpeta, copiar/pegar, cortar/mover, eliminar,
# pestañas, barra de dirección, orden, menú contextual y búsqueda). Solo toca la carpeta de prueba.
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms
Add-Type @"
using System; using System.Text; using System.Collections.Generic; using System.Runtime.InteropServices;
public static class PruebaFn {
  public delegate bool EP(IntPtr h, IntPtr l);
  [StructLayout(LayoutKind.Sequential)] public struct R { public int L,T,Rt,B; }
  [StructLayout(LayoutKind.Sequential)] public struct P { public int X,Y; }
  [DllImport("user32.dll")] public static extern bool EnumWindows(EP p, IntPtr l);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c);
  [DllImport("user32.dll")] public static extern bool IsZoomed(IntPtr h);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr a, int x, int y, int w, int t, uint f);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool BringWindowToTop(IntPtr h);
  [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h, int a, out R r, int s);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern bool GetCursorPos(out P p);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint dx, uint dy, int data, UIntPtr extra);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  public static List<IntPtr> Find(uint pid) {
    var l = new List<IntPtr>();
    EnumWindows((h,x)=>{ if(!IsWindowVisible(h)) return true; uint p; GetWindowThreadProcessId(h,out p); if(p!=pid) return true; R r; GetWindowRect(h,out r); if((r.Rt-r.L) > 100 && (r.B-r.T) > 100) l.Add(h); return true;},IntPtr.Zero);
    return l;
  }
  public static bool Forzar(IntPtr h) {
    keybd_event(0x12,0,0,UIntPtr.Zero);
    bool r = SetForegroundWindow(h);
    keybd_event(0x12,0,2,UIntPtr.Zero);
    return r;
  }
  public static void Clic(int x, int y, int veces, bool derecho) {
    SetCursorPos(x, y);
    System.Threading.Thread.Sleep(130);
    uint down = derecho ? 0x0008u : 0x0002u;
    uint up = derecho ? 0x0010u : 0x0004u;
    for (int i = 0; i < veces; i++) {
      mouse_event(down, 0, 0, 0, UIntPtr.Zero);
      System.Threading.Thread.Sleep(45);
      mouse_event(up, 0, 0, 0, UIntPtr.Zero);
      System.Threading.Thread.Sleep(85);
    }
  }
}
"@
[void][PruebaFn]::SetProcessDPIAware()
$cursorIni = New-Object PruebaFn+P
[void][PruebaFn]::GetCursorPos([ref]$cursorIni)

$prueba = Join-Path $env:TEMP "explorador-pruebas"
if (Test-Path $prueba) { Remove-Item -Recurse -Force $prueba }
New-Item -ItemType Directory -Force $prueba | Out-Null
New-Item -ItemType Directory "$prueba\Alfa" | Out-Null
New-Item -ItemType Directory "$prueba\Beta" | Out-Null
Set-Content "$prueba\Alfa\nota.txt" "hola"
Set-Content "$prueba\archivo1.txt" ("a" * 1500)
Set-Content "$prueba\archivo2.txt" ("b" * 300)
Set-Content "$prueba\datos.bin" ("c" * 10)
$huboError = $false
function Comprobar([string]$desc, [bool]$ok) {
  if (-not $ok) { $script:huboError = $true }
  Write-Output ("{0} {1}" -f $(if ($ok) { 'OK  ' } else { 'FALLO' }), $desc)
}

$cfg = Join-Path $env:TEMP "explorador-cfg-funciones"
if (Test-Path $cfg) { Remove-Item -Recurse -Force $cfg -ErrorAction SilentlyContinue }
$oldRuta = $env:EXPLORADOR_RUTA; $oldVista = $env:EXPLORADOR_VISTA; $oldCfg = $env:EXPLORADOR_CONFIG
$env:EXPLORADOR_RUTA = $prueba
$env:EXPLORADOR_VISTA = "detalles"
$env:EXPLORADOR_CONFIG = $cfg
$p = Start-Process -FilePath $Exe -PassThru
$env:EXPLORADOR_RUTA = $oldRuta; $env:EXPLORADOR_VISTA = $oldVista; $env:EXPLORADOR_CONFIG = $oldCfg
$h = [IntPtr]::Zero
for ($i = 0; $i -lt 80 -and $h -eq [IntPtr]::Zero; $i++) {
  Start-Sleep -Milliseconds 150
  $ws = [PruebaFn]::Find([uint32]$p.Id)
  if ($ws.Count -gt 0) { $h = $ws[0] }
}
if ($h -eq [IntPtr]::Zero) { 'no apareció la ventana'; exit 1 }
Start-Sleep -Milliseconds 700
if ([PruebaFn]::IsZoomed($h)) { [void][PruebaFn]::ShowWindow($h, 9); Start-Sleep -Milliseconds 400 }
[void][PruebaFn]::SetWindowPos($h, [IntPtr]::Zero, $X, $Y, $Ancho, $Alto, 0x0004)
Start-Sleep -Milliseconds 400
$a = New-Object PruebaFn+R; $b = New-Object PruebaFn+R
[void][PruebaFn]::GetWindowRect($h, [ref]$a); [void][PruebaFn]::DwmGetWindowAttribute($h, 9, [ref]$b, 16)
$ew = ($a.Rt-$a.L)-($b.Rt-$b.L); $eh = ($a.B-$a.T)-($b.B-$b.T)
[void][PruebaFn]::SetWindowPos($h, [IntPtr]::Zero, $X, $Y, ($Ancho+$ew), ($Alto+$eh), 0x0004)
Start-Sleep -Milliseconds 400
[void][PruebaFn]::ShowWindow($h, 5); [void][PruebaFn]::BringWindowToTop($h)
[void][PruebaFn]::Forzar($h)
Start-Sleep -Milliseconds 1500

function Captura([string]$nombre) {
  [void][PruebaFn]::GetWindowRect($h, [ref]$a); [void][PruebaFn]::DwmGetWindowAttribute($h, 9, [ref]$b, 16)
  $bmp = New-Object Drawing.Bitmap ($a.Rt-$a.L), ($a.B-$a.T)
  $g = [Drawing.Graphics]::FromImage($bmp); $dc = $g.GetHdc(); [void][PruebaFn]::PrintWindow($h, $dc, 2); $g.ReleaseHdc($dc); $g.Dispose()
  $crop = $bmp.Clone((New-Object Drawing.Rectangle ($b.L-$a.L), ($b.T-$a.T), ($b.Rt-$b.L), ($b.B-$b.T)), 'Format32bppArgb')
  $crop.Save((Join-Path $Salida $nombre))
}
function Pantalla([string]$nombre, [int]$margen = 30) {
  # Captura de pantalla real (las ventanas emergentes nativas, como el menú contextual
  # del Shell, no salen en PrintWindow porque son ventanas propias del sistema).
  [void][PruebaFn]::DwmGetWindowAttribute($h, 9, [ref]$b, 16)
  $rx = $b.L - $margen; $ry = $b.T - $margen; $rw = ($b.Rt - $b.L) + 2 * $margen; $rh = ($b.B - $b.T) + 2 * $margen
  $bmp = New-Object Drawing.Bitmap $rw, $rh
  $g = [Drawing.Graphics]::FromImage($bmp)
  $g.CopyFromScreen($rx, $ry, 0, 0, (New-Object Drawing.Size $rw, $rh))
  $g.Dispose()
  $bmp.Save((Join-Path $Salida $nombre))
  $bmp.Dispose()
}
function Clic-en([int]$cx, [int]$cy, [int]$veces = 1, [switch]$Derecho) {
  [void][PruebaFn]::Forzar($h)
  Start-Sleep -Milliseconds 120
  [void][PruebaFn]::DwmGetWindowAttribute($h, 9, [ref]$b, 16)
  [PruebaFn]::Clic($b.L + $cx, $b.T + $cy, $veces, [bool]$Derecho)
}
function Teclas([string]$secuencia) {
  [void][PruebaFn]::Forzar($h)
  Start-Sleep -Milliseconds 140
  [System.Windows.Forms.SendKeys]::SendWait($secuencia)
}

Captura 'f1_inicio.png'

# 1) Flechas: seleccionar Beta (fila 2) y F2 → renombrar a Gamma
Teclas '{DOWN}'; Start-Sleep -Milliseconds 250
Teclas '{DOWN}'; Start-Sleep -Milliseconds 350
Captura 'f2_seleccion.png'
Teclas '{F2}'; Start-Sleep -Milliseconds 350
Teclas '{BACKSPACE 4}'; Start-Sleep -Milliseconds 150
Teclas 'Gamma'; Start-Sleep -Milliseconds 200
Captura 'f2b_renombrando.png'
Teclas '{ENTER}'; Start-Sleep -Milliseconds 1200
Comprobar 'F2 renombra Beta a Gamma' ((Test-Path "$prueba\Gamma") -and -not (Test-Path "$prueba\Beta"))
Captura 'f3_renombrado.png'

# 2) Ctrl+Shift+N: nueva carpeta (entra en modo de renombrado; Esc deja el nombre por defecto)
Teclas '+^n'; Start-Sleep -Milliseconds 1200
Comprobar 'Ctrl+Shift+N crea Nueva carpeta' (Test-Path "$prueba\Nueva carpeta")
Captura 'f4_nueva_carpeta.png'
Teclas '{ESC}'; Start-Sleep -Milliseconds 400

# 3) Copiar archivo1.txt y pegarlo dentro de Alfa
Clic-en 300 262; Start-Sleep -Milliseconds 350
Teclas '^c'; Start-Sleep -Milliseconds 350
Clic-en 300 178 2; Start-Sleep -Milliseconds 1300
Teclas '^v'; Start-Sleep -Milliseconds 1400
Comprobar 'Ctrl+C / Ctrl+V copia archivo1.txt a Alfa' (Test-Path "$prueba\Alfa\archivo1.txt")
Captura 'f5_pegado.png'

# 4) Atrás (Alt+Izquierda), cortar archivo2.txt y moverlo a Gamma
Teclas '%{LEFT}'; Start-Sleep -Milliseconds 1200
Clic-en 300 290; Start-Sleep -Milliseconds 350
Teclas '^x'; Start-Sleep -Milliseconds 350
Clic-en 300 206 2; Start-Sleep -Milliseconds 1300
Teclas '^v'; Start-Sleep -Milliseconds 1400
Comprobar 'Ctrl+X / Ctrl+V mueve archivo2.txt a Gamma' ((Test-Path "$prueba\Gamma\archivo2.txt") -and -not (Test-Path "$prueba\archivo2.txt"))
Captura 'f6_movido.png'

# 5) Atrás, seleccionar datos.bin y Eliminar (a la papelera de reciclaje)
Teclas '%{LEFT}'; Start-Sleep -Milliseconds 1200
Clic-en 300 290; Start-Sleep -Milliseconds 350
Teclas '{DEL}'; Start-Sleep -Milliseconds 1500
Comprobar 'Supr envía datos.bin a la papelera' (-not (Test-Path "$prueba\datos.bin"))
Captura 'f7_eliminado.png'

# 6) Pestañas: nueva pestaña (+), cambiar a la primera, cerrar la segunda
Clic-en 272 25; Start-Sleep -Milliseconds 1100
Captura 'f8_dos_pestanas.png'
Clic-en 100 24; Start-Sleep -Milliseconds 500
Clic-en 468 24; Start-Sleep -Milliseconds 600
Captura 'f9_una_pestana.png'

# 7) Barra de dirección: Ctrl+L, pegar C:\Windows desde el portapapeles y Enter
#    (SendKeys no sabe escribir la barra invertida en teclado español; pegar sí vale)
Set-Clipboard -Value 'C:\Windows'
Teclas '^l'; Start-Sleep -Milliseconds 400
Teclas '^v'; Start-Sleep -Milliseconds 350
Captura 'f10a_editando_ruta.png'
Teclas '{ENTER}'; Start-Sleep -Milliseconds 1600
Captura 'f10_barra_direccion.png'

# 8) Ordenar por Tipo (clic en el encabezado, dos veces)
Clic-en 665 148; Start-Sleep -Milliseconds 600
Captura 'f11_orden_tipo.png'
Clic-en 665 148; Start-Sleep -Milliseconds 600
Captura 'f12_orden_tipo_desc.png'

# 9) Menú contextual nativo del Shell (clic derecho sobre una fila): captura de pantalla real y Esc
Clic-en 300 234 -Derecho; Start-Sleep -Milliseconds 900
Pantalla 'f13_menu.png'
[System.Windows.Forms.SendKeys]::SendWait('{ESC}'); Start-Sleep -Milliseconds 400
Comprobar 'el menú contextual nativo se cierra con Esc y la app sigue viva' (-not $p.HasExited)

# 10) Búsqueda: clic en la caja, escribir "al"
Clic-en 1000 64; Start-Sleep -Milliseconds 400
Teclas 'al'; Start-Sleep -Milliseconds 600
Captura 'f14_busqueda.png'
Teclas '{ESC}'; Start-Sleep -Milliseconds 300
Captura 'f15_final.png'

[void][PruebaFn]::SetCursorPos($cursorIni.X, $cursorIni.Y)
[void][PruebaFn]::PostMessage($h, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)
Start-Sleep -Milliseconds 500
if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force }
if ($huboError) { 'CON FALLOS' } else { 'TODO OK' }
