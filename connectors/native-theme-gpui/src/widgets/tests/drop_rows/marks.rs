//! The chosen row's mark where the theme places it
//! (`combo_box.item_check`, `combo_box.item_check_placement`) and the open
//! list's greatest height (`combo_box.list(NONE).max_size[1]`).

use gpui_base::LayoutDirection;
use native_theme::{CheckboxRule, MarkShape, RowCheckPlacement};

use super::*;

const MARK: &str = "native-drop-row-check";

/// `preset`'s light theme with a check mark that is its whole square, rows
/// padded 8 above, 12 right, 8 below and 16 left, the first one 14 below,
/// and the mark at `place` as `icon` states it.
fn placed(preset: Preset, place: RowCheckPlacement, icon: IconPatch) -> ResolvedTheme {
    let mut r = preset_resolved(preset, &ThemeContext::light());
    r.marks.check = Some(MarkShape::Boxes {
        boxes: [[0.0, 0.0, 1.0, 1.0]].into(),
        corner_radius: 0.0,
    });
    r.combo_box.row_padding = Some(Edges::new(8.0, 12.0, 8.0, 16.0));
    r.combo_box.first_row_padding = Some(Edges::new(8.0, 12.0, 14.0, 16.0));
    r.combo_box.item_check_placement = Some(place);
    r.apply_patch(&ThemePatch::new().combo_box(ComboBoxRule::new().item_check(icon)));
    r
}

/// The chosen row's mark 10 wide stands 5 from the row's leading edge, in
/// the middle of the row, 3 below its text's, whose padding below is 6 more
/// than above; every row's text begins 20 further, the unchosen ones' too.
/// In the list's own rows and in the drop-down's. Without the reader no row
/// of kde-breeze's has a mark and no text moves.
#[gpui::test]
fn a_leading_mark_has_its_column_in_every_row(cx: &mut TestAppContext) {
    let icon = || {
        let icon = IconPatch::new().size(10.0).stroke_width(Some(1.0));
        icon.color(MAGENTA)
    };
    for preset in [Preset::Adwaita, Preset::KdeBreeze] {
        let lefts = |room: f32| {
            let place = RowCheckPlacement::Leading { inset: 5.0, room };
            let r = placed(preset, place, icon());
            let mut app = cx.clone();
            let cx = opened(&mut app, &r, None);
            let list = bounds(cx, "native-drop-down-rows");
            let (mark, text) = (bounds(cx, MARK), bounds(cx, "row-0"));
            assert_eq!(f32::from(mark.size.width), 10.0, "{preset:?}");
            assert_eq!(f32::from(mark.left() - list.left()), 5.0, "{preset:?}");
            let below = f32::from(mark.center().y - text.center().y);
            assert!((below - 3.0).abs() <= 1.0, "{preset:?}: {below}");
            let painted = inked_in(cx, MARK);
            assert_eq!(rgba8(painted), rgba8(crate::hsla(MAGENTA)), "{preset:?}");
            ["row-0", "row-1"].map(|row| f32::from(bounds(cx, row).left() - list.left()))
        };
        assert_eq!(lefts(0.0), [16.0, 16.0], "{preset:?}");
        assert_eq!(lefts(20.0), [36.0, 36.0], "{preset:?}");
    }
}

/// Where no row padding is stated, a row's box stands in its own margin and
/// its text in its own padding, and the mark counts from inside the box: 7
/// and 5 from the row's edge, the text 7 and 10 and the mark's room of 20
/// from it. Without the margin the mark stands 5 from the row's edge.
#[gpui::test]
fn a_leading_mark_counts_from_inside_the_items_box(cx: &mut TestAppContext) {
    let place = RowCheckPlacement::Leading {
        inset: 5.0,
        room: 20.0,
    };
    let icon = IconPatch::new().size(10.0).stroke_width(Some(1.0));
    let mut r = placed(Preset::KdeBreeze, place, icon);
    (r.combo_box.row_padding, r.combo_box.first_row_padding) = (None, None);
    let item = PartPatch::new()
        .margin(Edges::new(1.0, 7.0, 1.0, 7.0))
        .padding(Edges::new(3.0, 10.0, 3.0, 10.0));
    r.apply_patch(&ThemePatch::new().combo_box(ComboBoxRule::new().item(item)));
    let cx = opened(cx, &r, None);
    let list = bounds(cx, "native-drop-down-rows");
    let (mark, text) = (bounds(cx, MARK), bounds(cx, "row-0"));
    assert_eq!(f32::from(mark.left() - list.left()), 12.0);
    assert_eq!(f32::from(text.left() - list.left()), 37.0);
}

