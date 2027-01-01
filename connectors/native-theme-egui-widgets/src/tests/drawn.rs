//! The widgets on the 0.8.0 model drawn under patched themes: the branches no preset reaches,
//! each widget's stated value drawn as stated and an unstated one as egui's own (spec §10,
//! rules 0, 2 and 4).

use super::*;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// `preset` with `patch` laid over it, resolved light.
fn patched(preset: Preset, patch: &str) -> Result<Resolved, Box<dyn std::error::Error>> {
    let patch = native_theme_egui::native_theme::ThemePatch::from_toml(patch)?;
    Ok(NtTheme::preset(preset)
        .with_patch(patch)
        .resolve(&ThemeContext::light()))
}

/// A context drawn light with the atlas of `preset` and `patch` installed, with no font plan.
fn patched_installed(
    preset: Preset,
    patch: &str,
) -> Result<egui::Context, Box<dyn std::error::Error>> {
    let patch = native_theme_egui::native_theme::ThemePatch::from_toml(patch)?;
    let theme = NtTheme::preset(preset).with_patch(patch);
    let [light, light_inactive, dark, dark_inactive] = [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|ctx| theme.resolve(&ctx));
    let ctx = egui::Context::default();
    ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive)
        .build()?
        .install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    Ok(ctx)
}

type Resolved = native_theme_egui::native_theme::ResolvedTheme;

/// The switch's parts and shapes, drawn off, enabled, in the second of two passes.
fn drawn_switch(ctx: &egui::Context) -> (Parts, Vec<egui::Shape>) {
    let add = |ui: &mut egui::Ui| ui.add(Switch::new(&mut false).label("Wi-Fi"));
    let _ = response(ctx, at(1.0), add);
    let (out, r) = response(ctx, at(1.0), add);
    (Parts::of(&r).unwrap_or_default(), flat(&out.shapes))
}

/// The rectangle painted at `rect`.
fn painted_rect(shapes: &[egui::Shape], rect: egui::Rect) -> Option<egui::epaint::RectShape> {
    shapes.iter().find_map(|s| match s {
        egui::Shape::Rect(r) if r.rect == rect => Some(r.clone()),
        _ => None,
    })
}

/// A track stroke stated as none is no outline (spec §10, rule 2), where material-3's states
/// one; a fill stated as none is transparent.
#[test]
fn a_switch_track_stated_as_none_has_no_outline_and_no_fill() -> TestResult {
    use crate::switch::Look;
    let stock = Look::of(&patched(Preset::Material3, "")?).ok_or("stock material-3")?;
    assert!(stock.lines.at(false).0.is_some(), "{stock:?}");
    let none =
        "[[widgets.switch.rules]]\nstates = []\ntrack.stroke = \"none\"\ntrack.fill = \"none\"\n";
    let look = Look::of(&patched(Preset::Material3, none)?).ok_or("patched material-3")?;
    assert_eq!(look.lines.at(false).0, None);
    assert_eq!(look.unchecked_background, egui::Color32::TRANSPARENT);
    let (parts, shapes) = drawn_switch(&patched_installed(Preset::Material3, none)?);
    let track = parts.get("track").ok_or("no track")?;
    let painted = painted_rect(&shapes, track);
    assert!(
        painted
            .as_ref()
            .is_none_or(|r| r.fill.a() == 0 && r.stroke.is_empty()),
        "{painted:?}"
    );
    Ok(())
}

/// `switch.label_gap`, here a gap kde-breeze does not state, puts the label that far after the
/// track; the label is lettered in `switch.label`'s colour where stated.
#[test]
fn a_switch_label_is_at_the_stated_gap_in_the_stated_colour() -> TestResult {
    let (parts, _) = drawn_switch(&patched_installed(Preset::KdeBreeze, "")?);
    let own = parts.get("label").ok_or("no label")?.left()
        - parts.get("track").ok_or("no track")?.right();
    let patch = "[widgets.switch]\nlabel_gap = 23.0\n\n[[widgets.switch.rules]]\nstates = []\nlabel.color = \"#ff00ff\"\n";
    let (parts, shapes) = drawn_switch(&patched_installed(Preset::KdeBreeze, patch)?);
    let (label, track) = (
        parts.get("label").ok_or("no label")?,
        parts.get("track").ok_or("no track")?,
    );
    assert!(
        own != 23.0,
        "egui's own gap is the stated one: the test proves nothing"
    );
    assert_eq!(label.left() - track.right(), 23.0);
    let text = shapes
        .iter()
        .find_map(|s| match s {
            egui::Shape::Text(t) => Some(t.fallback_color),
            _ => None,
        })
        .ok_or("no label drawn")?;
    assert_eq!(text, egui::Color32::from_rgb(255, 0, 255));
    Ok(())
}

/// The first text drawn: its position and the colour it is lettered in.
fn drawn_text(shapes: &[egui::Shape]) -> Option<(egui::Pos2, egui::Color32)> {
    shapes.iter().find_map(|s| match s {
        egui::Shape::Text(t) => Some((t.pos, t.fallback_color)),
        _ => None,
    })
}

/// `switch.label_side` stated `Leading`, here on kde-breeze, which states `Trailing`, puts the
/// label before the track, `switch.label_gap` before it, and the label is drawn where its part
/// is recorded.
#[test]
fn a_leading_switch_label_lies_before_the_track() -> TestResult {
    use crate::switch::Geometry;
    let stock = Geometry::of(&patched(Preset::KdeBreeze, "")?).ok_or("no geometry")?;
    assert!(!stock.leading, "kde-breeze leads: the test proves nothing");
    let gap = stock.label_gap.ok_or("kde-breeze states no label gap")?;
    let patch = "[widgets.switch]\nlabel_side = \"leading\"\n";
    let g = Geometry::of(&patched(Preset::KdeBreeze, patch)?).ok_or("no geometry")?;
    assert!(g.leading, "{g:?}");
    let (parts, shapes) = drawn_switch(&patched_installed(Preset::KdeBreeze, patch)?);
    let (label, track) = (
        parts.get("label").ok_or("no label")?,
        parts.get("track").ok_or("no track")?,
    );
    assert!(
        (track.left() - label.right() - gap).abs() < 1e-3,
        "{label:?} {track:?}"
    );
    let (pos, _) = drawn_text(&shapes).ok_or("no label drawn")?;
    assert!((pos - label.min).length() < 1e-3, "{pos:?} {label:?}");
    Ok(())
}

/// The switch's parts, shapes and rect, drawn off, enabled, filling `width` (a
/// `centered_and_justified` layout), in the second of two passes.
fn drawn_switch_in(ctx: &egui::Context, width: f32) -> (Parts, Vec<egui::Shape>, egui::Rect) {
    let add = |ui: &mut egui::Ui| {
        let size = egui::vec2(width, ui.spacing().interact_size.y);
        let layout = egui::Layout::centered_and_justified(egui::Direction::TopDown);
        ui.allocate_ui_with_layout(size, layout, |ui| {
            ui.add(Switch::new(&mut false).label("Wi-Fi"))
        })
        .inner
    };
    let _ = response(ctx, at(1.0), add);
    let (out, r) = response(ctx, at(1.0), add);
    (Parts::of(&r).unwrap_or_default(), flat(&out.shapes), r.rect)
}

/// `switch.label_gap_stretches` stated `true`, here on kde-breeze, which states `false`, puts
/// the width a switch laid out wider than its content has left over between the label and the
/// track, the two at the ends of the row (egui grows the gap by whole points, so the far one
/// within a point of the end); laid out no wider, the two keep the stated gap. With the label
/// leading the label lies at the row's start and the track at its end.
#[test]
fn a_stretching_switch_gap_puts_the_label_and_the_track_at_the_ends() -> TestResult {
    use crate::switch::Geometry;
    let stock = Geometry::of(&patched(Preset::KdeBreeze, "")?).ok_or("no geometry")?;
    assert!(
        !stock.stretches,
        "kde-breeze stretches: the test proves nothing"
    );
    let gap = stock.label_gap.ok_or("kde-breeze states no label gap")?;
    let width = 400.0;
    let (parts, _, rect) = drawn_switch_in(&patched_installed(Preset::KdeBreeze, "")?, width);
    assert_eq!(rect.width(), width, "the switch is not laid out wider");
    let label = parts.get("label").ok_or("no label")?;
    assert!(
        rect.right() - label.right() >= 1.0,
        "the label lies at the end unstretched: the test proves nothing"
    );
    let patch = "[widgets.switch]\nlabel_gap_stretches = true\n";
    let g = Geometry::of(&patched(Preset::KdeBreeze, patch)?).ok_or("no geometry")?;
    assert!(g.stretches, "{g:?}");
    let ctx = patched_installed(Preset::KdeBreeze, patch)?;
    let (parts, shapes, rect) = drawn_switch_in(&ctx, width);
    let (label, track) = (
        parts.get("label").ok_or("no label")?,
        parts.get("track").ok_or("no track")?,
    );
    assert!(
        (track.left() - rect.left()).abs() < 1e-3,
        "{track:?} {rect:?}"
    );
    let short = rect.right() - label.right();
    assert!((-1e-3..1.0).contains(&short), "{label:?} {rect:?}");
    let (pos, _) = drawn_text(&shapes).ok_or("no label drawn")?;
    assert!((pos - label.min).length() < 1e-3, "{pos:?} {label:?}");
    let (parts, _) = drawn_switch(&ctx);
    let (label, track) = (
        parts.get("label").ok_or("no label")?,
        parts.get("track").ok_or("no track")?,
    );
    assert!(
        (label.left() - track.right() - gap).abs() < 1e-3,
        "{label:?} {track:?}"
    );
    let both = "[widgets.switch]\nlabel_gap_stretches = true\nlabel_side = \"leading\"\n";
    let (parts, shapes, rect) =
        drawn_switch_in(&patched_installed(Preset::KdeBreeze, both)?, width);
    let (label, track) = (
        parts.get("label").ok_or("no label")?,
        parts.get("track").ok_or("no track")?,
    );
    assert!(
        (label.left() - rect.left()).abs() < 1e-3,
        "{label:?} {rect:?}"
    );
    let short = rect.right() - track.right();
    assert!((-1e-3..1.0).contains(&short), "{track:?} {rect:?}");
    let (pos, _) = drawn_text(&shapes).ok_or("no label drawn")?;
    assert!((pos - label.min).length() < 1e-3, "{pos:?} {label:?}");
    Ok(())
}

/// `switch.show_state_glyphs` stated `true` under a theme that states neither mark, as
/// kde-breeze, draws nothing and is no note: there is no mark to draw.
#[test]
fn a_switch_with_no_marks_stated_draws_none() -> TestResult {
    let patch = "[widgets.switch]\nshow_state_glyphs = true\n";
    assert_eq!(
        crate::fills_unmapped(&patched(Preset::KdeBreeze, patch)?),
        crate::fills_unmapped(&patched(Preset::KdeBreeze, "")?)
    );
    let (_, stock) = drawn_switch(&patched_installed(Preset::KdeBreeze, "")?);
    let (_, glyphs) = drawn_switch(&patched_installed(Preset::KdeBreeze, patch)?);
    assert_eq!(stock, glyphs);
    Ok(())
}

