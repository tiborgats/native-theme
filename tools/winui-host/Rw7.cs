// Plan rw7's host cases (run.ps1 -Plan rw7): what was still open of Windows
// on 1 January 2027, and the parts of the 0.8.4 specification's RW7 that need
// no showcase. Each runs only when --rw-case names it, writes tables
// [rw.<set>.<case>...] and PNGs rw-<set>-<case>...png, and records its own
// failure (RwCase's guard), so the cases after it still run:
//   glyphs           the menu's check (E73E), the submenu's arrow (E974), the
//                    field's arrow (E70D) for a check against the fit M8: the
//                    outline GDI+ gives of each from Segoe Fluent Icons and
//                    from Segoe MDL2 Assets at an em of 1000 (points, types,
//                    box, the font's em, ascent and descent, the glyph's
//                    index); each as a FontIcon, black on white, at 12, 24 and
//                    96; and both as a menu draws them: box, brush, size,
//                    pixels
//   combo_keys       E103 to E106: the open list under F4, Alt+Up, Alt+Down,
//                    Tab, Enter, Escape and typed letters, a plain box and an
//                    editable one: after each key whether it is open, the
//                    chosen row and the focused element
//   list_keys        E107, E109: a ListView of five rows, Tab and Shift+Tab
//                    into it with no row chosen (the first row enabled and
//                    disabled, and after an earlier focus), and Shift with the
//                    moving keys
//   sidebar_keys     E108: a NavigationView with a menu and a footer and no
//                    item chosen, Tab and Shift+Tab into it
//   dialog_keys      E127: a ContentDialog with a default button and a TextBox,
//                    a NumberBox or an editable ComboBox in it, a key typed
//                    and not taken, then Enter, in a second dialog Escape,
//                    pressed and 800 ms later released: after each the
//                    dialog's state and result, the field's value and text,
//                    and whether KeyDown and KeyUp were handled as they came
//                    to the dialog's content and to the dialog
//   ring_return      RW7: the ring of a Button focused by Tab and by a click
//                    while another window is active and after the return, by
//                    Activate, by a click on the title bar and by Alt+Tab
//   context_press    RW7: an open context menu and a press outside it: whether
//                    it closes at the press or at the release, and whether the
//                    press also reaches what lies under it
//   wheel_lines      RW7: SPI_GETWHEELSCROLLLINES as found, then set to 1 and
//                    10 (put back after): the offset after each notch of a
//                    ScrollViewer 200 and one 400 high, a ListView, a TextBox
//   title_bar_maximized  the system's title bar of the maximized window, light
//                    and with DWMWA_USE_IMMERSIVE_DARK_MODE set to 1, active
//                    and inactive: its box, a row through its middle, and a
//                    column from its top to 24 below it, left of the middle
//   calendar_keys    a CalendarDatePicker with a date and the keyboard's focus,
//                    Enter, then Space, held for 1.5 s with the system's
//                    repeats and let go: after each press whether the calendar
//                    is open, the date and the focused element
//   theme_times      (Rw7Motion.cs) the system's visual style asked for the
//                    times of the animations WinUI takes from it: start,
//                    duration, initial and final values, the curve's points
//   motions          (Rw7Motion.cs) a ProgressBar's value, a Flyout, a
//                    CalendarDatePicker's calendar and a ToolTip frame by
//                    frame, from before the change: time, place, opacity
// The trials that type run again when the host's window loses the front
// (InFront, Rw8.cs); plan rw8 runs some of these cases again.
// At a display scale above 100 % the host's window is enlarged to the work
// area first (W-105: 800 x 600 device px hold 387 x 264 at 200 %).
using System.Globalization;
using System.Runtime.InteropServices;
using Microsoft.UI;
using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Media;
using Windows.Foundation;
using Windows.Graphics;

namespace WinUiHost;

public partial class App
{
    // Unlike RwCase, a case no --rw-case names does not run: the plans all and
    // rw keep their cases.
    private async Task Rw7Case(string name, Func<Task> pass)
    {
        if (rwCases.Contains(name))
        {
            await ProbeGuarded("rw_" + name, pass);
        }
    }

    private async Task Rw7Passes()
    {
        await Rw7Case("glyphs", () => InRoomyWindow("glyphs", GlyphsCase));
        await Rw7Case("combo_keys", () => ComboKeysCase(false, true));
        await Rw7Case("list_keys", ListKeysCase);
        await Rw7Case("sidebar_keys", SidebarKeysCase);
        await Rw7Case("dialog_keys", DialogKeysCase);
        await Rw7Case("ring_return", () => RingReturnCase(new[] { "tab", "click" }, new[] { "activate", "title_bar", "alt_tab" }));
        await Rw7Case("context_press", ContextPressCase);
        await Rw7Case("wheel_lines", WheelLinesCase);
        await Rw7Case("title_bar_maximized", TitleBarMaximizedCase);
        await Rw7Case("calendar_keys", () => CalendarKeysCase(null));
        await Rw7Case("theme_times", ThemeTimesCase);
        await Rw7Case("motions", MotionsCase);
    }

    private async Task TitleBarMaximizedCase()
    {
        Toml.Section section = Probe("rw", "title_bar_maximized");
        IntPtr hwnd = WinRT.Interop.WindowNative.GetWindowHandle(window);
        if (window!.AppWindow.Presenter is not OverlappedPresenter presenter)
        {
            section.Str("error", "the window's presenter is no OverlappedPresenter");
            return;
        }
        int read = NativeRw.DwmGetWindowAttribute(hwnd, NativeRw.DWMWA_USE_IMMERSIVE_DARK_MODE, out uint before, sizeof(uint));
        section.Str("immersive_dark_mode_before", read == 0 ? $"0x{before:X8}" : $"error 0x{read:X8}");
        section.Num("rasterization_scale", root!.XamlRoot.RasterizationScale);
        MovePointer(0, DisplayArea.Primary.WorkArea.Height / 2);
        presenter.Maximize();
        try
        {
            foreach ((string scheme, uint dark) in new[] { ("light", 0u), ("dark", 1u) })
            {
                uint wanted = dark;
                int set = NativeRw.DwmSetWindowAttribute(hwnd, NativeRw.DWMWA_USE_IMMERSIVE_DARK_MODE, ref wanted, sizeof(uint));
                section.Str($"{scheme}.set", set == 0 ? "ok" : $"error 0x{set:X8}");
                if (!await BringToFront())
                {
                    CaseError(section, "title_bar_maximized", $"{scheme}: the host's window did not come to the front");
                    continue;
                }
                await Task.Delay(SettleMilliseconds);
                ReadMaximized(section, $"{scheme}_active", hwnd, presenter);
                Window other = new() { Title = "native-theme other window", Content = new Grid() };
                other.AppWindow.MoveAndResize(new RectInt32(560, 480, 400, 240));
                try
                {
                    other.Activate();
                    await Task.Delay(SettleMilliseconds);
                    ReadMaximized(section, $"{scheme}_inactive", hwnd, presenter);
                }
                finally
                {
                    other.Close();
                    window.Activate();
                    window.AppWindow.MoveInZOrderAtTop();
                    await Task.Delay(SettleMilliseconds);
                }
            }
        }
        finally
        {
            uint back = read == 0 ? before : 0;
            int restored = NativeRw.DwmSetWindowAttribute(hwnd, NativeRw.DWMWA_USE_IMMERSIVE_DARK_MODE, ref back, sizeof(uint));
            section.Str("immersive_dark_mode_restored", restored == 0 ? $"0x{back:X8}" : $"error 0x{restored:X8}");
            presenter.Restore();
            await Task.Delay(SettleMilliseconds);
        }
    }

