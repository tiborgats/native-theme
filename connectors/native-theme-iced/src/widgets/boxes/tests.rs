use iced_core::layout::Layout;
use iced_core::{Length, Size};
use iced_widget::Space;
use native_theme::{Preset, Theme as Model, ThemeContext};

use super::*;
use crate::widgets::drop_down::tests::shot;
use crate::widgets::text_field::tests::{El, TestResult, Window};

/// kde-breeze's status bar draws its line along the top edge alone (B19):
/// the top row is the line, the rows under it and the side columns the
/// bar's fill.
#[test]
fn a_status_bar_draws_one_line() -> TestResult {
    for context in [ThemeContext::light(), ThemeContext::dark()] {
        let r = Model::preset(Preset::KdeBreeze).resolve(&context);
        let bar: El<'_> = status_bar(
            &r,
            Space::new()
                .width(Length::Fixed(100.0))
                .height(Length::Fixed(30.0)),
        )?;
        let mut window = Window::new(bar, Size::new(120.0, 50.0))?;
        let size = Layout::new(&window.node).bounds().size();
        assert!(size.width >= 100.0 && size.height >= 30.0, "{size:?}");
        let shot = window.shot(1.0);
        let pixel = |x, y| window.pixel(&shot, 1.0, x, y);
        let (line, fill) = (pixel(50, 0), pixel(50, 15));
        assert_ne!(line, fill, "no line at the top");
        for (x, y) in [(50, 1), (50, 29), (0, 15), (99, 15)] {
            assert_eq!(pixel(x, y), fill, "{x}, {y}: a line");
        }
    }
    Ok(())
}

/// A bar draws the frame the theme states, cutting none of it: a status
/// bar patched to a 1 px line all round has it at its sides and its foot
/// too, the content inside it.
#[test]
fn a_bar_draws_the_frame_the_theme_states() -> TestResult {
    let mut r = Model::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let color = native_theme::Color::rgb(1.0, 0.0, 0.0);
    r.status_bar.bar.stroke = native_theme::Stroke::Uniform {
        width: 1.0,
        color,
        align: native_theme::StrokeAlign::Inside,
    };
    let bar: El<'_> = status_bar(
        &r,
        Space::new()
            .width(Length::Fixed(100.0))
            .height(Length::Fixed(30.0)),
    )?;
    let mut window = Window::new(bar, Size::new(140.0, 60.0))?;
    let size = Layout::new(&window.node).bounds().size();
    let (right, last) = (size.width as u32 - 1, size.height as u32 - 1);
    let shot = window.shot(1.0);
    let red = Some([255, 0, 0]);
    for (x, y) in [(50, 0), (0, 15), (right, 15), (50, last)] {
        assert_eq!(window.pixel(&shot, 1.0, x, y), red, "{x}, {y}");
    }
    assert_ne!(window.pixel(&shot, 1.0, 50, 15), red, "the fill inside");
    Ok(())
}

