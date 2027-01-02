use native_theme::{Preset, ThemeContext, Transition};

use super::*;
use crate::widgets::text_field::tests::{TestResult, Timed, Window, assert_between, kde};

mod above;

const WIDTH: f32 = 200.0;
const AWAY: mouse::Cursor = mouse::Cursor::Unavailable;

/// A bar of `r` at `value` in a window `WIDTH` wide.
fn shown(r: &ResolvedTheme, value: Option<f32>) -> Result<Timed<'static>, crate::Unmapped> {
    let bar = ProgressBar::new(r, value)?;
    Ok(Timed::new(bar.into(), Size::new(WIDTH, 20.0)).unwrap_or_else(|e| panic!("{e}")))
}

/// The colour of `look`'s fill on white.
fn fill(look: &Look) -> [u8; 3] {
    let white = iced_core::Color::WHITE;
    let fill = look.clone().filled_over(white).fill().unwrap_or(white);
    let [red, green, blue, _] = fill.into_rgba8();
    [red, green, blue]
}

/// The columns of the bar's middle row in the colour `of`, in the frame `ms`
/// ms in.
fn filled(window: &mut Timed<'_>, ms: u64, of: [u8; 3]) -> Vec<u32> {
    let frame = window.at(ms, AWAY);
    (0..WIDTH as u32)
        .filter(|x| {
            let px = frame.px((*x, 2));
            px.iter().zip(of).all(|(a, b)| a.abs_diff(b) <= 1)
        })
        .collect()
}

/// kde-breeze's bar is 6 high (kde.md U53), filled from the left by its
/// value's share within the fill's line, from the right under a theme read
/// from right to left.
#[test]
fn a_known_value_fills_its_share_from_the_leading_end() -> TestResult {
    let ltr = kde();
    let rtl = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    for (r, want) in [(&ltr, 1..59), (&rtl, 141..199)] {
        let colour = fill(&progress_bar_look(r, true)?.fill);
        let mut window = shown(r, Some(0.3))?;
        assert_eq!(window.window.node.size(), Size::new(WIDTH, 6.0));
        assert_eq!(filled(&mut window, 0, colour), want.collect::<Vec<_>>());
        assert!(!window.redraw);
    }
    Ok(())
}

/// A fill shorter than it is high is the end of one 6 long, cut at the value
/// (Breeze's `drawProgressBarContentsControl`): at 1 % of 200 the same 2
/// columns as at 3 %, the rest the groove alone, mirrored from right to left.
#[test]
fn a_fill_shorter_than_high_is_cut_at_its_value() -> TestResult {
    let ltr = kde();
    let rtl = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    for (r, mirrored) in [(&ltr, false), (&rtl, true)] {
        let column = |window: &Timed<'_>, at: u32| {
            let x = if mirrored { WIDTH as u32 - 1 - at } else { at };
            (0..6).map(|y| window.px((x, y))).collect::<Vec<_>>()
        };
        let mut empty = shown(r, Some(0.0))?;
        let mut short = shown(r, Some(0.01))?;
        let mut whole = shown(r, Some(0.03))?;
        for window in [&mut empty, &mut short, &mut whole] {
            let _ = window.at(0, AWAY);
        }
        for at in 0..8 {
            let like = if at < 2 { &whole } else { &empty };
            for (got, want) in column(&short, at).into_iter().zip(column(like, at)) {
                assert_between(got, want, want, 0.0, &format!("{mirrored} {at}"));
            }
        }
        assert_ne!(column(&short, 1), column(&empty, 1), "{mirrored}");
    }
    Ok(())
}

/// Where the fill draws nothing, neither a short fill's cut nor a stripe's
/// makes a layer of its own, which would stay empty and cut away what the
/// window draws after the bar ([`Look::draws`]).
#[test]
fn a_fill_that_draws_nothing_makes_no_layer() -> TestResult {
    let r = kde();
    let nothing = Look::of(&native_theme::PartStyle::default(), "nothing", None)?;
    for value in [Some(0.01), None] {
        for empty in [false, true] {
            let mut bar = ProgressBar::new(&r, value)?;
            if empty {
                bar.look.fill = nothing.clone();
                bar.look.busy = nothing.clone();
                if let Some(stripes) = &mut bar.look.stripes {
                    stripes.second = nothing.clone();
                }
            }
            let mut window = Window::new(bar.into(), Size::new(WIDTH, 20.0))?;
            let _ = window.redraw_at(Instant::now());
            let clips = window.empty_clips(1.0)?;
            assert_eq!(clips, [], "{value:?}, the fill empty {empty}");
        }
    }
    Ok(())
}

