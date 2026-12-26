# RW6 live (the 0.8.4 Windows specification's §7; backlog 277, 1041):
# whether a settings change made while a program runs reaches it, and how
# fast. Starts live-listener.ps1 (a hidden top-level window and a
# message-only window logging every message) and the core lane's probe_live
# (`watch`: native_theme::watch::on_theme_change, each callback stamped),
# then makes these changes one after another, each stamped with the Unix
# time in ms before and after the call, and restores each:
#   message_font     NONCLIENTMETRICS lfMessageFont.lfHeight 4 px larger
#                    (SPI_SETNONCLIENTMETRICS, SPIF_UPDATEINIFILE |
#                    SPIF_SENDCHANGE)
#   icon_title_font  the icon title font (SPI_SETICONTITLELOGFONT, the font
#                    gpui's ".SystemUIFont" names) 4 px larger, the same flags
#   high_contrast    SPI_SETHIGHCONTRAST on with the image's default scheme,
#                    then off, the same flags
#   caret            SetCaretBlinkTime to 800 ms, then back (no flag: the
#                    call has none)
#   dark             Personalize AppsUseLightTheme 0 and the
#                    WM_SETTINGCHANGE "ImmersiveColorSet" broadcast, then back
#   animations       SPI_SETCLIENTAREAANIMATION off, then back, the same flags
#   transparency     Personalize EnableTransparency 0 and the broadcast, then
#                    back
# Writes into -Out: changes.txt (the stamped steps and read-backs),
# listener.txt, watch.txt, and each process's stdout and stderr.
param(
    [Parameter(Mandatory = $true)] [string] $Out,
    [Parameter(Mandatory = $true)] [string] $Probe
)

