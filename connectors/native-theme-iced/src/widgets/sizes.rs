//! What a widget takes on the stack. An application holds each by value, and
//! moves it by value through its builder methods and into an `Element`, one
//! frame of the view's on top of another, on a main thread whose stack is
//! 1 MiB on Windows: so the look a widget reads from the theme is on the
//! heap.

use super::*;

type Drawn = iced_widget::Renderer;

/// The most a widget may take on the stack, in bytes.
const MOST: usize = 1024;

#[test]
fn no_widget_holds_its_look_on_the_stack() {
    let sizes = [
        ("Button", size_of::<Button<'_, (), Drawn>>()),
        ("Checkbox", size_of::<Checkbox<'_, (), Drawn>>()),
        ("Column", size_of::<Column<'_, (), Drawn>>()),
        ("ComboBox", size_of::<ComboBox<'_, String, (), Drawn>>()),
        ("Dialog", size_of::<Dialog<'_, (), Drawn>>()),
        ("DropDown", size_of::<DropDown<'_, String, (), Drawn>>()),
        ("List", size_of::<List<'_, (), Drawn>>()),
        ("ListRow", size_of::<ListRow<'_, (), Drawn>>()),
        ("Popover", size_of::<Popover<'_, (), Drawn>>()),
        ("ProgressBar", size_of::<ProgressBar>()),
        ("Radio", size_of::<Radio<'_, (), Drawn>>()),
        ("ScrollArea", size_of::<ScrollArea<'_, (), Drawn>>()),
        ("Segmented", size_of::<Segmented<'_, (), Drawn>>()),
        ("SideBar", size_of::<SideBar<'_, (), Drawn>>()),
        ("Slider", size_of::<Slider<'_, f32, ()>>()),
        ("TabBar", size_of::<TabBar<'_, (), Drawn>>()),
        ("Table", size_of::<Table<'_, (), Drawn>>()),
        ("TextArea", size_of::<TextArea<'_, (), Drawn>>()),
        ("TextField", size_of::<TextField<'_, (), Drawn>>()),
        ("Tooltip", size_of::<Tooltip<'_, (), Drawn>>()),
    ];
    let large: Vec<_> = sizes.iter().filter(|(_, size)| *size > MOST).collect();
    assert!(
        large.is_empty(),
        "above {MOST} bytes: {large:?} of {sizes:?}"
    );
}
