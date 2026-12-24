// PW2 (probe-passes.md, RW2; W-7 to W-10, W-12, W-14, W-15, W-28; E2, E11,
// E12, E117, E144, E44, E4): controls under the pointer, pressed and focused.
// One panel holds a Before button, CheckBoxes unchecked, checked and
// indeterminate, two RadioButtons of one group (checked, unchecked), a Slider,
// a TextBox, a ToggleSwitch and the Toolkit's Segmented with three items (the
// middle one selected); beside it a ScrollViewer of 200 x 200 over content of
// 200 x 2000 and, far from both, a Sink button that takes the focus away.
// A press that is not meant to click is released off the control (Pressed);
// a state a click changed anyway is recorded and set back. Tables
// [pw2.<set>.<case>]:
//   <control>_<state>   CheckBox and RadioButton, each of rest, hover,
//                       pressed, disabled: the indicator's (NormalRectangle,
//                       OuterEllipse) bounds, its centre pixel and the pixels
//                       of its centre column from 1 above its top to 4 below
//                       it; for a RadioButton the CheckGlyph's bounds, its
//                       centre pixel and the outer fill halfway between the
//                       outer ellipse's top and the glyph's (E117)
//   focus_<control>_<how>  focus by Tab from the control before and by a
//                       click, for CheckBox, RadioButton, Slider, TextBox: the
//                       bounding box of the pixels that differ between the
//                       focused capture and the capture after the Sink took
//                       the focus, against the control's, the box's and the
//                       label's bounds; for the TextBox the differing pixels
//                       outside its box (W-8, W-12)
//   slider_<state>      the row through the thumb's centre from 3 device px
//                       outside its left edge to its centre (W-10)
//   segmented           the selected item's bottom 6 device rows and the 4
//                       device columns either side of each boundary (W-14)
//   toggle_switch       the knob's parts at rest and held pressed (W-28)
//   scroll_hover, scroll_leave, scroll_wheel  the ScrollViewer scrolled to
//                       the middle: frames (Motion.cs's recorder) of its
//                       right 40 px while the pointer moves onto the bar, away
//                       after it, and after one wheel notch over the content;
//                       per frame the row at the viewer's middle (W-15, E44)
using CommunityToolkit.WinUI.Controls;
using Microsoft.UI;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Media;
using Windows.Graphics;

namespace WinUiHost;

public partial class App
{
    private sealed class ControlPanel
    {
        public Button Before { get; } = new() { Content = "Before", Name = "before" };
        public CheckBox Off { get; } = new() { Content = "Check", IsChecked = false, Name = "checkbox_unchecked" };
        public CheckBox On { get; } = new() { Content = "Check", IsChecked = true, Name = "checkbox_checked" };
        public CheckBox Mixed { get; } = new() { Content = "Check", IsThreeState = true, IsChecked = null, Name = "checkbox_indeterminate" };
        public RadioButton RadioOn { get; } = new() { Content = "Radio", GroupName = "pw2", IsChecked = true, Name = "radio_checked" };
        public RadioButton RadioOff { get; } = new() { Content = "Radio", GroupName = "pw2", IsChecked = false, Name = "radio_unchecked" };
        public Slider Slider { get; } = new() { Width = 200, Minimum = 0, Maximum = 100, Value = 50, Name = "slider" };
        public TextBox Text { get; } = new() { Width = 200, Text = "Text", Name = "textbox" };
        public ToggleSwitch Switch { get; } = new() { Name = "toggle_switch" };
        public Segmented Segmented { get; } = new() { Name = "segmented" };
        public ScrollViewer Viewer { get; } = new()
        {
            Width = 200,
            Height = 200,
            Content = new Border { Width = 200, Height = 2000, Background = new SolidColorBrush(Colors.Transparent) },
            Name = "scroll_viewer",
        };
        public Button Sink { get; } = new() { Content = "Sink", Name = "sink" };
        public Grid Host { get; } = new()
        {
            HorizontalAlignment = HorizontalAlignment.Stretch,
            VerticalAlignment = VerticalAlignment.Stretch,
            Margin = new Thickness(16),
        };

