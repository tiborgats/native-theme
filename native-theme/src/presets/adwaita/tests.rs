use super::*;

use crate::geometry::{StrokeAlign, StrokeSide};
use crate::preset::Theme;
use crate::query::{ButtonQuery, ListQuery, MotionPreference, StyleQuery};
use crate::window::WindowState;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn both_schemes() -> [ResolvedTheme; 2] {
    [ThemeContext::light(), ThemeContext::dark()]
        .map(|ctx| Theme::preset(Preset::Adwaita).resolve(&ctx))
}

/// The tool bar states that it is square (GN-91.4), and the
/// status bar states that it draws no line (the GNOME black-box row GN-52: no line or separator,
/// light and dark), so that no toolkit's own line is drawn in its place.
#[test]
fn the_tool_bar_is_square_and_the_status_bar_has_no_line() {
    for theme in both_schemes() {
        let tool = theme.toolbar.bar(WidgetState::NONE);
        assert!(tool.stated.contains(crate::style::PartStated::CORNERS));
        assert_eq!(tool.corners, Corners::NONE);
        let status = &theme.status_bar.bar;
        assert!(status.stated.contains(crate::style::PartStated::STROKE));
        assert_eq!(status.stroke, Stroke::None);
    }
}

/// The menu bar, its titles and the tool bar's buttons as the GNOME black-box rows GN-48, GN-51
/// and GN-13 read their boxes (gnome-black-box.md): no fill of the bar's own, titles 26 high edge
/// to edge, their labels padded 4 and 8, a 1 px line in the border colour on the bar's bottom row
/// below them, its room the stroke's (the bar 27 high); a 34 x 34 button, its content 5 in.
#[test]
fn the_menu_bar_and_the_tool_bar_buttons_are_gn_48_s_and_gn_51_s() -> TestResult {
    for theme in both_schemes() {
        let bar = theme.menu_bar.bar(WidgetState::NONE);
        assert_eq!(bar.fill, Paint::None);
        assert!(bar.stated.contains(crate::style::PartStated::FILL));
        assert_eq!(bar.padding, Edges::ZERO);
        let border = theme.colors.window.border.ok_or("no border colour")?;
        let line = StrokeSide {
            width: 1.0,
            paint: Paint::Solid(border),
        };
        let none = StrokeSide::default;
        let sides = Stroke::sides(none(), none(), line, none(), StrokeAlign::Inside);
        assert_eq!(bar.stroke, sides);
        let item = theme.menu_bar.item(WidgetState::NONE);
        assert_eq!(item.padding, Edges::symmetric(4.0, 8.0));
        assert_eq!(theme.menu_bar.item_gap, Some(0.0));
        let button = theme.toolbar.button(WidgetState::NONE);
        assert_eq!(button.padding, Edges::all(5.0));
        assert_eq!(button.min_size, [Some(34.0), Some(34.0)]);
        assert_eq!(button.margin, Edges::ZERO);
    }
    Ok(())
}

/// A notebook's tabs as the GNOME black-box row GN-46 reads their boxes: 37 high, the label's box
/// 3 below the top and 4 above the bottom, 12 from each side, at least 54 wide, 8 apart, the bar no
/// higher than its tabs and 8 from its ends to its tabs (GN-80); the selected tab's line 4 thick
/// in the accent, a hovered or pressed unselected tab's 4 thick in the window text at 15 %,
/// translucent (GN-78: #0000061f light, #ffffff26 dark).
#[test]
fn the_notebook_s_tabs_are_gn_46_s() {
    for (theme, line_colour) in both_schemes().into_iter().zip([0x0000_061f, 0xffff_ff26]) {
        let tab = theme.tab.tab(WidgetState::NONE);
        assert_eq!(tab.min_size, [Some(54.0), Some(37.0)]);
        assert_eq!(tab.padding, Edges::new(3.0, 12.0, 4.0, 12.0));
        assert_eq!(theme.tab.item_gap, Some(8.0));
        let bar = theme.tab.bar(WidgetState::NONE);
        assert_eq!(bar.padding, Edges::symmetric(0.0, 8.0));
        let line = theme.tab.indicator(WidgetState::SELECTED);
        assert_eq!(line.min_size[1], Some(4.0));
        assert_eq!(line.max_size[1], Some(4.0));
        for state in [WidgetState::HOVER, WidgetState::PRESSED] {
            let line = theme.tab.indicator(state);
            assert_eq!(line.fill, Paint::Solid(srgb8(line_colour)), "{state:?}");
            assert_eq!(line.min_size[1], Some(4.0));
            assert_eq!(line.max_size[1], Some(4.0));
        }
        let selected = theme
            .tab
            .indicator(WidgetState::HOVER | WidgetState::SELECTED);
        assert_eq!(
            selected.fill,
            theme.tab.indicator(WidgetState::SELECTED).fill
        );
    }
}

/// The notebook's overflow arrows as GN-77 reads them: 32 wide, no fill at rest or at the strip's
/// end, hovered and pressed the window text at 7 % and 16 % (the hover and active layers), the
/// arrow in the window text, 16 high, under an opacity 0.3 at the strip's end; the status bar's
/// items 4 apart (GN-76).
#[test]
fn the_notebook_s_arrows_and_the_status_bar_s_gap_are_gn_77_s_and_gn_76_s() {
    for (theme, colours) in both_schemes().into_iter().zip([LIGHT, DARK]) {
        let button = theme.tab.scroll_button(WidgetState::NONE);
        assert_eq!(button.fill, Paint::None);
        assert_eq!(button.corners, Corners::NONE);
        assert!(button.stated.contains(crate::style::PartStated::CORNERS));
        assert_eq!(button.min_size[0], Some(32.0));
        assert_eq!(button.max_size[0], Some(32.0));
        let hover = theme.tab.scroll_button(WidgetState::HOVER);
        assert_eq!(hover.fill, Paint::Solid(colours.hover_layer));
        assert_eq!(hover.corners, Corners::NONE);
        let pressed = theme.tab.scroll_button(WidgetState::PRESSED);
        assert_eq!(pressed.fill, Paint::Solid(colours.active_layer));
        let end = theme
            .tab
            .scroll_button(WidgetState::HOVER | WidgetState::DISABLED);
        assert_eq!(end.fill, Paint::None);
        let arrow = theme.tab.scroll_arrow(WidgetState::NONE);
        assert_eq!(arrow.color, colours.window_foreground);
        assert_eq!(arrow.size, 16.0);
        assert_eq!(arrow.opacity, 1.0);
        let off = theme.tab.scroll_arrow(WidgetState::DISABLED);
        assert_eq!(off.opacity, 0.3);
        assert_eq!(theme.status_bar.item_gap, Some(4.0));
    }
}

/// The notebook's tab bar is laid as GTK's notebook (GN-46, GN-77, GN-78, GN-80): its line a 1 px
/// bottom side of the bar's stroke in the window text at 15 %, translucent (#0000061f light,
/// #ffffff26 dark), which a tab at rest, selected or not, having no fill, shows (GN-46: no fill
/// node for either); a hovered selected tab takes the hover fill.
#[test]
fn the_notebook_s_bar_is_laid_as_gtk_s_notebook() {
    use crate::widgets::TabLayout;
    for (theme, line_colour) in both_schemes().into_iter().zip([0x0000_061f, 0xffff_ff26]) {
        assert_eq!(theme.tab.layout, Some(TabLayout::GtkNotebook));
        let bar = theme.tab.bar(WidgetState::NONE);
        let line = StrokeSide {
            width: 1.0,
            paint: Paint::Solid(srgb8(line_colour)),
        };
        let none = StrokeSide::default;
        let sides = Stroke::sides(none(), none(), line, none(), StrokeAlign::Inside);
        assert_eq!(bar.stroke, sides);
        let tab = theme.tab.tab(WidgetState::NONE);
        assert_eq!(tab.fill, Paint::None);
        assert!(tab.stated.contains(crate::style::PartStated::FILL));
        assert_eq!(theme.tab.tab(WidgetState::SELECTED).fill, Paint::None);
        assert_eq!(
            theme
                .tab
                .tab(WidgetState::SELECTED | WidgetState::HOVER)
                .fill,
            theme.tab.tab(WidgetState::HOVER).fill
        );
        assert_ne!(theme.tab.tab(WidgetState::HOVER).fill, Paint::None);
    }
}

/// GN-81: the scrollable notebook's presses, keys and wheel are GTK's notebook's, light and dark,
/// both directions, under both contrasts.
#[test]
fn the_notebook_answers_as_gn_81_reads_it() {
    use crate::widgets::{TabInteraction, TabLayout};
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        for direction in [Direction::Ltr, Direction::Rtl] {
            for contrast in [Contrast::Normal, Contrast::High] {
                let theme = Theme::preset(Preset::Adwaita).resolve(
                    &ctx.clone()
                        .with_direction(direction)
                        .with_contrast(contrast),
                );
                assert_eq!(theme.tab.layout, Some(TabLayout::GtkNotebook));
                assert_eq!(
                    theme.tab.interaction,
                    Some(TabInteraction::GtkNotebook),
                    "{:?} {direction:?} {contrast:?}",
                    ctx.scheme
                );
            }
        }
    }
}

/// Under `Contrast::High` GN-46's dumps draw the notebook's line under its tabs and a hovered
/// tab's line at 50 % of the window text (rgba(0,0,6,0.4) light, rgba(255,255,255,0.5) dark),
/// against 15 % at normal contrast, and its frame the same, `layout.border_opacity` 0.5.
#[test]
fn under_high_contrast_the_notebook_s_lines_are_the_text_at_half() {
    for (ctx, high_line) in [
        (ThemeContext::light(), 0x0000_0666),
        (ThemeContext::dark(), 0xffff_ff80),
    ] {
        let theme = Theme::preset(Preset::Adwaita);
        let high = theme.resolve(&ctx.clone().with_contrast(Contrast::High));
        let normal = theme.resolve(&ctx);
        let line = StrokeSide {
            width: 1.0,
            paint: Paint::Solid(srgb8(high_line)),
        };
        let none = StrokeSide::default;
        let sides = Stroke::sides(none(), none(), line, none(), StrokeAlign::Inside);
        assert_eq!(high.tab.bar(WidgetState::NONE).stroke, sides);
        assert_ne!(normal.tab.bar(WidgetState::NONE).stroke, sides);
        for state in [WidgetState::HOVER, WidgetState::PRESSED] {
            assert_eq!(
                high.tab.indicator(state).fill,
                Paint::Solid(srgb8(high_line)),
                "{state:?}"
            );
        }
        assert_eq!(high.layout.border_opacity, 0.5);
        assert_eq!(normal.layout.border_opacity, 0.15);
    }
}

