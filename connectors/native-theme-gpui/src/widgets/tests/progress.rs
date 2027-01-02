//! G14's tests for the progress bar and the spinner (0.8.3 spec, the gpui
//! part, G14, Tests): the stripes' width, their motion and their stillness
//! under reduced motion, a known value's jump, and KDE's turning cog.

use std::time::Duration;

use native_theme::WidgetState;

use super::*;

/// A kde-breeze loading bar 200 wide.
fn striped_window(cx: &mut TestAppContext) -> &mut VisualTestContext {
    window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(|_, _| ProgressBar::new("p").loading(true).into_any_element()),
    )
}

/// The second stripes' strips, left and right edges in logical pixels from
/// the bar's left edge, as painted after `ms` more on the test clock.
fn second_strips(cx: &mut VisualTestContext, ms: u64) -> Vec<(f32, f32)> {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let second = r
        .progress_bar
        .indeterminate_stripes
        .map(|s| crate::hsla(s.color));
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    redraw(cx);
    let bar = bounds(cx, "native-progress");
    let mut strips: Vec<(f32, f32)> = cx.update(|window, _| {
        let scale = window.scale_factor();
        let left = f32::from(bar.left()) * scale;
        scene_read::scene_quad_pieces(window)
            .into_iter()
            .filter(|q| q.background.as_solid() == second)
            .map(|q| {
                let m = q.content_mask.bounds;
                (
                    (m.origin.x.0 - left) / scale,
                    (m.origin.x.0 + m.size.width.0 - left) / scale,
                )
            })
            .filter(|(from, to)| to > from)
            .collect()
    });
    strips.sort_by(|a, b| a.0.total_cmp(&b.0));
    // A strip's rounded bar is recorded as pieces, each masked to its part
    // of the strip; pieces that meet are one strip.
    let mut joined: Vec<(f32, f32)> = Vec::new();
    for (from, to) in strips {
        match joined.last_mut() {
            Some(last) if from <= last.1 + 0.01 => last.1 = last.1.max(to),
            _ => joined.push((from, to)),
        }
    }
    joined
}

/// K56: under reduced motion the bar is the first colour with every second
/// band of 14 in the stripes' colour, from 14 on, the last cut by the
/// bar's end; and where the theme does not state that they move whatever
/// the motion (`indeterminate_ignores_motion` unstated), it stands still.
#[gpui::test]
fn the_stripes_are_14_wide_and_still_under_reduced_motion(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let stripes = r.progress_bar.indeterminate_stripes;
    assert_eq!(stripes.map(|s| s.width), Some(14.), "K56's width");
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |r| r.progress_bar.indeterminate_ignores_motion = None,
        Box::new(|_, _| ProgressBar::new("p").loading(true).into_any_element()),
    );
    cx.update(|_, cx| cx.set_reduce_motion(true));
    let width = f32::from(bounds(cx, "native-progress").size.width);
    let strips = second_strips(cx, 0);
    assert!(!strips.is_empty(), "the second stripes are painted");
    for (k, (from, to)) in strips.iter().enumerate() {
        let start = 14. + 28. * k as f32;
        assert!(
            (from - start).abs() < 0.01 && (to - (start + 14.).min(width)).abs() < 0.01,
            "strip {k}: {from}..{to}"
        );
    }
    let first = crate::fill(
        &r.progress_bar.fill(WidgetState::INDETERMINATE),
        "progress_bar.fill(INDETERMINATE).fill",
    )
    .ok();
    let bar = bounds(cx, "native-progress");
    let whole = cx.update(|window, _| {
        let b = bar.scale(window.scale_factor());
        scene_quads(window)
            .into_iter()
            .any(|q| q.bounds == b && q.background.as_solid() == first)
    });
    assert!(whole, "the bar in the first colour");
    assert_eq!(second_strips(cx, 300), strips, "still");
}

/// K56: the stripes move one pair, 28, in 800 ms, linearly, in reading
/// direction: 14 in 400 ms.
#[gpui::test]
fn the_stripes_move_one_pair_per_period(cx: &mut TestAppContext) {
    let cx = striped_window(cx);
    let first = second_strips(cx, 0);
    let later = second_strips(cx, 400);
    let starts = |strips: &[(f32, f32)]| -> Vec<f32> {
        strips
            .iter()
            .filter(|(from, to)| to - from > 13.99)
            .map(|(from, _)| *from)
            .collect()
    };
    let (a, b) = (starts(&first), starts(&later));
    assert!(
        a.first().zip(b.first()).is_some_and(|(a, b)| {
            let moved = (b - a).rem_euclid(28.);
            (moved - 14.).abs() < 0.5
        }),
        "14 on in 400 ms: {first:?} then {later:?}"
    );
}