$ErrorActionPreference = 'Continue'
New-Item -ItemType Directory -Force -Path $Out | Out-Null
$Out = (Resolve-Path $Out).Path
$changes = Join-Path $Out 'changes.txt'
function Now { [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds() }
function Step([string] $text) { "$(Now) $text" | Tee-Object -FilePath $changes -Append | Out-Host }

Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

public static class LiveSettings
{
    private const uint SPI_GETNONCLIENTMETRICS = 0x0029;
    private const uint SPI_SETNONCLIENTMETRICS = 0x002A;
    private const uint SPI_GETICONTITLELOGFONT = 0x001F;
    private const uint SPI_SETICONTITLELOGFONT = 0x0022;
    private const uint SPI_GETHIGHCONTRAST = 0x0042;
    private const uint SPI_SETHIGHCONTRAST = 0x0043;
    private const uint SPI_GETCLIENTAREAANIMATION = 0x1042;
    private const uint SPI_SETCLIENTAREAANIMATION = 0x1043;
    private const uint HCF_HIGHCONTRASTON = 0x1;
    private const uint SPIF_UPDATEINIFILE = 0x1;
    private const uint SPIF_SENDCHANGE = 0x2;
    private const uint WM_SETTINGCHANGE = 0x001A;
    private const uint SMTO_ABORTIFHUNG = 0x2;
    // NONCLIENTMETRICSW with iPaddedBorderWidth: 504 bytes; lfMessageFont
    // starts at byte 408 (cbSize, five ints, lfCaptionFont, two ints,
    // lfSmCaptionFont, two ints, lfMenuFont, lfStatusFont); a LOGFONTW is 92
    // bytes, its lfHeight the first int and lfFaceName at byte 28.
    private const int MetricsSize = 504;
    private const int MessageFont = 408;
    private const int LogFontSize = 92;
    private const int FaceName = 28;

    [StructLayout(LayoutKind.Sequential)]
    private struct HIGHCONTRAST
    {
        public uint cbSize;
        public uint dwFlags;
        public IntPtr lpszDefaultScheme;
    }

    [DllImport("user32.dll", EntryPoint = "SystemParametersInfoW", SetLastError = true)]
    private static extern bool SpiBuffer(uint action, uint param, IntPtr value, uint winIni);

    [DllImport("user32.dll", EntryPoint = "SystemParametersInfoW", SetLastError = true)]
    private static extern bool SpiHighContrast(uint action, uint param, ref HIGHCONTRAST value, uint winIni);

    [DllImport("user32.dll", EntryPoint = "SystemParametersInfoW", SetLastError = true)]
    private static extern bool SpiGetInt(uint action, uint param, out int value, uint winIni);

    [DllImport("user32.dll")]
    private static extern uint GetCaretBlinkTime();

    [DllImport("user32.dll", SetLastError = true)]
    private static extern bool SetCaretBlinkTime(uint milliseconds);

    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern IntPtr SendMessageTimeout(IntPtr hwnd, uint message, UIntPtr wParam, string lParam, uint flags, uint timeout, out UIntPtr result);

    private static string Font(IntPtr buffer, int offset)
    {
        return "height " + Marshal.ReadInt32(buffer, offset) + " face '" + Marshal.PtrToStringUni(IntPtr.Add(buffer, offset + FaceName)) + "'";
    }

    // The message font as "height <h> face '<name>'".
    public static string MessageFontText()
    {
        IntPtr buffer = Marshal.AllocHGlobal(MetricsSize);
        try
        {
            Marshal.WriteInt32(buffer, 0, MetricsSize);
            if (!SpiBuffer(SPI_GETNONCLIENTMETRICS, MetricsSize, buffer, 0))
            {
                return "error " + Marshal.GetLastWin32Error();
            }
            return Font(buffer, MessageFont);
        }
        finally
        {
            Marshal.FreeHGlobal(buffer);
        }
    }

    // Sets the message font's lfHeight, the rest as it is.
    public static bool SetMessageFontHeight(int height)
    {
        IntPtr buffer = Marshal.AllocHGlobal(MetricsSize);
        try
        {
            Marshal.WriteInt32(buffer, 0, MetricsSize);
            if (!SpiBuffer(SPI_GETNONCLIENTMETRICS, MetricsSize, buffer, 0))
            {
                return false;
            }
            Marshal.WriteInt32(buffer, MessageFont, height);
            return SpiBuffer(SPI_SETNONCLIENTMETRICS, MetricsSize, buffer, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE);
        }
        finally
        {
            Marshal.FreeHGlobal(buffer);
        }
    }

    public static int MessageFontHeight()
    {
        IntPtr buffer = Marshal.AllocHGlobal(MetricsSize);
        try
        {
            Marshal.WriteInt32(buffer, 0, MetricsSize);
            return SpiBuffer(SPI_GETNONCLIENTMETRICS, MetricsSize, buffer, 0) ? Marshal.ReadInt32(buffer, MessageFont) : 0;
        }
        finally
        {
            Marshal.FreeHGlobal(buffer);
        }
    }

    public static string IconTitleFontText()
    {
        IntPtr buffer = Marshal.AllocHGlobal(LogFontSize);
        try
        {
            if (!SpiBuffer(SPI_GETICONTITLELOGFONT, LogFontSize, buffer, 0))
            {
                return "error " + Marshal.GetLastWin32Error();
            }
            return Font(buffer, 0);
        }
        finally
        {
            Marshal.FreeHGlobal(buffer);
        }
    }

    public static int IconTitleFontHeight()
    {
        IntPtr buffer = Marshal.AllocHGlobal(LogFontSize);
        try
        {
            return SpiBuffer(SPI_GETICONTITLELOGFONT, LogFontSize, buffer, 0) ? Marshal.ReadInt32(buffer, 0) : 0;
        }
        finally
        {
            Marshal.FreeHGlobal(buffer);
        }
    }

    public static bool SetIconTitleFontHeight(int height)
    {
        IntPtr buffer = Marshal.AllocHGlobal(LogFontSize);
        try
        {
            if (!SpiBuffer(SPI_GETICONTITLELOGFONT, LogFontSize, buffer, 0))
            {
                return false;
            }
            Marshal.WriteInt32(buffer, 0, height);
            return SpiBuffer(SPI_SETICONTITLELOGFONT, LogFontSize, buffer, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE);
        }
        finally
        {
            Marshal.FreeHGlobal(buffer);
        }
    }

    public static string HighContrast()
    {
        HIGHCONTRAST value = new HIGHCONTRAST();
        value.cbSize = (uint)Marshal.SizeOf(typeof(HIGHCONTRAST));
        if (!SpiHighContrast(SPI_GETHIGHCONTRAST, value.cbSize, ref value, 0))
        {
            return "error " + Marshal.GetLastWin32Error();
        }
        string scheme = value.lpszDefaultScheme == IntPtr.Zero ? "" : Marshal.PtrToStringUni(value.lpszDefaultScheme);
        return ((value.dwFlags & HCF_HIGHCONTRASTON) != 0 ? "on" : "off") + "; flags 0x" + value.dwFlags.ToString("X") + "; scheme " + scheme;
    }

    // High contrast on or off, the image's scheme and other flags kept.
    public static bool SetHighContrast(bool on)
    {
        HIGHCONTRAST value = new HIGHCONTRAST();
        value.cbSize = (uint)Marshal.SizeOf(typeof(HIGHCONTRAST));
        if (!SpiHighContrast(SPI_GETHIGHCONTRAST, value.cbSize, ref value, 0))
        {
            return false;
        }
        value.dwFlags = on ? value.dwFlags | HCF_HIGHCONTRASTON : value.dwFlags & ~HCF_HIGHCONTRASTON;
        return SpiHighContrast(SPI_SETHIGHCONTRAST, value.cbSize, ref value, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE);
    }

    public static uint CaretBlinkTime()
    {
        return GetCaretBlinkTime();
    }

    public static bool SetCaret(uint milliseconds)
    {
        return SetCaretBlinkTime(milliseconds);
    }

    public static string ClientAreaAnimation()
    {
        int value;
        return SpiGetInt(SPI_GETCLIENTAREAANIMATION, 0, out value, 0) ? (value != 0 ? "on" : "off") : "error " + Marshal.GetLastWin32Error();
    }

    public static bool SetClientAreaAnimation(bool on)
    {
        return SpiBuffer(SPI_SETCLIENTAREAANIMATION, 0, on ? (IntPtr)1 : IntPtr.Zero, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE);
    }

    public static bool Broadcast(string area)
    {
        UIntPtr result;
        return SendMessageTimeout((IntPtr)0xFFFF, WM_SETTINGCHANGE, UIntPtr.Zero, area, SMTO_ABORTIFHUNG, 5000, out result) != IntPtr.Zero;
    }
}
'@

$personalize = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'
function Read-Value([string] $path, [string] $name) {
    $item = Get-ItemProperty -Path $path -Name $name -ErrorAction SilentlyContinue
    if ($null -eq $item) { return $null }
    return $item.$name
}
function Show($value) { if ($null -eq $value) { 'absent' } else { "$value" } }

$seconds = 150
$shell = (Get-Process -Id $PID).Path
$listenerFile = Join-Path $Out 'listener.txt'
$watchFile = Join-Path $Out 'watch.txt'
Step "start; shell $shell; probe $Probe"
$listener = Start-Process -FilePath $shell -PassThru `
    -ArgumentList @('-NoProfile', '-NonInteractive', '-File', ('"' + (Join-Path $PSScriptRoot 'live-listener.ps1') + '"'), '-Out', ('"' + $listenerFile + '"'), '-Seconds', "$seconds") `
    -RedirectStandardOutput (Join-Path $Out 'listener-stdout.txt') -RedirectStandardError (Join-Path $Out 'listener-stderr.txt')
$watcher = Start-Process -FilePath $Probe -PassThru `
    -ArgumentList @('watch', "$seconds", ('"' + $watchFile + '"')) `
    -RedirectStandardOutput (Join-Path $Out 'watch-stdout.txt') -RedirectStandardError (Join-Path $Out 'watch-stderr.txt')
$null = $listener.Handle
$null = $watcher.Handle
Step "listener pid $($listener.Id), watcher pid $($watcher.Id)"
Start-Sleep -Seconds 8

$messageHeight = [LiveSettings]::MessageFontHeight()
$iconHeight = [LiveSettings]::IconTitleFontHeight()
$caret = [LiveSettings]::CaretBlinkTime()
$animations = [LiveSettings]::ClientAreaAnimation()
$appsLight = Read-Value $personalize 'AppsUseLightTheme'
$transparency = Read-Value $personalize 'EnableTransparency'
Step "before: message font $([LiveSettings]::MessageFontText()); icon title font $([LiveSettings]::IconTitleFontText()); high contrast $([LiveSettings]::HighContrast()); caret $caret; client-area animation $animations; AppsUseLightTheme $(Show $appsLight); EnableTransparency $(Show $transparency)"

# A larger font: lfHeight is negative for a character height, so 4 px larger
# is 4 further from zero.
function Larger([int] $height) { if ($height -lt 0) { $height - 4 } else { $height + 4 } }

function Change([string] $name, [scriptblock] $do, [scriptblock] $read, [int] $wait = 6) {
    Step "$name call"
    $result = & $do
    Step "$name returned $result; read back $(& $read)"
    Start-Sleep -Seconds $wait
}

try {
    Change 'message_font set' { [LiveSettings]::SetMessageFontHeight((Larger $messageHeight)) } { [LiveSettings]::MessageFontText() }
    Change 'message_font restore' { [LiveSettings]::SetMessageFontHeight($messageHeight) } { [LiveSettings]::MessageFontText() }
    Change 'icon_title_font set' { [LiveSettings]::SetIconTitleFontHeight((Larger $iconHeight)) } { [LiveSettings]::IconTitleFontText() }
    Change 'icon_title_font restore' { [LiveSettings]::SetIconTitleFontHeight($iconHeight) } { [LiveSettings]::IconTitleFontText() }
    if (([LiveSettings]::HighContrast()) -like 'off*') {
        Change 'high_contrast on' { [LiveSettings]::SetHighContrast($true) } { [LiveSettings]::HighContrast() } 15
        Change 'high_contrast off' { [LiveSettings]::SetHighContrast($false) } { [LiveSettings]::HighContrast() } 15
    } else {
        Step 'high_contrast: already on before the change; not changed'
    }
    Change 'caret set 800' { [LiveSettings]::SetCaret(800) } { [LiveSettings]::CaretBlinkTime() }
    Change "caret restore $caret" { [LiveSettings]::SetCaret($caret) } { [LiveSettings]::CaretBlinkTime() }
    Change 'dark set' { Set-ItemProperty -Path $personalize -Name AppsUseLightTheme -Value 0 -Type DWord; [LiveSettings]::Broadcast('ImmersiveColorSet') } { Show (Read-Value $personalize 'AppsUseLightTheme') }
    if ($null -ne $appsLight) {
        Change 'dark restore' { Set-ItemProperty -Path $personalize -Name AppsUseLightTheme -Value $appsLight -Type DWord; [LiveSettings]::Broadcast('ImmersiveColorSet') } { Show (Read-Value $personalize 'AppsUseLightTheme') }
    } else {
        Change 'dark restore (absent before)' { Remove-ItemProperty -Path $personalize -Name AppsUseLightTheme -ErrorAction SilentlyContinue; [LiveSettings]::Broadcast('ImmersiveColorSet') } { Show (Read-Value $personalize 'AppsUseLightTheme') }
    }
    if ($animations -eq 'on' -or $animations -eq 'off') {
        Change 'animations flip' { [LiveSettings]::SetClientAreaAnimation($animations -ne 'on') } { [LiveSettings]::ClientAreaAnimation() }
        Change 'animations restore' { [LiveSettings]::SetClientAreaAnimation($animations -eq 'on') } { [LiveSettings]::ClientAreaAnimation() }
    }
    if ($null -ne $transparency) {
        Change 'transparency flip' { Set-ItemProperty -Path $personalize -Name EnableTransparency -Value ([int](-not [bool]$transparency)) -Type DWord; [LiveSettings]::Broadcast('ImmersiveColorSet') } { Show (Read-Value $personalize 'EnableTransparency') }
        Change 'transparency restore' { Set-ItemProperty -Path $personalize -Name EnableTransparency -Value $transparency -Type DWord; [LiveSettings]::Broadcast('ImmersiveColorSet') } { Show (Read-Value $personalize 'EnableTransparency') }
    } else {
        Step 'transparency: EnableTransparency absent; not changed'
    }
} finally {
    # Every value back, whatever failed above.
    if ([LiveSettings]::MessageFontHeight() -ne $messageHeight) { Step "final restore message font: $([LiveSettings]::SetMessageFontHeight($messageHeight))" }
    if ([LiveSettings]::IconTitleFontHeight() -ne $iconHeight) { Step "final restore icon title font: $([LiveSettings]::SetIconTitleFontHeight($iconHeight))" }
    if ([LiveSettings]::CaretBlinkTime() -ne $caret) { Step "final restore caret: $([LiveSettings]::SetCaret($caret))" }
    Step "after: message font $([LiveSettings]::MessageFontText()); icon title font $([LiveSettings]::IconTitleFontText()); high contrast $([LiveSettings]::HighContrast()); caret $([LiveSettings]::CaretBlinkTime()); client-area animation $([LiveSettings]::ClientAreaAnimation()); AppsUseLightTheme $(Show (Read-Value $personalize 'AppsUseLightTheme')); EnableTransparency $(Show (Read-Value $personalize 'EnableTransparency'))"
}

foreach ($p in @(@{ Name = 'listener'; Process = $listener }, @{ Name = 'watcher'; Process = $watcher })) {
    if ($p.Process.WaitForExit(($seconds + 60) * 1000)) {
        Step "$($p.Name) exit $($p.Process.ExitCode)"
    } else {
        $p.Process.Kill()
        Step "$($p.Name) killed after waiting"
    }
}