        public ControlPanel()
        {
            foreach (string item in new[] { "One", "Two", "Three" })
            {
                Segmented.Items.Add(new SegmentedItem { Content = item });
            }
            Segmented.SelectedIndex = 1;
            StackPanel column = new()
            {
                Spacing = 4,
                HorizontalAlignment = HorizontalAlignment.Left,
                VerticalAlignment = VerticalAlignment.Top,
            };
            foreach (UIElement child in new UIElement[] { Before, Off, On, Mixed, RadioOn, RadioOff, Slider, Text, Switch, Segmented })
            {
                column.Children.Add(child);
            }
            Viewer.HorizontalAlignment = HorizontalAlignment.Left;
            Viewer.VerticalAlignment = VerticalAlignment.Top;
            Viewer.Margin = new Thickness(320, 0, 0, 0);
            Sink.HorizontalAlignment = HorizontalAlignment.Right;
            Sink.VerticalAlignment = VerticalAlignment.Bottom;
            Host.Children.Add(column);
            Host.Children.Add(Viewer);
            Host.Children.Add(Sink);
        }
    }

    private async Task<ControlPanel> ShowControlPanel()
    {
        ControlPanel panel = new();
        root!.Children.Add(panel.Host);
        MovePointer(0, 0);
        await Task.Delay(SettleMilliseconds);
        return panel;
    }

    // A place in the window off every control of the panel: the client's
    // bottom left corner, 8 px in.
    private (int X, int Y) OffPlace()
    {
        (int x, int y) = ClientOrigin();
        return (x + Px(8), y + Px(root!.ActualHeight - 8));
    }

    private async Task IndicatorsPass()
    {
        ControlPanel panel = await ShowControlPanel();
        try
        {
            foreach ((string name, ToggleButton control, string indicator) in new (string, ToggleButton, string)[]
            {
                ("checkbox_unchecked", panel.Off, "NormalRectangle"),
                ("checkbox_checked", panel.On, "NormalRectangle"),
                ("checkbox_indeterminate", panel.Mixed, "NormalRectangle"),
                ("radio_checked", panel.RadioOn, "OuterEllipse"),
                ("radio_unchecked", panel.RadioOff, "OuterEllipse"),
            })
            {
                bool? state = control.IsChecked;
                foreach (string how in new[] { "rest", "hover", "pressed", "disabled" })
                {
                    Toml.Section section = Probe("pw2", $"{name}_{how}");
                    FrameworkElement? box = FindNamed(control, indicator);
                    (int X, int Y) target = Centre(box is null ? Device(control) : Device(box));
                    switch (how)
                    {
                        case "rest":
                            MovePointer(0, 0);
                            await Task.Delay(600);
                            ReadIndicator(section, name, how, control, box);
                            break;
                        case "hover":
                            PointAt(target);
                            await Task.Delay(600);
                            ReadIndicator(section, name, how, control, box);
                            break;
                        case "pressed":
                            PointAt(target);
                            await Task.Delay(400);
                            await Pressed(() =>
                            {
                                section.Bool("is_pressed", control.IsPressed);
                                ReadIndicator(section, name, how, control, box);
                                return Task.CompletedTask;
                            }, OffPlace());
                            break;
                        case "disabled":
                            MovePointer(0, 0);
                            control.IsEnabled = false;
                            await Task.Delay(600);
                            ReadIndicator(section, name, how, control, box);
                            control.IsEnabled = true;
                            break;
                    }
                    section.Str("is_checked_after", control.IsChecked?.ToString() ?? "null");
                    if (control.IsChecked != state)
                    {
                        control.IsChecked = state;
                    }
                    MovePointer(0, 0);
                    await Task.Delay(300);
                }
            }
        }
        finally
        {
            root!.Children.Remove(panel.Host);
            await Task.Delay(500);
        }
    }

