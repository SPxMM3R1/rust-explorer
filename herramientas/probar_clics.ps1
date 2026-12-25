param(
  [string]$Exe = "$PSScriptRoot\..\target\debug\explorador.exe",
  [string]$Salida = "$PSScriptRoot\..\capturas",
  [int]$Ancho = 1200,
  [int]$Alto = 760,
  [int]$X = 200,
  [int]$Y = 120,
  [switch]$Keep
)
# Prueba de interacción: abre la app, hace clics reales (ratón) y guarda capturas de cada paso.
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Text; using System.Collections.Generic; using System.Runtime.InteropServices;
public static class Prueba {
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
  public static void Clic(int x, int y, int veces) {
    SetCursorPos(x, y);
    System.Threading.Thread.Sleep(140);
    for (int i = 0; i < veces; i++) {
      mouse_event(0x0002, 0, 0, 0, UIntPtr.Zero);
      System.Threading.Thread.Sleep(50);
      mouse_event(0x0004, 0, 0, 0, UIntPtr.Zero);
      System.Threading.Thread.Sleep(90);
    }
  }
  public static void Rueda(int x, int y, int saltos) {
    SetCursorPos(x, y);
    System.Threading.Thread.Sleep(140);
    mouse_event(0x0800, 0, 0, saltos * 120, UIntPtr.Zero);
  }
}
"@
[void][Prueba]::SetProcessDPIAware()
$cursorIni = New-Object Prueba+P
[void][Prueba]::GetCursorPos([ref]$cursorIni)

$p = Start-Process -FilePath $Exe -PassThru
$h = [IntPtr]::Zero
for ($i = 0; $i -lt 60 -and $h -eq [IntPtr]::Zero; $i++) {
  Start-Sleep -Milliseconds 150
  $ws = [Prueba]::Find([uint32]$p.Id)
  if ($ws.Count -gt 0) { $h = $ws[0] }
}
if ($h -eq [IntPtr]::Zero) { 'no apareció la ventana'; exit 1 }
Start-Sleep -Milliseconds 600
if ([Prueba]::IsZoomed($h)) { [void][Prueba]::ShowWindow($h, 9); Start-Sleep -Milliseconds 400 }
[void][Prueba]::SetWindowPos($h, [IntPtr]::Zero, $X, $Y, $Ancho, $Alto, 0x0004)
Start-Sleep -Milliseconds 400
$a = New-Object Prueba+R; $b = New-Object Prueba+R
[void][Prueba]::GetWindowRect($h, [ref]$a); [void][Prueba]::DwmGetWindowAttribute($h, 9, [ref]$b, 16)
$ew = ($a.Rt-$a.L)-($b.Rt-$b.L); $eh = ($a.B-$a.T)-($b.B-$b.T)
[void][Prueba]::SetWindowPos($h, [IntPtr]::Zero, $X, $Y, ($Ancho+$ew), ($Alto+$eh), 0x0004)
Start-Sleep -Milliseconds 300
[void][Prueba]::ShowWindow($h, 5); [void][Prueba]::BringWindowToTop($h)
[void][Prueba]::Forzar($h)
Start-Sleep -Milliseconds 1500

function Captura([string]$nombre) {
  [void][Prueba]::GetWindowRect($h, [ref]$a); [void][Prueba]::DwmGetWindowAttribute($h, 9, [ref]$b, 16)
  $bmp = New-Object Drawing.Bitmap ($a.Rt-$a.L), ($a.B-$a.T)
  $g = [Drawing.Graphics]::FromImage($bmp); $dc = $g.GetHdc(); [void][Prueba]::PrintWindow($h, $dc, 2); $g.ReleaseHdc($dc); $g.Dispose()
  $crop = $bmp.Clone((New-Object Drawing.Rectangle ($b.L-$a.L), ($b.T-$a.T), ($b.Rt-$b.L), ($b.B-$b.T)), 'Format32bppArgb')
  $crop.Save((Join-Path $Salida $nombre))
}
function Clic-en([int]$cx, [int]$cy, [int]$veces = 1) {
  [void][Prueba]::DwmGetWindowAttribute($h, 9, [ref]$b, 16)
  [Prueba]::Clic($b.L + $cx, $b.T + $cy, $veces)
}

Captura 'paso1_inicio.png'
# 1) Clic en "Descargas" del panel lateral
Clic-en 100 237; Start-Sleep -Milliseconds 1400
Captura 'paso2_descargas.png'
# 2) Clic en "Windows (C:)" del panel lateral
Clic-en 100 541; Start-Sleep -Milliseconds 1400
Captura 'paso3_c.png'
# 3) Doble clic en la primera carpeta de C:\ (fila 1)
Clic-en 300 178 2; Start-Sleep -Milliseconds 1400
Captura 'paso4_dobleclic.png'
# 4) Atrás (flecha de la barra de navegación)
Clic-en 28 64; Start-Sleep -Milliseconds 1400
Captura 'paso5_atras.png'
# 5) Doble clic en la carpeta "Windows" (fila 4 de C:\) y rueda del ratón sobre la lista
Clic-en 300 262 2; Start-Sleep -Milliseconds 1400
Captura 'paso6_windows.png'
[void][Prueba]::DwmGetWindowAttribute($h, 9, [ref]$b, 16)
[Prueba]::Rueda($b.L + 600, $b.T + 400, -4); Start-Sleep -Milliseconds 700
Captura 'paso7_rueda.png'

[void][Prueba]::SetCursorPos($cursorIni.X, $cursorIni.Y)
[void][Prueba]::PostMessage($h, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)
Start-Sleep -Milliseconds 500
if (-not $Keep -and -not $p.HasExited) { Stop-Process -Id $p.Id -Force }
'ok'