/// The bars draw their edge's line as stated: kde-breeze's status bar its
/// first row, whole from side to side, none at the sides or the opposite
/// edge, and the content beside it, one pixel higher than its padding and
/// content (B19); its tool bar none, the window's tools area drawing that
/// line (core round 68, K950), so its tool bar of 34 px buttons is 46 high,
/// padded 6 all round (B21).
#[test]
fn a_bar_draws_its_one_edge_beside_its_content() -> TestResult {
    let content = || -> El<'static> {
        Space::new()
            .width(Length::Fixed(100.0))
            .height(Length::Fixed(34.0))
            .into()
    };
    for preset in [Preset::KdeBreeze] {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = Model::preset(preset).resolve(&context);
            let sides = |part: &PartStyle| crate::widgets::tab_bar::stroke_sides(part, "stroke");
            let [_, _, tool, _] = sides(&r.toolbar.bar(WidgetState::NONE))?;
            let [status, _, _, _] = sides(&r.status_bar.bar)?;
            let bars: [(El<'_>, bool, f32); 2] = [
                (tool_bar(&r, content())?, true, tool),
                (status_bar(&r, content())?, false, status),
            ];
            for (bar, below, width) in bars {
                let mut window = Window::new(bar, Size::new(140.0, 80.0))?;
                let size = Layout::new(&window.node).bounds().size();
                let (right, last) = (size.width as u32 - 1, size.height as u32 - 1);
                if preset == Preset::KdeBreeze {
                    let (high, line) = if below {
                        (6 + 34 + 6 - 1, 0.0)
                    } else {
                        (1 + 3 + 34 + 2 - 1, 1.0)
                    };
                    assert_eq!((last, width), (high, line), "below: {below}");
                }
                let shot = window.shot(1.0);
                let pixel = |x, y| window.pixel(&shot, 1.0, x, y);
                let (line, other) = if below { (last, 0) } else { (0, last) };
                let (drawn, fill) = (pixel(50, line), pixel(50, 20));
                assert_eq!(
                    drawn == fill,
                    width == 0.0,
                    "{preset:?}, below: {below}: a line {width} high"
                );
                for (x, y, want) in [
                    (0, line, drawn),
                    (right, line, drawn),
                    (0, 20, fill),
                    (right, 20, fill),
                    (50, other, fill),
                    (0, other, fill),
                ] {
                    assert_eq!(
                        pixel(x, y),
                        want,
                        "{preset:?}, below: {below}: pixel {x}, {y}"
                    );
                }
            }
        }
    }
    Ok(())
}

/// The line between two items of a kde-breeze tool bar is
/// `toolbar.separator`'s, 1 wide with 4 before it and 3 after, as high as
/// the bar's row (K239), in its `DISABLED` fill in a disabled bar. The row
/// had no line of the theme's to hold.
#[test]
fn a_tool_bars_separator_is_the_themes_line() -> TestResult {
    let item = |side: f32| tool_item(Space::new().width(side).height(side));
    for context in [ThemeContext::light(), ThemeContext::dark()] {
        let r = Model::preset(Preset::KdeBreeze).resolve(&context);
        for (enabled, state) in [(true, WidgetState::NONE), (false, WidgetState::DISABLED)] {
            let row = iced_widget::row![item(34.0), tool_separator(&r, enabled)?, item(20.0)];
            let bar: El<'_> = tool_bar(&r, row)?;
            let mut window = Window::new(bar, Size::new(140.0, 80.0))?;
            let shot = window.shot(1.0);
            let pixel = |x, y| window.pixel(&shot, 1.0, x, y);
            let line = crate::mapping::fill(&r.toolbar.separator(state), "fill")?;
            let [red, green, blue, _] = line.into_rgba8();
            let (drawn, ground) = (Some([red, green, blue]), pixel(20, 20));
            assert_ne!(drawn, ground, "a line to see");
            // The bar's padding is 6: the line's room is 40 to 48.
            for y in 6..40 {
                assert_eq!(pixel(44, y), drawn, "{state:?}: row {y}");
            }
            for (x, y) in [(43, 20), (45, 20), (44, 5), (44, 40)] {
                assert_eq!(pixel(x, y), ground, "{state:?}: {x}, {y}");
            }
        }
    }
    Ok(())
}

/// A theme that states no line for its tool bar has its separator's there:
/// material-3, whose two states are one.
#[test]
fn an_unstated_tool_separator_is_the_themes_separator() -> TestResult {
    let r = Model::preset(Preset::Material3).resolve(&ThemeContext::light());
    let part = r.toolbar.separator(WidgetState::NONE);
    assert!(!part.stated.contains(native_theme::PartStated::FILL));
    let row = iced_widget::row![
        tool_item(Space::new().width(34.0).height(34.0)),
        tool_separator(&r, true)?
    ];
    let element: El<'_> = tool_bar(&r, row)?;
    let window = Window::new(element, Size::new(140.0, 80.0))?;
    let mut node = Layout::new(&window.node);
    while node.children().count() == 1 {
        node = node.children().next().ok_or("no row")?;
    }
    let line = node.children().nth(1).ok_or("no line")?.bounds();
    assert_eq!(line.size(), Size::new(r.separator.thickness, 34.0));
    let line = tool::ToolLine::of(&r, true)?;
    assert_eq!(line, tool::ToolLine::of(&r, false)?);
    let color = crate::to_color(r.separator.color);
    assert!(format!("{line:?}").contains(&format!("{color:?}")));
    Ok(())
}

