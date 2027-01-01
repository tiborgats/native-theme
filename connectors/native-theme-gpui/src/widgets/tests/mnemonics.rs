//! Mnemonics slice 2 (design ruling on mnemonics, §4 "Slice 2"): the
//! labelled controls the connector draws, read with mnemonics, take Alt and
//! their letter wherever the focus is in their window, as KDE's Qt Widgets
//! do (kde-more.md K616 to K626, K644, K647 to K654), through core's
//! `fonts::mnemonic_in_window`.

use gpui::{App, FocusHandle, prelude::FluentBuilder as _};
use native_theme::{ResolvedTheme, ThemeContext};

use super::*;

mod group_box;

/// What the controls of a stage did, by name.
type Log = Rc<RefCell<Vec<&'static str>>>;

/// The state the stage's controls show and change.
#[derive(Default)]
struct Shown {
    wrap: Cell<bool>,
    red: Cell<bool>,
    tab: Cell<usize>,
}

fn kde() -> ResolvedTheme {
    preset_resolved(Preset::KdeBreeze, &ThemeContext::light())
}

/// A key pressed and the window drawn again.
fn key(cx: &mut VisualTestContext, key: &str) {
    activate_key(cx, key);
    redraw(cx);
}

/// A window under `r` drawing `controls` beside an element that holds the
/// focus.
fn stage<'a>(
    cx: &'a mut TestAppContext,
    r: &ResolvedTheme,
    controls: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> (&'a mut VisualTestContext, FocusHandle) {
    let anchor = cx.update(|cx| cx.focus_handle());
    let focus = anchor.clone();
    let build: Build = Box::new(move |window, cx| {
        div()
            .child(controls(window, cx))
            .child(div().id("anchor").track_focus(&focus).size(px(10.)))
            .into_any_element()
    });
    let cx = window_with_preset_resolved(cx, r, build);
    let held = anchor.clone();
    cx.update(|window, cx| held.focus(window, cx));
    redraw(cx);
    (cx, anchor)
}

/// A push button `&Go`, a check box `&Wrap`, a radio button `&Red` and a
/// tab bar `&Alpha`, `&Beta`, each read with mnemonics, logging and
/// keeping what they do in `log` and `shown`.
fn controls(
    log: &Log,
    shown: &Rc<Shown>,
) -> impl Fn(&mut Window, &mut App) -> AnyElement + 'static {
    let (log, shown) = (log.clone(), shown.clone());
    move |_, _| {
        let (go, wrap, red, tab) = (log.clone(), shown.clone(), shown.clone(), shown.clone());
        div()
            .child(
                Button::new("go")
                    .label("&Go")
                    .mnemonics()
                    .on_click(move |_, _, _| go.borrow_mut().push("Go")),
            )
            .child(
                Checkbox::new("wrap")
                    .label("&Wrap")
                    .mnemonics()
                    .checked(shown.wrap.get())
                    .on_change(move |on, _, _| wrap.wrap.set(*on)),
            )
            .child(
                Radio::new("red")
                    .label("&Red")
                    .mnemonics()
                    .checked(shown.red.get())
                    .on_change(move |on, _, _| red.red.set(*on)),
            )
            .child(
                TabBar::new("tabs")
                    .mnemonics()
                    .child(Tab::new("&Alpha"))
                    .child(Tab::new("&Beta"))
                    .selected_index(shown.tab.get())
                    .on_click(move |ix, _, _| tab.tab.set(*ix)),
            )
            .into_any_element()
    }
}

/// K616, K617, K618, K624, K625: under kde-breeze, Alt and a push button's
/// letter clicks it, the focus staying where it was; a check box's toggles
/// it and gives it the focus, which Space then toggles again; a radio
/// button's checks it; a tab's that is not current makes it current, the
/// focus staying; the current tab's does nothing; the letter alone does
/// nothing.
#[gpui::test]
fn alt_and_a_controls_letter_acts_on_it(cx: &mut TestAppContext) {
    let (log, shown) = (Log::default(), Rc::new(Shown::default()));
    let (cx, anchor) = stage(cx, &kde(), controls(&log, &shown));
    let on_anchor = |cx: &mut VisualTestContext| {
        let anchor = anchor.clone();
        cx.update(|window, _| anchor.is_focused(window))
    };
    key(cx, "g");
    assert!(log.borrow().is_empty(), "K625: g alone clicked Go");
    key(cx, "alt-g");
    assert_eq!(*log.borrow(), vec!["Go"], "K616: Alt+G");
    assert!(on_anchor(cx), "K616: the click moved the focus");
    key(cx, "alt-b");
    assert_eq!(shown.tab.get(), 1, "K624: Alt+B");
    assert!(on_anchor(cx), "K624: the tab took the focus");
    key(cx, "alt-b");
    assert_eq!(shown.tab.get(), 1, "K624: Alt+B on the current tab");
    key(cx, "alt-w");
    assert!(shown.wrap.get(), "K617: Alt+W did not toggle Wrap");
    assert!(!on_anchor(cx), "K617: Wrap took no focus");
    key(cx, "space");
    assert!(!shown.wrap.get(), "K617: Space did not reach Wrap");
    key(cx, "alt-r");
    assert!(shown.red.get(), "K618: Alt+R did not check Red");
    assert_eq!(*log.borrow(), vec!["Go"], "a letter clicked Go again");
}

/// A button in a popover that its click closes is clicked once by Alt and its
/// letter: pressed again while the popover fades out over its 200 ms, the
/// letter does nothing. Still offered there, the button would be clicked a
/// second time.
#[gpui::test]
fn a_leaving_popovers_button_takes_no_letter(cx: &mut TestAppContext) {
    const PANEL: &str = "native-popover-panel";
    let (log, open) = (Log::default(), Rc::new(Cell::new(true)));
    let (clicks, is_open) = (log.clone(), open.clone());
    let (cx, _) = stage(cx, &kde(), move |_, _| {
        let (clicks, closes) = (clicks.clone(), is_open.clone());
        Popover::new("p")
            .open(is_open.get())
            .trigger_with(|_, _, _| div().w(px(80.)).h(px(30.)).into_any_element())
            .content(move |_, _, _| {
                Button::new("go")
                    .label("&Go")
                    .mnemonics()
                    .on_click(move |_, window, _| {
                        clicks.borrow_mut().push("Go");
                        closes.set(false);
                        window.refresh();
                    })
            })
            .into_any_element()
    });
    overlay::settle(cx);
    assert!(overlay::shown(cx, PANEL), "precondition: open");
    key(cx, "alt-g");
    assert_eq!(*log.borrow(), vec!["Go"], "open, the letter clicks");
    overlay::later(cx, 50);
    assert!(overlay::shown(cx, PANEL), "precondition: on its way out");
    key(cx, "alt-g");
    assert_eq!(*log.borrow(), vec!["Go"], "on its way out, clicked again");
}

/// Ruling 2 and K595: under a theme that states no mnemonic mode
/// (`material-3`) no letter acts, and the labels show without their marks.
#[gpui::test]
fn without_a_stated_mode_no_letter_acts(cx: &mut TestAppContext) {
    let silent = preset_resolved(Preset::Material3, &ThemeContext::light());
    let (log, shown) = (Log::default(), Rc::new(Shown::default()));
    let (cx, _) = stage(cx, &silent, controls(&log, &shown));
    for k in ["alt-g", "alt-w", "alt-r", "alt-b"] {
        key(cx, k);
    }
    assert!(log.borrow().is_empty(), "Go clicked");
    assert!(
        !shown.wrap.get() && !shown.red.get() && shown.tab.get() == 0,
        "a control changed"
    );
}

