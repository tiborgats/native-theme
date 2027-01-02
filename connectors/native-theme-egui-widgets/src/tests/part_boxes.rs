//! The boxes of this crate's widgets where the theme states of them what egui's one rectangle
//! cannot hold (`crate::part_boxes`), read pixel by pixel ([`Picture`]).

use super::pixels::{Picture, apart};
use super::*;

use crate::check_box::CheckBox;
use crate::slider::Slider;

/// The third pass of `add` under `theme`, its picture and the parts of what it gave.
fn third(
    theme: &NtTheme,
    mut add: impl FnMut(&mut egui::Ui) -> egui::Response,
) -> Result<(Picture, Parts, egui::Rect), String> {
    let ctx = installed(theme);
    let mut shown = None;
    let mut shapes = Vec::new();
    for i in 0..3 {
        let out = pass(&ctx, at(f64::from(i)), |ui| {
            let response = add(ui);
            shown = Some((Parts::of(&response), response.rect));
        });
        shapes = out.shapes;
    }
    let (parts, rect) = shown.ok_or("nothing shown")?;
    Ok((Picture::of(&ctx, shapes), parts.unwrap_or_default(), rect))
}

fn button(ui: &mut egui::Ui) -> egui::Response {
    ui.add(Button::new("Button").kind(ButtonKind::Default))
}

fn check_box(ui: &mut egui::Ui) -> egui::Response {
    ui.add(CheckBox::new(&mut true, "Check"))
}

fn radio(ui: &mut egui::Ui) -> egui::Response {
    ui.add(RadioButton::new(true, "Radio"))
}

fn switch(ui: &mut egui::Ui) -> egui::Response {
    ui.add(Switch::new(&mut true))
}

fn slider(ui: &mut egui::Ui) -> egui::Response {
    ui.add(Slider::new(&mut 0.5, 0.0..=1.0))
}

type Add = fn(&mut egui::Ui) -> egui::Response;

/// Each part this crate paints or has egui paint is its gradient, red above and blue below, in
/// the state the theme states it for (macOS 15's default button, checked box and circle, switch
/// that is on, slider's knob: fits-accents.md, 3.2). Drawn in one colour, its top and its bottom
/// are alike; macos-tahoe's own, which states none, are.
#[test]
fn a_parts_gradient_runs_over_its_box() -> Result<(), String> {
    let gradient = "{ kind = \"linear_gradient\", angle_deg = 180.0, stops = [{ offset = 0.0, color = \"#ff0000\" }, { offset = 1.0, color = \"#0000ff\" }] }";
    // the widget, its rule, the part's name and how far from the part's left side its colour
    // shows with no mark and no label over it, as a share of its width
    type Case<'a> = (&'a str, Add, &'a str, &'a str, Option<&'a str>, f32);
    let cases: [Case<'_>; 5] = [
        ("button", button, "default", "body", None, 0.5),
        (
            "checkbox",
            check_box,
            "checked",
            "indicator",
            Some("indicator"),
            0.2,
        ),
        (
            "radio",
            radio,
            "checked",
            "indicator",
            Some("indicator"),
            0.5,
        ),
        ("switch", switch, "checked", "track", Some("track"), 0.2),
        ("slider", slider, "", "thumb", Some("thumb"), 0.5),
    ];
    for (widget, add, state, part, name, share) in cases {
        let states = match state {
            "" => String::new(),
            state => format!("\"{state}\""),
        };
        let patch = format!(
            "[[widgets.{widget}.rules]]\nstates = [{states}]\n{part}.fill = {gradient}\n\
             {part}.stroke = \"none\"\n"
        );
        let ends = |theme: &NtTheme| -> Result<[egui::Color32; 2], String> {
            let (picture, parts, rect) = third(theme, add)?;
            let rect = match name {
                Some(name) => parts.get(name).ok_or(format!("{widget}: no {name}"))?,
                None => rect,
            };
            let x = egui::lerp(rect.x_range(), share);
            let (top, bottom) = (rect.top() + 2.5, rect.bottom() - 2.5);
            Ok([top, bottom].map(|y| picture.at(egui::Color32::WHITE, egui::pos2(x, y))))
        };
        let [top, bottom] = ends(&patched_theme(Preset::MacosTahoe, &patch))?;
        assert!(
            top.r() > top.b() && bottom.b() > bottom.r(),
            "{widget}: {top:?} above, {bottom:?} below"
        );
        let [top, bottom] = ends(&NtTheme::preset(Preset::MacosTahoe))?;
        assert!(apart(top, bottom) <= 2, "{widget}: {top:?} and {bottom:?}");
    }
    Ok(())
}

