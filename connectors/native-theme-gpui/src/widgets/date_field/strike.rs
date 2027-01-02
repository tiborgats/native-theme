//! The line over a day that may not be chosen (`calendar.refused_day_strike`).

use gpui::{Hsla, IntoElement, PathBuilder, Pixels, Styled as _, canvas, point, px};
use native_theme::DayStrike;

use super::DayLook;

/// `strike` over a cell whose number is `font` large: in the day's own box,
/// centred in the cell, where the theme states its size, else in the cell;
/// in `number`, the stated colour of today's number, where the day is today
/// (windows.md E147), else in `strike`'s own. It is not mirrored right to
/// left ([`DayStrike::line`]).
pub(super) fn struck(
    strike: DayStrike,
    own: Option<&DayLook>,
    font: Pixels,
    number: Option<Hsla>,
) -> impl IntoElement + use<> {
    let colour = number.unwrap_or_else(|| crate::hsla(strike.color));
    let size = own.and_then(|own| own.size);
    canvas(
        |_, _, _| {},
        move |cell, (), window, _| {
            let of = |stated: Option<f32>, room: Pixels| stated.unwrap_or(f32::from(room));
            let [wide, high] = size.unwrap_or([None; 2]);
            let sides = [of(wide, cell.size.width), of(high, cell.size.height)];
            let [width, height] = sides;
            let (left, top) = (
                f32::from(cell.center().x) - width / 2.0,
                f32::from(cell.center().y) - height / 2.0,
            );
            let [from, to] = strike
                .line(sides, f32::from(font))
                .map(|[x, y]| point(px(left + x), px(top + y)));
            let mut path = PathBuilder::stroke(px(strike.width));
            path.move_to(from);
            path.line_to(to);
            let Ok(path) = path.build() else {
                return;
            };
            #[cfg(test)]
            super::super::frame::record_path(
                gpui::Bounds::from_corners(from, to).scale(window.scale_factor()),
                Some(strike.width * window.scale_factor()),
                colour,
            );
            window.paint_path(path, colour);
        },
    )
    .absolute()
    .inset_0()
}