    private void ReadIndicator(Toml.Section section, string name, string how, ToggleButton control, FrameworkElement? box)
    {
        section.Str("is_checked", control.IsChecked?.ToString() ?? "null");
        Element(section, "control", control, root);
        Element(section, "indicator.bounds", box, control);
        FrameworkElement? glyph = control is RadioButton ? FindNamed(control, "CheckGlyph") : null;
        if (control is RadioButton)
        {
            Element(section, "check_glyph.bounds", glyph, control);
        }
        using System.Drawing.Bitmap shot = Grab();
        if (box is not null)
        {
            RectInt32 r = Device(box);
            (int cx, int cy) = Centre(r);
            section.Str("indicator.centre", Pixel(shot, cx, cy));
            PixelColumn(section, "indicator.top_column", shot, cx, r.Y - 1, r.Y + 4);
            if (glyph is not null)
            {
                RectInt32 g = Device(glyph);
                (int gx, int gy) = Centre(g);
                section.Str("check_glyph.centre", Pixel(shot, gx, gy));
                int fillY = (r.Y + g.Y) / 2;
                section.Point("outer_fill_at", cx, fillY);
                section.Str("outer_fill", Pixel(shot, cx, fillY));
            }
        }
        SaveShot(section, "png", shot, "pw2", $"{name}_{how}", Device(control), Px(4));
    }

    private async Task FocusPass()
    {
        ControlPanel panel = await ShowControlPanel();
        try
        {
            foreach ((string name, Control target, Control previous, string box) in new (string, Control, Control, string)[]
            {
                ("checkbox", panel.Off, panel.Before, "NormalRectangle"),
                ("radio", panel.RadioOn, panel.Mixed, "OuterEllipse"),
                ("slider", panel.Slider, panel.RadioOff, "HorizontalThumb"),
                ("textbox", panel.Text, panel.Slider, "BorderElement"),
            })
            {
                foreach (string how in new[] { "tab", "click" })
                {
                    Toml.Section section = Probe("pw2", $"focus_{name}_{how}");
                    bool? state = (target as ToggleButton)?.IsChecked;
                    double value = panel.Slider.Value;
                    FrameworkElement? boxElement = FindNamed(target, box);
                    FrameworkElement? label = FindNamed(target, "ContentPresenter");
                    if (how == "tab")
                    {
                        MovePointer(0, 0);
                        previous.Focus(FocusState.Programmatic);
                        await Task.Delay(400);
                        section.Str("focused_before", FocusedName());
                        NativeMotion.TypeKey(NativeProbe.VK_TAB);
                    }
                    else
                    {
                        panel.Sink.Focus(FocusState.Programmatic);
                        await Task.Delay(400);
                        PointAt(Centre(boxElement is null ? Device(target) : Device(boxElement)));
                        await Task.Delay(400);
                        NativeMotion.MouseButton(true);
                        NativeMotion.MouseButton(false);
                    }
                    await Task.Delay(800);
                    section.Str("focused", FocusedName());
                    section.Str("focus_state", target.FocusState.ToString());
                    using System.Drawing.Bitmap focused = Grab();
                    panel.Sink.Focus(FocusState.Programmatic);
                    await Task.Delay(800);
                    section.Str("focused_after_sink", FocusedName());
                    section.Str("focus_state_after_sink", target.FocusState.ToString());
                    using System.Drawing.Bitmap unfocused = Grab();

                    Element(section, "control", target, root);
                    Element(section, "box", boxElement, root);
                    Element(section, "label", label, root);
                    RectInt32 control = Device(target);
                    RectInt32 area = Grow(control, Px(16));
                    section.Rect("compared_area", area);
                    DiffBox(section, "ring", focused, unfocused, area);
                    if (boxElement is not null && name == "textbox")
                    {
                        section.Int("outside_box_differs", DiffOutside(focused, unfocused, area, Device(boxElement)));
                    }
                    SaveShot(section, "focused_png", focused, "pw2", $"focus_{name}_{how}_focused", area, 0);
                    SaveShot(section, "unfocused_png", unfocused, "pw2", $"focus_{name}_{how}_unfocused", area, 0);
                    if (target is ToggleButton toggle && toggle.IsChecked != state)
                    {
                        section.Str("is_checked_after_click", toggle.IsChecked?.ToString() ?? "null");
                        toggle.IsChecked = state;
                    }
                    if (panel.Slider.Value != value)
                    {
                        section.Num("slider_value_after_click", panel.Slider.Value);
                        panel.Slider.Value = value;
                    }
                    MovePointer(0, 0);
                    await Task.Delay(300);
                }
            }
        }
        finally
        {
            root!.Children.Remove(panel.Host);
            await Task.Delay(500);
        }
    }