/// Under `Contrast::High` GN-46's high-contrast dumps draw every `$border_color` line, a GtkFrame's,
/// the notebook's frame, the boxed list's outline and row lines, the column view's separators, the
/// separator, the paned's line, the menu bar's line, the menu's separators and an unchecked box's
/// and circle's outline, at 50 % of the window text, rgba(0,0,6,0.4) light and
/// rgba(255,255,255,0.5) dark: the default border colour, the separator's and the splitter's lines
/// and the unchecked outline; a palette's `border` slot stays its own.
#[test]
fn under_high_contrast_the_default_border_is_the_text_at_half() {
    for (ctx, high_line) in [
        (ThemeContext::light(), 0x0000_0666),
        (ThemeContext::dark(), 0xffff_ff80),
    ] {
        let theme = Theme::preset(Preset::Adwaita);
        let high = theme.resolve(&ctx.clone().with_contrast(Contrast::High));
        let normal = theme.resolve(&ctx);
        let line = srgb8(high_line);
        assert_eq!(high.colors.window.border, Some(line));
        assert_ne!(normal.colors.window.border, Some(line));
        assert_eq!(high.list.grid_color, line);
        assert_eq!(
            high.list
                .container(ListQuery::new(WidgetState::NONE))
                .stroke,
            Stroke::None
        );
        assert_eq!(
            high.group_box.container(WidgetState::NONE).stroke,
            Stroke::uniform(1.0, line)
        );
        assert_eq!(high.separator.color, line);
        assert_ne!(normal.separator.color, line);
        for state in [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED] {
            assert_eq!(high.splitter.handle(state).fill, Paint::Solid(line));
        }
        assert_eq!(
            high.segmented_control.separator(WidgetState::NONE).fill,
            Paint::Solid(line)
        );
        assert_eq!(
            high.menu.separator(WidgetState::NONE).fill,
            Paint::Solid(line)
        );
        let bar_line = StrokeSide {
            width: 1.0,
            paint: Paint::Solid(line),
        };
        let none = StrokeSide::default;
        assert_eq!(
            high.menu_bar.bar(WidgetState::NONE).stroke,
            Stroke::sides(none(), none(), bar_line, none(), StrokeAlign::Inside)
        );
        // the side bar's edge has a colour of its own (gnome.md 3.22), which no high-contrast rule
        // changes (1.37)
        assert_eq!(
            high.sidebar.container(WidgetState::NONE),
            normal.sidebar.container(WidgetState::NONE)
        );
        for indicator in [
            high.checkbox.indicator(WidgetState::NONE),
            high.radio.indicator(WidgetState::NONE),
        ] {
            assert_eq!(indicator.stroke, Stroke::uniform(2.0, line));
        }
        // the tooltip's line is its own, the same at high contrast (GN-69); the window's and the
        // dialog's are `a_window_and_a_dialog_have_gn_64_s_lines_under_high_contrast`'s
        assert_eq!(high.tooltip, normal.tooltip);
        let p = distinct_palette(ctx.scheme);
        let laid = Theme::preset(Preset::Adwaita)
            .with_palette(p.clone())
            .preserve_palette_in_high_contrast(true)
            .resolve(&ctx.clone().with_contrast(Contrast::High));
        assert_eq!(laid.colors.window.border, Some(p.border));
        // a line with no palette slot of its own is the palette's text at the same half
        let half = Color::from_srgb8(0x20, 0x18, 0x10, 0x80);
        assert_eq!(half.with_alpha(1.0), p.foreground);
        assert_eq!(laid.separator.color, half);
        assert_eq!(
            laid.menu.separator(WidgetState::NONE).fill,
            Paint::Solid(p.border)
        );
    }
}

/// `layout.border_opacity` is the share of the window text folded into every stated border colour
/// (review 76, S2): at both contrasts, light and dark, each line drawn in `$border_color` (the
/// default border colour, the list's grid, the separator, the splitter, the unchecked outline, the
/// notebook's and the menu bar's lines) laid over the window is the window text at
/// `border_opacity` laid over it, within one 8-bit level.
#[test]
fn every_border_colour_is_the_text_at_the_border_opacity() {
    let over = |top: Color, ground: Color| {
        let [r, g, b, a] = top.to_srgb8();
        let [gr, gg, gb, _] = ground.to_srgb8();
        let share = f32::from(a) / 255.0;
        [(r, gr), (g, gg), (b, gb)]
            .map(|(t, u)| (f32::from(t) * share + f32::from(u) * (1.0 - share)).round() as i32)
    };
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        for contrast in [Contrast::Normal, Contrast::High] {
            let theme =
                Theme::preset(Preset::Adwaita).resolve(&ctx.clone().with_contrast(contrast));
            let ground = theme.colors.window.background.unwrap_or_default();
            // libadwaita's window text, `window_fg_color`
            let text = match ctx.scheme {
                Scheme::Light => LIGHT.window_foreground,
                Scheme::Dark => DARK.window_foreground,
            };
            let want = over(text.mul_alpha(theme.layout.border_opacity), ground);
            let solid = |paint: &Paint| match paint {
                Paint::Solid(color) => Some(*color),
                _ => None,
            };
            let bottom = |stroke: Stroke| match stroke {
                Stroke::Complex(sides) => solid(&sides.bottom.paint),
                _ => None,
            };
            let lines = [
                ("border", theme.colors.window.border),
                ("grid", Some(theme.list.grid_color)),
                ("separator", Some(theme.separator.color)),
                (
                    "splitter",
                    solid(&theme.splitter.handle(WidgetState::NONE).fill),
                ),
                (
                    "unchecked",
                    match theme.checkbox.indicator(WidgetState::NONE).stroke {
                        Stroke::Uniform { color, .. } => Some(color),
                        _ => None,
                    },
                ),
                ("tab bar", bottom(theme.tab.bar(WidgetState::NONE).stroke)),
                (
                    "menu bar",
                    bottom(theme.menu_bar.bar(WidgetState::NONE).stroke),
                ),
            ];
            for (name, line) in lines {
                let got = over(line.unwrap_or_default(), ground);
                let near = got.iter().zip(want).all(|(g, w)| (g - w).abs() <= 1);
                assert!(
                    near,
                    "{:?} {contrast:?} {name}: {got:?}, the text at the opacity {want:?}",
                    ctx.scheme
                );
            }
        }
    }
}

/// A text button in a tool bar is a push button (GN-51: its fill kept, 66 x 34 round a label 32 x 24
/// at 17 from its sides and 5 from its top): the push button's padding 5 / 17 and least height 34,
/// where the bar's own image buttons are flat at 5.
#[test]
fn a_text_button_in_the_tool_bar_is_a_push_button_as_gn_51_reads_it() {
    for theme in both_schemes() {
        assert_eq!(theme.toolbar.text_button_as_push_button, Some(true));
        let body = theme.button.body(ButtonQuery::default());
        assert_eq!(body.padding, Edges::symmetric(5.0, 17.0));
        assert_eq!(body.min_size[1], Some(34.0));
        let label_box = 32.0;
        assert_eq!(
            [
                body.padding.left + label_box + body.padding.right,
                body.padding.top + 24.0 + body.padding.bottom
            ],
            [66.0, 34.0]
        );
        assert_ne!(body.fill, Paint::None);
    }
}

/// GN-49, read again from its dumps: a `GtkColumnView` as made draws no line between its rows or
/// its columns, light and dark.
#[test]
fn a_table_shows_no_grid_as_gn_49_reads_it() {
    for theme in both_schemes() {
        assert_eq!(theme.list.grid_shown, Some(false));
    }
}

/// GN-49, read again from its dumps: no row of a `GtkColumnView` or a `GtkListBox` has a fill
/// but the selected one's, so the rows do not alternate, an alternate row states no fill, and a
/// selected one shows the selection over the view alone.
#[test]
fn an_alternate_row_has_no_stripe_as_gn_49_reads_it() {
    for theme in both_schemes() {
        assert_eq!(theme.list.alternate_rows, Some(false));
        let row = theme
            .list
            .row(ListQuery::new(WidgetState::NONE).alternate(true));
        assert_eq!(row.fill, Paint::None);
        assert!(row.stated.contains(crate::style::PartStated::FILL));
        let selected = theme
            .list
            .row(ListQuery::new(WidgetState::SELECTED).alternate(true));
        assert_eq!(selected.fill, Paint::None);
    }
}

#[test]
fn the_preset_defines_the_normal_and_the_high_contrast() {
    assert_eq!(CONTRAST_LEVELS, &[Contrast::Normal, Contrast::High]);
}

#[test]
fn the_constant_colours_are_their_8_bit_channels() {
    assert_eq!(LIGHT.accent_standalone.to_srgb8(), [0x04, 0x61, 0xbe, 0xff]);
    assert_eq!(
        DARK.card_background.map(Color::to_srgb8),
        Some([0xff, 0xff, 0xff, 0x14])
    );
}

/// The standalone colours the preset states are what the kernel gives for its
/// accent and its error, light and dark, as libadwaita shows them: the accent's
/// (platform-facts.md §2.1.5) and the destructive button's text (GN-38, measured).
#[test]
fn the_standalone_constants_are_the_kernel_s() {
    for scheme in [Scheme::Light, Scheme::Dark] {
        let c = constants(scheme);
        assert_eq!(standalone(c.accent, scheme), c.accent_standalone);
        assert_eq!(standalone(c.error, scheme), c.error_standalone);
    }
}

