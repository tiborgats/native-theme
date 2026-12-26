// The probe passes of the 0.8.4 Windows measurements (probe-passes.md), run
// after Motion.cs's passes under each settings set of run.ps1:
//   PW1  menus (Menus.cs)
//   PW2  controls under the pointer, pressed and focused (Controls.cs)
//   PW3  popup fills, shadows and the dialog (Popups.cs)
//   PW4  tooltip timing (Popups.cs)
//   PW5  text, fonts and mnemonics (Layouts.cs)
//   PW6  layouts: BreadcrumbBar, InfoBar and InfoBadge, ListView,
//        NavigationView, CommandBar, TabView, Expander (Layouts.cs)
// and [settings]: the set's name, what the host reads back of it (UISettings'
// colours and flags, the theme, the root's FlowDirection, high contrast) and
// S0, GetDpiForMonitor of the window's monitor. A read-back that differs from
// what run.ps1 asks the host to check (--expect-theme,
// --expect-reduced-transparency, --animations-off, --rtl) marks the run
// failed: no pass runs, and the host exits 1 (a feasibility set's
// --require-accent, --require-high-contrast and
// --require-high-contrast-scheme mark it not settable instead, and no pass
// runs); so does another window above
// the host's at its client centre, at the start and after the passes.
// Each pass writes [<pass>.<set>.<case>] tables. Bounds are effective pixels
// relative to the window's content (RecordBounds) or to the element named;
// the `_device` rectangles, the places and the pixels are device pixels of a
// capture of the primary display, mapped through the window's root visual
// (TransformToVisual(null), which a right-to-left root does not mirror), the
// client origin and XamlRoot.RasterizationScale. A pixel is "#rrggbb", or
// "outside" when the place is off the capture. PNGs are
// <pass>-<set>-<case>.png, each with its `_origin` on the capture.
using System.Diagnostics;
using System.Globalization;
using System.Runtime.InteropServices;
using System.Text;
using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Media;
using Windows.Foundation;
using Windows.Graphics;
using Windows.UI.ViewManagement;

namespace WinUiHost;

public partial class App
{
    private string probeSet = "image";
    private bool rightToLeft;
    private bool animationsOff;
    private bool animationsRead;
    private bool animationsBefore;
    private bool animationsSetOff;
    private string? requiredAccent;
    private bool requireHighContrast;
    private string? requiredHighContrastScheme;
    private string? expectedTheme;
    private bool expectReducedTransparency;
    private bool? systemDarkAtStart;
    private bool appThemeRequested;
    private string appThemeError = "";
    private Toml.Section? settingsSection;

    // From App's constructor, the only place Application.RequestedTheme can be
    // set. Under a dark set whose system still reads light (the registry
    // writes did not reach UISettings), the host requests WinUI's Dark theme,
    // so its controls take the Dark theme resources; [settings] then records
    // the system-level reads as not settable on the image.
    private void RequestTheme(string[] argv)
    {
        for (int i = 1; i + 1 < argv.Length; i++)
        {
            if (argv[i] == "--expect-theme")
            {
                expectedTheme = argv[i + 1].ToLowerInvariant();
            }
        }
        expectReducedTransparency = argv.Contains("--expect-reduced-transparency");
        if (expectedTheme != "dark")
        {
            return;
        }
        try
        {
            systemDarkAtStart = SystemDark(new UISettings());
            if (systemDarkAtStart == false)
            {
                RequestedTheme = ApplicationTheme.Dark;
                appThemeRequested = true;
            }
        }
        catch (Exception e)
        {
            appThemeError = e.Message;
        }
    }

    // Microsoft's dark-mode test on UISettings ("Support Dark and Light themes
    // in Win32 apps"): the foreground colour is a light one.
    private static bool SystemDark(UISettings ui)
    {
        Windows.UI.Color c = ui.GetColorValue(UIColorType.Foreground);
        return 5 * c.G + 2 * c.R + c.B > 8 * 128;
    }

