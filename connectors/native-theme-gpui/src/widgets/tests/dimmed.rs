//! Every widget that can be disabled as a whole, drawn enabled and disabled:
//! each visible part is dimmed once (platform-facts.md §2.1). Where the
//! theme states another look for `DISABLED` than at rest, that is the part's
//! final one; else the resting look is dimmed by the widget's
//! `disabled_opacity`, or by `colors.disabled_opacity` where it has none of
//! its own. Fills and lines are read on both cores, letters and marks in the
//! GPUI Fast form alone ([`scene_read::scene_glyphs`]).

use gpui::{App, Hsla, ScrollHandle, SharedString};
use gpui_component::IndexPath;
use gpui_component::Selectable as _;
use gpui_component::input::{Input, InputState, Textarea, TextareaState};
use gpui_component::searchable_list::SearchableVec;
use native_theme::{
    ButtonQuery, ButtonVariant, IconStated, IconStyle, ListKind, ListQuery, ListVariant,
    Orientation, PartStyle, ResolvedTheme, StyleQuery, TextStyle,
};

use super::*;
use crate::widgets::{
    Breadcrumb, BreadcrumbItem, Button, ColorChoice, ColorField, ColorFieldState, DateField,
    DateFieldState, DropDown, DropDownState, EditableDropDown, Expander, ExpanderItem, Link,
    ListRow, MenuBar, MenuItem, NumberFieldState, Pagination, Segment, SegmentedControl, Sidebar,
    SidebarItem, Tab, TabBar, TableParts, TextField, ViewFrame, scroll_area,
};

const NONE: WidgetState = WidgetState::NONE;
const OFF: WidgetState = WidgetState::DISABLED;
const CHECKED: WidgetState = WidgetState::CHECKED;
const SELECTED: WidgetState = WidgetState::SELECTED;

/// The colour a theme states for a part at a state, `None` where it states
/// none or no colour that is seen.
type Look = fn(&ResolvedTheme, WidgetState) -> Option<Hsla>;

/// What dims a part whose `DISABLED` look is the resting one.
type Dim = fn(&ResolvedTheme) -> Option<f32>;

/// The opaque colour that lies under a part.
type Ground = fn(&ResolvedTheme) -> Option<Hsla>;

type Draw = fn(bool, &mut Window, &mut App) -> AnyElement;

/// How a part is painted, and so where its colour is read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Kind {
    /// A quad's fill or line.
    Quad,
    /// A glyph, a mark or an icon.
    Ink,
}

struct Part {
    name: &'static str,
    kind: Kind,
    look: Look,
    /// The states the part is drawn at, enabled or not.
    held: WidgetState,
    /// The part's look in the plain widget at rest, which stated again for
    /// `DISABLED` is no disabled look.
    plain: Look,
    dim: Dim,
    /// What lies under a part that covers another of its place, so that a
    /// dimmed one is opaque, as it shows over that: the view's dimmed ground
    /// for one over gpui-component's own ([`dimmed_ground`]), the window for
    /// one over the widget's.
    covers: Option<Ground>,
    /// The part a label or a mark stands on.
    on: Option<Body>,
    /// Whether an opacity stated for `DISABLED` is the part's own fade, which
    /// the widget's lies over (gnome-rows.md GN-89.31).
    fades: bool,
}

/// The part a label stands on: its fill, and the fills of the widget's own
/// that lie under that over the window's background.
#[derive(Clone, Copy)]
struct Body {
    fill: Look,
    under: &'static [Look],
}

const fn part(name: &'static str, kind: Kind, look: Look) -> Part {
    Part {
        name,
        kind,
        look,
        held: NONE,
        plain: look,
        dim: |r| Some(r.colors.disabled_opacity),
        covers: None,
        on: None,
        fades: false,
    }
}

impl Part {
    const fn held(self, held: WidgetState) -> Self {
        Self { held, ..self }
    }

    const fn plain(self, plain: Look) -> Self {
        Self { plain, ..self }
    }

    const fn dim(self, dim: Dim) -> Self {
        Self { dim, ..self }
    }

    const fn covers(self, ground: Ground) -> Self {
        Self {
            covers: Some(ground),
            ..self
        }
    }

    const fn on(self, fill: Look, under: &'static [Look]) -> Self {
        Self {
            on: Some(Body { fill, under }),
            ..self
        }
    }

    const fn fades(self) -> Self {
        Self {
            fades: true,
            ..self
        }
    }

    /// The fill the part stands on and the opaque colour under that as it is
    /// drawn, where the opacity dims that fill, an opaque one: the two fade
    /// as one (`colours`).
    fn faded_on(&self, r: &ResolvedTheme) -> Option<[Hsla; 2]> {
        let Body { fill, under } = self.on?;
        let dim = (self.dim)(r).filter(|dim| *dim < 1.0)?;
        let off = fill(r, self.held | OFF)?;
        let resting = [self.held, NONE].map(|s| fill(r, s));
        if off.a < 1.0 || !resting.contains(&Some(off)) {
            return None;
        }
        let window = window_ground(r)?;
        let ground = under.iter().fold(window, |ground, layer| {
            disabled_over(r, ground, *layer, dim)
        });
        Some([off, ground])
    }

    /// The part's colour enabled, disabled, and what it must not be drawn
    /// in disabled: undimmed, or dimmed twice. `None` where the theme states
    /// no colour of it that is seen.
    fn colours(&self, r: &ResolvedTheme) -> Option<Colours> {
        let on = (self.look)(r, self.held)?;
        let dim = (self.dim)(r).unwrap_or(1.0);
        let off = (self.look)(r, self.held | OFF);
        let resting = [Some(on), (self.plain)(r, NONE)];
        // The part's own fade: its colour at rest, at another alpha.
        let faded = |own: &Hsla| self.fades && Hsla { a: on.a, ..*own } == on;
        let mut colours = match off.filter(|off| !resting.contains(&Some(*off))) {
            Some(own) if faded(&own) => {
                let share = own.a / on.a;
                let dimmed = match self.faded_on(r) {
                    Some([_, ground]) => laid_over(ground, on.opacity(dim)),
                    None => on.opacity(dim),
                };
                Colours {
                    on,
                    off: dimmed.opacity(share),
                    wrong: vec![on, own, own.opacity(dim * dim)],
                }
            }
            Some(own) => Colours {
                on,
                off: own,
                wrong: vec![on, own.opacity(dim)],
            },
            None => {
                let shown = off.unwrap_or(on);
                match self.faded_on(r) {
                    Some([_, ground]) => Colours {
                        on,
                        off: laid_over(ground, shown.opacity(dim)),
                        wrong: vec![
                            shown,
                            shown.opacity(dim),
                            laid_over(ground, shown.opacity(dim * dim)),
                        ],
                    },
                    None => Colours {
                        on,
                        off: shown.opacity(dim),
                        wrong: vec![shown, shown.opacity(dim * dim)],
                    },
                }
            }
        };
        if let Some(ground) = self.covers.filter(|_| dim < 1.0) {
            let ground = ground(r)?;
            let Colours { off, wrong, .. } = &mut colours;
            for colour in std::iter::once(off).chain(wrong) {
                *colour = laid_over(ground, *colour);
            }
        }
        Some(colours)
    }
}

/// `colour` over the opaque `ground`.
pub(super) fn laid_over(ground: Hsla, colour: Hsla) -> Hsla {
    let (under, c) = (ground.to_rgb(), colour.to_rgb());
    let mixed = |under: f32, over: f32| under + (over - under) * c.a;
    gpui::Rgba {
        r: mixed(under.r, c.r),
        g: mixed(under.g, c.g),
        b: mixed(under.b, c.b),
        a: 1.0,
    }
    .into()
}

/// The fill `layer` of a disabled widget over the opaque `ground`: the look
/// the theme states for it, or the resting one at `dim`.
fn disabled_over(r: &ResolvedTheme, ground: Hsla, layer: Look, dim: f32) -> Hsla {
    match layer(r, OFF) {
        Some(own) if layer(r, NONE) == Some(own) => laid_over(ground, own.opacity(dim)),
        Some(own) => laid_over(ground, own),
        None => ground,
    }
}

/// What lies under the selection of a disabled field, whose fill is `field`.
fn field_ground(r: &ResolvedTheme, field: Look, dim: f32) -> Hsla {
    let window = window_ground(r).expect("the window's ground is stated");
    disabled_over(r, window, field, dim)
}

/// A disabled view's ground as it shows over the window's background, where
/// the theme states it no disabled look.
fn dimmed_ground(r: &ResolvedTheme) -> Option<Hsla> {
    let window = window_ground(r)?;
    let ground = fill_at(r.list.container(NONE))?;
    assert_eq!(
        fill_at(r.list.container(OFF)),
        Some(ground),
        "precondition: no disabled ground is stated"
    );
    Some(laid_over(window, ground.opacity(r.colors.disabled_opacity)))
}

fn window_ground(r: &ResolvedTheme) -> Option<Hsla> {
    r.colors.window.background.map(crate::hsla)
}

struct Colours {
    on: Hsla,
    off: Hsla,
    wrong: Vec<Hsla>,
}

struct Case {
    widget: &'static str,
    draw: Draw,
    parts: &'static [Part],
}

fn seen(colour: Option<Hsla>) -> Option<Hsla> {
    colour.filter(|c| c.a > 0.0)
}

fn fill_at(part: PartStyle) -> Option<Hsla> {
    seen(crate::fill_color(&part))
}

fn line_at(part: PartStyle) -> Option<Hsla> {
    let (colour, widths) = crate::control_line(&part, "the line").ok()?;
    seen(widths.iter().any(|w| *w > 0.0).then_some(colour))
}

fn text_at(text: TextStyle) -> Option<Hsla> {
    seen(crate::text_color_of(&text))
}

/// A side bar section's heading at `state`: a disabled one, which no source
/// tells (kde-more.md K1298), in `colors.disabled_text` where the theme dims
/// by its colours alone.
fn side_heading(r: &ResolvedTheme, state: WidgetState) -> Option<Hsla> {
    let own = text_at(r.sidebar.section_header(state))?;
    if state.contains(OFF) && r.colors.disabled_opacity >= 1.0 {
        return Some(crate::hsla(r.colors.disabled_text));
    }
    Some(own)
}

fn icon_at(icon: IconStyle) -> Option<Hsla> {
    let stated = icon.stated.contains(IconStated::COLOR);
    seen(stated.then(|| crate::icon_color(&icon)))
}

fn table(state: WidgetState) -> ListQuery {
    ListQuery::new(state).variant(ListKind {
        variant: ListVariant::Table,
        alternate: false,
    })
}

fn upright(state: WidgetState) -> StyleQuery {
    StyleQuery::new(state).orientation(Orientation::Vertical)
}

/// A button's colour at `state` of a variant no theme states a rule for:
/// `own`, gpui-component's, but where `stated` has a disabled one.
fn unruled(
    state: WidgetState,
    stated: impl Fn(WidgetState) -> Option<Hsla>,
    own: native_theme::Color,
) -> Option<Hsla> {
    let off = stated(state).filter(|_| state.contains(OFF));
    match off.filter(|off| stated(NONE) != Some(*off)) {
        Some(off) => Some(off),
        None => Some(crate::hsla(own)),
    }
}

/// Whether the theme states a destructive button another look than the
/// standard one's (adwaita, GN-38).
fn destructive_ruled(r: &ResolvedTheme) -> bool {
    let (own, standard) = (ButtonQuery::destructive(), ButtonQuery::default());
    r.button.body(own) != r.button.body(standard) || r.button.label(own) != r.button.label(standard)
}

/// A square of a colour of its own, no theme's.
fn picture() -> AnyElement {
    div()
        .size(px(10.))
        .flex_none()
        .bg(gpui::rgb(PICTURE))
        .into_any_element()
}

const PICTURE: u32 = 0x12ab34;

/// Another colour of no theme's.
const MARKED: u32 = 0xab1234;

/// The picture beside a link's text: the caller's own, which the link dims
/// with its label, not where the label's stated colour alone is dimmed.
fn linked_picture(r: &ResolvedTheme, _: WidgetState) -> Option<Hsla> {
    (r.link.label(OFF).color == r.link.label(NONE).color).then(|| gpui::rgb(PICTURE).into())
}

/// `r` with a side bar's panel in a form gpui cannot draw (a line of a
/// gradient of no stops), so that the side bar is gpui-component's, which
/// letters its disabled rows in `muted_foreground`.
pub(super) fn with_a_stock_side_bar(mut r: ResolvedTheme) -> ResolvedTheme {
    use native_theme::{
        BlendMode, Paint, PaintLayer, PartPatch, SidebarRule, Stroke, StrokeAlign, StrokeSide,
        ThemePatch,
    };
    let side = || StrokeSide {
        width: 1.0,
        paint: Paint::layers(vec![PaintLayer::LinearGradient {
            angle_deg: 90.0,
            stops: Vec::new().into(),
            blend: BlendMode::Normal,
        }]),
    };
    let line = Stroke::sides(side(), side(), side(), side(), StrokeAlign::default());
    let panel = PartPatch::new().stroke(line);
    r.apply_patch(&ThemePatch::new().sidebar(SidebarRule::new().container(panel)));
    r
}

