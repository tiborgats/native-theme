//! The Preferences sheet's "Right to left" switch, and the showcase laid out
//! from right to left (backlog 5328). Every other test that asserts a side
//! runs left to right, the direction the showcase starts in.

use super::*;

use crate::PREF_RIGHT_TO_LEFT;
use gpui_base::LayoutDirection;

/// Lay the showcase out in `direction`, as the switch does, and draw the
/// frames that show it.
fn turn(cx: &mut VisualTestContext, showcase: &Entity<Showcase>, direction: LayoutDirection) {
    let ui = read(cx, showcase, |this, _| this.info_ui.clone());
    cx.update(|_window, cx| crate::demo::set_layout_direction(&ui, cx, direction));
    cx.run_until_parked();
    draw(cx);
    cx.run_until_parked();
    draw(cx);
}

/// The direction gpui-base lays out in, and the one the installed theme was
/// resolved for.
fn directions(
    cx: &mut VisualTestContext,
    showcase: &Entity<Showcase>,
) -> (LayoutDirection, Option<native_theme::Direction>) {
    read(cx, showcase, |_, cx| {
        (
            LayoutDirection::global(cx),
            crate::support::resolved(cx).map(|r| r.context.direction),
        )
    })
}

/// The switch turns both directions, gpui-base's global and the installed
/// theme's, and turns both back. Without `set_layout_direction` the click
/// changes neither; without the global read in `Showcase::try_install` the
/// theme stays resolved for left to right.
#[gpui::test]
fn the_switch_turns_the_toolkits_and_the_themes_direction(cx: &mut TestAppContext) {
    use native_theme::Direction;
    let (showcase, _root, mut cx) = open(cx, TALL_WINDOW);
    without_motion(&mut cx);
    use_preset(&mut cx, &showcase, "kde-breeze");
    assert_eq!(
        directions(&mut cx, &showcase),
        (LayoutDirection::Ltr, Some(Direction::Ltr)),
        "the showcase does not start left to right"
    );
    press(&mut cx, "secondary-,");
    for expected in [
        (LayoutDirection::Rtl, Some(Direction::Rtl)),
        (LayoutDirection::Ltr, Some(Direction::Ltr)),
    ] {
        click(&mut cx, PREF_RIGHT_TO_LEFT);
        assert_eq!(directions(&mut cx, &showcase), expected, "after a click");
    }
}

/// An element `page` starts a row or a column with, narrower than half the
/// page.
fn starts(page: Page) -> &'static str {
    match page {
        Page::Basic => "basic-button",
        Page::Buttons => BUTTONS_PRIMARY,
        Page::Inputs => PROBE_RATING,
        Page::Data => LIST_DEMO,
        Page::Feedback => "feedback-progress-upload-label",
        Page::Typography => "typography-label-masked-caption",
        Page::Layout => LAYOUT_BREADCRUMB,
        Page::Overlays => PROBE_ALERT_DIALOG,
        Page::Charts => CHARTS_PIE_CHART,
        Page::Icons => IconSizeContext::Toolbar.cell(),
        Page::ThemeMap => "theme-map-swatch-background",
    }
}

