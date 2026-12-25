# oculto.ps1 — utilidades para probar Rust Explorer EN SEGUNDO PLANO sin mostrar la ventana
# ni tocar el ratón/teclado real del usuario.
#
# Cómo funciona:
#  - La ventana se abre FUERA DE PANTALLA y con estilo WS_EX_TOOLWINDOW (no sale en la barra
#    de tareas ni en Alt+Tab); nunca se pone en primer plano.
#  - Los clics, la rueda y las teclas se envían con PostMessage a la ventana (WM_MOUSEMOVE,
#    WM_LBUTTONDOWN/UP, WM_RBUTTONDOWN/UP, WM_MOUSEWHEEL, WM_KEYDOWN/UP). El estado de los
#    modificadores (Ctrl/Mayús/Alt) se simula con SetKeyboardState en la cola de entrada
#    compartida con el hilo de la app mediante AttachThreadInput (GPUI consulta GetKeyState).
#  - Las capturas se hacen con PrintWindow(PW_RENDERFULLCONTENT), que funciona con la ventana
#    oculta.
#
# Uso:  . "$PSScriptRoot\oculto.ps1"
Add-Type -AssemblyName System.Drawing
if (-not ("Oculta" -as [type])) {
Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
using System.Threading;

public static class Oculta {
  public delegate bool EP(IntPtr h, IntPtr l);
  [StructLayout(LayoutKind.Sequential)] public struct R { public int L, T, Rt, B; }
  [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }

  [DllImport("user32.dll")] public static extern bool EnumWindows(EP p, IntPtr l);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
  [DllImport("kernel32.dll")] public static extern uint GetCurrentThreadId();
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr a, int x, int y, int w, int t, uint f);
  [DllImport("user32.dll", EntryPoint = "GetWindowLongPtrW")] public static extern IntPtr GetWindowLongPtr(IntPtr h, int i);
  [DllImport("user32.dll", EntryPoint = "SetWindowLongPtrW")] public static extern IntPtr SetWindowLongPtr(IntPtr h, int i, IntPtr v);
  [DllImport("user32.dll")] public static extern bool AttachThreadInput(uint a, uint b, bool attach);
  [DllImport("user32.dll")] public static extern bool GetKeyboardState(byte[] s);
  [DllImport("user32.dll")] public static extern bool SetKeyboardState(byte[] s);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h, int a, out R r, int s);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool ScreenToClient(IntPtr h, ref POINT p);
  [DllImport("user32.dll")] public static extern uint MapVirtualKeyW(uint code, uint mapType);
  [DllImport("user32.dll")] public static extern short VkKeyScanW(char ch);
  [DllImport("user32.dll")] public static extern int GetSystemMetrics(int i);

  public static IntPtr H = IntPtr.Zero;
  public static uint TidApp = 0;
  public static uint TidYo = 0;
  public static R Marco;

  public static List<IntPtr> Buscar(uint pid) {
    var l = new List<IntPtr>();
    EnumWindows((h, x) => {
      if (!IsWindowVisible(h)) return true;
      uint p; GetWindowThreadProcessId(h, out p);
      if (p != pid) return true;
      R r; GetWindowRect(h, out r);
      if ((r.Rt - r.L) > 100 && (r.B - r.T) > 100) l.Add(h);
      return true;
    }, IntPtr.Zero);
    return l;
  }

  public static void ActualizarMarco() {
    R b;
    DwmGetWindowAttribute(H, 9, out b, 16);
    Marco = b;
  }

  // Pone la ventana fuera de la pantalla visible, sin entrada en la barra de tareas y con el
  // marco visible del tamaño pedido; adjunta la cola de entrada de este hilo a la de la app.
  public static void Preparar(IntPtr h, int ancho, int alto) {
    H = h;
    long ex = GetWindowLongPtr(h, -20).ToInt64();
    SetWindowLongPtr(h, -20, new IntPtr(ex | 0x80)); // WS_EX_TOOLWINDOW
    int x = GetSystemMetrics(76) + GetSystemMetrics(78) + 400; // a la derecha de todo lo virtual
    int y = GetSystemMetrics(77) + 40;
    R a; GetWindowRect(h, out a);
    R b; DwmGetWindowAttribute(h, 9, out b, 16);
    int ew = (a.Rt - a.L) - (b.Rt - b.L);
    int eh = (a.B - a.T) - (b.B - b.T);
    SetWindowPos(h, IntPtr.Zero, x, y, ancho + ew, alto + eh, 0x0004 | 0x0010); // NOZORDER | NOACTIVATE
    Thread.Sleep(400);
    ActualizarMarco();
    uint p;
    TidApp = GetWindowThreadProcessId(h, out p);
    TidYo = GetCurrentThreadId();
    AttachThreadInput(TidYo, TidApp, true);
  }

  public static void Soltar() {
    if (TidYo != 0 && TidApp != 0) AttachThreadInput(TidYo, TidApp, false);
    TidYo = 0; TidApp = 0;
  }

  static void AplicarMods(byte[] e, int mods) {
    if ((mods & 1) != 0) e[0x11] = 0x80; // Ctrl
    if ((mods & 2) != 0) e[0x10] = 0x80; // Mayús
    if ((mods & 4) != 0) e[0x12] = 0x80; // Alt
  }

  static IntPtr Cliente(int cx, int cy) {
    POINT p;
    p.X = Marco.L + cx;
    p.Y = Marco.T + cy;
    ScreenToClient(H, ref p);
    return new IntPtr(unchecked(((p.Y & 0xFFFF) << 16) | (p.X & 0xFFFF)));
  }

  public static void Mover(int cx, int cy) {
    ActualizarMarco();
    PostMessage(H, 0x0200, IntPtr.Zero, Cliente(cx, cy));
  }

  // boton: 0 = izquierdo, 1 = derecho
  public static void Raton(int cx, int cy, int boton, int veces, int mods) {
    ActualizarMarco();
    byte[] orig = new byte[256];
    GetKeyboardState(orig);
    if (mods != 0) {
      byte[] e = (byte[])orig.Clone();
      AplicarMods(e, mods);
      SetKeyboardState(e);
      Thread.Sleep(60);
    }
    IntPtr lp = Cliente(cx, cy);
    PostMessage(H, 0x0200, IntPtr.Zero, lp);
    Thread.Sleep(70);
    uint down = boton == 0 ? 0x0201u : 0x0204u;
    uint up = boton == 0 ? 0x0202u : 0x0205u;
    IntPtr wp = new IntPtr(boton == 0 ? 1 : 2);
    for (int i = 0; i < veces; i++) {
      PostMessage(H, down, wp, lp);
      Thread.Sleep(35);
      PostMessage(H, up, IntPtr.Zero, lp);
      Thread.Sleep(veces > 1 ? 35 : 90);
    }
    if (mods != 0) { Thread.Sleep(40); SetKeyboardState(orig); }
  }

  static bool EsExtendida(byte vk) {
    return vk == 0x21 || vk == 0x22 || vk == 0x23 || vk == 0x24 || vk == 0x25 || vk == 0x26
        || vk == 0x27 || vk == 0x28 || vk == 0x2D || vk == 0x2E;
  }

  public static void PulsarVK(byte vk, int mods, int veces) {
    byte[] orig = new byte[256];
    GetKeyboardState(orig);
    if (mods != 0) {
      byte[] e = (byte[])orig.Clone();
      AplicarMods(e, mods);
      SetKeyboardState(e);
      Thread.Sleep(50);
    }
    uint scan = MapVirtualKeyW(vk, 0);
    long downLp = 1L | ((long)scan << 16) | (EsExtendida(vk) ? (1L << 24) : 0L);
    long upLp = downLp | (1L << 30) | (1L << 31);
    for (int i = 0; i < veces; i++) {
      PostMessage(H, 0x0100, new IntPtr(vk), new IntPtr(downLp));
      Thread.Sleep(30);
      PostMessage(H, 0x0101, new IntPtr(vk), new IntPtr(upLp));
      Thread.Sleep(veces > 1 ? 35 : 70);
    }
    if (mods != 0) { Thread.Sleep(40); SetKeyboardState(orig); }
  }

  // Escribe un carácter según la distribución de teclado activa (VkKeyScanW).
  public static void Escribir(char ch) {
    short r = VkKeyScanW(ch);
    if (r == -1) return;
    byte vk = (byte)(r & 0xFF);
    int sh = (r >> 8) & 0xFF;
    int mods = 0;
    if ((sh & 1) != 0) mods |= 2; // Mayús
    if ((sh & 2) != 0) mods |= 1; // Ctrl
    if ((sh & 4) != 0) mods |= 4; // Alt
    PulsarVK(vk, mods, 1);
  }

  public static void Rueda(int cx, int cy, int saltos) {
    ActualizarMarco();
    int sx = Marco.L + cx;
    int sy = Marco.T + cy;
    IntPtr wp = new IntPtr(unchecked((saltos * 120) << 16));
    IntPtr lp = new IntPtr(unchecked(((sy & 0xFFFF) << 16) | (sx & 0xFFFF)));
    PostMessage(H, 0x020A, wp, lp);
  }

  public static void Capturar(string ruta) {
    ActualizarMarco();
    R a;
    GetWindowRect(H, out a);
    int w = a.Rt - a.L, h = a.B - a.T;
    using (Bitmap bmp = new Bitmap(w, h)) {
      using (Graphics g = Graphics.FromImage(bmp)) {
        IntPtr dc = g.GetHdc();
        PrintWindow(H, dc, 2);
        g.ReleaseHdc(dc);
      }
      R b;
      DwmGetWindowAttribute(H, 9, out b, 16);
      int fw = b.Rt - b.L, fh = b.B - b.T;
      int fx = b.L - a.L, fy = b.T - a.T;
      if (fx < 0) { fw += fx; fx = 0; }
      if (fy < 0) { fh += fy; fy = 0; }
      if (fx + fw > w) fw = w - fx;
      if (fy + fh > h) fh = h - fy;
      using (Bitmap crop = bmp.Clone(new Rectangle(fx, fy, fw, fh), PixelFormat.Format32bppArgb)) {
        crop.Save(ruta, ImageFormat.Png);
      }
    }
  }

  public static void Cerrar() {
    if (H != IntPtr.Zero) PostMessage(H, 0x0010, IntPtr.Zero, IntPtr.Zero);
  }
}
"@
}
[void][Oculta]::SetProcessDPIAware()