    private void ReadMaximized(Toml.Section section, string state, IntPtr hwnd, OverlappedPresenter presenter)
    {
        section.Str($"{state}.presenter", presenter.State.ToString());
        ReadTitleBar(section, state, hwnd);
        RectInt32 frame = WindowDevice();
        int below = ClientOrigin().Y;
        using System.Drawing.Bitmap shot = Grab();
        int x = frame.X + frame.Width / 3;
        List<string> column = new();
        for (int y = Math.Max(0, frame.Y); y < below + Px(24); y++)
        {
            column.Add($"{y}: {Pixel(shot, x, y)}");
        }
        section.Num($"{state}.column_x", x);
        section.StrArray($"{state}.column", column);
    }

    private async Task InRoomyWindow(string name, Func<Task> pass)
    {
        AppWindow appWindow = window!.AppWindow;
        RectInt32 before = new(appWindow.Position.X, appWindow.Position.Y, appWindow.Size.Width, appWindow.Size.Height);
        double scale = root!.XamlRoot.RasterizationScale;
        if (scale > 1)
        {
            appWindow.MoveAndResize(DisplayArea.Primary.WorkArea);
            await Task.Delay(SettleMilliseconds);
        }
        Toml.Section section = Probe("rw", name + "_window");
        section.Num("rasterization_scale", scale);
        section.Size("root", root.ActualWidth, root.ActualHeight);
        section.Str("actual_theme", root.ActualTheme.ToString());
        try
        {
            await pass();
        }
        finally
        {
            if (scale > 1)
            {
                appWindow.MoveAndResize(before);
                await Task.Delay(SettleMilliseconds);
            }
        }
    }

    // ── keys ────────────────────────────────────────────────────────────────

    private static readonly Dictionary<string, Action> Rw7Keys = new()
    {
        ["down"] = () => NativeRw7.Press(NativeRw.VK_DOWN),
        ["enter"] = () => NativeRw7.Press(NativeRw7.VK_RETURN),
        ["escape"] = () => NativeRw7.Press(NativeProbe.VK_ESCAPE),
        ["space"] = () => NativeRw7.Press(NativeProbe.VK_SPACE),
        ["f4"] = () => NativeRw7.Press(NativeRw7.VK_F4),
        ["tab"] = () => NativeRw7.Press(NativeProbe.VK_TAB),
        ["enter_down"] = () => NativeRw7.Key(NativeRw7.VK_RETURN, true),
        ["enter_up"] = () => NativeRw7.Key(NativeRw7.VK_RETURN, false),
        ["space_down"] = () => NativeRw7.Key(NativeProbe.VK_SPACE, true),
        ["space_up"] = () => NativeRw7.Key(NativeProbe.VK_SPACE, false),
        ["up"] = () => NativeRw7.Press(NativeRw7.VK_UP),
        ["left"] = () => NativeRw7.Press(NativeRw7.VK_LEFT),
        ["right"] = () => NativeRw7.Press(NativeRw7.VK_RIGHT),
        ["home"] = () => NativeRw7.Press(NativeRw7.VK_HOME),
        ["end"] = () => NativeRw7.Press(NativeRw7.VK_END),
        ["page_up"] = () => NativeRw7.Press(NativeRw7.VK_PRIOR),
        ["page_down"] = () => NativeRw7.Press(NativeRw7.VK_NEXT),
        ["letter_b"] = () => NativeRw7.Press(NativeRw7.VK_B),
        ["shift_tab"] = () => NativeRw7.Press(NativeProbe.VK_TAB, NativeRw7.VK_SHIFT),
        ["alt_up"] = () => NativeRw7.Press(NativeRw7.VK_UP, NativeProbe.VK_MENU),
        ["alt_down"] = () => NativeRw7.Press(NativeRw.VK_DOWN, NativeProbe.VK_MENU),
        ["shift_up"] = () => NativeRw7.Press(NativeRw7.VK_UP, NativeRw7.VK_SHIFT),
        ["shift_down"] = () => NativeRw7.Press(NativeRw.VK_DOWN, NativeRw7.VK_SHIFT),
        ["shift_home"] = () => NativeRw7.Press(NativeRw7.VK_HOME, NativeRw7.VK_SHIFT),
        ["shift_end"] = () => NativeRw7.Press(NativeRw7.VK_END, NativeRw7.VK_SHIFT),
        ["shift_page_up"] = () => NativeRw7.Press(NativeRw7.VK_PRIOR, NativeRw7.VK_SHIFT),
        ["shift_page_down"] = () => NativeRw7.Press(NativeRw7.VK_NEXT, NativeRw7.VK_SHIFT),
        ["shift_space"] = () => NativeRw7.Press(NativeProbe.VK_SPACE, NativeRw7.VK_SHIFT),
        ["ctrl_down"] = () => NativeRw7.Press(NativeRw.VK_DOWN, NativeRw7.VK_CONTROL),
        ["ctrl_shift_up"] = () => NativeRw7.Press(NativeRw7.VK_UP, NativeRw7.VK_CONTROL, NativeRw7.VK_SHIFT),
    };

    // Presses each key in turn, 400 ms apart (within the 1000 ms of a word),
    // and records `state` before the first and after each; the host's window in
    // front before and after each key, else the trial ends (InFront).
    private async Task TypeSteps(Toml.Section section, string key, IEnumerable<string> steps, Func<string> state)
    {
        List<string> rows = new() { "start: " + state() };
        foreach (string step in steps)
        {
            RequireFront("before " + step);
            Rw7Keys[step]();
            await Task.Delay(400);
            RequireFront("after " + step);
            rows.Add($"{step}: {state()}");
        }
        section.StrArray(key, rows);
    }

    // The focused element's type, its name and, where it has one, its text.
    private string FocusedText()
    {
        object? focused = FocusManager.GetFocusedElement(root!.XamlRoot);
        string name = focused is FrameworkElement element && !string.IsNullOrEmpty(element.Name) ? $" '{element.Name}'" : "";
        string text = focused switch
        {
            TextBox box => $" text '{box.Text}' selected '{box.SelectedText}'",
            ContentControl { Content: string content } => $" '{content}'",
            MenuFlyoutItem item => $" '{item.Text}'",
            MenuFlyoutSubItem item => $" '{item.Text}'",
            MenuBarItem item => $" '{item.Title}'",
            _ => "",
        };
        return (focused?.GetType().Name ?? "none") + name + text;
    }

    // ── the glyphs ───────────────────────────────────────────────────────

    private static readonly (string Name, string Glyph)[] MenuGlyphs =
    {
        ("check_e73e", "\uE73E"), ("arrow_e974", "\uE974"), ("field_arrow_e70d", "\uE70D"),
    };