/// Under `Contrast::High` the focus ring is the ring's colour at alpha 0.8,
/// where a focused text field keeps its line beside the ring, and the
/// disabled opacity is 0.4, the switch label's own colour staying.
#[test]
fn under_high_contrast_the_focus_ring_is_at_alpha_0_8() {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let theme = Theme::preset(Preset::Adwaita);
        let normal = theme.resolve(&ctx);
        let high = theme.resolve(&ctx.clone().with_contrast(Contrast::High));
        assert_eq!(high.context.contrast, Contrast::High);
        let [r, g, b, a] = normal.colors.focus_ring.to_srgb8();
        assert_eq!(a, 0x80);
        assert_eq!(high.colors.focus_ring.to_srgb8(), [r, g, b, 0xcc]);
        assert_eq!(
            high.focus_ring.stroke,
            Stroke::uniform(FOCUS_RING_WIDTH, high.colors.focus_ring)
        );
        assert_eq!(
            high.input.field(WidgetState::FOCUSED).stroke,
            high.input.field(WidgetState::NONE).stroke
        );
        assert_eq!(normal.colors.disabled_opacity, DISABLED_OPACITY);
        assert_eq!(high.colors.disabled_opacity, DISABLED_OPACITY_HIGH);
        for theme in [&normal, &high] {
            assert_eq!(
                theme.switch.label(WidgetState::DISABLED).color,
                theme.switch.label(WidgetState::NONE).color
            );
        }
        let opacities = |t: &ResolvedTheme| {
            [
                t.button.disabled_opacity,
                t.checkbox.disabled_opacity,
                t.radio.disabled_opacity,
                t.input.disabled_opacity,
                t.text_area.disabled_opacity,
                t.slider.disabled_opacity,
                t.switch.disabled_opacity,
                t.combo_box.disabled_opacity,
                t.segmented_control.disabled_opacity,
            ]
        };
        assert_eq!(opacities(&high), [Some(DISABLED_OPACITY_HIGH); 9]);
    }
}

/// A suggested action hovered and pressed is the accent under white at 10 % and under #00000633
/// (gnome.md E2; GN-38, measured), the checked check's layers; checked or disabled the accent.
#[test]
fn a_primary_button_hovered_or_pressed_lays_a_layer_over_the_accent() {
    for theme in both_schemes() {
        let accent = theme.colors.accent.fill;
        let [hovered, pressed] = checked_layers(&theme.colors);
        for (state, want) in [
            (WidgetState::NONE, accent),
            (WidgetState::HOVER, hovered),
            (WidgetState::PRESSED, pressed),
            (WidgetState::PRESSED | WidgetState::HOVER, pressed),
            (WidgetState::CHECKED, accent),
            (WidgetState::HOVER | WidgetState::DISABLED, accent),
        ] {
            let query = ButtonQuery::primary().state(state);
            assert_eq!(
                theme.button.body(query).fill,
                Paint::Solid(want),
                "{state:?}"
            );
        }
        assert_eq!(hovered.to_srgb8(), [0x49, 0x90, 0xe7, 0xff]);
        assert_eq!(pressed.to_srgb8(), [0x2a, 0x6a, 0xb8, 0xff]);
        let pressed_hover = ButtonQuery::new(WidgetState::PRESSED | WidgetState::HOVER);
        assert_eq!(
            theme.button.body(pressed_hover),
            theme.button.body(ButtonQuery::new(WidgetState::PRESSED))
        );
    }
}

/// The destructive action: its own text, filled with it at 15 %, 20 % hovered and 35 % pressed
/// (gnome.md E11; GN-38, measured: #c30000 on #c3000026, #c3000033, #c3000059 light; #ff938c on
/// #ff938c26 dark at rest), the same disabled.
#[test]
fn a_destructive_button_is_gn_38_s() {
    for (theme, rgb) in both_schemes().into_iter().zip([0xc300_0000, 0xff93_8c00]) {
        for (state, alpha) in [
            (WidgetState::NONE, 0x26),
            (WidgetState::HOVER, 0x33),
            (WidgetState::PRESSED, 0x59),
            (WidgetState::DISABLED, 0x26),
            (WidgetState::DISABLED | WidgetState::HOVER, 0x26),
        ] {
            let query = ButtonQuery::from(ButtonVariant::Destructive).state(state);
            assert_eq!(
                theme.button.body(query).fill,
                Paint::Solid(srgb8(rgb | alpha)),
                "{state:?}"
            );
            assert_eq!(theme.button.label(query).color, srgb8(rgb | 0xff));
        }
    }
}

/// The suggested and the destructive action keep their text hovered and pressed, the suggested one
/// checked too (GN-38, measured; platform-facts.md §2.3: no `:checked` rule sets a colour), and
/// state it for each: without the rules the text at rest, whose rule comes after the plain
/// button's states, would stand there without a mark.
#[test]
fn a_suggested_and_a_destructive_button_state_their_text_in_each_state() {
    for theme in both_schemes() {
        let (primary, destructive) = (
            ButtonQuery::primary(),
            ButtonQuery::from(ButtonVariant::Destructive),
        );
        for (query, state) in [
            (primary, WidgetState::HOVER),
            (primary, WidgetState::PRESSED),
            (primary, WidgetState::CHECKED),
            (destructive, WidgetState::HOVER),
            (destructive, WidgetState::PRESSED),
        ] {
            let label = theme.button.label(query.state(state));
            assert_eq!(label.color, theme.button.label(query).color, "{state:?}");
            assert!(
                label.from_state.contains(crate::style::TextStated::COLOR),
                "{state:?}"
            );
        }
    }
}

/// libadwaita draws a disabled flat or toolbar button that is not checked, a disabled link and a
/// disabled toggle's label at 0.3 of their opacity, at normal and at high contrast (gnome.md 3.23
/// and E8; measured/gnome.md 4d, R6; the high-contrast sheets' `button_flat__disabled`,
/// `toggle_group__disabled`, `toolbar__btn_disabled` and `linkbutton__disabled`): the stated
/// colour is the one drawn, 0.3 of the text, which the widget's own fade does not touch again,
/// and a link's 0.3 of the faded text. Checked, a button keeps the text's colour and the one
/// fade; a tool bar's button, having no fade, states the faded colour. An icon states the same
/// share as its opacity over the text's colour, so that a picture in its own colours is dimmed
/// too; with the share in the colour alone the icon's opacity fails, and with both it is fainter
/// than the label.
#[test]
fn a_disabled_flat_button_link_and_toggle_are_at_0_3() -> TestResult {
    let off = WidgetState::DISABLED;
    let checked = off | WidgetState::CHECKED;
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        for (contrast, fade) in [(Contrast::Normal, 0.5), (Contrast::High, 0.4)] {
            let theme =
                Theme::preset(Preset::Adwaita).resolve(&ctx.clone().with_contrast(contrast));
            let text = theme.colors.window.foreground.ok_or("no text")?;
            let at = |color: Color, share: f32| {
                assert_eq!(
                    color.to_srgb8(),
                    layer_of(text, share).to_srgb8(),
                    "{contrast:?}: {share} of {text:?}"
                );
            };
            let icon_at = |icon: IconStyle, share: f32| {
                use crate::style::IconStated;
                assert!(
                    icon.stated
                        .contains(IconStated::COLOR | IconStated::OPACITY),
                    "{contrast:?}: {icon:?}"
                );
                assert_eq!(icon.opacity, share, "{contrast:?}");
                assert_eq!(icon.color, text, "{contrast:?}");
                at(icon.color.mul_alpha(icon.opacity), share);
            };
            assert_eq!(theme.button.disabled_opacity, Some(fade));
            assert_eq!(theme.segmented_control.disabled_opacity, Some(fade));
            let flat = ButtonQuery::flat();
            at(theme.button.label(flat.state(off)).color, 0.3);
            icon_at(theme.button.icon(flat.state(off)), 0.3);
            at(theme.button.label(flat.state(checked)).color, 1.0);
            let toggle = |state| theme.segmented_control.label(state).color;
            at(toggle(off), 0.3);
            at(toggle(off | WidgetState::SELECTED), 0.3);
            at(theme.toolbar.button_label(off).color, 0.3);
            icon_at(theme.toolbar.button_icon(off), 0.3);
            at(theme.toolbar.button_label(checked).color, fade);
            icon_at(theme.toolbar.button_icon(checked), fade);
            at(theme.link.label(off).color, 0.3 * fade);
        }
    }
    Ok(())
}

/// A pressed link is in its rest colour, also while the pointer is on it, a hovered one in its
/// own (gnome.md 1.3, 1.4); without the pressed rule after the hover's it kept the hover colour.
#[test]
fn a_pressed_link_is_in_its_rest_colour() {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let theme = Theme::preset(Preset::Adwaita).resolve(&ctx);
        let link = |state| theme.link.label(state).color;
        let rest = link(WidgetState::NONE);
        assert_ne!(link(WidgetState::HOVER), rest);
        assert_eq!(link(WidgetState::PRESSED), rest);
        assert_eq!(link(WidgetState::PRESSED | WidgetState::HOVER), rest);
    }
}

/// The text of a tool bar's button is bold, as every button's (gnome.md 3.1; the sheet's
/// `toolbar__rest` draws it in Adwaita Sans Bold 11); it was the regular body text.
#[test]
fn a_toolbar_button_s_label_is_bold() {
    let theme = Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    for state in [WidgetState::NONE, WidgetState::HOVER, WidgetState::DISABLED] {
        assert_eq!(theme.toolbar.button_label(state).weight, 700);
    }
}

/// A disabled button of every variant, on or off, keeps the fill and the label's colour it has
/// enabled with the pointer away, the primary one the accent's text on the accent: GNOME fades
/// the whole widget and changes no colour (platform-facts.md, "2.1.6 Global Geometry",
/// `disabled_opacity`; "2.3 Button", `disabled_text_color`; gnome-black-box.md GN-51); but for a
/// flat button that is not on, whose label is fainter
/// (`a_disabled_flat_button_link_and_toggle_are_at_0_3`). Of both schemes, and of a palette whose
/// accent's text is another colour than the window's.
#[test]
fn a_disabled_button_keeps_the_enabled_ones_colours() {
    let palettes = [ThemeContext::light(), ThemeContext::dark()].map(|ctx| {
        Theme::preset(Preset::Adwaita)
            .with_palette(distinct_palette(ctx.scheme))
            .resolve(&ctx)
    });
    for theme in both_schemes().into_iter().chain(palettes) {
        for variant in [
            ButtonVariant::Standard,
            ButtonVariant::Primary,
            ButtonVariant::Flat,
            ButtonVariant::Destructive,
        ] {
            for state in [WidgetState::NONE, WidgetState::CHECKED] {
                let on = ButtonQuery::from(variant).state(state);
                let off = ButtonQuery::from(variant).state(state | WidgetState::DISABLED);
                let (enabled, disabled) = (theme.button.label(on), theme.button.label(off));
                let fainter = variant == ButtonVariant::Flat && state == WidgetState::NONE;
                assert_eq!(
                    disabled.color != enabled.color,
                    fainter,
                    "{variant:?} {state:?}"
                );
                assert_eq!(
                    theme.button.body(off).fill,
                    theme.button.body(on).fill,
                    "{variant:?} {state:?}"
                );
                if variant == ButtonVariant::Primary {
                    assert_eq!(disabled.color, theme.colors.accent.foreground, "{state:?}");
                }
            }
            // stated for the state, not taken from the resting rule
            let disabled = ButtonQuery::from(variant).state(WidgetState::DISABLED);
            assert!(
                theme
                    .button
                    .label(disabled)
                    .from_state
                    .contains(crate::style::TextStated::COLOR),
                "{variant:?}"
            );
        }
    }
}