/// Every page lays out in both directions, the element it starts a row or a
/// column with ([`starts`]) left of the page's middle from left to right and
/// right of it from right to left: on a page left unturned it stays at the
/// left. And the texts a column starts with stand at the edge the direction
/// says: the Typography page's headings, which are as wide as their texts,
/// share their left edge or their right one. Without
/// `NativeStyled::self_start_dir` they share the left one in both.
#[gpui::test]
fn every_page_lays_out_in_both_directions(cx: &mut TestAppContext) {
    let (showcase, _root, mut cx) = open(cx, TALL_WINDOW);
    without_motion(&mut cx);
    use_preset(&mut cx, &showcase, "kde-breeze");
    for direction in [LayoutDirection::Rtl, LayoutDirection::Ltr] {
        turn(&mut cx, &showcase, direction);
        for page in Page::ALL {
            show(&mut cx, &showcase, page);
            let root = bounds_of(&mut cx, PAGE_ROOT);
            assert!(
                root.size.width > px(0.) && root.size.height > px(0.),
                "{direction:?}, {page:?}: the page root laid out at {root:?}"
            );
            let first = bounds_of(&mut cx, starts(page));
            let at_start = if direction.is_rtl() {
                first.left() > root.center().x
            } else {
                first.right() < root.center().x
            };
            assert!(
                at_start,
                "{direction:?}, {page:?}: {} at {first:?} is not in the half the page at \
                 {root:?} starts with",
                starts(page)
            );
        }
        show(&mut cx, &showcase, Page::Typography);
        let [label, link] = ["typography-heading-label", "typography-heading-link"]
            .map(|heading| bounds_of(&mut cx, heading));
        let (left, right) = (label.left() - link.left(), label.right() - link.right());
        let (shared, apart) = if direction.is_rtl() {
            (right, left)
        } else {
            (left, right)
        };
        assert!(
            shared.abs() <= px(1.) && apart.abs() > px(1.),
            "{direction:?}: the headings at {label:?} and {link:?} do not start at one edge"
        );
    }
}

/// Of each kind of row the showcase lays out, one: its first child stands
/// left of its second from left to right, and right of it from right to
/// left. Without the rows' `flex_row_dir` the first stands left in both.
#[gpui::test]
fn a_row_of_each_kind_starts_where_the_direction_says(cx: &mut TestAppContext) {
    // (what, the page, the first child, the second).
    let rows: [(&str, Page, &'static str, &'static str); 9] = [
        (
            "the window's body",
            Page::Basic,
            CHROME_SIDE_PANEL,
            CONTENT_PANEL,
        ),
        (
            "the toolbar",
            Page::Basic,
            CHROME_TOOLBAR_PALETTE,
            CHROME_TOOLBAR_PREFERENCES,
        ),
        (
            "the status bar",
            Page::Basic,
            CHROME_SIDE_PANEL_TOGGLE,
            STATUS_MIDDLE,
        ),
        (
            "the status bar's first region",
            Page::Basic,
            CHROME_SIDE_PANEL_TOGGLE,
            STATUS_ENVIRONMENT,
        ),
        (
            "a row of a page",
            Page::Basic,
            "basic-button-disabled",
            "basic-button-tooltip",
        ),
        (
            "a page's wrapping row",
            Page::Buttons,
            BUTTONS_PRIMARY,
            BUTTONS_DANGER,
        ),
        (
            "a row spread over its box",
            Page::Feedback,
            "feedback-progress-upload-label",
            "feedback-progress-upload-value",
        ),
        (
            "a control and its value",
            Page::Inputs,
            PROBE_RATING,
            "inputs-rating-value",
        ),
        (
            "a caption and its text",
            Page::Typography,
            "typography-label-masked-caption",
            "typography-label-masked",
        ),
    ];
    let (showcase, _root, mut cx) = open(cx, TALL_WINDOW);
    without_motion(&mut cx);
    use_preset(&mut cx, &showcase, "kde-breeze");
    for direction in [LayoutDirection::Rtl, LayoutDirection::Ltr] {
        turn(&mut cx, &showcase, direction);
        for (what, page, first, second) in rows {
            show(&mut cx, &showcase, page);
            let (first, second) = (bounds_of(&mut cx, first), bounds_of(&mut cx, second));
            let follows = if direction.is_rtl() {
                first.center().x > second.center().x
            } else {
                first.center().x < second.center().x
            };
            assert!(
                follows,
                "{direction:?}: {what} lays its first child at {first:?} and its second at \
                 {second:?}"
            );
        }
    }
}

