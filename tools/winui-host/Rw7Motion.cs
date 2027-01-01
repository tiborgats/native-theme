// Two cases of plan rw7 (run.ps1 -Plan rw7), beside Rw7.cs's: the times of the
// motions WinUI takes from the system's visual style, which no public source
// states (windows.md E76, E77). Each runs only when --rw-case names it.
//   theme_times      the visual style asked as WinUI asks it
//                    (ThemeGenerator.cpp, AddTimelines): the animations
//                    TAS_REPOSITION, TAS_SHOWPOPUP, TAS_HIDEPOPUP, TAS_FADEIN
//                    and TAS_FADEOUT of the class "Animations", each
//                    transform's start, duration, flags and values, and its
//                    curve from the class "timingfunction"
//   motions          the same motions as drawn: a ProgressBar's value from 20
//                    to 80 and back, a Flyout below a button, a
//                    CalendarDatePicker's calendar, a ToolTip under a resting
//                    pointer, each shown and hidden twice, recorded from
//                    200 ms before the change
// theme_times writes [rw.<set>.theme_times] and a table for each animation;
// motions writes [rw.<set>.motions], [rw.<set>.motions_<name>] and
// rw-<set>-motions_<name>.png, the pictures in time order.
using System.Globalization;
using System.Runtime.InteropServices;
using Microsoft.UI;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Media;
using Windows.Foundation;
using Windows.Graphics;
using Windows.UI.ViewManagement;

namespace WinUiHost;

public partial class App
{
    // ── theme_times ─────────────────────────────────────────────────────────

    private Task ThemeTimesCase()
    {
        Toml.Section section = Probe("rw", "theme_times");
        section.Str("columns", "start and duration in ms, as the visual style gives them; result: the call's HRESULT; raw: the structure's bytes");
        List<string> missing = NativeTheme.Missing();
        section.StrArray("missing_calls", missing);
        if (missing.Count > 0)
        {
            // Into [result]'s errors, which run.txt repeats.
            errors.Add("theme_times: uxtheme.dll has no " + string.Join(", ", missing));
            return Task.CompletedTask;
        }
        IntPtr animations = OpenTheme(section, "animations", NativeTheme.VSCLASS_ANIMATIONS);
        IntPtr timing = OpenTheme(section, "timing_function", NativeTheme.VSCLASS_TIMINGFUNCTION);
        try
        {
            if (animations == IntPtr.Zero)
            {
                errors.Add("theme_times: OpenThemeData gave no handle for " + NativeTheme.VSCLASS_ANIMATIONS);
                return Task.CompletedTask;
            }
            foreach ((string name, int storyboard, int target) in new[]
            {
                ("reposition", NativeTheme.TAS_REPOSITION, NativeTheme.TA_REPOSITION_TARGET),
                ("show_popup", NativeTheme.TAS_SHOWPOPUP, NativeTheme.TA_SHOWPOPUP_TARGET),
                ("hide_popup", NativeTheme.TAS_HIDEPOPUP, NativeTheme.TA_HIDEPOPUP_TARGET),
                ("fade_in", NativeTheme.TAS_FADEIN, NativeTheme.TA_FADEIN_SHOWN),
                ("fade_out", NativeTheme.TAS_FADEOUT, NativeTheme.TA_FADEOUT_HIDDEN),
            })
            {
                ThemeAnimation(Probe("rw", "theme_times_" + name), animations, timing, storyboard, target);
            }
        }
        finally
        {
            foreach ((string key, IntPtr theme) in new[] { ("animations", animations), ("timing_function", timing) })
            {
                if (theme != IntPtr.Zero)
                {
                    section.Str(key + ".close_result", Hresult(NativeTheme.CloseThemeData(theme)));
                }
            }
        }
        return Task.CompletedTask;
    }

    private static IntPtr OpenTheme(Toml.Section section, string key, string name)
    {
        IntPtr theme = NativeTheme.OpenThemeData(IntPtr.Zero, name);
        int error = Marshal.GetLastPInvokeError();
        section.Str(key + ".class", name);
        section.Str(key + ".open", theme == IntPtr.Zero ? $"no handle, last error {error.ToString(CultureInfo.InvariantCulture)}" : "ok");
        return theme;
    }

    private static string Hresult(int result) => $"0x{result:X8}";

    // A float in its own shortest form, not widened to a double's digits.
    private static double Shortest(float value) =>
        double.Parse(value.ToString("R", CultureInfo.InvariantCulture), CultureInfo.InvariantCulture);

