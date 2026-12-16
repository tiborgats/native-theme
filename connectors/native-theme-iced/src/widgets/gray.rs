//! An icon in its own colours: its pixels at a size, and turned to its grey,
//! which a disabled icon is drawn from where its style states
//! `IconRenderingMode::Grayscale`.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt::Write as _;

use iced_core::image;
use iced_core::svg::{self, Handle};
use native_theme::icons::{IconData, MAX_ICON_SIZE, gray_icon};
use native_theme::rasterize::rasterize_svg;

use crate::icons::to_image_handle;

/// How many icons' greys a thread keeps, and how many icons' pixels: more
/// than a window shows at once, each a few kilobytes.
const KEPT: usize = 256;

thread_local! {
    /// The greys drawn on this thread.
    static GRAYS: RefCell<Kept<Handle>> = const { RefCell::new(Kept::new()) };
    /// The pixels drawn on this thread, and those in their greys. The
    /// renderers know an image by its handle's id, each made anew, so a
    /// handle not kept would be uploaded at each frame.
    static PIXELS: [RefCell<Kept<image::Handle>>; 2] = const {
        [RefCell::new(Kept::new()), RefCell::new(Kept::new())]
    };
}

/// `icon`'s pixels in a square of `side` physical pixels, each in its grey
/// where `gray`, the colours straight. `None` where `side` is no size of an
/// icon, or the file cannot be read or is no SVG.
pub(super) fn own_pixels(icon: &Handle, side: f32, gray: bool) -> Option<image::Handle> {
    if !(1.0..=MAX_ICON_SIZE as f32).contains(&side) {
        return None;
    }
    let side = side as u32;
    let make = || {
        let pixels = rasterize_svg(&bytes_of(icon)?, side).ok()?;
        to_image_handle(&if gray {
            gray_icon(&pixels).ok()?
        } else {
            pixels
        })
    };
    PIXELS.with(|[own, grays]| {
        let kept = if gray { grays } else { own };
        match kept.try_borrow_mut() {
            Ok(mut kept) => kept.get((icon.id(), side), make),
            Err(_) => make(),
        }
    })
}

/// `icon`'s file; `None` where it cannot be read.
fn bytes_of(icon: &Handle) -> Option<Cow<'_, [u8]>> {
    match icon.data() {
        svg::Data::Bytes(bytes) => Some(Cow::Borrowed(bytes.as_ref())),
        svg::Data::Path(path) => std::fs::read(path).ok().map(Cow::Owned),
    }
}

/// `icon` in its greys, its alpha kept, for a square `side` physical pixels
/// across: the same SVG behind a filter (`icons::gray_icon`), or, where that
/// refuses the file, its pixels at that size, each turned to its grey.
/// `None` where the file cannot be read or is no SVG, which iced draws
/// nothing of either.
pub(super) fn gray_handle(icon: &Handle, side: u32) -> Option<Handle> {
    GRAYS.with(|grays| match grays.try_borrow_mut() {
        Ok(mut grays) => grays.get((icon.id(), side), || grayed(icon, side)),
        Err(_) => grayed(icon, side),
    })
}

/// [`gray_handle`]'s grey, made anew.
fn grayed(icon: &Handle, side: u32) -> Option<Handle> {
    let bytes = bytes_of(icon)?;
    let data = IconData::Svg(bytes.to_vec().into());
    let gray = match gray_icon(&data) {
        Ok(IconData::Svg(gray)) => gray.to_vec(),
        _ => svg_of_pixels(&gray_icon(&rasterize_svg(&bytes, side).ok()?).ok()?)?.into_bytes(),
    };
    Some(Handle::from_memory(gray))
}

/// An SVG of `icon`'s grey pixels, one unit each: a path for each grey at
/// each alpha, along each row one rectangle for the pixels alike. `None`
/// where `icon` is no raster.
fn svg_of_pixels(icon: &IconData) -> Option<String> {
    let IconData::Rgba(pixels) = icon else {
        return None;
    };
    let width = usize::try_from(pixels.width()).ok()?;
    let mut paths: BTreeMap<(u8, u8), String> = BTreeMap::new();
    let rows = pixels.data().as_chunks::<4>().0.chunks(width.max(1));
    for (y, row) in rows.enumerate() {
        let mut x = 0_usize;
        for run in row.chunk_by(|a, b| a == b) {
            if let Some([gray, _, _, alpha]) = run.first()
                && *alpha > 0
            {
                let path = paths.entry((*gray, *alpha)).or_default();
                write!(path, "M{x} {y}h{0}v1h-{0}z", run.len()).ok()?;
            }
            x = x.checked_add(run.len())?;
        }
    }
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {} {}" shape-rendering="crispEdges">"#,
        pixels.width(),
        pixels.height()
    );
    for ((gray, alpha), path) in paths {
        let opacity = f32::from(alpha) / f32::from(u8::MAX);
        write!(
            svg,
            r#"<path fill="rgb({gray},{gray},{gray})" fill-opacity="{opacity}" d="{path}"/>"#
        )
        .ok()?;
    }
    svg.push_str("</svg>");
    Some(svg)
}

/// The pictures made so far, by the icon's id and the side they are for, at
/// most [`KEPT`]: the least recently used dropped first.
struct Kept<H> {
    entries: BTreeMap<(u64, u32), (Option<H>, u64)>,
    clock: u64,
}

impl<H> Kept<H> {
    const fn new() -> Self {
        Self {
            entries: BTreeMap::new(),
            clock: 0,
        }
    }
}

impl<H: Clone> Kept<H> {
    /// The picture of `key`, made by `make` where none is kept.
    fn get(&mut self, key: (u64, u32), make: impl FnOnce() -> Option<H>) -> Option<H> {
        self.clock = self.clock.wrapping_add(1);
        let now = self.clock;
        if let Some((made, used)) = self.entries.get_mut(&key) {
            *used = now;
            return made.clone();
        }
        let made = make();
        if self.entries.len() >= KEPT
            && let Some(oldest) = self
                .entries
                .iter()
                .min_by_key(|(_, (_, used))| *used)
                .map(|(key, _)| *key)
        {
            self.entries.remove(&oldest);
        }
        self.entries.insert(key, (made.clone(), now));
        made
    }
}

#[cfg(test)]
#[path = "gray/tests.rs"]
mod tests;
