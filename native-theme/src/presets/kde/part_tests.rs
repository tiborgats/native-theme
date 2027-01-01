//! The parts Breeze and Kirigami draw nothing on, or lay with no room of their own, which the
//! preset says, so that no toolkit fills them in by itself.

use super::*;

use crate::preset::Theme;
use crate::style::PartStated;

const NONE: WidgetState = WidgetState::NONE;

fn both_schemes() -> [ResolvedTheme; 2] {
    [ThemeContext::light(), ThemeContext::dark()]
        .map(|ctx| Theme::preset(Preset::KdeBreeze).resolve(&ctx))
}

/// At rest no line is drawn round a row's highlight, a side bar's row, a menu's (kde-more.md K862,
/// K1290), a menu bar's title (K171, K809) and a combo box's row (K132, K1282). Without it a
/// toolkit's own line stood round each.
#[test]
fn a_row_at_rest_has_no_line() {
    for theme in both_schemes() {
        for (what, part) in [
            ("row's highlight", theme.list.highlight(NONE)),
            ("side bar row", theme.sidebar.item(NONE)),
            ("menu item", theme.menu.item(NONE)),
            ("menu bar title", theme.menu_bar.item(NONE)),
            ("combo box row", theme.combo_box.item(NONE)),
        ] {
            assert!(part.stated.contains(PartStated::STROKE), "{what}");
            assert_eq!(part.stroke, Stroke::None, "{what}");
        }
    }
}

/// A title bar's buttons have no outline, at rest, under the pointer and pressed (kde-more.md
/// K1124, K1128). Without it a toolkit's own button line stood round the circle.
#[test]
fn a_caption_button_has_no_outline() {
    for theme in both_schemes() {
        for kind in [
            CaptionButtonKind::Minimize,
            CaptionButtonKind::Maximize,
            CaptionButtonKind::Restore,
            CaptionButtonKind::Close,
        ] {
            for state in [NONE, WidgetState::HOVER, WidgetState::PRESSED] {
                let button = theme.window.caption_button(kind, state);
                assert!(button.stated.contains(PartStated::STROKE), "{kind:?}");
                assert_eq!(button.stroke, Stroke::None, "{kind:?} {state:?}");
            }
        }
    }
}

/// A tool button, a combo box's row and an expander draw no fill at rest (kde-more.md K268, K821,
/// K1282; kde.md D23, U90), and a tool button pressed or checked still its own. Without it a
/// toolkit's own fill stood under them.
#[test]
fn the_parts_with_no_fill_at_rest_say_so() {
    for theme in both_schemes() {
        for (what, part) in [
            ("tool button", theme.toolbar.button(NONE)),
            ("combo box row", theme.combo_box.item(NONE)),
            ("expander", theme.expander.container(NONE)),
            ("expander's header", theme.expander.header(NONE)),
        ] {
            assert!(part.stated.contains(PartStated::FILL), "{what}");
            assert_eq!(part.fill, Paint::None, "{what}");
        }
        for state in [WidgetState::PRESSED, WidgetState::CHECKED] {
            let fill = theme.toolbar.button(state).fill;
            assert!(matches!(fill, Paint::Solid(_)), "{state:?}: {fill:?}");
        }
    }
}

/// The handles of a scroll bar and of a switch and a combo box's row throw no shadow (kde-more.md
/// K215, K344, K867, K132). Without it a toolkit's own shadow lay under them.
#[test]
fn the_parts_with_no_shadow_say_so() {
    for theme in both_schemes() {
        for (what, part) in [
            ("scroll bar's handle", theme.scrollbar.thumb(NONE)),
            ("switch's handle", theme.switch.thumb(NONE)),
            ("combo box row", theme.combo_box.item(NONE)),
        ] {
            assert!(part.stated.contains(PartStated::SHADOWS), "{what}");
            assert_eq!(part.shadows, None, "{what}");
        }
    }
}

/// The tabs, a combo box's rows and a segmented control's segments touch, and a side bar's rows
/// start at its edge (platform-facts.md (§2.11); kde-more.md K862, K18, K278). Without it a
/// toolkit's own room set them apart.
#[test]
fn the_parts_with_no_room_say_so() {
    let margin = PartStated::MARGIN_TOP
        | PartStated::MARGIN_RIGHT
        | PartStated::MARGIN_BOTTOM
        | PartStated::MARGIN_LEFT;
    let padding = PartStated::PADDING_TOP
        | PartStated::PADDING_RIGHT
        | PartStated::PADDING_BOTTOM
        | PartStated::PADDING_LEFT;
    for theme in both_schemes() {
        for (what, part) in [
            ("tab", theme.tab.tab(NONE)),
            ("combo box row", theme.combo_box.item(NONE)),
            ("segment", theme.segmented_control.segment(NONE)),
        ] {
            assert!(part.stated.contains(margin), "{what}");
            assert_eq!(part.margin, Edges::ZERO, "{what}");
        }
        let sidebar = theme.sidebar.container(NONE);
        assert!(sidebar.stated.contains(padding));
        assert_eq!(sidebar.padding, Edges::ZERO);
    }
}

/// A tab bar's scroll buttons are plain rectangles and a segmented control has no track to round
/// (kde-more.md K1000, K18), and a slider's handle is a circle of 18 (kde-more.md K1015; kde.md
/// U50). Without it a toolkit rounded them as its buttons.
#[test]
fn the_square_parts_are_square() {
    for theme in both_schemes() {
        for (what, part) in [
            ("scroll button", theme.tab.scroll_button(NONE)),
            ("track", theme.segmented_control.track(NONE)),
        ] {
            assert!(part.stated.contains(PartStated::CORNERS), "{what}");
            assert_eq!(part.corners, Corners::NONE, "{what}");
        }
        assert_eq!(theme.slider.thumb(NONE).corners, Corners::uniform(9.0));
    }
}

/// The focus ring comes at once (kde-more.md K51), the title stands in the middle of its bar
/// (K915, K1051), a message's text starts after its icon (K331) and a combo box's row has icons of
/// 16 (K1282). Without them a toolkit's own time, place and size held.
#[test]
fn the_ring_the_title_the_message_and_the_row_s_icon_are_kde_s() {
    for theme in both_schemes() {
        let ring = theme.focus_ring.transition;
        assert_eq!(ring.map(|t| (t.duration_ms, t.delay_ms)), Some((0, 0)));
        assert_eq!(theme.window.title_place, Some(TitleAlign::Center));
        assert_eq!(theme.message.label_align, Some(TitleAlign::Start));
        assert_eq!(theme.combo_box.item_icon(NONE).size, 16.0);
    }
}