/// A disabled row of a list keeps the fill and the label's colour it has enabled, the selected one
/// the selection's text on the selection: GNOME fades the whole widget and changes no colour
/// (platform-facts.md, "2.1.6 Global Geometry", `disabled_opacity`). Of both schemes, and of a
/// palette whose selection's text is another colour than the window's.
#[test]
fn a_disabled_row_keeps_the_enabled_ones_colours() {
    let palettes = [ThemeContext::light(), ThemeContext::dark()].map(|ctx| {
        Theme::preset(Preset::Adwaita)
            .with_palette(distinct_palette(ctx.scheme))
            .resolve(&ctx)
    });
    for theme in both_schemes().into_iter().chain(palettes) {
        for state in [WidgetState::NONE, WidgetState::SELECTED] {
            let off = state | WidgetState::DISABLED;
            let (enabled, disabled) = (theme.list.item_label(state), theme.list.item_label(off));
            assert_eq!(disabled.color, enabled.color, "{state:?}");
            assert_eq!(
                theme.list.highlight(off).fill,
                theme.list.highlight(state).fill,
                "{state:?}"
            );
        }
    }
}

/// A checked indicator under the pointer keeps its checked outline, none,
/// not the unchecked one's hover outline; its fill is the checked fill under
/// libadwaita's hover layer
/// (`a_hovered_or_pressed_checked_control_lays_libadwaita_s_layer_over_the_accent`).
#[test]
fn a_checked_indicator_keeps_its_outline_under_the_pointer() {
    for theme in both_schemes() {
        let checked = WidgetState::CHECKED;
        let hovered = checked | WidgetState::HOVER;
        assert_ne!(
            theme.checkbox.indicator(WidgetState::HOVER),
            theme.checkbox.indicator(checked)
        );
        assert_eq!(
            theme.checkbox.indicator(hovered).stroke,
            theme.checkbox.indicator(checked).stroke
        );
        assert_eq!(
            theme.radio.indicator(hovered).stroke,
            theme.radio.indicator(checked).stroke
        );
        assert_ne!(
            theme.checkbox.indicator(hovered).fill,
            theme.checkbox.indicator(checked).fill
        );
    }
}

/// A mixed box under the pointer or pressed is drawn as a checked one: the
/// accent under the checked box's layer with no outline, not the unchecked
/// box's hover outline or pressed trough. No exclusive group clears `HOVER`
/// or `PRESSED` from a mixed box's state; the mixed rules, last, win, as libadwaita 1.10.0 keeps
/// `:indeterminate` out of the unchecked hover and active rules
/// (`&:not(:checked):not(:indeterminate)`, _checks.scss:33-50) and draws it
/// with `:checked` (`&:checked, &:indeterminate`, :52-60).
#[test]
fn a_mixed_box_under_the_pointer_or_pressed_is_drawn_as_a_checked_one() {
    for theme in both_schemes() {
        for state in [
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::HOVER | WidgetState::PRESSED,
        ] {
            let mixed = theme.checkbox.indicator(WidgetState::INDETERMINATE | state);
            let checked = theme.checkbox.indicator(WidgetState::CHECKED | state);
            assert_eq!(mixed.stroke, Stroke::None, "{state:?}");
            assert_eq!(mixed.fill, checked.fill, "{state:?}");
            assert_eq!(mixed.stroke, checked.stroke, "{state:?}");
        }
    }
}

/// An on switch, and a checked or mixed check or radio, hovered and pressed
/// take libadwaita's layers over the accent (_checks.scss:52-59,
/// _switch.scss:41-46 at libadwaita 1.10.0): currentColor, the accent's
/// text, at 10 %, and RGB(0 0 6 / 20%), each laid over the accent's fill.
#[test]
fn a_hovered_or_pressed_checked_control_lays_libadwaita_s_layer_over_the_accent() {
    for theme in both_schemes() {
        let accent = theme.colors.accent;
        let hover = accent
            .foreground
            .mul_alpha(CHECKED_HOVER_LAYER_ALPHA)
            .composite_over(accent.fill);
        let pressed = CHECKED_PRESSED_LAYER.composite_over(accent.fill);
        for (state, want) in [
            (WidgetState::HOVER, hover),
            (WidgetState::PRESSED, pressed),
            (WidgetState::HOVER | WidgetState::PRESSED, pressed),
        ] {
            let on = WidgetState::CHECKED | state;
            let mixed = WidgetState::INDETERMINATE | state;
            for (name, fill) in [
                ("switch", theme.switch.track(on).fill),
                ("check", theme.checkbox.indicator(on).fill),
                ("mixed check", theme.checkbox.indicator(mixed).fill),
                ("radio", theme.radio.indicator(on).fill),
            ] {
                assert_eq!(fill, Paint::Solid(want), "{name} {state:?}");
            }
        }
        assert_ne!(
            theme
                .switch
                .track(WidgetState::HOVER | WidgetState::CHECKED),
            theme.switch.track(WidgetState::HOVER)
        );
    }
}

/// The list's row and the sidebar's item answer the pointer while selected with a look of their
/// own (`accent_tests.rs`), not the unselected one's, the segment keeps its selected look; a tab,
/// which has no selected fill, takes the hover fill there (GN-46,
/// `the_notebook_s_bar_is_laid_as_gtk_s_notebook`).
#[test]
fn a_selected_item_wins_over_the_pointer() {
    for theme in both_schemes() {
        let selected = WidgetState::SELECTED;
        let hovered = selected | WidgetState::HOVER;
        let row = |state| theme.list.highlight(ListQuery::new(state)).fill;
        assert_ne!(row(WidgetState::HOVER), row(selected));
        assert_ne!(row(hovered), row(WidgetState::HOVER));
        let item = |state| theme.sidebar.item(state).fill;
        assert_ne!(item(hovered), item(WidgetState::HOVER));
        assert_eq!(
            theme.tab.tab(hovered).fill,
            theme.tab.tab(WidgetState::HOVER).fill
        );
        assert_eq!(
            theme.segmented_control.segment(hovered),
            theme.segmented_control.segment(selected)
        );
    }
}

/// An overlay scroll bar's handle has a line round it and its groove a fill under the pointer; a
/// classic bar's neither (gnome.md 3.11; GN-45 and GN-84.19, measured).
#[test]
fn only_an_overlay_scroll_bar_has_an_edge_and_a_hovered_groove() {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        for overlay in [true, false] {
            let theme = Theme::preset(Preset::Adwaita)
                .with_system_overrides(SystemOverrides {
                    overlay_scrollbars: Some(overlay),
                    ..SystemOverrides::default()
                })
                .resolve(&ctx);
            let track = |state: WidgetState| theme.scrollbar.track(state).fill;
            assert_eq!(track(WidgetState::NONE), Paint::None);
            assert_eq!(track(WidgetState::HOVER) != Paint::None, overlay);
            let thumb = theme.scrollbar.thumb(WidgetState::NONE);
            assert_eq!(thumb.shadows.is_some(), overlay);
        }
    }
}

/// The scroll handle's distance from the view's edge: 4 of an overlay bar at rest, 8 with the
/// pointer on it and of a classic one (GN-45, GN-84.19, measured), on the side the bar stands at.
/// Without the wide one's the handle grew towards the edge alone.
#[test]
fn the_scroll_handle_stands_at_its_distance_from_the_edge() {
    use crate::style::PartStated;
    for (direction, side) in [
        (Direction::Ltr, PartStated::MARGIN_RIGHT),
        (Direction::Rtl, PartStated::MARGIN_LEFT),
    ] {
        for (overlay, rest) in [(true, 4.0_f32), (false, 8.0)] {
            let theme = Theme::preset(Preset::Adwaita)
                .with_system_overrides(SystemOverrides {
                    overlay_scrollbars: Some(overlay),
                    ..SystemOverrides::default()
                })
                .resolve(&ThemeContext::light().with_direction(direction));
            for (state, distance) in [
                (WidgetState::NONE, rest),
                (WidgetState::DISABLED | WidgetState::HOVER_WITHIN, rest),
                (WidgetState::HOVER_WITHIN, 8.0),
                (WidgetState::HOVER, 8.0),
                (WidgetState::PRESSED, 8.0),
            ] {
                let upright: StyleQuery = StyleQuery::new(state).orientation(Orientation::Vertical);
                let thumb = theme.scrollbar.thumb(upright);
                let sides = PartStated::MARGIN_LEFT | PartStated::MARGIN_RIGHT;
                let at = if side == PartStated::MARGIN_RIGHT {
                    thumb.margin.right
                } else {
                    thumb.margin.left
                };
                assert_eq!(at, distance, "{direction:?} overlay {overlay} {state:?}");
                assert_eq!(thumb.stated & sides, side, "{direction:?} {state:?}");
                let flat: StyleQuery = StyleQuery::new(state).orientation(Orientation::Horizontal);
                let thumb = theme.scrollbar.thumb(flat);
                assert_eq!(thumb.margin.bottom, distance, "{state:?}");
                assert!(thumb.stated.contains(PartStated::MARGIN_BOTTOM));
            }
        }
    }
}