/// Item 19 of the ruling on the class (d) items: kde-breeze's stripes go on
/// under reduced motion, as Breeze's with its animations off (K56, K110,
/// `indeterminate_ignores_motion` stated `true`): 14 in 400 ms.
#[gpui::test]
fn kde_breezes_stripes_move_under_reduced_motion(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(
        r.progress_bar.indeterminate_ignores_motion,
        Some(true),
        "kde-breeze states it"
    );
    let cx = striped_window(cx);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    let first = second_strips(cx, 0);
    let later = second_strips(cx, 400);
    let start = |strips: &[(f32, f32)]| {
        strips
            .iter()
            .find(|(from, to)| to - from > 13.99)
            .map(|(from, _)| *from)
    };
    let moved = start(&first)
        .zip(start(&later))
        .map(|(a, b)| (b - a).rem_euclid(28.));
    assert!(
        moved.is_some_and(|moved| (moved - 14.).abs() < 0.5),
        "14 on in 400 ms: {first:?} then {later:?}"
    );
}

/// K532: where Breeze's step moves the stripes more than half a pair a
/// frame, they are seen moving backwards at a folded period, which the
/// theme states (`indeterminate_reversed`, `indeterminate_period_ms`; a
/// step of 17 ms is seen as 272 ms backwards): a quarter period moves them
/// 7 against the reading direction, 21 on modulo a pair, where kde-breeze's
/// own, unreversed, moves them 7 with it.
#[gpui::test]
fn reversed_stripes_move_against_the_reading_direction(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(
        r.progress_bar.indeterminate_reversed,
        Some(false),
        "kde-breeze's own step moves them with the reading direction"
    );
    let start = |strips: &[(f32, f32)]| {
        strips
            .iter()
            .find(|(from, to)| to - from > 13.99)
            .map(|(from, _)| *from)
    };
    for (reversed, moved) in [(false, 7.), (true, 21.)] {
        let mut app = cx.clone();
        let cx = window_with_resolved(
            &mut app,
            Preset::KdeBreeze,
            ThemeContext::light(),
            move |r| {
                r.progress_bar.indeterminate_period_ms = Some(272);
                r.progress_bar.indeterminate_reversed = Some(reversed);
            },
            Box::new(|_, _| ProgressBar::new("p").loading(true).into_any_element()),
        );
        let first = second_strips(cx, 0);
        let later = second_strips(cx, 68);
        let seen = start(&first)
            .zip(start(&later))
            .map(|(a, b)| (b - a).rem_euclid(28.));
        assert!(
            seen.is_some_and(|seen| (seen - moved).abs() < 0.5),
            "reversed {reversed}: {moved} on in 68 ms: {first:?} then {later:?}"
        );
    }
}

/// A period of 0 (`progress_bar.indeterminate_period_ms`, Breeze's
/// ProgressBarAnimated off, K492): the stripes stand still, with motion
/// not reduced.
#[gpui::test]
fn the_stripes_stand_still_at_a_period_of_0(cx: &mut TestAppContext) {
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |r| r.progress_bar.indeterminate_period_ms = Some(0),
        Box::new(|_, _| ProgressBar::new("p").loading(true).into_any_element()),
    );
    let strips = second_strips(cx, 0);
    assert!(!strips.is_empty(), "the second stripes are painted");
    assert_eq!(second_strips(cx, 400), strips, "still");
}

/// K55: a known value jumps where `progress_bar.fill(NONE)` states 0 ms:
/// the fill is as wide as the new value on the frame that draws it.
#[gpui::test]
fn a_known_value_jumps_where_the_fill_states_0_ms(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let stated = r.progress_bar.fill(WidgetState::NONE).transition;
    assert_eq!(
        stated.map(|t| t.duration_ms),
        Some(0),
        "kde-breeze states 0 ms"
    );
    let value = Rc::new(Cell::new(20.));
    let v = value.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| ProgressBar::new("p").value(v.get()).into_any_element()),
    );
    value.set(80.);
    cx.update(|window, _| window.refresh());
    redraw(cx);
    let bar = bounds(cx, "native-progress");
    let fill = bounds(cx, "native-progress-fill");
    assert_eq!(fill.size.width, bar.size.width * 0.8, "at once");
}