/// A fill a widget reads that the theme states as layers that are all gradients has no single
/// colour for egui to paint: the widget draws egui's own there, as for a fill the theme leaves
/// unstated, and [`crate::fills_unmapped`] reports it at its home (spec §10, rule 4); a
/// switch whose checked track fill is one is egui's own `Checkbox`. The radio's homes are each
/// of its indicator's and dot's at rest, hovered and pressed, checked or not, and disabled, a
/// rule for each state laying the gradients there; the links' are the container's at rest and
/// hovered, the segmented control's its hovered segment's.
#[test]
fn a_widgets_all_gradient_fill_is_reported_at_its_home() -> TestResult {
    use native_theme_egui::Note;
    use native_theme_egui::native_theme::{
        Color, GradientStop, LinkRule, Paint, PaintLayer, PartPatch, RadioRule,
        SegmentedControlRule, SliderRule, SwitchRule, ThemePatch, WidgetState,
    };
    let gradient = Paint::layers(vec![PaintLayer::RadialGradient {
        center: [0.5, 0.5],
        radius: 0.5,
        stops: std::sync::Arc::from(vec![
            GradientStop {
                offset: 0.0,
                color: Color::new(0.1, 0.2, 0.9, 1.0),
            },
            GradientStop {
                offset: 1.0,
                color: Color::TRANSPARENT,
            },
        ]),
        blend: Default::default(),
    }]);
    let fill = PartPatch::new().fill(gradient);
    let (hover, press, on, off) = (
        WidgetState::HOVER,
        WidgetState::PRESSED,
        WidgetState::CHECKED,
        WidgetState::DISABLED,
    );
    let mut patch = ThemePatch::new()
        .switch(SwitchRule::new().states(on).track(fill.clone()))
        .slider(SliderRule::new().thumb(fill.clone()))
        .link(LinkRule::new().container(fill.clone()))
        .link(LinkRule::new().states(hover).container(fill.clone()))
        .segmented_control(
            SegmentedControlRule::new()
                .states(hover)
                .segment(fill.clone()),
        )
        .radio(RadioRule::new().indicator(fill.clone()).dot(fill.clone()));
    for state in [hover, press, on, hover | on, press | on, off, off | on] {
        patch = patch.radio(
            RadioRule::new()
                .states(state)
                .indicator(fill.clone())
                .dot(fill.clone()),
        );
    }
    let stock = NtTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let theme = NtTheme::preset(Preset::KdeBreeze).with_patch(patch);
    let r = theme.resolve(&ThemeContext::light());
    assert!(crate::switch::Look::of(&stock).is_some());
    assert_eq!(crate::switch::Look::of(&r), None);
    assert!(crate::slider::Look::of(&stock).thumb_color.is_some());
    assert_eq!(crate::slider::Look::of(&r).thumb_color, None);
    assert_eq!(crate::fills_unmapped(&stock), Vec::new());
    let mut notes = crate::fills_unmapped(&r);
    // the radio's circle and dot are its scope's cells', the atlas's to report
    let atlas = super::atlas_of(&theme, |ctx| ctx);
    notes.extend(atlas.notes().iter().cloned());
    for home in [
        "switch.track(CHECKED).fill",
        "slider.thumb(NONE).fill",
        "link.container(NONE).fill",
        "link.container(HOVER).fill",
        "segmented_control.segment(HOVER).fill",
        "radio.indicator(NONE).fill",
        "radio.indicator(HOVER).fill",
        "radio.indicator(PRESSED).fill",
        "radio.indicator(CHECKED).fill",
        "radio.indicator(HOVER|CHECKED).fill",
        "radio.indicator(PRESSED|CHECKED).fill",
        "radio.indicator(DISABLED).fill",
        "radio.indicator(DISABLED|CHECKED).fill",
        "radio.dot(CHECKED).fill",
        "radio.dot(HOVER|CHECKED).fill",
        "radio.dot(PRESSED|CHECKED).fill",
        "radio.dot(DISABLED|CHECKED).fill",
    ] {
        assert!(notes.contains(&Note::unmapped(home)), "{home}: {notes:?}");
    }
    Ok(())
}

/// No bundled preset, light or dark, in an active or an inactive window, states a fill the
/// crate's widgets read in a form egui cannot paint: where one did, the widget would draw
/// egui's own with only [`crate::fills_unmapped`]'s note naming the home.
#[test]
fn no_bundled_preset_leaves_a_widgets_fill_unmapped() {
    let mut unmapped = Vec::new();
    for preset in Preset::ALL {
        for (scheme, ctx) in [
            ("light", ThemeContext::light()),
            ("dark", ThemeContext::dark()),
        ] {
            for active in [true, false] {
                let r = NtTheme::preset(*preset).resolve(&ctx.clone().with_window_active(active));
                for note in crate::fills_unmapped(&r) {
                    unmapped.push(format!("{preset:?} {scheme}, active {active}: {note:?}"));
                }
            }
        }
    }
    assert!(unmapped.is_empty(), "{unmapped:#?}");
}

/// A hovered and a pressed switch letter the label in `switch.label(HOVER)`'s and
/// `switch.label(PRESSED)`'s colour where a rule for the state states one, here colours
/// kde-breeze does not state; at rest it keeps its own.
#[test]
fn a_hovered_and_a_pressed_switch_label_take_their_state_colours() -> TestResult {
    use crate::switch::Look;
    let (red, blue) = (
        egui::Color32::from_rgb(255, 0, 0),
        egui::Color32::from_rgb(0, 0, 255),
    );
    let stock = Look::of(&patched(Preset::KdeBreeze, "")?).ok_or("no look")?;
    for stated in [stock.hover_text, stock.pressed_text] {
        assert!(
            stated.is_none_or(|c| c != red && c != blue),
            "kde-breeze states the patched colours: the test proves nothing"
        );
    }
    let patch = "[[widgets.switch.rules]]\nstates = [\"hover\"]\nlabel.color = \"#ff0000\"\n\n\
                 [[widgets.switch.rules]]\nstates = [\"pressed\"]\nlabel.color = \"#0000ff\"\n";
    let look = Look::of(&patched(Preset::KdeBreeze, patch)?).ok_or("no look")?;
    assert_eq!(
        (look.hover_text, look.pressed_text),
        (Some(red), Some(blue))
    );
    let ctx = patched_installed(Preset::KdeBreeze, patch)?;
    let add = |ui: &mut egui::Ui| ui.add(Switch::new(&mut false).label("Wi-Fi"));
    let (parts, shapes) = drawn_switch(&ctx);
    let (_, rest) = drawn_text(&shapes).ok_or("no label drawn")?;
    assert!(rest != red && rest != blue, "{rest:?}");
    let centre = parts.get("track").ok_or("no track")?.center();
    let hover = egui::RawInput {
        events: vec![egui::Event::PointerMoved(centre)],
        ..at(1.0)
    };
    let _ = response(&ctx, hover, add);
    let (out, r) = response(&ctx, at(1.0), add);
    assert!(r.hovered(), "the switch is not hovered");
    assert_eq!(drawn_text(&flat(&out.shapes)).map(|(_, c)| c), Some(red));
    let press = egui::RawInput {
        time: Some(1.0),
        ..pointer(centre, true)
    };
    let _ = response(&ctx, press, add);
    let (out, r) = response(&ctx, at(1.0), add);
    assert!(r.is_pointer_button_down_on(), "the switch is not pressed");
    assert_eq!(drawn_text(&flat(&out.shapes)).map(|(_, c)| c), Some(blue));
    Ok(())
}

/// An on switch letters the label in `switch.label(CHECKED)`'s colour where a rule for `CHECKED`
/// states one, hovered in `switch.label(HOVER|CHECKED)`'s where a rule for `HOVER` with
/// `CHECKED` states one (the query at `HOVER|CHECKED` asking `HOVER`, spec §2, `from_state`),
/// and disabled in `switch.label(DISABLED|CHECKED)`'s alike, here colours kde-breeze does not
/// state; an off switch keeps its own label.
#[test]
fn an_on_switch_label_takes_its_checked_colours() -> TestResult {
    use crate::switch::Look;
    let (green, red, blue) = (
        egui::Color32::from_rgb(0, 255, 0),
        egui::Color32::from_rgb(255, 0, 0),
        egui::Color32::from_rgb(0, 0, 255),
    );
    let stock = Look::of(&patched(Preset::KdeBreeze, "")?).ok_or("no look")?;
    for stated in [
        stock.text,
        stock.checked_text,
        stock.checked_hover_text,
        stock.checked_disabled_text,
    ] {
        assert!(
            stated.is_none_or(|c| c != green && c != red && c != blue),
            "kde-breeze states the patched colours: the test proves nothing"
        );
    }
    let patch = "[[widgets.switch.rules]]\nstates = [\"checked\"]\nlabel.color = \"#00ff00\"\n\n\
                 [[widgets.switch.rules]]\nstates = [\"hover\", \"checked\"]\nlabel.color = \"#ff0000\"\n\n\
                 [[widgets.switch.rules]]\nstates = [\"disabled\", \"checked\"]\nlabel.color = \"#0000ff\"\n";
    let look = Look::of(&patched(Preset::KdeBreeze, patch)?).ok_or("no look")?;
    assert_eq!(
        (
            look.checked_text,
            look.checked_hover_text,
            look.checked_disabled_text
        ),
        (Some(green), Some(red), Some(blue))
    );
    assert_eq!(
        (look.text, look.hover_text, look.disabled_text),
        (stock.text, stock.hover_text, stock.disabled_text),
        "the off switch's labels"
    );
    let ctx = patched_installed(Preset::KdeBreeze, patch)?;
    let (_, shapes) = drawn_switch(&ctx);
    let (_, off) = drawn_text(&shapes).ok_or("no label drawn")?;
    assert!(off != green && off != red, "{off:?}");
    let add = |ui: &mut egui::Ui| ui.add(Switch::new(&mut true).label("Wi-Fi"));
    let _ = response(&ctx, at(1.0), add);
    let (out, r) = response(&ctx, at(1.0), add);
    assert_eq!(drawn_text(&flat(&out.shapes)).map(|(_, c)| c), Some(green));
    let centre = Parts::of(&r)
        .unwrap_or_default()
        .get("track")
        .ok_or("no track")?
        .center();
    let hover = egui::RawInput {
        events: vec![egui::Event::PointerMoved(centre)],
        ..at(1.0)
    };
    let _ = response(&ctx, hover, add);
    let (out, r) = response(&ctx, at(1.0), add);
    assert!(r.hovered(), "the switch is not hovered");
    assert_eq!(drawn_text(&flat(&out.shapes)).map(|(_, c)| c), Some(red));
    Ok(())
}

/// A hovered switch whose label no rule states for `HOVER` letters it in egui's own hovered
/// label colour, its scope's `widgets.hovered.fg_stroke` (spec §10, rule 0), as egui's
/// `Checkbox` letters an uncoloured label, not in its rest colour; here on ios-13, which states
/// no hovered switch label.
#[test]
fn an_unstated_hovered_switch_label_is_egui_s_own() -> TestResult {
    use crate::switch::Look;
    let look = Look::of(&patched(Preset::Ios13, "")?).ok_or("no look")?;
    assert_eq!(
        look.hover_text, None,
        "ios-13 states a hovered switch label"
    );
    let ctx = patched_installed(Preset::Ios13, "")?;
    let mut own = None;
    let _ = response(&ctx, at(1.0), |ui| {
        ui.native_scope(Role::Switch, RoleVariant::Normal, |ui| {
            own = Some(ui.visuals().widgets.hovered.text_color());
            ui.label("")
        })
        .inner
    });
    let own = own.ok_or("the scope was not shown")?;
    let add = |ui: &mut egui::Ui| ui.add(Switch::new(&mut false).label("Wi-Fi"));
    let (parts, shapes) = drawn_switch(&ctx);
    let (_, rest) = drawn_text(&shapes).ok_or("no label drawn")?;
    assert_ne!(
        rest, own,
        "the label at rest is egui's hovered colour: the test proves nothing"
    );
    let centre = parts.get("track").ok_or("no track")?.center();
    let hover = egui::RawInput {
        events: vec![egui::Event::PointerMoved(centre)],
        ..at(1.0)
    };
    let _ = response(&ctx, hover, add);
    let (out, r) = response(&ctx, at(1.0), add);
    assert!(r.hovered(), "the switch is not hovered");
    assert_eq!(drawn_text(&flat(&out.shapes)).map(|(_, c)| c), Some(own));
    Ok(())
}

