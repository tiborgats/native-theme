//! The Basic page's tooltip as an element of docs/showcase-elements.toml:
//! its bubble and its text recorded, and the bubble's rows in the panel of
//! the Button it belongs to (backlog 5594).

use super::*;

const BUTTON: &str = "basic-button-tooltip";
const BUBBLE: &str = "basic.buttons.tooltip.bubble";
const TEXT: &str = "basic.buttons.tooltip.bubble.text";

/// Where the bubble and its text were last recorded, `None` where the last
/// frame drew none.
fn recorded(
    cx: &mut VisualTestContext,
    showcase: &Entity<Showcase>,
) -> [Option<Bounds<Pixels>>; 2] {
    read(cx, showcase, |this, cx| {
        let drawn = this.info_ui.read(cx).layout_drawn();
        [BUBBLE, TEXT].map(|id| drawn.get(id).copied())
    })
}

/// The pointer resting on the Tooltip button past the theme's delay, the
/// bubble is recorded at the box painted in `tooltip.panel.fill` and its
/// text inside it, under presets of different paddings and lines; with the
/// pointer gone neither is. Without `demo::bubble_box` the dump held no
/// bubble.
#[gpui::test]
fn the_basic_tooltips_bubble_is_recorded_where_it_is_painted(cx: &mut TestAppContext) {
    let (showcase, _root, mut cx) = open(cx, WINDOW_SIZE);
    without_motion(&mut cx);
    show(&mut cx, &showcase, Page::Basic);
    for preset in ["kde-breeze", "adwaita", "windows-11", "material-3"] {
        use_preset(&mut cx, &showcase, preset);
        let away = bounds_of(&mut cx, STATUS_MIDDLE).center();
        hover(&mut cx, away);
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(5));
        cx.run_until_parked();
        draw(&mut cx);
        assert_eq!(
            recorded(&mut cx, &showcase),
            [None, None],
            "{preset}: a bubble is recorded with the pointer away from the Button"
        );
        let before = tooltip_boxes(&mut cx);
        let at = bounds_of(&mut cx, BUTTON).center();
        hover(&mut cx, at);
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(2));
        cx.run_until_parked();
        draw(&mut cx);
        let drawn = recorded(&mut cx, &showcase);
        assert!(
            matches!(drawn, [Some(_), Some(_)]),
            "{preset}: the bubble or its text is not recorded: {drawn:?}"
        );
        let [Some(bubble), Some(text)] = drawn else {
            return;
        };
        let scale = cx.update(|window, _| window.scale_factor());
        let painted: Vec<[f32; 4]> = tooltip_boxes(&mut cx)
            .into_iter()
            .filter(|b| !before.contains(b))
            .map(|b| [b.left(), b.top(), b.right(), b.bottom()].map(|edge| edge.0 / scale))
            .collect();
        let edges = [bubble.left(), bubble.top(), bubble.right(), bubble.bottom()]
            .map(|edge| edge.as_f32());
        // Within a pixel: gpui paints on whole device pixels.
        assert!(
            painted
                .iter()
                .any(|b| b.iter().zip(edges).all(|(p, e)| (p - e).abs() <= 1.)),
            "{preset}: the bubble is recorded at {edges:?}, painted in its fill are {painted:?}"
        );
        assert!(
            text.left() >= bubble.left()
                && text.right() <= bubble.right()
                && text.top() >= bubble.top()
                && text.bottom() <= bubble.bottom(),
            "{preset}: the text at {text:?} is not inside the bubble at {bubble:?}"
        );
    }
}

/// The Tooltip button's panel shows the Button's rows, then a part of its
/// own for the bubble, a row per home the list names for it, each with the
/// gpui showcase's route; the text Copy copies holds both parts. Without
/// `inspector::listed_parts` the panel said nothing of the bubble's fill,
/// edge, padding, width or delay.
#[gpui::test]
fn the_tooltip_buttons_panel_shows_the_bubbles_rows(cx: &mut TestAppContext) {
    let (showcase, _root, mut cx) = open(cx, WINDOW_SIZE);
    without_motion(&mut cx);
    use_preset(&mut cx, &showcase, "kde-breeze");
    show(&mut cx, &showcase, Page::Basic);
    let info = settle_on(&mut cx, &showcase, BUTTON).unwrap_or_default();
    assert_eq!(info.listed, Some("basic.buttons.tooltip"));
    let parts = read(&mut cx, &showcase, |this, _| {
        let look = this.panel_look.as_ref()?;
        let element = crate::elements::element("basic.buttons.tooltip")?;
        Some(crate::inspector::listed_parts(look, element, &info))
    })
    .unwrap_or_default();
    assert_eq!(
        parts.iter().map(|p| p.title.as_str()).collect::<Vec<_>>(),
        ["Button · Normal", "Tooltip · Shown"]
    );
    let homes = crate::elements::element(BUBBLE).map(|e| e.homes.clone());
    let Some(bubble) = parts.last() else {
        return;
    };
    assert_eq!(
        Some(bubble.rows.iter().map(|row| row.leaf.clone()).collect()),
        homes
    );
    for row in &bubble.rows {
        assert!(
            !row.how.contains("no route recorded"),
            "{}: {}",
            row.leaf,
            row.how
        );
    }
    click(&mut cx, INSPECTOR_COPY);
    let copied = cx
        .update(|_window, cx| cx.read_from_clipboard().and_then(|item| item.text()))
        .unwrap_or_default();
    assert_eq!(copied, crate::inspector::parts_text(&parts));
    for home in ["button.body(NONE).fill ", "tooltip.panel.fill "] {
        assert!(copied.contains(home), "Copy copies no {home}: {copied}");
    }
}