/// Each box maps under every bundled preset in both schemes, and lays its
/// content out inside the part's padding inside its stroke, a bar's inside
/// its one line.
#[test]
fn each_box_maps_and_pads_its_content() -> TestResult {
    type BoxFn = fn(&ResolvedTheme, El<'static>) -> Mapped<El<'static>>;
    type PartFn = fn(&ResolvedTheme) -> PartStyle;
    let boxes: [(&str, BoxFn, PartFn); 5] = [
        (
            "popover",
            |r, c| crate::widgets::popover(r, c),
            |r| r.popover.panel.clone(),
        ),
        (
            "status_bar",
            |r, c| status_bar(r, c),
            |r| r.status_bar.bar.clone(),
        ),
        (
            "tool_bar",
            |r, c| tool_bar(r, c),
            |r| r.toolbar.bar(WidgetState::NONE),
        ),
        (
            "card",
            |r, c| card(r, c),
            |r| r.card.container(WidgetState::NONE),
        ),
        ("dialog", |r, c| dialog(r, c), |r| r.dialog.panel.clone()),
    ];
    for preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = Model::preset(*preset).resolve(&context);
            for (name, make, part) in boxes {
                let content: El<'static> = Space::new()
                    .width(Length::Fixed(40.0))
                    .height(Length::Fixed(20.0))
                    .into();
                let built = make(&r, content).map_err(|e| format!("{preset:?} {name}: {e}"))?;
                let window = Window::new(built, Size::new(400.0, 400.0))?;
                let p = match name {
                    "status_bar" | "tool_bar" => {
                        let bar = part(&r);
                        let [top, right, bottom, left] =
                            crate::widgets::tab_bar::stroke_sides(&bar, "stroke")?;
                        let p = padding_with(&bar, 0.0, Padding::ZERO);
                        Padding {
                            top: p.top + top,
                            right: p.right + right,
                            bottom: p.bottom + bottom,
                            left: p.left + left,
                        }
                    }
                    // Content with neither header nor footer (gnome-rows.md
                    // GN-92.18).
                    "dialog" => {
                        let mut panel = part(&r);
                        let sides = r.dialog.content_padding(false, false);
                        let [top, right, bottom, left] = sides.map(Option::unwrap_or_default);
                        panel.padding = native_theme::Edges::new(top, right, bottom, left);
                        padding_inside(&panel, Padding::ZERO)
                    }
                    _ => padding_inside(&part(&r), Padding::ZERO),
                };
                let size = Layout::new(&window.node).bounds().size();
                let want = Size::new(40.0 + p.left + p.right, 20.0 + p.top + p.bottom);
                assert_eq!(size, want, "{preset:?} {name}");
            }
        }
    }
    Ok(())
}

