//! E4: the button that is on, its states' looks, its place in the Tab order and its node.

use super::*;

use crate::button::{Button, ButtonKind, Look, in_tool_margin};
use native_theme_egui::native_theme::{ButtonQuery, PartStyle, WidgetState as S};

/// How a test brings a button into a state before the pass it reads: none (at rest), the
/// pointer moved over it, the pointer pressed on it and held, or a Tab.
#[derive(Clone, Copy, Debug)]
pub(super) enum Drive {
    Rest,
    Hovered,
    Pressed,
    Focused,
}

/// Three passes of `add` on `ctx`: one to lay it out, one that brings it into `drive`'s state,
/// and the pass read, which draws the look of the state the second left.
pub(super) fn driven(
    ctx: &egui::Context,
    drive: Drive,
    mut add: impl FnMut(&mut egui::Ui) -> egui::Response,
) -> (egui::FullOutput, egui::Response) {
    let (_, laid) = response(ctx, idle(), &mut add);
    let centre = laid.rect.center();
    let input = match drive {
        Drive::Rest => idle(),
        Drive::Hovered => egui::RawInput {
            events: vec![egui::Event::PointerMoved(centre)],
            focused: true,
            ..Default::default()
        },
        Drive::Pressed => pointer(centre, true),
        Drive::Focused => tab(),
    };
    let _ = response(ctx, input, &mut add);
    response(ctx, idle(), &mut add)
}

/// What a pass painted of a button: the first rectangle of the response's own rect that shows
/// (a fill or a stroke), its fill and stroke; and the colour of the label `text`.
pub(super) type Painted = (Option<(egui::Color32, egui::Stroke)>, Option<egui::Color32>);

pub(super) fn painted(out: &egui::FullOutput, rect: egui::Rect, text: &str) -> Painted {
    let frame = rects(out)
        .into_iter()
        .find(|r| {
            (r.rect.center() - rect.center()).length() < 1.0
                && (r.rect.size() - rect.size()).length() < 2.0
                && (r.fill.a() > 0 || (r.stroke.width > 0.0 && r.stroke.color.a() > 0))
                && r.rect.is_positive()
        })
        .map(|r| (r.fill, r.stroke));
    let label = flat(&out.shapes).into_iter().find_map(|s| match s {
        egui::Shape::Text(t) if t.galley.text() == text => Some(t.fallback_color),
        _ => None,
    });
    (frame, label)
}

/// What a button draws in at one state: the fill, the outline's colour and width, and the
/// label's colour, each `None` where the scope's own look of the state is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Answer {
    fill: Option<egui::Color32>,
    pen: Option<(egui::Color32, f32)>,
    label: Option<egui::Color32>,
}

/// Where a value of [`Answer`] comes from: the scope's own look, the theme's value of the
/// button's own part at the very state, or (a tool button's label) the checked button text,
/// `button.label(CHECKED).color`.
#[derive(Clone, Copy, Debug)]
enum Source {
    Scope,
    Own,
    CheckedText,
}

/// kde-breeze light's answer for a push button (`button.body` and `.label`) or a tool button
/// (`toolbar.button` and `.button_label`) at `state`, `CHECKED` in it where the button is on,
/// written out from the preset's rules (`presets/kde.rs`, `button` and `toolbar`) by spec §10,
/// rules 0 and 0a, and §2, not computed: which of fill, outline and label the theme states for
/// the state, read at the state's own query, else the scope's own. The push button's rules:
/// HOVER, CHECKED, PRESSED and DISABLED state a fill, HOVER, PRESSED, FOCUS_VISIBLE and
/// DISABLED an outline, every state but FOCUS_VISIBLE a label colour. The tool button's: HOVER,
/// PRESSED and CHECKED a fill and an outline, HOVER and PRESSED with CHECKED an outline; its
/// label HOVER, PRESSED and DISABLED, none CHECKED, so on it is lettered in the checked button
/// text, disabled in the toolbar's disabled label.
fn answer(r: &Resolved, tool: bool, state: S) -> Answer {
    use Source::{CheckedText, Own, Scope};
    use native_theme_egui::native_theme::StyleQuery;
    use native_theme_egui::{
        fill_of, state_text_color_of, stroke_color_of, stroke_width_of, text_color_of,
    };
    let on = state.contains(S::CHECKED);
    let rest = state.difference(S::CHECKED);
    let focus = rest == S::FOCUS_VISIBLE;
    let (fill, pen, label) = match (tool, on) {
        (false, false) if focus => (Scope, Own, Scope),
        (false, false) => (Own, Own, Own),
        (false, true) => (Own, Scope, Own),
        (true, false) if rest == S::NONE || focus => (Scope, Scope, Scope),
        (true, false) if rest == S::DISABLED => (Scope, Scope, Own),
        (true, false) => (Own, Own, Own),
        (true, true) if rest == S::DISABLED => (Own, Own, Own),
        (true, true) => (Own, Own, CheckedText),
    };
    let (body, text) = if tool {
        let q = StyleQuery::new(state);
        (r.toolbar.button(q), r.toolbar.button_label(q))
    } else {
        let q = ButtonQuery::new(state);
        (r.button.body(q), r.button.label(q))
    };
    let checked_text = state_text_color_of(&r.button.label(ButtonQuery::new(S::CHECKED)));
    Answer {
        fill: matches!(fill, Own)
            .then(|| fill_of(&body, "the button's fill").ok().flatten())
            .flatten(),
        pen: matches!(pen, Own)
            .then(|| stroke_color_of(&body).zip(stroke_width_of(&body)))
            .flatten(),
        label: match label {
            Scope => None,
            Own => text_color_of(&text),
            CheckedText => checked_text,
        },
    }
}

/// The style of `role`'s scope in `variant` under `ctx`'s atlas.
fn scope_style(ctx: &egui::Context, role: Role, variant: RoleVariant) -> egui::Style {
    let mut style = None;
    let _ = pass(ctx, idle(), |ui| {
        ui.native_scope(role, variant, |ui| style = Some((**ui.style()).clone()));
    });
    style.unwrap()
}

/// What a button of the scope `style` is drawn in at `state`, `CHECKED` in it where it is on,
/// `answer` the theme's: each stated value, else the scope's own, egui's selected button's fill
/// and label while on (`visuals.selection`) and the scope's entry of the state otherwise (a
/// press `active`, the pointer over it `hovered`, else `inactive`: a focus is no press); the
/// outline in its stated colour composited over the fill drawn.
fn drawn_in(style: &egui::Style, state: S, answer: Answer, body: &PartStyle) -> Painted {
    let w = &style.visuals.widgets;
    let slot = if state.contains(S::PRESSED) {
        w.active
    } else if state.contains(S::HOVER) {
        w.hovered
    } else {
        w.inactive
    };
    let on = state.contains(S::CHECKED);
    let selection = style.visuals.selection;
    let fill = answer.fill.unwrap_or(if on {
        selection.bg_fill
    } else {
        slot.weak_bg_fill
    });
    let stroke = answer.pen.map_or(slot.bg_stroke, |(color, width)| {
        egui::Stroke::new(
            width,
            native_theme_egui::stroke_color_over(body, color, Some(fill)),
        )
    });
    let label = answer.label.unwrap_or(if on {
        selection.stroke.color
    } else {
        slot.fg_stroke.color
    });
    (Some((fill, stroke)), Some(label))
}

/// A push and a tool button, on and off, at rest, hovered, pressed, focused by a key and
/// disabled, under kde-breeze light: the frame's fill and outline and the label's colour are the
/// theme's answer for that state ([`answer`]) where it states one, else the scope's own look of
/// the state ([`drawn_in`]). A tool button that is off shows no frame at rest or disabled,
/// egui's `Inactive` look of a frame hidden while inactive. Both a stated and an unstated value
/// are compared on each kind, so neither branch is untested. The tool button is let take the
/// focus (`toolbar.button_focus = "tab_and_click"`; kde-breeze's takes none), so a key reaches
/// it.
#[test]
fn a_button_that_is_on_takes_each_states_look() -> TestResult {
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[widgets.toolbar]\nbutton_focus = \"tab_and_click\"\n",
    );
    let r = light(&theme);
    assert_ne!(
        answer(&r, false, S::NONE),
        answer(&r, false, S::CHECKED),
        "the test proves nothing"
    );
    assert_ne!(
        answer(&r, true, S::DISABLED | S::CHECKED).label,
        answer(&r, true, S::CHECKED).label,
        "a disabled tool button that is on is lettered as one that is enabled"
    );
    let drives = [
        (Drive::Rest, S::NONE, true),
        (Drive::Hovered, S::HOVER, true),
        (Drive::Pressed, S::HOVER | S::PRESSED, true),
        (Drive::Focused, S::FOCUS_VISIBLE, true),
        (Drive::Rest, S::DISABLED, false),
    ];
    for (kind, tool) in [(ButtonKind::Push, false), (ButtonKind::Tool, true)] {
        let role = if tool { Role::Toolbar } else { Role::Button };
        let (mut stated, mut unstated) = (0, 0);
        for selected in [false, true] {
            let checked = if selected { S::CHECKED } else { S::NONE };
            for (drive, state, enabled) in drives {
                let ctx = installed(&theme);
                let add = |ui: &mut egui::Ui| {
                    ui.add(
                        Button::new("Bold")
                            .kind(kind)
                            .selected(selected)
                            .enabled(enabled),
                    )
                };
                let (out, shown) = driven(&ctx, drive, add);
                let (frame, label) = painted(&out, shown.rect, "Bold");
                let said = answer(&r, tool, state | checked);
                let variant = match (enabled, selected) {
                    (false, true) => RoleVariant::SelectedDisabled,
                    (false, false) => RoleVariant::Disabled,
                    (true, true) => RoleVariant::Selected,
                    (true, false) => RoleVariant::Normal,
                };
                let body = if tool {
                    r.toolbar.button(state | checked)
                } else {
                    r.button.body(ButtonQuery::new(state | checked))
                };
                let (want_frame, want_label) = drawn_in(
                    &scope_style(&ctx, role, variant),
                    state | checked,
                    said,
                    &body,
                );
                let at = format!("{kind:?}, on {selected}, {drive:?} {state:?}");
                for value in [
                    said.fill.is_some(),
                    said.pen.is_some(),
                    said.label.is_some(),
                ] {
                    if value {
                        stated += 1;
                    } else {
                        unstated += 1;
                    }
                }
                if tool && !selected && matches!(state, S::NONE | S::DISABLED) {
                    assert_eq!(frame, None, "{at}: no frame at rest");
                } else {
                    assert_eq!(frame, want_frame, "{at}: the frame");
                }
                assert_eq!(label, want_label, "{at}: the label");
            }
        }
        assert!(
            stated > 0 && unstated > 0,
            "{kind:?}: stated {stated}, unstated {unstated}: the test proves nothing"
        );
    }
    Ok(())
}

/// Tool buttons keep `toolbar.button(NONE).margin` round their boxes (kde-more.md K149: Breeze's
/// is 1 a side): in a row with no gap between items the first stands its left margin in from
/// the row's edge, the next its right and left margins from it, and the row is as tall as a
/// button and its top and bottom margins.
#[test]
fn tool_buttons_keep_their_margin() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let m = crate::button::tool_margin(&r).map_err(|home| format!("{home} is not a length"))?;
    assert!(
        m.left > 0 && m.right > 0 && m.top > 0 && m.bottom > 0,
        "kde-breeze states no tool button margin, so this proves nothing: {m:?}"
    );
    let ctx = installed(&theme);
    let mut got = None;
    for _ in 0..2 {
        let _ = pass(&ctx, idle(), |ui| {
            let row = ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let tool = || Button::new("Bold").kind(ButtonKind::Tool);
                [ui.add(tool()), ui.add(tool())]
            });
            got = Some((ui.min_rect().left(), row.response.rect, row.inner));
        });
    }
    let (left, row, [first, second]) = got.ok_or("no pass")?;
    assert_eq!(first.rect.left() - left, f32::from(m.left), "{first:?}");
    assert_eq!(
        second.rect.left() - first.rect.right(),
        f32::from(m.right + m.left),
        "{first:?} {second:?}"
    );
    assert_eq!(
        row.height(),
        first.rect.height() + f32::from(m.top + m.bottom),
        "{row:?} {first:?}"
    );
    Ok(())
}

/// Push buttons keep `button.body(NONE).margin` round their frames, every kind of them
/// (kde-more.md K180, K261, K262: Breeze's box is 1 a side larger than the frame it draws): in a
/// row with no gap between items the first frame stands 1 in from the row's edge, the next 2 from
/// it, and the row is as tall as a frame and 2; a short label's box is 84 wide, its frame 82, at
/// 7, 10 and 14 pt, with an icon too.
#[test]
fn push_buttons_keep_their_margin_round_their_frames() -> TestResult {
    let sized = egui::load::SizedTexture::new(egui::TextureId::User(3), [16.0, 16.0]);
    let icon = || egui::Image::from_texture(sized).alt_text("Open");
    for points in [7.0, 10.0, 14.0] {
        let theme = rows::breeze(points);
        let r = light(&theme);
        let m = r.button.body(S::NONE).margin;
        assert_eq!(
            (m.top, m.right, m.bottom, m.left),
            (1.0, 1.0, 1.0, 1.0),
            "{points} pt: kde-breeze's button margin (K261)"
        );
        let ctx = installed(&theme);
        for kind in [
            ButtonKind::Push,
            ButtonKind::Default,
            ButtonKind::Primary,
            ButtonKind::Flat,
        ] {
            for pictured in [false, true] {
                let button = || match pictured {
                    true => Button::new((icon(), "OK")).kind(kind),
                    false => Button::new("OK").kind(kind),
                };
                let mut got = None;
                for _ in 0..2 {
                    let _ = pass(&ctx, idle(), |ui| {
                        let row = ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            [ui.add(button()), ui.add(button())]
                        });
                        got = Some((ui.min_rect().left(), row.response.rect, row.inner));
                    });
                }
                let at = format!("{points} pt, {kind:?}, icon {pictured}");
                let (left, row, [first, second]) = got.ok_or("no pass")?;
                let frame = first.rect;
                assert_eq!(frame.left() - left, 1.0, "{at}: {frame:?}");
                assert_eq!(second.rect.left() - frame.right(), 2.0, "{at}");
                assert_eq!(row.height(), frame.height() + 2.0, "{at}: {row:?}");
                assert_eq!((frame.width(), row.width()), (82.0, 2.0 * 84.0), "{at}");
            }
        }
    }
    Ok(())
}

