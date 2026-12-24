// PW5 (probe-passes.md, RW3, RW4; W-29; E121, E57, E55): text, fonts and
// mnemonics; the type ramp's TextBlocks are Reads.cs's TextPass, which runs in
// every set. Tables [pw5.<set>.<case>]:
//   line_heights   Cascadia Mono TextBlocks at 10, 12, 14, 16 and 20 px and
//                  the default font at 14 px: ActualHeight of one line and of
//                  two lines (a LineBreak)
//   cjk            a zh-Hans and a ja line (Language set) in the default font
//                  at 14 px: their ActualHeight, and DWrite's system fallback
//                  runs for each under its locale from no base family, Segoe
//                  UI, Segoe UI Variable and Segoe UI Variable Text
//   family_names   every family of the system collection with a name holding
//                  "Segoe UI Variable": its names in every locale, and per
//                  face the face names, weight, stretch, style and the
//                  informational strings WIN32 family and subfamily,
//                  typographic family and subfamily, full name, PostScript
//                  name and WWS family (RW4)
//   locale         GetUserDefaultLocaleName and its LOCALE_SSCRIPTS
//   access_key     a Button with AccessKey "S", VK_MENU pressed and released:
//                  each open popup's (key tip's) bounds, fill, outline, text
//                  colour and size, and the pixels that differ under the
//                  button's label (W-29)
// PW6 (W-19 to W-25; E3, E34, E75, E87, E88): layouts the files did not
// give. Tables [pw6.<set>.<case>]:
//   breadcrumb     three items: each item's named parts and label, and the
//                  gap from one label's end to the next one's start (G87)
//   infobar_<severity>, infobadge_value, infobadge_icon  title, message and
//                  close button; the named parts and the pixels along each
//                  corner's diagonal, 0 to 7 device px in (G200, G80, G83)
//   list_view      five items, item 1 selected, item 2 focused by the
//                  keyboard, item 3 hovered: per item the pixels that differ
//                  from a capture with none of these, the row through its
//                  centre, its centre column and the columns 0 to 12 device px
//                  inside its left edge (W-24; G56, G57, G59)
//   navigation_view  Left mode, the pane open, 1024 px wide (the window
//                  resized to the display's work area): the pane's centre
//                  pixel, the items', the selection indicator's, a header's
//                  and a separator's bounds (G235, G237 to G242)
//   command_bar_focus  four AppBarButtons and a checked AppBarToggleButton:
//                  the focused element after each of eight Tabs from a
//                  TextBox before the bar, and after a click on a button
//                  (G286, E34)
//   command_bar_toggle_<state>  the checked toggle at rest, hovered, pressed,
//                  disabled (G283 to G285)
//   tab_view       four tabs, the second selected, the fourth hovered: each
//                  tab's parts, the pixel columns at its right edge and at its
//                  separator, and the rows at the strip's bottom (E3)
//   expander_<state>  collapsed, its chevron at rest, hovered and pressed: the
//                  chevron button's fill (W-22)
using System.Globalization;
using System.Runtime.InteropServices;
using System.Text;
using Microsoft.UI;
using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Documents;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Media;
using Windows.Graphics;

namespace WinUiHost;

public partial class App
{
    private static readonly double[] MonoSizes = { 10, 12, 14, 16, 20 };

    private static TextBlock SampleBlock(double size, string? family, bool twoLines)
    {
        TextBlock block = new()
        {
            FontSize = size,
            Foreground = new SolidColorBrush(Colors.Black),
        };
        if (family is not null)
        {
            block.FontFamily = new FontFamily(family);
        }
        block.Inlines.Add(new Run { Text = "Ag Typography 0123" });
        if (twoLines)
        {
            block.Inlines.Add(new LineBreak());
            block.Inlines.Add(new Run { Text = "Ag Typography 0123" });
        }
        return block;
    }

