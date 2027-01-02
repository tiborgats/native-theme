// The runs RW1b to RW7 of the 0.8.4 Windows specification (§7), after the
// probe passes PW1 to PW6, or alone with --rw-only (and only the cases named
// by --rw-case, one or more). Tables [rw.<set>.<case>], PNGs
// rw-<set>-<case>.png, frame strips motion-rw-<set>-<case>.png/.csv:
//   effects            RW1d: UISettings.AdvancedEffectsEnabled read first
//                      thing in App's constructor and again now, the backdrop
//                      controllers' IsSupported, the power manager's energy
//                      saver, SM_REMOTESESSION, DwmIsCompositionEnabled and
//                      Personalize's EnableTransparency
//   menu_item_<item>   RW1b: a MenuFlyout's plain, Ctrl+S and sub item at
//                      rest, hovered and held pressed (released off the
//                      menu): each item's visual states, the fill 3 device px
//                      inside its layout box at its vertical centre, every
//                      text's and the chevron's Foreground, a capture
//   menubar_keys       RW1b: a MenuBar's File (AccessKey F) at rest, after
//                      Alt, opened by Alt then F with the pointer away, after
//                      Escape, focused by code, opened by Down, hovered, held
//                      pressed, opened by a click with the pointer over it and
//                      then with the pointer moved away: its visual states,
//                      the fill 3 device px inside its left edge at its
//                      vertical centre, its texts' Foreground, a capture
//   dialog_entrance    RW1c: a ContentDialog shown by ShowAsync: frames of
//                      the client's middle 480 x 320 from 150 ms before
//                      ShowAsync to 1.5 s, per frame the pixels that differ
//                      from the first frame (count and box) and the centre
//                      pixel; the dialog's visual state changes (the groups'
//                      CurrentStateChanged events and a poll of every group's
//                      CurrentState) and BackgroundElement's opacity, render
//                      transform and Scale, each change with its time
//   scroll_leave_10s, scroll_wheel_out_10s, scroll_wheel_stay_10s  RW2a:
//                      PW2's ScrollViewer: the pointer from the expanded bar
//                      out of the window; one wheel notch over the content and
//                      the pointer out of the window 300 ms later; one notch
//                      with the pointer left on the content: frames of the
//                      viewer's right 40 px for 10.5 s, a frame at most
//                      every 25 ms (Controls.cs's BarFrames)
//   key_tip            RW4b: a Button with AccessKey "S", Alt pressed and
//                      released: captures of the window at 300 ms, 1 s and 2
//                      s after the release, the pixels that differ from the
//                      capture before (count and box), the open popups and
//                      the process's windows
//   hover_read         RW4c: UISettings.MouseHoverTime (one instance kept
//                      and a new one) and SPI_GETMOUSEHOVERTIME as found,
//                      after SPI_SETMOUSEHOVERTIME 200 and after the restore
//   rw4c_submenu       RW4c: Menus.cs's submenu timing with MenuShowDelay as
//                      the host found it (run.ps1's set MSD-100 sets 100
//                      before the host starts), as [rw.<set>.rw4c_submenu]
//   title_bar          RW5: the window's title bar active and inactive
//                      (another window of the host activated): DWM's
//                      colorization, the window's DWM attributes, the DWM and
//                      Personalize registry values, the foreground window, a
//                      row of pixels through the title bar's middle, captures
//   menu_item_boxes    RW7: each item of PW1's flyout: its visual tree with
//                      every element's bounds, margin, padding, minimum
//                      height and brushes (W-45's 29 against 28)
//   tab_lines          RW7: PW6's TabView: its whole visual tree as above (the
//                      separators and the rule as elements), and pixel columns
//                      beside the selected tab and rows at the strip's bottom
//   disabled_switch_off, disabled_switch_on, disabled_list_<state>  RW7: a
//                      disabled ToggleSwitch off and on; a ListView's selected
//                      item enabled, the item disabled, the list disabled:
//                      the tree, the knob's or the indicator's pixels, captures
//   combo_hover        RW7: an empty ComboBox's field at rest, hovered and
//                      held pressed: the centre pixel, states, captures
//   slider_ring        RW7: a Slider alone, 48 px from its neighbours,
//                      focused by Tab: the box of the pixels that differ from
//                      the unfocused capture
//   locales            RW4: every locale EnumSystemLocalesEx gives: its
//                      LOCALE_SSCRIPTS and Windows.Globalization.Language's
//                      Script, and the locales where "Latin alone" differs
//                      between the two
//   language           RW4a: the language the host runs under (--language
//                      sets PrimaryLanguageOverride in App's constructor):
//                      ApplicationLanguages, LanguageFontGroup's UI text
//                      font, and TextBlocks of a Latin and a native sample in
//                      the default font and in named families: sizes and a
//                      hash of their rendered pixels, the families whose
//                      pixels equal the default's; DWrite's fallback runs
//   title_bar_dark, dialog_modes, scroll_states  plan rwo (Rwo.cs)
// The cases of the plans rw7 (Rw7.cs) and rw8 (Rw8.cs) run only when named.
using System.Diagnostics;
using System.Globalization;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Runtime.InteropServices.WindowsRuntime;
using System.Text;
using Microsoft.UI;
using Microsoft.UI.Composition.SystemBackdrops;
using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Media.Imaging;
using Windows.Foundation;
using Windows.Graphics;
using Windows.Storage.Streams;
using Windows.UI.ViewManagement;

namespace WinUiHost;

public partial class App
{
    private bool rwOnly;
    private readonly HashSet<string> rwCases = new();
    private string? languageOverride;
    private readonly List<string> languageOverrideNotes = new();
    private bool? effectsAtConstructor;
    private string effectsAtConstructorError = "";

    // First thing in App's constructor: the effects read before anything of
    // WinUI ran (RW1d), the RW arguments, and PrimaryLanguageOverride for
    // --language (RW4a), set through the Windows App SDK's
    // Microsoft.Windows.Globalization.ApplicationLanguages where an assembly
    // beside the host has it, and through Windows.Globalization's.
    private void EarlyRw(string[] argv)
    {
        try
        {
            effectsAtConstructor = new UISettings().AdvancedEffectsEnabled;
        }
        catch (Exception e)
        {
            effectsAtConstructorError = e.Message;
        }
        for (int i = 1; i + 1 < argv.Length; i++)
        {
            if (argv[i] == "--language")
            {
                languageOverride = argv[i + 1];
            }
            else if (argv[i] == "--rw-case")
            {
                rwCases.Add(argv[i + 1]);
            }
        }
        rwOnly = argv.Contains("--rw-only") || rwCases.Count > 0;
        if (languageOverride is null)
        {
            return;
        }
        Type? sdkType = WindowsAppSdkApplicationLanguages();
        if (sdkType is null)
        {
            languageOverrideNotes.Add("Microsoft.Windows.Globalization.ApplicationLanguages: not found in the assemblies beside the host");
        }
        else
        {
            try
            {
                PropertyInfo? property = sdkType.GetProperty("PrimaryLanguageOverride", BindingFlags.Public | BindingFlags.Static);
                if (property is null)
                {
                    languageOverrideNotes.Add($"{sdkType.FullName} ({sdkType.Assembly.GetName().Name}): no static PrimaryLanguageOverride");
                }
                else
                {
                    property.SetValue(null, languageOverride);
                    languageOverrideNotes.Add($"{sdkType.FullName} ({sdkType.Assembly.GetName().Name}): set; read back '{property.GetValue(null)}'");
                }
            }
            catch (Exception e)
            {
                languageOverrideNotes.Add($"{sdkType.FullName}: {(e.InnerException ?? e).Message}");
            }
        }
        try
        {
            Windows.Globalization.ApplicationLanguages.PrimaryLanguageOverride = languageOverride;
            languageOverrideNotes.Add($"Windows.Globalization.ApplicationLanguages: set; read back '{Windows.Globalization.ApplicationLanguages.PrimaryLanguageOverride}'");
        }
        catch (Exception e)
        {
            languageOverrideNotes.Add("Windows.Globalization.ApplicationLanguages: " + e.Message);
        }
    }