/// The scroll bar's groove begins and ends 9 from the ends of its view, overlay and classic, in
/// every state, upright and flat, and its ends are half circles of 4 (GN-92.30, measured). The
/// handle runs to the groove's ends: it states no side along the bar. Without the margin both ran
/// to the view's corners.
#[test]
fn the_scroll_groove_ends_before_its_view() {
    use crate::style::PartStated;
    for (ctx, overlay) in [
        (ThemeContext::light(), true),
        (ThemeContext::light(), false),
        (ThemeContext::dark(), true),
        (ThemeContext::dark(), false),
    ] {
        let theme = Theme::preset(Preset::Adwaita)
            .with_system_overrides(SystemOverrides {
                overlay_scrollbars: Some(overlay),
                ..SystemOverrides::default()
            })
            .resolve(&ctx);
        for (orientation, ends, margin) in [
            (
                Orientation::Vertical,
                PartStated::MARGIN_TOP | PartStated::MARGIN_BOTTOM,
                Edges::symmetric(9.0, 0.0),
            ),
            (
                Orientation::Horizontal,
                PartStated::MARGIN_LEFT | PartStated::MARGIN_RIGHT,
                Edges::symmetric(0.0, 9.0),
            ),
        ] {
            for state in [
                WidgetState::NONE,
                WidgetState::HOVER_WITHIN,
                WidgetState::HOVER,
                WidgetState::PRESSED,
            ] {
                let at = format!("overlay {overlay} {orientation:?} {state:?}");
                let query: StyleQuery = StyleQuery::new(state).orientation(orientation);
                let track = theme.scrollbar.track(query);
                let sides = PartStated::MARGIN_TOP
                    | PartStated::MARGIN_RIGHT
                    | PartStated::MARGIN_BOTTOM
                    | PartStated::MARGIN_LEFT;
                assert_eq!(track.stated & sides, ends, "{at}");
                assert_eq!(track.margin, margin, "{at}");
                assert!(track.stated.contains(PartStated::CORNERS), "{at}");
                assert_eq!(track.corners, Corners::uniform(4.0), "{at}");
                let thumb = theme.scrollbar.thumb(query);
                assert_eq!(thumb.stated & ends, PartStated::default(), "{at}");
            }
        }
    }
}

/// A text area is the view's box, square, with no line and no ring of its own in any state
/// (gnome.md 3.17; GN-40, measured), where the entry keeps its fill and its ring.
#[test]
fn a_text_area_is_a_plain_view_as_gn_40_reads_it() {
    for theme in both_schemes() {
        for state in [
            WidgetState::NONE,
            WidgetState::HOVER,
            WidgetState::FOCUSED,
            WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE,
        ] {
            let field = theme.text_area.field(state);
            assert_eq!(
                Some(field.fill),
                theme.colors.view.background.map(Paint::Solid)
            );
            assert_eq!(field.stroke, Stroke::None);
            assert_eq!(field.corners, Corners::NONE);
            assert_eq!(field.focus, None);
            assert!(field.stated.contains(crate::style::PartStated::FOCUS));
        }
        assert_ne!(
            theme.input.field(WidgetState::NONE).fill,
            theme.text_area.field(WidgetState::NONE).fill
        );
    }
}

/// The line between toggles is GtkSeparator's `$border_color`, the
/// splitter's line, 1 px wide (_misc.scss:21-24 at libadwaita 1.10.0).
#[test]
fn the_segments_are_parted_by_the_separator_s_line() {
    for theme in both_schemes() {
        let line = theme.splitter.handle(WidgetState::NONE).fill;
        assert_ne!(line, Paint::None);
        assert_eq!(
            theme.segmented_control.separator(WidgetState::NONE).fill,
            line
        );
        assert_eq!(theme.segmented_control.separator_width, 1.0);
    }
}

/// The flat button: at rest no fill and no shadow; hovered, pressed and
/// checked the window text at libadwaita's 7, 16 and 10 %, the toolbar's
/// buttons' fills; checked and hovered or pressed at 13 and 19 %; each
/// stated for its state.
#[test]
fn a_flat_button_lays_the_window_text_s_layers() {
    use crate::style::PartStated;
    for (theme, c) in both_schemes()
        .iter()
        .zip([constants(Scheme::Light), constants(Scheme::Dark)])
    {
        let flat = |state| theme.button.body(ButtonQuery::flat().state(state));
        let rest = flat(WidgetState::NONE);
        assert_eq!(rest.fill, Paint::None);
        assert_eq!(rest.shadows, None);
        assert!(rest.stated.contains(PartStated::FILL));
        let text = c.window_foreground;
        for (state, alpha) in [
            (WidgetState::HOVER, TOOLBAR_BUTTON_HOVER_ALPHA),
            (WidgetState::PRESSED, TOOLBAR_BUTTON_PRESSED_ALPHA),
            (WidgetState::CHECKED, TOOLBAR_BUTTON_CHECKED_ALPHA),
            (
                WidgetState::CHECKED | WidgetState::HOVER,
                FLAT_CHECKED_HOVER_ALPHA,
            ),
            (
                WidgetState::CHECKED | WidgetState::PRESSED,
                FLAT_CHECKED_PRESSED_ALPHA,
            ),
        ] {
            let body = flat(state);
            assert_eq!(
                solid(&body.fill).map(Color::to_srgb8),
                Some(text.mul_alpha(alpha).to_srgb8()),
                "{state:?}"
            );
            assert!(body.from_state.contains(PartStated::FILL), "{state:?}");
        }
        for state in [
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::CHECKED,
        ] {
            assert_eq!(
                flat(state).fill,
                theme.toolbar.button(state).fill,
                "{state:?}"
            );
        }
    }
}

/// A checked push button keeps its checked look under the pointer and
/// pressed: the window text at libadwaita's 35 and 40 %
/// (`$button_checked_hover_color`, `$button_checked_active_color`), not the
/// unchecked hover and pressed fills, each stated for its state.
#[test]
fn a_checked_push_button_hovered_or_pressed_keeps_its_checked_look() {
    use crate::style::PartStated;
    for (theme, c) in both_schemes()
        .iter()
        .zip([constants(Scheme::Light), constants(Scheme::Dark)])
    {
        let body = |state| theme.button.body(ButtonQuery::new(state));
        for (pointer, alpha) in [
            (WidgetState::HOVER, BUTTON_CHECKED_HOVER_ALPHA),
            (WidgetState::PRESSED, BUTTON_CHECKED_PRESSED_ALPHA),
        ] {
            let checked = body(WidgetState::CHECKED | pointer);
            assert_eq!(
                checked.fill,
                Paint::Solid(c.window_foreground.mul_alpha(alpha)),
                "{pointer:?}"
            );
            assert_ne!(checked.fill, body(pointer).fill, "{pointer:?}");
            assert!(checked.from_state.contains(PartStated::FILL), "{pointer:?}");
        }
    }
}

/// A push button's six fills are libadwaita's table, each the window text at
/// its `color-mix(in srgb, currentColor N%, transparent)`, translucent:
/// `$button_color` 10, `$button_hover_color` 15, `$button_active_color` 30,
/// `$button_checked_color` 30, `$button_checked_hover_color` 35,
/// `$button_checked_active_color` 40 (_buttons.scss:1-6 at libadwaita 1.10.0),
/// each stated for its state.
#[test]
fn a_push_button_s_fills_are_libadwaita_s_table() {
    use crate::style::PartStated;
    for (theme, c) in both_schemes()
        .iter()
        .zip([constants(Scheme::Light), constants(Scheme::Dark)])
    {
        for (state, percent) in [
            (WidgetState::NONE, 10.0),
            (WidgetState::HOVER, 15.0),
            (WidgetState::PRESSED, 30.0),
            (WidgetState::CHECKED, 30.0),
            (WidgetState::CHECKED | WidgetState::HOVER, 35.0),
            (WidgetState::CHECKED | WidgetState::PRESSED, 40.0),
        ] {
            let body = theme.button.body(ButtonQuery::new(state));
            assert_eq!(
                body.fill,
                Paint::Solid(c.window_foreground.mul_alpha(percent / 100.0)),
                "{state:?}"
            );
            assert!(body.stated.contains(PartStated::FILL), "{state:?}");
            assert_eq!(
                body.from_state.contains(PartStated::FILL),
                state != WidgetState::NONE,
                "{state:?}"
            );
        }
    }
}

/// The drop-down's trigger, a raised button, takes the push button's table
/// (`$button_color` 10, `$button_hover_color` 15, `$button_active_color` 30;
/// _buttons.scss:1-3, :28-42, _dropdowns.scss:1-12 at libadwaita 1.10.0);
/// the entry and the toggle group's track fill with `$button_color`
/// (_entries.scss:9, _toggle-group.scss:12); a hovered toggle is
/// `$hover_color`, the window text at 7 % (_toggle-group.scss:65-67,
/// _colors.scss:268): each the window text at its alpha, translucent. A
/// checked toggle is `--active-toggle-bg-color`, `#ffffff` in light and
/// `rgb(255 255 255 / 20%)` in dark, a layer over the track
/// (_toggle-group.scss:79-80, _colors.scss:238, :245-247; platform-facts.md
/// (§2.25)). The 8-bit values are those the table of homes
/// (`tests/next_homes.toml`, removed at the 0.8.0 cut) listed for 0.8.0.
#[test]
fn the_drop_down_entry_and_toggle_group_take_libadwaita_s_fills() {
    use crate::style::PartStated;
    // Rest ($button_color), hovered drop-down ($button_hover_color), hovered
    // toggle ($hover_color), checked toggle.
    let literals = [
        [
            [0x00, 0x00, 0x06, 0x14],
            [0x00, 0x00, 0x06, 0x1f],
            [0x00, 0x00, 0x06, 0x0e],
            [0xff, 0xff, 0xff, 0xff],
        ],
        [
            [0xff, 0xff, 0xff, 0x1a],
            [0xff, 0xff, 0xff, 0x26],
            [0xff, 0xff, 0xff, 0x12],
            [0xff, 0xff, 0xff, 0x33],
        ],
    ];
    for ((theme, c), [rest, hover, toggle_hover, checked]) in both_schemes()
        .iter()
        .zip([constants(Scheme::Light), constants(Scheme::Dark)])
        .zip(literals)
    {
        let layer = |alpha: f32| Paint::Solid(c.window_foreground.mul_alpha(alpha));
        for (state, alpha) in [
            (WidgetState::NONE, BUTTON_ALPHA),
            (WidgetState::HOVER, BUTTON_HOVER_ALPHA),
            (WidgetState::PRESSED, BUTTON_PRESSED_ALPHA),
        ] {
            let field = theme.combo_box.field(state);
            assert_eq!(field.fill, layer(alpha), "drop-down {state:?}");
            assert!(field.stated.contains(PartStated::FILL), "{state:?}");
        }
        let eight_bit = |paint: &Paint| solid(paint).map(Color::to_srgb8);
        for (name, paint) in [
            ("drop-down", &theme.combo_box.field(WidgetState::NONE).fill),
            ("entry", &theme.input.field(WidgetState::NONE).fill),
            (
                "toggle group",
                &theme.segmented_control.track(WidgetState::NONE).fill,
            ),
        ] {
            assert_eq!(*paint, layer(BUTTON_ALPHA), "{name}");
            assert_eq!(eight_bit(paint), Some(rest), "{name}");
        }
        assert_eq!(
            eight_bit(&theme.combo_box.field(WidgetState::HOVER).fill),
            Some(hover)
        );
        let toggle = |state| theme.segmented_control.segment(state).fill;
        assert_eq!(
            toggle(WidgetState::HOVER),
            Paint::Solid(layer_of(c.window_foreground, TOOLBAR_BUTTON_HOVER_ALPHA))
        );
        assert_eq!(eight_bit(&toggle(WidgetState::HOVER)), Some(toggle_hover));
        assert_eq!(
            toggle(WidgetState::PRESSED),
            Paint::Solid(layer_of(c.window_foreground, TOOLBAR_BUTTON_PRESSED_ALPHA))
        );
        assert_eq!(
            eight_bit(&toggle(WidgetState::PRESSED)),
            Some(c.active_layer.to_srgb8())
        );
        assert_eq!(eight_bit(&toggle(WidgetState::SELECTED)), Some(checked));
    }
}