$script:SalidaOculta = Join-Path (Split-Path -Parent $PSScriptRoot) "capturas"
$script:OH = [IntPtr]::Zero
$script:OP = $null

function Iniciar-Oculto {
  param(
    [string]$Exe,
    [string]$Ruta = "",
    [string]$Vista = "",
    [string]$Config = "",
    [int]$Ancho = 1200,
    [int]$Alto = 760,
    [int]$Espera = 1500,
    [string]$Salida = ""
  )
  if ($Salida) { $script:SalidaOculta = $Salida }
  $oldRuta = $env:EXPLORADOR_RUTA; $oldVista = $env:EXPLORADOR_VISTA; $oldCfg = $env:EXPLORADOR_CONFIG
  if ($Ruta) { $env:EXPLORADOR_RUTA = $Ruta } else { Remove-Item Env:EXPLORADOR_RUTA -ErrorAction SilentlyContinue }
  if ($Vista) { $env:EXPLORADOR_VISTA = $Vista } else { Remove-Item Env:EXPLORADOR_VISTA -ErrorAction SilentlyContinue }
  if ($Config) { $env:EXPLORADOR_CONFIG = $Config } else { Remove-Item Env:EXPLORADOR_CONFIG -ErrorAction SilentlyContinue }
  $script:OP = Start-Process -FilePath $Exe -PassThru
  $env:EXPLORADOR_RUTA = $oldRuta; $env:EXPLORADOR_VISTA = $oldVista; $env:EXPLORADOR_CONFIG = $oldCfg
  $h = [IntPtr]::Zero
  for ($i = 0; $i -lt 100 -and $h -eq [IntPtr]::Zero; $i++) {
    Start-Sleep -Milliseconds 120
    $ws = [Oculta]::Buscar([uint32]$script:OP.Id)
    if ($ws.Count -gt 0) { $h = $ws[0] }
  }
  if ($h -eq [IntPtr]::Zero) { throw "no apareció la ventana" }
  Start-Sleep -Milliseconds 700
  [Oculta]::Preparar($h, $Ancho, $Alto)
  $script:OH = $h
  Start-Sleep -Milliseconds $Espera
}

