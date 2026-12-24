// PW3 (probe-passes.md, RW1; W-11, W-16, W-18; E31, D17, D21): popup fills,
// shadows and the dialog. The window's content white and then black (the
// flyout_shadow pass's backdrop), over each in turn a ToolTip (opened by
// IsOpen), a ComboBox drop-down (IsDropDownOpen), a MenuFlyout, a Flyout and a
// ContentDialog, the pointer off the window. Tables [pw3.<set>.<case>]:
//   <backdrop>_<panel>     the panel's bounds and centre pixel; shadow.right,
//                          the device pixels from its right outer edge 0 to
//                          40 px outward at its vertical centre, and
//                          shadow.bottom, from its bottom outer edge 0 to 40
//                          px down at its horizontal centre; for the dialog
//                          the scrim pixel 20 px inside the client's top left
//                          corner
//   <backdrop>_combobox_field  the ComboBox's field at rest, held pressed,
//                          open after the click and open by IsDropDownOpen:
//                          captures, centre pixels and the pixels that differ
//                          from rest and from pressed (W-11)
//   <backdrop>_dialog_entrance, _dialog_exit  frames (Motion.cs's recorder)
//                          of one device row across the client at its
//                          vertical centre from ShowAsync to settled and from
//                          Hide to gone: per frame the centre pixel and the
//                          extent of the pixels that differ from the pixel 20
//                          px inside the client's left edge; every frame's row
//                          in pw3-<set>-<case>.csv
// PW4 (RW1; W-17; E46, E113, E133): tooltip timing. Buttons A and B, 100 px
// wide, 8 apart, each with a ToolTip; times from the SendInput move
// (Stopwatch) to the tooltips' Opened and Closed events, polled every 5 ms on
// the UI thread. [pw4.<set>.hover_found] with SPI_GETMOUSEHOVERTIME as found,
// [pw4.<set>.hover_200] with it set to 200 (restored): open_ms (onto A,
// still); glide (onto B at once: B opens with no Closed of A before it) and
// glide_detail; reshow.<gap>_ms (A open, off both, onto B after the gap);
// timeout_ms (onto A, still for 10 s) or "none"; closes_on_key (VK_A) and
// closes_on_space (VK_SPACE) with A open.
using System.Diagnostics;
using System.Globalization;
using System.Text;
using Microsoft.UI;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Media;
using Windows.Graphics;
using Color = Windows.UI.Color;

namespace WinUiHost;

public partial class App
{
    private async Task PopupsPass()
    {
        Brush? background = root!.Background;
        ComboBox combo = new()
        {
            HorizontalAlignment = HorizontalAlignment.Left,
            VerticalAlignment = VerticalAlignment.Top,
            Margin = new Thickness(40, 40, 0, 0),
            Width = 160,
        };
        foreach (string item in new[] { "One", "Two", "Three" })
        {
            combo.Items.Add(item);
        }
        combo.SelectedIndex = 0;
        root.Children.Add(combo);
        try
        {
            foreach ((string backdrop, Color colour) in new[] { ("white", Colors.White), ("black", Colors.Black) })
            {
                root.Background = new SolidColorBrush(colour);
                MovePointer(0, 0);
                await Task.Delay(SettleMilliseconds);
                await ToolTipPanel(backdrop);
                await ComboBoxPanel(backdrop, combo);
                await ComboBoxField(backdrop, combo);
                await FlyoutPanel(backdrop, "menu_flyout", () =>
                {
                    MenuFlyout menu = new();
                    foreach (string item in new[] { "Cut", "Copy", "Paste" })
                    {
                        menu.Items.Add(new MenuFlyoutItem { Text = item });
                    }
                    return menu;
                });
                await FlyoutPanel(backdrop, "flyout", () => new Flyout { Content = new TextBlock { Text = "Flyout" } });
                await DialogPanel(backdrop);
            }
        }
        finally
        {
            ClosePopups();
            root.Children.Remove(combo);
            root.Background = background;
            await Task.Delay(SettleMilliseconds);
        }
    }

    private async Task ToolTipPanel(string backdrop)
    {
        Toml.Section section = Probe("pw3", $"{backdrop}_tooltip");
        ToolTip tip = new() { Content = "Tooltip" };
        ToolTipService.SetToolTip(anchor, tip);
        try
        {
            tip.IsOpen = true;
            section.Bool("opened", await WaitFor(() => OpenPopups().Count > 0, EventTimeoutMilliseconds));
            await Task.Delay(SettleMilliseconds);
            ReadPanel(section, backdrop, "tooltip", tip, false);
            tip.IsOpen = false;
            await WaitFor(() => OpenPopups().Count == 0, EventTimeoutMilliseconds);
        }
        finally
        {
            tip.IsOpen = false;
            ToolTipService.SetToolTip(anchor, null);
            await Task.Delay(500);
        }
    }