/// A disabled check, radio and off switch state their rest fill for
/// `DISABLED`, the fade alone changing them; checked, each keeps its checked
/// fill, the accent.
#[test]
fn a_disabled_control_states_its_rest_fill_and_a_checked_one_keeps_the_accent() {
    use crate::style::PartStated;
    for theme in both_schemes() {
        let disabled = WidgetState::DISABLED;
        let checked = WidgetState::CHECKED;
        let parts: [(&str, &dyn Fn(WidgetState) -> PartStyle); 3] = [
            ("check", &|s| theme.checkbox.indicator(s)),
            ("radio", &|s| theme.radio.indicator(s)),
            ("switch", &|s| theme.switch.track(s)),
        ];
        for (name, part) in parts {
            let off = part(disabled);
            assert_eq!(off.fill, part(WidgetState::NONE).fill, "{name}");
            assert!(off.from_state.contains(PartStated::FILL), "{name}");
            assert_eq!(
                part(disabled | checked).fill,
                Paint::Solid(theme.colors.accent.fill),
                "{name}"
            );
            assert_eq!(part(disabled | checked).fill, part(checked).fill, "{name}");
        }
    }
}

/// The radio states what the check box states under the pointer and pressed, one rule for both in
/// libadwaita (gnome.md 3.16, `_checks.scss`): off and pressed the trough's fill with no outline,
/// and a chosen one's dot the accent's text in every state.
#[test]
fn a_radio_states_the_check_box_s_states() {
    use crate::style::PartStated;
    for theme in both_schemes() {
        let pressed = theme.radio.indicator(WidgetState::PRESSED);
        let of_check = theme.checkbox.indicator(WidgetState::PRESSED);
        assert!(pressed.from_state.contains(PartStated::FILL));
        assert_eq!(pressed.fill, of_check.fill);
        assert_eq!(pressed.stroke, Stroke::None);
        assert_eq!(of_check.stroke, Stroke::None);
        for state in [WidgetState::HOVER, WidgetState::PRESSED] {
            let dot = theme.radio.dot(state | WidgetState::CHECKED);
            assert!(theme.radio.dot(state).from_state.contains(PartStated::FILL));
            assert_eq!(dot.fill, Paint::Solid(theme.colors.accent.foreground));
        }
    }
}

/// A checked toolbar button hovered and pressed is the window text at 13 and 19 % (gnome.md 1.36;
/// GN-51, measured), the checked flat button's fills.
#[test]
fn a_checked_toolbar_button_answers_the_pointer() {
    for (theme, [hovered, pressed]) in both_schemes()
        .into_iter()
        .zip([[0x0000_061b, 0x0000_0627], [0xffff_ff21, 0xffff_ff30]])
    {
        for (state, want) in [
            (WidgetState::HOVER, hovered),
            (WidgetState::PRESSED, pressed),
            (WidgetState::HOVER | WidgetState::PRESSED, pressed),
        ] {
            let on = state | WidgetState::CHECKED;
            assert_eq!(
                theme.toolbar.button(on).fill,
                Paint::Solid(srgb8(want)),
                "{state:?}"
            );
            assert_eq!(
                solid(&theme.button.body(ButtonQuery::flat().state(on)).fill).map(Color::to_srgb8),
                Some(srgb8(want).to_srgb8()),
                "{state:?}"
            );
        }
        assert_eq!(
            theme
                .toolbar
                .button(WidgetState::PRESSED | WidgetState::HOVER),
            theme.toolbar.button(WidgetState::PRESSED)
        );
    }
}

/// The toolbar button's hovered, pressed and checked layers, derived from
/// the window text, are libadwaita's in 8 bits: platform-facts.md (§2.13),
/// #0000060e, #00000621, #00000614 light and #ffffff12, #ffffff29, #ffffff1a
/// dark.
#[test]
fn the_toolbar_button_layers_are_the_platform_facts_values() {
    for (theme, want) in both_schemes().iter().zip([
        [
            [0x00, 0x00, 0x06, 0x0e],
            [0x00, 0x00, 0x06, 0x21],
            [0x00, 0x00, 0x06, 0x14],
        ],
        [
            [0xff, 0xff, 0xff, 0x12],
            [0xff, 0xff, 0xff, 0x29],
            [0xff, 0xff, 0xff, 0x1a],
        ],
    ]) {
        let got = [
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::CHECKED,
        ]
        .map(|state| solid(&theme.toolbar.button(state).fill).map(Color::to_srgb8));
        assert_eq!(got, want.map(Some), "{:?}", theme.context.scheme);
    }
}

/// The header bar shows the window's colour, active or not (gnome.md E9; GN-20, measured), and an
/// inactive window's title is at half opacity (gnome.md 3.14; measured/gnome.md R13: GN-5, GN-66);
/// the window's content does not change (GN-5).
#[test]
fn an_inactive_window_s_title_is_at_half_opacity() {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let theme = Theme::preset(Preset::Adwaita);
        let active = theme.resolve(&ctx);
        let inactive = theme.resolve(&ctx.clone().with_window_active(false));
        let state = WindowState::default();
        assert_eq!(
            Some(inactive.window.title_bar(state).fill),
            active.colors.window.background.map(Paint::Solid)
        );
        assert_eq!(
            inactive.window.title_bar(state),
            active.window.title_bar(state)
        );
        let (mut title, rest) = (inactive.window.title(state), active.window.title(state));
        assert_eq!(title.color, layer_of(rest.color, 0.5));
        title.color = rest.color;
        assert_eq!(title, rest);
        let mut content = inactive.clone();
        content.window = active.window.clone();
        content.context = active.context.clone();
        assert_eq!(content, active);
    }
}

/// From right to left three things change: the side bar's line, which stays on the edge to the
/// content, the left one there (gnome.md 3.22), and would lie on the window's were it stated for
/// the right edge alone; the corners of an editable combo box's arrow, round at its end, and its
/// line toward the entry; and the side of the scroll handle's distance
/// ([`the_scroll_handle_stands_at_its_distance_from_the_edge`]).
#[test]
fn right_to_left_moves_a_line_an_arrow_s_corners_and_the_scroll_handle_alone() {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let theme = Theme::preset(Preset::Adwaita);
        let ltr = theme.resolve(&ctx);
        let mut rtl = theme.resolve(&ctx.clone().with_direction(Direction::Rtl));
        let line = || StrokeSide {
            width: 1.0,
            paint: Paint::Solid(constants(ctx.scheme).sidebar_border),
        };
        let none = StrokeSide::default;
        assert_eq!(
            ltr.sidebar.container(WidgetState::NONE).stroke,
            Stroke::sides(none(), line(), none(), none(), StrokeAlign::Inside)
        );
        assert_eq!(
            rtl.sidebar.container(WidgetState::NONE).stroke,
            Stroke::sides(none(), none(), none(), line(), StrokeAlign::Inside)
        );
        let arrow = |theme: &ResolvedTheme| theme.combo_box.edit_arrow_button(WidgetState::NONE);
        let round = |left: f32, right: f32| CornerRadius::PerCorner {
            top_left: left,
            top_right: right,
            bottom_right: right,
            bottom_left: left,
        };
        assert_eq!(arrow(&ltr).corners.radius, round(0.0, 9.0));
        assert_eq!(arrow(&rtl).corners.radius, round(9.0, 0.0));
        rtl.context = ctx.clone();
        rtl.sidebar.container = ltr.sidebar.container.clone();
        rtl.scrollbar.thumb = ltr.scrollbar.thumb.clone();
        rtl.combo_box.edit_arrow_button = ltr.combo_box.edit_arrow_button.clone();
        assert_eq!(rtl, ltr);
    }
}

/// The text scale of the test below.
const TEXT_SCALE_TWO: f32 = 2.0;

/// The text scale is linear on GNOME and not rounded: at 2.0 every font size
/// and line height is twice the one at 1.0, each `defined_size` stays the
/// unscaled size, and nothing but the text changes.
#[test]
fn at_text_scale_2_every_font_size_is_doubled() -> TestResult {
    for scheme in [Scheme::Light, Scheme::Dark] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let base = Theme::preset(Preset::Adwaita).resolve(&ctx);
        let double = Theme::preset(Preset::Adwaita).resolve(&ctx.with_text_scale(TEXT_SCALE_TWO));
        let slots = |t: &ResolvedTheme| -> Result<Vec<TextStyle>, String> {
            let entry = |slot: &Option<TextStyle>, name: &str| {
                slot.clone().ok_or_else(|| format!("no {name}"))
            };
            Ok(vec![
                t.typography.body.clone(),
                t.typography.monospace.clone(),
                entry(&t.typography.display, "display")?,
                entry(&t.typography.title1, "title1")?,
                entry(&t.typography.headline, "headline")?,
                entry(&t.typography.caption, "caption")?,
                t.button.label(ButtonQuery::new(WidgetState::NONE)),
                t.dialog.title.clone(),
                t.window.title(WindowState::default()),
                t.list.header_label(WidgetState::NONE),
            ])
        };
        for (one, two) in slots(&base)?.into_iter().zip(slots(&double)?) {
            let size = one.defined_size.ok_or("no defined size")?;
            assert_eq!(two.defined_size, Some(size), "{scheme:?}");
            assert_eq!(two.size_px, one.size_px * TEXT_SCALE_TWO, "{scheme:?}");
            assert_eq!(
                two.line_height,
                one.line_height * TEXT_SCALE_TWO,
                "{scheme:?}"
            );
        }
        let rest = ButtonQuery::new(WidgetState::NONE);
        assert_eq!(double.button.body(rest), base.button.body(rest));
        assert_eq!(double.layout, base.layout);
        assert_eq!(double.icons, base.icons);
    }
    Ok(())
}

