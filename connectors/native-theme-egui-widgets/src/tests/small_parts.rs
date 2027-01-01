//! The small parts a theme lays on a widget's box (`crate::small_parts`): each stated by a patch
//! over macos-tahoe in a colour no preset has, and looked for among the shapes of a pass.

use super::pixels::Picture;
use super::*;

use native_theme_egui::native_theme::Direction;

use crate::combo_box;
use crate::dialog::{Dialog, buttons};
use crate::sidebar::{Sidebar, SidebarItem};
use crate::slider::RangeSlider;
use crate::tab;

/// The colour the patches here state.
const MARKED: egui::Color32 = egui::Color32::from_rgb(255, 0, 254);

/// The third pass of `add` under macos-tahoe with `patch`, and what `add` gave in it.
fn third<R>(
    patch: &str,
    direction: Direction,
    add: impl FnMut(&mut egui::Ui) -> R,
) -> Result<(egui::Context, egui::FullOutput, R), String> {
    third_given(patch, direction, at, add)
}

/// [`third`] of passes of the `input` given for each one's time.
fn third_given<R>(
    patch: &str,
    direction: Direction,
    input: impl Fn(f64) -> egui::RawInput,
    add: impl FnMut(&mut egui::Ui) -> R,
) -> Result<(egui::Context, egui::FullOutput, R), String> {
    third_under(
        &patched_theme(Preset::MacosTahoe, patch),
        direction,
        input,
        add,
    )
}

/// [`third_given`] under `theme`.
fn third_under<R>(
    theme: &NtTheme,
    direction: Direction,
    input: impl Fn(f64) -> egui::RawInput,
    mut add: impl FnMut(&mut egui::Ui) -> R,
) -> Result<(egui::Context, egui::FullOutput, R), String> {
    let ctx = installed_atlas(&atlas_of(theme, |c| c.with_direction(direction)));
    let mut shown = None;
    for i in 0..3 {
        let mut got = None;
        let out = pass(&ctx, input(f64::from(i)), |ui| {
            ui.set_max_width(300.0);
            got = Some(add(ui));
        });
        shown = got.map(|got| (out, got));
    }
    let (out, got) = shown.ok_or("nothing shown")?;
    Ok((ctx, out, got))
}

/// The rectangles filled in [`MARKED`].
fn marked(out: &egui::FullOutput) -> Vec<egui::Rect> {
    let shapes = rects(out).into_iter();
    shapes
        .filter(|shape| shape.fill == MARKED)
        .map(|shape| shape.rect)
        .collect()
}

/// The meshes within `rect`, by their bounds: the marks.
fn meshes_in(out: &egui::FullOutput, rect: egui::Rect) -> Vec<egui::Rect> {
    flat(&out.shapes)
        .into_iter()
        .filter(|shape| matches!(shape, egui::Shape::Mesh(_)))
        .map(|shape| shape.visual_bounding_rect())
        .filter(|bounds| rect.expand(1.0).contains_rect(*bounds))
        .collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() <= 0.51
}

type Add = fn(&mut egui::Ui, bool) -> egui::Rect;

fn combo_row(ui: &mut egui::Ui, selected: bool) -> egui::Rect {
    combo_box::row(ui, selected, "Row").rect
}

fn side_row(ui: &mut egui::Ui, selected: bool) -> egui::Rect {
    let item = SidebarItem::new("Row").selected(selected);
    let _ = Sidebar::new("pages").item(item).show(ui);
    let id = ui.make_persistent_id(egui::IdSalt::new("pages"));
    let row = ui.ctx().read_response(id.with(0_usize));
    row.map_or(egui::Rect::NOTHING, |row| row.rect)
}

/// The bar at the start of a selected row (WinUI's is 3 x 16): in a drop-down's list and a side
/// bar, of its stated size, in the middle of the row's height, near the row's left edge, and near
/// its right one from right to left, where the theme states its margins swapped; none on a row
/// not selected, and none where the theme states a size alone. Without the code no rectangle has
/// the colour.
#[test]
fn a_selected_rows_bar_lies_at_its_start() -> Result<(), String> {
    for (widget, add) in [
        ("combo_box", combo_row as Add),
        ("sidebar", side_row as Add),
    ] {
        let patch = |left: f32, right: f32, fill: &str| {
            format!(
                "[[widgets.{widget}.rules]]\nstates = [\"selected\"]\n{fill}\
                 selection_indicator.min_size = [3.0, 16.0]\n\
                 selection_indicator.margin = {{ top = 0.0, right = {right:.1}, bottom = 0.0, \
                 left = {left:.1} }}\n"
            )
        };
        let fill = "selection_indicator.fill = \"#ff00fe\"\n";
        let (_, out, row) = third(&patch(4.0, 0.0, fill), Direction::Ltr, |ui| add(ui, true))?;
        let bars = marked(&out);
        let [bar] = bars.as_slice() else {
            return Err(format!("{widget}: {bars:?}"));
        };
        assert!(
            near(bar.width(), 3.0) && near(bar.height(), 16.0),
            "{bar:?}"
        );
        assert!(near(bar.center().y, row.center().y), "{bar:?} in {row:?}");
        assert!(
            bar.left() >= row.left() && bar.right() < row.center().x,
            "{widget}: {bar:?} in {row:?}"
        );
        let (_, out, row) = third(&patch(0.0, 4.0, fill), Direction::Rtl, |ui| add(ui, true))?;
        let bars = marked(&out);
        let [bar] = bars.as_slice() else {
            return Err(format!("{widget}, right to left: {bars:?}"));
        };
        assert!(
            bar.right() <= row.right() && bar.left() > row.center().x,
            "{widget}: {bar:?} in {row:?}"
        );
        let (_, out, _) = third(&patch(4.0, 0.0, fill), Direction::Ltr, |ui| add(ui, false))?;
        assert_eq!(marked(&out), Vec::new(), "{widget}: not selected");
        let (_, out, _) = third(&patch(4.0, 0.0, ""), Direction::Ltr, |ui| add(ui, true))?;
        assert_eq!(marked(&out), Vec::new(), "{widget}: no fill");
    }
    Ok(())
}