/// K621, K644, K623: push buttons sharing a letter take the focus in turn,
/// in the order they were made, wrapping, none clicked; Space then presses
/// the one focused. A disabled one neither reacts nor counts: beside one,
/// the letter clicks the other.
#[gpui::test]
fn push_buttons_sharing_a_letter_take_the_focus_in_turn(base: &mut TestAppContext) {
    let log = Log::default();
    let shared = log.clone();
    let mut app = base.new_app();
    let (cx, _) = stage(&mut app, &kde(), move |_, _| {
        let (go, gold) = (shared.clone(), shared.clone());
        div()
            .child(
                Button::new("go")
                    .label("&Go")
                    .mnemonics()
                    .on_click(move |_, _, _| go.borrow_mut().push("Go")),
            )
            .child(
                Button::new("gold")
                    .label("&Gold")
                    .mnemonics()
                    .on_click(move |_, _, _| gold.borrow_mut().push("Gold")),
            )
            .into_any_element()
    });
    key(cx, "alt-g");
    key(cx, "alt-g");
    assert!(log.borrow().is_empty(), "K621: a press clicked");
    key(cx, "space");
    assert_eq!(*log.borrow(), vec!["Gold"], "K621: the second press");
    key(cx, "alt-g");
    key(cx, "space");
    assert_eq!(*log.borrow(), vec!["Gold", "Go"], "K621: wrapping");

    let log = Log::default();
    let shared = log.clone();
    let mut app = base.new_app();
    let (cx, _) = stage(&mut app, &kde(), move |_, _| {
        let (go, gold) = (shared.clone(), shared.clone());
        div()
            .child(
                Button::new("go")
                    .label("&Go")
                    .mnemonics()
                    .disabled(true)
                    .on_click(move |_, _, _| go.borrow_mut().push("Go")),
            )
            .child(
                Button::new("gold")
                    .label("&Gold")
                    .mnemonics()
                    .on_click(move |_, _, _| gold.borrow_mut().push("Gold")),
            )
            .into_any_element()
    });
    key(cx, "alt-g");
    assert_eq!(*log.borrow(), vec!["Gold"], "K623");
}

/// K662, K664: a check box and a radio button sharing a letter each take
/// the focus alone on their turn, nothing toggled or checked, Space then
/// acting on the one focused; K678: tabs of two tab bars sharing a letter
/// are each made current in its own bar on their turns; a toolbar's button
/// and a button with a menu take no key, so beside them a letter is
/// another control's alone.
#[gpui::test]
fn sharers_take_their_turns_and_some_buttons_take_no_key(cx: &mut TestAppContext) {
    let shown = Rc::new(Shown::default());
    let wide = Rc::new(Cell::new(false));
    let other = Rc::new(Cell::new(0_usize));
    let log = Log::default();
    let (state, checked, second, clicked) =
        (shown.clone(), wide.clone(), other.clone(), log.clone());
    let (cx, anchor) = stage(cx, &kde(), move |_, _| {
        let (wrap, tab, wide, second) = (
            state.clone(),
            state.clone(),
            checked.clone(),
            second.clone(),
        );
        let (tool, menu, theme) = (clicked.clone(), clicked.clone(), clicked.clone());
        div()
            .child(
                Checkbox::new("wrap")
                    .label("&Wrap")
                    .mnemonics()
                    .checked(state.wrap.get())
                    .on_change(move |on, _, _| wrap.wrap.set(*on)),
            )
            .child(
                Radio::new("wide")
                    .label("&Wide")
                    .mnemonics()
                    .checked(checked.get())
                    .on_change(move |on, _, _| wide.set(*on)),
            )
            .child(
                TabBar::new("first")
                    .mnemonics()
                    .child(Tab::new("&Alpha"))
                    .child(Tab::new("&Beta"))
                    .selected_index(state.tab.get())
                    .on_click(move |ix, _, _| tab.tab.set(*ix)),
            )
            .child(
                TabBar::new("second")
                    .mnemonics()
                    .child(Tab::new("&Cat"))
                    .child(Tab::new("&Bird"))
                    .selected_index(second.get())
                    .on_click({
                        let second = second.clone();
                        move |ix, _, _| second.set(*ix)
                    }),
            )
            .child(
                Button::new("tool")
                    .label("&Tool")
                    .toolbar()
                    .mnemonics()
                    .on_click(move |_, _, _| tool.borrow_mut().push("Tool")),
            )
            .child(
                Button::new("more")
                    .label("&More")
                    .mnemonics()
                    .menu(|b| b)
                    .on_click(move |_, _, _| menu.borrow_mut().push("More")),
            )
            .child(
                Button::new("theme")
                    .label("&Theme")
                    .mnemonics()
                    .on_click(move |_, _, _| theme.borrow_mut().push("Theme")),
            )
            .into_any_element()
    });
    key(cx, "alt-w");
    assert!(!shown.wrap.get(), "K662: Wrap toggled on its turn");
    assert!(
        !cx.update(|window, _| anchor.is_focused(window)),
        "K662: Wrap took no focus"
    );
    key(cx, "space");
    assert!(shown.wrap.get(), "K662: Space did not reach Wrap");
    key(cx, "alt-w");
    assert!(!wide.get(), "K664: Wide checked on its turn");
    key(cx, "space");
    assert!(wide.get(), "K664: Space did not reach Wide");
    key(cx, "alt-b");
    assert_eq!(
        (shown.tab.get(), other.get()),
        (1, 0),
        "K678: the first bar's turn"
    );
    key(cx, "alt-b");
    assert_eq!(
        (shown.tab.get(), other.get()),
        (1, 1),
        "K678: the second bar's turn"
    );
    key(cx, "alt-t");
    assert_eq!(
        *log.borrow(),
        vec!["Theme"],
        "a toolbar's button shared Alt+T"
    );
    key(cx, "alt-m");
    assert_eq!(
        *log.borrow(),
        vec!["Theme"],
        "a button with a menu took Alt+M"
    );
}

/// K660: push buttons sharing a letter take their turns in the layout's
/// order, as Qt's creation order was in every probe: a button hidden, as
/// on a tab not shown, and shown again takes its first turn again before
/// the one laid after it.
#[gpui::test]
fn a_control_shown_again_keeps_its_place_in_the_turns(cx: &mut TestAppContext) {
    let log = Log::default();
    let shared = log.clone();
    let named = Rc::new(Cell::new(true));
    let shown = named.clone();
    let (cx, _) = stage(cx, &kde(), move |_, _| {
        let (name, new) = (shared.clone(), shared.clone());
        div()
            .when(shown.get(), |page| {
                page.child(
                    Button::new("name")
                        .label("&Name")
                        .mnemonics()
                        .on_click(move |_, _, _| name.borrow_mut().push("Name")),
                )
            })
            .child(
                Button::new("new")
                    .label("&New")
                    .mnemonics()
                    .on_click(move |_, _, _| new.borrow_mut().push("New")),
            )
            .into_any_element()
    });
    named.set(false);
    redraw(cx);
    named.set(true);
    redraw(cx);
    key(cx, "alt-n");
    key(cx, "space");
    assert_eq!(*log.borrow(), vec!["Name"], "K660: the first turn");
    key(cx, "alt-n");
    key(cx, "space");
    assert_eq!(*log.borrow(), vec!["Name", "New"], "K660: the second turn");
}

/// A view holding one push button read with mnemonics.
struct Pane {
    id: &'static str,
    label: &'static str,
    log: Log,
}

impl Render for Pane {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        let (name, log) = (self.label, self.log.clone());
        Button::new(self.id)
            .label(self.label)
            .mnemonics()
            .on_click(move |_, _, _| log.borrow_mut().push(name))
    }
}

/// Review 24 S4: the turns follow the order the controls are laid in
/// (K660's creation order) under gpui's cached views too. `&Save` in a
/// cached view laid before `&Send` in another; with Alt held, the first
/// view drawn again alone, as a hover of its button would have it, does
/// not hand the first turn to `&Send`. Shown failing with the offers
/// ordered by when they were last drawn.
#[gpui::test]
fn a_cached_view_drawn_again_keeps_its_controls_turns(cx: &mut TestAppContext) {
    let log = Log::default();
    let panes = cx.update(|cx| {
        let mut pane = |id, label| {
            let log = log.clone();
            cx.new(|_| Pane { id, label, log })
        };
        (pane("save", "&Save"), pane("send", "&Send"))
    });
    let (first, second) = (panes.0.clone(), panes.1.clone());
    let (cx, _) = stage(cx, &kde(), move |_, _| {
        let cached = |view: &Entity<Pane>| {
            gpui::AnyView::from(view.clone()).cached(gpui::StyleRefinement::default())
        };
        div()
            .child(cached(&first))
            .child(cached(&second))
            .into_any_element()
    });
    // A key first, as gpui draws every view again when the input turns from
    // the pointer to the keyboard.
    key(cx, "f5");
    cx.simulate_modifiers_change(Modifiers::alt());
    redraw(cx);
    cx.update(|_, cx| panes.0.update(cx, |_, cx| cx.notify()));
    redraw(cx);
    key(cx, "alt-s");
    cx.simulate_modifiers_change(Modifiers::default());
    key(cx, "space");
    assert_eq!(*log.borrow(), vec!["&Save"], "K660: the first turn");
}