    private static void ThemeAnimation(Toml.Section section, IntPtr animations, IntPtr timing, int storyboard, int target)
    {
        Signed(section, "storyboard", storyboard);
        Signed(section, "target", target);
        uint? count = null;
        foreach ((string name, int property) in new[]
        {
            ("flags", NativeTheme.TAP_FLAGS), ("transform_count", NativeTheme.TAP_TRANSFORMCOUNT),
            ("stagger_delay", NativeTheme.TAP_STAGGERDELAY), ("stagger_delay_cap", NativeTheme.TAP_STAGGERDELAYCAP),
            ("stagger_delay_factor", NativeTheme.TAP_STAGGERDELAYFACTOR), ("z_order", NativeTheme.TAP_ZORDER),
        })
        {
            int result = NativeTheme.GetThemeAnimationProperty(animations, storyboard, target, property, out uint value, sizeof(uint), out _);
            section.Str(name + "_result", Hresult(result));
            if (result != 0)
            {
                continue;
            }
            if (property == NativeTheme.TAP_STAGGERDELAYFACTOR)
            {
                // The one property that is a float (GetStaggerFunction).
                section.Num(name, Shortest(BitConverter.UInt32BitsToSingle(value)));
            }
            else
            {
                section.Int(name, value);
            }
            if (property == NativeTheme.TAP_TRANSFORMCOUNT)
            {
                count = value;
            }
        }
        for (uint index = 0; index < Math.Min(count ?? 0, 16); index++)
        {
            string key = $"transform_{index.ToString(CultureInfo.InvariantCulture)}";
            int first = NativeTheme.GetThemeAnimationTransform(animations, storyboard, target, index, null, 0, out uint size);
            section.Str(key + ".size_result", Hresult(first));
            section.Int(key + ".size", size);
            if (first != NativeTheme.MORE_DATA || size < NativeTheme.TransformHeader || size > 1024)
            {
                section.Str(key + ".error", "no size of a TA_TRANSFORM from the first call");
                continue;
            }
            byte[] raw = new byte[size];
            int second = NativeTheme.GetThemeAnimationTransform(animations, storyboard, target, index, raw, size, out _);
            section.Str(key + ".result", Hresult(second));
            if (second != 0)
            {
                continue;
            }
            section.Str(key + ".raw", Convert.ToHexString(raw));
            // TA_TRANSFORM: eTransformType, dwTimingFunctionId, dwStartTime,
            // dwDurationTime, eFlags; then the type's floats.
            int type = BitConverter.ToInt32(raw, 0);
            uint curve = BitConverter.ToUInt32(raw, 4);
            (string kind, string[] names) = type switch
            {
                NativeTheme.TATT_TRANSLATE_2D => ("translate", NativeTheme.Transform2D),
                NativeTheme.TATT_SCALE_2D => ("scale", NativeTheme.Transform2D),
                NativeTheme.TATT_OPACITY => ("opacity", NativeTheme.TransformOpacity),
                NativeTheme.TATT_CLIP => ("clip", NativeTheme.TransformClip),
                _ => ($"unknown type {type.ToString(CultureInfo.InvariantCulture)}", Array.Empty<string>()),
            };
            section.Str(key + ".type", kind);
            section.Int(key + ".start", BitConverter.ToUInt32(raw, 8));
            section.Int(key + ".duration", BitConverter.ToUInt32(raw, 12));
            int flags = BitConverter.ToInt32(raw, 16);
            section.Str(key + ".flags", string.Join(" ", new[]
            {
                (flags & NativeTheme.TATF_TARGETVALUES_USER) != 0 ? "target_values_from_the_caller" : "",
                (flags & NativeTheme.TATF_HASINITIALVALUES) != 0 ? "has_initial_values" : "",
                (flags & NativeTheme.TATF_HASORIGINVALUES) != 0 ? "has_origin_values" : "",
                $"(0x{flags:X})",
            }.Where(text => text.Length > 0)));
            for (int i = 0; i < names.Length && NativeTheme.TransformHeader + 4 * i + 4 <= raw.Length; i++)
            {
                section.Num($"{key}.{names[i]}", Shortest(BitConverter.ToSingle(raw, NativeTheme.TransformHeader + 4 * i)));
            }
            section.Int(key + ".timing_function", curve);
            ThemeCurve(section, key + ".curve", timing, unchecked((int)curve));
        }
    }

    // TA_CUBIC_BEZIER: eTimingFunctionType, then the two control points.
    private static void ThemeCurve(Toml.Section section, string key, IntPtr timing, int id)
    {
        if (timing == IntPtr.Zero)
        {
            section.Str(key + "_error", "no handle for " + NativeTheme.VSCLASS_TIMINGFUNCTION);
            return;
        }
        int first = NativeTheme.GetThemeTimingFunction(timing, id, null, 0, out uint size);
        section.Str(key + "_size_result", Hresult(first));
        if (first != NativeTheme.MORE_DATA || size < 4 || size > 1024)
        {
            section.Str(key + "_error", $"no size of a TA_TIMINGFUNCTION from the first call (size {size.ToString(CultureInfo.InvariantCulture)})");
            return;
        }
        byte[] raw = new byte[size];
        int second = NativeTheme.GetThemeTimingFunction(timing, id, raw, size, out _);
        section.Str(key + "_result", Hresult(second));
        if (second != 0)
        {
            return;
        }
        section.Str(key + "_raw", Convert.ToHexString(raw));
        if (BitConverter.ToInt32(raw, 0) != NativeTheme.TTFT_CUBIC_BEZIER || raw.Length < 20)
        {
            section.Str(key + "_error", "no TA_CUBIC_BEZIER");
            return;
        }
        section.Lines.Add($"{key} = [{string.Join(", ", Enumerable.Range(0, 4).Select(i => Number(Shortest(BitConverter.ToSingle(raw, 4 + 4 * i)))))}]");
    }