/// `MotionPreference::None` sets the dialog's entrance to
/// `DialogEntranceStyle::None`; libadwaita's `ScaleFade` stays under full
/// and under reduced motion. The one motion token the preset states is the
/// change of scheme, at once under each (gnome.md E34).
#[test]
fn no_motion_removes_the_dialog_s_entrance() {
    let resolve = |motion: MotionPreference| {
        Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light().with_motion(motion))
    };
    let tokens = MotionTokens {
        theme_change: Some(ThemeChangePolicy::Instant),
        ..MotionTokens::default()
    };
    let none = resolve(MotionPreference::None);
    assert_eq!(none.dialog.entrance, Some(DialogEntranceStyle::None));
    assert_eq!(none.motion_tokens, tokens);
    for motion in [MotionPreference::Full, MotionPreference::Reduced] {
        let theme = resolve(motion);
        assert_eq!(
            theme.dialog.entrance,
            Some(DialogEntranceStyle::ScaleFade),
            "{motion:?}"
        );
        assert_eq!(theme.motion_tokens, tokens, "{motion:?}");
    }
}

// ---------------------------------------------------------------------------
// The palette and the explicit accent (spec §6, resolution step 2; §7)
// ---------------------------------------------------------------------------

/// libadwaita's blue and purple accents (libadwaita 1.10.0
/// `doc/css-variables.md`, the table `src/gnome/accent.rs` tests against).
const BLUE: Color = srgb8(0x3584_e4ff);
const PURPLE: Color = srgb8(0x9141_acff);

/// The focus ring of [`PURPLE`]: its documented standalone colour on a light
/// and on a dark background, at 50 % (`src/gnome/accent.rs`, `DOCUMENTED`).
const PURPLE_RING_LIGHT: Color = srgb8(0x8939_a480);
const PURPLE_RING_DARK: Color = srgb8(0xfba7_ff80);

/// The 8-bit opaque colour `0xRRGGBB`.
fn hex(rgb: u32) -> Color {
    let [_, r, g, b] = rgb.to_be_bytes();
    Color::from_srgb8(r, g, b, u8::MAX)
}

/// A palette for `scheme` whose every slot has a colour of its own.
pub(super) fn distinct_palette(scheme: Scheme) -> Palette {
    Palette {
        name: Arc::from("distinct"),
        scheme,
        window_bg: hex(0xf0e0d0),
        view_bg: hex(0xfaf5f0),
        surface_bg: hex(0xe8f0e8),
        header_bg: hex(0xd8d0f0),
        sidebar_bg: hex(0xe0f0f8),
        tooltip_bg: hex(0xf8f0c0),
        foreground: hex(0x201810),
        foreground_muted: hex(0x605850),
        border: hex(0xa09080),
        divider: hex(0xb0a8a0),
        accent: hex(0x8020c0),
        accent_fg: hex(0xfff8e0),
        selection_bg: hex(0x40a060),
        selection_fg: hex(0x002010),
        link: hex(0x1040a0),
        caret: hex(0xc04010),
        error: hex(0xc00020),
        warning: hex(0xc08000),
        success: hex(0x208020),
        info: hex(0x2080c0),
    }
}

/// The preset's constants of `scheme`.
fn constants(scheme: Scheme) -> SchemeColors {
    match scheme {
        Scheme::Light => LIGHT,
        Scheme::Dark => DARK,
    }
}

/// The focus ring of `accent` for `scheme`: its standalone colour at 50 %.
fn ring_of(accent: Color, scheme: Scheme) -> Color {
    let mut c = constants(scheme);
    lay_accent_over(&mut c, accent, scheme);
    translucent(c.accent_standalone, FOCUS_RING_ALPHA)
}

/// The colour of a solid paint.
pub(super) fn solid(paint: &Paint) -> Option<Color> {
    match paint {
        Paint::Solid(color) => Some(*color),
        _ => None,
    }
}

/// A palette states the roles its slots name (spec §7); the focus ring is
/// derived again from its accent, and the disabled text follows its text.
#[test]
fn a_palette_states_its_roles() {
    for scheme in [Scheme::Light, Scheme::Dark] {
        let p = distinct_palette(scheme);
        let theme = Theme::preset(Preset::Adwaita)
            .with_palette(p.clone())
            .resolve(&ThemeContext::default().with_scheme(scheme));
        let colors = &theme.colors;
        for (name, surface, background) in [
            ("window", colors.window, p.window_bg),
            ("view", colors.view, p.view_bg),
            ("header", colors.header, p.header_bg),
            ("sidebar", colors.sidebar, p.sidebar_bg),
            ("card", colors.card, p.surface_bg),
            ("dialog", colors.dialog, p.surface_bg),
            ("popover", colors.popover, p.surface_bg),
            ("tooltip", colors.tooltip, p.tooltip_bg),
        ] {
            assert_eq!(surface.background, Some(background), "{scheme:?} {name}");
            assert_eq!(surface.foreground, Some(p.foreground), "{scheme:?} {name}");
        }
        assert_eq!(colors.window.foreground_muted, Some(p.foreground_muted));
        assert_eq!(colors.window.border, Some(p.border));
        assert_eq!(colors.window.divider, Some(p.divider));
        assert_eq!(colors.accent.fill, p.accent);
        assert_eq!(colors.accent.foreground, p.accent_fg);
        assert_eq!(
            colors.selection,
            SelectionColors::new(
                p.selection_bg,
                p.selection_fg,
                Some(p.selection_bg),
                Some(p.selection_fg)
            )
        );
        assert_eq!(
            colors.text_selection,
            SelectionColors::new(p.selection_bg, p.selection_fg, None, None)
        );
        assert_eq!(colors.focus_ring, ring_of(p.accent, scheme));
        assert_ne!(colors.focus_ring, ring_of(constants(scheme).accent, scheme));
        assert_eq!(colors.link, p.link);
        assert_eq!(colors.caret, p.caret);
        assert_eq!(colors.disabled_text, p.foreground);
        let c = constants(scheme);
        for (status, fill, foreground) in [
            (colors.error, p.error, c.error_foreground),
            (colors.warning, p.warning, c.warning_foreground),
            (colors.success, p.success, c.success_foreground),
            (colors.info, p.info, c.accent_foreground),
        ] {
            assert_eq!(status.fill, fill, "{scheme:?}");
            assert_eq!(status.foreground, p.text_on(fill, foreground), "{scheme:?}");
            assert_eq!(
                status.standalone,
                Some(standalone(fill, scheme)),
                "{scheme:?}"
            );
            assert_eq!(status.origin, RoleOrigin::Custom, "{scheme:?}");
        }
        assert_eq!(colors.view.foreground_muted, Some(p.foreground_muted));
        // A disabled icon keeps its text's colour and fades by its opacity.
        for icon in [
            theme
                .button
                .icon(ButtonQuery::flat().state(WidgetState::DISABLED)),
            theme.toolbar.button_icon(WidgetState::DISABLED),
        ] {
            assert_eq!(icon.color, p.foreground, "{scheme:?}");
        }
        assert!(!theme.states(RequiredValue::ShadowColor), "{scheme:?}");
        assert_eq!(theme.name.as_ref(), "distinct");
    }
}

