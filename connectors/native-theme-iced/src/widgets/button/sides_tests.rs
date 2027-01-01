//! A disabled button whose line has sides of its own.

use iced_core::{Background, Color, Point};
use native_theme::{
    ButtonRule, Color as Model, Corners, Paint, PartPatch, Preset, Stroke, StrokeAlign, StrokeSide,
    ThemeContext, ThemePatch,
};

use super::*;
use crate::paint::tests::Recorder;
use crate::scale::with_scale;
use crate::to_color;
use crate::toolkit::styles::{composite_over, faded};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const BOUNDS: Rectangle = Rectangle {
    x: 10.0,
    y: 10.0,
    width: 60.0,
    height: 24.0,
};
const FILL: Model = Model::new(0.9, 0.95, 1.0, 1.0);
const LINE: Model = Model::new(0.0, 0.0, 0.0, 0.2);
const ACCENT: Model = Model::new(0.0, 0.4, 0.8, 1.0);

/// What a button of `r` at `state` paints down its middle column, over
/// nothing.
fn column(r: &ResolvedTheme, state: WidgetState) -> Result<Vec<Color>, Box<dyn std::error::Error>> {
    let label = iced_widget::text("Label");
    let button: Button<'static, (), iced::Renderer> = Button::new(r, ButtonKind::Plain, label)?;
    let look = body_look(&button.style, &button.look, false, &Theme::Light, state);
    let mut recorder = Recorder::default();
    with_scale(Some(1.0), || {
        paint_part(&mut recorder, BOUNDS, &look.without_shadows());
    });
    let at = |row: u8| Point::new(BOUNDS.center_x(), BOUNDS.y + f32::from(row) + 0.5);
    Ok((0..24)
        .map(|row| {
            (recorder.0.iter())
                .filter(|(quad, _)| quad.bounds.contains(at(row)))
                .fold(Color::TRANSPARENT, |under, (_, fill)| match fill {
                    Background::Color(color) => composite_over(*color, under),
                    Background::Gradient(_) => under,
                })
        })
        .collect())
}

/// Adwaita's button with a line of its own at the bottom, `bottom` wide, and
/// `more` laid over, disabled at half its opacity.
fn lined(bottom: f32, more: ThemePatch) -> ResolvedTheme {
    let side = |width, color| StrokeSide {
        width,
        paint: Paint::Solid(color),
    };
    let stroke = Stroke::sides(
        side(1.0, LINE),
        side(1.0, LINE),
        side(bottom, ACCENT),
        side(1.0, LINE),
        StrokeAlign::Inside,
    );
    let body = PartPatch::new()
        .fill(Paint::Solid(FILL))
        .stroke(stroke)
        .corners(Corners::uniform(4.0));
    let mut r = native_theme::Theme::preset(Preset::Adwaita)
        .with_patch(ThemePatch::new().button(ButtonRule::new().body(body)))
        .with_patch(more)
        .resolve(&ThemeContext::light());
    r.button.disabled_opacity = Some(0.5);
    r
}

fn near(got: &[Color], want: &[Color]) -> bool {
    got.len() == want.len()
        && got.iter().zip(want).all(|(got, want)| {
            let apart = [
                got.r - want.r,
                got.g - want.g,
                got.b - want.b,
                got.a - want.a,
            ];
            // A colour of half alpha keeps half the steps of its channels.
            apart.iter().all(|d| d.abs() < 2.5 / 255.0)
        })
}

/// Disabled, a button with a bottom line of its own is its enabled self at
/// half its opacity, each side in its own colour: with a bottom 2 wide,
/// which iced's border has no stand-in for, and with one as wide as the
/// other three, whose stand-in is theirs. The first kept its line at full
/// strength, the second drew the bottom in the other sides' colour.
#[test]
fn a_disabled_buttons_sides_fade_with_it() -> TestResult {
    for bottom in [2.0, 1.0] {
        let r = lined(bottom, ThemePatch::new());
        let rest = column(&r, WidgetState::NONE)?;
        assert_eq!(rest.last(), Some(&to_color(ACCENT)), "{bottom}");
        let want: Vec<Color> = rest.iter().map(|color| faded(*color, 0.5)).collect();
        let drawn = column(&r, WidgetState::DISABLED)?;
        assert!(near(&drawn, &want), "{bottom}: {drawn:?}, not {want:?}");
    }
    Ok(())
}

/// A disabled button filled in a colour of its own, which is drawn as
/// stated, has the line at rest at half its opacity over that fill.
#[test]
fn a_disabled_fill_of_its_own_keeps_its_strength_under_the_faded_sides() -> TestResult {
    let own = Model::new(0.5, 0.5, 0.5, 1.0);
    let rule = ButtonRule::new()
        .states(WidgetState::DISABLED)
        .body(PartPatch::new().fill(Paint::Solid(own)));
    for bottom in [2.0, 1.0] {
        let r = lined(bottom, ThemePatch::new().button(rule.clone()));
        let over = |line: Model| composite_over(faded(to_color(line), 0.5), to_color(own));
        let drawn = column(&r, WidgetState::DISABLED)?;
        let ends = [drawn.first(), drawn.get(12), drawn.last()].map(Option::<&Color>::copied);
        let [Some(top), Some(middle), Some(foot)] = ends else {
            return Err("no column".into());
        };
        let want = [over(LINE), to_color(own), over(ACCENT)];
        assert!(
            near(&[top, middle, foot], &want),
            "{bottom}: {drawn:?}, not {want:?}"
        );
    }
    Ok(())
}
