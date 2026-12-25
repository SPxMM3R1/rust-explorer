param(
  [string]$Exe = "$PSScriptRoot\..\target\debug\explorador.exe",
  [string]$Salida = "$PSScriptRoot\..\capturas",
  [int]$Ancho = 1200,
  [int]$Alto = 760,
  [int]$X = 200,
  [int]$Y = 120
)
# Prueba de estado inicial y memoria de vistas:
#  - al abrir por defecto parte en "Este equipo" con la vista "Iconos";
#  - una carpeta sin vista guardada usa la vista por defecto "Iconos";
#  - al cambiar la vista de una carpeta se guarda en disco y al reabrir la app (o al volver
#    a la carpeta con Atrás) se restaura la vista recordada.
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms
Add-Type @"
using System; using System.Collections.Generic; using System.Runtime.InteropServices;
public static class PEst {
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
  public static void Clic(int x, int y) {
    SetCursorPos(x-2, y-1); System.Threading.Thread.Sleep(70); SetCursorPos(x, y); System.Threading.Thread.Sleep(160);
    mouse_event(2,0,0,0,UIntPtr.Zero); System.Threading.Thread.Sleep(50); mouse_event(4,0,0,0,UIntPtr.Zero);
  }
}
"@
[void][PEst]::SetProcessDPIAware()

$prueba = Join-Path $env:TEMP "explorador-estado"
if (Test-Path $prueba) { Remove-Item -Recurse -Force $prueba }
New-Item -ItemType Directory -Force $prueba | Out-Null
New-Item -ItemType Directory "$prueba\Carpeta" | Out-Null
Set-Content "$prueba\uno.txt" "uno"
Set-Content "$prueba\dos.txt" "dos"
$cfg = Join-Path $env:TEMP "explorador-cfg-estado"
if (Test-Path $cfg) { Remove-Item -Recurse -Force $cfg -ErrorAction SilentlyContinue }
$estado = Join-Path $cfg "estado.txt"

$huboError = $false
function Comprobar([string]$desc, [bool]$ok) {
  if (-not $ok) { $script:huboError = $true }
  Write-Output ("{0} {1}" -f $(if ($ok) { 'OK  ' } else { 'FALLO' }), $desc)
}
$gui = $null
function Abrir([string]$ruta, [string]$vista) {
  $oldRuta = $env:EXPLORADOR_RUTA; $oldVista = $env:EXPLORADOR_VISTA; $oldCfg = $env:EXPLORADOR_CONFIG
  if ($ruta) { $env:EXPLORADOR_RUTA = $ruta } else { Remove-Item Env:EXPLORADOR_RUTA -ErrorAction SilentlyContinue }
  if ($vista) { $env:EXPLORADOR_VISTA = $vista } else { Remove-Item Env:EXPLORADOR_VISTA -ErrorAction SilentlyContinue }
  $env:EXPLORADOR_CONFIG = $cfg
  $script:p = Start-Process -FilePath $Exe -PassThru
  $env:EXPLORADOR_RUTA = $oldRuta; $env:EXPLORADOR_VISTA = $oldVista; $env:EXPLORADOR_CONFIG = $oldCfg
  $script:h = [IntPtr]::Zero
  for ($i = 0; $i -lt 80 -and $script:h -eq [IntPtr]::Zero; $i++) { Start-Sleep -Milliseconds 150; $ws = [PEst]::Find([uint32]$script:p.Id); if ($ws.Count -gt 0) { $script:h = $ws[0] } }
  if ($script:h -eq [IntPtr]::Zero) { 'no apareció la ventana'; exit 1 }
  Start-Sleep -Milliseconds 700
  if ([PEst]::IsZoomed($script:h)) { [void][PEst]::ShowWindow($script:h, 9); Start-Sleep -Milliseconds 400 }
  [void][PEst]::SetWindowPos($script:h, [IntPtr]::Zero, $X, $Y, $Ancho, $Alto, 0x0004); Start-Sleep -Milliseconds 400
  $a = New-Object PEst+R; $b = New-Object PEst+R
  [void][PEst]::GetWindowRect($script:h, [ref]$a); [void][PEst]::DwmGetWindowAttribute($script:h, 9, [ref]$b, 16)
  $ew = ($a.Rt-$a.L)-($b.Rt-$b.L); $eh = ($a.B-$a.T)-($b.B-$b.T)
  [void][PEst]::SetWindowPos($script:h, [IntPtr]::Zero, $X, $Y, ($Ancho+$ew), ($Alto+$eh), 0x0004); Start-Sleep -Milliseconds 400
  [void][PEst]::ShowWindow($script:h, 5); [PEst]::Forzar($script:h); Start-Sleep -Milliseconds 1600
}
function Cerrar() {
  if ($script:h -ne [IntPtr]::Zero) { [void][PEst]::PostMessage($script:h, 0x10, [IntPtr]::Zero, [IntPtr]::Zero); Start-Sleep -Milliseconds 700 }
  if ($script:p -and -not $script:p.HasExited) { Stop-Process -Id $script:p.Id -Force }
  $script:h = [IntPtr]::Zero
}
function Captura([string]$nombre) {
  $a = New-Object PEst+R; $b = New-Object PEst+R
  [void][PEst]::GetWindowRect($script:h, [ref]$a); [void][PEst]::DwmGetWindowAttribute($script:h, 9, [ref]$b, 16)
  $bmp = New-Object Drawing.Bitmap ($a.Rt-$a.L), ($a.B-$a.T)
  $g = [Drawing.Graphics]::FromImage($bmp); $dc = $g.GetHdc(); [void][PEst]::PrintWindow($script:h, $dc, 2); $g.ReleaseHdc($dc); $g.Dispose()
  $crop = $bmp.Clone((New-Object Drawing.Rectangle ($b.L-$a.L), ($b.T-$a.T), ($b.Rt-$b.L), ($b.B-$b.T)), 'Format32bppArgb')
  $crop.Save((Join-Path $Salida $nombre))
  $crop.Dispose(); $bmp.Dispose()
}
function Clic-en([int]$cx, [int]$cy) {
  [PEst]::Forzar($script:h); Start-Sleep -Milliseconds 250
  $b = New-Object PEst+R; [void][PEst]::DwmGetWindowAttribute($script:h, 9, [ref]$b, 16)
  [PEst]::Clic($b.L + $cx, $b.T + $cy)
}
function Ver-Elegir([int]$k) {
  Clic-en 556 113; Start-Sleep -Milliseconds 550
  Clic-en 600 (151 + 32 * $k); Start-Sleep -Milliseconds 1200
}
function Ir-A([string]$ruta) {
  [PEst]::Forzar($script:h); Start-Sleep -Milliseconds 200
  Set-Clipboard -Value $ruta
  [System.Windows.Forms.SendKeys]::SendWait('^l'); Start-Sleep -Milliseconds 350
  [System.Windows.Forms.SendKeys]::SendWait('^v'); Start-Sleep -Milliseconds 300
  [System.Windows.Forms.SendKeys]::SendWait('{ENTER}'); Start-Sleep -Milliseconds 1300
}

