//! Every widget that can be disabled as a whole, drawn enabled and disabled:
//! each visible part is dimmed once, by `colors.disabled_opacity` where the
//! theme states its look at rest for `DISABLED` too, else by the look it
//! states.

use std::collections::BTreeMap;

use iced_core::time::Instant;
use iced_core::{Element, Event, Layout, Length, Point, Size, Theme, mouse, svg};
use iced_widget::text_editor::Content;
use native_theme::{Preset, ResolvedTheme, TextStyle, ThemeContext, WidgetState};

use super::table::table_query;
use super::text_field::tests::{El, Swatch, TestResult, Window};
use super::*;
use crate::Mapped;

const SIZE: Size = Size::new(300.0, 160.0);
const SCALE: f32 = 2.0;
const OPTIONS: &[&str] = &["Alpha", "Beta"];
/// How far a channel may lie from the colour worked out, each layer rounded
/// on its own.
const NEAR: f32 = 2.5;
/// A colour of fewer pixels at [`SCALE`] is the edge of a part.
const EDGE: usize = 100;

type Rgb = [u8; 3];
type Text = Content<iced::Renderer>;
type Make = for<'a> fn(&ResolvedTheme, bool, &'a Text) -> Mapped<El<'a>>;

const INK: Rgb = [0x2e, 0x34, 0x36];
const ACCENT: Rgb = [0x35, 0x84, 0xe4];
const DANGER: Rgb = [0xe0, 0x1b, 0x24];
const SUCCESS: Rgb = [0x2e, 0xc2, 0x7e];
const WARNING: Rgb = [0xe5, 0xa5, 0x0a];
const WHITE: Rgb = [0xff; 3];
const RED: Rgb = [0xd4, 0x22, 0x35];
const FIELD: Rgb = [0xe6, 0xe6, 0xe7];
const LINE: Rgb = [0xdc, 0xdc, 0xdd];
const TAB_LINE: Rgb = [0xdb, 0xdb, 0xdd];
const GROOVE: Rgb = [0x92; 3];
const SIDE_BAR: Rgb = [0xeb, 0xeb, 0xed];

/// A part of an enabled widget under adwaita light: its colour, and how the
/// disabled one is drawn.
struct Part {
    name: &'static str,
    enabled: Rgb,
    /// The enabled colours of the parts it lies on, the lowest first, where
    /// each is faded by itself; none where the widget is faded as one.
    over: &'static [Rgb],
    /// What a share of it lies on beside [`Self::over`].
    partly_over: Option<Rgb>,
    /// The colour stated for `DISABLED`, another than at rest.
    stated: Option<Rgb>,
    /// The opacity stated for `DISABLED`, in place of the theme's.
    opacity: Option<f32>,
}

const fn part(name: &'static str, enabled: Rgb) -> Part {
    Part {
        name,
        enabled,
        over: &[],
        partly_over: None,
        stated: None,
        opacity: None,
    }
}

impl Part {
    const fn over(self, over: &'static [Rgb]) -> Self {
        Self { over, ..self }
    }

    const fn partly_over(self, under: Rgb) -> Self {
        Self {
            partly_over: Some(under),
            ..self
        }
    }

    const fn stated(self, color: Rgb) -> Self {
        Self {
            stated: Some(color),
            ..self
        }
    }

    const fn at(self, opacity: f32) -> Self {
        Self {
            opacity: Some(opacity),
            ..self
        }
    }

    /// The colours of the disabled part, on `ground`, each part dimmed once
    /// by `dim`: on [`Self::over`] and on [`Self::partly_over`] too.
    fn disabled(&self, ground: Rgb, dim: f32) -> [[f32; 3]; 2] {
        let ground = ground.map(f32::from);
        let under = (self.over.iter()).fold(ground, |under, on| mixed(under, *on, dim));
        let partly = (self.partly_over).map_or(under, |on| mixed(under, on, dim));
        let color = self.stated.unwrap_or(self.enabled);
        [under, partly].map(|under| mixed(under, color, self.opacity.unwrap_or(dim)))
    }
}

fn mixed(under: [f32; 3], on: Rgb, share: f32) -> [f32; 3] {
    let [r, g, b] = under;
    let [on_r, on_g, on_b] = on.map(f32::from);
    [(r, on_r), (g, on_g), (b, on_b)].map(|(under, on)| under + (on - under) * share)
}

fn near(got: Rgb, want: [f32; 3]) -> bool {
    got.iter()
        .zip(want)
        .all(|(got, want)| (f32::from(*got) - want).abs() <= NEAR)
}

/// A square of one colour, the whole of its view box.
fn picture() -> svg::Handle {
    svg::Handle::from_memory(
        br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#d42235" d="M0 0h16v16H0z"/></svg>"##
            .as_slice(),
    )
}

/// A picture as large as [`picture`] that shows nothing.
fn blank() -> svg::Handle {
    svg::Handle::from_memory(
        br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"/>"##.as_slice(),
    )
}

fn swatch() -> El<'static> {
    Element::new(Swatch(16.0))
}

fn empty() -> El<'static> {
    iced_widget::space().width(16.0).height(16.0).into()
}

fn rows() -> Vec<ListRow<'static, (), iced::Renderer>> {
    vec![
        ListRow::new(swatch()).icon(Icon::in_text_color(picture())),
        ListRow::new(swatch()).icon(Icon::in_own_colors(picture())),
        ListRow::new(swatch()),
    ]
}