const BUTTON: Dim = |r| r.button.disabled_opacity;
const INPUT: Dim = |r| r.input.disabled_opacity;
const AREA: Dim = |r| r.text_area.disabled_opacity;
const COMBO: Dim = |r| r.combo_box.disabled_opacity;
const SEGMENTS: Dim = |r| r.segmented_control.disabled_opacity;
const CHECKBOX: Dim = |r| r.checkbox.disabled_opacity;

const PLAIN_BODY: Look = |r, s| fill_at(r.button.body(s));
const PRIMARY_BODY: Look = |r, s| fill_at(r.button.body(ButtonQuery::primary().state(s)));
const DESTRUCTIVE_BODY: Look = |r, s| {
    let body = |s| fill_at(r.button.body(ButtonQuery::destructive().state(s)));
    match destructive_ruled(r) {
        true => body(s),
        false => unruled(s, body, r.colors.error.fill),
    }
};
const DESTRUCTIVE_LABEL: Look = |r, s| {
    let label = |s| text_at(r.button.label(ButtonQuery::destructive().state(s)));
    match destructive_ruled(r) {
        true => label(s),
        false => unruled(s, label, r.colors.error.foreground),
    }
};
const FLAT_BODY: Look = |r, s| fill_at(r.button.body(ButtonQuery::flat().state(s)));
const FIELD: Look = |r, s| fill_at(r.input.field(s));
const AREA_FIELD: Look = |r, s| fill_at(r.text_area.field(s));
const COMBO_FIELD: Look = |r, s| fill_at(r.combo_box.field(s));
const TRACK: Look = |r, s| fill_at(r.segmented_control.track(s));
const SEGMENT: Look = |r, s| fill_at(r.segmented_control.segment(s));
const TABS: Look = |r, s| fill_at(r.tab.bar(s));
const TAB: Look = |r, s| fill_at(r.tab.tab(s));
const SIDE_PANEL: Look = |r, s| fill_at(r.sidebar.container(s));
const SIDE_ITEM: Look = |r, s| fill_at(r.sidebar.item(s));
const VIEW: Look = |r, s| fill_at(r.list.container(s));
const LIST_ROW: Look = |r, s| fill_at(r.list.row(ListQuery::new(s)));
const LIST_SELECTION: Look = |r, s| fill_at(r.list.highlight(ListQuery::new(s)));
const TABLE_ROW: Look = |r, s| fill_at(r.list.row(table(s)));
const TABLE_SELECTION: Look = |r, s| fill_at(r.list.highlight(table(s)));
const TABLE_HEADER: Look = |r, s| fill_at(r.list.header(table(s)));

const PLAIN_LABEL: Look = |r, s| text_at(r.button.label(s));
const FIELD_PLACEHOLDER: Look = |r, s| text_at(r.input.placeholder(s));

fn button(off: bool, variant: ButtonVariant) -> Button {
    Button::new("b")
        .variant(variant)
        .label("Save")
        .disabled(off)
}

fn text_input(off: bool, text: &'static str, window: &mut Window, cx: &mut App) -> AnyElement {
    let state = window.use_keyed_state("input", cx, |window, cx| {
        InputState::new(window, cx)
            .placeholder("Name")
            .default_value(text)
    });
    TextField::input(&state, Input::new(&state))
        .disabled(off)
        .into_any_element()
}

fn text_area(off: bool, text: &'static str, window: &mut Window, cx: &mut App) -> AnyElement {
    let state = window.use_keyed_state("area", cx, |window, cx| {
        TextareaState::new(window, cx)
            .placeholder("Notes")
            .default_value(text)
    });
    TextField::area(&state, Textarea::new(&state))
        .disabled(off)
        .into_any_element()
}

fn drop_down(off: bool, chosen: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let state = window.use_keyed_state("choices", cx, |window, cx| {
        let items = ["One", "Two"].map(SharedString::from).to_vec();
        let chosen = chosen.then(IndexPath::default).into_iter().collect();
        DropDownState::new(SearchableVec::new(items), chosen, window, cx)
    });
    DropDown::new(&state)
        .id("dd")
        .placeholder("Choose")
        .disabled(off)
        .into_any_element()
}

/// The line between the two that are not chosen is the one seen: adwaita
/// states none beside the chosen one.
fn segments(off: bool, _: &mut Window, _: &mut App) -> AnyElement {
    SegmentedControl::new("s")
        .segments(["One", "Two", "Six"])
        .selected(0)
        .disabled(off)
        .into_any_element()
}

fn sidebar(off: bool, _: &mut Window, _: &mut App) -> AnyElement {
    let side = Sidebar::new("side")
        .disabled(off)
        .section("Places")
        .item(SidebarItem::new("One").selected(true).icon(picture()))
        .item(SidebarItem::new("Two"));
    div().h(px(200.)).child(side).into_any_element()
}

fn table_view(off: bool, _: &mut Window, cx: &mut App) -> AnyElement {
    let parts = TableParts::of(cx, gpui_component::Size::Medium).disabled(off);
    let head = parts.header(div().id("head").flex().h(px(30.)));
    let head = head
        .child(div().w(px(90.)).child(parts.head_cell(0, "Name")))
        .child(div().w(px(90.)).child(parts.head_cell(1, "Size")));
    let row = |ix: usize, selected: bool| {
        let row = div().id(("row", ix)).flex().h(px(30.));
        parts
            .row(ix, row, selected)
            .child(parts.cell(picture(), selected))
            .child(parts.cell("Text", selected))
    };
    div()
        .w(px(200.))
        .child(head)
        .child(row(0, false))
        .child(row(1, true))
        .into_any_element()
}

fn tabs(off: bool, many: usize, width: f32) -> AnyElement {
    let tabs = (0..many).map(|ix| Tab::new(format!("Tab {ix}")));
    div()
        .w(px(width))
        .child(TabBar::new("t").w_full().children(tabs).disabled(off))
        .into_any_element()
}

fn menu_bar(off: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let bar = window.use_keyed_state("menu-bar", cx, |_, cx| {
        MenuBar::of(Vec::new(), cx)
            .menu("File", |b| b.item(MenuItem::new("Quit")))
            .disabled(off)
    });
    div().w(px(200.)).child(bar).into_any_element()
}

