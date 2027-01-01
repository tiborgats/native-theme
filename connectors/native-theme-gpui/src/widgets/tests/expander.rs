//! The expander (0.8.3 spec, the gpui part, G10): its title row's height at
//! three text scales, no line under kde-breeze, the arrow on its side in
//! both directions, and a click that asks an item open.

use std::collections::HashMap;

use native_theme::{ArrowSide, WidgetState};

use super::*;

/// Where an [`Expander`]'s parts were laid out, by part.
type Laid = Rc<RefCell<HashMap<Part, Bounds<Pixels>>>>;

/// An observer that keeps each part's bounds in `laid`.
fn keeping(laid: &Laid) -> PartBounds {
    let laid = laid.clone();
    Rc::new(move |part, bounds, _, _| {
        laid.borrow_mut().insert(part, bounds);
    })
}

/// An expander of two items, the first open, reporting its parts to `laid`
/// and its toggles to `toggled`.
fn two_items(laid: &Laid, toggled: &Rc<RefCell<Vec<(usize, bool)>>>) -> Build {
    let (laid, toggled) = (laid.clone(), toggled.clone());
    Box::new(move |_, _| {
        let toggled = toggled.clone();
        Expander::new("expander")
            .parts(keeping(&laid))
            .on_toggle(move |ix, open, _, _| toggled.borrow_mut().push((ix, open)))
            .item(
                ExpanderItem::new("Details")
                    .open(true)
                    .child("Expanded content"),
            )
            .item(ExpanderItem::new("More").child("More content"))
            .into_any_element()
    })
}

/// The bounds `laid` holds for `part`; a zero box where it holds none,
/// which the callers' assertions then fail on.
fn laid_at(laid: &Laid, part: Part) -> Bounds<Pixels> {
    laid.borrow().get(&part).copied().unwrap_or_default()
}

/// The title row grows with its text: at text scales 1, 1.5 and 2.25 under
/// kde-breeze, which states the header as its title's line padded 2 above
/// and below, at least 20 tall (kde.md D24; kde-more.md K201), the row is
/// its title's line and 4, and at least 20; at scale 1 with KDE's default
/// font that is 22, the height stated there.
#[gpui::test]
fn the_header_grows_with_the_text(cx: &mut TestAppContext) {
    for scale in [1.0, 1.5, 2.25] {
        let ctx = ThemeContext::light().with_text_scale(scale);
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let header = r.expander.header(WidgetState::NONE);
        let stated = header.min_size[1].unwrap_or_default();
        assert!(
            stated >= 20.0,
            "{scale}: kde-breeze's header height {stated}"
        );
        if scale == 1.0 {
            assert_eq!(
                stated, 22.0,
                "kde-breeze's header height at the default font"
            );
        }
        assert_eq!(
            [header.padding.top, header.padding.bottom],
            [2.0, 2.0],
            "kde-breeze's header padding"
        );
        let laid: Laid = Rc::default();
        let toggled = Rc::default();
        let cx = window_with_preset_resolved(cx, &r, two_items(&laid, &toggled));
        redraw(cx);
        let row = laid_at(&laid, Part::ExpanderHeader(0));
        let title = laid_at(&laid, Part::ExpanderTitle(0));
        let (row, line) = (f32::from(row.size.height), f32::from(title.size.height));
        assert!(line > 0.0, "{scale}: no title was laid out");
        let want = (line + 4.0).max(20.0);
        assert!(
            (row - want).abs() <= 0.5,
            "{scale}: the row is {row}, its title's line {line}: not the line and 4, at least 20"
        );
        if scale == 1.0 {
            assert!(
                (row - 22.0).abs() <= 0.5,
                "the row at scale 1 is {row}, not kde.md D24's 22"
            );
        }
    }
}