fn state_of_view(on: bool) -> WidgetState {
    if on {
        WidgetState::NONE
    } else {
        WidgetState::DISABLED
    }
}

/// A button of `kind` with a label.
fn labelled(r: &ResolvedTheme, on: bool, kind: ButtonKind) -> Mapped<El<'static>> {
    Ok(Button::new(r, kind, swatch())?
        .on_press_maybe(on.then_some(()))
        .into())
}

/// A tool button showing `icon` alone.
fn tool(r: &ResolvedTheme, on: bool, icon: Icon, checked: bool) -> Mapped<El<'static>> {
    Ok(Button::icon_only(r, ButtonKind::Toolbar, icon)?
        .checked(checked)
        .on_press_maybe(on.then_some(()))
        .into())
}

/// A view's label by state.
type Label = fn(&ResolvedTheme, WidgetState) -> TextStyle;

/// A view, enabled or not, whose last label is a [`swatch`] on a part chosen
/// or not.
type Chosen = fn(&ResolvedTheme, bool, bool) -> Mapped<El<'static>>;

/// Under every preset that dims by no opacity, the label of a chosen row,
/// tab, cell or segment of a disabled view, where the theme letters it as an
/// enabled view's, is in `colors.disabled_text`, so that it differs from an
/// enabled view's; but in its own colour where that text could hardly be
/// read on its fill: its contrast there under 2 and under nine tenths of the
/// one on the ground the part shows unchosen, both as drawn. Only fills of
/// the macOS presets are such: the accent, and macos-monterey's greys in
/// dark. No case lies near either limit, so that neither decides one by a
/// hair.
#[test]
fn a_disabled_views_chosen_label_is_kept_where_the_disabled_text_is_hardly_read() -> TestResult {
    let view = WidgetState::UNFOCUSED_VIEW;
    let views: [(&str, WidgetState, Label, Chosen); 7] = [
        (
            "list",
            view,
            |r, x| r.list.item_label(x),
            |r, on, chosen| {
                let rows = [swatch(), swatch()].map(ListRow::new);
                let list = List::new(r, rows, Some(usize::from(chosen)), |_| ())?;
                Ok(list.enabled(on).into())
            },
        ),
        (
            "side bar",
            view,
            |r, x| r.sidebar.item_label(x),
            |r, on, chosen| {
                let rows = [swatch(), swatch()].map(ListRow::new);
                let bar = SideBar::new(r, rows, usize::from(chosen), |_| ())?;
                Ok(bar.width(120.0).enabled(on).into())
            },
        ),
        (
            "table",
            view,
            |r, x| r.list.item_label(table_query(x, false)),
            |r, on, chosen| {
                let rows = vec![vec![swatch()], vec![swatch()], vec![swatch()]];
                let row = if chosen { 2 } else { 0 };
                let table = Table::new(r, vec![Column::new(swatch())], rows, Some(row), |_| ())?;
                Ok(table.stripes(true).enabled(on).into())
            },
        ),
        (
            "table's alternate row",
            view,
            |r, x| r.list.item_label(table_query(x, true)),
            |r, on, chosen| {
                let rows = vec![vec![swatch()], vec![swatch()]];
                let row = usize::from(chosen);
                let table = Table::new(r, vec![Column::new(swatch())], rows, Some(row), |_| ())?;
                Ok(table.stripes(true).enabled(on).into())
            },
        ),
        (
            "table's column title",
            WidgetState::NONE,
            |r, x| r.list.header_label(table_query(x, false)),
            |r, on, chosen| {
                // Wider than its label, whose neighbour lies clear of it.
                let column = || Column::new(swatch()).width(60.0);
                let table = Table::new(r, vec![column(), column()], Vec::new(), None, |_| ())?;
                let table = table.column_selection([usize::from(chosen)], true, |_| ());
                Ok(table.enabled(on).into())
            },
        ),
        (
            "tab bar",
            WidgetState::NONE,
            |r, x| r.tab.label(x),
            |r, on, chosen| {
                let tabs = vec![swatch(), swatch()];
                let bar = TabBar::new(r, tabs, usize::from(chosen), |_| ())?;
                Ok(bar.enabled(on).into())
            },
        ),
        (
            "segmented control",
            WidgetState::NONE,
            |r, x| r.segmented_control.label(x),
            |r, on, chosen| {
                let segments = vec![swatch(), swatch()];
                let control = Segmented::new(r, segments, usize::from(chosen), |_| ())?;
                Ok(control.enabled(on).into())
            },
        ),
    ];
    let contrast = |color: [f32; 3], under: Rgb| {
        let [r, g, b] = color.map(|channel| channel / 255.0);
        let [under_r, under_g, under_b] = under;
        native_theme::Color::rgb(r, g, b).contrast_ratio(native_theme::Color::from_srgb8(
            under_r, under_g, under_b, 255,
        ))
    };
    let (mut wrong, mut kept, mut table) = (Vec::new(), Vec::new(), Vec::new());
    for preset in Preset::ALL.iter().copied() {
        for (scheme, ctx) in [
            ("light", ThemeContext::light()),
            ("dark", ThemeContext::dark()),
        ] {
            let r = theme(preset, &ctx);
            if r.colors.disabled_opacity < 1.0 {
                continue;
            }
            for (view, always, label, make) in views {
                let segment = view == "segmented control";
                if segment
                    && r.segmented_control
                        .disabled_opacity
                        .is_some_and(|o| o < 1.0)
                {
                    continue;
                }
                let (chosen, off) = (always | WidgetState::SELECTED, WidgetState::DISABLED);
                let color = |state| crate::text_color_of(&label(&r, state));
                let case = format!("{preset:?} {scheme}: {view}");
                if color(chosen | off) != color(chosen) {
                    table.push(format!("{case}: a disabled look stated"));
                    continue;
                }
                let drawn = |on, chosen| {
                    let element = make(&r, on, chosen).map_err(|e| format!("{e:?}"))?;
                    label_on_its_fill(&r, element)
                };
                let ((on, _), (off, fill)) = (drawn(true, true)?, drawn(false, true)?);
                let (_, ground) = drawn(false, false)?;
                let laid = |color: iced_core::Color, under: Rgb| {
                    let [r, g, b, _] = color.into_rgba8();
                    mixed(under.map(f32::from), [r, g, b], color.a)
                };
                let disabled = crate::to_color(r.colors.disabled_text);
                let [on_fill, on_ground] =
                    [fill, ground].map(|under| contrast(laid(disabled, under), under));
                let share = on_fill / on_ground;
                let keeps = on_fill < 2.0 && share < 0.9;
                table.push(format!(
                    "{case}: {on_fill:.2} on {fill:?}, {on_ground:.2} on {ground:?}, {share:.3}, \
                     kept {keeps}"
                ));
                if keeps {
                    kept.push(preset);
                }
                if (on_fill < 2.0 && share > 0.88 && share < 0.95)
                    || (share < 0.9 && on_fill > 1.8 && on_fill < 2.2)
                {
                    wrong.push(format!("{case}: {on_fill:.2}, {share:.3}: near a limit"));
                }
                let want = if keeps {
                    laid(color(chosen).ok_or("no chosen label")?, fill)
                } else {
                    laid(disabled, fill)
                };
                if !near(off, want) || (!keeps && off == on) {
                    wrong.push(format!(
                        "{case}, kept {keeps}: {off:?} on {fill:?}, not {want:?}, enabled {on:?}"
                    ));
                }
            }
        }
    }
    let table = table.join("\n");
    assert!(
        kept.contains(&Preset::MacosMonterey) && kept.contains(&Preset::MacosTahoe),
        "{table}"
    );
    assert!(
        kept.iter()
            .all(|preset| matches!(preset, Preset::MacosMonterey | Preset::MacosTahoe)),
        "{table}"
    );
    assert!(wrong.is_empty(), "{}\n\n{table}", wrong.join("\n"));
    Ok(())
}