/// K237: the value stands `label_gap` after the groove and `label_end_inset`
/// before the bar's edge, centred in a box as wide as "100%" whatever the
/// value, so the groove keeps its length; mirrored from right to left.
#[gpui::test]
fn the_value_stands_beside_the_groove_in_room_for_100_percent(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let gaps = [r.progress_bar.label_gap, r.progress_bar.label_end_inset];
    assert_eq!(gaps, [Some(4.), Some(2.)], "K237's two");
    let value = Rc::new(Cell::new(100.));
    let v = value.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            let bar = ProgressBar::new("p").value(v.get()).show_value(true);
            div().w(px(280.)).child(bar).into_any_element()
        }),
    );
    let near = |a: Pixels, b: Pixels| (f32::from(a) - f32::from(b)).abs() < 0.51;
    let mut grooves = Vec::new();
    for rtl in [false, true] {
        cx.update(|_, cx| {
            if rtl {
                gpui_base::LayoutDirection::Rtl.set_global(cx);
            }
        });
        for at in [100., 5.9] {
            value.set(at);
            cx.update(|window, _| window.refresh());
            redraw(cx);
            let bar = bounds(cx, "native-progress");
            let groove = bounds(cx, "native-progress-groove");
            let room = bounds(cx, "native-progress-value");
            let text = bounds(cx, "native-progress-value-text");
            assert_eq!(bar.size.width, px(280.));
            let (gap, end) = if rtl {
                (groove.left() - room.right(), room.left() - bar.left())
            } else {
                (room.left() - groove.right(), bar.right() - room.right())
            };
            assert!(near(gap, px(4.)) && near(end, px(2.)), "{gap} and {end}");
            assert!(near(text.center().x, room.center().x), "{text:?} {room:?}");
            assert!(near(text.center().y, groove.center().y));
            assert_eq!(at < 100., text.size.width < room.size.width - px(1.));
            grooves.push(groove.size.width);
        }
    }
    assert!(grooves.iter().all(|w| *w == grooves[0]), "{grooves:?}");
}

/// GN-44: under `GtkProgressBar` the value stands above the groove, the
/// stated `label_gap` between the two, and the groove is as wide as the bar,
/// `label_end_inset` unread, in both reading directions. Read as
/// `QProgressBar`, the groove would end before the text.
#[gpui::test]
fn the_value_stands_above_the_groove_where_the_theme_says(cx: &mut TestAppContext) {
    let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    r.progress_bar.label_layout = Some(native_theme::ProgressLabelLayout::GtkProgressBar);
    r.progress_bar.label_gap = Some(7.);
    r.progress_bar.label_end_inset = Some(30.);
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, _| {
            let bar = ProgressBar::new("p").value(40.).show_value(true);
            div().w(px(240.)).child(bar).into_any_element()
        }),
    );
    for rtl in [false, true] {
        cx.update(|window, cx| {
            if rtl {
                gpui_base::LayoutDirection::Rtl.set_global(cx);
            }
            window.refresh();
        });
        redraw(cx);
        let bar = bounds(cx, "native-progress");
        let groove = bounds(cx, "native-progress-groove");
        let text = bounds(cx, "native-progress-value-text");
        assert_eq!((groove.left(), groove.size.width), (bar.left(), px(240.)));
        assert_eq!(text.top(), bar.top(), "rtl {rtl}");
        assert_eq!(groove.top() - text.bottom(), px(7.), "rtl {rtl}");
        assert_eq!(groove.bottom(), bar.bottom(), "rtl {rtl}");
    }
}