/// The sides a theme states follow its direction already, and the showcase
/// sets them as they are: under windows-11 the toolbar's first button is 4
/// from the edge the bar starts at (its padding 4 at the start, 0 at the
/// end), and a table cell's text 16 from the one the cell starts at (16 and
/// 12), from left to right and from right to left. With the sides exchanged
/// once more right to left the button is 0 from the right edge and the text
/// 12.
#[gpui::test]
fn the_themes_sides_are_mirrored_once(cx: &mut TestAppContext) {
    let (showcase, _root, mut cx) = open(cx, TALL_WINDOW);
    without_motion(&mut cx);
    use_preset(&mut cx, &showcase, "windows-11");
    for direction in [LayoutDirection::Rtl, LayoutDirection::Ltr] {
        turn(&mut cx, &showcase, direction);
        show(&mut cx, &showcase, Page::Basic);
        // How far `inner` starts from the edge `outer` starts at.
        let inset = |outer: Bounds<Pixels>, inner: Bounds<Pixels>| {
            if direction.is_rtl() {
                outer.right() - inner.right()
            } else {
                inner.left() - outer.left()
            }
        };
        let bar = bounds_of(&mut cx, CHROME_TOOLBAR);
        let first = bounds_of(&mut cx, CHROME_TOOLBAR_PALETTE);
        assert!(
            (inset(bar, first) - px(4.)).abs() < px(0.5),
            "{direction:?}: the toolbar's first button at {first:?} is not 4 inside the start \
             of the bar at {bar:?}"
        );
        let row = bounds_of(&mut cx, "basic-table-row-1");
        // (the cell's text, where the cell starts in its row's width).
        for (text, starts) in [
            ("basic-table-table-cell-0-text", 0.),
            ("basic-table-table-cell-1-text", 0.5),
        ] {
            let at = bounds_of(&mut cx, text);
            let inside = inset(row, at) - row.size.width * starts;
            assert!(
                (inside - px(16.)).abs() <= px(1.),
                "{direction:?}: {text} at {at:?} is {inside:?} inside the start of its cell, in \
                 the row at {row:?}, not 16"
            );
        }
    }
}

/// Whether a scroll bar is painted at the left edge of `area` and at its
/// right one: a quad no wider than `groove` and 20 or more tall, its handle
/// or its track's line, inside the strip that and the area's frame take
/// there.
fn bars(cx: &mut VisualTestContext, area: Bounds<Pixels>, groove: Pixels) -> [bool; 2] {
    let strip = f32::from(groove) + 4.;
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let area = area.scale(scale);
        let strip = strip * scale;
        let narrow: Vec<_> = scene_quads(window)
            .into_iter()
            .filter(|q| !q.background.is_transparent())
            .map(|q| q.bounds)
            .filter(|b| {
                b.size.width.0 <= f32::from(groove) * scale + 1.
                    && b.size.height.0 >= 20. * scale
                    && b.top() >= area.top()
                    && b.bottom() <= area.bottom()
            })
            .collect();
        [
            narrow
                .iter()
                .any(|b| b.left() >= area.left() && b.right().0 <= area.left().0 + strip),
            narrow
                .iter()
                .any(|b| b.right() <= area.right() && b.left().0 >= area.right().0 - strip),
        ]
    })
}

