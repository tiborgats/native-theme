# Builds the WinUI host (WinUiHost.csproj, Release, for the runner's
# architecture) with the .NET SDK on PATH, runs it twice under each settings
# set below and once more with the text scaled to 150 %, and checks that each
# set's two runs wrote the same frames.toml and the same PNGs (SHA-256;
# desktop.toml, the other processes' windows, is not compared). The sets
# (probe-passes.md, S), in this order:
#   L       Personalize AppsUseLightTheme = 1, SystemUsesLightTheme = 1
#   D       the same keys = 0, explorer restarted after them; when the host
#           still reads a light system it requests the Dark application
#           theme and records the system-level reads as not settable
#   D-T     D with EnableTransparency = 0 (E109)
#   L-T     L with EnableTransparency = 0
#   L-M     L, the host turning client-area animations off before its window
#           opens and restoring them at exit (--animations-off, E120)
#   L-RTL   L, the host's root FlowDirection RightToLeft (--rtl, G373)
#   HC      high contrast on (SPI_SETHIGHCONTRAST with HCF_HIGHCONTRASTON and
#           the scheme SPI_GETHIGHCONTRAST names); skipped as not settable on
#           the image when the read-back says off
#   L-ACC   L with Explorer\Accent AccentColorMenu and DWM AccentColor set to a
#           value other than the image's, explorer restarted after them and
#           the host started after it; the host records the set as not
#           settable when UISettings' accent is not that value
#           (--require-accent, E27)
# Each set records every value before, the value set and the value read back
# (settings.txt), and restores every value it changed. The host's own read
# back is its frames.toml [settings]. Writes into -Out:
#   build.txt        dotnet build's output
#   <set>/run<N>/    the host's frames.toml, PNGs, CSVs, stdout.txt, stderr.txt
#   <set>/settings.txt  the set's values
#   text-scale/      the host's text pass alone at TextScaleFactor 150
#   run.txt          each step's exit status, the tools' versions, the comparison
#   processes-*.txt  the session's processes before and after the out-of-box
#                    experience's processes are stopped
#   sha256.txt       every output file's SHA-256
# When set L's first run fails, the other sets are not run: they run the same
# host code.
#
# -Plan rw (the 0.8.4 specification's §7, runs RW0 to RW7; Rw.cs) runs in
# place of the sets above, each host run twice:
#   L, D        the RW passes alone (--rw-only), D as above
#   HC-W        high contrast on with the scheme "High Contrast White" (RW2b):
#               every pass; not settable when the host reads another scheme
#   TB-ACC      L with DWM ColorPrevalence = 1 ("Show accent colour on title
#               bars"), explorer restarted after it: the title bar case (RW5)
#   MSD-100     L with MenuShowDelay 100 set (SPI_SETMENUSHOWDELAY, which
#               writes the registry value) before the host starts: the
#               submenu case (RW4c)
#   LANG-<tag>  L with --language <tag>, for ja-JP, ko-KR, zh-CN, ru-RU,
#               el-GR, ar-SA: the language case (RW4a)
# then RW0: the host built again with Windows App SDK 2.7.2 (a copy of this
# folder in the runner's temporary folder, so the 2.5.1 build stays) and run
# with every pass under L and D into rw0-2.7.2/<set>/run<N>/; its build's
# output is build-2.7.2.txt, and a failed build is noted, not run. Before
# the sets and after them, Windows PowerShell's UISettings read of
# AdvancedEffectsEnabled goes to run.txt (RW1d). With -Image windows-2025,
# plan rw is rw2c: set L alone with every pass (RW2c, animations off from the
# image's start). -Plan rw2b runs plan rw's set HC-W alone, -Plan rw5 its set TB-ACC alone; -Plan rw1d
# the effects read with no write before the host, then after set L's.
#
# -Plan rwo (the open items of the RW runs; Rwo.cs) runs, each host run twice:
#   L         the cases dialog_modes and scroll_states (RW1c's and RW2a's
#             causes)
#   D-TB      D, explorer restarted: the cases title_bar and title_bar_dark
#             (the host's window given DWMWA_USE_IMMERSIVE_DARK_MODE 1)
#   TB-ACC-D  D with DWM ColorPrevalence = 1, explorer restarted: the same
#             two cases (RW5 dark)
# -Plan rwo2 runs set L alone with the case scroll_fresh (RW2a's hide from a
# viewer whose indicators have not shown).
# -Plan rw3 runs set L alone with the case dialog_first (why a popup dialog's
# first show draws no transition).
# -Plan rw7 (Rw7.cs: what was still open on 1 January 2027, and the parts of
# RW7 that need no showcase) builds the host with Windows App SDK 2.7.2, the
# release the facts are read at, and runs set L-RW7 with every case of Rw7.cs
# and Rw7Motion.cs;
# then scale.ps1 raises the resolution and runs the case glyphs once at 200 %
# and at the display's largest scale where that is larger, into scale/.
#
# -Plan rw8 (Rw8.cs: what rw7 left open that needs no showcase, and rw7's keys
# again with the host's window checked to be in front) builds the host with
# Windows App SDK 2.7.2 as well and runs, each host run twice:
#   L-RW8       the tree and its arrows, the dialog's dim, the five colours
#               known from xaml alone, and the single cases
#   L-KEYS      every case that types or presses
#   D-RW8       dark: the tree, the dim, the five colours, the menu at rest,
#               and rw7's motions
#   LOC-<tag>   L with the user's regional format set to <tag> (Set-Culture,
#               put back after the set), for en-US, de-DE, hu-HU and da-DK: a
#               number's separators and the letters' search
# then scale.ps1 at 150 and 200 % (and the largest scale where that is
# larger), the host twice at each, into scale/: the tree and the maximized
# title bar; and last set HC-W, high contrast with "High Contrast White": the
# tree, the dim and the menu at rest.
param(
    [Parameter(Mandatory = $true)] [string] $Out,
    [string] $Plan = 'all',
    [string] $Image = ''
)