/// A pressed switch whose label no rule states for `PRESSED` letters it in egui's own pressed
/// label colour, its scope's `widgets.active.fg_stroke` (spec §10, rule 0), as egui's
/// `Checkbox` letters an uncoloured label, not in its rest colour; here on ios-13, which states
/// no pressed switch label, its label at rest patched red, as its own is egui's pressed colour.
#[test]
fn an_unstated_pressed_switch_label_is_egui_s_own() -> TestResult {
    use crate::switch::Look;
    let red = egui::Color32::from_rgb(255, 0, 0);
    let patch = "[[widgets.switch.rules]]\nlabel.color = \"#ff0000\"\n";
    let look = Look::of(&patched(Preset::Ios13, patch)?).ok_or("no look")?;
    assert_eq!(
        (look.text, look.pressed_text),
        (Some(red), None),
        "the patched ios-13's rest and pressed switch labels"
    );
    let ctx = patched_installed(Preset::Ios13, patch)?;
    let mut own = None;
    let _ = response(&ctx, at(1.0), |ui| {
        ui.native_scope(Role::Switch, RoleVariant::Normal, |ui| {
            own = Some(ui.visuals().widgets.active.text_color());
            ui.label("")
        })
        .inner
    });
    let own = own.ok_or("the scope was not shown")?;
    let add = |ui: &mut egui::Ui| ui.add(Switch::new(&mut false).label("Wi-Fi"));
    let (parts, shapes) = drawn_switch(&ctx);
    let (_, rest) = drawn_text(&shapes).ok_or("no label drawn")?;
    assert_ne!(
        rest, own,
        "the label at rest is egui's pressed colour: the test proves nothing"
    );
    let centre = parts.get("track").ok_or("no track")?.center();
    let press = egui::RawInput {
        time: Some(1.0),
        ..pointer(centre, true)
    };
    let _ = response(&ctx, press, add);
    let (out, r) = response(&ctx, at(1.0), add);
    assert!(r.is_pointer_button_down_on(), "the switch is not pressed");
    assert_eq!(drawn_text(&flat(&out.shapes)).map(|(_, c)| c), Some(own));
    Ok(())
}

/// `switch.label(NONE).size_px` letters the label at that size in egui's `Proportional` family,
/// as the connector's role fonts are, here a size kde-breeze does not state; where it is
/// unstated the size is egui's own, read of an unstated size directly, as every platform preset
/// states one ([`Geometry::label_size`]); a size that is not positive sends the switch to egui's
/// own counterpart.
#[test]
fn a_switch_label_takes_its_stated_size() -> TestResult {
    use crate::switch::Geometry;
    let font = |shapes: &[egui::Shape]| {
        shapes.iter().find_map(|s| match s {
            egui::Shape::Text(t) => t
                .galley
                .job
                .sections
                .first()
                .map(|section| section.format.font_id.clone()),
            _ => None,
        })
    };
    assert_eq!(Geometry::label_size(None), Some(None));
    let stock = Geometry::of(&patched(Preset::KdeBreeze, "")?).ok_or("no geometry")?;
    assert!(
        stock.label_size.is_some_and(|size| size != 31.0),
        "{stock:?}"
    );
    let (_, shapes) = drawn_switch(&patched_installed(Preset::KdeBreeze, "")?);
    let own = font(&shapes).ok_or("no label drawn")?;
    assert!(
        own.size != 31.0,
        "egui's own size is the stated one: the test proves nothing"
    );
    let patch = "[[widgets.switch.rules]]\nstates = []\nlabel.size_px = 31.0\n";
    let g = Geometry::of(&patched(Preset::KdeBreeze, patch)?).ok_or("no geometry")?;
    assert_eq!(g.label_size, Some(31.0));
    let (parts, shapes) = drawn_switch(&patched_installed(Preset::KdeBreeze, patch)?);
    assert_eq!(
        font(&shapes).ok_or("no label drawn")?,
        egui::FontId::proportional(31.0)
    );
    let label = parts.get("label").ok_or("no label")?;
    assert!(label.height() >= 31.0, "{label:?}");
    let zero = "[[widgets.switch.rules]]\nstates = []\nlabel.size_px = 0.0\n";
    assert_eq!(Geometry::of(&patched(Preset::KdeBreeze, zero)?), None);
    Ok(())
}

/// A switch label whose colours the theme leaves unstated is lettered in the body text's at rest
/// and in the theme's disabled text disabled, a stated one in its own; read of unstated colours
/// directly, as every platform preset states the label's colour at rest and disabled
/// ([`Look::label_colors`]); a stated colour is drawn on a preset at rest in
/// `a_switch_label_is_at_the_stated_gap_in_the_stated_colour`.
///
/// [`Look::label_colors`]: crate::switch::Look::label_colors
#[test]
fn an_unstated_switch_label_is_lettered_in_the_body_and_the_disabled_text() {
    use crate::switch::Look;
    let [stated, stated_disabled, body, disabled] = [
        egui::Color32::from_rgb(255, 0, 0),
        egui::Color32::from_rgb(0, 255, 0),
        egui::Color32::from_rgb(0, 0, 255),
        egui::Color32::from_rgb(255, 255, 0),
    ];
    assert_eq!(
        Look::label_colors(None, None, Some(body), disabled),
        (Some(body), disabled)
    );
    assert_eq!(
        Look::label_colors(None, None, None, disabled),
        (None, disabled)
    );
    assert_eq!(
        Look::label_colors(Some(stated), Some(stated_disabled), Some(body), disabled),
        (Some(stated), stated_disabled)
    );
}

/// A checked switch reads its own states: a disabled checked track and thumb at
/// `DISABLED|CHECKED`, from a rule for that state alone, and a checked thumb's outline at
/// `thumb(CHECKED)`, drawn so.
#[test]
fn a_checked_switch_reads_its_checked_disabled_and_outlined_thumb() -> TestResult {
    use crate::switch::{Geometry, Look};
    let (red, green, blue) = (
        egui::Color32::from_rgb(255, 0, 0),
        egui::Color32::from_rgb(0, 255, 0),
        egui::Color32::from_rgb(0, 0, 255),
    );
    let patch = "[[widgets.switch.rules]]\nstates = [\"disabled\", \"checked\"]\n\
                 track.fill = \"#0000ff\"\nthumb.fill = \"#ff0000\"\n\n\
                 [[widgets.switch.rules]]\nstates = [\"checked\"]\n\
                 thumb.stroke = { width = 2.0, color = \"#00ff00\" }\n";
    let r = patched(Preset::KdeBreeze, patch)?;
    let look = Look::of(&r).ok_or("no look")?;
    assert_eq!(look.disabled_checked_background, Some(blue));
    assert_eq!(look.disabled_checked_thumb_color, Some(red));
    assert!(look.disabled_thumb_color != Some(red), "{look:?}");
    assert_eq!(look.lines.at(true).1, Some(green));
    assert!(look.lines.at(false).1 != Some(green), "{look:?}");
    let g = Geometry::of(&r).ok_or("no geometry")?;
    assert_eq!(g.checked_thumb_border, Some(2.0));
    let ctx = patched_installed(Preset::KdeBreeze, patch)?;
    let add = |ui: &mut egui::Ui| ui.add(Switch::new(&mut true));
    let _ = response(&ctx, at(1.0), add);
    let (out, _) = response(&ctx, at(1.0), add);
    let thumb = circles(&out).into_iter().next().ok_or("no thumb drawn")?;
    assert_eq!(
        thumb.stroke,
        egui::Stroke::new(2.0, egui::Color32::from_rgb(0, 255, 0))
    );
    Ok(())
}

/// The thumb's edge stands `switch.thumb_inset` from the track's end where the theme states it
/// (kde-breeze, K830: 0, flush), on at the trailing end; a patch's 3 moves it 3 in.
#[test]
fn a_switch_thumb_stands_at_its_stated_inset() -> TestResult {
    use crate::switch::Geometry;
    for inset in [None, Some(3.0_f32)] {
        let patch = inset.map_or(String::new(), |inset| {
            format!("[widgets.switch]\nthumb_inset = {inset}\n")
        });
        let r = patched(Preset::KdeBreeze, &patch)?;
        let stated = r.switch.thumb_inset.ok_or("kde-breeze states the inset")?;
        let g = Geometry::of(&r).ok_or("no geometry")?;
        let ctx = patched_installed(Preset::KdeBreeze, &patch)?;
        let add = |ui: &mut egui::Ui| ui.add(Switch::new(&mut true));
        let _ = response(&ctx, at(1.0), add);
        let (out, shown) = response(&ctx, at(1.0), add);
        let track = Parts::of(&shown)
            .unwrap_or_default()
            .get("track")
            .ok_or("no track")?;
        let thumb = circles(&out).into_iter().next().ok_or("no thumb drawn")?;
        let want = track.right() - stated - 0.5 * g.thumb;
        assert!(
            (thumb.center.x - want).abs() <= 0.5,
            "{inset:?}: the thumb's centre at {}, not {want}",
            thumb.center.x
        );
    }
    Ok(())
}

/// A hovered track's stated fill is the whole fill it shows, taken as it is (spec §6, step 2),
/// not laid over its rest fill: windows-11's hovered on track is WinUI's
/// AccentFillColorSecondary, the accent at 0.9 opacity, `#0067c0e6` in light
/// (the table of homes, native-theme/tests/next_homes.toml until the 0.8.0 cut, row
/// `switch.hover_checked_background`).
#[test]
fn a_hovered_switch_track_is_its_stated_whole_fill() -> TestResult {
    let ctx = patched_installed(Preset::Windows11, "")?;
    let add = |ui: &mut egui::Ui| ui.add(Switch::new(&mut true).label("Wi-Fi"));
    let _ = response(&ctx, at(1.0), add);
    let (out, r) = response(&ctx, at(1.0), add);
    let track = Parts::of(&r)
        .unwrap_or_default()
        .get("track")
        .ok_or("no track")?;
    let rest = painted_rect(&flat(&out.shapes), track).ok_or("no track painted")?;
    let hover = egui::RawInput {
        events: vec![egui::Event::PointerMoved(track.center())],
        ..at(1.0)
    };
    let _ = response(&ctx, hover, add);
    // past the 83 ms the track fades in (windows.md E132)
    let (out, r) = response(&ctx, at(2.0), add);
    assert!(r.hovered(), "the switch is not hovered");
    let hovered = painted_rect(&flat(&out.shapes), track).ok_or("no hovered track painted")?;
    let stated = egui::Color32::from_rgba_unmultiplied(0x00, 0x67, 0xc0, 0xe6);
    assert_ne!(
        rest.fill, stated,
        "the rest fill is the hovered one: the test proves nothing"
    );
    assert_eq!(hovered.fill, stated);
    Ok(())
}