    private async Task TextFontsPass()
    {
        StackPanel panel = new()
        {
            Background = new SolidColorBrush(Colors.White),
            Padding = new Thickness(8),
        };
        List<(string Key, TextBlock One, TextBlock Two)> blocks = new();
        foreach (double size in MonoSizes)
        {
            blocks.Add(($"cascadia_mono_{size.ToString("0", CultureInfo.InvariantCulture)}", SampleBlock(size, "Cascadia Mono", false), SampleBlock(size, "Cascadia Mono", true)));
        }
        blocks.Add(("default_14", SampleBlock(14, null, false), SampleBlock(14, null, true)));
        foreach (var (_, one, two) in blocks)
        {
            panel.Children.Add(one);
            panel.Children.Add(two);
        }
        TextBlock zh = new() { Text = "直汉字中文", Language = "zh-Hans", FontSize = 14, Foreground = new SolidColorBrush(Colors.Black) };
        TextBlock ja = new() { Text = "直あア日本語", Language = "ja", FontSize = 14, Foreground = new SolidColorBrush(Colors.Black) };
        panel.Children.Add(zh);
        panel.Children.Add(ja);
        Grid host = ProbeHost(panel, 8);
        try
        {
            await Task.Delay(SettleMilliseconds);
            Toml.Section heights = Probe("pw5", "line_heights");
            foreach ((string key, TextBlock one, TextBlock two) in blocks)
            {
                heights.Num($"{key}.font_size", one.FontSize);
                heights.Str($"{key}.font_family", one.FontFamily.Source);
                heights.Num($"{key}.one_line", one.ActualHeight);
                heights.Num($"{key}.two_lines", two.ActualHeight);
                heights.Num($"{key}.one_line_width", one.ActualWidth);
                heights.Num($"{key}.baseline_offset", one.BaselineOffset);
            }
            using (System.Drawing.Bitmap shot = Grab())
            {
                SaveShot(heights, "png", shot, "pw5", "text", Device(panel), 0);
            }

            Toml.Section cjk = Probe("pw5", "cjk");
            foreach ((string key, string culture, TextBlock block) in new[] { ("zh_hans", "zh-Hans", zh), ("ja", "ja", ja) })
            {
                cjk.Str($"{key}.text", block.Text);
                cjk.Str($"{key}.language", block.Language);
                cjk.Str($"{key}.font_family", block.FontFamily.Source);
                cjk.Num($"{key}.line_height", block.ActualHeight);
                Element(cjk, $"{key}.bounds", block, root);
                try
                {
                    DWrite.RecordFallback(cjk, key, culture, block.Text);
                }
                catch (Exception e)
                {
                    cjk.Str($"{key}.fallback_error", e.Message);
                    errors.Add($"pw5 fallback {key}: {e.Message}");
                }
            }
        }
        finally
        {
            root!.Children.Remove(host);
            await Task.Delay(500);
        }

        Toml.Section families = Probe("pw5", "family_names");
        try
        {
            DWrite.RecordFamilies(families, "Segoe UI Variable");
        }
        catch (Exception e)
        {
            families.Str("error", e.Message);
            errors.Add("pw5 family names: " + e.Message);
        }

        Toml.Section locale = Probe("pw5", "locale");
        StringBuilder name = new(85);
        int length = NativeProbe.GetUserDefaultLocaleName(name, name.Capacity);
        locale.Str("user_default_locale_name", length > 0 ? name.ToString() : $"error {Marshal.GetLastPInvokeError()}");
        if (length > 0)
        {
            StringBuilder scripts = new(256);
            int written = NativeProbe.GetLocaleInfoEx(name.ToString(), NativeProbe.LOCALE_SSCRIPTS, scripts, scripts.Capacity);
            locale.Str("locale_sscripts", written > 0 ? scripts.ToString() : $"error {Marshal.GetLastPInvokeError()}");
        }
        locale.Str("current_ui_culture", CultureInfo.CurrentUICulture.Name);
        locale.Str("current_culture", CultureInfo.CurrentCulture.Name);

        await AccessKeyCase();
    }

