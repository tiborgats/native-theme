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
param([Parameter(Mandatory = $true)] [string] $Out)

$ErrorActionPreference = 'Continue'
New-Item -ItemType Directory -Force -Path $Out | Out-Null
$Out = (Resolve-Path $Out).Path
$log = Join-Path $Out 'run.txt'
function Note([string] $text) { $text | Tee-Object -FilePath $log -Append | Out-Host }

$arch = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') { 'ARM64' } else { 'x64' }
$rid = 'win-' + $arch.ToLowerInvariant()
Note "processor: $env:PROCESSOR_IDENTIFIER ($env:PROCESSOR_ARCHITECTURE)"
Note "os: $([System.Environment]::OSVersion.VersionString)"
Note "dotnet: $(dotnet --version)"

$project = Join-Path $PSScriptRoot 'WinUiHost.csproj'
dotnet build $project -c Release -p:Platform=$arch -r $rid *>&1 | Tee-Object -FilePath (Join-Path $Out 'build.txt')
$build = $LASTEXITCODE
Note "dotnet build ($arch, $rid): exit $build"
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
$sets = @(
    @{ Name = 'L'; Writes = $lightKeys; Args = @('--expect-theme', 'light') },
    @{ Name = 'D'; Writes = $darkKeys; Args = @('--expect-theme', 'dark'); Restart = $true },
    @{ Name = 'D-T'; Writes = $darkKeys + @($noTransparency); Args = @('--expect-theme', 'dark', '--expect-reduced-transparency'); Restart = $true },
    @{ Name = 'L-T'; Writes = $lightKeys + @($noTransparency); Args = @('--expect-theme', 'light', '--expect-reduced-transparency') },
    @{ Name = 'L-M'; Writes = $lightKeys; Args = @('--expect-theme', 'light', '--animations-off') },
    @{ Name = 'L-RTL'; Writes = $lightKeys; Args = @('--expect-theme', 'light', '--rtl') },
    @{ Name = 'HC'; Writes = @(); Args = @('--require-high-contrast'); HighContrast = $true },
    @{ Name = 'L-ACC'; Writes = $accentKeys; Args = @('--expect-theme', 'light', '--require-accent', (Accent-Hex $accentValue)); Restart = $true }
)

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

function Run-Host([string] $dir, [string[]] $arguments, [int] $milliseconds, [string] $label) {
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $process = Start-Process -FilePath $exe.FullName -ArgumentList (@('--out', "`"$dir`"") + $arguments) -PassThru `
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

$failed = $false
$animationsBefore = [HostSettings]::ClientAreaAnimation()
Note "client-area animation before the sets: $animationsBefore"
foreach ($set in $sets) {
    $name = $set.Name
    $setDir = Join-Path $Out $name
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
        New-Item -Path $key.Path -Force -ErrorAction SilentlyContinue | Out-Null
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

    $skip = $false
    $highContrastBefore = $null
    if ($set.HighContrast) {
        $highContrastBefore = [HostSettings]::HighContrast()
        $scheme = [HostSettings]::DefaultScheme()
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

    if (-not $skip) {
        foreach ($n in 1, 2) {
            Watch-Overlays $settings 0
            $ok = Run-Host (Join-Path $setDir "run$n") (@('--set', $name) + $set.Args) 1000000 "$name run$n"
            if (-not $ok) { $failed = $true }
            if (-not $ok -and $name -eq 'L' -and $n -eq 1) { break }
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
    Compare-Runs $setDir $name

    if ($failed -and $name -eq 'L' -and -not (Test-Path (Join-Path $setDir 'run2'))) {
        Note 'set L run1 failed: the other sets are not run'
        break
    }
}

# The text-scale run (WP-reads, U508): the host's text pass alone, with the
# Text size setting (HKCU\Software\Microsoft\Accessibility TextScaleFactor,
# which UISettings.TextScaleFactor reports) at 150 %; the value is restored
# afterwards.
$accessibility = 'HKCU:\Software\Microsoft\Accessibility'
$before = (Get-ItemProperty -Path $accessibility -Name TextScaleFactor -ErrorAction SilentlyContinue).TextScaleFactor
Note "TextScaleFactor before: $(if ($null -eq $before) { 'absent' } else { $before })"
New-Item -Path $accessibility -Force | Out-Null
Set-ItemProperty -Path $accessibility -Name TextScaleFactor -Value 150 -Type DWord
if (-not (Run-Host (Join-Path $Out 'text-scale') @('--text-scale-only') 120000 'text-scale run')) { $failed = $true }
if ($null -eq $before) {
    Remove-ItemProperty -Path $accessibility -Name TextScaleFactor -ErrorAction SilentlyContinue
} else {
    Set-ItemProperty -Path $accessibility -Name TextScaleFactor -Value $before -Type DWord
}

Get-ChildItem -Path $Out -Recurse -File |
    Where-Object { $_.Name -notin @('stdout.txt', 'stderr.txt', 'run.txt', 'sha256.txt', 'build.txt') -and $_.Name -notlike 'processes-*' } |
    ForEach-Object { "$((Get-FileHash -Algorithm SHA256 $_.FullName).Hash.ToLowerInvariant())  $($_.FullName.Substring($Out.Length + 1))" } |
    Set-Content -Path (Join-Path $Out 'sha256.txt')

if ($failed) { exit 1 }