/// A switch under a held press is drawn in its pressed look: an off track in
/// `switch.track(PRESSED)`'s fill, an on one in `switch.track(PRESSED|CHECKED)`'s, the thumb in
/// `switch.thumb(PRESSED)`'s. Without the pressed fills the track stays in its hovered one and the
/// thumb in its resting one.
#[test]
fn a_pressed_switch_is_drawn_in_its_stated_pressed_fills() -> TestResult {
    let (red, blue, green) = (
        egui::Color32::from_rgb(255, 0, 0),
        egui::Color32::from_rgb(0, 0, 255),
        egui::Color32::from_rgb(0, 255, 0),
    );
    let patch = "[[widgets.switch.rules]]\nstates = [\"pressed\"]\n\
                 track.fill = \"#ff0000\"\nthumb.fill = \"#00ff00\"\n\n\
                 [[widgets.switch.rules]]\nstates = [\"pressed\", \"checked\"]\n\
                 track.fill = \"#0000ff\"\n";
    for (on, want) in [(false, red), (true, blue)] {
        let ctx = patched_installed(Preset::Adwaita, patch)?;
        let add = |ui: &mut egui::Ui| ui.add(Switch::new(&mut { on }));
        let _ = response(&ctx, at(1.0), add);
        let (_, r) = response(&ctx, at(1.0), add);
        let track = Parts::of(&r)
            .unwrap_or_default()
            .get("track")
            .ok_or("no track")?;
        // egui lays the empty frame of its row at the same place first
        let filled = |shape: &egui::epaint::RectShape| shape.rect == track && shape.fill.a() > 0;
        let drawn = |out: &egui::FullOutput| {
            (
                rects(out).into_iter().find(filled).map(|r| r.fill),
                circles(out).iter().any(|thumb| thumb.fill == green),
            )
        };
        let hover = egui::RawInput {
            events: vec![egui::Event::PointerMoved(track.center())],
            ..at(1.0)
        };
        let _ = response(&ctx, hover, add);
        let _ = response(&ctx, at(2.0), add);
        let (out, r) = response(&ctx, at(3.0), add);
        assert!(r.hovered(), "on {on}: the switch is not hovered");
        let (fill, thumb) = drawn(&out);
        assert!(fill.is_some() && fill != Some(want) && !thumb, "on {on}");
        let press = egui::RawInput {
            time: Some(3.0),
            ..pointer(track.center(), true)
        };
        let _ = response(&ctx, press, add);
        let _ = response(&ctx, at(4.0), add);
        let (out, r) = response(&ctx, at(5.0), add);
        assert!(r.is_pointer_button_down_on(), "on {on}: not pressed");
        assert_eq!(drawn(&out), (Some(want), true), "on {on}");
    }
    Ok(())
}

/// A track with pill corners is rounded by half its shorter side.
#[test]
fn a_pill_switch_track_is_rounded_by_half_its_height() -> TestResult {
    use crate::switch::Geometry;
    let patch = "[[widgets.switch.rules]]\nstates = []\ntrack.corners = \"pill\"\ntrack.min_size = [40.0, 30.0]\n";
    let g = Geometry::of(&patched(Preset::Windows11, patch)?).ok_or("no geometry")?;
    assert_eq!((g.track, g.radius), (egui::vec2(40.0, 30.0), 15.0));
    Ok(())
}

/// The radio's label lies `radio.label_gap` after its circle, where the stated gap is not its
/// cell's own.
#[test]
fn a_radio_label_is_at_the_stated_gap() -> TestResult {
    let label_x = |ctx: &egui::Context| -> Option<(f32, f32)> {
        let add = |ui: &mut egui::Ui| ui.add(RadioButton::new(true, "Radio"));
        let _ = response(ctx, at(1.0), add);
        let (out, r) = response(ctx, at(1.0), add);
        let circle = Parts::of(&r)?.get("indicator")?;
        let text = flat(&out.shapes).into_iter().find_map(|s| match s {
            egui::Shape::Text(t) => Some(t.pos.x),
            _ => None,
        })?;
        Some((circle.right(), text))
    };
    let (right, own) = label_x(&patched_installed(Preset::KdeBreeze, "")?).ok_or("stock")?;
    assert!(
        own - right != 23.0,
        "the stated gap is the cell's: the test proves nothing"
    );
    let patch = "[widgets.radio]\nlabel_gap = 23.0\n";
    let (right, text) = label_x(&patched_installed(Preset::KdeBreeze, patch)?).ok_or("patched")?;
    assert_eq!(text - right, 23.0);
    Ok(())
}

/// The radio is drawn from its own homes, not from the check box's cell: a theme that styles
/// the radio unlike the check box draws the radio's circle, outline, dot and label as stated.
#[test]
fn a_radio_styled_unlike_the_check_box_is_drawn_as_stated() -> TestResult {
    let drawn = |ctx: &egui::Context| {
        let add = |ui: &mut egui::Ui| ui.add(RadioButton::new(true, "Radio"));
        let _ = response(ctx, at(1.0), add);
        let (out, r) = response(ctx, at(1.0), add);
        let shapes = flat(&out.shapes);
        let place = Parts::of(&r).and_then(|parts| parts.get("indicator"));
        let circle = place.map(|place| indicator::drawn(&out, place.center()));
        let dot = indicator::dot(&out).map(|dot| dot.fill);
        let text = shapes.iter().find_map(|s| match s {
            egui::Shape::Text(t) => Some(
                t.galley
                    .job
                    .sections
                    .first()
                    .map(|s| s.format.color)
                    .filter(|&c| c != egui::Color32::PLACEHOLDER)
                    .unwrap_or(t.fallback_color),
            ),
            _ => None,
        });
        (circle, dot, text)
    };
    let (green, red, blue, magenta) = (
        egui::Color32::from_rgb(0, 255, 0),
        egui::Color32::from_rgb(255, 0, 0),
        egui::Color32::from_rgb(0, 0, 255),
        egui::Color32::from_rgb(255, 0, 255),
    );
    let (circle, dot, stock_text) = drawn(&patched_installed(Preset::KdeBreeze, "")?);
    let circle = circle.ok_or("no circle")?;
    assert!(
        circle.fill != Some(green)
            && circle.line != Some(egui::Stroke::new(2.0, red))
            && dot.is_some_and(|dot| dot != blue)
            && stock_text != Some(magenta),
        "the check box's cell is the stated radio: the test proves nothing"
    );
    let patch = "[[widgets.radio.rules]]\nstates = []\nindicator.fill = \"#00ff00\"\n\
                 indicator.stroke = { width = 2.0, color = \"#ff0000\" }\n\
                 dot.fill = \"#0000ff\"\nlabel.color = \"#ff00ff\"\n";
    let (circle, dot, text) = drawn(&patched_installed(Preset::KdeBreeze, patch)?);
    let circle = circle.ok_or("no circle")?;
    assert_eq!(circle.fill, Some(green));
    assert_eq!(circle.line, Some(egui::Stroke::new(2.0, red)));
    assert_eq!(dot, Some(blue));
    assert_eq!(text, Some(magenta));
    Ok(())
}

/// `radio.disabled_opacity` is the fade of a disabled radio as one widget over its backdrop:
/// its circle, in the fill stated for every state, is faded over the backdrop by the stated
/// opacity. A fill stated for `DISABLED` alone is final and takes no fade (`fade::own_disabled`).
#[test]
fn a_disabled_radio_is_faded_by_its_stated_opacity() -> TestResult {
    let ground = egui::Color32::from_rgb(0, 0, 0);
    let green = egui::Color32::from_rgb(0, 255, 0);
    let circle = |opacity: &str| -> Result<egui::Color32, Box<dyn std::error::Error>> {
        let patch = format!(
            "[widgets.radio]\ndisabled_opacity = {opacity}\n\n\
             [[widgets.radio.rules]]\nstates = []\nindicator.fill = \"#00ff00\"\n"
        );
        let ctx = patched_installed(Preset::KdeBreeze, &patch)?;
        let add = |ui: &mut egui::Ui| {
            ui.add(
                RadioButton::new(false, "Radio")
                    .enabled(false)
                    .backdrop(ground),
            )
        };
        let _ = response(&ctx, at(1.0), add);
        let (out, r) = response(&ctx, at(1.0), add);
        let place = Parts::of(&r).and_then(|parts| parts.get("indicator"));
        let circle = place.map(|place| indicator::drawn(&out, place.center()));
        Ok(circle
            .and_then(|circle| circle.fill)
            .ok_or("no circle drawn")?)
    };
    let (quarter, half) = (circle("0.25")?, circle("0.5")?);
    assert_eq!(quarter, crate::fade::faded(ground, green, 0.25));
    assert_eq!(half, crate::fade::faded(ground, green, 0.5));
    assert_ne!(quarter, half);
    Ok(())
}

/// A progress bar's track stroke stated as none is no outline, on every preset whose bar has
/// one; its pill corners are half its stated height, its continuous ones the circular corner of
/// their radius.
#[test]
fn a_progress_bar_track_stated_as_none_has_no_outline() -> TestResult {
    use crate::progress_bar::Bar;
    let none = "[[widgets.progress_bar.rules]]\nstates = []\ntrack.stroke = \"none\"\n";
    let mut outlined = 0;
    for &preset in Preset::ALL {
        let stock = Bar::of(&patched(preset, "")?);
        if stock.outline.is_none() {
            continue;
        }
        outlined += 1;
        let bar = Bar::of(&patched(preset, none)?);
        assert_eq!(bar.outline, None, "{preset:?}");
        assert_eq!(bar.radius, stock.radius, "{preset:?}");
    }
    assert!(
        outlined > 0,
        "no preset outlines its bar: the test proves nothing"
    );
    let pill = "[[widgets.progress_bar.rules]]\nstates = []\ntrack.corners = \"pill\"\n\
                track.min_size = [100.0, 6.0]\n";
    let bar = Bar::of(&patched(Preset::KdeBreeze, pill)?);
    assert_eq!(bar.radius, Some(3.0));
    assert_eq!(bar.min_width, Some(100.0));
    let continuous = "[[widgets.progress_bar.rules]]\nstates = []\n\
                      track.corners = { radius = 8.0, curve = \"continuous\" }\n";
    let bar = Bar::of(&patched(Preset::KdeBreeze, continuous)?);
    assert_eq!(
        bar.radius,
        Some(8.0),
        "a continuous curve is drawn circular"
    );
    Ok(())
}

/// A progress bar whose corners egui cannot draw as one radius (radii that differ corner by
/// corner) keeps egui's own, half its height, and is still outlined as stated (spec §10,
/// rule 0, per property); the line's centre half its width in, as the patch states it over
/// kde-breeze's 0.5.
#[test]
fn a_progress_bar_outline_stays_where_its_corners_are_egui_s() -> TestResult {
    use crate::progress_bar::Bar;
    let patch = "[[widgets.progress_bar.rules]]\nstates = []\n\
                 track.corners = { radius = { top_left = 1, top_right = 2, bottom_right = 3, \
                 bottom_left = 4 } }\n\
                 track.stroke = { width = 2.0, color = \"#ff00ff\" }\n\
                 track.stroke_inset = 1.0\n";
    let magenta = egui::Color32::from_rgb(255, 0, 255);
    let bar = Bar::of(&patched(Preset::KdeBreeze, patch)?);
    assert_eq!(bar.radius, None);
    assert_eq!(bar.outline, Some((2.0, magenta)));
    let ctx = patched_installed(Preset::KdeBreeze, patch)?;
    let add = |ui: &mut egui::Ui| ui.add(ProgressBar::new(0.4).desired_width(200.0));
    let _ = response(&ctx, at(1.0), add);
    let (out, r) = response(&ctx, at(1.0), add);
    let outline = flat(&out.shapes)
        .into_iter()
        .find_map(|s| match s {
            egui::Shape::Rect(rect) if rect.stroke.color == magenta => Some(rect),
            _ => None,
        })
        .ok_or("no outline drawn")?;
    assert_eq!(outline.rect, r.rect);
    assert_eq!(outline.stroke.width, 2.0);
    assert_eq!(
        outline.corner_radius,
        egui::CornerRadius::from(0.5 * r.rect.height())
    );
    Ok(())
}