    private void ParseSettings(string[] argv)
    {
        for (int i = 1; i + 1 < argv.Length; i++)
        {
            if (argv[i] == "--set")
            {
                probeSet = BareKey(argv[i + 1]);
            }
            else if (argv[i] == "--require-accent")
            {
                requiredAccent = "#" + argv[i + 1].TrimStart('#').ToLowerInvariant();
            }
            else if (argv[i] == "--require-high-contrast-scheme")
            {
                requiredHighContrastScheme = argv[i + 1];
            }
        }
        rightToLeft = argv.Contains("--rtl");
        animationsOff = argv.Contains("--animations-off");
        requireHighContrast = argv.Contains("--require-high-contrast");
        if (animationsOff)
        {
            // L-M (E120): client-area animations off before the window opens,
            // restored at exit (RestoreSettings).
            animationsRead = NativeMotion.GetClientAreaAnimation(out animationsBefore);
            animationsSetOff = NativeMotion.SetClientAreaAnimation(false);
        }
    }

    private void RestoreSettings()
    {
        if (animationsOff && animationsRead)
        {
            NativeMotion.SetClientAreaAnimation(animationsBefore);
        }
    }

    // [settings]; false when the set's read-back differs from it (recorded as
    // failed, an error) or when a feasibility set's read-back is not the value
    // run.ps1 set (recorded as not settable on the image).
    private bool RecordSettings()
    {
        Toml.Section section = toml.Add("[settings]");
        settingsSection = section;
        section.Str("set", probeSet);
        section.Bool("right_to_left_requested", rightToLeft);
        section.Str("root_flow_direction", root!.FlowDirection.ToString());
        section.Str("root_actual_theme", root.ActualTheme.ToString());
        section.Str("application_requested_theme", RequestedTheme.ToString());
        section.Num("rasterization_scale", root.XamlRoot.RasterizationScale);
        string accent = "";
        bool? systemDark = null;
        bool? advancedEffects = null;
        bool? animations = null;
        try
        {
            UISettings ui = new();
            section.Str("ui_settings_background", ColorHex(ui.GetColorValue(UIColorType.Background)));
            section.Str("ui_settings_foreground", ColorHex(ui.GetColorValue(UIColorType.Foreground)));
            accent = ColorHex(ui.GetColorValue(UIColorType.Accent));
            section.Str("ui_settings_accent", accent);
            advancedEffects = ui.AdvancedEffectsEnabled;
            section.Bool("ui_settings_advanced_effects_enabled", ui.AdvancedEffectsEnabled);
            animations = ui.AnimationsEnabled;
            section.Bool("ui_settings_animations_enabled", ui.AnimationsEnabled);
            systemDark = SystemDark(ui);
            section.Bool("system_dark", systemDark.Value);
        }
        catch (Exception e)
        {
            section.Str("ui_settings_error", e.Message);
        }
        bool? highContrast = null;
        string? highContrastScheme = null;
        try
        {
            AccessibilitySettings accessibility = new();
            highContrast = accessibility.HighContrast;
            section.Bool("high_contrast", accessibility.HighContrast);
            highContrastScheme = accessibility.HighContrastScheme ?? "";
            section.Str("high_contrast_scheme", highContrastScheme);
        }
        catch (Exception e)
        {
            section.Str("accessibility_settings_error", e.Message);
        }
        section.Bool("client_area_animation_read", NativeMotion.GetClientAreaAnimation(out bool clientAreaAnimation));
        section.Bool("client_area_animation", clientAreaAnimation);
        if (animationsOff)
        {
            section.Bool("client_area_animation_before_read", animationsRead);
            section.Bool("client_area_animation_before", animationsBefore);
            section.Bool("client_area_animation_set_off", animationsSetOff);
        }

        // S0: the window's monitor DPI by each MONITOR_DPI_TYPE.
        IntPtr hwnd = WinRT.Interop.WindowNative.GetWindowHandle(window);
        IntPtr monitor = NativeReads.MonitorFromWindow(hwnd, NativeReads.MONITOR_DEFAULTTOPRIMARY);
        foreach ((string name, int type) in new[] { ("effective", 0), ("angular", 1), ("raw", 2) })
        {
            int hr = NativeProbe.GetDpiForMonitor(monitor, type, out uint dpiX, out uint dpiY);
            if (hr == 0)
            {
                section.Point($"get_dpi_for_monitor_{name}", dpiX, dpiY);
            }
            else
            {
                section.Str($"get_dpi_for_monitor_{name}_error", $"0x{hr:X8}");
            }
        }
        section.Int("get_dpi_for_window", Native.GetDpiForWindow(hwnd));

        section.Str("expected_theme", expectedTheme ?? "none");
        if (systemDarkAtStart is bool darkAtStart)
        {
            section.Bool("system_dark_at_start", darkAtStart);
        }
        section.Str("app_theme", appThemeRequested ? "Dark (requested)" : "system");
        if (appThemeError != "")
        {
            section.Str("app_theme_error", appThemeError);
        }
        if (appThemeRequested)
        {
            section.Str("system_level_status", "not settable on the image");
            section.StrArray("system_level_not_settable", new[] { "UISettings colours", "title bar", "accent" });
        }

        // The set's read-backs (probe-passes.md, S, "read back by").
        List<string> failures = new();
        if (!RecordOnTop(section, "at_start"))
        {
            failures.Add("another window is above the host's at its client centre");
        }
        string actualTheme = root.ActualTheme.ToString();
        string systemRead = systemDark is bool read ? (read ? "dark" : "light") : "unread";
        if (expectedTheme == "dark")
        {
            if (actualTheme != "Dark")
            {
                failures.Add($"the root's ActualTheme is {actualTheme} under a dark set");
            }
            if (systemDark != true && !appThemeRequested)
            {
                failures.Add($"UISettings reads a {systemRead} system and the Dark theme was not requested");
            }
        }
        else if (expectedTheme == "light")
        {
            if (actualTheme != "Light")
            {
                failures.Add($"the root's ActualTheme is {actualTheme} under a light set");
            }
            if (systemDark != false)
            {
                failures.Add($"UISettings reads a {systemRead} system under a light set");
            }
        }
        else if (expectedTheme is not null)
        {
            failures.Add($"--expect-theme {expectedTheme} is neither light nor dark");
        }
        if (expectReducedTransparency && advancedEffects != false)
        {
            failures.Add($"UISettings.AdvancedEffectsEnabled is {advancedEffects?.ToString() ?? "unread"} under reduced transparency");
        }
        if (animationsOff && animations != false)
        {
            failures.Add($"UISettings.AnimationsEnabled is {animations?.ToString() ?? "unread"} with client-area animations off");
        }
        if (rightToLeft && root.FlowDirection != FlowDirection.RightToLeft)
        {
            failures.Add($"the root's FlowDirection is {root.FlowDirection} under --rtl");
        }
        if (failures.Count > 0)
        {
            section.Str("status", "failed: the read-back differs from the set");
            section.StrArray("failures", failures);
            errors.AddRange(failures.Select(f => "settings: " + f));
            return false;
        }

        bool settable = true;
        if (requiredAccent is not null)
        {
            bool taken = accent == requiredAccent;
            section.Str("accent_set", requiredAccent);
            section.Bool("accent_settable", taken);
            settable &= taken;
        }
        if (requireHighContrast)
        {
            bool taken = highContrast == true;
            section.Bool("high_contrast_settable", taken);
            settable &= taken;
        }
        if (requiredHighContrastScheme is not null)
        {
            // RW2b: the second contrast theme, by its scheme's name.
            bool taken = highContrast == true && highContrastScheme == requiredHighContrastScheme;
            section.Str("high_contrast_scheme_set", requiredHighContrastScheme);
            section.Bool("high_contrast_scheme_settable", taken);
            settable &= taken;
        }
        if (!settable)
        {
            section.Str("status", "not settable on the image");
        }
        return settable;
    }

