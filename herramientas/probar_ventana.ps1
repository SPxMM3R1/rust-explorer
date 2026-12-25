param(
  [string]$Exe = "$PSScriptRoot\..\target\debug\explorador.exe",
  [string]$Salida = "$PSScriptRoot\..\capturas",
  [int]$Ancho = 1200,
  [int]$Alto = 760,
  [int]$X = 200,
  [int]$Y = 120
)
# Prueba de los botones nativos de la ventana: maximizar, restaurar, minimizar y cerrar.
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Collections.Generic; using System.Runtime.InteropServices;
public static class PV {
  public delegate bool EP(IntPtr h, IntPtr l);
  [StructLayout(LayoutKind.Sequential)] public struct R { public int L,T,Rt,B; }
  [DllImport("user32.dll")] public static extern bool EnumWindows(EP p, IntPtr l);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c);
  [DllImport("user32.dll")] public static extern bool IsZoomed(IntPtr h);
  [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr a, int x, int y, int w, int t, uint f);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool BringWindowToTop(IntPtr h);
  [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h, int a, out R r, int s);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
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
  public static void Mover(int x, int y) { SetCursorPos(x-2, y-1); System.Threading.Thread.Sleep(70); SetCursorPos(x, y); System.Threading.Thread.Sleep(160); }
  public static void Clic(int x, int y, int veces) {
    Mover(x, y);
    for (int i = 0; i < veces; i++) {
      mouse_event(0x0002, 0, 0, 0, UIntPtr.Zero);
      System.Threading.Thread.Sleep(45);
      mouse_event(0x0004, 0, 0, 0, UIntPtr.Zero);
      System.Threading.Thread.Sleep(90);
    }
  }
}
"@
[void][PV]::SetProcessDPIAware()
function Esperar-Ventana($proc) {
  $h = [IntPtr]::Zero
  for ($i = 0; $i -lt 80 -and $h -eq [IntPtr]::Zero; $i++) {
    Start-Sleep -Milliseconds 150
    $ws = [PV]::Find([uint32]$proc.Id)
    if ($ws.Count -gt 0) { $h = $ws[0] }
  }
  return $h
}
function Captura([IntPtr]$h, [string]$nombre, [int]$x, [int]$y, [int]$ancho, [int]$alto) {
  $bmp = New-Object Drawing.Bitmap $ancho, $alto
  $g = [Drawing.Graphics]::FromImage($bmp)
  $g.CopyFromScreen($x, $y, 0, 0, (New-Object Drawing.Size $ancho, $alto))
  $g.Dispose()
  $bmp.Save((Join-Path $Salida $nombre))
}
function Captura-Print([IntPtr]$h, [string]$nombre) {
  $f = New-Object PV+R; $d = New-Object PV+R
  [void][PV]::GetWindowRect($h, [ref]$f); [void][PV]::DwmGetWindowAttribute($h, 9, [ref]$d, 16)
  $bmp = New-Object Drawing.Bitmap ($f.Rt-$f.L), ($f.B-$f.T)
  $g = [Drawing.Graphics]::FromImage($bmp); $dc = $g.GetHdc(); [void][PV]::PrintWindow($h, $dc, 2); $g.ReleaseHdc($dc); $g.Dispose()
  $crop = $bmp.Clone((New-Object Drawing.Rectangle ($d.L-$f.L), ($d.T-$f.T), ($d.Rt-$d.L), ($d.B-$d.T)), 'Format32bppArgb')
  $crop.Save((Join-Path $Salida $nombre))
}
function Marco([IntPtr]$h) { $d = New-Object PV+R; [void][PV]::DwmGetWindowAttribute($h, 9, [ref]$d, 16); return $d }

$habiaError = $false
function Comprobar([string]$desc, [bool]$ok) {
  if (-not $ok) { $script:habiaError = $true }
  Write-Output ("{0} {1}" -f $(if ($ok) { 'OK  ' } else { 'FALLO' }), $desc)
}

