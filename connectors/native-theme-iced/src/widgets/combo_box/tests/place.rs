//! Where an editable combo box's list stands.

use super::*;
use crate::widgets::DropDown;

/// K909 (`combo_box.edit_list_as_plain`): under kde-breeze an editable box
/// opens its list where a drop-down of its size does, at the widget's x and
/// width and 1 above its foot. Without the datum its list's margin counts
/// from the whole widget, 1 further out at each side and 1 lower.
#[test]
fn the_list_stands_as_a_drop_down_s() -> TestResult {
    let all = ["Apple", "Banana"].map(str::to_owned);
    let stated = kde();
    assert_eq!(stated.combo_box.edit_list_as_plain, Some(true));
    let mut unstated = kde();
    unstated.combo_box.edit_list_as_plain = None;
    let plain: DropDown<'_, String, (), iced::Renderer> =
        DropDown::new(&stated, &all, None, |_| ())?
            .width(200.0)
            .id(ID);
    let mut window = Window::new(framed(plain, None), SIZE)?;
    let widget = field(&window).ok_or("no drop-down")?;
    let _ = press(&mut window, widget.center());
    let (plain, _) = list(&mut window).ok_or("no list")?;
    for (r, out) in [(&stated, 0.0), (&unstated, 1.0)] {
        let (typed, picked) = (Picked::default(), Picked::default());
        let combo = combo_box(r, &all, "", &typed, &picked)?;
        let mut window = Window::new(framed(combo, None), SIZE)?;
        assert_eq!(field(&window), Some(widget), "the same widget");
        window.focus(ID);
        assert!(named(&mut window, key::Named::F4), "{out}");
        let (panel, _) = list(&mut window).ok_or("no list")?;
        assert_eq!(panel.x, plain.x - out);
        assert_eq!(panel.y, plain.y + out);
        assert_eq!(panel.width, plain.width + 2.0 * out);
    }
    assert_eq!([plain.x, plain.width], [widget.x, widget.width]);
    assert_eq!(plain.y, widget.y + widget.height - 1.0);
    Ok(())
}
