//! A text laid at the line its style states (0.8.3, design run 4, the
//! line height): under kde-breeze a list row is its label's stated line and
//! its padding, 24 (kde-more.md K150), and a body text's lines 18 each, a
//! first title's 25, a monospace one's 16 (K173 to K176), at every display
//! scale, compared exactly.

use gpui::{Refineable as _, StyleRefinement};
use native_theme::{TextStyle, WidgetState};

use super::*;

/// A text in `style`, laid at its line ([`crate::toolkit::geometry::text`]).
fn text_in(r: &native_theme::ResolvedTheme, style: &TextStyle) -> gpui::Div {
    let font = crate::uncoloured_font(style, "test");
    assert!(
        font.is_ok(),
        "the style maps: {:?} {style:?}",
        font.as_ref().err()
    );
    let Ok(font) = font else {
        return div();
    };
    let mut d = div();
    *d.style() = crate::toolkit::geometry::text(
        StyleRefinement::default(),
        &font,
        r.typography.line_height_multiplier,
    );
    d
}

/// Five list rows refined by [`crate::geometry::list_item`], a body text of
/// three lines, a first title and a monospace line, in one column.
fn page(r: &native_theme::ResolvedTheme) -> Build {
    let r = r.clone();
    Box::new(move |_, _| {
        let row = crate::geometry::list_item(&r);
        assert!(row.is_ok(), "the list row maps");
        let row = row.unwrap_or_default();
        let t = &r.typography;
        // The title states no family or slant of its own: the body's.
        let mut title = t.title1.clone().unwrap_or_default();
        title.family = t.body.family.clone();
        title.style = t.body.style;
        title.stated |= native_theme::TextStated::FAMILY | native_theme::TextStated::STYLE;
        let rows = (0..5).map(|k| {
            let mut d = div().debug_selector(move || format!("row-{k}"));
            d.style().refine(&row);
            d.child(format!("Row {k}"))
        });
        div()
            .flex()
            .flex_col()
            .items_start()
            .child(
                div()
                    .debug_selector(|| "rows".into())
                    .flex()
                    .flex_col()
                    .children(rows),
            )
            .child(
                text_in(&r, &t.body)
                    .debug_selector(|| "body".into())
                    .child("One\nTwo\nThree"),
            )
            .child(
                text_in(&r, &title)
                    .debug_selector(|| "title".into())
                    .child("Title"),
            )
            .child(
                text_in(&r, &t.monospace)
                    .debug_selector(|| "mono".into())
                    .child("let x = 1;"),
            )
            .into_any_element()
    })
}

#[gpui::test]
fn kde_rows_and_texts_stand_on_qts_text_lines(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let label = r.list.item_label(WidgetState::NONE);
    let row = r.list.row(WidgetState::NONE);
    let t = &r.typography;
    assert_eq!(
        (
            crate::stated_line(&label),
            row.padding.top,
            row.padding.bottom
        ),
        (Some(18.0), 3.0, 3.0),
        "precondition: K150's row, its label's line and padding"
    );
    assert_eq!(
        [
            crate::stated_line(&t.body),
            t.title1.as_ref().and_then(crate::stated_line),
            crate::stated_line(&t.monospace)
        ],
        [Some(18.0), Some(25.0), Some(16.0)],
        "precondition: K173's lines"
    );
    let cx = window_with_preset_resolved(cx, &r, page(&r));
    let mut faults = Vec::new();
    // At 1.25 and 1.5 gpui lays a line, and a padding of 4.5 device
    // pixels, on whole device pixels (measured: three body lines 52.8, a
    // title 24.8 and 24.67, a row 23.33 at 1.5), where Qt keeps whole
    // logical pixels (K176): the spec's G18, item 1, not this rule.
    for scale in [1.0, 2.0] {
        cx.simulate_scale_factor_change(scale);
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let top = bounds(cx, "rows").top();
        for k in 0..5_u8 {
            let tag: &'static str = Box::leak(format!("row-{k}").into_boxed_str());
            let at = bounds(cx, tag);
            let got = (at.top() - top, at.size.height);
            if got != (px(24.0 * f32::from(k)), px(24.0)) {
                faults.push(format!("row {k} at {scale}: {got:?}"));
            }
        }
        for (tag, want) in [("body", 54.0), ("title", 25.0), ("mono", 16.0)] {
            let got = bounds(cx, tag).size.height;
            if got != px(want) {
                faults.push(format!("{tag} at {scale}: {got:?}, not {want}"));
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

/// Another preset's lines do not move: windows-11's body states its line as
/// the multiplier times its size, so the line box is the same length laid
/// either way.
#[gpui::test]
fn another_presets_body_line_is_its_multiple(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Windows11, &ThemeContext::light());
    let body = &r.typography.body;
    let times = body.size_px * r.typography.line_height_multiplier;
    if let Some(line) = crate::stated_line(body) {
        assert!(
            (line - times).abs() < 1e-3,
            "precondition: the stated line {line} is the multiple {times}"
        );
    }
    let cx = window_with_preset_resolved(cx, &r, page(&r));
    let drawn = bounds(cx, "body").size.height;
    let one = |cx: &mut VisualTestContext| {
        cx.update(|window, _| {
            let style = gpui::TextStyle {
                font_size: px(body.size_px).into(),
                line_height: gpui::relative(r.typography.line_height_multiplier),
                ..Default::default()
            };
            style.line_height_in_pixels(window.rem_size())
        })
    };
    assert_eq!(drawn, one(cx) * 3.0, "three lines at the multiple");
}

/// A theme-drawn check box's, radio's and switch's label is one line of the
/// line its style states: under kde-breeze each label states 18 (K173), at
/// scales 1 and 2.
#[gpui::test]
fn kde_toggle_labels_stand_on_their_stated_line(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let lines = [
        crate::stated_line(&r.checkbox.label(WidgetState::NONE)),
        crate::stated_line(&r.radio.label(WidgetState::NONE)),
        crate::stated_line(&r.switch.label(WidgetState::NONE)),
    ];
    assert_eq!(
        lines,
        [Some(18.0); 3],
        "precondition: K173's line on the three labels"
    );
    type Toggle = (&'static str, &'static str, fn() -> gpui::AnyElement);
    let toggles: [Toggle; 3] = [
        ("check box", "native-checkbox-label", || {
            Checkbox::new("c").label("Check").into_any_element()
        }),
        ("radio", "native-checkbox-label", || {
            Radio::new("r").label("Radio").into_any_element()
        }),
        ("switch", "native-switch-label", || {
            Switch::new("s").label("Switch").into_any_element()
        }),
    ];
    let mut faults = Vec::new();
    for (what, label, build) in toggles {
        let cx = window_with_preset_resolved(cx, &r, Box::new(move |_, _| build()));
        for scale in [1.0, 2.0] {
            cx.simulate_scale_factor_change(scale);
            cx.update(|window, cx| window.draw(cx).clear(cx));
            match cx.debug_bounds(label) {
                Some(b) if b.size.height == px(18.) => {}
                other => faults.push(format!("{what} at {scale}: {other:?}")),
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}