    private async Task AccessKeyCase()
    {
        Toml.Section section = Probe("pw5", "access_key");
        Button save = new()
        {
            Content = "Save",
            AccessKey = "S",
            HorizontalAlignment = HorizontalAlignment.Left,
            VerticalAlignment = VerticalAlignment.Top,
            Margin = new Thickness(40, 120, 0, 0),
        };
        root!.Children.Add(save);
        try
        {
            MovePointer(0, 0);
            window!.Activate();
            await Task.Delay(SettleMilliseconds);
            section.Str("focused_before", FocusedName());
            RectInt32 button = Device(save);
            RectInt32 area = Grow(button, Px(40));
            using System.Drawing.Bitmap before = Grab();
            NativeMotion.TypeKey(NativeProbe.VK_MENU);
            await Task.Delay(1000);
            using System.Drawing.Bitmap after = Grab();
            IReadOnlyList<Popup> popups = OpenPopups();
            section.Int("open_popups", (uint)popups.Count);
            int index = 0;
            foreach (Popup popup in popups)
            {
                if (popup.Child is not FrameworkElement tip)
                {
                    continue;
                }
                string key = $"key_tip.{index}";
                section.Str($"{key}.type", tip.GetType().FullName ?? "");
                Element(section, $"{key}.bounds", tip, root);
                if (tip is Control control)
                {
                    section.Str($"{key}.control_background", BrushText(control.Background));
                    section.Str($"{key}.control_border_brush", BrushText(control.BorderBrush));
                    section.Str($"{key}.control_border_thickness", control.BorderThickness.ToString());
                    section.Str($"{key}.control_padding", control.Padding.ToString());
                    section.Str($"{key}.control_corner_radius", control.CornerRadius.ToString());
                }
                Border? border = tip as Border ?? Descendants(tip).OfType<Border>().FirstOrDefault();
                if (border is not null)
                {
                    section.Str($"{key}.border_background", BrushText(border.Background));
                    section.Str($"{key}.border_brush", BrushText(border.BorderBrush));
                    section.Str($"{key}.border_thickness", border.BorderThickness.ToString());
                    section.Str($"{key}.border_corner_radius", border.CornerRadius.ToString());
                    section.Str($"{key}.border_padding", border.Padding.ToString());
                }
                TextBlock? text = tip as TextBlock ?? Descendants(tip).OfType<TextBlock>().FirstOrDefault();
                if (text is not null)
                {
                    section.Str($"{key}.text", text.Text);
                    section.Str($"{key}.text_foreground", BrushText(text.Foreground));
                    section.Num($"{key}.text_font_size", text.FontSize);
                    section.Str($"{key}.text_font_family", text.FontFamily.Source);
                    section.Str($"{key}.text_font_weight", text.FontWeight.Weight.ToString(CultureInfo.InvariantCulture));
                    Element(section, $"{key}.text_bounds", text, root);
                }
                (int cx, int cy) = Centre(Device(tip));
                section.Str($"{key}.centre", Pixel(after, cx, cy));
                index++;
            }
            TextBlock? label = Descendants(save).OfType<TextBlock>().FirstOrDefault(t => t.Text == "Save");
            Element(section, "label", label, root);
            DiffBox(section, "button_differs", before, after, Grow(button, Px(2)));
            if (label is not null)
            {
                RectInt32 l = Device(label);
                RectInt32 under = new(l.X, l.Y + l.Height / 2, l.Width, l.Height - l.Height / 2 + Px(4));
                section.Rect("under_label_area", under);
                DiffBox(section, "under_label_differs", before, after, under);
            }
            SaveShot(section, "before_png", before, "pw5", "access_key_before", area, 0);
            SaveShot(section, "after_png", after, "pw5", "access_key_after", area, 0);
            NativeMotion.TypeKey(NativeProbe.VK_ESCAPE);
            await Task.Delay(800);
            section.Int("open_popups_after_escape", (uint)OpenPopups().Count);
        }
        finally
        {
            root.Children.Remove(save);
            await Task.Delay(500);
        }
    }

    // ── PW6 ─────────────────────────────────────────────────────────────────

    private async Task BreadcrumbPass()
    {
        BreadcrumbBar crumbs = new() { ItemsSource = new List<string> { "Home", "Documents", "Folder" } };
        Grid host = ProbeHost(crumbs, 40);
        try
        {
            MovePointer(0, 0);
            await Task.Delay(SettleMilliseconds);
            Toml.Section section = Probe("pw6", "breadcrumb");
            Element(section, "bar", crumbs, root);
            List<BreadcrumbBarItem> items = Descendants(crumbs).OfType<BreadcrumbBarItem>().ToList();
            section.Int("items", (uint)items.Count);
            List<TextBlock?> labels = new();
            for (int i = 0; i < items.Count; i++)
            {
                Element(section, $"item.{i}.bounds", items[i], root);
                Parts(section, $"item.{i}.parts", items[i], items[i]);
                TextBlock? label = Descendants(items[i]).OfType<TextBlock>().FirstOrDefault(t => !string.IsNullOrEmpty(t.Text));
                labels.Add(label);
                Element(section, $"item.{i}.label", label, root);
                section.Str($"item.{i}.label_text", label?.Text ?? "");
            }
            for (int i = 0; i + 1 < labels.Count; i++)
            {
                if (labels[i] is TextBlock a && labels[i + 1] is TextBlock b)
                {
                    RectInt32 ra = Device(a);
                    RectInt32 rb = Device(b);
                    Signed(section, $"label_gap_device.{i}", rb.X - (ra.X + ra.Width));
                }
            }
            using System.Drawing.Bitmap shot = Grab();
            SaveShot(section, "png", shot, "pw6", "breadcrumb", Device(crumbs), Px(8));
        }
        finally
        {
            root!.Children.Remove(host);
            await Task.Delay(500);
        }
    }

    private async Task InfoPass()
    {
        StackPanel panel = new() { Spacing = 8, Width = 480 };
        List<(string Name, FrameworkElement Control)> controls = new();
        foreach (InfoBarSeverity severity in new[] { InfoBarSeverity.Informational, InfoBarSeverity.Success, InfoBarSeverity.Warning, InfoBarSeverity.Error })
        {
            InfoBar bar = new()
            {
                Severity = severity,
                Title = "Title",
                Message = "Message",
                IsClosable = true,
                IsOpen = true,
            };
            panel.Children.Add(bar);
            controls.Add(($"infobar_{severity.ToString().ToLowerInvariant()}", bar));
        }
        InfoBadge value = new() { Value = 5 };
        InfoBadge icon = new() { IconSource = new SymbolIconSource { Symbol = Symbol.Setting } };
        StackPanel badges = new() { Orientation = Orientation.Horizontal, Spacing = 24 };
        badges.Children.Add(value);
        badges.Children.Add(icon);
        panel.Children.Add(badges);
        controls.Add(("infobadge_value", value));
        controls.Add(("infobadge_icon", icon));
        Grid host = ProbeHost(panel, 24);
        try
        {
            MovePointer(0, 0);
            await Task.Delay(SettleMilliseconds);
            using System.Drawing.Bitmap shot = Grab();
            foreach ((string name, FrameworkElement control) in controls)
            {
                Toml.Section section = Probe("pw6", name);
                Element(section, "control", control, root);
                Parts(section, "parts", control, control);
                TextBlock[] texts = Descendants(control).OfType<TextBlock>().Where(t => !string.IsNullOrEmpty(t.Text)).ToArray();
                for (int i = 0; i < texts.Length; i++)
                {
                    section.Str($"text.{i}.text", texts[i].Text);
                    Element(section, $"text.{i}.bounds", texts[i], control);
                }
                Corners(section, shot, Device(control));
                SaveShot(section, "png", shot, "pw6", name, Device(control), Px(4));
            }
        }
        finally
        {
            root!.Children.Remove(host);
            await Task.Delay(500);
        }
    }

