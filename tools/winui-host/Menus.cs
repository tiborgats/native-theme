// PW1 (probe-passes.md, RW1; W-1 to W-6; E124, E32, E41): menus. The window
// is resized to 640 x 480 (its outer size, as the host's 800 x 600) and holds
// a MenuBar of File, Edit and View and a button whose MenuFlyout holds, in
// order, a plain item, an item with an icon, an item with the Ctrl+S
// accelerator, a checked ToggleMenuFlyoutItem, a separator, a sub item with
// two items and a disabled item. Tables [pw1.<set>.<case>]:
//   window         the window's sizes and RasterizationScale
//   flyout         each item's bounds relative to the MenuFlyoutPresenter, the
//                  separator's margin, padding and height, the accelerator
//                  text's, the chevron's and the check glyph's bounds, and the
//                  separator's room: separator.column, the device pixels at the
//                  presenter's horizontal centre from the item above's bottom
//                  - 2 to the item below's top + 2, and separator.row, along
//                  the separator's centre between the presenter's inner edges
//   colors         the accelerator's and the chevron's Foreground at rest,
//                  hovered, pressed and disabled (the item disabled while the
//                  menu is open)
//   submenu_found  the pointer moved onto the sub item and back to the plain
//   submenu_100    item: the times to the sub menu's popup opening and
//                  closing (polled every 5 ms on the UI thread) and its origin
//                  minus the sub item's right top, with MenuShowDelay as found
//                  and at 100 (SPI_SETMENUSHOWDELAY, which writes the
//                  registry value; restored)
//   menubar        the bar's and its items' bounds; captures at rest, with
//                  File hovered and open
using System.Diagnostics;
using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Input;
using Windows.Foundation;
using Windows.Graphics;

namespace WinUiHost;