$ErrorActionPreference = 'Continue'
New-Item -ItemType Directory -Force -Path $Out | Out-Null
$Out = (Resolve-Path $Out).Path
$log = Join-Path $Out 'run.txt'
function Note([string] $text) { $text | Tee-Object -FilePath $log -Append | Out-Host }

if ($Plan -eq 'rw' -and $Image -eq 'windows-2025') { $Plan = 'rw2c' }
if ($Plan -notin @('all', 'rw', 'rw1d', 'rw2b', 'rw2c', 'rw5', 'rwo', 'rwo2', 'rw3', 'rw7', 'rw8')) { Note "unknown plan $Plan"; exit 1 }
Note "plan: $Plan (image '$Image')"

$arch = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') { 'ARM64' } else { 'x64' }
$rid = 'win-' + $arch.ToLowerInvariant()
Note "processor: $env:PROCESSOR_IDENTIFIER ($env:PROCESSOR_ARCHITECTURE)"
Note "os: $([System.Environment]::OSVersion.VersionString)"
Note "dotnet: $(dotnet --version)"

$project = Join-Path $PSScriptRoot 'WinUiHost.csproj'
$sdk = @()
if ($Plan -in @('rw7', 'rw8')) { $sdk = @('-p:HostWindowsAppSDKVersion=2.7.2') }
dotnet build $project -c Release -p:Platform=$arch -r $rid @sdk *>&1 | Tee-Object -FilePath (Join-Path $Out 'build.txt')
$build = $LASTEXITCODE
Note "dotnet build ($arch, $rid$(if ($sdk.Count -gt 0) { ', ' + $sdk[0] })): exit $build"
if ($build -ne 0) { exit $build }

$exe = Get-ChildItem -Path (Join-Path $PSScriptRoot 'bin') -Recurse -Filter 'WinUiHost.exe' | Select-Object -First 1
if ($null -eq $exe) { Note 'no WinUiHost.exe'; exit 1 }
Note "host: $($exe.FullName)"

# The runner's desktop shows the out-of-box experience's privacy page above
# every window, the host's always-on-top window too, which hides it from the
# screen captures and the pointer. Its candidate processes are stopped; the
# Start menu then opens above the host's window, so its host process is
# stopped after them (Windows restarts it without opening the menu).
function Processes([string] $file) {
    Get-Process | Sort-Object Name | Format-Table Name, Id, SessionId, MainWindowTitle -AutoSize |
        Out-String -Width 300 | Set-Content -Path (Join-Path $Out $file)
}
function Stop-Overlays {
    foreach ($name in 'WWAHost', 'UserOOBEBroker', 'CloudExperienceHostBroker', 'StartMenuExperienceHost') {
        $found = @(Get-Process -Name $name -ErrorAction SilentlyContinue)
        if ($found.Count -gt 0) {
            $found | Stop-Process -Force -ErrorAction SilentlyContinue
            Note "stopped $name ($($found.Count))"
        } else {
            Note "no $name"
        }
        Start-Sleep -Seconds 3
    }
    Start-Sleep -Seconds 5
}
Processes 'processes-before.txt'
Stop-Overlays
Processes 'processes-after.txt'

# High contrast through SystemParametersInfo, and the settings broadcast that
# tells running windows a Personalize value changed.
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

public static class HostSettings
{
    private const uint SPI_GETHIGHCONTRAST = 0x0042;
    private const uint SPI_SETHIGHCONTRAST = 0x0043;
    private const uint SPI_GETMENUSHOWDELAY = 0x006A;
    private const uint SPI_SETMENUSHOWDELAY = 0x006B;
    private const uint SPI_GETCLIENTAREAANIMATION = 0x1042;
    private const uint SPI_SETCLIENTAREAANIMATION = 0x1043;
    private const uint HCF_HIGHCONTRASTON = 0x1;
    private const uint SPIF_UPDATEINIFILE = 0x1;
    private const uint SPIF_SENDCHANGE = 0x2;
    private const uint WM_SETTINGCHANGE = 0x001A;
    private const uint SMTO_ABORTIFHUNG = 0x2;

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern IntPtr FindWindow(string className, string windowName);

    [StructLayout(LayoutKind.Sequential)]
    private struct HIGHCONTRAST
    {
        public uint cbSize;
        public uint dwFlags;
        public IntPtr lpszDefaultScheme;
    }

    [DllImport("user32.dll", EntryPoint = "SystemParametersInfoW", SetLastError = true)]
    private static extern bool SystemParametersInfoHighContrast(uint action, uint param, ref HIGHCONTRAST value, uint winIni);

    [DllImport("user32.dll", EntryPoint = "SystemParametersInfoW", SetLastError = true)]
    private static extern bool SystemParametersInfoGet(uint action, uint param, out int value, uint winIni);

    [DllImport("user32.dll", EntryPoint = "SystemParametersInfoW", SetLastError = true)]
    private static extern bool SystemParametersInfoSet(uint action, uint param, IntPtr value, uint winIni);

    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern IntPtr SendMessageTimeout(IntPtr hwnd, uint message, UIntPtr wParam, string lParam, uint flags, uint timeout, out UIntPtr result);

