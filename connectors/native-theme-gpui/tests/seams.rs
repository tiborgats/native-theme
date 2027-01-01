//! Rendered seam tests (GPUI Kit 0.6.4 spec §6).
//!
//! Each `geometry` builder rests on one upstream behaviour: the widget applies
//! its own size defaults and *then* the caller's style. These tests lay real
//! gpui-component widgets out on GPUI's headless test platform, once without
//! and once with the builder's refinement, and compare the measured height
//! with the refinement's own field. When an upstream release stops honouring
//! a seam, this file fails (the nightly dependency canary runs it).
//!
//! Every seam test: `u` (unstyled) must differ from `e` (expected), otherwise
//! the input does not discriminate; then `s` (styled) must equal `e`. They
//! run at text scale 1, where the control-height rule gives each control its
//! stated height.
//!
//! `button`, `input`, `select`, `combobox` and `progress` set the same
//! `size.height` their widget sets for itself, so they also prove the
//! ordering of the two writes. `list_item` sets a height the widget leaves
//! content-driven, so it proves that the refinement reaches the widget's root
//! box and wins there, not an ordering claim.
//!
//! A label passed as a Button's child and refined with `geometry::button_label`
//! is as wide as the same text refined alone, under every native preset at
//! its own font DPI, at text scale 1 and 1.5. So is the text inside a Toggle
//! refined with `geometry::toggle`, and the text of a cell in a DataTable
//! sized with `geometry::data_table_size` whose container is refined with
//! `geometry::table`.
//!
//! A DataTable cell's text lies inside its row under every native preset at
//! text scales 1, 1.1 and 2.
//!
//! A tooltip's text wrapped to two lines under `geometry::tooltip` is two
//! lines of the platform's `typography.line_height_multiplier` tall.
//!
//! A tooltip without a key binding is the same bubble on kde-breeze,
//! windows-11 and adwaita whether it is `Tooltip::new(text)` given the
//! theme's maximum width or the text refined by `geometry::tooltip_content`;
//! with one, only the first keeps to the theme's maximum width.
//!
//! Four sweeps run every native preset at its own font DPI: the drawn content
//! inset of an Input, a Select and a Combobox is the stated left padding
//! side; an Input with no suffix is laid out with the stated right side; a
//! Textarea whose refinement has its padding cleared draws none; and six
//! single-line controls are their stated height at text scale 1, no shorter
//! at 1.1 and at 2, with their text inside them at all three. Beside a stated
//! arrow column (kde-breeze, windows-11) a Select's and a Combobox's right
//! inset is upstream's own, and without one the stated right side is drawn.
//! Under kde-breeze a Markdown TextView refined by `geometry::list_marker`,
//! `geometry::blockquote` and `geometry::paragraph_gap` starts a bulleted
//! item's text at the stated list indent, moves a quote in by its stated
//! margin and sets two paragraphs the stated block spacing apart.
//! Every other builder rests on the source citation in its doc comment.

// GPUI through gpui-kit, which re-exports the core it is built on: official
// GPUI, or GPUI Fast under `gpui-kit/gpui-fast` (gpui-kit `src/lib.rs:103-106`).
extern crate gpui_kit as gpui;

use gpui::{
    AbsoluteLength, AnyElement, App, AppContext as _, Bounds, Context, DefiniteLength,
    InteractiveElement as _, IntoElement, Keystroke, Length, ParentElement as _, Pixels, Render,
    SharedString, Size, StyleRefinement, Styled as _, TestAppContext, Window, div, px,
};
use gpui_component::{
    ActiveTheme as _, IndexPath, Sizable as _, StyledExt as _,
    button::{Button, Toggle},
    combobox::{Combobox, ComboboxState},
    input::{Input, InputState, Textarea, TextareaState},
    kbd::Kbd,
    list::ListItem,
    progress::Progress,
    select::{SearchableVec, Select, SelectItem, SelectState},
    table::{Column, DataTable, TableDelegate, TableState},
    tooltip::Tooltip,
};
use native_theme::{
    PartStyle, Preset, ResolvedTheme, TextStated, TextStyle, Theme, ThemeContext, WidgetState,
};
use native_theme_gpui::ActiveNativeTheme as _;
use native_theme_gpui::{Mapped, geometry, padding_of, stroke_width_of};

/// A builder of the installed theme's refinement.
type Geom = fn(&ResolvedTheme) -> Mapped<StyleRefinement>;

/// What a seam test's body returns: `Err` names what the test could not
/// read or lay out.
type TestResult<T = ()> = Result<T, String>;

/// The text scale the seam tests run at.
const SCALE: f32 = 1.0;

/// `preset`'s light variant, resolved at text scale 1 without consulting the
/// machine: the preset carries the font DPI its platform resolves at (72 on
/// Apple's, where a point is a pixel, 96 elsewhere), so the point sizes it
/// states convert to the same pixels everywhere.
fn resolved(preset: &str) -> TestResult<ResolvedTheme> {
    resolved_at(preset, SCALE)
}

/// `preset`'s light variant resolved at text scale `text_scale`.
fn resolved_at(preset: &str, text_scale: f32) -> TestResult<ResolvedTheme> {
    let preset = Preset::from_name(preset).ok_or_else(|| format!("{preset} is not bundled"))?;
    Ok(Theme::preset(preset).resolve(&ThemeContext::light().with_text_scale(text_scale)))
}

/// The native presets, each at the font DPI its platform resolves at.
const NATIVE: [&str; 6] = [
    "kde-breeze",
    "adwaita",
    "macos-monterey",
    "macos-tahoe",
    "macos-golden-gate",
    "windows-11",
];

/// `build` of `r`, which must map.
fn built<T>(r: &ResolvedTheme, build: fn(&ResolvedTheme) -> Mapped<T>) -> TestResult<T> {
    build(r).map_err(|e| format!("the theme maps: {e}"))
}

/// `build` of the theme installed in `cx`, or `None` before one is. Drawn
/// inside a view's render, where no error can be returned, a theme that does
/// not map fails the test here.
fn installed<T>(cx: &App, build: fn(&ResolvedTheme) -> Mapped<T>) -> Option<T> {
    let r = cx.native_theme()?.resolved(cx)?;
    let mapped = built(r, build);
    assert!(mapped.is_ok(), "{:?}", mapped.as_ref().err());
    mapped.ok()
}

/// The left padding side and the stroke width of `part`, where stated.
fn left_and_border(part: &PartStyle) -> TestResult<(Option<f32>, f32)> {
    let [_, _, _, left] = padding_of(part);
    let border = stroke_width_of(part).ok_or("the part states no stroke")?;
    Ok((left, border))
}

type Build = fn(Option<&StyleRefinement>, &mut Window, &mut Context<Harness>) -> AnyElement;

struct Harness {
    style: Option<StyleRefinement>,
    build: Build,
}

impl Render for Harness {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // What gpui-component's `WindowState` root plugin does for an
        // application's window (`root.rs:1057`, `:1068`): the installed font size is the rem, which
        // the connector scales by the text-scaling factor, and the installed
        // family is the text's.
        window.set_rem_size(cx.theme().font_size);
        let family = cx.theme().font_family.clone();
        let widget = (self.build)(self.style.as_ref(), window, cx);
        div()
            .size(px(600.))
            .flex()
            .items_start()
            .font_family(family)
            .child(
                div()
                    .debug_selector(|| "probe".into())
                    .flex_none()
                    .child(widget),
            )
    }
}

fn native_style(preset: &str, build: Geom) -> TestResult<StyleRefinement> {
    built(&resolved(preset)?, build)
}