public partial class App
{
    private async Task MenusPass()
    {
        AppWindow appWindow = window!.AppWindow;
        RectInt32 before = new(appWindow.Position.X, appWindow.Position.Y, appWindow.Size.Width, appWindow.Size.Height);

        MenuBar bar = new() { HorizontalAlignment = HorizontalAlignment.Stretch, VerticalAlignment = VerticalAlignment.Top };
        foreach (string title in new[] { "File", "Edit", "View" })
        {
            MenuBarItem item = new() { Title = title };
            item.Items.Add(new MenuFlyoutItem { Text = "New" });
            item.Items.Add(new MenuFlyoutItem { Text = "Open" });
            bar.Items.Add(item);
        }
        Button button = new()
        {
            Content = "Menu",
            HorizontalAlignment = HorizontalAlignment.Left,
            VerticalAlignment = VerticalAlignment.Top,
            Margin = new Thickness(40, 80, 0, 0),
        };
        MenuFlyoutItem plain = new() { Text = "Plain" };
        MenuFlyoutItem icon = new() { Text = "Icon", Icon = new SymbolIcon(Symbol.Save) };
        MenuFlyoutItem accelerated = new() { Text = "Accelerator" };
        accelerated.KeyboardAccelerators.Add(new KeyboardAccelerator { Key = Windows.System.VirtualKey.S, Modifiers = Windows.System.VirtualKeyModifiers.Control });
        ToggleMenuFlyoutItem toggle = new() { Text = "Toggle", IsChecked = true };
        MenuFlyoutSeparator separator = new();
        MenuFlyoutSubItem sub = new() { Text = "Sub" };
        sub.Items.Add(new MenuFlyoutItem { Text = "Sub one" });
        sub.Items.Add(new MenuFlyoutItem { Text = "Sub two" });
        MenuFlyoutItem disabled = new() { Text = "Disabled", IsEnabled = false };
        MenuFlyout flyout = new();
        foreach (MenuFlyoutItemBase item in new MenuFlyoutItemBase[] { plain, icon, accelerated, toggle, separator, sub, disabled })
        {
            flyout.Items.Add(item);
        }
        Grid host = new();
        host.Children.Add(bar);
        host.Children.Add(button);
        root!.Children.Add(host);
        try
        {
            appWindow.MoveAndResize(new RectInt32(before.X, before.Y, 640, 480));
            await Task.Delay(SettleMilliseconds);
            Toml.Section sizes = Probe("pw1", "window");
            sizes.Size("app_window_size", appWindow.Size.Width, appWindow.Size.Height);
            sizes.Size("app_window_client_size", appWindow.ClientSize.Width, appWindow.ClientSize.Height);
            sizes.Num("rasterization_scale", root.XamlRoot.RasterizationScale);
            sizes.Size("content_actual_size", root.ActualWidth, root.ActualHeight);

            MovePointer(0, 0);
            Toml.Section section = Probe("pw1", "flyout");
            section.Bool("opened_event", await OpenFlyout(flyout, button));
            MenuFlyoutPresenter presenter = Ancestor<MenuFlyoutPresenter>(plain)
                ?? throw new InvalidOperationException("no MenuFlyoutPresenter above the menu's items");
            Element(section, "presenter.bounds", presenter, root);
            section.Str("presenter.border_thickness", presenter.BorderThickness.ToString());
            section.Str("presenter.padding", presenter.Padding.ToString());
            foreach ((string name, FrameworkElement item) in new (string, FrameworkElement)[]
            {
                ("plain", plain), ("icon", icon), ("accelerator", accelerated), ("toggle", toggle),
                ("separator", separator), ("sub", sub), ("disabled", disabled),
            })
            {
                Element(section, $"item.{name}", item, presenter);
            }
            section.Str("separator.margin", separator.Margin.ToString());
            section.Str("separator.padding", separator.Padding.ToString());
            section.Num("separator.actual_height", separator.ActualHeight);
            TextBlock? acceleratorText = FindNamed(accelerated, "KeyboardAcceleratorTextBlock") as TextBlock
                ?? Descendants(accelerated).OfType<TextBlock>().FirstOrDefault(t => !string.IsNullOrEmpty(t.Text) && t.Text != accelerated.Text);
            Element(section, "accelerator.bounds", acceleratorText, presenter);
            section.Str("accelerator.text", acceleratorText?.Text ?? "");
            section.Str("accelerator.name", acceleratorText?.Name ?? "");
            FrameworkElement? chevron = FindNamed(sub, "SubItemChevron") ?? Descendants(sub).OfType<FontIcon>().FirstOrDefault();
            Element(section, "chevron.bounds", chevron, presenter);
            section.Str("chevron.name", chevron?.Name ?? "");
            FrameworkElement? check = FindNamed(toggle, "CheckGlyph");
            Element(section, "check_glyph.bounds", check, presenter);
            Parts(section, "parts.sub", sub, presenter);

            using (System.Drawing.Bitmap shot = Grab())
            {
                RectInt32 panel = Device(presenter);
                RectInt32 above = Device(toggle);
                RectInt32 below = Device(sub);
                RectInt32 line = Device(separator);
                int x = panel.X + panel.Width / 2;
                Signed(section, "separator.column_x", x);
                PixelColumn(section, "separator.column", shot, x, above.Y + above.Height - 2, below.Y + 2);
                Thickness border = presenter.BorderThickness;
                int left = panel.X + Px(border.Left);
                int right = panel.X + panel.Width - 1 - Px(border.Right);
                int y = line.Y + line.Height / 2;
                Signed(section, "separator.row_y", y);
                PixelRow(section, "separator.row", shot, y, left, right);
                SaveShot(section, "png", shot, "pw1", "flyout", panel, 48);
            }

            Toml.Section colors = Probe("pw1", "colors");
            FrameworkElement? ChevronNow() => FindNamed(sub, "SubItemChevron") ?? Descendants(sub).OfType<FontIcon>().FirstOrDefault();
            void ReadColors(string state, bool accelerator, bool chevronToo)
            {
                if (accelerator)
                {
                    colors.Str($"accelerator.color.{state}", BrushText(acceleratorText?.Foreground));
                }
                if (chevronToo)
                {
                    colors.Str($"chevron.color.{state}", BrushText((ChevronNow() as IconElement)?.Foreground));
                }
            }
            ReadColors("rest", true, true);
            RectInt32 acceleratorRect = Device(accelerated);
            PointAt(Centre(acceleratorRect));
            await Task.Delay(600);
            ReadColors("hover", true, false);
            NativeMotion.MouseButton(true);
            await Task.Delay(400);
            ReadColors("pressed", true, false);
            NativeMotion.MouseButton(false);
            await Task.Delay(SettleMilliseconds);
            colors.Bool("open_after_accelerator_click", flyout.IsOpen);
            if (flyout.IsOpen)
            {
                await CloseFlyout(flyout);
            }
            MovePointer(0, 0);
            colors.Bool("reopened_event", await OpenFlyout(flyout, button));
            PointAt(Centre(Device(sub)));
            await Task.Delay(600);
            ReadColors("hover", false, true);
            NativeMotion.MouseButton(true);
            await Task.Delay(400);
            ReadColors("pressed", false, true);
            NativeMotion.MouseButton(false);
            await Task.Delay(600);
            MovePointer(0, 0);
            accelerated.IsEnabled = false;
            sub.IsEnabled = false;
            await Task.Delay(600);
            ReadColors("disabled", true, true);
            accelerated.IsEnabled = true;
            sub.IsEnabled = true;
            await CloseFlyout(flyout);
            ClosePopups();

            await SubmenuCase("submenu_found", null, flyout, button, plain, sub);
            await SubmenuCase("submenu_100", 100, flyout, button, plain, sub);
            await MenuBarCase(bar);
        }
        finally
        {
            ClosePopups();
            root.Children.Remove(host);
            appWindow.MoveAndResize(before);
            MovePointer(0, 0);
            await Task.Delay(SettleMilliseconds);
        }
    }