/// Where the theme states no `progress_bar.short_fill`, a fill shorter than
/// it is high is iced's own bar's: one part of its own length in the fill's
/// corners, its far end rounded too, so at 1 % of 200 its second column is
/// not the body of a fill 6 long that Breeze's cut (K924) shows there; past
/// its two columns the groove alone, as past the cut.
#[test]
fn without_a_short_fill_a_short_fill_is_one_part() -> TestResult {
    let mut r = kde();
    assert_eq!(
        r.progress_bar.short_fill,
        Some(native_theme::ProgressShortFill::BreezeCut)
    );
    let column =
        |window: &Timed<'_>, at: u32| (0..6).map(|y| window.px((at, y))).collect::<Vec<_>>();
    let mut cut = shown(&r, Some(0.01))?;
    let _ = cut.at(0, AWAY);
    r.progress_bar.short_fill = None;
    let mut empty = shown(&r, Some(0.0))?;
    let mut short = shown(&r, Some(0.01))?;
    for window in [&mut empty, &mut short] {
        let _ = window.at(0, AWAY);
    }
    assert_ne!(column(&short, 0), column(&empty, 0), "drawn");
    assert_ne!(column(&short, 1), column(&cut, 1), "its far end rounded");
    for at in 2..8 {
        assert_eq!(column(&short, at), column(&empty, at), "{at}");
        assert_eq!(column(&cut, at), column(&empty, at), "the cut, {at}");
    }
    Ok(())
}

/// kde-breeze's fill states 0 ms: a new value is shown in the first frame
/// after it (kde-more.md K55).
#[test]
fn a_known_value_jumps() -> TestResult {
    let r = kde();
    let colour = fill(&progress_bar_look(&r, true)?.fill);
    let mut window = shown(&r, Some(0.3))?;
    let _ = window.at(0, AWAY);
    window
        .window
        .rebuild(ProgressBar::new(&r, Some(0.6))?.into());
    assert_eq!(
        filled(&mut window, 10, colour),
        (1..119).collect::<Vec<_>>()
    );
    assert!(!window.redraw);
    Ok(())
}

/// A fill that states a transition moves to its new value by it.
#[test]
fn a_stated_transition_moves_the_fill() -> TestResult {
    let mut look = progress_bar_look(&kde(), true)?;
    let colour = fill(&look.fill);
    let hundred = Transition {
        duration_ms: 100,
        delay_ms: 0,
        timing: native_theme::Timing::Linear,
    };
    look.motion = Motion::of(&kde(), Some(hundred), "test");
    let bar = |value| ProgressBar {
        look: Box::new(look.clone()),
        disabled: Box::new(look.clone()),
        enabled: true,
        value: Some(value),
        label: None,
        width: Length::Fill,
    };
    let mut window = Timed::new(bar(0.2).into(), Size::new(WIDTH, 20.0))?;
    window.window.rebuild(bar(0.6).into());
    assert_eq!(filled(&mut window, 0, colour), (1..39).collect::<Vec<_>>());
    assert_eq!(filled(&mut window, 50, colour), (1..79).collect::<Vec<_>>());
    assert!(window.redraw);
    assert_eq!(
        filled(&mut window, 100, colour),
        (1..119).collect::<Vec<_>>()
    );
    assert!(!window.redraw);
    Ok(())
}

/// A fill that states its fades, or that it has none, is at its new value at
/// once, whatever transition it states beside them (S §2.5).
#[test]
fn a_fill_with_stated_fades_jumps() -> TestResult {
    use native_theme::{PartPatch, ProgressBarRule, ThemePatch};
    let slow = Transition {
        duration_ms: 200,
        delay_ms: 0,
        timing: native_theme::Timing::Linear,
    };
    let moving = PartPatch::new().transition(Some(slow));
    for (part, jumps) in [
        (moving.clone(), false),
        (moving.clone().fades(None), true),
        (moving.fades(Some([].into())), true),
    ] {
        let patch = ThemePatch::new().progress_bar(ProgressBarRule::new().fill(part));
        let r = native_theme::Theme::preset(Preset::KdeBreeze)
            .with_patch(patch)
            .resolve(&ThemeContext::light());
        let colour = fill(&progress_bar_look(&r, true)?.fill);
        let mut window = shown(&r, Some(0.2))?;
        window
            .window
            .rebuild(ProgressBar::new(&r, Some(0.6))?.into());
        let to = if jumps { 119 } else { 39 };
        assert_eq!(filled(&mut window, 0, colour), (1..to).collect::<Vec<_>>());
        assert_eq!(window.redraw, !jumps);
    }
    Ok(())
}