/// The widgets the preset draws in a colour a slot replaces take the slot's
/// colour, the push button's, the entry's, the drop-down's and the toggle
/// group's fills, the toolbar's, the flat button's and the hovered and
/// pressed toggle's layers of the window text, and the placeholder, the
/// palette's foreground at libadwaita's alphas; an open expander's arrow and
/// the destructive button are derived from the palette's accent and error.
#[test]
fn a_palette_recolours_the_widgets_of_its_colours() {
    for scheme in [Scheme::Light, Scheme::Dark] {
        let p = distinct_palette(scheme);
        let ctx = ThemeContext::default().with_scheme(scheme);
        let theme = Theme::preset(Preset::Adwaita)
            .with_palette(p.clone())
            .resolve(&ctx);
        let inactive = Theme::preset(Preset::Adwaita)
            .with_palette(p.clone())
            .resolve(&ctx.clone().with_window_active(false));
        let normal = WindowState::default();
        let none = WidgetState::NONE;
        for (name, got, want) in [
            (
                "window frame",
                solid(&theme.window.frame(normal).fill),
                p.window_bg,
            ),
            (
                "active title bar",
                solid(&theme.window.title_bar(normal).fill),
                p.header_bg,
            ),
            (
                "inactive title bar",
                solid(&inactive.window.title_bar(normal).fill),
                p.window_bg,
            ),
            (
                "sidebar",
                solid(&theme.sidebar.container(none).fill),
                p.sidebar_bg,
            ),
            (
                "card",
                solid(&theme.card.container(none).fill),
                p.surface_bg,
            ),
            ("popover", solid(&theme.popover.panel.fill), p.surface_bg),
            ("dialog", solid(&theme.dialog.panel.fill), p.surface_bg),
            ("tooltip", solid(&theme.tooltip.panel.fill), p.tooltip_bg),
            (
                "selected tab's indicator",
                solid(&theme.tab.indicator(WidgetState::SELECTED).fill),
                p.accent,
            ),
            (
                "selected list row",
                solid(
                    &theme
                        .list
                        .highlight(ListQuery::new(WidgetState::SELECTED))
                        .fill,
                ),
                p.selection_bg,
            ),
        ] {
            assert_eq!(got, Some(want), "{scheme:?} {name}");
        }
        assert_eq!(theme.typography.body.color, p.foreground);
        assert_eq!(theme.tooltip.text.color, p.foreground);
        assert_eq!(
            theme.button.label(ButtonQuery::new(none)).color,
            p.foreground
        );
        assert_eq!(
            theme.button.label(ButtonQuery::primary()).color,
            p.accent_fg
        );
        assert_eq!(
            theme.input.field(WidgetState::FOCUSED).stroke,
            Stroke::uniform(INPUT_BORDER_WIDTH, ring_of(p.accent, scheme))
        );
        for (state, alpha) in [
            (WidgetState::HOVER, TOOLBAR_BUTTON_HOVER_ALPHA),
            (WidgetState::PRESSED, TOOLBAR_BUTTON_PRESSED_ALPHA),
            (WidgetState::CHECKED, TOOLBAR_BUTTON_CHECKED_ALPHA),
            (
                WidgetState::CHECKED | WidgetState::HOVER,
                FLAT_CHECKED_HOVER_ALPHA,
            ),
            (
                WidgetState::CHECKED | WidgetState::PRESSED,
                FLAT_CHECKED_PRESSED_ALPHA,
            ),
        ] {
            let layer = Some(p.foreground.mul_alpha(alpha).to_srgb8());
            assert_eq!(
                solid(&theme.button.body(ButtonQuery::flat().state(state)).fill)
                    .map(Color::to_srgb8),
                layer,
                "{scheme:?} flat {state:?}"
            );
            assert_eq!(
                solid(&theme.toolbar.button(state).fill).map(Color::to_srgb8),
                layer,
                "{scheme:?} toolbar {state:?}"
            );
        }
        assert_eq!(
            solid(&theme.button.body(ButtonQuery::new(none)).fill),
            Some(p.foreground.mul_alpha(BUTTON_ALPHA))
        );
        for (name, got) in [
            ("entry", solid(&theme.input.field(none).fill)),
            ("drop-down", solid(&theme.combo_box.field(none).fill)),
            (
                "toggle group",
                solid(&theme.segmented_control.track(none).fill),
            ),
        ] {
            assert_eq!(
                got,
                Some(p.foreground.mul_alpha(BUTTON_ALPHA)),
                "{scheme:?} {name}"
            );
        }
        assert_eq!(
            solid(&theme.segmented_control.segment(WidgetState::HOVER).fill).map(Color::to_srgb8),
            Some(
                p.foreground
                    .mul_alpha(TOOLBAR_BUTTON_HOVER_ALPHA)
                    .to_srgb8()
            ),
            "{scheme:?} hovered toggle"
        );
        assert_eq!(
            solid(&theme.segmented_control.segment(WidgetState::PRESSED).fill).map(Color::to_srgb8),
            Some(
                p.foreground
                    .mul_alpha(TOOLBAR_BUTTON_PRESSED_ALPHA)
                    .to_srgb8()
            ),
            "{scheme:?} pressed toggle"
        );
        assert_eq!(
            solid(&theme.segmented_control.segment(WidgetState::SELECTED).fill),
            Some(match scheme {
                Scheme::Light => p.view_bg,
                Scheme::Dark => p.foreground.mul_alpha(DARK.segment_selected.a),
            }),
            "{scheme:?} selected toggle"
        );
        assert_eq!(
            theme.input.placeholder(none).color,
            layer_of(p.foreground, DIM_OPACITY)
        );
        assert_eq!(
            theme.expander.arrow(WidgetState::OPEN).color,
            standalone(p.accent, scheme)
        );
        let destructive = ButtonQuery::from(ButtonVariant::Destructive);
        assert_eq!(
            theme.button.label(destructive).color,
            standalone(p.error, scheme)
        );
        assert_eq!(
            solid(
                &theme
                    .switch
                    .track(WidgetState::HOVER | WidgetState::CHECKED)
                    .fill
            ),
            Some(
                p.accent_fg
                    .mul_alpha(CHECKED_HOVER_LAYER_ALPHA)
                    .composite_over(p.accent)
            )
        );
    }
}

/// An explicit accent is libadwaita's accent as the system's is: the
/// accent's fill, the selection's tint, the info status and the tab's
/// indicator, and the focus ring its standalone colour through
/// `adw_standalone`; it stands over the system's accent.
#[test]
fn an_explicit_accent_is_libadwaita_s_accent() {
    for (scheme, ring) in [
        (Scheme::Light, PURPLE_RING_LIGHT),
        (Scheme::Dark, PURPLE_RING_DARK),
    ] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let explicit = Theme::preset(Preset::Adwaita)
            .with_accent(PURPLE)
            .resolve(&ctx);
        assert_eq!(explicit.colors.accent.fill, PURPLE);
        assert_eq!(
            explicit.colors.selection.background,
            translucent(PURPLE, SELECTION_ALPHA)
        );
        assert_eq!(explicit.colors.info.fill, PURPLE);
        assert_eq!(explicit.colors.focus_ring, ring);
        assert_eq!(
            solid(&explicit.tab.indicator(WidgetState::SELECTED).fill),
            Some(PURPLE)
        );
        let system = |accent| SystemOverrides {
            accent: Some(accent),
            ..SystemOverrides::default()
        };
        let by_system = Theme::preset(Preset::Adwaita)
            .with_system_overrides(system(PURPLE))
            .resolve(&ctx);
        assert_eq!(explicit, by_system, "{scheme:?}");
        let over_system = Theme::preset(Preset::Adwaita)
            .with_system_overrides(system(BLUE))
            .with_accent(PURPLE)
            .resolve(&ctx);
        assert_eq!(over_system, explicit, "{scheme:?}");
    }
}

/// An explicit accent over a palette replaces the palette's accent, its
/// selection, its link and its info colour, and with the accent its text,
/// which are then the preset's; every other slot of the palette stands.
#[test]
fn an_explicit_accent_replaces_the_palette_s_accent_slots() {
    for scheme in [Scheme::Light, Scheme::Dark] {
        let p = distinct_palette(scheme);
        let ctx = ThemeContext::default().with_scheme(scheme);
        let theme = Theme::preset(Preset::Adwaita)
            .with_palette(p.clone())
            .with_accent(PURPLE)
            .resolve(&ctx);
        let palette_only = Theme::preset(Preset::Adwaita)
            .with_palette(p.clone())
            .resolve(&ctx);
        let c = constants(scheme);
        let colors = &theme.colors;
        assert_eq!(colors.accent.fill, PURPLE);
        assert_eq!(colors.accent.foreground, c.accent_foreground);
        let row = translucent(PURPLE, SELECTION_ALPHA);
        assert_eq!(
            colors.selection,
            SelectionColors::new(row, p.foreground, Some(row), Some(p.foreground))
        );
        assert_eq!(colors.info.fill, PURPLE);
        assert_eq!(colors.focus_ring, ring_of(PURPLE, scheme));
        assert_eq!(colors.window, palette_only.colors.window);
        assert_eq!(colors.card, palette_only.colors.card);
        assert_eq!(colors.link, standalone(PURPLE, scheme));
        assert_eq!(colors.caret, p.caret);
        assert_eq!(colors.error, palette_only.colors.error);
        assert_eq!(colors.info.origin, RoleOrigin::Custom);
    }
}

/// The parts whose libadwaita `focus-ring` takes an offset of its own state
/// their ring there, in the global ring's width and colour: the primary
/// button and the switch 1 px outside, the slider thumb and a segment at
/// their edge, the expander header and the card 1 px inside
/// (_buttons.scss:158, _switch.scss:18, _scale.scss:29, _toggle-group.scss:63,
/// _lists.scss:344 at libadwaita 1.10.0; the card's GN-15, measured); a standard button keeps the
/// global ring, 2 px inside, and a check box's goes round its label too. The keyboard alone brings
/// it, it goes 3 s after the last key and takes 200 ms to come and to go (GN-32, GN-84.13).
#[test]
fn a_part_with_its_own_ring_offset_states_its_ring() -> TestResult {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        for contrast in [Contrast::Normal, Contrast::High] {
            let theme =
                Theme::preset(Preset::Adwaita).resolve(&ctx.clone().with_contrast(contrast));
            let none = WidgetState::NONE;
            for (what, part, offset) in [
                (
                    "primary button",
                    theme.button.body(ButtonQuery::primary().state(none)),
                    1.0,
                ),
                ("switch track", theme.switch.track(none), 1.0),
                ("slider thumb", theme.slider.thumb(none), 0.0),
                ("segment", theme.segmented_control.segment(none), 0.0),
                ("expander header", theme.expander.header(none), -1.0),
                ("card", theme.card.container(none), -1.0),
            ] {
                let Some(ring) = part.focus.as_deref() else {
                    return Err(format!("{what} states no focus ring").into());
                };
                let mut want = theme.focus_ring.clone();
                want.offset = offset;
                want.kept_at_press = (what == "slider thumb").then_some(true);
                assert_eq!(ring, &want, "{what} {contrast:?}");
            }
            let mut global = FocusIndicator::new(
                FocusKind::Ring,
                Stroke::uniform(FOCUS_RING_WIDTH, theme.colors.focus_ring),
                Stroke::None,
                FOCUS_RING_OFFSET,
                None,
                Some(FocusTrigger::KeyboardOnly),
            );
            global.timeout_ms = Some(3000);
            global.transition = Some(STATE_TRANSITION);
            global.exit_transition = Some(STATE_TRANSITION);
            global.travel = Some(FocusTravel::new(4.0, 6.0));
            assert_eq!(theme.focus_ring, global);
            // An editable combo box has an entry's ring round its text and the keyboard's round
            // its arrow (gnome-rows.md GN-92.28); without them one stood round the whole box.
            let combo_box = &theme.combo_box;
            let entry = theme.input.field(none).focus;
            assert!(entry.is_some());
            assert_eq!(combo_box.edit_focus.as_ref(), entry.as_deref());
            let trigger = |ring: &Option<FocusIndicator>| ring.as_ref().and_then(|r| r.trigger);
            assert_eq!(trigger(&combo_box.edit_focus), Some(FocusTrigger::Always));
            let mut arrow = global.clone();
            arrow.kept_at_press = Some(true);
            assert_eq!(combo_box.edit_arrow_focus, Some(arrow));
            assert_eq!(theme.button.body(ButtonQuery::new(none)).focus, None);
            assert_eq!(theme.checkbox.indicator(none).focus, None);
            assert_eq!(theme.focus_ring.offset, FOCUS_RING_OFFSET);
        }
    }
    Ok(())
}