    public static string HighContrast()
    {
        HIGHCONTRAST value = new HIGHCONTRAST();
        value.cbSize = (uint)Marshal.SizeOf(typeof(HIGHCONTRAST));
        if (!SystemParametersInfoHighContrast(SPI_GETHIGHCONTRAST, value.cbSize, ref value, 0))
        {
            return "error " + Marshal.GetLastWin32Error();
        }
        string scheme = value.lpszDefaultScheme == IntPtr.Zero ? "" : Marshal.PtrToStringUni(value.lpszDefaultScheme);
        return ((value.dwFlags & HCF_HIGHCONTRASTON) != 0 ? "on" : "off") + "; flags 0x" + value.dwFlags.ToString("X") + "; scheme " + scheme;
    }

    public static bool HighContrastOn()
    {
        HIGHCONTRAST value = new HIGHCONTRAST();
        value.cbSize = (uint)Marshal.SizeOf(typeof(HIGHCONTRAST));
        return SystemParametersInfoHighContrast(SPI_GETHIGHCONTRAST, value.cbSize, ref value, 0) && (value.dwFlags & HCF_HIGHCONTRASTON) != 0;
    }

    public static string DefaultScheme()
    {
        HIGHCONTRAST value = new HIGHCONTRAST();
        value.cbSize = (uint)Marshal.SizeOf(typeof(HIGHCONTRAST));
        if (!SystemParametersInfoHighContrast(SPI_GETHIGHCONTRAST, value.cbSize, ref value, 0) || value.lpszDefaultScheme == IntPtr.Zero)
        {
            return "";
        }
        return Marshal.PtrToStringUni(value.lpszDefaultScheme);
    }

    // Turns high contrast on or off with `scheme` (none: the system's), the
    // other flags as they are.
    public static bool SetHighContrast(bool on, string scheme)
    {
        HIGHCONTRAST value = new HIGHCONTRAST();
        value.cbSize = (uint)Marshal.SizeOf(typeof(HIGHCONTRAST));
        if (!SystemParametersInfoHighContrast(SPI_GETHIGHCONTRAST, value.cbSize, ref value, 0))
        {
            return false;
        }
        value.dwFlags = on ? value.dwFlags | HCF_HIGHCONTRASTON : value.dwFlags & ~HCF_HIGHCONTRASTON;
        IntPtr text = string.IsNullOrEmpty(scheme) ? IntPtr.Zero : Marshal.StringToHGlobalUni(scheme);
        try
        {
            value.lpszDefaultScheme = text;
            return SystemParametersInfoHighContrast(SPI_SETHIGHCONTRAST, value.cbSize, ref value, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE);
        }
        finally
        {
            if (text != IntPtr.Zero)
            {
                Marshal.FreeHGlobal(text);
            }
        }
    }

    public static string ClientAreaAnimation()
    {
        int value;
        return SystemParametersInfoGet(SPI_GETCLIENTAREAANIMATION, 0, out value, 0) ? (value != 0 ? "on" : "off") : "error " + Marshal.GetLastWin32Error();
    }

    public static bool SetClientAreaAnimation(bool on)
    {
        return SystemParametersInfoSet(SPI_SETCLIENTAREAANIMATION, 0, on ? (IntPtr)1 : IntPtr.Zero, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE);
    }

    // -1 when SPI_GETMENUSHOWDELAY fails.
    public static int MenuShowDelay()
    {
        int value;
        return SystemParametersInfoGet(SPI_GETMENUSHOWDELAY, 0, out value, 0) ? value : -1;
    }

    public static bool SetMenuShowDelay(int milliseconds)
    {
        return SystemParametersInfoSet(SPI_SETMENUSHOWDELAY, (uint)milliseconds, IntPtr.Zero, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE);
    }

    // The shell's taskbar window, there once explorer has started as the shell.
    public static bool TrayWindow()
    {
        return FindWindow("Shell_TrayWnd", null) != IntPtr.Zero;
    }

    public static bool Broadcast(string area)
    {
        UIntPtr result;
        return SendMessageTimeout((IntPtr)0xFFFF, WM_SETTINGCHANGE, UIntPtr.Zero, area, SMTO_ABORTIFHUNG, 5000, out result) != IntPtr.Zero;
    }
}
'@

$personalize = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'
$accentKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Accent'
$dwm = 'HKCU:\Software\Microsoft\Windows\DWM'

function Read-Value([string] $path, [string] $name) {
    $item = Get-ItemProperty -Path $path -Name $name -ErrorAction SilentlyContinue
    if ($null -eq $item) { return $null }
    return $item.$name
}

function Show-Value($value) {
    if ($null -eq $value) { return 'absent' }
    if ($value -is [int]) { return "$value (0x$($value.ToString('X8')))" }
    return "$value"
}

# The accent value as #rrggbb from a DWORD in 0xAABBGGRR order.
function Accent-Hex([int] $value) {
    $bytes = [BitConverter]::GetBytes($value)
    return '#{0:x2}{1:x2}{2:x2}' -f $bytes[0], $bytes[1], $bytes[2]
}

$lightKeys = @(
    @{ Path = $personalize; Name = 'AppsUseLightTheme'; Value = 1 },
    @{ Path = $personalize; Name = 'SystemUsesLightTheme'; Value = 1 }
)
$darkKeys = @(
    @{ Path = $personalize; Name = 'AppsUseLightTheme'; Value = 0 },
    @{ Path = $personalize; Name = 'SystemUsesLightTheme'; Value = 0 }
)
$noTransparency = @{ Path = $personalize; Name = 'EnableTransparency'; Value = 0 }