/// K924 (`progress_bar.short_fill` `BreezeCut`): in a bar 200 wide under
/// kde-breeze, a fill of 4, shorter than the groove is thick, is the fill
/// as long as the groove is thick from the bar's start, its corners the
/// fill's, cut straight at 4; one of 20 is its own length, both ends
/// rounded; mirrored from right to left, the cut at the left. Without the
/// datum the fill of 4 is its own length, nothing of it laid past it, and
/// the fill of 20 is laid and shown from its line's room to 20 less it
/// (review 30 M2).
#[gpui::test]
fn a_short_fill_is_cut_as_breeze_cuts_it(cx: &mut TestAppContext) {
    let kde = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(
        kde.progress_bar.short_fill,
        Some(native_theme::ProgressShortFill::BreezeCut),
        "precondition"
    );
    let look = ProgressBarLook::of(&kde);
    assert!(look.is_ok(), "kde-breeze's bar maps");
    let Ok(look) = look else { return };
    let thick = f32::from(look.height);
    assert!(thick > 4. && thick < 20., "the groove {thick} thick");
    let mut plain = kde.clone();
    plain.progress_bar.short_fill = None;
    let mut insets: Option<Option<f32>> = None;
    for (r, cut) in [(kde, true), (plain, false)] {
        for rtl in [false, true] {
            for (value, length) in [(2_f32, 4_f32), (10., 20.)] {
                cx.update(|cx| {
                    if rtl {
                        gpui_base::LayoutDirection::Rtl.set_global(cx);
                    } else {
                        gpui_base::LayoutDirection::Ltr.set_global(cx);
                    }
                });
                let cx = window_with_preset_resolved(
                    cx,
                    &r,
                    Box::new(move |_, _| {
                        let bar = ProgressBar::new("p").value(value);
                        div().w(px(200.)).child(bar).into_any_element()
                    }),
                );
                redraw(cx);
                redraw(cx);
                let bar = bounds(cx, "native-progress");
                let fill = cx.update(|window, _| {
                    let s = window.scale_factor();
                    scene_quads(window)
                        .into_iter()
                        .filter(|q| q.background.as_solid() == Some(look.fill))
                        .map(|q| {
                            let shown = q.bounds.intersect(&q.content_mask.bounds);
                            let at = |v: gpui::ScaledPixels| v.0 / s;
                            (
                                [at(q.bounds.left()), at(q.bounds.right())],
                                [at(shown.left()), at(shown.right())],
                            )
                        })
                        .collect::<Vec<_>>()
                });
                let (start, end) = (f32::from(bar.left()), f32::from(bar.right()));
                assert_eq!(
                    bounds(cx, "native-progress-fill").size.width,
                    px(length),
                    "cut {cut}, rtl {rtl}: the value's box"
                );
                if !cut && length < thick {
                    // Without the datum the fill's frame is the value's box
                    // (above): nothing of it is laid past the value, where
                    // the cut lays it as long as the groove is thick.
                    let within = |[from, to]: [f32; 2]| from >= start && to <= start + length;
                    let within = |span: [f32; 2]| {
                        if rtl {
                            span[0] >= end - length && span[1] <= end
                        } else {
                            within(span)
                        }
                    };
                    assert!(
                        fill.iter().all(|(laid, _)| within(*laid)),
                        "rtl {rtl}, a fill of {length} without the datum: {fill:?}"
                    );
                    continue;
                }
                // Without the datum the fill's frame is the value's box
                // (above), laid and shown whole.
                let laid = if cut { length.max(thick) } else { length };
                // The fill's own line's room at each end, as the fill's
                // frame lays its fill under its line: the same in every case.
                let inset = fill.first().map(
                    |(laid, _)| {
                        if rtl { end - laid[1] } else { laid[0] - start }
                    },
                );
                assert!(
                    inset.is_some() && inset == *insets.get_or_insert(inset),
                    "cut {cut}, rtl {rtl}, a fill of {length}: the fill's room {inset:?}"
                );
                let inset = inset.unwrap_or_default();
                // From the bar's start edge: the frame's fill from `inset`
                // to `laid - inset`, shown up to the cut at `length`.
                let span = |from: f32, to: f32| {
                    if rtl {
                        [end - to, end - from]
                    } else {
                        [start + from, start + to]
                    }
                };
                assert_eq!(
                    fill,
                    [(
                        span(inset, laid - inset),
                        span(inset, (laid - inset).min(length))
                    )],
                    "cut {cut}, rtl {rtl}, a fill of {length}"
                );
            }
        }
    }
}

/// K237: no text and no room for it without being asked, nor in a busy bar.
#[gpui::test]
fn a_bar_without_its_value_is_all_groove(cx: &mut TestAppContext) {
    let busy = Rc::new(Cell::new(false));
    let b = busy.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            let bar = ProgressBar::new("p").value(40.);
            let bar = bar.loading(b.get()).show_value(b.get());
            div().w(px(280.)).child(bar).into_any_element()
        }),
    );
    for now in [false, true] {
        busy.set(now);
        cx.update(|window, _| window.refresh());
        redraw(cx);
        assert_eq!(cx.debug_bounds("native-progress-value"), None);
        assert_eq!(bounds(cx, "native-progress").size.width, px(280.));
    }
}