    private static void Corners(Toml.Section section, System.Drawing.Bitmap shot, RectInt32 r)
    {
        int right = r.X + r.Width - 1;
        int bottom = r.Y + r.Height - 1;
        foreach ((string name, int x, int y, int dx, int dy) in new[]
        {
            ("top_left", r.X, r.Y, 1, 1),
            ("top_right", right, r.Y, -1, 1),
            ("bottom_left", r.X, bottom, 1, -1),
            ("bottom_right", right, bottom, -1, -1),
        })
        {
            List<string> items = new();
            for (int k = 0; k <= 7; k++)
            {
                items.Add($"[{k}, \"{Pixel(shot, x + dx * k, y + dy * k)}\"]");
            }
            section.Lines.Add($"corner.{name} = [{string.Join(", ", items)}]");
        }
    }

    private async Task ListPass()
    {
        ListView list = new() { Width = 240, SelectionMode = ListViewSelectionMode.Single, SingleSelectionFollowsFocus = false };
        for (int i = 0; i < 5; i++)
        {
            list.Items.Add($"Item {i}");
        }
        Grid host = ProbeHost(list, 24);
        try
        {
            MovePointer(0, 0);
            list.SelectedIndex = -1;
            await Task.Delay(SettleMilliseconds);
            Toml.Section section = Probe("pw6", "list_view");
            using System.Drawing.Bitmap plain = Grab();
            list.SelectedIndex = 1;
            if (list.ContainerFromIndex(2) is ListViewItem focusTarget)
            {
                focusTarget.Focus(FocusState.Keyboard);
            }
            if (list.ContainerFromIndex(3) is ListViewItem hoverTarget)
            {
                PointAt(Centre(Device(hoverTarget)));
            }
            await Task.Delay(SettleMilliseconds);
            section.Str("focused", FocusedName());
            Signed(section, "selected_index", list.SelectedIndex);
            using System.Drawing.Bitmap states = Grab();
            Element(section, "list", list, root);
            for (int i = 0; i < 5; i++)
            {
                if (list.ContainerFromIndex(i) is not ListViewItem item)
                {
                    section.Str($"item.{i}.error", "no container");
                    continue;
                }
                string key = $"item.{i}";
                section.Str($"{key}.role", i switch { 1 => "selected", 2 => "keyboard focus", 3 => "hovered", _ => "plain" });
                section.Str($"{key}.focus_state", item.FocusState.ToString());
                Element(section, $"{key}.bounds", item, list);
                RectInt32 r = Device(item);
                DiffBox(section, $"{key}.differs_from_none", states, plain, Grow(r, Px(4)));
                int cy = r.Y + r.Height / 2;
                PixelRow(section, $"{key}.centre_row", states, cy, r.X - Px(4), r.X + r.Width + Px(4) - 1);
                PixelColumn(section, $"{key}.centre_column", states, r.X + r.Width / 2, r.Y - Px(4), r.Y + r.Height + Px(4) - 1);
                for (int k = 0; k <= 12; k++)
                {
                    PixelColumn(section, $"{key}.left_column.{k}", states, r.X + k, r.Y - Px(4), r.Y + r.Height + Px(4) - 1);
                }
            }
            SaveShot(section, "png", states, "pw6", "list_view", Device(list), Px(8));
            SaveShot(section, "plain_png", plain, "pw6", "list_view_plain", Device(list), Px(8));
        }
        finally
        {
            MovePointer(0, 0);
            root!.Children.Remove(host);
            await Task.Delay(500);
        }
    }

