//! E22: the side bar's rows (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K167).

use super::*;

use native_theme_egui::native_theme::{Direction, WidgetState};
use native_theme_egui::{PanelSide, Surface};

use crate::sidebar::{Sidebar, SidebarItem, SidebarResponse};

/// The texture the rows' icons are drawn from.
const ICON: egui::TextureId = egui::TextureId::User(7);

/// The four pages the side bars here hold.
const PAGES: [&str; 4] = ["General", "Network", "Display", "Sound"];

/// One pass of a side bar of [`PAGES`] in a `Ui` 200 wide, `selected` the selected page, each
/// with an icon where `icons`, and a button after it: the pass, the side bar's answer, the rows'
/// rectangles as this pass laid them and the button's response.
fn bar(
    ctx: &egui::Context,
    input: egui::RawInput,
    selected: Option<usize>,
    icons: bool,
) -> (
    egui::FullOutput,
    SidebarResponse,
    Vec<egui::Rect>,
    egui::Response,
) {
    bar_in(ctx, input, selected, icons, true)
}

/// [`bar`], the side bar in a `Ui` that is `enabled` or, where not, in `add_enabled_ui(false, ..)`.
fn bar_in(
    ctx: &egui::Context,
    input: egui::RawInput,
    selected: Option<usize>,
    icons: bool,
    enabled: bool,
) -> (
    egui::FullOutput,
    SidebarResponse,
    Vec<egui::Rect>,
    egui::Response,
) {
    let mut got = None;
    let out = pass(ctx, input, |ui| {
        ui.set_max_width(200.0);
        let show = |ui: &mut egui::Ui| {
            let mut side = Sidebar::new("pages");
            for (i, page) in PAGES.into_iter().enumerate() {
                let mut item = SidebarItem::new(page).selected(selected == Some(i));
                if icons {
                    let sized = egui::load::SizedTexture::new(ICON, [16.0, 16.0]);
                    item = item.icon(egui::Image::from_texture(sized));
                }
                side = side.item(item);
            }
            let shown = side.show(ui);
            let id = ui.make_persistent_id(egui::IdSalt::new("pages"));
            let rows: Vec<egui::Rect> = (0..PAGES.len())
                .filter_map(|i| ui.ctx().read_response(id.with(i)).map(|r| r.rect))
                .collect();
            (shown, rows)
        };
        let (shown, rows) = if enabled {
            show(ui)
        } else {
            ui.add_enabled_ui(false, show).inner
        };
        let button = ui.button("After");
        got = Some((shown, rows, button));
    });
    let (shown, rows, button) = got.unwrap();
    (out, shown, rows, button)
}

/// kde-breeze's atlas, each of its four resolved themes passed through `adjust`, installed.
fn adjusted(adjust: impl Fn(&mut Resolved)) -> Result<egui::Context, native_theme_egui::Unmapped> {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let [light, light_inactive, dark, dark_inactive] = [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|c| {
        let mut r = theme.resolve(&c);
        adjust(&mut r);
        r
    });
    let atlas = ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive).build()?;
    Ok(installed_atlas(&atlas))
}

/// `preset` with KDE's page list's model stated by a patch (`sidebar.interaction` `KPageView`).
fn page_view(preset: Preset) -> NtTheme {
    patched_theme(preset, "[widgets.sidebar]\ninteraction = \"k_page_view\"\n")
}

/// A side bar whose items go on below its view fades them there only where the theme states
/// `layout.scroll_edge_fade`; what the application lays after it, in the same `Ui`, keeps egui's
/// fade, which a fade turned off for good would take from it.
#[test]
fn a_side_bars_rows_fade_only_where_the_theme_states_it() {
    for (name, theme, fades) in edge_fades("") {
        let ctx = installed_still(&theme);
        let (mut out, mut kept) = (egui::FullOutput::default(), false);
        for _ in 0..3 {
            out = pass(&ctx, idle(), |ui| {
                let ground = egui::Frame::NONE.fill(egui::Color32::WHITE);
                ground.show(ui, |ui| {
                    ui.set_max_width(200.0);
                    let before = ui.spacing().scroll.fade;
                    let view = egui::ScrollArea::vertical()
                        .max_height(60.0)
                        .min_scrolled_height(60.0);
                    let mut side = Sidebar::new("pages").view(view);
                    for i in 0..12 {
                        side = side.item(SidebarItem::new(format!("{i}")));
                    }
                    side.show(ui);
                    kept = ui.spacing().scroll.fade == before;
                });
            });
        }
        let edges = faded_edges(&out);
        assert_eq!(edges.len(), usize::from(fades), "{name}: {edges:?}");
        assert!(kept, "{name}: the fade of what comes after");
    }
}

/// The icons' rectangles a pass painted, in order.
fn icons(out: &egui::FullOutput) -> Vec<egui::Rect> {
    rects(out)
        .into_iter()
        .filter(|r| r.brush.as_ref().is_some_and(|b| b.fill_texture_id == ICON))
        .map(|r| r.rect)
        .collect()
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.05
}

/// kde-breeze resolved for `scheme`, an active window.
fn resolved(scheme: egui::Theme) -> Resolved {
    let context = match scheme {
        egui::Theme::Light => ThemeContext::light(),
        egui::Theme::Dark => ThemeContext::dark(),
    };
    NtTheme::preset(Preset::KdeBreeze).resolve(&context)
}

/// K167: rows 26 high one under the other, the fill 1 inside the row with corners of 5, the icon
/// 16 at 5 from the row's leading edge and 5 from its top, the text from 28; without an icon
/// from 6; from right to left mirrored.
#[test]
fn a_sidebar_row_has_k167s_geometry() -> TestResult {
    for scheme in [egui::Theme::Light, egui::Theme::Dark] {
        for rtl in [false, true] {
            let direction = if rtl { Direction::Rtl } else { Direction::Ltr };
            let theme = NtTheme::preset(Preset::KdeBreeze);
            let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
            ctx.set_theme(scheme);
            let name = format!("{scheme:?} rtl={rtl}");
            let _ = bar(&ctx, idle(), Some(0), true);
            let (out, shown, rows, _) = bar(&ctx, idle(), Some(0), true);
            assert_eq!(rows.len(), 4, "{name}");
            let top = shown.response.rect.top();
            for (i, row) in rows.iter().enumerate() {
                assert!(close(row.top() - top, 26.0 * i as f32), "{name}: {rows:?}");
                assert!(close(row.height(), 26.0), "{name}: {row:?}");
                assert!(close(row.width(), 200.0), "{name}: {row:?}");
            }
            let first = rows[0];
            let fill = boxes(&out)
                .into_iter()
                .find(|b| first.contains_rect(b.rect) && b.fill != egui::Color32::TRANSPARENT)
                .ok_or(format!("{name}: no fill under the selected row"))?;
            assert_eq!(fill.rect, first.shrink(1.0), "{name}");
            assert_eq!(fill.corner_radius, egui::CornerRadius::same(5), "{name}");
            let drawn = icons(&out);
            assert_eq!(drawn.len(), 4, "{name}");
            let icon = drawn[0];
            assert!(close(icon.width(), 16.0), "{name}: {icon:?}");
            assert!(close(icon.top() - first.top(), 5.0), "{name}: {icon:?}");
            let text = painted_text(&out, "General")?;
            let text = egui::Rect::from_min_size(text.pos, text.galley.size());
            if rtl {
                assert!(close(first.right() - icon.right(), 5.0), "{name}: {icon:?}");
                assert!(
                    close(first.right() - text.right(), 28.0),
                    "{name}: {text:?}"
                );
            } else {
                assert!(close(icon.left() - first.left(), 5.0), "{name}: {icon:?}");
                assert!(close(text.left() - first.left(), 28.0), "{name}: {text:?}");
            }
            let _ = bar(&ctx, idle(), Some(0), false);
            let (out, _, rows, _) = bar(&ctx, idle(), Some(0), false);
            let text = painted_text(&out, "General")?;
            let text = egui::Rect::from_min_size(text.pos, text.galley.size());
            if rtl {
                assert!(
                    close(rows[0].right() - text.right(), 6.0),
                    "{name}: {text:?}"
                );
            } else {
                assert!(close(text.left() - rows[0].left(), 6.0), "{name}: {text:?}");
            }
        }
    }
    Ok(())
}

/// The fill and line of the row drawn under `row`, as one box.
fn row_box(out: &egui::FullOutput, row: egui::Rect) -> Option<egui::epaint::RectShape> {
    boxes(out)
        .into_iter()
        .find(|b| row.contains_rect(b.rect) && b.rect.area() > 0.5 * row.area())
}

/// The colour `words` were painted in.
fn text_colour(out: &egui::FullOutput, words: &str) -> Result<egui::Color32, String> {
    let shape = painted_text(out, words)?;
    Ok(shape
        .galley
        .job
        .sections
        .first()
        .map_or(shape.fallback_color, |s| s.format.color))
}

/// That the row `words` stands in, at `row`, was drawn in `r`'s `sidebar.item(q)` fill and line
/// (none where it states no fill) and lettered in `sidebar.item_label(q)`'s colour.
fn row_look(
    out: &egui::FullOutput,
    r: &Resolved,
    (row, words): (egui::Rect, &str),
    q: WidgetState,
) -> TestResult {
    let s = &r.sidebar;
    let part = s.item(q);
    let fill = native_theme_egui::fill_of(&part, "sidebar.item.fill")?;
    let name = format!("{:?} {q:?}", r.context.scheme);
    match row_box(out, row) {
        Some(drawn) => {
            assert_eq!(Some(drawn.fill), fill, "{name}");
            let width = native_theme_egui::stroke_width_of(&part);
            // a line in the fill's own colour is drawn as one shape with it (`Outline::shapes`)
            match width.zip(native_theme_egui::stroke_color_of(&part)) {
                Some((width, color)) if width > 0.0 && fill != Some(color) => {
                    assert_eq!(drawn.stroke.width, width, "{name}");
                    let over = native_theme_egui::stroke_color_over(&part, color, fill);
                    assert_eq!(drawn.stroke.color, over, "{name}");
                }
                _ => assert_eq!(drawn.stroke.width, 0.0, "{name}"),
            }
        }
        None => assert_eq!(fill, None, "{name}: no box under {words}"),
    }
    assert_eq!(
        Some(text_colour(out, words)?),
        native_theme_egui::text_color_of(&s.item_label(q)),
        "{name}"
    );
    Ok(())
}

/// A row's looks: hovered (its fill and outline), selected in a focused side bar, selected in one
/// without the focus, each `sidebar.item(q)`'s fill and line and `sidebar.item_label(q)`'s colour;
/// K167 measured the selected row without the focus #c2e0f5 / #1b4155.
#[test]
fn a_sidebar_row_takes_its_state_looks() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    for scheme in [egui::Theme::Light, egui::Theme::Dark] {
        let r = resolved(scheme);
        let ctx = installed(&theme);
        ctx.set_theme(scheme);
        let check = |out: &egui::FullOutput, row: egui::Rect, words: &str, q: WidgetState| {
            row_look(out, &r, (row, words), q)
        };
        // without the focus
        let _ = bar(&ctx, idle(), Some(0), true);
        let (out, _, rows, _) = bar(&ctx, idle(), Some(0), true);
        let unfocused = WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW;
        check(&out, rows[0], "General", unfocused)?;
        let measured = match scheme {
            egui::Theme::Light => egui::Color32::from_rgb(0xc2, 0xe0, 0xf5),
            egui::Theme::Dark => egui::Color32::from_rgb(0x1b, 0x41, 0x55),
        };
        assert_eq!(row_box(&out, rows[0]).map(|b| b.fill), Some(measured));
        // hovered, the side bar without the focus
        let over = egui::RawInput {
            events: vec![egui::Event::PointerMoved(rows[2].center())],
            focused: true,
            ..Default::default()
        };
        let _ = bar(&ctx, over, Some(0), true);
        let (out, _, _, _) = bar(&ctx, idle(), Some(0), true);
        check(
            &out,
            rows[2],
            "Display",
            WidgetState::HOVER | WidgetState::UNFOCUSED_VIEW,
        )?;
        // selected in a focused side bar
        let _ = bar(&ctx, tab(), Some(0), true);
        let (out, shown, _, _) = bar(&ctx, idle(), Some(0), true);
        assert!(
            shown.response.has_focus(),
            "{scheme:?}: Tab focuses the side bar"
        );
        let q = WidgetState::SELECTED | WidgetState::FOCUS_VISIBLE;
        check(&out, rows[0], "General", q)?;
        check(&out, rows[2], "Display", WidgetState::HOVER)?;
    }
    Ok(())
}