/// A progress bar whose theme gives it neither corners egui can draw as one radius nor an
/// outline is still drawn in the progress bar role's scope, so its fill is the theme's.
#[test]
fn a_progress_bar_without_corners_or_outline_takes_the_themes_fill() -> TestResult {
    use crate::progress_bar::Bar;
    let patch = "[[widgets.progress_bar.rules]]\nstates = []\n\
                 track.corners = { radius = { top_left = 1, top_right = 2, bottom_right = 3, \
                 bottom_left = 4 } }\n\
                 track.stroke = \"none\"\nfill.fill = \"#ff00ff\"\n";
    let magenta = egui::Color32::from_rgb(255, 0, 255);
    let bar = Bar::of(&patched(Preset::KdeBreeze, patch)?);
    assert_eq!(bar.radius, None);
    assert_eq!(bar.outline, None);
    let ctx = patched_installed(Preset::KdeBreeze, patch)?;
    let add = |ui: &mut egui::Ui| ui.add(ProgressBar::new(0.4).desired_width(200.0));
    let _ = response(&ctx, at(1.0), add);
    let (out, _) = response(&ctx, at(1.0), add);
    // a box or, on the fill line's stated inset, Qt's path (probe FP)
    assert!(
        rects(&out).iter().any(|rect| rect.fill == magenta),
        "the bar is not filled in the theme's progress fill"
    );
    Ok(())
}

/// A fill shorter than its two rounded ends keeps its shape and shows only as far as the
/// progress goes; a longer one is not cut, and at 0 nothing is filled.
#[test]
fn a_short_progress_fill_is_clipped_to_its_value() -> TestResult {
    let patch = "[[widgets.progress_bar.rules]]\nstates = []\nfill.fill = \"#ff00ff\"\n";
    let magenta = egui::Color32::from_rgb(255, 0, 255);
    let ctx = patched_installed(Preset::KdeBreeze, patch)?;
    // the fill ends under its line where the line's alignment puts it (kde-more.md K215), from
    // the line's centre at its stated inset (probe FP)
    let fill = patched(Preset::KdeBreeze, patch)?
        .progress_bar
        .fill(native_theme_egui::native_theme::WidgetState::NONE);
    let width = native_theme_egui::stroke_width_of(&fill).ok_or("no fill line")?;
    let inset = crate::indicator::fill_end(
        width,
        crate::indicator::under_line(&fill),
        crate::indicator::line_centre(&fill, width),
    );
    // the two ends of 3 px each take 6 px of the 200
    for (progress, drawn, shown) in [(0.0, 6.0, 0.0), (0.01, 6.0, 2.0), (0.5, 100.0, 100.0)] {
        let add = |ui: &mut egui::Ui| ui.add(ProgressBar::new(progress).desired_width(200.0));
        let _ = response(&ctx, at(1.0), add);
        let (out, r) = response(&ctx, at(1.0), add);
        let (clip, rect) = out
            .shapes
            .iter()
            .find_map(|s| {
                flat(std::slice::from_ref(s))
                    .into_iter()
                    .find_map(|shape| match shape {
                        egui::Shape::Rect(rect) if rect.fill == magenta => Some(rect.rect),
                        _ => None,
                    })
                    .map(|rect| (s.clip_rect, rect))
            })
            .ok_or("no fill")?;
        // the line's 1.001 puts the ends in f32's rounding
        let narrowed = drawn - 2.0 * inset;
        assert!(
            (rect.width() - narrowed).abs() < 1e-4,
            "{progress}: {} != {narrowed}",
            rect.width()
        );
        let seen = clip.intersect(rect).width().max(0.0);
        let want = (f32::min(shown, drawn - inset) - inset).max(0.0);
        assert!((seen - want).abs() < 0.01, "{progress}: {seen}");
        let parts = Parts::of(&r).ok_or("no parts")?;
        let part = parts.get("fill").ok_or("no fill part")?.width();
        assert!((part - shown).abs() < 0.01, "{progress}: {part}");
    }
    Ok(())
}

/// Where the theme states no `progress_bar.short_fill` (adwaita) a fill shorter than its two
/// rounded ends is egui's own: drawn as wide as its ends and shown whole.
#[test]
fn under_none_a_short_progress_fill_is_shown_whole() -> TestResult {
    let patch = "[[widgets.progress_bar.rules]]\nstates = []\nfill.fill = \"#ff00ff\"\n";
    let magenta = egui::Color32::from_rgb(255, 0, 255);
    assert_eq!(
        patched(Preset::Adwaita, patch)?.progress_bar.short_fill,
        None
    );
    let ctx = patched_installed(Preset::Adwaita, patch)?;
    let add = |ui: &mut egui::Ui| ui.add(ProgressBar::new(0.01).desired_width(200.0));
    let _ = response(&ctx, at(1.0), add);
    let (out, r) = response(&ctx, at(1.0), add);
    let (clip, rect) = out
        .shapes
        .iter()
        .find_map(|s| {
            flat(std::slice::from_ref(s))
                .into_iter()
                .find_map(|shape| match shape {
                    egui::Shape::Rect(rect) if rect.fill == magenta => Some(rect.rect),
                    _ => None,
                })
                .map(|rect| (s.clip_rect, rect))
        })
        .ok_or("no fill")?;
    assert!(rect.width() > 2.0 + 0.01, "the ends: {}", rect.width());
    let seen = clip.intersect(rect).width();
    assert!((seen - rect.width()).abs() < 0.01, "cut to {seen}");
    let part = Parts::of(&r)
        .and_then(|parts| parts.get("fill"))
        .ok_or("no fill part")?;
    assert!(
        (part.width() - rect.width()).abs() < 0.01,
        "{}",
        part.width()
    );
    Ok(())
}

/// A progress bar's track stroked on one side alone, 1 and 2 px wide, is that line along that
/// side inside the bar and no outline round it (0.8.3 spec, the egui part, E8); the bar's corners
/// are square here, as a line on a round one runs out round it.
#[test]
fn a_progress_bar_track_lined_on_one_side_has_that_line_alone() -> TestResult {
    let magenta = egui::Color32::from_rgb(255, 0, 255);
    for (i, side) in ["top", "right", "bottom", "left"].into_iter().enumerate() {
        for width in [1.0_f32, 2.0] {
            let sides = ["top", "right", "bottom", "left"].map(|s| {
                if s == side {
                    format!("{s} = {{ width = {width:.1}, paint = \"#ff00ff\" }}")
                } else {
                    format!("{s} = {{ width = 0.0, paint = \"none\" }}")
                }
            });
            let patch = format!(
                "[[widgets.progress_bar.rules]]\nstates = []\ntrack.corners = 0.0\n\
                 track.stroke = {{ {} }}\n",
                sides.join(", ")
            );
            let ctx = patched_installed(Preset::KdeBreeze, &patch)?;
            let add = |ui: &mut egui::Ui| ui.add(ProgressBar::new(0.4).desired_width(200.0));
            let _ = response(&ctx, at(1.0), add);
            let (out, r) = response(&ctx, at(1.0), add);
            let lines: Vec<egui::Rect> = flat(&out.shapes)
                .into_iter()
                .filter_map(|s| match s {
                    egui::Shape::Rect(rect) if rect.fill == magenta => Some(rect.rect),
                    _ => None,
                })
                .collect();
            let bar = r.rect;
            let (x, y) = (bar.x_range(), bar.y_range());
            let band = match i {
                0 => egui::Rect::from_x_y_ranges(x, bar.top()..=bar.top() + width),
                1 => egui::Rect::from_x_y_ranges(bar.right() - width..=bar.right(), y),
                2 => egui::Rect::from_x_y_ranges(x, bar.bottom() - width..=bar.bottom()),
                _ => egui::Rect::from_x_y_ranges(bar.left()..=bar.left() + width, y),
            };
            assert_eq!(lines, vec![band], "{width} px on the {side}");
            assert!(
                !flat(&out.shapes)
                    .into_iter()
                    .any(|s| matches!(s, egui::Shape::Rect(rect) if rect.stroke.color == magenta)),
                "{width} px on the {side}: an outline round the bar"
            );
        }
    }
    Ok(())
}

/// A link's stated underline underlines it at rest, and a hover fill a rule for `HOVER`
/// states is the layer laid over its background under the pointer.
#[test]
fn a_link_takes_its_stated_underline_and_hover_layer() -> TestResult {
    use crate::links::Look;
    let underlined = |ctx: &egui::Context| -> Option<f32> {
        let add = |ui: &mut egui::Ui| {
            let w = links::link(ui, "Link");
            ui.add(w)
        };
        let _ = response(ctx, at(1.0), add);
        let (out, _) = response(ctx, at(1.0), add);
        flat(&out.shapes).into_iter().find_map(|s| match s {
            egui::Shape::Text(t) => t
                .galley
                .job
                .sections
                .first()
                .map(|s| s.format.underline.width),
            _ => None,
        })
    };
    // Breeze underlines its links at rest; the patch states the opposite.
    let magenta = egui::Color32::from_rgb(255, 0, 255);
    let stock = Look::of(&patched(Preset::KdeBreeze, "")?);
    assert_eq!(stock.underline_enabled, Some(true), "{stock:?}");
    assert_ne!(stock.hover_background, Some(magenta), "{stock:?}");
    let width = underlined(&patched_installed(Preset::KdeBreeze, "")?).ok_or("no text")?;
    assert!(width > 0.0, "the stock link is not underlined: {width}");
    let patch = "[[widgets.link.rules]]\nstates = []\nlabel.decoration = { kind = \"none\" }\n\n\
                 [[widgets.link.rules]]\nstates = [\"hover\"]\ncontainer.fill = \"#ff00ff\"\n";
    let look = Look::of(&patched(Preset::KdeBreeze, patch)?);
    assert_eq!(look.underline_enabled, Some(false));
    assert_eq!(look.hover_background, Some(magenta));
    assert_eq!(
        underlined(&patched_installed(Preset::KdeBreeze, patch)?),
        Some(0.0)
    );
    Ok(())
}

/// A slider thumb's stroke stated as none is no outline (spec §10, rule 2): a width of 0, so the
/// knob is not given egui's own `fg_stroke`, on every preset whose thumb has one.
#[test]
fn a_slider_thumb_stated_as_none_has_no_outline() -> TestResult {
    use crate::slider::{Geometry, Look};
    let none = "[[widgets.slider.rules]]\nstates = []\nthumb.stroke = \"none\"\n";
    let mut outlined = 0;
    for &preset in Preset::ALL {
        let stock = patched(preset, "")?;
        if Geometry::of(&stock, 1.0)
            .and_then(|g| g.outline)
            .is_none_or(|w| w == 0.0)
        {
            continue;
        }
        outlined += 1;
        let r = patched(preset, none)?;
        assert_eq!(
            Geometry::of(&r, 1.0).ok_or("no geometry")?.outline,
            Some(0.0),
            "{preset:?}"
        );
        let look = Look::of(&r);
        assert_eq!(look.thumb_border_color, None, "{preset:?}");
        let ctx = patched_installed(preset, none)?;
        let add = |ui: &mut egui::Ui| ui.add(Slider::new(&mut 0.5, 0.0..=1.0));
        let _ = response(&ctx, at(1.0), add);
        let (out, _) = response(&ctx, at(1.0), add);
        let knob = flat(&out.shapes)
            .into_iter()
            .find_map(|s| match s {
                egui::Shape::Circle(c) => Some(c),
                _ => None,
            })
            .ok_or("no knob drawn")?;
        assert_eq!(knob.stroke, egui::Stroke::NONE, "{preset:?}");
    }
    assert!(
        outlined > 0,
        "no preset outlines its thumb: the test proves nothing"
    );
    Ok(())
}

