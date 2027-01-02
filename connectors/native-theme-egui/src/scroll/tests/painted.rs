//! The width the groove is painted in, `scrollbar.track_painted_width`.

use super::*;

fn patched(patch: &str, direction: Direction) -> ResolvedTheme {
    let patch = native_theme::ThemePatch::from_toml(patch).unwrap();
    let theme = Theme::preset(Preset::KdeBreeze).with_patch(patch);
    theme.resolve(&ThemeContext::light().with_direction(direction))
}

/// Without it the fill would be the whole groove's 21 and its line at the groove's edge.
#[test]
fn the_groove_is_painted_in_the_stated_width() {
    let stated = "[widgets.scrollbar]\ntrack_painted_width = 13.0\n";
    for direction in [Direction::Ltr, Direction::Rtl] {
        let whole = View::new(&patched("", direction), true).at(0.0, to(AWAY));
        let mut view = View::new(&patched(stated, direction), true);
        let bar = view.at(0.0, to(AWAY));
        assert_eq!(bar.groove.x_range(), egui::Rangef::new(203.0, 216.0));
        assert_eq!(bar.groove.y_range(), whole.groove.y_range());
        let lines = Rect::from_x_y_ranges(203.0..=204.0, bar.groove.y_range());
        assert_eq!(bar.lines, [(lines, whole.lines[0].1)]);
        assert_eq!(bar.track, whole.track);
        // the handle and the pointer keep the groove's own width
        assert_eq!(bar.handle, whole.handle);
        let edge = pos2(200.0, VIEW.bottom() - 5.0);
        view.at(100.0, to(edge));
        view.at(200.0, button(edge, true));
        assert!(view.pressed, "beside what is painted");
    }
}

/// Without the cut the fill would lie over the content beside the bar.
#[test]
fn a_width_over_the_grooves_is_cut_to_it() {
    let wide = patched(
        "[widgets.scrollbar]\ntrack_painted_width = 40.0\n",
        Direction::Ltr,
    );
    let bar = View::new(&wide, true).at(0.0, to(AWAY));
    assert_eq!(bar.groove, Rect::from_min_max(pos2(199.0, 20.0), VIEW.max));
}

/// The width of egui's own groove under the pointer, in a bar laid over the content, and its
/// middle across.
fn floating(patch: &str) -> Option<(f32, f32)> {
    let patch = format!("[widgets.scrollbar]\noverlay_mode = true\n{patch}");
    let mut view = View {
        ctx: installed(&patched(&patch, Direction::Ltr)),
        focused: true,
        content: vec2(100.0, 600.0),
        id: egui::Id::NULL,
        offset: egui::Vec2::ZERO,
        pressed: false,
    };
    let on = pos2(VIEW.right() - 3.0, VIEW.center().y);
    let mut shapes = Vec::new();
    for n in 0..20 {
        shapes = view.pass(100.0 * f64::from(n), to(on));
    }
    shapes
        .windows(2)
        .find_map(|pair| match (&pair[0].shape, &pair[1].shape) {
            (Shape::Rect(track), Shape::Vec(_)) => {
                Some((track.rect.width(), track.rect.center().x))
            }
            _ => None,
        })
}

/// A bar laid over the content keeps egui's groove, which would stay as wide as the bar.
#[test]
fn a_floating_bars_groove_is_narrowed_too() {
    let (whole, middle) = floating("").expect("a groove");
    assert_eq!(whole, 21.0);
    assert_eq!(
        floating("track_painted_width = 13.0\n"),
        Some((13.0, middle))
    );
}
