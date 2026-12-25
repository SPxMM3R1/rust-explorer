param(
  [string]$Exe = "$PSScriptRoot\..\target\debug\explorador.exe",
  [string]$Salida = "$PSScriptRoot\..\capturas",
  [int]$Ancho = 1200,
  [int]$Alto = 760,
  [int]$X = 200,
  [int]$Y = 120
)
# Prueba de selección múltiple: Mayús+clic (rango), Ctrl+clic (alternar), Ctrl+A (todo),
# Mayús+flechas, Ctrl+C de varios elementos y pegado en una carpeta.
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms
Add-Type @"
using System; using System.Collections.Generic; using System.Runtime.InteropServices;
public static class PSel {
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
  [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h, int a, out R r, int s);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint dx, uint dy, int data, UIntPtr extra);
  public static List<IntPtr> Find(uint pid) {
    var l = new List<IntPtr>();
    EnumWindows((h,x)=>{ if(!IsWindowVisible(h)) return true; uint p; GetWindowThreadProcessId(h,out p); if(p!=pid) return true; R r; GetWindowRect(h,out r); if((r.Rt-r.L) > 100 && (r.B-r.T) > 100) l.Add(h); return true;},IntPtr.Zero);
    return l;
  }
  public static void Forzar(IntPtr h) { keybd_event(0x12,0,0,UIntPtr.Zero); SetForegroundWindow(h); keybd_event(0x12,0,2,UIntPtr.Zero); }
  public static void Bajar(byte vk, byte scan) { keybd_event(vk, scan, 0, UIntPtr.Zero); System.Threading.Thread.Sleep(40); }
  public static void Subir(byte vk, byte scan) { keybd_event(vk, scan, 2, UIntPtr.Zero); System.Threading.Thread.Sleep(40); }
  public static void Clic(int x, int y, int veces) {
    SetCursorPos(x-2, y-1); System.Threading.Thread.Sleep(70); SetCursorPos(x, y); System.Threading.Thread.Sleep(160);
    for (int i = 0; i < veces; i++) { mouse_event(2,0,0,0,UIntPtr.Zero); System.Threading.Thread.Sleep(50); mouse_event(4,0,0,0,UIntPtr.Zero); System.Threading.Thread.Sleep(90); }
  }
}
"@
[void][PSel]::SetProcessDPIAware()

$prueba = Join-Path $env:TEMP "explorador-sel"
if (Test-Path $prueba) { Remove-Item -Recurse -Force $prueba }
New-Item -ItemType Directory -Force $prueba | Out-Null
New-Item -ItemType Directory "$prueba\Alfa" | Out-Null
Set-Content "$prueba\aaa.txt" "a"
Set-Content "$prueba\bbb.txt" "b"
Set-Content "$prueba\ccc.txt" "c"
Set-Content "$prueba\ddd.txt" "d"
$cfg = Join-Path $env:TEMP "explorador-cfg-sel"
if (Test-Path $cfg) { Remove-Item -Recurse -Force $cfg -ErrorAction SilentlyContinue }
$oldRuta = $env:EXPLORADOR_RUTA; $oldVista = $env:EXPLORADOR_VISTA; $oldCfg = $env:EXPLORADOR_CONFIG
$env:EXPLORADOR_RUTA = $prueba; $env:EXPLORADOR_VISTA = "detalles"; $env:EXPLORADOR_CONFIG = $cfg
$p = Start-Process -FilePath $Exe -PassThru
$env:EXPLORADOR_RUTA = $oldRuta; $env:EXPLORADOR_VISTA = $oldVista; $env:EXPLORADOR_CONFIG = $oldCfg
$h = [IntPtr]::Zero
for ($i = 0; $i -lt 80 -and $h -eq [IntPtr]::Zero; $i++) { Start-Sleep -Milliseconds 150; $ws = [PSel]::Find([uint32]$p.Id); if ($ws.Count -gt 0) { $h = $ws[0] } }
if ($h -eq [IntPtr]::Zero) { 'no apareció la ventana'; exit 1 }
Start-Sleep -Milliseconds 700
if ([PSel]::IsZoomed($h)) { [void][PSel]::ShowWindow($h, 9); Start-Sleep -Milliseconds 400 }
[void][PSel]::SetWindowPos($h, [IntPtr]::Zero, $X, $Y, $Ancho, $Alto, 0x0004); Start-Sleep -Milliseconds 400
$a = New-Object PSel+R; $b = New-Object PSel+R
[void][PSel]::GetWindowRect($h, [ref]$a); [void][PSel]::DwmGetWindowAttribute($h, 9, [ref]$b, 16)
$ew = ($a.Rt-$a.L)-($b.Rt-$b.L); $eh = ($a.B-$a.T)-($b.B-$b.T)
[void][PSel]::SetWindowPos($h, [IntPtr]::Zero, $X, $Y, ($Ancho+$ew), ($Alto+$eh), 0x0004); Start-Sleep -Milliseconds 400
[void][PSel]::ShowWindow($h, 5); [PSel]::Forzar($h); Start-Sleep -Milliseconds 1500

