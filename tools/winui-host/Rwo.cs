// Plan rwo's host cases (run.ps1 -Plan rwo; the open items of the RW runs,
// report-probe-rw2), beside Rw.cs's:
//   dialog_modes     RW1c's cause: a ContentDialog shown four ways, each from
//                    before ShowAsync for 1.1 s: made in code and shown (the
//                    W-77 way: the whole control in a popup), the same dialog
//                    shown a second time, a dialog in the window's tree shown
//                    with the default placement, and the same one shown
//                    InPlace (the only placement whose template state
//                    DialogShowing carries the 1.05 to 1 scale). Per frame
//                    the extent of what differs from the frame's corner along
//                    the centre row and the centre column; per poll the open
//                    popups (child, ShouldConstrainToRootBounds,
//                    IsConstrainedToRootBounds, ChildTransitions), every
//                    visual state group's state and BackgroundElement's
//                    opacity, scale and render transform.
//   scroll_states    RW2a's cause: UISettings.AutoHideScrollBars, then the
//                    control panel's ScrollViewer and its vertical ScrollBar
//                    polled every 10 ms for 12 s after the pointer leaves the
//                    bar for outside the window, after a ChangeView with the
//                    pointer outside, and after a wheel notch with the
//                    pointer left on the content: every visual state group of
//                    both templates, the bar's IndicatorMode, and the
//                    opacity, visibility and width of its VerticalRoot,
//                    VerticalPanningRoot, VerticalThumb and
//                    VerticalPanningThumb; a line per change.
//   scroll_fresh     RW2a's hide again, from a new control panel whose
//                    indicators have not shown: the pointer moved from
//                    outside the window onto the content only, and a
//                    ChangeView with the pointer outside, each polled as in
//                    scroll_states (run 51985050407: after the pointer had
//                    been on the bar, the ScrollViewer stayed in
//                    MouseIndicator for 12 s)
//   title_bar_dark   RW5 dark: DWMWA_USE_IMMERSIVE_DARK_MODE set to 1 on the
//                    host's window, then Rw.cs's title bar reads (active,
//                    inactive, active again) as dark_<state>, then the
//                    attribute put back.
using System.Globalization;
using System.Text;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Media.Animation;
using Windows.Foundation;
using Windows.Graphics;
using Windows.UI.ViewManagement;

namespace WinUiHost;

public partial class App
{
    // ── RW1c's cause ────────────────────────────────────────────────────────

    private async Task DialogModesCase()
    {
        ContentDialog fromCode = NewDialog("code", true);
        await DialogShow("code_first", fromCode, null, false);
        await DialogShow("code_second", fromCode, null, false);
        ContentDialog inTree = NewDialog("tree", false);
        root!.Children.Add(inTree);
        try
        {
            await Task.Delay(SettleMilliseconds);
            await DialogShow("tree_default", inTree, null, true);
            await DialogShow("tree_in_place", inTree, ContentDialogPlacement.InPlace, true);
        }
        finally
        {
            root.Children.Remove(inTree);
            await Task.Delay(500);
        }
    }

    // RW3 (2): why a popup dialog's first show is drawn without its
    // transition (W-98). Each a first show unless named: a new code dialog
    // (first_plain), the same object again (first_again), another new code
    // dialog after that warm-up (first_other_after_warmup), a new code dialog
    // shown and hidden at once, unseen, before its measured show
    // (first_after_hidden_show), a new dialog in the tree with its template
    // applied and 30 XAML frames waited before the show
    // (first_template_ready), and a new dialog in the tree shown InPlace
    // (first_in_place). DialogShow records the XAML frames and Opened too.
    private async Task DialogFirstCase()
    {
        ContentDialog a = NewDialog("first_a", true);
        await DialogShow("first_plain", a, null, false);
        await DialogShow("first_again", a, null, false);
        await DialogShow("first_other_after_warmup", NewDialog("first_b", true), null, false);

        ContentDialog ready = NewDialog("first_c", false);
        root!.Children.Add(ready);
        try
        {
            await Task.Delay(SettleMilliseconds);
            Pass prep = new(Probe("rw", "dialog_first_template_prep"));
            prep.Section.Bool("apply_template", ready.ApplyTemplate());
            ready.UpdateLayout();
            int frames = 0;
            TaskCompletionSource thirty = new();
            EventHandler<object> count = (_, _) =>
            {
                frames++;
                if (frames >= 30)
                {
                    thirty.TrySetResult();
                }
            };
            CompositionTarget.Rendering += count;
            prep.Section.Bool("thirty_frames", await WithTimeout(thirty.Task, EventTimeoutMilliseconds));
            CompositionTarget.Rendering -= count;
            await DialogShow("first_template_ready", ready, null, true);
        }
        finally
        {
            root.Children.Remove(ready);
            await Task.Delay(500);
        }

        ContentDialog inPlace = NewDialog("first_d", false);
        root.Children.Add(inPlace);
        try
        {
            await Task.Delay(SettleMilliseconds);
            await DialogShow("first_in_place", inPlace, ContentDialogPlacement.InPlace, true);
        }
        finally
        {
            root.Children.Remove(inPlace);
            await Task.Delay(500);
        }

        // Last: a Hide right after ShowAsync may leave the dialog open.
        ContentDialog hidden = NewDialog("first_e", true);
        TaskCompletionSource hiddenClosed = new();
        hidden.Closed += (_, _) => hiddenClosed.TrySetResult();
        _ = hidden.ShowAsync();
        hidden.Hide();
        Pass warm = new(Probe("rw", "dialog_first_hidden_warmup"));
        warm.Section.Bool("closed_event", await WithTimeout(hiddenClosed.Task, EventTimeoutMilliseconds));
        await Task.Delay(800);
        await DialogShow("first_after_hidden_show", hidden, null, false);
    }