/// An open item's children stand one beneath the other inside the item, as
/// gpui-component's accordion lays its content, a text wider than the item
/// broken into more lines and one aligned to the start as wide as it is:
/// under kde-breeze, which draws no frame, and adwaita, which frames each
/// item.
#[gpui::test]
fn an_items_content_stays_in_the_item(base: &mut TestAppContext) {
    for preset in [Preset::KdeBreeze, Preset::Adwaita] {
        let r = preset_resolved(preset, &ThemeContext::light());
        let laid: Laid = Rc::default();
        let kept = laid.clone();
        let mut app = base.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(move |_, _| {
                let text = |name: &'static str, words: &'static str| {
                    div().debug_selector(move || name.into()).child(words)
                };
                let item = ExpanderItem::new("Details")
                    .open(true)
                    .child(text(
                        "long",
                        "What an item holds is as wide as the item and goes on in another line",
                    ))
                    .child(text("short", "One"))
                    .child(text("narrow", "One").self_start());
                let expander = Expander::new("expander").parts(keeping(&kept)).item(item);
                div().w(px(120.)).child(expander).into_any_element()
            }),
        );
        redraw(cx);
        let item = laid_at(&laid, Part::ExpanderItem(0));
        let (long, short) = (bounds(cx, "long"), bounds(cx, "short"));
        assert!(
            long.right() <= item.right() && short.top() >= long.bottom(),
            "{preset:?}: {long:?} and {short:?} in {item:?}"
        );
        assert!(
            long.size.height > short.size.height * 1.5,
            "{preset:?}: the long text in one line, {long:?}"
        );
        let narrow = bounds(cx, "narrow");
        assert!(
            narrow.size.width < short.size.width && narrow.top() >= short.bottom(),
            "{preset:?}: {narrow:?} is no child that keeps its own width under {short:?}"
        );
    }
}

/// kde-breeze states the container's stroke and `frame_enabled` false:
/// the expander paints no line, neither round its items nor between them.
#[gpui::test]
fn no_line_under_kde_breeze(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(
        r.expander.frame_enabled,
        Some(false),
        "the case this covers"
    );
    let laid: Laid = Rc::default();
    let toggled = Rc::default();
    let cx = window_with_preset_resolved(cx, &r, two_items(&laid, &toggled));
    redraw(cx);
    let first = laid_at(&laid, Part::ExpanderItem(0));
    let second = laid_at(&laid, Part::ExpanderItem(1));
    assert!(first.size.height > px(0.0) && second.size.height > px(0.0));
    let around = first.union(&second);
    let lines: Vec<gpui::Quad> = cx.update(|window, _| {
        let scale = window.scale_factor();
        let around = around.scale(scale);
        scene_quads(window)
            .into_iter()
            .filter(|q| q.bounds.intersects(&around))
            .filter(|q| {
                let w = &q.border_widths;
                [w.top, w.right, w.bottom, w.left]
                    .into_iter()
                    .any(|w| w > gpui::ScaledPixels::from(0.0))
            })
            .collect()
    });
    assert!(lines.is_empty(), "lines painted: {lines:?}");
}

/// windows.md E141, E26: the open content's box has the fill of
/// `expander.content`, from the title row's foot to the frame's line, rounded
/// below as the frame inside its line, and its text lies 16 in on every side.
/// Without the reader the frame's own fill shows there.
#[gpui::test]
fn an_open_items_content_has_its_own_box(cx: &mut TestAppContext) {
    use super::scene_read::scene_quads;
    use native_theme::{Color, Edges, ExpanderRule, Paint, PartPatch, ThemePatch};
    let mut r = preset_resolved(Preset::Windows11, &ThemeContext::light());
    let fill = Color::new(0.1, 0.6, 0.3, 1.0);
    let content = PartPatch::new()
        .fill(Paint::Solid(fill))
        .padding(Edges::all(16.0));
    r.apply_patch(&ThemePatch::new().expander(ExpanderRule::new().content(content)));
    let radius = crate::radius_of(&r.expander.container(WidgetState::NONE));
    let laid: Laid = Rc::default();
    let toggled = Rc::default();
    let cx = window_with_preset_resolved(cx, &r, two_items(&laid, &toggled));
    cx.simulate_scale_factor_change(1.0);
    redraw(cx);
    let item = laid_at(&laid, Part::ExpanderItem(0));
    let header = laid_at(&laid, Part::ExpanderHeader(0));
    let body = bounds(cx, "expander-body-0");
    let drawn = cx.update(|window, _| {
        scene_quads(window)
            .into_iter()
            .filter(|q| q.background.as_solid() == Some(crate::hsla(fill)))
            .collect::<Vec<_>>()
    });
    assert_eq!(drawn.len(), 1, "one box, the open item's: {drawn:?}");
    let quad = &drawn[0];
    let of = |v: Pixels| f32::from(v);
    let near = |a: f32, b: f32, what: &str| {
        assert!((a - b).abs() <= 0.5, "{what}: {a}, not {b}");
    };
    near(quad.bounds.top().0, of(header.bottom()), "its top");
    near(quad.bounds.left().0, of(item.left()) + 1.0, "its left");
    near(quad.bounds.right().0, of(item.right()) - 1.0, "its right");
    near(quad.bounds.bottom().0, of(item.bottom()) - 1.0, "its foot");
    assert_eq!(quad.corner_radii.top_left.0, 0.0, "square above");
    let inner = radius.map(|radius| radius - 1.0);
    assert_eq!(Some(quad.corner_radii.bottom_left.0), inner, "round below");
    near(
        of(body.left()),
        quad.bounds.left().0 + 16.0,
        "the text's left",
    );
    near(of(body.top()), quad.bounds.top().0 + 16.0, "the text's top");
    near(
        quad.bounds.bottom().0,
        of(body.bottom()) + 16.0,
        "under the text",
    );
}