    // Whether the window at the host's client centre on the screen is the
    // host's own (the out-of-box page, above every window, hid it from the
    // captures in run 51630994831); when not, the window's process is named.
    private bool RecordOnTop(Toml.Section section, string when)
    {
        IntPtr hwnd = WinRT.Interop.WindowNative.GetWindowHandle(window);
        Native.POINT origin = new();
        Native.ClientToScreen(hwnd, ref origin);
        SizeInt32 client = window!.AppWindow.ClientSize;
        Native.POINT centre = new() { X = origin.X + client.Width / 2, Y = origin.Y + client.Height / 2 };
        IntPtr top = NativeProbe.GetAncestor(NativeProbe.WindowFromPoint(centre), NativeProbe.GA_ROOT);
        bool own = top == hwnd;
        section.Bool($"on_top_{when}", own);
        if (!own)
        {
            NativeProbe.GetWindowThreadProcessId(top, out uint pid);
            string name;
            try
            {
                name = Process.GetProcessById((int)pid).ProcessName;
            }
            catch (Exception e)
            {
                name = $"process {pid} ({e.Message})";
            }
            section.Str($"covered_{when}_by", name);
        }
        return own;
    }

    private async Task ProbePasses()
    {
        await ProbeGuarded("pw1", MenusPass);
        await ProbeGuarded("pw2_indicators", IndicatorsPass);
        await ProbeGuarded("pw2_focus", FocusPass);
        await ProbeGuarded("pw2_parts", ControlPartsPass);
        await ProbeGuarded("pw2_scroll", ScrollBarPass);
        await ProbeGuarded("pw3", PopupsPass);
        await ProbeGuarded("pw4", ToolTipTimingPass);
        await ProbeGuarded("pw5", TextFontsPass);
        await ProbeGuarded("pw6_breadcrumb", BreadcrumbPass);
        await ProbeGuarded("pw6_info", InfoPass);
        await ProbeGuarded("pw6_list", ListPass);
        await ProbeGuarded("pw6_navigation", NavigationPass);
        await ProbeGuarded("pw6_command_bar", CommandBarPass);
        await ProbeGuarded("pw6_tab_view", TabViewPass);
        await ProbeGuarded("pw6_expander", ExpanderPass);
        if (settingsSection is not null && !RecordOnTop(settingsSection, "after_passes"))
        {
            errors.Add("settings: another window is above the host's at its client centre after the passes");
        }
    }