/// What [`groove_pixels`] draws, 200 wide on the window's ground.
#[derive(Clone, Copy)]
enum Groove {
    /// A [`ProgressBar`] at 40.
    Bar,
    /// The bar's groove frame alone, in no clip.
    Frame,
}

/// The page [`groove_pixels`] draws.
struct GroovePage {
    groove: Groove,
    ground: gpui::Hsla,
    r: Rc<native_theme::ResolvedTheme>,
}

impl Render for GroovePage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        use native_theme::{Corners, PartStated};
        let page = div().size_full().p(px(4.)).bg(self.ground);
        let bar = div().w(px(200.));
        match self.groove {
            Groove::Bar => page.child(bar.child(ProgressBar::new("p").value(40.))),
            Groove::Frame => {
                let frame = ProgressBarLook::of(&self.r).ok().and_then(|look| {
                    let mut track = self.r.progress_bar.track(WidgetState::NONE);
                    track.corners = Corners::uniform(f32::from(look.radius));
                    track.stated |= PartStated::CORNERS;
                    let frame = PartFrame::new(&track, "progress_bar.track(NONE)").ok()?;
                    let frame = frame.filled([look.track; 3], |own| own);
                    let frame = frame.absolute().size_full();
                    Some(div().relative().h(look.height).child(frame))
                });
                page.child(bar.children(frame))
            }
        }
    }
}

/// The pixels of `groove` under `r` at scale 1, row by row, in a window
/// 220 by 16 on the engine's headless renderer; `None` where it draws none.
fn groove_pixels(groove: Groove, r: &Rc<native_theme::ResolvedTheme>) -> Option<Vec<[u8; 4]>> {
    use std::sync::Arc;

    use gpui::{HeadlessAppContext, NoopTextSystem, size};

    let ground = ground_of(r)?;
    let mut cx = HeadlessAppContext::with_platform(
        Arc::new(NoopTextSystem),
        Arc::new(()),
        gpui::platform::current_headless_renderer,
    );
    let applied = cx.update(|cx| {
        gpui_component::init(cx);
        crate::apply(r, cx)
    });
    assert_eq!(applied, Ok(()), "the theme maps");
    let page = GroovePage {
        groove,
        ground,
        r: r.clone(),
    };
    let handle = cx
        .open_window(size(px(220.), px(16.)), move |_, cx| cx.new(|_| page))
        .ok()?;
    cx.simulate_window_scale_factor_change(handle.into(), 1.0);
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    })
    .ok()?;
    let image = cx.capture_screenshot(handle.into()).ok()?;
    Some(image.pixels().map(|pixel| pixel.0).collect())
}

/// The groove's own fill and line lie beside the bar's rounded clip, not in
/// it: GPUI Fast lays a rounded clip's coverage over its children's own, so
/// a groove drawn inside it had its round end's pixels antialiased twice.
/// The groove's end, past the filled part, is drawn as its frame alone is.
#[test]
fn the_grooves_round_end_is_antialiased_once() {
    if std::env::var_os("NT_NO_GPU").is_some_and(|v| v == "1") {
        eprintln!("skipped: NT_NO_GPU=1, this machine has no GPU adapter");
        return;
    }
    let r = Rc::new(preset_resolved(Preset::KdeBreeze, &ThemeContext::light()));
    let fill = r.progress_bar.fill(WidgetState::NONE);
    assert!(
        fill.stated.contains(native_theme::PartStated::STROKE),
        "kde-breeze's fill states its own line, so the groove's frame draws the groove's"
    );
    let (bar, frame) = (
        groove_pixels(Groove::Bar, &r),
        groove_pixels(Groove::Frame, &r),
    );
    assert!(
        bar.is_some() && frame.is_some(),
        "the headless renderer needs a GPU adapter; NT_NO_GPU=1 skips this test"
    );
    let (Some(bar), Some(frame)) = (bar, frame) else {
        return;
    };
    let worst = (0..bar.len().min(frame.len()))
        .filter(|at| at % 220 >= 120)
        .flat_map(|at| (0..3).map(move |c| (at, c)))
        .map(|(at, c)| bar[at][c].abs_diff(frame[at][c]))
        .max();
    assert_eq!(bar.len(), frame.len());
    assert_eq!(worst, Some(0), "the groove's end, against its frame alone");
}