/// The close button is there where the preset's icon set names a close
/// icon (`IconRole::WindowClose`) and its icon loads, which a bundled set's
/// always does; nothing where the set names none. Where it is there, it is
/// laid out and drawn as the flat button ([`Button::icon_only`],
/// [`ButtonKind::Flat`]) of the named icon at the flat button's stated icon
/// size. A bundled set names one, so the test cannot pass on presets that
/// have none.
#[test]
fn close_button_is_a_flat_button_with_the_close_icon() -> TestResult {
    let mut bundled = 0;
    for preset in Preset::ALL {
        let r = Model::preset(*preset).resolve(&ThemeContext::light());
        let set = r.icons.set;
        let named = native_theme::icons::icon_name(IconRole::WindowClose, set);
        let ours: Option<El<'_>> = close_button(&r, ())?;
        let is_bundled = matches!(
            set,
            native_theme::icons::IconSet::Material | native_theme::icons::IconSet::Lucide
        );
        match (named, ours) {
            (None, None) => {}
            (None, Some(_)) => {
                return Err(
                    format!("{preset:?}: a close button, but {set:?} names no icon").into(),
                );
            }
            (Some(name), None) if is_bundled => {
                return Err(format!("{preset:?}: no close button, {set:?} names {name}").into());
            }
            (Some(_), None) => {}
            (Some(_), Some(ours)) => {
                bundled += usize::from(is_bundled);
                let size = ButtonKind::Flat.icon_size(&r);
                let named = |name| crate::icons::named_icon_to_tint(&r, name, size);
                let handle = named("window-close-symbolic")
                    .filter(|_| named("window-close").is_some())
                    .or_else(|| crate::icons::role_icon_to_tint(&r, IconRole::WindowClose, size))
                    .ok_or_else(|| format!("{preset:?}: the named close icon does not load"))?;
                let want: El<'_> =
                    Button::icon_only(&r, ButtonKind::Flat, Icon::in_text_color(handle))?
                        .on_press_maybe(Some(()))
                        .into();
                let room = Size::new(200.0, 200.0);
                let mut ours = Window::new(ours, room)?;
                let mut want = Window::new(want, room)?;
                let size = Layout::new(&ours.node).bounds().size();
                assert!(
                    size.width > 0.0 && size.height > 0.0,
                    "{preset:?}: {size:?}"
                );
                assert_eq!(
                    Layout::new(&ours.node).bounds(),
                    Layout::new(&want.node).bounds(),
                    "{preset:?}: laid out as the flat button of the close icon"
                );
                assert!(
                    shot(&mut ours) == shot(&mut want),
                    "{preset:?}: drawn as the flat button of the close icon"
                );
            }
        }
    }
    assert!(
        bundled > 0,
        "no preset of a bundled set states a close icon"
    );
    Ok(())
}

/// Under adwaita, whose text is translucent, the close button's icon is the
/// text's alpha once: drawn as one loaded in no colour. Loaded in the text's
/// colour, its alpha with it, and tinted in the text again, it would be paler.
#[test]
fn the_close_icon_takes_a_translucent_texts_alpha_once() -> TestResult {
    let mut r = Model::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    r.icons.set = native_theme::icons::IconSet::Material;
    let text = r.colors.window.foreground.ok_or("no text colour")?;
    assert!(text.a < 1.0, "an opaque text shows nothing");
    let plain = crate::icons::custom_icon_to_svg_handle(
        &IconRole::WindowClose,
        r.icons.set,
        None,
        None,
        None,
    )
    .ok_or("Material has no close icon")?;
    let want: El<'_> = Button::icon_only(&r, ButtonKind::Flat, Icon::in_text_color(plain))?
        .on_press_maybe(Some(()))
        .into();
    let ours: El<'_> = close_button(&r, ())?.ok_or("no close button")?;
    let room = Size::new(100.0, 100.0);
    let (mut ours, mut want) = (Window::new(ours, room)?, Window::new(want, room)?);
    assert!(
        shot(&mut ours) == shot(&mut want),
        "the alpha is laid twice"
    );
    Ok(())
}