    // A pass's failure is recorded and fails the run; the passes after it
    // still run, with every popup closed and the pointer off the window.
    private async Task ProbeGuarded(string name, Func<Task> pass)
    {
        try
        {
            await pass();
        }
        catch (Exception e)
        {
            Toml.Section section = toml.Add("[[probe_error]]");
            section.Str("pass", name);
            section.Str("set", probeSet);
            section.Str("error", e.ToString());
            errors.Add($"{name}: {e.Message}");
        }
        ClosePopups();
        MovePointer(0, 0);
        await Task.Delay(500);
    }

    private Toml.Section Probe(string pass, string name) => toml.Add($"[{pass}.{probeSet}.{name}]");

    private static string BareKey(string text)
    {
        StringBuilder key = new();
        foreach (char c in text)
        {
            key.Append(char.IsAsciiLetterOrDigit(c) || c == '_' || c == '-' ? c : '_');
        }
        return key.Length == 0 ? "_" : key.ToString();
    }

    private static string ColorHex(Windows.UI.Color c) => $"#{c.R:x2}{c.G:x2}{c.B:x2}";

    private static string Number(double value) => Toml.Section.Number(value);

    private static void Signed(Toml.Section section, string key, int value) =>
        section.Lines.Add($"{key} = {value.ToString(CultureInfo.InvariantCulture)}");