/// The colour drawn in the last [`swatch`] of `element`, a label, and the one
/// two pixels before it.
fn label_on_its_fill(r: &ResolvedTheme, element: El<'_>) -> Result<(Rgb, Rgb), String> {
    fn last(layout: Layout<'_>, found: &mut Option<Point>) {
        let bounds = layout.bounds();
        if layout.children().next().is_none() && bounds.size() == Size::new(16.0, 16.0) {
            *found = Some(Point::new(bounds.x, bounds.center_y()));
        }
        for child in layout.children() {
            last(child, found);
        }
    }
    let mut window = on_the_ground(r, element)?;
    let mut found = None;
    last(Layout::new(&window.node), &mut found);
    let at = found.ok_or("no swatch")?;
    let shot = window.shot(1.0);
    let color = |x: f32| {
        window
            .pixel(&shot, 1.0, x as u32, at.y as u32)
            .ok_or("the swatch lies outside the window")
    };
    Ok((color(at.x + 8.0)?, color(at.x - 2.0)?))
}

/// Every widget with a switch that disables all of it, and its parts under
/// adwaita light.
fn cases() -> Vec<(&'static str, Make, Vec<Part>)> {
    #[cfg_attr(not(feature = "iced_aw"), allow(unused_mut))]
    let mut cases: Vec<(&'static str, Make, Vec<Part>)> = vec![
        (
            "push button",
            |r, on, _| labelled(r, on, ButtonKind::Plain),
            vec![part("fill", FIELD), part("label", INK).over(&[FIELD])],
        ),
        (
            "primary button",
            |r, on, _| labelled(r, on, ButtonKind::Primary),
            vec![part("fill", ACCENT), part("label", WHITE).over(&[ACCENT])],
        ),
        (
            "default button",
            |r, on, _| labelled(r, on, ButtonKind::Default),
            vec![part("fill", ACCENT), part("label", WHITE).over(&[ACCENT])],
        ),
        (
            "danger button",
            |r, on, _| labelled(r, on, ButtonKind::Danger),
            vec![part("fill", DANGER), part("label", WHITE).over(&[DANGER])],
        ),
        (
            "success button",
            |r, on, _| labelled(r, on, ButtonKind::Success),
            vec![part("fill", SUCCESS), part("label", WHITE).over(&[SUCCESS])],
        ),
        (
            "warning button",
            |r, on, _| labelled(r, on, ButtonKind::Warning),
            vec![part("fill", WARNING), part("label", INK).over(&[WARNING])],
        ),
        (
            "link button",
            |r, on, _| labelled(r, on, ButtonKind::Link),
            vec![part("label", [0x1b, 0x6a, 0xcb])],
        ),
        (
            "flat button",
            |r, on, _| labelled(r, on, ButtonKind::Flat),
            vec![part("label", INK)],
        ),
        (
            "tool button, checked",
            |r, on, _| tool(r, on, Icon::in_own_colors(picture()), true),
            vec![part("fill", FIELD), part("own icon", RED).over(&[FIELD])],
        ),
        (
            "tool button",
            |r, on, _| tool(r, on, Icon::in_text_color(picture()), false),
            vec![part("text icon", INK)],
        ),
        (
            "check box, off",
            |r, on, _| {
                Ok(Checkbox::new(r, swatch(), Checked::Off)?
                    .on_toggle_maybe(on.then_some(|_| ()))
                    .into())
            },
            vec![
                part("fill", WHITE),
                part("frame", [0xe0, 0xe0, 0xe1]),
                part("label", INK),
            ],
        ),
        (
            "check box, on",
            |r, on, _| {
                Ok(Checkbox::new(r, swatch(), Checked::On)?
                    .on_toggle_maybe(on.then_some(|_| ()))
                    .into())
            },
            vec![
                part("fill", ACCENT),
                part("mark", WHITE),
                part("label", INK),
            ],
        ),
        (
            "radio button, on",
            |r, on, _| {
                Ok(Radio::new(r, swatch(), true)?
                    .on_press_maybe(on.then_some(()))
                    .into())
            },
            vec![
                part("fill", ACCENT),
                part("mark", WHITE),
                part("label", INK),
            ],
        ),
        (
            "check row",
            |r, on, _| {
                Ok(CheckRow::new(r, "Label", true)?
                    .enabled(on)
                    .on_toggle(|_| ())
                    .into())
            },
            vec![
                part("fill", ACCENT),
                part("mark", WHITE),
                part("label", INK),
            ],
        ),
        (
            "combo box",
            |r, on, _| {
                let field = ComboBox::new(r, OPTIONS, "Alpha", |_| ())?;
                Ok(if on {
                    field.on_input(|_| ()).into()
                } else {
                    field.into()
                })
            },
            vec![
                part("field", FIELD),
                part("text and arrow", INK).over(&[FIELD]),
            ],
        ),
        (
            "drop-down",
            |r, on, _| {
                Ok(DropDown::new(r, OPTIONS, Some(&"Alpha"), |_| ())?
                    .enabled(on)
                    .into())
            },
            vec![part("field", FIELD), part("text and arrow", INK)],
        ),
        (
            "drop-down, nothing chosen",
            |r, on, _| {
                Ok(DropDown::new(r, OPTIONS, None, |_| ())?
                    .placeholder("Value")
                    .enabled(on)
                    .into())
            },
            vec![
                part("field", FIELD),
                part("placeholder", [0x92, 0x95, 0x95]),
                part("arrow", INK),
            ],
        ),
        (
            "list",
            |r, on, _| Ok(List::new(r, rows(), Some(2), |_| ())?.enabled(on).into()),
            vec![
                part("frame", LINE),
                part("selection", ACCENT),
                part("label and text icon", INK),
                part("own icon", RED),
                part("selected label", WHITE).over(&[ACCENT]).stated(INK),
            ],
        ),
        (
            "side bar",
            |r, on, _| {
                Ok(SideBar::new(r, rows(), 2, |_| ())?
                    .section(0, swatch())
                    .width(120.0)
                    .enabled(on)
                    .into())
            },
            vec![
                part("fill", SIDE_BAR),
                part("line", LINE).over(&[SIDE_BAR]),
                part("selection", ACCENT).over(&[SIDE_BAR]),
                part("header, label and text icon", INK).over(&[SIDE_BAR]),
                part("own icon", RED).over(&[SIDE_BAR]),
                part("selected label", WHITE).over(&[SIDE_BAR, ACCENT]),
            ],
        ),
        (
            "table",
            |r, on, _| {
                let columns = vec![
                    Column::new(swatch())
                        .width(60.0)
                        .sort(Some(Sort::Ascending)),
                    Column::new(swatch()).width(60.0),
                ];
                let rows = (0..6)
                    .map(|row| match row {
                        1 => vec![empty(), empty()],
                        _ => vec![swatch(), swatch()],
                    })
                    .collect();
                Ok(Table::new(r, columns, rows, Some(1), |_| ())?
                    .grid(true)
                    .stripes(true)
                    .height(100.0)
                    .enabled(on)
                    .into())
            },
            vec![
                part("header", WHITE),
                part("frame and grid", LINE),
                part("selection", ACCENT),
                part("titles and labels", INK),
                part("scroll handle", GROOVE),
            ],
        ),
        (
            "number field",
            |r, on, _| {
                Ok(NumberField::new(r, 5, 0..=9, |_| ())?
                    .width(100.0)
                    .enabled(on)
                    .into())
            },
            vec![
                part("field", FIELD),
                part("text and steps", INK).over(&[FIELD]),
            ],
        ),
        (
            "progress bar",
            |r, on, _| {
                Ok(ProgressBar::new(r, Some(0.5))?
                    .label("50 %")
                    .enabled(on)
                    .into())
            },
            vec![
                part("groove", GROOVE),
                part("fill", ACCENT),
                part("label", INK),
            ],
        ),
        (
            "busy progress bar",
            |r, on, _| Ok(ProgressBar::new(r, None)?.enabled(on).into()),
            vec![part("fill", ACCENT)],
        ),
        (
            "segmented control",
            |r, on, _| {
                Ok(
                    Segmented::new(r, vec![swatch(), swatch(), swatch()], 0, |_| ())?
                        .enabled(on)
                        .into(),
                )
            },
            vec![
                part("fill", FIELD),
                part("chosen segment", WHITE),
                part("separator", [0xca, 0xca, 0xcc]),
                part("label", INK),
                part("chosen label", [0x33, 0x33, 0x38]),
            ],
        ),
        (
            "slider",
            |r, on, _| {
                Ok(Slider::new(r, 0.0..=10.0, 5.0, |_| ())?
                    .ticks([0.0, 5.0, 10.0], TickSide::Below)
                    .enabled(on)
                    .into())
            },
            vec![
                part("groove", GROOVE),
                part("fill", ACCENT),
                part("handle", WHITE),
            ],
        ),
        (
            "tab bar",
            |r, on, _| {
                Ok(TabBar::new(r, vec![swatch(), swatch()], 0, |_| ())?
                    .enabled(on)
                    .into())
            },
            vec![
                part("line", TAB_LINE),
                part("indicator", ACCENT).partly_over(TAB_LINE),
                part("label", INK),
            ],
        ),
        (
            "tab bar, scrolling",
            |r, on, _| {
                Ok(
                    TabBar::new(r, (0..12).map(|_| swatch()).collect(), 6, |_| ())?
                        .scroll_arrows(
                            Some(Icon::in_text_color(picture())),
                            Some(Icon::in_text_color(picture())),
                        )
                        .enabled(on)
                        .into(),
                )
            },
            vec![
                part("line", TAB_LINE),
                part("indicator", ACCENT).partly_over(TAB_LINE),
                part("label", INK),
                // The arrow's own opacity while disabled (GN-77).
                part("scroll arrow", [0x32, 0x32, 0x37]).at(0.3),
            ],
        ),
        (
            "text field",
            |r, on, _| {
                let field = TextField::new(r, "", "Value")?.width(120.0);
                Ok(if on {
                    field.on_input(|_| ()).into()
                } else {
                    field.into()
                })
            },
            vec![part("field", FIELD), part("text", INK).over(&[FIELD])],
        ),
        (
            "empty text field",
            |r, on, _| {
                let field = TextField::new(r, "Value", "")?.width(120.0);
                Ok(if on {
                    field.on_input(|_| ()).into()
                } else {
                    field.into()
                })
            },
            vec![
                part("field", FIELD),
                part("placeholder", [0x92, 0x95, 0x95]).over(&[FIELD]),
            ],
        ),
        (
            "text area",
            |r, on, content| {
                let area = TextArea::new(r, content)?.width(120.0);
                Ok(if on {
                    area.on_action(|_| ()).into()
                } else {
                    area.into()
                })
            },
            vec![part("field", FIELD), part("text", INK).over(&[FIELD])],
        ),
        (
            "scroll area",
            |r, on, _| {
                let tall = iced_widget::space().width(60.0).height(400.0);
                Ok(scroll(r, state_of_view(on), Scroll::Vertical, tall)?
                    .height(80.0)
                    .into())
            },
            vec![part("handle", GROOVE)],
        ),
    ];
    #[cfg(feature = "iced_aw")]
    cases.extend([
        (
            "group box",
            (|r, on, _| {
                let inside = iced_widget::space().width(60.0).height(30.0);
                group_box(r, state_of_view(on), Some("Title"), inside)
            }) as Make,
            vec![part("frame", [0xb1; 3]), part("title", INK)],
        ),
        (
            "menu bar",
            |r, on, _| {
                if on {
                    menu::bar(r, vec![(swatch(), vec![menu::separator(r)])])
                } else {
                    menu::bar_disabled(r, vec![swatch()])
                }
            },
            vec![part("line", LINE), part("title", INK)],
        ),
        (
            "mnemonic menu bar",
            |r, on, _| {
                if on {
                    menu::mnemonic_bar(r, vec![("File", vec![menu::separator(r)])])
                } else {
                    menu::mnemonic_bar_disabled(r, vec!["File"])
                }
            },
            vec![part("line", LINE), part("title", INK)],
        ),
    ]);
    cases
}

