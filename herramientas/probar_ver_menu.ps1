param(
  [string]$Exe = "$PSScriptRoot\..\target\debug\explorador.exe",
  [string]$Salida = "$PSScriptRoot\..\capturas",
  [int]$Ancho = 1200,
  [int]$Alto = 760,
  [int]$X = 200,
  [int]$Y = 120
)
# Prueba del menú Ver como el del Explorador real (iconos, marca de vista activa, Panel de
# detalles, Panel de vista previa, submenú Mostrar), miniaturas de imágenes en las vistas de
# iconos, panel de vista previa, extensión oculta por defecto y elementos ocultos.
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Collections.Generic; using System.Runtime.InteropServices;
public static class PVM {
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
  [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h, int a, out R r, int s);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern bool GetCursorPos(out P p);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint dx, uint dy, int data, UIntPtr extra);
  public static List<IntPtr> Find(uint pid) {
    var l = new List<IntPtr>();
    EnumWindows((h,x)=>{ if(!IsWindowVisible(h)) return true; uint p; GetWindowThreadProcessId(h,out p); if(p!=pid) return true; R r; GetWindowRect(h,out r); if((r.Rt-r.L) > 100 && (r.B-r.T) > 100) l.Add(h); return true;},IntPtr.Zero);
    return l;
  }
  public static void Forzar(IntPtr h) { keybd_event(0x12,0,0,UIntPtr.Zero); SetForegroundWindow(h); keybd_event(0x12,0,2,UIntPtr.Zero); }
  public static void Clic(int x, int y, int veces) {
    SetCursorPos(x-2, y-1); System.Threading.Thread.Sleep(70); SetCursorPos(x, y); System.Threading.Thread.Sleep(160);
    for (int i = 0; i < veces; i++) { mouse_event(2,0,0,0,UIntPtr.Zero); System.Threading.Thread.Sleep(50); mouse_event(4,0,0,0,UIntPtr.Zero); System.Threading.Thread.Sleep(90); }
  }
  public static void Mover(int x, int y) { SetCursorPos(x-2, y-1); System.Threading.Thread.Sleep(60); SetCursorPos(x, y); System.Threading.Thread.Sleep(120); }
}
"@
[void][PVM]::SetProcessDPIAware()
$cursorIni = New-Object PVM+P
[void][PVM]::GetCursorPos([ref]$cursorIni)

# Carpeta de prueba con imágenes, texto y un archivo oculto
$prueba = Join-Path $env:TEMP "explorador-vistas"
if (Test-Path $prueba) { Remove-Item -Recurse -Force $prueba }
New-Item -ItemType Directory -Force $prueba | Out-Null
New-Item -ItemType Directory "$prueba\Carpeta" | Out-Null
Set-Content "$prueba\nota.txt" "hola"
Set-Content "$prueba\secreto.txt" "oculto"
[System.IO.File]::SetAttributes("$prueba\secreto.txt", [System.IO.FileAttributes]::Hidden)
function Imagen([string]$ruta, [int]$w, [int]$h, [Drawing.Color]$c1, [Drawing.Color]$c2) {
  $bmp = New-Object Drawing.Bitmap $w, $h
  $g = [Drawing.Graphics]::FromImage($bmp)
  $rect = New-Object Drawing.Rectangle 0, 0, $w, $h
  $br = New-Object Drawing.Drawing2D.LinearGradientBrush $rect, $c1, $c2, 45
  $g.FillRectangle($br, $rect)
  $lapiz = New-Object Drawing.Pen ([Drawing.Color]::White), 8
  $g.DrawEllipse($lapiz, [int]($w * 0.25), [int]($h * 0.25), [int]($w * 0.5), [int]($h * 0.5))
  $g.Dispose()
  $bmp.Save($ruta, [Drawing.Imaging.ImageFormat]::Png)
  $bmp.Dispose()
}
Imagen "$prueba\foto1.png" 480 320 ([Drawing.Color]::FromArgb(220, 60, 40)) ([Drawing.Color]::FromArgb(40, 110, 220))
# foto2.jpg con formato JPEG
$bmp = New-Object Drawing.Bitmap 300, 420
$g = [Drawing.Graphics]::FromImage($bmp)
$g.Clear([Drawing.Color]::FromArgb(30, 150, 90))
$g.FillEllipse([Drawing.Brushes]::Gold, 60, 120, 180, 180)
$g.Dispose()
$bmp.Save("$prueba\foto2.jpg", [Drawing.Imaging.ImageFormat]::Jpeg)
$bmp.Dispose()