/// An item's content lies inside its frame's line, as a part's content lies
/// inside its stroke. Under windows-11 each item has its own frame, its line
/// 1 px inside it, and its title row lies 1 px in from every edge of it;
/// under material-3 the items share one of a 1 px line, and the row lies as
/// far in from the frame's edges alone. adwaita, whose frames have no line,
/// and kde-breeze, which draws no frame, lay the rows over the whole items.
#[gpui::test]
fn a_frames_content_lies_inside_its_line(cx: &mut TestAppContext) {
    for (preset, line, between) in [
        (Preset::Windows11, 1.0, 1.0),
        (Preset::Material3, 1.0, 0.0),
        (Preset::Adwaita, 0.0, 0.0),
        (Preset::KdeBreeze, 0.0, 0.0),
    ] {
        let r = preset_resolved(preset, &ThemeContext::light());
        let laid: Laid = Rc::default();
        let toggled = Rc::default();
        let mut app = cx.clone();
        let cx = window_with_preset_resolved(&mut app, &r, two_items(&laid, &toggled));
        redraw(cx);
        let [first, second] = [0, 1].map(|ix| {
            let item = laid_at(&laid, Part::ExpanderItem(ix));
            let header = laid_at(&laid, Part::ExpanderHeader(ix));
            assert!(header.size.height > px(0.), "{preset:?}: no header {ix}");
            assert_eq!(
                (header.left() - item.left(), item.right() - header.right()),
                (px(line), px(line)),
                "{preset:?}: the header {ix} at {header:?} in its item at {item:?}"
            );
            assert_eq!(item.size.width, px(200.), "{preset:?}: the item {ix}");
            (item, header)
        });
        assert_eq!(
            first.1.top() - first.0.top(),
            px(line),
            "{preset:?}: the frame's top"
        );
        assert_eq!(
            second.1.top() - second.0.top(),
            px(between),
            "{preset:?}: the second item's top"
        );
        assert_eq!(
            second.0.bottom() - second.1.bottom(),
            px(line),
            "{preset:?}: the frame's bottom"
        );
    }
}

/// Items in one frame are parted by the frame's own line: at a scale where
/// it is narrower than a device pixel (ios-13's 0.5) the line between them
/// is as faint as the line round them.
#[gpui::test]
fn the_line_between_items_is_the_frames(cx: &mut TestAppContext) {
    use super::scene_read::scene_quads;
    for preset in [Preset::Ios13, Preset::Material3] {
        let r = preset_resolved(preset, &ThemeContext::light());
        let laid: Laid = Rc::default();
        let toggled = Rc::default();
        let mut app = cx.clone();
        let cx = window_with_preset_resolved(&mut app, &r, two_items(&laid, &toggled));
        cx.simulate_scale_factor_change(1.0);
        redraw(cx);
        let lines: Vec<(f32, Hsla)> = cx.update(|window, _| {
            scene_quads(window)
                .into_iter()
                .filter(|quad| quad.border_widths.bottom.0 > 0.0)
                .map(|quad| (quad.border_widths.top.0, quad.border_color))
                .collect()
        });
        let round = lines.iter().find(|(top, _)| *top > 0.0);
        let between = lines.iter().find(|(top, _)| *top == 0.0);
        assert!(
            round.is_some() && between.is_some(),
            "{preset:?}: {lines:?}"
        );
        assert_eq!(
            round.map(|(_, colour)| *colour),
            between.map(|(_, colour)| *colour),
            "{preset:?}"
        );
    }
}