    // A host panel at the window's top left, `margin` from its edges.
    private Grid ProbeHost(UIElement child, double margin = 16)
    {
        Grid host = new()
        {
            HorizontalAlignment = HorizontalAlignment.Left,
            VerticalAlignment = VerticalAlignment.Top,
            Margin = new Thickness(margin),
        };
        host.Children.Add(child);
        root!.Children.Add(host);
        return host;
    }

    // ── device pixels ───────────────────────────────────────────────────────

    private RectInt32 Device(FrameworkElement element) =>
        Device(element.TransformToVisual(null).TransformBounds(new Rect(0, 0, element.ActualWidth, element.ActualHeight)));

    private RectInt32 Device(Rect bounds)
    {
        (int x, int y) = ClientOrigin();
        double scale = root!.XamlRoot.RasterizationScale;
        int left = x + (int)Math.Round(bounds.X * scale);
        int top = y + (int)Math.Round(bounds.Y * scale);
        int right = x + (int)Math.Round((bounds.X + bounds.Width) * scale);
        int bottom = y + (int)Math.Round((bounds.Y + bounds.Height) * scale);
        return new RectInt32(left, top, Math.Max(0, right - left), Math.Max(0, bottom - top));
    }

    // The window's client origin in device pixels of a capture.
    private (int X, int Y) ClientOrigin()
    {
        IntPtr hwnd = WinRT.Interop.WindowNative.GetWindowHandle(window);
        Native.POINT origin = new();
        Native.ClientToScreen(hwnd, ref origin);
        RectInt32 display = DisplayArea.Primary.OuterBounds;
        return (origin.X - display.X, origin.Y - display.Y);
    }

    // The window's frame (DWM's extended frame bounds) in device pixels of a
    // capture.
    private RectInt32 WindowDevice()
    {
        IntPtr hwnd = WinRT.Interop.WindowNative.GetWindowHandle(window);
        RectInt32 display = DisplayArea.Primary.OuterBounds;
        if (Native.DwmGetWindowAttribute(hwnd, Native.DWMWA_EXTENDED_FRAME_BOUNDS, out Native.RECT frame, Marshal.SizeOf<Native.RECT>()) == 0)
        {
            return new RectInt32(frame.Left - display.X, frame.Top - display.Y, frame.Right - frame.Left, frame.Bottom - frame.Top);
        }
        return new RectInt32(0, 0, display.Width, display.Height);
    }

    private int Px(double effective) => (int)Math.Round(effective * root!.XamlRoot.RasterizationScale);

    private static RectInt32 Grow(RectInt32 rect, int by) =>
        new(rect.X - by, rect.Y - by, rect.Width + 2 * by, rect.Height + 2 * by);

    private static void PointAt(int x, int y)
    {
        RectInt32 display = DisplayArea.Primary.OuterBounds;
        MovePointer(x + display.X, y + display.Y);
    }

    private static void PointAt((int X, int Y) place) => PointAt(place.X, place.Y);

    private static System.Drawing.Bitmap Grab()
    {
        RectInt32 bounds = DisplayArea.Primary.OuterBounds;
        System.Drawing.Bitmap bitmap = new(bounds.Width, bounds.Height);
        using (System.Drawing.Graphics graphics = System.Drawing.Graphics.FromImage(bitmap))
        {
            graphics.CopyFromScreen(bounds.X, bounds.Y, 0, 0, new System.Drawing.Size(bounds.Width, bounds.Height));
        }
        return bitmap;
    }

    private static string Pixel(System.Drawing.Bitmap shot, int x, int y) =>
        x >= 0 && y >= 0 && x < shot.Width && y < shot.Height ? Hex(shot.GetPixel(x, y)) : "outside";

    private static bool Same(System.Drawing.Bitmap a, System.Drawing.Bitmap b, int x, int y) =>
        x < 0 || y < 0 || x >= a.Width || y >= a.Height || x >= b.Width || y >= b.Height || a.GetPixel(x, y).ToArgb() == b.GetPixel(x, y).ToArgb();