    // ── motions ─────────────────────────────────────────────────────────────

    // A picture on the screen: the last capture that showed the one before it,
    // the first capture that showed it, its pixels (B, G, R, unused).
    private sealed record Shown(double Before, double At, byte[] Pixels);

    private sealed class Recording
    {
        public List<Shown> Pictures { get; } = new();

        public int Captures { get; set; }

        public double LongestGap { get; set; }
    }

    // A backdrop's channel this far from black is no longer the backdrop.
    private const int BackdropTolerance = 3;

    private async Task MotionsCase()
    {
        Toml.Section section = Probe("rw", "motions");
        bool read = NativeMotion.GetClientAreaAnimation(out bool enabled);
        section.Str("client_area_animation_found", read ? enabled.ToString() : "not read");
        section.Str("ui_settings_animations_enabled_found", Try(() => new UISettings().AnimationsEnabled.ToString()));
        bool turnOn = read && !enabled;
        if (turnOn)
        {
            section.Bool("client_area_animation_set_on", NativeMotion.SetClientAreaAnimation(true));
            await Task.Delay(1000);
        }
        section.Str("client_area_animation", NativeMotion.GetClientAreaAnimation(out bool now) ? now.ToString() : "not read");
        section.Str("ui_settings_animations_enabled", Try(() => new UISettings().AnimationsEnabled.ToString()));
        section.Num("rasterization_scale", root!.XamlRoot.RasterizationScale);
        section.Str("recorder", "GDI captures of screen_rect, at least 4 ms apart, from 200 ms before the action; only the pictures that differ from the one before are kept");
        section.Str("panel_columns", "last ms that showed the picture before, first ms that showed this one; top, bottom, left and right px in screen_rect that differ from the black backdrop (-1: none); bottom's distance from the panel's at rest; the panel's light against its light at rest, which over black is its opacity");
        section.Str("fill_columns", "last ms that showed the picture before, first ms that showed this one; first and last px of the fill in screen_rect (-1: none)");
        Brush? background = root.Background;
        try
        {
            await MotionPart(section, "progress", ProgressMotions);
            // Black: the panels' shadows do not show on it.
            root.Background = new SolidColorBrush(Colors.Black);
            await MotionPart(section, "flyout", FlyoutMotions);
            await MotionPart(section, "calendar", CalendarMotions);
            await MotionPart(section, "tooltip", ToolTipMotions);
        }
        finally
        {
            root.Background = background;
            if (turnOn)
            {
                section.Bool("client_area_animation_restored", NativeMotion.SetClientAreaAnimation(false));
            }
            await Task.Delay(500);
        }
    }

    // One control's failure is recorded, and the controls after it still run.
    private async Task MotionPart(Toml.Section section, string name, Func<Task> part)
    {
        try
        {
            await part();
        }
        catch (Exception e)
        {
            section.Str(name + ".error", e.ToString());
            errors.Add($"motions, {name}: {e.Message}");
        }
        ClosePopups();
        MovePointer(0, 0);
        await Task.Delay(500);
    }

    private async Task ProgressMotions()
    {
        ProgressBar bar = new() { Minimum = 0, Maximum = 100, Value = 20, Width = 400 };
        Grid host = WhiteHost(bar);
        try
        {
            MovePointer(0, 0);
            await Task.Delay(SettleMilliseconds);
            RectInt32 rect = ScreenRect(bar);
            FrameworkElement? fill = FindNamed(bar, "DeterminateProgressBarIndicator");
            foreach ((string name, double to) in new[]
            {
                ("first_up", 80.0), ("first_down", 20.0), ("second_up", 80.0), ("second_down", 20.0),
            })
            {
                Pass pass = new(Probe("rw", "motions_progress_" + name));
                pass.Section.Num("value_from", bar.Value);
                pass.Section.Num("value_to", to);
                Recording recording = await RunMotion(pass, rect, 1500, $"Value = {Number(to)}", () => bar.Value = to, () =>
                    fill is null ? "no DeterminateProgressBarIndicator" : $"fill {PlaceText(fill, bar)} width {Number(fill.ActualWidth)}");
                pass.Section.Str("indicator_length_delta", Try(() => Number(bar.TemplateSettings.IndicatorLengthDelta)));
                FillRows(pass.Section, rect, recording);
                SaveRecording(pass, "motions_progress_" + name, rect, recording);
                await Task.Delay(500);
            }
        }
        finally
        {
            root!.Children.Remove(host);
            await Task.Delay(500);
        }
    }