/// An icon loaded white for its tint takes, where the theme states no colour for it
/// (`sidebar.item_icon`; ios-13), the colour its row's text is painted in, selected and
/// disabled too, and egui's selectable button's with no atlas; one stated is kept; an icon not
/// asked to is drawn in its own colours.
#[test]
fn a_one_colour_icon_takes_the_rows_text_colour() -> TestResult {
    let blue = egui::Color32::from_rgb(0, 0, 255);
    let stated = patched_theme(
        Preset::Ios13,
        "[[widgets.sidebar.rules]]\nstates = []\nitem_icon.color = \"#0000ff\"\n",
    );
    let ios = NtTheme::preset(Preset::Ios13);
    assert_eq!(
        crate::reads::icon(&light(&ios).sidebar.item_icon(WidgetState::NONE)),
        None,
        "the case"
    );
    for (ctx, follows, enabled, of) in [
        (installed(&ios), true, true, None),
        (installed(&ios), true, false, None),
        (bare(), true, true, None),
        (installed(&stated), true, true, Some(blue)),
        (installed(&ios), false, true, Some(egui::Color32::WHITE)),
    ] {
        let case = format!("follows {follows}, enabled {enabled}, {of:?}");
        let draw = || {
            pass(&ctx, idle(), |ui| {
                ui.set_max_width(200.0);
                ui.add_enabled_ui(enabled, |ui| {
                    let mut side = Sidebar::new("tinted");
                    for (i, page) in PAGES.into_iter().take(2).enumerate() {
                        let sized = egui::load::SizedTexture::new(ICON, [16.0, 16.0]);
                        side = side.item(
                            SidebarItem::new(page)
                                .selected(i == 0)
                                .icon(egui::Image::from_texture(sized))
                                .image_tint_follows_icon_color(follows),
                        );
                    }
                    side.show(ui)
                });
            })
        };
        let _ = draw();
        let out = draw();
        let tints: Vec<egui::Color32> = rects(&out)
            .into_iter()
            .filter(|r| r.brush.as_ref().is_some_and(|b| b.fill_texture_id == ICON))
            .map(|r| r.fill)
            .collect();
        let mut words = Vec::new();
        for page in PAGES.into_iter().take(2) {
            // the glyphs' own colour, which a disabled `Ui`'s fade reaches, as a picture's tint
            let shape = painted_text(&out, page)?;
            let glyphs = shape
                .galley
                .rows
                .iter()
                .flat_map(|row| &row.visuals.mesh.vertices);
            let ink = glyphs.map(|v| v.color).next().ok_or("no glyph")?;
            let laid = ink == egui::Color32::PLACEHOLDER;
            words.push(if laid { shape.fallback_color } else { ink });
        }
        assert_ne!(words[0], words[1], "{case}: the selected row's text");
        let want = of.map_or(words, |color| vec![color; 2]);
        assert_eq!(tints, want, "{case}");
    }
    Ok(())
}

/// The side bar is one Tab stop: a second Tab leaves it for the button after it. Up, Down, Home
/// and End move from the selected item and answer the one they reach; Enter and Space on the
/// selected one answer none (kde-more.md K360); with none selected, Down reaches the first;
/// Down on the last item and Up on the first cannot move and answer none (kde-more.md K301).
/// kde-breeze's page list (`sidebar.interaction` `KPageView`), and adwaita's side bar with it
/// stated by a patch.
#[test]
fn the_sidebar_is_walked_by_arrows_and_is_one_tab_stop() -> TestResult {
    for (name, theme) in [
        ("kde-breeze", NtTheme::preset(Preset::KdeBreeze)),
        ("adwaita, stated", page_view(Preset::Adwaita)),
    ] {
        let ctx = installed(&theme);
        let _ = bar(&ctx, idle(), None, false);
        let _ = bar(&ctx, tab(), None, false);
        // the pass after the focus moved, in which the side bar keeps the arrows from egui's
        // focus walk (`Memory::set_focus_lock_filter` needs the focus of the pass before)
        let _ = bar(&ctx, idle(), None, false);
        let (_, shown, _, _) = bar(&ctx, pressed(egui::Key::ArrowDown), None, false);
        assert_eq!(shown.chosen, Some(0), "{name}: Down with none selected");
        let mut selected = 0;
        for (key, want) in [
            (egui::Key::ArrowDown, Some(1)),
            (egui::Key::ArrowDown, Some(2)),
            (egui::Key::ArrowUp, Some(1)),
            (egui::Key::End, Some(3)),
            (egui::Key::ArrowDown, None),
            (egui::Key::Home, Some(0)),
            (egui::Key::ArrowUp, None),
            (egui::Key::Enter, None),
            (egui::Key::Space, None),
        ] {
            let (_, shown, _, _) = bar(&ctx, pressed(key), Some(selected), false);
            assert_eq!(shown.chosen, want, "{name}: {key:?} from {selected}");
            assert!(
                shown.response.has_focus(),
                "{name}: {key:?} keeps the focus"
            );
            selected = want.unwrap_or(selected);
        }
        let _ = bar(&ctx, tab(), Some(selected), false);
        let (_, shown, _, button) = bar(&ctx, idle(), Some(selected), false);
        assert!(!shown.response.has_focus(), "{name}");
        assert!(
            button.has_focus(),
            "{name}: the second Tab reaches the button"
        );
    }
    Ok(())
}

/// kde-more.md K1218, K1220, K1221: the Menu key on the focused side bar asks for its
/// context menu at the current item's centre as `QRect::center` gives it; Shift+F10 asks for
/// none, nor the Menu key with the focus elsewhere; with no current item, at the view's middle,
/// `(width / 2, (height − 1) / 2)`; adwaita, which states no `sidebar.interaction`, none.
#[test]
fn the_menu_key_asks_for_the_sidebars_menu_at_its_current_item() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let _ = bar(&ctx, idle(), Some(2), false);
    let _ = bar(&ctx, tab(), Some(2), false);
    let _ = bar(&ctx, idle(), Some(2), false);
    let mut shift_f10 = pressed(egui::Key::F10);
    for event in &mut shift_f10.events {
        if let egui::Event::Key { modifiers, .. } = event {
            *modifiers = egui::Modifiers::SHIFT;
        }
    }
    let (_, shown, _, _) = bar(&ctx, shift_f10, Some(2), false);
    assert_eq!(shown.menu_key, None, "Shift+F10");
    let (_, shown, rows, _) = bar(&ctx, pressed(egui::Key::Menu), Some(2), false);
    let row = *rows.get(2).ok_or("no third row")?;
    assert!(shown.response.has_focus(), "the side bar focused");
    // the row inside the view, on whole points: Qt's `QRect::center` of its pixels is then
    // the floor of the middle of its first and last pixel, wherever the viewport's corner lies
    // inside the view (K1218: a row 0..314 × 72..95 at (157, 83))
    let view = shown.response.rect;
    assert!(
        view.contains_rect(row),
        "row 2 in the view: {row:?} in {view:?}"
    );
    let whole = [row.left(), row.right(), row.top(), row.bottom()];
    assert!(
        whole.iter().all(|v| v.fract() == 0.0),
        "{row:?} on whole points"
    );
    let middle = |low: f32, high: f32| (0.5 * (low + high - 1.0)).floor();
    assert_eq!(
        shown.menu_key,
        Some(egui::pos2(
            middle(row.left(), row.right()),
            middle(row.top(), row.bottom())
        )),
        "the current item's centre"
    );
    assert_eq!(shown.chosen, None, "the key chooses nothing");
    // none current: the view's middle
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let _ = bar(&ctx, idle(), None, false);
    let _ = bar(&ctx, tab(), None, false);
    let _ = bar(&ctx, idle(), None, false);
    let (_, shown, rows, _) = bar(&ctx, pressed(egui::Key::Menu), None, false);
    let point = shown.menu_key.ok_or("no point with none current")?;
    let within = rows
        .iter()
        .fold(egui::Rect::NOTHING, |all, row| all.union(*row));
    let view = shown.response.rect;
    assert!(view.contains_rect(within), "the rows in the view");
    // K1220: (width / 2, (height − 1) / 2) of the view, each rounded down
    let middle = egui::pos2(
        view.left() + (0.5 * view.width()).floor(),
        view.top() + (0.5 * (view.height() - 1.0)).floor(),
    );
    assert_eq!(point, middle, "the view's middle: {view:?}");
    // the focus elsewhere, and adwaita: none
    let _ = bar(&ctx, tab(), None, false);
    let (_, after, _, button) = bar(&ctx, pressed(egui::Key::Menu), None, false);
    assert!(button.has_focus(), "the focus on the button");
    assert_eq!(after.menu_key, None, "the focus on the button");
    let ctx = installed(&NtTheme::preset(Preset::Adwaita));
    let _ = bar(&ctx, idle(), Some(1), false);
    let _ = bar(&ctx, tab(), Some(1), false);
    let _ = bar(&ctx, idle(), Some(1), false);
    let (_, shown, _, _) = bar(&ctx, pressed(egui::Key::Menu), Some(1), false);
    assert_eq!(shown.menu_key, None, "adwaita");
    Ok(())
}

/// N2 (`sidebar.interaction`): ios-13 states none, and without an atlas none is stated, so the
/// side bar is press-only: Down on the focused side bar chooses nothing; a right press chooses
/// nothing and a left press chooses its item, neither taking the focus; a double click is
/// egui's, told at the second click's release and not at its press; a Ctrl+press on the
/// selected item chooses it, deselecting nothing; a middle press chooses nothing; a press
/// outside the side bar counts toward no pairing.
#[test]
fn without_the_page_lists_model_stated_the_sidebar_is_press_only() -> TestResult {
    let ios = NtTheme::preset(Preset::Ios13);
    assert_eq!(light(&ios).sidebar.interaction, None, "ios-13 states none");
    for (name, ctx) in [("ios-13", installed(&ios)), ("no atlas", bare())] {
        let _ = bar(&ctx, idle(), Some(0), true);
        let _ = bar(&ctx, tab(), Some(0), true);
        let _ = bar(&ctx, idle(), Some(0), true);
        let (_, shown, _, _) = bar(&ctx, pressed(egui::Key::ArrowDown), Some(0), true);
        assert_eq!(shown.chosen, None, "{name}: Down");
        let ctx = match name {
            "ios-13" => installed(&ios),
            _ => bare(),
        };
        let _ = bar(&ctx, idle(), Some(0), true);
        let (out, _, _, _) = bar(&ctx, idle(), Some(0), true);
        let text = painted_text(&out, "Display")?;
        let at = text.pos + 0.5 * text.galley.size();
        // each case checked, the ones that miss told together
        let mut wrong = Vec::new();
        let mut check = |what: &str, ok: bool| {
            if !ok {
                wrong.push(what.to_owned());
            }
        };
        let secondary = egui::PointerButton::Secondary;
        let (_, shown, _, _) = bar(&ctx, press_of(secondary, at, true), Some(0), true);
        check("a right press", shown.chosen.is_none());
        let _ = bar(&ctx, press_of(secondary, at, false), Some(0), true);
        // a second past the right click, which egui would pair the left ones with
        for _ in 0..60 {
            let _ = bar(&ctx, idle(), Some(0), true);
        }
        let primary = egui::PointerButton::Primary;
        let (_, shown, _, _) = bar(&ctx, press_of(primary, at, true), Some(0), true);
        check("a left press", shown.chosen == Some(2));
        let (_, shown, _, _) = bar(&ctx, press_of(primary, at, false), Some(2), true);
        check("no focus taken", !shown.response.has_focus());
        let (_, shown, _, _) = bar(&ctx, press_of(primary, at, true), Some(2), true);
        check("nothing at the press", shown.double_clicked.is_none());
        let (_, shown, _, _) = bar(&ctx, press_of(primary, at, false), Some(2), true);
        check(
            "egui's double click at its release",
            shown.double_clicked == Some((2, primary)),
        );
        let rest = |ctx: &egui::Context| {
            for _ in 0..60 {
                let _ = bar(ctx, idle(), Some(2), true);
            }
        };
        // a Ctrl+press on the selected item chooses it, deselecting nothing (KPageView's
        // deselects it at the release, K447)
        rest(&ctx);
        let mut ctrl = press_of(primary, at, true);
        for event in &mut ctrl.events {
            if let egui::Event::PointerButton { modifiers, .. } = event {
                *modifiers = egui::Modifiers::CTRL;
            }
        }
        ctrl.events
            .insert(0, egui::Event::ModifiersChanged(egui::Modifiers::CTRL));
        let (_, shown, _, _) = bar(&ctx, ctrl, Some(2), true);
        check("a Ctrl+press", shown.chosen == Some(2));
        let mut up = press_of(primary, at, false);
        up.events
            .push(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        let _ = bar(&ctx, up, Some(2), true);
        // a middle press chooses nothing (KPageView's chooses, K466)
        rest(&ctx);
        let middle = egui::PointerButton::Middle;
        let (_, shown, _, _) = bar(&ctx, press_of(middle, at, true), Some(0), true);
        check("a middle press", shown.chosen.is_none());
        let _ = bar(&ctx, press_of(middle, at, false), Some(0), true);
        // a press just outside the side bar, dragged away (no click), then a double click on the
        // item beside it: egui counts clicks alone, and tells the double click (KPageView pairs
        // the first press on the item with the one outside, and tells none, K549, K550); without
        // an atlas the side bar is egui's own selectable labels (`Sidebar::stock`), its items as
        // wide as their text, and egui's pairing theirs
        if name == "ios-13" {
            rest(&ctx);
            let (_, shown, _, button) = bar(&ctx, idle(), Some(2), true);
            let side = shown.response.rect;
            // the press beyond egui's interact radius of the item, so on no item, and within
            // egui's click distance of the item's presses
            let radius = ctx.global_style().interaction.interact_radius;
            let outside = egui::pos2(side.right() + radius + 0.5, at.y);
            let on = egui::pos2(side.right() - 0.4, at.y);
            assert!(
                outside.distance(on) < ctx.options(|o| o.input_options.max_click_dist),
                "{name}: {outside:?} {on:?}"
            );
            assert!(
                !side.contains(outside) && !button.rect.contains(outside) && side.contains(on),
                "{name}: {side:?}"
            );
            let away = outside + egui::vec2(60.0, 0.0);
            let _ = bar(&ctx, press_of(primary, outside, true), Some(2), true);
            let moved = egui::RawInput {
                events: vec![egui::Event::PointerMoved(away)],
                focused: true,
                ..Default::default()
            };
            let _ = bar(&ctx, moved, Some(2), true);
            let _ = bar(&ctx, press_of(primary, away, false), Some(2), true);
            let mut told = None;
            for pressed in [true, false, true, false] {
                let (_, shown, _, _) = bar(&ctx, press_of(primary, on, pressed), Some(2), true);
                told = told.or(shown.double_clicked);
            }
            check("a press outside", told == Some((2, primary)));
        }
        assert!(wrong.is_empty(), "{name}: {wrong:?}");
    }
    Ok(())
}

/// A press of `button` at `pos`, `pressed` or let go.
fn press_of(button: egui::PointerButton, pos: egui::Pos2, pressed: bool) -> egui::RawInput {
    egui::RawInput {
        events: vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button,
                pressed,
                modifiers: egui::Modifiers::NONE,
            },
        ],
        focused: true,
        ..Default::default()
    }
}