/// A share outside 0 to 1 is held to it, one that is not a number fills
/// nothing.
#[test]
fn a_share_is_held_to_the_bar() -> TestResult {
    let r = kde();
    let colour = fill(&progress_bar_look(&r, true)?.fill);
    for (value, whole) in [
        (7.0, true),
        (f32::INFINITY, true),
        (-1.0, false),
        (f32::NAN, false),
    ] {
        let columns = filled(&mut shown(&r, Some(value))?, 0, colour).len();
        assert_eq!(columns, if whole { 198 } else { 0 }, "{value}");
    }
    Ok(())
}

/// A filled part is never shorter than the least width its fill states, at
/// the value 0 too, from the side reading starts at (MAC-CTL-9.4): 6 of 200
/// at 0 and at 1 % are what 3 % fills. Without the code the bar is empty at
/// 0.
#[test]
fn a_fill_has_its_least_length_at_nothing() -> TestResult {
    use native_theme::{PartPatch, ProgressBarRule, ThemePatch};
    let least = PartPatch::new().min_size([Some(6.0), None]);
    for direction in [Direction::Ltr, Direction::Rtl] {
        let plain = native_theme::Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_direction(direction));
        let mut r = plain.clone();
        r.apply_patch(&ThemePatch::new().progress_bar(ProgressBarRule::new().fill(least.clone())));
        let colour = fill(&progress_bar_look(&r, true)?.fill);
        let of = |r: &ResolvedTheme, value| -> Result<Vec<u32>, crate::Unmapped> {
            Ok(filled(&mut shown(r, Some(value))?, 0, colour))
        };
        let want = of(&plain, 0.03)?;
        assert!(!want.is_empty() && of(&plain, 0.0)?.is_empty());
        for value in [0.0, 0.01] {
            assert_eq!(of(&r, value)?, want, "{direction:?}, {value}");
        }
        assert_eq!(of(&r, 0.3)?, of(&plain, 0.3)?);
    }
    Ok(())
}

/// Backlog 3606: a bar is at least `progress_bar.track`'s least width
/// (`min_size[0]`) wide where the theme states one, also where it is given
/// less, and as wide as it is given where it is given more.
#[test]
fn a_bar_is_at_least_its_stated_least_width() -> TestResult {
    use native_theme::{PartPatch, ProgressBarRule, ThemePatch};
    let least = PartPatch::new().min_size([Some(150.0), None]);
    let patch = ThemePatch::new().progress_bar(ProgressBarRule::new().track(least));
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    assert_eq!(progress_bar_look(&r, true)?.min_width, Some(150.0));
    for (given, want) in [(50.0, 150.0), (180.0, 180.0)] {
        let bar = ProgressBar::new(&r, Some(0.5))?.width(Length::Fixed(given));
        let element: crate::widgets::text_field::tests::El<'_> =
            iced_widget::row![bar, iced_widget::Space::new()].into();
        let window = Window::new(element, Size::new(WIDTH, 20.0))?;
        let groove = iced_core::Layout::new(&window.node)
            .children()
            .next()
            .ok_or("no bar")?
            .bounds();
        assert_eq!(groove.width, want, "given {given}");
    }
    Ok(())
}

/// A bar's groove, its text's box, the room that text takes and the bar's
/// height ([`laid`]).
type Laid = (Rectangle, Option<Rectangle>, f32, f32);

/// The bar of `value` and `label` in a window 280 wide.
fn laid(
    r: &ResolvedTheme,
    value: Option<f32>,
    label: &str,
) -> Result<Laid, Box<dyn std::error::Error>> {
    let bar = ProgressBar::new(r, value)?.label(label);
    let line = bar.look.label.clone();
    let window = Window::new(bar.into(), Size::new(280.0, 40.0))?;
    let mut parts = Layout::new(&window.node).children();
    let groove = parts.next().ok_or("no groove")?.bounds();
    let room = line.size_of("100%", &window.renderer).width;
    let own = line.size_of(label, &window.renderer).width;
    Ok((
        groove,
        parts.next().map(|text| text.bounds()),
        room.max(own).ceil(),
        window.node.size().height,
    ))
}