/// In a freedesktop theme that has both, the close button shows
/// `window-close-symbolic` in the text's colour at rest and `window-close`
/// in its own colours under the pointer; where the theme has only
/// `window-close`, that one at rest too, in the text's colour.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[test]
fn the_close_button_changes_its_icon_under_the_pointer() -> TestResult {
    use crate::icon_fixture::{self, Child};
    use iced_core::{Point, mouse};
    const NAME: &str = "widgets::boxes::tests::the_close_button_changes_its_icon_under_the_pointer";
    // The left half of the icon's box, black; the right half, red.
    const SYMBOLIC: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#232629" d="M0 0h8v16H0z"/></svg>"##;
    const COLOURED: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#ff0000" d="M8 0h8v16H8z"/></svg>"##;
    if icon_fixture::in_child() {
        let drawn = |theme: &'static str| -> Result<[[u8; 3]; 4], Box<dyn std::error::Error>> {
            let mut r = Model::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
            r.icons.theme = Some(theme.into());
            let button: El<'_> = close_button(&r, ())?.ok_or("no close button")?;
            let mut window = Window::new(button, Size::new(60.0, 60.0))?;
            let middle = Layout::new(&window.node).bounds().center();
            let over = mouse::Cursor::Available(Point::new(middle.x, middle.y));
            let start = iced_core::time::Instant::now();
            let mut pixels = Vec::new();
            for cursor in [mouse::Cursor::Unavailable, over] {
                for seconds in [0, 1] {
                    let now = start + iced_core::time::Duration::from_secs(seconds);
                    let _ = window.frame(now, cursor);
                }
                let shot = window.shot_under(1.0, cursor);
                for x in [middle.x - 4.0, middle.x + 4.0] {
                    pixels.push(window.pixel(&shot, 1.0, x as u32, middle.y as u32));
                }
            }
            match pixels.as_slice() {
                [Some(a), Some(b), Some(c), Some(d)] => Ok([*a, *b, *c, *d]),
                _ => Err("no pixels".into()),
            }
        };
        let red = [255, 0, 0];
        let dark = |pixel: [u8; 3]| pixel.iter().all(|c| *c < 80);
        let light = |pixel: [u8; 3]| pixel.iter().all(|c| *c > 150);
        let [left, right, over_left, over_right] = drawn("both")?;
        assert!(dark(left) && light(right), "at rest: {left:?}, {right:?}");
        assert!(light(over_left), "under the pointer: {over_left:?}");
        assert_eq!(over_right, red, "under the pointer");
        let [left, _, over_left, _] = drawn("one")?;
        assert!(light(left) && light(over_left), "{left:?}, {over_left:?}");
        return Ok(());
    }
    icon_fixture::run(NAME, Child::kde("both"), |icons| {
        let (symbolic, coloured) = (
            ("window-close-symbolic", SYMBOLIC),
            ("window-close", COLOURED),
        );
        icon_fixture::write_scalable_theme(icons, "both", &[symbolic, coloured])?;
        icon_fixture::write_scalable_theme(icons, "one", &[coloured])
    })?;
    Ok(())
}