    private ContentDialog NewDialog(string name, bool setRoot)
    {
        ContentDialog dialog = new()
        {
            Title = "Dialog",
            Content = "Content",
            PrimaryButtonText = "Primary",
            CloseButtonText = "Close",
            Name = "dialog_" + name,
        };
        if (setRoot)
        {
            dialog.XamlRoot = root!.XamlRoot;
        }
        return dialog;
    }

    private async Task DialogShow(string label, ContentDialog dialog, ContentDialogPlacement? placement, bool inTree)
    {
        TaskCompletionSource closed = new();
        TypedEventHandler<ContentDialog, ContentDialogClosedEventArgs> onClosed = (_, _) => closed.TrySetResult();
        dialog.Closed += onClosed;
        MovePointer(0, 0);
        await Task.Delay(SettleMilliseconds);
        (int ox, int oy) = ClientOrigin();
        int clientWidth = Px(root!.ActualWidth);
        int clientHeight = Px(root.ActualHeight);
        int width = Math.Min(clientWidth, Px(640));
        int height = Math.Min(clientHeight, Px(440));
        RectInt32 area = new(ox + (clientWidth - width) / 2, oy + (clientHeight - height) / 2, width, height);

        Pass pass = new(Probe("rw", "dialog_" + label));
        pass.Section.Str("placement", placement?.ToString() ?? "default");
        pass.Section.Bool("in_tree", inTree);
        List<string> changes = new();
        List<string> events = new();
        HashSet<VisualStateGroup> watched = new();
        List<(string Owner, VisualStateGroup Group)> groups = new();
        // RW3: the XAML frames (CompositionTarget.Rendering) and the dialog's
        // Opened event, on the pass's clock.
        List<string> rendering = new();
        string opened = "none";
        EventHandler<object> onRendering = (_, _) =>
        {
            if (rendering.Count < 80)
            {
                rendering.Add(pass.Clock.Elapsed.TotalMilliseconds.ToString("F1", CultureInfo.InvariantCulture));
            }
        };
        TypedEventHandler<ContentDialog, ContentDialogOpenedEventArgs> onOpened = (_, _) =>
            opened = pass.Clock.Elapsed.TotalMilliseconds.ToString("F1", CultureInfo.InvariantCulture);
        dialog.Opened += onOpened;
        pass.Clock.Start();
        Task<List<Frame>> recording = Record(pass, area, 1200);
        await Task.Delay(150);
        CompositionTarget.Rendering += onRendering;
        pass.Act("ShowAsync");
        _ = placement is null ? dialog.ShowAsync() : dialog.ShowAsync(placement.Value);
        string? last = null;
        while (pass.Clock.Elapsed.TotalMilliseconds < 1100)
        {
            List<DependencyObject> trees = new() { dialog };
            StringBuilder now = new();
            foreach (Popup popup in OpenPopups())
            {
                if (popup.Child is not null)
                {
                    trees.Add(popup.Child);
                }
                now.Append("popup child ").Append(popup.Child?.GetType().Name ?? "none")
                    .Append(" constrain ").Append(Try(() => popup.ShouldConstrainToRootBounds.ToString()))
                    .Append(" constrained ").Append(Try(() => popup.IsConstrainedToRootBounds.ToString()))
                    .Append(" transitions ").Append(Try(() => TransitionsText(popup.ChildTransitions)))
                    .Append(" | ");
            }
            foreach (FrameworkElement element in trees.SelectMany(tree => Descendants(tree).OfType<FrameworkElement>().Prepend(tree as FrameworkElement)).OfType<FrameworkElement>())
            {
                foreach (VisualStateGroup group in VisualStateManager.GetVisualStateGroups(element))
                {
                    if (watched.Add(group))
                    {
                        string owner = string.IsNullOrEmpty(element.Name) ? element.GetType().Name : element.Name;
                        groups.Add((owner, group));
                        group.CurrentStateChanged += (_, e) => events.Add(
                            $"{pass.Clock.Elapsed.TotalMilliseconds.ToString("F1", CultureInfo.InvariantCulture)} ms {owner}.{group.Name}: {e.OldState?.Name ?? "none"} -> {e.NewState?.Name ?? "none"}");
                    }
                }
            }
            now.Append(string.Join("; ", groups.Select(g => $"{g.Owner}.{g.Group.Name}={g.Group.CurrentState?.Name ?? "none"}")));
            foreach (string name in new[] { "BackgroundElement", "LayoutRoot", "Container" })
            {
                FrameworkElement? element = trees.Select(tree => FindNamed(tree, name)).FirstOrDefault(found => found is not null);
                if (element is not null)
                {
                    now.Append($" | {name} opacity {Number(element.Opacity)} transform {TransformText(element)} scale {Number(element.Scale.X)},{Number(element.Scale.Y)} visibility {element.Visibility}");
                }
            }
            string text = now.ToString();
            if (text != last)
            {
                changes.Add($"{pass.Clock.Elapsed.TotalMilliseconds.ToString("F1", CultureInfo.InvariantCulture)} ms {text}");
                last = text;
            }
            await Task.Delay(1);
        }
        CompositionTarget.Rendering -= onRendering;
        dialog.Opened -= onOpened;
        List<Frame> frames = await recording;
        pass.Section.StrArray("rendering", rendering);
        pass.Section.Str("opened_at", opened);
        pass.Section.Str("poll", "the open popups, every visual state group's CurrentState and the named elements' opacity, render transform and Scale, polled on the UI thread (Task.Delay(1)); a line per change");
        pass.Section.StrArray("changes", changes);
        pass.Section.StrArray("state_events", events);
        DialogExtents(pass.Section, frames);
        SaveFrames(pass, $"rw-{probeSet}-dialog_{label}", area, frames);
        await Task.Delay(SettleMilliseconds);
        dialog.Hide();
        pass.Section.Bool("closed_event", await WithTimeout(closed.Task, EventTimeoutMilliseconds));
        dialog.Closed -= onClosed;
        await Task.Delay(800);
    }