    private async Task GlyphsCase()
    {
        GlyphOutlines("glyphs_outline", MenuGlyphs);
        await GlyphIcons("glyphs_icons", MenuGlyphs, 12, 24, 96);

        Toml.Section drawn = Probe("rw", "glyphs_menu");
        ToggleMenuFlyoutItem toggle = new() { Text = "Toggle", IsChecked = true };
        MenuFlyoutSubItem sub = new() { Text = "Sub" };
        sub.Items.Add(new MenuFlyoutItem { Text = "Sub one" });
        MenuFlyout flyout = new();
        flyout.Items.Add(new MenuFlyoutItem { Text = "Plain" });
        flyout.Items.Add(toggle);
        flyout.Items.Add(sub);
        drawn.Bool("opened_event", await OpenFlyout(flyout, anchor!));
        try
        {
            using System.Drawing.Bitmap shot = Grab();
            foreach ((string key, FrameworkElement item, string part) in new (string, FrameworkElement, string)[]
            {
                ("check", toggle, "CheckGlyph"), ("arrow", sub, "SubItemChevron"),
            })
            {
                FrameworkElement? found = FindNamed(item, part);
                Element(drawn, key + ".box", found, item);
                drawn.Str(key + ".item_states", States(item));
                if (found is null)
                {
                    continue;
                }
                drawn.Num(key + ".opacity", found.Opacity);
                if (found is FontIcon icon)
                {
                    drawn.Str(key + ".foreground", BrushText(icon.Foreground));
                    drawn.Num(key + ".font_size", icon.FontSize);
                    drawn.Str(key + ".font_family", icon.FontFamily.Source);
                    drawn.Str(key + ".code", string.Join(" ", icon.Glyph.Select(c => ((int)c).ToString("X4", CultureInfo.InvariantCulture))));
                }
                RectInt32 box = Device(found);
                drawn.Str(key + ".beside", Pixel(shot, box.X - Px(3), box.Y + box.Height / 2));
                PixelGrid(drawn, key + ".pixels", shot, Grow(box, Px(1)));
            }
            FrameworkElement? panel = OpenPopups().Select(p => p.Child).OfType<FrameworkElement>().FirstOrDefault();
            if (panel is not null)
            {
                SaveShot(drawn, "png", shot, "rw", "glyphs_menu", Device(panel), Px(8));
            }
        }
        finally
        {
            await CloseFlyout(flyout);
        }
    }

    private void GlyphOutlines(string table, (string Name, string Glyph)[] glyphs)
    {
        Toml.Section fonts = Probe("rw", table);
        fonts.Str("symbol_theme_font_family", Try(() => Resources.TryGetValue("SymbolThemeFontFamily", out object? found) && found is FontFamily family ? family.Source : "not found"));
        fonts.Str("columns", "points: x, y (down) at an em of 1000 from the line's top left, GDI+'s type byte (0 start, 1 line, 3 cubic Bezier; 128 added at a figure's end)");
        foreach ((string key, string family) in new[] { ("fluent", "Segoe Fluent Icons"), ("mdl2", "Segoe MDL2 Assets") })
        {
            foreach ((string name, string glyph) in glyphs)
            {
                try
                {
                    GlyphOutline(fonts, $"{key}.{name}", family, glyph);
                }
                catch (Exception e)
                {
                    fonts.Str($"{key}.{name}.error", e.Message);
                }
            }
        }
    }

    private async Task GlyphIcons(string table, (string Name, string Glyph)[] glyphs, params int[] sizes)
    {
        Toml.Section icons = Probe("rw", table);
        StackPanel rows = new() { Background = new SolidColorBrush(Colors.White), Spacing = 8, Padding = new Thickness(8) };
        List<(string Key, FontIcon Icon)> shown = new();
        foreach ((string name, string glyph) in glyphs)
        {
            StackPanel row = new() { Orientation = Orientation.Horizontal, Spacing = 16 };
            foreach (int size in sizes)
            {
                FontIcon icon = new() { Glyph = glyph, FontSize = size, Foreground = new SolidColorBrush(Colors.Black) };
                row.Children.Add(icon);
                shown.Add(($"{name}.{size}", icon));
            }
            rows.Children.Add(row);
        }
        Grid host = ProbeHost(rows, 8);
        try
        {
            MovePointer(0, 0);
            await Task.Delay(SettleMilliseconds);
            using System.Drawing.Bitmap shot = Grab();
            foreach ((string key, FontIcon icon) in shown)
            {
                Element(icons, key + ".box", icon, rows);
                icons.Str(key + ".font_family", icon.FontFamily.Source);
                RectInt32 area = Grow(Device(icon), 2);
                InkBox(icons, key + ".ink", shot, area);
                if (icon.FontSize <= 24)
                {
                    PixelGrid(icons, key + ".pixels", shot, area);
                }
            }
            SaveShot(icons, "png", shot, "rw", table, Device(rows), 0);
        }
        finally
        {
            root!.Children.Remove(host);
            await Task.Delay(500);
        }
    }

    private static void GlyphOutline(Toml.Section section, string key, string familyName, string glyph)
    {
        const float em = 1000f;
        using System.Drawing.FontFamily family = new(familyName);
        System.Drawing.FontStyle style = System.Drawing.FontStyle.Regular;
        section.Str(key + ".family", family.Name);
        Signed(section, key + ".em_height", family.GetEmHeight(style));
        Signed(section, key + ".cell_ascent", family.GetCellAscent(style));
        Signed(section, key + ".cell_descent", family.GetCellDescent(style));
        section.Str(key + ".glyph_index", NativeRw7.GlyphIndex(family, glyph));
        using System.Drawing.StringFormat format = new(System.Drawing.StringFormat.GenericTypographic);
        using System.Drawing.Drawing2D.GraphicsPath path = new();
        path.AddString(glyph, family, (int)style, em, new System.Drawing.PointF(0, 0), format);
        Signed(section, key + ".point_count", path.PointCount);
        if (path.PointCount == 0)
        {
            return;
        }
        System.Drawing.RectangleF bounds = path.GetBounds();
        section.Rect(key + ".bounds", new Rect(bounds.X, bounds.Y, bounds.Width, bounds.Height));
        System.Drawing.PointF[] points = path.PathPoints;
        byte[] types = path.PathTypes;
        section.Lines.Add($"{key}.points = [{string.Join(", ", points.Select((p, i) => $"[{Number(p.X)}, {Number(p.Y)}, {types[i]}]"))}]");
    }

    // The box of the pixels inside `area` that are not white (`key`, or
    // "none").
    private static void InkBox(Toml.Section section, string key, System.Drawing.Bitmap shot, RectInt32 area)
    {
        int minX = int.MaxValue, minY = int.MaxValue, maxX = int.MinValue, maxY = int.MinValue;
        for (int y = Math.Max(0, area.Y); y < Math.Min(shot.Height, area.Y + area.Height); y++)
        {
            for (int x = Math.Max(0, area.X); x < Math.Min(shot.Width, area.X + area.Width); x++)
            {
                System.Drawing.Color c = shot.GetPixel(x, y);
                if (c.R == 255 && c.G == 255 && c.B == 255)
                {
                    continue;
                }
                minX = Math.Min(minX, x);
                minY = Math.Min(minY, y);
                maxX = Math.Max(maxX, x);
                maxY = Math.Max(maxY, y);
            }
        }
        if (maxX < minX)
        {
            section.Str(key, "none");
        }
        else
        {
            section.Rect(key, new RectInt32(minX, minY, maxX - minX + 1, maxY - minY + 1));
        }
    }

    // ── E103 to E109: the keys ───────────────────────────────────────────────

