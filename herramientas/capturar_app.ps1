param(
  [string]$Exe = "$PSScriptRoot\..\target\debug\explorador.exe",
  [string]$Out = "$PSScriptRoot\..\capturas\mia.png",
  [int]$Ancho = 1200,
  [int]$Alto = 760,
  [int]$X = 200,
  [int]$Y = 120,
  [switch]$Screen,
  [switch]$Keep,
  [string]$Ruta = "C:\Windows",
  [string]$Vista = "detalles"
)
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Text; using System.Collections.Generic; using System.Runtime.InteropServices;
public static class CapApp {
  public delegate bool EP(IntPtr h, IntPtr l);
  [StructLayout(LayoutKind.Sequential)] public struct R { public int L,T,Rt,B; }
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
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h, int a, out R r, int s);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  public static List<IntPtr> Find(uint pid) {
    var l = new List<IntPtr>();
    EnumWindows((h,x)=>{ if(!IsWindowVisible(h)) return true; uint p; GetWindowThreadProcessId(h,out p); if(p!=pid) return true; R r; GetWindowRect(h,out r); if((r.Rt-r.L) > 100 && (r.B-r.T) > 100) l.Add(h); return true;},IntPtr.Zero);
    return l;
  }
  public static bool ForzarPrimerPlano(IntPtr h) {
    keybd_event(0x12,0,0,UIntPtr.Zero);
    bool r = SetForegroundWindow(h);
    keybd_event(0x12,0,2,UIntPtr.Zero);
    return r;
  }
}
"@
[void][CapApp]::SetProcessDPIAware()

# La app arranca por defecto en "Este equipo" con vista "Iconos"; para la captura de
# referencia se abre C:\Windows en Detalles con una configuración aislada.
$cfg = Join-Path $env:TEMP "explorador-cfg-captura"
if (Test-Path $cfg) { Remove-Item -Recurse -Force $cfg -ErrorAction SilentlyContinue }
$oldRuta = $env:EXPLORADOR_RUTA; $oldVista = $env:EXPLORADOR_VISTA; $oldCfg = $env:EXPLORADOR_CONFIG
$env:EXPLORADOR_RUTA = $Ruta; $env:EXPLORADOR_VISTA = $Vista; $env:EXPLORADOR_CONFIG = $cfg
$p = Start-Process -FilePath $Exe -PassThru
$env:EXPLORADOR_RUTA = $oldRuta; $env:EXPLORADOR_VISTA = $oldVista; $env:EXPLORADOR_CONFIG = $oldCfg
$h = [IntPtr]::Zero
for ($i = 0; $i -lt 60 -and $h -eq [IntPtr]::Zero; $i++) {
  Start-Sleep -Milliseconds 150
  $ws = [CapApp]::Find([uint32]$p.Id)
  if ($ws.Count -gt 0) { $h = $ws[0] }
}
if ($h -eq [IntPtr]::Zero) { 'no apareció la ventana'; exit 1 }
Start-Sleep -Milliseconds 600

if ([CapApp]::IsZoomed($h)) { [void][CapApp]::ShowWindow($h, 9); Start-Sleep -Milliseconds 400 }

# Marco visible exacto de Ancho x Alto (descuenta los bordes invisibles)
[void][CapApp]::SetWindowPos($h, [IntPtr]::Zero, $X, $Y, $Ancho, $Alto, 0x0004)
Start-Sleep -Milliseconds 400
$a = New-Object CapApp+R; $b = New-Object CapApp+R
[void][CapApp]::GetWindowRect($h, [ref]$a); [void][CapApp]::DwmGetWindowAttribute($h, 9, [ref]$b, 16)
$ew = ($a.Rt-$a.L)-($b.Rt-$b.L); $eh = ($a.B-$a.T)-($b.B-$b.T)
[void][CapApp]::SetWindowPos($h, [IntPtr]::Zero, $X, $Y, ($Ancho+$ew), ($Alto+$eh), 0x0004)
Start-Sleep -Milliseconds 300

# Traer al frente (truco de la tecla Alt para que Windows permita robar el foco)
[void][CapApp]::ShowWindow($h, 5)
[void][CapApp]::BringWindowToTop($h)
$okFg = [CapApp]::ForzarPrimerPlano($h)
Start-Sleep -Milliseconds 1800
$fg = [CapApp]::GetForegroundWindow()

[void][CapApp]::GetWindowRect($h, [ref]$a); [void][CapApp]::DwmGetWindowAttribute($h, 9, [ref]$b, 16)
if ($Screen) {
  $bmp = New-Object Drawing.Bitmap $Ancho, $Alto
  $g = [Drawing.Graphics]::FromImage($bmp)
  $g.CopyFromScreen($b.L, $b.T, 0, 0, (New-Object Drawing.Size $Ancho, $Alto))
  $g.Dispose()
  $bmp.Save($Out)
  "captura de pantalla guardada $Out  okFg=$okFg fg=$($fg -eq $h)"
} else {
  $bmp = New-Object Drawing.Bitmap ($a.Rt-$a.L), ($a.B-$a.T)
  $g = [Drawing.Graphics]::FromImage($bmp); $dc = $g.GetHdc(); $ok = [CapApp]::PrintWindow($h, $dc, 2); $g.ReleaseHdc($dc); $g.Dispose()
  $crop = $bmp.Clone((New-Object Drawing.Rectangle ($b.L-$a.L), ($b.T-$a.T), ($b.Rt-$b.L), ($b.B-$b.T)), 'Format32bppArgb')
  $crop.Save($Out)
  "ok=$ok marco=$($b.Rt-$b.L)x$($b.B-$b.T) ventana=$($a.Rt-$a.L)x$($a.B-$a.T) okFg=$okFg fg=$($fg -eq $h)"
}
[void][CapApp]::PostMessage($h, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)
Start-Sleep -Milliseconds 500
if (-not $Keep -and -not $p.HasExited) { Stop-Process -Id $p.Id -Force }