/// `element` drawn on the window's colours of `r`, red, green and blue by
/// pixel, after one frame: an iced widget knows it is enabled only then.
fn shot(r: &ResolvedTheme, element: El<'_>) -> Result<Vec<Rgb>, String> {
    let shot = on_the_ground(r, element)?.shot(SCALE);
    Ok(shot
        .chunks(4)
        .filter_map(|pixel| pixel.first_chunk::<3>().copied())
        .collect())
}

/// A window of `element` on the window's colours of `r`, one frame old.
fn on_the_ground<'a>(r: &ResolvedTheme, element: El<'a>) -> Result<Window<'a>, String> {
    let window = &r.colors.window;
    let (Some(ground), Some(ink)) = (window.background, window.foreground) else {
        return Err("no window colours".into());
    };
    let [ground, ink] = [ground, ink].map(crate::to_color);
    let element = iced_widget::container(element)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(20)
        .style(move |_: &Theme| iced_widget::container::Style {
            text_color: Some(ink),
            background: Some(iced_core::Background::Color(ground)),
            ..Default::default()
        });
    let mut window = Window::new(element.into(), SIZE)?;
    let _ = window.redraw_at(Instant::now());
    Ok(window)
}

fn shown(r: &ResolvedTheme, make: Make, on: bool) -> Result<Vec<Rgb>, String> {
    let content = Text::with_text("Value");
    let element = make(r, on, &content).map_err(|e| format!("{e:?}"))?;
    shot(r, element)
}