    private async Task ComboKeysCase(params bool[] kinds)
    {
        foreach (bool editable in kinds)
        {
            Button before = new() { Content = "Before" };
            ComboBox combo = new() { Width = 200, IsEditable = editable };
            foreach (string item in new[] { "Alpha", "Beta", "Gamma", "Bravo", "Delta" })
            {
                combo.Items.Add(item);
            }
            Button sink = new() { Content = "Sink" };
            StackPanel column = new() { Spacing = 16, HorizontalAlignment = HorizontalAlignment.Left };
            column.Children.Add(before);
            column.Children.Add(combo);
            column.Children.Add(sink);
            Grid host = ProbeHost(column, 40);
            try
            {
                MovePointer(0, 0);
                await Task.Delay(SettleMilliseconds);
                string kind = editable ? "editable" : "plain";
                // `start`: the chosen row at the opening, -1 none. In the
                // plain box Down twice focuses Gamma (2): from the chosen row
                // (Alpha) "b" finds Beta (1), from the focused one Bravo (3).
                (string Name, int Start, string[] Steps)[] trials = editable
                    ? new (string, int, string[])[]
                    {
                        ("f4", 0, new[] { "down", "f4" }),
                        ("alt_up", 0, new[] { "down", "alt_up" }),
                        ("alt_down", 0, new[] { "down", "alt_down" }),
                        ("tab", 0, new[] { "down", "tab", "tab" }),
                        ("enter", 0, new[] { "down", "enter" }),
                        ("escape", 0, new[] { "down", "escape" }),
                        ("letter_f4", 0, new[] { "letter_b", "f4" }),
                        ("letter_escape", 0, new[] { "letter_b", "escape" }),
                    }
                    : new (string, int, string[])[]
                    {
                        ("f4", 0, new[] { "down", "down", "f4" }),
                        ("alt_up", 0, new[] { "down", "down", "alt_up" }),
                        ("alt_down", 0, new[] { "down", "down", "alt_down" }),
                        ("tab", 0, new[] { "down", "down", "tab" }),
                        ("enter", 0, new[] { "down", "down", "enter" }),
                        ("escape", 0, new[] { "down", "down", "escape" }),
                        ("letter_after_down", 0, new[] { "down", "down", "letter_b" }),
                        ("letter_escape", 0, new[] { "letter_b", "escape" }),
                        ("letter_f4", 0, new[] { "letter_b", "f4" }),
                        ("letter_down_f4", 0, new[] { "letter_b", "down", "f4" }),
                        ("letter_space", 0, new[] { "letter_b", "space" }),
                        ("letter_enter", 0, new[] { "letter_b", "enter" }),
                        ("letter_from_second", 1, new[] { "letter_b" }),
                        ("letter_escape_from_none", -1, new[] { "letter_b", "escape" }),
                    };
                foreach ((string name, int start, string[] steps) in trials)
                {
                    Toml.Section section = Probe("rw", $"combo_keys_{kind}_{name}");
                    await InFront(section, async () =>
                    {
                        combo.IsDropDownOpen = false;
                        await WaitFor(() => OpenPopups().Count == 0, EventTimeoutMilliseconds);
                        combo.SelectedIndex = start;
                        sink.Focus(FocusState.Programmatic);
                        // Longer than a typed word lasts.
                        await Task.Delay(1200);
                        section.Bool("focused", combo.Focus(FocusState.Keyboard));
                        await Task.Delay(300);
                        RequireFront("before the opening f4");
                        Rw7Keys["f4"]();
                        section.Bool("opened", await WaitFor(() => combo.IsDropDownOpen && OpenPopups().Count > 0, 2000));
                        await Task.Delay(800);
                        await TypeSteps(section, "steps", steps, () =>
                            $"open {combo.IsDropDownOpen}; selected {combo.SelectedIndex}; focused {FocusedText()}{(combo.IsEditable ? $"; text '{combo.Text}'" : "")}");
                        WindowShot(section, $"combo_keys_{kind}_{name}");
                    });
                }
                combo.IsDropDownOpen = false;
            }
            finally
            {
                ClosePopups();
                root!.Children.Remove(host);
                await Task.Delay(500);
            }
        }
    }

    // The window's client area, as the last step left it.
    private void WindowShot(Toml.Section section, string name)
    {
        (int ox, int oy) = ClientOrigin();
        using System.Drawing.Bitmap shot = Grab();
        SaveShot(section, "png", shot, "rw", name, new RectInt32(ox, oy, Px(520), Px(440)), 0);
    }

    private async Task ListKeysCase()
    {
        foreach ((string name, bool firstDisabled, int start, bool fromSink, string[] steps) in new (string, bool, int, bool, string[])[]
        {
            ("tab", false, -1, false, new[] { "tab", "tab" }),
            ("shift_tab", false, -1, true, new[] { "shift_tab", "shift_tab" }),
            ("first_disabled_tab", true, -1, false, new[] { "tab", "tab" }),
            ("first_disabled_shift_tab", true, -1, true, new[] { "shift_tab", "shift_tab" }),
            ("focused_before", false, -1, false, new[] { "tab", "ctrl_down", "ctrl_down", "tab", "shift_tab", "shift_tab", "tab" }),
            ("shift_moves", false, 1, false, new[] { "tab", "shift_down", "shift_up", "shift_end", "shift_home", "shift_page_down", "shift_page_up", "ctrl_down", "ctrl_shift_up", "shift_down", "shift_space" }),
        })
        {
            Toml.Section section = Probe("rw", "list_keys_" + name);
            await InFront(section, async () =>
            {
                Button before = new() { Content = "Before" };
                ListView list = new() { Width = 200, Height = 220 };
                foreach (string item in new[] { "Row 0", "Row 1", "Row 2", "Row 3", "Row 4" })
                {
                    list.Items.Add(new ListViewItem { Content = item, IsEnabled = !(firstDisabled && list.Items.Count == 0) });
                }
                Button sink = new() { Content = "Sink" };
                StackPanel column = new() { Spacing = 16, HorizontalAlignment = HorizontalAlignment.Left };
                column.Children.Add(before);
                column.Children.Add(list);
                column.Children.Add(sink);
                Grid host = ProbeHost(column, 24);
                try
                {
                    MovePointer(0, 0);
                    list.SelectedIndex = start;
                    await Task.Delay(SettleMilliseconds);
                    section.Str("selection_mode", list.SelectionMode.ToString());
                    section.Bool("single_selection_follows_focus", list.SingleSelectionFollowsFocus);
                    section.Str("tab_navigation", list.TabNavigation.ToString());
                    (fromSink ? sink : before).Focus(FocusState.Programmatic);
                    await Task.Delay(400);
                    await TypeSteps(section, "steps", steps, () =>
                        $"selected {list.SelectedIndex} (count {Try(() => list.SelectedItems.Count.ToString(CultureInfo.InvariantCulture))}); focused {FocusedText()}");
                    WindowShot(section, "list_keys_" + name);
                }
                finally
                {
                    root!.Children.Remove(host);
                    await Task.Delay(500);
                }
            });
        }
    }

    private async Task SidebarKeysCase()
    {
        foreach ((string name, bool parentLast, bool fromSink, string[] steps) in new (string, bool, bool, string[])[]
        {
            ("tab", false, false, new[] { "tab", "tab", "tab" }),
            ("shift_tab", false, true, new[] { "shift_tab", "shift_tab", "shift_tab" }),
            ("open_parent_shift_tab", true, true, new[] { "shift_tab", "shift_tab", "shift_tab", "shift_tab", "shift_tab", "shift_tab" }),
            ("focused_before", false, false, new[] { "tab", "down", "tab", "shift_tab", "shift_tab" }),
        })
        {
            Toml.Section section = Probe("rw", "sidebar_keys_" + name);
            await InFront(section, async () =>
            {
                Button before = new() { Content = "Before" };
                NavigationView side = new()
                {
                    Width = 480,
                    Height = 300,
                    PaneDisplayMode = NavigationViewPaneDisplayMode.Left,
                    OpenPaneLength = 200,
                    IsSettingsVisible = false,
                    IsPaneToggleButtonVisible = false,
                    IsBackButtonVisible = NavigationViewBackButtonVisible.Collapsed,
                };
                foreach (string item in new[] { "Menu 0", "Menu 1", "Menu 2" })
                {
                    NavigationViewItem entry = new() { Content = item };
                    if (parentLast && item == "Menu 2")
                    {
                        entry.MenuItems.Add(new NavigationViewItem { Content = "Child 0" });
                        entry.MenuItems.Add(new NavigationViewItem { Content = "Child 1" });
                        entry.IsExpanded = true;
                    }
                    side.MenuItems.Add(entry);
                }
                foreach (string item in new[] { "Footer 0", "Footer 1" })
                {
                    side.FooterMenuItems.Add(new NavigationViewItem { Content = item });
                }
                Button sink = new() { Content = "Sink" };
                StackPanel column = new() { Spacing = 16, HorizontalAlignment = HorizontalAlignment.Left };
                column.Children.Add(before);
                column.Children.Add(side);
                column.Children.Add(sink);
                Grid host = ProbeHost(column, 24);
                try
                {
                    MovePointer(0, 0);
                    await Task.Delay(SettleMilliseconds);
                    section.Str("selection_follows_focus", side.SelectionFollowsFocus.ToString());
                    section.Str("display_mode", side.DisplayMode.ToString());
                    (fromSink ? sink : before).Focus(FocusState.Programmatic);
                    await Task.Delay(400);
                    await TypeSteps(section, "steps", steps, () =>
                        $"selected {(side.SelectedItem as NavigationViewItem)?.Content?.ToString() ?? "none"}; focused {FocusedText()}");
                    WindowShot(section, "sidebar_keys_" + name);
                }
                finally
                {
                    root!.Children.Remove(host);
                    await Task.Delay(500);
                }
            });
        }
    }