/// The items' fill lies inside the frame's line as it is drawn: ios-13's
/// 0.5 is one device pixel at scale 1, which no fill covers.
#[gpui::test]
fn an_items_fill_does_not_cover_a_line_of_half_a_pixel(cx: &mut TestAppContext) {
    use super::scene_read::scene_quads;
    for context in [ThemeContext::light(), ThemeContext::dark()] {
        let r = preset_resolved(Preset::Ios13, &context);
        let scheme = context.scheme;
        let container = r.expander.container(WidgetState::NONE);
        assert_eq!(
            crate::stroke_width_of(&container),
            Some(0.5),
            "precondition: {scheme:?}"
        );
        let laid: Laid = Rc::default();
        let toggled = Rc::default();
        let mut app = cx.clone();
        let cx = window_with_preset_resolved(&mut app, &r, two_items(&laid, &toggled));
        cx.simulate_scale_factor_change(1.0);
        redraw(cx);
        let accordion = cx.update(|_, cx: &mut App| gpui_component::Theme::global(cx).accordion);
        let item = laid_at(&laid, Part::ExpanderItem(0)).scale(1.0);
        let fills: Vec<_> = cx.update(|window, _| {
            scene_quads(window)
                .into_iter()
                .filter(|quad| quad.background.as_solid() == Some(accordion))
                .map(|quad| quad.bounds)
                .filter(|fill| fill.intersects(&item))
                .collect()
        });
        assert!(!fills.is_empty(), "{scheme:?}: no item is filled");
        for fill in fills {
            assert_eq!((fill.left() - item.left()).0, 1.0, "{scheme:?}");
            assert_eq!((item.right() - fill.right()).0, 1.0, "{scheme:?}");
            assert_eq!((fill.top() - item.top()).0, 1.0, "{scheme:?}");
        }
    }
}

