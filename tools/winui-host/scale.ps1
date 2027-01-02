# RW6's scales (G372; the 0.8.4 Windows specification's §7): whether the
# runner's display scale can be set in the running session, and, where it
# can, the WinUI host's every pass and the core icon loader at 100, 150 and
# 200 %. The scale is set through DisplayConfigSetDeviceInfo with the
# device-info type -4 and read through DisplayConfigGetDeviceInfo with -3
# (DISPLAYCONFIG_DEVICE_INFO_SET_DPI_SCALE / GET_DPI_SCALE, not in the SDK's
# headers: the scale as a step relative to the display's recommended one,
# over the steps 100, 125, 150, 175, 200, 225, 250, 300, 350, 400, 450,
# 500 %); what a per-monitor-aware thread then reads (GetDpiForMonitor
# MDT_EFFECTIVE_DPI, GetDpiForSystem, SM_CXICON at both) is recorded beside
# it. When the display's largest step is under 200 %, the resolution is
# raised first: every mode EnumDisplaySettings lists, largest first, set for
# the session through ChangeDisplaySettingsEx until one offers 200 % (else
# the one with the largest step is kept). The steps measured: 150 and 200,
# and the largest step when it lies between (or is under 150). The host runs
# at each of them; at 100 % (in the mode set) only the icons. At each scale
# that reads back as set:
#   host/        the host (every pass, --set SC-<percent>)
#   icons.txt    probe_live icons (the process DPI-unaware, as built)
#   icons-system-aware.txt  the same with the AppCompat layer
#                "~ HIGHDPIAWARE" on probe_live.exe (system DPI aware),
#                the layer removed after
#   icons-per-monitor.txt   the same from a copy of probe_live.exe with an
#                application manifest embedded by the SDK's mt.exe
#                (dpiAwareness PerMonitorV2, dpiAware true/pm; RW3)
# Each of the three processes' DPI awareness is read once, at 100 %, from a
# `probe_live watch 4` run of it (GetProcessDpiAwareness and
# GetDpiAwarenessContextForProcess on its handle): awareness.txt. With
# -NoHost the host is not run (RW3: its 150 and 200 % runs are in run
# 51989850919).
# Without -Probe the icons and the awareness are not read (run.ps1's plan
# rw7): -BuiltHost names a host already built, -HostArguments are added to
# its own, and -OnlyPercents are the steps measured in place of 150 and 200,
# the display's largest step added where it is above them all, or alone
# where it is below them all. -HostRuns 2 runs the host a second time at each
# step, into host-run2/ (plan rw8).
# The scale and the resolution are put back at the end. Writes scale.txt
# with every step.
param(
    [Parameter(Mandatory = $true)] [string] $Out,
    [string] $Probe = '',
    [switch] $NoHost,
    [string] $BuiltHost = '',
    [string[]] $HostArguments = @(),
    [int[]] $OnlyPercents = @(),
    [int] $HostRuns = 1
)

$ErrorActionPreference = 'Continue'
New-Item -ItemType Directory -Force -Path $Out | Out-Null
$Out = (Resolve-Path $Out).Path
if ($Probe -ne '') { $Probe = (Resolve-Path $Probe).Path }
$log = Join-Path $Out 'scale.txt'
function Note([string] $text) { "$([DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds()) $text" | Tee-Object -FilePath $log -Append | Out-Host }

Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