/// The rail and the trailing fill of a slider under the pointer are in `slider.track(HOVER)`'s
/// and `slider.active_track(HOVER)`'s fills, and while it is dragged in the two `PRESSED` ones,
/// a [`Slider`]'s and a `RangeSlider`'s: without them both stay in their resting fills.
#[test]
fn a_hovered_and_a_dragged_slider_groove_takes_its_stated_fills() -> TestResult {
    use crate::slider::RangeSlider;
    use egui::emath::GuiRounding as _;
    let [hover, held] = [["#ff0000", "#00ff00"], ["#0000ff", "#ff00ff"]];
    let rule = |state: &str, [track, active]: [&str; 2]| {
        format!(
            "[[widgets.slider.rules]]\nstates = [\"{state}\"]\n\
             track.fill = \"{track}\"\nactive_track.fill = \"{active}\"\n\n"
        )
    };
    let patch = rule("hover", hover) + &rule("pressed", held);
    let under_pointer = [
        Some(egui::Color32::from_rgb(255, 0, 0)),
        Some(egui::Color32::from_rgb(0, 255, 0)),
    ];
    let dragged = [
        Some(egui::Color32::from_rgb(0, 0, 255)),
        Some(egui::Color32::from_rgb(255, 0, 255)),
    ];
    for range in [false, true] {
        let ctx = patched_installed(Preset::Adwaita, &patch)?;
        let add = |ui: &mut egui::Ui| {
            if range {
                ui.add(RangeSlider::new(&mut 0.25, &mut 0.75, 0.0..=1.0))
            } else {
                ui.add(Slider::new(&mut 0.5, 0.0..=1.0))
            }
        };
        let _ = response(&ctx, at(1.0), add);
        let groove = |(out, r): &(egui::FullOutput, egui::Response)| {
            let parts = Parts::of(r).unwrap_or_default();
            ["track", "fill"].map(|part| {
                let rect = parts.get(part)?.round_to_pixels(1.0);
                painted_rect(&flat(&out.shapes), rect).map(|r| r.fill)
            })
        };
        let rest = response(&ctx, at(1.0), add);
        let at_rest = groove(&rest);
        assert!(
            at_rest.iter().all(Option::is_some) && at_rest != under_pointer,
            "range {range}: {at_rest:?}"
        );
        let centre = rest.1.rect.center();
        let moved = egui::RawInput {
            events: vec![egui::Event::PointerMoved(centre)],
            ..at(1.0)
        };
        let _ = response(&ctx, moved, add);
        let hovered = response(&ctx, at(2.0), add);
        assert!(hovered.1.hovered(), "range {range}: not hovered");
        assert_eq!(groove(&hovered), under_pointer, "range {range}: hovered");
        let press = egui::RawInput {
            time: Some(2.0),
            ..pointer(centre, true)
        };
        let _ = response(&ctx, press, add);
        let pressed = response(&ctx, at(3.0), add);
        assert!(pressed.1.dragged(), "range {range}: not dragged");
        assert_eq!(groove(&pressed), dragged, "range {range}: dragged");
    }
    Ok(())
}

/// A slider's rail, trailing and knob fills stated as a gradient, which egui cannot paint as one
/// colour, are each egui's own: the rail and the resting knob in the scope's `inactive.bg_fill`,
/// the trailing fill only where `slider_trailing_fill` is on; the stated sizes stay (spec §10,
/// rule 0, per property).
#[test]
fn a_slider_fill_egui_cannot_paint_is_egui_s_own() -> TestResult {
    use crate::slider::{Geometry, Look};
    let gradient = "{ kind = \"radial_gradient\", center = [0.5, 0.5], radius = 0.5, stops = [{ offset = 0.0, color = \"#ff0000\" }, { offset = 1.0, color = \"#0000ff\" }] }";
    let patch = format!(
        "[[widgets.slider.rules]]\nstates = []\ntrack.fill = {gradient}\n\
         active_track.fill = {gradient}\nthumb.fill = {gradient}\n"
    );
    let r = patched(Preset::KdeBreeze, &patch)?;
    let look = Look::of(&r);
    assert_eq!(
        (look.track_color, look.fill_color, look.thumb_color),
        (None, None, None)
    );
    let g = Geometry::of(&r, 1.0).ok_or("no geometry")?;
    assert!(g.thumb.is_some() && g.rail.is_some(), "{g:?}");
    let ctx = patched_installed(Preset::KdeBreeze, &patch)?;
    let own = std::cell::Cell::new(None);
    let add = |ui: &mut egui::Ui| {
        ui.native_scope(Role::Slider, RoleVariant::Normal, |ui| {
            let v = ui.visuals();
            own.set(Some((v.widgets.inactive.bg_fill, v.slider_trailing_fill)));
        });
        ui.add(Slider::new(&mut 0.5, 0.0..=1.0))
    };
    let _ = response(&ctx, at(1.0), add);
    let (out, r) = response(&ctx, at(1.0), add);
    let (rest, trailing) = own.get().ok_or("no scope")?;
    let parts = Parts::of(&r).ok_or("no parts")?;
    let shapes = flat(&out.shapes);
    // a part's fill, inside its rectangle: under kde-breeze's line it ends at the line's centre
    // (kde-more.md K215)
    let filled_in = |rect: egui::Rect| {
        shapes.iter().find_map(|s| match s {
            egui::Shape::Rect(r)
                if rect.contains_rect(r.rect) && r.fill != egui::Color32::TRANSPARENT =>
            {
                Some(r.clone())
            }
            _ => None,
        })
    };
    let rail = filled_in(parts.get("track").ok_or("no rail")?).ok_or("no rail")?;
    assert_eq!(rail.fill, rest);
    let fill = filled_in(parts.get("fill").ok_or("no fill")?).filter(|f| f.fill != rest);
    assert_eq!(fill.is_some(), trailing, "{fill:?}");
    let knob = shapes
        .iter()
        .find_map(|s| match s {
            egui::Shape::Circle(c) => Some(c.fill),
            _ => None,
        })
        .ok_or("no knob drawn")?;
    assert_eq!(knob, rest);
    Ok(())
}

/// A segmented control's stated vertical padding keeps its stated height, and a hover fill a
/// rule for `HOVER` states is its hover layer.
#[test]
fn a_segmented_control_takes_its_stated_padding_and_hover_layer() -> TestResult {
    use crate::segmented_control::Look;
    let mut unpadded = None;
    for &preset in Preset::ALL {
        let stock = Look::of(&patched(preset, "")?);
        if !stock.padded && stock.hover.is_none() {
            unpadded = Some(preset);
        }
    }
    let preset = unpadded.ok_or("every preset states the padding or a hover layer")?;
    let patch = "[[widgets.segmented_control.rules]]\nstates = []\nsegment.padding = { top = 3.0, right = 0.0, bottom = 3.0, left = 0.0 }\n\n\
                 [[widgets.segmented_control.rules]]\nstates = [\"hover\"]\nsegment.fill = \"#ff00ff\"\n";
    let look = Look::of(&patched(preset, patch)?);
    assert!(look.padded, "{preset:?}");
    assert_eq!(
        look.hover,
        Some(egui::Color32::from_rgb(255, 0, 255)),
        "{preset:?}"
    );
    Ok(())
}

/// A segmented control paints its dividers in the colour `segmented_control.separator(NONE)`'s
/// fill states, not in its outline's.
#[test]
fn a_segmented_control_paints_its_dividers_in_the_separator_fill() -> TestResult {
    use crate::segmented_control::Look;
    let magenta = egui::Color32::from_rgb(255, 0, 255);
    let patch = "[[widgets.segmented_control.rules]]\nstates = []\nseparator.fill = \"#ff00ff\"\n";
    // material-3: its dividers are a point wide (kde-breeze's are none), its control one frame
    assert_eq!(
        Look::of(&patched(Preset::Material3, patch)?).separator,
        Some(magenta)
    );
    let ctx = patched_installed(Preset::Material3, patch)?;
    let add = |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut 1, ["Day", "Week"]));
    let _ = response(&ctx, at(1.0), add);
    let (out, r) = response(&ctx, at(1.0), add);
    let parts = Parts::of(&r).ok_or("no parts")?;
    let divider = parts
        .get("divider_0")
        .ok_or("no divider between the two segments")?;
    let painted = out.shapes.iter().any(|clipped| match &clipped.shape {
        egui::Shape::Rect(s) => s.fill == magenta && s.rect.intersects(divider),
        _ => false,
    });
    assert!(
        painted,
        "no divider painted in the separator fill at {divider:?}"
    );
    Ok(())
}

/// Where the theme states the space between two segments (`segmented_control.segment_gap`;
/// kde-breeze's -1, K19), they meet in their own lines: no divider is recorded, and none painted,
/// its `separator_width` being 0; a separator stated wide lies in the middle of the space.
#[test]
fn segments_with_a_stated_gap_have_the_divider_stated_wide() -> TestResult {
    let magenta = egui::Color32::from_rgb(255, 0, 255);
    let wide = "[widgets.segmented_control]\nseparator_width = 2.0\n\
                [[widgets.segmented_control.rules]]\nstates = []\nseparator.fill = \"#ff00ff\"\n";
    for patch in ["", wide] {
        let ctx = patched_installed(Preset::KdeBreeze, patch)?;
        let add = |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut 1, ["Day", "Week"]));
        let _ = response(&ctx, at(1.0), add);
        let (out, r) = response(&ctx, at(1.0), add);
        let parts = Parts::of(&r).ok_or("no parts")?;
        assert_eq!(parts.get("divider_0"), None, "{patch}");
        assert!(parts.get("segment_1").is_some(), "{patch}: {parts:?}");
        let painted = out.shapes.iter().any(|clipped| match &clipped.shape {
            egui::Shape::Rect(s) => s.fill == magenta,
            _ => false,
        });
        assert_eq!(painted, !patch.is_empty(), "{patch}: the divider");
    }
    Ok(())
}

/// Segment corners the theme states as radii that differ corner by corner, which egui cannot
/// draw as one radius, are reported at their home (spec §10, rule 4), and the segments are
/// rounded as where the theme states none; adwaita's own 6 on every corner is drawn, unnoted. In
/// one frame, material-3's: a box of its own draws each corner's radius, adwaita's.
#[test]
fn segment_corners_egui_cannot_draw_are_reported_at_their_home() -> TestResult {
    use crate::segmented_control::Look;
    use native_theme_egui::Note;
    let home = Note::unmapped("segmented_control.segment(NONE).corners");
    let stock = patched(Preset::Adwaita, "")?;
    assert_eq!(Look::of(&stock).segment_radius, Some(6.0));
    assert!(!crate::fills_unmapped(&stock).contains(&home));
    let patch = "[[widgets.segmented_control.rules]]\nstates = []\n\
                 segment.corners = { radius = { top_left = 1, top_right = 2, bottom_right = 3, \
                 bottom_left = 4 } }\n";
    let boxed = patched(Preset::Adwaita, patch)?;
    assert!(!crate::fills_unmapped(&boxed).contains(&home), "boxes");
    let r = patched(Preset::Material3, patch)?;
    let mut notes = Vec::new();
    let look = Look::noted(&r, &mut notes);
    assert_eq!(look.segment_radius, None);
    assert_eq!(notes, vec![home.clone()]);
    assert!(crate::fills_unmapped(&r).contains(&home));
    Ok(())
}

/// A drop-down field stroked per side and not reduced, which egui cannot draw as one outline,
/// keeps egui's border width and the theme's stated padding and arrow column (spec §10, rule
/// 0, per property).
#[test]
fn a_combo_box_field_stroked_per_side_keeps_its_stated_sides() -> TestResult {
    use crate::combo_box::Sides;
    let per_side = "[[widgets.combo_box.rules]]\nstates = []\nfield.stroke = { top = { width = 1.0, paint = \"#ff0000\" }, right = { width = 0.0, paint = \"none\" }, bottom = { width = 2.0, paint = \"#00ff00\" }, left = { width = 0.0, paint = \"none\" } }\n";
    let mut padded = 0;
    for &preset in Preset::ALL {
        let stock = Sides::of(&patched(preset, "")?).ok_or("no stock sides")?;
        if stock.left.is_none() && stock.right.is_none() && stock.column.is_none() {
            continue;
        }
        padded += 1;
        let sides = Sides::of(&patched(preset, per_side)?).ok_or("no sides")?;
        assert_eq!(sides.border, None, "{preset:?}");
        assert_eq!(
            (sides.left, sides.right, sides.column),
            (stock.left, stock.right, stock.column),
            "{preset:?}"
        );
    }
    assert!(
        padded > 0,
        "no preset states the field's sides: the test proves nothing"
    );
    Ok(())
}

