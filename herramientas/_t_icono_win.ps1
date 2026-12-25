Get-Process -Name explorador -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 500
$cfg = Join-Path $env:TEMP "explorador-cfg-ico"
$oldCfg = $env:EXPLORADOR_CONFIG; $env:EXPLORADOR_CONFIG = $cfg
$p = Start-Process -FilePath "D:\Users\SP4MM3R\Documents\Codex\explorador\target\debug\explorador.exe" -PassThru
$env:EXPLORADOR_CONFIG = $oldCfg
Start-Sleep -Seconds 3
Add-Type @"
using System; using System.Runtime.InteropServices;
public static class IcoWin2 {
  public delegate bool EP(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EP p, IntPtr l);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
  [DllImport("user32.dll", EntryPoint="GetClassLongPtrW")] public static extern IntPtr GetClassLongPtr(IntPtr h, int i);
  [DllImport("user32.dll")] public static extern IntPtr SendMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  public struct RECT { public int L,T,R,B; }
  public static IntPtr Ventana(uint pid) { IntPtr res = IntPtr.Zero; EnumWindows((h,x)=>{ if(!IsWindowVisible(h)) return true; uint p; GetWindowThreadProcessId(h,out p); if(p!=pid) return true; RECT r; GetWindowRect(h,out r); if((r.R-r.L) > 100 && (r.B-r.T) > 100) res = h; return true;},IntPtr.Zero); return res; }
}
"@
$h = [IcoWin2]::Ventana([uint32]$p.Id)
"hwnd=$h"
"hIcon clase: $([IcoWin2]::GetClassLongPtr($h, -14))"
"hIconSm clase: $([IcoWin2]::GetClassLongPtr($h, -34))"
"ICON_BIG (WM_GETICON 1): $([IcoWin2]::SendMessage($h, 0x7F, [IntPtr]1, [IntPtr]::Zero))"
"ICON_SMALL (WM_GETICON 0): $([IcoWin2]::SendMessage($h, 0x7F, [IntPtr]0, [IntPtr]::Zero))"
"vivo: $(-not $p.HasExited)"
if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force }