    private async Task FlyoutMotions()
    {
        Button button = new()
        {
            Content = "Flyout",
            Width = 120,
            HorizontalAlignment = HorizontalAlignment.Left,
            VerticalAlignment = VerticalAlignment.Top,
            Margin = new Thickness(340, 24, 0, 0),
        };
        Flyout flyout = new()
        {
            Placement = FlyoutPlacementMode.Bottom,
            Content = new Border { Width = 160, Height = 60 },
        };
        Pass? running = null;
        flyout.Opened += (_, _) => running?.Act("Opened");
        flyout.Closed += (_, _) => running?.Act("Closed");
        await PanelMotions("flyout", button, 170, pass => running = pass,
            ("ShowAt", () => flyout.ShowAt(button)), ("Hide", () => flyout.Hide()),
            section => section.Str("is_constrained_to_root_bounds", Try(() => flyout.IsConstrainedToRootBounds.ToString())));
    }

    private async Task CalendarMotions()
    {
        CalendarDatePicker picker = new()
        {
            Width = 200,
            Date = new DateTimeOffset(new DateTime(2027, 1, 13, 12, 0, 0, DateTimeKind.Local)),
            HorizontalAlignment = HorizontalAlignment.Left,
            VerticalAlignment = VerticalAlignment.Top,
            Margin = new Thickness(300, 24, 0, 0),
        };
        Pass? running = null;
        picker.Opened += (_, _) => running?.Act("Opened");
        picker.Closed += (_, _) => running?.Act("Closed");
        await PanelMotions("calendar", picker, 430, pass => running = pass,
            ("IsCalendarOpen = true", () => picker.IsCalendarOpen = true), ("IsCalendarOpen = false", () => picker.IsCalendarOpen = false),
            _ => { });
    }

    // `owner`'s panel below it shown and hidden twice, each recorded in a strip
    // through its middle, 24 wide (a wide capture takes longer than a frame),
    // from the owner's bottom down.
    private async Task PanelMotions(string name, FrameworkElement owner, double height, Action<Pass> running,
        (string Text, Action Act) show, (string Text, Action Act) hide, Action<Toml.Section> atRest)
    {
        root!.Children.Add(owner);
        try
        {
            MovePointer(0, 0);
            await Task.Delay(SettleMilliseconds);
            RectInt32 place = ScreenRect(owner);
            RectInt32 client = ScreenRect(root);
            int top = place.Y + place.Height;
            RectInt32 strip = new(place.X + place.Width / 2 - Px(12), top, Px(24), Math.Min(Px(height), client.Y + client.Height - top));
            foreach (string time in new[] { "first", "second" })
            {
                Pass open = new(Probe("rw", $"motions_{name}_{time}_show"));
                running(open);
                Recording shown = await RunMotion(open, strip, 1600, show.Text, show.Act, PopupText);
                PanelRows(open.Section, strip, shown, true);
                SaveRecording(open, $"motions_{name}_{time}_show", strip, shown);
                PanelAtRest(open.Section, $"motions_{name}_{time}");
                atRest(open.Section);
                await Task.Delay(800);

                Pass close = new(Probe("rw", $"motions_{name}_{time}_hide"));
                running(close);
                Recording hidden = await RunMotion(close, strip, 1200, hide.Text, hide.Act, PopupText);
                PanelRows(close.Section, strip, hidden, false);
                SaveRecording(close, $"motions_{name}_{time}_hide", strip, hidden);
                await WaitFor(() => OpenPopups().Count == 0, EventTimeoutMilliseconds);
                await Task.Delay(1000);
            }
        }
        finally
        {
            ClosePopups();
            root.Children.Remove(owner);
            await Task.Delay(500);
        }
    }