/// Breeze's text (K237): 2 from the bar's edge a box as wide as "100%",
/// wider for a longer text, the text centred in it, the groove ending 4
/// before it, mirrored from right to left; a busy bar has neither the text
/// nor its room, an empty text keeps it.
#[test]
fn the_value_s_text_stands_at_the_bar_s_end() -> TestResult {
    let ltr = kde();
    let rtl = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    for label in ["7%", "100%", "Copying 72 of 100", ""] {
        for (r, mirrored) in [(&ltr, false), (&rtl, true)] {
            let (groove, text, room, height) = laid(r, Some(0.07), label)?;
            let text = text.ok_or("no text")?;
            assert_eq!((groove.width, groove.height), (280.0 - room - 6.0, 6.0));
            assert_eq!(height, 18.0, "the text's line");
            assert_eq!(groove.y, 6.0);
            let (start, middle) = if mirrored {
                (room + 6.0, 2.0 + room / 2.0)
            } else {
                (0.0, 278.0 - room / 2.0)
            };
            assert_eq!(groove.x, start, "{label:?} {mirrored}");
            assert!((text.center_x() - middle).abs() < 0.01, "{label:?}");
        }
    }
    let (groove, text, _, height) = laid(&ltr, None, "7%")?;
    assert_eq!((groove.width, groove.height, height), (280.0, 6.0, 6.0));
    assert!(text.is_none(), "a busy bar's text");
    Ok(())
}

/// A theme that states no `progress_bar.label_layout` (kde-breeze's other
/// data kept) lays the value's text in a box of its own width, not
/// "100%"'s (K237 is Qt's): "7%"'s groove ends 4 before the text, which
/// ends 2 before the bar's edge, and an empty text keeps no room.
#[test]
fn a_bar_s_text_has_its_own_box_where_no_label_layout_is_stated() -> TestResult {
    let mut r = kde();
    r.progress_bar.label_layout = None;
    let bar = ProgressBar::new(&r, Some(0.07))?.label("7%");
    let line = bar.look.label.clone();
    let window = Window::new(bar.into(), Size::new(280.0, 40.0))?;
    let own = line.size_of("7%", &window.renderer).width;
    let whole = line.size_of("100%", &window.renderer).width;
    assert!(own < whole, "7% {own}, 100% {whole}");
    let mut parts = Layout::new(&window.node).children();
    let groove = parts.next().ok_or("no groove")?.bounds();
    let text = parts.next().ok_or("no text")?.bounds();
    assert_eq!(groove.width, 280.0 - own - 6.0);
    assert!(
        (text.center_x() - (278.0 - own / 2.0)).abs() < 0.01,
        "{text:?}"
    );
    let (groove, _, _, _) = laid(&r, Some(0.07), "")?;
    assert_eq!(groove.width, 280.0 - 6.0, "an empty text");
    Ok(())
}

/// Under every preset that states no `progress_bar.label` (material-3
/// among them) the value's text is lettered in the theme's body text,
/// enabled or not, and in the label's under the others.
#[test]
fn a_bar_s_text_is_the_body_s_where_the_theme_states_none() -> TestResult {
    for preset in Preset::ALL {
        let r = native_theme::Theme::preset(*preset).resolve(&ThemeContext::light());
        let lettered = |style| TextLine::new(&r, style, "");
        let own = r.progress_bar.label(WidgetState::NONE);
        let stated = own.stated != native_theme::TextStated::default();
        assert!(!stated || *preset != Preset::Material3, "{preset:?}");
        let want = if stated {
            lettered(&own)
        } else {
            lettered(&r.typography.body)
        };
        for enabled in [true, false] {
            let label = progress_bar_look(&r, enabled)?.label;
            let plain = label.color_maybe(None::<iced_core::Color>);
            assert_eq!(plain, want, "{preset:?}, enabled {enabled}");
        }
    }
    Ok(())
}

