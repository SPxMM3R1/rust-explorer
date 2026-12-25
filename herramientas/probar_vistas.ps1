param(
  [string]$Exe = "$PSScriptRoot\..\target\debug\explorador.exe",
  [string]$Salida = "$PSScriptRoot\..\capturas",
  [int]$Ancho = 1200,
  [int]$Alto = 760,
  [int]$X = 200,
  [int]$Y = 120
)
# Prueba de las 8 vistas del menú Ver (Extra grandes, Iconos grandes, Iconos medianos,
# Iconos pequeños, Lista, Detalles, Mosaicos, Contenido), de los botones de vista de la
# barra de estado, del menú Ordenar, de "Este equipo" (unidades), del aviso de Red y del
# panel de detalles.
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Collections.Generic; using System.Runtime.InteropServices;
public static class PVi {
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
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  public static List<IntPtr> Find(uint pid) {
    var l = new List<IntPtr>();
    EnumWindows((h,x)=>{ if(!IsWindowVisible(h)) return true; uint p; GetWindowThreadProcessId(h,out p); if(p!=pid) return true; R r; GetWindowRect(h,out r); if((r.Rt-r.L) > 100 && (r.B-r.T) > 100) l.Add(h); return true;},IntPtr.Zero);
    return l;
  }
  public static void Forzar(IntPtr h) { keybd_event(0x12,0,0,UIntPtr.Zero); SetForegroundWindow(h); keybd_event(0x12,0,2,UIntPtr.Zero); }
  public static void Clic(int x, int y, int veces, bool derecho) {
    SetCursorPos(x-2, y-1); System.Threading.Thread.Sleep(70); SetCursorPos(x, y); System.Threading.Thread.Sleep(160);
    uint down = derecho ? 0x0008u : 0x0002u; uint up = derecho ? 0x0010u : 0x0004u;
    for (int i = 0; i < veces; i++) { mouse_event(down, 0, 0, 0, UIntPtr.Zero); System.Threading.Thread.Sleep(50); mouse_event(up, 0, 0, 0, UIntPtr.Zero); System.Threading.Thread.Sleep(90); }
  }
  public static void Rueda(int x, int y, int saltos) { SetCursorPos(x, y); System.Threading.Thread.Sleep(150); mouse_event(0x0800, 0, 0, saltos * 120, UIntPtr.Zero); }
  public static void Tecla(byte vk) { keybd_event(vk, 0, 0, UIntPtr.Zero); System.Threading.Thread.Sleep(40); keybd_event(vk, 0, 2, UIntPtr.Zero); }
}
"@
[void][PVi]::SetProcessDPIAware()
$cursorIni = New-Object PVi+P
[void][PVi]::GetCursorPos([ref]$cursorIni)

$cfg = Join-Path $env:TEMP "explorador-cfg-vistas"
if (Test-Path $cfg) { Remove-Item -Recurse -Force $cfg -ErrorAction SilentlyContinue }
$oldRuta = $env:EXPLORADOR_RUTA; $oldVista = $env:EXPLORADOR_VISTA; $oldCfg = $env:EXPLORADOR_CONFIG
$env:EXPLORADOR_RUTA = "C:\Windows"; $env:EXPLORADOR_VISTA = "detalles"; $env:EXPLORADOR_CONFIG = $cfg
$p = Start-Process -FilePath $Exe -PassThru
$env:EXPLORADOR_RUTA = $oldRuta; $env:EXPLORADOR_VISTA = $oldVista; $env:EXPLORADOR_CONFIG = $oldCfg
$h = [IntPtr]::Zero
for ($i = 0; $i -lt 80 -and $h -eq [IntPtr]::Zero; $i++) { Start-Sleep -Milliseconds 150; $ws = [PVi]::Find([uint32]$p.Id); if ($ws.Count -gt 0) { $h = $ws[0] } }
if ($h -eq [IntPtr]::Zero) { 'no apareció la ventana'; exit 1 }
Start-Sleep -Milliseconds 700
if ([PVi]::IsZoomed($h)) { [void][PVi]::ShowWindow($h, 9); Start-Sleep -Milliseconds 400 }
[void][PVi]::SetWindowPos($h, [IntPtr]::Zero, $X, $Y, $Ancho, $Alto, 0x0004); Start-Sleep -Milliseconds 400
$a = New-Object PVi+R; $b = New-Object PVi+R
[void][PVi]::GetWindowRect($h, [ref]$a); [void][PVi]::DwmGetWindowAttribute($h, 9, [ref]$b, 16)
$ew = ($a.Rt-$a.L)-($b.Rt-$b.L); $eh = ($a.B-$a.T)-($b.B-$b.T)
[void][PVi]::SetWindowPos($h, [IntPtr]::Zero, $X, $Y, ($Ancho+$ew), ($Alto+$eh), 0x0004); Start-Sleep -Milliseconds 400
[void][PVi]::ShowWindow($h, 5); [PVi]::Forzar($h); Start-Sleep -Milliseconds 1500
function Captura([string]$nombre) {
  [void][PVi]::GetWindowRect($h, [ref]$a); [void][PVi]::DwmGetWindowAttribute($h, 9, [ref]$b, 16)
  $bmp = New-Object Drawing.Bitmap ($a.Rt-$a.L), ($a.B-$a.T)
  $g = [Drawing.Graphics]::FromImage($bmp); $dc = $g.GetHdc(); [void][PVi]::PrintWindow($h, $dc, 2); $g.ReleaseHdc($dc); $g.Dispose()
  $crop = $bmp.Clone((New-Object Drawing.Rectangle ($b.L-$a.L), ($b.T-$a.T), ($b.Rt-$b.L), ($b.B-$b.T)), 'Format32bppArgb')
  $crop.Save((Join-Path $Salida $nombre))
  $crop.Dispose(); $bmp.Dispose()
}
function Clic-en([int]$cx, [int]$cy, [int]$veces = 1, [switch]$Derecho) {
  [PVi]::Forzar($h); Start-Sleep -Milliseconds 250
  [void][PVi]::DwmGetWindowAttribute($h, 9, [ref]$b, 16)
  [PVi]::Clic($b.L + $cx, $b.T + $cy, $veces, [bool]$Derecho)
}
function Tecla([byte]$vk) {
  [PVi]::Forzar($h); Start-Sleep -Milliseconds 150
  [PVi]::Tecla($vk)
}
# Abre el menú Ver (botón 520..592, centro 556,113) y elige la opción k (0..7)
function Elegir-Vista([int]$k, [string]$archivo, [int]$espera = 1400) {
  Clic-en 556 113; Start-Sleep -Milliseconds 500
  if ($k -eq 1 -and $archivo -eq 'g5_iconos_por_menu.png') { Captura 'g4_menu_ver.png' }
  $y = 151 + 32 * $k
  Clic-en 600 $y; Start-Sleep -Milliseconds $espera
  Captura $archivo
}