/// Under every preset a title row's fill, and an item's under it, is
/// rounded as the frame round it is inside its line, where it meets the
/// frame's corners: the first item's upper ones and a closed last item's
/// lower ones in one frame, all of a closed item's in its own; at rest,
/// under the pointer, pressed and disabled.
#[gpui::test]
fn an_items_fills_keep_inside_the_frames_corners(cx: &mut TestAppContext) {
    use super::scene_read::scene_quads;
    let mut read = 0;
    for &preset in Preset::ALL {
        for (ctx, disabled) in [ThemeContext::light(), ThemeContext::dark()]
            .into_iter()
            .flat_map(|ctx| [(ctx.clone(), false), (ctx, true)])
        {
            let r = preset_resolved(preset, &ctx);
            let e = &r.expander;
            if e.frame_enabled == Some(false) {
                continue;
            }
            let own = e.frame_enabled == Some(true);
            let laid: Laid = Rc::default();
            let kept = laid.clone();
            let mut app = cx.clone();
            app.update(|cx| cx.set_reduce_motion(true));
            let cx = window_with_preset_resolved(
                &mut app,
                &r,
                Box::new(move |_, _| {
                    Expander::new("expander")
                        .parts(keeping(&kept))
                        .disabled(disabled)
                        .item(ExpanderItem::new("Open").open(true).child("Content"))
                        .item(ExpanderItem::new("Closed").child("Content"))
                        .into_any_element()
                }),
            );
            cx.simulate_scale_factor_change(1.0);
            redraw(cx);
            let radius = crate::radius_of(&e.container(WidgetState::NONE)).map_or_else(
                || cx.update(|_, cx| gpui_component::Theme::global(cx).radius_lg),
                px,
            );
            // The least of an inner corner: the line is no wider than 1 at 1.
            let inner = f32::from(radius) - 1.0;
            for (ix, pressed) in [(0, false), (1, false), (0, true), (1, true)] {
                let header = laid_at(&laid, Part::ExpanderHeader(ix)).scale(1.0);
                let item = laid_at(&laid, Part::ExpanderItem(ix)).scale(1.0);
                let at = laid_at(&laid, Part::ExpanderHeader(ix)).center();
                cx.simulate_mouse_move(at, None, gpui::Modifiers::default());
                if pressed {
                    let left = gpui::MouseButton::Left;
                    cx.simulate_mouse_down(at, left, gpui::Modifiers::default());
                }
                repaint(cx);
                let fills: Vec<_> = cx.update(|window, _| {
                    scene_quads(window)
                        .into_iter()
                        .filter(|q| q.background.as_solid().is_some_and(|c| c.a > 0.0))
                        .filter(|q| q.bounds.size.width.0 >= header.size.width.0 - 4.0)
                        .filter(|q| {
                            let (top, bottom) = (q.bounds.top().0, q.bounds.bottom().0);
                            top >= item.top().0 - 0.01 && bottom <= item.bottom().0 + 0.01
                        })
                        .collect()
                });
                let what = format!("{preset:?} {:?}, {ix}, {pressed}, {disabled}", ctx.scheme);
                for q in fills {
                    read += 1;
                    let c = q.corner_radii;
                    if (own || ix == 0) && q.bounds.top().0 <= item.top().0 + 1.01 {
                        let least = c.top_left.0.min(c.top_right.0);
                        assert!(least >= inner - 0.01, "{what}: {c:?}, not {inner}");
                    }
                    if ix == 1 && q.bounds.bottom().0 >= item.bottom().0 - 1.01 {
                        let least = c.bottom_left.0.min(c.bottom_right.0);
                        assert!(least >= inner - 0.01, "{what}: {c:?}, not {inner}");
                    }
                }
                if pressed {
                    // Off the row, so that no item turns.
                    let off = gpui::point(px(0.), px(0.));
                    cx.simulate_mouse_move(off, None, gpui::Modifiers::default());
                    let left = gpui::MouseButton::Left;
                    cx.simulate_mouse_up(off, left, gpui::Modifiers::default());
                }
            }
        }
    }
    assert!(read > 0, "no fill was read");
}