/// K466, K467: KDE's page list changes its page at the press, of the left, the right or the
/// middle button, and takes the focus there; the release chooses nothing more.
#[test]
fn a_press_of_any_button_chooses_a_row_at_once() -> TestResult {
    use egui::PointerButton::{Middle, Primary, Secondary};
    for button in [Primary, Secondary, Middle] {
        for ctx in [
            installed(&NtTheme::preset(Preset::KdeBreeze)),
            installed(&page_view(Preset::Adwaita)),
        ] {
            let _ = bar(&ctx, idle(), Some(0), true);
            let (out, _, _, _) = bar(&ctx, idle(), Some(0), true);
            // egui's own rows have ids of their own: the text says where the row is
            let text = painted_text(&out, "Display")?;
            let at = text.pos + 0.5 * text.galley.size();
            let (_, shown, _, _) = bar(&ctx, press_of(button, at, true), Some(0), true);
            assert_eq!(shown.chosen, Some(2), "{button:?}: chosen at the press");
            let (_, shown, _, _) = bar(&ctx, idle(), Some(2), true);
            assert!(
                shown.response.has_focus(),
                "{button:?}: focused at the press"
            );
            let (_, shown, _, _) = bar(&ctx, press_of(button, at, false), Some(2), true);
            assert_eq!(
                shown.chosen, None,
                "{button:?}: the release chooses nothing"
            );
            let (_, shown, _, _) = bar(&ctx, idle(), Some(2), true);
            assert!(
                shown.response.has_focus(),
                "{button:?}: the focus kept after the release"
            );
        }
    }
    Ok(())
}

/// Review W, must 1: a press and its release in one pass (a tap, a click on a slow frame), which
/// egui sees as a click with no button held on the row, chooses the row and takes the focus, on
/// the theme's rows and on egui's own.
#[test]
fn a_tap_chooses_a_row() -> TestResult {
    for ctx in [
        installed(&NtTheme::preset(Preset::KdeBreeze)),
        installed(&page_view(Preset::Adwaita)),
    ] {
        let _ = bar(&ctx, idle(), Some(0), true);
        let (out, _, _, _) = bar(&ctx, idle(), Some(0), true);
        let text = painted_text(&out, "Display")?;
        let at = text.pos + 0.5 * text.galley.size();
        let mut tap = press_of(egui::PointerButton::Primary, at, true);
        tap.events
            .extend(press_of(egui::PointerButton::Primary, at, false).events);
        let (_, shown, _, _) = bar(&ctx, tap, Some(0), true);
        assert_eq!(shown.chosen, Some(2), "the tap chooses");
        let (_, shown, _, _) = bar(&ctx, idle(), Some(2), true);
        assert!(shown.response.has_focus(), "the tap takes the focus");
    }
    Ok(())
}

/// Review W, must 1: an assistive technology's click on a row of egui's own (AccessKit's
/// `Click`), with no pointer press behind it, chooses the row.
#[test]
fn an_assistive_click_chooses_a_row() -> TestResult {
    use egui::accesskit::{Action, ActionRequest, TreeId};
    let ctx = bare();
    let _ = bar(&ctx, idle(), Some(0), true);
    let (out, _, _, _) = bar(&ctx, idle(), Some(0), true);
    let update = out
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("no AccessKit update")?;
    let target = update
        .nodes
        .iter()
        .find(|(_, node)| node.label() == Some("Display"))
        .map(|(id, _)| *id)
        .ok_or("no Display node")?;
    let click = egui::RawInput {
        events: vec![egui::Event::AccessKitActionRequest(ActionRequest {
            action: Action::Click,
            target_tree: TreeId::ROOT,
            target_node: target,
            data: None,
        })],
        ..idle()
    };
    let (_, shown, _, _) = bar(&ctx, click, Some(0), true);
    assert_eq!(shown.chosen, Some(2), "the click chooses");
    Ok(())
}

/// Review W, minor 2: where a key takes the focus elsewhere while the button is held on a row,
/// the side bar does not take it back at the release, as in KDE the release changes nothing
/// (egui's own rule then takes it from the button the click did not end on,
/// `SurrenderFocusOn::Clicks`); held to the release, the side bar keeps it.
#[test]
fn the_release_leaves_the_focus_a_key_moved() -> TestResult {
    for tab in [false, true] {
        let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
        let _ = bar(&ctx, idle(), Some(0), true);
        let (_, _, rows, _) = bar(&ctx, idle(), Some(0), true);
        let at = rows[2].center();
        let _ = bar(&ctx, pointer(at, true), Some(0), true);
        let (_, shown, _, _) = bar(&ctx, idle(), Some(2), true);
        assert!(
            shown.response.has_focus(),
            "tab {tab}: focused at the press"
        );
        if tab {
            let _ = bar(&ctx, pressed(egui::Key::Tab), Some(2), true);
            let (_, _, _, button) = bar(&ctx, idle(), Some(2), true);
            assert!(button.has_focus(), "Tab moves the focus to the button");
        }
        let _ = bar(&ctx, pointer(at, false), Some(2), true);
        let (_, shown, _, _) = bar(&ctx, idle(), Some(2), true);
        assert_eq!(shown.response.has_focus(), !tab, "tab {tab}: the side bar");
    }
    Ok(())
}

/// All-lanes item 4: a hovered row and a pressed one keep the resting row's box.
#[test]
fn a_hovered_row_keeps_its_box() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let (_, _, rest, _) = bar(&ctx, idle(), Some(0), true);
    let (_, _, _, _) = bar(&ctx, idle(), Some(0), true);
    let at = rest[1].center();
    let over = egui::RawInput {
        events: vec![egui::Event::PointerMoved(at)],
        focused: true,
        ..Default::default()
    };
    let _ = bar(&ctx, over, Some(0), true);
    let (_, _, hovered, _) = bar(&ctx, idle(), Some(0), true);
    assert_eq!(hovered, rest);
    let press = egui::RawInput {
        events: vec![egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        }],
        focused: true,
        ..Default::default()
    };
    let _ = bar(&ctx, press, Some(0), true);
    let (_, _, pressed_rows, _) = bar(&ctx, idle(), Some(0), true);
    assert_eq!(pressed_rows, rest);
    Ok(())
}

/// A section's heading is lettered in `sidebar.section_header(NONE)`, as kde-breeze states it
/// (kde-more.md K1298), else in `sidebar.item_label(NONE)`, and a click on it chooses nothing.
#[test]
fn a_section_header_takes_no_pointer_and_its_style() -> TestResult {
    let r = resolved(egui::Theme::Light);
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let show = |input: egui::RawInput| {
        let mut got = None;
        let out = pass(&ctx, input, |ui| {
            ui.set_max_width(200.0);
            let side = Sidebar::new("sections")
                .section("Settings")
                .item(SidebarItem::new("General").selected(true));
            got = Some(side.show(ui));
        });
        (out, got.unwrap())
    };
    let _ = show(idle());
    let (out, _) = show(idle());
    let own = native_theme_egui::text_color_of(&r.sidebar.section_header(WidgetState::NONE));
    assert_eq!(
        Some(text_colour(&out, "Settings")?),
        own.or_else(|| {
            native_theme_egui::text_color_of(&r.sidebar.item_label(WidgetState::NONE))
        })
    );
    let heading = painted_text(&out, "Settings")?;
    let at = heading.pos + 0.5 * heading.galley.size();
    let _ = show(pointer(at, true));
    let (_, shown) = show(pointer(at, false));
    assert_eq!(shown.chosen, None);
    Ok(())
}

/// AccessKit sees a list of list items, the selected one selected.
#[test]
fn the_sidebar_is_a_list_of_list_items() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let _ = bar(&ctx, idle(), Some(1), false);
    let (out, shown, _, _) = bar(&ctx, idle(), Some(1), false);
    assert_eq!(
        node(&out, shown.response.id).role(),
        egui::accesskit::Role::List
    );
    for i in 0..PAGES.len() {
        let row = node(&out, shown.response.id.with(i));
        assert_eq!(row.role(), egui::accesskit::Role::ListItem);
        assert_eq!(row.is_selected(), Some(i == 1));
    }
    Ok(())
}

/// The theme states no ring round the side bar (`sidebar.container`'s `Focus(None)`, K167): Tab
/// draws none round it.
#[test]
fn a_focused_sidebar_has_no_ring_where_the_theme_states_none() -> TestResult {
    let r = resolved(egui::Theme::Light);
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let _ = bar(&ctx, idle(), Some(0), false);
    let _ = bar(&ctx, tab(), Some(0), false);
    let (out, shown, _, _) = bar(&ctx, idle(), Some(0), false);
    assert!(shown.response.has_focus());
    let ring = r.focus_ring.stroke.prevailing();
    let native_theme_egui::native_theme::Stroke::Uniform { color, .. } = ring else {
        return Err("kde-breeze's ring is one stroke".into());
    };
    let ring = native_theme_egui::to_color32(color);
    let around = rects(&out)
        .into_iter()
        .filter(|s| s.stroke.color == ring && s.rect.contains_rect(shown.response.rect))
        .count();
    assert_eq!(around, 0);
    Ok(())
}

/// The side panel's line, kde-breeze's `sidebar.container` line on the edge towards the content
/// (K167: #c6c8c9 / #4c4e51), is drawn once, at rest, with the pointer over the side bar and with
/// the side bar focused: the rows draw none of the container.
#[test]
fn the_sidebars_line_ignores_hover_and_focus() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    for (scheme, line) in [
        (
            egui::Theme::Light,
            egui::Color32::from_rgb(0xc6, 0xc8, 0xc9),
        ),
        (egui::Theme::Dark, egui::Color32::from_rgb(0x4c, 0x4e, 0x51)),
    ] {
        let ctx = installed(&theme);
        ctx.set_theme(scheme);
        let show = |input: egui::RawInput| {
            let mut got = None;
            let out = pass(&ctx, input, |ui| {
                ui.native_scope(Role::Sidebar, RoleVariant::Normal, |ui| {
                    let frame = ui.native_frame(Surface::Panel(PanelSide::Left));
                    egui::Panel::left("pages")
                        .resizable(false)
                        .default_size(200.0)
                        .frame(frame)
                        .show(ui, |ui| {
                            let side = Sidebar::new("pages")
                                .item(SidebarItem::new("General").selected(true))
                                .item(SidebarItem::new("Network"));
                            got = Some(side.show(ui));
                        });
                });
            });
            (out, got.unwrap())
        };
        let lines = |out: &egui::FullOutput| {
            flat(&out.shapes)
                .into_iter()
                .filter(|s| match s {
                    egui::Shape::LineSegment { stroke, .. } => stroke.color == line,
                    egui::Shape::Rect(r) => r.stroke.color == line && r.stroke.width > 0.0,
                    _ => false,
                })
                .count()
        };
        let _ = show(idle());
        let (out, shown) = show(idle());
        assert_eq!(lines(&out), 1, "{scheme:?} at rest");
        let over = egui::RawInput {
            events: vec![egui::Event::PointerMoved(shown.response.rect.center())],
            focused: true,
            ..Default::default()
        };
        let (out, _) = show(over);
        assert_eq!(lines(&out), 1, "{scheme:?} hovered");
        let _ = show(tab());
        let (out, shown) = show(idle());
        assert!(shown.response.has_focus(), "{scheme:?}");
        assert_eq!(lines(&out), 1, "{scheme:?} focused");
    }
    Ok(())
}

/// With no atlas each row is egui's own selectable button, in the side bar's view, egui's own
/// `ScrollArea`: the side bar paints what `Button::selectable` paints in that area, its text
/// where that puts it. Every bundled preset states the side bar's item, so none shows the
/// unstated case.
#[test]
fn with_no_atlas_the_sidebar_is_eguis_selectable_rows() -> TestResult {
    let rows = |ui: &mut egui::Ui| {
        Sidebar::new("own")
            .item(SidebarItem::new("General").selected(true))
            .item(SidebarItem::new("Network"))
            .show(ui)
            .response
    };
    let own = |ui: &mut egui::Ui| {
        egui::ScrollArea::vertical()
            .show(ui, |ui| {
                let a = ui.add(egui::Button::selectable(true, "General").sense(egui::Sense::CLICK));
                let b =
                    ui.add(egui::Button::selectable(false, "Network").sense(egui::Sense::CLICK));
                a.union(b)
            })
            .inner
    };
    let ctx = bare();
    let _ = response(&ctx, idle(), rows);
    let (ours, _) = response(&ctx, idle(), rows);
    let theirs_ctx = bare();
    let _ = response(&theirs_ctx, idle(), own);
    let (theirs, _) = response(&theirs_ctx, idle(), own);
    assert_eq!(rects(&ours), rects(&theirs));
    assert_eq!(
        painted_text(&ours, "General")?.pos,
        painted_text(&theirs, "General")?.pos
    );
    Ok(())
}