/// The close button's and the dialog buttons' icons are looked up at the
/// display's pixels: in a theme resolved for a display of scale 1.5
/// (`ThemeContext::with_display_scale`) they come from the icon theme's
/// directory of 1.5 × their logical size, in one that tells no scale from
/// the directory of their logical size, as [`crate::window_scale`] draws
/// such a window at scale 1. The close icon of the logical size fills the
/// left half of its box, the one of the display's pixels the right half.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[test]
fn the_close_and_dialog_icons_are_looked_up_at_the_displays_pixels() -> TestResult {
    use crate::icon_fixture::{self, Child};
    use crate::widgets::dialog_button_icon;
    const NAME: &str =
        "widgets::boxes::tests::the_close_and_dialog_icons_are_looked_up_at_the_displays_pixels";
    const SCALE: f32 = 1.5;
    let theme = |scale: Option<f32>| {
        let context = match scale {
            Some(scale) => ThemeContext::light().with_display_scale(scale),
            None => ThemeContext::light(),
        };
        let mut r = Model::preset(Preset::KdeBreeze).resolve(&context);
        r.icons.theme = Some("sized".into());
        r
    };
    let sizes = |kind: ButtonKind| -> Result<(u32, u32), Box<dyn std::error::Error>> {
        let logical = kind.icon_size(&theme(None)).ok_or("no icon size")?;
        let physical = (f64::from(logical) * f64::from(SCALE)).round() as u32;
        assert_ne!(logical, physical);
        Ok((logical, physical))
    };
    let (flat, plain) = (sizes(ButtonKind::Flat)?, sizes(ButtonKind::Plain)?);
    let ok = |size: u32| {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M1 1h{size}v1H1z"/></svg>"#
        )
    };
    let half = |left: bool| {
        let x = if left { 0 } else { 8 };
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#232629" d="M{x} 0h8v16H{x}z"/></svg>"##
        )
    };
    if icon_fixture::in_child() {
        for (scale, (flat_at, plain_at)) in
            [(None, (flat.0, plain.0)), (Some(SCALE), (flat.1, plain.1))]
        {
            let r = theme(scale);
            let handle = dialog_button_icon(&r, true)?.ok_or("no dialog-ok")?;
            let iced_core::svg::Data::Bytes(bytes) = handle.data() else {
                return Err("the icon is not in memory".into());
            };
            assert_eq!(std::str::from_utf8(bytes)?, ok(plain_at), "{scale:?}");
            let button: El<'_> = close_button(&r, ())?.ok_or("no close button")?;
            let mut window = Window::new(button, Size::new(60.0, 60.0))?;
            let middle = Layout::new(&window.node).bounds().center();
            let shot = window.shot(1.0);
            let at = |dx: f32| window.pixel(&shot, 1.0, (middle.x + dx) as u32, middle.y as u32);
            let ink = |pixel: Option<[u8; 3]>| -> Result<u32, String> {
                let pixel = pixel.ok_or("no pixel")?;
                Ok(pixel.iter().map(|c| u32::from(*c)).sum())
            };
            // The half the icon fills is the darker one: its ink on the
            // button's light fill.
            let (left, right) = (ink(at(-4.0))?, ink(at(4.0))?);
            assert_ne!(left, right, "{scale:?}: both halves alike");
            assert_eq!(
                left < right,
                flat_at == flat.0,
                "{scale:?}: left {left}, right {right}"
            );
        }
        return Ok(());
    }
    let (ok_logical, ok_physical) = (ok(plain.0), ok(plain.1));
    let (close_logical, close_physical) = (half(true), half(false));
    icon_fixture::run(NAME, Child::kde("sized"), |icons| {
        let mut files: Vec<(u32, &str, &[u8])> = vec![
            (plain.0, "dialog-ok.svg", ok_logical.as_bytes()),
            (plain.1, "dialog-ok.svg", ok_physical.as_bytes()),
        ];
        for name in ["window-close-symbolic.svg", "window-close.svg"] {
            files.push((flat.0, name, close_logical.as_bytes()));
            files.push((flat.1, name, close_physical.as_bytes()));
        }
        icon_fixture::write_fixed_theme(icons, "sized", &files)
    })?;
    Ok(())
}

/// An icon size the display's scale takes out of the whole pixels 1 to
/// 65535 is reported as `context.display_scale`, not dropped to the
/// loader's own size: 16 at scale 0.02 (0.32) and at 5000 (80000); 16 at
/// 0.05 is 0.8, which rounds to 1, the least size there is. The close
/// button and the dialog buttons' icon report it too.
#[test]
fn an_icon_size_the_scale_takes_out_of_range_is_reported() -> TestResult {
    let theme = |scale: f32| {
        Model::preset(Preset::KdeBreeze).resolve(&ThemeContext::light().with_display_scale(scale))
    };
    let unmapped = Err(crate::Unmapped("context.display_scale"));
    assert_eq!(
        crate::icons::on_display(&theme(0.05), Some(16)),
        Ok(Some(1))
    );
    for scale in [0.02, 5000.0] {
        let r = theme(scale);
        assert_eq!(crate::icons::on_display(&r, Some(16)), unmapped, "{scale}");
        assert_eq!(crate::icons::on_display(&r, None), Ok(None), "{scale}");
    }
    let r = theme(0.001);
    let close: Mapped<Option<El<'_>>> = close_button(&r, ());
    assert_eq!(close.err(), unmapped.err());
    assert_eq!(
        crate::widgets::dialog_button_icon(&r, true).err(),
        unmapped.err()
    );
    Ok(())
}