    // ── E127: Enter and Escape in a dialog's field ──────────────────────────

    private async Task DialogKeysCase()
    {
        ComboBox EditableCombo()
        {
            ComboBox combo = new() { Width = 200, IsEditable = true };
            foreach (string item in new[] { "Alpha", "Beta", "Gamma" })
            {
                combo.Items.Add(item);
            }
            combo.SelectedIndex = 0;
            return combo;
        }
        foreach ((string name, Func<Control> create, byte typed) in new (string, Func<Control>, byte)[]
        {
            ("textbox", () => new TextBox { Width = 200, Text = "old" }, NativeRw7.VK_7),
            ("numberbox", () => new NumberBox { Width = 200, Value = 5 }, NativeRw7.VK_7),
            ("combobox", EditableCombo, NativeRw7.VK_B),
        })
        {
            foreach ((string key, byte vk) in new[] { ("enter", NativeRw7.VK_RETURN), ("escape", NativeProbe.VK_ESCAPE) })
            {
                Toml.Section section = Probe("rw", $"dialog_keys_{name}_{key}");
                await InFront(section, async () =>
                {
                    Control control = create();
                    StackPanel panel = new() { HorizontalAlignment = HorizontalAlignment.Left };
                    panel.Children.Add(control);
                    ContentDialog dialog = new()
                    {
                        XamlRoot = root!.XamlRoot,
                        Title = "Dialog",
                        Content = panel,
                        PrimaryButtonText = "Primary",
                        CloseButtonText = "Close",
                        DefaultButton = ContentDialogButton.Primary,
                    };
                    List<string> events = new();
                    TaskCompletionSource opened = new();
                    dialog.Opened += (_, _) => opened.TrySetResult();
                    dialog.PrimaryButtonClick += (_, _) => events.Add("PrimaryButtonClick");
                    dialog.CloseButtonClick += (_, _) => events.Add("CloseButtonClick");
                    dialog.Closing += (_, e) => events.Add($"Closing, result {e.Result}");
                    // The panel lies between the field and the dialog's own key
                    // handler (its template's LayoutRoot); the dialog outside it.
                    foreach ((string where, UIElement element) in new (string, UIElement)[] { ("panel", panel), ("dialog", dialog) })
                    {
                        element.AddHandler(UIElement.KeyDownEvent, new KeyEventHandler((_, e) => events.Add($"KeyDown {e.Key} at the {where}, handled {e.Handled}, from {e.OriginalSource?.GetType().Name ?? "none"}")), true);
                        element.AddHandler(UIElement.KeyUpEvent, new KeyEventHandler((_, e) => events.Add($"KeyUp {e.Key} at the {where}, handled {e.Handled}, from {e.OriginalSource?.GetType().Name ?? "none"}")), true);
                    }
                    MovePointer(0, 0);
                    Task<ContentDialogResult> shown = dialog.ShowAsync().AsTask();
                    try
                    {
                        section.Bool("opened_event", await WithTimeout(opened.Task, EventTimeoutMilliseconds));
                        await Task.Delay(SettleMilliseconds);
                        TextBox? field = control as TextBox ?? Descendants(control).OfType<TextBox>().FirstOrDefault();
                        string State()
                        {
                            string result = shown.IsCompletedSuccessfully ? $"closed, result {shown.Result}" : shown.IsCompleted ? "failed" : "open";
                            string value = control switch
                            {
                                NumberBox number => $"value {Number(number.Value)}; text '{number.Text}'",
                                ComboBox combo => $"selected {combo.SelectedIndex}; text '{combo.Text}'; list open {combo.IsDropDownOpen}",
                                _ => "",
                            };
                            return $"dialog {result}; {value}; field '{field?.Text ?? "none"}'; focused {FocusedText()}";
                        }
                        section.Bool("focused", (field ?? control).Focus(FocusState.Keyboard));
                        await Task.Delay(400);
                        section.Str("before_typing", State());
                        RequireFront("before the typed key");
                        NativeRw7.Press(typed);
                        await Task.Delay(1200);
                        section.Str("typed", State());
                        events.Clear();
                        RequireFront("before " + key);
                        NativeRw7.Key(vk, true);
                        try
                        {
                            await Task.Delay(800);
                            section.Str("after_down", State());
                            section.StrArray("events_at_down", events);
                            using System.Drawing.Bitmap shot = Grab();
                            SaveShot(section, "png", shot, "rw", $"dialog_keys_{name}_{key}", WindowDevice(), 0);
                            events.Clear();
                        }
                        finally
                        {
                            NativeRw7.Key(vk, false);
                        }
                        await Task.Delay(800);
                        RequireFront("after " + key);
                        section.Str("after_up", State());
                        section.StrArray("events_at_up", events);
                    }
                    finally
                    {
                        if (!shown.IsCompleted)
                        {
                            dialog.Hide();
                            await WithTimeout(shown, EventTimeoutMilliseconds);
                        }
                        await Task.Delay(800);
                    }
                });
            }
        }
    }

    // ── a key held on a CalendarDatePicker ──────────────────────────────────