/// A row's fill stated as gradients alone, which egui cannot paint as one colour, is noted in
/// each combined state a row is drawn in: the selected row under the pointer, the selected row
/// with a key's focus, and a row pressed under the pointer in a side bar without the focus.
#[test]
fn a_gradient_fill_of_a_combined_state_is_noted() {
    let gradient = "{ kind = \"radial_gradient\", center = [0.5, 0.5], radius = 0.5, stops = [{ offset = 0.0, color = \"#ff0000\" }, { offset = 1.0, color = \"#0000ff\" }] }";
    let fill = native_theme_egui::Note::unmapped("sidebar.item.fill");
    assert!(!crate::fills_unmapped(&resolved(egui::Theme::Light)).contains(&fill));
    for states in [
        "\"selected\", \"hover\"",
        "\"selected\", \"focus_visible\"",
        "\"hover\", \"pressed\", \"unfocused_view\"",
    ] {
        let theme = patched_theme(
            Preset::KdeBreeze,
            &format!("[[widgets.sidebar.rules]]\nstates = [{states}]\nitem.fill = {gradient}\n"),
        );
        assert!(
            crate::fills_unmapped(&light(&theme)).contains(&fill),
            "[{states}]"
        );
    }
}

/// A length stated as no finite length is noted and the rows are egui's own selectable buttons,
/// not a length of 0.
#[test]
fn a_length_that_is_not_finite_gives_eguis_own_rows() -> TestResult {
    let endless = |r: &mut Resolved| r.sidebar.icon_inset = Some(f32::INFINITY);
    let ctx = adjusted(endless)?;
    let _ = bar(&ctx, idle(), Some(0), true);
    let (out, _, _, _) = bar(&ctx, idle(), Some(0), true);
    // egui's selectable button is as wide as its contents, not as the `Ui`
    let text = painted_text(&out, "General")?.pos;
    let selected = rects(&out)
        .into_iter()
        .find(|r| r.brush.is_none() && r.rect.contains(text))
        .ok_or("no box under the selected row")?;
    assert!(selected.rect.width() < 200.0, "{selected:?}");
    assert_eq!(icons(&out).len(), 4);
    let mut light = resolved(egui::Theme::Light);
    endless(&mut light);
    assert!(
        crate::fills_unmapped(&light)
            .contains(&native_theme_egui::Note::unmapped("sidebar.icon_inset"))
    );
    Ok(())
}

/// In a disabled `Ui` a row is drawn `sidebar.item(DISABLED)`, the selected one with `SELECTED`
/// (K222), the pointer over it or not, and lettered in `sidebar.item_label` of those states.
#[test]
fn a_disabled_sidebar_takes_the_disabled_looks() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    for scheme in [egui::Theme::Light, egui::Theme::Dark] {
        let r = resolved(scheme);
        let label = |q| native_theme_egui::text_color_of(&r.sidebar.item_label(q));
        assert_ne!(
            label(WidgetState::DISABLED),
            label(WidgetState::NONE),
            "{scheme:?}: or the check proves nothing"
        );
        let ctx = installed(&theme);
        ctx.set_theme(scheme);
        let _ = bar_in(&ctx, idle(), Some(0), true, false);
        let (out, _, rows, _) = bar_in(&ctx, idle(), Some(0), true, false);
        let selected = WidgetState::SELECTED | WidgetState::DISABLED;
        row_look(&out, &r, (rows[0], "General"), selected)?;
        row_look(&out, &r, (rows[2], "Display"), WidgetState::DISABLED)?;
        let over = egui::RawInput {
            events: vec![egui::Event::PointerMoved(rows[2].center())],
            focused: true,
            ..Default::default()
        };
        let _ = bar_in(&ctx, over, Some(0), true, false);
        let (out, _, _, _) = bar_in(&ctx, idle(), Some(0), true, false);
        row_look(&out, &r, (rows[0], "General"), selected)?;
        row_look(&out, &r, (rows[2], "Display"), WidgetState::DISABLED)?;
    }
    Ok(())
}

/// The selected row of a side bar a key focused is drawn `SELECTED | FOCUS_VISIBLE`, of one a
/// click focused `SELECTED` alone: a look of its own for the first, which kde-breeze does not
/// state and a patch does, shows after Tab and not after a click.
#[test]
fn the_selected_row_shows_a_key_focus_after_tab_only() -> TestResult {
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[[widgets.sidebar.rules]]\nstates = [\"selected\", \"focus_visible\"]\n\
         item.fill = \"#ff00ff\"\n",
    );
    let magenta = egui::Color32::from_rgb(255, 0, 255);
    let first_fill = |out: &egui::FullOutput, rows: &[egui::Rect]| {
        rows.first()
            .and_then(|row| row_box(out, *row))
            .map(|b| b.fill)
    };
    let clicked = installed(&theme);
    let (_, _, rows, _) = bar(&clicked, idle(), Some(0), false);
    let (out, _, _, _) = bar(&clicked, idle(), Some(0), false);
    assert_ne!(first_fill(&out, &rows), Some(magenta), "at rest");
    let at = rows[0].center();
    let _ = bar(&clicked, pointer(at, true), Some(0), false);
    let _ = bar(&clicked, pointer(at, false), Some(0), false);
    let (out, shown, _, _) = bar(&clicked, idle(), Some(0), false);
    assert!(shown.response.has_focus(), "the click focuses the side bar");
    assert_ne!(first_fill(&out, &rows), Some(magenta), "focused by a click");
    let keyed = installed(&theme);
    let _ = bar(&keyed, idle(), Some(0), false);
    let _ = bar(&keyed, tab(), Some(0), false);
    let (out, shown, rows, _) = bar(&keyed, idle(), Some(0), false);
    assert!(shown.response.has_focus(), "Tab focuses the side bar");
    assert_eq!(first_fill(&out, &rows), Some(magenta), "focused by Tab");
    Ok(())
}

/// The height of the rows a pass laid, the first's, and the space between the first two.
fn row_height_and_gap(ctx: &egui::Context, icons: bool) -> Result<(f32, f32), &'static str> {
    let _ = bar(ctx, idle(), Some(0), icons);
    let (_, _, rows, _) = bar(ctx, idle(), Some(0), icons);
    match rows.as_slice() {
        [first, second, ..] => Ok((first.height(), second.top() - first.bottom())),
        _ => Err("two rows"),
    }
}

/// `sidebar.icon_room` adds its length to a row with an icon and nothing to one without:
/// two rooms 10 apart, each more than the least height leaves, give rows 10 apart in height.
#[test]
fn the_icon_room_adds_to_a_row_with_an_icon() -> TestResult {
    let stated = resolved(egui::Theme::Light)
        .sidebar
        .icon_room
        .ok_or("kde-breeze states an icon room")?;
    let rooms = [stated + 10.0, stated + 20.0];
    let mut heights = Vec::new();
    for room in rooms {
        let ctx = adjusted(|r| r.sidebar.icon_room = Some(room))?;
        heights.push((
            row_height_and_gap(&ctx, true)?.0,
            row_height_and_gap(&ctx, false)?.0,
        ));
    }
    let [(icon_a, bare_a), (icon_b, bare_b)] = heights[..] else {
        return Err("two heights".into());
    };
    assert!(close(icon_b - icon_a, rooms[1] - rooms[0]), "{heights:?}");
    assert!(close(bare_a, bare_b), "{heights:?}");
    Ok(())
}

/// A button labelled `label` and after it the widget `add` lays, in a wrapping row `width` wide,
/// from right to left where `rtl`, three passes from `time` on: the button's, the widget's and
/// the row's rectangles in the last.
fn after_a_button(
    ctx: &egui::Context,
    time: &mut f64,
    (width, rtl): (f32, bool),
    label: &str,
    add: &dyn Fn(&mut egui::Ui) -> egui::Rect,
) -> (egui::Rect, egui::Rect, egui::Rect) {
    let mut shown = (
        egui::Rect::NOTHING,
        egui::Rect::NOTHING,
        egui::Rect::NOTHING,
    );
    for _ in 0..3 {
        *time += 1.0;
        let _ = pass(ctx, at(*time), |ui| {
            ui.set_max_width(width);
            let layout = if rtl {
                egui::Layout::right_to_left(egui::Align::Min).with_main_wrap(true)
            } else {
                egui::Layout::left_to_right(egui::Align::Min).with_main_wrap(true)
            };
            ui.with_layout(layout, |ui| {
                let room = ui.max_rect();
                let button = ui.add(Button::new(label)).rect;
                shown = (button, add(ui), room);
            });
        });
    }
    shown
}

/// Where the widget `add` lays in a wrapping row after a button is wrong by its least width:
/// while the line leaves it room for its text on one line it keeps the button's line, as the
/// row narrows and the button's label grows; where the line leaves it less than 100 past the
/// button, more than its widest word and less than its one line of text, it starts the next
/// line, whichever line it stood on in the pass before, a row 100 wide too, where its text was
/// wrapped to the row; both ways.
fn wrapped_by_least(ctx: &egui::Context, add: &dyn Fn(&mut egui::Ui) -> egui::Rect) -> Vec<String> {
    let mut wrong = Vec::new();
    let mut time = 0.0;
    for rtl in [false, true] {
        for (width, label) in [(400.0, "Open"), (390.0, "Open"), (390.0, "Open the file")] {
            let (button, laid, room) = after_a_button(ctx, &mut time, (width, rtl), label, add);
            let inside = laid.left() >= room.left() - 0.5 && laid.right() <= room.right() + 0.5;
            if (laid.top() - button.top()).abs() >= 2.0 || !inside {
                wrong.push(format!(
                    "{rtl} {width} {label:?}: {laid:?} beside {button:?}"
                ));
            }
        }
        // the button's line taken up to the button's far edge
        let long = "Open the file at once";
        let (button, _, room) = after_a_button(ctx, &mut time, (400.0, rtl), long, add);
        let taken = if rtl {
            room.right() - button.left()
        } else {
            button.right() - room.left()
        };
        let narrow = taken + 100.0;
        for before in [400.0, 100.0] {
            let _ = after_a_button(ctx, &mut time, (before, rtl), long, add);
            let (button, laid, room) = after_a_button(ctx, &mut time, (narrow, rtl), long, add);
            let inside = laid.left() >= room.left() - 0.5 && laid.right() <= room.right() + 0.5;
            if laid.top() <= button.bottom() || !inside {
                wrong.push(format!(
                    "{rtl} {narrow} after {before}: {laid:?} after {button:?} in {room:?}"
                ));
            }
        }
    }
    wrong
}