function Detener-Oculto {
  [Oculta]::Soltar()
  if ($script:OH -ne [IntPtr]::Zero) {
    [Oculta]::Cerrar()
    Start-Sleep -Milliseconds 700
    $script:OH = [IntPtr]::Zero
  }
  if ($script:OP -and -not $script:OP.HasExited) { Stop-Process -Id $script:OP.Id -Force -ErrorAction SilentlyContinue }
  $script:OP = $null
}

function Foto-Oculto([string]$nombre) {
  [Oculta]::Capturar((Join-Path $script:SalidaOculta $nombre))
}
function Esperar([int]$ms = 300) { Start-Sleep -Milliseconds $ms }
function Mover-Oculto([int]$x, [int]$y) { [Oculta]::Mover($x, $y) }
function Rueda-Oculto([int]$x, [int]$y, [int]$saltos) { [Oculta]::Rueda($x, $y, $saltos) }
function Clic-Oculto {
  param([int]$x, [int]$y, [int]$Veces = 1, [switch]$Derecho, [switch]$Ctrl, [switch]$Shift, [switch]$Alt)
  $mods = 0
  if ($Ctrl) { $mods += 1 }
  if ($Shift) { $mods += 2 }
  if ($Alt) { $mods += 4 }
  [Oculta]::Raton($x, $y, $(if ($Derecho) { 1 } else { 0 }), $Veces, $mods)
}
function Tecla-Oculto {
  param([string]$Tecla, [switch]$Ctrl, [switch]$Shift, [switch]$Alt, [int]$Veces = 1)
  $t = $Tecla.ToLower()
  $vk = 0
  switch ($t) {
    'enter' { $vk = 0x0D } 'return' { $vk = 0x0D } 'escape' { $vk = 0x1B } 'esc' { $vk = 0x1B }
    'backspace' { $vk = 0x08 } 'tab' { $vk = 0x09 } 'space' { $vk = 0x20 }
    'left' { $vk = 0x25 } 'up' { $vk = 0x26 } 'right' { $vk = 0x27 } 'down' { $vk = 0x28 }
    'home' { $vk = 0x24 } 'end' { $vk = 0x23 } 'pageup' { $vk = 0x21 } 'pagedown' { $vk = 0x22 }
    'insert' { $vk = 0x2D } 'delete' { $vk = 0x2E }
    default {
      if ($t -match '^f(\d+)$') { $vk = 0x6F + [int]$Matches[1] }
      elseif ($Tecla.Length -eq 1) { $vk = [int][char]::ToUpper($Tecla[0]) }
      else { throw "tecla desconocida: $Tecla" }
    }
  }
  $mods = 0
  if ($Ctrl) { $mods += 1 }
  if ($Shift) { $mods += 2 }
  if ($Alt) { $mods += 4 }
  [Oculta]::PulsarVK([byte]$vk, $mods, $Veces)
}
function Escribir-Oculto([string]$texto) {
  foreach ($ch in $texto.ToCharArray()) { [Oculta]::Escribir($ch) }
}