/// The widgets new since 0.8.2, and the switches new on older ones.
const CASES: &[Case] = &[
    Case {
        widget: "button",
        draw: |off, _, _| {
            button(off, ButtonVariant::Standard)
                .icon(picture())
                .into_any_element()
        },
        parts: &[
            part("body", Kind::Quad, |r, s| fill_at(r.button.body(s))).dim(BUTTON),
            part("line", Kind::Quad, |r, s| line_at(r.button.body(s))).dim(BUTTON),
            part("label", Kind::Ink, PLAIN_LABEL)
                .on(PLAIN_BODY, &[])
                .dim(BUTTON),
        ],
    },
    Case {
        widget: "checked button",
        draw: |off, _, _| {
            button(off, ButtonVariant::Standard)
                .toggled(true)
                .into_any_element()
        },
        parts: &[part("label", Kind::Ink, PLAIN_LABEL)
            .held(CHECKED)
            .on(PLAIN_BODY, &[])
            .dim(BUTTON)],
    },
    Case {
        widget: "destructive button",
        draw: |off, _, _| button(off, ButtonVariant::Destructive).into_any_element(),
        parts: &[
            part("body", Kind::Quad, DESTRUCTIVE_BODY)
                .plain(PLAIN_BODY)
                .dim(BUTTON),
            part("label", Kind::Ink, DESTRUCTIVE_LABEL)
                .plain(PLAIN_LABEL)
                .on(DESTRUCTIVE_BODY, &[])
                .dim(BUTTON),
        ],
    },
    Case {
        widget: "primary button",
        draw: |off, _, _| button(off, ButtonVariant::Primary).into_any_element(),
        parts: &[
            part("body", Kind::Quad, PRIMARY_BODY)
                .plain(PLAIN_BODY)
                .dim(BUTTON),
            part("label", Kind::Ink, |r, s| {
                text_at(r.button.label(ButtonQuery::primary().state(s)))
            })
            .plain(PLAIN_LABEL)
            .on(PRIMARY_BODY, &[])
            .dim(BUTTON),
        ],
    },
    Case {
        widget: "flat button",
        draw: |off, _, _| button(off, ButtonVariant::Flat).into_any_element(),
        parts: &[part("label", Kind::Ink, |r, s| {
            text_at(r.button.label(ButtonQuery::flat().state(s)))
        })
        .plain(PLAIN_LABEL)
        .dim(BUTTON)],
    },
    Case {
        widget: "checked flat button",
        draw: |off, _, _| {
            button(off, ButtonVariant::Flat)
                .toggled(true)
                .into_any_element()
        },
        parts: &[
            part("body", Kind::Quad, FLAT_BODY)
                .held(CHECKED)
                .dim(BUTTON),
            part("label", Kind::Ink, |r, s| {
                text_at(r.button.label(ButtonQuery::flat().state(s)))
            })
            .held(CHECKED)
            .plain(PLAIN_LABEL)
            .on(FLAT_BODY, &[])
            .dim(BUTTON),
        ],
    },
    Case {
        widget: "checked tool button",
        draw: |off, _, _| {
            Button::new("b")
                .toolbar()
                .icon(picture())
                .toggled(true)
                .disabled(off)
                .into_any_element()
        },
        parts: &[
            part("body", Kind::Quad, |r, s| fill_at(r.toolbar.button(s)))
                .held(CHECKED)
                .dim(BUTTON),
        ],
    },
    Case {
        widget: "pagination",
        draw: |off, _, _| {
            Pagination::new("p")
                .total_pages(3)
                .disabled(off)
                .into_any_element()
        },
        parts: &[part("page", Kind::Ink, |r, s| {
            text_at(r.button.label(ButtonQuery::flat().state(s)))
        })
        .plain(PLAIN_LABEL)
        .dim(BUTTON)],
    },
    Case {
        widget: "link",
        draw: |off, _, _| {
            Link::new("l")
                .href("about:blank")
                .disabled(off)
                .child("Read")
                .child(picture())
                .into_any_element()
        },
        parts: &[
            part("label", Kind::Ink, |r, s| text_at(r.link.label(s))),
            part("picture", Kind::Quad, linked_picture),
        ],
    },
    Case {
        widget: "text field",
        draw: |off, window, cx| text_input(off, "Text", window, cx),
        parts: &[
            part("fill", Kind::Quad, |r, s| fill_at(r.input.field(s))).dim(INPUT),
            part("line", Kind::Quad, |r, s| line_at(r.input.field(s))).dim(INPUT),
            part("text", Kind::Ink, |r, s| text_at(r.input.text(s)))
                .on(FIELD, &[])
                .dim(INPUT),
        ],
    },
    Case {
        widget: "empty text field",
        draw: |off, window, cx| text_input(off, "", window, cx),
        parts: &[part("placeholder", Kind::Ink, FIELD_PLACEHOLDER)
            .on(FIELD, &[])
            .dim(INPUT)],
    },
    Case {
        widget: "text area",
        draw: |off, window, cx| text_area(off, "Text", window, cx),
        parts: &[
            part("fill", Kind::Quad, |r, s| fill_at(r.text_area.field(s))).dim(AREA),
            part("line", Kind::Quad, |r, s| line_at(r.text_area.field(s))).dim(AREA),
            part("text", Kind::Ink, |r, s| text_at(r.text_area.text(s)))
                .on(AREA_FIELD, &[])
                .dim(AREA),
        ],
    },
    Case {
        widget: "empty text area",
        draw: |off, window, cx| text_area(off, "", window, cx),
        parts: &[part("placeholder", Kind::Ink, |r, s| {
            text_at(r.text_area.placeholder(s))
        })
        .on(AREA_FIELD, &[])
        .dim(AREA)],
    },
    Case {
        widget: "number field",
        draw: |off, window, cx| {
            let state = window.use_keyed_state("number", cx, |window, cx| {
                NumberFieldState::new(5.0, 0.0..=10.0, window, cx)
            });
            TextField::number_field(&state)
                .disabled(off)
                .into_any_element()
        },
        parts: &[
            part("fill", Kind::Quad, |r, s| fill_at(r.input.field(s))).dim(INPUT),
            part("text", Kind::Ink, |r, s| text_at(r.input.text(s)))
                .on(FIELD, &[])
                .dim(INPUT),
            // A row's plus and minus are svgs, which no scene shows.
            part("step arrows", Kind::Ink, |r, s| {
                let row = matches!(
                    r.input.step_buttons,
                    Some(native_theme::StepButtons::Row { .. })
                );
                icon_at(r.input.step_arrow(s)).filter(|_| !row)
            })
            .on(FIELD, &[])
            .dim(INPUT)
            .fades(),
        ],
    },
    Case {
        widget: "drop-down",
        draw: |off, window, cx| drop_down(off, true, window, cx),
        parts: &[
            part("fill", Kind::Quad, |r, s| fill_at(r.combo_box.field(s))).dim(COMBO),
            part("line", Kind::Quad, |r, s| line_at(r.combo_box.field(s))).dim(COMBO),
            part("label", Kind::Ink, |r, s| text_at(r.combo_box.label(s)))
                .on(COMBO_FIELD, &[])
                .dim(COMBO),
            part("arrow", Kind::Ink, |r, s| icon_at(r.combo_box.chevron(s)))
                .on(COMBO_FIELD, &[])
                .dim(COMBO),
        ],
    },
    Case {
        widget: "drop-down with nothing chosen",
        draw: |off, window, cx| drop_down(off, false, window, cx),
        parts: &[part("placeholder", Kind::Ink, |r, s| {
            text_at(r.combo_box.placeholder(s)).or_else(|| FIELD_PLACEHOLDER(r, s))
        })
        .on(COMBO_FIELD, &[])
        .dim(COMBO)],
    },
    Case {
        widget: "date field",
        draw: |off, window, cx| {
            let state = window.use_keyed_state("date", cx, DateFieldState::new);
            DateField::new(&state)
                .placeholder("Date")
                .disabled(off)
                .into_any_element()
        },
        parts: &[
            part("fill", Kind::Quad, |r, s| fill_at(r.combo_box.field(s))).dim(COMBO),
            part("line", Kind::Quad, |r, s| line_at(r.combo_box.field(s))).dim(COMBO),
            part("placeholder", Kind::Ink, |r, s| {
                text_at(r.combo_box.placeholder(s)).or_else(|| FIELD_PLACEHOLDER(r, s))
            })
            .on(COMBO_FIELD, &[])
            .dim(COMBO),
        ],
    },
    Case {
        widget: "time field",
        draw: |off, window, cx| {
            let state = window.use_keyed_state("time", cx, gpui_base::TimeFieldState::new);
            TextField::time(&state).disabled(off).into_any_element()
        },
        parts: &[
            part("fill", Kind::Quad, |r, s| fill_at(r.input.field(s))).dim(INPUT),
            part("text", Kind::Ink, |r, s| text_at(r.input.text(s)))
                .on(FIELD, &[])
                .dim(INPUT),
        ],
    },
    Case {
        widget: "editable drop-down",
        draw: |off, window, cx| {
            let state = window.use_keyed_state("choices", cx, |window, cx| {
                let items = ["One", "Two"].map(SharedString::from).to_vec();
                DropDownState::new(SearchableVec::new(items), Vec::new(), window, cx)
            });
            let input = window.use_keyed_state("typed", cx, |window, cx| {
                InputState::new(window, cx).default_value("Text")
            });
            EditableDropDown::new(&state, &input)
                .disabled(off)
                .into_any_element()
        },
        parts: &[
            part("fill", Kind::Quad, |r, s| fill_at(r.input.field(s))).dim(INPUT),
            part("text", Kind::Ink, |r, s| text_at(r.input.text(s)))
                .on(FIELD, &[])
                .dim(INPUT),
            part("arrow", Kind::Ink, |r, s| {
                icon_at(r.combo_box.edit_chevron(s)).filter(|_| r.marks.arrow.is_some())
            })
            .on(FIELD, &[])
            .dim(INPUT),
        ],
    },
    Case {
        widget: "colour field",
        draw: |off, window, cx| {
            let state = window.use_keyed_state("colours", cx, |window, cx| {
                let own = gpui::rgb(PICTURE).into();
                ColorFieldState::colors(vec![ColorChoice::new("Own", own)], Some(own), window, cx)
            });
            ColorField::new(&state).disabled(off).into_any_element()
        },
        parts: &[
            part("fill", Kind::Quad, |r, s| fill_at(r.combo_box.field(s))).dim(COMBO),
            part("colour", Kind::Quad, |_, _| Some(gpui::rgb(PICTURE).into())).dim(COMBO),
        ],
    },
    Case {
        widget: "segmented control",
        draw: segments,
        parts: &[
            part("track", Kind::Quad, |r, s| {
                fill_at(r.segmented_control.track(s))
            })
            .dim(SEGMENTS),
            part("chosen segment", Kind::Quad, |r, s| {
                fill_at(r.segmented_control.segment(s))
            })
            .held(SELECTED)
            .dim(SEGMENTS),
            part("other segment", Kind::Quad, |r, s| {
                fill_at(r.segmented_control.segment(s))
            })
            .dim(SEGMENTS),
            part("line between", Kind::Quad, |r, s| {
                let segments = &r.segmented_control;
                fill_at(segments.separator(s)).filter(|_| segments.separator_width > 0.0)
            })
            .dim(SEGMENTS),
            part("label", Kind::Ink, |r, s| {
                text_at(r.segmented_control.label(s))
            })
            .on(SEGMENT, &[TRACK])
            .dim(SEGMENTS),
            part("chosen label", Kind::Ink, |r, s| {
                text_at(r.segmented_control.label(s))
            })
            .held(SELECTED)
            .on(SEGMENT, &[TRACK])
            .dim(SEGMENTS),
        ],
    },
    Case {
        widget: "tab bar",
        draw: |off, _, _| tabs(off, 2, 300.),
        parts: &[
            part("bar", Kind::Quad, |r, s| fill_at(r.tab.bar(s))),
            part("chosen tab", Kind::Quad, |r, s| fill_at(r.tab.tab(s))).held(SELECTED),
            part("indicator", Kind::Quad, |r, s| {
                let line = r.tab.indicator(s);
                fill_at(line).filter(|_| r.tab.indicator_side.is_some())
            })
            .held(SELECTED),
            part("label", Kind::Ink, |r, s| text_at(r.tab.label(s))).on(TAB, &[TABS]),
            part("chosen label", Kind::Ink, |r, s| text_at(r.tab.label(s)))
                .held(SELECTED)
                .on(TAB, &[TABS]),
        ],
    },
    Case {
        widget: "breadcrumb item",
        draw: |off, _, _| {
            let item = |name: &'static str| BreadcrumbItem::new(name).disabled(off);
            Breadcrumb::new("c")
                .child(item("One"))
                .child(item("Two"))
                .into_any_element()
        },
        parts: &[
            part("label", Kind::Ink, |r, s| {
                text_at(r.breadcrumb.item_label(s))
            }),
            part("last label", Kind::Ink, |r, s| {
                text_at(r.breadcrumb.item_label(s))
            })
            .held(SELECTED),
        ],
    },
    Case {
        widget: "expander",
        draw: |off, _, _| {
            Expander::new("e")
                .disabled(off)
                .item(ExpanderItem::new("Details"))
                .into_any_element()
        },
        parts: &[
            part("frame", Kind::Quad, |r, s| fill_at(r.expander.container(s))),
            part("line", Kind::Quad, |r, s| {
                let framed = r.expander.frame_enabled != Some(false);
                line_at(r.expander.container(s)).filter(|_| framed)
            }),
            part("title", Kind::Ink, |r, s| {
                text_at(r.expander.header_label(s))
            }),
            // Without the theme's mark it is an svg, which no scene shows.
            part("arrow", Kind::Ink, |r, s| {
                icon_at(r.expander.arrow(s)).filter(|_| r.marks.arrow.is_some())
            }),
        ],
    },
    Case {
        widget: "progress bar",
        draw: |off, _, _| {
            let bar = ProgressBar::new("p").value(40.).show_value(true);
            div()
                .w(px(200.))
                .child(bar.disabled(off))
                .into_any_element()
        },
        parts: &[
            part("groove", Kind::Quad, |r, s| {
                fill_at(r.progress_bar.track(s))
            }),
            // The line and the fill over the groove, which neither shows.
            part("groove's line", Kind::Quad, |r, s| {
                line_at(r.progress_bar.track(s))
            })
            .covers(window_ground),
            part("fill", Kind::Quad, |r, s| fill_at(r.progress_bar.fill(s))).covers(window_ground),
            part("label", Kind::Ink, |r, s| text_at(r.progress_bar.label(s))),
        ],
    },
    Case {
        widget: "scroll bar",
        draw: |off, window, cx| {
            let handle = window.use_keyed_state("scrolled", cx, |_, _| ScrollHandle::new());
            let handle = handle.read(cx).clone();
            let area = scroll_area("area", &handle, div().w_full().h(px(400.)))
                .focused(true)
                .mode(gpui_base::ScrollbarMode::Always)
                .disabled(off);
            div().size(px(100.)).child(area).into_any_element()
        },
        parts: &[
            part("track", Kind::Quad, |r, s| {
                fill_at(r.scrollbar.track(upright(s)))
            }),
            part("handle", Kind::Quad, |r, s| {
                fill_at(r.scrollbar.thumb(upright(s)))
            }),
        ],
    },
    Case {
        widget: "view frame",
        draw: |off, _, _| {
            ViewFrame::new("v")
                .disabled(off)
                .w(px(100.))
                .h(px(60.))
                .into_any_element()
        },
        parts: &[
            part("fill", Kind::Quad, |r, s| fill_at(r.list.container(s))),
            part("line", Kind::Quad, |r, s| line_at(r.list.container(s))),
        ],
    },
    Case {
        widget: "list row",
        draw: |off, _, _| {
            ListRow::new("row")
                .selected(true)
                .icon(picture())
                .view_disabled(off)
                .child("One")
                .into_any_element()
        },
        parts: &[
            part("selection", Kind::Quad, |r, s| {
                fill_at(r.list.highlight(ListQuery::new(s)))
            })
            .held(SELECTED),
            part("label", Kind::Ink, |r, s| {
                text_at(r.list.item_label(ListQuery::new(s)))
            })
            .held(SELECTED)
            .on(LIST_SELECTION, &[VIEW, LIST_ROW]),
        ],
    },
    Case {
        widget: "checkable list row",
        draw: |off, _, _| {
            ListRow::new("row")
                .checked(true)
                .view_disabled(off)
                .child("One")
                .into_any_element()
        },
        // Where the theme gives the box no place the row is gpui-component's.
        parts: &[part("check box", Kind::Quad, |r, s| {
            let placed = r.list.item_check(NONE).min_size[0].is_some();
            fill_at(r.checkbox.indicator(s)).filter(|_| placed)
        })
        .held(CHECKED)
        .dim(CHECKBOX)],
    },
    Case {
        widget: "side bar",
        draw: sidebar,
        parts: &[
            part("panel", Kind::Quad, |r, s| fill_at(r.sidebar.container(s))),
            part("line", Kind::Quad, |r, s| line_at(r.sidebar.container(s))),
            // The view has no focus.
            part("selection", Kind::Quad, |r, s| fill_at(r.sidebar.item(s)))
                .held(SELECTED.union(WidgetState::UNFOCUSED_VIEW)),
            part("label", Kind::Ink, |r, s| text_at(r.sidebar.item_label(s)))
                .on(SIDE_ITEM, &[SIDE_PANEL]),
            part("chosen label", Kind::Ink, |r, s| {
                text_at(r.sidebar.item_label(s))
            })
            .held(SELECTED.union(WidgetState::UNFOCUSED_VIEW))
            .on(SIDE_ITEM, &[SIDE_PANEL]),
            part("heading", Kind::Ink, side_heading),
        ],
    },
    Case {
        widget: "table",
        draw: table_view,
        parts: &[
            part("header", Kind::Quad, |r, s| {
                fill_at(r.list.header(table(s)))
            })
            .covers(dimmed_ground),
            part("title", Kind::Ink, |r, s| {
                text_at(r.list.header_label(table(s)))
            })
            .on(TABLE_HEADER, &[VIEW]),
            part("selection", Kind::Quad, |r, s| {
                fill_at(r.list.highlight(table(s)))
            })
            .held(SELECTED),
            part("text", Kind::Ink, |r, s| {
                text_at(r.list.item_label(table(s)))
            })
            .on(TABLE_ROW, &[VIEW]),
            part("chosen text", Kind::Ink, |r, s| {
                text_at(r.list.item_label(table(s)))
            })
            .held(SELECTED)
            .on(TABLE_SELECTION, &[VIEW, TABLE_ROW]),
        ],
    },
    Case {
        widget: "menu bar",
        draw: menu_bar,
        parts: &[
            part("fill", Kind::Quad, |r, s| fill_at(r.menu_bar.bar(s))),
            part("line", Kind::Quad, |r, s| line_at(r.menu_bar.bar(s))),
            part("title", Kind::Ink, |r, s| {
                text_at(r.menu_bar.item_label(s)).or_else(|| text_at(r.menu.item_label(s)))
            }),
        ],
    },
];

struct Under {
    name: String,
    theme: ResolvedTheme,
}