# 1) Arranque por defecto (sin variables): "Este equipo" con la vista "Iconos"
Abrir '' ''
Start-Sleep -Milliseconds 1400
Captura 'k1_inicio_este_equipo.png'
Cerrar

# 2) Carpeta de prueba: vista por defecto "Iconos" (mosaicos); cambiar a Detalles y cerrar
Abrir $prueba ''
Captura 'k2_carpeta_default_iconos.png'
Ver-Elegir 5   # Detalles
Captura 'k3_cambiada_detalles.png'
Cerrar
$texto = if (Test-Path $estado) { Get-Content $estado -Raw -Encoding UTF8 } else { '' }
$clave = ($prueba.ToLower() -replace '/', '\').TrimEnd('\')
Comprobar "se guardó la vista de la carpeta (Detalles=5) en estado.txt" ($texto -match ("vista\t" + [regex]::Escape($clave) + "\t5"))

# 3) Reabrir la misma carpeta: debe recordar Detalles; cambiar a Iconos grandes (1)
Abrir $prueba ''
Captura 'k4_reabierta_detalles.png'
Ver-Elegir 1   # Iconos grandes
Captura 'k5_cambiada_grandes.png'
Cerrar
$texto = if (Test-Path $estado) { Get-Content $estado -Raw -Encoding UTF8 } else { '' }
Comprobar "se actualizó a Iconos grandes (1) al cambiar de vista" ($texto -match ("vista\t" + [regex]::Escape($clave) + "\t1"))

# 4) Reabrir: Iconos grandes; ir a C:\Windows (vista por defecto Iconos), volver con Alt+Izquierda
#    y comprobar que la carpeta de prueba sigue en Iconos grandes
Abrir $prueba ''
Captura 'k6_reabierta_grandes.png'
Ir-A 'C:\Windows'
Captura 'k7_windows_default_iconos.png'
[PEst]::Forzar($h); Start-Sleep -Milliseconds 200
[System.Windows.Forms.SendKeys]::SendWait('%{LEFT}'); Start-Sleep -Milliseconds 1400
Captura 'k8_vuelta_grandes.png'
Comprobar 'la app sigue viva al final' (-not $p.HasExited)
Cerrar

if ($huboError) { 'CON FALLOS' } else { 'TODO OK' }