    private async Task ComboBoxPanel(string backdrop, ComboBox combo)
    {
        Toml.Section section = Probe("pw3", $"{backdrop}_combobox");
        combo.IsDropDownOpen = true;
        section.Bool("opened", await WaitFor(() => OpenPopups().Count > 0, EventTimeoutMilliseconds));
        await Task.Delay(SettleMilliseconds);
        FrameworkElement? child = OpenPopups().Select(p => p.Child).OfType<FrameworkElement>().FirstOrDefault();
        FrameworkElement? panel = child is null ? null : FindNamed(child, "PopupBorder") ?? child;
        section.Str("panel.type", panel?.GetType().FullName ?? "none");
        section.Str("panel.name", panel?.Name ?? "");
        if (panel is not null)
        {
            ReadPanel(section, backdrop, "combobox", panel, false);
        }
        else
        {
            section.Str("error", "no open popup");
        }
        combo.IsDropDownOpen = false;
        await WaitFor(() => OpenPopups().Count == 0, EventTimeoutMilliseconds);
        await Task.Delay(500);
    }

    private async Task ComboBoxField(string backdrop, ComboBox combo)
    {
        Toml.Section section = Probe("pw3", $"{backdrop}_combobox_field");
        MovePointer(0, 0);
        await Task.Delay(600);
        RectInt32 field = Device(combo);
        Element(section, "field", combo, root);
        (int cx, int cy) = Centre(field);
        using System.Drawing.Bitmap rest = Grab();
        section.Str("rest.centre", Pixel(rest, cx, cy));
        SaveShot(section, "rest.png", rest, "pw3", $"{backdrop}_combobox_field_rest", field, Px(4));

        PointAt(cx, cy);
        await Task.Delay(600);
        NativeMotion.MouseButton(true);
        await Task.Delay(400);
        using System.Drawing.Bitmap pressed = Grab();
        section.Str("pressed.centre", Pixel(pressed, cx, cy));
        SaveShot(section, "pressed.png", pressed, "pw3", $"{backdrop}_combobox_field_pressed", field, Px(4));
        NativeMotion.MouseButton(false);
        section.Bool("click_opened", await WaitFor(() => combo.IsDropDownOpen, EventTimeoutMilliseconds));
        await Task.Delay(SettleMilliseconds);
        using (System.Drawing.Bitmap clicked = Grab())
        {
            section.Str("open_click.centre", Pixel(clicked, cx, cy));
            SaveShot(section, "open_click.png", clicked, "pw3", $"{backdrop}_combobox_field_open_click", field, Px(4));
            DiffBox(section, "open_click.differs_from_rest", clicked, rest, field);
            DiffBox(section, "open_click.differs_from_pressed", clicked, pressed, field);
        }
        combo.IsDropDownOpen = false;
        await WaitFor(() => OpenPopups().Count == 0, EventTimeoutMilliseconds);
        MovePointer(0, 0);
        await Task.Delay(600);

        combo.IsDropDownOpen = true;
        await WaitFor(() => OpenPopups().Count > 0, EventTimeoutMilliseconds);
        await Task.Delay(SettleMilliseconds);
        using (System.Drawing.Bitmap open = Grab())
        {
            section.Str("open.centre", Pixel(open, cx, cy));
            SaveShot(section, "open.png", open, "pw3", $"{backdrop}_combobox_field_open", field, Px(4));
            DiffBox(section, "open.differs_from_rest", open, rest, field);
            DiffBox(section, "open.differs_from_pressed", open, pressed, field);
        }
        combo.IsDropDownOpen = false;
        await WaitFor(() => OpenPopups().Count == 0, EventTimeoutMilliseconds);
        await Task.Delay(500);
    }

    private async Task FlyoutPanel(string backdrop, string name, Func<FlyoutBase> create)
    {
        Toml.Section section = Probe("pw3", $"{backdrop}_{name}");
        FlyoutBase flyout = create();
        section.Bool("opened_event", await OpenFlyout(flyout, anchor!));
        FrameworkElement? panel = OpenPopups().Select(p => p.Child).OfType<FrameworkElement>().FirstOrDefault();
        section.Str("panel.type", panel?.GetType().FullName ?? "none");
        if (panel is not null)
        {
            ReadPanel(section, backdrop, name, panel, false);
        }
        else
        {
            section.Str("error", "no open popup");
        }
        await CloseFlyout(flyout);
    }