# A DWORD value as the Int32 the registry provider writes.
function DWord([uint32] $value) { return [BitConverter]::ToInt32([BitConverter]::GetBytes($value), 0) }

# L-ACC's accent, a value other than the image's: #e81123 (0xff2311e8), or
# #107c10 (0xff107c10) when the image's menu accent is the first.
$imageAccent = Read-Value $accentKey 'AccentColorMenu'
$accentValue = DWord 4280488424
if ($null -ne $imageAccent -and [int]$imageAccent -eq $accentValue) { $accentValue = DWord 4279270416 }
$accentKeys = $lightKeys + @(
    @{ Path = $accentKey; Name = 'AccentColorMenu'; Value = $accentValue },
    @{ Path = $dwm; Name = 'AccentColor'; Value = $accentValue }
)

# Args name the read-backs the host checks (--expect-theme, and
# --expect-reduced-transparency, --animations-off, --rtl); a run whose
# read-back differs is marked failed in its frames.toml and exits 1. Restart:
# explorer is restarted after the set's writes and again after their restore,
# as the registry writes alone did not reach UISettings in a host started
# after them (run 51612954134).
$allSets = @(
    @{ Name = 'L'; Writes = $lightKeys; Args = @('--expect-theme', 'light') },
    @{ Name = 'D'; Writes = $darkKeys; Args = @('--expect-theme', 'dark'); Restart = $true },
    @{ Name = 'D-T'; Writes = $darkKeys + @($noTransparency); Args = @('--expect-theme', 'dark', '--expect-reduced-transparency'); Restart = $true },
    @{ Name = 'L-T'; Writes = $lightKeys + @($noTransparency); Args = @('--expect-theme', 'light', '--expect-reduced-transparency') },
    @{ Name = 'L-M'; Writes = $lightKeys; Args = @('--expect-theme', 'light', '--animations-off') },
    @{ Name = 'L-RTL'; Writes = $lightKeys; Args = @('--expect-theme', 'light', '--rtl') },
    @{ Name = 'HC'; Writes = @(); Args = @('--require-high-contrast'); HighContrast = $true },
    @{ Name = 'L-ACC'; Writes = $accentKeys; Args = @('--expect-theme', 'light', '--require-accent', (Accent-Hex $accentValue)); Restart = $true }
)