/// The bar of a list's selected rows ([`crate::table`]'s, a list view being one of them): one for
/// the selected row, `min_size` large, in the middle of its height.
#[cfg(feature = "tables")]
#[test]
fn a_lists_selected_row_has_its_bar() -> Result<(), String> {
    let patch = "[[widgets.list.rules]]\nstates = [\"selected\"]\n\
                 selection_indicator.fill = \"#ff00fe\"\n\
                 selection_indicator.min_size = [3.0, 16.0]\n";
    let rows = |ui: &mut egui::Ui| {
        let list = crate::list::List::new(ui).selected(&[1]);
        let _ = list.show(3, |ui, i| drop(ui.label(format!("Row {i}"))));
    };
    let (_, out, ()) = third(patch, Direction::Ltr, rows)?;
    let bars = marked(&out);
    let [bar] = bars.as_slice() else {
        return Err(format!("{bars:?}"));
    };
    assert!(
        near(bar.width(), 3.0) && near(bar.height(), 16.0),
        "{bar:?}"
    );
    Ok(())
}

/// The dot in the middle of a slider's handle (WinUI's accent one), 6 across where stated so;
/// none where the theme states a size and no fill.
#[test]
fn a_sliders_handle_has_its_dot() -> Result<(), String> {
    for (fill, dots) in [("thumb_dot.fill = \"#ff00fe\"\n", 1), ("", 0)] {
        let patch = format!(
            "[[widgets.slider.rules]]\nstates = []\n{fill}thumb_dot.min_size = [6.0, 6.0]\n"
        );
        let add = |ui: &mut egui::Ui| ui.add(Slider::new(&mut 0.5, 0.0..=1.0));
        let (_, out, response) = third(&patch, Direction::Ltr, add)?;
        let shapes = circles(&out).into_iter();
        let found: Vec<_> = shapes.filter(|dot| dot.fill == MARKED).collect();
        assert_eq!(found.len(), dots, "{found:?}");
        let thumb = Parts::of(&response).and_then(|parts| parts.get("thumb"));
        let thumb = thumb.ok_or("no thumb")?;
        for dot in found {
            assert!(near(dot.radius, 3.0), "{dot:?}");
            assert!((dot.center - thumb.center()).length() < 1.0, "{dot:?}");
        }
    }
    Ok(())
}

/// A dot with a linear gradient and no corners is drawn with it, red above and blue below, not in
/// the one colour halfway along it; a dialog's button row is drawn in that colour, which is
/// reported. Without the code both had it and nothing was said.
#[test]
fn a_gradient_is_drawn_or_reported() -> Result<(), String> {
    use native_theme_egui::Note;
    let gradient = "{ kind = \"linear_gradient\", angle_deg = 180.0, stops = [\
                    { offset = 0.0, color = \"#ff0000\" }, { offset = 1.0, color = \"#0000ff\" }] }";
    let patch = format!(
        "[[widgets.slider.rules]]\nstates = []\nthumb_dot.fill = {gradient}\n\
         thumb_dot.min_size = [12.0, 12.0]\n"
    );
    let add = |ui: &mut egui::Ui| ui.add(Slider::new(&mut 0.5, 0.0..=1.0));
    let (ctx, out, response) = third(&patch, Direction::Ltr, add)?;
    let thumb = Parts::of(&response).and_then(|parts| parts.get("thumb"));
    let centre = thumb.ok_or("no thumb")?.center();
    let picture = Picture::of(&ctx, out.shapes);
    let at = |down: f32| picture.at(egui::Color32::WHITE, centre + egui::vec2(0.0, down));
    let (above, below) = (at(-4.0), at(4.0));
    assert!(above.r() > 180 && above.b() < 80, "{above:?}");
    assert!(below.b() > 180 && below.r() < 80, "{below:?}");
    let note = Note::unmapped("dialog.button_row.fill");
    for (fill, noted) in [(gradient, true), ("\"#ff0000\"", false)] {
        let patch = format!("[widgets.dialog]\nbutton_row.fill = {fill}\n");
        let theme = patched_theme(Preset::MacosTahoe, &patch);
        let notes = crate::fills_unmapped(&light(&theme));
        assert_eq!(notes.contains(&note), noted, "{fill}: {notes:?}");
    }
    Ok(())
}