    private static Type? WindowsAppSdkApplicationLanguages()
    {
        const string name = "Microsoft.Windows.Globalization.ApplicationLanguages";
        foreach (Assembly loaded in AppDomain.CurrentDomain.GetAssemblies())
        {
            Type? found = loaded.GetType(name, false);
            if (found is not null)
            {
                return found;
            }
        }
        foreach (string file in Directory.GetFiles(AppContext.BaseDirectory, "Microsoft.*.dll"))
        {
            try
            {
                Type? found = Assembly.LoadFrom(file).GetType(name, false);
                if (found is not null)
                {
                    return found;
                }
            }
            catch (Exception)
            {
                // A native DLL, or one .NET cannot load: not the projection.
            }
        }
        return null;
    }

    // A case runs when no --rw-case names any, or when one names it.
    private async Task RwCase(string name, Func<Task> pass)
    {
        if (rwCases.Count == 0 || rwCases.Contains(name))
        {
            await ProbeGuarded("rw_" + name, pass);
        }
    }

    private async Task RwPasses()
    {
        await RwCase("effects", EffectsCase);
        await RwCase("menu_states", MenuStatesCase);
        await RwCase("dialog_entrance", DialogEntranceCase);
        await RwCase("scroll_hide", ScrollHideCase);
        await RwCase("key_tip", KeyTipCase);
        await RwCase("hover_read", HoverReadCase);
        await RwCase("submenu", SubmenuFoundCase);
        await RwCase("title_bar", TitleBarCase);
        await RwCase("title_bar_dark", TitleBarDarkCase);
        await RwCase("dialog_modes", DialogModesCase);
        await RwCase("scroll_states", ScrollStatesCase);
        await RwCase("scroll_fresh", ScrollFreshCase);
        await RwCase("dialog_first", DialogFirstCase);
        await RwCase("menu_item_boxes", MenuItemBoxesCase);
        await RwCase("tab_lines", TabLinesCase);
        await RwCase("disabled_parts", DisabledPartsCase);
        await RwCase("combo_hover", ComboHoverCase);
        await RwCase("slider_ring", SliderRingCase);
        await RwCase("locales", LocalesCase);
        await RwCase("language", LanguageCase);
        await Rw7Passes();
        await Rw8Passes();
        if (rwOnly && settingsSection is not null && !RecordOnTop(settingsSection, "after_rw"))
        {
            errors.Add("settings: another window is above the host's at its client centre after the RW passes");
        }
    }

    // ── RW1d ────────────────────────────────────────────────────────────────