    // The part of `shot` inside `area` grown by `margin`, clipped to the
    // capture, saved as <pass>-<set>-<name>.png; `key` and `key_origin` name
    // it and its top left on the capture.
    private void SaveShot(Toml.Section section, string key, System.Drawing.Bitmap shot, string pass, string name, RectInt32 area, int margin)
    {
        System.Drawing.Rectangle crop = System.Drawing.Rectangle.Intersect(
            new System.Drawing.Rectangle(area.X - margin, area.Y - margin, area.Width + 2 * margin, area.Height + 2 * margin),
            new System.Drawing.Rectangle(0, 0, shot.Width, shot.Height));
        if (crop.Width <= 0 || crop.Height <= 0)
        {
            section.Str(key + "_error", "the area is off the capture");
            return;
        }
        string file = $"{pass}-{probeSet}-{name}.png";
        using System.Drawing.Bitmap part = shot.Clone(crop, shot.PixelFormat);
        part.Save(Path.Combine(outDir, file), System.Drawing.Imaging.ImageFormat.Png);
        section.Str(key, file);
        section.Point(key + "_origin", crop.X, crop.Y);
    }

    // `key` = the element's bounds relative to `relativeTo`, `key_device` its
    // device rectangle; `key_error` when it was not found.
    private void Element(Toml.Section section, string key, FrameworkElement? element, UIElement? relativeTo)
    {
        if (element is null)
        {
            section.Str(key + "_error", "not found");
            return;
        }
        RecordBounds(section, key, element, relativeTo);
        try
        {
            section.Rect(key + "_device", Device(element));
        }
        catch (Exception e)
        {
            section.Str(key + "_device_error", e.Message);
        }
    }

    // Every named element inside `control`: `prefix.<name>` its bounds
    // relative to `relativeTo` (with `_device`), and `prefix_names` the names
    // in tree order; a name met again gets a suffix.
    private void Parts(Toml.Section section, string prefix, DependencyObject control, UIElement? relativeTo)
    {
        HashSet<string> keys = new();
        List<string> names = new();
        foreach (FrameworkElement part in Descendants(control).OfType<FrameworkElement>())
        {
            if (string.IsNullOrEmpty(part.Name))
            {
                continue;
            }
            string key = BareKey(part.Name);
            string unique = key;
            for (int n = 2; keys.Contains(unique) || keys.Contains(unique + "_device") || keys.Contains(unique + "_error"); n++)
            {
                unique = $"{key}_{n}";
            }
            keys.Add(unique);
            keys.Add(unique + "_device");
            keys.Add(unique + "_error");
            keys.Add(unique + "_device_error");
            names.Add($"{part.Name} ({part.GetType().Name}, {part.Visibility})");
            Element(section, $"{prefix}.{unique}", part, relativeTo);
        }
        section.StrArray(prefix + "_names", names);
    }

    private static void PixelColumn(Toml.Section section, string key, System.Drawing.Bitmap shot, int x, int fromY, int toY)
    {
        List<string> items = new();
        for (int y = fromY; y <= toY; y++)
        {
            items.Add($"[{y}, \"{Pixel(shot, x, y)}\"]");
        }
        section.Lines.Add($"{key} = [{string.Join(", ", items)}]");
    }

    private static void PixelRow(Toml.Section section, string key, System.Drawing.Bitmap shot, int y, int fromX, int toX)
    {
        List<string> items = new();
        for (int x = fromX; x <= toX; x++)
        {
            items.Add($"[{x}, \"{Pixel(shot, x, y)}\"]");
        }
        section.Lines.Add($"{key} = [{string.Join(", ", items)}]");
    }

    // Rows of pixels, top to bottom: `key_origin` the top left, `key` the
    // rows, each left to right.
    private static void PixelGrid(Toml.Section section, string key, System.Drawing.Bitmap shot, RectInt32 area)
    {
        List<string> rows = new();
        for (int y = area.Y; y < area.Y + area.Height; y++)
        {
            List<string> row = new();
            for (int x = area.X; x < area.X + area.Width; x++)
            {
                row.Add($"\"{Pixel(shot, x, y)}\"");
            }
            rows.Add($"[{string.Join(", ", row)}]");
        }
        section.Point(key + "_origin", area.X, area.Y);
        section.Lines.Add($"{key} = [{string.Join(", ", rows)}]");
    }