/// adwaita, kde-breeze and ios-13, light and dark, and adwaita with every
/// opacity a widget has of its own at 0.75, apart from the theme's. The
/// lines are tall enough for the test font: it draws a glyph below the end
/// of adwaita's, where a label that cuts its text paints none.
fn themes() -> Vec<Under> {
    let mut themes = Vec::new();
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        for preset in [Preset::Adwaita, Preset::KdeBreeze, Preset::Ios13] {
            themes.push(Under {
                name: format!("{preset:?} {:?}", ctx.scheme),
                theme: preset_resolved(preset, &ctx),
            });
        }
        let mut own = preset_resolved(Preset::Adwaita, &ctx);
        for opacity in [
            &mut own.button.disabled_opacity,
            &mut own.input.disabled_opacity,
            &mut own.text_area.disabled_opacity,
            &mut own.combo_box.disabled_opacity,
            &mut own.segmented_control.disabled_opacity,
            &mut own.checkbox.disabled_opacity,
        ] {
            assert_eq!(*opacity, Some(0.5), "precondition: adwaita fills it in");
            *opacity = Some(0.75);
        }
        themes.push(Under {
            name: format!("Adwaita {:?}, own opacities", ctx.scheme),
            theme: own,
        });
    }
    for under in &mut themes {
        under.theme.typography.line_height_multiplier = 1.5;
    }
    themes
}

/// A test app whose glyphs are painted, on the core a glyph is read from.
pub(super) fn lettered(base: &TestAppContext) -> TestAppContext {
    #[cfg(feature = "gpui-fast")]
    {
        TestAppContext::build_with_text_system(
            base.dispatcher.clone(),
            None,
            std::sync::Arc::new(scene_read::PaintedGlyphs),
        )
    }
    #[cfg(not(feature = "gpui-fast"))]
    {
        base.clone()
    }
}

/// Every colour seen in the window's last frame.
fn painted(cx: &mut VisualTestContext) -> Vec<(Kind, Hsla)> {
    cx.update(|window, _| {
        let mut colours = Vec::new();
        for quad in scene_quads(window) {
            colours.extend(quad.background.as_solid().map(|c| (Kind::Quad, c)));
            let w = &quad.border_widths;
            if [w.top, w.right, w.bottom, w.left].iter().any(|w| w.0 > 0.0) {
                colours.push((Kind::Quad, quad.border_color));
            }
        }
        #[cfg(feature = "gpui-fast")]
        {
            let glyphs = scene_read::scene_glyphs(window).into_iter();
            colours.extend(glyphs.map(|(_, c)| (Kind::Ink, c)));
            let paths = scene_read::scene_paths(window).into_iter();
            colours.extend(paths.filter_map(|(_, c)| Some((Kind::Ink, c?))));
        }
        colours.retain(|(_, c)| c.a > 0.0);
        colours
    })
}

/// What `case` paints under `theme`, disabled where `off`.
pub(super) fn drawn(
    cx: &TestAppContext,
    theme: &ResolvedTheme,
    draw: impl Fn(bool, &mut Window, &mut App) -> AnyElement + 'static,
    off: bool,
) -> Vec<(Kind, Hsla)> {
    let mut app = lettered(cx);
    app.update(|cx| cx.set_reduce_motion(true));
    let cx = window_with_preset_resolved(
        &mut app,
        theme,
        Box::new(move |window, cx| {
            let widget = draw(off, window, cx);
            div()
                .w(px(300.))
                .p(px(10.))
                .child(widget)
                .into_any_element()
        }),
    );
    for _ in 0..3 {
        cx.run_until_parked();
        crate::widgets::frame::take_paths();
        repaint(cx);
    }
    // A part laid as a path, kde-breeze's handle and check box and macOS 26's
    // fields, is no ink.
    let mut colours = painted(cx);
    for (_, _, c) in crate::widgets::frame::take_paths() {
        let ink = |(kind, ink): &(Kind, Hsla)| *kind == Kind::Ink && same(*ink, c);
        if let Some(at) = colours.iter().position(ink) {
            colours.remove(at);
        }
        colours.push((Kind::Quad, c));
    }
    colours
}

/// `a` and `b` are one colour to a step of 8 bits.
pub(super) fn same(a: Hsla, b: Hsla) -> bool {
    let (a, b) = (a.to_rgb(), b.to_rgb());
    [(a.r, b.r), (a.g, b.g), (a.b, b.b), (a.a, b.a)]
        .iter()
        .all(|(a, b)| (a - b).abs() <= 1.0 / 255.0)
}

/// Whether the core the tests run on shows a part of `kind`.
fn read(kind: Kind) -> bool {
    kind == Kind::Quad || cfg!(feature = "gpui-fast")
}

fn hex(colour: Hsla) -> String {
    let c = colour.to_rgb();
    let [r, g, b] = [c.r, c.g, c.b].map(|v| (v * 255.0).round() as u8);
    format!("#{r:02x}{g:02x}{b:02x} at {:.3}", c.a)
}

/// The colours `scene` shows of `kind`, for a fault.
fn shown(scene: &[(Kind, Hsla)], kind: Kind) -> Vec<String> {
    let mut colours: Vec<String> = scene
        .iter()
        .filter(|(k, _)| *k == kind)
        .map(|(_, c)| hex(*c))
        .collect();
    colours.sort();
    colours.dedup();
    colours
}