    // `focusDay`: none, the picker has the focus and is closed; else the
    // calendar is open and this day of January 2027 has it.
    private async Task CalendarKeysCase(int? focusDay)
    {
        foreach ((string key, byte vk) in new[] { ("enter", NativeRw7.VK_RETURN), ("space", NativeProbe.VK_SPACE) })
        {
            string caseName = "calendar_keys_" + (focusDay is int number ? $"day_{number.ToString(CultureInfo.InvariantCulture)}_" : "") + key;
            Toml.Section section = Probe("rw", caseName);
            if (!NativeRw7.GetKeyRepeat(out uint delayStep, out uint speed))
            {
                section.Str("error", "the keyboard's repeat was not read (SPI_GETKEYBOARDDELAY, SPI_GETKEYBOARDSPEED)");
                errors.Add("calendar_keys: the keyboard's repeat was not read");
                return;
            }
            await InFront(section, async () =>
            {
                // Delay 0 to 3: 250 ms to 1 s; speed 0 to 31: 2.5 to 30 repeats a
                // second (SystemParametersInfo's documentation, both about).
                double wait = 250.0 * (delayStep + 1);
                double interval = 1000 / (2.5 + speed * 27.5 / 31);
                section.Int("keyboard_delay", delayStep);
                section.Int("keyboard_speed", speed);
                section.Num("first_repeat_after_ms", wait);
                section.Num("repeat_interval_ms", interval);

                Button before = new() { Content = "Before" };
                CalendarDatePicker picker = new()
                {
                    Width = 200,
                    Date = new DateTimeOffset(new DateTime(2027, 1, 13, 12, 0, 0, DateTimeKind.Local)),
                };
                StackPanel column = new() { Spacing = 16, HorizontalAlignment = HorizontalAlignment.Left };
                column.Children.Add(before);
                column.Children.Add(picker);
                Grid host = ProbeHost(column, 40);
                System.Diagnostics.Stopwatch clock = new();
                List<string> events = new();
                void Event(string text) => events.Add($"{clock.Elapsed.TotalMilliseconds.ToString("F1", CultureInfo.InvariantCulture)} ms {text}");
                static string Day(DateTimeOffset? date) => date is DateTimeOffset day ? day.ToString("yyyy-MM-dd", CultureInfo.InvariantCulture) : "none";
                // The calendar lies in a popup, whose keys do not come to the
                // picker: each has a handler of its own.
                void Keys(UIElement element, string where)
                {
                    element.AddHandler(UIElement.KeyDownEvent, new KeyEventHandler((_, e) => Event($"KeyDown {e.Key} at the {where}, a repeat {e.KeyStatus.WasKeyDown}, handled {e.Handled}, from {e.OriginalSource?.GetType().Name ?? "none"}")), true);
                    element.AddHandler(UIElement.KeyUpEvent, new KeyEventHandler((_, e) => Event($"KeyUp {e.Key} at the {where}, handled {e.Handled}, from {e.OriginalSource?.GetType().Name ?? "none"}")), true);
                }
                bool calendarFound = false;
                Keys(picker, "picker");
                picker.DateChanged += (_, e) => Event($"DateChanged {Day(e.OldDate)} -> {Day(e.NewDate)}");
                picker.Closed += (_, _) => Event("Closed");
                picker.Opened += (_, _) =>
                {
                    Event("Opened");
                    CalendarView? calendar = OpenPopups().Select(popup => popup.Child).OfType<UIElement>()
                        .SelectMany(child => Descendants(child)).OfType<CalendarView>().FirstOrDefault();
                    if (calendar is not null && !calendarFound)
                    {
                        calendarFound = true;
                        Keys(calendar, "calendar");
                    }
                };
                string State()
                {
                    string focused = FocusManager.GetFocusedElement(root!.XamlRoot) is CalendarViewDayItem day ? $"CalendarViewDayItem {Day(day.Date)}" : FocusedText();
                    return $"open {picker.IsCalendarOpen}; date {Day(picker.Date)}; focused {focused}";
                }
                bool down = false;
                try
                {
                    MovePointer(0, 0);
                    await Task.Delay(SettleMilliseconds);
                    section.Bool("focused", picker.Focus(FocusState.Keyboard));
                    await Task.Delay(400);
                    if (focusDay is int day)
                    {
                        picker.IsCalendarOpen = true;
                        await WaitFor(() => calendarFound, 3000);
                        await Task.Delay(SettleMilliseconds);
                        string wanted = Day(new DateTimeOffset(new DateTime(2027, 1, day, 12, 0, 0, DateTimeKind.Local)));
                        CalendarViewDayItem? cell = OpenPopups().Select(popup => popup.Child).OfType<UIElement>()
                            .SelectMany(child => Descendants(child)).OfType<CalendarViewDayItem>().FirstOrDefault(item => Day(item.Date) == wanted);
                        bool onDay = cell is not null && cell.Focus(FocusState.Keyboard);
                        await Task.Delay(400);
                        if (!onDay || FocusManager.GetFocusedElement(root!.XamlRoot) is not CalendarViewDayItem current || Day(current.Date) != wanted)
                        {
                            CaseError(section, caseName, cell is null ? $"no cell for {wanted} in the open calendar" : $"the cell of {wanted} did not take the focus: {State()}");
                            return;
                        }
                        events.Clear();
                    }
                    section.Bool("host_is_foreground", NativeRw.GetForegroundWindow() == WinRT.Interop.WindowNative.GetWindowHandle(window));
                    RequireFront("before " + key);
                    int presses = 0;
                    string? last = null;
                    List<string> rows = new() { "start: " + State() };
                    down = true;
                    clock.Start();
                    // Off the UI thread, so that the repeats keep their time.
                    Task held = Task.Run(() =>
                    {
                        double next = 0;
                        while (clock.Elapsed.TotalMilliseconds < 1500)
                        {
                            if (clock.Elapsed.TotalMilliseconds >= next)
                            {
                                NativeRw7.Key(vk, true);
                                next = Interlocked.Increment(ref presses) == 1 ? wait : next + interval;
                            }
                            Thread.Sleep(1);
                        }
                    });
                    while (!held.IsCompleted)
                    {
                        string now = $"press {Volatile.Read(ref presses).ToString(CultureInfo.InvariantCulture)}: {State()}";
                        if (now != last)
                        {
                            rows.Add($"{clock.Elapsed.TotalMilliseconds.ToString("F1", CultureInfo.InvariantCulture)} ms {now}");
                            last = now;
                        }
                        await Task.Delay(5);
                    }
                    await held;
                    rows.Add($"{clock.Elapsed.TotalMilliseconds.ToString("F1", CultureInfo.InvariantCulture)} ms before the release: {State()}");
                    Event("released");
                    NativeRw7.Key(vk, false);
                    down = false;
                    await Task.Delay(1000);
                    RequireFront("after " + key);
                    rows.Add($"released: {State()}");
                    Signed(section, "presses", presses);
                    section.Bool("calendar_handler", calendarFound);
                    section.StrArray("steps", rows);
                    section.StrArray("events", events);
                    WindowShot(section, caseName);
                }
                finally
                {
                    if (down)
                    {
                        NativeRw7.Key(vk, false);
                    }
                    picker.IsCalendarOpen = false;
                    await WaitFor(() => OpenPopups().Count == 0, EventTimeoutMilliseconds);
                    root!.Children.Remove(host);
                    await Task.Delay(500);
                }
            });
        }
    }

    // ── RW7 ──────────────────────────────────────────────────────────────

    private async Task RingReturnCase(string[] ways, string[] returns)
    {
        Button before = new() { Content = "Before" };
        Button target = new() { Content = "Target" };
        Button sink = new() { Content = "Sink" };
        StackPanel column = new() { Spacing = 48, HorizontalAlignment = HorizontalAlignment.Left };
        column.Children.Add(before);
        column.Children.Add(target);
        column.Children.Add(sink);
        Grid host = ProbeHost(column, 40);
        IntPtr hwnd = WinRT.Interop.WindowNative.GetWindowHandle(window);
        try
        {
            MovePointer(0, 0);
            await Task.Delay(SettleMilliseconds);
            sink.Focus(FocusState.Programmatic);
            await Task.Delay(800);
            using System.Drawing.Bitmap unfocused = Grab();
            RectInt32 area = Grow(Device(target), Px(16));
            foreach (string how in ways)
            {
                foreach (string back in returns)
                {
                    Toml.Section section = Probe("rw", $"ring_return_{how}_{back}");
                    void Read(string when)
                    {
                        section.Bool($"{when}.host_is_foreground", NativeRw.GetForegroundWindow() == hwnd);
                        section.Str($"{when}.focused", FocusedText());
                        section.Str($"{when}.focus_state", target.FocusState.ToString());
                        using System.Drawing.Bitmap shot = Grab();
                        DiffBox(section, $"{when}.ring", shot, unfocused, area);
                        SaveShot(section, $"{when}.png", shot, "rw", $"ring_return_{how}_{back}_{when}", area, 0);
                    }
                    await InFront(section, async () =>
                    {
                        if (how == "tab")
                        {
                            before.Focus(FocusState.Programmatic);
                            await Task.Delay(400);
                            RequireFront("before tab");
                            Rw7Keys["tab"]();
                        }
                        else
                        {
                            PointAt(Centre(Device(target)));
                            await Task.Delay(400);
                            NativeMotion.MouseButton(true);
                            await Task.Delay(100);
                            NativeMotion.MouseButton(false);
                            await Task.Delay(200);
                            MovePointer(0, 0);
                        }
                        await Task.Delay(1000);
                        RequireFront("with the button focused");
                        Read("focused");

                        Window other = new() { Title = "native-theme other window", Content = new Grid() };
                        other.AppWindow.MoveAndResize(new RectInt32(560, 480, 400, 240));
                        try
                        {
                            other.Activate();
                            await Task.Delay(SettleMilliseconds);
                            Read("away");
                            switch (back)
                            {
                                case "activate":
                                    window!.Activate();
                                    break;
                                case "title_bar":
                                    RectInt32 frame = WindowDevice();
                                    PointAt(frame.X + Px(300), frame.Y + Px(14));
                                    await Task.Delay(300);
                                    NativeMotion.MouseButton(true);
                                    await Task.Delay(60);
                                    NativeMotion.MouseButton(false);
                                    await Task.Delay(200);
                                    MovePointer(0, 0);
                                    break;
                                case "alt_tab":
                                    NativeRw7.Press(NativeProbe.VK_TAB, NativeProbe.VK_MENU);
                                    break;
                            }
                            await Task.Delay(SettleMilliseconds);
                            Read("back");
                        }
                        finally
                        {
                            other.Close();
                            window!.Activate();
                            window.AppWindow.MoveInZOrderAtTop();
                            await Task.Delay(SettleMilliseconds);
                        }
                    });
                }
            }
        }
        finally
        {
            MovePointer(0, 0);
            root!.Children.Remove(host);
            await Task.Delay(500);
        }
    }

