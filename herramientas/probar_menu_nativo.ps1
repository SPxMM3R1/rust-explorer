param(
  [string]$Exe = "$PSScriptRoot\..\target\debug\explorador.exe",
  [string]$Salida = "$PSScriptRoot\..\capturas",
  [int]$Ancho = 1200,
  [int]$Alto = 760,
  [int]$X = 200,
  [int]$Y = 120
)
# Prueba del menú contextual nativo del Shell (IContextMenu): clic derecho sobre un
# elemento y sobre el fondo de una carpeta de prueba en %TEMP%. Captura la pantalla
# (el menú nativo es una ventana emergente que PrintWindow no ve) y ejecuta un comando
# real del menú ("Copiar" mediante teclado) para comprobar que InvokeCommand funciona.
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms
Add-Type @"
using System; using System.Collections.Generic; using System.Runtime.InteropServices;
public static class PMN {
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
  public static void Clic(int x, int y, bool derecho) {
    SetCursorPos(x, y); System.Threading.Thread.Sleep(150);
    uint down = derecho ? 0x0008u : 0x0002u; uint up = derecho ? 0x0010u : 0x0004u;
    mouse_event(down, 0, 0, 0, UIntPtr.Zero); System.Threading.Thread.Sleep(50); mouse_event(up, 0, 0, 0, UIntPtr.Zero);
  }
  public static void Tecla(byte vk) {
    keybd_event(vk, 0, 0, UIntPtr.Zero); System.Threading.Thread.Sleep(40); keybd_event(vk, 0, 2, UIntPtr.Zero);
  }
  public static bool EnPrimerPlano(IntPtr h) { return GetForegroundWindow() == h; }
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetClassName(IntPtr h, System.Text.StringBuilder sb, int n);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, System.Text.StringBuilder sb, int n);
  public static List<string> Ventanas() {
    // hwnd|título de todas las ventanas visibles con título (de cualquier proceso)
    var l = new List<string>();
    EnumWindows((h,x)=>{ if(!IsWindowVisible(h)) return true; var sb = new System.Text.StringBuilder(256); GetWindowText(h, sb, 256); if(sb.Length == 0) return true; l.Add(h.ToInt64() + "|" + sb.ToString()); return true;},IntPtr.Zero);
    return l;
  }
}
"@
[void][PMN]::SetProcessDPIAware()
$cursorIni = New-Object PMN+P
[void][PMN]::GetCursorPos([ref]$cursorIni)

$prueba = Join-Path $env:TEMP "explorador-menu"
if (Test-Path $prueba) { Remove-Item -Recurse -Force $prueba }
New-Item -ItemType Directory -Force $prueba | Out-Null
New-Item -ItemType Directory "$prueba\CarpetaUno" | Out-Null
Set-Content "$prueba\alfa.txt" "hola alfa"
Set-Content "$prueba\beta.txt" "hola beta"

$cfg = Join-Path $env:TEMP "explorador-cfg-menu"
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
  $ws = [PMN]::Find([uint32]$p.Id)
  if ($ws.Count -gt 0) { $h = $ws[0] }
}
if ($h -eq [IntPtr]::Zero) { 'no apareció la ventana'; exit 1 }
Start-Sleep -Milliseconds 700
if ([PMN]::IsZoomed($h)) { [void][PMN]::ShowWindow($h, 9); Start-Sleep -Milliseconds 400 }
[void][PMN]::SetWindowPos($h, [IntPtr]::Zero, $X, $Y, $Ancho, $Alto, 0x0004); Start-Sleep -Milliseconds 400
$a = New-Object PMN+R; $b = New-Object PMN+R
[void][PMN]::GetWindowRect($h, [ref]$a); [void][PMN]::DwmGetWindowAttribute($h, 9, [ref]$b, 16)
$ew = ($a.Rt-$a.L)-($b.Rt-$b.L); $eh = ($a.B-$a.T)-($b.B-$b.T)
[void][PMN]::SetWindowPos($h, [IntPtr]::Zero, $X, $Y, ($Ancho+$ew), ($Alto+$eh), 0x0004); Start-Sleep -Milliseconds 400
[void][PMN]::ShowWindow($h, 5); [PMN]::Forzar($h); Start-Sleep -Milliseconds 1500