/// A page's scroll bar and the side panel's stand at the edge a line ends
/// at, the left right to left, and the page is laid off the strip its bar
/// takes. gpui-component's own scroll bar stays at the right in either
/// direction, and so does a text area's, whose text, Latin here, begins at
/// the left in both: right to left the bar lay over its start.
#[gpui::test]
fn the_scroll_bars_stand_where_a_line_ends(cx: &mut TestAppContext) {
    let (showcase, _root, mut cx) = open(cx, WINDOW_SIZE);
    without_motion(&mut cx);
    use_preset(&mut cx, &showcase, "kde-breeze");
    let groove = match scrollbar_of(&mut cx, &showcase) {
        Some((Some(groove), false)) => groove,
        other => unreachable!("kde-breeze states no groove beside the content: {other:?}"),
    };
    cx.update(|window, cx| {
        let area = showcase.read(cx).basic_textarea.clone();
        // Two lines more than it shows.
        let text = ["line"; 5].join("\n");
        area.update(cx, |state, cx| state.set_value(text, window, cx));
    });
    for direction in [LayoutDirection::Rtl, LayoutDirection::Ltr] {
        turn(&mut cx, &showcase, direction);
        let expected = [direction.is_rtl(), !direction.is_rtl()];
        show(&mut cx, &showcase, Page::Inputs);
        let [content, page] = [CONTENT_SCROLL, PAGE_ROOT].map(|at| bounds_of(&mut cx, at));
        let free = [page.left() - content.left(), content.right() - page.right()];
        assert_eq!(
            free,
            expected.map(|bar| if bar { groove } else { px(0.) }),
            "{direction:?}: the strips left and right of the page"
        );
        let view = bounds_of(&mut cx, CONTENT_PANEL);
        assert_eq!(
            bars(&mut cx, view, groove),
            expected,
            "{direction:?}: the page's"
        );
        show(&mut cx, &showcase, Page::Basic);
        // A bar shows once a frame before has laid out what it scrolls.
        draw(&mut cx);
        let area = bounds_of(&mut cx, "basic-textarea");
        assert_eq!(
            bars(&mut cx, area, groove),
            [false, true],
            "{direction:?}: the text area's"
        );
        let _ = settle_on(&mut cx, &showcase, "basic-button-tooltip");
        let panel = bounds_of(&mut cx, INSPECTOR_PANEL);
        assert_eq!(
            bars(&mut cx, panel, groove),
            expected,
            "{direction:?}: the side panel's"
        );
    }
}

/// A line of the side panel too long for it breaks right to left, its pieces
/// at the right of its row, where left to right it is cut at the row's end.
/// It was cut right to left too, its text at the left.
#[gpui::test]
fn a_long_line_of_the_side_panel_breaks_right_to_left(cx: &mut TestAppContext) {
    let (showcase, _root, mut cx) = open(cx, WINDOW_SIZE);
    without_motion(&mut cx);
    use_preset(&mut cx, &showcase, "kde-breeze");
    show(&mut cx, &showcase, Page::Basic);
    let mut shown = |cx: &mut VisualTestContext, direction| {
        turn(cx, &showcase, direction);
        let _ = settle_on(cx, &showcase, "basic-button-tooltip");
        let drawn = read(cx, &showcase, |this, cx| {
            this.info_ui.read(cx).layout_drawn()
        });
        ["chrome.info.row_1.text", "chrome.info.row_1.how"].map(|id| drawn.get(id).copied())
    };
    let ([Some(value), Some(how)], [_, Some(cut)]) = (
        shown(&mut cx, LayoutDirection::Rtl),
        shown(&mut cx, LayoutDirection::Ltr),
    ) else {
        unreachable!("the side panel drew no first row")
    };
    assert!(
        how.size.height >= cut.size.height * 2.,
        "right to left the line is {how:?}, left to right {cut:?}"
    );
    let panel = bounds_of(&mut cx, INSPECTOR_PANEL);
    assert!(
        how.size.width <= panel.size.width && (how.right() - value.right()).abs() <= px(1.),
        "the line at {how:?} does not end at the right as the value over it at {value:?}"
    );
}

/// A box narrower than its page stands at the edge the page's texts start
/// at: the Feedback page's column of progress bars, under its heading.
/// Without `NativeStyled::narrow_dir` it stays at the left.
#[gpui::test]
fn a_narrow_box_stands_where_its_page_starts(cx: &mut TestAppContext) {
    let (showcase, _root, mut cx) = open(cx, TALL_WINDOW);
    without_motion(&mut cx);
    use_preset(&mut cx, &showcase, "kde-breeze");
    for direction in [LayoutDirection::Rtl, LayoutDirection::Ltr] {
        turn(&mut cx, &showcase, direction);
        show(&mut cx, &showcase, Page::Feedback);
        let heading = bounds_of(&mut cx, "feedback-heading-progress");
        let first = bounds_of(&mut cx, "feedback-progress-upload-label");
        let off = if direction.is_rtl() {
            heading.right() - first.right()
        } else {
            heading.left() - first.left()
        };
        assert!(
            off.abs() <= px(1.),
            "{direction:?}: the column starts at {first:?}, its heading at {heading:?}"
        );
    }
}