    private async Task ContextPressCase()
    {
        MenuFlyout NewMenu(string text)
        {
            MenuFlyout menu = new();
            menu.Items.Add(new MenuFlyoutItem { Text = text + " one" });
            menu.Items.Add(new MenuFlyoutItem { Text = text + " two" });
            return menu;
        }
        MenuFlyout ownerMenu = NewMenu("Owner");
        MenuFlyout otherMenu = NewMenu("Other");
        Button owner = new()
        {
            Content = "Owner",
            ContextFlyout = ownerMenu,
            HorizontalAlignment = HorizontalAlignment.Left,
            VerticalAlignment = VerticalAlignment.Top,
        };
        Button other = new()
        {
            Content = "Other",
            ContextFlyout = otherMenu,
            HorizontalAlignment = HorizontalAlignment.Left,
            VerticalAlignment = VerticalAlignment.Top,
            Margin = new Thickness(360, 0, 0, 0),
        };
        List<string> events = new();
        foreach ((string name, Button button) in new[] { ("owner", owner), ("other", other) })
        {
            button.Click += (_, _) => events.Add(name + " Click");
            button.AddHandler(UIElement.PointerPressedEvent, new PointerEventHandler((_, _) => events.Add(name + " PointerPressed")), true);
            button.AddHandler(UIElement.PointerReleasedEvent, new PointerEventHandler((_, _) => events.Add(name + " PointerReleased")), true);
            button.ContextRequested += (_, _) => events.Add(name + " ContextRequested");
        }
        ownerMenu.Closed += (_, _) => events.Add("owner menu Closed");
        otherMenu.Opened += (_, _) => events.Add("other menu Opened");
        Grid both = new();
        both.Children.Add(owner);
        both.Children.Add(other);
        Grid host = ProbeHost(both, 40);
        try
        {
            MovePointer(0, 0);
            await Task.Delay(SettleMilliseconds);
            (int X, int Y) onOwner = Centre(Device(owner));
            (int X, int Y) onOther = Centre(Device(other));
            (int X, int Y) off = OffPlace();
            RectInt32 frame = WindowDevice();
            foreach ((string name, bool right, int x, int y) in new (string, bool, int, int)[]
            {
                ("left_on_button", false, onOther.X, onOther.Y),
                ("right_on_button", true, onOther.X, onOther.Y),
                ("left_on_owner", false, onOwner.X, onOwner.Y),
                ("right_on_owner", true, onOwner.X, onOwner.Y),
                ("left_on_empty", false, off.X, off.Y),
                ("left_on_title_bar", false, frame.X + Px(300), frame.Y + Px(14)),
            })
            {
                Toml.Section section = Probe("rw", "context_press_" + name);
                section.Point("press_at", x, y);
                string State() => $"owner menu {ownerMenu.IsOpen}; other menu {otherMenu.IsOpen}; focused {FocusedText()}";
                PointAt(onOwner);
                await Task.Delay(400);
                NativeRw7.Button(true, true);
                await Task.Delay(100);
                section.Str("at_the_opening_press", State());
                NativeRw7.Button(true, false);
                section.Bool("opened", await WaitFor(() => ownerMenu.IsOpen, 3000));
                await Task.Delay(1000);
                PointAt(x, y);
                await Task.Delay(600);
                section.Str("before", State());
                using (System.Drawing.Bitmap shot = Grab())
                {
                    SaveShot(section, "before_png", shot, "rw", $"context_press_{name}_before", frame, 0);
                }
                events.Clear();
                NativeRw7.Button(right, true);
                await Task.Delay(500);
                section.Str("pressed", State());
                section.StrArray("events_at_press", events);
                events.Clear();
                NativeRw7.Button(right, false);
                await Task.Delay(1000);
                section.Str("released", State());
                section.StrArray("events_at_release", events);
                using (System.Drawing.Bitmap shot = Grab())
                {
                    SaveShot(section, "after_png", shot, "rw", $"context_press_{name}_after", frame, 0);
                }
                ownerMenu.Hide();
                otherMenu.Hide();
                ClosePopups();
                MovePointer(0, 0);
                await Task.Delay(800);
            }
        }
        finally
        {
            ClosePopups();
            MovePointer(0, 0);
            root!.Children.Remove(host);
            await Task.Delay(500);
        }
    }