/// A side bar and an expander in a wrapping row are wrapped by their least width, not by the
/// room their line left them in the pass before (review egui-next-K, should 1 and minor 2): the
/// side bar's widest row with its text on one line, drawn by kde-breeze and as egui's own rows
/// (a theme whose side bar lengths fail), the expander's header drawn by kde-breeze and as
/// egui's own (a theme that states no expander's lengths).
#[test]
fn a_side_bar_and_an_expander_in_a_wrapping_row_are_wrapped_by_their_least_width() -> TestResult {
    let side_bar = |ui: &mut egui::Ui| {
        let side = Sidebar::new("pages")
            .section("Settings of the desktop")
            .item(SidebarItem::new("General").selected(true))
            .item(SidebarItem::new("Network"));
        side.show(ui).response.rect
    };
    let expander = |ui: &mut egui::Ui| {
        Expander::new("Details of the desktop")
            .show(ui, |_| ())
            .header_response
            .rect
    };
    let breeze = installed(&NtTheme::preset(Preset::KdeBreeze));
    let stock = adjusted(|r| r.sidebar.icon_inset = Some(f32::INFINITY))?;
    let bare = adjusted(|r| {
        let e = &mut r.expander;
        (e.arrow_side, e.arrow_gap, e.content_indent, e.frame_enabled) = (None, None, None, None);
    })?;
    type Lay<'a> = &'a dyn Fn(&mut egui::Ui) -> egui::Rect;
    let cases: [(&str, &egui::Context, Lay); 4] = [
        ("side bar", &breeze, &side_bar),
        ("egui's side bar", &stock, &side_bar),
        ("expander", &breeze, &expander),
        ("egui's expander", &bare, &expander),
    ];
    let mut wrong = Vec::new();
    for (name, ctx, add) in cases {
        wrong.extend(
            wrapped_by_least(ctx, add)
                .into_iter()
                .map(|w| format!("{name}, {w}")),
        );
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// `sidebar.item_gap` stands between two rows (kde-breeze states 0, K167; a gap of 7 here).
#[test]
fn the_item_gap_stands_between_rows() -> TestResult {
    let gap = 7.0;
    let ctx = adjusted(|r| r.sidebar.item_gap = Some(gap))?;
    for icons in [true, false] {
        let (_, between) = row_height_and_gap(&ctx, icons)?;
        assert!(close(between, gap), "icons {icons}: {between}");
    }
    Ok(())
}

/// K278, `sidebar.item_focus`: kde-breeze dark rings a focused side bar's current item where the
/// application took its selection away, in a 1 px #23262a line 24 inside the row's leading edge,
/// past the 16 px icon, 2 inside its trailing edge and 1 inside its top and bottom; the selected
/// row, and the current one of a side bar without the focus, have none; Down then moves from it.
#[test]
fn the_current_unselected_item_is_ringed() -> TestResult {
    use super::pixels::Picture;
    let ring = egui::Color32::from_rgb(0x23, 0x26, 0x2a);
    let dark = resolved(egui::Theme::Dark);
    let part = dark.sidebar.item_focus(WidgetState::FOCUSED);
    assert_eq!(crate::reads::stroke_color_of(&part), Some(ring), "K278");
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    ctx.set_theme(egui::Theme::Dark);
    let ringed = |out: &egui::FullOutput, row: egui::Rect| {
        let picture = Picture::of(&ctx, out.shapes.clone());
        let at = |x: f32, y: f32| picture.at(egui::Color32::BLACK, egui::pos2(x, y));
        let y = row.center().y;
        [
            at(row.left() + 24.5, y) == ring,
            at(row.left() + 23.5, y) != ring,
            at(row.right() - 2.5, y) == ring,
            at(row.right() - 1.5, y) != ring,
            at(row.center().x, row.top() + 1.5) == ring,
            at(row.center().x, row.bottom() - 1.5) == ring,
        ]
    };
    let _ = bar(&ctx, idle(), Some(1), true);
    let _ = bar(&ctx, tab(), Some(1), true);
    let (out, shown, rows, _) = bar(&ctx, idle(), Some(1), true);
    assert!(shown.response.has_focus(), "the Tab");
    let row = rows[1];
    assert_eq!(
        ringed(&out, row),
        [false, true, false, true, false, false],
        "selected"
    );
    let _ = bar(&ctx, idle(), None, true);
    let (out, _, _, _) = bar(&ctx, idle(), None, true);
    assert_eq!(
        ringed(&out, row),
        [true; 6],
        "deselected by the application"
    );
    let (_, shown, _, _) = bar(&ctx, pressed(egui::Key::ArrowDown), None, true);
    assert_eq!(shown.chosen, Some(2), "Down from the current item");
    let _ = bar(&ctx, tab(), None, true);
    let (out, shown, _, _) = bar(&ctx, idle(), None, true);
    assert!(!shown.response.has_focus(), "the focus gone");
    assert!(!ringed(&out, rows[2])[0], "no ring without the focus");
    Ok(())
}

/// Review AH, minor 3: press-only (ios-13, no `sidebar.interaction`), no item is kept current
/// once the application takes the selection away, so a focused side bar rings none; with the
/// page list's model stated it rings the item current before (K278). `sidebar.item_focus` is
/// patched to a magenta fill, which ios-13 does not state.
#[test]
fn press_only_no_item_stays_current_without_the_selection() -> TestResult {
    use super::pixels::Picture;
    let magenta = egui::Color32::from_rgb(0xff, 0x00, 0xff);
    let ring = "[[widgets.sidebar.rules]]\nstates = [\"focused\"]\nitem_focus.fill = \"#ff00ff\"\n";
    let page_list = "[widgets.sidebar]\ninteraction = \"k_page_view\"\n";
    for (model, patch, want) in [
        ("press-only", ring.to_owned(), false),
        ("the page list", format!("{page_list}{ring}"), true),
    ] {
        let ctx = installed(&patched_theme(Preset::Ios13, &patch));
        let _ = bar(&ctx, idle(), Some(1), true);
        let _ = bar(&ctx, tab(), Some(1), true);
        let (_, shown, rows, _) = bar(&ctx, idle(), Some(1), true);
        assert!(shown.response.has_focus(), "{model}: the Tab");
        let _ = bar(&ctx, idle(), None, true);
        let (out, _, _, _) = bar(&ctx, idle(), None, true);
        let row = rows[1];
        let picture = Picture::of(&ctx, out.shapes.clone());
        let at = egui::pos2(row.right() - 4.0, row.center().y);
        assert_eq!(
            picture.at(egui::Color32::BLACK, at) == magenta,
            want,
            "{model}: the item current before ringed"
        );
    }
    Ok(())
}

/// Whether `out` draws kde-breeze dark's `sidebar.item_focus` line (K278: #23262a) round `row`,
/// read on the line's trailing column: K278's line stands 2 inside the row's trailing edge, and
/// its pixel's centre half a pixel further in.
fn ringed(ctx: &egui::Context, out: &egui::FullOutput, row: egui::Rect) -> bool {
    use super::pixels::Picture;
    let ring = egui::Color32::from_rgb(0x23, 0x26, 0x2a);
    let picture = Picture::of(ctx, out.shapes.clone());
    picture.at(
        egui::Color32::BLACK,
        egui::pos2(row.right() - 2.5, row.center().y),
    ) == ring
}

/// `input` with Ctrl held from the pass's start, let go in the next ([`plain`]).
fn with_ctrl(mut input: egui::RawInput) -> egui::RawInput {
    let held = egui::Event::ModifiersChanged(egui::Modifiers::CTRL);
    input.events.insert(0, held);
    for event in &mut input.events {
        match event {
            egui::Event::Key { modifiers, .. } | egui::Event::PointerButton { modifiers, .. } => {
                *modifiers = egui::Modifiers::CTRL
            }
            _ => {}
        }
    }
    input
}

/// An idle pass in which Ctrl is let go.
fn plain() -> egui::RawInput {
    let mut input = idle();
    let free = egui::Event::ModifiersChanged(egui::Modifiers::NONE);
    input.events.push(free);
    input
}

/// A kde-breeze dark side bar of [`PAGES`] with `selected` selected, given the focus by Tab and
/// that item then deselected by Ctrl+Space: the context, the rows.
fn deselected_by_ctrl_space(selected: usize) -> (egui::Context, Vec<egui::Rect>) {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    ctx.set_theme(egui::Theme::Dark);
    let _ = bar(&ctx, idle(), Some(selected), true);
    let _ = bar(&ctx, tab(), Some(selected), true);
    let _ = bar(&ctx, idle(), Some(selected), true);
    let _ = bar(
        &ctx,
        with_ctrl(pressed(egui::Key::Space)),
        Some(selected),
        true,
    );
    let (_, _, rows, _) = bar(&ctx, plain(), Some(selected), true);
    (ctx, rows)
}

/// The ruling's Addendum 2, K278: Ctrl+Space, or a Ctrl+press on the selected current item,
/// deselects it in the side bar alone: nothing chosen, the application's selection kept, the
/// item drawn unselected and ringed in `sidebar.item_focus` (#23262a under kde-breeze dark);
/// the next key or press chooses and selects again, as does the application choosing another
/// item.
#[test]
fn ctrl_space_and_ctrl_press_deselect_the_current_item() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    ctx.set_theme(egui::Theme::Dark);
    let ringed = |out: &egui::FullOutput, row: egui::Rect| ringed(&ctx, out, row);
    let _ = bar(&ctx, idle(), Some(1), true);
    let _ = bar(&ctx, tab(), Some(1), true);
    let (out, _, rows, _) = bar(&ctx, idle(), Some(1), true);
    let row = rows[1];
    assert!(!ringed(&out, row), "selected: no ring");
    let (_, shown, _, _) = bar(&ctx, with_ctrl(pressed(egui::Key::Space)), Some(1), true);
    assert_eq!(shown.chosen, None, "Ctrl+Space chooses nothing");
    let (out, shown, _, _) = bar(&ctx, plain(), Some(1), true);
    assert!(shown.response.has_focus(), "the focus kept");
    assert!(ringed(&out, row), "Ctrl+Space: ringed, drawn unselected");
    let (_, shown, _, _) = bar(&ctx, with_ctrl(pressed(egui::Key::Space)), Some(1), true);
    assert_eq!(shown.chosen, Some(1), "a second Ctrl+Space selects again");
    let (out, _, _, _) = bar(&ctx, plain(), Some(1), true);
    assert!(!ringed(&out, row), "selected again");

    // a view that selects one item deselects at the Ctrl+click's release on the item, not at
    // its press (K554)
    let at = row.center();
    let _ = bar(&ctx, with_ctrl(pointer(at, true)), Some(1), true);
    let (out, shown, _, _) = bar(&ctx, with_ctrl(idle()), Some(1), true);
    assert_eq!(shown.chosen, None, "the Ctrl+press chooses nothing");
    assert!(!ringed(&out, row), "after the Ctrl+press still selected");
    let (_, shown, _, _) = bar(&ctx, with_ctrl(pointer(at, false)), Some(1), true);
    assert_eq!(shown.chosen, None, "nor its release");
    let (out, _, _, _) = bar(&ctx, plain(), Some(1), true);
    assert!(
        ringed(&out, row),
        "Ctrl+click: deselected at the release, ringed"
    );
    let (_, shown, _, _) = bar(&ctx, pressed(egui::Key::ArrowDown), Some(1), true);
    assert_eq!(shown.chosen, Some(2), "Down chooses the next");

    let _ = bar(&ctx, with_ctrl(pressed(egui::Key::Space)), Some(2), true);
    let (out, _, rows, _) = bar(&ctx, plain(), Some(2), true);
    assert!(ringed(&out, rows[2]), "deselected again");
    let _ = bar(&ctx, idle(), Some(0), true);
    let (out, _, rows, _) = bar(&ctx, idle(), Some(2), true);
    assert!(
        !ringed(&out, rows[2]),
        "the application's change selects again"
    );
    Ok(())
}

/// kde-more.md K360: on the current item Ctrl+Space deselected, Enter and Return answer it as
/// activated and change nothing else, the item still drawn unselected and ringed; Space then
/// chooses it, the application's page the same, and selects it again; a second Space changes
/// nothing; Enter on the selected item activates it too, choosing nothing.
#[test]
fn enter_activates_and_space_selects_the_deselected_item() -> TestResult {
    let (ctx, rows) = deselected_by_ctrl_space(1);
    let ringed = |out: &egui::FullOutput| ringed(&ctx, out, rows[1]);
    // Return and the keypad's Enter are egui's one `Key::Enter`; each press activates
    for _ in 0..2 {
        let (_, shown, _, _) = bar(&ctx, pressed(egui::Key::Enter), Some(1), true);
        assert_eq!(shown.activated, Some(1), "Enter activates the current item");
        assert_eq!(shown.chosen, None, "Enter chooses nothing");
        let (out, shown, _, _) = bar(&ctx, plain(), Some(1), true);
        assert!(ringed(&out), "after Enter: still unselected, ringed");
        assert_eq!(shown.activated, None, "activated in its pass alone");
    }
    let (_, shown, _, _) = bar(&ctx, pressed(egui::Key::Space), Some(1), true);
    assert_eq!(shown.chosen, Some(1), "Space selects it again");
    assert_eq!(shown.activated, None, "Space activates nothing");
    let (out, _, _, _) = bar(&ctx, plain(), Some(1), true);
    assert!(!ringed(&out), "selected again");
    let (_, shown, _, _) = bar(&ctx, pressed(egui::Key::Space), Some(1), true);
    assert_eq!(shown.chosen, None, "a second Space changes nothing");
    let (out, _, _, _) = bar(&ctx, plain(), Some(1), true);
    assert!(!ringed(&out), "still selected");
    let (_, shown, _, _) = bar(&ctx, pressed(egui::Key::Enter), Some(1), true);
    assert_eq!(
        (shown.activated, shown.chosen),
        (Some(1), None),
        "Enter on the selected item"
    );
    // K364: the key goes on to what stands round the side bar (a dialog's default button)
    assert!(
        ctx.input(|i| i.key_pressed(egui::Key::Enter)),
        "Enter left in egui's input"
    );
    Ok(())
}

/// K278: a press on the item Ctrl+Space deselected chooses it and selects it again, a plain one
/// and a Ctrl+press alike (review Q, minor 2; K466: at the press): drawn in
/// `sidebar.item(SELECTED | HOVER)` again, under the pointer, its ring gone (review R, minor 3).
#[test]
fn a_press_on_the_deselected_item_selects_it_again() -> TestResult {
    let r = resolved(egui::Theme::Dark);
    for ctrl in [false, true] {
        let (ctx, rows) = deselected_by_ctrl_space(1);
        let held = |input| if ctrl { with_ctrl(input) } else { input };
        let at = rows[1].center();
        let (_, shown, _, _) = bar(&ctx, held(pointer(at, true)), Some(1), true);
        assert_eq!(shown.chosen, Some(1), "Ctrl {ctrl}: the press chooses it");
        let (_, shown, _, _) = bar(&ctx, held(pointer(at, false)), Some(1), true);
        assert_eq!(shown.chosen, None, "Ctrl {ctrl}: the release adds nothing");
        let (out, _, _, _) = bar(&ctx, plain(), Some(1), true);
        assert!(!ringed(&ctx, &out, rows[1]), "Ctrl {ctrl}: selected again");
        // the pointer still over it
        let q = WidgetState::SELECTED | WidgetState::HOVER;
        row_look(&out, &r, (rows[1], PAGES[1]), q)?;
    }
    Ok(())
}

/// K504: a double click's second press, after a key moved the current item off the pressed
/// one, chooses nothing and leaves the current item where the key put it: a press on Display,
/// Down to Sound, a press on Display again within the interval; Up then reaches Display, not
/// Network.
#[test]
fn a_double_clicks_second_press_after_a_key_leaves_the_current_item() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let _ = bar(&ctx, idle(), Some(0), true);
    let (_, _, rows, _) = bar(&ctx, idle(), Some(0), true);
    let at = rows[2].center();
    let (_, shown, _, _) = bar(&ctx, pointer(at, true), Some(0), true);
    assert_eq!(shown.chosen, Some(2), "the first press chooses Display");
    let _ = bar(&ctx, pointer(at, false), Some(2), true);
    let (_, shown, _, _) = bar(&ctx, pressed(egui::Key::ArrowDown), Some(2), true);
    assert_eq!(shown.chosen, Some(3), "Down chooses Sound");
    let (_, shown, _, _) = bar(&ctx, pointer(at, true), Some(3), true);
    assert_eq!(shown.chosen, None, "the second press chooses nothing");
    let (_, shown, _, _) = bar(&ctx, pointer(at, false), Some(3), true);
    assert_eq!(shown.chosen, None, "nor its release");
    let (_, shown, _, _) = bar(&ctx, pressed(egui::Key::ArrowUp), Some(3), true);
    assert_eq!(
        shown.chosen,
        Some(2),
        "Sound still current: Up reaches Display"
    );
    Ok(())
}