/// The arrow stands on the side the theme states: before its title where
/// it leads (kde-breeze), after it where it trails, the start and the end
/// swapped right to left.
#[gpui::test]
fn the_arrow_stands_at_its_side(cx: &mut TestAppContext) {
    for side in [ArrowSide::Leading, ArrowSide::Trailing] {
        for rtl in [false, true] {
            let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
            r.expander.arrow_side = Some(side);
            cx.update(|cx| {
                let direction = if rtl {
                    gpui_base::LayoutDirection::Rtl
                } else {
                    gpui_base::LayoutDirection::Ltr
                };
                direction.set_global(cx);
            });
            let laid: Laid = Rc::default();
            let toggled = Rc::default();
            let cx = window_with_preset_resolved(cx, &r, two_items(&laid, &toggled));
            redraw(cx);
            let arrow = laid_at(&laid, Part::ExpanderArrow(1));
            let title = laid_at(&laid, Part::ExpanderTitle(1));
            assert!(
                arrow.size.width > px(0.0) && title.size.width > px(0.0),
                "{side:?}, rtl {rtl}: the arrow {arrow:?} or the title {title:?} was not laid out"
            );
            let left_of_title = arrow.right() <= title.left();
            let right_of_title = arrow.left() >= title.right();
            let before = side == ArrowSide::Leading;
            assert!(
                if before != rtl {
                    left_of_title
                } else {
                    right_of_title
                },
                "{side:?}, rtl {rtl}: the arrow at {arrow:?}, the title at {title:?}"
            );
        }
    }
    cx.update(|cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
}

/// kde-breeze's arrow is the theme's mark: `marks.arrow` at
/// `expander.arrow`'s size and line (kde-more.md K42), coloured as stated
/// at rest and hovered.
#[test]
fn kde_breezes_arrow_is_its_mark() {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let look = ExpanderLook::of(&r).map(|look| {
        (
            look.mark.is_some(),
            look.arrow_size,
            look.arrow_stroke,
            look.arrow.is_some(),
            look.arrow_hovered.is_some(),
        )
    });
    assert_eq!(look, Ok((true, Some(10.0), Some(1.001), true, true)));
}

/// A click on a closed item's title row asks it open, and on the open
/// one's asks it closed.
#[gpui::test]
fn a_click_on_a_title_row_asks_its_item_to_turn(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let laid: Laid = Rc::default();
    let toggled: Rc<RefCell<Vec<(usize, bool)>>> = Rc::default();
    let cx = window_with_preset_resolved(cx, &r, two_items(&laid, &toggled));
    redraw(cx);
    let more = laid_at(&laid, Part::ExpanderTitle(1));
    let details = laid_at(&laid, Part::ExpanderTitle(0));
    cx.simulate_click(more.center(), Modifiers::default());
    cx.simulate_click(details.center(), Modifiers::default());
    assert_eq!(*toggled.borrow(), vec![(1, true), (0, false)]);
}

/// Each title row is a Tab stop, and Space and Enter turn the focused one,
/// as KDE's KCollapsibleGroupBox (the G11 G10 review, item 2). The focus is
/// moved as Tab moves it in a `Root`, which binds Tab to
/// `Window::focus_next` (gpui-base `root.rs`); the harness has no `Root`.
#[gpui::test]
fn tab_then_space_or_enter_turns_the_focused_item(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let laid: Laid = Rc::default();
    let toggled: Rc<RefCell<Vec<(usize, bool)>>> = Rc::default();
    let cx = window_with_preset_resolved(cx, &r, two_items(&laid, &toggled));
    redraw(cx);
    focus_next(cx);
    redraw(cx);
    activate_key(cx, "space");
    focus_next(cx);
    redraw(cx);
    activate_key(cx, "enter");
    assert_eq!(*toggled.borrow(), vec![(0, false), (1, true)]);
}

/// A closed item's content is out of the Tab order, an open one's in it
/// between its title row and the next: probe Q63, K1177, read a collapsed
/// KCollapsibleGroupBox taking its children out of the Tab order, which a
/// closed `AccordionPanel` does by laying nothing out (gpui-base
/// `accordion.rs`, `RenderOnce for AccordionPanel`, unless `keep_mounted`).
#[gpui::test]
fn a_closed_items_content_is_out_of_the_tab_order(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    for open in [false, true] {
        let mut app = cx.clone();
        let inner = app.update(|cx| cx.focus_handle().tab_stop(true));
        let held = inner.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(move |_, _| {
                Expander::new("expander")
                    .item(
                        ExpanderItem::new("Details")
                            .open(open)
                            .child(div().id("inner").track_focus(&held).w(px(40.)).h(px(20.))),
                    )
                    .item(ExpanderItem::new("More").child("More content"))
                    .into_any_element()
            }),
        );
        redraw(cx);
        let mut reached = Vec::new();
        for _ in 0..3 {
            focus_next(cx);
            redraw(cx);
            reached.push(cx.update(|window, _| inner.is_focused(window)));
        }
        let want = if open {
            [false, true, false]
        } else {
            [false, false, false]
        };
        assert_eq!(reached, want, "open {open}: where Tab reached the content");
    }
}

/// The focused title row draws the ring the theme states for it, and none
/// under kde-breeze, whose indicator is the line under the title
/// (K201), drawn, so nothing is reported. The ring is stated for any focus,
/// so the test needs no key to move it.
#[gpui::test]
fn the_focused_title_draws_its_own_ring(cx: &mut TestAppContext) {
    use native_theme::{
        ExpanderRule, FocusIndicator, FocusKind, FocusTrigger, PartPatch, Stroke, ThemePatch,
    };
    let breeze = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(ExpanderLook::ring_unmapped(&breeze), None);
    let ring = std::sync::Arc::new(FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(2.0, OUTER),
        Stroke::None,
        1.0,
        None,
        Some(FocusTrigger::Always),
    ));
    let mut own = breeze.clone();
    own.apply_patch(
        &ThemePatch::new().expander(ExpanderRule::new().header(PartPatch::new().focus(Some(ring)))),
    );
    assert_eq!(ExpanderLook::ring_unmapped(&own), None);
    for (r, rings) in [(&breeze, false), (&own, true)] {
        let laid: Laid = Rc::default();
        let toggled = Rc::default();
        let cx = window_with_preset_resolved(cx, r, two_items(&laid, &toggled));
        redraw(cx);
        assert!(
            cx.debug_bounds(FOCUS_RING_SELECTOR).is_none(),
            "no ring before the focus"
        );
        focus_next(cx);
        redraw(cx);
        let ring = cx.debug_bounds(FOCUS_RING_SELECTOR);
        assert_eq!(ring.is_some(), rings, "a ring with the focus: {ring:?}");
        if let Some(ring) = ring {
            let row = laid_at(&laid, Part::ExpanderHeader(0));
            assert!(
                ring.contains(&row.center()),
                "the ring {ring:?} lies round the first row {row:?}"
            );
        }
    }
}