    // The bounding box of the pixels inside `area` that differ between two
    // captures (`key`, or "none"), and their count (`key_count`).
    private static void DiffBox(Toml.Section section, string key, System.Drawing.Bitmap a, System.Drawing.Bitmap b, RectInt32 area)
    {
        int minX = int.MaxValue, minY = int.MaxValue, maxX = int.MinValue, maxY = int.MinValue;
        uint count = 0;
        for (int y = area.Y; y < area.Y + area.Height; y++)
        {
            for (int x = area.X; x < area.X + area.Width; x++)
            {
                if (Same(a, b, x, y))
                {
                    continue;
                }
                count++;
                minX = Math.Min(minX, x);
                minY = Math.Min(minY, y);
                maxX = Math.Max(maxX, x);
                maxY = Math.Max(maxY, y);
            }
        }
        section.Int(key + "_count", count);
        if (count == 0)
        {
            section.Str(key, "none");
        }
        else
        {
            section.Rect(key, new RectInt32(minX, minY, maxX - minX + 1, maxY - minY + 1));
        }
    }

    // The pixels inside `area` but outside `inner` that differ between two
    // captures.
    private static uint DiffOutside(System.Drawing.Bitmap a, System.Drawing.Bitmap b, RectInt32 area, RectInt32 inner)
    {
        uint count = 0;
        for (int y = area.Y; y < area.Y + area.Height; y++)
        {
            for (int x = area.X; x < area.X + area.Width; x++)
            {
                bool inside = x >= inner.X && x < inner.X + inner.Width && y >= inner.Y && y < inner.Y + inner.Height;
                if (!inside && !Same(a, b, x, y))
                {
                    count++;
                }
            }
        }
        return count;
    }

    private static async Task<bool> WaitFor(Func<bool> condition, int milliseconds)
    {
        Stopwatch clock = Stopwatch.StartNew();
        while (!condition())
        {
            if (clock.ElapsedMilliseconds >= milliseconds)
            {
                return false;
            }
            await Task.Delay(5);
        }
        return true;
    }

    private IReadOnlyList<Popup> OpenPopups() => VisualTreeHelper.GetOpenPopupsForXamlRoot(root!.XamlRoot);

    private void ClosePopups()
    {
        foreach (Popup popup in OpenPopups())
        {
            popup.IsOpen = false;
        }
    }

    private static async Task<bool> OpenFlyout(FlyoutBase flyout, FrameworkElement target)
    {
        TaskCompletionSource opened = new();
        EventHandler<object> handler = (_, _) => opened.TrySetResult();
        flyout.Opened += handler;
        flyout.ShowAt(target);
        bool done = await WithTimeout(opened.Task, EventTimeoutMilliseconds);
        flyout.Opened -= handler;
        await Task.Delay(SettleMilliseconds);
        return done;
    }

    private static async Task<bool> CloseFlyout(FlyoutBase flyout)
    {
        TaskCompletionSource closed = new();
        EventHandler<object> handler = (_, _) => closed.TrySetResult();
        flyout.Closed += handler;
        flyout.Hide();
        bool done = await WithTimeout(closed.Task, EventTimeoutMilliseconds);
        flyout.Closed -= handler;
        await Task.Delay(500);
        return done;
    }

    private string FocusedName()
    {
        object? focused = FocusManager.GetFocusedElement(root!.XamlRoot);
        if (focused is FrameworkElement element && !string.IsNullOrEmpty(element.Name))
        {
            return $"{element.Name} ({element.GetType().Name})";
        }
        return focused?.GetType().FullName ?? "none";
    }