/// Install `preset` as the native theme, lay `build` out, and report where each
/// of `selectors` landed.
fn laid_out<const N: usize>(
    cx: &mut TestAppContext,
    preset: &str,
    style: Option<StyleRefinement>,
    build: Build,
    selectors: [&'static str; N],
) -> TestResult<[Bounds<Pixels>; N]> {
    laid_out_as(cx, &resolved(preset)?, style, build, selectors)
}

/// [`laid_out`] with the resolved theme given.
fn laid_out_as<const N: usize>(
    cx: &mut TestAppContext,
    resolved: &ResolvedTheme,
    style: Option<StyleRefinement>,
    build: Build,
    selectors: [&'static str; N],
) -> TestResult<[Bounds<Pixels>; N]> {
    install(cx, resolved)?;
    let (_, cx) = cx.add_window_view(|_, _| Harness { style, build });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let found = selectors
        .iter()
        .map(|s| {
            cx.debug_bounds(s)
                .ok_or_else(|| format!("{s} was not laid out"))
        })
        .collect::<TestResult<Vec<_>>>()?;
    found
        .try_into()
        .map_err(|found: Vec<_>| format!("{} of {N} selectors laid out", found.len()))
}

/// Install `resolved` as the native theme.
fn install(cx: &mut TestAppContext, resolved: &ResolvedTheme) -> TestResult {
    cx.update(|cx| {
        gpui_component::init(cx);
        native_theme_gpui::apply(resolved, cx)
    })
    .map_err(|e| format!("the theme maps: {e}"))
}

fn measure(
    cx: &mut TestAppContext,
    preset: &str,
    style: Option<StyleRefinement>,
    build: Build,
) -> TestResult<Size<Pixels>> {
    let [probe] = laid_out(cx, preset, style, build, ["probe"])?;
    Ok(probe.size)
}

fn px_of(length: Option<Length>) -> TestResult<Pixels> {
    match length {
        Some(Length::Definite(DefiniteLength::Absolute(AbsoluteLength::Pixels(p)))) => Ok(p),
        other => Err(format!(
            "the builder no longer sets an absolute length: {other:?}"
        )),
    }
}

/// The outcome of a seam test's body, which must be `Ok`.
fn passes(ran: TestResult) {
    assert_eq!(ran, Ok(()));
}

fn assert_seam(u: Pixels, s: Pixels, e: Pixels, what: &str) {
    assert_ne!(
        u, e,
        "{what}: the unstyled widget already measures the native value; this input proves nothing, pick another preset"
    );
    assert_eq!(
        s, e,
        "{what}: upstream no longer honours the caller's style"
    );
}

fn styled<T: gpui::Styled + IntoElement>(w: T, style: Option<&StyleRefinement>) -> AnyElement {
    match style {
        Some(style) => w.refine_style(style).into_any_element(),
        None => w.into_any_element(),
    }
}

fn button(s: Option<&StyleRefinement>, _: &mut Window, _: &mut Context<Harness>) -> AnyElement {
    styled(Button::new("b").label("OK"), s)
}
fn input(s: Option<&StyleRefinement>, w: &mut Window, cx: &mut Context<Harness>) -> AnyElement {
    let state = cx.new(|cx| InputState::new(w, cx));
    styled(Input::new(&state), s)
}
fn select(s: Option<&StyleRefinement>, w: &mut Window, cx: &mut Context<Harness>) -> AnyElement {
    let items: Vec<SharedString> = vec!["a".into(), "b".into()];
    let state = cx.new(|cx| SelectState::new(SearchableVec::new(items), None, w, cx));
    styled(Select::new(&state), s)
}
fn combobox(s: Option<&StyleRefinement>, w: &mut Window, cx: &mut Context<Harness>) -> AnyElement {
    let items: Vec<SharedString> = vec!["a".into(), "b".into()];
    let state = cx.new(|cx| ComboboxState::new(SearchableVec::new(items), vec![], w, cx));
    styled(Combobox::new(&state), s)
}
fn list_item(s: Option<&StyleRefinement>, _: &mut Window, _: &mut Context<Harness>) -> AnyElement {
    styled(ListItem::new("i").child("x"), s)
}
fn progress(s: Option<&StyleRefinement>, _: &mut Window, _: &mut Context<Harness>) -> AnyElement {
    styled(Progress::new("p"), s)
}

// --- Icons: what an animated icon shows on its first frame -----------------

/// The first-draw promise is the `svg-rasterize` feature's: without it an SVG
/// frame is an undecoded `ImageSource::Image`, which gpui decodes in the
/// background and which is blank the first time it is shown, as
/// `icons::animated_frames_to_image_sources` documents.
#[cfg(feature = "svg-rasterize")]
mod first_draw {
    use std::num::NonZeroU32;

    use gpui::{
        Context, ImageSource, InteractiveElement as _, IntoElement, ParentElement as _, Render,
        Styled as _, TestAppContext, Window, div, px,
    };
    use native_theme::icons::{AnimatedIcon, IconData};
    use native_theme_gpui::icons;

    /// The size one animation frame is rasterised at here; a size this file names,
    /// so the expected bounds are that number and not a default.
    const FRAME_SIZE: u32 = 32;
    const FRAME_SVG: &[u8] = b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'>\
                           <circle cx='12' cy='12' r='10' fill='red'/></svg>";

    /// The first frame of a frame-based animation, converted the way the showcase
    /// converts the ones it caches.
    fn first_animation_frame() -> Option<ImageSource> {
        let frame = IconData::Svg(std::borrow::Cow::Borrowed(FRAME_SVG));
        let anim = AnimatedIcon::frames(
            vec![frame.clone(), frame.clone(), frame],
            NonZeroU32::new(80)?,
        )
        .ok()?;
        icons::animated_frames_to_image_sources(&anim, None, Some(FRAME_SIZE))?
            .sources
            .into_iter()
            .next()
    }

    /// A view that shows the frame only once it is asked to.
    ///
    /// `add_window_view` runs the executor to a standstill before it returns
    /// (gpui `src/app/test_context.rs:366-391`), so an element built in the
    /// opening frame has had every asynchronous decode finish behind it. Holding
    /// the frame back means the draw the test asks for is the first one that ever
    /// needs the image, which is the frame the maintainer sees blink.
    struct FirstDraw {
        showing: bool,
    }

    impl Render for FirstDraw {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let frame = match (self.showing, first_animation_frame()) {
                (true, Some(source)) => gpui::img(source).into_any_element(),
                _ => div().into_any_element(),
            };
            div().size(px(600.)).flex().items_start().child(
                div()
                    .debug_selector(|| "probe".into())
                    .flex_none()
                    .child(frame),
            )
        }
    }

    /// An animated icon is on the screen in the frame it first appears in.
    ///
    /// An `img` whose size is auto takes the image's own size, and it can only do
    /// that once the image data is in hand (gpui
    /// `src/elements/img.rs:359-391`); with no data it lays out at nothing and
    /// paints nothing. `ImageSource::Image` is answered by
    /// `window.use_asset`, which returns `None` until a background decode finishes
    /// (`src/elements/img.rs:537-556`), so every frame of an animation is blank
    /// the first time it comes up -- the blink. `ImageSource::Render` is answered
    /// from the value itself, in the same frame.
    #[gpui::test]
    fn an_animation_frame_is_there_on_its_first_draw(cx: &mut TestAppContext) {
        let (view, cx) = cx.add_window_view(|_, _| FirstDraw { showing: false });
        cx.update(|_window, cx| {
            view.update(cx, |this, cx| {
                this.showing = true;
                cx.notify();
            });
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let probe = cx.debug_bounds("probe");
        let raster = px(FRAME_SIZE as f32);
        assert_eq!(
            probe.map(|b| b.size),
            Some(gpui::size(raster, raster)),
            "the frame laid out at {probe:?} on the draw it first appeared in, so gpui \
         had no image to measure and painted nothing"
        );
    }
}

/// kde-breeze states a 300 px tooltip with a 3 px padding on the left and the
/// right, so a sentence overruns it by a wide margin.
const TOOLTIP_PRESET: &str = "kde-breeze";
/// One line that no bundled preset's `tooltip.panel.max_size[0]` holds unwrapped.
const LONG_TOOLTIP: &str = "This popup carries the platform's max width, padding, radius, text size \
                            and text colour, and it is long enough to need more than one line.";
/// Short enough to sit well inside the same width.
const SHORT_TOOLTIP: &str = "Save";
/// The debug selector on the element the application hands the tooltip.
const TOOLTIP_TEXT: &str = "tooltip-text";
/// An application-built tooltip: `geometry::tooltip` on the bubble, and
/// `geometry::tooltip_content` on the element the application itself passes to
/// `Tooltip::element` — reached through the installed theme, the way an
/// application reaches it (`geometry`'s module doc).
fn tooltip_of(
    text: &'static str,
    style: Option<&StyleRefinement>,
    window: &mut Window,
    cx: &mut Context<Harness>,
) -> AnyElement {
    let content = installed(cx, geometry::tooltip_content);
    let tooltip = Tooltip::element(move |_, _| {
        let body = div().debug_selector(|| TOOLTIP_TEXT.into()).child(text);
        match &content {
            Some(style) => body.refine_style(style),
            None => body,
        }
    });
    let tooltip = match style {
        Some(style) => tooltip.refine_style(style),
        None => tooltip,
    };
    tooltip.build(window, cx).into_any_element()
}

fn long_tooltip(
    s: Option<&StyleRefinement>,
    w: &mut Window,
    cx: &mut Context<Harness>,
) -> AnyElement {
    tooltip_of(LONG_TOOLTIP, s, w, cx)
}
fn short_tooltip(
    s: Option<&StyleRefinement>,
    w: &mut Window,
    cx: &mut Context<Harness>,
) -> AnyElement {
    tooltip_of(SHORT_TOOLTIP, s, w, cx)
}

macro_rules! seam {
    ($name:ident, $preset:literal, $build:expr, $geom:expr, $field:ident . $sub:ident) => {
        #[gpui::test]
        fn $name(cx: &mut TestAppContext) {
            fn run(cx: &mut TestAppContext) -> TestResult {
                let style = native_style($preset, $geom)?;
                let e = px_of(style.$field.$sub)?;
                let u = measure(cx, $preset, None, $build)?.height;
                let s = measure(cx, $preset, Some(style), $build)?.height;
                assert_seam(u, s, e, stringify!($name));
                Ok(())
            }
            passes(run(cx));
        }
    };
}
// kde-breeze states no button height (its buttons size to their content). The
// stated height is the least one, which a one-line label stays within.
seam!(
    button_takes_the_native_height,
    "windows-11",
    button,
    geometry::button,
    min_size.height
);
seam!(
    input_takes_the_native_height,
    "kde-breeze",
    input,
    geometry::input,
    size.height
);
seam!(
    select_takes_the_native_height,
    "adwaita",
    select,
    geometry::select,
    size.height
);
// `select`'s metrics on a different upstream seam (`combobox.rs`); only the
// text colour separates the two builders, and the height is what is measured.
seam!(
    combobox_takes_the_native_height,
    "adwaita",
    combobox,
    geometry::combobox,
    size.height
);
// kde-breeze states no list row height (its rows size to their content).
seam!(
    list_item_takes_the_native_height,
    "windows-11",
    list_item,
    geometry::list_item,
    size.height
);
seam!(
    progress_takes_the_native_height,
    "kde-breeze",
    progress,
    geometry::progress,
    size.height
);

/// The tooltip's seam is a width, and the text has to keep to it.
///
/// A tooltip's text sat in a bare `div()` in upstream's `h_flex()` (gpui-component 0.9.1
/// `src/tooltip.rs:131-137`; 1.0.0 `src/tooltip.rs:134-144` clips it), a flex item with an
/// automatic minimum size, and gpui measures text under `AvailableSpace::MinContent` without
/// wrapping it — the wrap width is taken only from a *definite* available
/// width (`gpui-pre-0.3.12/src/elements/text.rs:656-663`). The item's minimum is
/// therefore the whole unwrapped line: a max width on the bubble alone clamps
/// the bubble and not the text, and the text runs out of it.
#[gpui::test]
fn tooltip_text_keeps_inside_the_bubble(cx: &mut TestAppContext) {
    passes(tooltip_text_keeps_inside_the_bubble_in(cx));
}

fn tooltip_text_keeps_inside_the_bubble_in(cx: &mut TestAppContext) -> TestResult {
    let r = resolved(TOOLTIP_PRESET)?;
    let panel = &r.tooltip.panel;
    let [_, Some(right), _, Some(left)] = padding_of(panel) else {
        return Err(format!(
            "{TOOLTIP_PRESET} no longer states both horizontal tooltip sides; pick another preset"
        ));
    };
    // The bubble's edge, `tooltip.panel`'s stroke width on each side
    // (`geometry::tooltip`), which the platform's outer width pays for along
    // with the two paddings.
    let edge = stroke_width_of(panel).ok_or("the tooltip states no stroke")?;
    let max = tooltip_max_width(&r)?;
    let inner = max - px(left + right + 2.0 * edge);
    let style = native_style(TOOLTIP_PRESET, geometry::tooltip)?;

    let [text, probe] = laid_out(
        cx,
        TOOLTIP_PRESET,
        Some(style.clone()),
        long_tooltip,
        [TOOLTIP_TEXT, "probe"],
    )?;
    assert!(
        text.size.width <= inner,
        "a long tooltip text laid out {:?} wide, past the {inner:?} the platform's \
         {:?} max width leaves between the paddings and the border",
        text.size.width,
        max,
    );
    assert!(
        text.right() <= probe.right(),
        "the text ends at {:?}, past the {:?} the tooltip itself ends at",
        text.right(),
        probe.right(),
    );

    // The same width must not stretch a short tooltip: `max_w` is a ceiling.
    let [short, _] = laid_out(
        cx,
        TOOLTIP_PRESET,
        Some(style),
        short_tooltip,
        [TOOLTIP_TEXT, "probe"],
    )?;
    assert!(
        short.size.width < text.size.width && short.size.width < inner,
        "a short tooltip text was stretched to {:?}",
        short.size.width,
    );
    Ok(())
}

/// windows-11 states a 320 px tooltip at 9 pt and the platform's widest line
/// height, 1.43, so the gap to gpui's own (1.618) is widest there.
const LINE_HEIGHT_PRESET: &str = "windows-11";
/// Two lines at windows-11's tooltip width: wider than one, well short of three.
const TWO_LINE_TOOLTIP: &str =
    "Saves the document under its current name, in the folder it was opened from.";

fn two_line_tooltip(
    s: Option<&StyleRefinement>,
    w: &mut Window,
    cx: &mut Context<Harness>,
) -> AnyElement {
    tooltip_of(TWO_LINE_TOOLTIP, s, w, cx)
}

/// A tooltip's text wraps at `geometry::tooltip_content`'s width, so its lines
/// are spaced by the line height the bubble gives the text: the platform's
/// `typography.line_height_multiplier`, which `geometry::tooltip` carries, not gpui's
/// default, the golden ratio (gpui `src/style.rs:494`), which upstream's
/// tooltip leaves in place (`src/tooltip.rs:115-145` sets none).
#[gpui::test]
fn wrapped_tooltip_text_takes_the_platform_line_height(cx: &mut TestAppContext) {
    passes(wrapped_tooltip_text_takes_the_platform_line_height_in(cx));
}

fn wrapped_tooltip_text_takes_the_platform_line_height_in(cx: &mut TestAppContext) -> TestResult {
    let r = resolved(LINE_HEIGHT_PRESET)?;
    let style = native_style(LINE_HEIGHT_PRESET, geometry::tooltip)?;
    let [one] = laid_out(
        cx,
        LINE_HEIGHT_PRESET,
        Some(style.clone()),
        short_tooltip,
        [TOOLTIP_TEXT],
    )?;
    let [two] = laid_out(
        cx,
        LINE_HEIGHT_PRESET,
        Some(style),
        two_line_tooltip,
        [TOOLTIP_TEXT],
    )?;
    assert_eq!(
        two.size.height,
        one.size.height * 2.0,
        "the text is not two lines of the one-line tooltip's {:?}: pick another text",
        one.size.height
    );
    let size = r.tooltip.text.size_px;
    let line_height = r.typography.line_height_multiplier;
    let expected = 2.0 * size * line_height;
    let drawn = f32::from(two.size.height);
    assert!(
        (drawn - expected).abs() <= 1.0,
        "two lines of {LINE_HEIGHT_PRESET} tooltip text are {drawn} px tall, not 2 × {size} px × \
         {line_height} = {expected} px",
    );
    Ok(())
}

// --- The drawn content inset and the control-height rule ----------------------

/// The debug selector on the element around a sample's text.
const TEXT: &str = "text";
/// The sample text.
const SAMPLE: &str = "Ag";

fn text_probe() -> gpui::Div {
    div().debug_selector(|| TEXT.into()).child(SAMPLE)
}

/// An item whose trigger title is the text probe, so a Select's title can be
/// measured.
#[derive(Clone)]
struct Probed(SharedString);

impl SelectItem for Probed {
    type Value = SharedString;
    fn title(&self) -> SharedString {
        self.0.clone()
    }
    fn display_title(&self) -> Option<AnyElement> {
        Some(
            div()
                .debug_selector(|| TEXT.into())
                .child(self.0.clone())
                .into_any_element(),
        )
    }
    fn value(&self) -> &SharedString {
        &self.0
    }
}

/// A Button whose label is the text probe.
fn probed_button(
    s: Option<&StyleRefinement>,
    _: &mut Window,
    _: &mut Context<Harness>,
) -> AnyElement {
    styled(Button::new("b").child(text_probe()), s)
}
/// An Input whose prefix is the text probe: the prefix is the root's first
/// child (`input/input.rs:997`), so its left edge is where the root's
/// padding ends, and it lays out one line of the root's text style.
fn probed_input(
    s: Option<&StyleRefinement>,
    w: &mut Window,
    cx: &mut Context<Harness>,
) -> AnyElement {
    let state = cx.new(|cx| InputState::new(w, cx));
    styled(Input::new(&state).prefix(text_probe()), s)
}
/// A Select showing a selected item whose title is the text probe.
fn probed_select(
    s: Option<&StyleRefinement>,
    w: &mut Window,
    cx: &mut Context<Harness>,
) -> AnyElement {
    let items = vec![Probed(SAMPLE.into())];
    let state =
        cx.new(|cx| SelectState::new(SearchableVec::new(items), Some(IndexPath::default()), w, cx));
    styled(Select::new(&state), s)
}
/// A Combobox whose trigger body is the text probe (`Combobox::render_trigger`).
fn probed_combobox(
    s: Option<&StyleRefinement>,
    w: &mut Window,
    cx: &mut Context<Harness>,
) -> AnyElement {
    let items: Vec<SharedString> = vec!["a".into(), "b".into()];
    let state = cx.new(|cx| ComboboxState::new(SearchableVec::new(items), vec![], w, cx));
    styled(
        Combobox::new(&state).render_trigger(|_, _, _| text_probe()),
        s,
    )
}
/// A ListItem whose content is the text probe.
fn probed_list_item(
    s: Option<&StyleRefinement>,
    _: &mut Window,
    _: &mut Context<Harness>,
) -> AnyElement {
    styled(ListItem::new("i").child(text_probe()), s)
}
/// A menu row the application draws, as the showcase's `demo::menu_rows`
/// does: gpui-component's own `MenuItemElement` is crate-private
/// (`menu/menu_item.rs:10-11`), so `geometry::menu_item` lands on the
/// application's row, a flex `div` of items centred on the cross axis.
fn probed_menu_row(
    s: Option<&StyleRefinement>,
    _: &mut Window,
    _: &mut Context<Harness>,
) -> AnyElement {
    styled(div().flex().items_center().child(text_probe()), s)
}

/// Under every native preset, at its own DPI, the drawn content inset of an
/// Input, a Select and a Combobox is the border and the stated padding side:
/// upstream pads each root before the refinement (`input/input.rs:971` then
/// `:992`, `select.rs:682` then `:685`, `combobox.rs:1098` then `:1101`), so the
/// platform's side is the one drawn. A Select's and a Combobox's frame
/// stands `combo_box.field(NONE).margin` inside its box (kde-more.md K250),
/// which the inset from the box includes.
///
/// The left side is measured: it is where the first child starts. At least
/// one preset per widget states a side upstream does not draw on its own, or
/// the sweep proves nothing.
#[gpui::test]
fn input_select_and_combobox_draw_the_stated_padding(cx: &mut TestAppContext) {
    passes(input_select_and_combobox_draw_the_stated_padding_in(cx));
}

fn input_select_and_combobox_draw_the_stated_padding_in(cx: &mut TestAppContext) -> TestResult {
    type Case = (&'static str, Build, Geom);
    let cases: [Case; 3] = [
        ("input", probed_input, geometry::input),
        ("select", probed_select, geometry::select),
        ("combobox", probed_combobox, geometry::combobox),
    ];
    for (widget, build, geom) in cases {
        let mut discriminated = false;
        for preset in NATIVE {
            let r = resolved(preset)?;
            let (stated, border, margin) = match widget {
                "input" => {
                    let (stated, border) = left_and_border(&r.input.field(WidgetState::NONE))?;
                    (stated, border, 0.0)
                }
                // `geometry::select`/`combobox` give the trigger
                // `combo_box.field`'s stroke width over upstream's `border_1()`
                // (`select.rs:674`, `combobox.rs:1090`), which the drawn inset
                // includes, and its margin round the frame.
                _ => {
                    let field = r.combo_box.field(WidgetState::NONE);
                    let (stated, border) = left_and_border(&field)?;
                    (stated, border, field.margin.left)
                }
            };
            let Some(stated) = stated else {
                continue;
            };
            let style = built(&r, geom)?;
            let inset =
                |style: Option<StyleRefinement>, cx: &mut TestAppContext| -> TestResult<Pixels> {
                    let [text, probe] = laid_out_as(cx, &r, style, build, [TEXT, "probe"])?;
                    Ok(text.left() - probe.left())
                };
            let u = inset(None, cx)?;
            let s = inset(Some(style), cx)?;
            let e = px(margin + border + stated);
            assert_eq!(
                s, e,
                "{preset} {widget}: the content starts {s:?} in, not at the {margin}px margin, \
                 the {border}px border and the stated left padding {stated}px"
            );
            discriminated |= u != e;
        }
        assert!(
            discriminated,
            "{widget}: no native preset states a left padding upstream does not draw already"
        );
    }
    Ok(())
}

/// The debug selector on an element that fills the space a trigger leaves
/// its title.
const FILL: &str = "fill";

/// An item whose trigger title fills the title's box, so the title's right
/// edge can be measured.
#[derive(Clone)]
struct Filling(SharedString);

impl SelectItem for Filling {
    type Value = SharedString;
    fn title(&self) -> SharedString {
        self.0.clone()
    }
    fn display_title(&self) -> Option<AnyElement> {
        Some(
            div()
                .debug_selector(|| FILL.into())
                .w_full()
                .child(self.0.clone())
                .into_any_element(),
        )
    }
    fn value(&self) -> &SharedString {
        &self.0
    }
}

/// A Select showing a selected item whose title fills the title's box.
fn filled_select(
    s: Option<&StyleRefinement>,
    w: &mut Window,
    cx: &mut Context<Harness>,
) -> AnyElement {
    let items = vec![Filling(SAMPLE.into())];
    let state =
        cx.new(|cx| SelectState::new(SearchableVec::new(items), Some(IndexPath::default()), w, cx));
    styled(Select::new(&state), s)
}
/// A Combobox whose trigger body fills the space before its trailing slot.
fn filled_combobox(
    s: Option<&StyleRefinement>,
    w: &mut Window,
    cx: &mut Context<Harness>,
) -> AnyElement {
    let items: Vec<SharedString> = vec!["a".into(), "b".into()];
    let state = cx.new(|cx| ComboboxState::new(SearchableVec::new(items), vec![], w, cx));
    styled(
        Combobox::new(&state)
            .render_trigger(|_, _, _| div().debug_selector(|| FILL.into()).w_full()),
        s,
    )
}

/// The drawn right inset of a Select's or Combobox's title: from where the
/// title's box ends to where the trigger ends. It is the trailing slot (the
/// caret, or a Combobox's empty slot under a custom trigger), the row's gap
/// before it, the right padding and the border, all inside the trigger
/// (`select.rs:682-740`, `combobox.rs:1112-1132`), so two layouts of the same
/// widget differ in it by their right padding alone.
fn right_inset(
    cx: &mut TestAppContext,
    r: &ResolvedTheme,
    style: Option<StyleRefinement>,
    build: Build,
) -> TestResult<Pixels> {
    let [fill, probe] = laid_out_as(cx, r, style, build, [FILL, "probe"])?;
    Ok(probe.right() - fill.right())
}

/// D2: where the theme states `combo_box.arrow_area_width`, the right padding
/// side is measured to an arrow column, and gpui's triggers have none: the
/// caret sits inside the padded row (`select.rs:733-734` in the row at
/// `:697-740`, `combobox.rs:724-725` in the row at `:1112-1132`). So under
/// kde-breeze and windows-11, which state the column and a right side of 0,
/// the right inset a Select and a Combobox draw is upstream's own, measured
/// on the unstyled widget. A theme that states no arrow column states its
/// right side to the text, and the builder applies it: kde-breeze without its
/// column draws the stated side, measured as the inset the side adds against
/// the same refinement with a right side of 0.
#[gpui::test]
fn select_and_combobox_keep_upstreams_right_side_beside_an_arrow_column(cx: &mut TestAppContext) {
    passes(select_and_combobox_keep_upstreams_right_side_beside_an_arrow_column_in(cx));
}

fn select_and_combobox_keep_upstreams_right_side_beside_an_arrow_column_in(
    cx: &mut TestAppContext,
) -> TestResult {
    type Case = (&'static str, Build, Geom);
    let cases: [Case; 2] = [
        ("select", filled_select, geometry::select),
        ("combobox", filled_combobox, geometry::combobox),
    ];
    for (widget, build, geom) in cases {
        for preset in ["kde-breeze", "windows-11"] {
            let r = resolved(preset)?;
            assert!(
                r.combo_box.arrow_area_width.is_some(),
                "{preset} no longer states an arrow column; pick another preset"
            );
            let style = built(&r, geom)?;
            // The frame's margin, which the refinement lays round it.
            let margin = px(r.combo_box.field(WidgetState::NONE).margin.right);
            let own = right_inset(cx, &r, None, build)?;
            let drawn = right_inset(cx, &r, Some(style.clone()), build)?;
            assert_eq!(
                drawn,
                own + margin,
                "{preset} {widget}: the right inset is {drawn:?}, not upstream's own {own:?} \
                 and the margin {margin:?}"
            );
            // The stated side, applied, would draw something else, or this
            // case proves nothing.
            let applied = right_inset(cx, &r, Some(without_right(&style)), build)?;
            assert_ne!(
                applied, own,
                "{preset} {widget}: a right side of 0 draws upstream's own inset too"
            );
        }

        let preset = "kde-breeze";
        let mut r = resolved(preset)?;
        r.combo_box.arrow_area_width = None;
        let [_, Some(stated), _, _] = padding_of(&r.combo_box.field(WidgetState::NONE)) else {
            return Err(format!(
                "{preset} no longer states a combobox right side; pick another preset"
            ));
        };
        let style = built(&r, geom)?;
        let drawn = right_inset(cx, &r, Some(style.clone()), build)?
            - right_inset(cx, &r, Some(without_right(&style)), build)?;
        assert_eq!(
            drawn,
            px(stated),
            "{preset} {widget} without an arrow column: the right side adds {drawn:?}, not \
             the stated {stated}px"
        );
        let own = right_inset(cx, &r, None, build)?;
        let zero = right_inset(cx, &r, Some(without_right(&style)), build)?;
        assert_ne!(
            own, zero,
            "{preset} {widget}: upstream's own right side is the stated one, so this case \
             proves nothing"
        );
    }
    Ok(())
}

/// A Textarea: it renders as a multi-line `Input` (`input/textarea.rs:219-222`).
fn textarea(s: Option<&StyleRefinement>, w: &mut Window, cx: &mut Context<Harness>) -> AnyElement {
    let state = cx.new(|cx| TextareaState::new(w, cx));
    styled(Textarea::new(&state), s)
}

/// `style` with its right padding side 0.
fn without_right(style: &StyleRefinement) -> StyleRefinement {
    let mut style = style.clone();
    style.padding.right = Some(px(0.).into());
    style
}

/// Under every native preset, at its own DPI, an Input with no suffix is laid
/// out with the stated right padding side: upstream pads a single-line root
/// (`input/input.rs:970-972`) before the refinement (`:992`), and only a
/// suffix pads the right side again after it (`:1016`). The right side has no
/// child to measure it by, so it is measured as the width it adds: the
/// Input's width under the refinement, less its width under the same
/// refinement with a right side of 0. At least one preset states a right side
/// that is not 0, or the sweep proves nothing.
#[gpui::test]
fn an_input_without_a_suffix_draws_the_stated_right_padding(cx: &mut TestAppContext) {
    passes(an_input_without_a_suffix_draws_the_stated_right_padding_in(
        cx,
    ));
}

fn an_input_without_a_suffix_draws_the_stated_right_padding_in(
    cx: &mut TestAppContext,
) -> TestResult {
    let mut discriminated = false;
    for preset in NATIVE {
        let r = resolved(preset)?;
        let [_, Some(stated), _, _] = padding_of(&r.input.field(WidgetState::NONE)) else {
            continue;
        };
        let style = built(&r, geometry::input)?;
        let mut width = |style: StyleRefinement| -> TestResult<Pixels> {
            let [probe] = laid_out_as(cx, &r, Some(style), input, ["probe"])?;
            Ok(probe.size.width)
        };
        let drawn = width(style.clone())? - width(without_right(&style))?;
        assert_eq!(
            drawn,
            px(stated),
            "{preset} input: the right side adds {drawn:?}, not the stated {stated}px"
        );
        discriminated |= stated != 0.0;
    }
    assert!(
        discriminated,
        "input: no native preset states a right padding other than 0"
    );
    Ok(())
}

/// `style` with every padding side 0.
fn without_padding(style: &StyleRefinement) -> StyleRefinement {
    let mut style = style.clone();
    style.padding.top = Some(px(0.).into());
    style.padding.right = Some(px(0.).into());
    style.padding.bottom = Some(px(0.).into());
    style.padding.left = Some(px(0.).into());
    style
}

/// Under every native preset, at its own DPI, a Textarea refined as
/// `geometry::input`'s doc says -- the padding sides cleared -- draws no
/// padding: upstream pads only a single-line root (`input/input.rs:970-972`),
/// so a multi-line root's inset is 0, and the refinement's padding must not
/// reach it. The inset has no child to measure it by, so it is measured as
/// the size it adds: the Textarea's size with the padding cleared equals its
/// size with every side 0. The height the rule sets is removed, as the
/// showcase replaces it with its own, so the height is the content's.
///
/// Left in, the refinement's padding would reach the root (`:958`): at least
/// one preset states sides that then add to the width, or the sweep proves
/// nothing about the clearing.
#[gpui::test]
fn a_textarea_draws_no_padding(cx: &mut TestAppContext) {
    passes(a_textarea_draws_no_padding_in(cx));
}

fn a_textarea_draws_no_padding_in(cx: &mut TestAppContext) -> TestResult {
    let mut discriminated = false;
    for preset in NATIVE {
        let r = resolved(preset)?;
        let mut style = built(&r, geometry::input)?;
        style.size.height = None;
        let mut cleared = style.clone();
        cleared.padding = StyleRefinement::default().padding;
        let mut size = |style: StyleRefinement| -> TestResult<Size<Pixels>> {
            let [probe] = laid_out_as(cx, &r, Some(style), textarea, ["probe"])?;
            Ok(probe.size)
        };
        let none = size(without_padding(&style))?;
        let drawn = size(cleared)?;
        assert_eq!(
            drawn, none,
            "{preset} textarea: with the padding cleared it is {drawn:?}, not {none:?}, the \
             size with no padding, so something pads the multi-line root"
        );
        let [_, right, _, left] = padding_of(&r.input.field(WidgetState::NONE));
        let sides = left.unwrap_or(0.0) + right.unwrap_or(0.0);
        let reached = size(style)?.width - none.width;
        discriminated |= sides != 0.0 && reached == px(sides);
    }
    assert!(
        discriminated,
        "textarea: under no native preset does the refinement's padding, left in, add its \
         stated left and right sides, so clearing it proves nothing"
    );
    Ok(())
}

/// The height a control of one line takes at text scale 1: the part's stated
/// least one, or the line its text states, the vertical padding and the two
/// sides of its stroke where they come to more.
fn least(part: &PartStyle, text: &TextStyle) -> Option<f32> {
    let least = part.min_size[1]?;
    if !text.stated.contains(TextStated::LINE_HEIGHT) {
        return Some(least);
    }
    let stroke = stroke_width_of(part)?;
    let insets = part.padding.top + part.padding.bottom + stroke + stroke;
    Some(least.max(text.line_height + insets))
}

/// [`least`] and the part's margin above and below it.
fn boxed(part: &PartStyle, text: &TextStyle) -> Option<f32> {
    least(part, text).map(|least| least + part.margin.top + part.margin.bottom)
}

/// Under every native preset, at its own DPI: at text scale 1 each single-line
/// control is its stated height, or what its stated line and insets come to
/// ([`least`]), where the preset states one (KDE's menu and
/// list rows and GNOME's list row size to their content), and its text lies
/// inside it; at text scale 2
/// it is at least that tall, and its text still lies inside it. Growth is the
/// means, not the requirement: a control with no stated vertical padding whose
/// text exactly fills it at scale 2 (windows-11's list row) is correct.
#[gpui::test]
fn single_line_controls_are_their_stated_height_and_fit_the_text_at_every_scale(
    cx: &mut TestAppContext,
) {
    passes(single_line_controls_are_their_stated_height_and_fit_the_text_at_every_scale_in(cx));
}

fn single_line_controls_are_their_stated_height_and_fit_the_text_at_every_scale_in(
    cx: &mut TestAppContext,
) -> TestResult {
    type Case = (&'static str, Build, Geom, fn(&ResolvedTheme) -> Option<f32>);
    let cases: [Case; 6] = [
        ("button", probed_button, geometry::button, |r| {
            r.button.body(WidgetState::NONE).min_size[1]
        }),
        ("input", probed_input, geometry::input, |r| {
            least(
                &r.input.field(WidgetState::NONE),
                &r.input.text(WidgetState::NONE),
            )
        }),
        // A Select's and a Combobox's box is its frame and the field's
        // margin round it (kde-more.md K250).
        ("select", probed_select, geometry::select, |r| {
            boxed(
                &r.combo_box.field(WidgetState::NONE),
                &r.combo_box.label(WidgetState::NONE),
            )
        }),
        ("combobox", probed_combobox, geometry::combobox, |r| {
            boxed(
                &r.combo_box.field(WidgetState::NONE),
                &r.combo_box.label(WidgetState::NONE),
            )
        }),
        ("menu row", probed_menu_row, geometry::menu_item, |r| {
            r.menu.item(WidgetState::NONE).max_size[1]
        }),
        ("list item", probed_list_item, geometry::list_item, |r| {
            r.list.row(WidgetState::NONE).min_size[1]
        }),
    ];
    for (widget, build, geom, stated_of) in cases {
        for preset in NATIVE {
            let stated = stated_of(&resolved(preset)?).map(px);
            type Drawn = (Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
            let at = |factor: f32, cx: &mut TestAppContext| -> TestResult<Drawn> {
                let r = resolved_at(preset, factor)?;
                let style = built(&r, geom)?;
                let [text, probe] = laid_out_as(cx, &r, Some(style), build, [TEXT, "probe"])?;
                let [own] = laid_out_as(cx, &r, None, build, ["probe"])?;
                Ok((text, probe, own))
            };
            let fits = |text: Bounds<Pixels>, control: Bounds<Pixels>| {
                text.top() >= control.top() && text.bottom() <= control.bottom()
            };

            let (text, control, own) = at(1.0, cx)?;
            // A row with no stated height sizes to its content; only that
            // its text fits is checked.
            if let Some(stated) = stated {
                assert_eq!(
                    control.size.height, stated,
                    "{preset} {widget}: at text scale 1 the control is not its stated height \
                     {stated:?} (upstream's own: {:?})",
                    own.size.height
                );
            }
            assert!(
                fits(text, control),
                "{preset} {widget}: at text scale 1 the text at {text:?} is not inside the \
                 control at {control:?}"
            );

            // Just above 1, where the rule stops giving a control its stated
            // height, it must not come out shorter than at 1.
            let (text11, control11, _) = at(1.1, cx)?;
            assert!(
                control11.size.height >= control.size.height,
                "{preset} {widget}: at text scale 1.1 the control is {:?}, shorter than {:?} \
                 at scale 1",
                control11.size.height,
                control.size.height
            );
            assert!(
                fits(text11, control11),
                "{preset} {widget}: at text scale 1.1 the text at {text11:?} is not inside the \
                 control at {control11:?}"
            );

            let (text2, control2, _) = at(2.0, cx)?;
            assert!(
                control2.size.height >= control.size.height,
                "{preset} {widget}: at text scale 2 the control is {:?}, shorter than {:?} \
                 at scale 1",
                control2.size.height,
                control.size.height
            );
            assert!(
                fits(text2, control2),
                "{preset} {widget}: at text scale 2 the text at {text2:?} is not inside the \
                 control at {control2:?}"
            );
        }
    }
    Ok(())
}

// --- The Button label ---------------------------------------------------------

/// A Medium Button (upstream's default size) whose child is the text probe,
/// refined with `s`: a label passed as the Button's child.
fn labelled_button(
    s: Option<&StyleRefinement>,
    _: &mut Window,
    _: &mut Context<Harness>,
) -> AnyElement {
    Button::new("b")
        .child(styled(text_probe(), s))
        .into_any_element()
}
/// The text probe refined with `s`, in a bare `div`: the width the refinement
/// alone gives the text.
fn bare_label(s: Option<&StyleRefinement>, _: &mut Window, _: &mut Context<Harness>) -> AnyElement {
    div().child(styled(text_probe(), s)).into_any_element()
}

/// Under every native preset, at its own DPI, at text scale 1 and 1.5: a
/// label passed as a Medium Button's child and refined with
/// `geometry::button_label` is as wide as the same text refined alone.
/// Upstream sets the label's size on the content element
/// (`button_text_size`, `sizing.rs:337-343`, at `button/button.rs:884`), which
/// is `text_sm` at Medium and which the child's own size overrules; unstyled,
/// the child takes that `text_sm`.
#[gpui::test]
fn a_buttons_child_label_takes_the_button_font(cx: &mut TestAppContext) {
    passes(a_buttons_child_label_takes_the_button_font_in(cx));
}

fn a_buttons_child_label_takes_the_button_font_in(cx: &mut TestAppContext) -> TestResult {
    for preset in NATIVE {
        for factor in [1.0, 1.5] {
            let r = resolved_at(preset, factor)?;
            let style = built(&r, geometry::button_label)?;
            let mut width =
                |style: Option<StyleRefinement>, build: Build| text_width(cx, &r, style, build);
            let u = width(None, labelled_button)?;
            let s = width(Some(style.clone()), labelled_button)?;
            let e = width(Some(style), bare_label)?;
            assert_seam(
                u,
                s,
                e,
                &format!("{preset} button label at text scale {factor}"),
            );
        }
    }
    Ok(())
}

/// The width of the text probe `build` lays out under `r`, refined by `style`.
fn text_width(
    cx: &mut TestAppContext,
    r: &ResolvedTheme,
    style: Option<StyleRefinement>,
    build: Build,
) -> TestResult<Pixels> {
    let [text] = laid_out_as(cx, r, style, build, [TEXT])?;
    Ok(text.size.width)
}

// --- The Toggle ---------------------------------------------------------------

/// A Medium Toggle (upstream's default size) refined with `s`, whose child is
/// the text probe.
fn toggled_probe(
    s: Option<&StyleRefinement>,
    _: &mut Window,
    _: &mut Context<Harness>,
) -> AnyElement {
    styled(Toggle::new("t").child(text_probe()), s)
}

/// Under every native preset, at its own DPI, at text scale 1 and 1.5: the
/// text inside a Medium Toggle refined with `geometry::toggle` is as wide as
/// the same text refined alone. Upstream sets `text_sm` on a Medium Toggle's
/// root (`button/toggle.rs:224-229`) before the caller's refinement (`:271`);
/// unrefined, the text takes that `text_sm`.
#[gpui::test]
fn a_toggle_takes_the_button_font(cx: &mut TestAppContext) {
    passes(a_toggle_takes_the_button_font_in(cx));
}

fn a_toggle_takes_the_button_font_in(cx: &mut TestAppContext) -> TestResult {
    for preset in NATIVE {
        for factor in [1.0, 1.5] {
            let r = resolved_at(preset, factor)?;
            let style = built(&r, geometry::toggle)?;
            let mut width =
                |style: Option<StyleRefinement>, build: Build| text_width(cx, &r, style, build);
            let u = width(None, toggled_probe)?;
            let s = width(Some(style.clone()), toggled_probe)?;
            let e = width(Some(style), bare_label)?;
            assert_seam(u, s, e, &format!("{preset} toggle at text scale {factor}"));
        }
    }
    Ok(())
}

// --- The DataTable ------------------------------------------------------------

/// The debug selector on the [`OneCell`] table's row.
const ROW: &str = "row";

/// One column, one row, whose cell is the text probe.
struct OneCell;

impl TableDelegate for OneCell {
    fn columns_count(&self, _: &App) -> usize {
        1
    }

    fn rows_count(&self, _: &App) -> usize {
        1
    }

    fn column(&self, _: usize, _: &App) -> Column {
        Column::new("c", "C")
    }

    fn render_tr(
        &mut self,
        row_ix: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) -> gpui::Stateful<gpui::Div> {
        div().id(("row", row_ix)).debug_selector(|| ROW.into())
    }

    fn render_td(
        &mut self,
        _: usize,
        _: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        // A flex row, so the probe is as wide as its text, not the cell.
        div().flex().child(text_probe())
    }
}

/// A `DataTable` of [`OneCell`] at `size`, in a fixed-size container refined
/// with `s`; the table is virtualised, so the container gives it its size.
fn one_cell_table(
    size: gpui_component::Size,
    s: Option<&StyleRefinement>,
    window: &mut Window,
    cx: &mut Context<Harness>,
) -> AnyElement {
    let state = cx.new(|cx| TableState::new(OneCell, window, cx));
    styled(
        div()
            .size(px(300.))
            .child(DataTable::new(&state).with_size(size)),
        s,
    )
}

/// The one-cell table at upstream's default `Size::Medium`.
fn medium_table(
    s: Option<&StyleRefinement>,
    window: &mut Window,
    cx: &mut Context<Harness>,
) -> AnyElement {
    one_cell_table(gpui_component::Size::Medium, s, window, cx)
}

/// The one-cell table at `geometry::data_table_size` of the installed native
/// theme.
fn native_table(
    s: Option<&StyleRefinement>,
    window: &mut Window,
    cx: &mut Context<Harness>,
) -> AnyElement {
    let size = installed(cx, geometry::data_table_size);
    assert!(size.is_some(), "the native theme is installed");
    let Some(size) = size else {
        return div().into_any_element();
    };
    one_cell_table(size, s, window, cx)
}

/// Under every native preset, at its own DPI, at text scale 1 and 1.5: the
/// text of a cell in a `DataTable` sized with `geometry::data_table_size`,
/// whose container is refined with `geometry::table`, is as wide as the same
/// text refined alone. A `Size::Size` cell sets no text size of its own
/// (`table_cell_size`, `sizing.rs:323-333`), so it inherits the container's;
/// at `Size::Medium` the cell is `text_sm` and the text takes that.
#[gpui::test]
fn a_data_table_cell_takes_the_list_font(cx: &mut TestAppContext) {
    passes(a_data_table_cell_takes_the_list_font_in(cx));
}

fn a_data_table_cell_takes_the_list_font_in(cx: &mut TestAppContext) -> TestResult {
    for preset in NATIVE {
        for factor in [1.0, 1.5] {
            let r = resolved_at(preset, factor)?;
            let style = built(&r, geometry::table)?;
            let mut width =
                |style: Option<StyleRefinement>, build: Build| text_width(cx, &r, style, build);
            let u = width(Some(style.clone()), medium_table)?;
            let s = width(Some(style.clone()), native_table)?;
            let e = width(Some(style), bare_label)?;
            assert_seam(
                u,
                s,
                e,
                &format!("{preset} data table cell at text scale {factor}"),
            );
        }
    }
    Ok(())
}

/// The bottom border upstream draws under a `DataTable` row (`table/state.rs:4315`,
/// `border_b_1()`), inside the row's height.
const ROW_BORDER: f32 = 1.0;

/// Under every native preset, at its own DPI: the text of a cell in a
/// `DataTable` sized with `geometry::data_table_size`, whose container is
/// refined with `geometry::table`, lies inside its row at text scales 1, 1.1
/// and 2, and at 1 the row is `data_table_size`'s stated height. Upstream sets
/// a `Size::Size` row's height verbatim (`table/state.rs:4284`, `:4313`;
/// `sizing.rs:57-64`), so above a text scale of 1 the builder grows the row
/// around the scaled text, which at 2 overruns every native preset's row.
/// Above 1 the text lies inside the cell's padding too, the cell's own
/// (`table_cell_padding`, `sizing.rs:89-94`) above it and the padding and
/// the row's bottom border ([`ROW_BORDER`]) below it, which a row that holds
/// only the line and the padding overlaps.
#[gpui::test]
fn a_data_table_row_holds_its_text_at_every_scale(cx: &mut TestAppContext) {
    passes(a_data_table_row_holds_its_text_at_every_scale_in(cx));
}

fn a_data_table_row_holds_its_text_at_every_scale_in(cx: &mut TestAppContext) -> TestResult {
    for preset in NATIVE {
        for factor in [1.0, 1.1, 2.0] {
            let r = resolved_at(preset, factor)?;
            let [text, row] = laid_out_as(
                cx,
                &r,
                Some(built(&r, geometry::table)?),
                native_table,
                [TEXT, ROW],
            )?;
            if factor <= 1.0 {
                let gpui_component::Size::Size(stated) = built(&r, geometry::data_table_size)?
                else {
                    return Err(format!("{preset}: data_table_size is not a Size::Size"));
                };
                assert_eq!(
                    row.size.height, stated,
                    "{preset}: at text scale 1 the row is not data_table_size's {stated:?}"
                );
            }
            assert!(
                text.top() >= row.top() && text.bottom() <= row.bottom(),
                "{preset}: at text scale {factor} the cell text at {text:?} is not inside its \
                 row at {row:?}"
            );
            if factor > 1.0 {
                let gpui_component::Size::Size(stated) = built(&r, geometry::data_table_size)?
                else {
                    return Err(format!("{preset}: data_table_size is not a Size::Size"));
                };
                let pad = gpui_component::Size::Size(stated).table_cell_padding();
                assert!(
                    text.top() >= row.top() + pad.top
                        && text.bottom() <= row.bottom() - pad.bottom - px(ROW_BORDER),
                    "{preset}: at text scale {factor} the cell text at {text:?} is not inside \
                     the padding, {pad:?}, and the bottom border of its row at {row:?}"
                );
            }
        }
    }
    Ok(())
}

/// The fill both tooltip builders below give the bubble, which finds it among
/// the painted quads; no preset states it.
const BUBBLE_MARKER: u32 = 0x12_34_56;

/// The presets the two ways of building a tooltip are compared under, each
/// stating its own `tooltip.panel.max_size[0]`.
const TOOLTIP_WAY_PRESETS: [&str; 3] = ["kde-breeze", "windows-11", "adwaita"];

/// The key binding a keyed tooltip shows, as the showcase's panel toggle's
/// `secondary-b` reads on Linux and Windows (`app::init`).
const TOOLTIP_KEY: &str = "ctrl-b";

/// The text as an element refined by `geometry::tooltip_content`, the
/// bubble by `geometry::tooltip`; with `key`, the key binding beside the
/// text.
fn content_way(
    key: Option<&'static str>,
    s: Option<&StyleRefinement>,
    w: &mut Window,
    cx: &mut Context<Harness>,
) -> AnyElement {
    let content = installed(cx, geometry::tooltip_content);
    let tooltip = Tooltip::element(move |_, _| {
        let body = div()
            .debug_selector(|| TOOLTIP_TEXT.into())
            .child(LONG_TOOLTIP);
        match &content {
            Some(style) => body.refine_style(style),
            None => body,
        }
    });
    marked(tooltip, key, s, w, cx)
}

/// `Tooltip::new(text)`, the bubble refined by `geometry::tooltip` and given
/// the theme's `tooltip.panel.max_size[0]`, as the showcase's `action_tooltip`
/// builds it; with `key`, the key binding beside the text.
fn max_width_way(
    key: Option<&'static str>,
    s: Option<&StyleRefinement>,
    w: &mut Window,
    cx: &mut Context<Harness>,
) -> AnyElement {
    let max = cx
        .native_theme()
        .and_then(|t| t.resolved(cx))
        .map(tooltip_max_width);
    assert!(
        max.as_ref().is_none_or(Result::is_ok),
        "{:?}",
        max.as_ref().and_then(|m| m.as_ref().err())
    );
    let max = max.and_then(Result::ok);
    let tooltip = Tooltip::new(LONG_TOOLTIP);
    let tooltip = match max {
        Some(max) => tooltip.max_w(max),
        None => tooltip,
    };
    marked(tooltip, key, s, w, cx)
}

/// `tooltip` refined by `s`, with the key binding `key` where one is given,
/// filled with [`BUBBLE_MARKER`] and built.
fn marked(
    tooltip: Tooltip,
    key: Option<&'static str>,
    s: Option<&StyleRefinement>,
    w: &mut Window,
    cx: &mut Context<Harness>,
) -> AnyElement {
    let tooltip = match s {
        Some(style) => tooltip.refine_style(style),
        None => tooltip,
    };
    let tooltip = match key {
        Some(key) => {
            let keystroke = Keystroke::parse(key);
            assert!(keystroke.is_ok(), "{key}: {:?}", keystroke.as_ref().err());
            tooltip.key_binding(keystroke.ok().map(Kbd::new))
        }
        None => tooltip,
    };
    tooltip
        .bg(gpui::rgb(BUBBLE_MARKER))
        .build(w, cx)
        .into_any_element()
}

fn content_way_unkeyed(
    s: Option<&StyleRefinement>,
    w: &mut Window,
    cx: &mut Context<Harness>,
) -> AnyElement {
    content_way(None, s, w, cx)
}
fn max_width_way_unkeyed(
    s: Option<&StyleRefinement>,
    w: &mut Window,
    cx: &mut Context<Harness>,
) -> AnyElement {
    max_width_way(None, s, w, cx)
}
fn content_way_keyed(
    s: Option<&StyleRefinement>,
    w: &mut Window,
    cx: &mut Context<Harness>,
) -> AnyElement {
    content_way(Some(TOOLTIP_KEY), s, w, cx)
}
fn max_width_way_keyed(
    s: Option<&StyleRefinement>,
    w: &mut Window,
    cx: &mut Context<Harness>,
) -> AnyElement {
    max_width_way(Some(TOOLTIP_KEY), s, w, cx)
}

/// The theme's tooltip width, `tooltip.panel.max_size[0]`, the outer width.
fn tooltip_max_width(r: &ResolvedTheme) -> TestResult<Pixels> {
    let max = r.tooltip.panel.max_size[0].ok_or("the tooltip states no width")?;
    Ok(px(max))
}

/// The bubble `build` paints under `preset`, refined by `geometry::tooltip`:
/// the quad filled with [`BUBBLE_MARKER`], in logical pixels.
fn bubble(
    cx: &mut TestAppContext,
    preset: &str,
    build: Build,
) -> TestResult<Option<Bounds<Pixels>>> {
    install(cx, &resolved(preset)?)?;
    let style = native_style(preset, geometry::tooltip)?;
    let (_, cx) = cx.add_window_view(|_, _| Harness {
        style: Some(style),
        build,
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    Ok(cx.update(|window, _| {
        let marker: gpui::Background = gpui::rgb(BUBBLE_MARKER).into();
        let scale = window.scale_factor();
        window
            .painted_quads()
            .into_iter()
            .find(|q| q.background == marker)
            .map(|q| {
                Bounds::new(
                    gpui::point(
                        px(q.bounds.origin.x.0 / scale),
                        px(q.bounds.origin.y.0 / scale),
                    ),
                    gpui::size(
                        px(q.bounds.size.width.0 / scale),
                        px(q.bounds.size.height.0 / scale),
                    ),
                )
            })
    }))
}

/// The tooltip's bubble keeps to the theme's `tooltip.panel.max_size[0]`, its outer
/// width, built as `Tooltip::new(text)` given that width.
///
/// Without a key binding it is the same bubble as the text as an element
/// refined by `geometry::tooltip_content`: gpui-component 0.10.0 gives the
/// text's box a zero minimum width and clips it (`src/tooltip.rs:134-144`),
/// so a maximum width on the bubble now wraps the text inside it; before,
/// the text ran on past the bubble. With a key binding the two differ: the
/// content's width counts the text alone, and the key and the gap before it
/// widen the bubble past the theme's width, which is why the showcase's
/// `action_tooltip`, whose tooltips show a key, is built the first way. The
/// text is one long line, which every preset here wraps.
#[gpui::test]
fn the_tooltip_bubble_keeps_to_the_themes_width(cx: &mut TestAppContext) {
    passes(the_tooltip_bubble_keeps_to_the_themes_width_in(cx));
}

fn the_tooltip_bubble_keeps_to_the_themes_width_in(cx: &mut TestAppContext) -> TestResult {
    for preset in TOOLTIP_WAY_PRESETS {
        let max = tooltip_max_width(&resolved(preset)?)?;
        let by_content = bubble(cx, preset, content_way_unkeyed)?;
        let by_max_width = bubble(cx, preset, max_width_way_unkeyed)?;
        assert_eq!(
            by_content.map(|b| b.size.width),
            Some(max),
            "{preset}: the bubble built through tooltip_content is not the theme's {max:?} wide, \
             so the text did not wrap at it"
        );
        assert_eq!(
            by_max_width, by_content,
            "{preset}: Tooltip::new with the theme's max width is not the bubble \
             tooltip_content builds"
        );
        let keyed_max_width = bubble(cx, preset, max_width_way_keyed)?.map(|b| b.size.width);
        assert_eq!(
            keyed_max_width,
            Some(max),
            "{preset}: with a key binding, the bubble of Tooltip::new with the theme's max width \
             is not the theme's {max:?} wide"
        );
        let keyed_content = bubble(cx, preset, content_way_keyed)?.map(|b| b.size.width);
        assert!(
            keyed_content.is_some_and(|w| w > max),
            "{preset}: with a key binding, the bubble built through tooltip_content is \
             {keyed_content:?} wide, not past the theme's {max:?}: action_tooltip's reason for \
             Tooltip::new no longer holds"
        );
    }
    Ok(())
}

/// How a rich-text view of [`RichTextViews`] is refined.
#[derive(Clone, Copy)]
enum Refined {
    /// Upstream's own look.
    Upstream,
    /// `geometry::list_marker`, `geometry::blockquote` and
    /// `geometry::paragraph_gap`.
    Theme,
    /// As `Theme`, the quote's margins and its width taken away.
    NoQuoteMargin,
    /// As `Theme`, the paragraph gap 0.
    NoGap,
}

/// A Markdown view's state.
type TextState = gpui::Entity<gpui_component::text::TextViewState>;

/// Markdown views one over another in a column 600 wide, each of its state
/// and refined as it says.
struct RichTextViews(Vec<(TextState, Refined)>);

impl Render for RichTextViews {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use gpui::prelude::FluentBuilder as _;
        use gpui_component::text::{TextView, TextViewStyle};
        // As `Harness`: gpui-component's root makes the installed font size
        // the rem.
        window.set_rem_size(cx.theme().font_size);
        let rem = window.rem_size();
        let marker = installed(cx, geometry::list_marker);
        let quote = installed(cx, geometry::blockquote);
        let gap = installed(cx, geometry::paragraph_gap).flatten();
        let family = cx.theme().font_family.clone();
        div()
            .w(px(600.))
            .flex()
            .flex_col()
            .font_family(family)
            .children(self.0.iter().map(|(state, refined)| {
                let view = TextView::new(state);
                let view = match refined {
                    Refined::Upstream => view,
                    Refined::Theme | Refined::NoQuoteMargin | Refined::NoGap => {
                        let quote = match refined {
                            Refined::NoQuoteMargin => quote.as_ref().map(without_margins),
                            _ => quote.clone(),
                        };
                        let gap = match refined {
                            Refined::NoGap => Some(gpui::rems(0.)),
                            _ => gap.map(|gap| gpui::rems(gap / rem)),
                        };
                        view.when_some(marker.clone(), TextView::list_style)
                            .when_some(quote, TextView::blockquote_style)
                            .when_some(gap, |view, gap| {
                                view.style(TextViewStyle::default().paragraph_gap(gap))
                            })
                    }
                };
                div().w_full().child(view)
            }))
    }
}

/// `style` with no margin and no width of its own.
fn without_margins(style: &StyleRefinement) -> StyleRefinement {
    let mut style = style.clone();
    style.margin = Default::default();
    style.size.width = None;
    style
}

/// Where a caret before the first `word` of `source` showed in `state`'s
/// view.
fn caret_at(
    cx: &mut gpui::VisualTestContext,
    state: &TextState,
    source: &str,
    word: &str,
) -> TestResult<Bounds<Pixels>> {
    let offset = source
        .find(word)
        .ok_or_else(|| format!("{word:?} is not in {source:?}"))?;
    state
        .read_with(cx, |state, _| {
            state.bounds_for_source_offset(offset, gpui_component::text::CaretAffinity::Downstream)
        })
        .ok_or_else(|| format!("{word:?} was not painted"))
}

/// 5481: under kde-breeze a Markdown `TextView` lays three of the theme's
/// rich-text metrics through upstream's refinements: a bulleted item's text
/// starts `rich_text.list_indent` (40, K743) after the paragraph's, by
/// `geometry::list_marker`'s least width of the marker's column (gpui-base
/// `text/node.rs`, `render_list_item_row`, which refines the column after
/// its own `min_w` 1.4 body sizes); a quote's text starts its left margin
/// (40, K745) further in than the same quote without its margins, by
/// `geometry::blockquote`'s margin on the quote's box (`BlockNode::Blockquote`,
/// refined after its `w_full`); and two paragraphs stand
/// `rich_text.block_spacing` (6, K797, K798) further apart than with no
/// paragraph gap, by `geometry::paragraph_gap` divided by the window's rem
/// size into `TextViewStyle::paragraph_gap` (gpui-component
/// `text/compat.rs`, `resolve_component_style`). Upstream's own view
/// differs in the indent and the gap, or the inputs prove nothing.
#[gpui::test]
fn a_markdown_view_lays_the_stated_list_indent_quote_margin_and_block_spacing(
    cx: &mut TestAppContext,
) {
    passes(a_markdown_view_lays_the_stated_list_indent_quote_margin_and_block_spacing_in(cx));
}

fn a_markdown_view_lays_the_stated_list_indent_quote_margin_and_block_spacing_in(
    cx: &mut TestAppContext,
) -> TestResult {
    const RICH: &str = "a\n\n- one\n\n> four\n";
    const PARAGRAPHS: &str = "a\n\nb\n";
    let r = resolved("kde-breeze")?;
    let indent = r
        .rich_text
        .list_indent
        .ok_or("kde-breeze states no list indent")?;
    let margin = px_of(built(&r, geometry::blockquote)?.margin.left)?;
    let spacing =
        built(&r, geometry::paragraph_gap)?.ok_or("kde-breeze states no block spacing")?;
    install(cx, &r)?;
    let views = [
        (RICH, Refined::Upstream),
        (RICH, Refined::Theme),
        (RICH, Refined::NoQuoteMargin),
        (PARAGRAPHS, Refined::Upstream),
        (PARAGRAPHS, Refined::Theme),
        (PARAGRAPHS, Refined::NoGap),
    ];
    let (root, cx) = cx.add_window_view(|_, cx| {
        RichTextViews(
            views
                .map(|(source, refined)| {
                    let state = cx.new(|cx| {
                        gpui_component::text::TextViewState::markdown(source, cx).hit_testable(true)
                    });
                    (state, refined)
                })
                .to_vec(),
        )
    });
    for _ in 0..3 {
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
    let states = root.read_with(cx, |root, _| {
        root.0
            .iter()
            .map(|(state, _)| state.clone())
            .collect::<Vec<_>>()
    });
    let [
        rich_upstream,
        rich_theme,
        rich_no_margin,
        upstream,
        theme,
        no_gap,
    ] = &states[..]
    else {
        return Err(format!("{} views, not six", states.len()));
    };

    let indented = |cx: &mut gpui::VisualTestContext, state: &TextState| -> TestResult<Pixels> {
        Ok(caret_at(cx, state, RICH, "one")?.left() - caret_at(cx, state, RICH, "a")?.left())
    };
    let upstream_indent = indented(cx, rich_upstream)?;
    let theme_indent = indented(cx, rich_theme)?;
    assert_seam(
        upstream_indent,
        theme_indent,
        px(indent),
        "a list item's text",
    );

    let quote_moved = caret_at(cx, rich_theme, RICH, "four")?.left()
        - caret_at(cx, rich_no_margin, RICH, "four")?.left();
    assert!(margin > px(0.), "kde-breeze states no quote margin");
    assert_eq!(
        quote_moved, margin,
        "a quote's text: its margin moves it {quote_moved:?}, not the stated {margin:?}"
    );

    let apart = |cx: &mut gpui::VisualTestContext, state: &TextState| -> TestResult<Pixels> {
        Ok(caret_at(cx, state, PARAGRAPHS, "b")?.top()
            - caret_at(cx, state, PARAGRAPHS, "a")?.top())
    };
    let lines = apart(cx, no_gap)?;
    assert_seam(
        apart(cx, upstream)? - lines,
        apart(cx, theme)? - lines,
        spacing,
        "two paragraphs' gap",
    );
    Ok(())
}