$huboError = $false
function Comprobar([string]$desc, [bool]$ok) {
  if (-not $ok) { $script:huboError = $true }
  Write-Output ("{0} {1}" -f $(if ($ok) { 'OK  ' } else { 'FALLO' }), $desc)
}

# 0) Estado inicial: Detalles
Captura 'g0_detalles.png'

# 1) Menú Ver → "Iconos grandes" (opción 1)
Elegir-Vista 1 'g5_iconos_por_menu.png'

# 2) Botón de la barra de estado "Detalles" (1159,747) → Detalles; botón "Iconos grandes"
#    (1187,747) → Iconos grandes
Clic-en 1159 747; Start-Sleep -Milliseconds 700
Captura 'g3_detalles.png'
Clic-en 1187 747; Start-Sleep -Milliseconds 1200
Captura 'g1_iconos.png'
# Rueda en la cuadrícula
[PVi]::Forzar($h); Start-Sleep -Milliseconds 200
[void][PVi]::DwmGetWindowAttribute($h, 9, [ref]$b, 16)
[PVi]::Rueda($b.L + 600, $b.T + 400, -3); Start-Sleep -Milliseconds 900
Captura 'g2_iconos_rueda.png'

# 3) Recorrer todas las vistas con el menú Ver
Elegir-Vista 0 'g10_extra_grandes.png' 2200
Elegir-Vista 1 'g11_grandes.png'
Elegir-Vista 2 'g12_medianos.png'
# Flechas en la cuadrícula: derecha y abajo
Tecla 0x27; Start-Sleep -Milliseconds 200
Tecla 0x28; Start-Sleep -Milliseconds 300
Captura 'g12b_medianos_flechas.png'
Elegir-Vista 3 'g13_pequenos.png'
Elegir-Vista 4 'g14_lista.png'
Elegir-Vista 5 'g15_detalles_menu.png'
Elegir-Vista 6 'g16_mosaicos.png'
Elegir-Vista 7 'g17_contenido.png'

# 4) Menú Ordenar (botón 405..505, centro 455,113) → "Tipo" (opción 2, y=210)
Clic-en 455 113; Start-Sleep -Milliseconds 500
Captura 'g6_menu_ordenar.png'
Clic-en 470 210; Start-Sleep -Milliseconds 900

# 5) Panel de detalles: elegir Detalles, seleccionar la primera fila y pulsar "Detalles" en la barra de comandos
Elegir-Vista 5 'g15b_detalles.png' 900
Clic-en 300 180; Start-Sleep -Milliseconds 500
Clic-en 1142 113; Start-Sleep -Milliseconds 900
Captura 'g18_panel_detalles.png'
Clic-en 1142 113; Start-Sleep -Milliseconds 700

# 6) "Este equipo" en el panel (100,503)
Clic-en 100 503; Start-Sleep -Milliseconds 1300
Captura 'g7_este_equipo.png'
# 7) Abrir la primera unidad (doble clic en la fila 1) y capturar
Clic-en 300 180 2; Start-Sleep -Milliseconds 1300
Captura 'g8_unidad.png'
# 8) Clic en "Red" (100,617): debe mostrar el aviso en la barra de estado
Clic-en 100 617; Start-Sleep -Milliseconds 600
Captura 'g9_red.png'

Comprobar 'la app sigue viva al final' (-not $p.HasExited)
[void][PVi]::SetCursorPos($cursorIni.X, $cursorIni.Y)
[void][PVi]::PostMessage($h, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)
Start-Sleep -Milliseconds 500
if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force }
if ($huboError) { 'CON FALLOS' } else { 'TODO OK' }