/// A translucent dot in the handle of a disabled slider lies on the handle, and the two are faded
/// over the ground as one: half of a black dot on a white handle at half opacity over a green
/// ground. Laid over the ground it showed green in the handle, 127 more of it than of red.
#[test]
fn a_disabled_handles_dot_lies_on_the_handle() -> Result<(), String> {
    let patch = "[widgets.slider]\ndisabled_opacity = 0.5\n\
                 [[widgets.slider.rules]]\nstates = []\nthumb.fill = \"#ffffff\"\n\
                 thumb_dot.fill = \"#00000080\"\nthumb_dot.min_size = [6.0, 6.0]\n\
                 [[widgets.slider.rules]]\nstates = [\"disabled\"]\nthumb.fill = \"#ffffff\"\n";
    let add = |ui: &mut egui::Ui| {
        let mut value = 0.5;
        let slider = Slider::new(&mut value, 0.0..=1.0).enabled(false);
        ui.add(slider.backdrop(egui::Color32::from_rgb(0, 200, 0)))
    };
    let (ctx, out, response) = third(patch, Direction::Ltr, add)?;
    let thumb = Parts::of(&response).and_then(|parts| parts.get("thumb"));
    let centre = thumb.ok_or("no thumb")?.center();
    let dot = Picture::of(&ctx, out.shapes).at(egui::Color32::WHITE, centre);
    // half of (0, 200, 0) and half of the grey 127
    let want = egui::Color32::from_rgb(64, 164, 64);
    assert!(super::pixels::apart(dot, want) <= 2, "{dot:?}");
    Ok(())
}

/// Adds a widget with a small part.
type Draw = fn(&mut egui::Ui);

/// Whether the theme's `widget` at half opacity, its `part` of `size` resting in one colour and
/// disabled in `disabled`, shows [`MARKED`] in a disabled `Ui`; where `disabled` is `None` it
/// rests in [`MARKED`] and states nothing for a disabled one.
fn marked_disabled(
    (widget, metrics, part, size): (&str, &str, &str, &str),
    own: bool,
    add: Draw,
) -> Result<bool, String> {
    let rest = if own { "#00ff00" } else { "#ff00fe" };
    let disabled = if own {
        format!("[[widgets.{widget}.rules]]\nstates = [\"disabled\"]\n{part}.fill = \"#ff00fe\"\n")
    } else {
        String::new()
    };
    let patch = format!(
        "[colors]\ndisabled_opacity = 0.5\n[widgets.{widget}]\n{metrics}\
         [[widgets.{widget}.rules]]\nstates = []\n{part}.fill = \"{rest}\"\n\
         {part}.min_size = {size}\n{disabled}"
    );
    let (_, out, _) = third(&patch, Direction::Ltr, |ui| {
        ui.add_enabled_ui(false, |ui| add(ui));
    })?;
    let dots = circles(&out).into_iter().any(|dot| dot.fill == MARKED);
    Ok(dots || !marked(&out).is_empty())
}

/// A disabled widget's small part in a colour the theme states for it there is drawn in that
/// colour, whatever the widget's or the `Ui`'s `disabled_opacity`; one that states none fades with
/// the rest. Without the code every one of them was faded, its own colour too.
#[test]
fn a_disabled_parts_own_colour_takes_no_fade() -> Result<(), String> {
    let faded = "disabled_opacity = 0.5\n";
    let lined = "disabled_opacity = 0.5\nseparator_width = 1.0\n";
    let segments: Draw = |ui| {
        ui.add(SegmentedControl::new(&mut 0, ["A", "B", "C"]));
    };
    let boxed = "disabled_opacity = 0.5\nseparator_width = 1.0\nsegment_gap = 3.0\n";
    let tabs: Draw = |ui| {
        ui.native_scope(Role::Tab, RoleVariant::Normal, |ui| {
            ui.horizontal(|ui| {
                let tabs = ["One", "Two"].map(|label| ui.add(egui::Button::new(label)));
                tab::separators(ui, tabs.iter().map(|tab| (tab, false)));
            });
        });
    };
    let parts: [(_, Draw); 9] = [
        (
            ("combo_box", faded, "selection_indicator", "[3.0, 16.0]"),
            |ui| {
                combo_row(ui, true);
            },
        ),
        (("combo_box", faded, "arrow_button", "[16.0, 16.0]"), |ui| {
            let combo = ComboBox::from_id_salt("list").width(150.0);
            combo.selected_text("Row").show_ui(ui, |_| ());
        }),
        (
            ("sidebar", "", "selection_indicator", "[3.0, 16.0]"),
            |ui| {
                side_row(ui, true);
            },
        ),
        (("slider", faded, "thumb_dot", "[6.0, 6.0]"), |ui| {
            ui.add(RangeSlider::new(&mut 0.2, &mut 0.8, 0.0..=1.0));
        }),
        (("expander", "", "arrow_button", "[24.0, 20.0]"), |ui| {
            Expander::new("Details").show(ui, |_| ());
        }),
        (
            ("segmented_control", lined, "separator", "[\"none\", 12.0]"),
            segments,
        ),
        (
            ("segmented_control", boxed, "separator", "[\"none\", 12.0]"),
            segments,
        ),
        (
            ("segmented_control", faded, "indicator", "[16.0, 3.0]"),
            segments,
        ),
        (("tab", "", "separator", "[1.0, \"none\"]"), tabs),
    ];
    for (of, add) in parts {
        assert!(marked_disabled(of, true, add)?, "{of:?}: its own");
        assert!(!marked_disabled(of, false, add)?, "{of:?}: the resting one");
    }
    #[cfg(feature = "tables")]
    {
        let of = ("list", "", "selection_indicator", "[3.0, 16.0]");
        let rows: Draw = |ui| {
            let list = crate::list::List::new(ui).selected(&[1]);
            let _ = list.show(3, |ui, i| drop(ui.label(format!("Row {i}"))));
        };
        assert!(marked_disabled(of, true, rows)?, "{of:?}: its own");
        assert!(
            !marked_disabled(of, false, rows)?,
            "{of:?}: the resting one"
        );
    }
    Ok(())
}