/// `preset`'s theme, its scroll bars shown at rest, its lists with an icon's
/// size.
fn theme(preset: Preset, ctx: &ThemeContext) -> ResolvedTheme {
    let mut r = native_theme::Theme::preset(preset).resolve(ctx);
    r.scrollbar.overlay_mode = false;
    r.list.icon_size = r.list.icon_size.or(Some(16.0));
    r.list.icon_text_gap = r.list.icon_text_gap.or(Some(8.0));
    r
}

/// Under adwaita, whose disabled parts look as at rest, each part of a
/// disabled widget is the enabled one's at `colors.disabled_opacity` once,
/// over the parts below it drawn so too, whether the widget fades each part
/// or all of it as one; a tab bar's scroll arrow, which states an opacity of
/// its own, is at that alone. No part is left out of the table, and nothing
/// shows in the disabled widget alone.
#[test]
fn each_part_of_a_disabled_widget_is_dimmed_once() -> TestResult {
    let r = theme(Preset::Adwaita, &ThemeContext::light());
    let dim = r.colors.disabled_opacity;
    assert_eq!(dim, 0.5);
    let mut wrong = Vec::new();
    for (widget, make, parts) in cases() {
        let (on, off) = (shown(&r, make, true)?, shown(&r, make, false)?);
        let ground = *on.first().ok_or("no pixel")?;
        let mut seen: BTreeMap<Rgb, BTreeMap<Rgb, usize>> = BTreeMap::new();
        for (on, off) in on.iter().zip(&off) {
            *seen.entry(*on).or_default().entry(*off).or_default() += 1;
        }
        for part in &parts {
            let want = part.disabled(ground, dim);
            let drawn = seen.remove(&part.enabled).unwrap_or_default();
            let all: usize = drawn.values().sum();
            let right: usize = (drawn.iter())
                .filter_map(|(off, n)| want.iter().any(|want| near(*off, *want)).then_some(n))
                .sum();
            // A pixel in twenty may lie at an edge the two draw apart.
            if all == 0 || right < all - all.div_ceil(20) {
                wrong.push(format!(
                    "{widget}: {}: {:02x?} is {:02x?}, not {:02x?}",
                    part.name,
                    part.enabled,
                    drawn.iter().max_by_key(|(_, n)| **n),
                    want.map(|color| color.map(|channel| channel.round() as u8)),
                ));
            }
        }
        for (on, drawn) in seen {
            for (off, n) in drawn.into_iter().filter(|(_, n)| *n > EDGE) {
                let far = |color: Rgb| -> f32 {
                    (color.iter().zip(ground))
                        .map(|(channel, ground)| f32::from(channel.abs_diff(ground)))
                        .fold(0.0, f32::max)
                };
                let dimmed = far(off) / far(on).max(1.0);
                let fine = if on == ground {
                    off == ground
                } else {
                    (0.4..=0.6).contains(&dimmed)
                };
                if !fine {
                    wrong.push(format!(
                        "{widget}: {n} pixels in no part: {on:02x?} is {off:02x?}, {dimmed:.2}",
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// The middle of every box laid out in `window`.
fn middles(window: &Window<'_>) -> Vec<Point> {
    fn gather(layout: Layout<'_>, into: &mut Vec<Point>) {
        into.push(layout.bounds().center());
        for child in layout.children() {
            gather(child, into);
        }
    }
    let mut middles = Vec::new();
    gather(Layout::new(&window.node), &mut middles);
    middles
}

/// Under every preset that does not state how its lists behave
/// (`list.interaction`), a disabled widget, and a disabled row of an enabled
/// list, side bar and table, looks under the pointer as it does away from
/// it, wherever the pointer stands on it.
#[test]
fn a_disabled_widget_does_not_light_up_under_the_pointer() -> TestResult {
    type Rows = Vec<ListRow<'static, (), iced::Renderer>>;
    fn off(rows: Rows) -> Rows {
        rows.into_iter().map(|row| row.enabled(false)).collect()
    }
    let mut cases: Vec<(&str, Make)> = cases()
        .into_iter()
        .map(|(widget, make, _)| (widget, make))
        .collect();
    cases.extend([
        (
            "rows of a list",
            (|r, _, _| Ok(List::new(r, off(rows()), Some(1), |_| ())?.into())) as Make,
        ),
        ("rows of a side bar", |r, _, _| {
            Ok(SideBar::new(r, off(rows()), 1, |_| ())?.width(120.0).into())
        }),
        ("rows of a table", |r, _, _| {
            let columns = vec![Column::new(swatch()), Column::new(swatch())];
            let rows = (0..3).map(|_| vec![swatch(), swatch()]).collect();
            Ok(Table::new(r, columns, rows, Some(1), |_| ())?
                .stripes(true)
                .disabled_rows(0..3)
                .into())
        }),
    ]);
    let mut wrong = Vec::new();
    for preset in Preset::ALL.iter().copied() {
        for (scheme, ctx) in [
            ("light", ThemeContext::light()),
            ("dark", ThemeContext::dark()),
        ] {
            let r = theme(preset, &ctx);
            if r.list.interaction.is_some() {
                continue;
            }
            for (widget, make) in &cases {
                let content = Text::with_text("Value");
                let element = make(&r, false, &content).map_err(|e| format!("{e:?}"))?;
                let mut window = on_the_ground(&r, element)?;
                let rest = window.shot(1.0);
                for at in middles(&window) {
                    let cursor = mouse::Cursor::Available(at);
                    let moved = mouse::Event::CursorMoved { position: at };
                    let _ = window.event(Event::Mouse(moved), cursor);
                    let _ = window.frame(Instant::now(), cursor);
                    if window.shot_under(1.0, cursor) != rest {
                        wrong.push(format!("{preset:?} {scheme}: {widget} at {at:?}"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// Under every preset, light and dark, a disabled widget can be told from an
/// enabled one: each is drawn otherwise, the headers of a table without rows
/// and an expander's header too, also where the theme's opacity is 1 and it
/// states no disabled look for the part (material-3, windows-11, the macOS
/// presets). A progress bar without a text is none of them: the themes state
/// no disabled look for its groove and its fill.
#[test]
fn a_disabled_widget_looks_disabled_under_every_preset() -> TestResult {
    let mut cases: Vec<(&str, Make)> = cases()
        .into_iter()
        .filter(|(widget, ..)| !["busy progress bar", "scroll area"].contains(widget))
        .map(|(widget, make, _)| (widget, make))
        .collect();
    cases.extend([
        (
            "headers of a table",
            (|r, on, _| {
                let columns = vec![Column::new(swatch()), Column::new(swatch())];
                Ok(Table::new(r, columns, Vec::new(), None, |_| ())?
                    .enabled(on)
                    .into())
            }) as Make,
        ),
        ("an expander's header", |r, on, _| {
            let arrow = expander_arrow(r, false, false)?;
            let style = crate::styles::expander(r)?;
            Ok(Button::expander_header(r, style, arrow, swatch(), 6.0)?
                .on_press_maybe(on.then_some(()))
                .into())
        }),
    ]);
    let mut wrong = Vec::new();
    for preset in Preset::ALL.iter().copied() {
        for (scheme, ctx) in [
            ("light", ThemeContext::light()),
            ("dark", ThemeContext::dark()),
        ] {
            let r = theme(preset, &ctx);
            for (widget, make) in &cases {
                let (on, off) = (shown(&r, *make, true)?, shown(&r, *make, false)?);
                let other = on.iter().zip(&off).filter(|(a, b)| a != b).count();
                if other < EDGE {
                    wrong.push(format!("{preset:?} {scheme}: {widget}, {other} pixels"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// Under kde-breeze, which states another look for every disabled part, the
/// theme's opacity and those of its widgets are 1, and were they another
/// they would dim nothing.
#[test]
fn a_part_with_a_disabled_look_of_its_own_takes_no_opacity() -> TestResult {
    let mut wrong = Vec::new();
    for (scheme, ctx) in [
        ("light", ThemeContext::light()),
        ("dark", ThemeContext::dark()),
    ] {
        let r = theme(Preset::KdeBreeze, &ctx);
        assert_eq!(r.colors.disabled_opacity, 1.0);
        let mut faint = r.clone();
        faint.colors.disabled_opacity = 0.5;
        for of_its_own in [
            &mut faint.combo_box.disabled_opacity,
            &mut faint.checkbox.disabled_opacity,
            &mut faint.radio.disabled_opacity,
            &mut faint.slider.disabled_opacity,
            &mut faint.segmented_control.disabled_opacity,
            &mut faint.button.disabled_opacity,
            &mut faint.input.disabled_opacity,
            &mut faint.text_area.disabled_opacity,
        ] {
            assert_eq!(*of_its_own, Some(1.0));
            *of_its_own = Some(0.5);
        }
        for (widget, make, _) in cases() {
            let (own, dimmed) = (shown(&r, make, false)?, shown(&faint, make, false)?);
            let mut seen: BTreeMap<(Rgb, Rgb), usize> = BTreeMap::new();
            for (own, dimmed) in own.into_iter().zip(dimmed).filter(|(a, b)| a != b) {
                *seen.entry((own, dimmed)).or_default() += 1;
            }
            if let Some((colors, n)) = seen.iter().max_by_key(|(_, n)| **n) {
                wrong.push(format!("{widget}, {scheme}: {n} pixels {colors:02x?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// Under ios-13, which states colours for disabled parts and an opacity
/// (0.3) for each widget beside them, a part with a colour of its own is
/// drawn in that alone; the placeholder, stated for no state, is at the
/// opacity over the field's own disabled fill.
#[test]
fn a_stated_disabled_colour_is_final_beside_a_stated_opacity() -> TestResult {
    type Stack = fn(&ResolvedTheme) -> Mapped<Vec<Option<iced_core::Color>>>;
    const OFF: WidgetState = WidgetState::DISABLED;
    let field: Stack = |r| Ok(vec![crate::fill_of(&r.combo_box.field(OFF), "field")?]);
    let body: Stack = |r| Ok(vec![crate::fill_of(&r.button.body(OFF), "body")?]);
    let label: Stack = |r| {
        let fill = crate::fill_of(&r.button.body(OFF), "body")?;
        Ok(vec![fill, crate::text_color_of(&r.button.label(OFF))])
    };
    let input: Stack = |r| Ok(vec![crate::fill_of(&r.input.field(OFF), "input")?]);
    let value: Stack = |r| {
        let fill = crate::fill_of(&r.input.field(OFF), "input")?;
        Ok(vec![fill, crate::text_color_of(&r.input.text(OFF))])
    };
    let area: Stack = |r| Ok(vec![crate::fill_of(&r.text_area.field(OFF), "area")?]);
    let area_text: Stack = |r| {
        let fill = crate::fill_of(&r.text_area.field(OFF), "area")?;
        Ok(vec![fill, crate::text_color_of(&r.text_area.text(OFF))])
    };
    let table: [(&str, &str, Stack); 24] = [
        ("push button", "fill", body),
        ("push button", "label", label),
        ("primary button", "fill", body),
        ("primary button", "label", label),
        ("default button", "fill", body),
        ("danger button", "fill", body),
        ("danger button", "label", label),
        ("success button", "fill", body),
        ("warning button", "fill", body),
        ("link button", "label", |r| {
            Ok(vec![crate::text_color_of(&r.link.label(OFF))])
        }),
        ("text field", "field", input),
        ("text field", "text", value),
        ("combo box", "field", input),
        ("combo box", "text and arrow", value),
        ("number field", "field", input),
        ("text area", "field", area),
        ("text area", "text", area_text),
        ("flat button", "label", |r| {
            let flat = native_theme::ButtonQuery::flat().state(OFF);
            Ok(vec![crate::text_color_of(&r.button.label(flat))])
        }),
        ("drop-down", "field", field),
        ("drop-down", "text and arrow", |r| {
            let fill = crate::fill_of(&r.combo_box.field(OFF), "field")?;
            Ok(vec![fill, crate::text_color_of(&r.combo_box.label(OFF))])
        }),
        ("drop-down, nothing chosen", "placeholder", |r| {
            let fill = crate::fill_of(&r.combo_box.field(OFF), "field")?;
            let ink = crate::text_color_of(&r.input.placeholder(OFF));
            Ok(vec![fill, ink.map(|ink| ink.scale_alpha(0.3))])
        }),
        ("slider", "groove", |r| {
            Ok(vec![crate::fill_of(&r.slider.track(OFF), "track")?])
        }),
        ("slider", "filled part", |r| {
            let groove = crate::fill_of(&r.slider.track(OFF), "track")?;
            let fill = crate::fill_of(&r.slider.active_track(OFF), "fill")?;
            Ok(vec![groove, fill])
        }),
        ("slider", "handle", |r| {
            Ok(vec![crate::fill_of(&r.slider.thumb(OFF), "thumb")?])
        }),
    ];
    let mut wrong = Vec::new();
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = theme(Preset::Ios13, &ctx);
        for opacity in [
            r.button.disabled_opacity,
            r.combo_box.disabled_opacity,
            r.slider.disabled_opacity,
            r.input.disabled_opacity,
        ] {
            assert_eq!(opacity, Some(0.3));
        }
        for (widget, name, stack) in &table {
            let (_, make, _) = (cases().into_iter())
                .find(|(of, ..)| of == widget)
                .ok_or("no such widget")?;
            let drawn = shown(&r, make, false)?;
            let ground = drawn.first().ok_or("no pixel")?.map(f32::from);
            let mut want = ground;
            for color in stack(&r).map_err(|e| format!("{e:?}"))? {
                let color = color.ok_or("a part states no colour")?;
                let [red, green, blue, _] = color.into_rgba8();
                want = mixed(want, [red, green, blue], color.a);
            }
            let found = (drawn.iter()).filter(|pixel| near(**pixel, want)).count();
            if near(ground.map(|channel| channel as u8), want) || found < EDGE {
                wrong.push(format!("{widget}, {name}: {found} pixels of {want:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// A disabled control's icon under kde-breeze, in both schemes, by its drawn
/// pixels: the grey of each of its own at half over what lies under it
/// (kde-more.md K224), an icon of one colour the grey of the enabled text's,
/// or of the tool bar's own disabled text's on a tool bar.
#[test]
fn a_disabled_icon_is_its_grey_at_half() -> TestResult {
    type Shown = fn(&ResolvedTheme, Icon) -> Mapped<El<'static>>;
    let cases: [(&str, Shown); 5] = [
        ("push button", |r, icon| {
            Ok(Button::icon_only(r, ButtonKind::Plain, icon)?.into())
        }),
        ("flat button", |r, icon| {
            Ok(Button::icon_only(r, ButtonKind::Flat, icon)?.into())
        }),
        ("tool button", |r, icon| tool(r, false, icon, false)),
        ("list row", |r, icon| {
            let rows = vec![ListRow::new(empty()).icon(icon)];
            Ok(List::new(r, rows, None, |_| ())?.enabled(false).into())
        }),
        ("side bar row", |r, icon| {
            let rows = vec![ListRow::new(empty()), ListRow::new(empty()).icon(icon)];
            Ok(SideBar::new(r, rows, 0, |_| ())?
                .width(120.0)
                .enabled(false)
                .into())
        }),
    ];
    for (scheme, ctx, text, tool_bar) in [
        ("light", ThemeContext::light(), 37, 150),
        ("dark", ThemeContext::dark(), 252, 110),
    ] {
        let r = theme(Preset::KdeBreeze, &ctx);
        for (what, make) in cases {
            let under = shot(&r, make(&r, Icon::in_own_colors(blank()))?)?;
            let one_colour = if what == "tool button" {
                tool_bar
            } else {
                text
            };
            for (kind, icon, grey) in [
                ("one colour", Icon::in_text_color(picture()), one_colour),
                // `qGray(0xd4, 0x22, 0x35)`.
                ("red", Icon::in_own_colors(picture()), 98),
            ] {
                let drawn = shot(&r, make(&r, icon)?)?;
                let pixels: Vec<_> = (drawn.iter().zip(&under)).filter(|(a, b)| a != b).collect();
                assert!(pixels.len() >= 1024, "{what}, {scheme}: {kind}: no icon");
                for (got, under) in pixels {
                    let want = mixed(under.map(f32::from), [grey; 3], 0.5);
                    assert!(
                        near(*got, want),
                        "{what}, {scheme}: {kind}: {got:02x?}, not {want:?}",
                    );
                }
            }
        }
    }
    Ok(())
}