/// A panel in [`dialog_middle`] stands at `Math.round((room − size) / 2)`
/// each way, the half rounded up, as Kirigami's dialog (K269: x 304.5 →
/// 305, 303.5 → 304; y 240.5 → 241): K255's 192 x 119 panel in windows of
/// 800 x 600, 801 x 601 and 799 x 599, under a
/// [`crate::widgets::window_scale`] of 1 and of 2, under kde-breeze, which
/// states Kirigami's placement (`layout.overlay_dialog_placement`); under
/// adwaita, which states none, at the exact half (x 304, 304.5 and 303.5;
/// y 240.5, 241 and 240).
#[test]
fn dialog_middle_rounds_the_half_up() -> TestResult {
    let kde = Model::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let adwaita = Model::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    assert_eq!(adwaita.layout.overlay_dialog_placement, None);
    for scale in [1.0, 2.0] {
        for (window, at, half) in [
            (Size::new(800.0, 600.0), (304.0, 241.0), (304.0, 240.5)),
            (Size::new(801.0, 601.0), (305.0, 241.0), (304.5, 241.0)),
            (Size::new(799.0, 599.0), (304.0, 240.0), (303.5, 240.0)),
        ] {
            for (r, want) in [(&kde, at), (&adwaita, half)] {
                let panel = Space::new().width(192.0).height(119.0);
                let middle = crate::widgets::window_scale(Some(scale), dialog_middle(r, panel));
                let window_box = Window::new(middle, window)?;
                let panel = Layout::new(&window_box.node)
                    .children()
                    .next()
                    .ok_or("no panel")?
                    .bounds();
                assert_eq!(
                    (panel.x, panel.y),
                    want,
                    "{window:?} at {scale}, {:?}",
                    r.layout.overlay_dialog_placement
                );
            }
        }
    }
    Ok(())
}

/// [`dialog_header`]'s title, 25 high beside a 34 high close button, stands
/// 5 below the row's top, the odd pixel above it (K269: y 13 in a header
/// padded 8), at its leading end; the button at the top, at the trailing
/// end; a button 25 high beside a title 34 high stands 4 down, the odd
/// pixel below it; from right to left the two change ends; at scales 1
/// and 2.
#[test]
fn dialog_headers_title_has_the_odd_pixel_above() -> TestResult {
    for scale in [1.0, 2.0] {
        for rtl in [false, true] {
            let mut r = Model::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
            if rtl {
                r.context.direction = native_theme::Direction::Rtl;
            }
            for (title, close, want) in [(25.0, 34.0, (5.0, 0.0)), (34.0, 25.0, (0.0, 4.0))] {
                let header = dialog_header(
                    &r,
                    Space::new().width(40.0).height(title),
                    Space::new().width(34.0).height(close),
                );
                let header: El<'_> = crate::widgets::window_scale(Some(scale), header);
                let window = Window::new(header, Size::new(200.0, 100.0))?;
                let row = Layout::new(&window.node);
                let mut parts = row.children().map(|part| part.bounds());
                let (Some(title), Some(close)) = (parts.next(), parts.next()) else {
                    return Err("no title and close button".into());
                };
                let what = format!("rtl {rtl} at {scale}");
                assert_eq!(row.bounds().height, 34.0, "{what}");
                assert_eq!((title.y, close.y), want, "{what}");
                let (title_x, close_x) = if rtl { (160.0, 0.0) } else { (0.0, 166.0) };
                assert_eq!((title.x, close.x), (title_x, close_x), "{what}");
            }
        }
    }
    Ok(())
}