/// A disabled tab bar's rule in a colour of its own takes no fade either; one in the resting
/// colour does.
#[test]
fn a_disabled_bars_own_rule_takes_no_fade() -> Result<(), String> {
    let rule = |states: &str, paint: &str| {
        format!(
            "[[widgets.tab.rules]]\nstates = [{states}]\nbar.stroke = {{ \
             top = {{ width = 0.0, paint = \"none\" }}, \
             right = {{ width = 0.0, paint = \"none\" }}, \
             bottom = {{ width = 2.0, paint = \"{paint}\" }}, \
             left = {{ width = 0.0, paint = \"none\" }} }}\n"
        )
    };
    let bar = egui::Rect::from_min_size(egui::pos2(20.0, 20.0), egui::vec2(200.0, 32.0));
    for (rules, whole) in [
        (rule("", "#00ff00") + &rule("\"disabled\"", "#ff00fe"), true),
        (rule("", "#ff00fe"), false),
    ] {
        let patch = format!("[colors]\ndisabled_opacity = 0.5\n{rules}");
        let (ctx, out, _) = third(&patch, Direction::Ltr, |ui| {
            ui.add_enabled_ui(false, |ui| tab::bar_line(ui, bar, None));
        })?;
        let picture = Picture::of(&ctx, out.shapes);
        let line = picture.at(egui::Color32::WHITE, egui::pos2(100.5, 51.0));
        assert_eq!(line == MARKED, whole, "{line:?}");
    }
    Ok(())
}

/// The box behind a pop-up button's chevron (macOS's, 16 square): in the middle of the button's
/// height, the chevron in its middle, at the left from right to left; an editable drop-down has
/// it too. Where the theme states none of it the chevron has no box.
#[test]
fn a_drop_downs_chevron_stands_in_its_box() -> Result<(), String> {
    let patch = "[[widgets.combo_box.rules]]\nstates = []\narrow_button.fill = \"#ff00fe\"\n\
                 arrow_button.min_size = [16.0, 16.0]\n";
    for direction in [Direction::Ltr, Direction::Rtl] {
        let combo = |ui: &mut egui::Ui| {
            let combo = ComboBox::from_id_salt("list").width(150.0);
            combo.selected_text("Row").show_ui(ui, |_| ()).response
        };
        let (_, out, response) = third(patch, direction, combo)?;
        let areas = marked(&out);
        let [area] = areas.as_slice() else {
            return Err(format!("{direction:?}: {areas:?}"));
        };
        let field = response.rect;
        assert!(
            near(area.width(), 16.0) && near(area.height(), 16.0),
            "{area:?}"
        );
        assert!(
            near(area.center().y, field.center().y),
            "{area:?} in {field:?}"
        );
        let leading = area.center().x < field.center().x;
        assert_eq!(
            leading,
            direction == Direction::Rtl,
            "{area:?} in {field:?}"
        );
        let parts = Parts::of(&response).ok_or("no parts")?;
        let arrow = parts.get("arrow").ok_or("no arrow")?;
        assert!(
            (arrow.center() - area.center()).length() < 1.0,
            "{arrow:?} in {area:?}"
        );
        let (_, _, silent) = third("", direction, combo)?;
        let parts = Parts::of(&silent).ok_or("no parts")?;
        assert_eq!(parts.get("arrow_button"), None, "{direction:?}");
    }
    let edit = |ui: &mut egui::Ui| {
        let combo = ComboBox::from_id_salt("edit").width(150.0);
        let _ = combo.show_editable(ui, &mut "Row".to_owned(), 2, |i| format!("Row {i}"));
    };
    let (_, out, ()) = third(patch, Direction::Ltr, edit)?;
    assert_eq!(marked(&out).len(), 1, "an editable one's");
    Ok(())
}

/// A pop-up button's own chevron and an expander's own arrow, here an upright line across most of
/// their squares, are drawn in place of `marks.arrow`, which is wider than high. macos-tahoe's own
/// two shapes are taken from it where `marks.arrow` is to be seen.
#[test]
fn a_widgets_own_arrow_is_drawn_in_place_of_the_themes() -> Result<(), String> {
    let line = "{ lines = [[[0.5, 0.1], [0.5, 0.9]]], round = false }";
    let wide =
        "[marks]\narrow = { lines = [[[0.2, 0.4], [0.5, 0.6], [0.8, 0.4]]], round = false }\n";
    type Shown = fn(&mut egui::Ui) -> egui::Response;
    let upright = |patch: &str, add: Shown| -> Result<bool, String> {
        let mut theme = patched_theme(Preset::MacosTahoe, patch);
        if patch == wide {
            theme = theme.with_transform(|r| {
                r.combo_box.chevron_shape = None;
                r.expander.arrow_shape = None;
            });
        }
        let (_, out, response) = third_under(&theme, Direction::Ltr, at, add)?;
        let arrow = Parts::of(&response).and_then(|parts| parts.get("arrow"));
        let arrow = arrow.ok_or("no arrow")?;
        let meshes = meshes_in(&out, arrow);
        let [mark] = meshes.as_slice() else {
            return Err(format!("{meshes:?} in {arrow:?}"));
        };
        Ok(mark.height() > mark.width())
    };
    let combo = |ui: &mut egui::Ui| {
        let combo = ComboBox::from_id_salt("list").width(150.0);
        combo.selected_text("Row").show_ui(ui, |_| ()).response
    };
    let expander = |ui: &mut egui::Ui| {
        let expander = Expander::new("Details").default_open(true);
        expander.show(ui, |_| ()).header_response
    };
    let own = format!("{wide}[widgets.combo_box]\nchevron_shape = {line}\n");
    assert!(upright(&own, combo)?, "the pop-up button's");
    assert!(!upright(wide, combo)?, "the theme's in it");
    let own = format!("{wide}[widgets.expander]\narrow_shape = {line}\n");
    assert!(upright(&own, expander)?, "the expander's");
    assert!(!upright(wide, expander)?, "the theme's in it");
    Ok(())
}