    private async Task ToolTipMotions()
    {
        Button button = new()
        {
            Content = "Button",
            Width = 120,
            HorizontalAlignment = HorizontalAlignment.Left,
            VerticalAlignment = VerticalAlignment.Top,
            Margin = new Thickness(300, 200, 0, 0),
        };
        ToolTip tip = new() { Content = "Tooltip" };
        Pass? running = null;
        tip.Opened += (_, _) => running?.Act("Opened");
        tip.Closed += (_, _) => running?.Act("Closed");
        ToolTipService.SetToolTip(button, tip);
        root!.Children.Add(button);
        try
        {
            MovePointer(0, 0);
            await Task.Delay(SettleMilliseconds);
            (int x, int y) = Centre(ScreenRect(button));
            // W-38: the tooltip's bottom is 20 above the pointer, its middle
            // at the pointer's x, its size 58 x 32.
            RectInt32 area = new(x - Px(40), y - Px(72), Px(80), Px(55));
            bool hoverRead = NativeProbe.GetMouseHoverTime(out uint hover);
            foreach (string time in new[] { "first", "second" })
            {
                Pass open = new(Probe("rw", $"motions_tooltip_{time}_show"));
                running = open;
                open.Section.Str("mouse_hover_time", hoverRead ? hover.ToString(CultureInfo.InvariantCulture) : "not read");
                open.Section.Point("pointer", x, y);
                // It opens after twice the hover time (windows.md D39).
                Recording shown = await RunMotion(open, area, 200 + 2 * (hoverRead ? hover : 1000) + 1200,
                    "pointer moved onto the button", () => MovePointer(x, y), PopupText);
                PanelRows(open.Section, area, shown, true);
                SaveRecording(open, $"motions_tooltip_{time}_show", area, shown);
                open.Section.Bool("is_open", tip.IsOpen);
                PanelAtRest(open.Section, $"motions_tooltip_{time}");
                await Task.Delay(500);

                Pass close = new(Probe("rw", $"motions_tooltip_{time}_hide"));
                running = close;
                Recording hidden = await RunMotion(close, area, 1500, "pointer moved off the window", () => MovePointer(0, 0), PopupText);
                PanelRows(close.Section, area, hidden, false);
                SaveRecording(close, $"motions_tooltip_{time}_hide", area, hidden);
                close.Section.Bool("is_open", tip.IsOpen);
                await Task.Delay(1500);
            }
        }
        finally
        {
            tip.IsOpen = false;
            MovePointer(0, 0);
            ToolTipService.SetToolTip(button, null);
            root.Children.Remove(button);
            await Task.Delay(500);
        }
    }

    // Records `rect` from now to `milliseconds`, with the action at 200 ms;
    // `state`, what the elements say, read at each of XAML's frames, a line
    // per change.
    private static async Task<Recording> RunMotion(Pass pass, RectInt32 rect, double milliseconds, string text, Action act, Func<string> state)
    {
        List<string> changes = new();
        string? last = null;
        EventHandler<object> rendering = (_, _) =>
        {
            string current = Try(state);
            if (current != last)
            {
                changes.Add($"{pass.Clock.Elapsed.TotalMilliseconds.ToString("F1", CultureInfo.InvariantCulture)} ms {current}");
                last = current;
            }
        };
        pass.Clock.Start();
        Task<Recording> recording = RecordShown(pass, rect, milliseconds);
        CompositionTarget.Rendering += rendering;
        try
        {
            await Task.Delay(200);
            double at = pass.Clock.Elapsed.TotalMilliseconds;
            pass.Act(text);
            act();
            Recording result = await recording;
            pass.Section.Num("action_ms", at);
            List<Shown> after = result.Pictures.Skip(1).Where(picture => picture.At >= at).ToList();
            if (after.Count > 0)
            {
                pass.Section.Num("first_change_after_action_ms", after[0].At - at);
                pass.Section.Num("last_change_after_action_ms", after[^1].At - at);
            }
            else
            {
                pass.Section.Str("first_change_after_action_ms", "none");
            }
            pass.Section.StrArray("elements", changes);
            return result;
        }
        finally
        {
            CompositionTarget.Rendering -= rendering;
            await recording;
        }
    }

    private static Task<Recording> RecordShown(Pass pass, RectInt32 rect, double milliseconds) => Task.Run(() =>
    {
        Recording result = new();
        byte[]? previous = null;
        double before = 0;
        using System.Drawing.Bitmap bitmap = new(rect.Width, rect.Height, System.Drawing.Imaging.PixelFormat.Format32bppRgb);
        while (pass.Clock.Elapsed.TotalMilliseconds < milliseconds && result.Pictures.Count < 600)
        {
            double at = pass.Clock.Elapsed.TotalMilliseconds;
            using (System.Drawing.Graphics graphics = System.Drawing.Graphics.FromImage(bitmap))
            {
                graphics.CopyFromScreen(rect.X, rect.Y, 0, 0, new System.Drawing.Size(rect.Width, rect.Height));
            }
            byte[] pixels = PixelBytes(bitmap);
            if (previous is null || !previous.AsSpan().SequenceEqual(pixels))
            {
                result.Pictures.Add(new Shown(before, at, pixels));
                previous = pixels;
            }
            result.LongestGap = Math.Max(result.LongestGap, at - before);
            result.Captures++;
            before = at;
            // Not Thread.Sleep(4): it lasts up to the system's 15.6 ms tick.
            while (pass.Clock.Elapsed.TotalMilliseconds - at < 4)
            {
                Thread.Sleep(0);
            }
        }
        return result;
    });