/// On the way from rest to hover a button whose lower side has a colour of its own keeps it there,
/// while the other three sides pass from the one look's colour to the other's. The lower side took
/// the others' mixed colour until the way was over.
#[test]
fn a_side_of_its_own_stays_while_the_look_changes() {
    use super::motion::{Scene, enter};
    let stroke = |shared: &str| {
        let side = |color: &str| format!("{{ width = 2.0, paint = \"{color}\" }}");
        let (shared, own) = (side(shared), side("#ff00fe"));
        format!(
            "body.fill = \"#ffffff\"\nbody.stroke = {{ top = {shared}, right = {shared}, \
             bottom = {own}, left = {shared} }}\n"
        )
    };
    let patch = format!(
        "[[widgets.button.rules]]\nstates = []\n{}body.transition = {{ duration_ms = 200, \
         delay_ms = 0, timing = \"linear\" }}\n\
         body.fades = [{{ flags = [\"hover\"], unless = [], properties = [\"fill\", \"stroke\"], \
         drawn = \"both\", transition = {{ duration_ms = 200, delay_ms = 0, \
         timing = \"linear\" }} }}]\n\
         [[widgets.button.rules]]\nstates = [\"hover\"]\n{}",
        stroke("#404040"),
        stroke("#c0c0c0")
    );
    let theme = patched_theme(Preset::Windows11, &patch);
    let mut scene = Scene::new(&theme, |ui: &mut egui::Ui| ui.add(Button::new("Button")));
    let centre = scene.at(-900.0, vec![]).1.rect.center();
    let mut ends = |ms, events| {
        let (out, button) = scene.at(ms, events);
        let picture = Picture::of(&scene.ctx, out.shapes);
        let rect = button.rect;
        [rect.top().round() + 0.5, rect.bottom().round() - 0.5]
            .map(|y| picture.at(egui::Color32::WHITE, egui::pos2(centre.x, y)))
    };
    let own = egui::Color32::from_rgb(255, 0, 254);
    for (ms, events, shared) in [
        (-500.0, vec![], 0x40),
        (0.0, enter(centre), 0x40),
        (100.0, vec![], 0x80),
        (400.0, vec![], 0xc0),
    ] {
        let [top, bottom] = ends(ms, events);
        assert!(apart(bottom, own) <= 2, "{ms}: {bottom:?} below");
        let want = egui::Color32::from_gray(shared);
        assert!(apart(top, want) <= 3, "{ms}: {top:?} above");
    }
}

/// A check box and a radio button cast the layers their indicator states (macOS 15's dark check
/// box, fits.md S22, here stronger and lower to be read on one pixel), and under a theme that
/// states none, macos-tahoe, nothing lies round them: the pixel 2.5 points below the box is the
/// ground.
#[test]
fn an_indicator_casts_its_own_layers() -> Result<(), String> {
    for (widget, add) in [("checkbox", check_box as Add), ("radio", radio)] {
        let patch = format!(
            "[[widgets.{widget}.rules]]\nstates = []\nindicator.shadows = [{{ offset_x = 0.0, \
             offset_y = 4.0, blur = 0.0, spread = 0.0, color = \"#000000\", inset = false }}]\n"
        );
        let below = |theme: &NtTheme| -> Result<egui::Color32, String> {
            let (picture, parts, _) = third(theme, add)?;
            let rect = parts.get("indicator").ok_or("no indicator")?;
            let at = rect.center_bottom() + egui::vec2(0.0, 2.5);
            Ok(picture.at(egui::Color32::WHITE, at))
        };
        let cast = below(&patched_theme(Preset::MacosTahoe, &patch))?;
        assert!(cast.r() < 128, "{widget}: {cast:?}");
        let silent = below(&NtTheme::preset(Preset::MacosTahoe))?;
        assert_eq!(silent, egui::Color32::WHITE, "{widget}");
    }
    Ok(())
}

/// A disabled primary button has the outline its own part states, none under windows-11, where a
/// disabled push button has one: egui's own selected button takes the push button's.
#[test]
fn a_disabled_primary_button_has_its_own_outline() {
    let theme = NtTheme::preset(Preset::Windows11);
    let lines = |kind| {
        let ctx = installed(&theme);
        let add = |ui: &mut egui::Ui| ui.add(Button::new("Button").kind(kind).enabled(false));
        let _ = pass(&ctx, at(0.0), |ui| drop(add(ui)));
        let out = pass(&ctx, at(1.0), |ui| drop(add(ui)));
        flat(&out.shapes)
            .iter()
            .filter_map(as_rect)
            .filter(|rect| !rect.stroke.is_empty())
            .count()
    };
    assert_eq!(lines(ButtonKind::Primary), 0);
    assert!(lines(ButtonKind::Push) > 0);
}

/// A check box of 16 with corners of 7, past the 5 egui cuts them to (0.3 of 16): a pixel 2 in
/// from both sides of the corner lies outside the circle of 7 and is the ground, where egui's own
/// corner of 5 covered it.
#[test]
fn a_check_boxs_corner_is_the_stated_one_past_eguis_cut() -> Result<(), String> {
    let patch = |radius: f32| {
        format!(
            "[[widgets.checkbox.rules]]\nstates = []\nindicator.corners = {radius:.1}\n\
             indicator.stroke = \"none\"\nindicator.min_size = [16.0, 16.0]\n\
             indicator.max_size = [16.0, 16.0]\nindicator.fill = \"#ff0000\"\n"
        )
    };
    let corner = |radius: f32| -> Result<egui::Color32, String> {
        let theme = patched_theme(Preset::MacosTahoe, &patch(radius));
        let add = |ui: &mut egui::Ui| ui.add(CheckBox::new(&mut false, "Check"));
        let (picture, parts, _) = third(&theme, add)?;
        let rect = parts.get("indicator").ok_or("no indicator")?;
        assert!((rect.width() - 16.0).abs() < 0.1, "{rect:?}");
        let at = rect.min + egui::vec2(1.5, 1.5);
        Ok(picture.at(egui::Color32::WHITE, at))
    };
    // 5.5 from the centre of a corner of 7 on both axes: 7.78 away, 0.78 past it
    assert_eq!(corner(7.0)?, egui::Color32::WHITE);
    // 3.5 from the centre of a corner of 5: 4.95 away, half covered
    let five = corner(5.0)?;
    assert!(five.g() < 200, "{five:?}");
    Ok(())
}