/// K237's gate: under a theme that states no `progress_bar.label_layout`
/// (material-3), a bar asked to show its value is still the theme's, and
/// shows none, as gpui-component's `Progress`; with the layout stated and
/// no `progress_bar.label`, its text is in the body text's font and colour,
/// as `ProgressBarWidget::label` says.
#[gpui::test]
fn a_bar_shows_its_value_in_the_body_text_where_no_label_is_stated(base: &mut TestAppContext) {
    let mut r = preset_resolved(Preset::Material3, &ThemeContext::light());
    assert_eq!(
        r.progress_bar.label_layout, None,
        "precondition: material-3 states no label layout"
    );
    for (layout, written) in [
        (None, false),
        (Some(native_theme::ProgressLabelLayout::QProgressBar), true),
    ] {
        r.progress_bar.label_layout = layout;
        let mut app = base.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(|_, _| {
                let bar = ProgressBar::new("p").value(40.).show_value(true);
                div().w(px(280.)).child(bar).into_any_element()
            }),
        );
        redraw(cx);
        assert!(
            cx.debug_bounds("native-progress").is_some(),
            "{layout:?}: the theme's bar, not gpui-component's"
        );
        assert_eq!(
            cx.debug_bounds("native-progress-value-text").is_some(),
            written,
            "{layout:?}: the value is written"
        );
    }
}

/// Where no `progress_bar.label` is stated (material-3), the value's text is
/// in the body text's colour.
#[test]
fn a_bars_value_is_in_the_body_texts_colour_where_no_label_is_stated() {
    let r = preset_resolved(Preset::Material3, &ThemeContext::light());
    let label = r.progress_bar.label(WidgetState::NONE);
    assert!(
        crate::text_color_of(&label).is_none(),
        "material-3 states no progress_bar.label"
    );
    let text = crate::widgets::progress::ValueText::of(&r, WidgetState::NONE);
    assert!(text.is_ok(), "the value's text: {text:?}");
    let body = crate::text_color_of(&r.typography.body);
    assert!(body.is_some(), "material-3 states the body text's colour");
    assert_eq!(
        text.ok().and_then(|t| t.colour),
        body,
        "the body text's colour"
    );
}

/// K223: a disabled bar's groove and fill are the Disabled group's, and its
/// text is `progress_bar.label(DISABLED)`'s colour.
#[test]
fn a_disabled_bar_is_drawn_in_the_disabled_colours() {
    if disabled::no_gpu() {
        return;
    }
    for (context, groove, filled, text) in [
        (ThemeContext::light(), 0xd9dcdd, 0xe3e4e6, 0xaaabac),
        (ThemeContext::dark(), 0x2a2b2e, 0x1e2124, 0x606263),
    ] {
        let r = preset_resolved(Preset::KdeBreeze, &context);
        let at = disabled::pixels(
            &r,
            false,
            None,
            Box::new(|_, _| {
                let bar = ProgressBar::new("p").value(50.).disabled(true);
                div().w(px(100.)).child(bar).into_any_element()
            }),
        );
        let middle = r.progress_bar.track(WidgetState::NONE).min_size[1].map(|h| h / 2.);
        let y = middle.map_or_else(|| panic!("a stated height"), |y| y as u32);
        disabled::assert_close(at(25, y), filled, "the fill");
        disabled::assert_close(at(75, y), groove, "the groove");
        let drawn = crate::widgets::progress::ValueText::of(&r, WidgetState::DISABLED);
        let ink = drawn.ok().and_then(|t| t.colour).map(gpui::Rgba::from);
        let ink = ink.map(|c| [c.r, c.g, c.b].map(|c| (c * 255.).round() as u8));
        assert_eq!(ink, Some(disabled::rgb(text)), "the text the bar writes");
    }
}

/// K223: both stripes of a disabled busy bar are the Disabled Highlight, so
/// it is one colour over its length.
#[test]
fn a_disabled_busy_bar_is_one_colour() {
    if disabled::no_gpu() {
        return;
    }
    for (context, want) in [
        (ThemeContext::light(), 0xe3e5e7),
        (ThemeContext::dark(), 0x1f2124),
    ] {
        let r = preset_resolved(Preset::KdeBreeze, &context);
        let at = disabled::pixels(
            &r,
            false,
            None,
            Box::new(|_, _| {
                let bar = ProgressBar::new("p").loading(true).disabled(true);
                div().w(px(100.)).child(bar).into_any_element()
            }),
        );
        for x in 6..94 {
            disabled::assert_close(at(x, 3), want, "a stripe");
        }
    }
}