/// The groove ends `progress_bar.label_gap` before the text, where the
/// theme states none `layout.widget_gap`, and against it where it states
/// neither, in both reading directions.
#[test]
fn a_bar_s_text_stands_the_widget_gap_off_where_no_label_gap_is_stated() -> TestResult {
    let mut unstated = 0;
    for preset in Preset::ALL {
        for direction in [Direction::Ltr, Direction::Rtl] {
            let context = ThemeContext::light().with_direction(direction);
            let mut r = native_theme::Theme::preset(*preset).resolve(&context);
            r.progress_bar.label_layout = None;
            let between = |r: &ResolvedTheme| -> Result<f32, Box<dyn std::error::Error>> {
                let (groove, text, _, _) = laid(r, Some(0.72), "72%")?;
                let text = text.ok_or("no text")?;
                Ok(match direction {
                    Direction::Rtl => groove.x - text.x - text.width,
                    _ => text.x - groove.x - groove.width,
                })
            };
            let near = |got: f32, want: f32| (got - want).abs() < 0.01;
            let gap = r.layout.widget_gap.ok_or("no widget gap")?;
            assert!(gap > 0.0, "{preset:?}");
            if let Some(own) = r.progress_bar.label_gap {
                let got = between(&r)?;
                assert!(near(got, own), "{preset:?} {direction:?}: {got}, not {own}");
                r.progress_bar.label_gap = None;
            } else {
                unstated += 1;
            }
            let got = between(&r)?;
            assert!(near(got, gap), "{preset:?} {direction:?}: {got}, not {gap}");
            r.layout.widget_gap = None;
            let got = between(&r)?;
            assert!(near(got, 0.0), "{preset:?} {direction:?}: {got}, not 0");
        }
    }
    assert!(unstated > 0, "every preset states progress_bar.label_gap");
    Ok(())
}

/// The fill is the value's share of the shorter groove, and a disabled bar
/// draws its fill and its text in the theme's disabled colours (K223,
/// K237).
#[test]
fn a_disabled_bar_asks_every_part_so() -> TestResult {
    let r = kde();
    let sum = |[red, green, blue]: [u8; 3]| u32::from(red) + u32::from(green) + u32::from(blue);
    let mut darkest = Vec::new();
    for (enabled, state) in [(true, WidgetState::NONE), (false, WidgetState::DISABLED)] {
        let bar = ProgressBar::new(&r, Some(0.5))?
            .label("50%")
            .enabled(enabled);
        let mut window = Timed::new(bar.into(), Size::new(280.0, 18.0))?;
        let parts: Vec<Rectangle> = Layout::new(&window.window.node)
            .children()
            .map(|part| part.bounds())
            .collect();
        let [groove, text] = parts[..] else {
            return Err("a groove and a text".into());
        };
        let frame = window.at(0, AWAY);
        let look = progress_bar_look(&r, enabled)?;
        assert_eq!(frame.px((20, 9)), fill(&look.fill), "{state:?}");
        let end = (groove.width / 2.0) as u32;
        assert_ne!(frame.px((end + 2, 9)), fill(&look.fill), "{state:?}");
        let ink = crate::text_color_of(&r.progress_bar.label(state)).ok_or("no text colour")?;
        let [red, green, blue, _] = ink.into_rgba8();
        let least = (text.x as u32..(text.x + text.width) as u32)
            .flat_map(|x| (0..18).map(move |y| (x, y)))
            .map(|at| sum(frame.px(at)))
            .min()
            .ok_or("no pixel")?;
        let stated = sum([red, green, blue]);
        assert!(least + 3 >= stated, "{state:?}: {least}, {stated}");
        darkest.push((least, stated));
    }
    let [(enabled, _), (_, disabled)] = darkest[..] else {
        return Err("two bars".into());
    };
    assert!(enabled < disabled, "the enabled text is the darker");
    Ok(())
}

/// A disabled bar of unknown value is one colour over its length (kde-more.md
/// K223): the first stripes' is the second ones' too, in both schemes.
#[test]
fn a_disabled_busy_bar_is_one_colour() -> TestResult {
    for context in [ThemeContext::light(), ThemeContext::dark()] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&context);
        let second = (r.progress_bar.indeterminate_stripes)
            .and_then(|stripes| stripes.disabled_color)
            .ok_or("no second stripes")?;
        let [red, green, blue, _] = crate::to_color(second).into_rgba8();
        let bar = ProgressBar::new(&r, None)?.enabled(false);
        let mut window = Timed::new(bar.into(), Size::new(WIDTH, 20.0))?;
        // The first and the last column are the round ends' rims.
        let mut columns = filled(&mut window, 0, [red, green, blue]);
        columns.retain(|x| (1..WIDTH as u32 - 1).contains(x));
        assert_eq!(columns, (1..WIDTH as u32 - 1).collect::<Vec<_>>());
    }
    Ok(())
}

