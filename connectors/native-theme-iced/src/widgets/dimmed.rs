//! Every widget that can be disabled as a whole, drawn enabled and disabled:
//! each visible part is dimmed once, by `colors.disabled_opacity` where the
//! theme states its look at rest for `DISABLED` too, else by the look it
//! states.

use std::collections::BTreeMap;

use iced_core::time::Instant;
use iced_core::{Element, Event, Layout, Length, Point, Size, Theme, mouse, svg};
use iced_widget::text_editor::Content;
use native_theme::{PartStyle, Preset, ResolvedTheme, TextStyle, ThemeContext, WidgetState};

use super::table::table_query;
use super::text_field::tests::{El, Swatch, TestResult, Window};
use super::*;
use crate::Mapped;

const SIZE: Size = Size::new(300.0, 200.0);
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

/// The text, 80 % of a near black, on the window, a field and white.
const INK: Rgb = [0x32, 0x32, 0x37];
const FIELD_INK: Rgb = [0x2e, 0x2e, 0x33];
const WHITE_INK: Rgb = [0x33, 0x33, 0x38];
const ACCENT: Rgb = [0x35, 0x84, 0xe4];
/// The destructive button's letters, and they at 15 % on the window.
const DANGER: Rgb = [0xc3, 0x00, 0x00];
const DANGER_FILL: Rgb = [0xf2, 0xd5, 0xd5];
const SUCCESS: Rgb = [0x2e, 0xc2, 0x7e];
const WARNING: Rgb = [0xe5, 0xa5, 0x0a];
const WHITE: Rgb = [0xff; 3];
const RED: Rgb = [0xd4, 0x22, 0x35];
const FIELD: Rgb = [0xe6, 0xe6, 0xe7];
const LINE: Rgb = [0xdc, 0xdc, 0xdd];
const TAB_LINE: Rgb = [0xdb, 0xdb, 0xdd];
/// A field's placeholder, a selected row on white.
const HINT: Rgb = [0x81, 0x81, 0x85];
const CHOSEN_ROW: Rgb = [0xcc, 0xe0, 0xf8];
const SIDE_BAR: Rgb = [0xeb, 0xeb, 0xed];

/// A part of an enabled widget under adwaita light: its colour, and how the
/// disabled one is drawn.
struct Part {
    name: &'static str,
    /// As drawn, a translucent colour to a step a channel, as it is rounded.
    enabled: Rgb,
    /// The enabled colours of the parts it is faded over, the lowest first,
    /// each faded by itself; none where it is faded as one with what it lies
    /// on.
    over: &'static [Rgb],
    /// What a share of it lies on beside [`Self::over`].
    partly_over: Option<Rgb>,
    /// The opacity stated for `DISABLED`, in place of the theme's.
    opacity: Option<f32>,
    /// The disabled one's colour as drawn, where the theme states one that is
    /// not the enabled one's at an opacity.
    stated: Option<Rgb>,
}

/// What adwaita fades a flat button, an unchecked tool button and a
/// segment's label to (gnome.md 3.23).
const FLAT: f32 = 0.3;

