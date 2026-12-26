# RW6's title bar (the 0.8.4 specification's §4, "The title bar in the
# application's scheme"; backlog 4946): the gpui showcase given by
# -Showcase, started with --variant dark (a fixed dark theme) on a runner
# whose system is light. After its window opened, and again after a
# broadcast WM_SETTINGCHANGE "ImmersiveColorSet" (the message on which gpui
# sets the attribute again), it records the window's
# DWMWA_USE_IMMERSIVE_DARK_MODE (DwmGetWindowAttribute), its frame and client
# origin, and the title bar's pixels: a row through its middle, every 4th
# pixel, and a capture. Writes into -Out:
#   title-bar.txt               the system's Personalize values, the commit,
#                               each reading
#   title-bar-<when>.png        the title bar (the frame's top to the client's)
#   screen-<when>.png           the primary display
#   showcase-stdout.txt, showcase-stderr.txt
# Exits 1 when the showcase opened no window within 180 s.
param(
    [Parameter(Mandatory = $true)] [string] $Out,
    [Parameter(Mandatory = $true)] [string] $Showcase,
    [string] $Commit = ''
)

$ErrorActionPreference = 'Continue'
New-Item -ItemType Directory -Force -Path $Out | Out-Null
$Out = (Resolve-Path $Out).Path
$log = Join-Path $Out 'title-bar.txt'
function Note([string] $text) { $text | Tee-Object -FilePath $log -Append | Out-Host }

Add-Type -AssemblyName System.Drawing
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

public static class TitleBar
{
    private const uint WM_SETTINGCHANGE = 0x001A;
    private const uint SMTO_ABORTIFHUNG = 0x2;

    [StructLayout(LayoutKind.Sequential)]
    public struct RECT { public int Left, Top, Right, Bottom; }

    [StructLayout(LayoutKind.Sequential)]
    public struct POINT { public int X, Y; }

    [DllImport("dwmapi.dll", EntryPoint = "DwmGetWindowAttribute")]
    private static extern int GetInt(IntPtr hwnd, int attribute, out int value, int size);

    [DllImport("dwmapi.dll", EntryPoint = "DwmGetWindowAttribute")]
    private static extern int GetRect(IntPtr hwnd, int attribute, out RECT value, int size);

    [DllImport("user32.dll")]
    private static extern bool ClientToScreen(IntPtr hwnd, ref POINT point);

    [DllImport("user32.dll")]
    public static extern bool SetForegroundWindow(IntPtr hwnd);

    [DllImport("user32.dll")]
    public static extern IntPtr GetForegroundWindow();

    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern IntPtr SendMessageTimeout(IntPtr hwnd, uint message, UIntPtr wParam, string lParam, uint flags, uint timeout, out UIntPtr result);

    // DWMWA_USE_IMMERSIVE_DARK_MODE (20): "value 0x.. " or "error 0x..".
    public static string DarkMode(IntPtr hwnd)
    {
        int value;
        int hr = GetInt(hwnd, 20, out value, 4);
        return hr == 0 ? "value " + value : "error 0x" + hr.ToString("X8");
    }

    // DWMWA_EXTENDED_FRAME_BOUNDS (9).
    public static RECT Frame(IntPtr hwnd)
    {
        RECT rect;
        GetRect(hwnd, 9, out rect, Marshal.SizeOf(typeof(RECT)));
        return rect;
    }

    public static POINT ClientOrigin(IntPtr hwnd)
    {
        POINT point = new POINT();
        ClientToScreen(hwnd, ref point);
        return point;
    }

    public static bool Broadcast(string area)
    {
        UIntPtr result;
        return SendMessageTimeout((IntPtr)0xFFFF, WM_SETTINGCHANGE, UIntPtr.Zero, area, SMTO_ABORTIFHUNG, 5000, out result) != IntPtr.Zero;
    }
}
'@