/// The box round an expander's arrow (WinUI's chevron button, 32 square): its stated size, its
/// margin from the header's edge, the arrow in its middle and the title `arrow_gap` past it; the
/// arrow alone, and no such part, where the theme states no size.
#[test]
fn an_expanders_arrow_stands_in_its_box() -> Result<(), String> {
    let patch = "[widgets.expander]\narrow_side = \"leading\"\narrow_gap = 5.0\n\
                 [[widgets.expander.rules]]\nstates = []\narrow_button.fill = \"#ff00fe\"\n\
                 arrow_button.min_size = [24.0, 20.0]\n\
                 arrow_button.margin = { top = 0.0, right = 0.0, bottom = 0.0, left = 7.0 }\n";
    let add = |ui: &mut egui::Ui| {
        let expander = Expander::new("Details");
        expander.show(ui, |_| ()).header_response
    };
    let (_, out, response) = third(patch, Direction::Ltr, add)?;
    let parts = Parts::of(&response).ok_or("no parts")?;
    let part = |name: &str| parts.get(name).ok_or(format!("no {name}"));
    let (header, button) = (part("header")?, part("arrow_button")?);
    assert_eq!(marked(&out).len(), 1);
    assert_eq!(button.size(), egui::vec2(24.0, 20.0));
    assert!(near(button.left(), header.left() + 7.0), "{button:?}");
    assert!(near(button.center().y, header.center().y), "{button:?}");
    let (arrow, title) = (part("arrow")?, part("title")?);
    assert!((arrow.center() - button.center()).length() < 0.1);
    assert!(near(title.left(), button.right() + 5.0), "{title:?}");
    let unsized_box = patch.replace("arrow_button.min_size = [24.0, 20.0]\n", "");
    let (_, out, response) = third(&unsized_box, Direction::Ltr, add)?;
    let parts = Parts::of(&response).ok_or("no parts")?;
    assert_eq!(parts.get("arrow_button"), None);
    assert_eq!(marked(&out), Vec::new());
    Ok(())
}

/// A dialog's button row has its stated fill: the panel's pixel beside the buttons, the one on the
/// body not, nor the one outside the panel's round corner; without one the panel's shows there.
#[test]
fn a_dialogs_button_row_is_filled() -> Result<(), String> {
    let add = |ui: &mut egui::Ui| {
        let dialog = Dialog::new(egui::Id::unique("dialog")).title("Title");
        let body = |ui: &mut egui::Ui| ui.allocate_space(egui::vec2(300.0, 60.0));
        let shown = dialog.show(ui.ctx(), body, |ui| {
            let _ = buttons(ui, "Yes", "No");
        });
        shown.map(|shown| shown.response.rect)
    };
    let patch = "[widgets.dialog]\nbutton_row.fill = \"#ff00fe\"\n";
    for (patch, filled) in [(patch, true), ("", false)] {
        let (ctx, out, panel) = third(patch, Direction::Ltr, add)?;
        let panel = panel.ok_or("no dialog")?;
        let picture = Picture::of(&ctx, out.shapes);
        let on = |x: f32, y: f32| picture.at(egui::Color32::WHITE, egui::pos2(x, y)) == MARKED;
        let row = on(panel.left() + 4.0, panel.bottom() - 30.0);
        assert_eq!(row, filled, "the row of {panel:?}");
        assert!(!on(panel.center().x, panel.center().y - 20.0), "the body");
        assert!(!on(panel.left() + 0.5, panel.bottom() - 0.5), "the corner");
    }
    Ok(())
}

/// Four segments in one frame, the first chosen, `patch` over macos-tahoe: the marked lines and
/// the segments' places.
fn four(patch: &str) -> Result<(Vec<egui::Rect>, Vec<egui::Rect>), String> {
    let add = |ui: &mut egui::Ui| ui.add(SegmentedControl::new(&mut 0, ["A", "B", "C", "D"]));
    let (_, out, response) = third(patch, Direction::Ltr, add)?;
    let parts = Parts::of(&response).ok_or("no parts")?;
    let places = (0..4).filter_map(|i| parts.get(&format!("segment_{i}")));
    Ok((marked(&out), places.collect()))
}

/// The lines between segments of a stated height (GNOME's 1 x 22, macOS's 12 high): one in the
/// middle of each space, but none beside the chosen segment, where the theme hides it; in one
/// frame, and between boxes of their own 3 apart.
#[test]
fn a_segments_separator_has_its_height_and_hides_beside_the_chosen_one() -> Result<(), String> {
    let lines = "[[widgets.segmented_control.rules]]\nstates = []\n\
                 separator.fill = \"#ff00fe\"\nseparator.min_size = [\"none\", 12.0]\n\
                 [[widgets.segmented_control.rules]]\nstates = [\"selected\"]\n\
                 separator.fill = \"none\"\n";
    let boxes = "[[widgets.segmented_control.rules]]\nstates = []\n\
                 segment.padding = { top = 3.0, right = 6.0, bottom = 3.0, left = 6.0 }\n";
    for (metrics, boxes) in [
        ("separator_width = 1.0\n", ""),
        ("separator_width = 1.0\nsegment_gap = 3.0\n", boxes),
    ] {
        let patch = format!("[widgets.segmented_control]\n{metrics}{boxes}{lines}");
        let (found, segments) = four(&patch)?;
        assert_eq!(found.len(), 2, "{metrics}: {found:?}");
        let pairs = segments.iter().zip(segments.iter().skip(1)).skip(1);
        for (line, (a, b)) in found.iter().zip(pairs) {
            assert!(
                near(line.width(), 1.0) && near(line.height(), 12.0),
                "{line:?}"
            );
            assert!(near(line.center().x, 0.5 * (a.right() + b.left())));
            assert!(near(line.center().y, a.center().y), "{line:?} by {a:?}");
        }
    }
    Ok(())
}