# Plan rw's sets (the header). HC-W names its scheme, quoted, as
# Start-Process joins the arguments with spaces (run 51932506419 split it);
# MenuShowDelay is set before the host starts and restored after the set.
$whiteScheme = 'High Contrast White'
$rwSets = @(
    @{ Name = 'L'; Writes = $lightKeys; Args = @('--expect-theme', 'light', '--rw-only') },
    @{ Name = 'D'; Writes = $darkKeys; Args = @('--expect-theme', 'dark', '--rw-only'); Restart = $true },
    @{ Name = 'TB-ACC'; Writes = $lightKeys + @(@{ Path = $dwm; Name = 'ColorPrevalence'; Value = 1 }); Args = @('--expect-theme', 'light', '--rw-case', 'title_bar'); Restart = $true },
    @{ Name = 'MSD-100'; Writes = $lightKeys; Args = @('--expect-theme', 'light', '--rw-case', 'submenu'); MenuShowDelay = 100 }
)
foreach ($tag in 'ja-JP', 'ko-KR', 'zh-CN', 'ru-RU', 'el-GR', 'ar-SA') {
    $rwSets += @{ Name = "LANG-$tag"; Writes = $lightKeys; Args = @('--expect-theme', 'light', '--rw-case', 'language', '--language', $tag) }
}
# HC-W comes last, so that no set runs after the contrast theme's toggle:
# in run 51932506419 Windows PowerShell read AdvancedEffectsEnabled True
# before the sets and False after them (which set changed it is not
# established). The DWM values AccentColor and ColorizationColor are absent
# in TB-ACC run alone too (run 51940198031), so HC-W does not remove them.
$rwSets += @{ Name = 'HC-W'; Writes = @(); Args = @('--require-high-contrast', '--require-high-contrast-scheme', ('"' + $whiteScheme + '"')); HighContrast = $true; Scheme = $whiteScheme }
# RW0: every pass at Windows App SDK 2.7.2, under L and D.
$rw0Sets = @(
    @{ Name = 'L'; Writes = $lightKeys; Args = @('--expect-theme', 'light') },
    @{ Name = 'D'; Writes = $darkKeys; Args = @('--expect-theme', 'dark'); Restart = $true }
)
# RW1d's cause: the host's effects read with no write and no broadcast before
# it (E0), then after set L's writes and broadcast (E1). Every job read
# AdvancedEffectsEnabled True before its first set's writes and False after
# its sets (runs 51932506419, 51940198031), and the host starts after them.
$rw1dSets = @(
    @{ Name = 'E0'; Writes = @(); Args = @('--rw-case', 'effects') },
    @{ Name = 'E1'; Writes = $lightKeys; Args = @('--expect-theme', 'light', '--rw-case', 'effects') }
)
# RW2c: every pass under L on windows-2025.
$rw2cSets = @(
    @{ Name = 'L'; Writes = $lightKeys; Args = @('--expect-theme', 'light') }
)
# Plan rwo's sets (the header).
$rwoSets = @(
    @{ Name = 'L'; Writes = $lightKeys; Args = @('--expect-theme', 'light', '--rw-case', 'dialog_modes', '--rw-case', 'scroll_states') },
    @{ Name = 'D-TB'; Writes = $darkKeys; Args = @('--expect-theme', 'dark', '--rw-case', 'title_bar', '--rw-case', 'title_bar_dark'); Restart = $true },
    @{ Name = 'TB-ACC-D'; Writes = $darkKeys + @(@{ Path = $dwm; Name = 'ColorPrevalence'; Value = 1 }); Args = @('--expect-theme', 'dark', '--rw-case', 'title_bar', '--rw-case', 'title_bar_dark'); Restart = $true }
)
$rwo2Sets = @(
    @{ Name = 'L'; Writes = $lightKeys; Args = @('--expect-theme', 'light', '--rw-case', 'scroll_fresh') }
)
$rw3Sets = @(
    @{ Name = 'L'; Writes = $lightKeys; Args = @('--expect-theme', 'light', '--rw-case', 'dialog_first') }
)
# Not named L: a failed case must not keep the scale step from running.
$rw7Args = @('--expect-theme', 'light')
foreach ($case in 'glyphs', 'combo_keys', 'list_keys', 'sidebar_keys', 'dialog_keys', 'ring_return', 'context_press', 'wheel_lines', 'title_bar_maximized', 'calendar_keys', 'theme_times', 'motions') { $rw7Args += @('--rw-case', $case) }
$rw7Sets = @(
    @{ Name = 'L-RW7'; Writes = $lightKeys; Args = $rw7Args }
)
# Plan rw8's sets (the header). A host run has to end within the host's own
# 900 s, so the cases that wait on keys are a set of their own.
function Case-Args([string[]] $cases) { foreach ($case in $cases) { '--rw-case'; $case } }
$rw8Sets = @(
    @{ Name = 'L-RW8'; Writes = $lightKeys; Args = @('--expect-theme', 'light') + @(Case-Args 'tree_glyphs', 'tree', 'dialog_dim', 'xaml_colours', 'menu_rest', 'progress_least', 'both_scroll_bars') },
    @{ Name = 'L-KEYS'; Writes = $lightKeys; Args = @('--expect-theme', 'light') + @(Case-Args 'combo_keys_editable', 'list_keys', 'sidebar_keys', 'dialog_keys', 'ring_return_tab', 'calendar_day_keys', 'menu_keys', 'context_press_empty') },
    @{ Name = 'D-RW8'; Writes = $darkKeys; Args = @('--expect-theme', 'dark') + @(Case-Args 'tree', 'dialog_dim', 'xaml_colours', 'menu_rest', 'motions'); Restart = $true }
)
foreach ($tag in 'en-US', 'de-DE', 'hu-HU', 'da-DK') {
    $rw8Sets += @{ Name = "LOC-$tag"; Writes = $lightKeys; Args = @('--expect-theme', 'light', '--expect-locale', $tag) + @(Case-Args 'number_separators', 'letters'); Culture = $tag }
}
# After the scale step: no measurement follows the contrast theme (above).
$rw8Contrast = @{ Name = 'HC-W'; Writes = @(); Args = @('--require-high-contrast', '--require-high-contrast-scheme', ('"' + $whiteScheme + '"')) + @(Case-Args 'tree', 'dialog_dim', 'menu_rest'); HighContrast = $true; Scheme = $whiteScheme }
$sets = switch ($Plan) { 'rw' { $rwSets } 'rwo' { $rwoSets } 'rwo2' { $rwo2Sets } 'rw3' { $rw3Sets } 'rw7' { $rw7Sets } 'rw8' { $rw8Sets } 'rw2b' { @($rwSets | Where-Object { $_.Name -eq 'HC-W' }) } 'rw5' { @($rwSets | Where-Object { $_.Name -eq 'TB-ACC' }) } 'rw1d' { $rw1dSets } 'rw2c' { $rw2cSets } default { $allSets } }

# The out-of-box page comes back a few seconds after explorer restarts (run
# 51630994831: it covered the host from set D on): its processes are watched
# for the seconds given, at least once, and stopped as they appear.
function Watch-Overlays([string] $settings, [int] $seconds) {
    $start = Get-Date
    do {
        foreach ($name in 'WWAHost', 'UserOOBEBroker', 'CloudExperienceHostBroker') {
            $found = @(Get-Process -Name $name -ErrorAction SilentlyContinue)
            if ($found.Count -gt 0) {
                $found | Stop-Process -Force -ErrorAction SilentlyContinue
                "stopped $name ($($found.Count)) at $([int]((Get-Date) - $start).TotalSeconds) s of the watch" | Add-Content -Path $settings
            }
        }
        Start-Sleep -Milliseconds 500
    } while (((Get-Date) - $start).TotalSeconds -lt $seconds)
}

# Stops explorer and waits until the shell is back (Winlogon restarts it;
# started here when it has not come back after 15 s), then watches for the
# out-of-box page for 60 s and stops the overlays again. Each step goes to
# the set's settings.txt.
function Restart-Explorer([string] $settings) {
    $old = @(Get-Process -Name explorer -ErrorAction SilentlyContinue | ForEach-Object { $_.Id })
    "explorer before the restart: $($old -join ', '); tray window $([HostSettings]::TrayWindow())" | Add-Content -Path $settings
    Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue
    $deadline = (Get-Date).AddSeconds(15)
    while ((Get-Date) -lt $deadline) {
        $now = @(Get-Process -Name explorer -ErrorAction SilentlyContinue | Where-Object { $old -notcontains $_.Id })
        if ($now.Count -gt 0) { break }
        Start-Sleep -Milliseconds 250
    }
    if (@(Get-Process -Name explorer -ErrorAction SilentlyContinue | Where-Object { $old -notcontains $_.Id }).Count -eq 0) {
        Start-Process -FilePath (Join-Path $env:WINDIR 'explorer.exe')
        'explorer had not come back after 15 s: started by run.ps1' | Add-Content -Path $settings
    } else {
        'explorer came back by itself' | Add-Content -Path $settings
    }
    $deadline = (Get-Date).AddSeconds(60)
    while (-not [HostSettings]::TrayWindow() -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 250 }
    $new = @(Get-Process -Name explorer -ErrorAction SilentlyContinue | ForEach-Object { $_.Id })
    "explorer after the restart: $($new -join ', '); tray window $([HostSettings]::TrayWindow())" | Add-Content -Path $settings
    Watch-Overlays $settings 60
    Stop-Overlays
    $windows = @(Get-Process | Where-Object { $_.MainWindowTitle } | ForEach-Object { "$($_.Name) '$($_.MainWindowTitle)'" })
    "windows after the restart: $($windows -join '; ')" | Add-Content -Path $settings
}