    private static string TransitionsText(TransitionCollection? transitions) =>
        transitions is null ? "null" : transitions.Count == 0 ? "empty" : string.Join(",", transitions.Select(t => t.GetType().FullName ?? "unnamed"));

    // Per frame: the first and last x along the centre row whose pixel
    // differs from the row's first pixel, the first and last y along the
    // centre column whose pixel differs from the column's first pixel (-1
    // when none differs), and the centre pixel.
    private static void DialogExtents(Toml.Section section, List<Frame> frames)
    {
        List<string> rows = new();
        foreach (Frame frame in frames)
        {
            System.Drawing.Bitmap image = frame.Image;
            int cy = image.Height / 2;
            int cx = image.Width / 2;
            int rowReference = image.GetPixel(0, cy).ToArgb();
            int columnReference = image.GetPixel(cx, 0).ToArgb();
            int left = -1, right = -1, top = -1, bottom = -1;
            for (int x = 0; x < image.Width; x++)
            {
                if (image.GetPixel(x, cy).ToArgb() != rowReference)
                {
                    if (left < 0)
                    {
                        left = x;
                    }
                    right = x;
                }
            }
            for (int y = 0; y < image.Height; y++)
            {
                if (image.GetPixel(cx, y).ToArgb() != columnReference)
                {
                    if (top < 0)
                    {
                        top = y;
                    }
                    bottom = y;
                }
            }
            rows.Add($"[{Number(frame.Milliseconds)}, {left}, {right}, {top}, {bottom}, \"{Hex(image.GetPixel(0, cy))}\", \"{Hex(image.GetPixel(cx, cy))}\"]");
        }
        section.Str("extents_columns", "ms, first and last x differing from the row's first pixel along the centre row, first and last y differing from the column's first pixel along the centre column (-1: none), the row's first pixel, the centre pixel");
        section.Lines.Add($"extents = [{string.Join(", ", rows)}]");
    }

    // ── RW2a's cause ────────────────────────────────────────────────────────