    private static T? Ancestor<T>(DependencyObject element) where T : class
    {
        DependencyObject? current = VisualTreeHelper.GetParent(element);
        while (current is not null && current is not T)
        {
            current = VisualTreeHelper.GetParent(current);
        }
        return current as T;
    }

    // Presses the left button, waits, runs `read`, moves the pointer to
    // `release` (off the control, so the release is no click) and releases.
    private static async Task Pressed(Func<Task> read, (int X, int Y) release)
    {
        NativeMotion.MouseButton(true);
        await Task.Delay(400);
        try
        {
            await read();
        }
        finally
        {
            PointAt(release);
            await Task.Delay(200);
            NativeMotion.MouseButton(false);
            await Task.Delay(400);
        }
    }
}

internal static class NativeProbe
{
    public const byte VK_TAB = 0x09;
    public const byte VK_MENU = 0x12;
    public const byte VK_ESCAPE = 0x1B;
    public const byte VK_SPACE = 0x20;
    public const byte VK_A = 0x41;
    private const uint SPI_GETMOUSEHOVERTIME = 0x0066;
    private const uint SPI_SETMOUSEHOVERTIME = 0x0067;
    private const uint SPI_GETMENUSHOWDELAY = 0x006A;
    private const uint SPI_SETMENUSHOWDELAY = 0x006B;
    private const uint SPIF_UPDATEINIFILE = 0x1;
    private const uint SPIF_SENDCHANGE = 0x2;
    private const uint MOUSEEVENTF_WHEEL = 0x0800;
    public const uint LOCALE_SSCRIPTS = 0x6C;

    [DllImport("user32.dll", EntryPoint = "SystemParametersInfoW")]
    private static extern bool SystemParametersInfoGet(uint action, uint param, out uint value, uint winIni);

    [DllImport("user32.dll", EntryPoint = "SystemParametersInfoW")]
    private static extern bool SystemParametersInfoSet(uint action, uint param, IntPtr value, uint winIni);

    [DllImport("user32.dll")]
    private static extern void mouse_event(uint flags, int dx, int dy, uint data, UIntPtr extra);

    public const uint GA_ROOT = 2;

    [DllImport("user32.dll")]
    public static extern IntPtr WindowFromPoint(Native.POINT point);

    [DllImport("user32.dll")]
    public static extern IntPtr GetAncestor(IntPtr hwnd, uint flags);

    [DllImport("user32.dll")]
    public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint processId);

    [DllImport("shcore.dll")]
    public static extern int GetDpiForMonitor(IntPtr monitor, int type, out uint dpiX, out uint dpiY);

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)]
    public static extern int GetUserDefaultLocaleName(StringBuilder name, int size);

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)]
    public static extern int GetLocaleInfoEx(string locale, uint type, StringBuilder data, int size);

    public static bool GetMouseHoverTime(out uint milliseconds) =>
        SystemParametersInfoGet(SPI_GETMOUSEHOVERTIME, 0, out milliseconds, 0);

    public static bool SetMouseHoverTime(uint milliseconds) =>
        SystemParametersInfoSet(SPI_SETMOUSEHOVERTIME, milliseconds, IntPtr.Zero, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE);

    public static bool GetMenuShowDelay(out uint milliseconds) =>
        SystemParametersInfoGet(SPI_GETMENUSHOWDELAY, 0, out milliseconds, 0);

    public static bool SetMenuShowDelay(uint milliseconds) =>
        SystemParametersInfoSet(SPI_SETMENUSHOWDELAY, milliseconds, IntPtr.Zero, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE);

    public static void Wheel(int delta) => mouse_event(MOUSEEVENTF_WHEEL, 0, 0, unchecked((uint)delta), UIntPtr.Zero);

    public static string DesktopValue(string name) => UserValue(@"Control Panel\Desktop", name);

    public static string UserValue(string key, string name) =>
        Microsoft.Win32.Registry.GetValue(@"HKEY_CURRENT_USER\" + key, name, null)?.ToString() ?? "absent";
}