/// The line along the chosen segment's bottom, 16 x 3 and 1 above its edge, centred across, as a
/// WinUI `SelectorBar`'s; from side to side where the theme states no width; none under another
/// segment.
#[test]
fn a_chosen_segments_indicator_lies_along_its_bottom() -> Result<(), String> {
    for (width, wide) in [("16.0", Some(16.0)), ("\"none\"", None)] {
        let patch = format!(
            "[[widgets.segmented_control.rules]]\nstates = [\"selected\"]\n\
             indicator.fill = \"#ff00fe\"\nindicator.min_size = [{width}, 3.0]\n\
             indicator.margin = {{ top = 0.0, right = 0.0, bottom = 1.0, left = 0.0 }}\n"
        );
        let (found, segments) = four(&patch)?;
        let ([line], Some(first)) = (found.as_slice(), segments.first()) else {
            return Err(format!("{found:?}"));
        };
        assert!(near(line.width(), wide.unwrap_or(first.width())));
        assert!(near(line.height(), 3.0), "{line:?}");
        assert!(near(line.bottom(), first.bottom() - 1.0), "{line:?}");
        assert!(near(line.center().x, first.center().x), "{line:?}");
    }
    Ok(())
}

/// Three tabs, the first selected, as an application lays them, and what `after` draws.
fn three_tabs(
    patch: &str,
    after: impl Fn(&egui::Ui, &[egui::Response]),
) -> Result<(egui::Context, egui::FullOutput, Vec<egui::Rect>), String> {
    let add = |ui: &mut egui::Ui| {
        let row = |ui: &mut egui::Ui| {
            let mut tabs = Vec::new();
            for (i, label) in ["One", "Two", "Three"].into_iter().enumerate() {
                tabs.push(ui.add(egui::Button::new(label).selected(i == 0)));
            }
            after(ui, &tabs);
            tabs.iter().map(|tab| tab.rect).collect::<Vec<_>>()
        };
        ui.native_scope(Role::Tab, RoleVariant::Normal, |ui| {
            ui.horizontal(row).inner
        })
        .inner
    };
    third(patch, Direction::Ltr, add)
}

/// [`tab::separators`] draws WinUI's line between two tabs, 1 wide and 8 in from the tabs' top and
/// bottom, and hides it on both sides of a tab the theme hides it at: of two boundaries the one
/// beside the selected tab has none. A theme that states it no fill draws none.
#[test]
fn a_line_lies_between_two_tabs_but_not_beside_the_selected_one() -> Result<(), String> {
    let patch = |fill: &str| {
        format!(
            "[[widgets.tab.rules]]\nstates = []\n{fill}separator.min_size = [1.0, \"none\"]\n\
             separator.margin = {{ top = 8.0, right = 0.0, bottom = 8.0, left = 0.0 }}\n\
             [[widgets.tab.rules]]\nstates = [\"selected\"]\nseparator.fill = \"none\"\n"
        )
    };
    let draw = |ui: &egui::Ui, tabs: &[egui::Response]| {
        tab::separators(ui, tabs.iter().enumerate().map(|(i, tab)| (tab, i == 0)));
    };
    let (_, out, tabs) = three_tabs(&patch("separator.fill = \"#ff00fe\"\n"), draw)?;
    let lines = marked(&out);
    let ([line], [_, second, third]) = (lines.as_slice(), tabs.as_slice()) else {
        return Err(format!("{lines:?} between {tabs:?}"));
    };
    assert!(near(line.width(), 1.0), "{line:?}");
    assert!(near(line.top(), second.top() + 8.0), "{line:?}");
    assert!(near(line.bottom(), second.bottom() - 8.0), "{line:?}");
    assert!(
        line.left() >= second.right() - 1.51 && line.right() <= third.left() + 0.51,
        "{line:?} between {second:?} and {third:?}"
    );
    let (_, out, _) = three_tabs(&patch(""), draw)?;
    assert_eq!(marked(&out), Vec::new());
    Ok(())
}