    private static byte[] PixelBytes(System.Drawing.Bitmap bitmap)
    {
        int row = bitmap.Width * 4;
        byte[] pixels = new byte[row * bitmap.Height];
        System.Drawing.Imaging.BitmapData data = bitmap.LockBits(new System.Drawing.Rectangle(0, 0, bitmap.Width, bitmap.Height),
            System.Drawing.Imaging.ImageLockMode.ReadOnly, System.Drawing.Imaging.PixelFormat.Format32bppRgb);
        try
        {
            for (int y = 0; y < bitmap.Height; y++)
            {
                Marshal.Copy(IntPtr.Add(data.Scan0, y * data.Stride), pixels, y * row, row);
            }
        }
        finally
        {
            bitmap.UnlockBits(data);
        }
        for (int i = 3; i < pixels.Length; i += 4)
        {
            pixels[i] = 0;
        }
        return pixels;
    }

    // The pictures side by side, or below each other when they are wider than
    // high.
    private void SaveRecording(Pass pass, string name, RectInt32 rect, Recording recording)
    {
        Toml.Section section = pass.Section;
        section.Rect("screen_rect", rect);
        Signed(section, "captures", recording.Captures);
        section.Num("longest_gap_between_captures_ms", recording.LongestGap);
        Signed(section, "pictures", recording.Pictures.Count);
        section.StrArray("actions", pass.Actions);
        if (recording.Pictures.Count == 0)
        {
            return;
        }
        bool below = rect.Width > rect.Height;
        // The sheet's longer side stays below 32768.
        int count = Math.Min(recording.Pictures.Count, 32767 / (below ? rect.Height : rect.Width));
        using System.Drawing.Bitmap sheet = new(below ? rect.Width : rect.Width * count, below ? rect.Height * count : rect.Height);
        using (System.Drawing.Graphics graphics = System.Drawing.Graphics.FromImage(sheet))
        {
            for (int i = 0; i < count; i++)
            {
                byte[] pixels = recording.Pictures[i].Pixels;
                using System.Drawing.Bitmap picture = new(rect.Width, rect.Height, System.Drawing.Imaging.PixelFormat.Format32bppRgb);
                System.Drawing.Imaging.BitmapData data = picture.LockBits(new System.Drawing.Rectangle(0, 0, rect.Width, rect.Height),
                    System.Drawing.Imaging.ImageLockMode.WriteOnly, System.Drawing.Imaging.PixelFormat.Format32bppRgb);
                for (int y = 0; y < rect.Height; y++)
                {
                    Marshal.Copy(pixels, y * rect.Width * 4, IntPtr.Add(data.Scan0, y * data.Stride), rect.Width * 4);
                }
                picture.UnlockBits(data);
                graphics.DrawImageUnscaled(picture, below ? 0 : i * rect.Width, below ? i * rect.Height : 0);
            }
        }
        string file = $"rw-{probeSet}-{name}.png";
        sheet.Save(Path.Combine(outDir, file), System.Drawing.Imaging.ImageFormat.Png);
        section.Str("png", file);
    }

    private static void FillRows(Toml.Section section, RectInt32 rect, Recording recording)
    {
        if (recording.Pictures.Count == 0)
        {
            section.Str("frames_error", "no captures");
            return;
        }
        // The fill's colour: the first picture, 5 % along the middle row (the
        // value is 20 % or more there).
        int row = rect.Height / 2 * rect.Width * 4;
        int sample = row + rect.Width / 20 * 4;
        byte[] first = recording.Pictures[0].Pixels;
        section.Str("fill_colour", $"#{first[sample + 2]:x2}{first[sample + 1]:x2}{first[sample]:x2}");
        List<string> rows = new();
        foreach (Shown picture in recording.Pictures)
        {
            int from = -1, to = -1;
            for (int x = 0; x < rect.Width; x++)
            {
                int at = row + x * 4;
                if (Enumerable.Range(0, 3).All(channel => Math.Abs(picture.Pixels[at + channel] - first[sample + channel]) <= 24))
                {
                    from = from < 0 ? x : from;
                    to = x;
                }
            }
            rows.Add($"[{Number(picture.Before)}, {Number(picture.At)}, {from}, {to}]");
        }
        section.Lines.Add($"frames = [{string.Join(", ", rows)}]");
    }

    private static (int Top, int Bottom, int Left, int Right) PanelBox(byte[] pixels, RectInt32 rect)
    {
        int top = -1, bottom = -1, left = int.MaxValue, right = -1;
        for (int y = 0; y < rect.Height; y++)
        {
            for (int x = 0; x < rect.Width; x++)
            {
                int at = (y * rect.Width + x) * 4;
                if (Math.Max(pixels[at], Math.Max(pixels[at + 1], pixels[at + 2])) <= BackdropTolerance)
                {
                    continue;
                }
                top = top < 0 ? y : top;
                bottom = y;
                left = Math.Min(left, x);
                right = Math.Max(right, x);
            }
        }
        return (top, bottom, right < 0 ? -1 : left, right);
    }