    private async Task DialogPanel(string backdrop)
    {
        ContentDialog dialog = new()
        {
            XamlRoot = root!.XamlRoot,
            Title = "Dialog",
            Content = "Content",
            PrimaryButtonText = "Primary",
            CloseButtonText = "Close",
        };
        TaskCompletionSource closed = new();
        dialog.Closed += (_, _) => closed.TrySetResult();
        (int ox, int oy) = ClientOrigin();
        int clientWidth = Px(root.ActualWidth);
        int middle = oy + Px(root.ActualHeight / 2);
        RectInt32 strip = new(ox, middle, Math.Max(1, clientWidth), 1);
        int referenceX = Px(20);

        Pass entrance = new(Probe("pw3", $"{backdrop}_dialog_entrance"));
        entrance.Clock.Start();
        Task<List<Frame>> recording = Record(entrance, strip, 1600);
        await Task.Delay(100);
        entrance.Act("ShowAsync");
        _ = dialog.ShowAsync();
        DialogFrames(entrance, $"{backdrop}_dialog_entrance", strip, referenceX, await recording);
        await Task.Delay(SettleMilliseconds);

        Toml.Section section = Probe("pw3", $"{backdrop}_dialog");
        List<DependencyObject> trees = new() { dialog };
        foreach (Popup popup in OpenPopups())
        {
            if (popup.Child is not null)
            {
                trees.Add(popup.Child);
            }
        }
        FrameworkElement? panel = trees.Select(tree => FindNamed(tree, "BackgroundElement")).FirstOrDefault(found => found is not null);
        FrameworkElement? smoke = trees.Select(tree => FindNamed(tree, "SmokeLayerBackground")).FirstOrDefault(found => found is not null);
        Element(section, "smoke_layer", smoke, root);
        if (panel is not null)
        {
            ReadPanel(section, backdrop, "dialog", panel, true);
        }
        else
        {
            section.Str("error", "no BackgroundElement in the dialog's tree or its popups");
        }

        Pass exit = new(Probe("pw3", $"{backdrop}_dialog_exit"));
        exit.Clock.Start();
        recording = Record(exit, strip, 1600);
        await Task.Delay(100);
        exit.Act("Hide");
        dialog.Hide();
        DialogFrames(exit, $"{backdrop}_dialog_exit", strip, referenceX, await recording);
        exit.Section.Bool("closed_event", await WithTimeout(closed.Task, EventTimeoutMilliseconds));
        await Task.Delay(500);
    }

    private void ReadPanel(Toml.Section section, string backdrop, string name, FrameworkElement panel, bool scrim)
    {
        Element(section, "panel.bounds", panel, root);
        using System.Drawing.Bitmap shot = Grab();
        RectInt32 p = Device(panel);
        (int cx, int cy) = Centre(p);
        section.Str("panel.centre", Pixel(shot, cx, cy));
        PixelRow(section, "shadow.right", shot, cy, p.X + p.Width, p.X + p.Width + 40);
        PixelColumn(section, "shadow.bottom", shot, cx, p.Y + p.Height, p.Y + p.Height + 40);
        if (scrim)
        {
            (int ox, int oy) = ClientOrigin();
            (int x, int y) = (ox + Px(20), oy + Px(20));
            section.Point("scrim_at", x, y);
            section.Str("scrim", Pixel(shot, x, y));
        }
        SaveShot(section, "png", shot, "pw3", $"{backdrop}_{name}", p, 48);
    }