/// K622: a push button sharing its letter with a menu title takes the
/// first press (the focus alone), the title's menu opens at the second.
#[gpui::test]
fn a_button_and_a_title_sharing_a_letter_take_turns(cx: &mut TestAppContext) {
    let log = Log::default();
    let shared = log.clone();
    let held: Rc<RefCell<Option<Entity<MenuBar>>>> = Rc::default();
    let shown_bar = held.clone();
    let (cx, anchor) = stage(cx, &kde(), move |_, _| {
        let go = shared.clone();
        div()
            .children(shown_bar.borrow().clone())
            .child(
                Button::new("go")
                    .label("&Go")
                    .mnemonics()
                    .on_click(move |_, _, _| go.borrow_mut().push("Go")),
            )
            .into_any_element()
    });
    let bar = cx.update(|_, cx| {
        cx.new(|cx| {
            MenuBar::of(Vec::new(), cx)
                .menu("&Go", |b| b.item(MenuItem::new("&Back")))
                .mnemonics()
        })
    });
    *held.borrow_mut() = Some(bar.clone());
    redraw(cx);
    let open =
        |cx: &mut VisualTestContext| bar.read_with(cx, |b, _| b.open_menu().map(|(ix, _)| ix));
    key(cx, "alt-g");
    assert_eq!(open(cx), None, "K622: press 1 opened the menu");
    assert!(log.borrow().is_empty(), "K622: press 1 clicked Go");
    let focus = anchor.clone();
    cx.update(|window, _| assert!(!focus.is_focused(window), "K622: Go took no focus"));
    key(cx, "alt-g");
    assert_eq!(open(cx), Some(0), "K622: press 2");
}

/// gpui's no-op test text system with a font id of its own for each font,
/// and a line laid in its runs' font, so that gpui tells which font a glyph
/// is drawn in (`TextSystem::get_font_for_id`), where the no-op one lays
/// every line in a font it gives no font.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
#[derive(Default)]
struct FontsTold(std::sync::Mutex<Vec<gpui::Font>>, Kern);

/// How far a line laid by [`FontsTold`] moves a `V` after an `A` to the
/// left, as a kerning pair of a face would: none by default.
#[derive(Default)]
struct Kern(f32);

#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
impl gpui::PlatformTextSystem for FontsTold {
    fn add_fonts(&self, fonts: Vec<std::borrow::Cow<'static, [u8]>>) -> gpui::Result<()> {
        gpui::NoopTextSystem.add_fonts(fonts)
    }
    fn all_font_names(&self) -> Vec<String> {
        gpui::NoopTextSystem.all_font_names()
    }
    fn font_id(&self, descriptor: &gpui::Font) -> gpui::Result<gpui::FontId> {
        let mut told = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let at = match told.iter().position(|font| font == descriptor) {
            Some(at) => at,
            None => {
                told.push(descriptor.clone());
                told.len() - 1
            }
        };
        Ok(gpui::FontId(10 + at))
    }
    fn font_metrics(&self, font_id: gpui::FontId) -> gpui::FontMetrics {
        gpui::NoopTextSystem.font_metrics(font_id)
    }
    fn typographic_bounds(
        &self,
        font_id: gpui::FontId,
        glyph_id: gpui::GlyphId,
    ) -> gpui::Result<Bounds<f32>> {
        gpui::NoopTextSystem.typographic_bounds(font_id, glyph_id)
    }
    fn advance(
        &self,
        font_id: gpui::FontId,
        glyph_id: gpui::GlyphId,
    ) -> gpui::Result<gpui::Size<f32>> {
        gpui::NoopTextSystem.advance(font_id, glyph_id)
    }
    fn glyph_for_char(&self, font_id: gpui::FontId, ch: char) -> Option<gpui::GlyphId> {
        gpui::NoopTextSystem.glyph_for_char(font_id, ch)
    }
    fn glyph_raster_bounds(
        &self,
        params: &gpui::RenderGlyphParams,
    ) -> gpui::Result<Bounds<gpui::DevicePixels>> {
        gpui::NoopTextSystem.glyph_raster_bounds(params)
    }
    fn rasterize_glyph(
        &self,
        params: &gpui::RenderGlyphParams,
        raster_bounds: Bounds<gpui::DevicePixels>,
    ) -> gpui::Result<(gpui::Size<gpui::DevicePixels>, Vec<u8>)> {
        gpui::NoopTextSystem.rasterize_glyph(params, raster_bounds)
    }
    fn layout_line(
        &self,
        text: &str,
        font_size: Pixels,
        runs: &[gpui::FontRun],
    ) -> gpui::LineLayout {
        #[allow(
            clippy::disallowed_methods,
            reason = "gpui's no-op test text system, not the Linux or macOS one the ban is for"
        )]
        let mut line = gpui::NoopTextSystem.layout_line(text, font_size, runs);
        if let Some(first) = runs.first() {
            line.runs
                .iter_mut()
                .for_each(|run| run.font_id = first.font_id);
        }
        let kerned: Vec<usize> = text.match_indices("AV").map(|(at, _)| at + 1).collect();
        let pull = |index: usize| kerned.iter().filter(|at| **at <= index).count() as f32;
        for run in &mut line.runs {
            let moved = run.glyphs.iter().map(|glyph| {
                let mut glyph = glyph.clone();
                glyph.position.x -= px(self.1.0 * pull(glyph.index));
                glyph
            });
            run.glyphs = gpui::ShapedGlyphs::from_vec(moved.collect());
        }
        line.width -= px(self.1.0 * kerned.len() as f32);
        line
    }
    fn recommended_rendering_mode(
        &self,
        font_id: gpui::FontId,
        font_size: Pixels,
    ) -> gpui::TextRenderingMode {
        gpui::NoopTextSystem.recommended_rendering_mode(font_id, font_size)
    }
}

/// A quad's left, top, right and bottom edges in device pixels, and its
/// opacity.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
type Band = ([f32; 4], f32);

/// The band of a mnemonic's line as the quads painted only while Alt is
/// held inside `label` give it, and those still painted once Alt is
/// released.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
fn line_rows(cx: &mut VisualTestContext, label: Bounds<Pixels>) -> (Vec<Band>, Vec<Band>) {
    let read = |cx: &mut VisualTestContext| -> Vec<Band> {
        cx.update(|window, _| {
            let s = window.scale_factor();
            let b = label.scale(s);
            scene_quads(window)
                .into_iter()
                // Under the metrics of gpui's test text system gpui lays
                // the baseline near the label box's foot, and the line
                // under it may lie below the box: up to a box's height. The
                // band starts at the integer part of the label's left edge
                // (K669), at a scale of 2 a device pixel left of a box on a
                // half pixel.
                .filter(|q| {
                    f32::from(label.left()).floor() * s <= q.bounds.origin.x.0
                        && q.bounds.origin.x + q.bounds.size.width <= b.origin.x + b.size.width
                        && b.origin.y <= q.bounds.origin.y
                        && q.bounds.origin.y + q.bounds.size.height
                            <= b.origin.y + b.size.height + b.size.height
                })
                .filter_map(|q| {
                    let a = q.background.as_solid()?.a;
                    let (x, y) = (q.bounds.origin.x.0, q.bounds.origin.y.0);
                    let (w, h) = (q.bounds.size.width.0, q.bounds.size.height.0);
                    Some(([x, y, x + w, y + h], a))
                })
                .collect()
        })
    };
    let before = read(cx);
    cx.simulate_modifiers_change(Modifiers {
        alt: true,
        ..Modifiers::default()
    });
    redraw(cx);
    let held = read(cx);
    cx.simulate_modifiers_change(Modifiers::default());
    redraw(cx);
    let after = read(cx);
    let new = |all: &[Band]| -> Vec<Band> {
        all.iter()
            .filter(|quad| !before.contains(quad))
            .copied()
            .collect()
    };
    (new(&held), new(&after))
}