/// A line 1 wide is one device pixel wide at 1.25 and two at 1.5, one of 3 four and five,
/// wherever it stands. With each of its edges rounded by itself it was a pixel wider or narrower
/// in some places.
#[test]
fn a_small_part_is_as_wide_wherever_it_stands() -> Result<(), String> {
    use native_theme_egui::native_theme::{Color, Paint, PartStated, PartStyle};
    let mut part = PartStyle::default();
    part.fill = Paint::Solid(Color::BLACK);
    part.stated = PartStated::FILL;
    let ctx = installed(&NtTheme::preset(Preset::MacosTahoe));
    for (scale, width, pixels) in [
        (1.25_f32, 1.0_f32, 1.0_f32),
        (1.5, 1.0, 2.0),
        (1.25, 3.0, 4.0),
        (1.5, 3.0, 5.0),
    ] {
        let mut wrong = Vec::new();
        let _ = pass(&ctx, on_x11(at(0.0), (scale, egui::Pos2::ZERO)), |ui| {
            for step in 0_u8..40 {
                let place = egui::pos2(20.0 + 0.25 * f32::from(step), 20.0);
                let line = egui::Rect::from_min_size(place, egui::vec2(width, 20.0));
                let on = crate::small_parts::Unfaded::of(ui.painter(), None);
                for shape in on.shapes(line, &part, crate::small_parts::Own::default()) {
                    let egui::Shape::Rect(drawn) = shape else {
                        wrong.push((place, None));
                        continue;
                    };
                    let wide = drawn.rect.width() * ui.pixels_per_point();
                    if (wide - pixels).abs() > 1e-3 {
                        wrong.push((place, Some(wide)));
                    }
                }
            }
        });
        if !wrong.is_empty() {
            return Err(format!("{width} at {scale}, want {pixels}: {wrong:?}"));
        }
    }
    Ok(())
}

/// The bar of a selected row of a list and of a table lies before its text, at the left from left
/// to right and at the right from right to left. Without the direction it was at the left in both.
#[cfg(feature = "tables")]
#[test]
fn a_rows_bar_lies_on_the_side_the_text_starts() -> Result<(), String> {
    fn list(ui: &mut egui::Ui) -> egui::Rect {
        let mut text = egui::Rect::NOTHING;
        let list = crate::list::List::new(ui).selected(&[0]);
        let _ = list.show(1, |ui, _| text = ui.label("Row").rect);
        text
    }
    fn table(ui: &mut egui::Ui) -> egui::Rect {
        let mut text = egui::Rect::NOTHING;
        crate::table::Table::new(ui).show(|builder, look| {
            let column = egui_extras::Column::exact(140.0);
            let table = builder
                .column(column)
                .header(look.header_height(), |mut row| {
                    let _ = look.title(&mut row, "Name", None);
                });
            table.body(|mut body| {
                let rows = look.body(&mut body);
                body.row(look.row_height(), |row| {
                    rows.row(row, true, |row| {
                        row.col(|ui| text = ui.label("Row").rect);
                    });
                });
            });
        });
        text
    }
    let patch = "[[widgets.list.rules]]\nstates = [\"selected\"]\n\
                 selection_indicator.fill = \"#ff00fe\"\n\
                 selection_indicator.min_size = [3.0, 16.0]\n";
    type View = fn(&mut egui::Ui) -> egui::Rect;
    for (view, add) in [("list", list as View), ("table", table as View)] {
        for direction in [Direction::Ltr, Direction::Rtl] {
            let (_, out, text) = third(patch, direction, add)?;
            let bars = marked(&out);
            let [bar] = bars.as_slice() else {
                return Err(format!("{view}, {direction:?}: {bars:?}"));
            };
            assert_eq!(
                bar.center().x < text.center().x,
                direction == Direction::Ltr,
                "{view}, {direction:?}: {bar:?} by {text:?}"
            );
        }
    }
    Ok(())
}

/// The bar of a selected row at 1.25 and 1.5 is a whole number of device pixels wide, from a
/// whole one, 4 and 5 for a width of 3, and stays in its row. At its exact place its two edges
/// were half covered.
#[test]
fn a_rows_bar_is_whole_pixels_at_a_fractional_scale() -> Result<(), String> {
    for (widget, add) in [
        ("combo_box", combo_row as Add),
        ("sidebar", side_row as Add),
    ] {
        let patch = format!(
            "[[widgets.{widget}.rules]]\nstates = [\"selected\"]\n\
             selection_indicator.fill = \"#ff00fe\"\n\
             selection_indicator.min_size = [3.0, 16.0]\n"
        );
        for (scale, pixels) in [(1.25_f32, 4.0_f32), (1.5, 5.0)] {
            let input = |time| on_x11(at(time), (scale, egui::Pos2::ZERO));
            let (_, out, row) = third_given(&patch, Direction::Ltr, input, |ui| add(ui, true))?;
            let bars = marked(&out);
            let [bar] = bars.as_slice() else {
                return Err(format!("{widget} at {scale}: {bars:?}"));
            };
            let (left, wide) = (bar.left() * scale, bar.width() * scale);
            assert!((wide - pixels).abs() < 1e-3, "{widget} at {scale}: {wide}");
            assert!((left - left.round()).abs() < 1e-3, "{widget}: from {left}");
            let pixel = 1.0 / scale;
            assert!(row.expand(pixel).contains_rect(*bar), "{bar:?} in {row:?}");
            assert!((bar.center().y - row.center().y).abs() <= pixel, "{bar:?}");
        }
    }
    Ok(())
}

