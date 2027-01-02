//! The triangle a submenu stays open in while the pointer is on its way to
//! it: `SafeTriangle` of iced_aw 0.14.1 (`src/widget/menu/common.rs`), which
//! a bar's menus have from `iced_aw` and which it does not export, ported
//! under its licence:
//!
//! MIT License
//!
//! Copyright (c) 2020 Kaiden42
//!
//! Permission is hereby granted, free of charge, to any person obtaining a
//! copy of this software and associated documentation files (the
//! "Software"), to deal in the Software without restriction, including
//! without limitation the rights to use, copy, modify, merge, publish,
//! distribute, sublicense, and/or sell copies of the Software, and to permit
//! persons to whom the Software is furnished to do so, subject to the
//! following conditions:
//!
//! The above copyright notice and this permission notice shall be included
//! in all copies or substantial portions of the Software.
//!
//! THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS
//! OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
//! MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN
//! NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM,
//! DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR
//! OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE
//! USE OR OTHER DEALINGS IN THE SOFTWARE.

use iced_core::{Point, Rectangle};

/// Whether `point` lies in the triangle between `from`, the pointer's last
/// place on the row the submenu laid at `submenu` opened from, and the side
/// of the submenu that faces the row: its left one where it lies to the
/// right of the row's menu (`rightward`), else its right one.
pub(super) fn toward(from: Point, submenu: Rectangle, rightward: bool, point: Point) -> bool {
    let near = if rightward {
        submenu.x
    } else {
        submenu.x + submenu.width
    };
    let top = Point::new(near, submenu.y);
    let foot = Point::new(near, submenu.y + submenu.height);
    let side = |a: Point, b: Point| (point.x - b.x) * (a.y - b.y) - (a.x - b.x) * (point.y - b.y);
    let sides = [side(from, top), side(top, foot), side(foot, from)];
    !(sides.iter().any(|side| *side < 0.0) && sides.iter().any(|side| *side > 0.0))
}