/// The line under a mark is Qt's band, drawn where the theme places it so
/// (`typography.mnemonic_line` `QtBand`, kde-breeze's alone): with the
/// placement unstated, kde-breeze's mode left as it is, a bar title's mark
/// has no band while Alt is held but gpui's own underline
/// (`tests/mnemonic_line.rs`); skipped as the test below.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
#[gpui::test]
fn without_qts_band_no_line_is_drawn_under_a_mark(base: &mut TestAppContext) {
    use crate::widgets::bounding::tests::noto_sans;
    if let Err(reason) = noto_sans() {
        println!("Noto Sans figures skipped: {reason}");
        return;
    }
    let mut app = TestAppContext::build_with_text_system(
        base.dispatcher.clone(),
        None,
        std::sync::Arc::new(FontsTold::default()),
    );
    let mut r = kde();
    assert!(r.typography.mnemonic_line.is_some(), "precondition");
    r.typography.mnemonic_line = None;
    let held: Rc<RefCell<Option<Entity<MenuBar>>>> = Rc::default();
    let shown_bar = held.clone();
    let (cx, _) = stage(&mut app, &r, move |_, _| {
        div()
            .children(shown_bar.borrow().clone())
            .into_any_element()
    });
    let bar = cx.update(|_, cx| {
        cx.new(|cx| {
            MenuBar::of(Vec::new(), cx)
                .menu("&File", |b| b.item(MenuItem::new("&New")))
                .mnemonics()
        })
    });
    *held.borrow_mut() = Some(bar.clone());
    repaint(cx);
    let title = bounds(cx, "native-menu-title-label");
    let (rows, after) = line_rows(cx, title);
    assert!(
        rows.is_empty() && after.is_empty(),
        "a band the theme does not place: {rows:?}, {after:?}"
    );
}

/// K593, K612, K613, K671: under kde-breeze, in its 10 pt Noto Sans, the
/// line under a menu entry's mark shows only while Alt is held, solid, on
/// one device row at a scale of 1 and two at a scale of 2 (its line 1 px
/// thick, K613); the line under a bar title's mark is antialiased, its rows'
/// covers summing to the line's thickness at the scale (K612), every row on
/// the same columns. Each starts at the integer part of the marked first
/// character's pen, the label's left edge (K639). Skipped without the
/// system's static Noto Sans Regular, its reason printed after "Noto Sans
/// figures skipped:", on which `scripts/check_release.sh` fails.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
#[gpui::test]
fn the_mnemonic_line_shows_while_alt_is_held(base: &mut TestAppContext) {
    use crate::widgets::bounding::tests::noto_sans;
    if let Err(reason) = noto_sans() {
        println!("Noto Sans figures skipped: {reason}");
        return;
    }
    for scale in [1.0_f32, 2.0] {
        let mut app = TestAppContext::build_with_text_system(
            base.dispatcher.clone(),
            None,
            std::sync::Arc::new(FontsTold::default()),
        );
        let held: Rc<RefCell<Option<Entity<MenuBar>>>> = Rc::default();
        let shown_bar = held.clone();
        let (cx, _) = stage(&mut app, &kde(), move |_, _| {
            div()
                .children(shown_bar.borrow().clone())
                .into_any_element()
        });
        cx.simulate_scale_factor_change(scale);
        let bar = cx.update(|_, cx| {
            cx.new(|cx| {
                MenuBar::of(Vec::new(), cx)
                    .menu("&File", |b| b.item(MenuItem::new("&New")))
                    .mnemonics()
            })
        });
        *held.borrow_mut() = Some(bar.clone());
        repaint(cx);
        let title = bounds(cx, "native-menu-title-label");
        let (rows, after) = line_rows(cx, title);
        assert!(
            after.is_empty(),
            "{scale}: a title's line after Alt: {after:?}"
        );
        assert!(!rows.is_empty(), "{scale}: no title line while Alt is held");
        let cover: f32 = rows.iter().map(|(_, a)| a).sum();
        assert!(
            (cover - scale).abs() < 1e-3,
            "{scale}: K612: the title's rows cover {cover}: {rows:?}"
        );
        let [left, _, right, _] = rows[0].0;
        for ([l, top, r, bottom], a) in &rows {
            assert_eq!((*l, *r), (left, right), "{scale}: a row on other columns");
            assert_eq!(bottom - top, 1.0, "{scale}: a row not one device pixel");
            assert!(*a > 0.0 && *a <= 1.0, "{scale}: a cover of {a}");
        }
        let rows_top: Vec<f32> = rows.iter().map(|([_, top, _, _], _)| *top).collect();
        assert!(
            rows_top.windows(2).all(|pair| pair[1] == pair[0] + 1.0),
            "{scale}: the title's rows not adjacent: {rows_top:?}"
        );
        assert_eq!(
            left,
            f32::from(title.left()).floor() * scale,
            "{scale}: K639: the title's line from the label's left edge"
        );

        key(cx, "alt-f");
        super::menu::faded_in(cx);
        assert_eq!(
            bar.read_with(cx, |b, _| b.open_menu().map(|(ix, _)| ix)),
            Some(0),
            "{scale}: Alt+F"
        );
        let entry = bounds(cx, "native-menu-label-0-0");
        let (rows, after) = line_rows(cx, entry);
        assert!(
            after.is_empty(),
            "{scale}: an entry's line after Alt: {after:?}"
        );
        let [([l, top, r, bottom], a)] = rows[..] else {
            panic!("{scale}: K613: the entry's line is not one quad: {rows:?}");
        };
        assert_eq!(a, 1.0, "{scale}: K613: the entry's line not solid");
        assert_eq!(bottom - top, scale, "{scale}: K613: the entry's rows");
        assert_eq!(
            l,
            f32::from(entry.left()).floor() * scale,
            "{scale}: K639: the entry's line from the label's left edge"
        );
        assert!(r > l, "{scale}: the entry's line has no width");

        key(cx, "escape");
        super::menu::faded_in(cx);
        bar.update_in(cx, |bar, window, cx| bar.set_disabled(true, window, cx));
        redraw(cx);
        let title = bounds(cx, "native-menu-title-label");
        let (rows, after) = line_rows(cx, title);
        assert!(
            !rows.is_empty() && after.is_empty(),
            "{scale}: K690: a disabled bar's title line while Alt is held: {rows:?}, after: {after:?}"
        );
    }
}