/// The cog of the fixture theme `cogs`, `process-working-symbolic`.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
const COG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="currentColor" d="M2 2h12v4H2z"/></svg>"#;

/// Runs `name` again in a child process on KDE whose icon theme is `cogs`,
/// a fixture holding [`COG`] alone; `true` in that child.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
fn in_cogs(name: &str) -> bool {
    if crate::icon_fixture::in_child() {
        return true;
    }
    let ran = crate::icon_fixture::run(name, crate::icon_fixture::Child::kde("cogs"), |icons| {
        crate::icon_fixture::write_scalable_theme(
            icons,
            "cogs",
            &[("process-working-symbolic", COG)],
        )
    });
    assert!(ran.is_ok(), "{ran:?}");
    false
}

/// A kde-breeze spinner of the system's icons, the fixture theme `cogs`.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
fn cog_window(cx: &mut TestAppContext) -> &mut VisualTestContext {
    window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(|_, _| {
            Spinner::new("s")
                .icon_set(native_theme::icons::IconSet::Freedesktop)
                .into_any_element()
        }),
    )
}

/// K68, K69, K134: kde-breeze's spinner is the icon theme's busy icon, 32
/// centred in a square of 36, turning evenly a turn every 2000 ms.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[gpui::test]
fn the_kde_cog_is_32_in_36_and_turns_in_2000_ms(cx: &mut TestAppContext) {
    if !in_cogs("widgets::tests::progress::the_kde_cog_is_32_in_36_and_turns_in_2000_ms") {
        return;
    }
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(
        (r.spinner.room, r.spinner.period_ms, r.spinner.diameter),
        (Some(36.), Some(2000.), 32.),
        "K68, K69"
    );
    let cx = cog_window(cx);
    let outer = bounds(cx, "native-spinner");
    let icon = bounds(cx, "native-spinner-indicator");
    assert_eq!(outer.size, gpui::size(px(36.), px(36.)), "the room");
    assert_eq!(icon.size, gpui::size(px(32.), px(32.)), "the icon");
    assert_eq!(icon.origin - outer.origin, gpui::point(px(2.), px(2.)));
    assert!(cx.debug_bounds("native-spinner-arc").is_none(), "no arc");
    #[cfg(feature = "gpui-fast")]
    {
        let turn = |cx: &mut VisualTestContext, ms: u64| {
            cx.executor().advance_clock(Duration::from_millis(ms));
            cx.update(|window, cx| window.simulate_next_frame(cx));
            redraw(cx);
            cx.update(|window, _| scene_read::scene_sprite_turns(window))
        };
        // From the clock's start of the turn: a quarter turn in 500 ms, a
        // half in 1000, evenly.
        let start = turn(cx, 0);
        assert_eq!(start.len(), 1, "one icon: {start:?}");
        let quarter = turn(cx, 500);
        let half = turn(cx, 500);
        let cos = |turns: &[[[f32; 2]; 2]]| turns.first().map(|m| m[0][0]);
        assert!(
            cos(&quarter).is_some_and(|c| c.abs() < 0.01),
            "a quarter turn: {quarter:?}"
        );
        assert!(
            cos(&half).is_some_and(|c| (c + 1.).abs() < 0.01),
            "a half turn: {half:?}"
        );
    }
}

/// Under reduced motion the cog stands still.
#[cfg(all(target_os = "linux", feature = "system-icons", feature = "gpui-fast"))]
#[gpui::test]
fn the_kde_cog_is_still_under_reduced_motion(cx: &mut TestAppContext) {
    if !in_cogs("widgets::tests::progress::the_kde_cog_is_still_under_reduced_motion") {
        return;
    }
    let cx = cog_window(cx);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    for ms in [0, 500, 700] {
        cx.executor().advance_clock(Duration::from_millis(ms));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        redraw(cx);
        let turns = cx.update(|window, _| scene_read::scene_sprite_turns(window));
        assert_eq!(turns, vec![[[1., 0.], [0., 1.]]], "still at {ms} ms");
    }
}