const fn part(name: &'static str, enabled: Rgb) -> Part {
    Part {
        name,
        enabled,
        over: &[],
        partly_over: None,
        opacity: None,
        stated: None,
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

    const fn at(self, opacity: f32) -> Self {
        Self {
            opacity: Some(opacity),
            ..self
        }
    }

    const fn stated(self, disabled: Rgb) -> Self {
        Self {
            stated: Some(disabled),
            ..self
        }
    }

    /// The colours of the disabled part, on `ground`, each part dimmed once
    /// by `dim`: on [`Self::over`] and on [`Self::partly_over`] too.
    fn disabled(&self, ground: Rgb, dim: f32) -> [[f32; 3]; 2] {
        if let Some(stated) = self.stated {
            return [stated.map(f32::from); 2];
        }
        let ground = ground.map(f32::from);
        let under = (self.over.iter()).fold(ground, |under, on| mixed(under, *on, dim));
        let partly = (self.partly_over).map_or(under, |on| mixed(under, on, dim));
        [under, partly].map(|under| mixed(under, self.enabled, self.opacity.unwrap_or(dim)))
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

/// The parts under a view's label by state, the view's own first.
type Under = fn(&ResolvedTheme, WidgetState) -> Vec<PartStyle>;

/// What a view's own part is asked with: `DISABLED` alone.
fn whole(state: WidgetState) -> WidgetState {
    state & WidgetState::DISABLED
}

/// The views with a row, tab, cell or segment to choose: the state each is
/// asked with, its label, the parts under that and the view.
fn views() -> [(&'static str, WidgetState, Label, Under, Chosen); 7] {
    let view = WidgetState::UNFOCUSED_VIEW;
    [
        (
            "list",
            view,
            |r, x| r.list.item_label(x),
            |r, x| {
                let l = &r.list;
                vec![l.container(whole(x)), l.row(x), l.highlight(x)]
            },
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
            |r, x| vec![r.sidebar.container(whole(x)), r.sidebar.item(x)],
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
            |r, x| table_parts(r, x, false),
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
            |r, x| table_parts(r, x, true),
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
            |r, x| {
                let container = |x| r.list.container(table_query(x, false));
                let header = r.list.header(table_query(x, false));
                let opaque = |part: &PartStyle| {
                    crate::fill_of(part, "a part").is_ok_and(|f| f.is_some_and(|f| f.a >= 1.0))
                };
                let (rest, off) = (WidgetState::NONE, WidgetState::DISABLED);
                // A header that hides a container dimmed with it is faded
                // over what lies under both.
                if container(rest) == container(off) && opaque(&container(off)) && opaque(&header) {
                    vec![header]
                } else {
                    vec![container(whole(x)), header]
                }
            },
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
            |r, x| vec![r.tab.bar(whole(x)), r.tab.tab(x)],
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
            |r, x| {
                let s = &r.segmented_control;
                vec![s.track(whole(x)), s.segment(x)]
            },
            |r, on, chosen| {
                let segments = vec![swatch(), swatch()];
                let control = Segmented::new(r, segments, usize::from(chosen), |_| ())?;
                Ok(control.enabled(on).into())
            },
        ),
    ]
}

/// The parts under a table's cell in `state`, in an `alternate` row or not.
fn table_parts(r: &ResolvedTheme, state: WidgetState, alternate: bool) -> Vec<PartStyle> {
    let query = table_query(state, alternate);
    vec![
        r.list.container(table_query(whole(state), false)),
        r.list.row(query),
        r.list.highlight(query),
    ]
}

/// The contrast of `color` on `under`, each channel up to 255.
fn contrast(color: [f32; 3], under: [f32; 3]) -> f32 {
    let [color, under] = [color, under].map(|color| {
        let [r, g, b] = color.map(|channel| channel / 255.0);
        native_theme::Color::rgb(r, g, b)
    });
    color.contrast_ratio(under)
}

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
            for (view, always, label, _, make) in views() {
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
                    [fill, ground].map(|on| contrast(laid(disabled, on), on.map(f32::from)));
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
        kept.iter().all(|preset| matches!(
            preset,
            Preset::MacosMonterey | Preset::MacosTahoe | Preset::MacosGoldenGate
        )),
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

/// `color` at `opacity` over `under`, each channel up to 255.
fn over(under: [f32; 3], color: iced_core::Color, opacity: f32) -> [f32; 3] {
    let [r, g, b] = under;
    let share = color.a * opacity;
    [(r, color.r), (g, color.g), (b, color.b)]
        .map(|(under, on)| under + (on * 255.0 - under) * share)
}

/// `color` at `opacity` over `under`, each channel up to 255.
fn between(under: [f32; 3], color: [f32; 3], opacity: f32) -> [f32; 3] {
    let [r, g, b] = color.map(|channel| channel / 255.0);
    over(under, iced_core::Color::from_rgb(r, g, b), opacity)
}

/// What a disabled label lies on.
struct Ground {
    /// The opaque colour under the topmost part with a fill, as drawn.
    under: [f32; 3],
    /// That part's fill as stated, and as drawn.
    fill: iced_core::Color,
    drawn: [f32; 3],
    /// Whether the fill is opaque, by itself or with the one under it, and
    /// the opacity dims it.
    dimmed: bool,
}

/// The [`Ground`] of the label of a part asked with `state`, `parts` those
/// under it, each dimmed by `opacity` where it looks disabled as it does at
/// rest, the view's own only in a disabled view, `off`; `None` where no part
/// has a fill.
fn ground_of(
    r: &ResolvedTheme,
    parts: Under,
    state: WidgetState,
    opacity: f32,
    off: bool,
) -> Result<Option<Ground>, Box<dyn std::error::Error>> {
    let window = r.colors.window.background.ok_or("no window colour")?;
    let mut under = over([0.0; 3], crate::to_color(window), 1.0);
    let mut found = None;
    let [rest, disabled] = [state, state | WidgetState::DISABLED].map(|state| parts(r, state));
    for (i, (rest, disabled)) in rest.into_iter().zip(disabled).enumerate() {
        let enabled = i == 0 && !off;
        let part = if enabled { &rest } else { &disabled };
        let look = |part| crate::paint::Look::of(part, "a part", None);
        let dims = !enabled && look(&rest)? == look(&disabled)?;
        let Some(fill) = crate::fill_of(part, "a part")?.filter(|fill| fill.a > 0.0) else {
            continue;
        };
        let drawn = over(under, fill, if dims { opacity } else { 1.0 });
        // A translucent fill is faded with the dimmed opaque one under it.
        let below = found.filter(|ground: &Ground| dims && fill.a < 1.0 && ground.dimmed);
        found = Some(match below {
            Some(below) => {
                let [r, g, b] = over(over([0.0; 3], below.fill, 1.0), fill, 1.0).map(|c| c / 255.0);
                Ground {
                    fill: iced_core::Color::from_rgb(r, g, b),
                    drawn,
                    ..below
                }
            }
            None => Ground {
                under,
                fill,
                drawn,
                dimmed: dims && fill.a >= 1.0,
            },
        });
        under = drawn;
    }
    Ok(found)
}

/// How far a drawn channel may lie from the colour a label is stated to be
/// drawn in.
const ONE_STEP: f32 = 1.01;

/// Under every preset whose opacity dims a label and the opaque fill it lies
/// on, the two are faded as one: the label is the enabled one at that
/// opacity over what lies under the filled part, not over the faded fill,
/// which would show through it. So is a tick on its box and a dot on its
/// circle; a label on no fill, on a translucent one or on one that is not
/// dimmed (a disabled row's in an enabled view, on the view's own) is at the
/// opacity over what it lies on.
#[test]
fn a_label_and_the_opaque_fill_under_it_are_dimmed_as_one() -> TestResult {
    type Control = fn(&ResolvedTheme, bool) -> Mapped<El<'static>>;
    fn push(r: &ResolvedTheme, on: bool, kind: ButtonKind, checked: bool) -> Mapped<El<'static>> {
        Ok(Button::new(r, kind, swatch())?
            .checked(checked)
            .on_press_maybe(on.then_some(()))
            .into())
    }
    let buttons: [(&str, Control); 8] = [
        ("push button", |r, on| push(r, on, ButtonKind::Plain, false)),
        ("primary button", |r, on| {
            push(r, on, ButtonKind::Primary, false)
        }),
        ("default button", |r, on| {
            push(r, on, ButtonKind::Default, false)
        }),
        ("destructive button", |r, on| {
            push(r, on, ButtonKind::Danger, false)
        }),
        ("success button", |r, on| {
            push(r, on, ButtonKind::Success, false)
        }),
        ("warning button", |r, on| {
            push(r, on, ButtonKind::Warning, false)
        }),
        ("checked button", |r, on| {
            push(r, on, ButtonKind::Plain, true)
        }),
        ("checked tool button", |r, on| {
            let look =
                Button::new(r, ButtonKind::Toolbar, swatch())?.icon(Icon::in_text_color(blank()));
            Ok(look.checked(true).on_press_maybe(on.then_some(())).into())
        }),
    ];
    let disabled_rows: [(&str, Label, Under, Control); 3] = [
        (
            "list",
            |r, x| r.list.item_label(x),
            |r, x| {
                vec![
                    r.list.container(whole(x)),
                    r.list.row(x),
                    r.list.highlight(x),
                ]
            },
            |r, _| {
                let rows = [true, false].map(|on| ListRow::new(swatch()).enabled(on));
                Ok(List::new(r, rows, Some(0), |_| ())?.into())
            },
        ),
        (
            "side bar",
            |r, x| r.sidebar.item_label(x),
            |r, x| vec![r.sidebar.container(whole(x)), r.sidebar.item(x)],
            |r, _| {
                let rows = [true, false].map(|on| ListRow::new(swatch()).enabled(on));
                Ok(SideBar::new(r, rows, 0, |_| ())?.width(120.0).into())
            },
        ),
        (
            "table's alternate row",
            |r, x| r.list.item_label(table_query(x, true)),
            |r, x| table_parts(r, x, true),
            |r, _| {
                let rows = vec![vec![swatch()], vec![swatch()]];
                let table = Table::new(r, vec![Column::new(swatch())], rows, Some(0), |_| ())?;
                Ok(table.stripes(true).disabled_rows([1]).into())
            },
        ),
    ];
    let marks: [(&str, Control); 2] = [
        ("tick", |r, on| {
            Ok(Checkbox::new(r, swatch(), Checked::On)?
                .on_toggle_maybe(on.then_some(|_| ()))
                .into())
        }),
        ("dot", |r, on| {
            Ok(Radio::new(r, swatch(), true)?
                .on_press_maybe(on.then_some(()))
                .into())
        }),
    ];
    let (none, off) = (WidgetState::NONE, WidgetState::DISABLED);
    let near = |got: Rgb, want: [f32; 3]| {
        (got.iter().zip(want)).all(|(got, want)| (f32::from(*got) - want).abs() <= ONE_STEP)
    };
    let below = |opacity: Option<f32>| opacity.filter(|opacity| *opacity < 1.0);
    let (mut wrong, mut table) = (Vec::new(), Vec::new());
    for preset in Preset::ALL.iter().copied() {
        for (scheme, ctx) in [
            ("light", ThemeContext::light()),
            ("dark", ThemeContext::dark()),
        ] {
            let r = theme(preset, &ctx);
            let mut other = r.clone();
            other.colors.window.background = Some(native_theme::Color::rgb(0.0, 1.0, 0.0));
            let window = r.colors.window.background.ok_or("no window colour")?;
            let window = over([0.0; 3], crate::to_color(window), 1.0);
            let mut compare = |part: &str, label: [f32; 3], fill: [f32; 3], under, opacity| {
                let one = between(under, label, opacity);
                table.push(format!(
                    "{preset:?} {scheme}: {part}: separate {:.2}, as one {:.2}",
                    contrast(between(fill, label, opacity), fill),
                    contrast(one, fill)
                ));
                one
            };
            for (name, make) in buttons {
                let tool = name == "checked tool button";
                let label = |state| {
                    crate::text_color_of(&if tool {
                        r.toolbar.button_label(state)
                    } else {
                        r.button.label(state)
                    })
                };
                let Some(opacity) = below(r.button.disabled_opacity) else {
                    continue;
                };
                if label(off) != label(none) {
                    continue;
                }
                let drawn = |r: &ResolvedTheme, on| {
                    let element = make(r, on).map_err(|e| format!("{e:?}"))?;
                    label_on_its_fill(r, element)
                };
                let (enabled, fill) = drawn(&r, true)?;
                let (disabled, faded) = drawn(&r, false)?;
                let opaque = drawn(&other, true)?.1 == fill;
                let [enabled, fill, faded] = [enabled, fill, faded].map(|c| c.map(f32::from));
                let whole = between(window, fill, opacity);
                let dimmed = opaque && near(faded.map(|c| c as u8), whole);
                let want = if dimmed {
                    compare(name, enabled, faded, window, opacity)
                } else {
                    continue;
                };
                if !near(disabled, want) {
                    wrong.push(format!(
                        "{preset:?} {scheme}: {name}: {disabled:?} on {faded:?}, not {want:?}"
                    ));
                }
            }
            for (view, always, label, parts, make) in views() {
                let segment = view == "segmented control";
                let opacity = if segment {
                    r.segmented_control.disabled_opacity
                } else {
                    Some(r.colors.disabled_opacity)
                };
                let Some(opacity) = below(opacity) else {
                    continue;
                };
                for chosen in [true, false] {
                    let selected = if chosen { WidgetState::SELECTED } else { none };
                    let state = always | selected;
                    let color = |state| crate::text_color_of(&label(&r, state));
                    // A label stated for the disabled view is not dimmed.
                    let rest = if segment { state } else { always };
                    if color(rest | off) != color(rest) {
                        continue;
                    }
                    let Some(ground) = ground_of(&r, parts, state, opacity, true)? else {
                        continue;
                    };
                    let name = format!("{view}, {}", if chosen { "chosen" } else { "unchosen" });
                    let element = make(&r, false, chosen).map_err(|e| format!("{e:?}"))?;
                    let (drawn, fill) = label_on_its_fill(&r, element)?;
                    let ink = color(if segment { state } else { state | off }).ok_or("no label")?;
                    let want = if segment {
                        // The whole control is faded as one, the track too.
                        let element = make(&r, true, chosen).map_err(|e| format!("{e:?}"))?;
                        let (enabled, _) = label_on_its_fill(&r, element)?;
                        let enabled = enabled.map(f32::from);
                        if ground.fill.a >= 1.0 {
                            compare(&name, enabled, fill.map(f32::from), window, opacity)
                        } else {
                            between(window, enabled, opacity)
                        }
                    } else if ground.dimmed {
                        let ink = over(over([0.0; 3], ground.fill, 1.0), ink, 1.0);
                        compare(&name, ink, ground.drawn, ground.under, opacity)
                    } else {
                        over(ground.drawn, ink, opacity)
                    };
                    if !near(drawn, want) {
                        wrong.push(format!(
                            "{preset:?} {scheme}: {name}: {drawn:?} on {fill:?}, not {want:?}"
                        ));
                    }
                }
            }
            for (view, label, parts, make) in disabled_rows {
                let Some(opacity) = below(Some(r.colors.disabled_opacity)) else {
                    continue;
                };
                let state = WidgetState::UNFOCUSED_VIEW;
                let color = |state| crate::text_color_of(&label(&r, state));
                if color(state | off) != color(state) {
                    continue;
                }
                let Some(ground) = ground_of(&r, parts, state, opacity, false)? else {
                    continue;
                };
                let element = make(&r, true).map_err(|e| format!("{e:?}"))?;
                let (drawn, fill) = label_on_its_fill(&r, element)?;
                let ink = color(state | off).ok_or("no label")?;
                let name = format!("{view}, a disabled row of an enabled view");
                let want = if ground.dimmed {
                    let ink = over(over([0.0; 3], ground.fill, 1.0), ink, 1.0);
                    compare(&name, ink, ground.drawn, ground.under, opacity)
                } else {
                    over(ground.drawn, ink, opacity)
                };
                if !near(drawn, want) {
                    wrong.push(format!(
                        "{preset:?} {scheme}: {name}: {drawn:?} on {fill:?}, not {want:?}"
                    ));
                }
            }
            for (name, make) in marks {
                let on = WidgetState::CHECKED;
                let (opacity, boxes, ink) = if name == "tick" {
                    let c = &r.checkbox;
                    let ink =
                        |state| crate::widgets::mark::MarkPaint::of(&c.checkmark(state)).color;
                    let boxes = [on, on | off].map(|state| c.indicator(state));
                    (c.disabled_opacity, boxes, [on, on | off].map(ink))
                } else {
                    let c = &r.radio;
                    let ink = |state| crate::fill_of(&c.dot(state), "a dot").ok().flatten();
                    let boxes = [on, on | off].map(|state| c.indicator(state));
                    (c.disabled_opacity, boxes, [on, on | off].map(ink))
                };
                let Some(opacity) = below(opacity) else {
                    continue;
                };
                let [rest_box, off_box] =
                    boxes.each_ref().map(|part| crate::fill_of(part, "a box"));
                let (rest_box, off_box) = (rest_box?, off_box?);
                let [rest_ink, off_ink] = ink;
                if rest_box != off_box || rest_ink != off_ink {
                    continue;
                }
                let (Some(fill), Some(ink)) = (rest_box, rest_ink) else {
                    return Err(format!("{preset:?} {scheme}: {name}: no colours").into());
                };
                assert!(fill.a >= 1.0 && ink.a >= 1.0, "{preset:?} {scheme}: {name}");
                let shot = |on| {
                    let element = make(&r, on).map_err(|e| format!("{e:?}"))?;
                    shot(&r, element)
                };
                let (enabled, disabled) = (shot(true)?, shot(false)?);
                let [fill, ink] = [fill, ink].map(|color| over([0.0; 3], color, 1.0));
                let wide = (SIZE.width * SCALE) as usize;
                let (mut seen, mut drawn) = (0, BTreeMap::new());
                let faded = between(window, fill, opacity);
                let want = compare(name, ink, faded, window, opacity);
                for (on, off) in enabled.chunks(wide).zip(disabled.chunks(wide)) {
                    // Between two pixels of the box's fill a mark's colour is
                    // the mark's, not the window's beside the box.
                    let is_fill = |pixel: &Rgb| near(*pixel, fill);
                    let (Some(from), Some(to)) =
                        (on.iter().position(is_fill), on.iter().rposition(is_fill))
                    else {
                        continue;
                    };
                    for (on, off) in on.iter().zip(off).take(to).skip(from) {
                        if near(*on, ink) {
                            seen += 1;
                            if !near(*off, want) {
                                *drawn.entry(*off).or_insert(0) += 1;
                            }
                        }
                    }
                }
                if seen == 0 || !drawn.is_empty() {
                    wrong.push(format!(
                        "{preset:?} {scheme}: {name}: {drawn:?} of {seen}, not {want:?}"
                    ));
                }
            }
        }
    }
    println!("{}", table.join("\n"));
    assert!(!table.is_empty());
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// Under every preset a mark of one colour on or beside a disabled label is
/// as disabled as the label is, though the theme state a colour for it: an
/// expander's arrow, a row's icon, a table's sort arrow and a button's icon
/// are in the disabled look the theme states for them, else at the theme's
/// opacity, else, where that dims nothing and the label takes
/// `colors.disabled_text`, in that too.
#[test]
fn a_mark_beside_a_disabled_label_is_disabled_too() -> TestResult {
    use crate::widgets::mark::MarkPaint;
    type Mark = fn(&ResolvedTheme, WidgetState) -> native_theme::IconStyle;
    type Alone = fn(&ResolvedTheme, bool) -> Mapped<El<'static>>;
    let marks: [(&str, Label, Mark, Under, Alone); 4] = [
        (
            "expander's arrow",
            |r, x| r.expander.header_label(x),
            |r, x| r.expander.arrow(x),
            |r, x| vec![r.expander.header(x)],
            |r, on| {
                let arrow = expander_arrow(r, false, false)?;
                let style = crate::styles::expander(r)?;
                Ok(Button::expander_header(r, style, arrow, empty(), 6.0)?
                    .on_press_maybe(on.then_some(()))
                    .into())
            },
        ),
        (
            "list row's icon",
            |r, x| r.list.item_label(x),
            |r, x| r.list.item_icon(x),
            |r, x| {
                vec![
                    r.list.container(whole(x)),
                    r.list.row(x),
                    r.list.highlight(x),
                ]
            },
            |r, on| {
                let row = ListRow::new(empty()).icon(Icon::in_text_color(picture()));
                Ok(List::new(r, [row], None, |_| ())?.enabled(on).into())
            },
        ),
        (
            "side bar row's icon",
            |r, x| r.sidebar.item_label(x),
            |r, x| r.sidebar.item_icon(x),
            |r, x| vec![r.sidebar.container(whole(x)), r.sidebar.item(x)],
            |r, on| {
                let icon = Icon::in_text_color(picture());
                let rows = [ListRow::new(empty()), ListRow::new(empty()).icon(icon)];
                let bar = SideBar::new(r, rows, 0, |_| ())?.width(120.0);
                Ok(bar.enabled(on).into())
            },
        ),
        (
            "table's sort arrow",
            |r, x| r.list.header_label(table_query(x, false)),
            |r, x| r.list.sort_arrow(table_query(x, false)),
            |r, x| {
                let [container, header] = [whole(x), x].map(|x| table_query(x, false));
                vec![r.list.container(container), r.list.header(header)]
            },
            |r, on| {
                let column = Column::new(empty()).width(60.0).sort(Some(Sort::Ascending));
                let table = Table::new(r, vec![column], Vec::new(), None, |_| ())?;
                Ok(table.enabled(on).into())
            },
        ),
    ];
    let (none, off) = (WidgetState::NONE, WidgetState::DISABLED);
    let mut wrong = Vec::new();
    for preset in Preset::ALL.iter().copied() {
        for (scheme, ctx) in [
            ("light", ThemeContext::light()),
            ("dark", ThemeContext::dark()),
        ] {
            let r = theme(preset, &ctx);
            let window = r.colors.window.background.ok_or("no window colour")?;
            let window = over([0.0; 3], crate::to_color(window), 1.0);
            for (name, label, mark, parts, make) in marks {
                let opacity = r.colors.disabled_opacity;
                let ground = ground_of(&r, parts, WidgetState::UNFOCUSED_VIEW, opacity, true)?;
                let [text, disabled_text] =
                    [none, off].map(|state| crate::text_color_of(&label(&r, state)));
                let [rest, stated] = [none, off].map(|state| MarkPaint::of(&mark(&r, state)));
                let color = stated.color.or(disabled_text).ok_or("no label colour")?;
                let own = stated.opacity.map_or(color, |own| color.scale_alpha(own));
                let under = ground.as_ref().map_or(window, |ground| ground.drawn);
                let want = if stated != rest || (rest.color.is_none() && text != disabled_text) {
                    over(under, own, 1.0)
                } else if opacity >= 1.0 {
                    over(under, crate::to_color(r.colors.disabled_text), 1.0)
                } else if let Some(ground) = ground.filter(|ground| ground.dimmed) {
                    over(ground.under, own, opacity)
                } else {
                    over(under, own, opacity)
                };
                let element = make(&r, false).map_err(|e| format!("{e:?}"))?;
                let mut window = on_the_ground(&r, element)?;
                // At a scale that covers whole pixels with the thinnest pen.
                let shot = window.shot(8.0);
                let found = (shot.chunks(4))
                    .filter_map(|pixel| pixel.first_chunk::<3>())
                    .filter(|pixel| near(**pixel, want))
                    .count();
                if found < EDGE || contrast(want, under) < 1.05 {
                    wrong.push(format!(
                        "{preset:?} {scheme}: {name}: {found} pixels of {want:?} on {under:?}"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// Every widget with a switch that disables all of it, and its parts under
/// adwaita light.
fn cases() -> Vec<(&'static str, Make, Vec<Part>)> {
    #[cfg_attr(not(feature = "iced_aw"), allow(unused_mut))]
    let mut cases: Vec<(&'static str, Make, Vec<Part>)> = vec![
        (
            "push button",
            |r, on, _| labelled(r, on, ButtonKind::Plain),
            vec![part("fill", FIELD), part("label", FIELD_INK).over(&[FIELD])],
        ),
        (
            "primary button",
            |r, on, _| labelled(r, on, ButtonKind::Primary),
            vec![part("fill", ACCENT), part("label", WHITE)],
        ),
        (
            "default button",
            |r, on, _| labelled(r, on, ButtonKind::Default),
            vec![part("fill", ACCENT), part("label", WHITE)],
        ),
        (
            "danger button",
            |r, on, _| labelled(r, on, ButtonKind::Danger),
            vec![
                part("fill", DANGER_FILL),
                part("label", DANGER).over(&[DANGER_FILL]),
            ],
        ),
        (
            "success button",
            |r, on, _| labelled(r, on, ButtonKind::Success),
            vec![part("fill", SUCCESS), part("label", WHITE)],
        ),
        (
            "warning button",
            |r, on, _| labelled(r, on, ButtonKind::Warning),
            vec![part("fill", WARNING), part("label", [0x2e, 0x21, 0x02])],
        ),
        (
            "link button",
            |r, on, _| labelled(r, on, ButtonKind::Link),
            // The window's text at 0.3 of the opacity (gnome.md 3.23).
            vec![part("label", [0x04, 0x61, 0xbe]).stated([0xdc, 0xdc, 0xdd])],
        ),
        (
            "flat button",
            |r, on, _| labelled(r, on, ButtonKind::Flat),
            vec![part("label", INK).at(FLAT)],
        ),
        (
            "tool button, checked",
            |r, on, _| tool(r, on, Icon::in_own_colors(picture()), true),
            vec![part("fill", FIELD), part("own icon", RED).over(&[FIELD])],
        ),
        (
            "tool button",
            |r, on, _| tool(r, on, Icon::in_text_color(picture()), false),
            vec![part("text icon", INK).at(FLAT)],
        ),
        (
            "check box, off",
            |r, on, _| {
                Ok(Checkbox::new(r, swatch(), Checked::Off)?
                    .on_toggle_maybe(on.then_some(|_| ()))
                    .into())
            },
            vec![part("frame", LINE), part("label", INK)],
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
                part("text and arrow", FIELD_INK).over(&[FIELD]),
            ],
        ),
        (
            "drop-down",
            |r, on, _| {
                Ok(DropDown::new(r, OPTIONS, Some(&"Alpha"), |_| ())?
                    .enabled(on)
                    .into())
            },
            vec![part("field", FIELD), part("text and arrow", FIELD_INK)],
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
                part("placeholder", HINT),
                part("arrow", FIELD_INK),
            ],
        ),
        (
            "list",
            |r, on, _| Ok(List::new(r, rows(), Some(2), |_| ())?.enabled(on).into()),
            vec![
                part("fill", WHITE),
                part("selection", CHOSEN_ROW),
                part("label and text icon", WHITE_INK),
                part("own icon", RED),
                part("selected label", [0x29, 0x2d, 0x36]),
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
                part("line", [0xda, 0xda, 0xdd]),
                part("selection", [0xd9, 0xd9, 0xdb]),
                part("header, label and text icon", [0x2f, 0x2f, 0x34]),
                part("own icon", RED).over(&[SIDE_BAR]),
                part("selected label", [0x2b, 0x2b, 0x31]),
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
                part("grid", LINE),
                part("selection", CHOSEN_ROW),
                part("titles", [0xad, 0xad, 0xaf]),
                part("labels", WHITE_INK),
                part("scroll handle", [0xd6, 0xd6, 0xd7]),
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
                part("text", FIELD_INK).over(&[FIELD]),
                part("signs", RED).over(&[FIELD]).at(FLAT * 0.5),
                // Its own 0.3 of the opacity: 1.2 % on the faded field.
                part("step line", [0xd4, 0xd4, 0xd5]).stated([0xed, 0xed, 0xee]),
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
                part("groove", LINE),
                part("fill", ACCENT),
                part("label", [0x8c, 0x8c, 0x8f]),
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
                part("label", FIELD_INK).over(&[FIELD]).at(FLAT),
                part("chosen label", WHITE_INK).over(&[WHITE]).at(FLAT),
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
                part("groove", LINE),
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
                            Some(Icon::in_own_colors(picture())),
                            Some(Icon::in_own_colors(picture())),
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
                part("scroll arrow", RED).at(FLAT),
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
            vec![part("field", FIELD), part("text", FIELD_INK).over(&[FIELD])],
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
                // 44 % of a near black, at half on the faded field.
                part("placeholder", HINT).stated([0xbc, 0xbc, 0xbe]),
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
            vec![part("field", WHITE), part("text", WHITE_INK).over(&[WHITE])],
        ),
        (
            "scroll area",
            |r, on, _| {
                let tall = iced_widget::space().width(60.0).height(400.0);
                Ok(scroll(r, state_of_view(on), Scroll::Vertical, tall)?
                    .height(80.0)
                    .into())
            },
            vec![part("handle", [0xd2, 0xd2, 0xd4])],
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
            vec![part("frame", LINE), part("title", INK)],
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
/// or all of it as one; a part that states a disabled look of its own, a tab
/// bar's scroll arrow, a flat button, is in that alone. No part is left out
/// of the table, and nothing shows in the disabled widget alone; the shadows,
/// of which adwaita states none or fewer for a disabled part, are none here.
#[test]
fn each_part_of_a_disabled_widget_is_dimmed_once() -> TestResult {
    use native_theme::{
        IconPatch, InputRule, PartPatch, ScrollbarRule, SegmentedControlRule, SliderRule,
        ThemePatch,
    };
    let mut r = theme(Preset::Adwaita, &ThemeContext::light());
    let bare = || PartPatch::new().shadows(None);
    // The steps' signs in a colour of their own, told from the text.
    let signs = IconPatch::new().color(native_theme::Color::rgb(
        f32::from(RED[0]) / 255.0,
        f32::from(RED[1]) / 255.0,
        f32::from(RED[2]) / 255.0,
    ));
    r.apply_patch(
        &ThemePatch::new()
            .input(InputRule::new().step_arrow(signs))
            .segmented_control(SegmentedControlRule::new().segment(bare()))
            .slider(SliderRule::new().thumb(bare()))
            .scrollbar(ScrollbarRule::new().thumb(bare())),
    );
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
            let step = |color: &Rgb| {
                (color.iter().zip(part.enabled))
                    .map(|(drawn, stated)| drawn.abs_diff(stated))
                    .max()
            };
            let enabled = (seen.iter())
                .filter(|(color, _)| step(color) <= Some(1))
                .max_by_key(|(color, off)| (step(color) == Some(0), off.values().sum::<usize>()))
                .map_or(part.enabled, |(color, _)| *color);
            let drawn = seen.remove(&enabled).unwrap_or_default();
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
            let mut r = theme(preset, &ctx);
            if r.list.interaction == Some(native_theme::ListInteraction::QtItemView) {
                continue;
            }
            // A busy bar moves by itself.
            r.progress_bar.indeterminate_motion = None;
            for (widget, make) in &cases {
                let content = Text::with_text("Value");
                let element = make(&r, false, &content).map_err(|e| format!("{e:?}"))?;
                let mut window = on_the_ground(&r, element)?;
                let rest = window.shot(1.0);
                // The header of an enabled table is none of its rows.
                let header = (Layout::new(&window.node).children().next())
                    .and_then(|table| Some(table.children().next()?.bounds()))
                    .filter(|_| *widget == "rows of a table");
                let rows = |at: &Point| {
                    header
                        .is_none_or(|header| !(header.y..header.y + header.height).contains(&at.y))
                };
                for at in middles(&window).into_iter().filter(rows) {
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
/// they would dim nothing. A disabled side bar's heading, which was not read
/// (kde-more.md K1298), is given one here.
#[test]
fn a_part_with_a_disabled_look_of_its_own_takes_no_opacity() -> TestResult {
    let mut wrong = Vec::new();
    for (scheme, ctx) in [
        ("light", ThemeContext::light()),
        ("dark", ThemeContext::dark()),
    ] {
        let mut r = theme(Preset::KdeBreeze, &ctx);
        let heading = native_theme::SidebarRule::new()
            .states(WidgetState::DISABLED)
            .section_header(native_theme::TextPatch::new().color(r.colors.disabled_text));
        r.sidebar = native_theme::Theme::preset(Preset::KdeBreeze)
            .with_patch(native_theme::ThemePatch::new().sidebar(heading))
            .resolve(&ctx)
            .sidebar;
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

/// Under a disabled opacity of 0.5 the label a theme states for the disabled
/// segmented control is drawn exactly so, selected and not, whether its
/// segments draw boxes of their own (kde-breeze) or not.
#[test]
fn a_stated_disabled_segments_label_is_drawn_as_stated() -> TestResult {
    let rule = native_theme::SegmentedControlRule::new()
        .states(WidgetState::DISABLED)
        .label(
            native_theme::TextPatch::new()
                .color(native_theme::Color::from_srgb8(0xd4, 0x22, 0x35, 0xff)),
        );
    let patch = native_theme::ThemePatch::new().segmented_control(rule);
    let mut own = Vec::new();
    for preset in Preset::ALL {
        let mut r = native_theme::Theme::preset(*preset)
            .with_patch(patch.clone())
            .resolve(&ThemeContext::light());
        r.segmented_control.disabled_opacity = Some(0.5);
        own.push(r.segmented_control.segment_gap.is_some());
        for chosen in [0, 1] {
            let segments = vec![swatch(), swatch()];
            let control = Segmented::new(&r, segments, chosen, |_| ())?.enabled(false);
            let (label, _) = label_on_its_fill(&r, control.into())?;
            assert!(
                near(label, RED.map(f32::from)),
                "{preset:?}, {chosen} chosen: {label:?}"
            );
        }
    }
    assert!(
        own.contains(&true) && own.contains(&false),
        "one form alone"
    );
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