/// K627, K667 to K669, K674: under kde-breeze, in its 10 pt Noto Sans, the
/// line under the mark of a push button's, a check box's, a radio button's
/// and a tab's label read with mnemonics shows only while Alt is held, one
/// solid band (a control's is not antialiased), one device row at a scale
/// of 1 and two at a scale of 2, inside the label's box; a check box's and
/// a radio button's from the label's left edge, a tab's from where Qt
/// starts the pen of the text it centres across the tab (K325), their marks
/// the first character (K639); a push button's text is centred in its even
/// box (K180), its line inside it. Skipped as
/// [`the_mnemonic_line_shows_while_alt_is_held`] is.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
#[gpui::test]
fn a_controls_mnemonic_line_shows_while_alt_is_held(base: &mut TestAppContext) {
    use crate::widgets::bounding::tests::noto_sans;
    if let Err(reason) = noto_sans() {
        println!("Noto Sans figures skipped: {reason}");
        return;
    }
    type Make = fn() -> AnyElement;
    let controls: [(&str, &'static str, bool, Make); 4] = [
        ("button", "go-label", false, || {
            Button::new("go")
                .label("&Go")
                .mnemonics()
                .into_any_element()
        }),
        ("check box", "native-checkbox-label", true, || {
            Checkbox::new("wrap")
                .label("&Wrap")
                .mnemonics()
                .into_any_element()
        }),
        ("radio button", "native-checkbox-label", true, || {
            Radio::new("red")
                .label("&Red")
                .mnemonics()
                .into_any_element()
        }),
        ("tab", "alpha-label", true, || {
            TabBar::new("tabs")
                .mnemonics()
                .child(Tab::new("&Alpha").debug_selector(|| "alpha".into()))
                .child(Tab::new("&Beta"))
                .into_any_element()
        }),
    ];
    for scale in [1.0_f32, 2.0] {
        for (name, selector, from_left, make) in controls {
            let mut app = TestAppContext::build_with_text_system(
                base.dispatcher.clone(),
                None,
                std::sync::Arc::new(FontsTold::default()),
            );
            let (cx, _) = stage(&mut app, &kde(), move |_, _| make());
            cx.simulate_scale_factor_change(scale);
            redraw(cx);
            let mut label = bounds(cx, selector);
            // Where Qt starts the pen of the text a push button or a tab
            // centres (K325): up to a pixel off the button's label's box,
            // which gpui puts on a device pixel.
            let centred = |cx: &mut VisualTestContext, within, text: &TextStyle, shown| {
                let face = (&text.family, text.weight, text.style);
                let advance = crate::widgets::bounding::advance(face, text.size_px, shown)
                    .expect("Noto Sans measures the label");
                let within = bounds(cx, within);
                native_theme::fonts::qt_centred_pen_x(
                    f32::from(within.left()),
                    f32::from(within.size.width),
                    advance,
                )
            };
            let pen = match name {
                "button" => {
                    let text = kde().button.label(native_theme::ButtonQuery::default());
                    label = label.dilate(px(1.));
                    Some(centred(cx, "go", &text, "Go"))
                }
                "tab" => {
                    let text = kde().tab.label(native_theme::WidgetState::NONE);
                    Some(centred(cx, "alpha", &text, "Alpha"))
                }
                _ => None,
            };
            let pen = pen.unwrap_or(f32::from(label.left()));
            let (rows, after) = line_rows(cx, label);
            assert!(
                after.is_empty(),
                "{scale} {name}: a line after Alt: {after:?}"
            );
            let [([l, top, r, bottom], a)] = rows[..] else {
                panic!("{scale} {name}: K674: the line is not one quad: {rows:?}");
            };
            assert_eq!(a, 1.0, "{scale} {name}: the line not solid");
            assert_eq!(bottom - top, scale, "{scale} {name}: K669: the line's rows");
            let edge = pen.floor() * scale;
            if from_left {
                assert_eq!(l, edge, "{scale} {name}: K639: from the label's left edge");
            } else {
                assert!(l >= edge, "{scale} {name}: the line left of the label");
            }
            assert!(r > l, "{scale} {name}: the line has no width");
        }
    }
}

/// Review gpui 37e S1: the rule the paint lays the line by, chosen by the
/// hinting (`mnemonic::qt_line`), in Noto Sans at 13 px and a scale of 1
/// from a line box whose top lies at 0.5: Qt's light line
/// (`fonts::qt_line_ascent`, `fonts::qt_mnemonic_line`) where no hinting is
/// read and under slight hinting, the hinted one
/// (`fonts::qt_line_ascent_hinted`, `fonts::qt_mnemonic_line_hinted`, K783)
/// under medium and full hinting, the two a row apart, so a swap of the
/// rules fails here.
///
/// By hand, from Noto Sans' ascent of 1069 and descent of 293 of its 1000
/// units (kde-more.md K175): the light ascent is 1069 × 13 / 1000 =
/// 13.897 px cut to 1/64 px, 889/64 = 13.890625; the hinted one is 13.897
/// rounded to a whole pixel, 14. The line's top lies b below the baseline,
/// the same b under both rules: `ceil(underlinePos)`, a whole pixel, which
/// the hinting leaves, as the descent bounds it for Noto Sans at no size
/// from 6 to 48 pt (`fonts::qt_mnemonic_line`), and the hinted descent,
/// 293 × 13 / 1000 = 3.809 rounded to 4, lies below the light one,
/// 3.796875 (243/64). At a scale of 1 the line is h whole pixels thick
/// under both. So the light band's top is 0.5 + 13.890625 + b =
/// 14.390625 + b and the hinted band's 0.5 + 14 + b = 14.5 + b; Qt paints
/// the rows k with top < k + 0.5 <= top + h (K668): the light band's first
/// row is 14 + b, as 14.5 + b lies below its top, and the hinted band's
/// 15 + b, as 14.5 + b does not lie below its own; each h rows deep.
/// Skipped where the system's face is not static Noto Sans Regular, as
/// [`an_unread_hinting_draws_the_light_line_and_is_reported`] is.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
#[test]
fn the_hinting_chooses_the_lines_rule() {
    use crate::widgets::bounding::tests::noto_sans;
    use crate::widgets::mnemonic::{LineFaces, qt_line};
    use native_theme::FontHinting;
    use native_theme::fonts::{
        MnemonicLineHost, qt_line_ascent, qt_line_ascent_hinted, qt_mnemonic_line,
        qt_mnemonic_line_hinted,
    };
    let family = match noto_sans() {
        Ok(family) => family,
        Err(reason) => {
            println!("Noto Sans figures skipped: {reason}");
            return;
        }
    };
    let Some((data, index)) =
        crate::widgets::bounding::face_data((&family, 400, native_theme::FontStyle::Normal))
    else {
        panic!("no face of Noto Sans Regular");
    };
    let (size, scale, top) = (13.0, 1.0, 0.5);
    let host = MnemonicLineHost::Control;
    let piece = 10.0..20.0;
    let full = Some(FontHinting::Full);
    assert_eq!(
        qt_line_ascent(&data, index, size),
        Some(889.0 / 64.0),
        "the light ascent, by hand"
    );
    assert_eq!(
        qt_line_ascent_hinted(&data, index, size, scale, full),
        Some(14.0),
        "the hinted ascent, by hand"
    );
    let light = qt_line_ascent(&data, index, size)
        .and_then(|ascent| {
            qt_mnemonic_line(&data, index, size, scale, host, top + ascent, piece.clone())
        })
        .and_then(|line| line.aliased_rows());
    let hinted = qt_line_ascent_hinted(&data, index, size, scale, full)
        .and_then(|ascent| {
            qt_mnemonic_line_hinted(
                &data,
                index,
                size,
                scale,
                full,
                host,
                top + ascent,
                piece.clone(),
            )
        })
        .and_then(|line| line.aliased_rows());
    let (Some(light), Some(hinted)) = (light.clone(), hinted.clone()) else {
        panic!("Qt's light and hinted lines in Noto Sans at 13 px: {light:?}, {hinted:?}");
    };
    assert_eq!(
        (hinted.start, hinted.end),
        (light.start + 1, light.end + 1),
        "K783: the hinted line a row below the light one, as deep"
    );
    let chosen = |hinting: Option<FontHinting>| {
        let faces = LineFaces {
            label: (data.as_ref(), index),
            mark: (data.as_ref(), index),
        };
        qt_line(faces, size, scale, hinting, host, top, piece.clone())
            .and_then(|line| line.aliased_rows())
    };
    assert_eq!(chosen(None), Some(light.clone()), "no hinting read: light");
    assert_eq!(
        chosen(Some(FontHinting::Slight)),
        Some(light),
        "slight: light"
    );
    assert_eq!(
        chosen(Some(FontHinting::Medium)),
        Some(hinted.clone()),
        "medium: hinted"
    );
    assert_eq!(chosen(full), Some(hinted), "full: hinted");
    // Review gpui 37g MINOR 3: the label's face places the baseline and the
    // marked character's the line (K640: DejaVu Sans under the mark), so
    // with two faces a swap of them is told apart. From a line box's top at
    // 0, where Noto Sans' ascent with DejaVu Sans' line offset and DejaVu
    // Sans' ascent with Noto Sans' offset fall in different rows (at 0.5
    // both in one, the assertion below says which).
    let top = 0.0;
    let dejavu: std::sync::Arc<str> = std::sync::Arc::from("DejaVu Sans");
    let Some((mark_data, mark_index)) =
        crate::widgets::bounding::face_data((&dejavu, 400, native_theme::FontStyle::Normal))
    else {
        panic!("no face of DejaVu Sans Regular");
    };
    for hinting in [
        None,
        Some(FontHinting::Slight),
        Some(FontHinting::Medium),
        full,
    ] {
        let hinted_rule = matches!(hinting, Some(FontHinting::Medium | FontHinting::Full));
        let laid = |label: (&[u8], u32), mark: (&[u8], u32)| {
            let ascent = if hinted_rule {
                qt_line_ascent_hinted(label.0, label.1, size, scale, hinting)
            } else {
                qt_line_ascent(label.0, label.1, size)
            }?;
            let line = if hinted_rule {
                qt_mnemonic_line_hinted(
                    mark.0,
                    mark.1,
                    size,
                    scale,
                    hinting,
                    host,
                    top + ascent,
                    piece.clone(),
                )
            } else {
                qt_mnemonic_line(
                    mark.0,
                    mark.1,
                    size,
                    scale,
                    host,
                    top + ascent,
                    piece.clone(),
                )
            }?;
            line.aliased_rows()
        };
        let (noto, mark) = ((data.as_ref(), index), (mark_data.as_ref(), mark_index));
        let want = laid(noto, mark);
        let swapped = laid(mark, noto);
        assert!(
            want.is_some() && want != swapped,
            "{hinting:?}: the two faces' line {want:?} is told from the swapped one {swapped:?}"
        );
        let faces = LineFaces { label: noto, mark };
        assert_eq!(
            qt_line(faces, size, scale, hinting, host, top, piece.clone())
                .and_then(|line| line.aliased_rows()),
            want,
            "{hinting:?}: the label's face for the baseline, the mark's for the line"
        );
    }
}

/// The coordinator's ruling of 07:0x (all lanes): where the theme states no
/// hinting (`typography.rendering.hinting` `None`, the bundled preset's) the
/// line under a check box's mark is still drawn, by Qt's light rules, and
/// `mnemonic_line_unmapped` reports the hinting's home; where the system's
/// hinting is read (full, at a scale of 1, which rounds the ascent and the
/// descent, kde-more.md K783) the line is drawn too and nothing is reported.
/// Review gpui 37c, minor 3: the two lines are Qt's light one
/// (`fonts::qt_line_ascent`, `fonts::qt_mnemonic_line`) and its hinted one
/// (`fonts::qt_line_ascent_hinted`, `fonts::qt_mnemonic_line_hinted`), at a
/// scale of 1, in Noto Sans at 7 to 14 pt with 0 to 150 of the face's 1000
/// units between two lines, in steps of 50: both labels of a size and gap
/// lie at one place, so some top within 1 px of the line box's top as the
/// paint computes it from the label's box, at 1/64 px steps, gives by the
/// light rule the rows drawn under no hinting and by the hinted rule those
/// drawn under full hinting (review gpui 37e S1: a line some pixels off
/// fails). Where gpui lays the label the two rules gave one line at every
/// size and gap tried (round 37e: 7 to 14 pt in steps of 1/4, gaps 0 to
/// 175 in steps of 25, the check box lowered by 1/16 px steps, which gpui
/// lays at whole pixels), so this test does not tell the two lines apart:
/// [`the_hinting_chooses_the_lines_rule`] does, at a top where they part.
/// Skipped as [`the_mnemonic_line_shows_while_alt_is_held`] is.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
#[gpui::test]
fn an_unread_hinting_draws_the_light_line_and_is_reported(base: &mut TestAppContext) {
    use super::rounding::baselines::breeze_spaced;
    use crate::widgets::bounding::tests::noto_sans;
    if let Err(reason) = noto_sans() {
        println!("Noto Sans figures skipped: {reason}");
        return;
    }
    for points in 7..=14_u8 {
        for gap in [0, 50, 100, 150] {
            let r = breeze_spaced(f32::from(points), gap);
            assert!(
                hinted_and_light_lines(base, &r) > 0,
                "{points} pt, gap {gap}: no line box's top gives both rules' rows drawn"
            );
        }
    }
}

/// [`an_unread_hinting_draws_the_light_line_and_is_reported`] under `base`,
/// kde-breeze at one size: how many line boxes' tops within 1 px of the
/// paint's give both the light line drawn under no hinting and the hinted
/// line drawn under full hinting.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
fn hinted_and_light_lines(base: &TestAppContext, sized: &native_theme::ResolvedTheme) -> usize {
    use native_theme::FontHinting;
    use native_theme::fonts::{
        MnemonicLineHost, qt_line_ascent, qt_line_ascent_hinted, qt_mnemonic_line,
        qt_mnemonic_line_hinted,
    };
    let mut drawn = Vec::new();
    for hinting in [None, Some(FontHinting::Full)] {
        let mut r = sized.clone();
        r.typography.rendering.hinting = hinting;
        assert_eq!(
            crate::widgets::mnemonic_line_unmapped(&r),
            hinting
                .is_none()
                .then_some(crate::Unmapped("typography.rendering.hinting"))
                .into_iter()
                .collect::<Vec<_>>(),
            "{hinting:?}: the report"
        );
        let mut app = TestAppContext::build_with_text_system(
            base.dispatcher.clone(),
            None,
            std::sync::Arc::new(FontsTold::default()),
        );
        let (cx, _) = stage(&mut app, &r, move |_, _| {
            Checkbox::new("wrap")
                .label("&Wrap")
                .mnemonics()
                .into_any_element()
        });
        // K783: the hinting rounds Qt's metrics at a scale of 1 alone.
        cx.simulate_scale_factor_change(1.0);
        redraw(cx);
        let label = bounds(cx, "native-checkbox-label");
        let (rows, after) = line_rows(cx, label);
        assert!(after.is_empty(), "{hinting:?}: a line after Alt: {after:?}");
        let [(edges, a)] = rows[..] else {
            panic!("{hinting:?}: the line is not one quad: {rows:?}");
        };
        assert_eq!(a, 1.0, "{hinting:?}: the line not solid");
        drawn.push((edges, [label.top(), label.size.height].map(f32::from)));
    }
    let [
        ([left, light_top, right, light_bottom], [label, high]),
        ([_, full_top, _, full_bottom], _),
    ] = drawn[..]
    else {
        panic!("not two lines: {drawn:?}");
    };
    let text = sized.checkbox.label(native_theme::WidgetState::NONE);
    let Some((data, index)) =
        crate::widgets::bounding::face_data((&text.family, text.weight, text.style))
    else {
        panic!("no face of the check box's label");
    };
    let size = text.size_px;
    let (Some(light_ascent), Some(full_ascent)) = (
        qt_line_ascent(&data, index, size),
        qt_line_ascent_hinted(&data, index, size, 1.0, Some(FontHinting::Full)),
    ) else {
        panic!("Qt's ascents of the label's face");
    };
    let rows = |line: Option<native_theme::fonts::QtMnemonicLine>| {
        let rows = line.and_then(|line| line.aliased_rows())?;
        #[allow(clippy::cast_precision_loss, reason = "a device row")]
        let edges = [rows.start as f32, rows.end as f32];
        Some(edges)
    };
    let host = MnemonicLineHost::Control;
    // The line box's top as the paint computes it (`Underlined::paint_line`):
    // the label's top, lowered by half of what the label's line leaves of
    // the laid line's ascent and descent, which `FontsTold` takes from
    // gpui's no-op text system at every text.
    #[allow(
        clippy::disallowed_methods,
        reason = "gpui's no-op test text system, which FontsTold lays every line in"
    )]
    let laid = gpui::PlatformTextSystem::layout_line(&gpui::NoopTextSystem, "Wrap", px(size), &[]);
    let line_box = label + (high - f32::from(laid.ascent) - f32::from(laid.descent)) / 2.0;
    (-64..=64)
        .filter(|step: &i32| {
            #[allow(clippy::cast_precision_loss, reason = "within 64")]
            let top = line_box + *step as f32 / 64.0;
            let light = rows(qt_mnemonic_line(
                &data,
                index,
                size,
                1.0,
                host,
                top + light_ascent,
                left..right,
            ));
            let full = rows(qt_mnemonic_line_hinted(
                &data,
                index,
                size,
                1.0,
                Some(FontHinting::Full),
                host,
                top + full_ascent,
                left..right,
            ));
            light == Some([light_top, light_bottom]) && full == Some([full_top, full_bottom])
        })
        .count()
}