function Captura([string]$nombre) {
  [void][PSel]::GetWindowRect($h, [ref]$a); [void][PSel]::DwmGetWindowAttribute($h, 9, [ref]$b, 16)
  $bmp = New-Object Drawing.Bitmap ($a.Rt-$a.L), ($a.B-$a.T)
  $g = [Drawing.Graphics]::FromImage($bmp); $dc = $g.GetHdc(); [void][PSel]::PrintWindow($h, $dc, 2); $g.ReleaseHdc($dc); $g.Dispose()
  $crop = $bmp.Clone((New-Object Drawing.Rectangle ($b.L-$a.L), ($b.T-$a.T), ($b.Rt-$b.L), ($b.B-$b.T)), 'Format32bppArgb')
  $crop.Save((Join-Path $Salida $nombre))
  $crop.Dispose(); $bmp.Dispose()
}
function Clic-en([int]$cx, [int]$cy, [int]$veces = 1, [byte]$mod = 0) {
  [PSel]::Forzar($h); Start-Sleep -Milliseconds 200
  [void][PSel]::DwmGetWindowAttribute($h, 9, [ref]$b, 16)
  $scan = if ($mod -eq 0x10) { 0x2A } else { 0x1D }
  if ($mod -ne 0) { [PSel]::Bajar($mod, $scan); Start-Sleep -Milliseconds 250 }
  [PSel]::Clic($b.L + $cx, $b.T + $cy, $veces)
  if ($mod -ne 0) { [PSel]::Subir($mod, $scan); Start-Sleep -Milliseconds 150 }
}
function Teclas([string]$s) { [PSel]::Forzar($h); Start-Sleep -Milliseconds 150; [System.Windows.Forms.SendKeys]::SendWait($s) }
$huboError = $false
function Comprobar([string]$desc, [bool]$ok) {
  if (-not $ok) { $script:huboError = $true }
  Write-Output ("{0} {1}" -f $(if ($ok) { 'OK  ' } else { 'FALLO' }), $desc)
}

# Filas: 1 Alfa (carpeta), 2 aaa, 3 bbb, 4 ccc, 5 ddd  (centros y ~ 179, 207, 235, 263, 291)
# 1) clic normal en aaa; Mayús+clic en ccc → rango aaa..ccc (3 seleccionados)
Clic-en 300 207; Start-Sleep -Milliseconds 350
Clic-en 300 263 1 0x10; Start-Sleep -Milliseconds 450
Captura 's1_rango_shift.png'
# 2) Ctrl+clic en ddd → añade ddd (4 seleccionados)
Clic-en 300 291 1 0x11; Start-Sleep -Milliseconds 450
Captura 's2_ctrl_agrega.png'
# 3) Ctrl+C y pegar en Alfa (doble clic en la fila 1)
Teclas '^c'; Start-Sleep -Milliseconds 400
Clic-en 300 179 2; Start-Sleep -Milliseconds 1300
Teclas '^v'; Start-Sleep -Milliseconds 1600
$copiados = @('aaa.txt','bbb.txt','ccc.txt','ddd.txt') | Where-Object { Test-Path "$prueba\Alfa\$_" }
Comprobar "Ctrl+C copia los 4 elementos seleccionados y Ctrl+V los pega en Alfa ($($copiados.Count)/4)" ($copiados.Count -eq 4)
Captura 's3_pegado_en_alfa.png'
# 4) Dentro de Alfa: Ctrl+A selecciona los 4; Esc limpia
Teclas '^a'; Start-Sleep -Milliseconds 450
Captura 's4_ctrl_a_alfa.png'
Teclas '{ESC}'; Start-Sleep -Milliseconds 450
# 5) Atrás (Alt+Izquierda) → carpeta de prueba (5 elementos, sin selección); Ctrl+A → 5
Teclas '%{LEFT}'; Start-Sleep -Milliseconds 1300
Captura 's5_vuelta_sin_seleccion.png'
Teclas '^a'; Start-Sleep -Milliseconds 450
Captura 's6_ctrl_a_todo.png'
Teclas '{ESC}'; Start-Sleep -Milliseconds 400
# 6) Clic en bbb (fila 3) y Mayús+Dos veces Abajo → bbb..ddd (3 seleccionados)
Clic-en 300 235; Start-Sleep -Milliseconds 350
Teclas '+{DOWN 2}'; Start-Sleep -Milliseconds 500
Captura 's7_shift_flechas.png'

Comprobar 'la app sigue viva al final' (-not $p.HasExited)
[void][PSel]::PostMessage($h, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)
Start-Sleep -Milliseconds 500
if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force }
if ($huboError) { 'CON FALLOS' } else { 'TODO OK' }