/// A drop-down field's stroke stated as none is no border: its text is inset by the padding
/// alone.
#[test]
fn a_combo_box_field_stated_as_none_has_no_border() -> TestResult {
    use crate::combo_box::Sides;
    let none = "[[widgets.combo_box.rules]]\nstates = []\nfield.stroke = \"none\"\n";
    let mut bordered = 0;
    for &preset in Preset::ALL {
        let stock = Sides::of(&patched(preset, "")?);
        if !stock.is_some_and(|s| s.border.is_some_and(|w| w > 0.0)) {
            continue;
        }
        bordered += 1;
        let sides = Sides::of(&patched(preset, none)?).ok_or("no sides")?;
        assert_eq!(sides.border, Some(0.0), "{preset:?}");
        assert_eq!(
            (sides.left, sides.right),
            stock.map(|s| (s.left, s.right)).ok_or("no stock sides")?,
            "{preset:?}"
        );
    }
    assert!(
        bordered > 0,
        "no preset borders its field: the test proves nothing"
    );
    Ok(())
}

/// A context drawn light with the atlas of `preset` installed, its themes resolved for the
/// text scale `scale`, with no font plan.
fn scaled_installed(
    preset: Preset,
    scale: f32,
) -> Result<egui::Context, Box<dyn std::error::Error>> {
    patched_scaled_installed(preset, "", scale)
}

/// [`scaled_installed`] with `patch` applied to the preset.
fn patched_scaled_installed(
    preset: Preset,
    patch: &str,
    scale: f32,
) -> Result<egui::Context, Box<dyn std::error::Error>> {
    let patch = native_theme_egui::native_theme::ThemePatch::from_toml(patch)?;
    let theme = NtTheme::preset(preset).with_patch(patch);
    let [light, light_inactive, dark, dark_inactive] = [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|ctx| theme.resolve(&ctx.with_text_scale(scale)));
    let ctx = egui::Context::default();
    ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive)
        .build()?
        .install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    Ok(ctx)
}

/// The expander's header response and parts, drawn open, in the second of two passes.
fn drawn_expander(ctx: &egui::Context) -> (egui::FullOutput, egui::Response, Parts) {
    let add = |ui: &mut egui::Ui| {
        Expander::new("Details")
            .default_open(true)
            .show(ui, |ui| ui.label("Body"))
            .header_response
    };
    let _ = response(ctx, at(1.0), add);
    let (out, r) = response(ctx, at(1.0), add);
    let parts = Parts::of(&r).unwrap_or_default();
    (out, r, parts)
}