/// kde-breeze's busy bar `bar` of `r`: its window, and the colour of its
/// second stripes on white.
fn busy_of(r: &ResolvedTheme) -> Result<(Timed<'static>, [u8; 3]), Box<dyn std::error::Error>> {
    let stripes = r
        .progress_bar
        .indeterminate_stripes
        .ok_or("kde-breeze states stripes")?;
    let [red, green, blue, _] = crate::to_color(stripes.color).into_rgba8();
    let window = Timed::new(ProgressBar::new(r, None)?.into(), Size::new(WIDTH, 20.0))?;
    Ok((window, [red, green, blue]))
}

/// K56: kde-breeze's busy bar in bands of 14 in turn in the busy fill and
/// the stripes' colour; the bands move one pair of 28 in 800 ms in reading
/// direction, so 400 ms on each band is the other's colour and 800 ms on
/// they stand where they stood; a redraw is asked for the next pixel.
#[test]
fn the_busy_bar_s_stripes_move_a_pair_in_the_period() -> TestResult {
    let r = kde();
    let (mut window, second) = busy_of(&r)?;
    let at_0 = filled(&mut window, 0, second);
    assert!(
        matches!(window.asked, window::RedrawRequest::At(_)),
        "the next step asked for at its time: {:?}",
        window.asked
    );
    let at_400 = filled(&mut window, 400, second);
    let at_800 = filled(&mut window, 800, second);
    // Half of the inner columns, give or take a band's edge at each end.
    let inner = (WIDTH as usize).saturating_sub(4);
    assert!(at_0.len().abs_diff(inner / 2) <= 15, "{at_0:?}");
    assert_eq!(at_0, at_800, "a whole period on");
    // Away from the ends, a column is in the second colour at 0 ms if and
    // only if it is not at 400 ms.
    for x in 20..(WIDTH as u32 - 20) {
        assert_ne!(at_0.contains(&x), at_400.contains(&x), "column {x}");
    }
    // Bands 14 wide: a run of second-colour columns away from the ends.
    let runs = runs_of(&at_0);
    assert!(
        runs.iter()
            .filter(|(from, _)| *from > 20)
            .all(|(_, n)| *n <= 14),
        "{runs:?}"
    );
    assert!(runs.iter().any(|(_, n)| *n == 14), "{runs:?}");
    Ok(())
}

/// The runs of consecutive columns in `columns`: where each starts and how
/// long it is.
fn runs_of(columns: &[u32]) -> Vec<(u32, u32)> {
    let mut runs: Vec<(u32, u32)> = Vec::new();
    for &x in columns {
        match runs.last_mut() {
            Some((from, n)) if *from + *n == x => *n += 1,
            _ => runs.push((x, 1)),
        }
    }
    runs
}

/// From right to left the bands move to the left: the right-to-left bar is
/// the left-to-right one mirrored at each time, and 200 ms on (a quarter of
/// the period, 7 pixels) the left-to-right one's bands stand 7 further
/// right.
#[test]
fn right_to_left_the_stripes_move_to_the_left() -> TestResult {
    let ltr = kde();
    let rtl = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    let (mut left, second) = busy_of(&ltr)?;
    let (mut right, _) = busy_of(&rtl)?;
    let last = WIDTH as u32 - 1;
    for ms in [0, 200] {
        let from_left = filled(&mut left, ms, second);
        let mirrored: Vec<u32> = filled(&mut right, ms, second)
            .into_iter()
            .map(|x| last - x)
            .rev()
            .collect();
        let inner = |columns: Vec<u32>| -> Vec<u32> {
            columns
                .into_iter()
                .filter(|x| (20..last - 20).contains(x))
                .collect()
        };
        assert_eq!(inner(from_left), inner(mirrored), "{ms} ms");
    }
    let before = filled(&mut left, 0, second);
    let after = filled(&mut left, 200, second);
    let moved: Vec<u32> = before
        .iter()
        .map(|x| x + 7)
        .filter(|x| (30..last - 30).contains(x))
        .collect();
    let after: Vec<u32> = after
        .into_iter()
        .filter(|x| (30..last - 30).contains(x))
        .collect();
    assert_eq!(moved, after, "a quarter of a pair to the right");
    Ok(())
}