/// From right to left the box round an expander's leading arrow stands at the header's right edge
/// by its right margin, the title before it, and the line between two tabs laid from the right
/// stands where they meet.
#[test]
fn a_box_and_a_tabs_line_are_mirrored() -> Result<(), String> {
    let patch = "[widgets.expander]\narrow_side = \"leading\"\narrow_gap = 5.0\n\
                 [[widgets.expander.rules]]\nstates = []\narrow_button.fill = \"#ff00fe\"\n\
                 arrow_button.min_size = [24.0, 20.0]\n\
                 arrow_button.margin = { top = 0.0, right = 7.0, bottom = 0.0, left = 0.0 }\n";
    let add = |ui: &mut egui::Ui| {
        let expander = Expander::new("Details");
        expander.show(ui, |_| ()).header_response
    };
    let (_, out, response) = third(patch, Direction::Rtl, add)?;
    let parts = Parts::of(&response).ok_or("no parts")?;
    let part = |name: &str| parts.get(name).ok_or(format!("no {name}"));
    let (header, button) = (part("header")?, part("arrow_button")?);
    assert_eq!(marked(&out).len(), 1);
    assert!(near(button.right(), header.right() - 7.0), "{button:?}");
    let title = part("title")?;
    assert!(near(title.right(), button.left() - 5.0), "{title:?}");

    let patch = "[[widgets.tab.rules]]\nstates = []\nseparator.fill = \"#ff00fe\"\n\
                 separator.min_size = [1.0, 10.0]\n";
    let add = |ui: &mut egui::Ui| {
        let from_right = egui::Layout::right_to_left(egui::Align::Center);
        let row = |ui: &mut egui::Ui| {
            let tabs = ["One", "Two"].map(|label| ui.add(egui::Button::new(label)));
            tab::separators(ui, tabs.iter().map(|tab| (tab, false)));
            tabs.map(|tab| tab.rect)
        };
        ui.native_scope(Role::Tab, RoleVariant::Normal, |ui| {
            ui.horizontal(|ui| ui.with_layout(from_right, row).inner)
                .inner
        })
        .inner
    };
    let (_, out, [first, second]) = third(patch, Direction::Rtl, add)?;
    assert!(
        second.right() <= first.left() + 0.51,
        "{first:?} {second:?}"
    );
    let lines = marked(&out);
    let [line] = lines.as_slice() else {
        return Err(format!("{lines:?}"));
    };
    assert!(
        line.left() >= second.right() - 0.51 && line.right() <= first.left() + 1.51,
        "{line:?} between {second:?} and {first:?}"
    );
    Ok(())
}

/// A rule for a hovered, a pressed or a disabled segment hides the lines at that segment: both of
/// its own, the third staying, and every one of a disabled control. Asked at rest alone the three
/// were always drawn.
#[test]
fn a_segments_separator_hides_beside_a_hovered_a_pressed_and_a_disabled_one() -> Result<(), String>
{
    for (state, held, enabled, left) in [
        ("hover", false, true, 1),
        ("pressed", false, true, 3),
        ("pressed", true, true, 1),
        ("disabled", false, false, 0),
        ("disabled", false, true, 3),
    ] {
        let patch = format!(
            "[widgets.segmented_control]\ndisabled_opacity = 1.0\nseparator_width = 1.0\n\
             [[widgets.segmented_control.rules]]\nstates = []\n\
             separator.fill = \"#ff00fe\"\nseparator.min_size = [\"none\", 12.0]\n\
             [[widgets.segmented_control.rules]]\nstates = [\"{state}\"]\n\
             separator.fill = \"none\"\n"
        );
        let ctx = installed(&patched_theme(Preset::MacosTahoe, &patch));
        let shown = |input: egui::RawInput| {
            response(&ctx, input, |ui| {
                let mut chosen = 0;
                let control = SegmentedControl::new(&mut chosen, ["A", "B", "C", "D"]);
                ui.add_enabled(enabled, control)
            })
        };
        let _ = shown(at(0.0));
        let (_, control) = shown(at(1.0));
        let parts = Parts::of(&control).ok_or("no parts")?;
        let third = parts.get("segment_2").ok_or("no segment")?;
        let mut over = at(2.0);
        over.events = vec![egui::Event::PointerMoved(third.center())];
        let _ = shown(over);
        if held {
            let mut press = at(3.0);
            press.events = pointer(third.center(), true).events;
            let _ = shown(press);
        }
        let (out, _) = shown(at(4.0));
        let lines = marked(&out);
        assert_eq!(lines.len(), left, "{state}, held {held}: {lines:?}");
        if let [line] = lines.as_slice() {
            assert!(
                line.center().x < third.left() - 2.0,
                "{line:?} by {third:?}"
            );
        }
    }
    Ok(())
}

/// [`tab::bar_line`] draws the bar's rule along its bottom, open under the selected tab, whose box
/// reaches over it; whole where no tab is given.
#[test]
fn a_bars_rule_is_open_under_the_selected_tab() -> Result<(), String> {
    let patch = "[[widgets.tab.rules]]\nstates = []\nbar.stroke = { \
                 top = { width = 0.0, paint = \"none\" }, \
                 right = { width = 0.0, paint = \"none\" }, \
                 bottom = { width = 2.0, paint = \"#ff00fe\" }, \
                 left = { width = 0.0, paint = \"none\" } }\n";
    for (open, under) in [(true, false), (false, true)] {
        let bar = egui::Rect::from_min_size(egui::pos2(20.0, 20.0), egui::vec2(200.0, 32.0));
        let tab = egui::Rect::from_min_max(egui::pos2(60.0, 24.0), egui::pos2(120.0, 52.0));
        let add = |ui: &mut egui::Ui| tab::bar_line(ui, bar, open.then_some(tab));
        let (ctx, out, ()) = third(patch, Direction::Ltr, add)?;
        let picture = Picture::of(&ctx, out.shapes);
        let on = |x: f32| picture.at(egui::Color32::WHITE, egui::pos2(x, 51.0)) == MARKED;
        assert!(on(40.5) && on(160.5), "beside the tab");
        assert_eq!(on(90.5), under, "under it");
    }
    Ok(())
}