    // At rest is the last picture of a show, the first of a hide.
    private static void PanelRows(Toml.Section section, RectInt32 rect, Recording recording, bool shown)
    {
        if (recording.Pictures.Count == 0)
        {
            section.Str("frames_error", "no captures");
            return;
        }
        byte[] rest = recording.Pictures[shown ? ^1 : 0].Pixels;
        (int Top, int Bottom, int Left, int Right) still = PanelBox(rest, rect);
        if (still.Bottom < 0)
        {
            section.Str("frames_error", "no panel in the picture at rest");
        }
        List<string> rows = new();
        foreach (Shown picture in recording.Pictures)
        {
            (int top, int bottom, int left, int right) = PanelBox(picture.Pixels, rect);
            string moved = "\"none\"";
            string opacity = "0.0";
            if (bottom >= 0 && still.Bottom >= 0)
            {
                int shift = bottom - still.Bottom;
                long light = 0, whole = 0;
                // The panel's rows that are seen, each against the same row
                // of the panel at rest.
                for (int y = top; y <= bottom; y++)
                {
                    if (y - shift < still.Top)
                    {
                        continue;
                    }
                    for (int x = 0; x < rect.Width; x++)
                    {
                        int here = (y * rect.Width + x) * 4;
                        int there = ((y - shift) * rect.Width + x) * 4;
                        light += picture.Pixels[here] + picture.Pixels[here + 1] + picture.Pixels[here + 2];
                        whole += rest[there] + rest[there + 1] + rest[there + 2];
                    }
                }
                moved = shift.ToString(CultureInfo.InvariantCulture);
                opacity = whole == 0 ? "\"none\"" : Number(Math.Round((double)light / whole, 4));
            }
            rows.Add($"[{Number(picture.Before)}, {Number(picture.At)}, {top}, {bottom}, {left}, {right}, {moved}, {opacity}]");
        }
        section.Lines.Add($"frames = [{string.Join(", ", rows)}]");
    }

    private void PanelAtRest(Toml.Section section, string name)
    {
        using System.Drawing.Bitmap shot = Grab();
        SaveShot(section, "rest_png", shot, "rw", name + "_rest", WindowDevice(), 0);
        foreach (Popup popup in OpenPopups())
        {
            if (popup.Child is not FrameworkElement child)
            {
                continue;
            }
            Element(section, "rest_panel", child, root);
            // FlyoutBase puts its transition on the popup, or, for a popup in
            // a window of its own, on the child's child (PreparePopupTheme).
            section.Str("popup_child_transitions", Try(() => TransitionsText(popup.ChildTransitions)));
            section.Str("grandchild_transitions", Try(() =>
                VisualTreeHelper.GetChildrenCount(child) > 0 && VisualTreeHelper.GetChild(child, 0) is UIElement inner ? TransitionsText(inner.Transitions) : "no child"));
            return;
        }
        section.Str("rest_panel_error", "no open popup with a child");
    }

    // The open popup's child and its first child: what moves is the first or
    // the second (see PanelAtRest). XAML keeps a transition's own opacity and
    // offset (UIElement.TransitionTarget) out of these properties: a motion
    // not seen here is in the pictures alone.
    private string PopupText()
    {
        List<string> texts = new();
        foreach (Popup popup in OpenPopups())
        {
            if (popup.Child is not FrameworkElement child)
            {
                texts.Add("popup without a child");
                continue;
            }
            string text = $"{child.GetType().Name} {PlaceText(child, root)}";
            if (VisualTreeHelper.GetChildrenCount(child) > 0 && VisualTreeHelper.GetChild(child, 0) is FrameworkElement inner)
            {
                text += $" > {inner.GetType().Name} {PlaceText(inner, root)}";
            }
            texts.Add(text);
        }
        return texts.Count == 0 ? "no popup" : string.Join(" | ", texts);
    }

    private static string PlaceText(FrameworkElement element, UIElement? relativeTo)
    {
        Point at = element.TransformToVisual(relativeTo).TransformPoint(new Point(0, 0));
        return $"at {Number(at.X)},{Number(at.Y)} opacity {Number(element.Opacity)} transform {TransformText(element)} translation {Number(element.Translation.X)},{Number(element.Translation.Y)}";
    }
}