/// kde-breeze's spinner fades as Kirigami's busy indicator follows its
/// `running` (kde-more.md K68): first drawn running it shows at once; told
/// to stop it is still drawn until `spinner.fade`'s duration has passed,
/// then only its room is kept; told to run again it is drawn at once,
/// fading in; first drawn stopped it draws nothing.
#[gpui::test]
fn the_spinner_fades_as_it_stops_and_starts(base: &mut TestAppContext) {
    use std::cell::Cell;
    use std::rc::Rc;
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let fade = r.spinner.fade.expect("kde-breeze states spinner.fade");
    assert!(fade.duration_ms > 1 && fade.delay_ms == 0, "{fade:?}");
    // The frame the spinner asked for, or the change of `running` the
    // application tells by a refresh: GPUI Fast draws a view anew only then.
    let frame = |cx: &mut VisualTestContext| {
        cx.update(|window, _| window.refresh());
        redraw(cx);
    };
    let drawn = |cx: &mut VisualTestContext| {
        cx.debug_bounds("native-spinner-stage").is_some()
            || cx.debug_bounds("native-spinner-indicator").is_some()
    };
    for first in [true, false] {
        let running = Rc::new(Cell::new(first));
        let shown = running.clone();
        let mut app = base.clone();
        let cx = window_with(
            &mut app,
            Some((Preset::KdeBreeze, ThemeContext::light())),
            Box::new(move |_, _| Spinner::new("s").running(shown.get()).into_any_element()),
        );
        let wait = |cx: &mut VisualTestContext, ms: u32| {
            cx.executor()
                .advance_clock(Duration::from_millis(u64::from(ms)));
            cx.run_until_parked();
            frame(cx);
        };
        redraw(cx);
        assert_eq!(drawn(cx), first, "first drawn running {first}");
        let room = bounds(cx, "native-spinner").size;
        running.set(!first);
        frame(cx);
        assert!(drawn(cx), "running {first}, then not: fading");
        wait(cx, fade.duration_ms - 1);
        assert!(drawn(cx), "running {first}, a ms before the fade's end");
        wait(cx, 2);
        assert_eq!(drawn(cx), !first, "running {first}, after the fade");
        assert_eq!(bounds(cx, "native-spinner").size, room, "the room kept");
    }
}

/// kde-breeze's spinner fades along K68's curve (kde-more.md K68: its
/// opacity over 100 ms, ease-out cubic, `Easing.OutCubic`, which is
/// 1 - (1 - t)³ of the time t gone): told to stop, its arc's opacity is
/// (1 - t)³ of what it was, 0.42 at 25 ms, 0.125 at 50 and 0.016 at 75;
/// told to run again, 1 - (1 - t)³, 0.58 at 25 ms and 0.875 at 50. The
/// spinner is the system's busy icon, a sprite, where the machine has one,
/// else the arc, a path; GPUI Fast alone lets a test read their colours.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn the_spinners_fade_follows_k68s_ease_out_cubic(base: &mut TestAppContext) {
    use std::cell::Cell;
    use std::rc::Rc;
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let fade = r.spinner.fade.expect("kde-breeze states spinner.fade");
    assert_eq!(fade.duration_ms, 100, "precondition: K68's 100 ms");
    let running = Rc::new(Cell::new(true));
    let shown = running.clone();
    let mut app = base.clone();
    let cx = window_with(
        &mut app,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| Spinner::new("s").running(shown.get()).into_any_element()),
    );
    let frame = |cx: &mut VisualTestContext| {
        cx.update(|window, _| window.refresh());
        redraw(cx);
    };
    let alpha = |cx: &mut VisualTestContext| {
        let (paths, sprites) = cx.update(|window, _| {
            (
                scene_read::scene_paths(window),
                scene_read::scene_glyphs(window),
            )
        });
        paths
            .iter()
            .filter_map(|(_, colour)| colour.map(|c| c.a))
            .chain(sprites.iter().map(|(_, c)| c.a))
            .fold(0.0_f32, f32::max)
    };
    redraw(cx);
    let full = alpha(cx);
    assert!(full > 0.0, "the arc drawn running");
    let mut gone = 0;
    for (running_now, readings) in [
        (false, [(25, 0.421_875), (50, 0.125), (75, 0.015_625)]),
        (true, [(25, 0.578_125), (50, 0.875), (75, 0.984_375)]),
    ] {
        running.set(running_now);
        frame(cx);
        for (at, want) in readings {
            cx.executor()
                .advance_clock(Duration::from_millis(at - gone));
            gone = at;
            cx.run_until_parked();
            frame(cx);
            let opacity = alpha(cx) / full;
            assert!(
                (opacity - want).abs() < 0.01,
                "running {running_now}, {at} ms: opacity {opacity}, K68's {want}"
            );
        }
        cx.executor().advance_clock(Duration::from_millis(200));
        cx.run_until_parked();
        frame(cx);
        gone = 0;
    }
}