/// Kirigami's title placement holds only where the theme states it
/// (`dialog.title_placement`): under adwaita, which states none, the title
/// 25 high beside the close button 34 high stands at the exact half, 4.5
/// down, and a header of parts 34.5 and 25 high is 34.5 high, its button
/// 4.75 down, not rounded to whole pixels; kde-breeze's, which states it,
/// stands 5 down.
#[test]
fn dialog_headers_title_is_kirigamis_only_where_stated() -> TestResult {
    for (preset, want) in [(Preset::Adwaita, 4.5), (Preset::KdeBreeze, 5.0)] {
        let r = Model::preset(preset).resolve(&ThemeContext::light());
        let header = dialog_header(
            &r,
            Space::new().width(40.0).height(25.0),
            Space::new().width(34.0).height(34.0),
        );
        let window = Window::new(header, Size::new(200.0, 100.0))?;
        let title = Layout::new(&window.node)
            .children()
            .next()
            .ok_or("no title")?
            .bounds();
        assert_eq!(title.y, want, "{preset:?}");
    }
    // K754 (review 45, M1): a title 25.5 high beside 34 stands 4 down under
    // kde-breeze, r(8.5 / 2), not ceil(8.5 / 2) = 5; 4.25 under adwaita.
    for (preset, want) in [(Preset::Adwaita, 4.25), (Preset::KdeBreeze, 4.0)] {
        let r = Model::preset(preset).resolve(&ThemeContext::light());
        let header = dialog_header(
            &r,
            Space::new().width(40.0).height(25.5),
            Space::new().width(34.0).height(34.0),
        );
        let window = Window::new(header, Size::new(200.0, 100.0))?;
        let title = Layout::new(&window.node)
            .children()
            .next()
            .ok_or("no title")?
            .bounds();
        assert_eq!(title.y, want, "{preset:?}: 25.5 high");
    }
    let r = Model::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let header = dialog_header(
        &r,
        Space::new().width(40.0).height(34.5),
        Space::new().width(34.0).height(25.0),
    );
    let window = Window::new(header, Size::new(200.0, 100.0))?;
    let row = Layout::new(&window.node);
    let close = row.children().nth(1).ok_or("no close button")?.bounds();
    assert_eq!((row.bounds().height, close.y), (34.5, 4.75));
    Ok(())
}

/// [`dialog_header`] keeps `dialog.title_close_gap` (kde-breeze 4, K833),
/// else `layout.widget_gap`, between the title and the close button, as
/// [`super::super::Dialog`] does: a title that fills its room ends that
/// far before the button, both ways; where the header takes its width from
/// its parts, it is the title's, the gap and the button's; and its height
/// is a whole pixel, the higher part's rounded up.
#[test]
fn dialog_header_keeps_the_gap_and_whole_pixels() -> TestResult {
    for (rtl, stated) in [(false, true), (true, true), (false, false)] {
        let mut r = Model::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        if rtl {
            r.context.direction = native_theme::Direction::Rtl;
        }
        assert_eq!(r.dialog.title_close_gap, Some(4.0));
        if !stated {
            r.dialog.title_close_gap = None;
        }
        let gap = if stated {
            4.0
        } else {
            r.layout.widget_gap.ok_or("no widget gap")?
        };
        assert!(gap > 0.0, "a gap to see");
        let what = format!("rtl {rtl}, stated {stated}");
        let header = dialog_header(
            &r,
            Space::new().width(Length::Fill).height(25.0),
            Space::new().width(34.0).height(34.0),
        );
        let window = Window::new(header, Size::new(200.0, 100.0))?;
        let row = Layout::new(&window.node);
        let mut parts = row.children().map(|part| part.bounds());
        let (Some(title), Some(close)) = (parts.next(), parts.next()) else {
            return Err("no title and close button".into());
        };
        assert_eq!(title.width, 200.0 - 34.0 - gap, "{what}: the title's room");
        let between = if rtl {
            title.x - (close.x + close.width)
        } else {
            close.x - (title.x + title.width)
        };
        assert_eq!(between, gap, "{what}: between");
        let header = dialog_header(
            &r,
            Space::new().width(40.0).height(34.5),
            Space::new().width(34.0).height(25.0),
        );
        let shrunk = iced_widget::container(header).width(Length::Shrink);
        let window = Window::new(shrunk.into(), Size::new(200.0, 100.0))?;
        let row = Layout::new(&window.node)
            .children()
            .next()
            .ok_or("no header")?
            .bounds();
        assert_eq!(row.width, 40.0 + gap + 34.0, "{what}: the width");
        assert_eq!(row.height, 35.0, "{what}: the height");
    }
    Ok(())
}