    private void DialogFrames(Pass pass, string name, RectInt32 strip, int referenceX, List<Frame> frames)
    {
        StringBuilder csv = new("ms,pixels\n");
        List<string> rows = new();
        foreach (Frame frame in frames)
        {
            System.Drawing.Bitmap image = frame.Image;
            int reference = image.GetPixel(Math.Min(image.Width - 1, referenceX), 0).ToArgb();
            int first = -1;
            int last = -1;
            List<string> pixels = new();
            for (int x = 0; x < image.Width; x++)
            {
                System.Drawing.Color c = image.GetPixel(x, 0);
                pixels.Add(Hex(c));
                if (c.ToArgb() != reference)
                {
                    if (first < 0)
                    {
                        first = x;
                    }
                    last = x;
                }
            }
            string centre = Hex(image.GetPixel(image.Width / 2, 0));
            int extent = first < 0 ? 0 : last - first + 1;
            rows.Add($"[{Number(frame.Milliseconds)}, {extent}, \"{centre}\"]");
            csv.Append(frame.Milliseconds.ToString("F1", CultureInfo.InvariantCulture)).Append(',').Append(string.Join(' ', pixels)).Append('\n');
            image.Dispose();
        }
        string file = $"pw3-{probeSet}-{name}.csv";
        File.WriteAllText(Path.Combine(outDir, file), csv.ToString());
        pass.Section.Rect("screen_rect", strip);
        Signed(pass.Section, "reference_x", referenceX);
        pass.Section.Str("frame_interval", "Motion.cs's recorder: GDI captures as fast as they return, 4 ms apart");
        pass.Section.Str("frame_columns", "ms, the extent of the pixels that differ from the one at reference_x, the centre pixel");
        pass.Section.Lines.Add($"frames = [{string.Join(", ", rows)}]");
        pass.Section.Str("csv", file);
        pass.Section.StrArray("actions", pass.Actions);
    }

    private async Task ToolTipTimingPass()
    {
        Button a = new() { Content = "A", Width = 100, Name = "tooltip_a" };
        Button b = new() { Content = "B", Width = 100, Name = "tooltip_b" };
        StackPanel buttons = new()
        {
            Orientation = Orientation.Horizontal,
            Spacing = 8,
            HorizontalAlignment = HorizontalAlignment.Left,
            VerticalAlignment = VerticalAlignment.Top,
            Margin = new Thickness(40, 360, 0, 0),
        };
        buttons.Children.Add(a);
        buttons.Children.Add(b);
        ToolTip tipA = new() { Content = "Tooltip A" };
        ToolTip tipB = new() { Content = "Tooltip B" };
        ToolTipService.SetToolTip(a, tipA);
        ToolTipService.SetToolTip(b, tipB);
        List<(string Name, double Ms)> events = new();
        Stopwatch clock = new();
        tipA.Opened += (_, _) => events.Add(("a_opened", clock.Elapsed.TotalMilliseconds));
        tipA.Closed += (_, _) => events.Add(("a_closed", clock.Elapsed.TotalMilliseconds));
        tipB.Opened += (_, _) => events.Add(("b_opened", clock.Elapsed.TotalMilliseconds));
        tipB.Closed += (_, _) => events.Add(("b_closed", clock.Elapsed.TotalMilliseconds));
        root!.Children.Add(buttons);
        MovePointer(0, 0);
        await Task.Delay(SettleMilliseconds);
        try
        {
            await ToolTipTimingCase("hover_found", null, a, b, tipA, tipB, events, clock);
            await ToolTipTimingCase("hover_200", 200, a, b, tipA, tipB, events, clock);
        }
        finally
        {
            tipA.IsOpen = false;
            tipB.IsOpen = false;
            MovePointer(0, 0);
            root.Children.Remove(buttons);
            await Task.Delay(SettleMilliseconds);
        }
    }