/// The line under `A&V`'s mark, Alt held, as a bar title and as its menu's
/// entry, at `scale`, under a text system that kerns `AV` by `kern`; and
/// the title's and the entry's label boxes.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
fn kerned_lines(
    base: &TestAppContext,
    scale: f32,
    kern: f32,
) -> ([Vec<Band>; 2], [Bounds<Pixels>; 2]) {
    let mut app = TestAppContext::build_with_text_system(
        base.dispatcher.clone(),
        None,
        std::sync::Arc::new(FontsTold(std::sync::Mutex::default(), Kern(kern))),
    );
    let held: Rc<RefCell<Option<Entity<MenuBar>>>> = Rc::default();
    let shown_bar = held.clone();
    let (cx, _) = stage(&mut app, &kde(), move |_, _| {
        div()
            .children(shown_bar.borrow().clone())
            .into_any_element()
    });
    cx.simulate_scale_factor_change(scale);
    let bar = cx.update(|_, cx| {
        cx.new(|cx| {
            MenuBar::of(Vec::new(), cx)
                .menu("A&V", |b| b.item(MenuItem::new("A&V")))
                .mnemonics()
        })
    });
    *held.borrow_mut() = Some(bar);
    repaint(cx);
    // The split label is drawn wider than its laid-out box (K638).
    let wider = |label: Bounds<Pixels>| Bounds {
        origin: point(label.origin.x - px(kern), label.origin.y),
        size: gpui::size(label.size.width + px(kern + kern), label.size.height),
    };
    let title = bounds(cx, "native-menu-title-label");
    let (title_rows, _) = line_rows(cx, wider(title));
    key(cx, "alt-v");
    super::menu::faded_in(cx);
    let entry = bounds(cx, "native-menu-label-0-0");
    let (entry_rows, _) = line_rows(cx, wider(entry));
    ([title_rows, entry_rows], [title, entry])
}