    private async Task ScrollStatesCase()
    {
        Toml.Section setting = Probe("rw", "scroll_settings");
        setting.Str("ui_settings_auto_hide_scroll_bars", Try(() => typeof(UISettings).GetProperty("AutoHideScrollBars")?.GetValue(new UISettings())?.ToString() ?? "no such property"));
        setting.Str("ui_settings_animations_enabled", Try(() => new UISettings().AnimationsEnabled.ToString()));
        ControlPanel panel = await ShowControlPanel();
        try
        {
            ScrollViewer viewer = panel.Viewer;
            viewer.ChangeView(null, 900, null, true);
            MovePointer(0, 0);
            await Task.Delay(3000);
            RectInt32 v = Device(viewer);
            int row = v.Height / 2;
            (int X, int Y) onBar = (v.X + v.Width - Px(4), v.Y + row);
            (int X, int Y) content = (v.X + v.Width / 4, v.Y + row);
            // Off the window: the window's left edge is at x 100 of the screen.
            (int X, int Y) outside = (20, 400);
            setting.Str("focused_element", Try(() => FocusManager.GetFocusedElement(root!.XamlRoot)?.GetType().Name ?? "none"));
            setting.Str("viewer_focus_state", viewer.FocusState.ToString());
            setting.Str("vertical_scroll_bar_visibility", viewer.VerticalScrollBarVisibility.ToString());
            setting.Str("computed_vertical_scroll_bar_visibility", viewer.ComputedVerticalScrollBarVisibility.ToString());
            setting.Num("vertical_offset", viewer.VerticalOffset);
            setting.Num("scrollable_height", viewer.ScrollableHeight);

            PointAt(onBar);
            await Task.Delay(1500);
            await ScrollStates(viewer, "leave", "pointer moved from the bar out of the window", () => MovePointer(outside.X, outside.Y));
            await ScrollStates(viewer, "change_view", "ChangeView 100 up, the pointer outside the window", () => viewer.ChangeView(null, Math.Max(0, viewer.VerticalOffset - 100), null, true));
            PointAt(content);
            await Task.Delay(3000);
            await ScrollStates(viewer, "wheel", "one wheel notch down, the pointer left on the content", () => NativeProbe.Wheel(-120));
        }
        finally
        {
            MovePointer(0, 0);
            root!.Children.Remove(panel.Host);
            await Task.Delay(500);
        }
    }

    // RW2a's hide from a viewer that has not shown its indicators yet: a new
    // control panel, the pointer outside the window, 3 s, then the pointer
    // moved onto the content (never onto the bar), and on another new panel
    // a ChangeView with the pointer outside; each polled as scroll_states.
    private async Task ScrollFreshCase()
    {
        foreach (string variant in new[] { "content", "change_view" })
        {
            MovePointer(20, 400);
            ControlPanel panel = await ShowControlPanel();
            try
            {
                ScrollViewer viewer = panel.Viewer;
                viewer.ChangeView(null, 900, null, true);
                MovePointer(20, 400);
                await Task.Delay(3000);
                RectInt32 v = Device(viewer);
                (int X, int Y) content = (v.X + v.Width / 4, v.Y + v.Height / 2);
                Action act;
                string action;
                if (variant == "content")
                {
                    act = () => PointAt(content);
                    action = "pointer moved from outside the window onto the content, not the bar";
                }
                else
                {
                    act = () => viewer.ChangeView(null, Math.Max(0, viewer.VerticalOffset - 100), null, true);
                    action = "ChangeView 100 up, the pointer outside the window";
                }
                await ScrollStates(viewer, "fresh_" + variant, action, act);
            }
            finally
            {
                MovePointer(0, 0);
                root!.Children.Remove(panel.Host);
                await Task.Delay(500);
            }
        }
    }