/// An application's own `egui::Button` in `button::in_tool_margin` stands in a tool bar (a
/// `Role::Toolbar` scope's row, as the showcase's) as the crate's tool button does: as tall, in
/// the same margin, each its own height, centred in the row, not stretched to it (kde-more.md
/// K266). The row makes a button 48 tall, as a bar whose height the theme states can, more than
/// the label, padding and margin need (30 under kde-breeze at 10 pt), so each box stands 9 below
/// the row's top and 9 above its bottom.
#[test]
fn an_egui_button_in_a_tool_margin_matches_a_tool_button() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let m = crate::button::tool_margin(&light(&theme))
        .map_err(|home| format!("{home} is not a length"))?;
    assert!(
        m.top > 0 && m.bottom > 0,
        "kde-breeze states no tool button margin, so this proves nothing: {m:?}"
    );
    let ctx = installed(&theme);
    let mut got = None;
    for _ in 0..2 {
        let _ = pass(&ctx, idle(), |ui| {
            let row = 48.0;
            let bar = ui.native_scope(Role::Toolbar, RoleVariant::Normal, |ui| {
                ui.spacing_mut().interact_size.y = row;
                let pair = ui.horizontal(|ui| {
                    let own = crate::button::in_tool_margin(ui, |ui| ui.button("Bold"));
                    let tool = ui.add(Button::new("Bold").kind(ButtonKind::Tool));
                    (own, tool)
                });
                (row, pair.response.rect, pair.inner)
            });
            got = Some(bar.inner);
        });
    }
    let (row, bar, (own, tool)) = got.ok_or("no pass")?;
    assert_eq!(own.rect.height(), tool.rect.height(), "{own:?} {tool:?}");
    assert_eq!(bar.height(), row, "{bar:?}");
    let boxed = own.rect.height() + f32::from(m.top + m.bottom);
    assert_eq!(boxed, 30.0, "{own:?}");
    for frame in [own.rect, tool.rect] {
        assert_eq!(
            frame.top() - f32::from(m.top) - bar.top(),
            9.0,
            "{frame:?} {bar:?}"
        );
        assert_eq!(bar.bottom() - frame.bottom() - f32::from(m.bottom), 9.0);
    }
    Ok(())
}