    // The Slider's thumb row, the Segmented's pill and joins, the
    // ToggleSwitch's knob held pressed.
    private async Task ControlPartsPass()
    {
        ControlPanel panel = await ShowControlPanel();
        try
        {
            FrameworkElement thumb = FindNamed(panel.Slider, "HorizontalThumb")
                ?? throw new InvalidOperationException("the Slider has no HorizontalThumb");
            double value = panel.Slider.Value;
            foreach (string how in new[] { "rest", "hover", "pressed" })
            {
                Toml.Section section = Probe("pw2", $"slider_{how}");
                RectInt32 t = Device(thumb);
                (int cx, int cy) = Centre(t);
                async Task Read()
                {
                    Element(section, "thumb.bounds", thumb, panel.Slider);
                    using System.Drawing.Bitmap shot = Grab();
                    PixelRow(section, "thumb.row", shot, cy, t.X - 3, cx);
                    SaveShot(section, "png", shot, "pw2", $"slider_{how}", t, Px(8));
                    await Task.CompletedTask;
                }
                if (how == "rest")
                {
                    MovePointer(0, 0);
                    await Task.Delay(600);
                    await Read();
                }
                else
                {
                    PointAt(cx, cy);
                    await Task.Delay(600);
                    if (how == "hover")
                    {
                        await Read();
                    }
                    else
                    {
                        NativeMotion.MouseButton(true);
                        await Task.Delay(400);
                        section.Bool("thumb_is_dragging", thumb is Thumb dragged && dragged.IsDragging);
                        await Read();
                        NativeMotion.MouseButton(false);
                        await Task.Delay(400);
                    }
                }
                section.Num("value_after", panel.Slider.Value);
                panel.Slider.Value = value;
                MovePointer(0, 0);
                await Task.Delay(300);
            }

            {
                Toml.Section section = Probe("pw2", "segmented");
                MovePointer(0, 0);
                await Task.Delay(600);
                List<SegmentedItem> items = panel.Segmented.Items.OfType<SegmentedItem>().ToList();
                Element(section, "control", panel.Segmented, root);
                for (int i = 0; i < items.Count; i++)
                {
                    Element(section, $"item.{i}", items[i], panel.Segmented);
                }
                Signed(section, "selected_index", panel.Segmented.SelectedIndex);
                Parts(section, "parts.selected", items[1], items[1]);
                using System.Drawing.Bitmap shot = Grab();
                RectInt32 selected = Device(items[1]);
                PixelGrid(section, "pill", shot, new RectInt32(selected.X, selected.Y + selected.Height - 6, selected.Width, 6));
                for (int i = 0; i + 1 < items.Count; i++)
                {
                    RectInt32 a = Device(items[i]);
                    RectInt32 b = Device(items[i + 1]);
                    int top = Math.Min(a.Y, b.Y);
                    int bottom = Math.Max(a.Y + a.Height, b.Y + b.Height);
                    Signed(section, $"join.{i}.boundary_x", b.X);
                    PixelGrid(section, $"join.{i}.pixels", shot, new RectInt32(b.X - 4, top, 8, bottom - top));
                }
                SaveShot(section, "png", shot, "pw2", "segmented", Device(panel.Segmented), Px(4));
            }

            {
                Toml.Section section = Probe("pw2", "toggle_switch");
                ToggleSwitch toggle = panel.Switch;
                bool on = toggle.IsOn;
                string[] names = { "SwitchKnob", "SwitchKnobOff", "SwitchKnobOn", "SwitchKnobBounds", "OuterBorder", "SwitchAreaGrid" };
                MovePointer(0, 0);
                await Task.Delay(600);
                foreach (string name in names)
                {
                    Element(section, $"rest.{name}", FindNamed(toggle, name), toggle);
                }
                Parts(section, "parts", toggle, toggle);
                RectInt32 area = Grow(Device(toggle), Px(4));
                using (System.Drawing.Bitmap shot = Grab())
                {
                    SaveShot(section, "rest_png", shot, "pw2", "toggle_switch_rest", area, 0);
                }
                FrameworkElement knob = FindNamed(toggle, "SwitchKnobOff") ?? FindNamed(toggle, "SwitchKnob") ?? toggle;
                PointAt(Centre(Device(knob)));
                await Task.Delay(600);
                NativeMotion.MouseButton(true);
                await Task.Delay(500);
                foreach (string name in names)
                {
                    Element(section, $"pressed.{name}", FindNamed(toggle, name), toggle);
                }
                using (System.Drawing.Bitmap shot = Grab())
                {
                    SaveShot(section, "pressed_png", shot, "pw2", "toggle_switch_pressed", area, 0);
                }
                NativeMotion.MouseButton(false);
                await Task.Delay(600);
                section.Bool("is_on_after_release", toggle.IsOn);
                toggle.IsOn = on;
                MovePointer(0, 0);
                await Task.Delay(300);
            }
        }
        finally
        {
            root!.Children.Remove(panel.Host);
            await Task.Delay(500);
        }
    }