/// K637, K638, K669, K670: while the line shows a label is drawn in the
/// pieces KDE's Qt shapes apart, so a kerning pair across the mark is
/// lost: under a text system that kerns `AV` by 3 px, `A&V`'s laid-out
/// width stays the kerned one, the entry's `V` stands where it does
/// without the kern, its line from there (and cut at the label's start
/// plus its width rounded up, the mark kerning in Noto Sans, K637), and
/// the title, centred on the width drawn, moves left by half the 3 px, its
/// line from the whole part of its pen. Skipped as [`the_mnemonic_line_shows_while_alt_is_held`]
/// is.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
#[gpui::test]
fn a_kerned_mark_is_drawn_in_pieces(base: &mut TestAppContext) {
    use crate::widgets::bounding::tests::noto_sans;
    if let Err(reason) = noto_sans() {
        println!("Noto Sans figures skipped: {reason}");
        return;
    }
    const KERN: f32 = 3.0;
    for scale in [1.0_f32, 2.0] {
        let ([plain_title, plain_entry], [title0, entry0]) = kerned_lines(base, scale, 0.0);
        let ([title_rows, entry_rows], [title, entry]) = kerned_lines(base, scale, KERN);
        assert_eq!(
            f32::from(title0.size.width) - f32::from(title.size.width),
            KERN,
            "{scale}: K638: the title's laid-out width is not the kerned text's"
        );
        assert_eq!(entry.origin.x, entry0.origin.x, "{scale}: the entry moved");
        let column = |rows: &[Band], what: &str| -> [f32; 2] {
            match rows.first() {
                Some(([l, _, r, _], _)) => [*l, *r],
                None => panic!("{scale}: no line under {what}"),
            }
        };
        let [entry_l, entry_r] = column(&entry_rows, "the kerned entry");
        let [plain_l, plain_r] = column(&plain_entry, "the plain entry");
        assert_eq!(
            entry_l, plain_l,
            "{scale}: K637: the entry's V moved with the kern: drawn whole"
        );
        assert!(
            entry_l < entry_r && entry_r < plain_r,
            "{scale}: K670: the kerned entry's line not cut at its rect: {entry_rows:?}"
        );
        let [title_l, _] = column(&title_rows, "the kerned title");
        let [plain_title_l, _] = column(&plain_title, "the plain title");
        // The pen 1.5 px left, the line from its whole part (core
        // `qt_mnemonic_line`): 1 or 2 logical pixels at either scale.
        let moved = (plain_title_l - title_l) / scale;
        assert!(
            moved.fract() == 0.0 && (moved - KERN / 2.0).abs() <= 0.5,
            "{scale}: K638: the title not centred on the width drawn: moved {moved}"
        );
    }
}

/// A control `make` makes, at `scale`, under a text system that kerns `AV`
/// by `kern`, with Alt held: the line quads painted only then under the
/// label `label` (as wide again on each side as the kern), their content
/// masks' right edges, the label's box and the box of `rect`. For the
/// push button `go` the theme states no `typography.text_metrics`: its label
/// would start where the system's own face, which the kern is not in, puts
/// it.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
fn control_line(
    base: &TestAppContext,
    scale: f32,
    kern: f32,
    (label, rect): (&'static str, &'static str),
    make: fn() -> AnyElement,
) -> (Vec<Band>, Vec<f32>, [Bounds<Pixels>; 2]) {
    let mut app = TestAppContext::build_with_text_system(
        base.dispatcher.clone(),
        None,
        std::sync::Arc::new(FontsTold(std::sync::Mutex::default(), Kern(kern))),
    );
    let mut r = kde();
    if rect == "go" {
        r.typography.text_metrics = None;
    }
    let (cx, _) = stage(&mut app, &r, move |_, _| make());
    cx.simulate_scale_factor_change(scale);
    redraw(cx);
    let text = bounds(cx, label);
    let wider = Bounds {
        origin: point(text.origin.x - px(kern), text.origin.y),
        size: gpui::size(text.size.width + px(kern + kern), text.size.height),
    };
    let (rows, _) = line_rows(cx, wider);
    cx.simulate_modifiers_change(Modifiers {
        alt: true,
        ..Modifiers::default()
    });
    redraw(cx);
    let masks = cx.update(|window, _| {
        scene_quads(window)
            .into_iter()
            .filter(|q| {
                rows.iter().any(|([l, t, r, b], _)| {
                    let at = q.bounds;
                    [at.left().0, at.top().0, at.right().0, at.bottom().0] == [*l, *t, *r, *b]
                })
            })
            .map(|q| q.content_mask.bounds.right().0)
            .collect()
    });
    let rect = bounds(cx, rect);
    (rows, masks, [text, rect])
}

/// K707, K708 (probe Q26): a push button's label, drawn in pieces while the
/// line shows, is centred on the width drawn: under a text system that
/// kerns `AV` by 3 px, `A&V`'s line under the `V` lies where it does without
/// the kern (the box 3 px narrower, centred, the pieces 3 px wider than
/// it, centred again), not cut at the label's rect where the mark kerns; in
/// a button too narrow for it the line is cut 2 logical pixels inside the
/// button's edge. Skipped as [`the_mnemonic_line_shows_while_alt_is_held`]
/// is.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
#[gpui::test]
fn a_push_button_centres_its_split_label_and_cuts_its_line_inside_its_edge(
    base: &mut TestAppContext,
) {
    use crate::widgets::bounding::tests::noto_sans;
    if let Err(reason) = noto_sans() {
        println!("Noto Sans figures skipped: {reason}");
        return;
    }
    const KERN: f32 = 3.0;
    let natural: fn() -> AnyElement = || {
        Button::new("go")
            .label("A&V")
            .mnemonics()
            .into_any_element()
    };
    let column = |rows: &[Band], what: &str| -> [f32; 2] {
        match rows {
            [([l, _, r, _], _)] => [*l, *r],
            _ => panic!("{what}: the line is not one quad: {rows:?}"),
        }
    };
    for scale in [1.0_f32, 2.0] {
        let names = ("go-label", "go");
        let (plain, _, [plain_text, _]) = control_line(base, scale, 0.0, names, natural);
        let (kerned, _, [text, _]) = control_line(base, scale, KERN, names, natural);
        // The box's edges on device pixels: the kern give or take one.
        let narrower = f32::from(plain_text.size.width) - f32::from(text.size.width);
        assert!(
            (narrower - KERN).abs() <= 1.0,
            "{scale}: the kerned label's box {narrower} narrower"
        );
        let [plain_l, plain_r] = column(&plain, &format!("{scale}: plain"));
        let [l, r] = column(&kerned, &format!("{scale}: kerned"));
        assert!(
            (l - plain_l).abs() <= 1.0 && (r - plain_r).abs() <= 1.0,
            "{scale}: K707: the V's line moved with the kern: {l}..{r} against {plain_l}..{plain_r}"
        );
        // Two logical pixels wider than its label, the button's rect ends
        // 1 px past the V, its line 1 px short of it.
        let width = f32::from(plain_text.size.width);
        let tight: fn() -> AnyElement = || {
            TIGHT.with(|w| {
                Button::new("go")
                    .label("A&V")
                    .mnemonics()
                    .w(px(w.get()))
                    .min_w(px(0.))
                    .into_any_element()
            })
        };
        TIGHT.with(|w| w.set(width + 2.0));
        let (cut, _, [_, rect]) = control_line(base, scale, 0.0, names, tight);
        let [l, r] = column(&cut, &format!("{scale}: tight"));
        let edge = (f32::from(rect.right()) - 2.0) * scale;
        assert!(l < r, "{scale}: K708: nothing of the line is left");
        assert_eq!(r, edge, "{scale}: K708: not cut 2 inside the button's edge");
    }
}

#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
thread_local! {
    /// The width of the tight button of
    /// [`a_push_button_centres_its_split_label_and_cuts_its_line_inside_its_edge`].
    static TIGHT: Cell<f32> = const { Cell::new(0.0) };
}