/// K201: under kde-breeze, light and dark, a title row focused without a key
/// draws no line, keyboard only; focused after a key it draws the line
/// `expander.header(FOCUS_VISIBLE).focus` states under its title (design run
/// 9 ruling 5): the title's box each edge moved out to a whole logical
/// pixel, the line `stroke.width` thick, its centre `offset` below the box,
/// reaching half the width past it on either side, each edge times the scale
/// rounded to a whole device pixel, halves up, and clipped to the item's box
/// so rounded.
#[gpui::test]
fn a_keyboard_focused_title_draws_the_line_under_it(cx: &mut TestAppContext) {
    use super::scene_read::scene_quads;
    use crate::widgets::expander::EXPANDER_FOCUS_UNDERLINE_SELECTOR;
    use gpui::ScaledPixels;
    use native_theme::{FocusKind, Stroke};
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let header = r.expander.header(WidgetState::FOCUS_VISIBLE);
        let indicator =
            crate::widgets::part_focus(&r, &header, crate::widgets::RingHomes::EXPANDER)
                .map(|(f, _)| (f.kind, f.stroke.clone(), f.offset));
        let Some((FocusKind::Underline, Stroke::Uniform { width, color, .. }, offset)) = indicator
        else {
            panic!("kde-breeze states the title's underline (K201): {indicator:?}");
        };
        let color = crate::hsla(color);
        let laid: Laid = Rc::default();
        let toggled = Rc::default();
        let cx = window_with_preset_resolved(cx, &r, two_items(&laid, &toggled));
        redraw(cx);
        focus_next(cx);
        redraw(cx);
        assert!(
            cx.debug_bounds(EXPANDER_FOCUS_UNDERLINE_SELECTOR).is_none(),
            "{:?}: no line without a key",
            ctx.scheme
        );
        cx.update(|window, cx| window.blur(cx));
        redraw(cx);
        // The harness binds no Tab: the key is pressed, and the focus moved
        // as the key would move it.
        cx.simulate_keystrokes("tab");
        focus_next(cx);
        redraw(cx);
        assert!(
            cx.debug_bounds(FOCUS_RING_SELECTOR).is_none(),
            "{:?}: the line in place of a ring",
            ctx.scheme
        );
        let title = bounds(cx, EXPANDER_FOCUS_UNDERLINE_SELECTOR);
        let row = laid_at(&laid, Part::ExpanderHeader(0));
        assert!(row.contains(&title.center()), "the first item's title");
        let item = laid_at(&laid, Part::ExpanderItem(0));
        let (scale, quads) = cx.update(|window, _| (window.scale_factor(), scene_quads(window)));
        let device = |logical: f32| (logical * scale + 0.5).floor();
        let centre = f32::from(title.bottom()).ceil() + offset;
        let want = Bounds::from_corners(
            point(
                ScaledPixels(
                    device(f32::from(title.left()).floor() - width / 2.)
                        .max(device(f32::from(item.left()))),
                ),
                ScaledPixels(device(centre - width / 2.).max(device(f32::from(item.top())))),
            ),
            point(
                ScaledPixels(
                    device(f32::from(title.right()).ceil() + width / 2.)
                        .min(device(f32::from(item.right()))),
                ),
                ScaledPixels(device(centre + width / 2.).min(device(f32::from(item.bottom())))),
            ),
        );
        assert!(
            want.size.width.0 > 0. && want.size.height.0 > 0.,
            "the clip leaves the line: {want:?}"
        );
        let item = item.scale(scale);
        let lines: Vec<_> = quads
            .iter()
            .filter(|q| q.background.as_solid() == Some(color) && q.bounds.intersects(&item))
            .map(|q| q.bounds)
            .collect();
        assert_eq!(
            lines,
            [want],
            "{:?}: one line, placed as the model says",
            ctx.scheme
        );
    }
}