    private async Task ScrollBarPass()
    {
        ControlPanel panel = await ShowControlPanel();
        try
        {
            ScrollViewer viewer = panel.Viewer;
            viewer.ChangeView(null, 900, null, true);
            MovePointer(0, 0);
            await Task.Delay(3000);
            RectInt32 v = Device(viewer);
            int width = Math.Min(v.Width, Px(40));
            RectInt32 region = new(v.X + v.Width - width, v.Y, width, v.Height);
            int row = v.Height / 2;
            (int X, int Y) onBar = (v.X + v.Width - Px(4), v.Y + row);
            (int X, int Y) below = (v.X + v.Width / 2, v.Y + v.Height + Px(20));
            (int X, int Y) content = (v.X + v.Width / 4, v.Y + row);

            Pass hover = new(Probe("pw2", "scroll_hover"));
            hover.Section.Num("vertical_offset", viewer.VerticalOffset);
            hover.Section.Point("pointer", onBar.X, onBar.Y);
            hover.Clock.Start();
            Task<List<Frame>> recording = Record(hover, region, 1100);
            await Task.Delay(100);
            hover.Act("pointer onto the bar");
            PointAt(onBar);
            BarFrames(hover, $"pw2-{probeSet}-scroll_hover", region, row, await recording);

            Pass leave = new(Probe("pw2", "scroll_leave"));
            leave.Section.Point("pointer", below.X, below.Y);
            leave.Clock.Start();
            recording = Record(leave, region, 3000);
            leave.Act("pointer moved below the viewer");
            PointAt(below);
            BarFrames(leave, $"pw2-{probeSet}-scroll_leave", region, row, await recording);

            PointAt(content);
            await Task.Delay(3000);
            Pass wheel = new(Probe("pw2", "scroll_wheel"));
            wheel.Section.Point("pointer", content.X, content.Y);
            wheel.Section.Num("vertical_offset_before", viewer.VerticalOffset);
            wheel.Clock.Start();
            recording = Record(wheel, region, 3100);
            await Task.Delay(100);
            wheel.Act("one wheel notch down");
            NativeProbe.Wheel(-120);
            List<Frame> frames = await recording;
            wheel.Section.Num("vertical_offset_after", viewer.VerticalOffset);
            BarFrames(wheel, $"pw2-{probeSet}-scroll_wheel", region, row, frames);
        }
        finally
        {
            MovePointer(0, 0);
            root!.Children.Remove(panel.Host);
            await Task.Delay(500);
        }
    }

    // Per frame the region's row `row` (left to right; the leftmost pixel is
    // the viewer's content) and the count of its pixels that differ from the
    // leftmost one; then Motion.cs's strip and CSV.
    private void BarFrames(Pass pass, string name, RectInt32 region, int row, List<Frame> frames)
    {
        List<string> rows = new();
        foreach (Frame frame in frames)
        {
            int y = Math.Min(frame.Image.Height - 1, Math.Max(0, row));
            int reference = frame.Image.GetPixel(0, y).ToArgb();
            int differs = 0;
            List<string> pixels = new();
            for (int x = 0; x < frame.Image.Width; x++)
            {
                System.Drawing.Color c = frame.Image.GetPixel(x, y);
                if (c.ToArgb() != reference)
                {
                    differs++;
                }
                pixels.Add($"\"{Hex(c)}\"");
            }
            rows.Add($"[{Number(frame.Milliseconds)}, {differs}, [{string.Join(", ", pixels)}]]");
        }
        Signed(pass.Section, "row", row);
        pass.Section.Str("frame_interval", "Motion.cs's recorder: GDI captures as fast as they return, 4 ms apart");
        pass.Section.Lines.Add($"bar_rows = [{string.Join(", ", rows)}]");
        SaveFrames(pass, name, region, frames);
    }
}