/// K709 (probe Q26), K670: a check box's or a radio button's label drawn in
/// pieces wider than it is laid out keeps its start, and its glyphs and
/// line are clipped to its start plus its laid-out width rounded up: under
/// a text system that kerns `AV` by 3 px, `A&V`'s line is painted under a
/// content mask ending there. Skipped as
/// [`the_mnemonic_line_shows_while_alt_is_held`] is.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
#[gpui::test]
fn a_check_boxs_split_label_is_clipped_to_its_rect(base: &mut TestAppContext) {
    use crate::widgets::bounding::tests::noto_sans;
    if let Err(reason) = noto_sans() {
        println!("Noto Sans figures skipped: {reason}");
        return;
    }
    type Make = fn() -> AnyElement;
    let controls: [(&str, Make); 2] = [
        ("check box", || {
            Checkbox::new("wrap")
                .label("A&V")
                .mnemonics()
                .into_any_element()
        }),
        ("radio button", || {
            Radio::new("red")
                .label("A&V")
                .mnemonics()
                .into_any_element()
        }),
    ];
    for scale in [1.0_f32, 2.0] {
        for (name, make) in controls {
            let names = ("native-checkbox-label", "native-checkbox-label");
            let (_, plain_masks, [plain, _]) = control_line(base, scale, 0.0, names, make);
            let (rows, masks, [text, _]) = control_line(base, scale, 3.0, names, make);
            assert_eq!(plain.left(), text.left(), "{scale} {name}: the start moved");
            let end = (f32::from(text.left()) + f32::from(text.size.width).ceil()) * scale;
            assert!(!rows.is_empty(), "{scale} {name}: no line");
            assert!(
                masks.iter().all(|right| (right - end).abs() < 1e-3),
                "{scale} {name}: K709: not clipped at {end}: {masks:?}"
            );
            assert!(
                plain_masks.iter().all(|right| *right > end + 1.0),
                "{scale} {name}: clipped though not drawn wider: {plain_masks:?}"
            );
        }
    }
}

/// K615, K628, K638: a tab's label drawn in pieces is centred on the width
/// drawn: under a text system that kerns `AV` by 3 px, which widens `A&V`
/// by as much while its line shows, the line under the `V` lies half of it
/// left of where it lies without the kern, and ends where the `V` does.
/// Kept at its start, as a check box's, it would not move, and would be cut
/// 3 px short. Skipped as [`the_mnemonic_line_shows_while_alt_is_held`] is.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
#[gpui::test]
fn a_tabs_split_label_is_centred_on_the_width_drawn(base: &mut TestAppContext) {
    use crate::widgets::bounding::tests::noto_sans;
    if let Err(reason) = noto_sans() {
        println!("Noto Sans figures skipped: {reason}");
        return;
    }
    const KERN: f32 = 3.0;
    let tab: fn() -> AnyElement = || {
        TabBar::new("tabs")
            .mnemonics()
            .child(Tab::new("A&V").debug_selector(|| "av".into()))
            .child(Tab::new("&Beta"))
            .selected_index(1)
            .into_any_element()
    };
    let column = |rows: &[Band], what: &str| -> [f32; 2] {
        match rows {
            [([l, _, r, _], _)] => [*l, *r],
            _ => panic!("{what}: the line is not one quad: {rows:?}"),
        }
    };
    for scale in [1.0_f32, 2.0] {
        let names = ("av-label", "av");
        let (plain, _, [_, tab0]) = control_line(base, scale, 0.0, names, tab);
        let (kerned, _, [_, tab1]) = control_line(base, scale, KERN, names, tab);
        assert_eq!(tab0, tab1, "{scale}: the tab is as wide, at its least");
        let [plain_l, plain_r] = column(&plain, &format!("{scale}: plain"));
        let [l, r] = column(&kerned, &format!("{scale}: kerned"));
        for (edge, moved) in [("left", plain_l - l), ("right", plain_r - r)] {
            // From the whole part of the pen: 1 or 2 logical pixels.
            let moved = moved / scale;
            assert!(
                (moved - KERN / 2.0).abs() <= 0.5,
                "{scale}: the line's {edge} moved {moved} left"
            );
        }
    }
}

gpui::actions!(native_mnemonic_test, [Shortcut]);

/// K696 (probe Q28, core's ed7e26705; the review of gpui round 24, S3): a
/// push button and the window's own binding on its Alt+letter take turns,
/// the button first: press 1 gives Go the focus and clicks nothing; the
/// focus put back, press 2 is the shortcut's, told the key is ambiguous, so
/// the binding does not run and the focus stays where it was; press 3 is
/// Go's again, press 4 the shortcut's.
#[gpui::test]
fn a_button_and_a_window_shortcut_on_its_letter_take_turns(cx: &mut TestAppContext) {
    cx.update(|cx| {
        let Ok(binding) =
            gpui::KeyBinding::load("alt-g", Box::new(Shortcut), None, false, None, cx)
        else {
            panic!("the key does not parse");
        };
        cx.bind_keys([binding]);
    });
    let log = Log::default();
    let fired = Rc::new(Cell::new(0_usize));
    let (shared, heard) = (log.clone(), fired.clone());
    let anchor = cx.update(|cx| cx.focus_handle());
    let focus = anchor.clone();
    let build: Build = Box::new(move |_, _| {
        let (go, heard) = (shared.clone(), heard.clone());
        div()
            .size_full()
            .on_action(move |_: &Shortcut, _, _| heard.set(heard.get() + 1))
            .child(
                Button::new("go")
                    .label("&Go")
                    .mnemonics()
                    .on_click(move |_, _, _| go.borrow_mut().push("Go")),
            )
            .child(div().id("anchor").track_focus(&focus).size(px(10.)))
            .into_any_element()
    });
    let cx = window_with_preset_resolved(cx, &kde(), build);
    cx.update(|window, cx| anchor.focus(window, cx));
    redraw(cx);
    for press in 1..=4 {
        key(cx, "alt-g");
        let on_anchor = cx.update(|window, _| anchor.is_focused(window));
        let gos = press % 2 == 1;
        assert_eq!(
            on_anchor,
            !gos,
            "press {press}: {}",
            if gos {
                "Go's turn took no focus"
            } else {
                "the shortcut's turn moved the focus"
            }
        );
        assert!(log.borrow().is_empty(), "press {press} clicked Go in a tie");
        assert_eq!(
            fired.get(),
            0,
            "press {press}: the shortcut ran, told the key is ambiguous"
        );
        cx.update(|window, cx| anchor.focus(window, cx));
        redraw(cx);
    }
}

/// A letter's turn kept from sharers no longer in the window (another bar's
/// title) is no turn among those there now, a tie core leaves unmeasured:
/// the letter starts its turns again as at its first press, Go first (the
/// focus, as a push button in a tie, K660), then the title, and is not
/// dead.
#[gpui::test]
fn a_turn_kept_from_sharers_gone_starts_the_turns_again(cx: &mut TestAppContext) {
    let log = Log::default();
    let shared = log.clone();
    let held: Rc<RefCell<Option<Entity<MenuBar>>>> = Rc::default();
    let with_go = Rc::new(Cell::new(false));
    let (shown_bar, shown_go) = (held.clone(), with_go.clone());
    let (cx, anchor) = stage(cx, &kde(), move |_, _| {
        let go = shared.clone();
        div()
            .children(shown_bar.borrow().clone())
            .when(shown_go.get(), |page| {
                page.child(
                    Button::new("go")
                        .label("&Go")
                        .mnemonics()
                        .on_click(move |_, _, _| go.borrow_mut().push("Go")),
                )
            })
            .into_any_element()
    });
    let open = |cx: &mut VisualTestContext, bar: &Entity<MenuBar>| {
        bar.read_with(cx, |b, _| b.open_menu().map(|(ix, _)| ix))
    };
    let first = cx.update(|_, cx| {
        cx.new(|cx| {
            MenuBar::of(Vec::new(), cx)
                .menu("&File", |b| b.item(MenuItem::new("&New")))
                .menu("&Go", |b| b.item(MenuItem::new("&Back")))
                .mnemonics()
        })
    });
    *held.borrow_mut() = Some(first.clone());
    repaint(cx);
    key(cx, "alt-g");
    assert_eq!(open(cx, &first), Some(1), "Alt+G under the first bar");
    key(cx, "escape");
    assert_eq!(open(cx, &first), None, "Escape");
    let second = cx.update(|_, cx| {
        cx.new(|cx| {
            MenuBar::of(Vec::new(), cx)
                .menu("&Go", |b| b.item(MenuItem::new("&Back")))
                .menu("&Help", |b| b.item(MenuItem::new("&About")))
                .mnemonics()
        })
    });
    *held.borrow_mut() = Some(second.clone());
    with_go.set(true);
    drop(first);
    repaint(cx);
    let focus = anchor.clone();
    cx.update(|window, _| assert!(focus.is_focused(window), "the anchor lost the focus"));
    key(cx, "alt-g");
    assert_eq!(open(cx, &second), None, "press 1 opened Go's menu");
    let focus = anchor.clone();
    cx.update(|window, _| assert!(!focus.is_focused(window), "press 1: Go took no focus"));
    assert!(log.borrow().is_empty(), "press 1 clicked Go in a tie");
    key(cx, "alt-g");
    assert_eq!(open(cx, &second), Some(0), "press 2");
}