/// K201 below scale 1 (kde-more.md K201; rulings 'below scale 1', part 2
/// section 4, and its second amendment, item 3): the line under a focused
/// title is one device row at the scale's share of its colour, on the item's
/// device top plus floor(22 s) where the item is open (19, 16 and 11 at 0.9,
/// 0.75 and 0.5), and where it is closed only where that row lies inside
/// the item's device box, which gpui lays on whole device pixels: at 0.9
/// row 19 of its 20, at 0.5 none, the row its bottom. At 0.75 gpui lays the
/// header, 22 as kde-breeze states it, 16 device rows high, where Qt's is
/// 16.5, and the line follows the header it lays: on the item's row 15,
/// open or closed, KDE's 16 (the layout's class U row in limits).
#[gpui::test]
fn below_scale_one_the_titles_line_is_one_device_row_inside_the_item(cx: &mut TestAppContext) {
    use super::scene_read::scene_quads;
    use native_theme::Stroke;
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let header = r.expander.header(WidgetState::FOCUS_VISIBLE);
    let indicator = crate::widgets::part_focus(&r, &header, crate::widgets::RingHomes::EXPANDER)
        .map(|(f, _)| f.stroke.clone());
    let Some(Stroke::Uniform { color, width, .. }) = indicator else {
        panic!("kde-breeze states the title's underline (K201): {indicator:?}");
    };
    assert_eq!(width, 1.0, "K201's pen");
    let color = crate::hsla(color);
    for (scale, open_row) in [(0.9_f32, 19.0_f32), (0.5, 11.), (0.75, 16.)] {
        for (ix, tabs) in [(0, 1), (1, 2)] {
            let laid: Laid = Rc::default();
            let toggled = Rc::default();
            let cx = window_with_preset_resolved(cx, &r, two_items(&laid, &toggled));
            cx.simulate_scale_factor_change(scale);
            redraw(cx);
            for _ in 0..tabs {
                cx.simulate_keystrokes("tab");
                focus_next(cx);
            }
            redraw(cx);
            let item = laid_at(&laid, Part::ExpanderItem(ix));
            let quads = cx.update(|window, _| scene_quads(window));
            let shared = Hsla {
                a: color.a * scale,
                ..color
            };
            let rows: Vec<(f32, f32)> = quads
                .iter()
                .filter(|q| q.background.as_solid() == Some(shared))
                .map(|q| (q.bounds.top().0.round(), q.bounds.bottom().0.round()))
                .collect();
            let [top, bottom] = [item.top(), item.bottom()].map(|v| (f32::from(v) * scale).round());
            let header = laid_at(&laid, Part::ExpanderHeader(ix));
            if scale == 0.75 {
                // gpui lays the header 16 device rows high here, where Qt's
                // 22 is 16.5: its own layout's rounding (limits, the
                // layout's class U row).
                assert_eq!(
                    (f32::from(header.size.height) * scale).round(),
                    16.0,
                    "gpui's header"
                );
                // The line on row 15 of the header gpui lays, open or
                // closed, KDE's 16.
                assert_eq!(
                    (rows, bottom - top),
                    (
                        vec![(top + 15., top + 16.)],
                        if ix == 0 { 41. } else { 16. }
                    ),
                    "item {ix} at {scale}: gpui's line and item"
                );
                continue;
            }
            let row = top + open_row;
            let want = if row < bottom {
                vec![(row, row + 1.)]
            } else {
                Vec::new()
            };
            assert_eq!(
                rows, want,
                "item {ix} at {scale}: the item's device rows {top} to {bottom}"
            );
            assert_eq!(
                rows.len(),
                usize::from(ix == 0 || scale == 0.9),
                "the open item holds its line, the closed one at 0.9 alone, at {scale}"
            );
        }
    }
}