    private async Task SubmenuCase(string name, uint? delay, MenuFlyout flyout, Button button, MenuFlyoutItem plain, MenuFlyoutSubItem sub, string pass = "pw1")
    {
        Toml.Section section = Probe(pass, name);
        bool read = NativeProbe.GetMenuShowDelay(out uint found);
        section.Bool("menu_show_delay_read", read);
        section.Int("menu_show_delay_before", found);
        section.Str("menu_show_delay_registry_before", NativeProbe.DesktopValue("MenuShowDelay"));
        if (delay is uint set)
        {
            section.Int("menu_show_delay_set", set);
            section.Bool("menu_show_delay_set_ok", NativeProbe.SetMenuShowDelay(set));
            NativeProbe.GetMenuShowDelay(out uint now);
            section.Int("menu_show_delay_read_back", now);
            section.Str("menu_show_delay_registry_read_back", NativeProbe.DesktopValue("MenuShowDelay"));
        }
        try
        {
            MovePointer(0, 0);
            section.Bool("opened_event", await OpenFlyout(flyout, button));
            MenuFlyoutPresenter? main = Ancestor<MenuFlyoutPresenter>(plain);
            MenuFlyoutPresenter? SubPresenter() => OpenPopups().Select(p => p.Child).OfType<MenuFlyoutPresenter>()
                .FirstOrDefault(p => !ReferenceEquals(p, main));
            RectInt32 plainRect = Device(plain);
            RectInt32 subRect = Device(sub);
            PointAt(Centre(plainRect));
            await Task.Delay(800);
            section.Bool("sub_open_before", SubPresenter() is not null);
            section.Str("timing", "Stopwatch from the SendInput move; the popup polled every 5 ms (Task.Delay) on the UI thread");

            Stopwatch clock = Stopwatch.StartNew();
            PointAt(Centre(subRect));
            bool opened = await WaitFor(() => SubPresenter() is not null, 5000);
            double openMs = clock.Elapsed.TotalMilliseconds;
            if (opened)
            {
                section.Num("submenu.open_ms", openMs);
            }
            else
            {
                section.Str("submenu.open_ms", "none within 5000 ms");
            }
            await Task.Delay(800);
            MenuFlyoutPresenter? subPresenter = SubPresenter();
            if (subPresenter is not null)
            {
                Rect item = sub.TransformToVisual(root).TransformBounds(new Rect(0, 0, sub.ActualWidth, sub.ActualHeight));
                Rect panel = subPresenter.TransformToVisual(root).TransformBounds(new Rect(0, 0, subPresenter.ActualWidth, subPresenter.ActualHeight));
                section.Lines.Add($"submenu.offset = [{Number(panel.X - (item.X + item.Width))}, {Number(panel.Y - item.Y)}]");
                Element(section, "submenu.item", sub, root);
                Element(section, "submenu.presenter", subPresenter, root);
                RectInt32 subDevice = Device(subPresenter);
                RectInt32 itemDevice = Device(sub);
                section.Lines.Add($"submenu.offset_device = [{subDevice.X - (itemDevice.X + itemDevice.Width)}, {subDevice.Y - itemDevice.Y}]");
            }

            clock.Restart();
            PointAt(Centre(plainRect));
            bool closed = await WaitFor(() => SubPresenter() is null, 5000);
            double closeMs = clock.Elapsed.TotalMilliseconds;
            if (closed)
            {
                section.Num("submenu.close_ms", closeMs);
            }
            else
            {
                section.Str("submenu.close_ms", "none within 5000 ms");
            }
            MovePointer(0, 0);
            await CloseFlyout(flyout);
            ClosePopups();
        }
        finally
        {
            if (delay is not null && read)
            {
                section.Bool("menu_show_delay_restored", NativeProbe.SetMenuShowDelay(found));
            }
        }
    }

    private async Task MenuBarCase(MenuBar bar)
    {
        Toml.Section section = Probe("pw1", "menubar");
        MovePointer(0, 0);
        await Task.Delay(600);
        Element(section, "menubar.bar", bar, root);
        for (int i = 0; i < bar.Items.Count; i++)
        {
            Element(section, $"menubar.item.{i}", bar.Items[i], root);
        }
        RectInt32 area = Grow(Device(bar), Px(8));
        using (System.Drawing.Bitmap shot = Grab())
        {
            SaveShot(section, "rest_png", shot, "pw1", "menubar_rest", area, 0);
        }
        PointAt(Centre(Device(bar.Items[0])));
        await Task.Delay(600);
        using (System.Drawing.Bitmap shot = Grab())
        {
            SaveShot(section, "hover_png", shot, "pw1", "menubar_hover", area, 0);
        }
        NativeMotion.MouseButton(true);
        NativeMotion.MouseButton(false);
        await Task.Delay(SettleMilliseconds);
        IReadOnlyList<Popup> popups = OpenPopups();
        section.Int("open_popups", (uint)popups.Count);
        if (popups.Count > 0 && popups[0].Child is FrameworkElement child)
        {
            Element(section, "menubar.open_presenter", child, root);
        }
        using (System.Drawing.Bitmap shot = Grab())
        {
            SaveShot(section, "open_png", shot, "pw1", "menubar_open", WindowDevice(), 0);
        }
        NativeMotion.TypeKey(NativeProbe.VK_ESCAPE);
        await Task.Delay(600);
        ClosePopups();
        MovePointer(0, 0);
        await Task.Delay(600);
    }
}