    private async Task NavigationPass()
    {
        AppWindow appWindow = window!.AppWindow;
        RectInt32 before = new(appWindow.Position.X, appWindow.Position.Y, appWindow.Size.Width, appWindow.Size.Height);
        NavigationViewItem home = new() { Content = "Home", Icon = new SymbolIcon(Symbol.Home), Name = "nav_home" };
        NavigationViewItem documents = new() { Content = "Documents", Icon = new SymbolIcon(Symbol.Document), Name = "nav_documents" };
        NavigationViewItemSeparator separator = new() { Name = "nav_separator" };
        NavigationViewItemHeader header = new() { Content = "Header", Name = "nav_header" };
        NavigationViewItem settings = new() { Content = "Settings", Icon = new SymbolIcon(Symbol.Setting), Name = "nav_settings" };
        NavigationView navigation = new()
        {
            PaneDisplayMode = NavigationViewPaneDisplayMode.Left,
            IsPaneOpen = true,
            IsBackButtonVisible = NavigationViewBackButtonVisible.Collapsed,
            IsSettingsVisible = false,
            Width = 1024,
            HorizontalAlignment = HorizontalAlignment.Left,
            Content = new TextBlock { Text = "Content" },
        };
        foreach (object item in new object[] { home, documents, separator, header, settings })
        {
            navigation.MenuItems.Add(item);
        }
        navigation.SelectedItem = home;
        root!.Children.Add(navigation);
        try
        {
            RectInt32 work = DisplayArea.Primary.WorkArea;
            appWindow.MoveAndResize(work);
            MovePointer(0, 0);
            await Task.Delay(SettleMilliseconds * 2);
            Toml.Section section = Probe("pw6", "navigation_view");
            section.Size("app_window_size", appWindow.Size.Width, appWindow.Size.Height);
            section.Num("actual_width", navigation.ActualWidth);
            section.Str("display_mode", navigation.DisplayMode.ToString());
            section.Bool("is_pane_open", navigation.IsPaneOpen);
            FrameworkElement? pane = FindNamed(navigation, "PaneContentGrid") ?? FindNamed(navigation, "PaneRoot");
            section.Str("pane.name", pane?.Name ?? "");
            Element(section, "pane.bounds", pane, root);
            foreach ((string name, FrameworkElement item) in new (string, FrameworkElement)[]
            {
                ("home", home), ("documents", documents), ("separator", separator), ("header", header), ("settings", settings),
            })
            {
                Element(section, $"item.{name}", item, navigation);
            }
            Element(section, "selection_indicator", FindNamed(home, "SelectionIndicator"), navigation);
            Parts(section, "parts.home", home, navigation);
            Parts(section, "parts.separator", separator, navigation);
            Parts(section, "parts.header", header, navigation);
            using System.Drawing.Bitmap shot = Grab();
            if (pane is not null)
            {
                (int cx, int cy) = Centre(Device(pane));
                section.Point("pane.centre_at", cx, cy);
                section.Str("pane.centre", Pixel(shot, cx, cy));
            }
            SaveShot(section, "png", shot, "pw6", "navigation_view", WindowDevice(), 0);
        }
        finally
        {
            root.Children.Remove(navigation);
            appWindow.MoveAndResize(before);
            await Task.Delay(SettleMilliseconds);
        }
    }

    private async Task CommandBarPass()
    {
        TextBox field = new() { Width = 200, Name = "field" };
        CommandBar bar = new() { IsDynamicOverflowEnabled = false, HorizontalAlignment = HorizontalAlignment.Left };
        foreach ((string name, Symbol symbol) in new[] { ("add", Symbol.Add), ("edit", Symbol.Edit), ("delete", Symbol.Delete), ("copy", Symbol.Copy) })
        {
            bar.PrimaryCommands.Add(new AppBarButton { Icon = new SymbolIcon(symbol), Label = name, Name = name });
        }
        AppBarToggleButton pin = new() { Icon = new SymbolIcon(Symbol.Pin), Label = "pin", Name = "pin", IsChecked = true };
        bar.PrimaryCommands.Add(pin);
        StackPanel panel = new() { Spacing = 16 };
        panel.Children.Add(field);
        panel.Children.Add(bar);
        Grid host = ProbeHost(panel, 24);
        try
        {
            MovePointer(0, 0);
            await Task.Delay(SettleMilliseconds);
            Toml.Section section = Probe("pw6", "command_bar_focus");
            field.Focus(FocusState.Keyboard);
            await Task.Delay(400);
            section.Str("start", FocusedName());
            List<string> order = new();
            for (int i = 0; i < 8; i++)
            {
                NativeMotion.TypeKey(NativeProbe.VK_TAB);
                await Task.Delay(400);
                order.Add(FocusedName());
            }
            section.StrArray("tab_order", order);
            field.Focus(FocusState.Programmatic);
            await Task.Delay(400);
            section.Str("before_click", FocusedName());
            FrameworkElement add = bar.PrimaryCommands.OfType<AppBarButton>().First();
            PointAt(Centre(Device(add)));
            await Task.Delay(400);
            NativeMotion.MouseButton(true);
            NativeMotion.MouseButton(false);
            await Task.Delay(600);
            section.Str("after_click", FocusedName());
            section.Bool("focus_moved_on_click", !ReferenceEquals(FocusManager.GetFocusedElement(root!.XamlRoot), field));
            MovePointer(0, 0);
            await Task.Delay(400);

            RectInt32 r = Device(pin);
            foreach (string how in new[] { "rest", "hover", "pressed", "disabled" })
            {
                Toml.Section state = Probe("pw6", $"command_bar_toggle_{how}");
                void Read()
                {
                    Element(state, "toggle", pin, root);
                    state.Str("is_checked", pin.IsChecked?.ToString() ?? "null");
                    using System.Drawing.Bitmap shot = Grab();
                    (int cx, int cy) = Centre(r);
                    state.Str("centre", Pixel(shot, cx, cy));
                    state.Str("inside_top_left", Pixel(shot, r.X + Px(4), r.Y + Px(4)));
                    SaveShot(state, "png", shot, "pw6", $"command_bar_toggle_{how}", r, Px(4));
                }
                switch (how)
                {
                    case "rest":
                        MovePointer(0, 0);
                        await Task.Delay(600);
                        Read();
                        break;
                    case "hover":
                        PointAt(Centre(r));
                        await Task.Delay(600);
                        Read();
                        break;
                    case "pressed":
                        PointAt(Centre(r));
                        await Task.Delay(400);
                        await Pressed(() =>
                        {
                            Read();
                            return Task.CompletedTask;
                        }, (r.X + r.Width / 2, r.Y + r.Height + Px(80)));
                        break;
                    case "disabled":
                        MovePointer(0, 0);
                        pin.IsEnabled = false;
                        await Task.Delay(600);
                        Read();
                        pin.IsEnabled = true;
                        break;
                }
                state.Str("is_checked_after", pin.IsChecked?.ToString() ?? "null");
                pin.IsChecked = true;
                MovePointer(0, 0);
                await Task.Delay(300);
            }
        }
        finally
        {
            MovePointer(0, 0);
            root!.Children.Remove(host);
            await Task.Delay(500);
        }
    }