    private async Task WheelLinesCase()
    {
        ScrollViewer Viewer(double height) => new()
        {
            Width = 120,
            Height = height,
            VerticalAlignment = VerticalAlignment.Top,
            Content = new Border { Width = 120, Height = 8000, Background = new SolidColorBrush(Colors.Transparent) },
        };
        ScrollViewer small = Viewer(200);
        ScrollViewer large = Viewer(400);
        ListView list = new() { Width = 140, Height = 400, VerticalAlignment = VerticalAlignment.Top };
        for (int i = 0; i < 200; i++)
        {
            list.Items.Add("Row " + i.ToString(CultureInfo.InvariantCulture));
        }
        TextBox text = new()
        {
            Width = 140,
            Height = 200,
            VerticalAlignment = VerticalAlignment.Top,
            AcceptsReturn = true,
            Text = string.Join("\r", Enumerable.Range(0, 200).Select(i => "Line " + i.ToString(CultureInfo.InvariantCulture))),
        };
        StackPanel row = new() { Orientation = Orientation.Horizontal, Spacing = 24 };
        row.Children.Add(small);
        row.Children.Add(large);
        row.Children.Add(list);
        row.Children.Add(text);
        Grid host = ProbeHost(row, 24);
        bool read = NativeRw7.GetWheelLines(out uint found);
        try
        {
            MovePointer(0, 0);
            await Task.Delay(SettleMilliseconds);
            foreach (uint? lines in new uint?[] { null, 1, 10 })
            {
                string label = lines is uint set ? "set_" + set.ToString(CultureInfo.InvariantCulture) : "found";
                Toml.Section section = Probe("rw", "wheel_lines_" + label);
                section.Bool("read", read);
                section.Int("found", found);
                if (lines is uint value)
                {
                    section.Bool("set_ok", NativeRw7.SetWheelLines(value));
                    await Task.Delay(1000);
                }
                NativeRw7.GetWheelLines(out uint now);
                section.Int("now", now);
                foreach ((string name, FrameworkElement control) in new (string, FrameworkElement)[]
                {
                    ("viewer_200", small), ("viewer_400", large), ("list_400", list), ("text_200", text),
                })
                {
                    ScrollViewer? viewer = control as ScrollViewer ?? Descendants(control).OfType<ScrollViewer>().FirstOrDefault();
                    if (viewer is null)
                    {
                        section.Str(name + ".error", "no ScrollViewer");
                        continue;
                    }
                    viewer.ChangeView(null, 0, null, true);
                    section.Num(name + ".viewport_height", viewer.ViewportHeight);
                    section.Num(name + ".scrollable_height", viewer.ScrollableHeight);
                    PointAt(Centre(Device(control)));
                    await Task.Delay(600);
                    List<string> offsets = new() { $"start {Number(viewer.VerticalOffset)}" };
                    foreach ((string step, int delta, int times) in new[]
                    {
                        ("one notch down", -120, 1), ("one notch down", -120, 1), ("half a notch down", -60, 1),
                        ("three notches down at once", -120, 3), ("one notch up", 120, 1),
                    })
                    {
                        for (int i = 0; i < times; i++)
                        {
                            NativeProbe.Wheel(delta);
                        }
                        await Task.Delay(1500);
                        offsets.Add($"{step}: {Number(viewer.VerticalOffset)}");
                    }
                    section.StrArray(name + ".offsets", offsets);
                }
                using System.Drawing.Bitmap shot = Grab();
                SaveShot(section, "png", shot, "rw", "wheel_lines_" + label, Device(row), Px(8));
            }
        }
        finally
        {
            Toml.Section end = Probe("rw", "wheel_lines_end");
            end.Bool("restored", read && NativeRw7.SetWheelLines(found));
            MovePointer(0, 0);
            root!.Children.Remove(host);
            await Task.Delay(500);
        }
    }
}

internal static class NativeRw7
{
    public const byte VK_RETURN = 0x0D;
    public const byte VK_SHIFT = 0x10;
    public const byte VK_CONTROL = 0x11;
    public const byte VK_PRIOR = 0x21;
    public const byte VK_NEXT = 0x22;
    public const byte VK_END = 0x23;
    public const byte VK_HOME = 0x24;
    public const byte VK_LEFT = 0x25;
    public const byte VK_UP = 0x26;
    public const byte VK_RIGHT = 0x27;
    public const byte VK_7 = 0x37;
    public const byte VK_B = 0x42;
    public const byte VK_F4 = 0x73;
    private const uint KEYEVENTF_EXTENDEDKEY = 0x1;
    private const uint KEYEVENTF_KEYUP = 0x2;
    private const uint MOUSEEVENTF_LEFTDOWN = 0x2;
    private const uint MOUSEEVENTF_LEFTUP = 0x4;
    private const uint MOUSEEVENTF_RIGHTDOWN = 0x8;
    private const uint MOUSEEVENTF_RIGHTUP = 0x10;
    private const uint SPI_GETKEYBOARDSPEED = 0x000A;
    private const uint SPI_GETKEYBOARDDELAY = 0x0016;
    private const uint SPI_GETWHEELSCROLLLINES = 0x0068;
    private const uint SPI_SETWHEELSCROLLLINES = 0x0069;
    private const uint SPIF_UPDATEINIFILE = 0x1;
    private const uint SPIF_SENDCHANGE = 0x2;
    private const uint GGI_MARK_NONEXISTING_GLYPHS = 0x1;
    private const uint GDI_ERROR = 0xFFFFFFFF;

    [DllImport("user32.dll")]
    private static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);

    [DllImport("user32.dll")]
    private static extern void mouse_event(uint flags, int dx, int dy, uint data, UIntPtr extra);

    [DllImport("user32.dll", EntryPoint = "SystemParametersInfoW")]
    private static extern bool SystemParametersInfoGet(uint action, uint param, out uint value, uint winIni);

    [DllImport("user32.dll", EntryPoint = "SystemParametersInfoW")]
    private static extern bool SystemParametersInfoSet(uint action, uint param, IntPtr value, uint winIni);

    [DllImport("gdi32.dll")]
    private static extern IntPtr SelectObject(IntPtr dc, IntPtr item);

    [DllImport("gdi32.dll")]
    private static extern bool DeleteObject(IntPtr item);

    [DllImport("gdi32.dll", CharSet = CharSet.Unicode)]
    private static extern uint GetGlyphIndicesW(IntPtr dc, string text, int count, [Out] ushort[] indices, uint flags);

    // `vk` pressed and released with the modifiers held round it. The moving
    // keys (0x21 to 0x28) are sent as the extended keys, so that Shift does
    // not turn them into the number pad's.
    public static void Press(byte vk, params byte[] modifiers)
    {
        uint extended = vk is >= 0x21 and <= 0x28 ? KEYEVENTF_EXTENDEDKEY : 0;
        foreach (byte modifier in modifiers)
        {
            keybd_event(modifier, 0, 0, UIntPtr.Zero);
        }
        keybd_event(vk, 0, extended, UIntPtr.Zero);
        keybd_event(vk, 0, extended | KEYEVENTF_KEYUP, UIntPtr.Zero);
        for (int i = modifiers.Length - 1; i >= 0; i--)
        {
            keybd_event(modifiers[i], 0, KEYEVENTF_KEYUP, UIntPtr.Zero);
        }
    }

    // One half of a press of a key that is no extended one.
    public static void Key(byte vk, bool down) =>
        keybd_event(vk, 0, down ? 0 : KEYEVENTF_KEYUP, UIntPtr.Zero);

    public static void Button(bool right, bool down) =>
        mouse_event(right ? (down ? MOUSEEVENTF_RIGHTDOWN : MOUSEEVENTF_RIGHTUP) : (down ? MOUSEEVENTF_LEFTDOWN : MOUSEEVENTF_LEFTUP), 0, 0, 0, UIntPtr.Zero);

    public static bool GetKeyRepeat(out uint delay, out uint speed)
    {
        bool delayRead = SystemParametersInfoGet(SPI_GETKEYBOARDDELAY, 0, out delay, 0);
        return SystemParametersInfoGet(SPI_GETKEYBOARDSPEED, 0, out speed, 0) && delayRead;
    }

    public static bool GetWheelLines(out uint lines) =>
        SystemParametersInfoGet(SPI_GETWHEELSCROLLLINES, 0, out lines, 0);

    public static bool SetWheelLines(uint lines) =>
        SystemParametersInfoSet(SPI_SETWHEELSCROLLLINES, lines, IntPtr.Zero, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE);

    // The family's own glyph for the character, or that it has none (GDI+
    // could then have drawn another font's).
    public static string GlyphIndex(System.Drawing.FontFamily family, string glyph)
    {
        using System.Drawing.Bitmap bitmap = new(8, 8);
        using System.Drawing.Graphics graphics = System.Drawing.Graphics.FromImage(bitmap);
        using System.Drawing.Font font = new(family, 12);
        IntPtr handle = font.ToHfont();
        IntPtr dc = graphics.GetHdc();
        try
        {
            IntPtr old = SelectObject(dc, handle);
            ushort[] indices = new ushort[glyph.Length];
            uint result = GetGlyphIndicesW(dc, glyph, glyph.Length, indices, GGI_MARK_NONEXISTING_GLYPHS);
            SelectObject(dc, old);
            return result == GDI_ERROR ? "error" : string.Join(" ", indices.Select(i => i == 0xFFFF ? "none" : i.ToString(CultureInfo.InvariantCulture)));
        }
        finally
        {
            graphics.ReleaseHdc(dc);
            DeleteObject(handle);
        }
    }
}