public static class DisplayScale
{
    [StructLayout(LayoutKind.Sequential)]
    public struct LUID
    {
        public uint LowPart;
        public int HighPart;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct PATH_SOURCE
    {
        public LUID adapterId;
        public uint id;
        public uint modeInfoIdx;
        public uint statusFlags;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct RATIONAL
    {
        public uint numerator;
        public uint denominator;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct PATH_TARGET
    {
        public LUID adapterId;
        public uint id;
        public uint modeInfoIdx;
        public uint outputTechnology;
        public uint rotation;
        public uint scaling;
        public RATIONAL refreshRate;
        public uint scanLineOrdering;
        public int targetAvailable;
        public uint statusFlags;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct PATH_INFO
    {
        public PATH_SOURCE sourceInfo;
        public PATH_TARGET targetInfo;
        public uint flags;
    }

    // DISPLAYCONFIG_MODE_INFO is 64 bytes; only its size matters here.
    [StructLayout(LayoutKind.Sequential, Size = 64)]
    private struct MODE_INFO
    {
        public uint infoType;
        public uint id;
        public LUID adapterId;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct HEADER
    {
        public int type;
        public uint size;
        public LUID adapterId;
        public uint id;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct DPI_GET
    {
        public HEADER header;
        public int minScaleRel;
        public int curScaleRel;
        public int maxScaleRel;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct DPI_SET
    {
        public HEADER header;
        public int scaleRel;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct POINT
    {
        public int x;
        public int y;
    }

    [DllImport("user32.dll")]
    private static extern int GetDisplayConfigBufferSizes(uint flags, out uint paths, out uint modes);

    [DllImport("user32.dll")]
    private static extern int QueryDisplayConfig(uint flags, ref uint paths, [Out] PATH_INFO[] pathArray, ref uint modes, [Out] MODE_INFO[] modeArray, IntPtr topology);

    [DllImport("user32.dll")]
    private static extern int DisplayConfigGetDeviceInfo(ref DPI_GET packet);

    [DllImport("user32.dll")]
    private static extern int DisplayConfigSetDeviceInfo(ref DPI_SET packet);

    [DllImport("user32.dll")]
    private static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);

    [DllImport("user32.dll")]
    private static extern IntPtr MonitorFromPoint(POINT point, uint flags);

    [DllImport("shcore.dll")]
    private static extern int GetDpiForMonitor(IntPtr monitor, int type, out uint x, out uint y);

    [DllImport("user32.dll")]
    private static extern uint GetDpiForSystem();

    [DllImport("user32.dll")]
    private static extern int GetSystemMetricsForDpi(int index, uint dpi);

    [DllImport("user32.dll")]
    private static extern int GetSystemMetrics(int index);

    private static readonly int[] Steps = { 100, 125, 150, 175, 200, 225, 250, 300, 350, 400, 450, 500 };
    private const uint QDC_ONLY_ACTIVE_PATHS = 0x2;
    private const int GET_DPI_SCALE = -3;
    private const int SET_DPI_SCALE = -4;
    private const int SM_CXICON = 11;

    private static string Source(out LUID adapter, out uint id)
    {
        adapter = new LUID();
        id = 0;
        uint pathCount, modeCount;
        int status = GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, out pathCount, out modeCount);
        if (status != 0)
        {
            return "GetDisplayConfigBufferSizes " + status;
        }
        PATH_INFO[] paths = new PATH_INFO[pathCount];
        MODE_INFO[] modes = new MODE_INFO[modeCount];
        status = QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS, ref pathCount, paths, ref modeCount, modes, IntPtr.Zero);
        if (status != 0)
        {
            return "QueryDisplayConfig " + status;
        }
        if (pathCount == 0)
        {
            return "no active path";
        }
        adapter = paths[0].sourceInfo.adapterId;
        id = paths[0].sourceInfo.id;
        return "";
    }

    private static string Read(out int min, out int cur, out int max)
    {
        min = 0;
        cur = 0;
        max = 0;
        LUID adapter;
        uint id;
        string error = Source(out adapter, out id);
        if (error.Length > 0)
        {
            return error;
        }
        DPI_GET packet = new DPI_GET();
        packet.header.type = GET_DPI_SCALE;
        packet.header.size = (uint)Marshal.SizeOf(typeof(DPI_GET));
        packet.header.adapterId = adapter;
        packet.header.id = id;
        int status = DisplayConfigGetDeviceInfo(ref packet);
        if (status != 0)
        {
            return "DisplayConfigGetDeviceInfo " + status;
        }
        min = packet.minScaleRel;
        cur = packet.curScaleRel;
        max = packet.maxScaleRel;
        return "";
    }

    private static int Percent(int recommended, int relative)
    {
        int index = recommended + relative;
        return index >= 0 && index < Steps.Length ? Steps[index] : -1;
    }

    // "relative min/cur/max a/b/c: recommended R %, current C %, largest L %"
    public static string Get()
    {
        int min, cur, max;
        string error = Read(out min, out cur, out max);
        if (error.Length > 0)
        {
            return "error: " + error;
        }
        int recommended = -min;
        return "relative min/cur/max " + min + "/" + cur + "/" + max + ": recommended " + Percent(recommended, 0) + " %, current " + Percent(recommended, cur) + " %, largest " + Percent(recommended, max) + " %";
    }

    public static int Current()
    {
        int min, cur, max;
        return Read(out min, out cur, out max).Length > 0 ? -1 : Percent(-min, cur);
    }

    public static int Largest()
    {
        int min, cur, max;
        return Read(out min, out cur, out max).Length > 0 ? -1 : Percent(-min, max);
    }

    public static string Set(int percent)
    {
        int min, cur, max;
        string error = Read(out min, out cur, out max);
        if (error.Length > 0)
        {
            return "error: " + error;
        }
        int target = Array.IndexOf(Steps, percent);
        if (target < 0)
        {
            return "error: " + percent + " % is not a step";
        }
        int relative = target - (-min);
        if (relative < min || relative > max)
        {
            return "error: " + percent + " % is relative " + relative + ", outside " + min + ".." + max;
        }
        LUID adapter;
        uint id;
        Source(out adapter, out id);
        DPI_SET packet = new DPI_SET();
        packet.header.type = SET_DPI_SCALE;
        packet.header.size = (uint)Marshal.SizeOf(typeof(DPI_SET));
        packet.header.adapterId = adapter;
        packet.header.id = id;
        packet.scaleRel = relative;
        int status = DisplayConfigSetDeviceInfo(ref packet);
        return status == 0 ? "ok (relative " + relative + ")" : "error: DisplayConfigSetDeviceInfo " + status;
    }

    // What a per-monitor-aware (V2) thread reads.
    public static string Dpi()
    {
        IntPtr old = SetThreadDpiAwarenessContext(new IntPtr(-4));
        try
        {
            POINT origin = new POINT();
            IntPtr monitor = MonitorFromPoint(origin, 1);
            uint x, y;
            int status = GetDpiForMonitor(monitor, 0, out x, out y);
            uint system = GetDpiForSystem();
            string monitorText = status == 0 ? x + " x " + y : "error 0x" + status.ToString("X8");
            string icon = status == 0 ? GetSystemMetricsForDpi(SM_CXICON, x).ToString() : "-";
            return "monitor effective dpi " + monitorText + "; system dpi " + system + "; SM_CXICON for the monitor dpi " + icon + ", for the system dpi " + GetSystemMetricsForDpi(SM_CXICON, system) + ", GetSystemMetrics " + GetSystemMetrics(SM_CXICON) + "; previous thread context " + (old == IntPtr.Zero ? "none (call failed)" : "0x" + old.ToInt64().ToString("X"));
        }
        finally
        {
            if (old != IntPtr.Zero)
            {
                SetThreadDpiAwarenessContext(old);
            }
        }
    }
}
'@

Note "start: $([DisplayScale]::Get()); $([DisplayScale]::Dpi())"
$original = [DisplayScale]::Current()

Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;

// The display's modes (EnumDisplaySettingsW) and a mode set for the session
// alone (ChangeDisplaySettingsExW with no flags: not written to the
// registry); Reset puts the registry's mode back.
public static class DisplayMode
{
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    public struct DEVMODE
    {
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string dmDeviceName;
        public short dmSpecVersion;
        public short dmDriverVersion;
        public short dmSize;
        public short dmDriverExtra;
        public int dmFields;
        public int dmPositionX;
        public int dmPositionY;
        public int dmDisplayOrientation;
        public int dmDisplayFixedOutput;
        public short dmColor;
        public short dmDuplex;
        public short dmYResolution;
        public short dmTTOption;
        public short dmCollate;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string dmFormName;
        public short dmLogPixels;
        public int dmBitsPerPel;
        public int dmPelsWidth;
        public int dmPelsHeight;
        public int dmDisplayFlags;
        public int dmDisplayFrequency;
        public int dmICMMethod;
        public int dmICMIntent;
        public int dmMediaType;
        public int dmDitherType;
        public int dmReserved1;
        public int dmReserved2;
        public int dmPanningWidth;
        public int dmPanningHeight;
    }

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern bool EnumDisplaySettingsW(string device, int mode, ref DEVMODE devMode);

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern int ChangeDisplaySettingsExW(string device, ref DEVMODE devMode, IntPtr hwnd, int flags, IntPtr param);

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern int ChangeDisplaySettingsExW(string device, IntPtr devMode, IntPtr hwnd, int flags, IntPtr param);

    private const int ENUM_CURRENT_SETTINGS = -1;
    private const int DM_PELSWIDTH = 0x80000;
    private const int DM_PELSHEIGHT = 0x100000;

    private static DEVMODE Empty()
    {
        DEVMODE mode = new DEVMODE();
        mode.dmSize = (short)Marshal.SizeOf(typeof(DEVMODE));
        return mode;
    }

    public static string Now()
    {
        DEVMODE mode = Empty();
        if (!EnumDisplaySettingsW(null, ENUM_CURRENT_SETTINGS, ref mode)) { return "unread"; }
        return mode.dmPelsWidth + " x " + mode.dmPelsHeight + " " + mode.dmBitsPerPel + " bpp " + mode.dmDisplayFrequency + " Hz";
    }

    // Every distinct width x height, largest area first.
    public static int[][] Sizes()
    {
        List<int[]> sizes = new List<int[]>();
        HashSet<long> seen = new HashSet<long>();
        for (int i = 0; ; i++)
        {
            DEVMODE mode = Empty();
            if (!EnumDisplaySettingsW(null, i, ref mode)) { break; }
            long key = ((long)mode.dmPelsWidth << 32) | (uint)mode.dmPelsHeight;
            if (seen.Add(key)) { sizes.Add(new int[] { mode.dmPelsWidth, mode.dmPelsHeight }); }
        }
        sizes.Sort((a, b) => ((long)b[0] * b[1]).CompareTo((long)a[0] * a[1]));
        return sizes.ToArray();
    }

    // DISP_CHANGE_*: 0 successful, 1 restart, -1 failed, -2 bad mode.
    public static int Set(int width, int height)
    {
        DEVMODE mode = Empty();
        mode.dmPelsWidth = width;
        mode.dmPelsHeight = height;
        mode.dmFields = DM_PELSWIDTH | DM_PELSHEIGHT;
        return ChangeDisplaySettingsExW(null, ref mode, IntPtr.Zero, 0, IntPtr.Zero);
    }

    public static int Reset()
    {
        return ChangeDisplaySettingsExW(null, IntPtr.Zero, IntPtr.Zero, 0, IntPtr.Zero);
    }
}
'@

$screen = (& powershell.exe -NoProfile -NonInteractive -Command "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.Screen]::PrimaryScreen.Bounds.ToString()" 2>&1 | Out-String).Trim()
Note "primary screen at the start (Windows PowerShell, DPI-unaware): $screen; mode $([DisplayMode]::Now())"
$sizes = [DisplayMode]::Sizes()
Note "modes (largest first): $(($sizes | ForEach-Object { "$($_[0])x$($_[1])" }) -join ', ')"
# Run 51986932819: at 1024 x 768 the largest step is 125 %, and
# Set-DisplayResolution is missing on the arm image and refused 2560 x 1440 and
# 3840 x 2160 on windows-2025. Each listed mode is tried, largest first, until
# one gives 200 %; failing that, the one that gave the largest step is kept.
$resolutionChanged = $false
if ([DisplayScale]::Largest() -lt 200) {
    $best = $null
    $bestLargest = [DisplayScale]::Largest()
    foreach ($size in $sizes) {
        $code = [DisplayMode]::Set($size[0], $size[1])
        Start-Sleep -Seconds 3
        $largest = [DisplayScale]::Largest()
        Note "mode $($size[0]) x $($size[1]): ChangeDisplaySettingsEx $code; now $([DisplayMode]::Now()); $([DisplayScale]::Get())"
        if ($code -eq 0) { $resolutionChanged = $true }
        if ($code -eq 0 -and $largest -gt $bestLargest) { $best = $size; $bestLargest = $largest }
        if ($largest -ge 200) { break }
    }
    if ($null -ne $best -and [DisplayScale]::Largest() -lt $bestLargest) {
        $code = [DisplayMode]::Set($best[0], $best[1])
        Start-Sleep -Seconds 3
        Note "mode $($best[0]) x $($best[1]) kept: ChangeDisplaySettingsEx $code; now $([DisplayMode]::Now()); $([DisplayScale]::Get())"
    }
}

# The host, built as run.ps1 builds it.
$arch = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') { 'ARM64' } else { 'x64' }
$rid = 'win-' + $arch.ToLowerInvariant()
$project = Join-Path $PSScriptRoot 'WinUiHost.csproj'
if ($BuiltHost -ne '') {
    $hostExe = Get-Item -Path $BuiltHost
    Note "host: $BuiltHost"
} else {
    dotnet build $project -c Release -p:Platform=$arch -r $rid *>&1 | Set-Content -Path (Join-Path $Out 'build.txt')
    Note "dotnet build ($arch, $rid): exit $LASTEXITCODE"
    $hostExe = Get-ChildItem -Path (Join-Path $PSScriptRoot 'bin') -Recurse -Filter 'WinUiHost.exe' -ErrorAction SilentlyContinue | Select-Object -First 1
}
if ($null -eq $hostExe) { Note 'no WinUiHost.exe: the host is not run' }

$layers = 'HKCU:\Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers'

# The out-of-box experience's page covers every window on the runner's
# desktop: its processes are stopped before each host run, as run.ps1 does.
function Stop-Overlays {
    foreach ($name in 'WWAHost', 'UserOOBEBroker', 'CloudExperienceHostBroker', 'StartMenuExperienceHost') {
        $found = @(Get-Process -Name $name -ErrorAction SilentlyContinue)
        if ($found.Count -gt 0) {
            $found | Stop-Process -Force -ErrorAction SilentlyContinue
            Note "stopped $name ($($found.Count))"
        }
    }
    Start-Sleep -Seconds 5
}

function Measure-Scale([int] $percent, [bool] $withHost) {
    $dir = Join-Path $Out "$percent"
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    Note "${percent}: $([DisplayScale]::Dpi())"
    if ($Probe -ne '') {
        & $Probe icons (Join-Path $dir 'icons.txt')
        Note "${percent}: probe_live icons exit $LASTEXITCODE"
        if (-not (Test-Path $layers)) { New-Item -Path $layers -Force | Out-Null }
        Set-ItemProperty -Path $layers -Name $Probe -Value '~ HIGHDPIAWARE' -Type String
        & $Probe icons (Join-Path $dir 'icons-system-aware.txt')
        Note "${percent}: probe_live icons with ~ HIGHDPIAWARE exit $LASTEXITCODE"
        Remove-ItemProperty -Path $layers -Name $Probe -ErrorAction SilentlyContinue
        if ($null -ne $perMonitor) {
            & $perMonitor icons (Join-Path $dir 'icons-per-monitor.txt')
            Note "${percent}: the per-monitor copy's icons exit $LASTEXITCODE"
        }
    }
    if ($withHost -and -not $NoHost -and $null -ne $hostExe) {
        foreach ($run in 1..$HostRuns) {
            $hostDir = Join-Path $dir $(if ($run -eq 1) { 'host' } else { "host-run$run" })
            New-Item -ItemType Directory -Force -Path $hostDir | Out-Null
            Stop-Overlays
            $process = Start-Process -FilePath $hostExe.FullName -ArgumentList (@('--out', "`"$hostDir`"", '--set', "SC-$percent") + $HostArguments) -PassThru `
                -RedirectStandardOutput (Join-Path $hostDir 'stdout.txt') -RedirectStandardError (Join-Path $hostDir 'stderr.txt')
            $null = $process.Handle
            if ($process.WaitForExit(1200000)) {
                Note "${percent}: host exit $($process.ExitCode)"
            } else {
                $process.Kill()
                Note "${percent}: host timed out after 1200 s"
            }
        }
    }
}

# RW3: a copy of probe_live with a PerMonitorV2 manifest embedded by mt.exe.
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

public static class Awareness
{
    [DllImport("shcore.dll")]
    private static extern int GetProcessDpiAwareness(IntPtr process, out int value);

    [DllImport("user32.dll")]
    private static extern IntPtr GetDpiAwarenessContextForProcess(IntPtr process);

    [DllImport("user32.dll")]
    private static extern bool AreDpiAwarenessContextsEqual(IntPtr a, IntPtr b);

    [DllImport("user32.dll")]
    private static extern int GetAwarenessFromDpiAwarenessContext(IntPtr context);

    // PROCESS_DPI_AWARENESS: 0 unaware, 1 system, 2 per monitor; the context
    // compared with DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2 (-4).
    public static string Of(IntPtr process)
    {
        int value;
        int hr = GetProcessDpiAwareness(process, out value);
        IntPtr context = GetDpiAwarenessContextForProcess(process);
        return "GetProcessDpiAwareness 0x" + hr.ToString("X8") + " value " + value
            + "; context awareness " + GetAwarenessFromDpiAwarenessContext(context)
            + ", PerMonitorV2 " + AreDpiAwarenessContextsEqual(context, new IntPtr(-4));
    }
}
'@

$perMonitor = $null
if ($Probe -ne '') {
$mt = Get-ChildItem -Path (Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin') -Recurse -Filter mt.exe -ErrorAction SilentlyContinue |
    Sort-Object { if ($_.FullName -match '\\x64\\') { 0 } else { 1 } }, { $_.FullName } | Select-Object -First 1
if ($null -eq $mt) {
    Note 'no mt.exe under Windows Kits\10\bin: no per-monitor copy'
} else {
    Note "mt.exe: $($mt.FullName)"
    $copyDir = Join-Path ([IO.Path]::GetTempPath()) 'probe-live-pm'
    New-Item -ItemType Directory -Force -Path $copyDir | Out-Null
    $copy = Join-Path $copyDir 'probe_live_pm.exe'
    Copy-Item $Probe $copy -Force
    $ownManifest = Join-Path $Out 'original.manifest'
    $text = (& $mt.FullName -nologo "-inputresource:$Probe;#1" "-out:$ownManifest" 2>&1 | Out-String).Trim()
    Note "the build's own manifest (mt -inputresource): exit $LASTEXITCODE '$text'"
    $manifest = Join-Path $Out 'per-monitor.manifest'
    @'
<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
    </windowsSettings>
  </application>
</assembly>
'@ | Set-Content -Path $manifest -Encoding utf8
    $text = (& $mt.FullName -nologo -manifest $manifest "-outputresource:$copy;#1" 2>&1 | Out-String).Trim()
    Note "mt -outputresource: exit $LASTEXITCODE '$text'"
    if ($LASTEXITCODE -eq 0) {
        $perMonitor = $copy
        $text = (& $mt.FullName -nologo "-inputresource:$copy;#1" "-out:$(Join-Path $Out 'embedded.manifest')" 2>&1 | Out-String).Trim()
        Note "the copy's manifest read back: exit $LASTEXITCODE '$text'"
    }
}

# Each variant's awareness, read from a running `probe_live watch 4`.
function Read-Awareness([string] $label, [string] $exe, [bool] $layer) {
    if ($layer) { Set-ItemProperty -Path $layers -Name $exe -Value '~ HIGHDPIAWARE' -Type String }
    $file = Join-Path ([IO.Path]::GetTempPath()) "awareness-$label.txt"
    $process = Start-Process -FilePath $exe -ArgumentList @('watch', '4', "`"$file`"") -PassThru -WindowStyle Hidden
    $null = $process.Handle
    Start-Sleep -Milliseconds 1500
    $read = if ($process.HasExited) { "exited before the read ($($process.ExitCode))" } else { [Awareness]::Of($process.Handle) }
    $null = $process.WaitForExit(20000)
    if ($layer) { Remove-ItemProperty -Path $layers -Name $exe -ErrorAction SilentlyContinue }
    "$label = `"$read`"" | Add-Content -Path (Join-Path $Out 'awareness.txt')
    Note "awareness ${label}: $read"
}
if (-not (Test-Path $layers)) { New-Item -Path $layers -Force | Out-Null }
Read-Awareness 'plain' $Probe $false
Read-Awareness 'system_layer' $Probe $true
if ($null -ne $perMonitor) { Read-Awareness 'per_monitor_manifest' $perMonitor $false }
}

try {
    # The host at 100 % ran in run 51986932819 (1024 x 768): here only the
    # icons at 100 %, in the mode now set.
    # A new mode can have another recommended step, and the scale is stored
    # relative to it: 100 % is set again before the icons at 100 %.
    if ($Probe -ne '' -and [DisplayScale]::Current() -ne 100) {
        Note "set 100 after the mode change: $([DisplayScale]::Set(100)); read back $([DisplayScale]::Get())"
        Start-Sleep -Seconds 5
    }
    if ($Probe -eq '') { Note 'no probe: nothing measured at 100 %' }
    elseif ([DisplayScale]::Current() -eq 100) { Measure-Scale 100 $false } else { Note "100 % not reached in this mode: the icons at 100 % not measured" }
    $percents = @(150, 200)
    $largest = [DisplayScale]::Largest()
    if ($largest -lt 150 -and $largest -gt 100) { $percents = @($largest) + $percents }
    elseif ($largest -gt 150 -and $largest -lt 200) { $percents = @(150, $largest, 200) }
    if ($OnlyPercents.Count -gt 0) {
        $percents = @($OnlyPercents | Where-Object { $_ -le $largest })
        if ($percents.Count -eq 0 -or $largest -gt ($percents | Measure-Object -Maximum).Maximum) { $percents += $largest }
    }
    foreach ($percent in $percents) {
        $result = [DisplayScale]::Set($percent)
        Start-Sleep -Seconds 5
        $now = [DisplayScale]::Current()
        Note "set ${percent}: $result; read back $([DisplayScale]::Get())"
        if ($now -eq $percent) {
            Measure-Scale $percent $true
        } else {
            Note "${percent}: not settable on this runner (read back $now %)"
        }
    }
} finally {
    if ($original -gt 0 -and [DisplayScale]::Current() -ne $original) {
        Note "restore ${original}: $([DisplayScale]::Set($original))"
        Start-Sleep -Seconds 5
    }
    if ($resolutionChanged) {
        Note "mode reset to the registry's: ChangeDisplaySettingsEx $([DisplayMode]::Reset()); now $([DisplayMode]::Now())"
        Start-Sleep -Seconds 3
    }
    Note "end: $([DisplayScale]::Get()); $([DisplayScale]::Dpi())"
}