function Pantalla([string]$nombre, [int]$margen = 30) {
  [void][PMN]::DwmGetWindowAttribute($h, 9, [ref]$b, 16)
  $rx = $b.L - $margen; $ry = $b.T - $margen; $rw = ($b.Rt - $b.L) + 2 * $margen; $rh = ($b.B - $b.T) + 2 * $margen
  $bmp = New-Object Drawing.Bitmap $rw, $rh
  $g = [Drawing.Graphics]::FromImage($bmp)
  $g.CopyFromScreen($rx, $ry, 0, 0, (New-Object Drawing.Size $rw, $rh))
  $g.Dispose()
  $bmp.Save((Join-Path $Salida $nombre))
  $bmp.Dispose()
}
function Clic-en([int]$cx, [int]$cy, [switch]$Derecho) {
  [void][PMN]::DwmGetWindowAttribute($h, 9, [ref]$b, 16)
  [PMN]::Clic($b.L + $cx, $b.T + $cy, [bool]$Derecho)
}

$huboError = $false
function Comprobar([string]$desc, [bool]$ok) {
  if (-not $ok) { $script:huboError = $true }
  Write-Output ("{0} {1}" -f $(if ($ok) { 'OK  ' } else { 'FALLO' }), $desc)
}

# 1) Clic derecho sobre "CarpetaUno" (fila 1, y ~180): menú nativo del Shell
Clic-en 300 180 -Derecho
Start-Sleep -Milliseconds 900
Pantalla 'n1_menu_item.png'
[PMN]::Tecla(0x1B)   # Esc cierra el menú
Start-Sleep -Milliseconds 500
Pantalla 'n1b_tras_esc.png'

# 2) Clic derecho sobre el fondo de la carpeta: menú nativo del fondo
Clic-en 600 600 -Derecho
Start-Sleep -Milliseconds 900
Pantalla 'n2_menu_fondo.png'
[PMN]::Tecla(0x1B)
Start-Sleep -Milliseconds 500

# 3) Clic derecho sobre "alfa.txt" (fila 2, y ~208): captura y cierre con Esc
Clic-en 300 208 -Derecho
Start-Sleep -Milliseconds 900
Pantalla 'n3_menu_archivo.png'
[PMN]::Tecla(0x1B)
Start-Sleep -Milliseconds 400
Pantalla 'n3b_tras_esc.png'

# 4) Invocar un comando real: clic derecho sobre "CarpetaUno" → bajar → Enter ("Abrir"):
#    debe abrirse una ventana nueva (del gestor de archivos predeterminado del sistema)
#    en esa carpeta: InvokeCommand funciona.
$antes = @([PMN]::Ventanas() | ForEach-Object { ($_ -split '\|', 2)[0] })
Clic-en 300 180 -Derecho
Start-Sleep -Milliseconds 900
[PMN]::Tecla(0x28)   # bajar: resalta "Abrir"
Start-Sleep -Milliseconds 200
[PMN]::Tecla(0x0D)   # Enter: ejecuta
Start-Sleep -Milliseconds 2500
$nuevas = @([PMN]::Ventanas() | Where-Object { $antes -notcontains (($_ -split '\|', 2)[0]) })
$nueva = $nuevas | Where-Object { $_ -match 'CarpetaUno' } | Select-Object -First 1
Comprobar 'InvokeCommand: "Abrir" abre una ventana nueva en la carpeta' ($null -ne $nueva)
if ($null -ne $nueva) {
  Write-Output "     ventana abierta: $nueva"
  $id = [IntPtr][int64](($nueva -split '\|', 2)[0])
  [void][PMN]::PostMessage($id, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)
  Start-Sleep -Milliseconds 900
}
Pantalla 'n4_tras_abrir.png'

# La app sigue viva y responde
Comprobar 'la app sigue viva tras abrir/cerrar menús nativos' (-not $p.HasExited)

[void][PMN]::SetCursorPos($cursorIni.X, $cursorIni.Y)
[PMN]::Tecla(0x1B)
[void][PMN]::PostMessage($h, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)
Start-Sleep -Milliseconds 600
if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force }
if ($huboError) { 'CON FALLOS' } else { 'TODO OK' }