function Run-Host([string] $dir, [string[]] $arguments, [int] $milliseconds, [string] $label, [string] $hostExe = $exe.FullName) {
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $process = Start-Process -FilePath $hostExe -ArgumentList (@('--out', "`"$dir`"") + $arguments) -PassThru `
        -RedirectStandardOutput (Join-Path $dir 'stdout.txt') -RedirectStandardError (Join-Path $dir 'stderr.txt')
    $null = $process.Handle
    $ok = $true
    if ($process.WaitForExit($milliseconds)) {
        Note "${label}: exit $($process.ExitCode)"
        if ($process.ExitCode -ne 0) { $ok = $false }
    } else {
        $process.Kill()
        Note "${label}: timed out after $($milliseconds / 1000) s"
        $ok = $false
    }
    $frames = Join-Path $dir 'frames.toml'
    if (-not (Test-Path $frames)) {
        Note "${label}: no frames.toml"
        $ok = $false
    } elseif (-not $ok) {
        # The host's own errors, so the job's log shows what failed.
        Get-Content $frames | Select-String -Pattern '^errors = ' | ForEach-Object { Note "${label}: $($_.Line)" }
    }
    return $ok
}

function Compare-Runs([string] $setDir, [string] $label) {
    $first = Join-Path $setDir 'run1'
    $second = Join-Path $setDir 'run2'
    if (-not (Test-Path $first)) { return }
    foreach ($file in Get-ChildItem -Path $first -File | Where-Object { $_.Name -notin @('stdout.txt', 'stderr.txt', 'desktop.toml') }) {
        $other = Join-Path $second $file.Name
        if (-not (Test-Path $other)) { Note "$label compare $($file.Name): missing in run2"; continue }
        $same = (Get-FileHash -Algorithm SHA256 $file.FullName).Hash -eq (Get-FileHash -Algorithm SHA256 $other).Hash
        Note "$label compare $($file.Name): $(if ($same) { 'identical' } else { 'differs' })"
        if (-not $same -and $file.Extension -eq '.toml') {
            Compare-Object (Get-Content $file.FullName) (Get-Content $other) | Format-Table -AutoSize | Out-String -Width 400 | Tee-Object -FilePath $log -Append
        }
    }
}

# Windows PowerShell's UISettings, a process apart from the host (RW1d).
function Effects-Read([string] $when) {
    $command = '[void][Windows.UI.ViewManagement.UISettings, Windows.UI.ViewManagement, ContentType = WindowsRuntime]; ' +
        '$u = New-Object Windows.UI.ViewManagement.UISettings; ' +
        '"AdvancedEffectsEnabled " + $u.AdvancedEffectsEnabled + "; AnimationsEnabled " + $u.AnimationsEnabled'
    $encoded = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($command))
    $text = (& powershell.exe -NoProfile -NonInteractive -EncodedCommand $encoded 2>&1 | Out-String).Trim()
    Note "Windows PowerShell UISettings $when`: $text (exit $LASTEXITCODE)"
}

# The user's regional format, read and set each in a Windows PowerShell of its
# own: Set-Culture reaches the processes started after it.
function Read-Locale { return (& powershell.exe -NoProfile -NonInteractive -Command '(Get-Culture).Name' 2>&1 | Out-String).Trim() }
function Set-Locale([string] $tag, [string] $settings) {
    $said = (& powershell.exe -NoProfile -NonInteractive -Command "Set-Culture -CultureInfo $tag" 2>&1 | Out-String).Trim()
    "Set-Culture ${tag}: exit $LASTEXITCODE $said; read back $(Read-Locale)" | Add-Content -Path $settings
}

$script:failed = $false
$animationsBefore = [HostSettings]::ClientAreaAnimation()
Note "client-area animation before the sets: $animationsBefore"
if ($Plan -ne 'all') { Effects-Read 'before the sets' }

# One set: its writes, the host twice with $hostExe into $root/<set>/run<N>,
# the restore. True when set L's first run failed (the caller stops).
function Run-Set($set, [string] $hostExe, [string] $root) {
    $name = $set.Name
    $setDir = Join-Path $root $name
    New-Item -ItemType Directory -Force -Path $setDir | Out-Null
    $settings = Join-Path $setDir 'settings.txt'
    "set $name" | Set-Content -Path $settings

    # Every value is read before any is written, so a key named twice is
    # restored to the image's value.
    $saved = @()
    foreach ($key in $set.Writes) {
        if (-not ($saved | Where-Object { $_.Path -eq $key.Path -and $_.Name -eq $key.Name })) {
            $saved += @{ Path = $key.Path; Name = $key.Name; Value = (Read-Value $key.Path $key.Name) }
        }
    }
    foreach ($key in $set.Writes) {
        $before = Read-Value $key.Path $key.Name
        # Only a missing key is made: New-Item -Force on an existing key
        # replaced it with an empty one, which took the key's other values
        # (Personalize's EnableTransparency, DWM's AccentColor and
        # ColorizationColor) away for the rest of the job (run 51941682573:
        # EnableTransparency 1 before set E1's writes, absent after; the
        # host's AdvancedEffectsEnabled true before, false after).
        if (-not (Test-Path -Path $key.Path)) { New-Item -Path $key.Path -ErrorAction SilentlyContinue | Out-Null }
        Set-ItemProperty -Path $key.Path -Name $key.Name -Value $key.Value -Type DWord
        $after = Read-Value $key.Path $key.Name
        "$($key.Path)\$($key.Name): before $(Show-Value $before); set $(Show-Value $key.Value); read back $(Show-Value $after)" |
            Add-Content -Path $settings
    }
    if ($set.Restart) { Restart-Explorer $settings }
    if ($set.Writes.Count -gt 0) {
        "broadcast ImmersiveColorSet: $([HostSettings]::Broadcast('ImmersiveColorSet'))" | Add-Content -Path $settings
        Start-Sleep -Seconds 5
    }

    $menuDelayBefore = $null
    if ($null -ne $set.MenuShowDelay) {
        $menuDelayBefore = [HostSettings]::MenuShowDelay()
        "MenuShowDelay before: $menuDelayBefore (registry $(Show-Value (Read-Value 'HKCU:\Control Panel\Desktop' 'MenuShowDelay')))" | Add-Content -Path $settings
        "SPI_SETMENUSHOWDELAY $($set.MenuShowDelay): $([HostSettings]::SetMenuShowDelay($set.MenuShowDelay))" | Add-Content -Path $settings
        "MenuShowDelay read back: $([HostSettings]::MenuShowDelay()) (registry $(Show-Value (Read-Value 'HKCU:\Control Panel\Desktop' 'MenuShowDelay')))" | Add-Content -Path $settings
    }

    $localeBefore = $null
    if ($null -ne $set.Culture) {
        $localeBefore = Read-Locale
        "regional format before: $localeBefore" | Add-Content -Path $settings
        Set-Locale $set.Culture $settings
    }

    $skip = $false
    $highContrastBefore = $null
    if ($set.HighContrast) {
        $highContrastBefore = [HostSettings]::HighContrast()
        $scheme = if ($set.Scheme) { $set.Scheme } else { [HostSettings]::DefaultScheme() }
        $themes = Join-Path $env:WINDIR 'Resources\Ease of Access Themes'
        $installed = @(Get-ChildItem -Path $themes -Filter '*.theme' -ErrorAction SilentlyContinue | Sort-Object Name | ForEach-Object { $_.Name })
        "installed contrast themes ($themes): $($installed -join ', ')" | Add-Content -Path $settings
        "high contrast before: $highContrastBefore" | Add-Content -Path $settings
        "SPI_SETHIGHCONTRAST on with scheme '$scheme': $([HostSettings]::SetHighContrast($true, $scheme))" | Add-Content -Path $settings
        Start-Sleep -Seconds 10
        $readBack = [HostSettings]::HighContrast()
        "high contrast read back: $readBack" | Add-Content -Path $settings
        if (-not [HostSettings]::HighContrastOn()) {
            "not settable on the image: the read-back says off; the set is skipped" | Add-Content -Path $settings
            Note "${name}: not settable on the image (high contrast read back: $readBack)"
            $skip = $true
        }
    }
    if ($name -eq 'L-ACC') {
        "accent set: $(Accent-Hex $accentValue)" | Add-Content -Path $settings
    }

    $abort = $false
    if (-not $skip) {
        foreach ($n in 1, 2) {
            Watch-Overlays $settings 0
            $ok = Run-Host (Join-Path $setDir "run$n") (@('--set', $name) + $set.Args) 1000000 "$root $name run$n" $hostExe
            if (-not $ok) { $script:failed = $true }
            if (-not $ok -and $name -eq 'L' -and $n -eq 1) { $abort = $true; break }
        }
    }

    if ($set.HighContrast) {
        $restore = -not ($highContrastBefore -like 'on*')
        if ($restore) {
            "SPI_SETHIGHCONTRAST off: $([HostSettings]::SetHighContrast($false, ''))" | Add-Content -Path $settings
            Start-Sleep -Seconds 10
        }
        "high contrast after the restore: $([HostSettings]::HighContrast())" | Add-Content -Path $settings
    }
    if ($null -ne $menuDelayBefore -and $menuDelayBefore -ge 0) {
        "SPI_SETMENUSHOWDELAY $menuDelayBefore (restore): $([HostSettings]::SetMenuShowDelay($menuDelayBefore)); read back $([HostSettings]::MenuShowDelay())" | Add-Content -Path $settings
    }
    if ($null -ne $localeBefore) { Set-Locale $localeBefore $settings }
    foreach ($key in $saved) {
        if ($null -eq $key.Value) {
            Remove-ItemProperty -Path $key.Path -Name $key.Name -ErrorAction SilentlyContinue
        } else {
            Set-ItemProperty -Path $key.Path -Name $key.Name -Value $key.Value -Type DWord
        }
        "$($key.Path)\$($key.Name): restored to $(Show-Value $key.Value), read back $(Show-Value (Read-Value $key.Path $key.Name))" |
            Add-Content -Path $settings
    }
    if ($set.Restart) { Restart-Explorer $settings }
    if ($set.Writes.Count -gt 0) {
        "broadcast ImmersiveColorSet: $([HostSettings]::Broadcast('ImmersiveColorSet'))" | Add-Content -Path $settings
        Start-Sleep -Seconds 5
    }
    $animationsNow = [HostSettings]::ClientAreaAnimation()
    if ($animationsNow -ne $animationsBefore -and ($animationsBefore -eq 'on' -or $animationsBefore -eq 'off')) {
        "client-area animation $animationsNow after the set, restored to ${animationsBefore}: $([HostSettings]::SetClientAreaAnimation($animationsBefore -eq 'on'))" |
            Add-Content -Path $settings
    }
    Get-Content $settings | ForEach-Object { Note "${name}: $_" }
    Compare-Runs $setDir $name | Out-Host
    return $abort
}

foreach ($set in $sets) {
    $abort = @(Run-Set $set $exe.FullName $Out)
    if ($abort.Count -gt 0 -and $abort[-1] -eq $true) {
        Note 'set L run1 failed: the other sets are not run'
        break
    }
    if ($Plan -eq 'rw1d') { Effects-Read "after set $($set.Name) and its restore" }
}

# RW0 (plan rw): the host at Windows App SDK 2.7.2, every pass under L and D.
if ($Plan -eq 'rw') {
    $temp = if ($env:RUNNER_TEMP) { $env:RUNNER_TEMP } else { [System.IO.Path]::GetTempPath() }
    $copy = Join-Path $temp 'winui-host-2.7.2'
    New-Item -ItemType Directory -Force -Path $copy | Out-Null
    Get-ChildItem -Path $PSScriptRoot -File | Copy-Item -Destination $copy -Force
    dotnet build (Join-Path $copy 'WinUiHost.csproj') -c Release -p:Platform=$arch -r $rid -p:HostWindowsAppSDKVersion=2.7.2 *>&1 |
        Tee-Object -FilePath (Join-Path $Out 'build-2.7.2.txt')
    $build272 = $LASTEXITCODE
    Note "RW0 dotnet build at Windows App SDK 2.7.2 ($arch, $rid): exit $build272"
    $exe272 = Get-ChildItem -Path (Join-Path $copy 'bin') -Recurse -Filter 'WinUiHost.exe' -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($build272 -ne 0 -or $null -eq $exe272) {
        Note 'RW0 not run: the 2.7.2 build failed (build-2.7.2.txt)'
    } else {
        Note "RW0 host: $($exe272.FullName)"
        $rw0 = Join-Path $Out 'rw0-2.7.2'
        foreach ($set in $rw0Sets) {
            $abort = @(Run-Set $set $exe272.FullName $rw0)
            if ($abort.Count -gt 0 -and $abort[-1] -eq $true) {
                Note 'RW0 set L run1 failed: set D is not run'
                break
            }
        }
    }
}
# Plan rw7: the glyphs at 200 % or more, with the host built above.
if ($Plan -eq 'rw7') {
    & (Join-Path $PSScriptRoot 'scale.ps1') -Out (Join-Path $Out 'scale') -BuiltHost $exe.FullName -HostArguments @('--rw-case', 'glyphs') -OnlyPercents @(200)
}
# Plan rw8: the tree and the maximized title bar at 150 and 200 %, then the
# contrast theme's set.
if ($Plan -eq 'rw8') {
    & (Join-Path $PSScriptRoot 'scale.ps1') -Out (Join-Path $Out 'scale') -BuiltHost $exe.FullName -HostArguments @(Case-Args 'tree', 'title_bar_maximized') -OnlyPercents @(150, 200) -HostRuns 2
    $null = Run-Set $rw8Contrast $exe.FullName $Out
}
if ($Plan -ne 'all') { Effects-Read 'after the sets' }

# The text-scale run (WP-reads, U508): the host's text pass alone, with the
# Text size setting (HKCU\Software\Microsoft\Accessibility TextScaleFactor,
# which UISettings.TextScaleFactor reports) at 150 %; the value is restored
# afterwards.
if ($Plan -eq 'all') {
$accessibility = 'HKCU:\Software\Microsoft\Accessibility'
$before = (Get-ItemProperty -Path $accessibility -Name TextScaleFactor -ErrorAction SilentlyContinue).TextScaleFactor
Note "TextScaleFactor before: $(if ($null -eq $before) { 'absent' } else { $before })"
if (-not (Test-Path -Path $accessibility)) { New-Item -Path $accessibility | Out-Null }
Set-ItemProperty -Path $accessibility -Name TextScaleFactor -Value 150 -Type DWord
if (-not (Run-Host (Join-Path $Out 'text-scale') @('--text-scale-only') 120000 'text-scale run')) { $script:failed = $true }
if ($null -eq $before) {
    Remove-ItemProperty -Path $accessibility -Name TextScaleFactor -ErrorAction SilentlyContinue
} else {
    Set-ItemProperty -Path $accessibility -Name TextScaleFactor -Value $before -Type DWord
}
}

Get-ChildItem -Path $Out -Recurse -File |
    Where-Object { $_.Name -notin @('stdout.txt', 'stderr.txt', 'run.txt', 'sha256.txt', 'build.txt') -and $_.Name -notlike 'processes-*' } |
    ForEach-Object { "$((Get-FileHash -Algorithm SHA256 $_.FullName).Hash.ToLowerInvariant())  $($_.FullName.Substring($Out.Length + 1))" } |
    Set-Content -Path (Join-Path $Out 'sha256.txt')

if ($script:failed) { exit 1 }