/// Right to left the mark counts from the right edge.
#[gpui::test]
fn a_leading_mark_counts_from_the_reading_side(cx: &mut TestAppContext) {
    let place = RowCheckPlacement::Leading {
        inset: 5.0,
        room: 20.0,
    };
    let icon = IconPatch::new().size(10.0).stroke_width(Some(1.0));
    let r = placed(Preset::KdeBreeze, place, icon);
    cx.update(|cx| LayoutDirection::Rtl.set_global(cx));
    let cx = opened(cx, &r, None);
    let list = bounds(cx, "native-drop-down-rows");
    let mark = bounds(cx, MARK);
    assert_eq!(f32::from(list.right() - mark.right()), 5.0);
}

/// A trailing mark ends 12 before the row's end, its trailing padding, which
/// is 21 before the list's, where kde-breeze's scroll bar has its strip
/// (kde.md U38), has the check box's mark's size where the theme states it
/// none, and the row's text's colour, not the check box's mark's; it makes no
/// row higher.
#[gpui::test]
fn a_trailing_mark_ends_at_the_rows_padding(cx: &mut TestAppContext) {
    let mut r = placed(
        Preset::KdeBreeze,
        RowCheckPlacement::Trailing,
        IconPatch::new(),
    );
    let checkmark = IconPatch::new().color(MAGENTA);
    r.apply_patch(&ThemePatch::new().checkbox(CheckboxRule::new().checkmark(checkmark)));
    let size = r.checkbox.checkmark(WidgetState::NONE).size;
    let text = r.combo_box.item_label(WidgetState::SELECTED).color;
    let row = {
        let cx = opened(cx, &r, None);
        let list = bounds(cx, "native-drop-down-rows");
        let row = bounds(cx, "native-drop-row-0-0");
        assert_eq!(f32::from(list.right() - row.right()), 21.0, "the bar");
        let mark = bounds(cx, MARK);
        assert!((f32::from(mark.size.width) - size).abs() <= 0.5, "{mark:?}");
        let from_end = f32::from(row.right() - mark.right());
        assert!((from_end - 12.0).abs() <= 0.5, "{from_end}");
        assert_eq!(rgba8(inked_in(cx, MARK)), rgba8(crate::hsla(text)));
        height(cx, "native-drop-row-0-0")
    };
    r.apply_patch(
        &ThemePatch::new().combo_box(ComboBoxRule::new().item_check(IconPatch::new().size(60.0))),
    );
    let cx = opened(cx, &r, None);
    assert_eq!(bounds(cx, MARK).size.width, px(60.));
    assert_eq!(height(cx, "native-drop-row-0-0"), row, "a large mark");
}

/// Five rows at most of a theme that states the rows' padding on the item's
/// part and no `combo_box.row_padding`: the list is as high as five of its
/// eleven rows, each its text's line and the item's margins of 1 and
/// paddings of 3. Counted by `combo_box.row_padding` alone it would be as
/// high as gpui-component's greatest height lets it, past the five.
#[gpui::test]
fn a_list_counts_the_items_own_room(cx: &mut TestAppContext) {
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    (r.combo_box.row_padding, r.combo_box.first_row_padding) = (None, None);
    r.combo_box.max_rows = Some(5);
    let item = PartPatch::new()
        .margin(Edges::new(1.0, 0.0, 1.0, 0.0))
        .padding(Edges::new(3.0, 10.0, 3.0, 10.0));
    let item = ComboBoxRule::new().item(item);
    r.apply_patch(&ThemePatch::new().combo_box(item));
    let cx = opened(cx, &r, None);
    let [pitch, next] = steps(cx);
    assert_eq!(pitch, next, "rows of one height");
    let list = height(cx, "native-drop-down-rows");
    assert!((list - 5.0 * pitch).abs() <= 0.5, "{list}, {pitch} a row");
}

/// The open list is at most as high as its part says, its padding in it, or
/// as its ten rows are (K131: 301 of kde-breeze's), whichever is less; with
/// no count stated as high as the part says, or as its eleven rows need.
/// Without the reader the first list is 301 high.
#[gpui::test]
fn an_open_list_is_at_most_as_high_as_stated(cx: &mut TestAppContext) {
    for (most, count, want) in [
        (120.0, Some(10), 120.0),
        (1000.0, Some(10), 301.0),
        (120.0, None, 120.0),
        (1000.0, None, 331.0),
    ] {
        let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
        r.combo_box.max_rows = count;
        let list = PartPatch::new().max_size([None, Some(most)]);
        r.apply_patch(&ThemePatch::new().combo_box(ComboBoxRule::new().list(list)));
        let mut app = cx.clone();
        let cx = opened(&mut app, &r, None);
        let got = height(cx, "native-drop-down-panel");
        assert_eq!(got, want, "{most}, {count:?} rows");
    }
}