$cfg = Join-Path $env:TEMP "explorador-cfg-vermenu"
if (Test-Path $cfg) { Remove-Item -Recurse -Force $cfg -ErrorAction SilentlyContinue }
$oldRuta = $env:EXPLORADOR_RUTA; $oldCfg = $env:EXPLORADOR_CONFIG
$env:EXPLORADOR_RUTA = $prueba
$env:EXPLORADOR_CONFIG = $cfg
$p = Start-Process -FilePath $Exe -PassThru
$env:EXPLORADOR_RUTA = $oldRuta; $env:EXPLORADOR_CONFIG = $oldCfg
$h = [IntPtr]::Zero
for ($i = 0; $i -lt 80 -and $h -eq [IntPtr]::Zero; $i++) { Start-Sleep -Milliseconds 150; $ws = [PVM]::Find([uint32]$p.Id); if ($ws.Count -gt 0) { $h = $ws[0] } }
if ($h -eq [IntPtr]::Zero) { 'no apareció la ventana'; exit 1 }
Start-Sleep -Milliseconds 700
if ([PVM]::IsZoomed($h)) { [void][PVM]::ShowWindow($h, 9); Start-Sleep -Milliseconds 400 }
[void][PVM]::SetWindowPos($h, [IntPtr]::Zero, $X, $Y, $Ancho, $Alto, 0x0004); Start-Sleep -Milliseconds 400
$a = New-Object PVM+R; $b = New-Object PVM+R
[void][PVM]::GetWindowRect($h, [ref]$a); [void][PVM]::DwmGetWindowAttribute($h, 9, [ref]$b, 16)
$ew = ($a.Rt-$a.L)-($b.Rt-$b.L); $eh = ($a.B-$a.T)-($b.B-$b.T)
[void][PVM]::SetWindowPos($h, [IntPtr]::Zero, $X, $Y, ($Ancho+$ew), ($Alto+$eh), 0x0004); Start-Sleep -Milliseconds 400
[void][PVM]::ShowWindow($h, 5); [PVM]::Forzar($h); Start-Sleep -Milliseconds 1500

function Captura([string]$nombre) {
  [void][PVM]::GetWindowRect($h, [ref]$a); [void][PVM]::DwmGetWindowAttribute($h, 9, [ref]$b, 16)
  $bmp = New-Object Drawing.Bitmap ($a.Rt-$a.L), ($a.B-$a.T)
  $g = [Drawing.Graphics]::FromImage($bmp); $dc = $g.GetHdc(); [void][PVM]::PrintWindow($h, $dc, 2); $g.ReleaseHdc($dc); $g.Dispose()
  $crop = $bmp.Clone((New-Object Drawing.Rectangle ($b.L-$a.L), ($b.T-$a.T), ($b.Rt-$b.L), ($b.B-$b.T)), 'Format32bppArgb')
  $crop.Save((Join-Path $Salida $nombre))
  $crop.Dispose(); $bmp.Dispose()
}
function Clic-en([int]$cx, [int]$cy, [int]$veces = 1) {
  [PVM]::Forzar($h); Start-Sleep -Milliseconds 250
  [void][PVM]::DwmGetWindowAttribute($h, 9, [ref]$b, 16)
  [PVM]::Clic($b.L + $cx, $b.T + $cy, $veces)
}
function Abrir-Ver() { Clic-en 556 113; Start-Sleep -Milliseconds 550 }

$huboError = $false
function Comprobar([string]$desc, [bool]$ok) {
  if (-not $ok) { $script:huboError = $true }
  Write-Output ("{0} {1}" -f $(if ($ok) { 'OK  ' } else { 'FALLO' }), $desc)
}

# 0) Detalles inicial: sin extensiones y sin el archivo oculto
Captura 'h0_detalles.png'

# 1) Menú Ver con iconos, viñeta en la vista activa y opciones de paneles
Abrir-Ver
Captura 'h1_menu_ver.png'

# 2) Ver › Iconos muy grandes (y = 151) → miniaturas de foto1/foto2
Clic-en 600 151; Start-Sleep -Milliseconds 2500
Captura 'h2_muy_grandes.png'

# 3) Ver › Iconos grandes (y = 183) → miniaturas más pequeñas
Abrir-Ver; Clic-en 600 183; Start-Sleep -Milliseconds 1500
Captura 'h3_grandes.png'

# 4) Ver › Panel de vista previa (y = 448): seleccionar foto1 (celda 2 de la primera fila) y capturar
Abrir-Ver; Clic-en 600 448; Start-Sleep -Milliseconds 600
Clic-en 432 216; Start-Sleep -Milliseconds 1600
Captura 'h4_vista_previa.png'

# 5) Ver › Panel de vista previa otra vez: se cierra
Abrir-Ver; Clic-en 600 448; Start-Sleep -Milliseconds 700
Captura 'h5_sin_panel.png'

# 6) Ver › Mostrar (y = 489) → submenú; extensión de nombre de archivo (846, 489)
Abrir-Ver; Clic-en 600 489; Start-Sleep -Milliseconds 600
Captura 'h6_submenu_mostrar.png'
Clic-en 846 489; Start-Sleep -Milliseconds 1000
Clic-en 1159 747; Start-Sleep -Milliseconds 800
Captura 'h7_extensiones.png'

# 7) Ver › Mostrar › Elementos ocultos (846, 521): debe aparecer secreto.txt
Abrir-Ver; Clic-en 600 489; Start-Sleep -Milliseconds 600
Clic-en 846 521; Start-Sleep -Milliseconds 1000
Captura 'h8_ocultos.png'

# 8) Volver a apagar extensiones y ocultos (Mostrar › ambas) y comprobar
Abrir-Ver; Clic-en 600 489; Start-Sleep -Milliseconds 600
Clic-en 846 489; Start-Sleep -Milliseconds 900
Abrir-Ver; Clic-en 600 489; Start-Sleep -Milliseconds 600
Clic-en 846 521; Start-Sleep -Milliseconds 900
Captura 'h9_final.png'

Comprobar 'la app sigue viva al final' (-not $p.HasExited)
[void][PVM]::SetCursorPos($cursorIni.X, $cursorIni.Y)
[void][PVM]::PostMessage($h, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)
Start-Sleep -Milliseconds 500
if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force }
if ($huboError) { 'CON FALLOS' } else { 'TODO OK' }
