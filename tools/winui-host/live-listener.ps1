# RW6's message listener (live-run.ps1 starts it in a process of its own):
# a hidden top-level window and a message-only window (parent HWND_MESSAGE)
# of one class, on one thread with a message loop, for -Seconds seconds.
# Every message either window receives after both exist goes to -Out as one
# line: the Unix time in ms (the clock live-run.ps1 and probe_live stamp
# with), the window ("top" or "message_only"), the message's number and name,
# wParam, and lParam as a string for WM_SETTINGCHANGE when it is not null.
# The question it answers: which of the settings changes live-run.ps1 makes
# Windows announces, and to which of the two kinds of window (backlog 277:
# broadcasts reach top-level windows only).
param(
    [Parameter(Mandatory = $true)] [string] $Out,
    [int] $Seconds = 60
)

$ErrorActionPreference = 'Stop'

Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.IO;
using System.Runtime.InteropServices;

public static class LiveListener
{
    private delegate IntPtr WndProc(IntPtr hwnd, uint message, IntPtr wParam, IntPtr lParam);

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    private struct WNDCLASSEX
    {
        public uint cbSize;
        public uint style;
        public WndProc lpfnWndProc;
        public int cbClsExtra;
        public int cbWndExtra;
        public IntPtr hInstance;
        public IntPtr hIcon;
        public IntPtr hCursor;
        public IntPtr hbrBackground;
        public string lpszMenuName;
        public string lpszClassName;
        public IntPtr hIconSm;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct MSG
    {
        public IntPtr hwnd;
        public uint message;
        public IntPtr wParam;
        public IntPtr lParam;
        public uint time;
        public int x;
        public int y;
    }

    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern ushort RegisterClassExW(ref WNDCLASSEX wc);

    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern IntPtr CreateWindowExW(uint exStyle, string className, string windowName, uint style, int x, int y, int width, int height, IntPtr parent, IntPtr menu, IntPtr instance, IntPtr param);

    [DllImport("user32.dll")]
    private static extern IntPtr DefWindowProcW(IntPtr hwnd, uint message, IntPtr wParam, IntPtr lParam);

    [DllImport("user32.dll")]
    private static extern int GetMessageW(out MSG msg, IntPtr hwnd, uint min, uint max);

    [DllImport("user32.dll")]
    private static extern bool TranslateMessage(ref MSG msg);

    [DllImport("user32.dll")]
    private static extern IntPtr DispatchMessageW(ref MSG msg);

    [DllImport("user32.dll")]
    private static extern UIntPtr SetTimer(IntPtr hwnd, UIntPtr id, uint milliseconds, IntPtr callback);

    [DllImport("user32.dll")]
    private static extern bool DestroyWindow(IntPtr hwnd);

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)]
    private static extern IntPtr GetModuleHandleW(string name);

    private static readonly WndProc procedure = Procedure;
    private static readonly List<string> lines = new List<string>();
    private static IntPtr top = IntPtr.Zero;
    private static IntPtr messageOnly = IntPtr.Zero;
    private static bool ready;

    private static readonly Dictionary<uint, string> names = new Dictionary<uint, string>
    {
        { 0x0015, "WM_SYSCOLORCHANGE" },
        { 0x001A, "WM_SETTINGCHANGE" },
        { 0x001D, "WM_FONTCHANGE" },
        { 0x001E, "WM_TIMECHANGE" },
        { 0x007E, "WM_DISPLAYCHANGE" },
        { 0x02E0, "WM_DPICHANGED" },
        { 0x031A, "WM_THEMECHANGED" },
        { 0x031E, "WM_DWMCOMPOSITIONCHANGED" },
        { 0x0320, "WM_DWMCOLORIZATIONCOLORCHANGED" },
        { 0x0219, "WM_DEVICECHANGE" },
        { 0x0218, "WM_POWERBROADCAST" },
        { 0x02B1, "WM_WTSSESSION_CHANGE" },
        { 0x0047, "WM_WINDOWPOSCHANGED" },
        { 0x0046, "WM_WINDOWPOSCHANGING" },
        { 0x001C, "WM_ACTIVATEAPP" },
        { 0x007F, "WM_GETICON" },
    };

    private static long Now()
    {
        return DateTimeOffset.UtcNow.ToUnixTimeMilliseconds();
    }

    private static IntPtr Procedure(IntPtr hwnd, uint message, IntPtr wParam, IntPtr lParam)
    {
        if (ready)
        {
            string who = hwnd == top ? "top" : hwnd == messageOnly ? "message_only" : "other";
            string name;
            if (!names.TryGetValue(message, out name))
            {
                name = "?";
            }
            string text = "";
            if (message == 0x001A && lParam != IntPtr.Zero)
            {
                try
                {
                    text = Marshal.PtrToStringUni(lParam);
                }
                catch (Exception e)
                {
                    text = "unreadable: " + e.Message;
                }
            }
            lock (lines)
            {
                lines.Add(Now() + " " + who + " 0x" + message.ToString("X4") + " " + name + " wParam 0x" + wParam.ToInt64().ToString("X") + " lParam '" + text + "'");
            }
        }
        return DefWindowProcW(hwnd, message, wParam, lParam);
    }

    public static string Run(string path, int seconds)
    {
        IntPtr instance = GetModuleHandleW(null);
        WNDCLASSEX wc = new WNDCLASSEX();
        wc.cbSize = (uint)Marshal.SizeOf(typeof(WNDCLASSEX));
        wc.lpfnWndProc = procedure;
        wc.hInstance = instance;
        wc.lpszClassName = "NativeThemeLiveListener";
        if (RegisterClassExW(ref wc) == 0)
        {
            return "RegisterClassExW failed: " + Marshal.GetLastWin32Error();
        }
        // WS_OVERLAPPEDWINDOW, not WS_VISIBLE: a top-level window never shown.
        top = CreateWindowExW(0, wc.lpszClassName, "native-theme live listener", 0x00CF0000, 0, 0, 200, 100, IntPtr.Zero, IntPtr.Zero, instance, IntPtr.Zero);
        uint topError = (uint)Marshal.GetLastWin32Error();
        messageOnly = CreateWindowExW(0, wc.lpszClassName, "native-theme live listener (message-only)", 0, 0, 0, 0, 0, new IntPtr(-3), IntPtr.Zero, instance, IntPtr.Zero);
        uint messageOnlyError = (uint)Marshal.GetLastWin32Error();
        string created = Now() + " created top 0x" + top.ToInt64().ToString("X") + " (error " + topError + "), message_only 0x" + messageOnly.ToInt64().ToString("X") + " (error " + messageOnlyError + ")";
        lock (lines)
        {
            lines.Add(created);
        }
        File.WriteAllText(path, created + Environment.NewLine);
        ready = true;
        // A thread timer (no window): WM_TIMER with a null hwnd ends the loop.
        SetTimer(IntPtr.Zero, UIntPtr.Zero, (uint)(seconds * 1000), IntPtr.Zero);
        MSG msg;
        while (GetMessageW(out msg, IntPtr.Zero, 0, 0) > 0)
        {
            if (msg.message == 0x0113 && msg.hwnd == IntPtr.Zero)
            {
                break;
            }
            TranslateMessage(ref msg);
            DispatchMessageW(ref msg);
        }
        ready = false;
        lock (lines)
        {
            lines.Add(Now() + " stopped");
            File.WriteAllLines(path, lines);
        }
        if (top != IntPtr.Zero)
        {
            DestroyWindow(top);
        }
        if (messageOnly != IntPtr.Zero)
        {
            DestroyWindow(messageOnly);
        }
        return "ok";
    }
}
'@

$result = [LiveListener]::Run($Out, $Seconds)
"listener: $result"
