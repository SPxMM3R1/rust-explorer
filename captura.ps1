param([string]$Out, [string]$Folder, [int]$ProcId = 0, [int]$Ancho = 1200, [int]$Alto = 760, [switch]$Keep)
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Text; using System.Collections.Generic; using System.Runtime.InteropServices;
public static class Cap {
  public delegate bool EP(IntPtr h, IntPtr l);
  [StructLayout(LayoutKind.Sequential)] public struct R { public int L,T,Rt,B; }
  [DllImport("user32.dll")] public static extern bool EnumWindows(EP p, IntPtr l);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c);
  [DllImport("user32.dll")] public static extern bool IsZoomed(IntPtr h);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr a, int x, int y, int w, int t, uint f);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h, int a, out R r, int s);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  public static List<IntPtr> Find(string cls, uint pid) { var l = new List<IntPtr>(); EnumWindows((h,x)=>{ if(!IsWindowVisible(h)) return true; uint p; GetWindowThreadProcessId(h,out p); var s=new StringBuilder(200); GetClassName(h,s,200); if((cls!=null && s.ToString()==cls)||(pid!=0&&p==pid)) l.Add(h); return true;},IntPtr.Zero); return l; }
}
"@
[void][Cap]::SetProcessDPIAware()
if ($ProcId) { $h = [Cap]::Find($null, $ProcId)[0] } else {
  $before = [Cap]::Find('CabinetWClass', 0)
  Start-Process explorer.exe -ArgumentList "/n,`"$Folder`""
  $h = [IntPtr]::Zero
  for ($i=0; $i -lt 40 -and $h -eq [IntPtr]::Zero; $i++) { Start-Sleep -Milliseconds 250; foreach ($x in [Cap]::Find('CabinetWClass',0)) { if ($before -notcontains $x) { $h = $x } } }
  if ($h -eq [IntPtr]::Zero) { 'no se abrio una ventana nueva'; exit 1 }
}
$max = [Cap]::IsZoomed($h); if ($max) { [void][Cap]::ShowWindow($h, 9); Start-Sleep -Milliseconds 500 }
# Marco visible exacto de W x H (descuenta los bordes invisibles)
[void][Cap]::SetWindowPos($h, [IntPtr]::Zero, 200, 120, $Ancho, $Alto, 0x0004)
Start-Sleep -Milliseconds 400
$a = New-Object Cap+R; $b = New-Object Cap+R
[void][Cap]::GetWindowRect($h, [ref]$a); [void][Cap]::DwmGetWindowAttribute($h, 9, [ref]$b, 16)
$ew = ($a.Rt-$a.L)-($b.Rt-$b.L); $eh = ($a.B-$a.T)-($b.B-$b.T)
[void][Cap]::SetWindowPos($h, [IntPtr]::Zero, 200, 120, ($Ancho+$ew), ($Alto+$eh), 0x0004)
[void][Cap]::SetForegroundWindow($h); Start-Sleep -Milliseconds 2500
[void][Cap]::GetWindowRect($h, [ref]$a); [void][Cap]::DwmGetWindowAttribute($h, 9, [ref]$b, 16)
$bmp = New-Object Drawing.Bitmap ($a.Rt-$a.L), ($a.B-$a.T)
$g = [Drawing.Graphics]::FromImage($bmp); $dc = $g.GetHdc(); $ok = [Cap]::PrintWindow($h, $dc, 2); $g.ReleaseHdc($dc)
$crop = $bmp.Clone((New-Object Drawing.Rectangle ($b.L-$a.L), ($b.T-$a.T), ($b.Rt-$b.L), ($b.B-$b.T)), 'Format32bppArgb')
$crop.Save($Out); "ok=$ok marco=$($b.Rt-$b.L)x$($b.B-$b.T) ventana=$($a.Rt-$a.L)x$($a.B-$a.T) hwnd=$h"
if (-not $Keep) { if ($max) { [void][Cap]::ShowWindow($h, 3); Start-Sleep -Milliseconds 400 } [void][Cap]::PostMessage($h, 0x10, [IntPtr]::Zero, [IntPtr]::Zero) }
