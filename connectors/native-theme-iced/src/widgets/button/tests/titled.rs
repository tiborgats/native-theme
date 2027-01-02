//! The line of a tool button that shows a text
//! (`toolbar.text_button_stroke`).

use native_theme::{Color, Corners, Paint, Stroke};

use super::*;

const RED: [u8; 3] = [0xff, 0, 0];
const BLACK: [u8; 3] = [0; 3];

/// macos-monterey with black square tool buttons, whose text gives them a
/// red line 2 wide, and which have none hovered and a green one pressed.
fn lined() -> ResolvedTheme {
    let stroke = |line| ToolbarRule::new().button(PartPatch::new().stroke(line));
    let line = |r, g| Stroke::uniform(2.0, Color::from_srgb8(r, g, 0, 0xff));
    let box_ = PartPatch::new()
        .fill(Paint::solid(Color::BLACK))
        .corners(Corners::NONE);
    let mut r = native_theme::Theme::preset(Preset::MacosMonterey).resolve(&ThemeContext::light());
    r.apply_patch(
        &ThemePatch::new()
            .toolbar(ToolbarRule::new().button(box_))
            .toolbar(stroke(Stroke::None).states(WidgetState::HOVER))
            .toolbar(stroke(line(0, 0xff)).states(WidgetState::PRESSED)),
    );
    r.toolbar.text_button_stroke = Some(line(0xff, 0));
    r
}

/// The box of `button` at rest and the pixel in the middle of its left
/// edge.
fn edge(button: Ours) -> Result<(Size, [u8; 3]), Box<dyn std::error::Error>> {
    let mut window = Window::new(framed(button), SIZE)?;
    let at = bounds(&window).ok_or("no button")?;
    let shot = window.shot(1.0);
    let (x, y) = (at.x as u32 + 1, at.center_y() as u32);
    let pixel = window.pixel(&shot, 1.0, x, y).ok_or("outside")?;
    Ok((at.size(), pixel))
}

/// MAC-54.2: a tool button that shows a text has the theme's line where
/// `toolbar.button` states none, with an icon beside the text too, and is no
/// larger for it; one with an icon alone has none. Without the field's
/// reading the edge is the fill's black.
#[test]
fn a_tool_button_with_a_text_has_its_line() -> TestResult {
    let r = lined();
    let mut without = r.clone();
    without.toolbar.text_button_stroke = None;
    let icon = || Icon::in_text_color(svg::Handle::from_memory(SQUARE.as_bytes()));
    let text = |r: &ResolvedTheme| labelled(r, ButtonKind::Toolbar, true);

    let (size, line) = edge(text(&r)?)?;
    assert_eq!(line, RED);
    assert_eq!(edge(text(&without)?)?, (size, BLACK));
    assert_eq!(edge(text(&r)?.icon(icon()))?.1, RED);
    let alone = Button::icon_only(&r, ButtonKind::Toolbar, icon())?.on_press_maybe(Some(()));
    assert_eq!(edge(alone)?.1, BLACK);
    Ok(())
}

/// A state's own line stands, one stated as none too: the text's line is
/// its where it states nothing, in the button's style function and in what
/// it reads beside that. Were the line the button's in every state, the
/// hovered one would be red.
#[test]
fn a_states_own_line_stands() -> TestResult {
    let r = lined();
    let [text, icon] =
        [true, false].map(|labelled| KindForm::of(&r, ButtonKind::Toolbar, labelled));
    let (text, icon) = (text?, icon?);
    for (status, state, own) in [
        (Status::Active, WidgetState::NONE, false),
        (Status::Hovered, WidgetState::HOVER, true),
        (Status::Pressed, WidgetState::PRESSED, true),
        (Status::Disabled, WidgetState::DISABLED, false),
    ] {
        let part = r.toolbar.button(state);
        assert_eq!(part.stated.contains(PartStated::STROKE), own, "{status:?}");
        let [with, without] = [&text, &icon].map(|form| (form.style)(&Theme::Light, status).border);
        let [beside, alone] = [&text, &icon].map(|form| form.look.state(false, status));
        let (beside, alone) = (beside.ok_or("no look")?, alone.ok_or("no look")?);
        assert_eq!(with == without, own, "{status:?}: the style function's");
        assert_eq!(beside.form == alone.form, own, "{status:?}: beside it");
    }
    Ok(())
}