    private async Task TabViewPass()
    {
        TabView tabs = new() { Width = 600, Height = 200 };
        for (int i = 1; i <= 4; i++)
        {
            tabs.TabItems.Add(new TabViewItem { Header = $"Tab {i}", Content = new TextBlock { Text = $"Content {i}" } });
        }
        tabs.SelectedIndex = 1;
        Grid host = ProbeHost(tabs, 24);
        try
        {
            MovePointer(0, 0);
            await Task.Delay(SettleMilliseconds);
            List<TabViewItem> items = tabs.TabItems.OfType<TabViewItem>().ToList();
            PointAt(Centre(Device(items[3])));
            await Task.Delay(SettleMilliseconds);
            Toml.Section section = Probe("pw6", "tab_view");
            Element(section, "tab_view", tabs, root);
            using System.Drawing.Bitmap shot = Grab();
            int strip = int.MinValue;
            for (int i = 0; i < items.Count; i++)
            {
                string key = $"tab.{i}";
                section.Str($"{key}.role", i switch { 1 => "selected", 3 => "hovered", _ => "plain" });
                Element(section, $"{key}.bounds", items[i], tabs);
                Parts(section, $"{key}.parts", items[i], items[i]);
                RectInt32 r = Device(items[i]);
                strip = Math.Max(strip, r.Y + r.Height);
                PixelColumn(section, $"{key}.right_column_inside", shot, r.X + r.Width - 1, r.Y, r.Y + r.Height - 1);
                PixelColumn(section, $"{key}.right_column_outside", shot, r.X + r.Width, r.Y, r.Y + r.Height - 1);
                if (FindNamed(items[i], "TabSeparator") is FrameworkElement separator)
                {
                    RectInt32 s = Device(separator);
                    Signed(section, $"{key}.separator_x", s.X + s.Width / 2);
                    PixelColumn(section, $"{key}.separator_column", shot, s.X + s.Width / 2, r.Y, r.Y + r.Height - 1);
                }
            }
            RectInt32 view = Device(tabs);
            foreach (int dy in new[] { -1, 0, 1 })
            {
                PixelRow(section, $"strip_bottom.row_{dy + 1}", shot, strip + dy, view.X, view.X + view.Width - 1);
            }
            Signed(section, "strip_bottom.y", strip);
            SaveShot(section, "png", shot, "pw6", "tab_view", view, Px(8));
        }
        finally
        {
            MovePointer(0, 0);
            root!.Children.Remove(host);
            await Task.Delay(500);
        }
    }

