//! The icon of a disabled button or row, given as an element of the
//! application's: dimmed once (kde-more.md K224).

use native_theme::{ButtonQuery, ButtonVariant, IconStyle, ListQuery, ResolvedTheme};

use super::scene_read::scene_quads;
use super::*;
use crate::widgets::{Button, ListRow, Sidebar, SidebarItem};

const OFF: WidgetState = WidgetState::DISABLED;

/// An icon of one colour given as an element: its square in the text colour
/// it is laid in, as an `Icon` in a box of the application's is.
pub(super) fn ink() -> AnyElement {
    gpui::canvas(
        |_, _, _| {},
        |bounds, (), window, _| {
            let colour = window.text_style().color;
            window.paint_quad(gpui::fill(bounds, colour));
        },
    )
    .size_full()
    .into_any_element()
}

/// What [`ink`] is painted in inside the box `name`, every opacity round it
/// counted.
pub(super) fn inked_in(cx: &mut VisualTestContext, name: &'static str) -> gpui::Hsla {
    let place = bounds(cx, name);
    let painted = cx.update(|window, _| {
        let place = place.scale(window.scale_factor());
        scene_quads(window)
            .into_iter()
            .rfind(|q| place.contains(&q.bounds.center()))
            .and_then(|q| q.background.as_solid())
    });
    painted.unwrap_or_else(|| panic!("{name}: no icon is painted"))
}

/// A disabled control whose icon is [`ink`]: its name, the control, the
/// theme's icon in it, and the debug selector of the icon's box.
struct Control {
    what: &'static str,
    drawn: fn() -> AnyElement,
    icon: fn(&ResolvedTheme) -> IconStyle,
    place: &'static str,
}

const BUTTONS: [Control; 3] = [
    Control {
        what: "push",
        drawn: || {
            let button = Button::new("b").icon(ink()).label("Save");
            button.disabled(true).into_any_element()
        },
        icon: |r| r.button.icon(OFF),
        place: "b-icon",
    },
    Control {
        what: "flat",
        drawn: || {
            let button = Button::new("b").variant(ButtonVariant::Flat).icon(ink());
            button.disabled(true).into_any_element()
        },
        icon: |r| r.button.icon(ButtonQuery::flat().state(OFF)),
        place: "b-icon",
    },
    Control {
        what: "tool",
        drawn: || {
            let button = Button::new("b").toolbar().icon(ink());
            button.disabled(true).into_any_element()
        },
        icon: |r| r.toolbar.button_icon(OFF),
        place: "b-icon",
    },
];

const LIST_ROWS: [Control; 2] = [
    Control {
        what: "list row",
        drawn: || {
            let row = ListRow::new("row").icon(ink()).child("One");
            row.disabled(true).into_any_element()
        },
        icon: |r| r.list.item_icon(ListQuery::new(OFF)),
        place: "native-list-row-icon",
    },
    Control {
        what: "disabled view's row",
        drawn: || {
            let row = ListRow::new("row").icon(ink()).child("One");
            row.view_disabled(true).into_any_element()
        },
        icon: |r| r.list.item_icon(ListQuery::new(OFF)),
        place: "native-list-row-icon",
    },
];

const SIDEBAR_ROW: Control = Control {
    what: "sidebar row",
    drawn: || {
        let item = SidebarItem::new("One").icon(ink());
        let side = Sidebar::new("side").disabled(true).item(item);
        div().h(px(200.)).child(side).into_any_element()
    },
    icon: |r| r.sidebar.item_icon(OFF),
    place: "native-sidebar-icon-0",
};

/// `control`'s icon under `r` is painted in `want`, to a step of 8 bits.
fn check(
    cx: &mut TestAppContext,
    r: &ResolvedTheme,
    control: &Control,
    want: gpui::Hsla,
    under: &str,
) {
    let drawn = control.drawn;
    let cx = window_with_preset_resolved(
        cx,
        r,
        Box::new(move |_, _| div().w(px(200.)).child(drawn()).into_any_element()),
    );
    redraw(cx);
    let (got, want) = (inked_in(cx, control.place).to_rgb(), want.to_rgb());
    let same = [
        (got.r, want.r),
        (got.g, want.g),
        (got.b, want.b),
        (got.a, want.a),
    ]
    .iter()
    .all(|(a, b)| (a - b).abs() <= 1.0 / 255.0);
    assert!(same, "{under}, {}: {got:?}, want {want:?}", control.what);
}

/// Every disabled button's and row's icon given as an element is dimmed
/// once: under kde-breeze, which states it in its grey at half its alpha
/// (kde-more.md K224), drawn so and at no other opacity; under ios-13, which
/// states none and dims a picture in a row by `colors.disabled_opacity`, in
/// the enabled row's ink at that.
#[gpui::test]
fn a_disabled_controls_icon_given_as_an_element_is_dimmed_once(cx: &mut TestAppContext) {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let under = format!("kde-breeze {:?}", ctx.scheme);
        for control in BUTTONS.iter().chain(&LIST_ROWS).chain([&SIDEBAR_ROW]) {
            let icon = (control.icon)(&r);
            assert_eq!(icon.opacity, 0.5, "precondition: {}", control.what);
            let want = crate::icon_color(&icon);
            check(&mut cx.clone(), &r, control, want, &under);
        }
        let r = preset_resolved(Preset::Ios13, &ctx);
        let under = format!("ios-13 {:?}", ctx.scheme);
        let dim = r.colors.disabled_opacity;
        let Some(label) = crate::text_color_of(&r.list.item_label(ListQuery::default())) else {
            panic!("precondition: ios-13 states a row's label colour");
        };
        for control in &LIST_ROWS {
            check(&mut cx.clone(), &r, control, label.opacity(dim), &under);
        }
    }
}