/// Turned right to left and back, every element of the list on the Basic
/// page and in the chrome is laid out where it was, and the side panel keeps
/// its width in both directions, hidden and shown again too. Without the
/// group's state started afresh (`Showcase::start_body_afresh`) the side
/// panel would take the content panel's width, its state keeping the sizes
/// by position.
#[gpui::test]
fn turning_back_restores_the_layout(cx: &mut TestAppContext) {
    let (showcase, _root, mut cx) = open(cx, WINDOW_SIZE);
    without_motion(&mut cx);
    use_preset(&mut cx, &showcase, "kde-breeze");
    show(&mut cx, &showcase, Page::Basic);
    let layout = |cx: &mut VisualTestContext| {
        read(cx, &showcase, |this, cx| {
            this.info_ui.read(cx).layout_drawn()
        })
    };
    let width = |cx: &mut VisualTestContext| bounds_of(cx, CHROME_SIDE_PANEL).size.width;
    let (before, panel) = (layout(&mut cx), width(&mut cx));
    turn(&mut cx, &showcase, LayoutDirection::Rtl);
    assert_ne!(
        layout(&mut cx),
        before,
        "right to left nothing moved, so turning back proves nothing"
    );
    let kept = |cx: &mut VisualTestContext, when: &str| {
        let now = width(cx);
        assert!(
            (now - panel).abs() <= px(1.),
            "{when}: the side panel is {now:?} wide, not {panel:?}"
        );
    };
    kept(&mut cx, "right to left");
    for _ in 0..2 {
        run_menu_item(&mut cx, "View", "Toggle Side Panel");
        draw(&mut cx);
    }
    kept(&mut cx, "right to left, hidden and shown again");
    turn(&mut cx, &showcase, LayoutDirection::Ltr);
    assert_eq!(layout(&mut cx), before, "turned back to left to right");
}

/// The side panel dragged wider from right to left, where it is the second
/// panel and a drag to the left widens it, keeps its width turned back to
/// left to right, under a theme whose splitter's line is as wide as the
/// handle and under one whose line is wider (material-3). Without
/// `demo::side_panel_strip`'s strip of each direction
/// (`Showcase::start_body_afresh`) the panel comes back off by the
/// difference of the two.
#[gpui::test]
fn a_side_panel_dragged_right_to_left_keeps_its_width(cx: &mut TestAppContext) {
    let (showcase, _root, mut cx) = open(cx, WINDOW_SIZE);
    without_motion(&mut cx);
    for preset in ["kde-breeze", "material-3"] {
        use_preset(&mut cx, &showcase, preset);
        turn(&mut cx, &showcase, LayoutDirection::Rtl);
        let panel = bounds_of(&mut cx, CHROME_SIDE_PANEL);
        // The handle's pixel is just before the second panel, here the side
        // panel.
        drag_handle(&mut cx, boundary(panel), panel.center().y, px(-40.));
        let dragged = bounds_of(&mut cx, CHROME_SIDE_PANEL).size.width;
        assert!(
            (dragged - panel.size.width - px(40.)).abs() <= px(1.),
            "{preset}: dragging the handle 40px left made the side panel {dragged:?} wide from \
             {:?}",
            panel.size.width
        );
        turn(&mut cx, &showcase, LayoutDirection::Ltr);
        let back = bounds_of(&mut cx, CHROME_SIDE_PANEL).size.width;
        assert!(
            (back - dragged).abs() <= px(1.),
            "{preset}: turned back, the side panel is {back:?} wide, not {dragged:?}"
        );
    }
}