/// Review W, minor 5: a third press within the interval after a double click is a first press
/// again, and chooses: a press on Display, Down to Sound, a second press on Display choosing
/// nothing, a third choosing Display.
#[test]
fn a_third_press_after_a_double_click_chooses() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let _ = bar(&ctx, idle(), Some(0), true);
    let (_, _, rows, _) = bar(&ctx, idle(), Some(0), true);
    let at = rows[2].center();
    let _ = bar(&ctx, pointer(at, true), Some(0), true);
    let _ = bar(&ctx, pointer(at, false), Some(2), true);
    let (_, shown, _, _) = bar(&ctx, pressed(egui::Key::ArrowDown), Some(2), true);
    assert_eq!(shown.chosen, Some(3), "Down chooses Sound");
    let (_, shown, _, _) = bar(&ctx, pointer(at, true), Some(3), true);
    assert_eq!(shown.chosen, None, "the second press chooses nothing");
    let _ = bar(&ctx, pointer(at, false), Some(3), true);
    let (_, shown, _, _) = bar(&ctx, pointer(at, true), Some(3), true);
    assert_eq!(shown.chosen, Some(2), "the third press chooses Display");
    Ok(())
}

/// K552 and K549: two presses of one button on one item within the
/// interval are a double click, told with its button, a right and a middle one too; a left
/// press on Network 2 points above Display, one on Display 3 points from it (a double-click
/// press on another item, a plain press there) and a third on Display are no double click, the
/// third choosing Display.
#[test]
fn a_double_click_of_any_button_is_told() -> TestResult {
    use egui::PointerButton::{Middle, Primary, Secondary};
    for button in [Primary, Secondary, Middle] {
        let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
        let _ = bar(&ctx, idle(), Some(0), true);
        let (_, _, rows, _) = bar(&ctx, idle(), Some(0), true);
        let at = rows[2].center();
        let mut told = Vec::new();
        for pressed in [true, false, true, false] {
            let (_, shown, _, _) = bar(&ctx, press_of(button, at, pressed), Some(2), true);
            told.push(shown.double_clicked);
        }
        assert_eq!(
            told,
            [None, None, Some((2, button)), None],
            "{button:?}: the second press told"
        );
    }
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let _ = bar(&ctx, idle(), Some(0), true);
    let (_, _, rows, _) = bar(&ctx, idle(), Some(0), true);
    let first = egui::pos2(rows[1].center().x, rows[2].top() - 2.0);
    let second = egui::pos2(first.x, rows[2].top() + 1.0);
    let mut chosen = Vec::new();
    for at in [first, second, second] {
        for pressed in [true, false] {
            let (_, shown, _, _) = bar(&ctx, press_of(Primary, at, pressed), Some(0), true);
            assert_eq!(shown.double_clicked, None, "no double click");
            chosen.extend(shown.chosen);
        }
    }
    assert_eq!(chosen, [1, 2, 2], "each press chooses its item");
    Ok(())
}

/// K537, K541, K542: a press of another button between two left presses breaks the pair (left,
/// right, left on one point within the interval is no double click), and the second press may
/// lie 5 points off on each axis, not along a straight line: 4 across and 4 down pairs, 6 down
/// or 6 across does not.
#[test]
fn presses_pair_per_button_and_per_axis() -> TestResult {
    use egui::PointerButton::{Primary, Secondary};
    let told = |presses: &[(egui::PointerButton, egui::Vec2)]| {
        let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
        let _ = bar(&ctx, idle(), Some(0), true);
        let (_, _, rows, _) = bar(&ctx, idle(), Some(0), true);
        let at = rows[2].center();
        let mut told = Vec::new();
        for &(button, off) in presses {
            for pressed in [true, false] {
                let (_, shown, _, _) =
                    bar(&ctx, press_of(button, at + off, pressed), Some(2), true);
                told.extend(shown.double_clicked);
            }
        }
        told
    };
    let none = egui::Vec2::ZERO;
    let three = [(Primary, none), (Secondary, none), (Primary, none)];
    assert_eq!(told(&three), [], "left, right, left: no double click");
    let slant = [(Primary, none), (Primary, egui::vec2(4.0, 4.0))];
    assert_eq!(told(&slant), [(2, Primary)], "4 across and 4 down pairs");
    for off in [egui::vec2(0.0, 6.0), egui::vec2(6.0, 0.0)] {
        let apart = [(Primary, none), (Primary, off)];
        assert_eq!(told(&apart), [], "{off:?}: no double click");
    }
    Ok(())
}

/// `views::Presses` pairs by the theme's `timings.double_click_distance_px` (kde-breeze's
/// 5, K505, K541, K542): a stated 2 pairs a second press 2 across and 2 down and not one 3
/// across; at 0 only one on the same point (K546); and where none is stated, or one negative
/// or not finite, egui's rule: less than `InputOptions::max_click_dist` as a straight line, at
/// 6 a press 4 across and 4 down (5.66) and not one 5 and 5 (7.07) (review Z, M1 and S2).
#[test]
fn presses_pair_within_the_themes_distance() {
    use crate::views::Presses;
    let pairs = |distance: Option<f32>, off: egui::Vec2| {
        let mut timings = native_theme_egui::native_theme::UiTimings::default();
        timings.double_click_ms = Some(400);
        timings.double_click_distance_px = distance;
        let ctx = egui::Context::default();
        ctx.options_mut(|o| o.input_options.max_click_dist = 6.0);
        let mut presses = Presses::default();
        let at = egui::pos2(50.0, 50.0);
        let mut doubled = None;
        for (time, pos) in [(1.0, at), (1.1, at + off)] {
            let input = egui::RawInput {
                time: Some(time),
                ..press_of(egui::PointerButton::Primary, pos, true)
            };
            let _ = pass(&ctx, input, |ui| {
                presses.take(ui.ctx(), &timings);
                presses.on(0);
                doubled = presses.double_on(0);
            });
        }
        doubled.is_some()
    };
    assert!(pairs(Some(2.0), egui::vec2(2.0, 2.0)), "2 across, 2 down");
    assert!(!pairs(Some(2.0), egui::vec2(3.0, 0.0)), "3 across");
    assert!(!pairs(Some(2.0), egui::vec2(0.0, 3.0)), "3 down");
    assert!(pairs(Some(0.0), egui::Vec2::ZERO), "0: the same point");
    assert!(!pairs(Some(0.0), egui::vec2(1.0, 0.0)), "0: a point off");
    for distance in [None, Some(-3.0), Some(f32::NAN), Some(f32::INFINITY)] {
        assert!(
            pairs(distance, egui::vec2(4.0, 4.0)),
            "{distance:?}: 4 and 4"
        );
        assert!(
            !pairs(distance, egui::vec2(5.0, 5.0)),
            "{distance:?}: 5 and 5"
        );
        assert!(
            !pairs(distance, egui::vec2(6.0, 0.0)),
            "{distance:?}: 6 across"
        );
    }
}

/// Review X, should 3: a double click's second press chooses nothing, of the right and the
/// middle button as of the left, as KDE's view tells no press at a right or a middle
/// double-click press (K552); the first press chooses, and the press after the pair again.
#[test]
fn a_double_click_of_any_button_chooses_nothing_on_the_side_bar() -> TestResult {
    use egui::PointerButton::{Middle, Primary, Secondary};
    for button in [Primary, Secondary, Middle] {
        let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
        let _ = bar(&ctx, idle(), Some(0), true);
        let (_, _, rows, _) = bar(&ctx, idle(), Some(0), true);
        let at = rows[2].center();
        let mut chosen = Vec::new();
        for pressed in [true, false, true, false, true] {
            let (_, shown, _, _) = bar(&ctx, press_of(button, at, pressed), Some(0), true);
            chosen.push(shown.chosen);
        }
        assert_eq!(
            chosen,
            [Some(2), None, None, None, Some(2)],
            "{button:?}: the second press chooses nothing, the third chooses"
        );
    }
    Ok(())
}

/// K562 (KDE's page list; K560 the list's and the table's): a press on item 1, Down, and
/// a press of the same button on item 1 again within the interval: the second is a double
/// click's, told for item 1, and chooses nothing, item 2 staying current where the key put it,
/// so the next Down reaches item 3; of the left, the right and the middle button.
#[test]
fn a_key_between_two_presses_keeps_its_item_at_the_double_click() -> TestResult {
    use egui::PointerButton::{Middle, Primary, Secondary};
    for button in [Primary, Secondary, Middle] {
        let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
        let _ = bar(&ctx, idle(), Some(0), true);
        let (_, _, rows, _) = bar(&ctx, idle(), Some(0), true);
        let at = rows[1].center();
        let (_, shown, _, _) = bar(&ctx, press_of(button, at, true), Some(0), true);
        assert_eq!(shown.chosen, Some(1), "{button:?}: the first press");
        let _ = bar(&ctx, press_of(button, at, false), Some(1), true);
        let (_, shown, _, _) = bar(&ctx, pressed(egui::Key::ArrowDown), Some(1), true);
        assert_eq!(shown.chosen, Some(2), "{button:?}: the key");
        let (_, shown, _, _) = bar(&ctx, press_of(button, at, true), Some(2), true);
        assert_eq!(shown.chosen, None, "{button:?}: the second press");
        assert_eq!(shown.double_clicked, Some((1, button)), "{button:?}: told");
        let (_, shown, _, _) = bar(&ctx, press_of(button, at, false), Some(2), true);
        assert_eq!(shown.chosen, None, "{button:?}: its release");
        let (_, shown, _, _) = bar(&ctx, pressed(egui::Key::ArrowDown), Some(2), true);
        assert_eq!(shown.chosen, Some(3), "{button:?}: Down from item 2");
    }
    Ok(())
}

/// A press in a pass egui discards and runs again (`Context::request_discard`, as a page that
/// lays a new `Grid` asks) stays taken: egui runs the pass again with no events, and the next
/// press on the same item is the double click's second.
#[test]
fn a_press_in_a_discarded_pass_makes_a_double_click_with_the_next() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let _ = bar(&ctx, idle(), Some(0), true);
    let (_, _, rows, _) = bar(&ctx, idle(), Some(0), true);
    let at = rows[2].center();
    let mut told = Vec::new();
    for (step, pressed) in [true, false, true, false].into_iter().enumerate() {
        let (mut runs, mut last) = (0, None);
        // a time on every input, as eframe gives one, which a pass run again keeps
        let input = egui::RawInput {
            time: Some(1.0 + 0.05 * step as f64),
            ..pointer(at, pressed)
        };
        let _ = pass(&ctx, input, |ui| {
            ui.set_max_width(200.0);
            let mut side = Sidebar::new("pages");
            for page in PAGES {
                side = side.item(SidebarItem::new(page));
            }
            last = Some(side.show(ui).double_clicked);
            if step == 0 && runs == 0 {
                ui.ctx().request_discard("a page laid for the first time");
            }
            runs += 1;
        });
        if step == 0 {
            assert_eq!(runs, 2, "the first press's pass discarded and run again");
        }
        told.push(last.flatten());
    }
    let left = egui::PointerButton::Primary;
    assert_eq!(
        told,
        [None, None, Some((2, left)), None],
        "the second press told"
    );
    Ok(())
}

/// Amendment 6, item 4 (K538, K539): a press on the side bar where no item lies, its section's
/// heading, gives it the focus and changes nothing else.
#[test]
fn a_press_beside_the_items_takes_the_focus_alone() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let shown = |input: egui::RawInput| {
        let mut got = None;
        let _ = pass(&ctx, input, |ui| {
            ui.set_max_width(200.0);
            let mut side = Sidebar::new("pages").section("Settings");
            for (i, page) in PAGES.into_iter().enumerate() {
                side = side.item(SidebarItem::new(page).selected(i == 1));
            }
            let shown = side.show(ui);
            let id = ui.make_persistent_id(egui::IdSalt::new("pages"));
            let first = ui.ctx().read_response(id.with(0)).map(|r| r.rect);
            let _ = ui.button("After");
            got = Some((shown, first));
        });
        got.ok_or("a pass")
    };
    let _ = shown(idle())?;
    let (bar, first) = shown(idle())?;
    let first = first.ok_or("the first item")?;
    assert!(!bar.response.has_focus(), "no focus at first");
    let heading = egui::pos2(
        first.center().x,
        0.5 * (bar.response.rect.top() + first.top()),
    );
    assert!(heading.y < first.top(), "the heading above the first item");
    let (pressed, _) = shown(pointer(heading, true))?;
    assert_eq!(pressed.chosen, None, "the press chooses nothing");
    let (released, _) = shown(pointer(heading, false))?;
    assert_eq!(released.chosen, None, "nor its release");
    let (after, _) = shown(idle())?;
    assert!(after.response.has_focus(), "the focus taken");
    Ok(())
}