    private async Task ToolTipTimingCase(string name, uint? hoverTime, Button a, Button b, ToolTip tipA, ToolTip tipB,
        List<(string Name, double Ms)> events, Stopwatch clock)
    {
        Toml.Section section = Probe("pw4", name);
        bool read = NativeProbe.GetMouseHoverTime(out uint found);
        section.Bool("mouse_hover_time_read", read);
        section.Int("mouse_hover_time_before", found);
        section.Str("mouse_hover_time_registry_mouse_before", NativeProbe.UserValue(@"Control Panel\Mouse", "MouseHoverTime"));
        section.Str("mouse_hover_time_registry_desktop_before", NativeProbe.DesktopValue("MouseHoverTime"));
        if (hoverTime is uint set)
        {
            section.Int("mouse_hover_time_set", set);
            section.Bool("mouse_hover_time_set_ok", NativeProbe.SetMouseHoverTime(set));
            NativeProbe.GetMouseHoverTime(out uint now);
            section.Int("mouse_hover_time_read_back", now);
            section.Str("mouse_hover_time_registry_mouse_read_back", NativeProbe.UserValue(@"Control Panel\Mouse", "MouseHoverTime"));
        }
        section.Str("timing", "Stopwatch from the SendInput move; the events polled every 5 ms (Task.Delay) on the UI thread");
        RectInt32 ra = Device(a);
        RectInt32 rb = Device(b);
        (int X, int Y) onA = Centre(ra);
        (int X, int Y) onB = Centre(rb);
        (int X, int Y) off = (onA.X, ra.Y + ra.Height + Px(60));
        section.Point("pointer_a", onA.X, onA.Y);
        section.Point("pointer_b", onB.X, onB.Y);
        section.Point("pointer_off", off.X, off.Y);
        List<string> log = new();

        double? After(int mark, string ev, double from)
        {
            for (int i = mark; i < events.Count; i++)
            {
                if (events[i].Name == ev)
                {
                    return events[i].Ms - from;
                }
            }
            return null;
        }
        int IndexAfter(int mark, string ev)
        {
            for (int i = mark; i < events.Count; i++)
            {
                if (events[i].Name == ev)
                {
                    return i;
                }
            }
            return -1;
        }
        void Time(string key, double? ms)
        {
            if (ms is double value)
            {
                section.Num(key, value);
            }
            else
            {
                section.Str(key, "none");
            }
        }
        async Task Rest()
        {
            PointAt(off);
            await WaitFor(() => !tipA.IsOpen && !tipB.IsOpen, 5000);
            await Task.Delay(1500);
        }
        async Task<bool> OpenA()
        {
            await Rest();
            int mark = events.Count;
            clock.Restart();
            PointAt(onA);
            bool opened = await WaitFor(() => IndexAfter(mark, "a_opened") >= 0, 5000);
            await Task.Delay(300);
            return opened;
        }

        try
        {
            await Rest();
            int mark = events.Count;
            clock.Restart();
            PointAt(onA);
            await WaitFor(() => IndexAfter(mark, "a_opened") >= 0, 5000);
            Time("open_ms", After(mark, "a_opened", 0));
            await Task.Delay(500);

            mark = events.Count;
            clock.Restart();
            PointAt(onB);
            await WaitFor(() => IndexAfter(mark, "b_opened") >= 0, 5000);
            await Task.Delay(500);
            int bOpened = IndexAfter(mark, "b_opened");
            int aClosed = IndexAfter(mark, "a_closed");
            Time("glide_detail.b_open_ms", After(mark, "b_opened", 0));
            Time("glide_detail.a_closed_ms", After(mark, "a_closed", 0));
            section.Bool("glide_detail.a_closed_before_b_opened", aClosed >= 0 && bOpened >= 0 && aClosed < bOpened);
            section.Bool("glide", bOpened >= 0 && (aClosed < 0 || aClosed > bOpened));

            foreach (int gap in new[] { 100, 190, 250, 600 })
            {
                section.Bool($"reshow.{gap}_a_opened", await OpenA());
                mark = events.Count;
                clock.Restart();
                PointAt(off);
                await Task.Delay(gap);
                double moved = clock.Elapsed.TotalMilliseconds;
                PointAt(onB);
                await WaitFor(() => IndexAfter(mark, "b_opened") >= 0, 5000);
                section.Num($"reshow.{gap}_actual_gap_ms", moved);
                Time($"reshow.{gap}_ms", After(mark, "b_opened", moved));
                Time($"reshow.{gap}_a_closed_ms", After(mark, "a_closed", 0));
            }

            section.Bool("timeout_a_opened", await OpenA());
            mark = events.Count;
            clock.Restart();
            await WaitFor(() => IndexAfter(mark, "a_closed") >= 0, 10000);
            Time("timeout_ms", After(mark, "a_closed", 0));

            foreach ((string key, byte vk) in new[] { ("closes_on_key", NativeProbe.VK_A), ("closes_on_space", NativeProbe.VK_SPACE) })
            {
                section.Bool($"{key}_a_opened", await OpenA());
                mark = events.Count;
                clock.Restart();
                NativeMotion.TypeKey(vk);
                bool closedByKey = await WaitFor(() => IndexAfter(mark, "a_closed") >= 0, 1500);
                section.Bool(key, closedByKey);
                Time($"{key}_ms", After(mark, "a_closed", 0));
                section.Str($"{key}_focused", FocusedName());
            }
            await Rest();
            foreach ((string ev, double ms) in events)
            {
                log.Add($"{ev} {ms.ToString("F1", CultureInfo.InvariantCulture)}");
            }
            section.StrArray("events", log);
        }
        finally
        {
            if (hoverTime is not null && read)
            {
                section.Bool("mouse_hover_time_restored", NativeProbe.SetMouseHoverTime(found));
            }
            events.Clear();
        }
    }
}