    private async Task ExpanderPass()
    {
        Expander expander = new() { Header = "Expander", Content = new TextBlock { Text = "Content" }, IsExpanded = false, Width = 300 };
        Grid host = ProbeHost(expander, 24);
        try
        {
            MovePointer(0, 0);
            await Task.Delay(SettleMilliseconds);
            FrameworkElement? border = FindNamed(expander, "ExpandCollapseChevronBorder");
            FrameworkElement? chevron = FindNamed(expander, "ExpandCollapseChevron");
            FrameworkElement target = border ?? chevron ?? FindNamed(expander, "ExpanderHeader") ?? expander;
            RectInt32 r = Device(target);
            foreach (string how in new[] { "rest", "hover", "pressed" })
            {
                Toml.Section section = Probe("pw6", $"expander_{how}");
                if (how == "rest")
                {
                    Parts(section, "parts", expander, expander);
                }
                void Read()
                {
                    section.Str("target", target.Name);
                    Element(section, "chevron_border.bounds", border, expander);
                    Element(section, "chevron.bounds", chevron, expander);
                    if (border is Border b)
                    {
                        section.Str("chevron_border.background", BrushText(b.Background));
                        section.Str("chevron_border.border_brush", BrushText(b.BorderBrush));
                    }
                    if (chevron is IconElement glyph)
                    {
                        section.Str("chevron.foreground", BrushText(glyph.Foreground));
                    }
                    using System.Drawing.Bitmap shot = Grab();
                    (int cx, int cy) = Centre(r);
                    section.Str("target_centre", Pixel(shot, cx, cy));
                    section.Str("target_inside_top_left", Pixel(shot, r.X + Px(2), r.Y + Px(2)));
                    PixelRow(section, "target_row", shot, cy, r.X, r.X + r.Width - 1);
                    SaveShot(section, "png", shot, "pw6", $"expander_{how}", Device(expander), Px(4));
                }
                switch (how)
                {
                    case "rest":
                        MovePointer(0, 0);
                        await Task.Delay(600);
                        Read();
                        break;
                    case "hover":
                        PointAt(Centre(r));
                        await Task.Delay(600);
                        Read();
                        break;
                    case "pressed":
                        PointAt(Centre(r));
                        await Task.Delay(400);
                        await Pressed(() =>
                        {
                            Read();
                            return Task.CompletedTask;
                        }, (r.X + r.Width / 2, r.Y + r.Height + Px(120)));
                        break;
                }
                section.Bool("is_expanded_after", expander.IsExpanded);
                expander.IsExpanded = false;
                MovePointer(0, 0);
                await Task.Delay(400);
            }
        }
        finally
        {
            root!.Children.Remove(host);
            await Task.Delay(500);
        }
    }
}

internal static unsafe partial class DWrite
{
    private static readonly (string Key, string? Family)[] FallbackFamilies =
    {
        ("system", null),
        ("segoe_ui", "Segoe UI"),
        ("segoe_ui_variable", "Segoe UI Variable"),
        ("segoe_ui_variable_text", "Segoe UI Variable Text"),
    };

    // DWRITE_INFORMATIONAL_STRING_ID values (dwrite.h).
    private static readonly (string Key, int Id)[] InformationalStrings =
    {
        ("win32_family", 11),
        ("win32_subfamily", 12),
        ("typographic_family", 13),
        ("typographic_subfamily", 14),
        ("full_name", 16),
        ("postscript_name", 17),
        ("wws_family", 19),
    };