/// Where the theme states `progress_bar.indeterminate_reversed` the bands
/// move against the reading direction (K532): 200 ms on (a quarter of the
/// period, 7 pixels) a left-to-right bar's bands stand 7 further left.
#[test]
fn reversed_stripes_move_against_the_reading_direction() -> TestResult {
    let mut backwards = kde();
    backwards.progress_bar.indeterminate_reversed = Some(true);
    let (mut back, second) = busy_of(&backwards)?;
    let last = WIDTH as u32 - 1;
    let inner = |columns: Vec<u32>| -> Vec<u32> {
        columns
            .into_iter()
            .filter(|x| (30..last - 30).contains(x))
            .collect()
    };
    let before = filled(&mut back, 0, second);
    let after = filled(&mut back, 200, second);
    let moved: Vec<u32> = before
        .iter()
        .filter_map(|x| x.checked_sub(7))
        .filter(|x| (30..last - 30).contains(x))
        .collect();
    assert_eq!(moved, inner(after), "a quarter of a pair to the left");
    Ok(())
}

/// kde-breeze's busy bar moves whatever the motion preference is
/// (`progress_bar.indeterminate_ignores_motion`, K56, K110: the stripes
/// still move at `AnimationDurationFactor` 0): under reduced and no motion
/// they move a band in half the period as under full motion.
#[test]
fn kde_breezes_stripes_move_under_every_motion() -> TestResult {
    for motion in [MotionPreference::Reduced, MotionPreference::None] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_motion(motion));
        assert_eq!(r.progress_bar.indeterminate_ignores_motion, Some(true));
        let (mut window, second) = busy_of(&r)?;
        let at_0 = filled(&mut window, 0, second);
        assert!(
            matches!(window.asked, window::RedrawRequest::At(_)),
            "{motion:?}: the next step asked for"
        );
        assert_ne!(filled(&mut window, 400, second), at_0, "{motion:?}: moved");
    }
    Ok(())
}

/// A period of 0 stands still also where the stripes ignore the motion
/// preference: under reduced and no motion kde-breeze's bar with
/// `indeterminate_period_ms` 0 asks no redraw and keeps its stripes where
/// they are.
#[test]
fn a_period_of_zero_stands_still_under_every_motion() -> TestResult {
    for motion in [MotionPreference::Reduced, MotionPreference::None] {
        let mut r = native_theme::Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_motion(motion));
        assert_eq!(r.progress_bar.indeterminate_ignores_motion, Some(true));
        r.progress_bar.indeterminate_period_ms = Some(0);
        let (mut window, second) = busy_of(&r)?;
        let at_0 = filled(&mut window, 0, second);
        assert_eq!(
            window.asked,
            window::RedrawRequest::Wait,
            "{motion:?}: no step asked for"
        );
        assert!(!at_0.is_empty(), "{motion:?}: the stripes are drawn");
        assert_eq!(
            filled(&mut window, 400, second),
            at_0,
            "{motion:?}: standing still"
        );
    }
    Ok(())
}

/// Under reduced motion where the theme does not state that the stripes
/// ignore it, and disabled (both stripes one colour, K223), the busy bar
/// stands still and asks no redraw; still, the reduced one keeps its
/// stripes.
#[test]
fn still_stripes_ask_no_redraw() -> TestResult {
    let mut reduced = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_motion(MotionPreference::Reduced));
    reduced.progress_bar.indeterminate_ignores_motion = None;
    let (mut window, second) = busy_of(&reduced)?;
    let at_0 = filled(&mut window, 0, second);
    assert_eq!(window.asked, window::RedrawRequest::Wait, "reduced motion");
    assert!(!at_0.is_empty(), "the stripes are drawn");
    assert_eq!(filled(&mut window, 400, second), at_0, "standing still");

    let r = kde();
    let bar = ProgressBar::new(&r, None)?.enabled(false);
    let mut window = Timed::new(bar.into(), Size::new(WIDTH, 20.0))?;
    let _ = window.at(0, AWAY);
    assert_eq!(window.asked, window::RedrawRequest::Wait, "disabled");
    Ok(())
}

/// `bar` at `scale`, 2 below the window's top (off the pixel grid at 1.25),
/// drawn once: the shot and its width in pixels.
fn shot_of(bar: ProgressBar, scale: f32) -> Result<(Vec<u8>, usize), Box<dyn std::error::Error>> {
    let placed: crate::widgets::text_field::tests::El<'_> = iced_widget::container(bar)
        .padding(iced_core::Padding {
            top: 2.0,
            ..iced_core::Padding::ZERO
        })
        .into();
    let mut window = Window::new(
        crate::window_scale(Some(scale), placed),
        Size::new(WIDTH, 20.0),
    )?;
    let _ = window.redraw_at(Instant::now());
    let shot = window.shot(scale);
    Ok((shot, (WIDTH * scale).round() as usize))
}