// The visual style's animations. The functions: uxtheme.h, documented at
// https://learn.microsoft.com/windows/win32/api/uxtheme/nf-uxtheme-getthemeanimationproperty,
// -getthemeanimationtransform, -getthemetimingfunction, -openthemedata and
// -closethemedata. The structures and their enumerations: uxtheme.h, as the
// Windows metadata gives them (Windows.Win32.UI.Controls). The storyboards,
// targets and class names: vsanimation.h of the Windows SDK (not vsstyle.h),
// the header WinUI's ThemeGenerator.cpp includes.
internal static class NativeTheme
{
    // vsanimation.h, there in capitals; spelled here as WinUI passes them
    // (ThemeGenerator.cpp, AddTimelines).
    public const string VSCLASS_ANIMATIONS = "Animations";
    public const string VSCLASS_TIMINGFUNCTION = "timingfunction";
    // vsanimation.h, enum ANIMATIONSPARTS.
    public const int TAS_REPOSITION = 3;
    public const int TAS_FADEIN = 4;
    public const int TAS_FADEOUT = 5;
    public const int TAS_SHOWPOPUP = 18;
    public const int TAS_HIDEPOPUP = 19;
    // vsanimation.h, enums REPOSITIONSTATES, FADEINSTATES, FADEOUTSTATES,
    // SHOWPOPUPSTATES and HIDEPOPUPSTATES: the one target of each.
    public const int TA_REPOSITION_TARGET = 1;
    public const int TA_FADEIN_SHOWN = 1;
    public const int TA_FADEOUT_HIDDEN = 1;
    public const int TA_SHOWPOPUP_TARGET = 1;
    public const int TA_HIDEPOPUP_TARGET = 1;
    // uxtheme.h, enum TA_PROPERTY.
    public const int TAP_FLAGS = 0;
    public const int TAP_TRANSFORMCOUNT = 1;
    public const int TAP_STAGGERDELAY = 2;
    public const int TAP_STAGGERDELAYCAP = 3;
    public const int TAP_STAGGERDELAYFACTOR = 4;
    public const int TAP_ZORDER = 5;
    // uxtheme.h, enum TA_TRANSFORM_TYPE.
    public const int TATT_TRANSLATE_2D = 0;
    public const int TATT_SCALE_2D = 1;
    public const int TATT_OPACITY = 2;
    public const int TATT_CLIP = 3;
    // uxtheme.h, enum TA_TRANSFORM_FLAG.
    public const int TATF_TARGETVALUES_USER = 1;
    public const int TATF_HASINITIALVALUES = 2;
    public const int TATF_HASORIGINVALUES = 4;
    // uxtheme.h, enum TA_TIMINGFUNCTION_TYPE.
    public const int TTFT_CUBIC_BEZIER = 1;
    // HRESULT_FROM_WIN32(ERROR_MORE_DATA), what the first call, without a
    // buffer, answers (ThemeGenerator.cpp, RetrieveTransform).
    public const int MORE_DATA = unchecked((int)0x800700EA);
    // uxtheme.h, sizeof(TA_TRANSFORM): five fields of 4 bytes.
    public const int TransformHeader = 20;

    // The floats after the header: uxtheme.h, TA_TRANSFORM_2D (rX to
    // rOriginY), TA_TRANSFORM_OPACITY and TA_TRANSFORM_CLIP. WinUI reads a
    // clip as a TA_TRANSFORM_2D: its `raw` bytes settle which it is.
    public static readonly string[] Transform2D = { "x", "y", "initial_x", "initial_y", "origin_x", "origin_y" };
    public static readonly string[] TransformOpacity = { "opacity", "initial_opacity" };
    public static readonly string[] TransformClip = { "left", "top", "right", "bottom", "initial_left", "initial_top", "initial_right", "initial_bottom" };

    [DllImport("uxtheme.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    public static extern IntPtr OpenThemeData(IntPtr hwnd, string classList);

    [DllImport("uxtheme.dll")]
    public static extern int CloseThemeData(IntPtr theme);

    [DllImport("uxtheme.dll")]
    public static extern int GetThemeAnimationProperty(IntPtr theme, int storyboard, int target, int property, out uint value, uint size, out uint sizeOut);

    [DllImport("uxtheme.dll")]
    public static extern int GetThemeAnimationTransform(IntPtr theme, int storyboard, int target, uint index, [Out] byte[]? transform, uint size, out uint sizeOut);

    [DllImport("uxtheme.dll")]
    public static extern int GetThemeTimingFunction(IntPtr theme, int timingFunction, [Out] byte[]? function, uint size, out uint sizeOut);

    public static List<string> Missing()
    {
        string[] names = { nameof(OpenThemeData), nameof(CloseThemeData), nameof(GetThemeAnimationProperty), nameof(GetThemeAnimationTransform), nameof(GetThemeTimingFunction) };
        IntPtr library = NativeLibrary.Load("uxtheme.dll");
        try
        {
            return names.Where(name => !NativeLibrary.TryGetExport(library, name, out _)).ToList();
        }
        finally
        {
            NativeLibrary.Free(library);
        }
    }
}