    private Task EffectsCase()
    {
        Toml.Section section = Probe("rw", "effects");
        if (effectsAtConstructor is bool atStart)
        {
            section.Bool("advanced_effects_enabled_at_constructor", atStart);
        }
        else
        {
            section.Str("advanced_effects_enabled_at_constructor_error", effectsAtConstructorError);
        }
        section.Str("advanced_effects_enabled_now", Try(() => new UISettings().AdvancedEffectsEnabled.ToString()));
        section.Str("desktop_acrylic_controller_is_supported", Try(() => DesktopAcrylicController.IsSupported().ToString()));
        section.Str("mica_controller_is_supported", Try(() => MicaController.IsSupported().ToString()));
        section.Str("energy_saver_status", Try(() => Windows.System.Power.PowerManager.EnergySaverStatus.ToString()));
        section.Str("power_supply_status", Try(() => Windows.System.Power.PowerManager.PowerSupplyStatus.ToString()));
        section.Str("battery_status", Try(() => Windows.System.Power.PowerManager.BatteryStatus.ToString()));
        section.Int("sm_remotesession", (uint)NativeRw.GetSystemMetrics(NativeRw.SM_REMOTESESSION));
        int hr = NativeRw.DwmIsCompositionEnabled(out bool composition);
        section.Str("dwm_composition_enabled", hr == 0 ? composition.ToString() : $"error 0x{hr:X8}");
        section.Str("registry_enable_transparency", NativeProbe.UserValue(@"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "EnableTransparency"));
        section.Int("session_id", (uint)Process.GetCurrentProcess().SessionId);
        return Task.CompletedTask;
    }

    // ── RW1b ────────────────────────────────────────────────────────────────

    // The visual state groups of a control's template root, "group=state".
    private static string States(FrameworkElement? element)
    {
        if (element is null)
        {
            return "none";
        }
        FrameworkElement? templateRoot = element is Control && VisualTreeHelper.GetChildrenCount(element) > 0
            ? VisualTreeHelper.GetChild(element, 0) as FrameworkElement
            : element;
        if (templateRoot is null)
        {
            return "no template root";
        }
        IList<VisualStateGroup> groups = VisualStateManager.GetVisualStateGroups(templateRoot);
        return string.Join("; ", groups.Select(g => $"{g.Name}={g.CurrentState?.Name ?? "none"}"));
    }

    // `key.<n>` = each TextBlock's text and Foreground inside `element`.
    private static void Texts(Toml.Section section, string key, DependencyObject element)
    {
        List<string> texts = new();
        foreach (TextBlock text in Descendants(element).OfType<TextBlock>())
        {
            texts.Add($"'{text.Text}' {(string.IsNullOrEmpty(text.Name) ? "" : text.Name + " ")}{BrushText(text.Foreground)}");
        }
        section.StrArray(key, texts);
    }

    private async Task MenuStatesCase()
    {
        MenuBar bar = new() { HorizontalAlignment = HorizontalAlignment.Stretch, VerticalAlignment = VerticalAlignment.Top };
        string[] titles = { "File", "Edit", "View" };
        for (int i = 0; i < titles.Length; i++)
        {
            MenuBarItem item = new() { Title = titles[i] };
            if (i == 0)
            {
                item.AccessKey = "F";
            }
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
        MenuFlyoutItem accelerated = new() { Text = "Accelerator" };
        accelerated.KeyboardAccelerators.Add(new KeyboardAccelerator { Key = Windows.System.VirtualKey.S, Modifiers = Windows.System.VirtualKeyModifiers.Control });
        MenuFlyoutSubItem sub = new() { Text = "Sub" };
        sub.Items.Add(new MenuFlyoutItem { Text = "Sub one" });
        sub.Items.Add(new MenuFlyoutItem { Text = "Sub two" });
        MenuFlyout flyout = new();
        flyout.Items.Add(plain);
        flyout.Items.Add(accelerated);
        flyout.Items.Add(sub);
        Grid host = new();
        host.Children.Add(bar);
        host.Children.Add(button);
        root!.Children.Add(host);
        try
        {
            MovePointer(0, 0);
            await Task.Delay(SettleMilliseconds);
            foreach ((string name, MenuFlyoutItemBase item) in new (string, MenuFlyoutItemBase)[] { ("plain", plain), ("accelerator", accelerated), ("sub", sub) })
            {
                await MenuItemStates(name, item, flyout, button, plain);
            }
            await MenuBarKeys(bar);
        }
        finally
        {
            ClosePopups();
            root.Children.Remove(host);
            MovePointer(0, 0);
            await Task.Delay(SettleMilliseconds);
        }
    }

    private async Task MenuItemStates(string name, MenuFlyoutItemBase item, MenuFlyout flyout, Button button, MenuFlyoutItem first)
    {
        Toml.Section section = Probe("rw", $"menu_item_{name}");
        MovePointer(0, 0);
        section.Bool("opened_event", await OpenFlyout(flyout, button));
        MenuFlyoutPresenter? presenter = Ancestor<MenuFlyoutPresenter>(first);
        FrameworkElement? layout = FindNamed(item, "LayoutRoot");
        RectInt32 itemRect = Device(item);
        RectInt32 box = layout is null ? itemRect : Device(layout);
        (int X, int Y) fillAt = (box.X + Px(3), box.Y + box.Height / 2);
        section.Point("fill_at", fillAt.X, fillAt.Y);
        Element(section, "item", item, root);
        Element(section, "layout_root", layout, root);

        void Read(string state, System.Drawing.Bitmap shot)
        {
            section.Str($"{state}.states", States(item));
            section.Str($"{state}.fill", Pixel(shot, fillAt.X, fillAt.Y));
            FrameworkElement? layoutNow = FindNamed(item, "LayoutRoot");
            section.Str($"{state}.layout_root_background", layoutNow switch
            {
                Panel panel => BrushText(panel.Background),
                Border border => BrushText(border.Background),
                _ => "not a panel or border",
            });
            Texts(section, $"{state}.texts", item);
            if (FindNamed(item, "SubItemChevron") is IconElement chevron)
            {
                section.Str($"{state}.chevron", BrushText(chevron.Foreground));
            }
            SaveShot(section, $"{state}.png", shot, "rw", $"menu_item_{name}_{state}", Grow(itemRect, Px(4)), 0);
        }

        using (System.Drawing.Bitmap shot = Grab())
        {
            Read("rest", shot);
        }
        PointAt(Centre(itemRect));
        await Task.Delay(600);
        using (System.Drawing.Bitmap shot = Grab())
        {
            Read("hover", shot);
        }
        RectInt32 panelRect = presenter is null ? itemRect : Device(presenter);
        (int X, int Y) release = (panelRect.X + panelRect.Width + Px(60), Centre(itemRect).Y);
        section.Point("release_at", release.X, release.Y);
        await Pressed(async () =>
        {
            using System.Drawing.Bitmap shot = Grab();
            Read("pressed", shot);
            await Task.CompletedTask;
        }, release);
        section.Bool("open_after_release", flyout.IsOpen);
        MovePointer(0, 0);
        if (flyout.IsOpen)
        {
            await CloseFlyout(flyout);
        }
        ClosePopups();
        await Task.Delay(400);
    }

    private async Task MenuBarKeys(MenuBar bar)
    {
        Toml.Section section = Probe("rw", "menubar_keys");
        MenuBarItem file = (MenuBarItem)bar.Items[0];
        MovePointer(0, 0);
        window!.Activate();
        await Task.Delay(SettleMilliseconds);
        RectInt32 r = Device(file);
        (int X, int Y) fillAt = (r.X + Px(3), r.Y + r.Height / 2);
        section.Point("fill_at", fillAt.X, fillAt.Y);
        Element(section, "item", file, root);
        RectInt32 area = Grow(Device(bar), Px(8));

        void ReadBar(string state)
        {
            using System.Drawing.Bitmap shot = Grab();
            section.Str($"{state}.states", States(file));
            section.Str($"{state}.fill", Pixel(shot, fillAt.X, fillAt.Y));
            section.Str($"{state}.focused", FocusedName());
            section.Int($"{state}.open_popups", (uint)OpenPopups().Count);
            Texts(section, $"{state}.texts", file);
            SaveShot(section, $"{state}.png", shot, "rw", $"menubar_{state}", area, 0);
        }

        ReadBar("rest");
        NativeMotion.TypeKey(NativeProbe.VK_MENU);
        await Task.Delay(600);
        ReadBar("alt");
        NativeMotion.TypeKey(NativeRw.VK_F);
        await Task.Delay(SettleMilliseconds);
        ReadBar("open_by_access_key");
        NativeMotion.TypeKey(NativeProbe.VK_ESCAPE);
        await Task.Delay(600);
        ReadBar("after_escape");
        NativeMotion.TypeKey(NativeProbe.VK_ESCAPE);
        await Task.Delay(400);
        ClosePopups();
        await Task.Delay(400);

        file.Focus(FocusState.Keyboard);
        await Task.Delay(600);
        ReadBar("focused_by_code");
        NativeMotion.TypeKey(NativeRw.VK_DOWN);
        await Task.Delay(SettleMilliseconds);
        ReadBar("open_by_down");
        NativeMotion.TypeKey(NativeProbe.VK_ESCAPE);
        await Task.Delay(400);
        ClosePopups();
        await Task.Delay(400);

        PointAt(Centre(r));
        await Task.Delay(600);
        ReadBar("hover");
        NativeMotion.MouseButton(true);
        await Task.Delay(300);
        ReadBar("pressed_held");
        NativeMotion.MouseButton(false);
        await Task.Delay(SettleMilliseconds);
        ReadBar("open_by_click_pointer_over");
        MovePointer(0, 0);
        await Task.Delay(800);
        ReadBar("open_by_click_pointer_away");
        NativeMotion.TypeKey(NativeProbe.VK_ESCAPE);
        await Task.Delay(400);
        ClosePopups();
        await Task.Delay(400);
    }

    // ── RW1c ────────────────────────────────────────────────────────────────

    private async Task DialogEntranceCase()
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
        MovePointer(0, 0);
        await Task.Delay(SettleMilliseconds);
        (int ox, int oy) = ClientOrigin();
        int clientWidth = Px(root.ActualWidth);
        int clientHeight = Px(root.ActualHeight);
        int width = Math.Min(clientWidth, Px(480));
        int height = Math.Min(clientHeight, Px(320));
        RectInt32 area = new(ox + (clientWidth - width) / 2, oy + (clientHeight - height) / 2, width, height);

        Pass pass = new(Probe("rw", "dialog_entrance"));
        List<string> changes = new();
        List<string> events = new();
        HashSet<VisualStateGroup> watched = new();
        List<(string Owner, VisualStateGroup Group)> groups = new();
        pass.Clock.Start();
        Task<List<Frame>> recording = Record(pass, area, 1500);
        await Task.Delay(150);
        pass.Act("ShowAsync");
        _ = dialog.ShowAsync();
        string? last = null;
        while (pass.Clock.Elapsed.TotalMilliseconds < 1400)
        {
            List<DependencyObject> trees = new() { dialog };
            foreach (Popup popup in OpenPopups())
            {
                if (popup.Child is not null)
                {
                    trees.Add(popup.Child);
                }
            }
            if (groups.Count == 0)
            {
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
            }
            StringBuilder now = new();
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
        List<Frame> frames = await recording;
        pass.Section.Str("poll", "every group's CurrentState and the named elements' opacity, render transform and Scale, polled on the UI thread (Task.Delay(1)); a line per change");
        pass.Section.StrArray("changes", changes);
        pass.Section.StrArray("state_events", events);
        FrameDiffs(pass.Section, "frame_diffs", frames);
        SaveFrames(pass, $"rw-{probeSet}-dialog_entrance", area, frames);
        await Task.Delay(SettleMilliseconds);
        dialog.Hide();
        pass.Section.Bool("closed_event", await WithTimeout(closed.Task, EventTimeoutMilliseconds));
        await Task.Delay(500);
    }

    private static string TransformText(UIElement element) => element.RenderTransform switch
    {
        null => "none",
        ScaleTransform s => $"scale {Number(s.ScaleX)},{Number(s.ScaleY)} centre {Number(s.CenterX)},{Number(s.CenterY)}",
        CompositeTransform c => $"composite scale {Number(c.ScaleX)},{Number(c.ScaleY)} translate {Number(c.TranslateX)},{Number(c.TranslateY)}",
        TranslateTransform t => $"translate {Number(t.X)},{Number(t.Y)}",
        MatrixTransform m => $"matrix {Number(m.Matrix.M11)},{Number(m.Matrix.M12)},{Number(m.Matrix.M21)},{Number(m.Matrix.M22)},{Number(m.Matrix.OffsetX)},{Number(m.Matrix.OffsetY)}",
        Transform other => other.GetType().Name,
    };

    // Per frame: its time, the count of pixels that differ from the first
    // frame, their box (x, y, width, height in the frame, or 0s) and the
    // centre pixel.
    private static void FrameDiffs(Toml.Section section, string key, List<Frame> frames)
    {
        if (frames.Count == 0)
        {
            section.Str(key, "no frames");
            return;
        }
        System.Drawing.Bitmap first = frames[0].Image;
        List<string> rows = new();
        foreach (Frame frame in frames)
        {
            System.Drawing.Bitmap image = frame.Image;
            int minX = int.MaxValue, minY = int.MaxValue, maxX = int.MinValue, maxY = int.MinValue, count = 0;
            for (int y = 0; y < image.Height; y++)
            {
                for (int x = 0; x < image.Width; x++)
                {
                    if (image.GetPixel(x, y).ToArgb() == first.GetPixel(x, y).ToArgb())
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
            string box = count == 0 ? "0, 0, 0, 0" : $"{minX}, {minY}, {maxX - minX + 1}, {maxY - minY + 1}";
            rows.Add($"[{Number(frame.Milliseconds)}, {count}, {box}, \"{Hex(image.GetPixel(image.Width / 2, image.Height / 2))}\"]");
        }
        section.Str(key + "_columns", "ms, pixels differing from the first frame, their box x, y, width, height in the frame, the centre pixel");
        section.Lines.Add($"{key} = [{string.Join(", ", rows)}]");
    }

    // ── RW2a ────────────────────────────────────────────────────────────────

    private async Task ScrollHideCase()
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
            (int X, int Y) content = (v.X + v.Width / 4, v.Y + row);
            // Off the window: the window's left edge is at x 100 of the screen.
            (int X, int Y) outside = (20, 400);

            PointAt(onBar);
            await Task.Delay(1500);
            Pass leave = new(Probe("rw", "scroll_leave_10s"));
            leave.Section.Point("pointer_from", onBar.X, onBar.Y);
            leave.Section.Point("pointer_to_screen", outside.X, outside.Y);
            leave.Clock.Start();
            Task<List<Frame>> recording = RecordLong(leave, region, 10500);
            leave.Act("pointer moved out of the window");
            MovePointer(outside.X, outside.Y);
            BarFrames(leave, $"rw-{probeSet}-scroll_leave_10s", region, row, await recording);

            PointAt(content);
            await Task.Delay(3000);
            Pass wheelOut = new(Probe("rw", "scroll_wheel_out_10s"));
            wheelOut.Section.Point("pointer", content.X, content.Y);
            wheelOut.Section.Num("vertical_offset_before", viewer.VerticalOffset);
            wheelOut.Clock.Start();
            recording = RecordLong(wheelOut, region, 10500);
            await Task.Delay(100);
            wheelOut.Act("one wheel notch down");
            NativeProbe.Wheel(-120);
            await Task.Delay(300);
            wheelOut.Act("pointer moved out of the window");
            MovePointer(outside.X, outside.Y);
            List<Frame> frames = await recording;
            wheelOut.Section.Num("vertical_offset_after", viewer.VerticalOffset);
            BarFrames(wheelOut, $"rw-{probeSet}-scroll_wheel_out_10s", region, row, frames);

            PointAt(content);
            await Task.Delay(3000);
            Pass wheelStay = new(Probe("rw", "scroll_wheel_stay_10s"));
            wheelStay.Section.Point("pointer", content.X, content.Y);
            wheelStay.Section.Num("vertical_offset_before", viewer.VerticalOffset);
            wheelStay.Clock.Start();
            recording = RecordLong(wheelStay, region, 10500);
            await Task.Delay(100);
            wheelStay.Act("one wheel notch down, the pointer left on the content");
            NativeProbe.Wheel(-120);
            frames = await recording;
            wheelStay.Section.Num("vertical_offset_after", viewer.VerticalOffset);
            BarFrames(wheelStay, $"rw-{probeSet}-scroll_wheel_stay_10s", region, row, frames);
        }
        finally
        {
            MovePointer(0, 0);
            root!.Children.Remove(panel.Host);
            await Task.Delay(500);
        }
    }

    // Motion.cs's recorder for long recordings: a frame at most every 25 ms,
    // so 10.5 s stays under its 600 frames.
    private static Task<List<Frame>> RecordLong(Pass pass, RectInt32 rect, double milliseconds) => Task.Run(() =>
    {
        List<Frame> frames = new();
        while (pass.Clock.Elapsed.TotalMilliseconds < milliseconds && frames.Count < 600)
        {
            double at = pass.Clock.Elapsed.TotalMilliseconds;
            System.Drawing.Bitmap bitmap = new(rect.Width, rect.Height);
            using (System.Drawing.Graphics graphics = System.Drawing.Graphics.FromImage(bitmap))
            {
                graphics.CopyFromScreen(rect.X, rect.Y, 0, 0, new System.Drawing.Size(rect.Width, rect.Height));
            }
            frames.Add(new Frame(at, bitmap));
            int rest = 25 - (int)(pass.Clock.Elapsed.TotalMilliseconds - at);
            if (rest > 0)
            {
                Thread.Sleep(rest);
            }
        }
        return frames;
    });

    // ── RW4b ────────────────────────────────────────────────────────────────

    private async Task KeyTipCase()
    {
        Toml.Section section = Probe("rw", "key_tip");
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
            Element(section, "button", save, root);
            RectInt32 frame = WindowDevice();
            using System.Drawing.Bitmap before = Grab();
            SaveShot(section, "before_png", before, "rw", "key_tip_before", frame, 0);
            Stopwatch clock = Stopwatch.StartNew();
            NativeMotion.TypeKey(NativeProbe.VK_MENU);
            section.Str("timing", "Stopwatch from the Alt key's release (keybd_event down and up)");
            foreach (int at in new[] { 300, 1000, 2000 })
            {
                int wait = at - (int)clock.ElapsedMilliseconds;
                if (wait > 0)
                {
                    await Task.Delay(wait);
                }
                string key = $"at_{at}";
                section.Num($"{key}.grabbed_ms", clock.Elapsed.TotalMilliseconds);
                using System.Drawing.Bitmap shot = Grab();
                DiffBox(section, $"{key}.window_differs", before, shot, frame);
                SaveShot(section, $"{key}.png", shot, "rw", $"key_tip_{at}", frame, 0);
                IReadOnlyList<Popup> popups = OpenPopups();
                section.Int($"{key}.open_popups", (uint)popups.Count);
                int index = 0;
                foreach (Popup popup in popups)
                {
                    if (popup.Child is FrameworkElement child)
                    {
                        section.Str($"{key}.popup.{index}.type", child.GetType().FullName ?? "");
                        Element(section, $"{key}.popup.{index}.bounds", child, root);
                        try
                        {
                            RectInt32 d = Device(child);
                            (int cx, int cy) = Centre(d);
                            section.Str($"{key}.popup.{index}.centre", Pixel(shot, cx, cy));
                        }
                        catch (Exception e)
                        {
                            section.Str($"{key}.popup.{index}.centre_error", e.Message);
                        }
                    }
                    index++;
                }
                section.StrArray($"{key}.process_windows", ProcessWindows());
            }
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

    // The process's visible top-level windows: class and rectangle.
    private static List<string> ProcessWindows()
    {
        uint self = (uint)Environment.ProcessId;
        List<string> found = new();
        Native.EnumWindows((hwnd, _) =>
        {
            Native.GetWindowThreadProcessId(hwnd, out uint pid);
            if (pid == self && Native.IsWindowVisible(hwnd))
            {
                StringBuilder name = new(256);
                Native.GetClassName(hwnd, name, name.Capacity);
                string rect = Native.GetWindowRect(hwnd, out Native.RECT r) ? $"{r.Left},{r.Top} {r.Right - r.Left}x{r.Bottom - r.Top}" : "no rect";
                found.Add($"{name} {rect}");
            }
            return true;
        }, IntPtr.Zero);
        return found;
    }

    // ── RW4c ────────────────────────────────────────────────────────────────

    private async Task HoverReadCase()
    {
        Toml.Section section = Probe("rw", "hover_read");
        UISettings kept = new();
        void ReadAll(string when)
        {
            section.Str($"{when}.ui_settings_kept", Try(() => kept.MouseHoverTime.ToString(CultureInfo.InvariantCulture)));
            section.Str($"{when}.ui_settings_new", Try(() => new UISettings().MouseHoverTime.ToString(CultureInfo.InvariantCulture)));
            section.Str($"{when}.spi", NativeProbe.GetMouseHoverTime(out uint spi) ? spi.ToString(CultureInfo.InvariantCulture) : "error");
            section.Str($"{when}.registry_mouse", NativeProbe.UserValue(@"Control Panel\Mouse", "MouseHoverTime"));
        }
        ReadAll("found");
        bool read = NativeProbe.GetMouseHoverTime(out uint found);
        if (!read)
        {
            section.Str("error", "SPI_GETMOUSEHOVERTIME failed: the hover time is not changed");
            return;
        }
        section.Bool("set_200_ok", NativeProbe.SetMouseHoverTime(200));
        await Task.Delay(1000);
        ReadAll("after_set_200");
        section.Bool("restore_ok", NativeProbe.SetMouseHoverTime(found));
        await Task.Delay(1000);
        ReadAll("after_restore");
    }

    private async Task SubmenuFoundCase()
    {
        Button button = new()
        {
            Content = "Menu",
            HorizontalAlignment = HorizontalAlignment.Left,
            VerticalAlignment = VerticalAlignment.Top,
            Margin = new Thickness(40, 80, 0, 0),
        };
        MenuFlyoutItem plain = new() { Text = "Plain" };
        MenuFlyoutSubItem sub = new() { Text = "Sub" };
        sub.Items.Add(new MenuFlyoutItem { Text = "Sub one" });
        sub.Items.Add(new MenuFlyoutItem { Text = "Sub two" });
        MenuFlyout flyout = new();
        flyout.Items.Add(plain);
        flyout.Items.Add(sub);
        root!.Children.Add(button);
        try
        {
            MovePointer(0, 0);
            await Task.Delay(SettleMilliseconds);
            await SubmenuCase("rw4c_submenu", null, flyout, button, plain, sub, "rw");
        }
        finally
        {
            ClosePopups();
            root.Children.Remove(button);
            MovePointer(0, 0);
            await Task.Delay(500);
        }
    }

    // ── RW5 ─────────────────────────────────────────────────────────────────

    private async Task TitleBarCase()
    {
        Toml.Section section = Probe("rw", "title_bar");
        IntPtr hwnd = WinRT.Interop.WindowNative.GetWindowHandle(window);
        section.Str("registry_dwm_color_prevalence", NativeProbe.UserValue(@"Software\Microsoft\Windows\DWM", "ColorPrevalence"));
        section.Str("registry_dwm_accent_color", NativeProbe.UserValue(@"Software\Microsoft\Windows\DWM", "AccentColor"));
        section.Str("registry_dwm_colorization_color", NativeProbe.UserValue(@"Software\Microsoft\Windows\DWM", "ColorizationColor"));
        section.Str("registry_personalize_color_prevalence", NativeProbe.UserValue(@"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "ColorPrevalence"));
        int hr = NativeRw.DwmGetColorizationColor(out uint colorization, out bool opaque);
        section.Str("dwm_colorization_color", hr == 0 ? $"#{colorization:X8} opaque {opaque}" : $"error 0x{hr:X8}");
        section.Str("ui_settings_accent", Try(() => ColorHex(new UISettings().GetColorValue(UIColorType.Accent))));
        MovePointer(0, 0);
        window!.Activate();
        await Task.Delay(SettleMilliseconds);
        ReadTitleBar(section, "active", hwnd);

        Window other = new() { Title = "native-theme other window", Content = new Grid() };
        other.AppWindow.MoveAndResize(new RectInt32(560, 480, 400, 240));
        try
        {
            other.Activate();
            await Task.Delay(SettleMilliseconds);
            ReadTitleBar(section, "inactive", hwnd);
        }
        finally
        {
            other.Close();
            window.Activate();
            window.AppWindow.MoveInZOrderAtTop();
            await Task.Delay(SettleMilliseconds);
        }
        ReadTitleBar(section, "active_again", hwnd);
    }

    private void ReadTitleBar(Toml.Section section, string state, IntPtr hwnd)
    {
        section.Bool($"{state}.foreground_is_host", NativeRw.GetForegroundWindow() == hwnd);
        foreach ((string name, int attribute) in new[] { ("use_immersive_dark_mode", NativeRw.DWMWA_USE_IMMERSIVE_DARK_MODE), ("border_color", NativeRw.DWMWA_BORDER_COLOR), ("caption_color", NativeRw.DWMWA_CAPTION_COLOR), ("text_color", NativeRw.DWMWA_TEXT_COLOR) })
        {
            int result = NativeRw.DwmGetWindowAttribute(hwnd, attribute, out uint value, sizeof(uint));
            section.Str($"{state}.dwm_{name}", result == 0 ? $"0x{value:X8}" : $"error 0x{result:X8}");
        }
        RectInt32 frame = WindowDevice();
        int oy = ClientOrigin().Y;
        int height = Math.Max(1, oy - frame.Y);
        RectInt32 bar = new(frame.X, frame.Y, frame.Width, height);
        section.Rect($"{state}.title_bar", bar);
        using System.Drawing.Bitmap shot = Grab();
        int y = bar.Y + bar.Height / 2;
        Signed(section, $"{state}.row_y", y);
        PixelRow(section, $"{state}.row", shot, y, bar.X, bar.X + bar.Width - 1);
        section.Str($"{state}.at_middle", Pixel(shot, bar.X + bar.Width / 2, y));
        SaveShot(section, $"{state}.png", shot, "rw", $"title_bar_{state}", bar, Px(8));
    }

    // ── RW7 ─────────────────────────────────────────────────────────────────

    // Every element of `top`'s visual tree in tree order: depth, type, name,
    // bounds relative to `relativeTo`, and the layout and brush properties it
    // sets.
    private static void Tree(Toml.Section section, string key, DependencyObject top, UIElement? relativeTo)
    {
        List<string> lines = new();
        void Walk(DependencyObject element, int depth)
        {
            if (element is FrameworkElement framework)
            {
                lines.Add(Describe(framework, depth, relativeTo));
            }
            if (depth >= 24)
            {
                return;
            }
            int count = VisualTreeHelper.GetChildrenCount(element);
            for (int i = 0; i < count; i++)
            {
                Walk(VisualTreeHelper.GetChild(element, i), depth + 1);
            }
        }
        Walk(top, 0);
        section.StrArray(key, lines);
    }

    private static string Describe(FrameworkElement element, int depth, UIElement? relativeTo)
    {
        StringBuilder text = new();
        text.Append(depth.ToString(CultureInfo.InvariantCulture)).Append(' ').Append(element.GetType().Name);
        if (!string.IsNullOrEmpty(element.Name))
        {
            text.Append(" '").Append(element.Name).Append('\'');
        }
        try
        {
            Rect r = element.TransformToVisual(relativeTo).TransformBounds(new Rect(0, 0, element.ActualWidth, element.ActualHeight));
            text.Append($" at {Number(r.X)},{Number(r.Y)} size {Number(r.Width)}x{Number(r.Height)}");
        }
        catch (Exception e)
        {
            text.Append($" at ? ({e.Message})");
        }
        if (element.Visibility != Visibility.Visible)
        {
            text.Append(" collapsed");
        }
        if (element.Opacity != 1)
        {
            text.Append($" opacity {Number(element.Opacity)}");
        }
        if (!element.Margin.Equals(new Thickness(0)))
        {
            text.Append($" margin {element.Margin}");
        }
        if (!double.IsNaN(element.Height))
        {
            text.Append($" height {Number(element.Height)}");
        }
        if (!double.IsNaN(element.Width))
        {
            text.Append($" width {Number(element.Width)}");
        }
        if (element.MinHeight > 0)
        {
            text.Append($" min_height {Number(element.MinHeight)}");
        }
        if (element.MinWidth > 0)
        {
            text.Append($" min_width {Number(element.MinWidth)}");
        }
        switch (element)
        {
            case Control control:
                text.Append($" padding {control.Padding} border {control.BorderThickness} background {BrushText(control.Background)} border_brush {BrushText(control.BorderBrush)} foreground {BrushText(control.Foreground)}");
                break;
            case Border border:
                text.Append($" padding {border.Padding} border {border.BorderThickness} radius {border.CornerRadius} background {BrushText(border.Background)} border_brush {BrushText(border.BorderBrush)}");
                break;
            case Grid grid:
                text.Append($" padding {grid.Padding} border {grid.BorderThickness} radius {grid.CornerRadius} background {BrushText(grid.Background)} border_brush {BrushText(grid.BorderBrush)}");
                break;
            case ContentPresenter presenter:
                text.Append($" padding {presenter.Padding} border {presenter.BorderThickness} radius {presenter.CornerRadius} background {BrushText(presenter.Background)} border_brush {BrushText(presenter.BorderBrush)} foreground {BrushText(presenter.Foreground)}");
                break;
            case TextBlock block:
                text.Append($" text '{block.Text}' size {Number(block.FontSize)} line_height {Number(block.LineHeight)} foreground {BrushText(block.Foreground)}");
                break;
            case Microsoft.UI.Xaml.Shapes.Shape shape:
                text.Append($" fill {BrushText(shape.Fill)} stroke {BrushText(shape.Stroke)} stroke_thickness {Number(shape.StrokeThickness)}");
                break;
            case Panel panel:
                text.Append($" background {BrushText(panel.Background)}");
                break;
        }
        return text.ToString();
    }

    private async Task MenuItemBoxesCase()
    {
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
        MenuFlyoutItem disabled = new() { Text = "Disabled", IsEnabled = false };
        MenuFlyout flyout = new();
        foreach (MenuFlyoutItemBase item in new MenuFlyoutItemBase[] { plain, icon, accelerated, toggle, separator, sub, disabled })
        {
            flyout.Items.Add(item);
        }
        root!.Children.Add(button);
        try
        {
            MovePointer(0, 0);
            await Task.Delay(SettleMilliseconds);
            Toml.Section section = Probe("rw", "menu_item_boxes");
            section.Bool("opened_event", await OpenFlyout(flyout, button));
            MenuFlyoutPresenter? presenter = Ancestor<MenuFlyoutPresenter>(plain);
            if (presenter is not null)
            {
                Element(section, "presenter", presenter, root);
                Tree(section, "presenter_tree", presenter, presenter);
            }
            foreach ((string name, FrameworkElement item) in new (string, FrameworkElement)[]
            {
                ("plain", plain), ("icon", icon), ("accelerator", accelerated), ("toggle", toggle),
                ("separator", separator), ("sub", sub), ("disabled", disabled),
            })
            {
                Element(section, $"{name}.bounds", item, presenter);
                Tree(section, $"{name}.tree", item, item);
            }
            using (System.Drawing.Bitmap shot = Grab())
            {
                if (presenter is not null)
                {
                    SaveShot(section, "png", shot, "rw", "menu_item_boxes", Device(presenter), Px(8));
                }
            }
            await CloseFlyout(flyout);
        }
        finally
        {
            ClosePopups();
            root.Children.Remove(button);
            await Task.Delay(500);
        }
    }

    private async Task TabLinesCase()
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
            Toml.Section section = Probe("rw", "tab_lines");
            Element(section, "tab_view", tabs, root);
            Tree(section, "tree", tabs, tabs);
            using System.Drawing.Bitmap shot = Grab();
            RectInt32 selected = Device(items[1]);
            int strip = items.Select(item => Device(item)).Max(r => r.Y + r.Height);
            Signed(section, "strip_bottom_y", strip);
            int top = selected.Y - Px(4);
            int bottom = strip + Px(3);
            foreach (int dx in new[] { -3, -2, -1, 0 })
            {
                PixelColumn(section, $"selected_left.column_{dx + 3}", shot, selected.X + dx, top, bottom);
            }
            foreach (int dx in new[] { -1, 0, 1, 2 })
            {
                PixelColumn(section, $"selected_right.column_{dx + 1}", shot, selected.X + selected.Width + dx, top, bottom);
            }
            RectInt32 view = Device(tabs);
            foreach (int dy in new[] { -2, -1, 0, 1, 2 })
            {
                PixelRow(section, $"strip_rows.row_{dy + 2}", shot, strip + dy, view.X, view.X + view.Width - 1);
            }
            for (int i = 0; i < items.Count; i++)
            {
                if (FindNamed(items[i], "TabSeparator") is FrameworkElement separator)
                {
                    Element(section, $"tab.{i}.separator", separator, tabs);
                    section.Str($"tab.{i}.separator_description", Describe(separator, 0, tabs));
                }
            }
            SaveShot(section, "png", shot, "rw", "tab_lines", view, Px(8));
        }
        finally
        {
            MovePointer(0, 0);
            root!.Children.Remove(host);
            await Task.Delay(500);
        }
    }

    private async Task DisabledPartsCase()
    {
        ToggleSwitch off = new() { IsOn = false, IsEnabled = false };
        ToggleSwitch on = new() { IsOn = true, IsEnabled = false };
        ListView list = new() { Width = 240, SelectionMode = ListViewSelectionMode.Single };
        for (int i = 0; i < 5; i++)
        {
            list.Items.Add($"Item {i}");
        }
        StackPanel column = new() { Spacing = 12 };
        column.Children.Add(off);
        column.Children.Add(on);
        column.Children.Add(list);
        Grid host = ProbeHost(column, 24);
        try
        {
            MovePointer(0, 0);
            await Task.Delay(SettleMilliseconds);
            foreach ((string name, ToggleSwitch toggle) in new[] { ("switch_off", off), ("switch_on", on) })
            {
                Toml.Section section = Probe("rw", $"disabled_{name}");
                section.Str("states", States(toggle));
                Tree(section, "tree", toggle, toggle);
                using System.Drawing.Bitmap shot = Grab();
                FrameworkElement? knob = FindNamed(toggle, toggle.IsOn ? "SwitchKnobOn" : "SwitchKnobOff");
                if (knob is not null)
                {
                    RectInt32 k = Device(knob);
                    (int cx, int cy) = Centre(k);
                    section.Rect("knob_device", k);
                    section.Str("knob.centre", Pixel(shot, cx, cy));
                    PixelRow(section, "knob.row", shot, cy, k.X - Px(2), k.X + k.Width + Px(2));
                }
                else
                {
                    section.Str("knob_error", "not found");
                }
                SaveShot(section, "png", shot, "rw", $"disabled_{name}", Grow(Device(toggle), Px(4)), 0);
            }

            list.SelectedIndex = 1;
            await Task.Delay(SettleMilliseconds);
            foreach (string state in new[] { "enabled", "item_disabled", "list_disabled" })
            {
                if (list.ContainerFromIndex(1) is not ListViewItem item)
                {
                    Probe("rw", $"disabled_list_{state}").Str("error", "no container for item 1");
                    break;
                }
                if (state == "item_disabled")
                {
                    item.IsEnabled = false;
                }
                else if (state == "list_disabled")
                {
                    item.IsEnabled = true;
                    list.IsEnabled = false;
                }
                await Task.Delay(SettleMilliseconds);
                Toml.Section section = Probe("rw", $"disabled_list_{state}");
                section.Bool("item_is_enabled", item.IsEnabled);
                section.Bool("list_is_enabled", list.IsEnabled);
                section.Bool("item_is_selected", item.IsSelected);
                section.Str("states", States(item));
                Tree(section, "tree", item, item);
                using System.Drawing.Bitmap shot = Grab();
                RectInt32 r = Device(item);
                section.Rect("item_device", r);
                PixelRow(section, "centre_row", shot, r.Y + r.Height / 2, r.X - Px(4), r.X + r.Width + Px(4) - 1);
                for (int k = 0; k <= 12; k++)
                {
                    PixelColumn(section, $"left_column.{k}", shot, r.X + k, r.Y - Px(4), r.Y + r.Height + Px(4) - 1);
                }
                SaveShot(section, "png", shot, "rw", $"disabled_list_{state}", Device(list), Px(8));
            }
            list.IsEnabled = true;
        }
        finally
        {
            MovePointer(0, 0);
            root!.Children.Remove(host);
            await Task.Delay(500);
        }
    }

    private async Task ComboHoverCase()
    {
        ComboBox combo = new() { Width = 160 };
        combo.Items.Add("One");
        combo.Items.Add("Two");
        Grid host = ProbeHost(combo, 40);
        try
        {
            MovePointer(0, 0);
            await Task.Delay(SettleMilliseconds);
            Toml.Section section = Probe("rw", "combo_hover");
            Element(section, "combo", combo, root);
            RectInt32 c = Device(combo);
            (int cx, int cy) = Centre(c);
            section.Point("centre", cx, cy);
            RectInt32 area = Grow(c, Px(8));
            void Read(string state)
            {
                using System.Drawing.Bitmap shot = Grab();
                section.Str($"{state}.states", States(combo));
                section.Str($"{state}.centre_pixel", Pixel(shot, cx, cy));
                section.Str($"{state}.pixel_8_in", Pixel(shot, c.X + Px(8), cy));
                SaveShot(section, $"{state}.png", shot, "rw", $"combo_{state}", area, 0);
            }
            Read("rest");
            PointAt(cx, cy);
            await Task.Delay(600);
            Read("hover");
            (int X, int Y) release = (c.X + c.Width + Px(80), cy);
            await Pressed(async () =>
            {
                Read("pressed");
                await Task.CompletedTask;
            }, release);
            section.Bool("open_after_release", combo.IsDropDownOpen);
            combo.IsDropDownOpen = false;
        }
        finally
        {
            MovePointer(0, 0);
            ClosePopups();
            root!.Children.Remove(host);
            await Task.Delay(500);
        }
    }

    private async Task SliderRingCase()
    {
        Button before = new() { Content = "Before" };
        Slider slider = new() { Width = 200, Minimum = 0, Maximum = 100, Value = 50 };
        Button sink = new() { Content = "Sink" };
        StackPanel column = new() { Spacing = 48 };
        column.Children.Add(before);
        column.Children.Add(slider);
        column.Children.Add(sink);
        Grid host = ProbeHost(column, 40);
        try
        {
            MovePointer(0, 0);
            await Task.Delay(SettleMilliseconds);
            Toml.Section section = Probe("rw", "slider_ring");
            before.Focus(FocusState.Programmatic);
            await Task.Delay(400);
            section.Str("focused_before", FocusedName());
            NativeMotion.TypeKey(NativeProbe.VK_TAB);
            await Task.Delay(800);
            section.Str("focus_state", slider.FocusState.ToString());
            using System.Drawing.Bitmap focused = Grab();
            sink.Focus(FocusState.Programmatic);
            await Task.Delay(800);
            section.Str("focus_state_after_sink", slider.FocusState.ToString());
            using System.Drawing.Bitmap unfocused = Grab();
            Element(section, "control", slider, root);
            Element(section, "thumb", FindNamed(slider, "HorizontalThumb"), root);
            RectInt32 area = Grow(Device(slider), Px(32));
            section.Rect("compared_area", area);
            DiffBox(section, "ring", focused, unfocused, area);
            SaveShot(section, "focused_png", focused, "rw", "slider_ring_focused", area, 0);
            SaveShot(section, "unfocused_png", unfocused, "rw", "slider_ring_unfocused", area, 0);
        }
        finally
        {
            MovePointer(0, 0);
            root!.Children.Remove(host);
            await Task.Delay(500);
        }
    }

    // ── RW4 ─────────────────────────────────────────────────────────────────

    private Task LocalesCase()
    {
        Toml.Section section = Probe("rw", "locales");
        List<string> names = new();
        bool listed = NativeRw.EnumSystemLocalesEx((name, _, _) =>
        {
            names.Add(name);
            return true;
        }, NativeRw.LOCALE_ALL, IntPtr.Zero, IntPtr.Zero);
        section.Bool("enum_system_locales_ex", listed);
        List<string> rows = new();
        List<string> differ = new();
        foreach (string name in names.Where(n => n.Length > 0).Distinct().OrderBy(n => n, StringComparer.Ordinal))
        {
            StringBuilder scripts = new(256);
            int written = NativeProbe.GetLocaleInfoEx(name, NativeProbe.LOCALE_SSCRIPTS, scripts, scripts.Capacity);
            string sscripts = written > 0 ? scripts.ToString() : $"error {Marshal.GetLastPInvokeError()}";
            string script = Try(() => new Windows.Globalization.Language(name).Script);
            bool latinBySscripts = sscripts == "Latn;";
            bool latinByScript = script == "Latn";
            string row = $"{name} | {sscripts} | {script}";
            rows.Add(row);
            if (latinBySscripts != latinByScript)
            {
                differ.Add(row);
            }
        }
        section.Str("columns", "locale | LOCALE_SSCRIPTS | Windows.Globalization.Language(locale).Script");
        section.Int("locales", (uint)rows.Count);
        section.StrArray("rows", rows);
        section.Str("latin_alone_rule", "LOCALE_SSCRIPTS exactly \"Latn;\" against Script exactly \"Latn\"");
        section.Int("latin_alone_differs_count", (uint)differ.Count);
        section.StrArray("latin_alone_differs", differ);
        return Task.CompletedTask;
    }

    // ── RW4a ────────────────────────────────────────────────────────────────

    private static readonly (string Prefix, string Sample)[] NativeSamples =
    {
        ("ja", "日本語の文字"),
        ("ko", "한국어 글자"),
        ("zh", "中文汉字"),
        ("ru", "Русский текст"),
        ("el", "Ελληνικά γράμματα"),
        ("ar", "النص العربي"),
    };

    private static readonly string?[] CandidateFamilies =
    {
        null, "Segoe UI Variable", "Segoe UI Variable Text", "Segoe UI", "Yu Gothic UI", "Malgun Gothic", "Microsoft YaHei UI", "Microsoft JhengHei UI",
    };

    private async Task LanguageCase()
    {
        Toml.Section section = Probe("rw", "language");
        string tag = languageOverride ?? "none";
        section.Str("language_override", tag);
        section.StrArray("language_override_notes", languageOverrideNotes);
        section.Str("application_languages", Try(() => string.Join(";", Windows.Globalization.ApplicationLanguages.Languages)));
        section.Str("primary_language_override", Try(() => Windows.Globalization.ApplicationLanguages.PrimaryLanguageOverride ?? ""));
        section.Str("root_language", root!.Language ?? "");
        section.Str("current_ui_culture", CultureInfo.CurrentUICulture.Name);
        string first = Try(() => Windows.Globalization.ApplicationLanguages.Languages.FirstOrDefault() ?? "");
        foreach ((string key, string language) in new[] { ("override", tag), ("first_application_language", first) })
        {
            if (language == "none" || language.StartsWith("error", StringComparison.Ordinal) || language.Length == 0)
            {
                continue;
            }
            section.Str($"font_group.{key}.language", language);
            section.Str($"font_group.{key}.ui_text_font", Try(() =>
            {
                Windows.Globalization.Fonts.LanguageFontGroup group = new(language);
                return $"{group.UITextFont.FontFamily} weight {group.UITextFont.FontWeight.Weight}";
            }));
        }

        string native = NativeSamples.FirstOrDefault(s => tag.StartsWith(s.Prefix, StringComparison.OrdinalIgnoreCase)).Sample ?? "Ag Typography 0123";
        const string latin = "Ag Typography 0123";
        section.Str("latin_sample", latin);
        section.Str("native_sample", native);
        StackPanel panel = new() { Background = new SolidColorBrush(Colors.White), Padding = new Thickness(8), Spacing = 2 };
        List<(string Key, TextBlock Latin, TextBlock Native)> blocks = new();
        foreach (string? family in CandidateFamilies)
        {
            TextBlock a = new() { Text = latin, FontSize = 14, Foreground = new SolidColorBrush(Colors.Black) };
            TextBlock b = new() { Text = native, FontSize = 14, Foreground = new SolidColorBrush(Colors.Black) };
            if (family is not null)
            {
                a.FontFamily = new FontFamily(family);
                b.FontFamily = new FontFamily(family);
            }
            string key = family is null ? "default" : BareKey(family.Replace(' ', '_').ToLowerInvariant());
            blocks.Add((key, a, b));
            panel.Children.Add(a);
            panel.Children.Add(b);
        }
        TextBlock tagged = new() { Text = native, FontSize = 14, Foreground = new SolidColorBrush(Colors.Black) };
        if (languageOverride is not null)
        {
            tagged.Language = languageOverride;
        }
        panel.Children.Add(tagged);
        Grid host = ProbeHost(panel, 8);
        try
        {
            await Task.Delay(SettleMilliseconds);
            Dictionary<string, (string Latin, string Native)> hashes = new();
            foreach ((string key, TextBlock a, TextBlock b) in blocks)
            {
                section.Str($"{key}.font_family", a.FontFamily.Source);
                section.Size($"{key}.latin_size", a.ActualWidth, a.ActualHeight);
                section.Size($"{key}.native_size", b.ActualWidth, b.ActualHeight);
                string ha = await PixelHash(a);
                string hb = await PixelHash(b);
                section.Str($"{key}.latin_pixels", ha);
                section.Str($"{key}.native_pixels", hb);
                hashes[key] = (ha, hb);
            }
            (string Latin, string Native) mine = hashes["default"];
            section.StrArray("default_latin_equals", hashes.Where(h => h.Key != "default" && h.Value.Latin == mine.Latin).Select(h => h.Key));
            section.StrArray("default_native_equals", hashes.Where(h => h.Key != "default" && h.Value.Native == mine.Native).Select(h => h.Key));
            section.Str("tagged.language", tagged.Language ?? "");
            section.Size("tagged.native_size", tagged.ActualWidth, tagged.ActualHeight);
            section.Str("tagged.native_pixels", await PixelHash(tagged));
            using (System.Drawing.Bitmap shot = Grab())
            {
                SaveShot(section, "png", shot, "rw", "language", Device(panel), 0);
            }
            try
            {
                DWrite.RecordFallback(section, "fallback", languageOverride ?? "en-US", native);
            }
            catch (Exception e)
            {
                section.Str("fallback_error", e.Message);
            }
        }
        finally
        {
            root.Children.Remove(host);
            await Task.Delay(500);
        }
    }

    // The element's pixels as RenderTargetBitmap draws them: "<w>x<h>
    // <first 16 hex digits of their SHA-256>".
    private static async Task<string> PixelHash(UIElement element)
    {
        try
        {
            RenderTargetBitmap bitmap = new();
            await bitmap.RenderAsync(element);
            IBuffer pixels = await bitmap.GetPixelsAsync();
            byte[] bytes = pixels.ToArray();
            return $"{bitmap.PixelWidth}x{bitmap.PixelHeight} {Convert.ToHexString(System.Security.Cryptography.SHA256.HashData(bytes))[..16]}";
        }
        catch (Exception e)
        {
            return "error: " + e.Message;
        }
    }
}

internal static class NativeRw
{
    public const byte VK_DOWN = 0x28;
    public const byte VK_F = 0x46;
    public const int SM_REMOTESESSION = 0x1000;
    public const uint LOCALE_ALL = 0;
    public const int DWMWA_USE_IMMERSIVE_DARK_MODE = 20;
    public const int DWMWA_BORDER_COLOR = 34;
    public const int DWMWA_CAPTION_COLOR = 35;
    public const int DWMWA_TEXT_COLOR = 36;

    [UnmanagedFunctionPointer(CallingConvention.Winapi, CharSet = CharSet.Unicode)]
    public delegate bool EnumLocalesProcEx([MarshalAs(UnmanagedType.LPWStr)] string name, uint flags, IntPtr param);

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    public static extern bool EnumSystemLocalesEx(EnumLocalesProcEx callback, uint flags, IntPtr param, IntPtr reserved);

    [DllImport("user32.dll")]
    public static extern int GetSystemMetrics(int index);

    [DllImport("user32.dll")]
    public static extern IntPtr GetForegroundWindow();

    [DllImport("dwmapi.dll")]
    public static extern int DwmIsCompositionEnabled(out bool enabled);

    [DllImport("dwmapi.dll")]
    public static extern int DwmGetColorizationColor(out uint colorization, out bool opaqueBlend);

    [DllImport("dwmapi.dll")]
    public static extern int DwmGetWindowAttribute(IntPtr hwnd, int attribute, out uint value, int size);

    [DllImport("dwmapi.dll")]
    public static extern int DwmSetWindowAttribute(IntPtr hwnd, int attribute, ref uint value, int size);
}