/// The pixels of column `x` of `shot`, `width` wide, top to bottom.
fn column(shot: &[u8], width: usize, x: usize) -> Vec<[u8; 4]> {
    let (pixels, _) = shot.as_chunks::<4>();
    pixels.iter().skip(x).step_by(width).copied().collect()
}

/// At scales 1 and 1.25, the groove off the pixel grid, every column of the
/// striped bar is the same column of the bar drawn whole in the busy fill or
/// of it drawn whole in the stripes' colour, its partly covered edge rows
/// and the rounded ends included: the bands keep the bar's outline.
#[test]
fn the_stripes_keep_the_bar_s_outline() -> TestResult {
    let r = kde();
    for scale in [1.0, 1.25] {
        let striped = ProgressBar::new(&r, None)?;
        let mut first = ProgressBar::new(&r, None)?;
        let stripes = first
            .look
            .stripes
            .take()
            .ok_or("kde-breeze states stripes")?;
        let mut second = ProgressBar::new(&r, None)?;
        second.look.stripes = None;
        second.look.busy = stripes.second;
        let (striped, width) = shot_of(striped, scale)?;
        let (first, _) = shot_of(first, scale)?;
        let (second, _) = shot_of(second, scale)?;
        let near = |a: &[[u8; 4]], b: &[[u8; 4]]| {
            a.iter()
                .zip(b)
                .all(|(a, b)| a.iter().zip(b).all(|(a, b)| a.abs_diff(*b) <= 1))
        };
        let (mut in_first, mut in_second) = (0, 0);
        for x in 0..width {
            let got = column(&striped, width, x);
            let whole_first = column(&first, width, x);
            let whole_second = column(&second, width, x);
            if near(&got, &whole_first) {
                in_first += 1;
            } else if near(&got, &whole_second) {
                in_second += 1;
            } else {
                return Err(format!("{scale}: column {x} is neither: {got:?}").into());
            }
        }
        assert!(
            in_first > 0 && in_second > 0,
            "{scale}: {in_first} {in_second}"
        );
    }
    Ok(())
}

/// A busy bar out of the window's view asks no frame for its stripes.
#[test]
fn a_busy_bar_out_of_view_asks_no_frame() -> TestResult {
    let r = kde();
    let below: crate::widgets::text_field::tests::El<'_> =
        iced_widget::container(ProgressBar::new(&r, None)?)
            .padding(iced_core::Padding {
                top: 100.0,
                ..iced_core::Padding::ZERO
            })
            .into();
    let mut window = Timed::new(below, Size::new(WIDTH, 20.0))?;
    let _ = window.at(0, AWAY);
    assert_eq!(window.asked, window::RedrawRequest::Wait);
    let (mut shown, _) = busy_of(&r)?;
    let _ = shown.at(0, AWAY);
    assert!(matches!(shown.asked, window::RedrawRequest::At(_)));
    Ok(())
}

/// One pair of 14 px stripes is 28 physical pixels at scale 1 and 35 at
/// 1.25; at a period of 800 ms the pixel steps come every 800 / 28 ms, the
/// next one asked at its own time, up to a nanosecond.
#[test]
fn the_steps_fall_on_whole_pixels() {
    assert_eq!(pair_of(14.0, 1.0), 28);
    assert_eq!(pair_of(14.0, 1.25), 35);
    assert_eq!(pair_of(0.1, 1.0), 2);
    let period = Duration::from_millis(800);
    assert_eq!(steps_in(Duration::from_millis(400), period, 28), 14);
    assert_eq!(steps_in(Duration::from_millis(28), period, 28), 0);
    assert_eq!(steps_in(Duration::from_millis(29), period, 28), 1);
    let start = Instant::now();
    // The 15th pixel's step: 15 · 800 / 28 ms, 428.571429 ms, up.
    assert_eq!(
        step_at(start, 14, period, 28).map(|at| at - start),
        Some(Duration::from_nanos(428_571_429))
    );
}

/// Every preset's bar can be drawn, its groove in the theme's colour.
#[test]
fn every_presets_bar_is_drawn() -> TestResult {
    for preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(*preset).resolve(&context);
            for (enabled, state) in [(true, WidgetState::NONE), (false, WidgetState::DISABLED)] {
                let look = progress_bar_look(&r, enabled)?;
                let track = r.progress_bar.track(state);
                let stated = crate::fill_of(&track, "progress_bar.track")?;
                assert_eq!(look.track.fill(), stated, "{preset:?} {state:?}");
            }
            let _ = shown(&r, Some(0.5))?.at(0, AWAY);
        }
    }
    Ok(())
}