/// K447: a Ctrl double click on the selected item deselects it once: the second press toggles
/// nothing, the item still drawn unselected and ringed.
#[test]
fn a_ctrl_double_click_leaves_the_item_deselected() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    ctx.set_theme(egui::Theme::Dark);
    let _ = bar(&ctx, idle(), Some(1), true);
    let (_, _, rows, _) = bar(&ctx, idle(), Some(1), true);
    let at = rows[1].center();
    // deselected at the first release, nothing at the second press nor its release (K554)
    for (press, after_press, after_release) in [(0, false, true), (1, true, true)] {
        let (_, shown, _, _) = bar(&ctx, with_ctrl(pointer(at, true)), Some(1), true);
        assert_eq!(shown.chosen, None, "press {press}: nothing chosen");
        let (out, _, _, _) = bar(&ctx, with_ctrl(idle()), Some(1), true);
        assert_eq!(
            ringed(&ctx, &out, rows[1]),
            after_press,
            "press {press}: deselected"
        );
        let (_, shown, _, _) = bar(&ctx, with_ctrl(pointer(at, false)), Some(1), true);
        assert_eq!(shown.chosen, None, "release {press}: nothing chosen");
        let (out, _, _, _) = bar(&ctx, with_ctrl(idle()), Some(1), true);
        assert_eq!(
            ringed(&ctx, &out, rows[1]),
            after_release,
            "release {press}: deselected"
        );
    }
    let (out, shown, _, _) = bar(&ctx, plain(), Some(1), true);
    assert!(shown.response.has_focus(), "the focus taken");
    assert!(ringed(&ctx, &out, rows[1]), "still deselected, ringed");
    Ok(())
}

/// One pass of a side bar of `count` items named by their number, `selected` the selected one,
/// in its view (`Sidebar::view`) `view` high: the side bar's answer, the items' rectangles and
/// the view's rectangle.
fn long_bar(
    ctx: &egui::Context,
    input: egui::RawInput,
    (count, selected): (usize, Option<usize>),
    view: f32,
) -> (SidebarResponse, Vec<egui::Rect>, egui::Rect) {
    long_bar_under(ctx, input, (count, selected), view, 0.0)
}

/// [`long_bar`], a space `above` high laid over the side bar's view.
fn long_bar_under(
    ctx: &egui::Context,
    input: egui::RawInput,
    (count, selected): (usize, Option<usize>),
    view: f32,
    above: f32,
) -> (SidebarResponse, Vec<egui::Rect>, egui::Rect) {
    let (shown, rows, area, _) = long_bar_out(ctx, input, (count, selected), view, above);
    (shown, rows, area)
}

/// [`long_bar_under`] and the frame's output. Where a pass of the frame is laid again
/// (`Context::request_discard`), the item it chose is selected in the passes after, as an
/// application takes it, and is the one answered where the last pass chose none.
fn long_bar_out(
    ctx: &egui::Context,
    input: egui::RawInput,
    (count, mut selected): (usize, Option<usize>),
    view: f32,
    above: f32,
) -> (
    SidebarResponse,
    Vec<egui::Rect>,
    egui::Rect,
    egui::FullOutput,
) {
    let mut got: Option<(SidebarResponse, Vec<egui::Rect>, egui::Rect)> = None;
    let out = pass(ctx, input, |ui| {
        let before = got.as_ref().and_then(|(shown, _, _)| shown.chosen);
        ui.set_max_width(200.0);
        ui.add_space(above);
        let view_area = egui::ScrollArea::vertical()
            .max_height(view)
            .min_scrolled_height(view)
            .auto_shrink(false);
        let area = egui::Rect::from_min_size(
            ui.available_rect_before_wrap().min,
            egui::vec2(ui.available_width(), view),
        );
        let mut side = Sidebar::new("pages").view(view_area);
        for i in 0..count {
            side = side.item(SidebarItem::new(format!("{i}")).selected(selected == Some(i)));
        }
        let mut shown = side.show(ui);
        let id = ui.make_persistent_id(egui::IdSalt::new("pages"));
        let rows: Vec<egui::Rect> = (0..count)
            .filter_map(|i| ui.ctx().read_response(id.with(i)).map(|r| r.rect))
            .collect();
        shown.chosen = shown.chosen.or(before);
        selected = shown.chosen.or(selected);
        got = Some((shown, rows, area));
    });
    let (shown, rows, area) = got.unwrap();
    (shown, rows, area, out)
}

/// A pass in which `key` is pressed with `modifiers`.
fn chord(key: egui::Key, modifiers: egui::Modifiers) -> egui::RawInput {
    let mut input = pressed(key);
    for event in &mut input.events {
        if let egui::Event::Key {
            modifiers: held, ..
        } = event
        {
            *held = modifiers;
        }
    }
    input
}

/// Probe Q1 (K469): the side bar takes Page Down and Page Up, with Ctrl too, and moves its
/// current item by the items its view holds whole less one, choosing the item reached, the
/// focus kept: in a view of 6.2 items' strides by 5 (KDE's flat page list, rows 26 in 161:
/// 0 to 5, 10, 11 and back 6, 1, 0), in one of 2.68 by 1 (its list face, rows 60 in 161: 0 to
/// 1, 2, 3 and back); probe Q6 (K506, K507): in a view of one item and a part of the next
/// (1.5 strides) nothing moves, in one of less than one item (0.85) or of exactly one, its
/// height, by one, in one of two items and a part (2.3) by one.
#[test]
fn the_sidebar_pages_by_its_whole_items_less_one() -> TestResult {
    use egui::Key::{PageDown, PageUp};
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let (_, rows, _) = long_bar(&ctx, idle(), (12, Some(0)), 1000.0);
    let stride = rows[1].top() - rows[0].top();
    let height = rows[0].height();
    let (none, ctrl) = (egui::Modifiers::NONE, egui::Modifiers::CTRL);
    for (view, steps) in [
        (
            6.2 * stride,
            vec![
                (PageDown, none, Some(5)),
                (PageDown, ctrl, Some(10)),
                (PageDown, none, Some(11)),
                (PageUp, none, Some(6)),
                (PageUp, ctrl, Some(1)),
                (PageUp, none, Some(0)),
            ],
        ),
        (
            2.68 * stride,
            vec![
                (PageDown, none, Some(1)),
                (PageDown, none, Some(2)),
                (PageDown, ctrl, Some(3)),
                (PageUp, none, Some(2)),
            ],
        ),
        (
            2.3 * stride,
            vec![(PageDown, none, Some(1)), (PageUp, ctrl, Some(0))],
        ),
        (
            1.5 * stride,
            vec![(PageDown, none, None), (PageDown, ctrl, None)],
        ),
        (
            0.85 * stride,
            vec![(PageDown, none, Some(1)), (PageDown, ctrl, Some(2))],
        ),
        (
            height,
            vec![(PageDown, none, Some(1)), (PageUp, none, Some(0))],
        ),
    ] {
        let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
        let strides = view / stride;
        let _ = long_bar(&ctx, idle(), (12, Some(0)), view);
        let _ = long_bar(&ctx, tab(), (12, Some(0)), view);
        let _ = long_bar(&ctx, idle(), (12, Some(0)), view);
        let mut selected = 0;
        for (key, held, want) in steps {
            let (shown, _, _) = long_bar(&ctx, chord(key, held), (12, Some(selected)), view);
            assert_eq!(
                shown.chosen, want,
                "{strides} strides: {key:?} from {selected}"
            );
            assert!(
                shown.response.has_focus(),
                "{strides}: {key:?} keeps the focus"
            );
            selected = want.unwrap_or(selected);
            for _ in 0..30 {
                let _ = long_bar(&ctx, idle(), (12, Some(selected)), view);
            }
        }
    }
    Ok(())
}

/// Amendment 6, item 3 (K540): in a view lower than an item the item a key reaches is shown
/// with its top at the view's top, from above (Down) and from below (Up), where egui would show
/// its bottom coming from below and leave it where it overlaps the view.
#[test]
fn an_item_taller_than_the_view_is_shown_from_its_top() -> TestResult {
    use egui::Key::{ArrowDown, ArrowUp};
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let (_, rows, _) = long_bar(&ctx, idle(), (12, Some(0)), 1000.0);
    let view = 0.6 * rows[0].height();
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let _ = long_bar(&ctx, idle(), (12, Some(0)), view);
    let _ = long_bar(&ctx, tab(), (12, Some(0)), view);
    let mut selected = 0;
    for (key, want) in [
        (ArrowDown, 1),
        (ArrowDown, 2),
        (ArrowDown, 3),
        (ArrowUp, 2),
        (ArrowUp, 1),
    ] {
        let (shown, _, _) = long_bar(&ctx, pressed(key), (12, Some(selected)), view);
        assert_eq!(shown.chosen, Some(want), "{key:?} from {selected}");
        selected = want;
        for _ in 0..30 {
            let _ = long_bar(&ctx, idle(), (12, Some(selected)), view);
        }
        let (_, rows, area) = long_bar(&ctx, idle(), (12, Some(selected)), view);
        let top = rows[selected].top();
        assert!(
            (top - area.top()).abs() < 0.5,
            "{key:?} to {want}: its top {top} at the view's {}",
            area.top()
        );
    }
    Ok(())
}

/// K569 for the side bar, which stands for KDE's page list: End, Home and Down to an item out of
/// the view paint the item whole in the key's own frame, as KDE's view paints it in the first
/// frame after the key, where egui's scroll alone showed the view as it was (review AA, S6).
#[test]
fn a_key_shows_a_side_bar_item_in_its_own_frame() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let (_, rows, _) = long_bar(&ctx, idle(), (12, Some(0)), 1000.0);
    let view = 3.5 * (rows[1].top() - rows[0].top());
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let _ = long_bar(&ctx, idle(), (12, Some(0)), view);
    let _ = long_bar(&ctx, tab(), (12, Some(0)), view);
    let mut steps = vec![(egui::Key::End, 11), (egui::Key::Home, 0)];
    steps.extend((1..6).map(|item| (egui::Key::ArrowDown, item)));
    let mut selected = 0;
    for (key, want) in steps {
        let (shown, _, area, out) =
            long_bar_out(&ctx, pressed(key), (12, Some(selected)), view, 0.0);
        assert_eq!(shown.chosen, Some(want), "{key:?} from {selected}");
        selected = want;
        let own = format!("{want}");
        let whole = flat(&out.shapes).iter().any(|shape| {
            matches!(shape, egui::Shape::Text(text) if text.galley.text() == own && {
                let rect = text.visual_bounding_rect();
                rect.top() >= area.top() - 0.5 && rect.bottom() <= area.bottom() + 0.5
            })
        });
        assert!(whole, "{key:?}: item {want} painted in the view");
        for _ in 0..30 {
            let _ = long_bar(&ctx, idle(), (12, Some(selected)), view);
        }
    }
    Ok(())
}

/// Probes Q1 and Q6 (K466, K503): a press on an item the side bar's view shows in part
/// scrolls nothing; the double-click interval and 100 ms after the press (kde-breeze's
/// `timings.double_click_ms`, 400: 500 ms) the view scrolls the least that shows it whole, as
/// KDE's page list does; a double click, its second press 5 points from the first, ends the
/// wait with no scroll (K465, K505), and so does a key, a lone Shift too, Tab out of the side
/// bar not (K779); a second press 6 points off is no
/// double click and starts the wait anew from itself; a move of the view by the layout above
/// it, no scroll, ends no wait (review V, minor 2), also one by part of a device pixel, 6.3
/// points at scale 1 and 6 at 1.25 (review W, should 2).
#[test]
fn a_press_on_a_sidebar_item_shows_it_whole_after_the_wait() -> TestResult {
    for (end, whole_after, (shift, scale)) in [
        ("none", true, (0.0, 1.0)),
        ("double", false, (0.0, 1.0)),
        ("key", false, (0.0, 1.0)),
        ("shift", false, (0.0, 1.0)),
        ("tab", true, (0.0, 1.0)),
        ("far", true, (0.0, 1.0)),
        ("slant", false, (0.0, 1.0)),
        ("up", true, (0.0, 1.0)),
        ("buttons", true, (0.0, 1.0)),
        ("moved", true, (6.0, 1.0)),
        ("moved", true, (6.3, 1.0)),
        ("moved", true, (6.0, 1.25)),
    ] {
        let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
        ctx.set_pixels_per_point(scale);
        let (_, rows, _) = long_bar(&ctx, at(0.0), (12, Some(0)), 1000.0);
        let stride = rows[1].top() - rows[0].top();
        let view = 3.5 * stride;
        let time = std::cell::Cell::new(0.0);
        let selected = std::cell::Cell::new(Some(0));
        let above = std::cell::Cell::new(0.0);
        let run = |input: egui::RawInput| {
            time.set(time.get() + 1.0 / 30.0);
            let mut input = input;
            input.time = Some(time.get());
            let at = (12, selected.get());
            let (shown, rows, area) = long_bar_under(&ctx, input, at, view, above.get());
            if shown.chosen.is_some() {
                selected.set(shown.chosen);
            }
            (rows, area)
        };
        let _ = run(idle());
        let (rows, area) = run(idle());
        // the fourth item, shown in its top half
        let part = rows[3];
        assert!(part.bottom() > area.bottom() && part.top() < area.bottom());
        let point = egui::pos2(part.center().x, 0.5 * (part.top() + area.bottom()));
        let _ = run(pointer(point, true));
        let mut pressed_at = time.get();
        let _ = run(pointer(point, false));
        match end {
            // within 5 points on each axis a double click (K505, K541, K542): 5 across, 4
            // across and 4 up; 6 across or 6 up a press of its own, its wait anew
            "double" | "far" | "slant" | "up" => {
                let off = match end {
                    "far" => egui::vec2(6.0, 0.0),
                    "slant" => egui::vec2(4.0, -4.0),
                    "up" => egui::vec2(0.0, -6.0),
                    _ => egui::vec2(5.0, 0.0),
                };
                let second = point + off;
                let _ = run(pointer(second, true));
                if end == "far" || end == "up" {
                    pressed_at = time.get();
                }
                let _ = run(pointer(second, false));
            }
            // K537: left, right, left within the interval on one point is no double click,
            // each press starting the wait anew
            "buttons" => {
                for button in [egui::PointerButton::Secondary, egui::PointerButton::Primary] {
                    let _ = run(press_of(button, point, true));
                    pressed_at = time.get();
                    let _ = run(press_of(button, point, false));
                }
            }
            "key" => {
                let _ = run(pressed(egui::Key::Space));
            }
            // K779: a lone Shift ends the wait, Tab out of the side bar not
            "shift" => {
                let _ = run(pressed(egui::Key::ShiftLeft));
            }
            "tab" => {
                let _ = run(pressed(egui::Key::Tab));
            }
            "moved" => above.set(shift),
            _ => {}
        }
        let end = format!("{end} {shift} at {scale}");
        assert_eq!(selected.get(), Some(3), "{end}: the fourth item chosen");
        while time.get() + 1.0 / 30.0 < pressed_at + 0.5 {
            let (rows, _) = run(idle());
            assert!(
                (rows[3].top() - part.top() - above.get()).abs() < 1.0 / scale,
                "{end}: no scroll before the wait's end"
            );
        }
        let mut last = (Vec::new(), area);
        for _ in 0..30 {
            last = run(idle());
        }
        let (rows, area) = last;
        let whole = rows[3].bottom() <= area.bottom() + 0.5;
        assert_eq!(whole, whole_after, "{end}: the fourth item whole: {whole}");
    }
    Ok(())
}