# ---------- 1) maximizar, restaurar, minimizar, cerrar ----------
$p = Start-Process -FilePath $Exe -PassThru
$h = Esperar-Ventana $p
if ($h -eq [IntPtr]::Zero) { 'no apareció la ventana'; exit 1 }
Start-Sleep -Milliseconds 700
if ([PV]::IsZoomed($h)) { [void][PV]::ShowWindow($h, 9); Start-Sleep -Milliseconds 400 }
[void][PV]::SetWindowPos($h, [IntPtr]::Zero, $X, $Y, $Ancho, $Alto, 0x0004)
Start-Sleep -Milliseconds 400
$a = New-Object PV+R; $b = New-Object PV+R
[void][PV]::GetWindowRect($h, [ref]$a); [void][PV]::DwmGetWindowAttribute($h, 9, [ref]$b, 16)
$ew = ($a.Rt-$a.L)-($b.Rt-$b.L); $eh = ($a.B-$a.T)-($b.B-$b.T)
[void][PV]::SetWindowPos($h, [IntPtr]::Zero, $X, $Y, ($Ancho+$ew), ($Alto+$eh), 0x0004)
Start-Sleep -Milliseconds 400
[void][PV]::ShowWindow($h, 5); [void][PV]::BringWindowToTop($h); [void][PV]::Forzar($h)
Start-Sleep -Milliseconds 1500
Captura $h 'v1_inicio.png' $b.L $b.T 1200 760

function Clic-En([IntPtr]$h, [int]$cx, [int]$cy, [int]$veces = 1) {
  [void][PV]::Forzar($h); Start-Sleep -Milliseconds 350
  $m = Marco $h
  [PV]::Clic($m.L + $cx, $m.T + $cy, $veces)
}

# Maximizar (clic en el botón nativo)
Clic-En $h 1130 15; Start-Sleep -Milliseconds 1200
Comprobar 'clic en Maximizar maximiza la ventana' ([PV]::IsZoomed($h))
$max = Marco $h
[void][PV]::Forzar($h); Start-Sleep -Milliseconds 500
Captura $h 'v2_maximizada.png' $max.L $max.T ($max.Rt-$max.L) ($max.B-$max.T)

# Restaurar (mismo botón, ahora en la esquina de la ventana maximizada)
if ([PV]::IsZoomed($h)) {
  $anchoMax = $max.Rt - $max.L
  Clic-En $h ($anchoMax - 70) 15; Start-Sleep -Milliseconds 1000
}
Comprobar 'clic en Restaurar devuelve la ventana a 1200×760' ((-not [PV]::IsZoomed($h)) -and ((Marco $h).Rt - (Marco $h).L) -eq 1200)

# Minimizar
Clic-En $h 1085 15; Start-Sleep -Milliseconds 800
Comprobar 'clic en Minimizar minimiza la ventana' ([PV]::IsIconic($h))
[void][PV]::ShowWindow($h, 9); Start-Sleep -Milliseconds 700

# Cerrar
Clic-En $h 1176 15; Start-Sleep -Milliseconds 1600
$p.Refresh()
Comprobar 'clic en Cerrar cierra la ventana y termina el proceso' ($p.HasExited)
if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force }

# ---------- 2) doble clic en la barra de título maximiza ----------
$p2 = Start-Process -FilePath $Exe -PassThru
$h2 = Esperar-Ventana $p2
if ($h2 -ne [IntPtr]::Zero) {
  Start-Sleep -Milliseconds 900
  if ([PV]::IsZoomed($h2)) { [void][PV]::ShowWindow($h2, 9); Start-Sleep -Milliseconds 400 }
  [void][PV]::SetWindowPos($h2, [IntPtr]::Zero, $X, $Y, $Ancho, $Alto, 0x0004)
  Start-Sleep -Milliseconds 400
  $a = New-Object PV+R; $b = New-Object PV+R
  [void][PV]::GetWindowRect($h2, [ref]$a); [void][PV]::DwmGetWindowAttribute($h2, 9, [ref]$b, 16)
  $ew = ($a.Rt-$a.L)-($b.Rt-$b.L); $eh = ($a.B-$a.T)-($b.B-$b.T)
  [void][PV]::SetWindowPos($h2, [IntPtr]::Zero, $X, $Y, ($Ancho+$ew), ($Alto+$eh), 0x0004)
  Start-Sleep -Milliseconds 400
  [void][PV]::ShowWindow($h2, 5); [void][PV]::BringWindowToTop($h2); [void][PV]::Forzar($h2)
  Start-Sleep -Milliseconds 1200
  Clic-En $h2 650 24 2; Start-Sleep -Milliseconds 1000
  Comprobar 'doble clic en la barra de título maximiza' ([PV]::IsZoomed($h2))
  [void][PV]::PostMessage($h2, 0x10, [IntPtr]::Zero, [IntPtr]::Zero); Start-Sleep -Milliseconds 800
  if (-not $p2.HasExited) { Stop-Process -Id $p2.Id -Force }
} else { Comprobar 'segunda ventana de prueba' $false }

if ($habiaError) { 'CON FALLOS' } else { 'TODO OK' }
