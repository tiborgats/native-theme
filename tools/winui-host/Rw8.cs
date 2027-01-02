// Plan rw8's host cases (run.ps1 -Plan rw8): what plan rw7 (Rw7.cs) left open
// that the host can answer alone, and again the cases of rw7 whose first run
// had lost the foreground window. Each runs only when --rw-case names it and
// writes tables [rw.<set>.<case>...] and PNGs rw-<set>-<case>...png:
//   tree_glyphs        E151: the tree's two arrows, E76C and E70D: the outline
//                      GDI+ gives of each, and each as a FontIcon, black on
//                      white, at 8, 16 and 96
//   tree               E150 to E152, E155: a TreeView with a closed and an
//                      open folder and two leaves, left to right and right to
//                      left: every row's box, brushes, a pixel column where it
//                      has no text and a row at each end; the arrow's box,
//                      brush and pixels; the closed row also hovered, chosen,
//                      and chosen and hovered
//   dialog_dim         the page behind a ContentDialog: white, black, grey and
//                      red stripes before it and under it (over white W and
//                      over black B, a dim of opacity a gives a = 1 - (W - B)
//                      / 255), the smoke layer's brush and opacity
//   xaml_colours       the five colours known from WinUI's xaml alone: the
//                      button's and the accent button's border, the text of an
//                      accent button held pressed, the mark of a checked check
//                      box held pressed, the fill of a tab held pressed: each
//                      one's brush and its pixels, over white and over black
//   menu_rest          a menu item at rest beside the menu's own fill: a pixel
//                      column and a row that cross from the one to the other
//   progress_least     a ProgressBar at 0 to 5 of 100: its fill's box, pixels
//   both_scroll_bars   a ScrollViewer that scrolls both ways: its bars, the
//                      corner between them, at rest and with the pointer on the
//                      content, on each bar and in the corner
//   calendar_day_keys  CalendarKeysCase (Rw7.cs) with the calendar open and
//                      the focus on its 20 January
//   menu_keys          an open MenuFlyout and a MenuBar under the keys: after
//                      each the open menus, the focused element, the clicks
//   context_press_empty  a press of either button on the empty page beside an
//                      open context menu, each with a button and a menu of its
//                      own (rw7's case opened no menu there, as its menu had
//                      just been pressed away)
//   number_separators  E148: "1,234", "1,5", "1 234" and others typed into a
//                      NumberBox and entered, under the set's regional format
//                      (--expect-locale), and the same texts read by the
//                      DecimalFormatter the box makes
//   letters            E149: the letters' search of a ComboBox: plain letters
//                      typed on a closed box whose row begins with an accented
//                      or special one, and every pair in both directions
//                      through an editable box, whose text, set while it is
//                      not focused, is searched as it takes the focus (the
//                      runner's keyboard has no such keys)
//   combo_keys_editable, ring_return_tab  Rw7.cs's combo_keys with the editable
//                      box alone, its ring_return by Tab with Activate and the
//                      title bar alone
// Keys go to the window in front, whichever that is. So a trial that types
// runs in InFront, which brings the host's window to the front first, and
// RequireFront looks before every key: a trial that loses the front starts
// again, and after three tries it is an error and no number.
using System.Diagnostics;
using System.Globalization;
using System.Text;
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
    private async Task Rw8Passes()
    {
        await Rw7Case("tree_glyphs", TreeGlyphsCase);
        await Rw7Case("tree", () => InRoomyWindow("tree", TreeCase));
        await Rw7Case("dialog_dim", DialogDimCase);
        await Rw7Case("xaml_colours", XamlColoursCase);
        await Rw7Case("menu_rest", MenuRestCase);
        await Rw7Case("progress_least", ProgressLeastCase);
        await Rw7Case("both_scroll_bars", BothScrollBarsCase);
        await Rw7Case("combo_keys_editable", () => ComboKeysCase(true));
        await Rw7Case("ring_return_tab", () => RingReturnCase(new[] { "tab" }, new[] { "activate", "title_bar" }));
        await Rw7Case("calendar_day_keys", () => CalendarKeysCase(20));
        await Rw7Case("menu_keys", MenuKeysCase);
        await Rw7Case("context_press_empty", ContextPressEmptyCase);
        await Rw7Case("number_separators", NumberSeparatorsCase);
        await Rw7Case("letters", LettersCase);
    }

    // A case's failure: an error in its table and in the run's.
    private void CaseError(Toml.Section section, string name, string message)
    {
        if (!section.Lines.Any(line => line.StartsWith("error = ", StringComparison.Ordinal)))
        {
            section.Str("error", message);
        }
        errors.Add($"{name}: {message}");
    }

    // ── the window in front ─────────────────────────────────────────────────

    private sealed class FrontLost : Exception
    {
        public FrontLost(string message) : base(message)
        {
        }
    }

    // Whether the keys go to the host: its window is in front, or a popup's
    // window of its own (another class than the host's).
    private (bool Host, string Text) Foreground()
    {
        IntPtr host = WinRT.Interop.WindowNative.GetWindowHandle(window);
        IntPtr front = NativeRw.GetForegroundWindow();
        if (front == host)
        {
            return (true, "the host");
        }
        if (front == IntPtr.Zero)
        {
            return (false, "no window");
        }
        static string ClassOf(IntPtr hwnd)
        {
            StringBuilder name = new(256);
            Native.GetClassName(hwnd, name, name.Capacity);
            return name.ToString();
        }
        NativeProbe.GetWindowThreadProcessId(front, out uint pid);
        string found = ClassOf(front);
        string process = Try(() => Process.GetProcessById((int)pid).ProcessName);
        return (pid == (uint)Environment.ProcessId && found != ClassOf(host), $"{process}, class {found}");
    }

    private void RequireFront(string when)
    {
        (bool host, string text) = Foreground();
        if (!host)
        {
            throw new FrontLost($"{when}: in front {text}");
        }
    }

    // By the host's own calls, and where Windows does not allow those by a
    // click on its title bar, which the window has to show there.
    private async Task<bool> BringToFront()
    {
        window!.Activate();
        window.AppWindow.MoveInZOrderAtTop();
        await Task.Delay(300);
        if (Foreground().Host)
        {
            return true;
        }
        RectInt32 frame = WindowDevice();
        RectInt32 display = DisplayArea.Primary.OuterBounds;
        (int X, int Y) at = (frame.X + Px(300), frame.Y + Px(14));
        IntPtr under = NativeProbe.GetAncestor(NativeProbe.WindowFromPoint(new Native.POINT { X = at.X + display.X, Y = at.Y + display.Y }), NativeProbe.GA_ROOT);
        if (under != WinRT.Interop.WindowNative.GetWindowHandle(window))
        {
            return false;
        }
        PointAt(at);
        await Task.Delay(300);
        NativeMotion.MouseButton(true);
        await Task.Delay(60);
        NativeMotion.MouseButton(false);
        await Task.Delay(200);
        MovePointer(0, 0);
        // A second click within the double click's time would maximize it.
        await Task.Delay(1000);
        return Foreground().Host;
    }

    // Runs `trial` with the host's window in front; from the start again, its
    // lines taken back, when it loses the front, three times at most. `front`:
    // how each try went.
    private async Task InFront(Toml.Section section, Func<Task> trial)
    {
        int kept = section.Lines.Count;
        List<string> tries = new();
        for (int i = 1; i <= 3; i++)
        {
            string before = Foreground().Text;
            if (!await BringToFront())
            {
                tries.Add($"try {i}: not brought to the front, in front {Foreground().Text}");
                await Task.Delay(1000);
                continue;
            }
            try
            {
                await trial();
            }
            catch (FrontLost lost)
            {
                tries.Add($"try {i}: {lost.Message}");
                section.Lines.RemoveRange(kept, section.Lines.Count - kept);
                ClosePopups();
                MovePointer(0, 0);
                await Task.Delay(1000);
                continue;
            }
            tries.Add($"try {i}: in front at every key, before it {before}");
            section.StrArray("front", tries);
            return;
        }
        section.StrArray("front", tries);
        CaseError(section, section.Header, "the host's window did not stay in front in three tries");
    }

    // ── E150 to E155: the tree ──────────────────────────────────────────────

    private static readonly (string Name, string Glyph)[] TreeGlyphs =
    {
        ("closed_e76c", "\uE76C"), ("open_e70d", "\uE70D"),
    };

    private async Task TreeGlyphsCase()
    {
        GlyphOutlines("tree_glyphs_outline", TreeGlyphs);
        await GlyphIcons("tree_glyphs_icons", TreeGlyphs, 8, 16, 96);
    }

    private async Task TreeCase()
    {
        StackPanel both = new() { Orientation = Orientation.Horizontal, Spacing = 40 };
        List<(string Name, TreeView Tree, (string Name, TreeViewNode Node)[] Rows)> trees = new();
        foreach ((string name, FlowDirection flow) in new[] { ("left_to_right", FlowDirection.LeftToRight), ("right_to_left", FlowDirection.RightToLeft) })
        {
            TreeViewNode closed = new() { Content = "Closed" };
            closed.Children.Add(new TreeViewNode { Content = "Hidden" });
            TreeViewNode open = new() { Content = "Open", IsExpanded = true };
            TreeViewNode child = new() { Content = "Child" };
            open.Children.Add(child);
            TreeViewNode leaf = new() { Content = "Leaf" };
            TreeView tree = new() { Width = 260, FlowDirection = flow };
            tree.RootNodes.Add(closed);
            tree.RootNodes.Add(open);
            tree.RootNodes.Add(leaf);
            both.Children.Add(tree);
            trees.Add((name, tree, new[] { ("closed", closed), ("open", open), ("child", child), ("leaf", leaf) }));
        }
        Grid host = ProbeHost(both, 24);
        try
        {
            foreach ((string name, TreeView tree, var rows) in trees)
            {
                MovePointer(0, 0);
                await Task.Delay(SettleMilliseconds);
                Toml.Section section = Probe("rw", "tree_" + name);
                Element(section, "tree", tree, root);
                if (tree.ContainerFromNode(rows[0].Node) is not TreeViewItem first)
                {
                    CaseError(section, "tree_" + name, "the closed folder has no container");
                    continue;
                }
                using (System.Drawing.Bitmap shot = Grab())
                {
                    foreach ((string row, TreeViewNode node) in rows)
                    {
                        if (tree.ContainerFromNode(node) is TreeViewItem item)
                        {
                            ReadTreeRow(section, $"rest.{row}", shot, tree, item);
                        }
                        else
                        {
                            CaseError(section, "tree_" + name, $"the row '{row}' has no container");
                        }
                    }
                    SaveShot(section, "rest.png", shot, "rw", $"tree_{name}_rest", Device(tree), Px(4));
                }
                Tree(section, "rest.closed.elements", first, first);

                async Task State(string state)
                {
                    await Task.Delay(800);
                    using System.Drawing.Bitmap shot = Grab();
                    ReadTreeRow(section, state + ".closed", shot, tree, first);
                    SaveShot(section, state + ".png", shot, "rw", $"tree_{name}_{state}", Device(tree), Px(4));
                }

                (int X, int Y) on = Centre(Device(first));
                PointAt(on);
                await State("hovered");
                MovePointer(0, 0);
                tree.SelectedNode = rows[0].Node;
                await State("chosen");
                PointAt(on);
                await State("chosen_hovered");
            }
        }
        finally
        {
            MovePointer(0, 0);
            root!.Children.Remove(host);
            await Task.Delay(500);
        }
    }

    // One row: its box in the tree, its states and brushes; `column`: device
    // pixels from 4 above it to 4 below it, 24 from its trailing edge, where it
    // has no text; `left`, `right`: 16 across each edge, through its middle;
    // and the arrow that is shown (a leaf's too, at opacity 0).
    private void ReadTreeRow(Toml.Section section, string key, System.Drawing.Bitmap shot, TreeView tree, TreeViewItem item)
    {
        Element(section, key + ".box", item, tree);
        section.Str(key + ".states", States(item));
        section.Num(key + ".min_height", item.MinHeight);
        if (FindNamed(item, "ContentPresenterGrid") is Grid grid)
        {
            Element(section, key + ".grid", grid, tree);
            section.Str(key + ".grid_margin", grid.Margin.ToString());
            section.Str(key + ".grid_border", $"{grid.BorderThickness} {BrushText(grid.BorderBrush)}");
            section.Str(key + ".grid_background", BrushText(grid.Background));
        }
        RectInt32 r = Device(item);
        int middle = r.Y + r.Height / 2;
        int clear = tree.FlowDirection == FlowDirection.RightToLeft ? r.X + Px(24) : r.X + r.Width - Px(24);
        PixelColumn(section, key + ".column", shot, clear, r.Y - Px(4), r.Y + r.Height + Px(4));
        PixelRow(section, key + ".left", shot, middle, r.X - Px(4), r.X + Px(12));
        PixelRow(section, key + ".right", shot, middle, r.X + r.Width - Px(12), r.X + r.Width + Px(4));
        if (FindNamed(item, "ExpandCollapseChevron") is FrameworkElement chevron)
        {
            section.Num(key + ".arrow_opacity", chevron.Opacity);
        }
        foreach (string part in new[] { "CollapsedGlyph", "ExpandedGlyph" })
        {
            if (FindNamed(item, part) is not TextBlock glyph || glyph.Visibility != Visibility.Visible)
            {
                continue;
            }
            section.Str(key + ".arrow", part);
            section.Str(key + ".arrow_code", string.Join(" ", glyph.Text.Select(c => ((int)c).ToString("X4", CultureInfo.InvariantCulture))));
            section.Num(key + ".arrow_size", glyph.FontSize);
            section.Str(key + ".arrow_foreground", BrushText(glyph.Foreground));
            Element(section, key + ".arrow_box", glyph, item);
            PixelGrid(section, key + ".arrow_pixels", shot, Grow(Device(glyph), 2));
        }
    }

    // ── the colours ─────────────────────────────────────────────────────────

    private async Task DialogDimCase()
    {
        Toml.Section section = Probe("rw", "dialog_dim");
        (string Name, Windows.UI.Color Color)[] colors = { ("white", Colors.White), ("black", Colors.Black), ("grey", Colors.Gray), ("red", Colors.Red) };
        Grid stripes = new();
        for (int i = 0; i < colors.Length; i++)
        {
            stripes.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            Border stripe = new() { Background = new SolidColorBrush(colors[i].Color) };
            Grid.SetColumn(stripe, i);
            stripes.Children.Add(stripe);
        }
        root!.Children.Add(stripes);
        ContentDialog dialog = NewDialog("dim", true);
        TaskCompletionSource closed = new();
        dialog.Closed += (_, _) => closed.TrySetResult();
        bool shown = false;
        try
        {
            MovePointer(0, 0);
            await Task.Delay(SettleMilliseconds);
            (int ox, int oy) = ClientOrigin();
            int width = Px(root.ActualWidth);
            int height = Px(root.ActualHeight);
            void Read(string when)
            {
                using System.Drawing.Bitmap shot = Grab();
                for (int i = 0; i < colors.Length; i++)
                {
                    int x = ox + (2 * i + 1) * width / (2 * colors.Length);
                    section.Str($"{when}.{colors[i].Name}_top", Pixel(shot, x, oy + Px(40)));
                    section.Str($"{when}.{colors[i].Name}_bottom", Pixel(shot, x, oy + height - Px(40)));
                }
                SaveShot(section, $"{when}.png", shot, "rw", "dialog_dim_" + when, new RectInt32(ox, oy, width, height), 0);
            }

            Read("before");
            _ = dialog.ShowAsync();
            shown = true;
            List<FrameworkElement> smokes = new();
            await WaitFor(() =>
            {
                smokes = OpenPopups().Select(popup => popup.Child).OfType<DependencyObject>().Prepend(dialog)
                    .Select(tree => FindNamed(tree, "SmokeLayerBackground")).OfType<FrameworkElement>().Distinct().ToList();
                return smokes.Count > 0;
            }, 3000);
            await Task.Delay(SettleMilliseconds);
            Read("dimmed");
            section.Int("smoke_layers", (uint)smokes.Count);
            for (int i = 0; i < smokes.Count; i++)
            {
                FrameworkElement smoke = smokes[i];
                string key = "smoke." + i.ToString(CultureInfo.InvariantCulture);
                Element(section, key + ".box", smoke, root);
                section.Str(key + ".fill", smoke switch
                {
                    Microsoft.UI.Xaml.Shapes.Shape shape => BrushText(shape.Fill),
                    Panel panel => BrushText(panel.Background),
                    Border border => BrushText(border.Background),
                    _ => smoke.GetType().Name,
                });
                section.Num(key + ".opacity", smoke.Opacity);
            }
            section.Str("resource", ResourceText("ContentDialogSmokeFill"));
            if (smokes.Count == 0)
            {
                CaseError(section, "dialog_dim", "no SmokeLayerBackground in the dialog's tree or its popups");
            }
        }
        finally
        {
            if (shown)
            {
                dialog.Hide();
                section.Bool("closed_event", await WithTimeout(closed.Task, EventTimeoutMilliseconds));
            }
            root.Children.Remove(stripes);
            await Task.Delay(500);
        }
    }

    private string ResourceText(string name) =>
        Try(() => Resources.TryGetValue(name, out object? found) ? (found is Brush brush ? BrushStops(brush) : found?.ToString() ?? "null") : "not found");

    private static string BrushStops(Brush? brush)
    {
        if (brush is not LinearGradientBrush gradient)
        {
            return BrushText(brush);
        }
        string stops = string.Join(", ", gradient.GradientStops.Select(stop => $"{Number(stop.Offset)} #{stop.Color.A:X2}{stop.Color.R:X2}{stop.Color.G:X2}{stop.Color.B:X2}"));
        string transform = gradient.RelativeTransform is ScaleTransform scale ? $"scale {Number(scale.ScaleX)},{Number(scale.ScaleY)} about {Number(scale.CenterX)},{Number(scale.CenterY)}" : gradient.RelativeTransform?.GetType().Name ?? "none";
        return $"linear gradient, {gradient.MappingMode}, from {Number(gradient.StartPoint.X)},{Number(gradient.StartPoint.Y)} to {Number(gradient.EndPoint.X)},{Number(gradient.EndPoint.Y)}, stops {stops}, relative transform {transform}, opacity {Number(gradient.Opacity)}";
    }

    // The colours inside `area`, the most frequent first, with their counts.
    private static List<string> ColourCounts(System.Drawing.Bitmap shot, RectInt32 area)
    {
        Dictionary<string, int> counts = new();
        for (int y = area.Y; y < area.Y + area.Height; y++)
        {
            for (int x = area.X; x < area.X + area.Width; x++)
            {
                string pixel = Pixel(shot, x, y);
                counts[pixel] = counts.TryGetValue(pixel, out int count) ? count + 1 : 1;
            }
        }
        return counts.OrderByDescending(pair => pair.Value).ThenBy(pair => pair.Key, StringComparer.Ordinal).Take(12)
            .Select(pair => $"{pair.Key} {pair.Value.ToString(CultureInfo.InvariantCulture)}").ToList();
    }

    private async Task XamlColoursCase()
    {
        Toml.Section resources = Probe("rw", "xaml_colours_resources");
        foreach (string name in new[]
        {
            "ControlElevationBorderBrush", "AccentControlElevationBorderBrush", "AccentButtonForegroundPressed",
            "CheckBoxCheckGlyphForegroundCheckedPressed", "TabViewItemHeaderBackgroundPressed",
        })
        {
            resources.Str(name, ResourceText(name));
        }
        if (!Resources.TryGetValue("AccentButtonStyle", out object? styled) || styled is not Style accentStyle)
        {
            CaseError(resources, "xaml_colours", "no AccentButtonStyle in the application's resources");
            return;
        }
        foreach ((string backdrop, Windows.UI.Color color) in new[] { ("white", Colors.White), ("black", Colors.Black) })
        {
            Button plain = new() { Content = "Button" };
            Button accent = new() { Content = "Accent", Style = accentStyle };
            // U+2588, a full block: its inside is the text's colour alone.
            Button block = new() { Content = "\u2588", FontSize = 40, Style = accentStyle };
            CheckBox check = new()
            {
                IsChecked = true,
                MinWidth = 0,
                HorizontalAlignment = HorizontalAlignment.Left,
                VerticalAlignment = VerticalAlignment.Top,
                RenderTransform = new ScaleTransform { ScaleX = 5, ScaleY = 5 },
            };
            TabView tabs = new() { Width = 420, Height = 80, IsAddTabButtonVisible = false };
            for (int i = 1; i <= 3; i++)
            {
                tabs.TabItems.Add(new TabViewItem { Header = "Tab " + i.ToString(CultureInfo.InvariantCulture), IsClosable = false });
            }
            tabs.SelectedIndex = 0;
            StackPanel left = new() { Spacing = 16, HorizontalAlignment = HorizontalAlignment.Left };
            left.Children.Add(plain);
            left.Children.Add(accent);
            left.Children.Add(block);
            left.Children.Add(tabs);
            StackPanel row = new() { Orientation = Orientation.Horizontal, Spacing = 24, Padding = new Thickness(24), Background = new SolidColorBrush(color) };
            row.Children.Add(left);
            row.Children.Add(new Border { Width = 200, Height = 200, Child = check });
            Grid host = ProbeHost(row, 8);
            try
            {
                MovePointer(0, 0);
                await Task.Delay(SettleMilliseconds);
                Toml.Section borders = Probe("rw", "xaml_colours_borders_" + backdrop);
                using (System.Drawing.Bitmap shot = Grab())
                {
                    foreach ((string name, Button button) in new[] { ("button", plain), ("accent_button", accent) })
                    {
                        RectInt32 r = Device(button);
                        (int x, int y) = Centre(r);
                        Element(borders, name + ".box", button, root);
                        borders.Str(name + ".states", States(button));
                        borders.Str(name + ".border_brush", BrushStops(button.BorderBrush));
                        borders.Str(name + ".border_thickness", button.BorderThickness.ToString());
                        borders.Str(name + ".background", BrushStops(button.Background));
                        PixelColumn(borders, name + ".top", shot, x, r.Y - 2, r.Y + 5);
                        PixelColumn(borders, name + ".bottom", shot, x, r.Y + r.Height - 6, r.Y + r.Height + 1);
                        PixelRow(borders, name + ".left", shot, y, r.X - 2, r.X + 5);
                        PixelRow(borders, name + ".right", shot, y, r.X + r.Width - 6, r.X + r.Width + 1);
                    }
                    SaveShot(borders, "png", shot, "rw", "xaml_colours_" + backdrop, Device(row), 0);
                }

                TabViewItem tab = (TabViewItem)tabs.TabItems[1];
                foreach ((string name, Control control, string part) in new (string, Control, string)[]
                {
                    ("accent_button", block, "ContentPresenter"), ("check_box", check, "CheckGlyph"), ("tab", tab, "TabContainer"),
                })
                {
                    Toml.Section section = Probe("rw", $"xaml_colours_{name}_pressed_{backdrop}");
                    RectInt32 r = Device(control);
                    PointAt(Centre(r));
                    await Task.Delay(600);
                    await Pressed(async () =>
                    {
                        await Task.Delay(800);
                        using System.Drawing.Bitmap shot = Grab();
                        section.Str("states", States(control));
                        section.Str("brush", FindNamed(control, part) switch
                        {
                            null => "no " + part,
                            ContentPresenter presenter => BrushStops(presenter.Foreground),
                            IconElement icon => BrushStops(icon.Foreground),
                            Grid grid => BrushStops(grid.Background),
                            FrameworkElement other => other.GetType().Name,
                        });
                        RectInt32 page = Device(row);
                        section.Str("backdrop", Pixel(shot, page.X + Px(8), page.Y + Px(8)));
                        if (control == tab)
                        {
                            RectInt32 strip = Device(tabs);
                            section.Str("strip", Pixel(shot, strip.X + strip.Width - Px(8), r.Y + r.Height / 2));
                        }
                        section.StrArray("colours", ColourCounts(shot, r));
                        PixelRow(section, "row", shot, r.Y + r.Height / 2, r.X - 3, r.X + r.Width + 2);
                        SaveShot(section, "png", shot, "rw", $"xaml_colours_{name}_pressed_{backdrop}", r, 4);
                    }, OffPlace());
                    string states = section.Lines.FirstOrDefault(line => line.StartsWith("states = ", StringComparison.Ordinal)) ?? "";
                    if (!states.Contains("Pressed", StringComparison.Ordinal))
                    {
                        CaseError(section, $"xaml_colours_{name}_{backdrop}", "the control was not in a pressed state");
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
    }

    // ── single cases ────────────────────────────────────────────────────────

    private async Task MenuRestCase()
    {
        Toml.Section section = Probe("rw", "menu_rest");
        MenuFlyoutItem one = new() { Text = "One" };
        MenuFlyoutItem two = new() { Text = "Two" };
        MenuFlyoutItem disabled = new() { Text = "Disabled", IsEnabled = false };
        MenuFlyout flyout = new();
        flyout.Items.Add(one);
        flyout.Items.Add(two);
        flyout.Items.Add(disabled);
        MovePointer(0, 0);
        section.Bool("opened_event", await OpenFlyout(flyout, anchor!));
        try
        {
            MenuFlyoutPresenter? presenter = Ancestor<MenuFlyoutPresenter>(one);
            if (presenter is null)
            {
                CaseError(section, "menu_rest", "no MenuFlyoutPresenter above the item");
                return;
            }
            section.Str("focused", FocusedText());
            section.Str("menu_background", BrushText(presenter.Background));
            RectInt32 panel = Device(presenter);
            Element(section, "menu", presenter, root);
            using System.Drawing.Bitmap shot = Grab();
            foreach ((string name, MenuFlyoutItem item) in new[] { ("one", one), ("two", two), ("disabled", disabled) })
            {
                FrameworkElement? layout = FindNamed(item, "LayoutRoot");
                Element(section, name + ".box", item, presenter);
                Element(section, name + ".layout_root", layout, presenter);
                section.Str(name + ".states", States(item));
                section.Str(name + ".layout_root_background", layout switch
                {
                    Panel grid => BrushText(grid.Background),
                    Border border => BrushText(border.Background),
                    _ => "not a panel or border",
                });
                if (layout is not null)
                {
                    RectInt32 box = Device(layout);
                    PixelRow(section, name + ".left", shot, box.Y + box.Height / 2, panel.X, box.X + Px(6));
                }
            }
            RectInt32 first = Device(FindNamed(one, "LayoutRoot") ?? one);
            PixelColumn(section, "column", shot, first.X + Px(4), panel.Y, panel.Y + panel.Height - 1);
            SaveShot(section, "png", shot, "rw", "menu_rest", panel, Px(4));
        }
        finally
        {
            await CloseFlyout(flyout);
        }
    }

    private async Task ProgressLeastCase()
    {
        Toml.Section section = Probe("rw", "progress_least");
        double[] values = { 0, 0.1, 0.25, 0.5, 1, 1.5, 2, 3, 5 };
        StackPanel column = new() { Spacing = 16 };
        List<ProgressBar> bars = new();
        foreach (double value in values)
        {
            ProgressBar bar = new() { Minimum = 0, Maximum = 100, Value = value, Width = 200 };
            bars.Add(bar);
            column.Children.Add(bar);
        }
        Grid host = WhiteHost(column);
        try
        {
            MovePointer(0, 0);
            await Task.Delay(2 * SettleMilliseconds);
            using System.Drawing.Bitmap shot = Grab();
            for (int i = 0; i < values.Length; i++)
            {
                string key = "value_" + BareKey(values[i].ToString(CultureInfo.InvariantCulture));
                FrameworkElement? fill = FindNamed(bars[i], "DeterminateProgressBarIndicator");
                FrameworkElement? track = FindNamed(bars[i], "ProgressBarTrack");
                section.Num(key + ".value", bars[i].Value);
                Element(section, key + ".fill", fill, bars[i]);
                Element(section, key + ".track", track, bars[i]);
                if (fill is not null)
                {
                    section.Num(key + ".fill_width", fill.ActualWidth);
                    section.Num(key + ".fill_opacity", fill.Opacity);
                }
                RectInt32 r = Device(bars[i]);
                PixelGrid(section, key + ".pixels", shot, new RectInt32(r.X - 1, r.Y - 1, Px(16), r.Height + 2));
            }
            SaveShot(section, "png", shot, "rw", "progress_least", Device(column), Px(4));
        }
        finally
        {
            root!.Children.Remove(host);
            await Task.Delay(500);
        }
    }

    private async Task BothScrollBarsCase()
    {
        ScrollViewer viewer = new()
        {
            Width = 240,
            Height = 200,
            HorizontalScrollBarVisibility = ScrollBarVisibility.Auto,
            VerticalScrollBarVisibility = ScrollBarVisibility.Auto,
            Content = new Border { Width = 1200, Height = 1000, Background = new SolidColorBrush(Colors.White) },
        };
        Grid host = WhiteHost(viewer);
        try
        {
            MovePointer(0, 0);
            await Task.Delay(SettleMilliseconds);
            viewer.ChangeView(300, 300, null, true);
            // Past the time after which the bars hide again.
            await Task.Delay(5000);
            FrameworkElement? vertical = FindNamed(viewer, "VerticalScrollBar");
            FrameworkElement? horizontal = FindNamed(viewer, "HorizontalScrollBar");
            FrameworkElement? corner = FindNamed(viewer, "ScrollBarSeparator");
            RectInt32 v = Device(viewer);
            (int X, int Y) content = (v.X + v.Width / 3, v.Y + v.Height / 3);
            foreach ((string name, var at) in new (string, (int X, int Y)?)[]
            {
                ("rest", null),
                ("on_content", content),
                ("on_vertical", (v.X + v.Width - Px(4), v.Y + v.Height / 3)),
                ("on_horizontal", (v.X + v.Width / 3, v.Y + v.Height - Px(4))),
                ("in_corner", (v.X + v.Width - Px(4), v.Y + v.Height - Px(4))),
            })
            {
                Toml.Section section = Probe("rw", "both_scroll_bars_" + name);
                if (at.HasValue)
                {
                    PointAt(content);
                    await Task.Delay(600);
                    PointAt(at.Value);
                    section.Point("pointer", at.Value.X, at.Value.Y);
                }
                await Task.Delay(2000);
                section.Num("horizontal_offset", viewer.HorizontalOffset);
                section.Num("vertical_offset", viewer.VerticalOffset);
                section.Str("states", States(viewer));
                foreach ((string bar, FrameworkElement? element) in new[] { ("vertical", vertical), ("horizontal", horizontal) })
                {
                    Element(section, bar + ".box", element, viewer);
                    section.Str(bar + ".states", States(element));
                    if (element is not null)
                    {
                        section.Num(bar + ".opacity", element.Opacity);
                        Parts(section, bar + ".parts", element, viewer);
                    }
                }
                Element(section, "corner.box", corner, viewer);
                if (corner is Border filled)
                {
                    section.Num("corner.opacity", filled.Opacity);
                    section.Str("corner.background", BrushText(filled.Background));
                }
                using System.Drawing.Bitmap shot = Grab();
                PixelGrid(section, "corner_pixels", shot, new RectInt32(v.X + v.Width - Px(24), v.Y + v.Height - Px(24), Px(26), Px(26)));
                SaveShot(section, "png", shot, "rw", "both_scroll_bars_" + name, v, Px(4));
            }
        }
        finally
        {
            MovePointer(0, 0);
            root!.Children.Remove(host);
            await Task.Delay(500);
        }
    }

    // ── the menus' keys and presses ─────────────────────────────────────────

    // The open menus, each by its first item's text.
    private string MenusText() => string.Join(" | ", OpenPopups().Select(popup => popup.Child).OfType<DependencyObject>()
        .SelectMany(child => Descendants(child).Prepend(child)).OfType<MenuFlyoutPresenter>().Distinct()
        .Select(menu => Descendants(menu).OfType<MenuFlyoutItem>().FirstOrDefault()?.Text ?? "no item"));

    private async Task MenuKeysCase()
    {
        foreach ((string name, string[] steps) in new (string, string[])[]
        {
            ("down_round", new[] { "down", "down", "down", "down", "down" }),
            ("up_round", new[] { "up", "up", "up", "up", "up" }),
            ("home_end", new[] { "end", "home", "page_down", "page_up" }),
            ("tab", new[] { "tab", "tab", "shift_tab" }),
            ("letter", new[] { "letter_b", "letter_b" }),
            ("left_right", new[] { "left", "right" }),
            ("escape", new[] { "escape" }),
            ("enter", new[] { "enter_down", "enter_up" }),
            ("space", new[] { "space_down", "space_up" }),
            ("toggle", new[] { "up", "up", "up", "enter_down", "enter_up" }),
            ("sub_right", new[] { "up", "up", "right", "down", "down", "left", "right", "escape", "escape" }),
            ("sub_enter", new[] { "up", "up", "enter", "down", "enter" }),
        })
        {
            Toml.Section section = Probe("rw", "menu_keys_" + name);
            await InFront(section, async () =>
            {
                List<string> clicks = new();
                MenuFlyoutItem Item(string text, bool enabled = true)
                {
                    MenuFlyoutItem item = new() { Text = text, IsEnabled = enabled };
                    item.Click += (_, _) => clicks.Add(text);
                    return item;
                }
                ToggleMenuFlyoutItem toggle = new() { Text = "Toggle" };
                toggle.Click += (_, _) => clicks.Add("Toggle");
                MenuFlyoutSubItem sub = new() { Text = "Sub" };
                sub.Items.Add(Item("Sub one"));
                sub.Items.Add(Item("Sub two"));
                MenuFlyout flyout = new();
                flyout.Items.Add(Item("Alpha"));
                flyout.Items.Add(Item("Disabled", false));
                flyout.Items.Add(toggle);
                flyout.Items.Add(new MenuFlyoutSeparator());
                flyout.Items.Add(sub);
                flyout.Items.Add(Item("Bravo"));
                Button button = new() { Content = "Menu", Flyout = flyout };
                Grid host = ProbeHost(button, 40);
                try
                {
                    MovePointer(0, 0);
                    await Task.Delay(600);
                    section.Bool("focused", button.Focus(FocusState.Keyboard));
                    await Task.Delay(400);
                    RequireFront("before the opening enter");
                    Rw7Keys["enter"]();
                    bool opened = await WaitFor(() => flyout.IsOpen, 3000);
                    await Task.Delay(800);
                    if (!opened)
                    {
                        RequireFront("after the opening enter");
                        CaseError(section, "menu_keys_" + name, "the menu did not open by Enter on its button");
                        return;
                    }
                    await TypeSteps(section, "steps", steps, () =>
                        $"open {flyout.IsOpen}; menus [{MenusText()}]; focused {FocusedText()}; toggle {toggle.IsChecked}; clicked [{string.Join(", ", clicks)}]");
                    WindowShot(section, "menu_keys_" + name);
                }
                finally
                {
                    flyout.Hide();
                    ClosePopups();
                    root!.Children.Remove(host);
                    await Task.Delay(500);
                }
            });
        }

        foreach ((string name, string[] steps) in new (string, string[])[]
        {
            ("closed", new[] { "right", "right", "right", "left", "enter", "escape" }),
            ("open", new[] { "down", "down", "right", "right", "right", "left", "escape", "escape" }),
            ("sub", new[] { "down", "down", "right", "right", "left", "left" }),
        })
        {
            Toml.Section section = Probe("rw", "menu_keys_bar_" + name);
            await InFront(section, async () =>
            {
                MenuBar bar = new();
                foreach (string title in new[] { "File", "Edit", "View" })
                {
                    MenuBarItem item = new() { Title = title };
                    item.Items.Add(new MenuFlyoutItem { Text = title + " one" });
                    MenuFlyoutSubItem sub = new() { Text = title + " sub" };
                    sub.Items.Add(new MenuFlyoutItem { Text = title + " sub one" });
                    item.Items.Add(sub);
                    bar.Items.Add(item);
                }
                Grid host = ProbeHost(bar, 24);
                try
                {
                    MovePointer(0, 0);
                    await Task.Delay(600);
                    section.Bool("focused", bar.Items[0].Focus(FocusState.Keyboard));
                    await Task.Delay(400);
                    await TypeSteps(section, "steps", steps, () => $"menus [{MenusText()}]; focused {FocusedText()}");
                    WindowShot(section, "menu_keys_bar_" + name);
                }
                finally
                {
                    ClosePopups();
                    root!.Children.Remove(host);
                    await Task.Delay(500);
                }
            });
        }
    }

    private async Task ContextPressEmptyCase()
    {
        foreach ((string name, bool right, bool near) in new[]
        {
            ("left_far", false, false), ("right_far", true, false), ("left_near", false, true), ("right_near", true, true),
        })
        {
            Toml.Section section = Probe("rw", "context_press_empty_" + name);
            await InFront(section, async () =>
            {
                List<string> events = new();
                MenuFlyout menu = new();
                menu.Items.Add(new MenuFlyoutItem { Text = "One" });
                menu.Items.Add(new MenuFlyoutItem { Text = "Two" });
                menu.Opened += (_, _) => events.Add("menu Opened");
                menu.Closed += (_, _) => events.Add("menu Closed");
                Button owner = new() { Content = "Owner", ContextFlyout = menu };
                owner.ContextRequested += (_, _) => events.Add("owner ContextRequested");
                Grid host = ProbeHost(owner, 40);
                PointerEventHandler pressed = (_, e) => events.Add($"PointerPressed at the page, from {e.OriginalSource?.GetType().Name ?? "none"}");
                PointerEventHandler released = (_, e) => events.Add($"PointerReleased at the page, from {e.OriginalSource?.GetType().Name ?? "none"}");
                root!.AddHandler(UIElement.PointerPressedEvent, pressed, true);
                root.AddHandler(UIElement.PointerReleasedEvent, released, true);
                try
                {
                    MovePointer(0, 0);
                    await Task.Delay(SettleMilliseconds);
                    string State() => $"menu {menu.IsOpen}; focused {FocusedText()}";
                    RectInt32 box = Device(owner);
                    // Left of the button, where its menu does not lie.
                    (int X, int Y) at = near ? (box.X - Px(16), box.Y + box.Height / 2) : OffPlace();
                    section.Point("press_at", at.X, at.Y);
                    int presses = 0;
                    while (!menu.IsOpen && presses < 3)
                    {
                        RequireFront("before the opening press");
                        PointAt(Centre(box));
                        await Task.Delay(400);
                        NativeRw7.Button(true, true);
                        await Task.Delay(100);
                        NativeRw7.Button(true, false);
                        presses++;
                        await WaitFor(() => menu.IsOpen, 3000);
                        await Task.Delay(1000);
                    }
                    section.Int("opening_presses", (uint)presses);
                    section.StrArray("events_at_the_opening", events);
                    if (!menu.IsOpen)
                    {
                        CaseError(section, "context_press_empty_" + name, "the menu did not open in three presses");
                        return;
                    }
                    PointAt(at);
                    await Task.Delay(600);
                    RequireFront("before the press");
                    section.Str("before", State());
                    events.Clear();
                    NativeRw7.Button(right, true);
                    try
                    {
                        await Task.Delay(500);
                        section.Str("pressed", State());
                        section.StrArray("events_at_press", events);
                        events.Clear();
                    }
                    finally
                    {
                        NativeRw7.Button(right, false);
                    }
                    await Task.Delay(1000);
                    section.Str("released", State());
                    section.StrArray("events_at_release", events);
                    WindowShot(section, "context_press_empty_" + name);
                }
                finally
                {
                    menu.Hide();
                    ClosePopups();
                    root.RemoveHandler(UIElement.PointerPressedEvent, pressed);
                    root.RemoveHandler(UIElement.PointerReleasedEvent, released);
                    MovePointer(0, 0);
                    root.Children.Remove(host);
                    await Task.Delay(1000);
                }
            });
        }
    }

    // ── E148, E149: the regional format ─────────────────────────────────────

    // Whether the user's regional format is the one the set asked for.
    private bool LocaleAsAsked(Toml.Section section, string name)
    {
        StringBuilder found = new(85);
        string locale = NativeProbe.GetUserDefaultLocaleName(found, found.Capacity) > 0 ? found.ToString() : "not read";
        section.Str("user_default_locale_name", locale);
        section.Str("home_geographic_region", Try(() => Windows.System.UserProfile.GlobalizationPreferences.HomeGeographicRegion));
        section.Str("input_method", Try(() => Windows.Globalization.Language.CurrentInputMethodLanguageTag));
        string[] argv = Environment.GetCommandLineArgs();
        int at = Array.IndexOf(argv, "--expect-locale");
        if (at < 0 || at + 1 >= argv.Length || argv[at + 1] == locale)
        {
            return true;
        }
        CaseError(section, name, $"the user's locale is {locale}, not {argv[at + 1]}");
        return false;
    }

    // The virtual key of a character that the US layout types without Shift.
    private static byte KeyOf(char c) => c switch
    {
        ',' => (byte)0xBC, // VK_OEM_COMMA
        '.' => (byte)0xBE, // VK_OEM_PERIOD
        ' ' => NativeProbe.VK_SPACE,
        >= '0' and <= '9' => (byte)c,
        >= 'a' and <= 'z' => (byte)(c - 'a' + 'A'),
        _ => throw new ArgumentOutOfRangeException(nameof(c)),
    };

    private async Task NumberSeparatorsCase()
    {
        (string Name, string Text)[] texts =
        {
            ("plain", "42"), ("comma_3", "1,234"), ("comma_1", "1,5"), ("space_3", "1 234"), ("point_3", "1.234"), ("point_1", "1.5"),
            ("comma_point", "1,234.5"), ("point_comma", "1.234,5"), ("comma_2", "12,34"),
        };
        Toml.Section read = Probe("rw", "number_separators_formatter");
        if (!LocaleAsAsked(read, "number_separators"))
        {
            return;
        }
        // As NumberBox's GetRegionalSettingsAwareDecimalFormatter makes it
        // (NumberBox.cpp, winui3/release/2.7.2), and with IsGrouped as well.
        string region = Windows.System.UserProfile.GlobalizationPreferences.HomeGeographicRegion;
        foreach (string locale in new[] { "en-US", "de-DE", "hu-HU", "da-DK" })
        {
            foreach (bool grouped in new[] { false, true })
            {
                Windows.Globalization.NumberFormatting.DecimalFormatter formatter = new(new[] { locale }, region) { IntegerDigits = 1, FractionDigits = 0, IsGrouped = grouped };
                read.StrArray($"{locale}{(grouped ? "_grouped" : "")}", texts.Select(text => $"'{text.Text}' -> {(formatter.ParseDouble(text.Text) is double value ? Number(value) : "no number")}"));
            }
        }
        foreach ((string name, string text) in texts)
        {
            Toml.Section section = Probe("rw", "number_separators_" + name);
            await InFront(section, async () =>
            {
                NumberBox box = new() { Width = 200, Value = 7 };
                List<string> events = new();
                box.ValueChanged += (_, e) => events.Add($"{Number(e.OldValue)} -> {Number(e.NewValue)}");
                Grid host = ProbeHost(box, 40);
                try
                {
                    MovePointer(0, 0);
                    await Task.Delay(800);
                    if (FindNamed(box, "InputBox") is not TextBox field)
                    {
                        CaseError(section, "number_separators_" + name, "the NumberBox has no InputBox");
                        return;
                    }
                    section.Bool("focused", field.Focus(FocusState.Keyboard));
                    await Task.Delay(400);
                    section.Str("before", $"text '{field.Text}' selected '{field.SelectedText}'");
                    events.Clear();
                    foreach (char c in text)
                    {
                        RequireFront("before a character");
                        NativeRw7.Press(KeyOf(c));
                        await Task.Delay(80);
                    }
                    await Task.Delay(300);
                    RequireFront("before enter");
                    section.Str("typed", field.Text);
                    if (field.Text != text)
                    {
                        CaseError(section, "number_separators_" + name, $"the field holds '{field.Text}', not '{text}'");
                        return;
                    }
                    Rw7Keys["enter"]();
                    await Task.Delay(600);
                    RequireFront("after enter");
                    section.Num("value", box.Value);
                    section.Str("text", box.Text);
                    section.Str("field", field.Text);
                    section.StrArray("value_changed", events);
                }
                finally
                {
                    root!.Children.Remove(host);
                    await Task.Delay(300);
                }
            });
        }
    }

    // Typed with keys on a closed box, whose row begins with the second text.
    private static readonly (string Typed, string Row)[] TypedLetters =
    {
        ("x", "y"), ("a", "a"),
        ("a", "ä"), ("a", "á"), ("a", "å"), ("ae", "æ"), ("o", "ö"), ("o", "ó"), ("o", "ő"), ("o", "ø"), ("oe", "œ"), ("u", "ü"), ("u", "ű"),
        ("e", "é"), ("i", "ı"), ("l", "ł"), ("d", "đ"), ("d", "ð"), ("h", "ħ"), ("t", "ŧ"), ("th", "þ"), ("ss", "ß"), ("c", "č"), ("s", "š"), ("n", "ñ"),
    };

    // Searched in both directions.
    private static readonly (string First, string Second)[] SearchedLetters =
    {
        ("x", "y"), ("a", "a"), ("a", "A"), ("a", "ａ"), ("1", "１"),
        ("a", "á"), ("a", "à"), ("a", "â"), ("a", "ä"), ("a", "ã"), ("a", "å"), ("a", "ă"), ("a", "ą"), ("aa", "å"), ("ae", "ä"), ("ae", "æ"),
        ("o", "ó"), ("o", "ö"), ("o", "ő"), ("o", "ø"), ("ö", "ő"), ("ö", "ø"), ("oe", "ö"), ("oe", "œ"),
        ("u", "ú"), ("u", "ü"), ("u", "ű"), ("u", "ů"), ("ü", "ű"), ("ue", "ü"),
        ("e", "é"), ("e", "ę"), ("i", "í"), ("i", "ı"), ("i", "İ"), ("y", "ý"), ("y", "ü"),
        ("l", "ł"), ("d", "đ"), ("d", "ð"), ("h", "ħ"), ("t", "ŧ"), ("th", "þ"), ("ss", "ß"),
        ("c", "č"), ("c", "ç"), ("s", "š"), ("s", "ş"), ("z", "ž"), ("n", "ñ"), ("r", "ř"),
        // Cyrillic: i and short i, ye and yo, i and yi, u and short u, ka and
        // kje, ghe and gje, ghe and ghe with upturn.
        ("\u0438", "\u0439"), ("\u0435", "\u0451"), ("\u0456", "\u0457"), ("\u0443", "\u045E"), ("\u043A", "\u045C"), ("\u0433", "\u0453"), ("\u0433", "\u0491"),
        // Greek: alpha and with tonos, iota and with dialytika, sigma and final.
        ("\u03B1", "\u03AC"), ("\u03B9", "\u03CA"), ("\u03C3", "\u03C2"),
        // Kana: ha against katakana, half width, ba and pa; ya and tu against
        // their small forms.
        ("\u306F", "\u30CF"), ("\u30CF", "\uFF8A"), ("\u306F", "\u3070"), ("\u306F", "\u3071"), ("\u3084", "\u3083"), ("\u3064", "\u3063"),
    };

    private async Task LettersCase()
    {
        // A text longer than the row never matches (E149): each row goes on
        // with "tt", which makes no letter of its own with what stands before
        // it in the sets' languages.
        const string tail = "tt";
        StackPanel Boxes(IEnumerable<string> rows, bool editable, List<ComboBox> boxes)
        {
            StackPanel column = new() { Spacing = 4 };
            foreach (string row in rows)
            {
                ComboBox box = new() { Width = 160, IsEditable = editable };
                if (editable)
                {
                    box.SelectionChangedTrigger = ComboBoxSelectionChangedTrigger.Always;
                }
                box.Items.Add("00");
                box.Items.Add(row);
                boxes.Add(box);
                column.Children.Add(box);
            }
            return column;
        }
        // The first row (x on y) must not be found, the second (a on a) must.
        void Controls(Toml.Section section, string name, IReadOnlyList<int> found)
        {
            if (found.Count < 2 || found[0] != -1 || found[1] != 1)
            {
                CaseError(section, name, $"the two controls gave {string.Join(", ", found.Take(2).Select(index => index.ToString(CultureInfo.InvariantCulture)))}, not -1 and 1");
            }
        }

        Toml.Section typed = Probe("rw", "letters_typed");
        if (!LocaleAsAsked(typed, "letters"))
        {
            return;
        }
        typed.Str("columns", "the letters typed on a closed box, its second row's text, the row chosen after them (-1 none, 1 the second)");
        await InFront(typed, async () =>
        {
            List<ComboBox> boxes = new();
            List<int> found = new();
            List<string> rows = new();
            ScrollViewer view = new() { Height = 440, Width = 220, Content = Boxes(TypedLetters.Select(pair => pair.Row + tail), false, boxes) };
            Grid host = ProbeHost(view, 24);
            try
            {
                MovePointer(0, 0);
                await Task.Delay(SettleMilliseconds);
                for (int i = 0; i < boxes.Count; i++)
                {
                    bool focused = boxes[i].Focus(FocusState.Keyboard);
                    await Task.Delay(200);
                    foreach (char c in TypedLetters[i].Typed)
                    {
                        RequireFront("before a letter");
                        NativeRw7.Press(KeyOf(c));
                        await Task.Delay(120);
                    }
                    await Task.Delay(200);
                    RequireFront("after the letters");
                    found.Add(boxes[i].SelectedIndex);
                    rows.Add($"'{TypedLetters[i].Typed}' on '{TypedLetters[i].Row}{tail}': {boxes[i].SelectedIndex.ToString(CultureInfo.InvariantCulture)}{(focused ? "" : ", the box not focused")}");
                }
                typed.StrArray("pairs", rows);
                Controls(typed, "letters_typed", found);
            }
            finally
            {
                root!.Children.Remove(host);
                await Task.Delay(500);
            }
        });

        Toml.Section searched = Probe("rw", "letters_searched");
        searched.Str("columns", "the editable box's text as it took the focus, its second row's text, the row chosen (-1 none, 1 the second), the text then");
        await InFront(searched, async () =>
        {
            List<(string Text, string Row)> pairs = new();
            foreach ((string first, string second) in SearchedLetters)
            {
                pairs.Add((first, second + tail));
                if (pairs.Count > 2)
                {
                    pairs.Add((second, first + tail));
                }
            }
            pairs.Add(("strass", "Stra\u00DFe"));
            pairs.Add(("stra\u00DFe", "Strasse"));
            List<ComboBox> boxes = new();
            List<int> found = new();
            List<string> rows = new();
            ScrollViewer view = new() { Height = 440, Width = 220, Content = Boxes(pairs.Select(pair => pair.Row), true, boxes) };
            Grid host = ProbeHost(view, 24);
            try
            {
                MovePointer(0, 0);
                await Task.Delay(SettleMilliseconds);
                for (int i = 0; i < boxes.Count; i++)
                {
                    if (FindNamed(boxes[i], "EditableText") is not TextBox field)
                    {
                        CaseError(searched, "letters_searched", "an editable ComboBox has no EditableText");
                        return;
                    }
                    field.Text = pairs[i].Text;
                    boxes[i].Focus(FocusState.Keyboard);
                    await Task.Delay(150);
                    bool focused = FocusManager.GetFocusedElement(root!.XamlRoot) is TextBox { Name: "EditableText" };
                    found.Add(boxes[i].SelectedIndex);
                    rows.Add($"'{pairs[i].Text}' on '{pairs[i].Row}': {boxes[i].SelectedIndex.ToString(CultureInfo.InvariantCulture)}, '{field.Text}'{(focused ? "" : ", the field not focused")}");
                }
                searched.StrArray("pairs", rows);
                Controls(searched, "letters_searched", found);
            }
            finally
            {
                root!.Children.Remove(host);
                await Task.Delay(500);
            }
        });
    }
}