/// One pass of a side bar of 12 items named by their number, `selected` the selected one, in
/// its view (`Sidebar::view`) `view` high, which stands at the top of a scroll area as high
/// round it, with room under it for that one to scroll: the side bar's answer, the items'
/// rectangles and the view. `own` and `round`, where given, are the vertical offsets the view
/// and the area round it are set to in this pass.
fn nested_bar(
    ctx: &egui::Context,
    input: egui::RawInput,
    selected: Option<usize>,
    view: f32,
    (own, round): (Option<f32>, Option<f32>),
) -> (SidebarResponse, Vec<egui::Rect>, egui::Rect) {
    let mut got: Option<(SidebarResponse, Vec<egui::Rect>, egui::Rect)> = None;
    let _ = pass(ctx, input, |ui| {
        ui.set_max_width(200.0);
        let mut outer = egui::ScrollArea::vertical()
            .id_salt("round")
            .max_height(view)
            .min_scrolled_height(view)
            .auto_shrink(false);
        if let Some(offset) = round {
            outer = outer.vertical_scroll_offset(offset);
        }
        let _ = outer.show(ui, |ui| {
            let mut inner = egui::ScrollArea::vertical()
                .max_height(view)
                .min_scrolled_height(view)
                .auto_shrink(false);
            if let Some(offset) = own {
                inner = inner.vertical_scroll_offset(offset);
            }
            let area = egui::Rect::from_min_size(
                ui.available_rect_before_wrap().min,
                egui::vec2(ui.available_width(), view),
            );
            let mut side = Sidebar::new("pages").view(inner);
            for i in 0..12 {
                side = side.item(SidebarItem::new(format!("{i}")).selected(selected == Some(i)));
            }
            let shown = side.show(ui);
            let id = ui.make_persistent_id(egui::IdSalt::new("pages"));
            let rows: Vec<egui::Rect> = (0..12)
                .filter_map(|i| ui.ctx().read_response(id.with(i)).map(|r| r.rect))
                .collect();
            // room under the view, for the area round it to scroll
            ui.add_space(view);
            got = Some((shown, rows, area));
        });
    });
    got.expect("the pass laid the side bar")
}

/// K1065: of the scrolls in the wait a press on an item shown in part starts, the view's own
/// ends it, so the item is not shown whole after it, and a scroll of the area round the view
/// does not, the item shown whole at the wait's end, as KDE's page list in a `QScrollArea`.
#[test]
fn only_the_views_own_scroll_ends_the_sidebars_wait() -> TestResult {
    for (scroll, whole_after) in [("none", true), ("own", false), ("round", true)] {
        let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
        let (_, rows, _) = long_bar(&ctx, at(0.0), (12, Some(0)), 1000.0);
        let view = 3.5 * (rows[1].top() - rows[0].top());
        let time = std::cell::Cell::new(0.0);
        let selected = std::cell::Cell::new(Some(0));
        let run = |input: egui::RawInput, offsets: (Option<f32>, Option<f32>)| {
            time.set(time.get() + 1.0 / 30.0);
            let mut input = input;
            input.time = Some(time.get());
            let (shown, rows, area) = nested_bar(&ctx, input, selected.get(), view, offsets);
            if shown.chosen.is_some() {
                selected.set(shown.chosen);
            }
            (rows, area)
        };
        let _ = run(idle(), (None, None));
        let (rows, area) = run(idle(), (None, None));
        // the fourth item, shown in its top half
        let part = rows[3];
        assert!(part.bottom() > area.bottom() && part.top() < area.bottom());
        let point = egui::pos2(part.center().x, 0.5 * (part.top() + area.bottom()));
        let _ = run(pointer(point, true), (None, None));
        let pressed_at = time.get();
        let _ = run(pointer(point, false), (None, None));
        assert_eq!(selected.get(), Some(3), "{scroll}: the fourth item chosen");
        // a whole device pixel, less than the part the view hides
        let round = (scroll == "round").then_some(1.0);
        let own = (scroll == "own").then_some(1.0);
        let _ = run(idle(), (own, round));
        while time.get() + 1.0 / 30.0 < pressed_at + 0.5 {
            let _ = run(idle(), (None, round));
        }
        let mut last = (Vec::new(), area);
        for _ in 0..30 {
            last = run(idle(), (None, round));
        }
        let (rows, area) = last;
        let whole = rows[3].bottom() <= area.bottom() + 0.5;
        assert_eq!(
            whole, whole_after,
            "{scroll}: the fourth item whole: {whole}"
        );
    }
    Ok(())
}

/// Where a side bar's view stands in [`framed_bar`], and what is set in a pass.
#[derive(Clone, Copy, Debug, Default)]
struct Framing {
    /// The offset the view is set to in this pass.
    own: Option<egui::Vec2>,
    /// The offset the area round the view is set to in this pass.
    round: Option<egui::Vec2>,
    /// A label laid over the view in the area round it.
    label: bool,
}

/// One pass of a side bar of 12 items named by their number, `selected` the selected one, in
/// its view `view` high and 200 wide, laid in a scroll area round it 20 higher and as wide that
/// scrolls both ways, its contents 400 wide and with room under the view, as `framing` sets
/// them: the side bar's answer, the items' rectangles and the top of the view.
fn framed_bar(
    ctx: &egui::Context,
    input: egui::RawInput,
    selected: Option<usize>,
    view: f32,
    framing: Framing,
) -> (SidebarResponse, Vec<egui::Rect>, f32) {
    let mut got: Option<(SidebarResponse, Vec<egui::Rect>, f32)> = None;
    let _ = pass(ctx, input, |ui| {
        ui.set_max_width(200.0);
        let mut round = egui::ScrollArea::both()
            .id_salt("round")
            .max_height(view + 20.0)
            .min_scrolled_height(view + 20.0)
            .auto_shrink(false);
        if let Some(offset) = framing.round {
            round = round.scroll_offset(offset);
        }
        let _ = round.show(ui, |ui| {
            ui.set_min_width(400.0);
            if framing.label {
                ui.label("A status line");
            }
            let mut own = egui::ScrollArea::vertical()
                .max_width(200.0)
                .max_height(view)
                .min_scrolled_height(view)
                .auto_shrink(false);
            if let Some(offset) = framing.own {
                own = own.scroll_offset(offset);
            }
            let top = ui.cursor().min.y;
            let mut side = Sidebar::new("pages").view(own);
            for i in 0..12 {
                side = side.item(SidebarItem::new(format!("{i}")).selected(selected == Some(i)));
            }
            let shown = side.show(ui);
            let id = ui.make_persistent_id(egui::IdSalt::new("pages"));
            let rows: Vec<egui::Rect> = (0..12)
                .filter_map(|i| ui.ctx().read_response(id.with(i)).map(|r| r.rect))
                .collect();
            ui.add_space(view);
            got = Some((shown, rows, top));
        });
    });
    got.expect("the pass laid the side bar")
}

/// Design-egui-AP-open item 4 (K1065): the side bar reads its own view's scroll offset, so in
/// the wait a press on an item shown in part starts, a scroll of the view by a device pixel
/// ends it, the item not shown whole after it (across: `Wait::scrolled`'s own test, as rows laid
/// to their view's width with their text cut to it give the view nothing to scroll across); a
/// scroll of the area round the view by a device pixel,
/// across or down, does not, nor a label laid over the view while an area round it clips the
/// view's top (which moved both of the readings the side bar took before alike), nor a wheel
/// step up at the view's top, which scrolls nothing: in each the item is shown whole at the
/// wait's end.
#[test]
fn only_the_views_own_offset_ends_the_sidebars_wait() -> TestResult {
    let one_x = Some(egui::vec2(1.0, 0.0));
    let one_y = Some(egui::vec2(0.0, 1.0));
    let clipped = Some(egui::vec2(0.0, 10.0));
    for (case, before, during, revealed) in [
        ("none", Framing::default(), Framing::default(), true),
        (
            "the view down",
            Framing::default(),
            Framing {
                own: one_y,
                ..Framing::default()
            },
            false,
        ),
        (
            "the area round across",
            Framing::default(),
            Framing {
                round: one_x,
                ..Framing::default()
            },
            true,
        ),
        (
            "the area round down",
            Framing::default(),
            Framing {
                round: one_y,
                ..Framing::default()
            },
            true,
        ),
        (
            "a label over the clipped view",
            Framing {
                round: clipped,
                ..Framing::default()
            },
            Framing {
                round: clipped,
                label: true,
                ..Framing::default()
            },
            true,
        ),
        (
            "a wheel step up at the top",
            Framing::default(),
            Framing::default(),
            true,
        ),
    ] {
        let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
        let (_, rows, _) = long_bar(&ctx, at(0.0), (12, Some(0)), 1000.0);
        let view = 3.5 * (rows[1].top() - rows[0].top());
        let time = std::cell::Cell::new(0.0);
        let selected = std::cell::Cell::new(Some(0));
        let run = |input: egui::RawInput, framing: Framing| {
            time.set(time.get() + 1.0 / 30.0);
            let mut input = input;
            input.time = Some(time.get());
            let (shown, rows, top) = framed_bar(&ctx, input, selected.get(), view, framing);
            if shown.chosen.is_some() {
                selected.set(shown.chosen);
            }
            (rows, top)
        };
        let _ = run(idle(), before);
        let (rows, top) = run(idle(), before);
        // the fourth item, shown in its top half
        let part = rows[3];
        assert!(
            part.bottom() > top + view && part.top() < top + view,
            "{case}: the premise, {part:?} in a view from {top}"
        );
        let point = egui::pos2(rows[0].left() + 20.0, part.top() + 2.0);
        let _ = run(pointer(point, true), before);
        let pressed_at = time.get();
        let (rows, top) = run(pointer(point, false), before);
        assert_eq!(selected.get(), Some(3), "{case}: the fourth item chosen");
        let at_press = rows[3].bottom() - top;
        let mut wheel = idle();
        if case.starts_with("a wheel") {
            wheel.events.push(egui::Event::PointerMoved(point));
            wheel.events.push(egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, 40.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: egui::Modifiers::NONE,
            });
        }
        let _ = run(wheel, during);
        // the offsets set once, the label kept
        let kept = Framing {
            own: None,
            ..during
        };
        while time.get() + 1.0 / 30.0 < pressed_at + 0.5 {
            let _ = run(idle(), kept);
        }
        let mut last = (Vec::new(), 0.0);
        for _ in 0..30 {
            last = run(idle(), kept);
        }
        let (rows, top) = last;
        let now = rows[3].bottom() - top;
        assert_eq!(
            now <= view + 0.5,
            revealed,
            "{case}: the fourth item's bottom from the view's top {at_press} at the press, {now} \
             after, the view {view} high"
        );
    }
    Ok(())
}

/// kde-more.md K301: in KDE's page list an item Ctrl+Space deselected stays current and
/// unselected after a key that cannot move, Up, Home or PageUp on the first item, Down or End on
/// the last, each pressed twice: nothing chosen, the item still ringed, the focus kept.
#[test]
fn a_key_that_cannot_move_leaves_the_deselected_item_deselected() -> TestResult {
    use egui::Key;
    for (at, keys) in [
        (0, &[Key::ArrowUp, Key::Home, Key::PageUp][..]),
        (PAGES.len() - 1, &[Key::ArrowDown, Key::End][..]),
    ] {
        let (ctx, rows) = deselected_by_ctrl_space(at);
        for &key in keys {
            for _ in 0..2 {
                let (_, shown, _, _) = bar(&ctx, pressed(key), Some(at), true);
                assert_eq!(shown.chosen, None, "{key:?} on item {at}");
                let (out, shown, _, _) = bar(&ctx, plain(), Some(at), true);
                assert!(
                    shown.response.has_focus(),
                    "{key:?} on item {at}: the focus"
                );
                assert!(
                    ringed(&ctx, &out, rows[at]),
                    "{key:?} on item {at}: still deselected"
                );
            }
        }
    }
    Ok(())
}