/// Every part of every wholly disabled widget is dimmed exactly once: its
/// colour is painted as [`Part::colours`] works it out, and neither its
/// undimmed one nor one dimmed twice is.
#[gpui::test]
fn each_part_of_a_disabled_widget_is_dimmed_once(cx: &mut TestAppContext) {
    let mut faults = Vec::new();
    for Under { name, theme } in themes() {
        for case in CASES {
            let on = drawn(cx, &theme, case.draw, false);
            let off = drawn(cx, &theme, case.draw, true);
            let parts: Vec<(&Part, Colours)> = case
                .parts
                .iter()
                .filter(|part| read(part.kind))
                .filter_map(|part| Some((part, part.colours(&theme)?)))
                .collect();
            let has = |scene: &[(Kind, Hsla)], kind: Kind, want: Hsla| {
                scene.iter().any(|(k, c)| *k == kind && same(*c, want))
            };
            for (part, colours) in &parts {
                let what = format!("{name}, {}, {}", case.widget, part.name);
                if !has(&on, part.kind, colours.on) {
                    let got = shown(&on, part.kind);
                    let want = hex(colours.on);
                    faults.push(format!("{what}: enabled want {want}, painted {got:?}"));
                    continue;
                }
                if !has(&off, part.kind, colours.off) {
                    let got = shown(&off, part.kind);
                    let want = hex(colours.off);
                    faults.push(format!("{what}: want {want}, painted {got:?}"));
                }
                for wrong in &colours.wrong {
                    let wanted = parts
                        .iter()
                        .any(|(other, c)| other.kind == part.kind && same(c.off, *wrong));
                    if !wanted && has(&off, part.kind, *wrong) {
                        faults.push(format!("{what}: painted in {} too", hex(*wrong)));
                    }
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// Under every preset a disabled label or mark on an opaque fill the opacity
/// dims with it is drawn as the two faded as one show it, in its colour at
/// the opacity over what lies under the fill (platform-facts.md §2.1.6), and
/// not at the opacity over the faded fill. Prints the contrast both ways.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_disabled_label_fades_with_its_opaque_fill_as_one(cx: &mut TestAppContext) {
    let (mut faults, mut contrasts) = (Vec::new(), Vec::new());
    let mut told = |what: String, own: Hsla, fill: Hsla, ground: Hsla, dim: f32| {
        let fill = laid_over(ground, fill.opacity(dim));
        let apart = read_on(own.opacity(dim), fill);
        let whole = read_on(laid_over(ground, own.opacity(dim)), fill);
        contrasts.push(format!("{what} | {apart:.2} | {whole:.2}"));
    };
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let mut r = preset_resolved(preset, &ctx);
            r.typography.line_height_multiplier = 1.5;
            let theme = format!("{preset:?} {:?}", ctx.scheme);
            for case in CASES {
                let faded = case.parts.iter().filter_map(|part| {
                    let [fill, ground] = part.faded_on(&r).filter(|_| part.kind == Kind::Ink)?;
                    let colours = part.colours(&r)?;
                    let dim = (part.dim)(&r)?;
                    let own = (part.look)(&r, part.held | OFF)?;
                    let whole = same(colours.off, laid_over(ground, own.opacity(dim)));
                    whole.then_some((part, own, fill, ground, dim))
                });
                let faded: Vec<_> = faded.collect();
                if faded.is_empty() {
                    continue;
                }
                let scene = drawn(cx, &r, case.draw, true);
                for (part, own, fill, ground, dim) in faded {
                    let what = format!("{theme} | {}, {}", case.widget, part.name);
                    let want = laid_over(ground, own.opacity(dim));
                    let mut inks = scene.iter().filter(|(kind, _)| *kind == Kind::Ink);
                    if !inks.any(|(_, c)| same(*c, want)) {
                        let (want, got) = (hex(want), shown(&scene, Kind::Ink));
                        faults.push(format!("{what}: want {want}, painted {got:?}"));
                    }
                    told(what, own, fill, ground, dim);
                }
            }
            let ground = window_ground(&r).expect("every preset states the window's ground");
            for (what, look) in [
                ("tick of a check box", CheckboxLook::of(&r, true, true)),
                ("dot of a radio button", CheckboxLook::radio(&r, true, true)),
            ] {
                let look = look.expect("every preset states the box");
                if look.opacity >= 1.0 || look.fill.a < 1.0 {
                    continue;
                }
                let want = laid_over(ground, look.mark.opacity(look.opacity));
                let got = look.faded_over(ground).mark;
                let what = format!("{theme} | {what}");
                if !same(got, want) {
                    faults.push(format!("{what}: want {}, painted {}", hex(want), hex(got)));
                }
                told(what, look.mark, look.fill, ground, look.opacity);
            }
        }
    }
    println!("theme | part | apart | as one\n{}", contrasts.join("\n"));
    assert!(!contrasts.is_empty(), "precondition: a theme fades a fill");
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// A disabled widget keeps no colour of the enabled one where the theme dims
/// by an opacity, one no part of [`CASES`] names either: gpui-component's
/// own, where the theme states none.
#[gpui::test]
fn a_disabled_widget_keeps_no_undimmed_colour(cx: &mut TestAppContext) {
    let mut faults = Vec::new();
    for Under { name, theme } in themes() {
        if theme.colors.disabled_opacity >= 1.0 {
            continue;
        }
        for case in CASES {
            // Its bar is enabled, and so its arrows.
            if case.widget == "breadcrumb item" {
                continue;
            }
            // The caller's own pictures, beside a text the theme dims by its
            // colour alone.
            let own = gpui::rgb(PICTURE).into();
            let cell = |s| text_at(theme.list.item_label(table(s)));
            let tool = |s| icon_at(theme.toolbar.button_icon(CHECKED | s));
            let theirs = match case.widget {
                "link" => linked_picture(&theme, NONE).is_none(),
                "table" => cell(OFF) != cell(NONE),
                "checked tool button" => tool(OFF) != tool(NONE),
                _ => false,
            }
            .then_some(own);
            let on = drawn(cx, &theme, case.draw, false);
            let off = drawn(cx, &theme, case.draw, true);
            let wanted: Vec<Hsla> = case
                .parts
                .iter()
                .filter_map(|part| Some(part.colours(&theme)?.off))
                .chain(theirs)
                .collect();
            // A shadow is painted in many shares of its colour, some of the
            // dimmed one's the same as some of the enabled one's
            // (`a_disabled_expanders_shadow_is_dimmed`).
            let shades = match case.widget {
                "expander" => shades(&theme.expander.container(NONE)),
                "scroll bar" => shades(&theme.scrollbar.thumb(upright(NONE))),
                _ => Vec::new(),
            };
            for (kind, colour) in off {
                if kind == Kind::Quad && shades.iter().any(|shade| in_shade(colour, *shade)) {
                    continue;
                }
                let kept = on.iter().any(|(k, c)| *k == kind && same(*c, colour));
                if kept && !wanted.iter().any(|want| same(*want, colour)) {
                    let (widget, colour) = (case.widget, hex(colour));
                    faults.push(format!("{name}, {widget}: {kind:?} still in {colour}"));
                }
            }
        }
    }
    faults.sort();
    faults.dedup();
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// The colours `part` states its shadows in.
fn shades(part: &PartStyle) -> Vec<Hsla> {
    let layers = part.shadows.iter().flat_map(|layers| layers.iter());
    layers.map(|layer| crate::hsla(layer.color)).collect()
}

/// Whether `colour` is some share of `shade`.
fn in_shade(colour: Hsla, shade: Hsla) -> bool {
    same(colour.alpha(shade.a), shade)
}

/// The shadow of a disabled expander's frame is dimmed with it: at its
/// densest it is half of the enabled one's.
#[gpui::test]
fn a_disabled_expanders_shadow_is_dimmed(cx: &mut TestAppContext) {
    let draw: Draw = |off, _, _| {
        Expander::new("e")
            .disabled(off)
            .item(ExpanderItem::new("Details"))
            .into_any_element()
    };
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = preset_resolved(Preset::Adwaita, &ctx);
        let shades = shades(&r.expander.container(NONE));
        assert!(!shades.is_empty(), "adwaita states the shadow");
        let densest = |off: bool| -> f32 {
            let scene = drawn(cx, &r, draw, off).into_iter();
            scene
                .filter(|(kind, _)| *kind == Kind::Quad)
                .filter(|(_, c)| shades.iter().any(|shade| in_shade(*c, *shade)))
                .map(|(_, c)| c.a)
                .fold(0.0, f32::max)
        };
        let (on, off) = (densest(false), densest(true));
        assert!(on > 0.0, "{:?}: no shadow is painted", ctx.scheme);
        let share = off / on;
        assert!(
            (share - 0.5).abs() < 0.05,
            "{:?}: {off} of {on}",
            ctx.scheme
        );
    }
}

/// A disabled segment of an enabled control is lettered in the colour the
/// theme states a disabled one (gnome.md E8: at 0.3), its neighbours, the
/// track and the lines are not dimmed.
#[gpui::test]
fn one_disabled_segment_is_dimmed_alone(cx: &mut TestAppContext) {
    let draw: Draw = |off, _, _| {
        SegmentedControl::new("s")
            .segments([Segment::new("One"), Segment::new("Two").disabled(off)])
            .selected(0)
            .into_any_element()
    };
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = preset_resolved(Preset::Adwaita, &ctx);
        let [label, off] = [NONE, OFF]
            .map(|state| text_at(r.segmented_control.label(state)).expect("a label's colour"));
        assert!(!same(off, label), "precondition: a disabled colour");
        let track = fill_at(r.segmented_control.track(NONE)).expect("a track's fill");
        let scene = drawn(cx, &r, draw, true);
        let count = |kind: Kind, want: Hsla| {
            scene
                .iter()
                .filter(|(k, c)| *k == kind && same(*c, want))
                .count()
        };
        assert!(count(Kind::Quad, track) > 0, "{:?}: the track", ctx.scheme);
        if read(Kind::Ink) {
            let chosen = text_at(r.segmented_control.label(SELECTED));
            let chosen = chosen.expect("the chosen label's colour");
            assert_eq!(count(Kind::Ink, chosen), 3, "{:?}: One", ctx.scheme);
            let two = count(Kind::Ink, off);
            assert_eq!(two, 3, "{:?}: Two", ctx.scheme);
        }
    }
}

/// The rows of a disabled view that cover gpui-component's own fills do it
/// in the view's dimmed ground, opaque, a list's row and a table's, and not
/// in the undimmed one. The ground is another colour than the window's,
/// which the presets make it.
#[gpui::test]
fn a_disabled_views_rows_cover_in_its_dimmed_ground(cx: &mut TestAppContext) {
    use native_theme::{Color, ListRule, Paint, PartPatch, ThemePatch};
    let list: Draw = |off, _, _| {
        let row = ListRow::new("row").view_disabled(off).child("One");
        gpui_component::list::ListItem::from(row).into_any_element()
    };
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        for preset in [Preset::Adwaita, Preset::Ios13] {
            let mut r = preset_resolved(preset, &ctx);
            let own = Color::rgb(0.0, 0.5, 1.0);
            let container = PartPatch::new().fill(Paint::Solid(own));
            r.apply_patch(&ThemePatch::new().list(ListRule::new().container(container)));
            let ground = dimmed_ground(&r).expect("a ground is stated");
            for (what, draw) in [("list", list), ("table", table_view as Draw)] {
                let scene = drawn(cx, &r, draw, true);
                let has = |want| scene.iter().any(|(_, c)| same(*c, want));
                let what = format!("{preset:?} {:?}: {what}", ctx.scheme);
                assert!(has(ground), "{what}: {:?}", shown(&scene, Kind::Quad));
                assert!(!has(crate::hsla(own)), "{what}: undimmed");
            }
        }
    }
}

/// What `draw` paints under `theme` with the focus a key gave it, all of its
/// text selected where `select`: enabled, and disabled while it has both.
fn drawn_focused(
    cx: &TestAppContext,
    theme: &ResolvedTheme,
    draw: Draw,
    select: bool,
) -> [Vec<(Kind, Hsla)>; 2] {
    let mut app = lettered(cx);
    app.update(|cx| cx.set_reduce_motion(true));
    let off = Rc::new(Cell::new(false));
    let now = off.clone();
    let cx = window_with_preset_resolved(
        &mut app,
        theme,
        Box::new(move |window, cx| {
            let widget = draw(now.get(), window, cx);
            div()
                .w(px(300.))
                .p(px(10.))
                .child(widget)
                .into_any_element()
        }),
    );
    // A selection is painted in the active window alone.
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    a_key_that_moves_no_focus(cx);
    focus_next(cx);
    if select {
        cx.dispatch_action(gpui_base::input::SelectAll);
    }
    [false, true].map(|disabled| {
        off.set(disabled);
        for _ in 0..3 {
            cx.run_until_parked();
            repaint(cx);
        }
        painted(cx)
    })
}

/// A button and a segment disabled while they have the focus keep their
/// focus ring, dimmed with them, once.
#[gpui::test]
fn the_ring_of_a_control_disabled_with_the_focus_is_dimmed_once(cx: &mut TestAppContext) {
    let cases: [(&str, Draw, Dim); 3] = [
        (
            "button",
            |off, _, _| button(off, ButtonVariant::Standard).into_any_element(),
            BUTTON,
        ),
        (
            "tool button",
            |off, _, _| {
                button(off, ButtonVariant::Standard)
                    .toolbar()
                    .into_any_element()
            },
            BUTTON,
        ),
        ("segment", segments, SEGMENTS),
    ];
    for Under { name, theme } in themes() {
        let ring = FocusRing::of(&theme).ok().flatten();
        let ring = ring.expect("every preset here states a ring");
        for (widget, draw, dim) in cases {
            if widget == "tool button"
                && theme.toolbar.button_focus == Some(native_theme::ToolbarButtonFocus::Never)
            {
                continue;
            }
            let dim = dim(&theme).unwrap_or(1.0);
            let [on, off] = drawn_focused(cx, &theme, draw, false);
            let bands = [Some(ring.color), ring.inner.map(|(colour, _)| colour)];
            for colour in bands.into_iter().flatten() {
                let has = |scene: &[(Kind, Hsla)], want| scene.iter().any(|(_, c)| same(*c, want));
                let what = format!("{name}, {widget}: {}", hex(colour));
                if dim == 1.0 && !has(&on, colour) {
                    // A part with a focus of its own (kde-breeze's segment).
                    continue;
                }
                assert!(has(&on, colour), "{what}: {:?}", shown(&on, Kind::Quad));
                let faded = colour.opacity(dim);
                assert!(has(&off, faded), "{what}: {:?}", shown(&off, Kind::Quad));
                if dim < 1.0 {
                    assert!(!has(&off, colour), "{what} is kept undimmed");
                }
            }
        }
    }
}

/// The selection of a field disabled while it has the focus is dimmed once:
/// its fill, its letters, and a time field's chosen part. The letters fade
/// with an opaque fill as one, over the field as that is drawn.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn the_selection_of_a_field_disabled_with_the_focus_is_dimmed_once(cx: &mut TestAppContext) {
    let cases: [(&str, Draw, Dim, Look); 3] = [
        (
            "text field",
            |off, w, cx| text_input(off, "Text", w, cx),
            INPUT,
            FIELD,
        ),
        (
            "text area",
            |off, w, cx| text_area(off, "Text", w, cx),
            AREA,
            AREA_FIELD,
        ),
        (
            "time field",
            |off, window, cx| {
                let state = window.use_keyed_state("time", cx, gpui_base::TimeFieldState::new);
                TextField::time(&state).disabled(off).into_any_element()
            },
            INPUT,
            FIELD,
        ),
    ];
    let mut faults = Vec::new();
    for Under { name, theme } in themes() {
        let selection = &theme.colors.text_selection;
        let selection = [selection.background, selection.foreground].map(crate::hsla);
        for (widget, draw, dim, field) in cases {
            let dim = dim(&theme).unwrap_or(1.0);
            let ground = field_ground(&theme, field, dim);
            let whole = dim < 1.0 && selection[0].a >= 1.0;
            let [on, off] = drawn_focused(cx, &theme, draw, widget != "time field");
            for (part, colour) in ["fill", "letters"].into_iter().zip(selection) {
                let has = |scene: &[(Kind, Hsla)], want| {
                    let letters = |kind| part == "fill" || kind == Kind::Ink;
                    scene.iter().any(|(k, c)| letters(*k) && same(*c, want))
                };
                let what = format!("{name}, {widget}, {part}");
                assert!(
                    has(&on, colour),
                    "{what}, enabled: {:?}",
                    shown(&on, Kind::Ink)
                );
                let want = match whole && part == "letters" {
                    true => laid_over(ground, colour.opacity(dim)),
                    false => colour.opacity(dim),
                };
                if !has(&off, want) || dim < 1.0 && !same(want, colour) && has(&off, colour) {
                    let got = [Kind::Quad, Kind::Ink].map(|kind| shown(&off, kind));
                    faults.push(format!("{what}: want {}, painted {got:?}", hex(want)));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// The wave under a misspelled word of a disabled field is dimmed once, in
/// `colors.spelling_error` and in the error colour gpui-component's highlight
/// theme carries where that is unstated.
#[gpui::test]
fn a_disabled_fields_spelling_wave_is_dimmed_once(cx: &mut TestAppContext) {
    use gpui_component::ActiveTheme as _;
    let mut silent = 0;
    for Under { name, theme } in themes() {
        let cx = window_with_preset_resolved(
            cx,
            &theme,
            Box::new(|window, cx| {
                let state = window.use_keyed_state("spelled", cx, |window, cx| {
                    InputState::new(window, cx)
                        .spell_checker(text_fields::FirstWordWrong)
                        .default_value("Wrogn text")
                });
                TextField::input(&state, Input::new(&state))
                    .disabled(true)
                    .into_any_element()
            }),
        );
        for _ in 0..2 {
            repaint(cx);
        }
        silent += usize::from(theme.colors.spelling_error.is_none());
        let own = match theme.colors.spelling_error {
            Some(colour) => crate::hsla(colour),
            None => cx.update(|_, cx| cx.theme().highlight_theme.style.status.error(cx)),
        };
        let want = own.opacity(theme.input.disabled_opacity.unwrap_or(1.0));
        let waves: Vec<Hsla> = cx.update(|window, _| {
            let lines = scene_read::scene_underlines(window).into_iter();
            lines.map(|line| line.color).collect()
        });
        let all = waves.iter().all(|wave| same(*wave, want));
        assert!(!waves.is_empty() && all, "{name}: want {want:?}: {waves:?}");
    }
    assert!(silent > 0, "precondition: a theme states no spelling error");
}

/// An application's decoration in a disabled field is dimmed once, its
/// letters, which gpui-base halves too, and its background.
#[gpui::test]
fn a_disabled_fields_decoration_is_dimmed_once(cx: &mut TestAppContext) {
    let draw: Draw = |off, window, cx| {
        let state = window.use_keyed_state("input", cx, |window, cx| {
            InputState::new(window, cx).default_value("Text")
        });
        let style = gpui::HighlightStyle {
            color: Some(gpui::rgb(PICTURE).into()),
            background_color: Some(gpui::rgb(MARKED).into()),
            ..gpui::HighlightStyle::default()
        };
        TextField::input(&state, Input::new(&state))
            .decorations(vec![gpui_base::input::TextDecoration::new(0..2, style)])
            .disabled(off)
            .into_any_element()
    };
    for (preset, opacity) in [(Preset::Adwaita, 0.5), (Preset::Ios13, 0.3)] {
        let r = preset_resolved(preset, &ThemeContext::light());
        assert_eq!(r.input.disabled_opacity, Some(opacity));
        let scene = drawn(cx, &r, draw, true);
        for (kind, colour) in [(Kind::Ink, PICTURE), (Kind::Quad, MARKED)] {
            let own: Hsla = gpui::rgb(colour).into();
            let at = |opacity: f32| {
                let want = own.opacity(opacity);
                scene.iter().any(|(k, c)| *k == kind && same(*c, want))
            };
            if read(kind) {
                assert!(
                    at(opacity),
                    "{preset:?}: {kind:?} {:?}",
                    shown(&scene, kind)
                );
                assert!(!at(1.0), "{preset:?}: {kind:?} is not dimmed");
            }
        }
    }
}

/// Under every preset but kde-breeze, whose views' and controls'
/// `interaction` says that Qt's disabled widgets answer the pointer, no part
/// of a disabled widget changes its colour under it, as gpui-component's
/// disabled parts do not; kde-breeze's do still.
#[gpui::test]
fn a_disabled_widget_answers_no_pointer_but_where_the_theme_says(cx: &mut TestAppContext) {
    let (mut faults, mut answered) = (Vec::new(), Vec::new());
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = preset_resolved(preset, &ctx);
            for case in CASES {
                // Its bar is enabled.
                if case.widget == "breadcrumb item" {
                    continue;
                }
                let mut app = lettered(cx);
                app.update(|cx| cx.set_reduce_motion(true));
                let draw = case.draw;
                let cx = window_with_preset_resolved(
                    &mut app,
                    &r,
                    Box::new(move |window, cx| {
                        let widget = draw(true, window, cx);
                        div()
                            .w(px(300.))
                            .p(px(10.))
                            .child(widget)
                            .into_any_element()
                    }),
                );
                let mut at = |x: f32, y: f32| {
                    let at = gpui::point(px(x), px(y));
                    cx.simulate_mouse_move(at, None, gpui::Modifiers::default());
                    for _ in 0..2 {
                        cx.run_until_parked();
                        crate::widgets::frame::take_paths();
                        repaint(cx);
                    }
                    let mut colours: Vec<String> = painted(cx)
                        .iter()
                        .map(|(k, c)| format!("{k:?} {}", hex(*c)))
                        .collect();
                    let paths = crate::widgets::frame::take_paths().into_iter();
                    colours.extend(paths.map(|(_, _, c)| hex(c)));
                    colours
                };
                let rest = at(599., 1.);
                let spots = [20., 45., 120., 200., 287.]
                    .into_iter()
                    .flat_map(|x| [14., 25., 42., 65., 90.].map(|y| (x, y)));
                let lit = spots.into_iter().find(|(x, y)| at(*x, *y) != rest);
                if let Some(spot) = lit {
                    let what = format!("{preset:?} {:?}, {}", ctx.scheme, case.widget);
                    if preset == Preset::KdeBreeze {
                        answered.push(case.widget);
                    } else {
                        faults.push(format!("{what} at {spot:?}"));
                    }
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    // Its disabled tabs and scroll bars look under the pointer as at rest.
    for widget in [
        "segmented control",
        "list row",
        "checkable list row",
        "side bar",
        "table",
    ] {
        assert!(
            answered.contains(&widget),
            "kde-breeze: {widget}: {answered:?}"
        );
    }
}

/// A disabled progress bar told what it stands on is dimmed over that, and
/// one told nothing over the window's background: its fill, and an
/// unmeasured one's, under both themes that dim by an opacity.
#[gpui::test]
fn a_disabled_bars_fill_is_dimmed_over_its_backdrop(cx: &mut TestAppContext) {
    use crate::widgets::ProgressBar;
    let draws: [Draw; 4] = [
        |off, _, _| {
            let bar = ProgressBar::new("p").value(50.).disabled(off);
            bar.into_any_element()
        },
        |off, _, _| {
            let bar = ProgressBar::new("p").loading(true).disabled(off);
            bar.into_any_element()
        },
        |off, _, _| {
            let bar = ProgressBar::new("p").value(50.).disabled(off);
            bar.backdrop(gpui::rgb(MARKED).into()).into_any_element()
        },
        |off, _, _| {
            let bar = ProgressBar::new("p").loading(true).disabled(off);
            bar.backdrop(gpui::rgb(MARKED).into()).into_any_element()
        },
    ];
    for preset in [Preset::Adwaita, Preset::Ios13] {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = preset_resolved(preset, &ctx);
            let opacity = r.colors.disabled_opacity;
            assert!(opacity < 1.0, "precondition");
            let window = window_ground(&r).expect("a stated background");
            let fill = fill_at(r.progress_bar.fill(OFF)).expect("a stated fill");
            for (ix, draw) in draws.into_iter().enumerate() {
                let ground = if ix < 2 {
                    window
                } else {
                    gpui::rgb(MARKED).into()
                };
                let scene = drawn(cx, &r, draw, true);
                let want = laid_over(ground, fill.opacity(opacity));
                assert!(
                    scene.iter().any(|(_, c)| same(*c, want)),
                    "{preset:?} {:?}, {ix}: want {}, painted {:?}",
                    ctx.scheme,
                    hex(want),
                    shown(&scene, Kind::Quad)
                );
            }
        }
    }
}

/// The same where a decoration lies in the selection of a field disabled
/// with the focus, and where two decorations overlap: every letter and
/// every ground is dimmed once.
#[gpui::test]
fn a_disabled_fields_overlapping_decorations_are_dimmed_once(cx: &mut TestAppContext) {
    let draw: Draw = |off, window, cx| {
        let state = window.use_keyed_state("input", cx, |window, cx| {
            InputState::new(window, cx).default_value("Text")
        });
        let letters = gpui::HighlightStyle {
            color: Some(gpui::rgb(PICTURE).into()),
            ..gpui::HighlightStyle::default()
        };
        let ground = gpui::HighlightStyle {
            background_color: Some(gpui::rgb(MARKED).into()),
            ..gpui::HighlightStyle::default()
        };
        let decoration = gpui_base::input::TextDecoration::new;
        TextField::input(&state, Input::new(&state))
            .decorations(vec![decoration(0..3, letters), decoration(1..4, ground)])
            .disabled(off)
            .into_any_element()
    };
    let mut faults = Vec::new();
    for (preset, opacity) in [(Preset::Adwaita, 0.5), (Preset::Ios13, 0.3)] {
        let r = preset_resolved(preset, &ThemeContext::light());
        assert_eq!(r.input.disabled_opacity, Some(opacity));
        for select in [false, true] {
            let [on, off] = drawn_focused(cx, &r, draw, select);
            // Each colour of the enabled field, dimmed once, but the text's
            // own where the theme states another for a disabled field
            // (ios-13).
            let [text, text_off] = [NONE, OFF].map(|state| text_at(r.input.text(state)));
            // The selected letters fade with the selection's opaque fill as
            // one (ios-13; adwaita's is translucent).
            let chosen = crate::hsla(r.colors.text_selection.foreground);
            let whole = select && r.colors.text_selection.background.a >= 1.0;
            let ground = field_ground(&r, FIELD, opacity);
            for (kind, colour) in &on {
                let want = match whole && *kind == Kind::Ink && same(*colour, chosen) {
                    true => laid_over(ground, colour.opacity(opacity)),
                    false => colour.opacity(opacity),
                };
                let has = |want| off.iter().any(|(k, c)| k == kind && same(*c, want));
                let named = [PICTURE, MARKED].map(|c| Hsla::from(gpui::rgb(c)));
                if !named.iter().any(|own| same(*own, *colour))
                    && (*kind == Kind::Quad
                        || text != text_off && text.is_some_and(|c| same(c, *colour)))
                {
                    continue;
                }
                if !has(want) || has(want.opacity(opacity)) {
                    let (want, got) = (hex(want), shown(&off, *kind));
                    faults.push(format!(
                        "{preset:?}, selected {select}, {kind:?}: want {want}, painted {got:?}"
                    ));
                }
            }
        }
    }
    faults.dedup();
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// A part that can be chosen: its state then, its fill, its label, the
/// widget's opacity and the fills under the part, the lowest first, over
/// the window's background.
struct ChosenPart {
    state: WidgetState,
    fill: Look,
    label: fn(&ResolvedTheme, WidgetState) -> TextStyle,
    dim: Dim,
    under: &'static [Look],
}

/// The opacity of a widget with none of its own.
const ANY: Dim = |r| Some(r.colors.disabled_opacity);

/// The parts that can be chosen, by the case of [`CASES`] that draws one
/// chosen, and the rest by names of their own.
const CHOSEN: &[(&str, ChosenPart)] = &[
    (
        "segmented control",
        ChosenPart {
            state: SELECTED,
            fill: |r, s| fill_at(r.segmented_control.segment(s)),
            label: |r, s| r.segmented_control.label(s),
            dim: SEGMENTS,
            under: &[|r, s| fill_at(r.segmented_control.track(s))],
        },
    ),
    (
        "tab bar",
        ChosenPart {
            state: SELECTED,
            fill: |r, s| fill_at(r.tab.tab(s)),
            label: |r, s| r.tab.label(s),
            dim: ANY,
            under: &[|r, s| fill_at(r.tab.bar(s))],
        },
    ),
    (
        "breadcrumb item",
        ChosenPart {
            state: SELECTED,
            fill: |r, s| fill_at(r.breadcrumb.item(s)),
            label: |r, s| r.breadcrumb.item_label(s),
            dim: ANY,
            under: &[|r, s| fill_at(r.breadcrumb.container(s))],
        },
    ),
    (
        "list row",
        ChosenPart {
            state: SELECTED,
            fill: |r, s| fill_at(r.list.highlight(ListQuery::new(s))),
            label: |r, s| r.list.item_label(ListQuery::new(s)),
            dim: ANY,
            under: &[
                |r, s| fill_at(r.list.container(s)),
                |r, s| fill_at(r.list.row(ListQuery::new(s))),
            ],
        },
    ),
    (
        "alternate list row",
        ChosenPart {
            state: SELECTED,
            fill: |r, s| fill_at(r.list.highlight(ListQuery::new(s).alternate(true))),
            label: |r, s| r.list.item_label(ListQuery::new(s).alternate(true)),
            dim: ANY,
            under: &[
                |r, s| fill_at(r.list.container(s)),
                |r, s| fill_at(r.list.row(ListQuery::new(s).alternate(true))),
            ],
        },
    ),
    (
        "table",
        ChosenPart {
            state: SELECTED,
            fill: |r, s| fill_at(r.list.highlight(table(s))),
            label: |r, s| r.list.item_label(table(s)),
            dim: ANY,
            under: &[
                |r, s| fill_at(r.list.container(s)),
                |r, s| fill_at(r.list.row(table(s))),
            ],
        },
    ),
    (
        "drop-down row",
        ChosenPart {
            state: SELECTED,
            fill: |r, s| fill_at(r.combo_box.item(s)),
            label: |r, s| {
                let own = r.combo_box.item_label(s);
                match own.stated.is_empty() {
                    true => r.list.item_label(ListQuery::new(s)),
                    false => own,
                }
            },
            dim: ANY,
            under: &[|r, _| {
                fill_at(r.combo_box.list(NONE)).or_else(|| fill_at(r.popover.panel.clone()))
            }],
        },
    ),
    (
        "side bar",
        ChosenPart {
            state: SELECTED.union(WidgetState::UNFOCUSED_VIEW),
            fill: |r, s| fill_at(r.sidebar.item(s)),
            label: |r, s| r.sidebar.item_label(s),
            dim: ANY,
            under: &[|r, s| fill_at(r.sidebar.container(s))],
        },
    ),
    (
        "checked button",
        ChosenPart {
            state: CHECKED,
            fill: |r, s| fill_at(r.button.body(s)),
            label: |r, s| r.button.label(s),
            dim: BUTTON,
            under: &[],
        },
    ),
    (
        "checked primary button",
        ChosenPart {
            state: CHECKED,
            fill: |r, s| fill_at(r.button.body(ButtonQuery::primary().state(s))),
            label: |r, s| r.button.label(ButtonQuery::primary().state(s)),
            dim: BUTTON,
            under: &[],
        },
    ),
    (
        "checked secondary button",
        ChosenPart {
            state: CHECKED,
            fill: |r, s| fill_at(r.button.body(ButtonQuery::secondary().state(s))),
            label: |r, s| r.button.label(ButtonQuery::secondary().state(s)),
            dim: BUTTON,
            under: &[],
        },
    ),
    (
        "checked destructive button",
        ChosenPart {
            state: CHECKED,
            fill: |r, s| fill_at(r.button.body(ButtonQuery::destructive().state(s))),
            label: |r, s| r.button.label(ButtonQuery::destructive().state(s)),
            dim: BUTTON,
            under: &[],
        },
    ),
    (
        "checked outlined button",
        ChosenPart {
            state: CHECKED,
            fill: |r, s| fill_at(r.button.body(ButtonQuery::outlined().state(s))),
            label: |r, s| r.button.label(ButtonQuery::outlined().state(s)),
            dim: BUTTON,
            under: &[],
        },
    ),
    (
        "checked flat button",
        ChosenPart {
            state: CHECKED,
            fill: |r, s| fill_at(r.button.body(ButtonQuery::flat().state(s))),
            label: |r, s| r.button.label(ButtonQuery::flat().state(s)),
            dim: BUTTON,
            under: &[],
        },
    ),
    (
        "checked tool button",
        ChosenPart {
            state: CHECKED,
            fill: |r, s| fill_at(r.toolbar.button(s)),
            label: |r, s| r.toolbar.button_label(s),
            dim: BUTTON,
            under: &[],
        },
    ),
];

/// The part of the case `widget` that is chosen in its drawing.
#[cfg(feature = "gpui-fast")]
fn chosen_part(widget: &str) -> Option<&'static ChosenPart> {
    CHOSEN
        .iter()
        .find(|(name, _)| *name == widget)
        .map(|(_, part)| part)
}

impl ChosenPart {
    /// Whether nothing dims the disabled part's label at `state` under `r`
    /// but `colors.disabled_text`: with that colour changed for one no theme
    /// states, the label is in it.
    fn undimmed(&self, r: &ResolvedTheme, state: WidgetState) -> bool {
        let told = native_theme::Color::rgb(0.01, 0.02, 0.03);
        let mut other = r.clone();
        other.colors.disabled_text = told;
        let dim = crate::widgets::dim::Dim::by(&other, (self.dim)(r));
        dim.label(state | OFF, |s| (self.label)(r, s)).color == told
    }

    /// The contrast `colors.disabled_text` has on the disabled part's fill
    /// at `state`, and what it has on the unchosen one's ground.
    fn contrasts(&self, r: &ResolvedTheme, state: WidgetState) -> [f32; 2] {
        let window = window_ground(r).expect("precondition: a window's background");
        let fills = self.under.iter().map(|under| under(r, OFF));
        let over = |ground, fill: Option<Hsla>| fill.map_or(ground, |fill| laid_over(ground, fill));
        let ground = fills.fold(window, over);
        [state, state.difference(SELECTED | CHECKED)].map(|state| {
            read_on(
                crate::hsla(r.colors.disabled_text),
                over(ground, (self.fill)(r, state | OFF)),
            )
        })
    }

    /// Whether the disabled part keeps its selected label under `r`.
    #[cfg(feature = "gpui-fast")]
    fn keeps(&self, r: &ResolvedTheme) -> bool {
        keeps(self.contrasts(r, self.state))
    }
}

/// The contrast ratio of `text` over the opaque `ground`.
fn read_on(text: Hsla, ground: Hsla) -> f32 {
    crate::derive::contrast_ratio(laid_over(ground, text), ground)
}

/// Whether a chosen part whose disabled text has the contrast `on` on its
/// fill and `resting` on the unchosen one's ground keeps its own label: it
/// could hardly be read there.
#[cfg(feature = "gpui-fast")]
fn keeps([on, resting]: [f32; 2]) -> bool {
    on < 2.0 && on < 0.9 * resting
}

/// Whether the contrasts `on` and `resting` of [`keeps`] stand near one of
/// its two limits while the other leaves the choice to it.
fn near([on, resting]: [f32; 2]) -> bool {
    let share = on / resting;
    (on < 2.0 && share > 0.88 && share < 0.95) || (share < 0.9 && on > 1.8 && on < 2.2)
}

/// Under every preset, for every part that can be chosen, the disabled text
/// is clearly readable on the chosen fill or clearly not, so that the two
/// limits of [`crate::widgets::dim`]'s rule (a contrast of 2, nine tenths
/// of the resting ground's) are tolerances and decide no look ([`near`]):
/// where its contrast is under 2 its share of the resting one is at least
/// 0.95 or at most 0.88, and where that share is under 0.9 the contrast is
/// at most 1.8 or at least 2.2. A stock side bar is not among them: no
/// preset leaves the side bar to gpui-component.
#[test]
fn the_disabled_text_is_read_on_a_chosen_fill_or_clearly_not() {
    let mut table = Vec::new();
    let mut between = Vec::new();
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = preset_resolved(preset, &ctx);
            for (name, part) in CHOSEN {
                for state in [NONE, WidgetState::UNFOCUSED_VIEW] {
                    let state = part.state.difference(WidgetState::UNFOCUSED_VIEW) | state;
                    if !part.undimmed(&r, state) {
                        continue;
                    }
                    let [on, resting] = part.contrasts(&r, state);
                    let share = on / resting;
                    let line = format!(
                        "{preset:?} {:?} | {name} | {state:?} | {on:.3} | {resting:.3} | {share:.3}",
                        ctx.scheme
                    );
                    if near([on, resting]) {
                        between.push(line.clone());
                    }
                    table.push(line);
                }
            }
        }
    }
    println!("{}", table.join("\n"));
    assert!(!table.is_empty(), "precondition: a preset dims by a colour");
    assert!(between.is_empty(), "{}", between.join("\n"));
}

/// Under every preset where nothing but `colors.disabled_text` dims the
/// label of a disabled chosen part: it has that colour, or the part would
/// look enabled (windows-11's tab, material-3's segment), and keeps its own
/// only where that colour could hardly be read on its fill (the macOS
/// presets' accent fills).
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_disabled_chosen_part_takes_the_disabled_text_where_it_is_read(cx: &mut TestAppContext) {
    let mut faults = Vec::new();
    let mut seen = Vec::new();
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let mut r = preset_resolved(preset, &ctx);
            r.typography.line_height_multiplier = 1.5;
            for case in CASES {
                let Some(part) = chosen_part(case.widget) else {
                    continue;
                };
                let Some(label) = text_at((part.label)(&r, part.state)) else {
                    continue;
                };
                // The breadcrumb's bar is enabled, and so its arrows, in the
                // colour of its labels at rest: the last label's too in
                // kde-breeze and macOS, which tells nothing of that label.
                let bar = case.widget == "breadcrumb item";
                let arrows = bar
                    && r.marks.arrow.is_some()
                    && text_at((part.label)(&r, NONE)) == Some(label);
                // A path whose letters have no stated font is
                // gpui-component's own.
                let stock = crate::label_font_unmapped(&(part.label)(&r, part.state), "").is_some();
                if bar && stock || !part.undimmed(&r, part.state) {
                    continue;
                }
                let own = part.keeps(&r);
                seen.push((own, case.widget));
                let what = format!("{preset:?} {:?}, {}", ctx.scheme, case.widget);
                let ink = shown(&drawn(cx, &r, case.draw, true), Kind::Ink);
                let kept = ink.contains(&hex(label));
                let off = ink.contains(&hex(crate::hsla(r.colors.disabled_text)));
                if (kept != own && !arrows) || !(own || off) {
                    faults.push(format!("{what}: {} kept {kept}: {ink:?}", hex(label)));
                }
            }
        }
    }
    seen.sort_unstable();
    seen.dedup();
    let want = [
        (false, "segmented control"),
        (false, "side bar"),
        (false, "tab bar"),
        (true, "segmented control"),
        (true, "side bar"),
        (true, "tab bar"),
    ];
    assert!(
        want.iter().all(|w| seen.contains(w)),
        "precondition: {seen:?}"
    );
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// Under every preset each letter, mark and arrow of a disabled widget is
/// told from the enabled one's: by the theme's rule for `DISABLED`, by its
/// opacity, or where it states neither (material-3, windows-11, macos) by
/// `colors.disabled_text`, but for a chosen part's label on whose fill that
/// could hardly be read
/// (`a_disabled_chosen_part_takes_the_disabled_text_where_it_is_read`), and
/// for windows-11's on the accent in light, white enabled and disabled, where
/// the fill tells (windows.md X11, `TextOnAccentFillColorDisabled`).
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn no_disabled_widget_is_lettered_as_the_enabled_one(cx: &mut TestAppContext) {
    let mut faults = Vec::new();
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let mut r = preset_resolved(preset, &ctx);
            r.typography.line_height_multiplier = 1.5;
            for case in CASES {
                let white = preset == Preset::Windows11
                    && !r.is_dark()
                    && ["checked button", "primary button"].contains(&case.widget);
                if white {
                    let [on, off] = [NONE, OFF].map(|state| match case.widget {
                        "primary button" => PRIMARY_BODY(&r, state),
                        _ => PLAIN_BODY(&r, CHECKED | state),
                    });
                    assert_ne!(on, off, "{}: no fill tells it", case.widget);
                    continue;
                }
                // Its bar is enabled, and so its arrows, in the labels'
                // colour: the labels alone, each of three letters.
                let bar = case.widget == "breadcrumb item";
                let inks = case.parts.iter().filter(|part| part.kind == Kind::Ink);
                let inks: Vec<Colours> = inks.filter_map(|part| part.colours(&r)).collect();
                // What a disabled part of an enabled widget (a page bar's
                // arrow at its first page) or a placeholder has already.
                let dimmed: Vec<Hsla> = inks
                    .iter()
                    .filter(|c| !same(c.on, c.off))
                    .map(|c| c.off)
                    .chain([crate::hsla(r.colors.disabled_text)])
                    .collect();
                let [on, off] = [false, true].map(|off| {
                    let scene = drawn(cx, &r, case.draw, off).into_iter();
                    let inks = scene.filter(|(kind, _)| *kind == Kind::Ink);
                    inks.map(|(_, colour)| colour).collect::<Vec<_>>()
                });
                let among = |colours: &[Hsla], c: Hsla| colours.iter().any(|x| same(*x, c));
                let count =
                    |colours: &[Hsla], c: Hsla| colours.iter().filter(|x| same(**x, c)).count();
                let labels: Vec<Hsla> = inks.iter().map(|c| c.on).collect();
                let lettered = |c: Hsla| count(&off, c) + 3 * count(&labels, c) > count(&on, c);
                // A chosen part keeps its label where the disabled text could
                // hardly be read; the other labels beside it are told still.
                let alone = case.widget == "list row";
                let on_fill = chosen_part(case.widget)
                    .filter(|chosen| chosen.keeps(&r))
                    .filter(|_| alone || off.iter().any(|c| among(&dimmed, *c)))
                    .and_then(|chosen| text_at((chosen.label)(&r, chosen.state)));
                let mut kept: Vec<String> = on
                    .iter()
                    .filter(|on| among(&off, **on) && !among(&dimmed, **on))
                    .filter(|on| !bar || among(&labels, **on) && lettered(**on))
                    .filter(|on| !on_fill.is_some_and(|label| same(label, **on)))
                    .map(|on| hex(*on))
                    .collect();
                kept.sort();
                kept.dedup();
                if on.is_empty() != off.is_empty() || !kept.is_empty() {
                    let (widget, scheme) = (case.widget, ctx.scheme);
                    faults.push(format!("{preset:?} {scheme:?}, {widget}: {kept:?} kept"));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// The marks drawn beside a label: an icon's look and its label's.
type MarkLook = (
    &'static str,
    fn(&ResolvedTheme, WidgetState) -> IconStyle,
    fn(&ResolvedTheme, WidgetState) -> TextStyle,
);

const MARKS: &[MarkLook] = &[
    (
        "expander's arrow",
        |r, s| r.expander.arrow(s),
        |r, s| r.expander.header_label(s),
    ),
    (
        "drop-down's arrow",
        |r, s| r.combo_box.chevron(s),
        |r, s| r.combo_box.label(s),
    ),
    (
        "editable drop-down's arrow",
        |r, s| r.combo_box.edit_chevron(s),
        |r, s| r.input.text(s),
    ),
    (
        "number field's arrows",
        |r, s| r.input.step_arrow(s),
        |r, s| r.input.text(s),
    ),
    (
        "submenu's arrow",
        |r, s| r.menu.submenu_arrow(s),
        |r, s| r.menu.item_label(s),
    ),
    (
        "menu row's icon",
        |r, s| r.menu.icon(s),
        |r, s| r.menu.item_label(s),
    ),
    (
        "sort arrow",
        |r, s| r.list.sort_arrow(table(s)),
        |r, s| r.list.header_label(table(s)),
    ),
    (
        "list row's icon",
        |r, s| r.list.item_icon(ListQuery::new(s)),
        |r, s| r.list.item_label(ListQuery::new(s)),
    ),
    (
        "side bar item's icon",
        |r, s| r.sidebar.item_icon(s),
        |r, s| r.sidebar.item_label(s),
    ),
    (
        "button's icon",
        |r, s| r.button.icon(s),
        |r, s| r.button.label(s),
    ),
];

/// Under every preset that dims by no opacity a mark in a colour the theme
/// states no disabled look for has its disabled label's colour as that is
/// drawn, at rest and under the pointer, and one it states a look for has
/// that; an expander's arrow in gpui-component's glyph too.
#[test]
fn a_mark_with_no_disabled_look_takes_its_disabled_labels_colour() {
    use crate::widgets::dim::Dim as Dimmed;
    let (mut faults, mut taken) = (Vec::new(), Vec::new());
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = preset_resolved(preset, &ctx);
            if r.colors.disabled_opacity < 1.0 {
                continue;
            }
            for (name, icon, text) in MARKS {
                let what = format!("{preset:?} {:?}, {name}", ctx.scheme);
                let own = [NONE, OFF].map(|s| icon(&r, s));
                if !own.iter().all(|i| i.stated.contains(IconStated::COLOR)) {
                    continue;
                }
                let [on, off] = own.each_ref().map(crate::icon_color);
                let ruled = own[1].from_state.contains(IconStated::COLOR) || on != off;
                for state in [OFF, OFF | WidgetState::HOVER] {
                    let dim = Dimmed::of(&r);
                    let drawn = dim.icon_beside(state, |s| icon(&r, s), |s| text(&r, s));
                    let label = dim.text(state, |s| text(&r, s)).color;
                    let want = if ruled {
                        crate::icon_color(&icon(&r, state))
                    } else {
                        crate::hsla(label)
                    };
                    let got = crate::icon_color(&drawn);
                    if !same(got, want) {
                        faults.push(format!("{what}: want {}, got {}", hex(want), hex(got)));
                    }
                }
                if !ruled {
                    taken.push(what);
                }
            }
            let look = crate::widgets::ExpanderLook::at(&r, OFF).expect("a look");
            let arrow = r.expander.arrow(OFF).from_state;
            let kept = icon_at(r.expander.arrow(NONE)) != icon_at(r.expander.arrow(OFF));
            if !arrow.contains(IconStated::COLOR) && !kept && look.arrow.is_some() {
                let arrows = [look.arrow, look.arrow_hovered.or(look.arrow)];
                if arrows != [look.text; 2] {
                    let shown = arrows.map(|a| a.map(hex));
                    let (at, text) = (ctx.scheme, look.text.map(hex));
                    faults.push(format!(
                        "{preset:?} {at:?}, expander: {shown:?} by {text:?}"
                    ));
                }
            }
        }
    }
    let arrow = taken.iter().any(|what| what.ends_with("expander's arrow"));
    assert!(arrow, "precondition: no preset leaves the arrow unruled");
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// The same drawn: under such a preset given a mark for its arrows, which a
/// scene shows where it shows no svg, no arrow of a disabled widget is as an
/// enabled one's.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn no_disabled_arrow_is_as_dark_as_an_enabled_one(cx: &mut TestAppContext) {
    use native_theme::{ComboBoxRule, ExpanderRule, IconPatch, InputRule, ListRule, ThemePatch};
    let kde = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let shape = || IconPatch::new().size(9.0).stroke_width(Some(1.5));
    let patch = ThemePatch::new()
        .combo_box(ComboBoxRule::new().chevron(shape()).edit_chevron(shape()))
        .expander(ExpanderRule::new().arrow(shape()))
        .input(InputRule::new().step_arrow(shape()))
        .list(ListRule::new().sort_arrow(shape()));
    let sorted: Draw = |off, _, cx| {
        let parts = TableParts::of(cx, gpui_component::Size::Medium).disabled(off);
        let head = parts.header(div().id("head").flex().h(px(30.)));
        let cell = parts.head_cell(0, "");
        let cell = cell.sorted(Some(gpui_component::table::ColumnSort::Ascending));
        head.child(div().w(px(90.)).child(cell)).into_any_element()
    };
    let drawn_alone: [(&str, Draw); 3] = [
        ("sort arrow", sorted),
        ("expander", |off, _, _| {
            Expander::new("e")
                .disabled(off)
                .item(ExpanderItem::new(""))
                .into_any_element()
        }),
        ("editable drop-down", |off, window, cx| {
            let state = window.use_keyed_state("choices", cx, |window, cx| {
                DropDownState::new(
                    SearchableVec::new(Vec::<SharedString>::new()),
                    Vec::new(),
                    window,
                    cx,
                )
            });
            let input = window.use_keyed_state("typed", cx, InputState::new);
            EditableDropDown::new(&state, &input)
                .disabled(off)
                .into_any_element()
        }),
    ];
    let mut faults = Vec::new();
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let mut r = preset_resolved(preset, &ctx);
            if r.colors.disabled_opacity < 1.0 || r.marks.arrow.is_some() {
                continue;
            }
            r.marks.arrow = kde.marks.arrow.clone();
            r.list.ascending_arrow_up = kde.list.ascending_arrow_up;
            r.apply_patch(&patch);
            for (what, draw) in drawn_alone {
                let [on, off] =
                    [false, true].map(|off| shown(&drawn(cx, &r, draw, off), Kind::Ink));
                if on.is_empty() || off.is_empty() || on.iter().any(|c| off.contains(c)) {
                    let at = ctx.scheme;
                    faults.push(format!(
                        "{preset:?} {at:?}, {what}: {on:?}, disabled {off:?}"
                    ));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// GN-89.31, under adwaita: a step's arrow is at the button's own opacity at
/// its bound, and at that with the field's over it in a disabled field, a
/// picture of colours of its own too. Were the stated opacity the arrow's
/// final look, the disabled field's would be as the bound's. A colour of its
/// own at `DISABLED` stays final.
#[test]
fn a_disabled_fields_opacity_lies_over_its_step_buttons_own() {
    use crate::widgets::{dim::Dim as Dimmed, text_field::bound_inks};
    use native_theme::{Color, IconPatch, InputRule, ThemePatch};
    let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let dim = r.input.disabled_opacity.expect("the field's opacity");
    let (on, off) = (r.input.step_arrow(NONE), r.input.step_arrow(OFF));
    assert!(off.stated.contains(IconStated::OPACITY), "precondition");
    assert!(
        off.color == on.color && off.opacity < 1.0 && dim < 1.0,
        "precondition"
    );
    let ink = crate::hsla(on.color);
    let inks_are = |r: &ResolvedTheme, state, want: [Hsla; 2]| {
        let got = bound_inks(r, state).map(|c| c.expect("a colour"));
        assert!(
            same(got[0], want[0]) && same(got[1], want[1]),
            "{state:?}: {:?}, want {:?}",
            got.map(hex),
            want.map(hex)
        );
    };
    let bound = ink.opacity(off.opacity);
    inks_are(&r, NONE, [ink, bound]);
    inks_are(&r, OFF, [bound.opacity(dim); 2]);
    let field = Dimmed::by(&r, Some(dim)).over_fades();
    let picture = field.own_colours(OFF, |s| r.input.step_arrow(s)).opacity;
    let picture = picture.expect("a picture's opacity");
    assert!(
        (picture - off.opacity * dim).abs() < 1e-6,
        "picture {picture}"
    );
    // A part of the button, its opacity its own, is faded as well.
    let part = |state: WidgetState| {
        let mut part = r.input.field(NONE);
        if state.contains(OFF) {
            part.opacity = off.opacity;
        }
        part
    };
    let fill = |dim: Dimmed| fill_at(dim.part(OFF, part)).expect("a fill");
    let [stated, faded] = [Dimmed::by(&r, Some(dim)), field].map(fill);
    assert!(same(faded, stated.opacity(dim)), "{}", hex(faded));
    let own = Color::from_srgb8(0x12, 0x34, 0x56, 0xff);
    let rule = InputRule::new()
        .states(OFF)
        .step_arrow(IconPatch::new().color(own));
    r.apply_patch(&ThemePatch::new().input(rule));
    let own = crate::hsla(own).opacity(off.opacity);
    inks_are(&r, OFF, [own; 2]);
}

/// Under a theme that dims by no opacity (material-3), a label colour a rule
/// states for `DISABLED` with another state is the theme's own and stays; a
/// colour of another state's rule that leaves `DISABLED` out gives the
/// resting one again, which is no disabled look, and so does no rule.
#[test]
fn a_label_ruled_with_disabled_and_another_state_is_the_themes() {
    use native_theme::{Color, SidebarRule, TextPatch, TextStated, ThemePatch};
    let mut r = preset_resolved(Preset::Material3, &ThemeContext::light());
    let own = Color::from_srgb8(0x12, 0x34, 0x56, 0xff);
    let lit = Color::from_srgb8(0x65, 0x43, 0x21, 0xff);
    let label = |r: &ResolvedTheme, state: WidgetState| {
        let dim = crate::widgets::dim::Dim::of(r);
        dim.label(state, |s| r.sidebar.item_label(s)).color
    };
    let fallback = r.colors.disabled_text;
    let stated = r.sidebar.item_label(OFF).from_state;
    assert!(!stated.contains(TextStated::COLOR), "precondition");
    assert_eq!(label(&r, SELECTED | OFF), fallback, "no rule");
    let ruled = SidebarRule::new()
        .states(SELECTED | OFF)
        .item_label(TextPatch::new().color(own));
    let hovered = SidebarRule::new()
        .states(WidgetState::HOVER)
        .not_states(OFF)
        .item_label(TextPatch::new().color(lit));
    r.apply_patch(&ThemePatch::new().sidebar(ruled).sidebar(hovered));
    assert_eq!(label(&r, SELECTED | OFF), own, "the theme's rule");
    assert_eq!(label(&r, OFF), fallback, "disabled alone");
    assert_eq!(label(&r, WidgetState::HOVER), lit, "precondition");
    assert_eq!(label(&r, WidgetState::HOVER | OFF), fallback, "at rest");
}

/// The chosen row of a disabled side bar that is gpui-component's own keeps
/// the letters of its accent, faded with it as one, not `muted_foreground`;
/// under a theme that fades nothing, only where `colors.disabled_text` could
/// hardly be read on the accent.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_disabled_stock_side_bars_chosen_row_keeps_its_accents_letters(cx: &mut TestAppContext) {
    use gpui_component::ActiveTheme as _;
    let draw: Draw = |off, _, _| {
        let side = Sidebar::new("side")
            .disabled(off)
            .item(SidebarItem::new("One").selected(true));
        div().h(px(200.)).child(side).into_any_element()
    };
    let mut fading = 0;
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = with_a_stock_side_bar(preset_resolved(preset, &ctx));
            let opacity = r.colors.disabled_opacity;
            fading += usize::from(opacity < 1.0);
            let window =
                window_with_preset_resolved(cx, &r, Box::new(|_, _| div().into_any_element()));
            let (accent, fill, panel, faded) = window.update(|_, cx| {
                let t = cx.theme();
                let panel = laid_over(t.background, t.sidebar);
                let fill = laid_over(panel, t.sidebar_accent);
                let accent = t.sidebar_accent_foreground;
                let faded = accent.opacity(opacity);
                let faded = match t.sidebar_accent.a >= 1.0 {
                    true => laid_over(laid_over(t.background, t.sidebar.opacity(opacity)), faded),
                    false => faded,
                };
                (accent, fill, panel, faded)
            });
            let off = crate::hsla(r.colors.disabled_text);
            let contrasts = [read_on(off, fill), read_on(off, panel)];
            let want = if opacity < 1.0 {
                faded
            } else if keeps(contrasts) {
                accent
            } else {
                off
            };
            let ink = shown(&drawn(cx, &r, draw, true), Kind::Ink);
            assert_eq!(ink, [hex(want)], "{preset:?} {:?}", ctx.scheme);
        }
    }
    assert!(fading > 0, "precondition: a theme fades by an opacity");
}

/// Where the side bar is gpui-component's own its disabled row is lettered
/// in `colors.window.foreground_muted`, as gpui-component letters it, and
/// under a theme that fades nothing (windows-11, macos, material-3) in
/// `colors.disabled_text`: material-3's enabled row has the muted colour.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_disabled_stock_side_bar_has_muted_letters(cx: &mut TestAppContext) {
    let draw: Draw = |off, _, _| {
        let side = Sidebar::new("side")
            .disabled(off)
            .item(SidebarItem::new("Two"));
        div().h(px(200.)).child(side).into_any_element()
    };
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = with_a_stock_side_bar(preset_resolved(preset, &ctx));
            let muted = r.colors.window.foreground_muted.map(crate::hsla);
            let mut muted = muted.expect("every preset states the muted text");
            if r.colors.disabled_opacity >= 1.0 {
                muted = crate::hsla(r.colors.disabled_text);
            }
            let scene = drawn(cx, &r, draw, true);
            let ink = shown(&scene, Kind::Ink);
            assert_eq!(ink, [hex(muted)], "{preset:?} {:?}", ctx.scheme);
        }
    }
}

/// kde-breeze's stated disabled colours as they were measured: a
/// placeholder (kde-more.md K896), and a button's icon at half its grey
/// (K224).
#[gpui::test]
fn kdes_disabled_placeholder_and_icon_are_the_measured_ones(cx: &mut TestAppContext) {
    let themes = [
        (ThemeContext::light(), 0xc2c8ce, 37.0),
        (ThemeContext::dark(), 0x42464a, 252.0),
    ];
    for (ctx, placeholder, grey) in themes {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let grey = grey / 255.0;
        let grey: Hsla = gpui::Rgba {
            r: grey,
            g: grey,
            b: grey,
            a: 0.5,
        }
        .into();
        let icon = drawn(
            cx,
            &r,
            |off, _, _| {
                Button::new("b")
                    .icon(disabled_icons::ink())
                    .disabled(off)
                    .into_any_element()
            },
            true,
        );
        let icon_painted = icon.iter().any(|(_, c)| same(*c, grey));
        assert!(icon_painted, "{:?}: the icon", ctx.scheme);
        if read(Kind::Ink) {
            let field = drawn(
                cx,
                &r,
                |off, window, cx| text_input(off, "", window, cx),
                true,
            );
            let want: Hsla = gpui::rgb(placeholder).into();
            let letters: Vec<Hsla> = field
                .iter()
                .filter(|(kind, _)| *kind == Kind::Ink)
                .map(|(_, c)| *c)
                .collect();
            let all = letters.iter().all(|c| same(*c, want));
            assert!(all && !letters.is_empty(), "{:?}: {letters:?}", ctx.scheme);
        }
    }
}

/// A disabled notebook's scroll arrows are drawn at the 0.3 adwaita states
/// for them (gnome-black-box.md GN-77), at no other opacity on top.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_disabled_notebooks_arrows_keep_their_own_opacity(cx: &mut TestAppContext) {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = preset_resolved(Preset::Adwaita, &ctx);
        let arrow = r.tab.scroll_arrow(NONE);
        let Some(ink) = icon_at(arrow) else {
            panic!("precondition: adwaita states the arrow's colour");
        };
        let scene = drawn(cx, &r, |off, _, _| tabs(off, 12, 200.), true);
        let at = |opacity: f32| {
            let want = ink.opacity(opacity);
            scene
                .iter()
                .any(|(kind, c)| *kind == Kind::Ink && same(*c, want))
        };
        assert!(at(0.3), "{:?}: the arrows at 0.3", ctx.scheme);
        assert!(!at(0.15), "{:?}: dimmed twice", ctx.scheme);
    }
}