/// A tool button the theme states no padding for is padded as the push button, without the line
/// it has not: under material-3, and there with a push button of windows-11's line and padding
/// (`button.body(NONE).padding` 5 above, 11 at the sides, its line 1), where a 16 point icon
/// stands in 38 x 26, as in 0.8.2; an application's own button in `button::in_tool_margin` the
/// same.
#[test]
fn a_tool_button_without_a_padding_takes_the_push_buttons() -> TestResult {
    let mut wrong = Vec::new();
    let lined = "[[widgets.button.rules]]\nstates = []\n\
        body.padding = { top = 5.0, right = 11.0, bottom = 5.0, left = 11.0 }\n\
        body.stroke = { width = 1.0, color = \"#0000000f\", align = \"outside\" }\n";
    for (preset, patch) in [(Preset::Material3, ""), (Preset::Material3, lined)] {
        let theme = patched_theme(preset, patch);
        let r = light(&theme);
        assert!(
            native_theme_egui::padding_of(&r.toolbar.button(S::NONE))
                .iter()
                .all(Option::is_none),
            "{preset:?} states a tool button's padding, so this proves nothing"
        );
        let [Some(top), _, _, Some(left)] = native_theme_egui::padding_of(&r.button.body(S::NONE))
        else {
            return Err(format!("{preset:?} states no push button padding").into());
        };
        let ctx = installed(&theme);
        let side = 16.0;
        let mut got = None;
        for _ in 0..2 {
            let _ = pass(&ctx, idle(), |ui| {
                let bar = ui.native_scope(Role::Toolbar, RoleVariant::Normal, |ui| {
                    let icon = || egui::Atom::paint(egui::Vec2::splat(side), |_, _| {});
                    let tool = ui.add(Button::new(icon()).kind(ButtonKind::Tool));
                    let own = in_tool_margin(ui, |ui| ui.add(egui::Button::new(icon())));
                    [tool, own].map(|laid| laid.rect.size())
                });
                got = Some(bar.inner);
            });
        }
        let want = egui::vec2(2.0f32.mul_add(left, side), 2.0f32.mul_add(top, side));
        for size in got.ok_or("no pass")? {
            if (size - want).length() > 0.01 {
                wrong.push(format!("{preset:?}: {size:?} in place of {want:?}"));
            }
        }
        if patch == lined {
            assert_eq!(want, egui::vec2(38.0, 26.0));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// K266's odd point below is the theme's `toolbar.item_centring`: adwaita lays a widget 31 high
/// in `button::in_tool_margin` in a row of 48 by egui's own centring of the row, not on
/// floor(spare / 2) below its top; with `odd_pixel_below` stated by a patch, there.
#[test]
fn a_tool_box_stands_odd_point_below_where_the_theme_states_it() -> TestResult {
    let mut tops = Vec::new();
    for stated in [false, true] {
        let toml = if stated {
            "[widgets.toolbar]\nitem_centring = \"odd_pixel_below\"\n"
        } else {
            "[widgets.toolbar]\n"
        };
        let theme = patched_theme(Preset::Adwaita, toml);
        let m = crate::button::tool_margin(&light(&theme))
            .map_err(|home| format!("{home} is not a length"))?;
        let ctx = installed(&theme);
        let (row, high) = (48.0, 31.0);
        let mut got = None;
        for _ in 0..3 {
            let _ = pass(&ctx, idle(), |ui| {
                let bar = ui.native_scope(Role::Toolbar, RoleVariant::Normal, |ui| {
                    ui.spacing_mut().interact_size.y = row;
                    let shown = ui.horizontal(|ui| {
                        crate::button::in_tool_margin(ui, |ui| {
                            ui.allocate_exact_size(egui::vec2(20.0, high), egui::Sense::click())
                                .0
                        })
                    });
                    (shown.response.rect, shown.inner)
                });
                got = Some(bar.inner);
            });
        }
        let (bar, widget) = got.ok_or("no pass")?;
        let spare = row - high - f32::from(m.top + m.bottom);
        assert!(
            spare % 2.0 == 1.0,
            "an odd spare height, else this proves nothing: {spare}"
        );
        let above = widget.top() - f32::from(m.top) - bar.top();
        let floor = (spare / 2.0).floor();
        assert_eq!(
            stated,
            (above - floor).abs() < 0.001,
            "stated {stated}: {above} below"
        );
        tops.push(above);
    }
    assert_ne!(tops[0], tops[1], "{tops:?}");
    Ok(())
}

/// A tool box whose room in the row is no whole number of points keeps its button where the
/// whole points put it, floor(spare / 2) below the row's top, the part of a point left below it
/// inside the box: egui's centring of the row has no box shorter than the row to move. A widget
/// 30.4 high in `button::in_tool_margin` in a row of 48.
#[test]
fn a_tool_box_keeps_a_part_of_a_point_below_its_button() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let m = crate::button::tool_margin(&light(&theme))
        .map_err(|home| format!("{home} is not a length"))?;
    let ctx = installed(&theme);
    let (row, high) = (48.0, 30.4);
    let mut got = None;
    for _ in 0..3 {
        let _ = pass(&ctx, idle(), |ui| {
            let bar = ui.native_scope(Role::Toolbar, RoleVariant::Normal, |ui| {
                ui.spacing_mut().interact_size.y = row;
                let shown = ui.horizontal(|ui| {
                    crate::button::in_tool_margin(ui, |ui| {
                        ui.allocate_exact_size(egui::vec2(20.0, high), egui::Sense::click())
                            .0
                    })
                });
                (shown.response.rect, shown.inner)
            });
            got = Some(bar.inner);
        });
    }
    let (bar, widget) = got.ok_or("no pass")?;
    let spare = row - high - f32::from(m.top + m.bottom);
    let above = (spare / 2.0).floor();
    assert_eq!(bar.height(), row, "{bar:?}");
    assert!(
        (widget.top() - f32::from(m.top) - bar.top() - above).abs() < 0.001,
        "{widget:?} in {bar:?}: not {above} below the row's top"
    );
    Ok(())
}

/// A text-only tool button is its own height, the text line and 12, alone in a tool bar and
/// beside a tool button of a 22 px icon (kde-more.md K266, K174, Noto Sans as `rows::breeze`
/// sets it): 29, 30, 32, 33, 34, 37 and 38 at 9, 10, 10.5, 11, 12, 13.5 and 14 pt; a bar of them
/// (egui's top panel in the toolbar's frame round a `Role::Toolbar` row, as the showcase's) the
/// button and 12, 42 at 10 pt; beside the icon button, 34, the row the taller of the two, each
/// button centred in it, the odd point below: at 10 pt 30 high 2 below the row's top and 2 above
/// its bottom, before the icon button and after it, at 9 pt 2 and 3, at 10.5 pt 1 and 1, at
/// 11 pt 0 and 1, and the icon button at 13.5 pt 1 and 2; the same at scales 1 and 2, the top
/// the row's and floor(spare / 2) in whole points, as Qt's integer centring (the half point at
/// scale 2 below, never above). Hack 10 pt's 28, its bar 40, 3 below the row's top and 3 above
/// its bottom beside the icon button, from Hack 3.003's line metrics as the KDE reader reads
/// them (K175, K266).
#[test]
fn a_text_only_tool_button_is_its_own_height_centred_in_its_row() -> TestResult {
    use native_theme_egui::{PanelSide, Surface};
    let sized = egui::load::SizedTexture::new(egui::TextureId::User(3), [22.0, 22.0]);
    let icon = || egui::Image::from_texture(sized);
    let text = |words: &'static str| Button::new(words).kind(ButtonKind::Tool);
    let pictured_high = 34.0;
    use native_theme_egui::native_theme::{FaceLineMetrics, FontSize, OsFont, SystemOverrides};
    let mut wrong = Vec::new();
    // Hack 10 pt as the KDE reader reads Hack 3.003's line metrics (kde-more.md K175: OS/2's
    // win values 1901 and 483 of 2048), the face egui draws in left as it is: the heights follow
    // the theme's text line, not the face drawn
    let hack = || {
        let mut system = SystemOverrides::default();
        let font = OsFont::new(
            Some("Hack".into()),
            Some(FontSize::Pt(10.0)),
            None,
            None,
            None,
        )
        .with_line_metrics(FaceLineMetrics::new(2048, 1901, 483));
        system.ui_font = Some(font);
        NtTheme::preset(Preset::KdeBreeze).with_system_overrides(system)
    };
    let fonts = [
        (9.0, 29.0),
        (10.0, 30.0),
        (10.5, 32.0),
        (11.0, 33.0),
        (12.0, 34.0),
        (13.5, 37.0),
        (14.0, 38.0),
    ]
    .map(|(points, high)| (format!("{points} pt"), rows::breeze(points), high));
    for (font, theme, high, ppp) in fonts
        .into_iter()
        .chain([("Hack 10 pt".to_owned(), hack(), 28.0)])
        .flat_map(|(font, theme, high)| {
            [1.0, 2.0].map(|ppp| (font.clone(), theme.clone(), high, ppp))
        })
    {
        let ctx = installed(&theme);
        ctx.set_pixels_per_point(ppp);
        let lay = |with_icon: bool| {
            let mut got = (egui::Rect::NOTHING, Vec::new(), egui::Rect::NOTHING);
            for _ in 0..3 {
                let _ = pass(&ctx, idle(), |ui| {
                    let frame = ui.native_frame(Surface::Panel(PanelSide::Top));
                    let line = ui.native_separator_line(Surface::Panel(PanelSide::Top));
                    let shown = ui.native_scope(Role::Toolbar, RoleVariant::Normal, |ui| {
                        let bar = egui::Panel::top("bar").frame(frame);
                        bar.show_separator_line(line).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let mut rects = vec![ui.add(text("Save")).rect];
                                if with_icon {
                                    rects.push(ui.add(icon_tool(icon())).rect);
                                }
                                rects.push(ui.add(text("W")).rect);
                                rects
                            })
                        })
                    });
                    let panel = shown.inner;
                    let row = panel.inner.response.rect;
                    got = (panel.response.rect, panel.inner.inner, row);
                });
            }
            got
        };
        let case = format!("{font} at {ppp}");
        // each button's frame 1 inside its box (K149, K266), its top whole points below the
        // row's, so at scale 2 not on the half egui's `Align::Center` takes
        // (design-device-pixel-rules §2)
        let centred = |wrong: &mut Vec<String>, frame: egui::Rect, row: egui::Rect, high: f32| {
            let above = ((row.height() - high) / 2.0).floor();
            let (top, bottom) = (
                frame.top() - 1.0 - row.top(),
                row.bottom() - frame.bottom() - 1.0,
            );
            if frame.height() + 2.0 != high || top != above || top + bottom + high != row.height() {
                wrong.push(format!(
                    "{case}: {frame:?}, not {high} high centred in {row:?}: {top} above, {bottom} below"
                ));
            }
        };
        let (bar, alone, row) = lay(false);
        for frame in alone {
            centred(&mut wrong, frame, row, high);
        }
        if row.height() != high || bar.height() != high + 12.0 {
            wrong.push(format!("{case}: a bar {bar:?} round {row:?}"));
        }
        let (_, beside, row) = lay(true);
        let [first, pictured, last] = beside[..] else {
            return Err(format!("{case}: three buttons, got {beside:?}").into());
        };
        if row.height() != high.max(pictured_high) {
            wrong.push(format!("{case}: the row beside an icon button {row:?}"));
        }
        centred(&mut wrong, pictured, row, pictured_high);
        for frame in [first, last] {
            centred(&mut wrong, frame, row, high);
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// A tool row of buttons of two heights (K266's text, icon and text) in a `ScrollArea` keeps what
/// it knows of its height where the area scrolls it: once settled, a pass at a new offset lays it
/// without a discard, its buttons centred as before.
#[test]
fn a_scrolled_tool_row_is_laid_without_a_discard() -> TestResult {
    let sized = egui::load::SizedTexture::new(egui::TextureId::User(3), [22.0, 22.0]);
    let ctx = installed(&rows::breeze(10.0));
    let mut discarded = Vec::new();
    let mut tops = Vec::new();
    let lay = |offset: f32, discarded: &mut Vec<(f32, bool)>| {
        let mut row = egui::Rect::NOTHING;
        let mut save = egui::Rect::NOTHING;
        let _ = pass(&ctx, idle(), |ui| {
            egui::ScrollArea::vertical()
                .max_height(200.0)
                .vertical_scroll_offset(offset)
                .show(ui, |ui| {
                    ui.add_space(100.0);
                    let shown = ui.native_scope(Role::Toolbar, RoleVariant::Normal, |ui| {
                        ui.horizontal(|ui| {
                            let first = ui.add(Button::new("Save").kind(ButtonKind::Tool)).rect;
                            let _ = ui.add(icon_tool(egui::Image::from_texture(sized)));
                            let _ = ui.add(Button::new("W").kind(ButtonKind::Tool));
                            first
                        })
                    });
                    row = shown.inner.response.rect;
                    save = shown.inner.inner;
                    ui.add_space(400.0);
                });
            discarded.push((offset, ui.ctx().will_discard()));
        });
        save.top() - row.top()
    };
    for _ in 0..3 {
        let _ = lay(0.0, &mut discarded);
    }
    discarded.clear();
    for offset in [3.0, 6.0, 9.0, 12.0] {
        tops.push(lay(offset, &mut discarded));
    }
    let asked: Vec<_> = discarded.iter().filter(|(_, asked)| *asked).collect();
    assert!(asked.is_empty(), "discards at {asked:?}");
    let first = tops.first();
    assert!(tops.iter().all(|top| Some(top) == first), "{tops:?}");
    Ok(())
}

/// A tool button showing `icon` alone.
fn icon_tool(icon: egui::Image<'static>) -> Button<'static> {
    Button::new(icon).kind(ButtonKind::Tool)
}

/// Where the theme states no `toolbar.button(NONE).margin` (material-3, macos-monterey), a tool
/// button is its own height, its icon (`toolbar.button_icon(NONE).size`)
/// and the padding egui frames it in, not the row's: in a `Role::Toolbar` row that makes a button
/// 48 tall, as a bar whose height the theme states can, it is the icon, the push button's stated
/// padding above (the scope's own, the mean of that button's above and below, where the theme
/// states the tool button a padding at its sides alone, as macos-monterey does) and the scope's
/// resting border at each side (as `egui::Button` frames it,
/// `Frame::apply_stroke_and_expansion_without_layout_shift`), as tall as in a row that makes one
/// no height, and centred in the row, the odd point below as under kde-breeze (K266), the rule
/// gpui's tool bar centres by too, for every preset until 0.8.4 measures the other platforms. So
/// is an application's own
/// `egui::Button` in `button::in_tool_margin` beside it.
#[test]
fn a_tool_button_with_no_margin_is_its_own_height() -> TestResult {
    for preset in [Preset::Material3, Preset::MacosMonterey] {
        let theme = NtTheme::preset(preset);
        let r = light(&theme);
        let m = crate::button::tool_margin(&r)
            .map_err(|home| format!("{preset:?}: {home} is not a length"))?;
        assert_eq!(
            m,
            egui::Margin::ZERO,
            "{preset:?} states a tool button margin, so this proves nothing"
        );
        let size = r.toolbar.button_icon(S::NONE).size;
        let [Some(padding), ..] = native_theme_egui::padding_of(&r.button.body(S::NONE)) else {
            return Err(format!("{preset:?} states no push button padding above").into());
        };
        let tool = native_theme_egui::padding_of(&r.toolbar.button(S::NONE));
        let beside = tool.iter().any(Option::is_some);
        let sized = egui::load::SizedTexture::new(egui::TextureId::User(3), [size, size]);
        let icon = || egui::Image::from_texture(sized);
        let ctx = installed(&theme);
        let mut got = Vec::new();
        let mut framed = 0.0;
        for _ in 0..2 {
            got.clear();
            let _ = pass(&ctx, idle(), |ui| {
                ui.native_scope(Role::Toolbar, RoleVariant::Normal, |ui| {
                    let border = ui.visuals().widgets.inactive.bg_stroke.width;
                    let padding = if beside {
                        ui.spacing().button_padding.y
                    } else {
                        padding
                    };
                    framed = size + 2.0 * (padding.round() + (-border).round() + border);
                    for row in [48.0, 0.0] {
                        ui.spacing_mut().interact_size.y = row;
                        let pair = ui.horizontal(|ui| {
                            let tool = ui.add(Button::new(icon()).kind(ButtonKind::Tool));
                            let own = crate::button::in_tool_margin(ui, |ui| {
                                ui.add(egui::Button::new(icon()))
                            });
                            (tool.rect, own.rect)
                        });
                        got.push((row, pair.response.rect, pair.inner));
                    }
                });
            });
        }
        let [(_, bar, (tool, own)), (_, _, (alone, _))] = got.as_slice() else {
            return Err(format!("{preset:?}: two rows, got {got:?}").into());
        };
        // no lower than the theme's least height (macos-monterey's 22 round an icon of 20), which
        // an application gives its own button
        let least = r.toolbar.button(S::NONE).min_size[1].unwrap_or_default();
        let high = framed.max(least);
        assert_eq!(tool.height(), high, "{preset:?}: {tool:?}, icon {size}");
        assert_eq!(
            tool.height(),
            alone.height(),
            "{preset:?}: {tool:?} {alone:?}"
        );
        assert_eq!(own.height(), framed, "{preset:?}: {own:?} {tool:?}");
        assert_eq!(bar.height(), 48.0, "{preset:?}: {bar:?}");
        assert!(
            (tool.center().y - bar.center().y).abs() <= 0.5,
            "{preset:?}: {tool:?} centred in {bar:?}"
        );
    }
    Ok(())
}

/// A button focused by the program (`Response::request_focus`), with no key, asks `FOCUSED`,
/// for which kde-breeze states no outline: it is drawn in the scope's own resting outline, the
/// `inactive` entry (a focus is no press; egui would draw it in its pressed `active` entry), not
/// the Highlight pen kde-breeze states for a focus that followed a key (`FOCUS_VISIBLE`) by a
/// rule of its own.
#[test]
fn a_button_focused_by_the_program_takes_the_focused_look() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    use native_theme_egui::native_theme::PartStated;
    let r = light(&theme);
    let ruled = |state| {
        r.button
            .body(ButtonQuery::new(state))
            .from_state
            .contains(PartStated::STROKE)
    };
    assert!(!ruled(S::FOCUSED), "kde-breeze states a FOCUSED outline");
    assert!(
        ruled(S::FOCUS_VISIBLE),
        "kde-breeze pens no focus that followed a key"
    );
    let ctx = installed(&theme);
    let own = scope_style(&ctx, Role::Button, RoleVariant::Normal)
        .visuals
        .widgets
        .inactive
        .bg_stroke;
    let mut first = true;
    let mut add = |ui: &mut egui::Ui| {
        let shown = ui.add(Button::new("OK"));
        if first {
            shown.request_focus();
            first = false;
        }
        shown
    };
    let _ = response(&ctx, idle(), &mut add);
    let (out, shown) = response(&ctx, idle(), &mut add);
    assert!(shown.has_focus());
    let (frame, _) = painted(&out, shown.rect, "OK");
    let (_, stroke) = frame.ok_or("a frame")?;
    assert_eq!(stroke, own);
    Ok(())
}

/// A button that is on keeps its look at rest under the pointer and pressed only where the theme
/// states its value for `CHECKED` by neither of spec §2's two queries (`from_state`): on every
/// preset, each value first stated by a rule of no state, which clears the bit of the query at
/// `CHECKED` alone, a rule for `CHECKED | HOVER` (`CHECKED | PRESSED`) alone gives that rule's
/// value in that state ([`Look::of`] at `CHECKED | HOVER`, and `CHECKED | HOVER | PRESSED`
/// pressed), and a rule for `HOVER` (`PRESSED`) alone gives the value at rest while on, which the
/// scope's own look of the state holds: the push button's and the flat button's fill, label
/// colour and outline, the tool button's fill and label colour.
#[test]
fn a_checked_look_takes_a_rule_for_its_state_with_checked() -> TestResult {
    use native_theme_egui::native_theme::ThemePatch;
    type Read = fn(&Look) -> Option<(egui::Color32, Option<f32>)>;
    /// A site: its name, the button's kind, the rule's widget and property, the base and the
    /// patched values, how the look reads it, and the patched width.
    type Site = (
        &'static str,
        ButtonKind,
        (&'static str, &'static str),
        [&'static str; 2],
        Read,
        Option<f32>,
    );
    let magenta = egui::Color32::from_rgb(0xff, 0, 0xff);
    let colours = ["\"#101010\"", "\"#ff00ff\""];
    let lines = [
        "{ width = 1.0, color = \"#101010\" }",
        "{ width = 2.0, color = \"#ff00ff\" }",
    ];
    let fill: Read = |look| look.fill.map(|c| (c, None));
    let label: Read = |look| look.label.map(|c| (c, None));
    let pen: Read = |look| look.stroke_color.map(|c| (c, look.stroke_width));
    let sites: [Site; 8] = [
        (
            "push fill",
            ButtonKind::Push,
            ("button", "body.fill"),
            colours,
            fill,
            None,
        ),
        (
            "push label",
            ButtonKind::Push,
            ("button", "label.color"),
            colours,
            label,
            None,
        ),
        (
            "push outline",
            ButtonKind::Push,
            ("button", "body.stroke"),
            lines,
            pen,
            Some(2.0),
        ),
        (
            "flat fill",
            ButtonKind::Flat,
            ("button", "body.fill"),
            colours,
            fill,
            None,
        ),
        (
            "flat label",
            ButtonKind::Flat,
            ("button", "label.color"),
            colours,
            label,
            None,
        ),
        (
            "flat outline",
            ButtonKind::Flat,
            ("button", "body.stroke"),
            lines,
            pen,
            Some(2.0),
        ),
        (
            "tool fill",
            ButtonKind::Tool,
            ("toolbar", "button.fill"),
            colours,
            fill,
            None,
        ),
        (
            "tool label",
            ButtonKind::Tool,
            ("toolbar", "button_label.color"),
            colours,
            label,
            None,
        ),
    ];
    let mut misses = Vec::new();
    for (site, kind, (widget, property), [base, value], read, width) in sites {
        let drawn = Some((magenta, width));
        let base = format!("[[widgets.{widget}.rules]]\nstates = []\n{property} = {base}\n");
        for (state, flag) in [(S::HOVER, "hover"), (S::HOVER | S::PRESSED, "pressed")] {
            for (states, stated) in [
                (format!("\"checked\", \"{flag}\""), true),
                (format!("\"{flag}\""), false),
            ] {
                let patch = format!(
                    "{base}[[widgets.{widget}.rules]]\nstates = [{states}]\n{property} = {value}\n"
                );
                let patch = ThemePatch::from_toml(&patch)?;
                for &preset in Preset::ALL {
                    let r = NtTheme::preset(preset)
                        .with_patch(patch.clone())
                        .resolve(&ThemeContext::light());
                    let look = |state| read(&Look::of(&r, kind, state, &mut Vec::new()));
                    let got = look(S::CHECKED | state);
                    let rest = look(S::CHECKED);
                    let expected = if stated { drawn } else { rest };
                    if got != expected || (stated && rest == drawn) {
                        misses.push(format!(
                            "{site}, {preset:?}, a rule for [{states}]: {got:?}, not \
                             {expected:?} (at rest {rest:?})"
                        ));
                    }
                }
            }
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
    Ok(())
}

/// A tool button that is on whose label colour the toolbar states for `CHECKED` by neither of
/// spec §2's two queries is lettered, disabled, in the toolbar's disabled label where a rule for
/// `DISABLED` states one (the tool bar's disabled text), else, over a fill the toolbar states, in
/// the checked button text, `button.label(CHECKED).color`, where a rule for `CHECKED` states it
/// ([`Look::of`]), and with no such fill in the scope's; a rule
/// for `HOVER` or `PRESSED` alone does not change it; where the toolbar states its own, that one. On every preset, with a rule for `CHECKED` stating the
/// button's checked label patched in, and one for `DISABLED` stating the toolbar's.
#[test]
fn a_tool_button_that_is_on_falls_back_to_the_checked_button_text() -> TestResult {
    use native_theme_egui::native_theme::{StyleQuery, TextStated, ThemePatch};
    let magenta = egui::Color32::from_rgb(0xff, 0, 0xff);
    let grey = egui::Color32::from_rgb(0x10, 0x10, 0x10);
    let dim = egui::Color32::from_rgb(0x20, 0x20, 0x20);
    let button = "[[widgets.button.rules]]\nstates = [\"checked\"]\nlabel.color = \"#ff00ff\"\n";
    let toolbar =
        "[[widgets.toolbar.rules]]\nstates = [\"checked\"]\nbutton_label.color = \"#101010\"\n";
    let stateless = "[[widgets.toolbar.rules]]\nstates = []\nbutton_label.color = \"#101010\"\n";
    let disabled =
        "[[widgets.toolbar.rules]]\nstates = [\"disabled\"]\nbutton_label.color = \"#202020\"\n";
    let mut misses = Vec::new();
    for (patch, want, what) in [
        (
            format!("{stateless}{button}"),
            Some(magenta),
            "the toolbar states none",
        ),
        (
            format!("{button}{toolbar}"),
            Some(grey),
            "the toolbar states its own",
        ),
        (
            format!("{stateless}{button}{disabled}"),
            None,
            "the toolbar states its disabled label",
        ),
    ] {
        let patch = ThemePatch::from_toml(&patch)?;
        for &preset in Preset::ALL {
            let r = NtTheme::preset(preset)
                .with_patch(patch.clone())
                .resolve(&ThemeContext::light());
            for state in [
                S::NONE,
                S::HOVER,
                S::HOVER | S::PRESSED,
                S::FOCUS_VISIBLE,
                S::DISABLED,
            ] {
                let label = r.toolbar.button_label(StyleQuery::new(state));
                let want = match want {
                    // a rule for `DISABLED` states the toolbar's disabled label (kde-breeze's)
                    Some(fallback)
                        if fallback == magenta
                            && state == S::DISABLED
                            && label.from_state.contains(TextStated::COLOR) =>
                    {
                        native_theme_egui::text_color_of(&label)
                    }
                    Some(want) => Some(want),
                    None if state == S::DISABLED => Some(dim),
                    None => continue,
                };
                let look = Look::of(&r, ButtonKind::Tool, S::CHECKED | state, &mut Vec::new());
                let want = want.filter(|c| *c != magenta || look.fill.is_some());
                if look.label != want {
                    misses.push(format!(
                        "{what}, {preset:?}, {state:?}: {:?}, want {want:?}",
                        look.label
                    ));
                }
            }
            let off = Look::of(&r, ButtonKind::Tool, S::HOVER, &mut Vec::new());
            if off.label == Some(magenta) {
                misses.push(format!("{what}, {preset:?}: off, the checked button text"));
            }
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
    Ok(())
}

/// Over every preset, light and dark, the fill and the label of a tool button that is on have one
/// source: the toolbar's fill for `CHECKED` with the theme's checked text, else the pair of
/// egui's selection as the scope has it (material-3, whose checked button text is nearly the
/// selection's fill).
#[test]
fn a_tool_button_that_is_ons_fill_and_label_have_one_source() -> TestResult {
    let mut own = Vec::new();
    let mut wrong = Vec::new();
    for &preset in Preset::ALL {
        let theme = NtTheme::preset(preset);
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            let ctx = installed(&theme);
            ctx.set_theme(scheme);
            let atlas = ThemeAtlas::from_ctx(&ctx).ok_or("no atlas")?;
            let r = atlas.resolved(&ctx).ok_or("no theme")?;
            // adwaita's text-only tool button is a push button (the test below)
            if r.toolbar.text_button_as_push_button == Some(true) {
                continue;
            }
            let look = Look::of(r, ButtonKind::Tool, S::CHECKED, &mut Vec::new());
            let selection = scope_style(&ctx, Role::Toolbar, RoleVariant::Selected)
                .visuals
                .selection;
            let want = match look.fill {
                Some(fill) => (fill, look.label.or(Some(selection.stroke.color))),
                None => {
                    own.push(preset);
                    (selection.bg_fill, Some(selection.stroke.color))
                }
            };
            let add = |ui: &mut egui::Ui| {
                ui.add(Button::new("Bold").kind(ButtonKind::Tool).selected(true))
            };
            let (out, shown) = driven(&ctx, Drive::Rest, add);
            let (frame, label) = painted(&out, shown.rect, "Bold");
            let got = frame.map(|(fill, _)| (fill, label));
            if got != Some(want) {
                wrong.push(format!("{preset:?} {scheme:?}: {got:?}, not {want:?}"));
            }
        }
    }
    assert!(own.contains(&Preset::Material3), "the case: {own:?}");
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// A rule for `DEFAULT` alone states no value for a default button's passing state: spec §2's two
/// queries ask about the passing flags (under the pointer, pressed, focused, disabled), not the
/// held `DEFAULT` ([`Look::of`]). On every preset, a fill patched in by a rule for `DEFAULT`
/// alone is the default button's at rest, and no fill of a passing state where the preset
/// states none for that state.
#[test]
fn a_rule_for_default_alone_states_no_passing_state() -> TestResult {
    use native_theme_egui::native_theme::ThemePatch;
    let magenta = egui::Color32::from_rgb(0xff, 0, 0xff);
    let patch = ThemePatch::from_toml(
        "[[widgets.button.rules]]\nstates = [\"default\"]\nbody.fill = \"#ff00ff\"\n",
    )?;
    let fill = |r: &Resolved, state| Look::of(r, ButtonKind::Default, state, &mut Vec::new()).fill;
    let (mut cases, mut misses) = (0, Vec::new());
    for &preset in Preset::ALL {
        let plain = NtTheme::preset(preset).resolve(&ThemeContext::light());
        let r = NtTheme::preset(preset)
            .with_patch(patch.clone())
            .resolve(&ThemeContext::light());
        if fill(&r, S::DEFAULT) != Some(magenta) {
            misses.push(format!("{preset:?}: at rest {:?}", fill(&r, S::DEFAULT)));
        }
        for state in [
            S::HOVER,
            S::HOVER | S::PRESSED,
            S::FOCUS_VISIBLE,
            S::DISABLED,
        ] {
            if fill(&plain, S::DEFAULT | state).is_some() {
                continue;
            }
            cases += 1;
            if let Some(drawn) = fill(&r, S::DEFAULT | state) {
                misses.push(format!("{preset:?}, {state:?}: {drawn:?}"));
            }
        }
    }
    assert!(
        cases > 0,
        "every preset states every fill: the test proves nothing"
    );
    assert!(misses.is_empty(), "{misses:#?}");
    Ok(())
}

/// Under a theme that states no fill and no label colour for a push button that is on (ios-13,
/// its `CHECKED` rules overruled by one for every state: spec §2, `from_state`, and its primary
/// button's colours, which are that selected look's, stated after it), the button that is on is egui's own selected button at rest: filled and lettered in its scope's `selection`,
/// which the connector themes, and so it differs from the button that is off by egui's selected
/// look alone (spec §10, rule 0a).
#[test]
fn a_button_with_no_checked_rule_is_eguis_selected_button() -> TestResult {
    use native_theme_egui::native_theme::{PartStated, TextStated};
    let unstated = Preset::Ios13;
    let theme = patched_theme(
        unstated,
        "[[widgets.button.rules]]\nstates = []\nbody.fill = \"#ff8000\"\n\
         label.color = \"#000080\"\n\n\
         [[widgets.button.rules]]\nvariant = \"primary\"\nbody.fill = \"#0000ff\"\n\
         label.color = \"#ffff00\"\n",
    );
    let r = light(&theme);
    let on = ButtonQuery::new(S::CHECKED);
    assert!(
        !r.button.body(on).from_state.contains(PartStated::FILL)
            && !r.button.label(on).from_state.contains(TextStated::COLOR),
        "the case"
    );
    let ctx = installed(&theme);
    let selection = scope_style(&ctx, Role::Button, RoleVariant::Selected)
        .visuals
        .selection;
    let mut drawn = Vec::new();
    for selected in [false, true] {
        let ctx = installed(&theme);
        let add = |ui: &mut egui::Ui| ui.add(Button::new("Bold").selected(selected));
        let (out, shown) = driven(&ctx, Drive::Rest, add);
        let (frame, label) = painted(&out, shown.rect, "Bold");
        let (fill, _) = frame.ok_or(format!("{unstated:?}, on {selected}: no frame"))?;
        drawn.push((fill, label));
    }
    let [off, on] = drawn[..] else {
        return Err("two buttons".into());
    };
    assert_eq!(
        on,
        (selection.bg_fill, Some(selection.stroke.color)),
        "{unstated:?}: the button that is on"
    );
    assert_ne!(on, off, "{unstated:?}: on and off look alike");
    Ok(())
}

/// A tool button with no stated margin is never the bar's height: under material-3, which states
/// the toolbar's height (`toolbar.bar(NONE).min_size[1]`, the toolbar cell's `interact_size.y`)
/// and no tool button margin, in a toolbar scope as the scope has it, it is its content and
/// padding alone, as an `egui::Button` in `button::in_tool_margin` is in a row with no minimum
/// height, and shorter than the one the scope's row makes.
#[test]
fn a_tool_button_is_never_the_bars_height() -> TestResult {
    let theme = NtTheme::preset(Preset::Material3);
    let ctx = installed(&theme);
    let mut heights = Vec::new();
    for row in [None, Some(0.0)] {
        let _ = pass(&ctx, idle(), |ui| {
            ui.native_scope(Role::Toolbar, RoleVariant::Normal, |ui| {
                if let Some(row) = row {
                    ui.spacing_mut().interact_size.y = row;
                }
                let tool = ui.add(Button::new("Bold").kind(ButtonKind::Tool)).rect;
                let own = ui.add(egui::Button::new("Bold")).rect;
                let padded = in_tool_margin(ui, |ui| ui.add(egui::Button::new("Bold"))).rect;
                heights.push((tool.height(), own.height(), padded.height()));
            });
        });
    }
    let [(bar, bar_own, _), (row, _, row_padded)] = heights[..] else {
        return Err("two passes".into());
    };
    assert_eq!(bar, row_padded, "in the toolbar scope");
    assert_eq!(row, row_padded, "in a row with no minimum height");
    assert!(
        row < bar_own,
        "the bar's height {bar_own} is no taller, so this proves nothing"
    );
    Ok(())
}

/// A tool button is padded by `toolbar.button(NONE).padding` inside its line where the theme
/// states it, not by the push button's: kde-breeze with a padding of 5 inside a 1 px line laid
/// over its tool button (Breeze's toolbar button, 0.8.3's E4b review item 4) round a 22 px
/// image is 34 wide, and 34 tall in a row with no minimum height. The push button beside it
/// keeps its own padding.
#[test]
fn a_tool_button_takes_the_toolbars_stated_padding() -> TestResult {
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[[widgets.toolbar.rules]]\nbutton.padding = { top = 5.0, right = 5.0, bottom = 5.0, \
         left = 5.0 }\nbutton.stroke = { width = 1.0, color = \"#202020\" }\n",
    );
    let ctx = installed(&theme);
    let sized = egui::load::SizedTexture::new(egui::TextureId::User(3), [22.0, 22.0]);
    let mut sizes = Vec::new();
    let _ = pass(&ctx, idle(), |ui| {
        ui.native_scope(Role::Toolbar, RoleVariant::Normal, |ui| {
            ui.spacing_mut().interact_size.y = 0.0;
            let tool = ui.add(Button::new(egui::Image::from_texture(sized)).kind(ButtonKind::Tool));
            let push = ui.add(Button::new(egui::Image::from_texture(sized)));
            sizes.push((tool.rect.size(), push.rect.size()));
        });
    });
    let [(tool, push)] = sizes[..] else {
        return Err("one pass".into());
    };
    assert_eq!(tool, egui::vec2(34.0, 34.0));
    assert_ne!(tool, push, "the push button's padding is its own");
    Ok(())
}

/// An image in its own colours in a disabled button is the grey picture the caller gives, at the
/// opacity the theme states for the icon, else its own picture at that opacity; with a tint of
/// its own it keeps it, at the opacity too; enabled it is as it is.
#[test]
fn a_disabled_buttons_own_picture_is_at_the_stated_opacity() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let image = |id: u64, tint: egui::Color32| {
        let texture = egui::TextureId::User(id);
        let sized = egui::load::SizedTexture::new(texture, [16.0, 16.0]);
        egui::Image::from_texture(sized).tint(tint)
    };
    let white = egui::Color32::WHITE;
    // test data: a tint of the application's own
    let own = egui::Color32::from_rgb(200, 30, 60);
    for kind in [ButtonKind::Push, ButtonKind::Flat, ButtonKind::Tool] {
        for (enabled, grey, tint, want) in [
            (true, true, white, (1, white)),
            (false, true, white, (2, white.gamma_multiply(0.5))),
            (false, false, white, (1, white.gamma_multiply(0.5))),
            (false, false, own, (1, own.gamma_multiply(0.5))),
        ] {
            let ctx = installed(&theme);
            let out = pass(&ctx, idle(), |ui| {
                let mut button = Button::new((image(1, tint), "Bold")).kind(kind);
                if grey {
                    button = button.image_disabled(image(2, tint));
                }
                ui.add(button.enabled(enabled));
            });
            let painted = rects(&out).into_iter().find_map(|r| {
                let texture = r.brush.as_ref()?.fill_texture_id;
                matches!(texture, egui::TextureId::User(_)).then_some((texture, r.fill))
            });
            let want = (egui::TextureId::User(want.0), want.1);
            assert_eq!(painted, Some(want), "{kind:?}, {enabled}");
        }
    }
    Ok(())
}

/// K268: under kde-breeze a hovered or pressed tool button draws an image in its own colours as
/// the lightened picture the caller gives (`toolbar.button_icon(HOVER / PRESSED)`'s
/// `IconRenderingMode::Lightened`), at rest, focused and on a push button its own; an image of
/// one colour loaded white whose tint follows the icon colour takes the colour the theme states,
/// as stated, not lightened again.
#[test]
fn a_hovered_tool_buttons_own_picture_is_the_lightened_one() -> TestResult {
    use native_theme_egui::native_theme::{IconRenderingMode, IconStated};
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let image = |id: u64| {
        let texture = egui::TextureId::User(id);
        let sized = egui::load::SizedTexture::new(texture, [16.0, 16.0]);
        egui::Image::from_texture(sized)
    };
    let user = |out: &egui::FullOutput| {
        rects(out).into_iter().find_map(|r| {
            let texture = r.brush.as_ref()?.fill_texture_id;
            matches!(texture, egui::TextureId::User(_)).then_some((texture, r.fill))
        })
    };
    let white = egui::Color32::WHITE;
    let mut wrong = Vec::new();
    for (kind, drive, state, want) in [
        (ButtonKind::Tool, Drive::Rest, S::NONE, 1),
        (ButtonKind::Tool, Drive::Hovered, S::HOVER, 2),
        (ButtonKind::Tool, Drive::Pressed, S::PRESSED, 2),
        (ButtonKind::Tool, Drive::Focused, S::NONE, 1),
        (ButtonKind::Push, Drive::Hovered, S::HOVER, 1),
    ] {
        if kind == ButtonKind::Tool && want == 2 {
            let icon = r.toolbar.button_icon(state);
            assert!(
                icon.stated.contains(IconStated::RENDERING_MODE)
                    && icon.rendering_mode == IconRenderingMode::Lightened,
                "the premise: {state:?} {icon:?}"
            );
        }
        let ctx = installed(&theme);
        let (out, _) = driven(&ctx, drive, |ui| {
            ui.native_scope(Role::Toolbar, RoleVariant::Normal, |ui| {
                ui.add(Button::new(image(1)).kind(kind).image_lightened(image(2)))
            })
            .inner
        });
        let got = user(&out);
        if got.map(|(texture, _)| texture) != Some(egui::TextureId::User(want)) {
            wrong.push(format!("{kind:?} {drive:?}: {got:?}, want texture {want}"));
        }
        if kind == ButtonKind::Tool && want == 2 {
            let (out, _) = driven(&ctx, drive, |ui| {
                ui.native_scope(Role::Toolbar, RoleVariant::Normal, |ui| {
                    ui.add(
                        Button::new(image(1).tint(white))
                            .kind(kind)
                            .image_tint_follows_icon_color(true)
                            .image_lightened(image(2)),
                    )
                })
                .inner
            });
            let stated = native_theme_egui::to_color32(r.toolbar.button_icon(state).color);
            let got = user(&out);
            if got != Some((egui::TextureId::User(1), stated)) {
                wrong.push(format!("{drive:?}, one colour: {got:?}, want {stated:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// Where the theme draws a tool button's icon lightened (`IconRenderingMode::Lightened`) and
/// states no colour for it, an image of one colour loaded white whose tint follows the icon
/// colour takes `native_theme::icons::lightened` of the colour it takes without the mode (the
/// core's `Lightened`): on every preset that states no colour and no opacity for
/// `toolbar.button_icon(HOVER)` and `(HOVER | PRESSED)`, with a rule stating the mode alone for
/// `HOVER` patched in.
#[test]
fn a_lightened_icon_of_no_stated_colour_takes_its_colour_lightened() -> TestResult {
    use native_theme_egui::native_theme::icons::lightened;
    use native_theme_egui::native_theme::{Color, IconStated, ThemePatch};
    let patch = ThemePatch::from_toml(
        "[[widgets.toolbar.rules]]\nstates = [\"hover\"]\nbutton_icon.rendering_mode = \"lightened\"\n",
    )?;
    let sized = egui::load::SizedTexture::new(egui::TextureId::User(1), [16.0, 16.0]);
    let tinted = |out: &egui::FullOutput| {
        rects(out).into_iter().find_map(|r| {
            let texture = r.brush.as_ref()?.fill_texture_id;
            (texture == egui::TextureId::User(1)).then_some(r.fill)
        })
    };
    let paint = |theme: &NtTheme, drive: Drive| {
        let ctx = installed(theme);
        let (out, _) = driven(&ctx, drive, |ui| {
            ui.native_scope(Role::Toolbar, RoleVariant::Normal, |ui| {
                let image = egui::Image::from_texture(sized).tint(egui::Color32::WHITE);
                ui.add(
                    Button::new(image)
                        .kind(ButtonKind::Tool)
                        .image_tint_follows_icon_color(true),
                )
            })
            .inner
        });
        tinted(&out)
    };
    let (mut cases, mut wrong) = (0, Vec::new());
    for &preset in Preset::ALL {
        let plain = NtTheme::preset(preset);
        let patched = NtTheme::preset(preset).with_patch(patch.clone());
        let r = light(&patched);
        let pressed = S::HOVER | S::PRESSED;
        for (drive, state) in [(Drive::Hovered, S::HOVER), (Drive::Pressed, pressed)] {
            let icon = r.toolbar.button_icon(state);
            let unstated = !icon
                .stated
                .intersects(IconStated::COLOR | IconStated::OPACITY);
            if !unstated || !icon.stated.contains(IconStated::RENDERING_MODE) {
                continue;
            }
            let would = paint(&plain, drive).ok_or("the plain picture")?;
            let [red, green, blue, alpha] = would.to_srgba_unmultiplied();
            let want = native_theme_egui::to_color32(lightened(Color::from_srgb8(
                red, green, blue, alpha,
            )));
            // black lightened is black: such a case tells nothing apart
            if want != would {
                cases += 1;
            }
            let got = paint(&patched, drive);
            if got != Some(want) {
                wrong.push(format!(
                    "{preset:?} {drive:?}: {got:?}, want {want:?} (without the mode {would:?})"
                ));
            }
        }
    }
    assert!(
        cases > 0,
        "no preset states the hovered icon without a colour in a colour lightening changes"
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// A push button that shows a text is at least `button.body(NONE).min_size[0]` wide, 82 under
/// kde-breeze; one with an icon alone is as wide as its icon and its sides, as is a tool button.
#[test]
fn only_a_button_with_a_text_takes_the_least_width() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let least = light(&theme).button.body(S::NONE).min_size[0].ok_or("no least width")?;
    assert_eq!(least, 82.0);
    let ctx = installed(&theme);
    let sized = egui::load::SizedTexture::new(egui::TextureId::User(3), [16.0, 16.0]);
    let icon = || egui::Image::from_texture(sized).alt_text("Open");
    let _ = pass(&ctx, idle(), |ui| {
        let mut width = |button: Button<'_>| ui.add(button).rect.width();
        for kind in [ButtonKind::Push, ButtonKind::Default, ButtonKind::Flat] {
            assert_eq!(width(Button::new("A").kind(kind)), least, "{kind:?}");
            assert_eq!(width(Button::new((icon(), "A")).kind(kind)), least);
            let alone = width(Button::new(icon()).kind(kind));
            assert!(alone > 16.0 && alone < least, "{kind:?}: {alone}");
        }
        assert!(width(Button::new("A").kind(ButtonKind::Tool)) < least);
        let wide = Button::new("A").min_size(egui::vec2(120.0, 0.0));
        assert_eq!(width(wide), 120.0);
        assert!(width(Button::new("A longer text than that")) > least);
    });
    Ok(())
}

/// A tool button is at least `toolbar.button(NONE).min_size` each way the theme states it:
/// under adwaita, 34 x 34 (gnome-black-box.md GN-51, GN-13), an icon tool button at least that,
/// where an application's own `egui::Button` of the icon in `button::in_tool_margin` beside it
/// is smaller; under kde-breeze, which states none, as large as that button, its icon and
/// padding.
#[test]
fn a_tool_button_takes_the_stated_least_size() -> TestResult {
    for (preset, stated) in [
        (Preset::Adwaita, [Some(34.0), Some(34.0)]),
        (Preset::KdeBreeze, [None, None]),
    ] {
        let theme = NtTheme::preset(preset);
        let r = light(&theme);
        assert_eq!(r.toolbar.button(S::NONE).min_size, stated, "{preset:?}");
        let size = r.toolbar.button_icon(S::NONE).size;
        let sized = egui::load::SizedTexture::new(egui::TextureId::User(3), [size, size]);
        let icon = || egui::Image::from_texture(sized);
        let ctx = installed(&theme);
        let mut got = None;
        for _ in 0..2 {
            let _ = pass(&ctx, idle(), |ui| {
                ui.native_scope(Role::Toolbar, RoleVariant::Normal, |ui| {
                    ui.spacing_mut().interact_size.y = 0.0;
                    let pair = ui.horizontal(|ui| {
                        let tool = ui.add(icon_tool(icon()));
                        let own = crate::button::in_tool_margin(ui, |ui| {
                            ui.add(egui::Button::new(icon()))
                        });
                        (tool.rect.size(), own.rect.size())
                    });
                    got = Some(pair.inner);
                });
            });
        }
        let (tool, own) = got.ok_or("no pass")?;
        let want = match stated {
            [Some(width), Some(height)] => {
                assert!(
                    own.x < width || own.y < height,
                    "{preset:?}: {own:?} is no smaller than the least size, so this proves nothing"
                );
                egui::vec2(own.x.max(width), own.y.max(height))
            }
            _ => own,
        };
        assert_eq!(tool, want, "{preset:?}: icon {size}");
    }
    Ok(())
}

/// The rect of the tool button `build` gives round an image `side` square and of that image as
/// painted, under `theme`, in a bar's row where `row`, else in a column.
fn pictured(
    theme: &NtTheme,
    side: f32,
    row: bool,
    build: fn(egui::Image<'static>) -> Button<'static>,
) -> Result<(egui::Rect, egui::Rect), Box<dyn std::error::Error>> {
    let texture = egui::TextureId::User(3);
    let sized = egui::load::SizedTexture::new(texture, [side, side]);
    let ctx = installed(theme);
    let mut frame = None;
    let mut out = None;
    for _ in 0..2 {
        out = Some(pass(&ctx, idle(), |ui| {
            let bar = ui.native_scope(Role::Toolbar, RoleVariant::Normal, |ui| {
                let image = egui::Image::from_texture(sized);
                if row {
                    ui.horizontal(|ui| ui.add(build(image))).inner.rect
                } else {
                    ui.add(build(image)).rect
                }
            });
            frame = Some(bar.inner);
        }));
    }
    let shapes = out.ok_or("no pass")?.shapes;
    let image = shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(r) => {
                let painted = r.brush.as_ref()?.fill_texture_id == texture;
                painted.then_some(r.rect)
            }
            _ => None,
        })
        .ok_or("no image painted")?;
    Ok((frame.ok_or("no button")?, image))
}

/// `toolbar.image_button_width` (macos-rows.md MAC-60.59): a tool button that shows an image
/// alone, in the button itself or in a square of its own, is 36 square under macos-golden-gate
/// and 40 wide under macos-monterey, the image in its middle, in a row and in a column; its 12 and
/// 7 a side, which stand beside a title, made it 46 and 34. Under macos-tahoe and kde-breeze,
/// which state no such width, the padding round the image holds: 20 and 8 a side, 36, and the
/// frame of 32 K149 measured in its box of 34.
#[test]
fn a_tool_button_of_an_image_alone_has_its_stated_width() -> TestResult {
    let builds: [fn(egui::Image<'static>) -> Button<'static>; 2] = [icon_tool, |image| {
        Button::new(crate::button::in_icon_square(image, 20.0)).kind(ButtonKind::Tool)
    }];
    for (preset, stated, side, width, height) in [
        (Preset::MacosGoldenGate, Some(36.0), 20.0, 36.0, Some(36.0)),
        (Preset::MacosMonterey, Some(40.0), 20.0, 40.0, None),
        (Preset::MacosTahoe, None, 20.0, 36.0, Some(36.0)),
        (Preset::KdeBreeze, None, 22.0, 32.0, Some(32.0)),
    ] {
        let theme = NtTheme::preset(preset);
        let r = light(&theme);
        assert_eq!(r.toolbar.image_button_width, stated, "{preset:?}");
        assert_eq!(r.toolbar.button_icon(S::NONE).size, side, "{preset:?}");
        for build in builds {
            for row in [true, false] {
                let (frame, image) = pictured(&theme, side, row, build)?;
                let at = format!("{preset:?}, row {row}: {image:?} in {frame:?}");
                assert!((frame.width() - width).abs() < 0.01, "{at}");
                if let Some(height) = height {
                    assert!((frame.height() - height).abs() < 0.01, "{at}");
                }
                assert!((frame.center().x - image.center().x).abs() < 0.01, "{at}");
            }
        }
    }
    Ok(())
}

/// A width stated for a tool button of an image alone never cuts the image: one 50 wide makes the
/// button 52 under macos-golden-gate, its line 1 on either side of it, and 50 under
/// macos-monterey, which draws no line.
#[test]
fn a_tool_button_is_as_wide_as_a_wide_image_asks() -> TestResult {
    for (preset, width) in [
        (Preset::MacosGoldenGate, 52.0),
        (Preset::MacosMonterey, 50.0),
    ] {
        let (frame, image) = pictured(&NtTheme::preset(preset), 50.0, true, icon_tool)?;
        let at = format!("{preset:?}: {image:?} in {frame:?}");
        assert_eq!(image.width(), 50.0, "{at}");
        assert!((frame.width() - width).abs() < 0.01, "{at}");
    }
    Ok(())
}

/// `toolbar.image_button_width` is the width of an image alone: a tool button with a text beside
/// its image, and one of a text alone, is as wide as with none stated; and one the theme states as
/// no length is none, noted at its home by [`crate::fills_unmapped`].
#[test]
fn a_tool_button_with_a_text_keeps_its_padding() -> TestResult {
    let stated = light(&NtTheme::preset(Preset::MacosGoldenGate));
    let mut r = stated.clone();
    r.toolbar.image_button_width = None;
    let note = native_theme_egui::Note::unmapped("toolbar.image_button_width");
    assert!(!crate::fills_unmapped(&r).contains(&note));
    let widths = |r: &Resolved| -> Result<[f32; 3], Box<dyn std::error::Error>> {
        let ctx = installed_atlas(&ThemeAtlas::builder(r, r, r, r).build()?);
        let sized = egui::load::SizedTexture::new(egui::TextureId::User(3), [20.0, 20.0]);
        let image = || egui::Image::from_texture(sized);
        let mut got = None;
        for _ in 0..2 {
            let _ = pass(&ctx, idle(), |ui| {
                let bar = ui.native_scope(Role::Toolbar, RoleVariant::Normal, |ui| {
                    let buttons = [
                        Button::new(image()),
                        Button::new((image(), "W")),
                        Button::new("W"),
                    ];
                    buttons.map(|button| ui.add(button.kind(ButtonKind::Tool)).rect.width())
                });
                got = Some(bar.inner);
            });
        }
        Ok(got.ok_or("no pass")?)
    };
    let [alone, beside, text] = widths(&stated)?;
    let [alone_padded, beside_padded, text_padded] = widths(&r)?;
    assert_ne!(alone, alone_padded, "the stated width shows");
    assert_eq!((beside, text), (beside_padded, text_padded));
    r.toolbar.image_button_width = Some(f32::NAN);
    assert!(crate::fills_unmapped(&r).contains(&note));
    assert_eq!(widths(&r)?, [alone_padded, beside_padded, text_padded]);
    Ok(())
}

/// The label's whole box of a push button, all lines together, is even each way where the theme
/// says so (`button.even_label_box`, K180): Breeze's heights of a `QPushButton` of one, two and
/// three lines, also beside an icon; and the width at a text as wide as no whole number of
/// points.
#[test]
fn a_push_buttons_label_box_is_even() -> TestResult {
    let sized = egui::load::SizedTexture::new(egui::TextureId::User(3), [16.0, 16.0]);
    let icon = || egui::Image::from_texture(sized).alt_text("Open");
    for (points, want) in [
        // the frame drawn, 1 inside Qt's box on each side
        (9.0, [32.0, 48.0, 66.0]),
        (10.0, [32.0, 50.0, 68.0]),
        (11.0, [36.0, 56.0, 78.0]),
        (13.5, [40.0, 64.0, 90.0]),
    ] {
        let theme = rows::breeze(points);
        let r = light(&theme);
        assert_eq!(r.button.even_label_box, Some(true));
        let [_, right, _, left] = native_theme_egui::padding_of(&r.button.body(S::NONE));
        let sides = left.ok_or("no padding")? + right.ok_or("no padding")?;
        // the frame's pen on both sides, Breeze's 1.001 (K215)
        let pen = native_theme_egui::stroke_width_of(&r.button.body(S::NONE)).ok_or("no pen")?;
        let ctx = installed(&theme);
        let _ = pass(&ctx, idle(), |ui| {
            for (words, want) in ["One", "One\ntwo", "One\ntwo\nthree"].into_iter().zip(want) {
                for kind in [ButtonKind::Push, ButtonKind::Default, ButtonKind::Flat] {
                    let alone = ui.add(Button::new(words).kind(kind)).rect;
                    let beside = ui.add(Button::new((icon(), words)).kind(kind)).rect;
                    let heights = (alone.height(), beside.height());
                    assert_eq!(heights, (want, want), "{points} pt, {kind:?}: {words:?}");
                }
            }
            for words in ["A longer text than that", "A longer text than those"] {
                let inner = ui.add(Button::new(words)).rect.width() - sides - 2.0 * pen;
                let even = 2.0 * (inner / 2.0).round();
                assert!((inner - even).abs() < 1e-3, "{points} pt: {inner}");
            }
        });
    }
    Ok(())
}

/// Where the theme does not say so the box is the text's own, and a label that fills its room is
/// made no wider than that room.
#[test]
fn a_label_box_is_made_even_only_where_stated_and_in_its_room() -> TestResult {
    let long = "A longer text than there is any room for in this place";
    for (preset, even) in [(Preset::KdeBreeze, true), (Preset::Adwaita, false)] {
        let theme = NtTheme::preset(preset);
        assert_eq!(light(&theme).button.even_label_box == Some(true), even);
        let ctx = installed(&theme);
        let _ = pass(&ctx, idle(), |ui| {
            if !even {
                let (own, ours) = (
                    ui.native_scope(Role::Button, RoleVariant::Normal, |ui| {
                        ui.add(egui::Button::new("A longer text\nof two lines"))
                    }),
                    ui.add(Button::new("A longer text\nof two lines")),
                );
                assert_eq!(own.inner.rect.size(), ours.rect.size());
            }
            for mode in [egui::TextWrapMode::Wrap, egui::TextWrapMode::Truncate] {
                for room in [100.0, 101.0, 102.5, 103.0] {
                    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(room, 500.0));
                    let width = ui
                        .scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                            ui.style_mut().wrap_mode = Some(mode);
                            ui.add(Button::new(long)).rect.width()
                        })
                        .inner;
                    assert!(width <= room, "{preset:?}, {mode:?}: {width} in {room}");
                }
            }
        });
    }
    Ok(())
}

/// Tab skips a tool button where the theme says it takes no focus
/// (`toolbar.button_focus = "never"`, kde-breeze's own), and stops on it where it says it
/// takes one.
#[test]
fn tab_skips_a_tool_button_where_the_theme_says_so() {
    use native_theme_egui::native_theme::ToolbarButtonFocus;
    let kde = NtTheme::preset(Preset::KdeBreeze);
    let kde_skips = light(&kde).toolbar.button_focus == Some(ToolbarButtonFocus::Never);
    let taking = patched_theme(
        Preset::KdeBreeze,
        "[widgets.toolbar]\nbutton_focus = \"tab_and_click\"\n",
    );
    assert!(kde_skips, "kde-breeze's tool button takes no focus (N4)");
    for (theme, skips) in [(kde, kde_skips), (taking, false)] {
        let ctx = installed(&theme);
        let ids = std::cell::Cell::new([egui::Id::NULL; 3]);
        let add = |ui: &mut egui::Ui| {
            ids.set([
                ui.add(Button::new("Open")).id,
                ui.add(Button::new("Bold").kind(ButtonKind::Tool)).id,
                ui.add(Button::new("Save")).id,
            ]);
        };
        let _ = pass(&ctx, idle(), add);
        let _ = pass(&ctx, tab(), add);
        let _ = pass(&ctx, idle(), add);
        let [open, bold, save] = ids.get();
        assert_eq!(ctx.memory(|m| m.focused()), Some(open), "skips {skips}");
        let _ = pass(&ctx, tab(), add);
        let _ = pass(&ctx, idle(), add);
        let want = if skips { save } else { bold };
        assert_eq!(ctx.memory(|m| m.focused()), Some(want), "skips {skips}");
    }
}

/// With `image_tint_follows_icon_color` on, an image loaded white takes the state's icon colour
/// as its tint, where the theme states none the colour the button letters its label in (egui's
/// `image_tint_follows_text_color`), and an image tinted otherwise keeps its tint; with it off, a
/// white image stays white; an image laid in a nested container alike. The image is a texture of its own, painted as a textured rectangle whose fill is the
/// tint (`egui/src/widgets/image.rs`, `paint_texture_at`); kde-breeze with an icon colour laid
/// over its button, as no bundled preset states one.
#[test]
fn image_tint_follows_icon_color() -> TestResult {
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[[widgets.button.rules]]\nicon.color = \"#2050a0\"\n",
    );
    let icon = Look::of(&light(&theme), ButtonKind::Push, S::NONE, &mut Vec::new())
        .icon
        .ok_or("the patch states the button's icon colour")?;
    let texture = egui::TextureId::User(7);
    let sized = egui::load::SizedTexture::new(texture, [16.0, 16.0]);
    // test data: a tint of the application's own
    let own = egui::Color32::from_rgb(200, 30, 60);
    let white = egui::Color32::WHITE;
    assert_ne!(icon, white, "the test proves nothing");
    let cases = [(true, white, icon), (true, own, own), (false, white, white)];
    for ((follows, tint, want), nested) in cases.into_iter().flat_map(|c| [(c, false), (c, true)]) {
        let ctx = installed(&theme);
        let out = pass(&ctx, idle(), |ui| {
            let image = egui::Image::from_texture(sized).tint(tint);
            let atom = boxed(image, nested);
            ui.add(Button::new(atom).image_tint_follows_icon_color(follows));
        });
        let painted: Vec<egui::Color32> = rects(&out)
            .into_iter()
            .filter(|r| {
                r.brush
                    .as_ref()
                    .is_some_and(|b| b.fill_texture_id == texture)
            })
            .map(|r| r.fill)
            .collect();
        assert_eq!(
            painted,
            [want],
            "follows {follows}, tint {tint:?}, nested {nested}"
        );
    }
    // no icon colour stated (kde-breeze's own, enabled): a white image takes the label's colour,
    // on and off
    let plain = NtTheme::preset(Preset::KdeBreeze);
    assert_eq!(
        Look::of(&light(&plain), ButtonKind::Tool, S::NONE, &mut Vec::new()).icon,
        None,
        "kde-breeze states the tool button's icon colour: the case is not tested"
    );
    for (selected, nested) in [(false, false), (true, false), (false, true), (true, true)] {
        let ctx = installed(&plain);
        let out = pass(&ctx, idle(), |ui| {
            let image = egui::Image::from_texture(sized).tint(white);
            ui.add(
                Button::new((boxed(image, nested), "Bold"))
                    .kind(ButtonKind::Tool)
                    .selected(selected)
                    .image_tint_follows_icon_color(true),
            );
        });
        let painted: Vec<egui::Color32> = rects(&out)
            .into_iter()
            .filter(|r| {
                r.brush
                    .as_ref()
                    .is_some_and(|b| b.fill_texture_id == texture)
            })
            .map(|r| r.fill)
            .collect();
        let label = painted_label(&out, "Bold");
        assert_ne!(label, Some(white), "the test proves nothing");
        assert_eq!(
            painted.first().copied(),
            label,
            "on {selected}, nested {nested}"
        );
    }
    Ok(())
}

/// `image` as a button's atom, laid in a nested container of its own size where `nested` (an
/// icon in a box of its own), else the button's own.
fn boxed(image: egui::Image<'_>, nested: bool) -> egui::Atom<'_> {
    if nested {
        egui::Atom::container(egui::ContainerAtom::new(image).min_size(egui::Vec2::splat(16.0)))
    } else {
        image.into()
    }
}

/// K224: a disabled button's icon is drawn in its grey at half its alpha over the button's
/// disabled fill, in a push button and in a tool bar's.
#[test]
fn a_disabled_buttons_icon_is_its_grey_at_half_alpha() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let texture = egui::TextureId::User(7);
    let sized = egui::load::SizedTexture::new(texture, [16.0, 16.0]);
    let push = ["#f0f0f0", "#272a2e"];
    let tool = ["#dee0e2", "#292c30"];
    for (kind, grounds, want) in [
        (ButtonKind::Push, push, ["#8a8a8a", "#929395"]),
        (ButtonKind::Tool, tool, ["#babbbc", "#4c4d4f"]),
    ] {
        for (scheme, (ground, want)) in [egui::Theme::Light, egui::Theme::Dark]
            .into_iter()
            .zip(grounds.into_iter().zip(want))
        {
            let ctx = installed(&theme);
            ctx.set_theme(scheme);
            let out = pass(&ctx, idle(), |ui| {
                let image = egui::Image::from_texture(sized).tint(egui::Color32::WHITE);
                let button = Button::new((image, "Bold"))
                    .kind(kind)
                    .enabled(false)
                    .image_tint_follows_icon_color(true);
                ui.add(button);
            });
            let painted = rects(&out).into_iter().find(|r| {
                let brush = r.brush.as_ref();
                brush.is_some_and(|b| b.fill_texture_id == texture)
            });
            let tint = painted.ok_or("no icon")?.fill;
            let drawn = egui::Color32::from_hex(ground)
                .map_err(|e| format!("{e:?}"))?
                .blend(tint);
            let want = egui::Color32::from_hex(want).map_err(|e| format!("{e:?}"))?;
            let apart = [0, 1, 2].map(|i| drawn[i].abs_diff(want[i]));
            assert!(
                apart.iter().all(|d| *d <= 1),
                "{kind:?} {scheme:?}: {drawn:?}, not {want:?}"
            );
        }
    }
    Ok(())
}

/// A tool button that is off shows its frame at rest where the theme fills a toolbar button at
/// rest (`toolbar.button(NONE).fill`), in that fill, and none where it does not (kde-breeze's
/// own): egui hides a frameless button's frame while inactive, which a stated fill keeps.
#[test]
fn a_tool_button_filled_at_rest_shows_its_frame() -> TestResult {
    let fill = egui::Color32::from_rgb(0x30, 0x70, 0xb0);
    let filled = patched_theme(
        Preset::KdeBreeze,
        "[[widgets.toolbar.rules]]\nstates = []\nbutton.fill = \"#3070b0\"\n",
    );
    let plain = NtTheme::preset(Preset::KdeBreeze);
    for (theme, want) in [(&filled, Some(fill)), (&plain, None)] {
        let ctx = installed(theme);
        let (out, shown) = driven(&ctx, Drive::Rest, |ui| {
            ui.add(Button::new("Bold").kind(ButtonKind::Tool))
        });
        let (frame, _) = painted(&out, shown.rect, "Bold");
        assert_eq!(frame.map(|(fill, _)| fill), want);
    }
    Ok(())
}

/// `toolbar.text_button_as_push_button` (gnome-black-box.md GN-51): under adwaita a tool button
/// of a text and no image is drawn as a push button, its fill at rest and its size a push
/// button's; patched to `false` it is the bar's flat button.
#[test]
fn adwaitas_text_tool_button_is_drawn_as_a_push_button() -> TestResult {
    let adwaita = NtTheme::preset(Preset::Adwaita);
    assert_eq!(
        light(&adwaita).toolbar.text_button_as_push_button,
        Some(true),
        "the premise"
    );
    let flat = patched_theme(
        Preset::Adwaita,
        "[widgets.toolbar]\ntext_button_as_push_button = false\n",
    );
    let laid = |theme: &NtTheme, kind: ButtonKind| {
        let ctx = installed(theme);
        let (out, shown) = driven(&ctx, Drive::Rest, |ui| {
            ui.add(Button::new("Bold").kind(kind))
        });
        let (frame, _) = painted(&out, shown.rect, "Bold");
        (frame.map(|(fill, _)| fill), shown.rect.size())
    };
    let (push_fill, push_size) = laid(&adwaita, ButtonKind::Push);
    assert!(push_fill.is_some(), "the premise: a push button's fill");
    let (tool_fill, tool_size) = laid(&adwaita, ButtonKind::Tool);
    assert_eq!(tool_fill, push_fill);
    assert_eq!(tool_size, push_size);
    let (flat_fill, _) = laid(&flat, ButtonKind::Tool);
    assert_eq!(flat_fill, None, "patched to false");
    // a tool button with an image beside its text is no text button: the bar's flat one
    let ctx = installed(&adwaita);
    let icon = egui::Image::from_texture(egui::load::SizedTexture::new(
        egui::TextureId::User(1),
        [16.0, 16.0],
    ));
    let (out, shown) = driven(&ctx, Drive::Rest, |ui| {
        ui.add(Button::new((icon.clone(), "Bold")).kind(ButtonKind::Tool))
    });
    let (frame, _) = painted(&out, shown.rect, "Bold");
    assert_eq!(
        frame.map(|(fill, _)| fill),
        None,
        "an image and a text: the bar's own"
    );
    Ok(())
}

/// The colour of the label `text` a pass painted.
fn painted_label(out: &egui::FullOutput, text: &str) -> Option<egui::Color32> {
    flat(&out.shapes).into_iter().find_map(|s| match s {
        egui::Shape::Text(t) if t.galley.text() == text => Some(t.fallback_color),
        _ => None,
    })
}

/// A button's node is a `Button` with its label, whether it is enabled, and whether it is on
/// where the application said (egui's `toggled`); a button never said on or off is no toggle.
#[test]
fn a_button_reports_its_state() {
    use egui::accesskit;
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let mut ids = [egui::Id::NULL; 3];
    let out = pass(&ctx, idle(), |ui| {
        ids = [
            ui.add(Button::new("Bold").kind(ButtonKind::Tool).selected(true))
                .id,
            ui.add(Button::new("Italic").selected(false).enabled(false))
                .id,
            ui.add(Button::new("Save").kind(ButtonKind::Default)).id,
        ];
    });
    let [on, off, plain] = ids.map(|id| node(&out, id));
    for n in [&on, &off, &plain] {
        assert_eq!(n.role(), accesskit::Role::Button);
    }
    assert_eq!(on.label(), Some("Bold"));
    assert_eq!(on.toggled(), Some(accesskit::Toggled::True));
    assert!(!on.is_disabled());
    assert_eq!(off.toggled(), Some(accesskit::Toggled::False));
    assert!(off.is_disabled());
    assert_eq!(plain.toggled(), None);
}

/// In a wrapping row the crate's widgets wrap as egui's own do: a button that does not fit
/// beside what its line holds starts the next line, under each theme's button width.
#[test]
fn a_wrapping_row_wraps_before_a_button() {
    for preset in [Preset::KdeBreeze, Preset::Adwaita, Preset::Windows11] {
        let ctx = installed(&NtTheme::preset(preset));
        for rtl in [false, true] {
            let mut seen = Vec::new();
            let mut before = Vec::new();
            let mut room = egui::Rect::NOTHING;
            for at_time in [1.0, 2.0, 3.0, 4.0] {
                let _ = pass(&ctx, at(at_time), |ui| {
                    ui.set_max_width(220.0);
                    room = ui.max_rect();
                    let layout = if rtl {
                        egui::Layout::right_to_left(egui::Align::Center).with_main_wrap(true)
                    } else {
                        egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(true)
                    };
                    let row = ui.with_layout(layout, |ui| {
                        ["Open the file", "Save it", "Close the window", "Quit"]
                            .map(|text| ui.add(Button::new(text)).rect)
                    });
                    before = std::mem::replace(&mut seen, row.inner.to_vec());
                });
            }
            assert_eq!(seen, before, "{preset:?}, {rtl}: from one pass to the next");
            let mut lines: Vec<f32> = Vec::new();
            for rect in &seen {
                if !lines.iter().any(|top| (top - rect.top()).abs() < 0.5) {
                    lines.push(rect.top());
                }
                assert!(
                    rect.right() <= room.right() + 0.5 && rect.left() >= room.left() - 0.5,
                    "{preset:?}, {rtl}: {rect:?} past {room:?}"
                );
            }
            assert!(lines.len() > 1, "{preset:?}, {rtl}: one line {seen:?}");
        }
    }
}

/// A push button in its margin (kde-breeze's `button.body(NONE).margin` 1) in a wrapping row is
/// as high as a button of one line and inside the row's room from the first pass shown on, and
/// so stays where the theme's font grows between two passes: its box takes the room its label
/// needs, never the size an earlier pass or another box left.
#[test]
fn a_wrapping_row_lays_each_box_on_one_line_from_the_first_pass() {
    for rtl in [false, true] {
        for grown in [None, Some(14.0)] {
            let ctx = installed(&super::rows::breeze(10.0));
            let mut wrong = Vec::new();
            let mut heights = Vec::new();
            for (frame, at_time) in [1.0, 2.0, 3.0, 4.0, 5.0].into_iter().enumerate() {
                if let (Some(points), 2) = (grown, frame) {
                    atlas_of(&super::rows::breeze(points), |ctx| ctx).install(&ctx);
                }
                let mut one_line = 0.0;
                let mut room = egui::Rect::NOTHING;
                let mut seen = Vec::new();
                let _ = pass(&ctx, at(at_time), |ui| {
                    ui.set_max_width(220.0);
                    one_line = ui.add(Button::new("Quit")).rect.height();
                    room = ui.max_rect();
                    let layout = if rtl {
                        egui::Layout::right_to_left(egui::Align::Center).with_main_wrap(true)
                    } else {
                        egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(true)
                    };
                    let row = ui.with_layout(layout, |ui| {
                        ["Open the file", "Save it", "Close the window", "Quit"]
                            .map(|text| ui.add(Button::new(text)).rect)
                    });
                    seen = row.inner.to_vec();
                });
                heights.push(one_line);
                for rect in &seen {
                    if (rect.height() - one_line).abs() > 0.01 {
                        wrong.push(format!(
                            "{rtl}, {grown:?}, frame {frame}: {rect:?} not {one_line} high"
                        ));
                    }
                    if rect.right() > room.right() + 0.5 || rect.left() < room.left() - 0.5 {
                        wrong.push(format!(
                            "{rtl}, {grown:?}, frame {frame}: {rect:?} past {room:?}"
                        ));
                    }
                }
            }
            assert!(wrong.is_empty(), "{wrong:#?}");
            let grew = heights.first() < heights.last();
            assert_eq!(grew, grown.is_some(), "the premise: {heights:?}");
        }
    }
}

/// A push button in its margin (kde-breeze's `button.body(NONE).margin` 1) and a check box in a
/// wrapping row whose line leaves the second widget more room than its widest word needs but
/// less than its natural width move it to the next line, one line high, as egui's own widgets
/// do, from the first pass shown on, and so where the theme's font grows between two passes:
/// the box and the scope are laid in the row's width, the room egui's own widgets measure in,
/// not in the room the line leaves, so a pass never keeps a label wrapped to that room. The
/// row's width comes from widgets measured alone, with the font of the last pass: the first
/// box, the spacing between, and halfway between the second's widest word and its natural
/// width.
#[test]
fn a_widget_the_line_leaves_too_little_room_for_starts_the_next_one() -> TestResult {
    type Add = fn(&mut egui::Ui, &str) -> egui::Rect;
    let button: Add = |ui, text| ui.add(Button::new(text)).rect;
    let check: Add = |ui, text| {
        ui.add(crate::check_box::CheckBox::new(&mut false, text))
            .rect
    };
    let (first, second) = ("Open the file", "Close the window");
    for (kind, add) in [("button", button), ("check box", check)] {
        for rtl in [false, true] {
            for grown in [None, Some(14.0)] {
                let last = super::rows::breeze(grown.unwrap_or(10.0));
                let margin = match kind {
                    "button" => {
                        crate::button::box_margin(&light(&last), ButtonKind::Push)
                            .map_err(|home| format!("{home} not laid out"))?
                            .sum()
                            .x
                    }
                    _ => 0.0,
                };
                let mut spacing = 0.0;
                let mut alone = |text: &str| {
                    let ctx = installed(&last);
                    let mut width = 0.0;
                    for at_time in [1.0, 2.0] {
                        let _ = pass(&ctx, at(at_time), |ui| {
                            spacing = ui.spacing().item_spacing.x;
                            width = add(ui, text).width() + margin;
                        });
                    }
                    width
                };
                let widest = second.split(' ').map(&mut alone).fold(0.0, f32::max);
                let natural = alone(second);
                let row = alone(first) + spacing + 0.5 * (widest + natural);
                assert!(
                    widest < natural,
                    "the premise: {widest} not below {natural}"
                );
                let ctx = installed(&super::rows::breeze(10.0));
                let mut wrong = Vec::new();
                for (frame, at_time) in [1.0, 2.0, 3.0, 4.0, 5.0].into_iter().enumerate() {
                    if let (Some(points), 2) = (grown, frame) {
                        atlas_of(&super::rows::breeze(points), |ctx| ctx).install(&ctx);
                    }
                    let mut one_line = 0.0;
                    let mut room = egui::Rect::NOTHING;
                    let mut seen = Vec::new();
                    let _ = pass(&ctx, at(at_time), |ui| {
                        ui.set_max_width(row);
                        one_line = add(ui, "Quit").height();
                        let layout = if rtl {
                            egui::Layout::right_to_left(egui::Align::Center).with_main_wrap(true)
                        } else {
                            egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(true)
                        };
                        let laid = ui.with_layout(layout, |ui| {
                            room = ui.max_rect();
                            [first, second].map(|text| add(ui, text))
                        });
                        seen = laid.inner.to_vec();
                    });
                    let lines = seen.windows(2).all(|two| match two {
                        [a, b] => b.top() > a.bottom(),
                        _ => true,
                    });
                    for rect in &seen {
                        if (rect.height() - one_line).abs() > 0.01 {
                            wrong.push(format!("frame {frame}: {rect:?} not {one_line} high"));
                        }
                        if rect.right() > room.right() + 0.5 || rect.left() < room.left() - 0.5 {
                            wrong.push(format!("frame {frame}: {rect:?} past {room:?}"));
                        }
                    }
                    // in the font the row was measured in: before it grows both may fit
                    let measured = grown.is_none() || frame >= 2;
                    if measured && !lines {
                        wrong.push(format!("frame {frame}: one line {seen:?} in {room:?}"));
                    }
                }
                assert!(wrong.is_empty(), "{kind}, {rtl}, {grown:?}: {wrong:#?}");
            }
        }
    }
    Ok(())
}

/// A progress bar in a wrapping row fills the room its line leaves, as egui's own does
/// (`ProgressBar` by `Ui::available_size_before_wrap`), on the line of the button before it, both
/// ways: its scope is laid in that room, not in the row's width.
#[test]
fn a_progress_bar_in_a_wrapping_row_fills_its_line() {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    for rtl in [false, true] {
        let mut shown = (egui::Rect::NOTHING, egui::Rect::NOTHING);
        let mut room = egui::Rect::NOTHING;
        for at_time in [1.0, 2.0, 3.0] {
            let _ = pass(&ctx, at(at_time), |ui| {
                ui.set_max_width(400.0);
                let layout = if rtl {
                    egui::Layout::right_to_left(egui::Align::Min).with_main_wrap(true)
                } else {
                    egui::Layout::left_to_right(egui::Align::Min).with_main_wrap(true)
                };
                ui.with_layout(layout, |ui| {
                    room = ui.max_rect();
                    let button = ui.add(Button::new("Open")).rect;
                    let bar = ui.add(ProgressBar::new(0.5)).rect;
                    shown = (button, bar);
                });
            });
        }
        let (button, bar) = shown;
        assert!(
            (bar.top() - button.top()).abs() < 2.0,
            "{rtl}: {bar:?} not on the line of {button:?}"
        );
        let end = if rtl {
            bar.left() - room.left()
        } else {
            room.right() - bar.right()
        };
        assert!(end.abs() < 0.5, "{rtl}: {bar:?} not to the end of {room:?}");
    }
}

/// A push button in a right-to-left wrapping row of no finite width (a `Ui` given an infinite
/// `set_max_width`) is laid in the room the line leaves, not in the row's width, whose left edge
/// would be infinite less infinite, which egui's `Ui` refuses as a NaN `max_rect` (review egui-b
/// 9, minor 2).
#[test]
fn a_button_in_a_row_with_no_end_is_laid_in_finite_room() {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let mut laid = Vec::new();
    for time in [1.0, 2.0, 3.0] {
        let _ = pass(&ctx, at(time), |ui| {
            ui.set_max_width(f32::INFINITY);
            let layout = egui::Layout::right_to_left(egui::Align::Min).with_main_wrap(true);
            ui.with_layout(layout, |ui| {
                let room = crate::row_room(ui);
                laid.push((room, ui.add(Button::new("Open")).rect));
            });
        });
    }
    for (room, button) in laid {
        assert!(!room.any_nan() && !button.any_nan(), "{room:?} {button:?}");
    }
}

/// A tool button in its margin (kde-breeze's `toolbar.button(NONE).margin`, 1 a side) that is
/// not first on its line wraps by its box, not by its frame: where the row ends a quarter point
/// past its frame, inside its margin, more than the half physical pixel a box may overrun short
/// of its box's edge, it starts the next line; a row that wrapped by the frame alone kept it and
/// its box ran past the row's end (review egui-b 9, should 5); both ways.
#[test]
fn a_tool_button_wraps_by_its_box() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let r = light(&theme);
    let margin = r.toolbar.button(S::NONE).margin;
    let ctx = installed(&theme);
    for rtl in [false, true] {
        let mut time = 0.0;
        let mut lay = |width: f32| {
            let mut shown = (
                egui::Rect::NOTHING,
                egui::Rect::NOTHING,
                egui::Rect::NOTHING,
            );
            for _ in 0..3 {
                time += 1.0;
                let _ = pass(&ctx, at(time), |ui| {
                    ui.set_max_width(width);
                    let layout = if rtl {
                        egui::Layout::right_to_left(egui::Align::Min).with_main_wrap(true)
                    } else {
                        egui::Layout::left_to_right(egui::Align::Min).with_main_wrap(true)
                    };
                    ui.with_layout(layout, |ui| {
                        let room = ui.max_rect();
                        let first = in_tool_margin(ui, |ui| ui.button("Cut")).rect;
                        let second = in_tool_margin(ui, |ui| ui.button("Copy")).rect;
                        shown = (room, first, second);
                    });
                });
            }
            shown
        };
        let (room, first, second) = lay(400.0);
        assert!(
            (second.top() - first.top()).abs() < 1.0,
            "{rtl}: one line {first:?} {second:?}"
        );
        // the row's end a quarter point past the second frame's far edge
        let width = if rtl {
            room.right() - (second.left() - 0.25)
        } else {
            second.right() + 0.25 - room.left()
        };
        let (room, first, second) = lay(width);
        let slack = 0.5 / ctx.pixels_per_point();
        let boxed = if rtl {
            room.left() - (second.left() - margin.left)
        } else {
            second.right() + margin.right - room.right()
        };
        assert!(
            second.top() > first.bottom() && boxed <= slack,
            "{rtl} {width}: {second:?} after {first:?} in {room:?}"
        );
    }
    Ok(())
}

/// A disabled slider over a backdrop, a link and a segmented control, each a scope of its own,
/// start the next line of a wrapping row where the first line leaves them half their width, as
/// the crate's other scopes do, never laid at the cursor past the row's end (review egui-b 9,
/// should 2); both ways.
#[test]
fn a_scoped_widget_in_a_wrapping_row_starts_the_next_line() {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    type Add = fn(&mut egui::Ui) -> egui::Rect;
    let widgets: [(&str, Add); 3] = [
        ("slider", |ui| {
            let mut value = 0.5;
            let slider = crate::slider::Slider::new(&mut value, 0.0..=1.0)
                .enabled(false)
                .backdrop(egui::Color32::WHITE);
            ui.add(slider).rect
        }),
        ("link", |ui| {
            let link = crate::links::link(ui, "Open the file");
            ui.add(link).rect
        }),
        ("segmented control", |ui| {
            let mut selected = 0;
            let control = crate::segmented_control::SegmentedControl::new(
                &mut selected,
                ["One", "Two", "Three"],
            );
            ui.add(control).rect
        }),
    ];
    let mut past = Vec::new();
    for (name, add) in widgets {
        let mut alone = egui::Rect::NOTHING;
        for time in [1.0, 2.0] {
            let _ = pass(&ctx, at(time), |ui| alone = add(ui));
        }
        for rtl in [false, true] {
            let (mut room, mut first, mut laid) = (egui::Rect::NOTHING, egui::Rect::NOTHING, alone);
            for time in [3.0, 4.0, 5.0, 6.0] {
                let _ = pass(&ctx, at(time), |ui| {
                    ui.set_max_width(400.0);
                    let layout = if rtl {
                        egui::Layout::right_to_left(egui::Align::Min).with_main_wrap(true)
                    } else {
                        egui::Layout::left_to_right(egui::Align::Min).with_main_wrap(true)
                    };
                    ui.with_layout(layout, |ui| {
                        room = ui.max_rect();
                        let size = egui::vec2(400.0 - alone.width() / 2.0, 10.0);
                        first = ui.allocate_exact_size(size, egui::Sense::hover()).0;
                        laid = add(ui);
                    });
                });
            }
            let wrapped = laid.top() > first.bottom()
                && laid.right() <= room.right() + 0.5
                && laid.left() >= room.left() - 0.5;
            if !wrapped {
                past.push(format!(
                    "{name}, {rtl}: {laid:?} after {first:?} in {room:?}"
                ));
            }
        }
    }
    assert!(past.is_empty(), "{past:#?}");
}

/// A progress bar in a wrapping row is wrapped by its least width, not by the room its line left
/// it in the pass before (review egui-b 9, must 1): after a button it keeps the button's line and
/// reaches the row's end while the row narrows and the button's label grows, as long as its
/// least width fits beside the button, kde-breeze's `progress_bar.track(NONE).min_size[0]`;
/// where it does not, the bar starts the next line and fills it, as egui's own `ProgressBar`
/// does by its floor; both ways.
#[test]
fn a_progress_bar_in_a_wrapping_row_is_wrapped_by_its_least_width() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let least = light(&theme).progress_bar.track(S::NONE).min_size[0].ok_or("a least width")?;
    let ctx = installed(&theme);
    for rtl in [false, true] {
        let mut time = 0.0;
        let mut lay = |width: f32, label: &str| {
            let mut shown = (egui::Rect::NOTHING, egui::Rect::NOTHING);
            let mut room = egui::Rect::NOTHING;
            for _ in 0..3 {
                time += 1.0;
                let _ = pass(&ctx, at(time), |ui| {
                    ui.set_max_width(width);
                    let layout = if rtl {
                        egui::Layout::right_to_left(egui::Align::Min).with_main_wrap(true)
                    } else {
                        egui::Layout::left_to_right(egui::Align::Min).with_main_wrap(true)
                    };
                    ui.with_layout(layout, |ui| {
                        room = ui.max_rect();
                        let button = ui.add(Button::new(label)).rect;
                        let bar = ui.add(ProgressBar::new(0.5)).rect;
                        shown = (button, bar);
                    });
                });
            }
            (shown, room)
        };
        let end = |bar: egui::Rect, room: egui::Rect| {
            if rtl {
                bar.left() - room.left()
            } else {
                room.right() - bar.right()
            }
        };
        for (width, label) in [
            (400.0, "Open"),
            (399.0, "Open"),
            (390.0, "Open"),
            (390.0, "Open the file"),
        ] {
            let ((button, bar), room) = lay(width, label);
            let case = format!("{rtl} {width} {label:?}");
            assert!(
                (bar.top() - button.top()).abs() < 2.0,
                "{case}: {bar:?} not on the line of {button:?}"
            );
            assert!(end(bar, room).abs() < 0.5, "{case}: {bar:?} to {room:?}");
        }
        // a line that leaves the bar less than its least width: the bar on the next, filling it
        let ((button, _), _) = lay(400.0, "Open");
        let label = "Open the file at once with every setting kept";
        let ((wide, _), _) = lay(400.0, label);
        assert!(wide.width() > button.width());
        // half the least width beside the button
        let width = wide.width() + 0.5 * least;
        let ((button, bar), room) = lay(width, label);
        let case = format!("{rtl} {width}");
        assert!(
            bar.top() > button.bottom(),
            "{case}: {bar:?} after {button:?}"
        );
        assert!(
            (bar.width() - room.width()).abs() < 0.5,
            "{case}: {bar:?} fills {room:?}"
        );
    }
    Ok(())
}

/// A text-only tool button under kde-breeze keeps two advances of the space beside its label,
/// each rounded to a whole point, its label in the middle (kde-more.md K258: an auto-raised
/// `QToolButton` is W + 2s + 12 wide, s 2 at 7 pt, 3 at 10 pt, 5 at 14 pt): its frame, inside
/// its margin of 1 a side, is the label, that room and its resting line and padding, 5 a side,
/// at 7, 10 and 14 pt, and with the label patched to 10.5 px, at scales 1, 1.25 and 2, for
/// K258's three labels and one with an `&`,
/// which counts as egui draws it. W is the label's natural width as Qt sizes it
/// (`native_theme_egui::fonts::natural_width`, K257), not egui's laid width, which differs from
/// it in some; the space is its advance as Qt gives it (`native_theme_egui::fonts::space_advance`,
/// K258), not egui's own advance rounded, which differs from it at some sizes.
#[test]
fn a_text_only_tool_button_keeps_two_spaces_beside_its_label() -> TestResult {
    let labels = ["First", "Second", "tOsmK oqL19l; 7FEiKő", "Save & Close"];
    let mut wrong = Vec::new();
    let (mut unlike_spaces, mut unlike_eguis) = (0, 0);
    // K258's sizes, and a tool button label of 10.5 pixels, where egui's own advance of its
    // face's space, rounded, is 2 and Qt's, at the pixel size Qt takes, 3
    let sizes = [(7.0, None), (10.0, None), (14.0, None), (10.0, Some(10.5))];
    for (points, own) in sizes {
        let mut theme = super::rows::breeze(points);
        if let Some(own) = own {
            use native_theme_egui::native_theme::{TextPatch, ThemePatch, ToolbarRule};
            let label = ToolbarRule::new().button_label(TextPatch::new().size_px(own));
            theme = theme.with_patch(ThemePatch::new().toolbar(label));
        }
        let r = light(&theme);
        let spaces = r.toolbar.button_label_spaces.ok_or("no room stated")?;
        let part = r.toolbar.button(S::NONE);
        let line = match part.stroke {
            native_theme_egui::native_theme::Stroke::Uniform { width, .. } => width,
            other => return Err(format!("no uniform resting line: {other:?}").into()),
        };
        let sides = 2.0 * line + part.padding.left + part.padding.right;
        for ppp in [1.0, 1.25, 2.0] {
            for words in labels {
                let mut ctx = None;
                let (out, tool) = super::rows::settled(&theme, ppp, |ui| {
                    ctx = Some(ui.ctx().clone());
                    ui.add(Button::new(words).kind(ButtonKind::Tool))
                });
                let text = painted_text(&out, words)?;
                let font = (text.galley.job.sections.first())
                    .map(|section| section.format.font_id.clone())
                    .ok_or("no section")?;
                let ctx = ctx.ok_or("no pass")?;
                let space = ctx
                    .fonts(|f| native_theme_egui::fonts::space_advance(f.definitions(), &font))
                    .ok_or_else(|| format!("{points} pt: no space advance"))?;
                let eguis = ctx.fonts_mut(|f| f.glyph_width(&font, ' '));
                unlike_spaces += usize::from((eguis + 0.5).floor() != space);
                let label = text.galley.size().x;
                let shown = words.replace('&', "&&");
                let natural = ctx
                    .fonts(|f| {
                        native_theme_egui::fonts::natural_width(f.definitions(), &font, &shown, ppp)
                    })
                    .ok_or_else(|| format!("{words:?}: no natural width"))?;
                unlike_eguis += usize::from((natural - label).abs() > 0.01);
                let want = natural + spaces * space + sides;
                let width = tool.rect.width();
                if (width - want).abs() > 0.001 {
                    wrong.push(format!(
                        "{points} pt at {ppp}, {words:?}: {width} wide, want {want} (W {label})"
                    ));
                }
                let middle = text.pos.x + 0.5 * label;
                if (middle - tool.rect.center().x).abs() * ppp > 1.0 {
                    wrong.push(format!(
                        "{points} pt at {ppp}, {words:?}: the label's middle {middle}, the \
                         button's {}",
                        tool.rect.center().x
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(unlike_spaces > 0, "the space is egui's own all along");
    assert!(
        unlike_eguis > 0,
        "the natural width is egui's own all along"
    );
    Ok(())
}

/// Over every preset, light and dark, no kind of button that is on is filled disabled as it is
/// enabled; and material-3's tool button, whose theme states no fill for `CHECKED` and dims by no
/// opacity, is then the disabled one that is off: no frame, the disabled label.
#[test]
fn a_disabled_button_that_is_on_looks_disabled() {
    let mut wrong = Vec::new();
    for &preset in Preset::ALL {
        let theme = NtTheme::preset(preset);
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            for kind in [
                ButtonKind::Push,
                ButtonKind::Default,
                ButtonKind::Primary,
                ButtonKind::Flat,
                ButtonKind::Tool,
            ] {
                let shown = |on: bool, enabled: bool| {
                    let ctx = installed_still(&theme);
                    ctx.set_theme(scheme);
                    let add = |ui: &mut egui::Ui| {
                        ui.add(Button::new("Bold").kind(kind).selected(on).enabled(enabled))
                    };
                    let (out, r) = driven(&ctx, Drive::Rest, add);
                    painted(&out, r.rect, "Bold")
                };
                let (enabled, disabled) = (shown(true, true), shown(true, false));
                let fill = |(frame, _): Painted| frame.map(|(fill, _)| fill);
                if fill(enabled) == fill(disabled) {
                    wrong.push(format!("{preset:?} {scheme:?}, {kind:?}: {disabled:?}"));
                }
                if preset == Preset::Material3 && kind == ButtonKind::Tool {
                    let off = shown(false, false);
                    assert_eq!(disabled, off, "{preset:?} {scheme:?}");
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A layout that wraps into columns is left as egui lays it: the widgets wrap a row only, and
/// the `Ui` round a second column, which egui's own labels wrapped into, stays finite where a
/// widget in it is wider than the room beside it.
#[test]
fn a_wrapping_column_is_left_as_it_comes() {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let mut size = egui::Vec2::ZERO;
    let mut wide = egui::Rect::NOTHING;
    for at_time in [1.0, 2.0, 3.0] {
        let _ = pass(&ctx, at(at_time), |ui| {
            ui.set_max_size(egui::vec2(120.0, 80.0));
            let layout = egui::Layout::top_down(egui::Align::Min).with_main_wrap(true);
            let column = ui.with_layout(layout, |ui| {
                for text in ["one", "two", "three", "four", "five", "six"] {
                    let _ = ui.label(text);
                }
                wide = ui.add(Button::new("A much wider button")).rect;
            });
            size = column.response.rect.size();
        });
    }
    assert!(wide.left() > 0.5, "the premise: a second column, {wide:?}");
    assert!(size.is_finite(), "{size:?}");
}