$personalize = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'
foreach ($name in 'AppsUseLightTheme', 'SystemUsesLightTheme') {
    $item = Get-ItemProperty -Path $personalize -Name $name -ErrorAction SilentlyContinue
    Note "$name`: $(if ($null -eq $item) { 'absent' } else { $item.$name })"
}
Note "showcase: $Showcase"
Note "commit: $Commit"
Note "os: $([System.Environment]::OSVersion.VersionString)"

$process = Start-Process -FilePath $Showcase -ArgumentList @('--variant', 'dark') -PassThru `
    -RedirectStandardOutput (Join-Path $Out 'showcase-stdout.txt') -RedirectStandardError (Join-Path $Out 'showcase-stderr.txt')
$deadline = (Get-Date).AddSeconds(180)
$hwnd = [IntPtr]::Zero
while ((Get-Date) -lt $deadline -and -not $process.HasExited) {
    $process.Refresh()
    if ($process.MainWindowHandle -ne [IntPtr]::Zero) { $hwnd = $process.MainWindowHandle; break }
    Start-Sleep -Milliseconds 500
}
if ($hwnd -eq [IntPtr]::Zero) {
    Note "no window within 180 s (exited: $($process.HasExited)$(if ($process.HasExited) { ", exit $($process.ExitCode)" }))"
    if (-not $process.HasExited) { $process.Kill() }
    exit 1
}
Note "window: 0x$($hwnd.ToString('X')) '$($process.MainWindowTitle)'"
Start-Sleep -Seconds 5

function Read-TitleBar([string] $when) {
    [void][TitleBar]::SetForegroundWindow($hwnd)
    Start-Sleep -Seconds 2
    $frame = [TitleBar]::Frame($hwnd)
    $origin = [TitleBar]::ClientOrigin($hwnd)
    Note "${when}: foreground is the showcase $([TitleBar]::GetForegroundWindow() -eq $hwnd)"
    Note "${when}: DWMWA_USE_IMMERSIVE_DARK_MODE $([TitleBar]::DarkMode($hwnd))"
    Note "${when}: frame $($frame.Left),$($frame.Top) to $($frame.Right),$($frame.Bottom); client origin $($origin.X),$($origin.Y)"
    $width = [Math]::Max(1, $frame.Right - $frame.Left)
    $height = [Math]::Max(1, $origin.Y - $frame.Top)
    $shot = New-Object System.Drawing.Bitmap ([Math]::Max($frame.Right, 1)), ([Math]::Max($frame.Bottom, 1))
    $graphics = [System.Drawing.Graphics]::FromImage($shot)
    $graphics.CopyFromScreen(0, 0, 0, 0, $shot.Size)
    $graphics.Dispose()
    $shot.Save((Join-Path $Out "screen-$when.png"), [System.Drawing.Imaging.ImageFormat]::Png)
    $crop = New-Object System.Drawing.Rectangle ([Math]::Max(0, $frame.Left)), ([Math]::Max(0, $frame.Top)), $width, $height
    $bar = $shot.Clone($crop, $shot.PixelFormat)
    $bar.Save((Join-Path $Out "title-bar-$when.png"), [System.Drawing.Imaging.ImageFormat]::Png)
    $y = [Math]::Floor($height / 2)
    $row = for ($x = 0; $x -lt $width; $x += 4) { $c = $bar.GetPixel($x, $y); '{0}:#{1:x2}{2:x2}{3:x2}' -f $x, $c.R, $c.G, $c.B }
    Note "${when}: title bar row y $y of $height (every 4th pixel from the frame's left): $($row -join ' ')"
    $bar.Dispose()
    $shot.Dispose()
}

Read-TitleBar 'opened'
Note "broadcast ImmersiveColorSet: $([TitleBar]::Broadcast('ImmersiveColorSet'))"
Start-Sleep -Seconds 3
Read-TitleBar 'after_broadcast'
if (-not $process.HasExited) { $process.Kill() }
exit 0