/// Above a text scale of 1 the header is the row rule's height of the 0.8.0 theme, on the
/// painted header (kde-breeze, adwaita) and on egui's own (material-3): the stated
/// `expander.header(NONE)` height grown to the line box of `expander.header_label(NONE)`'s size
/// times `typography.line_height_multiplier`, rounded up, and the padding above and below it.
/// That size holds the text scale already, so a header that scaled it a second time would be
/// taller; it is not 0.7.2's scaled size: kde-breeze's is rounded after scaling (spec §6,
/// step 2), and material-3's follows Android's non-linear font scaling (`FontScaleConverter`,
/// 14 sp to 26 dp at a scale of 2.0) where 0.7.2 multiplied.
#[test]
fn the_expander_header_grows_by_its_line_box_once() -> TestResult {
    use crate::expander::Layout;
    use native_theme_egui::native_theme::WidgetState;
    let mut faults = Vec::new();
    let mut grown = 0;
    for preset in [Preset::KdeBreeze, Preset::Adwaita, Preset::Material3] {
        let at_one = drawn_expander(&scaled_installed(preset, 1.0)?)
            .1
            .rect
            .height();
        for scale in [1.5, 2.0] {
            let r = NtTheme::preset(preset).resolve(&ThemeContext::light().with_text_scale(scale));
            let layout = Layout::of(&r);
            let title = r.expander.header_label(WidgetState::NONE);
            let line = (title.size_px * r.typography.line_height_multiplier).ceil();
            let [_, stated] = r.expander.header(WidgetState::NONE).min_size;
            let stated = stated.ok_or("no stated header height")?;
            let ctx = scaled_installed(preset, scale)?;
            let mut own = 0.0;
            let _ = pass(&ctx, at(1.0), |ui| {
                own = ui
                    .native_scope(Role::Expander, RoleVariant::Normal, |ui| {
                        ui.spacing().button_padding.y
                    })
                    .inner;
            });
            let padding = if layout.lays_out() {
                layout.padding.top.unwrap_or(own) + layout.padding.bottom.unwrap_or(own)
            } else {
                own + own
            };
            let want = stated.max(line + padding);
            let got = drawn_expander(&ctx).1.rect.height();
            if layout.line != Some(line) || got != want {
                faults.push(format!(
                    "{preset:?} at {scale}: the header is {got}, its line box {:?}; want {want}, \
                     {line}",
                    layout.line
                ));
            }
            if got > at_one {
                grown += 1;
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
    assert!(
        grown > 0,
        "no header grows above a text scale of 1: the test proves nothing"
    );
    Ok(())
}

/// A line height stated on `expander.header_label(NONE)` is the title's line box above a text
/// scale of 1, on the painted header (kde-breeze, adwaita) and on egui's own (material-3), in
/// place of its size times `typography.line_height_multiplier`: the header is the stated height
/// grown to that line box, rounded up, and the padding above and below it.
#[test]
fn the_expander_header_grows_by_its_stated_line_height() -> TestResult {
    use crate::expander::Layout;
    use native_theme_egui::native_theme::WidgetState;
    let patch = "[[widgets.expander.rules]]\nstates = []\nheader_label.line_height = 61.0\n";
    let scale = 2.0;
    let mut faults = Vec::new();
    for preset in [Preset::KdeBreeze, Preset::Adwaita, Preset::Material3] {
        let resolved = |patch: &str| -> Result<Resolved, Box<dyn std::error::Error>> {
            let patch = native_theme_egui::native_theme::ThemePatch::from_toml(patch)?;
            Ok(NtTheme::preset(preset)
                .with_patch(patch)
                .resolve(&ThemeContext::light().with_text_scale(scale)))
        };
        let (stock, r) = (resolved("")?, resolved(patch)?);
        let title = r.expander.header_label(WidgetState::NONE);
        let line = title.line_height.ceil();
        let stock_title = stock.expander.header_label(WidgetState::NONE);
        let by_size = (stock_title.size_px * stock.typography.line_height_multiplier).ceil();
        assert_ne!(
            line, by_size,
            "{preset:?}: the stated line box is the size's: the test proves nothing"
        );
        let layout = Layout::of(&r);
        let [_, stated] = r.expander.header(WidgetState::NONE).min_size;
        let stated = stated.ok_or("no stated header height")?;
        let ctx = patched_scaled_installed(preset, patch, scale)?;
        let mut own = 0.0;
        let _ = pass(&ctx, at(1.0), |ui| {
            own = ui
                .native_scope(Role::Expander, RoleVariant::Normal, |ui| {
                    ui.spacing().button_padding.y
                })
                .inner;
        });
        let padding = if layout.lays_out() {
            layout.padding.top.unwrap_or(own) + layout.padding.bottom.unwrap_or(own)
        } else {
            own + own
        };
        let want = stated.max(line + padding);
        let got = drawn_expander(&ctx).1.rect.height();
        if layout.line != Some(line) || got != want {
            faults.push(format!(
                "{preset:?}: the header is {got}, its line box {:?}; want {want}, {line}",
                layout.line
            ));
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
    Ok(())
}

/// A stated arrow colour strokes the arrow, the theme's mark (a mesh of its own, E12) or the
/// chevron, on the painted header and on egui's own, and a stated arrow size is the arrow's box
/// on both, the arrow drawn across it in its middle: twice the size, a larger arrow about the
/// same centre.
#[test]
fn an_expander_arrow_takes_its_stated_colour_and_size() -> TestResult {
    use crate::expander::Layout;
    use native_theme_egui::native_theme::WidgetState;
    let magenta = egui::Color32::from_rgb(255, 0, 255);
    let patch = "[[widgets.expander.rules]]\nstates = []\narrow.color = \"#ff00ff\"\n\
                 arrow.size = 23.0\n";
    let twice = patch.replace("23.0", "46.0");
    // the arrow's ink, the only shapes in the stated colour
    let ink = |out: &egui::FullOutput| {
        let mut ink = egui::Rect::NOTHING;
        for s in flat(&out.shapes) {
            match s {
                egui::Shape::Path(p)
                    if p.stroke.color == egui::epaint::ColorMode::Solid(magenta) =>
                {
                    p.points.iter().for_each(|&at| ink.extend_with(at));
                }
                egui::Shape::Mesh(m) => {
                    let lit = m.vertices.iter().filter(|v| v.color == magenta);
                    lit.for_each(|v| ink.extend_with(v.pos));
                }
                _ => {}
            }
        }
        ink
    };
    let (mut painted, mut own) = (0, 0);
    for &preset in Preset::ALL {
        let stock = patched(preset, "")?;
        assert_ne!(
            crate::reads::icon(&stock.expander.arrow(WidgetState::NONE)),
            Some(magenta),
            "{preset:?}: the stated colour is the preset's: the test proves nothing"
        );
        assert_ne!(
            Layout::of(&stock).arrow_size,
            Some(23.0),
            "{preset:?}: the stated size is the preset's: the test proves nothing"
        );
        let (out, _, parts) = drawn_expander(&patched_installed(preset, patch)?);
        let stroked = flat(&out.shapes).iter().any(|s| match s {
            egui::Shape::Path(p) => p.stroke.color == egui::epaint::ColorMode::Solid(magenta),
            egui::Shape::Mesh(m) => m.vertices.iter().any(|v| v.color == magenta),
            _ => false,
        });
        assert!(stroked, "{preset:?}: no arrow stroked in the stated colour");
        if Layout::of(&patched(preset, patch)?).lays_out() {
            painted += 1;
        } else {
            own += 1;
        }
        let arrow = parts.get("arrow").ok_or("no arrow")?;
        let near = |a: f32, b: f32| (a - b).abs() < 0.01;
        assert!(
            near(arrow.width(), 23.0) && near(arrow.height(), 23.0),
            "{preset:?}: {arrow:?}"
        );
        let (large, _, larger) = drawn_expander(&patched_installed(preset, &twice)?);
        let larger = larger.get("arrow").ok_or("no larger arrow")?;
        let (small, large) = (ink(&out), ink(&large));
        assert!(
            arrow.expand(1.0).contains_rect(small) && larger.expand(1.0).contains_rect(large),
            "{preset:?}: {small:?} in {arrow:?}, {large:?} in {larger:?}"
        );
        assert!(
            large.width() > 1.5 * small.width() && large.height() > 1.5 * small.height(),
            "{preset:?}: {small:?}, twice the size {large:?}"
        );
    }
    assert!(
        painted > 0 && own > 0,
        "no preset paints its header, or none leaves egui its own: the test proves nothing"
    );
    Ok(())
}

/// The arrow of an open expander is in `expander.arrow(OPEN)`'s colour, and a closed one's is
/// not, on the painted header and on egui's own, opened by default or by a click: without the
/// state asked the open arrow stays in the resting colour.
#[test]
fn an_open_expanders_arrow_takes_its_stated_open_colour() -> TestResult {
    let green = egui::Color32::from_rgb(0, 255, 0);
    let patch = "[[widgets.expander.rules]]\nstates = [\"open\"]\narrow.color = \"#00ff00\"\n";
    let painted = patched_theme(Preset::KdeBreeze, patch);
    let own = patched_theme(Preset::KdeBreeze, patch).with_transform(|r| {
        r.expander.arrow_side = None;
        r.expander.arrow_gap = None;
        r.expander.content_indent = None;
        r.expander.frame_enabled = None;
    });
    for (theme, laid) in [(&painted, true), (&own, false)] {
        assert_eq!(
            crate::expander::Layout::of(&light(theme)).lays_out(),
            laid,
            "the header this case is for"
        );
        let arrow = |out: &egui::FullOutput| {
            flat(&out.shapes).into_iter().find_map(|s| match s {
                egui::Shape::Mesh(m) => m.vertices.iter().map(|v| v.color).max_by_key(|c| c.a()),
                _ => None,
            })
        };
        for open in [false, true] {
            let ctx = installed(theme);
            let mut add = |ui: &mut egui::Ui| {
                let expander = Expander::new("Details").default_open(open);
                expander.show(ui, |_| ()).header_response
            };
            let _ = response(&ctx, at(0.0), &mut add);
            let (out, header) = response(&ctx, at(1.0), &mut add);
            let case = format!("painted {laid}, open by default {open}");
            assert!(arrow(&out).is_some(), "{case}: no arrow");
            assert_eq!(arrow(&out) == Some(green), open, "{case}");
            let centre = header.rect.center();
            for (time, pressed) in [(2.0, true), (2.1, false)] {
                let click = egui::RawInput {
                    time: Some(time),
                    ..pointer(centre, pressed)
                };
                let _ = response(&ctx, click, &mut add);
            }
            let _ = response(&ctx, at(3.0), &mut add);
            let (out, _) = response(&ctx, at(4.0), &mut add);
            assert_eq!(arrow(&out) == Some(green), !open, "{case}: clicked");
        }
    }
    Ok(())
}

/// The expander's frame, header, title and arrow are drawn as the theme states them for the
/// header's state: disabled, with the pointer on it and off, on the painted header and on egui's
/// own, and the arrow under the pointer of an enabled one.
#[test]
fn an_expander_is_drawn_in_its_headers_state() -> TestResult {
    use native_theme_egui::native_theme::WidgetState;
    let patch = "[widgets.expander]\nframe_enabled = true\n\
                 [[widgets.expander.rules]]\nstates = [\"hover\"]\narrow.color = \"#00ff00\"\n\
                 [[widgets.expander.rules]]\nstates = [\"disabled\"]\narrow.color = \"#ff00ff\"\n\
                 header_label.color = \"#0000ff\"\nheader.fill = \"#ffff00\"\n\
                 container.fill = \"#00ffff\"\n";
    let own = NtTheme::preset(Preset::KdeBreeze).with_transform(|r| {
        r.expander.arrow_side = None;
        r.expander.arrow_gap = None;
        r.expander.content_indent = None;
        r.expander.frame_enabled = None;
    });
    let painted = patched_theme(Preset::KdeBreeze, patch);
    let arrow = |state| crate::reads::icon(&light(&own).expander.arrow(state));
    let (hover, disabled) = (arrow(WidgetState::HOVER), arrow(WidgetState::DISABLED));
    let of = egui::Color32::from_rgb;
    for (theme, [lit, off], laid) in [
        (&painted, [Some(of(0, 255, 0)), Some(of(255, 0, 255))], true),
        (&own, [hover, disabled], false),
    ] {
        for (enabled, over, want) in [(true, true, lit), (false, false, off), (false, true, off)] {
            let ctx = installed(theme);
            let mut add = |ui: &mut egui::Ui| {
                let expander = Expander::new("Details").enabled(enabled);
                expander.show(ui, |_| ()).header_response
            };
            let (_, header) = response(&ctx, at(0.0), &mut add);
            let mut input = at(1.0);
            if over {
                let centre = header.rect.center();
                input.events.push(egui::Event::PointerMoved(centre));
            }
            let _ = response(&ctx, input, &mut add);
            let (out, header) = response(&ctx, at(2.0), &mut add);
            let case = format!("painted {laid}, enabled {enabled}, over {over}");
            let arrow = flat(&out.shapes).into_iter().find_map(|s| match s {
                egui::Shape::Mesh(m) => m.vertices.iter().map(|v| v.color).max_by_key(|c| c.a()),
                _ => None,
            });
            assert_eq!(arrow, want, "{case}");
            if !laid || enabled {
                continue;
            }
            let title = painted_text(&out, "Details")?;
            let color = title.override_text_color.unwrap_or(title.fallback_color);
            assert_eq!(color, of(0, 0, 255), "{case}");
            let frame = Parts::of(&header).and_then(|p| p.get("frame"));
            let frame = frame.ok_or("no frame")?;
            let filled = |rect: egui::Rect, fill| {
                rects(&out).iter().any(|s| s.rect == rect && s.fill == fill)
            };
            assert!(filled(frame, of(0, 255, 255)), "{case}: the frame");
            assert!(filled(header.rect, of(255, 255, 0)), "{case}: the header");
        }
    }
    Ok(())
}

/// The stated frame, body indent and arrow gap lay the expander out, on every preset, those
/// whose own header is egui's included; a trailing arrow lies after the title.
#[test]
fn an_expander_takes_its_stated_frame_indent_gap_and_side() -> TestResult {
    use crate::expander::Layout;
    let leading = "[widgets.expander]\narrow_side = \"leading\"\narrow_gap = 23.0\n\
                   content_indent = 31.0\nframe_enabled = true\n";
    let trailing = "[widgets.expander]\narrow_side = \"trailing\"\n";
    let mut unframed = 0;
    for &preset in Preset::ALL {
        let stock = Layout::of(&patched(preset, "")?);
        assert!(
            stock.arrow_gap != Some(23.0) && stock.content_indent != Some(31.0),
            "{preset:?}: the stated gap or indent is the preset's: the test proves nothing"
        );
        if stock.frame_enabled != Some(true) {
            unframed += 1;
        }
        let ctx = patched_installed(preset, leading)?;
        let mut body = None;
        let mut add = |ui: &mut egui::Ui| {
            let r = Expander::new("Details")
                .default_open(true)
                .show(ui, |ui| ui.label("Body"));
            body = r.body_returned.map(|l| l.rect);
            r.header_response
        };
        let _ = response(&ctx, at(1.0), &mut add);
        let (_, header) = response(&ctx, at(1.0), &mut add);
        let body = body.ok_or("no body")?;
        let parts = Parts::of(&header).ok_or("no parts")?;
        // the gap is the arrow's from the title, or its box's where it has one (windows-11)
        let arrow = parts.get("arrow_button").or(parts.get("arrow"));
        let (arrow, title) = (
            arrow.ok_or("no arrow")?,
            parts.get("title").ok_or("no title")?,
        );
        assert!(parts.get("frame").is_some(), "{preset:?}: no frame");
        // the content's own padding, where stated, in the indent's place (windows-11)
        let rest = native_theme_egui::native_theme::WidgetState::NONE;
        let content = light(&NtTheme::preset(preset)).expander.content(rest);
        let [.., left] = native_theme_egui::padding_of(&content);
        let indent = left.unwrap_or(31.0);
        assert_eq!(body.left() - header.rect.left(), indent, "{preset:?}");
        assert_eq!(title.left() - arrow.right(), 23.0, "{preset:?}");
        let (_, _, parts) = drawn_expander(&patched_installed(preset, trailing)?);
        let (arrow, title) = (
            parts.get("arrow").ok_or("no arrow")?,
            parts.get("title").ok_or("no title")?,
        );
        assert!(
            arrow.left() > title.right(),
            "{preset:?}: {arrow:?} {title:?}"
        );
    }
    assert!(
        unframed > 0,
        "every preset frames its expander: the test proves nothing"
    );
    Ok(())
}

/// A framed expander whose theme states no container fill keeps `egui::Frame::NONE`'s own fill,
/// as `Frame::group`, the frame it is modelled on, sets none; one that states a fill is filled
/// with it: every preset with its frame on.
#[test]
fn a_framed_expander_with_no_stated_fill_keeps_egui_s_own() -> TestResult {
    let framed = "[widgets.expander]\nframe_enabled = true\n";
    let mut unfilled = 0;
    for &preset in Preset::ALL {
        let rest = native_theme_egui::native_theme::WidgetState::NONE;
        let stated = crate::expander::Look::of(&patched(preset, framed)?, rest).fill;
        let (out, _, parts) = drawn_expander(&patched_installed(preset, framed)?);
        let frame = parts.get("frame").ok_or("no frame")?;
        let fill = rects(&out)
            .into_iter()
            .find(|r| r.rect == frame)
            .map(|r| r.fill)
            .ok_or(format!("{preset:?}: the frame is not drawn"))?;
        match stated {
            Some(stated) => assert_eq!(fill, stated, "{preset:?}"),
            None => {
                unfilled += 1;
                assert_eq!(fill, egui::Frame::NONE.fill, "{preset:?}");
            }
        }
    }
    assert!(
        unfilled > 0,
        "every preset fills its expander: the test proves nothing"
    );
    Ok(())
}

/// A site that keeps egui's own treatment of the flag `s` on a part it draws at `s | t`, `read`
/// from the theme, takes the theme's value where the theme states it for `s` by either of spec
/// §2's two queries (`from_state`), on every preset with `widget`'s `property` first stated by a
/// rule of no state (`base`), which clears the bit of the query at `s` alone, and then a rule as
/// `home_patch_toml` (`tools/showcase-support`) states a home: a rule for `s | t` alone, stating
/// `value`, is drawn at `s | t` (`drawn`), and a rule for `t` alone leaves egui's own treatment
/// (`None`). Each preset and rule that reads otherwise is pushed to `misses`.
fn two_flag_site<T: PartialEq + std::fmt::Debug>(
    misses: &mut Vec<String>,
    site: &str,
    (widget, property): (&str, &str),
    [s, t]: [&str; 2],
    [base, value]: [&str; 2],
    drawn: T,
    read: impl Fn(&Resolved) -> Option<T>,
) -> TestResult {
    let base = format!("[[widgets.{widget}.rules]]\nstates = []\n{property} = {base}\n");
    for (states, expected) in [
        (format!("\"{s}\", \"{t}\""), Some(drawn)),
        (format!("\"{t}\""), None),
    ] {
        let patch = format!(
            "{base}[[widgets.{widget}.rules]]\nstates = [{states}]\n{property} = {value}\n"
        );
        for &preset in Preset::ALL {
            let got = read(&patched(preset, &patch)?);
            if got != expected {
                misses.push(format!(
                    "{site}, {preset:?}: a rule for [{states}] reads {got:?}, not {expected:?}"
                ));
            }
        }
    }
    Ok(())
}

/// The switch's look keeps egui's own treatment of a flag over a value stated
/// for a state with another flag only where the theme states nothing for the flag by either of
/// the two queries ([`two_flag_site`]).
#[test]
fn a_rule_for_two_flags_states_the_value_for_the_flag_asked() -> TestResult {
    use crate::switch::Look;
    let mut misses = Vec::new();
    two_flag_site(
        &mut misses,
        "switch hovered checked track",
        ("switch", "track.fill"),
        ["hover", "checked"],
        ["\"#101010\"", "\"#ff00ff\""],
        egui::Color32::from_rgb(0xff, 0, 0xff),
        |r| Look::of(r)?.hover_checked_background,
    )?;
    assert!(misses.is_empty(), "{misses:#?}");
    Ok(())
}