    private static IntPtr SharedFactory(Toml.Section section, string prefix)
    {
        Guid iid = Factory2Iid;
        int hr = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED, ref iid, out IntPtr factory);
        if (hr != S_OK || factory == IntPtr.Zero)
        {
            section.Str(prefix + "factory_error", $"DWriteCreateFactory(IDWriteFactory2): 0x{hr:X8}");
            return IntPtr.Zero;
        }
        return factory;
    }

    private static IntPtr SystemCollection(IntPtr factory)
    {
        IntPtr collection = IntPtr.Zero;
        int hr = ((delegate* unmanaged<IntPtr, IntPtr*, int, int>)Vtbl(factory)[3])(factory, &collection, 0);
        return hr == S_OK ? collection : IntPtr.Zero;
    }

    // `prefix.runs_<family>`: the system fallback's runs for `text` under
    // `locale` from each base family (MapAll).
    public static void RecordFallback(Toml.Section section, string prefix, string locale, string text)
    {
        IntPtr factory = SharedFactory(section, prefix + ".");
        if (factory == IntPtr.Zero)
        {
            return;
        }
        try
        {
            IntPtr fallback = IntPtr.Zero;
            int hr = ((delegate* unmanaged<IntPtr, IntPtr*, int>)Vtbl(factory)[26])(factory, &fallback);
            if (hr != S_OK || fallback == IntPtr.Zero)
            {
                section.Str(prefix + ".fallback_error", $"GetSystemFontFallback: 0x{hr:X8}");
                return;
            }
            IntPtr collection = SystemCollection(factory);
            IntPtr source = CreateSource();
            foreach ((string key, string? family) in FallbackFamilies)
            {
                section.StrArray($"{prefix}.runs_{key}", MapAll(fallback, source, collection, locale, text, family));
            }
            Release(collection);
            Release(fallback);
        }
        finally
        {
            Release(factory);
        }
    }

    // `family.<n>`: each family of the system collection with a name that
    // holds `contains`, its names and its faces' strings.
    public static void RecordFamilies(Toml.Section section, string contains)
    {
        IntPtr factory = SharedFactory(section, "");
        if (factory == IntPtr.Zero)
        {
            return;
        }
        try
        {
            IntPtr collection = SystemCollection(factory);
            if (collection == IntPtr.Zero)
            {
                section.Str("collection_error", "GetSystemFontCollection failed");
                return;
            }
            uint count = ((delegate* unmanaged<IntPtr, uint>)Vtbl(collection)[3])(collection);
            section.Int("system_families", count);
            uint found = 0;
            for (uint i = 0; i < count; i++)
            {
                IntPtr family = IntPtr.Zero;
                if (((delegate* unmanaged<IntPtr, uint, IntPtr*, int>)Vtbl(collection)[4])(collection, i, &family) != S_OK || family == IntPtr.Zero)
                {
                    continue;
                }
                try
                {
                    IntPtr names = IntPtr.Zero;
                    if (((delegate* unmanaged<IntPtr, IntPtr*, int>)Vtbl(family)[6])(family, &names) != S_OK || names == IntPtr.Zero)
                    {
                        continue;
                    }
                    List<string> all = AllStrings(names);
                    Release(names);
                    if (!all.Any(name => name.Contains(contains, StringComparison.OrdinalIgnoreCase)))
                    {
                        continue;
                    }
                    string key = $"family.{found}";
                    section.StrArray(key + ".names", all);
                    uint fonts = ((delegate* unmanaged<IntPtr, uint>)Vtbl(family)[4])(family);
                    for (uint j = 0; j < fonts; j++)
                    {
                        IntPtr font = IntPtr.Zero;
                        if (((delegate* unmanaged<IntPtr, uint, IntPtr*, int>)Vtbl(family)[5])(family, j, &font) != S_OK || font == IntPtr.Zero)
                        {
                            continue;
                        }
                        RecordFace(section, $"{key}.face.{j}", font);
                        Release(font);
                    }
                    found++;
                }
                finally
                {
                    Release(family);
                }
            }
            section.Int("families_found", found);
            Release(collection);
        }
        finally
        {
            Release(factory);
        }
    }

    private static void RecordFace(Toml.Section section, string key, IntPtr font)
    {
        void** v = Vtbl(font);
        section.Int(key + ".weight", (uint)((delegate* unmanaged<IntPtr, int>)v[4])(font));
        section.Int(key + ".stretch", (uint)((delegate* unmanaged<IntPtr, int>)v[5])(font));
        section.Int(key + ".style", (uint)((delegate* unmanaged<IntPtr, int>)v[6])(font));
        IntPtr faces = IntPtr.Zero;
        if (((delegate* unmanaged<IntPtr, IntPtr*, int>)v[8])(font, &faces) == S_OK && faces != IntPtr.Zero)
        {
            section.StrArray(key + ".face_names", AllStrings(faces));
            Release(faces);
        }
        foreach ((string name, int id) in InformationalStrings)
        {
            IntPtr strings = IntPtr.Zero;
            int exists = 0;
            int hr = ((delegate* unmanaged<IntPtr, int, IntPtr*, int*, int>)v[9])(font, id, &strings, &exists);
            if (hr == S_OK && exists != 0 && strings != IntPtr.Zero)
            {
                section.StrArray($"{key}.{name}", AllStrings(strings));
            }
            else
            {
                section.StrArray($"{key}.{name}", Array.Empty<string>());
            }
            Release(strings);
        }
    }

    // Every string of an IDWriteLocalizedStrings as "<locale>: <string>".
    private static List<string> AllStrings(IntPtr strings)
    {
        List<string> result = new();
        void** v = Vtbl(strings);
        uint count = ((delegate* unmanaged<IntPtr, uint>)v[3])(strings);
        for (uint i = 0; i < count; i++)
        {
            uint localeLength = 0;
            uint length = 0;
            if (((delegate* unmanaged<IntPtr, uint, uint*, int>)v[5])(strings, i, &localeLength) != S_OK
                || ((delegate* unmanaged<IntPtr, uint, uint*, int>)v[7])(strings, i, &length) != S_OK)
            {
                result.Add($"error reading string {i}");
                continue;
            }
            char[] locale = new char[localeLength + 1];
            char[] text = new char[length + 1];
            int localeRead;
            int textRead;
            fixed (char* l = locale)
            {
                localeRead = ((delegate* unmanaged<IntPtr, uint, char*, uint, int>)v[6])(strings, i, l, localeLength + 1);
            }
            fixed (char* t = text)
            {
                textRead = ((delegate* unmanaged<IntPtr, uint, char*, uint, int>)v[8])(strings, i, t, length + 1);
            }
            if (localeRead != S_OK || textRead != S_OK)
            {
                result.Add($"error reading string {i}");
                continue;
            }
            result.Add($"{new string(locale, 0, (int)localeLength)}: {new string(text, 0, (int)length)}");
        }
        return result;
    }
}