    private async Task ScrollStates(ScrollViewer viewer, string name, string action, Action act)
    {
        Pass pass = new(Probe("rw", "scroll_states_" + name));
        ScrollBar? bar = FindNamed(viewer, "VerticalScrollBar") as ScrollBar;
        pass.Section.Bool("bar_found", bar is not null);
        List<(string Owner, VisualStateGroup Group)> groups = new();
        List<string> events = new();
        void Watch(DependencyObject? control, string owner)
        {
            if (control is null || VisualTreeHelper.GetChildrenCount(control) == 0 || VisualTreeHelper.GetChild(control, 0) is not FrameworkElement top)
            {
                return;
            }
            foreach (VisualStateGroup group in VisualStateManager.GetVisualStateGroups(top))
            {
                groups.Add((owner, group));
                group.CurrentStateChanged += (_, e) => events.Add(
                    $"{pass.Clock.Elapsed.TotalMilliseconds.ToString("F1", CultureInfo.InvariantCulture)} ms {owner}.{group.Name}: {e.OldState?.Name ?? "none"} -> {e.NewState?.Name ?? "none"}");
            }
        }
        Watch(viewer, "ScrollViewer");
        Watch(bar, "ScrollBar");
        List<string> changes = new();
        string? last = null;
        pass.Clock.Start();
        bool acted = false;
        while (pass.Clock.Elapsed.TotalMilliseconds < 12000)
        {
            if (!acted && pass.Clock.Elapsed.TotalMilliseconds >= 100)
            {
                pass.Act(action);
                act();
                acted = true;
            }
            StringBuilder now = new();
            now.Append(string.Join("; ", groups.Select(g => $"{g.Owner}.{g.Group.Name}={g.Group.CurrentState?.Name ?? "none"}")));
            if (bar is not null)
            {
                now.Append($" | IndicatorMode {bar.IndicatorMode}");
                foreach (string part in new[] { "VerticalRoot", "VerticalPanningRoot", "VerticalThumb", "VerticalPanningThumb" })
                {
                    FrameworkElement? element = FindNamed(bar, part);
                    now.Append(element is null
                        ? $" | {part} none"
                        : $" | {part} opacity {Number(element.Opacity)} visibility {element.Visibility} width {Number(element.ActualWidth)}");
                }
            }
            string text = now.ToString();
            if (text != last)
            {
                changes.Add($"{pass.Clock.Elapsed.TotalMilliseconds.ToString("F1", CultureInfo.InvariantCulture)} ms {text}");
                last = text;
            }
            await Task.Delay(10);
        }
        pass.Section.StrArray("actions", pass.Actions);
        pass.Section.Str("poll", "every visual state group of the ScrollViewer's and the ScrollBar's template root, the bar's IndicatorMode and its parts, polled on the UI thread every 10 ms for 12 s; a line per change");
        pass.Section.StrArray("changes", changes);
        pass.Section.StrArray("state_events", events);
    }

    // ── RW5 dark ────────────────────────────────────────────────────────────

    private async Task TitleBarDarkCase()
    {
        Toml.Section section = Probe("rw", "title_bar_dark");
        IntPtr hwnd = WinRT.Interop.WindowNative.GetWindowHandle(window);
        section.Str("registry_dwm_color_prevalence", NativeProbe.UserValue(@"Software\Microsoft\Windows\DWM", "ColorPrevalence"));
        section.Str("registry_personalize_apps_use_light_theme", NativeProbe.UserValue(@"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "AppsUseLightTheme"));
        section.Str("registry_personalize_system_uses_light_theme", NativeProbe.UserValue(@"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "SystemUsesLightTheme"));
        section.Str("ui_settings_accent", Try(() => ColorHex(new UISettings().GetColorValue(UIColorType.Accent))));
        int read = NativeRw.DwmGetWindowAttribute(hwnd, NativeRw.DWMWA_USE_IMMERSIVE_DARK_MODE, out uint before, sizeof(uint));
        section.Str("immersive_dark_mode_before", read == 0 ? $"0x{before:X8}" : $"error 0x{read:X8}");
        uint on = 1;
        int set = NativeRw.DwmSetWindowAttribute(hwnd, NativeRw.DWMWA_USE_IMMERSIVE_DARK_MODE, ref on, sizeof(uint));
        section.Str("immersive_dark_mode_set_1", set == 0 ? "ok" : $"error 0x{set:X8}");
        try
        {
            MovePointer(0, 0);
            window!.Activate();
            await Task.Delay(SettleMilliseconds);
            ReadTitleBar(section, "dark_active", hwnd);
            Window other = new() { Title = "native-theme other window", Content = new Grid() };
            other.AppWindow.MoveAndResize(new RectInt32(560, 480, 400, 240));
            try
            {
                other.Activate();
                await Task.Delay(SettleMilliseconds);
                ReadTitleBar(section, "dark_inactive", hwnd);
            }
            finally
            {
                other.Close();
                window.Activate();
                window.AppWindow.MoveInZOrderAtTop();
                await Task.Delay(SettleMilliseconds);
            }
            ReadTitleBar(section, "dark_active_again", hwnd);
        }
        finally
        {
            uint back = read == 0 ? before : 0;
            int restored = NativeRw.DwmSetWindowAttribute(hwnd, NativeRw.DWMWA_USE_IMMERSIVE_DARK_MODE, ref back, sizeof(uint));
            section.Str("immersive_dark_mode_restored", restored == 0 ? $"0x{back:X8}" : $"error 0x{restored:X8}");
        }
    }
}
