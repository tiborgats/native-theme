//! Demo helpers: each applies one seam and records the instance it drew (spec §10.4).

use std::borrow::Cow;

use native_theme::Color;
use native_theme::icons::{
    AnimatedIcon, FreedesktopLoader, IconColors, IconProvider, IconRole, IconSet,
    load_icon_indicator_with_scheme,
};
use native_theme_egui::{
    NativeThemeUiExt as _, Note, Role, RoleVariant, Surface, ThemeAtlas, icons, menu_bar_modifier,
    role_modifier,
};
use native_theme_egui_widgets::tab::{drawn_box, label_on_row};
use native_theme_showcase_support::DIALOG_PADDING_PX;
use native_theme_showcase_support::status::DrawnFamily;
use native_theme_showcase_support::values::StatedFont;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Seam {
    Base,
    Role(Role, RoleVariant),
    Surface(Surface),
}

/// What one drawn instance says about itself; the rows come from the manifest (`info.rs`).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct InstanceInfo {
    /// The widget's kind, e.g. "Button", "TextEdit (password)".
    pub kind: &'static str,
    pub seams: Vec<Seam>,
    /// What egui draws here unthemed, where no leaf states it (an unstated leaf, a Ghost
    /// button's resting fill): the lines Widget Info shows under *Not themeable* (R11), each
    /// what it is about and what is drawn.
    pub not_themeable: Vec<(&'static str, String)>,
    /// The element of `docs/showcase-elements.toml` the instance is, which Widget Info shows.
    pub element: Option<String>,
    /// A toolbar's button of a label alone drawn as a push button ([`text_tool_pushed`]): Widget
    /// Info routes its homes as the push button's (`info::pushed_tool_how`).
    pub pushed: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct Record {
    pub id: egui::Id,
    pub rect: egui::Rect,
    pub layer: egui::LayerId,
    pub info: InstanceInfo,
    /// One of §10.4's 21 container types, or a chrome panel.
    #[cfg(test)]
    pub container: bool,
    /// The instance's whole rectangle (`Response::rect`), where `rect` is the part its clip
    /// leaves ([`visible_part`]): a cell cut short by its view's edge has a whole rectangle past
    /// it.
    #[cfg(test)]
    pub whole: egui::Rect,
    /// `Response::contains_pointer` (`egui/src/response.rs:333`) when recorded.
    pub contains_pointer: bool,
    /// Whether Widget Info may show it: every instance but a layout box (`Registry::untarget`).
    pub target: bool,
}

/// The part of a widget its clip leaves, from `Response::interact_rect`, which egui takes as the
/// clip's `Rect::intersect` with the widget's rectangle (egui 0.38.0 `src/ui.rs`, `Ui::interact`)
/// and so leaves inside out, of a negative height or width, where the widget lies wholly outside
/// its clip (a row scrolled out of view): there no part is left, a rectangle of no height or no
/// width at the corner `interact_rect` starts from.
pub(crate) fn visible_part(interact_rect: egui::Rect) -> egui::Rect {
    egui::Rect::from_min_max(interact_rect.min, interact_rect.min.max(interact_rect.max))
}

/// The instance Widget Info shows.
#[derive(Clone, Debug)]
pub(crate) struct Shown {
    pub id: egui::Id,
    pub info: InstanceInfo,
}

/// The pass's registrations; live for one pass.
#[derive(Default)]
pub(crate) struct Registry {
    records: Vec<Record>,
    /// The rectangle of each element of `docs/showcase-elements.toml` this pass draws, by id, in
    /// window-content coordinates (logical pixels): what `--dump-layout` writes.
    places: std::collections::BTreeMap<String, egui::Rect>,
    /// What Widget Info shows.
    shown: Option<Shown>,
    /// The candidate and the `InputState::time` it was first chosen at.
    pending: Option<(egui::Id, f64)>,
    /// The page changed or a theme was installed since the last `end_pass`.
    screen_changed: bool,
    /// Ids recorded twice in one pass (§13.2 `no_id_is_recorded_twice`).
    #[cfg(test)]
    pub recorded_twice: std::collections::BTreeSet<String>,
    /// Kinds `base` recorded on a `Ui` whose style is not the base style: a widget inside a
    /// role's body, whose info would name rows it is not painted with.
    #[cfg(test)]
    pub base_off_base: std::collections::BTreeSet<&'static str>,
    /// The `Ui` each Basic group was laid out in this pass, by the group's index in reading
    /// order: where a group ends, which its last control need not show.
    #[cfg(test)]
    pub basic_groups: Vec<(usize, egui::Rect)>,
}

impl Registry {
    pub(crate) fn begin_pass(&mut self) {
        self.records.clear();
        self.places.clear();
        #[cfg(test)]
        self.basic_groups.clear();
    }

    /// Where the element `id` of `docs/showcase-elements.toml` is this pass: `rect` in the
    /// coordinates of `ui`'s layer, taken to the window's.
    pub(crate) fn place(&mut self, ui: &egui::Ui, id: &str, rect: egui::Rect) {
        self.place_on(ui.ctx(), ui.layer_id(), id, rect);
    }

    /// `place` for a rectangle of `layer`.
    pub(crate) fn place_on(
        &mut self,
        ctx: &egui::Context,
        layer: egui::LayerId,
        id: &str,
        rect: egui::Rect,
    ) {
        let rect = ctx
            .layer_transform_to_global(layer)
            .map_or(rect, |t| t.mul_rect(rect));
        self.places.insert(id.to_string(), rect);
    }

    /// The elements placed this pass.
    pub(crate) fn places(&self) -> &std::collections::BTreeMap<String, egui::Rect> {
        &self.places
    }

    /// The instance `response` answers for is the element `id`: Widget Info shows the element's
    /// rows when it is hovered, and the element is placed where the instance is drawn.
    pub(crate) fn tag(&mut self, id: &str, response: &egui::Response) {
        self.name(id, response);
        self.place_on(&response.ctx, response.layer_id, id, response.rect);
    }

    /// The instance `response` answers for is the element `id`, placed elsewhere: Widget Info
    /// shows the element's rows when it is hovered.
    pub(crate) fn name(&mut self, id: &str, response: &egui::Response) {
        if let Some(record) = self.records.iter_mut().rev().find(|r| r.id == response.id) {
            record.info.element = Some(id.to_string());
        }
    }

    /// The instance `response` answers for is a layout box, not a Widget Info target: hovering
    /// the empty room it holds keeps what Widget Info shows, as the other two showcases do.
    pub(crate) fn untarget(&mut self, response: &egui::Response) {
        if let Some(record) = self.records.iter_mut().rev().find(|r| r.id == response.id) {
            record.target = false;
        }
    }
    pub(crate) fn record(
        &mut self,
        response: &egui::Response,
        info: InstanceInfo,
        _container: bool,
    ) {
        #[cfg(test)]
        if self.records.iter().any(|r| r.id == response.id) {
            self.recorded_twice.insert(format!("{:?}", response.id));
        }
        self.records.push(Record {
            id: response.id,
            rect: visible_part(response.interact_rect),
            layer: response.layer_id,
            info,
            #[cfg(test)]
            container: _container,
            #[cfg(test)]
            whole: response.rect,
            contains_pointer: response.contains_pointer(),
            target: true,
        });
    }
    #[cfg(test)]
    pub(crate) fn records(&self) -> &[Record] {
        &self.records
    }

    /// The active page changed or a theme was installed: what is shown stays only if the next pass draws it again.
    pub(crate) fn screen_changed(&mut self) {
        self.screen_changed = true;
    }

    pub(crate) fn shown(&self) -> Option<&Shown> {
        self.shown.as_ref()
    }

    /// At the end of `ui`: choose, settle, show.
    pub(crate) fn end_pass(&mut self, ctx: &egui::Context, hold: Option<egui::Rect>) {
        let (now, pointer) = ctx.input(|i| (i.time, i.pointer.latest_pos()));
        if std::mem::take(&mut self.screen_changed)
            && self
                .shown
                .as_ref()
                .is_some_and(|s| !self.records.iter().any(|r| r.id == s.id))
        {
            self.shown = None;
            self.pending = None;
        }
        if pointer.zip(hold).is_some_and(|(p, hold)| hold.contains(p)) {
            self.pending = None;
            return;
        }
        // Smallest global area among the records containing the pointer; a tie goes to the first recorded.
        let choice = self
            .records
            .iter()
            .filter(|r| r.contains_pointer && r.target)
            .map(|r| {
                let rect = ctx
                    .layer_transform_to_global(r.layer)
                    .map_or(r.rect, |t| t.mul_rect(r.rect));
                (rect.area(), r)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, r)| r);
        let Some(choice) = choice else {
            self.pending = None;
            return;
        };
        if self.shown.as_ref().is_some_and(|s| s.id == choice.id) {
            self.pending = None;
            return;
        }
        let settle = crate::INFO_SETTLE.as_secs_f64();
        match self.pending {
            Some((id, since)) if id == choice.id => {
                let elapsed = now - since;
                if elapsed >= settle {
                    self.shown = Some(Shown {
                        id: choice.id,
                        info: choice.info.clone(),
                    });
                    self.pending = None;
                } else {
                    let left = std::time::Duration::try_from_secs_f64(settle - elapsed)
                        .unwrap_or(crate::INFO_SETTLE);
                    ctx.request_repaint_after(left);
                }
            }
            _ => {
                self.pending = Some((choice.id, now));
                ctx.request_repaint_after(crate::INFO_SETTLE);
            }
        }
    }
    /// Add a *Not themeable* line to the last record.
    pub(crate) fn amend_last(&mut self, f: impl FnOnce(&mut InstanceInfo)) {
        if let Some(last) = self.records.last_mut() {
            f(&mut last.info);
        }
    }
    /// Add the *Not themeable* line `what`: `note` to the last record.
    pub(crate) fn note_last(&mut self, what: &'static str, note: &str) {
        self.amend_last(|i| i.not_themeable.push((what, note.to_string())));
    }
    /// Add a *Not themeable* line `what` to the last record for each of the atlas's `notes`, in
    /// prose ([`note_text`]).
    pub(crate) fn notes_last(&mut self, what: &'static str, notes: &[native_theme_egui::Note]) {
        for note in notes {
            self.note_last(what, &note_text(note));
        }
    }
    /// Add a *Not themeable* line to every record this pass names the element `id`: a chrome
    /// element is its panel and the row inside it, and Widget Info shows either.
    pub(crate) fn note_element(&mut self, id: &str, what: &'static str, note: &str) {
        for record in self
            .records
            .iter_mut()
            .filter(|r| r.info.element.as_deref() == Some(id))
        {
            record.info.not_themeable.push((what, note.to_string()));
        }
    }
    /// Add each of `notes`, the notes [`flat`] returned, to the last record, and
    /// [`FLAT_FOCUS_NOTE`].
    pub(crate) fn flat_last(&mut self, notes: &[native_theme_egui::Note]) {
        self.notes_last("flat button", notes);
        self.note_last(FLAT_FOCUS_NOTE.0, FLAT_FOCUS_NOTE.1);
    }
    /// Note on the last record that it is a button drawn in a `ghost` scope.
    pub(crate) fn ghost_last(&mut self) {
        self.amend_last(|i| {
            i.not_themeable
                .push((GHOST_NOTE.0, GHOST_NOTE.1.to_string()));
        });
    }
    /// Note on the last record, a toolbar button ([`toolbar_button`]), how it is drawn at
    /// rest: where `filled`, its border transparent and its fill the theme's
    /// ([`TOOL_REST_NOTE`]); else a Ghost button ([`Self::ghost_last`]).
    pub(crate) fn tool_rest_last(&mut self, filled: bool) {
        if filled {
            self.note_last(TOOL_REST_NOTE.0, TOOL_REST_NOTE.1);
        } else {
            self.ghost_last();
        }
    }
    /// Note on the last record, a toolbar's button of a label alone drawn as a push button
    /// ([`text_tool_pushed`]), what is drawn: the push button's scope, `Role::Button` in
    /// `variant`, which the widgets crate's tool button opens for it, its homes routed as the
    /// push button's ([`InstanceInfo::pushed`]), and [`PUSHED_TOOL_NOTE`].
    pub(crate) fn pushed_tool_last(&mut self, variant: RoleVariant) {
        self.amend_last(|i| {
            i.seams = vec![Seam::Role(Role::Button, variant)];
            i.pushed = true;
            i.not_themeable
                .push((PUSHED_TOOL_NOTE.0, PUSHED_TOOL_NOTE.1.to_string()));
        });
    }
}

/// `note`, a note of the atlas, as a line of prose naming the value's home or the family, as
/// `Note`'s own documentation describes each kind; a kind newer than this showcase in its
/// `Debug` form.
pub(crate) fn note_text(note: &native_theme_egui::Note) -> String {
    use native_theme_egui::Note;
    match note {
        Note::ValueSanitised { path, .. } => {
            format!(
                "{path}: not a finite value, or a text size not a positive one, replaced by the \
                 documented fallback"
            )
        }
        Note::ValueSaturated { path, .. } => {
            format!("{path}: a length past epaint's i8 bound, saturated")
        }
        Note::FontFamilyUnavailable {
            family, substitute, ..
        } => match substitute {
            Some(substitute) => {
                format!("the font family {family} is not available, drawn in {substitute}")
            }
            None => format!("the font family {family} is not available, drawn in egui's own face"),
        },
        Note::FontWeightAxisUnsupported { family, .. } => {
            format!("the face of {family} has no weight axis, drawn at its own weight")
        }
        Note::TransparentFill { path, .. } => {
            format!("{path}: a fill of alpha 0, so no background is painted in that state")
        }
        Note::FontDataInvalid { family, .. } => format!(
            "a face registered as {family} failed to load, the next face in its chain drawn"
        ),
        Note::Unmapped { path, .. } => {
            format!("{path}: stated in a form egui cannot draw")
        }
        Note::FramePathShared { parts: [a, b], .. } => format!(
            "{a} and {b}: frames written alike, line and fill, on different paths, so below \
             scale 1 such a frame keeps egui's place"
        ),
        Note::Unread { path, .. } if path.starts_with("menu_bar.") => {
            format!("{path}: not stated, so the menu bar's titles take the menu rows' text")
        }
        Note::Unread { path, .. } => {
            format!("{path}: not read, so the mnemonic lines are laid as under KDE's light hinting")
        }
        _ => format!("{note:?}"),
    }
}

/// What a flat button notes under *Not themeable*: egui draws a focused button, push or flat,
/// in its one `active` entry, the pressed look (egui 0.37.0 `src/widget_style/mod.rs:212-222`,
/// `Response::widget_state`); a push button's is `mapping.toml`'s note on
/// `button.body(FOCUS_VISIBLE).stroke.color`.
pub(crate) const FLAT_FOCUS_NOTE: (&str, &str) = (
    "focused",
    "in the pressed look, button.body(PRESSED; variant=Flat) where stated, outlined as focused: egui draws a focused button in its one active entry (egui-0.37.0 src/widget_style/mod.rs:212-222)",
);

/// What a button drawn in a `ghost` scope notes under *Not themeable*.
pub(crate) const GHOST_NOTE: (&str, &str) = (
    "fill and border at rest",
    "transparent, the border's width kept: a Ghost button, as gpui-component's (gpui-component 0.9.1 src/button/button.rs:1027, :1117)",
);

/// What a toolbar button the theme fills at rest is drawn in at rest, beside its fill.
pub(crate) const TOOL_REST_NOTE: (&str, &str) = (
    "border at rest",
    "transparent, the border's width kept, as a Ghost button's; its fill toolbar.button(NONE).fill, which the theme states",
);

/// Make the rest of `ui` Ghost: the resting entry's fill and border colour transparent, the
/// border's width kept, so a button in it is transparent at rest, as gpui-component's ghost
/// button is (gpui-component 0.9.1 `src/button/button.rs:1027`, `bg_color`'s `Ghost` arm, and
/// `:1117`, `border_color`'s), and filled and bordered hovered and pressed
/// as its role states. It keeps its full frame, and so its size, in every state, as
/// `Button::frame_when_inactive(false)` does since egui 0.37, which hides a resting
/// button's fill and stroke and keeps its margin (egui 0.38.0 `widgets/button.rs`,
/// `Button::frame_when_inactive`; `theme/default_style.rs`, `StyleProvider<ButtonStyle>`, the
/// frame of `Button::CLASS_HIDE_FRAME_WHEN_INACTIVE` at rest made invisible). Each button drawn in
/// it is noted with `Registry::ghost_last` where it is recorded.
pub(crate) fn ghost(ui: &mut egui::Ui) {
    let rest = &mut ui.style_mut().visuals.widgets.inactive;
    rest.weak_bg_fill = egui::Color32::TRANSPARENT;
    rest.bg_stroke.color = egui::Color32::TRANSPARENT;
}

/// Make the rest of `ui` a flat button's, for a `Button::frame_when_inactive(false)` drawn in it,
/// unframed at rest: the installed 0.8.0 theme's flat button laid over the scope
/// (`native_theme_egui::flat_button`, in the scheme egui draws), `button.body(<state>; variant=Flat)` under
/// the pointer and pressed or focused where a rule states it for the state, else egui's own
/// (0.8.0 spec §10, rule 0). Returns the notes on the values it wrote otherwise than stated;
/// without a 0.8.0 theme, the scope's own and no note.
pub(crate) fn flat(ui: &mut egui::Ui) -> Vec<native_theme_egui::Note> {
    let scheme = ui.ctx().theme();
    let mut visuals = ui.visuals().clone();
    match value(ui, |r| {
        native_theme_egui::flat_button(r, scheme, &mut visuals)
    }) {
        Some(notes) => {
            *ui.visuals_mut() = visuals;
            notes
        }
        None => Vec::new(),
    }
}

/// The pen a rule of the installed 0.8.0 theme states for `part` in its state (its stroke, the
/// `from_state` bit set), one stroke of one colour; none where its width is not positive;
/// `None` where no rule states one, or in a form egui cannot draw (`native_theme_egui::stroke_width_of`,
/// `native_theme_egui::state_stroke_color_of`).
#[cfg(test)]
pub(crate) fn state_pen(part: &native_theme::PartStyle) -> Option<egui::Stroke> {
    if !part.from_state.contains(native_theme::PartStated::STROKE) {
        return None;
    }
    stated_pen(part)
}

/// The pen the installed 0.8.0 theme states for `part` (its stroke, by any rule), one stroke of
/// one colour; none where its width is not positive; `None` where it states none, or in a form
/// egui cannot draw (`native_theme_egui::stroke_width_of`, `native_theme_egui::stroke_color_of`).
pub(crate) fn stated_pen(part: &native_theme::PartStyle) -> Option<egui::Stroke> {
    match (
        native_theme_egui::stroke_width_of(part),
        native_theme_egui::stroke_color_of(part),
    ) {
        (Some(width), _) if width <= 0.0 => Some(egui::Stroke::NONE),
        (Some(width), Some(colour)) => Some(egui::Stroke::new(width, colour)),
        _ => None,
    }
}

/// The sides of `padding`, top, right, bottom and left (`native_theme_egui::padding_of`'s order), the theme
/// leaves unstated, joined by ", " in that order as a *Not themeable* line names them; `None`
/// where it states all four.
pub(crate) fn unstated_sides(padding: [Option<f32>; 4]) -> Option<String> {
    let sides: Vec<&str> = ["top", "right", "bottom", "left"]
        .into_iter()
        .zip(padding)
        .filter(|(_, stated)| stated.is_none())
        .map(|(side, _)| side)
        .collect();
    (!sides.is_empty()).then(|| sides.join(", "))
}

/// The window's tools area (datums-decision §14.4) of the top of `window`, under the menu bar
/// and the top tool bars `menu_bar` and `tool_bars` high (`None` where the window shows none),
/// at `pixels_per_point`: the block, `window.tools_area`'s fill on the logical rows 0 to F, and
/// the line, its stroke's bottom side on row F on the device rows
/// `ToolsAreaPlacement::line_device_rows` states, K721's rule R at a scale it leaves unstated, F
/// `ToolsAreaPlacement::foot_row`'s (with neither bar no block and the line on row 0, K951, two
/// device rows at 2, K950).
/// `None` where the theme states no `tools_area_placement` `QtMainWindow`: nothing is drawn, the
/// toolkit's own window background (kde-breeze states it alone, K950).
pub(crate) fn tools_area_shapes(
    r: &native_theme::ResolvedTheme,
    window: egui::Rect,
    (menu_bar, tool_bars): (Option<f32>, Option<f32>),
    pixels_per_point: f32,
) -> Option<(Option<egui::Shape>, Option<egui::Shape>)> {
    use native_theme::{ToolsAreaPlacement, WindowState};
    let placement = r
        .window
        .tools_area_placement
        .filter(|p| *p == ToolsAreaPlacement::QtMainWindow)?;
    let part = r.window.tools_area(WindowState::default());
    let foot = placement.foot_row(menu_bar, tool_bars);
    let across = window.x_range();
    let fill = native_theme_egui::fill_of(&part, "window.tools_area(normal).fill")
        .ok()
        .flatten();
    let block = foot.zip(fill).map(|(foot, fill)| {
        let rows = egui::Rangef::new(window.top(), window.top() + foot + 1.0);
        egui::Shape::rect_filled(egui::Rect::from_x_y_ranges(across, rows), 0.0, fill)
    });
    // with neither bar, the window's first row (K951)
    let row = match foot {
        Some(foot) => window.top() + foot,
        None => window.top(),
    };
    let [_, _, bottom, _] = native_theme_egui::edge_strokes_of(&part);
    let line = bottom.map(|line| {
        let s = native_theme_egui::pixels::device_scale(pixels_per_point);
        // the device rows the model states at the scales measured (K950, K951, K1016: on row 0
        // rows 0 and 1 at 2), counted from the window's top; elsewhere K721's rule R: the
        // device rows whose centre lies in (s (y0 − 1/2), s (y1 − 1/2)], the line from logical
        // y0 to y1, y0 and its width
        let (first, past) = match placement.line_device_rows(foot, pixels_per_point) {
            Some([first, last]) => {
                let top = s * f64::from(window.top());
                (top + f64::from(first), top + f64::from(last) + 1.0)
            }
            None => {
                let y0 = f64::from(row);
                let y1 = y0 + f64::from(line.width);
                (
                    (s * (y0 - 0.5) - 0.5).floor() + 1.0,
                    (s * (y1 - 0.5) - 0.5).floor() + 1.0,
                )
            }
        };
        let logical = |device: f64| (device / s) as f32;
        let rows = egui::Rangef::new(logical(first), logical(past));
        egui::Shape::rect_filled(egui::Rect::from_x_y_ranges(across, rows), 0.0, line.color)
    });
    Some((block, line))
}

/// The widths of the lines a bar's frame draws side by side inside its margin, top, right,
/// bottom and left, as the connector lays a toolbar's or a status bar's (its frame's margin
/// grown by each, the install plugin drawing them): a stroke stated per side that
/// `Stroke::prevailing` does not reduce, every corner between two sides whose lines differ
/// square, and not a line on the `facing` side alone (top 0, right 1, bottom 2, left 3), which
/// the panel's separator draws. `None` on a side with no such line, and on every side where
/// the frame draws none.
pub(crate) fn bar_side_lines(part: &native_theme::PartStyle, facing: usize) -> [Option<f32>; 4] {
    let none = [None; 4];
    let stated = part.stated.contains(native_theme::PartStated::STROKE);
    if !stated || !matches!(part.stroke.prevailing(), native_theme::Stroke::Complex(_)) {
        return none;
    }
    let sides = native_theme_egui::edge_strokes_of(part);
    let drawn: Vec<usize> = (0..4)
        .zip(sides)
        .filter_map(|(at, side)| side.map(|_| at))
        .collect();
    if drawn.is_empty() || drawn == [facing] {
        return none;
    }
    let Some([tl, tr, br, bl]) = native_theme_egui::corners_of(part) else {
        return none;
    };
    let [top, right, bottom, left] = sides;
    let square = |a: Option<egui::Stroke>, b: Option<egui::Stroke>, r: f32| a == b || r == 0.0;
    let squares = square(top, left, tl)
        && square(top, right, tr)
        && square(bottom, right, br)
        && square(bottom, left, bl);
    if !squares {
        return none;
    }
    sides.map(|side| side.map(|s| s.width))
}

/// `fill` with each side's line of `lines` added, where it has one: a fallback padding inside
/// the lines a bar's frame draws ([`bar_side_lines`]).
pub(crate) fn inside_lines(fill: [f32; 4], lines: [Option<f32>; 4]) -> [f32; 4] {
    let mut out = fill;
    for (side, line) in out.iter_mut().zip(lines) {
        if let Some(line) = line {
            *side += line;
        }
    }
    out
}

/// `margin` with each side `padding` (top, right, bottom, left) leaves unstated set to that
/// side of `fill`, as `convert::to_margin` sets a frame's margin, and each stated side as it
/// is: a frame whose stated sides its surface already pads by takes a fallback on the others.
pub(crate) fn pad_unstated(
    margin: egui::Margin,
    padding: [Option<f32>; 4],
    fill: [f32; 4],
) -> egui::Margin {
    let [top, right, bottom, left] = padding;
    let [fill_top, fill_right, fill_bottom, fill_left] = fill;
    let side = |stated: Option<f32>, fill: f32| stated.is_none().then_some(fill);
    native_theme_egui::convert::to_margin(
        margin,
        [
            side(top, fill_top),
            side(right, fill_right),
            side(bottom, fill_bottom),
            side(left, fill_left),
        ],
    )
}

pub(crate) fn info(kind: &'static str, seams: Vec<Seam>) -> InstanceInfo {
    InstanceInfo {
        kind,
        seams,
        not_themeable: Vec::new(),
        element: None,
        pushed: false,
    }
}

/// A widget inside `ui.native_scope(role, variant, ..)`: the closure adds it and
/// returns its `Response`, which is recorded with the role seam; a menu row's or an expander
/// header's least height grown above a text scale of 1 ([`grow_rows`]).
pub(crate) fn scoped(
    reg: &mut Registry,
    ui: &mut egui::Ui,
    role: Role,
    variant: RoleVariant,
    kind: &'static str,
    add: impl FnOnce(&mut egui::Ui) -> egui::Response,
) -> egui::Response {
    // in a wrapping row, wrapped before by the box the scope takes ([`in_row`]), a button's
    // margin round its frame with it
    let wrap = ui.next_auto_id().with("showcase wrap");
    let shown = in_row(ui, wrap, |ui| {
        ui.native_scope(role, variant, |ui| {
            grow_rows(ui, role);
            add(ui)
        })
    });
    let response = shown.inner;
    reg.record(
        &response,
        info(kind, vec![Seam::Role(role, variant)]),
        false,
    );
    response
}

/// `add`, an item added through a scope of its own, laid at the cursor: in a wrapping row
/// (`Ui::horizontal_wrapped`, or right to left with `main_wrap`), after [`wrap_before`] for the
/// key `id`, in the row's whole width from the cursor, mirrored right to left, the room
/// `Ui::available_size` gives there (`egui/src/layout.rs`, `Layout::available_size`) and egui's
/// own button measures its label in, so a label is wrapped to the row, never to what the line
/// leaves (`native_theme_egui_widgets::row_room`, the room left on the line where the row has
/// no end); then allocated in the row. Its width is kept for the next pass ([`remember_width`]),
/// and a pass that finds it another width than the last one is discarded, so the pass shown
/// wraps by the width it takes, as the widgets crate lays its own scopes. Elsewhere `add` alone.
pub(crate) fn in_row<R>(
    ui: &mut egui::Ui,
    id: egui::Id,
    add: impl FnOnce(&mut egui::Ui) -> egui::InnerResponse<R>,
) -> egui::InnerResponse<R> {
    let layout = *ui.layout();
    if !layout.main_wrap || !layout.is_horizontal() {
        return add(ui);
    }
    wrap_before(ui, id);
    // the room the widgets crate lays its own scopes in, the leftover where the row has no end
    let rect = native_theme_egui_widgets::row_room(ui);
    let shown = ui
        .scope_builder(egui::UiBuilder::new().max_rect(rect), add)
        .inner;
    let width = shown.response.rect.width();
    if ui.ctx().data(|d| d.get_temp::<f32>(id)) != Some(width) {
        remember_width(ui, id, shown.response.rect);
        ui.ctx()
            .request_discard("a showcase item is wrapped in a row by its width");
    }
    shown
}

/// In a wrapping row (`Ui::horizontal_wrapped`, or right to left with `main_wrap`), starts a new
/// line before the item `id` where
/// the width it took in the last pass no longer fits beside what the line holds. An item added
/// through a scope — every role scope, `Ui::scope` — is allocated after it is laid out and
/// never wraps by itself (`egui/src/ui.rs:2203-2215`, `scope_dyn`: the child takes the room
/// before the wrap, and the row only advances past it); a first pass, with no width yet, lays
/// the line out as it comes. Nothing in a layout that is no wrapping row: a column that wraps is
/// left as egui lays it.
pub(crate) fn wrap_before(ui: &mut egui::Ui, id: egui::Id) {
    let layout = *ui.layout();
    if !layout.main_wrap || !layout.is_horizontal() {
        return;
    }
    let Some(width) = ui.ctx().data(|d| d.get_temp::<f32>(id)) else {
        return;
    };
    let room = ui.max_rect();
    // what the widgets crate's own wrap lets a box overrun, half a physical pixel
    // (`native_theme_egui_widgets`' `scope::wrap_before`), so the two decide alike
    let slack = 0.5 / ui.pixels_per_point();
    // from right to left a line grows from the room's right edge
    let (begun, past) = if layout.main_dir == egui::Direction::RightToLeft {
        let at = ui.cursor().right();
        (at < room.right() - 0.5, at - width < room.left() - slack)
    } else {
        let at = ui.cursor().left();
        (at > room.left() + 0.5, at + width > room.right() + slack)
    };
    if begun && past {
        // A new line `item_spacing.y` under this one and as tall, inside the row's room: `end_row`
        // opens it with no height below the room so far (`egui/src/layout.rs:769-778`), and a
        // scope takes the room between the line's top and the room's bottom
        // (`available_from_cursor_max_rect`, `:446-450`), which would lift its item.
        let height = ui.cursor().height();
        ui.end_row();
        ui.set_row_height(height);
        let bottom = ui.cursor().bottom();
        ui.expand_to_include_y(bottom);
    }
}

/// The width of the item `id`, laid out at `rect`, for [`wrap_before`] in the next pass.
pub(crate) fn remember_width(ui: &egui::Ui, id: egui::Id, rect: egui::Rect) {
    ui.ctx().data_mut(|d| d.insert_temp(id, rect.width()));
}

/// In `role`'s scope, where it is `Role::Menu` or `Role::Expander`: a stated
/// `menu.item(NONE).min_size[1]` or `expander.header(NONE).min_size[1]` of the installed 0.8.0
/// theme, which the connector writes into `interact_size.y`, the least height egui's `Button`
/// gives a row (`egui/src/widgets/button.rs:306-309`) and its `CollapsingHeader` a header
/// (`egui/src/containers/collapsing_header.rs:531-532`), grown above a text scale of 1 to at
/// least the row's line box in `menu.item_label(NONE)` or `expander.header_label(NONE)`
/// ([`line_box`]), rounded up, and its padding (`button_padding` above and below)
/// ([`grown`]), as gpui's menu rows grow (`geometry::menu_item`, `with_height_rule`) and
/// the iced showcase's (`native_theme_egui::rows::scaled_height`); an unstated height is egui's own and is not
/// grown: the one rule every stated row height takes (M9-150; for the
/// expander the controller's ruling of 2026-10-23, M9c T6b). At a factor of 1 or less the stated
/// height stands, and the connector fits the cell's vertical padding to it
/// (`style::roles::fit_row_padding`), so the row is drawn that tall. The companion crate's
/// `Expander` opens the scope again and follows the rule itself.
fn grow_rows(ui: &mut egui::Ui, role: Role) {
    use native_theme::WidgetState;
    // the stated height as the connector wrote it, sanitised
    let stated = ui.spacing().interact_size.y;
    let padding = 2.0 * ui.spacing().button_padding.y;
    let grown = value(ui, |r| {
        let (height, label) = match role {
            Role::Menu => (
                r.menu.item(WidgetState::NONE).min_size[1],
                r.menu.item_label(WidgetState::NONE),
            ),
            Role::Expander => (
                r.expander.header(WidgetState::NONE).min_size[1],
                r.expander.header_label(WidgetState::NONE),
            ),
            _ => return None,
        };
        height.map(|_| {
            let line = line_box(r, &label, label.size_px);
            grown(r, stated, line, padding, 0.0)
        })
    })
    .flatten();
    if let Some(grown) = grown {
        ui.spacing_mut().interact_size.y = grown;
    }
}

/// A widget of the companion crate `native-theme-egui-widgets`, which opens `role`'s scope in
/// `variant` itself: the closure adds it, and its `Response` is recorded with that role seam.
pub(crate) fn widget(
    reg: &mut Registry,
    ui: &mut egui::Ui,
    role: Role,
    variant: RoleVariant,
    kind: &'static str,
    add: impl FnOnce(&mut egui::Ui) -> egui::Response,
) -> egui::Response {
    let response = add(ui);
    reg.record(
        &response,
        info(kind, vec![Seam::Role(role, variant)]),
        false,
    );
    response
}

/// What `read` reads of `role`'s scope in `variant` (its spacing, its text's height), in a `Ui`
/// that takes no room of the page and adds no widget, so records none.
pub(crate) fn measured<R>(
    ui: &mut egui::Ui,
    role: Role,
    variant: RoleVariant,
    read: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    ui.new_child(egui::UiBuilder::new())
        .native_scope(role, variant, read)
        .inner
}

/// The style `role`'s scope in `variant` would have in `ui`, to read: applied to no `Ui`, so there
/// is no seam to record.
pub(crate) fn scope_style(ui: &egui::Ui, role: Role, variant: RoleVariant) -> egui::Style {
    let mut style = (**ui.style()).clone();
    if let Some(modifier) = role_modifier(ui, role, variant) {
        modifier.apply(&mut style);
    }
    style
}

/// The seam a helper applied to a `Ui` whose widgets are added straight into it — a row of
/// tabs or links, a menu bar's buttons — handed to the closure, so each widget records that
/// seam rather than one written a second time. A widget in a scope of its own sits in a child
/// `Ui` made at the cursor, which a wrapping row cannot move to its next line (`Ui::scope_dyn`,
/// `egui/src/ui.rs:2203-2213`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Applied(Seam);

impl Applied {
    /// Record a widget egui returns a `Response` for (a menu button, a submenu button).
    pub(crate) fn record(self, reg: &mut Registry, response: &egui::Response, kind: &'static str) {
        reg.record(response, info(kind, vec![self.0]), false);
    }

    /// Add a widget and record it with this seam.
    pub(crate) fn add(
        self,
        reg: &mut Registry,
        ui: &mut egui::Ui,
        kind: &'static str,
        add: impl FnOnce(&mut egui::Ui) -> egui::Response,
    ) -> egui::Response {
        let response = add(ui);
        self.record(reg, &response, kind);
        response
    }
}

/// A container inside `ui.native_scope(role, variant, ..)` — a row, a table, a grid whose
/// widgets take the role together: the closure lays them out, adding each through the `Applied`
/// seam, and returns the container's `Response`, recorded as a container with the role seam.
pub(crate) fn scoped_container(
    reg: &mut Registry,
    ui: &mut egui::Ui,
    role: Role,
    variant: RoleVariant,
    kind: &'static str,
    add: impl FnOnce(&mut egui::Ui, Applied, &mut Registry) -> egui::Response,
) -> egui::Response {
    let seam = Seam::Role(role, variant);
    let response = ui
        .native_scope(role, variant, |ui| add(ui, Applied(seam), reg))
        .inner;
    reg.record(&response, info(kind, vec![seam]), true);
    response
}

/// `add` inside `ui.native_scope(role, variant, ..)`, handed that seam as `Applied` for what it
/// adds, recording nothing itself: a widget that records itself ([`menu_button`]) in a role's
/// scope of its own inside another role's row (the page tab row's flat menu button).
pub(crate) fn in_scope<R>(
    ui: &mut egui::Ui,
    role: Role,
    variant: RoleVariant,
    add: impl FnOnce(&mut egui::Ui, Applied) -> R,
) -> R {
    ui.native_scope(role, variant, |ui| {
        add(ui, Applied(Seam::Role(role, variant)))
    })
    .inner
}

/// A widget in `role`'s scope whose popup is an `Area` the scope does not reach (§1.5) — a
/// `ComboBox`: the closure gets the `popup` role's modifier for `ComboBox::popup_style`
/// (`egui/src/containers/combo_box.rs:199`), and that seam as `Applied` for the popup's rows;
/// the widget is recorded with both seams, as the drop-down's cell sizes its list
/// (`spacing.combo_height`) and the list's cell draws it, each row with the popup's; with one
/// seam where `popup` is `role`, as a drop-down's list is where the theme states no list
/// ([`combo_list_role`]).
pub(crate) fn scoped_popup(
    reg: &mut Registry,
    ui: &mut egui::Ui,
    (role, popup): (Role, Role),
    variant: RoleVariant,
    kind: &'static str,
    add: impl FnOnce(
        &mut egui::Ui,
        Option<egui::style::StyleModifier>,
        Applied,
        &mut Registry,
    ) -> egui::Response,
) -> egui::Response {
    let modifier = role_modifier(ui, popup, variant);
    let applied = Applied(Seam::Role(popup, variant));
    let response = ui
        .native_scope(role, variant, |ui| add(ui, modifier, applied, reg))
        .inner;
    let mut seams = vec![Seam::Role(role, variant)];
    if popup != role {
        seams.push(Seam::Role(popup, variant));
    }
    reg.record(&response, info(kind, seams), false);
    response
}

/// The role the open list of a drop-down is laid in under the installed theme, the one the
/// widgets crate's `ComboBox` takes by itself (`combo_box::list_role`): `Role::ComboBoxList`
/// where the theme states `combo_box.list` or `combo_box.item` (kde-breeze), else the
/// drop-down's own `Role::ComboBox`, as before 0.8.3; `Role::ComboBox` with no atlas.
pub(crate) fn combo_list_role(ui: &egui::Ui) -> Role {
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    native_theme_egui_widgets::combo_box::list_role(
        atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx())),
    )
}

/// A widget drawn with the base style: recorded with `Seam::Base`.
pub(crate) fn base(
    reg: &mut Registry,
    ui: &mut egui::Ui,
    kind: &'static str,
    add: impl FnOnce(&mut egui::Ui) -> egui::Response,
) -> egui::Response {
    #[cfg(test)]
    if ui.style().as_ref() != ui.ctx().global_style().as_ref() {
        reg.base_off_base.insert(kind);
    }
    let response = add(ui);
    reg.record(&response, info(kind, vec![Seam::Base]), false);
    response
}

/// A container drawn with the base style — `Resize`, `Scene`, `Area`, `ui.group` and the
/// like, which no seam reaches: the closure gets the registry, so the body records its own
/// widgets, and returns the container's `Response`, recorded as a container with `Seam::Base`.
pub(crate) fn contained(
    reg: &mut Registry,
    ui: &mut egui::Ui,
    kind: &'static str,
    add: impl FnOnce(&mut egui::Ui, &mut Registry) -> egui::Response,
) -> egui::Response {
    let response = add(ui, reg);
    reg.record(&response, info(kind, vec![Seam::Base]), true);
    response
}

/// A container framed with `ui.native_frame(surface)`, its body optionally in a
/// role set with `native_set_style` as the first statement inside (§4.4, §1.5);
/// recorded as a container with the surface seam and the body's role seam. The body gets
/// the registry, so it records its own widgets.
pub(crate) fn framed<R>(
    reg: &mut Registry,
    ui: &mut egui::Ui,
    surface: Surface,
    body: Option<(Role, RoleVariant)>,
    kind: &'static str,
    add: impl FnOnce(&mut egui::Ui, &mut Registry) -> R,
) -> egui::InnerResponse<R> {
    framed_with(
        reg,
        ui,
        (surface, |_: &mut egui::Frame| {}),
        body,
        kind,
        add,
    )
}

/// [`framed`] with the surface's frame as `adjust` changes it: a card's padding the theme
/// leaves unstated, say.
pub(crate) fn framed_with<R>(
    reg: &mut Registry,
    ui: &mut egui::Ui,
    (surface, adjust): (Surface, impl FnOnce(&mut egui::Frame)),
    body: Option<(Role, RoleVariant)>,
    kind: &'static str,
    add: impl FnOnce(&mut egui::Ui, &mut Registry) -> R,
) -> egui::InnerResponse<R> {
    let mut frame = ui.native_frame(surface);
    adjust(&mut frame);
    let out = frame.show(ui, |ui| {
        if let Some((role, variant)) = body {
            ui.native_set_style(role, variant);
        }
        add(ui, reg)
    });
    let mut seams = vec![Seam::Surface(surface)];
    seams.extend(body.map(|(r, v)| Seam::Role(r, v)));
    reg.record(&out.response, info(kind, seams), true);
    out
}

/// What a container that takes its look as values is given (§1.5, §3.2).
pub(crate) struct Chrome {
    /// `surface`'s frame: `Window::frame`, `Modal::frame`, `Popup::frame`, the tooltip's
    /// `popup.frame`, `Panel::frame`.
    pub frame: egui::Frame,
    /// `Surface::WindowTitleBar`'s frame for `Window::title_frame`; `None` unless asked for.
    pub title_frame: Option<egui::Frame>,
    /// `role`'s modifier for `Popup::style` (a tooltip's `popup.style`); `None` unless asked
    /// for, or with no atlas installed.
    pub modifier: Option<egui::style::StyleModifier>,
}

/// A `Window`, `Modal`, `Popup`, `Tooltip` or `Panel`: the helper makes the frames and the
/// modifier the arguments name, hands them to `show`, which builds the container and returns
/// its `Response` when it is shown, and records the container with exactly those seams. `show`
/// also gets the registry, so the body records itself — `styled` as the body's first statement,
/// the other helpers for its widgets.
pub(crate) fn surfaced(
    reg: &mut Registry,
    ui: &mut egui::Ui,
    surface: Surface,
    title: bool,
    role: Option<(Role, RoleVariant)>,
    kind: &'static str,
    show: impl FnOnce(&mut egui::Ui, Chrome, &mut Registry) -> Option<egui::Response>,
) -> Option<egui::Response> {
    let mut chrome = Chrome {
        frame: ui.native_frame(surface),
        title_frame: title.then(|| ui.native_frame(Surface::WindowTitleBar)),
        modifier: role.and_then(|(r, v)| role_modifier(ui, r, v)),
    };
    // the installed 0.8.0 theme's `dialog.panel.padding`, gpui-component's on each side it
    // leaves unstated
    let unstated = (surface == Surface::Dialog)
        .then(|| value(ui, |r| native_theme_egui::padding_of(&r.dialog.panel)))
        .flatten()
        .and_then(|padding| {
            chrome.frame.inner_margin =
                pad_unstated(chrome.frame.inner_margin, padding, [DIALOG_PADDING_PX; 4]);
            unstated_sides(padding)
        });
    let response = show(ui, chrome, reg)?;
    let mut seams = vec![Seam::Surface(surface)];
    if title {
        seams.push(Seam::Surface(Surface::WindowTitleBar));
    }
    seams.extend(role.map(|(r, v)| Seam::Role(r, v)));
    let mut info = info(kind, seams);
    if let Some(sides) = unstated {
        info.not_themeable.push((
            "inner margin",
            format!(
                "not stated by the theme on {sides}: gpui-component's {DIALOG_PADDING_PX}px \
                 (DIALOG_PADDING_PX), inside the border line, as the gpui showcase's Dialog \
                 keeps it"
            ),
        ));
    }
    reg.record(&response, info, true);
    Some(response)
}

/// The context menu `target` opens on a secondary click, the widgets crate's
/// `menu::ContextMenu` (egui's `Popup::context_menu`, placed and closed as the theme says), whose
/// style arrives as a `StyleModifier` alone (§4.2): given `menu`'s modifier, its open `Ui` styled in
/// `menu` and recorded as `kind` ([`styled`]); `add` fills it, adding its items through the
/// registry it gets (a disabled item through `scoped` in `RoleVariant::Disabled`). The target is
/// the caller's, drawn and recorded in the style it is drawn in.
pub(crate) fn context_menu(
    reg: &mut Registry,
    ui: &egui::Ui,
    target: &egui::Response,
    menu: (Role, RoleVariant),
    kind: &'static str,
    add: impl FnOnce(&mut egui::Ui, &mut Registry),
) {
    context_menu_by_key(reg, ui, (target, None), menu, kind, add);
}

/// [`context_menu`], opened in this pass at `by_key` too where it is `Some`, a key's point in the
/// window (`menu::ContextMenu::by_key`: a table's Menu key, `table::Look::menu_key_point`).
pub(crate) fn context_menu_by_key(
    reg: &mut Registry,
    ui: &egui::Ui,
    (target, by_key): (&egui::Response, Option<egui::Pos2>),
    menu: (Role, RoleVariant),
    kind: &'static str,
    add: impl FnOnce(&mut egui::Ui, &mut Registry),
) {
    let (role, variant) = menu;
    let mut popup = native_theme_egui_widgets::menu::ContextMenu::new(target).by_key(by_key);
    if let Some(modifier) = role_modifier(ui, role, variant) {
        popup = popup.style(modifier);
    }
    let _ = popup.show(|ui| {
        styled(reg, ui, role, variant, kind);
        menu_rows(ui);
        add(ui, reg);
    });
}

/// A `MenuBar` given `menu_bar_modifier` for `MenuBar::style`, the `Role::Menu` cell with the
/// theme's menu-bar title fields, and `role`'s modifier for `MenuConfig::style` (§4.2): the
/// closure builds the bar with the modifiers and records the menu buttons egui builds in it
/// through `Applied`; the bar's `Response` is recorded as a container with the role seam.
pub(crate) fn menu_bar(
    reg: &mut Registry,
    ui: &mut egui::Ui,
    role: Role,
    variant: RoleVariant,
    kind: &'static str,
    add: impl FnOnce(&mut egui::Ui, egui::MenuBar, Applied, &mut Registry) -> egui::Response,
) -> egui::Response {
    let mut bar = egui::MenuBar::new();
    if let Some(modifier) = menu_bar_modifier(ui) {
        // The bar's titles edge to edge, each as tall as its text and its vertical padding:
        // `menu_bar.item(NONE).padding.top` where the theme states it (kde-breeze: 18 + 2 × 6 =
        // 30, as Breeze's bar measures), else the menu cell's, `menu.item(NONE).padding`, which
        // the connector narrows where a stated `menu.item(NONE).max_size[1]` is shorter than a
        // label and that
        // padding at a text scale of 1 or less (`roles::fit_row_padding`; none under
        // macos-monterey). Two titles are `menu_bar.item_gap` apart where the theme states it
        // (kde-breeze: 0, kde-more.md K809), else edge to edge; the theme states no bar height,
        // and a title is no button `interact_size.y` would make taller.
        let titles = modifier.clone();
        let gap = value(ui, |r| r.menu_bar.item_gap)
            .flatten()
            .filter(|gap| gap.is_finite());
        let bar_style = egui::style::StyleModifier::new(move |style: &mut egui::Style| {
            titles.apply(style);
            style.spacing.item_spacing.x = gap.unwrap_or_default();
            style.spacing.interact_size.y = 0.0;
        });
        bar = bar.style(bar_style);
    }
    if let Some(menus) = role_modifier(ui, role, variant) {
        bar = bar.config(egui::containers::menu::MenuConfig::new().style(menus));
    }
    let seam = Seam::Role(role, variant);
    let response = add(ui, bar, Applied(seam), reg);
    reg.record(&response, info(kind, vec![seam]), true);
    response
}

/// A menu button added straight into a `Ui` that carries `seam` — a tab row's page menu —
/// recorded with that seam; its menu given `menu`'s modifier through `MenuConfig::style`
/// (§4.2), and the open menu's own `Ui` styled and recorded with `menu`, as the chrome's menus
/// are (`styled`); `add` fills the menu, adding its items through the `Applied` it gets.
pub(crate) fn menu_button(
    reg: &mut Registry,
    ui: &mut egui::Ui,
    seam: Applied,
    kind: &'static str,
    button: egui::Button<'_>,
    menu: (Role, RoleVariant),
    add: impl FnOnce(&mut egui::Ui, Applied, &mut Registry),
) -> egui::Response {
    let (role, variant) = menu;
    let mut menu_button = egui::containers::menu::MenuButton::from_button(button);
    if let Some(modifier) = role_modifier(ui, role, variant) {
        menu_button = menu_button.config(egui::containers::menu::MenuConfig::new().style(modifier));
    }
    let (response, _) = menu_button.ui(ui, |ui| {
        let open = styled_menu(reg, ui, role, variant);
        add(ui, open, reg);
    });
    seam.record(reg, &response, kind);
    response
}

/// `native_set_style` on a `Ui` the application did not create — a `Window`'s
/// or `Modal`'s body, an open menu (§1.5) — recorded on that `Ui`'s own response
/// (`egui/src/ui.rs:944`); the seam is returned as `Applied` for the widgets egui or the caller
/// adds to that body without a scope of their own. An open menu's rows take their least height
/// grown above a text scale of 1 ([`grow_rows`]).
pub(crate) fn styled(
    reg: &mut Registry,
    ui: &mut egui::Ui,
    role: Role,
    variant: RoleVariant,
    kind: &'static str,
) -> Applied {
    let seam = Seam::Role(role, variant);
    ui.native_set_style(role, variant);
    grow_rows(ui, role);
    let response = ui.response();
    reg.record(&response, info(kind, vec![seam]), true);
    Applied(seam)
}

/// [`styled`] for an open menu's `Ui`, its rows apart as [`menu_rows`] lays them.
pub(crate) fn styled_menu(
    reg: &mut Registry,
    ui: &mut egui::Ui,
    role: Role,
    variant: RoleVariant,
) -> Applied {
    let applied = styled(reg, ui, role, variant, "Menu");
    menu_rows(ui);
    applied
}

/// An open menu's rows, many in a scope of their own, whose room the menu's `Ui` puts after
/// each, so that a row's own spacing cannot set it: the widgets crate's own room between its
/// rows (`menu::row_spacing`, kde-breeze's touch); none where the theme states none, as in
/// 0.8.2: egui's own `item_spacing.y` is no theme's.
pub(crate) fn menu_rows(ui: &mut egui::Ui) {
    let atlas = native_theme_egui::ThemeAtlas::from_ctx(ui.ctx());
    let between = atlas
        .as_ref()
        .and_then(|a| a.resolved(ui.ctx()))
        .and_then(native_theme_egui_widgets::menu::row_spacing);
    ui.spacing_mut().item_spacing.y = 0.0;
    if let Some(between) = between {
        ui.spacing_mut().item_spacing.y = between;
    }
}

/// A chrome panel's seams, each taken once (§10.4's chrome table): `live` set on the parent
/// `Ui` while the panel is shown, so its separator line takes that style (§4.4's recipe);
/// `surface`'s frame for `Panel::frame`; `body` set as the first statement inside
/// (`PanelSeams::enter`). `PanelSeams::record` records the panel with exactly these seams.
pub(crate) struct PanelSeams {
    surface: Surface,
    live: Option<(Role, RoleVariant)>,
    body: Option<(Role, RoleVariant)>,
    pub frame: egui::Frame,
}

impl PanelSeams {
    pub(crate) fn apply(
        ui: &mut egui::Ui,
        surface: Surface,
        live: Option<(Role, RoleVariant)>,
        body: Option<(Role, RoleVariant)>,
    ) -> Self {
        if let Some((role, variant)) = live {
            ui.native_set_style(role, variant);
        }
        Self {
            surface,
            live,
            body,
            frame: ui.native_frame(surface),
        }
    }

    /// The frame's inner margin, taken off the frame and handed to the caller, who pads the
    /// content below a row that sits flush at the panel's top with it: the page tabs, as the
    /// gpui showcase's sit above the page's padding (`showcase-gpui/app.rs:2211`).
    pub(crate) fn lift_margin(&mut self) -> egui::Margin {
        std::mem::take(&mut self.frame.inner_margin)
    }

    /// The panel with no inner margin of its own, its content padded by the caller by
    /// `layout.container_margin` where the theme states one, as the gpui showcase pads its
    /// side panel's settings and inspector
    /// (`connectors/native-theme-gpui/examples/showcase-gpui/demo.rs:1735-1746`), so a separator
    /// and a tab bar's rule inside run from edge to edge.
    pub(crate) fn unpadded(mut self) -> Self {
        self.frame.inner_margin = egui::Margin::ZERO;
        self
    }

    /// The body's role, set as the first statement inside the panel's closure; `Applied` for
    /// the widgets added straight into the body.
    pub(crate) fn enter(&self, ui: &mut egui::Ui) -> Option<Applied> {
        let (role, variant) = self.body?;
        ui.native_set_style(role, variant);
        Some(Applied(Seam::Role(role, variant)))
    }

    pub(crate) fn record(&self, reg: &mut Registry, response: &egui::Response, kind: &'static str) {
        let mut seams = vec![Seam::Surface(self.surface)];
        for (role, variant) in [self.live, self.body].into_iter().flatten() {
            let seam = Seam::Role(role, variant);
            if !seams.contains(&seam) {
                seams.push(seam);
            }
        }
        reg.record(response, info(kind, seams), true);
    }
}

/// An icon of `role` from the chosen set and theme at `size` points (§10.4's icon rule, §9.2),
/// in the text colour: `icons::custom_icon_to_image` with the role for its provider, a
/// freedesktop icon read from `icon_theme` — the chosen theme; the OS's own only when the
/// choice is `system`, which passes `None` — and every system set's at `size`. `None` where
/// the set or theme lacks it: the caller shows it as absent, never from another set.
pub(crate) fn role_image(
    ui: &egui::Ui,
    role: IconRole,
    set: IconSet,
    icon_theme: Option<&str>,
    size: f32,
) -> Option<egui::Image<'static>> {
    let key = chrome_key(icons::IconKey::role(role, set), ui, icon_theme, size);
    icons::custom_icon_to_image(ui.ctx(), &role, &key)
        .map(|image| image.fit_to_exact_size(egui::Vec2::splat(size)))
}

/// [`role_image`] in `colour` alone, as gpui draws an `Icon` in its one colour: loaded in
/// `colour` (`IconKey::tint`), and then, as a freedesktop icon whose own stylesheet sets its
/// colour takes no tint there (Breeze's `current-color-scheme`), its `currentColor`, black and
/// implicit fills coloured in it too (`native_theme::icons::colorize_monochrome_svg`), in an
/// icon that holds other colours too, which stay; not `icons::custom_icon_to_image_in`, which
/// leaves such an icon wholly its own colours. An image
/// is as [`role_image`] gives it, taking no colour. Loaded in `colour` made opaque: its alpha is
/// the picture's `egui::Image::tint`, so that a translucent one dims the icon once.
pub(crate) fn role_image_in(
    ui: &egui::Ui,
    (role, set): (IconRole, IconSet),
    icon_theme: Option<&str>,
    size: f32,
    colour: egui::Color32,
) -> Option<egui::Image<'static>> {
    let [r, g, b, alpha] = colour.to_srgba_unmultiplied();
    let key = chrome_key(icons::IconKey::role(role, set), ui, icon_theme, size)
        .tint(egui::Color32::from_rgb(r, g, b));
    let source = match icons::custom_icon_to_image_source(ui.ctx(), &role, &key)? {
        egui::ImageSource::Bytes { uri, bytes } if uri.ends_with(".svg") => {
            let svg = native_theme::icons::colorize_monochrome_svg(
                &bytes,
                Color::from_srgb8(r, g, b, u8::MAX),
            );
            icons::to_image_source(
                ui.ctx(),
                &key,
                &native_theme::icons::IconData::Svg(Cow::Owned(svg)),
            )?
        }
        source => source,
    };
    Some(
        egui::Image::new(source)
            .alt_text(role.name())
            .fit_to_exact_size(egui::Vec2::splat(size))
            .tint(egui::Color32::from_white_alpha(alpha)),
    )
}

/// [`role_image`] on a selected row: an icon that follows the colour scheme in the colours
/// KDE's icon loader swaps for a selected one (`IconKey::selected`), another in `colour`.
pub(crate) fn selected_image(
    ui: &egui::Ui,
    (role, set): (IconRole, IconSet),
    icon_theme: Option<&str>,
    size: f32,
    colour: egui::Color32,
) -> Option<egui::Image<'static>> {
    let key = chrome_key(icons::IconKey::role(role, set), ui, icon_theme, size);
    icons::custom_icon_to_image(ui.ctx(), &role, &key.tint(colour).selected(true))
        .map(|image| image.fit_to_exact_size(egui::Vec2::splat(size)))
}

/// [`role_image`] of an icon of one colour, loaded white for a widget that tints it
/// (`icons::custom_icon_to_image_in`); `None` for an icon in several colours.
pub(crate) fn white_image(
    ui: &egui::Ui,
    role: IconRole,
    set: IconSet,
    icon_theme: Option<&str>,
    size: f32,
) -> Option<egui::Image<'static>> {
    let key = chrome_key(icons::IconKey::role(role, set), ui, icon_theme, size);
    icons::custom_icon_to_image_in(ui.ctx(), &role, &key, egui::Color32::WHITE)
        .map(|image| image.fit_to_exact_size(egui::Vec2::splat(size)))
}

/// [`role_image`] in the greys of its colours (`icons::custom_icon_to_gray_image`): the picture a
/// disabled control of the companion crate draws where the theme draws its icon so.
pub(crate) fn gray_image(
    ui: &egui::Ui,
    role: IconRole,
    set: IconSet,
    icon_theme: Option<&str>,
    size: f32,
) -> Option<egui::Image<'static>> {
    let key = chrome_key(icons::IconKey::role(role, set), ui, icon_theme, size);
    icons::custom_icon_to_gray_image(ui.ctx(), &role, &key)
        .map(|image| image.fit_to_exact_size(egui::Vec2::splat(size)))
}

/// `key` at `size`, from `icon_theme` where one is chosen, tinted the `Ui`'s text colour: a
/// freedesktop icon, an SF Symbol and a Segoe glyph are loaded in it, a bundled one coloured
/// (`IconKey::tint`).
fn chrome_key(
    key: icons::IconKey,
    ui: &egui::Ui,
    icon_theme: Option<&str>,
    size: f32,
) -> icons::IconKey {
    let key = key.size(size).tint(ui.visuals().text_color());
    match icon_theme {
        Some(name) => key.icon_theme(name),
        None => key,
    }
}

/// A chrome icon the gpui showcase draws by a gpui-component `IconName` that no `IconRole` stands
/// for (`showcase-gpui/support.rs:515-526`, `role_for_gpui_icon`), loaded by the names
/// native-theme-gpui gives it in each set (parity rule R5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChromeIcon {
    SquareTerminal,
    RotateCw,
    PanelLeft,
}

impl ChromeIcon {
    /// The icon's alt text, the same in every set and theme: the gpui-component `IconName` it
    /// stands for, as Lucide spells it (`connectors/native-theme-gpui/src/icons.rs:282`,
    /// `:296`, `:303`), a name that describes it rather than the file a set or theme holds it
    /// under (`icons::custom_icon_to_image_source`'s doc).
    fn alt_text(self) -> &'static str {
        match self {
            Self::SquareTerminal => "square-terminal",
            Self::RotateCw => "rotate-cw",
            Self::PanelLeft => "panel-left",
        }
    }

    /// The icon's names in `set` (`connectors/native-theme-gpui/src/icons.rs`: Lucide `:282`,
    /// `:296`, `:303`; Material `:426`, `:440`, `:447`; freedesktop
    /// `freedesktop_name_candidates`, `:597`, `:603`, `:644`, where Breeze's
    /// `sidebar-expand-left` and Adwaita's `sidebar-show` name one icon, so the icon theme has
    /// whichever its convention names); empty in a set that has none — SF Symbols and Segoe
    /// Fluent here — where the button shows its label instead.
    fn names(self, set: IconSet) -> &'static [&'static str] {
        match (self, set) {
            (Self::SquareTerminal, IconSet::Lucide) => &["square-terminal"],
            (Self::SquareTerminal, IconSet::Material) => &["terminal"],
            (Self::SquareTerminal, IconSet::Freedesktop) => &["utilities-terminal"],
            (Self::RotateCw, IconSet::Lucide) => &["rotate-cw"],
            (Self::RotateCw, IconSet::Material) => &["rotate_right"],
            (Self::RotateCw, IconSet::Freedesktop) => &["object-rotate-right"],
            (Self::PanelLeft, IconSet::Lucide) => &["panel-left"],
            (Self::PanelLeft, IconSet::Material) => &["side_navigation"],
            (Self::PanelLeft, IconSet::Freedesktop) => &["sidebar-expand-left", "sidebar-show"],
            _ => &[],
        }
    }
}

/// A chrome icon is a provider of its first name in each set, for `icons::custom_icon_to_image`;
/// it has no SVG of its own.
impl IconProvider for ChromeIcon {
    fn icon_name(&self, set: IconSet) -> Option<&str> {
        self.names(set).first().copied()
    }

    fn icon_svg(&self, _set: IconSet) -> Option<Cow<'static, [u8]>> {
        None
    }
}

/// The colours an icon of `set` that follows the colour scheme is loaded in, as the connector
/// loads its own (`icons::custom_icon_to_image_source`): those of the installed atlas's theme for
/// the scheme drawn; `None` for a set that is not a freedesktop one, or with no atlas.
fn scheme_colors(ctx: &egui::Context, set: IconSet) -> Option<IconColors> {
    if set != IconSet::Freedesktop {
        return None;
    }
    let atlas = ThemeAtlas::from_ctx(ctx)?;
    atlas.resolved_for(ctx.theme()).map(IconColors::from_theme)
}

/// `icon` from the chosen set and theme at `size` points, loaded and coloured as `role_image`
/// loads a role's; a freedesktop icon under the first of its names the icon theme has, each
/// looked up in that one theme (`FreedesktopLoader::any`, `native-theme/src/icons.rs:259`), as
/// the gpui showcase loads it, read from disk once per key and kept in `cache`. Its alt text is
/// `ChromeIcon::alt_text`, whichever name loaded. `None` where the set or theme lacks it, never
/// another set's icon.
pub(crate) fn named_image(
    cache: &mut IconCache,
    ui: &egui::Ui,
    icon: ChromeIcon,
    set: IconSet,
    icon_theme: Option<&str>,
    size: f32,
) -> Option<egui::Image<'static>> {
    let key = chrome_key(
        icons::IconKey::name(icon.alt_text(), set),
        ui,
        icon_theme,
        size,
    );
    if set != IconSet::Freedesktop {
        return icons::custom_icon_to_image(ui.ctx(), &icon, &key)
            .map(|image| image.fit_to_exact_size(egui::Vec2::splat(size)));
    }
    let IconCache {
        named,
        #[cfg(test)]
        loads,
        ..
    } = cache;
    let colors = scheme_colors(ui.ctx(), set);
    named
        .entry((key, colors))
        .or_insert_with_key(|(key, colors)| {
            #[cfg(test)]
            loads.push(IconLoad::Named(key.clone()));
            let [r, g, b, _] = ui.visuals().text_color().to_srgba_unmultiplied();
            // The saturating float-to-int cast `IconKey::size` makes (§4.10, §7.1).
            let loader = FreedesktopLoader::any(icon.names(set))
                .size(size.round() as u32)
                .color(Color::from_srgb8(r, g, b, u8::MAX));
            let loader = match colors {
                Some(colors) => loader.scheme_colors(*colors),
                None => loader,
            };
            let data = match icon_theme {
                Some(theme) => loader.theme(theme),
                None => loader,
            }
            .load()?;
            icons::to_image(ui.ctx(), key, &data)
        })
        .clone()
        // Fitted after the clone: two sizes the key rounds to one each take their own.
        .map(|image| image.fit_to_exact_size(egui::Vec2::splat(size)))
}

/// The icons the showcase loads itself, kept from the pass that first draws each until the
/// next install (`App::adopt_pair`: `ThemeAtlas::install` forgets the connector's icon URIs,
/// `forget_icons`, which a kept image names) or the next change of the icon choice: the
/// Icons page's loading indicator and the images of its frames, and `named_image`'s
/// freedesktop icons. Each map has its own key, so another choice or scheme misses and loads
/// its own:
/// - the indicator, by the set, the icon theme and the colours it is loaded in
///   ([`scheme_colors`]);
/// - a frame's image, by the indicator's `IconKey` (its name, the set and the icon theme, and
///   for a set other than freedesktop the tint; no size, as the page fits each draw), the
///   scheme (which colours a freedesktop frame) and the frame's index (`pages::icons`);
/// - a named icon, by the key `chrome_key` makes (its name, the set, the icon theme, the size,
///   rounded, and the tint) and the colours it is loaded in; the image is kept as loaded, and each draw fits its clone to the
///   size it asks for.
///
/// An icon the theme lacks is kept as absent too, so it is looked up once.
/// The widgets crate's `Spinner` keeps its indicator for the same reason, "a spinner draws a
/// frame in every pass" (`native-theme-egui-widgets/src/spinner.rs`).
///
/// The connector asks for its images to be built in each pass, not kept
/// (`icons::to_image_source`), since `forget_icons` frees what they name, a raster's texture
/// among them. Keeping them holds because the two calls that run it are covered: every install
/// goes through `App::adopt_pair`, which clears this beside it, and the showcase calls no
/// `ThemeAtlas::clear`; a call would need `IconCache::clear` beside it.
#[derive(Default)]
pub(crate) struct IconCache {
    indicators: std::collections::HashMap<
        (IconSet, Option<String>, Option<IconColors>),
        Option<AnimatedIcon>,
    >,
    frames: std::collections::HashMap<
        (icons::IconKey, egui::Theme, usize),
        Option<egui::Image<'static>>,
    >,
    named: std::collections::HashMap<
        (icons::IconKey, Option<IconColors>),
        Option<egui::Image<'static>>,
    >,
    /// Every load and frame build, in order, for the tests to count; never cleared.
    #[cfg(test)]
    pub(crate) loads: Vec<IconLoad>,
}

/// One load or build of [`IconCache`], as the tests count them.
#[cfg(test)]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum IconLoad {
    /// The loading indicator of a set and icon theme, loaded.
    Indicator(IconSet, Option<String>),
    /// The image of an indicator frame built: the indicator's key, the scheme, the frame.
    Frame(icons::IconKey, egui::Theme, usize),
    /// A `named_image` freedesktop icon loaded.
    Named(icons::IconKey),
}

impl IconCache {
    /// Forget every icon kept; the next pass loads what it draws again.
    pub(crate) fn clear(&mut self) {
        self.indicators.clear();
        self.frames.clear();
        self.named.clear();
    }

    /// The loading indicator `set` ships — from `icon_theme` for a freedesktop set, the
    /// system's where it is `None` — and the image of the frame it shows in this pass
    /// (`icons::animated_frame_index`, the first frame for a spin and under reduced motion),
    /// built with `key`, in this pass's scheme; `None` where the set ships no indicator.
    pub(crate) fn indicator(
        &mut self,
        ctx: &egui::Context,
        key: &icons::IconKey,
        (set, icon_theme): (IconSet, Option<&str>),
        reduce_motion: bool,
    ) -> Option<(&AnimatedIcon, Option<egui::Image<'static>>)> {
        let Self {
            indicators,
            frames,
            #[cfg(test)]
            loads,
            ..
        } = self;
        let colors = scheme_colors(ctx, set);
        let anim = indicators
            .entry((set, icon_theme.map(str::to_owned), colors))
            .or_insert_with(|| {
                #[cfg(test)]
                loads.push(IconLoad::Indicator(set, icon_theme.map(str::to_owned)));
                load_icon_indicator_with_scheme(set, icon_theme, colors)
            })
            .as_ref()?;
        let (index, frame) = icons::animated_frame_index(ctx, anim, reduce_motion)
            .and_then(|i| Some((i, anim.frame_list()?.get(i)?)))
            .unwrap_or((0, anim.first_frame()));
        let scheme = ctx.theme();
        let image = frames
            .entry((key.clone(), scheme, index))
            .or_insert_with(|| {
                #[cfg(test)]
                loads.push(IconLoad::Frame(key.clone(), scheme, index));
                icons::to_image(ctx, key, frame)
            })
            .clone();
        Some((anim, image))
    }
}

/// The `FontFamily::Name` the showcase registers the OS's semibold face under. Application
/// code only: the connector registers one face per family and never a `Name` (§8).
pub(crate) const SEMIBOLD_FAMILY: &str = "showcase-semibold";

/// The `FontFamily::Name` the showcase registers the OS's face of the theme's family at `weight`
/// under, for text the theme sets at a weight other than its body's: the section headings, at
/// `typography.headline.weight`. Application code only, as `SEMIBOLD_FAMILY`.
pub(crate) fn weight_family(weight: u16) -> egui::FontFamily {
    egui::FontFamily::Name(format!("showcase-weight-{weight}").into())
}

/// The atlas's `Note::FontFamilyUnavailable` notes as `(family, substitute)` pairs: each family
/// the theme asked for that the connector's font plan found no face of
/// (`fonts::FontPlan::from_system`), and the family drawn in its place, `None` where egui's
/// own face stays (the note's doc, `connectors/native-theme-egui/src/atlas.rs`).
pub(crate) fn unavailable_families(notes: &[Note]) -> Vec<(&str, Option<&str>)> {
    notes
        .iter()
        .filter_map(|note| match note {
            Note::FontFamilyUnavailable {
                family, substitute, ..
            } => Some((&**family, substitute.as_deref())),
            _ => None,
        })
        .collect()
}

/// The family drawn in place of the theme's `stated` family: the substitute the pair of
/// `unavailable` ([`unavailable_families`]) for `stated` names; `None` where no pair names
/// `stated`, so its own face is drawn, or where its pair names no substitute.
pub(crate) fn drawn_family<'a>(
    unavailable: &[(&str, Option<&'a str>)],
    stated: &str,
) -> Option<&'a str> {
    unavailable
        .iter()
        .find(|(family, _)| *family == stated)
        .and_then(|(_, substitute)| *substitute)
}

/// The families the atlas's `Note::FontDataInvalid` notes name: each the name a face of the font
/// plan was registered under, which failed epaint's parse and was dropped, so egui's own face
/// stays in its place (the note's doc, `connectors/native-theme-egui/src/atlas.rs`). A face of
/// the platform's substitute is registered under the theme's family (connector `fonts.rs`,
/// `FontPlan::from_system`), so the note names the theme's family for it too.
pub(crate) fn invalid_families(notes: &[Note]) -> Vec<&str> {
    notes
        .iter()
        .filter_map(|note| match note {
            Note::FontDataInvalid { family, .. } => Some(&**family),
            _ => None,
        })
        .collect()
}

/// How egui draws text of `planned`, a family the font plan loads, by the atlas's notes on it
/// (`unavailable`, [`unavailable_families`]; `invalid`, [`invalid_families`]) and `generic`,
/// egui's generic family it is drawn in (`proportional`, `monospace`) with egui's own first face
/// of it: as stated where no note names it; in the platform's substitute its
/// `FontFamilyUnavailable` note names; and in egui's own face where that note names none (the
/// OS has no face of it, `native_theme::fonts::system_face`'s `None`), where the substitute's
/// face failed epaint's parse, or, as "in no face egui can draw", where the family's own face
/// did.
pub(crate) fn planned_drawing<'a>(
    unavailable: &[(&str, Option<&'a str>)],
    invalid: &[&str],
    planned: &str,
    (kind, own): (&'a str, Option<&'a str>),
) -> DrawnFamily<'a> {
    let generic = |held_weights| DrawnFamily::Generic {
        toolkit: "egui",
        kind,
        family: own,
        held_weights,
    };
    let noted = unavailable.iter().any(|(family, _)| *family == planned);
    let dropped = invalid.contains(&planned);
    match drawn_family(unavailable, planned) {
        Some(substitute) if !dropped => DrawnFamily::Named(substitute),
        _ if noted => generic(None),
        _ if dropped => generic(Some(&[])),
        _ => DrawnFamily::Stated,
    }
}

/// What egui draws the theme's families in, as the status bar, the Theme tab and Widget Info
/// name them (the shared crate's `status::DrawnFamily`): the two families the connector's font
/// plan loads, the installed 0.8.0 light theme's `typography.body.family` and
/// `typography.monospace.family` (`native_theme_egui::font_plan_from_system(light)`), the atlas's notes on them ([`unavailable_families`],
/// [`invalid_families`]), and
/// egui's own first face of its proportional and monospace families in the fonts the pass draws
/// with, which stays where the plan registers no face. A font of those two families is drawn in
/// its kind's chain, the monospace font in the monospace one, every other font in the
/// proportional one; a font of another family in the face the plan registered for it, where
/// the plan has one ([`Self::drawn_at`]).
pub(crate) struct DrawnFamilies<'a> {
    unavailable: Vec<(&'a str, Option<&'a str>)>,
    invalid: Vec<&'a str>,
    proportional: Option<String>,
    monospace: Option<String>,
    /// The light theme's `typography.body.family` and its label ([`Self::drawn`]).
    body: (String, String),
    /// The light theme's `typography.monospace.family` and its label.
    mono: (String, String),
}

impl<'a> DrawnFamilies<'a> {
    /// The families `atlas` draws in, the fonts read from `ctx`, which has run a pass
    /// (`Context::fonts` panics before the first, `egui/src/context.rs:1097-1106`); `None`
    /// where the atlas holds no 0.8.0 light theme, whose families the font plan loads.
    pub(crate) fn of(ctx: &egui::Context, atlas: &'a crate::app::OldAtlas) -> Option<Self> {
        let first = |family: egui::FontFamily| {
            ctx.fonts(|f| {
                f.definitions()
                    .families
                    .get(&family)
                    .and_then(|faces| faces.first().cloned())
            })
        };
        // The families the plan loads: the installed 0.8.0 light theme's
        // (`native_theme_egui::font_plan_from_system(light)`, `app::atlas`).
        let light = atlas.resolved(egui::Theme::Light)?;
        let (body, mono) = (
            light.typography.body.family.to_string(),
            light.typography.monospace.family.to_string(),
        );
        let mut families = Self {
            unavailable: unavailable_families(atlas.notes()),
            invalid: invalid_families(atlas.notes()),
            proportional: first(egui::FontFamily::Proportional),
            monospace: first(egui::FontFamily::Monospace),
            body: (body, String::new()),
            mono: (mono, String::new()),
        };
        families.body.1 = families
            .drawn(&families.body.0, false)
            .label(&families.body.0);
        families.mono.1 = families
            .drawn(&families.mono.0, true)
            .label(&families.mono.0);
        Some(families)
    }

    /// How egui draws text of `planned`, a family the font plan loads, in its `Monospace` family
    /// where `mono`, else its `Proportional` one: by the atlas's notes ([`planned_drawing`]);
    /// and in egui's own face wherever the build loads no system font (feature `system-fonts`
    /// off, so the atlas has no font plan and leaves egui's faces in place, `Builder::fonts`).
    fn drawn(&self, planned: &str, mono: bool) -> DrawnFamily<'_> {
        let (kind, own) = if mono {
            ("monospace", self.monospace.as_deref())
        } else {
            ("proportional", self.proportional.as_deref())
        };
        if !cfg!(feature = "system-fonts") {
            return DrawnFamily::Unloaded {
                toolkit: "egui",
                kind,
                family: own,
            };
        }
        planned_drawing(&self.unavailable, &self.invalid, planned, (kind, own))
    }

    /// How egui draws text of a theme font whose family is `stated`, the monospace font where
    /// `mono`: as [`Self::drawn`] of the family the plan loads for its kind where `stated` is
    /// that family (compared caselessly, as the plan's lookup compares, connector `fonts.rs`).
    /// Another family is drawn in a `FontFamily::Name` the atlas names for it, the face the plan
    /// registered under it at its head (the connector's `fonts::name_faces`, the 0.8.3 spec,
    /// E2): as stated where no note names it; in the platform's substitute its
    /// `FontFamilyUnavailable` note names, registered under the stated family. It keeps the
    /// chain of its kind, so is drawn in that family's face, which the label names with its own
    /// label, where the plan has no face of it (a `FontFamilyUnavailable` note with no
    /// substitute), where its face failed epaint's parse (a `FontDataInvalid` note), and
    /// wherever the build loads no system font (feature `system-fonts` off, no plan).
    pub(crate) fn drawn_at(&self, stated: &str, mono: bool) -> DrawnFamily<'_> {
        let ((planned, label), font) = if mono {
            (&self.mono, "the light variant's typography.monospace")
        } else {
            (&self.body, "the light variant's typography.body")
        };
        if stated.eq_ignore_ascii_case(planned) {
            return self.drawn(planned, mono);
        }
        let chain = DrawnFamily::OtherFont {
            toolkit: "egui",
            font,
            family: label,
        };
        if !cfg!(feature = "system-fonts") {
            return chain;
        }
        let noted = self.unavailable.iter().any(|(family, _)| *family == stated);
        let dropped = self.invalid.contains(&stated);
        match drawn_family(&self.unavailable, stated) {
            Some(substitute) if !dropped => DrawnFamily::Named(substitute),
            _ if noted || dropped => chain,
            _ => DrawnFamily::Stated,
        }
    }

    /// A theme font's `stated` family as a label that says what egui draws
    /// ([`Self::drawn_at`]), the monospace font where `mono`.
    pub(crate) fn label(&self, stated: &str, mono: bool) -> String {
        self.drawn_at(stated, mono).label(stated)
    }

    /// The family of `font`, the text style at the home `path`, as Widget Info's rows show it
    /// (`values::home_value`'s lookup): [`Self::label`], the monospace font's for
    /// `typography.monospace`, the one text style the connector draws in egui's monospace family
    /// (`native_theme_egui::font_plan_from_system`, the connector's `fonts.rs` module doc).
    pub(crate) fn home_label(&self, path: &str, font: &StatedFont) -> String {
        self.label(&font.family, path == "typography.monospace")
    }
}

/// The OS's faces of the theme's family at the weights the showcase draws besides the body's:
/// its semibold face, for the inspector's headings gpui draws `font_semibold()` (parity decision
/// 3), and the face at each weight of each installed 0.8.0 theme's text roles
/// (`native_theme_egui::text_role_weight`), table header (`list.header_label(NONE).weight`) and tab label
/// (`tab.label(NONE).weight`), for the page's section headings, its
/// Typography group, its table and its tabs. Each is `native_theme::fonts::system_face` at its weight, added with
/// `Context::add_font` after every `ThemeAtlas::install`, whose `set_fonts` replaces the
/// definitions: the semibold one under `SEMIBOLD_FAMILY`, the others under [`weight_family`].
/// `add_font` skips a name the loaded fonts already hold (`egui/src/context.rs:2133-2143`), and
/// they still hold the previous install's face when the next install is pending, so each
/// registration takes a name of its own.
#[derive(Default)]
pub(crate) struct Semibold {
    registrations: u64,
    /// The faces of the last registration that failed epaint's parse and were not added: the
    /// family and the weight asked for ([`Semibold::add_face`]).
    invalid: Vec<(String, u16)>,
}

impl Semibold {
    /// After `atlas.install(ctx)`: the faces of the family the connector's font plan registers
    /// for the installed 0.8.0 light theme's body text (§4.6) — the family it names, or the
    /// platform's substitute
    /// where the OS lacks it, as the atlas's notes record ([`drawn_family`]) — where the OS has
    /// them, each where epaint can load it ([`Semibold::add_face`]); none otherwise, and the
    /// text keeps the regular face. One `native_theme::fonts::system_face` per weight
    /// registered.
    pub(crate) fn register(&mut self, ctx: &egui::Context, atlas: &crate::app::OldAtlas) {
        #[cfg(feature = "system-fonts")]
        self.register_with(ctx, atlas, |family, weight, style| {
            native_theme::fonts::system_face(family, weight, style)
                .map(|face| (face.data.to_vec(), face.index))
        });
        #[cfg(not(feature = "system-fonts"))]
        let _ = (ctx, atlas, &mut self.registrations);
    }

    /// [`Semibold::register`] with `face` in place of `native_theme::fonts::system_face`: the
    /// bytes and the face index of the font file of a family at a weight and a slant, `None`
    /// where there is none.
    #[cfg(feature = "system-fonts")]
    pub(crate) fn register_with(
        &mut self,
        ctx: &egui::Context,
        atlas: &crate::app::OldAtlas,
        face: impl Fn(&str, u16, native_theme::FontStyle) -> Option<(Vec<u8>, u32)>,
    ) {
        use native_theme::{TextStated, WidgetState};
        use native_theme_egui::TextRole;

        self.registrations = self.registrations.saturating_add(1);
        self.invalid.clear();
        // The faces the connector's font plan asks for (`native_theme_egui::font_plan_from_system(light)`):
        // the light theme's body text, where it states its family and slant, as the
        // connector's face request reads them, each slant the one `system_face` takes.
        let Some(light) = atlas.resolved(egui::Theme::Light) else {
            return;
        };
        let body = &light.typography.body;
        let style = body.style;
        if !body.stated.contains(TextStated::FAMILY | TextStated::STYLE) {
            return;
        }
        let mut families = vec![(
            crate::SEMIBOLD_WEIGHT,
            egui::FontFamily::Name(SEMIBOLD_FAMILY.into()),
        )];
        // The weights the pages draw text at besides the body's (`weighted_family`): each
        // text role's (`native_theme_egui::text_role_weight`, the section headings and the Typography
        // group), the table header's where stated and the tab
        // label's where stated (`tab_label`), of each
        // scheme's installed theme whose body weight is stated (`native_theme_egui::font_weight`).
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            let Some(t) = atlas.resolved(scheme) else {
                continue;
            };
            let Ok(body_weight) = native_theme_egui::font_weight(t) else {
                continue;
            };
            let header = t.list.header_label(WidgetState::NONE);
            let roles = [
                TextRole::Caption,
                TextRole::SectionHeading,
                TextRole::DialogTitle,
                TextRole::Display,
            ]
            .map(|role| native_theme_egui::text_role_weight(t, role));
            let header = header
                .stated
                .contains(TextStated::WEIGHT)
                .then_some(header.weight);
            let tab = native_theme_egui::role_font_weight(t, native_theme_egui::Role::Tab).ok();
            for weight in roles.into_iter().chain(header).chain(tab) {
                let family = weight_family(weight);
                if weight != body_weight && !families.iter().any(|(_, f)| *f == family) {
                    families.push((weight, family));
                }
            }
        }
        // The family the connector's font plan draws the body in, as `FontPlan::from_system`
        // recorded it: the platform's substitute its `FontFamilyUnavailable` note names where
        // the OS lacks the theme's family, else the theme's own.
        let unavailable = unavailable_families(atlas.notes());
        let drawn = drawn_family(&unavailable, &body.family).unwrap_or(&body.family);
        for (weight, family) in families {
            let Some((bytes, index)) = face(drawn, weight, style) else {
                continue;
            };
            self.add_face(ctx, (drawn, weight), family, bytes, index);
        }
    }

    /// Add `bytes`, the face at `index` of a font file of `drawn.0` at the weight `drawn.1`,
    /// under `family`, at the head of its chain, where epaint can load it ([`epaint_loads`]);
    /// otherwise add nothing and record it in [`Semibold::invalid`] once, however many families
    /// ask for it, as the connector drops a face of its plan that fails the same check and notes
    /// it once (`Note::FontDataInvalid`), so `family` stays unbound and text at that weight is
    /// drawn in the body's face ([`weighted_family`], [`semibold_font`]).
    #[cfg(feature = "system-fonts")]
    pub(crate) fn add_face(
        &mut self,
        ctx: &egui::Context,
        (drawn, weight): (&str, u16),
        family: egui::FontFamily,
        bytes: Vec<u8>,
        index: u32,
    ) {
        if !epaint_loads(&bytes, index) {
            if !self.invalid.iter().any(|(f, w)| f == drawn && *w == weight) {
                self.invalid.push((drawn.to_string(), weight));
            }
            return;
        }
        let mut data = egui::FontData::from_owned(bytes);
        data.index = index;
        // A face with a `wght` axis is set to the weight; a static face ignores it (§8.3).
        data.tweak.coords = native_theme_egui::fonts::weight_coords(weight);
        ctx.add_font(egui::epaint::text::FontInsert::new(
            &format!("{family:?}-{}", self.registrations),
            data,
            vec![egui::epaint::text::InsertFontFamily {
                family,
                priority: egui::epaint::text::FontPriority::Highest,
            }],
        ));
    }

    /// The faces of the last registration that failed epaint's parse and were not added, each
    /// the family and the weight asked for.
    pub(crate) fn invalid(&self) -> &[(String, u16)] {
        &self.invalid
    }
}

/// Whether epaint can load the face at `index` of `bytes`: the parse epaint's `FontFace::new`
/// makes, `skrifa::FontRef::from_index` (`epaint/src/text/font.rs:386-388`), whose failure
/// epaint turns into a panic at the next pass, in release builds too
/// (`epaint/src/text/fonts.rs:990`), and a non-zero `unitsPerEm`, which epaint divides by
/// (`epaint/src/text/font.rs:215-218`). The connector makes the same check before it hands
/// epaint a face of its font plan (`connectors/native-theme-egui/src/fonts.rs`, `parses`), and
/// exports none.
#[cfg(feature = "system-fonts")]
fn epaint_loads(bytes: &[u8], index: u32) -> bool {
    use skrifa::MetadataProvider as _;
    skrifa::FontRef::from_index(bytes, index).is_ok_and(|font| {
        font.metrics(
            skrifa::instance::Size::unscaled(),
            skrifa::instance::LocationRef::default(),
        )
        .units_per_em
            != 0
    })
}

/// `size` in the semibold family where the fonts this pass draws with hold it, else in the
/// proportional one: a `Name` family the fonts do not hold panics at the first text that
/// names it (`epaint/src/text/fonts.rs:1025`), and none is registered where the OS has no
/// such face or feature `system-fonts` is off.
pub(crate) fn semibold_font(ui: &egui::Ui, size: f32) -> egui::FontId {
    let family = egui::FontFamily::Name(SEMIBOLD_FAMILY.into());
    let held = ui
        .ctx()
        .fonts(|f| f.definitions().families.contains_key(&family));
    egui::FontId::new(
        size,
        if held {
            family
        } else {
            egui::FontFamily::Proportional
        },
    )
}

/// The family text at `weight` is drawn in: the proportional one at the body's own weight, the
/// face registered under [`weight_family`] at another where the fonts this pass draws with hold
/// it, and the proportional one where they do not (none is registered where the OS has no such
/// face or feature `system-fonts` is off): a `Name` family the fonts do not hold panics at the
/// first text that names it (`epaint/src/text/fonts.rs:1025`).
pub(crate) fn weighted_family(ui: &egui::Ui, weight: u16, body_weight: u16) -> egui::FontFamily {
    if weight == body_weight {
        return egui::FontFamily::Proportional;
    }
    let family = weight_family(weight);
    let held = ui
        .ctx()
        .fonts(|f| f.definitions().families.contains_key(&family));
    if held {
        family
    } else {
        egui::FontFamily::Proportional
    }
}

/// A page's or the inspector's section heading, in the installed 0.8.0 theme's section-heading
/// role (`typography.headline`, the section divider of `docs/platform-facts.md` §2.19): its
/// size and line height through `native_theme_egui::text_role_font` and `native_theme_egui::text_role_line_height`, its
/// weight through [`weighted_family`], in the text colour ([`role_text`]) — as the iced
/// showcase's section titles are. Without an installed 0.8.0 theme, egui's `Body` size,
/// semibold.
pub(crate) fn heading_text(ui: &egui::Ui, text: impl Into<String>) -> egui::RichText {
    if value(ui, |_| ()).is_none() {
        let size = egui::TextStyle::Body.resolve(ui.style()).size;
        return egui::RichText::new(text)
            .font(semibold_font(ui, size))
            .color(ui.visuals().text_color());
    }
    role_text(ui, native_theme_egui::TextRole::SectionHeading, text)
}

/// `text` one line box tall: the size of the font `ui` sets a widget's text in (its
/// `override_font_id`, else `style`'s) times the installed 0.8.0 theme's line height
/// (`native_theme_egui::line_height`, the body text's), the platform's line box, per call; in
/// `TextStyle::Monospace` the monospace font's own ([`line_box`] of `typography.monospace`:
/// kde-breeze states 16 for Hack beside the body's 18). The connector
/// writes the line box only where it is taller than the font's own row
/// (`Spacing::extra_text_line_spacing`, which egui adds between rows, never above the first); a
/// `TextStyle` is a font and nothing more, so a line box shorter than the row — Adwaita's 1.21 of
/// a Cantarell-sized font — is reachable only per text, `RichText::line_height`
/// (`egui/src/widget_text.rs:174`). Without an installed 0.8.0 theme, the text as it is.
pub(crate) fn lined(
    ui: &egui::Ui,
    text: impl Into<String>,
    style: egui::TextStyle,
) -> egui::RichText {
    let text = egui::RichText::new(text);
    let size = ui
        .style()
        .override_font_id
        .as_ref()
        .map_or_else(|| style.resolve(ui.style()).size, |font| font.size);
    let line = value(ui, |r| {
        if style == egui::TextStyle::Monospace {
            line_box(r, &r.typography.monospace, size)
        } else {
            size * native_theme_egui::line_height(r)
        }
    });
    match line {
        Some(line) => text.line_height(Some(line)),
        None => text,
    }
}

/// A tab's label, one line box tall ([`lined`]), at the weight the installed 0.8.0 theme
/// states for it (`native_theme_egui::role_font_weight(Role::Tab)`, `tab.label(NONE).weight`) where it also
/// states the body's (`native_theme_egui::font_weight`): in the face [`Semibold`] registers at that weight
/// where the fonts hold one, else in the body's ([`weighted_family`]). Where the theme states
/// no tab weight, egui's own: the scope's proportional face, the body's.
pub(crate) fn tab_label(ui: &egui::Ui, text: &'static str) -> egui::RichText {
    let lined = lined(ui, text, egui::TextStyle::Button);
    match value(ui, |r| {
        (
            native_theme_egui::role_font_weight(r, Role::Tab),
            native_theme_egui::font_weight(r),
        )
    }) {
        Some((Ok(weight), Ok(body))) => lined.family(weighted_family(ui, weight, body)),
        _ => lined,
    }
}

/// The line box of text in the 0.8.0 text style `style` of the theme `r`, drawn at `drawn`
/// points: the style's own `line_height` where the theme states one, else `drawn` times the
/// theme's line height (`native_theme_egui::line_height`), as the gpui showcase's `demo::line_box`.
pub(crate) fn line_box(
    r: &native_theme::ResolvedTheme,
    style: &native_theme::TextStyle,
    drawn: f32,
) -> f32 {
    if style.stated.contains(native_theme::TextStated::LINE_HEIGHT) {
        style.line_height
    } else {
        drawn * native_theme_egui::line_height(r)
    }
}

/// A stated row height of the 0.8.0 theme `r` by the control-height rule, as the gpui
/// connector's rows take one (`geometry::row_height_fit`): verbatim at a text scale of 1 or
/// less; above 1 at least `line`, the row's line box at the theme's text size, which its resolve
/// has scaled already, rounded up, with `padding` (the row's top and bottom together) and
/// `rule`, the width of a line drawn inside the row.
pub(crate) fn grown(
    r: &native_theme::ResolvedTheme,
    stated: f32,
    line: f32,
    padding: f32,
    rule: f32,
) -> f32 {
    if r.context.text_scale <= 1.0 {
        return stated;
    }
    stated.max(line.ceil() + padding + rule)
}

/// The home a drawing site hands the connector's fill readers. A drawing site draws egui's own
/// where the reader is `Unmapped` and shows no error, so the home is not read there, as the iced
/// showcase's `DRAWN_FILL`.
const DRAWN_FILL: &str = "a fill a showcase drawing site reads";

/// A part's fill as the page draws it: `native_theme_egui::fill_of`'s colour where the theme states one,
/// `None` where it is unstated, or stated in a form egui cannot paint, as a radial gradient
/// (`Unmapped`, 0.8.0 spec §10 rule 4), egui's own then drawn there.
pub(crate) fn drawn_fill(part: &native_theme::PartStyle) -> Option<egui::Color32> {
    native_theme_egui::fill_of(part, DRAWN_FILL).ok().flatten()
}

/// A part's fill as the page draws it in a state a rule states it for,
/// `native_theme_egui::state_fill_of`'s colour; `None` where no rule states it, or it is `Unmapped`
/// (0.8.0 spec §10 rule 4), egui's own then drawn there.
pub(crate) fn drawn_state_fill(part: &native_theme::PartStyle) -> Option<egui::Color32> {
    native_theme_egui::state_fill_of(part, DRAWN_FILL)
        .ok()
        .flatten()
}

/// A fill a drawing site reads: its home, whether the site reads it where a rule states it for
/// the state ([`drawn_state_fill`]) or wherever stated ([`drawn_fill`]), and the part.
type DrawnPart = (
    &'static str,
    bool,
    fn(&native_theme::ResolvedTheme) -> native_theme::PartStyle,
);

/// Every fill the showcase's own drawing sites read ([`DrawnPart`]): the menu bar
/// (`chrome::menu_panel`), the selected tab's line (`indicator_line`) and an unselected tab's in
/// each state the row draws it in (`indicator_line_at`), the Icons page's
/// skeleton, the toggle's and the edit switch's checked fills (`pages::basic::toggle_on_at`,
/// `edit_look`), and their hovered and pressed ones and the side-panel toggle's, a flat button's,
/// which the widgets crate's button draws (`native_theme_egui_widgets::button::Button`), a
/// toolbar button's at rest ([`toolbar_button`]), the side-panel toggle's checked one
/// (`chrome::toggle_checked`), the Basic
/// list's and the table's frames, their rows and
/// highlights in each state the page shows them in (the widgets crate's `table::Rows::row`: the
/// window focused or not, selected or not, and the list's hovered or not; the table's rows are
/// never hovered), the Basic list's current item (hovered or not), and the
/// table's header, its hovered and pressed sections (`header_section_fill`) and its line;
/// a disabled tab's under the pointer ([`lay_disabled_tabs`]) and a disabled list's; and a notebook row's
/// scroll buttons' in each state ([`notebook_button`]).
const DRAWN_FILLS: &[DrawnPart] = {
    use native_theme::ListVariant::{Plain, Table};
    use native_theme::WidgetState as S;

    use crate::pages::basic::list_query as q;
    const H: S = S::HOVER;
    const P: S = S::PRESSED;
    const SEL: S = S::SELECTED;
    const U: S = S::UNFOCUSED_VIEW;
    const OFF: S = S::DISABLED;
    &[
        ("menu_bar.bar(NONE).fill", false, |r| {
            r.menu_bar.bar(S::NONE)
        }),
        ("tab.indicator(SELECTED).fill", false, |r| {
            r.tab.indicator(SEL)
        }),
        ("tab.tab(DISABLED|HOVER).fill", false, |r| {
            r.tab.tab(OFF | H)
        }),
        ("tab.tab(DISABLED|HOVER|SELECTED).fill", false, |r| {
            r.tab.tab(OFF | H | SEL)
        }),
        ("tab.indicator(DISABLED|SELECTED).fill", false, |r| {
            r.tab.indicator(OFF | SEL)
        }),
        ("tab.indicator(NONE).fill", false, |r| {
            r.tab.indicator(S::NONE)
        }),
        ("tab.indicator(HOVER).fill", false, |r| r.tab.indicator(H)),
        ("tab.indicator(PRESSED).fill", false, |r| r.tab.indicator(P)),
        ("tab.indicator(HOVER|PRESSED).fill", false, |r| {
            r.tab.indicator(H | P)
        }),
        ("tab.indicator(DISABLED).fill", false, |r| {
            r.tab.indicator(OFF)
        }),
        ("tab.indicator(DISABLED|HOVER).fill", false, |r| {
            r.tab.indicator(OFF | H)
        }),
        ("tab.scroll_button(NONE).fill", false, |r| {
            r.tab.scroll_button(S::NONE)
        }),
        ("tab.scroll_button(HOVER).fill", false, |r| {
            r.tab.scroll_button(H)
        }),
        ("tab.scroll_button(PRESSED).fill", false, |r| {
            r.tab.scroll_button(P)
        }),
        ("tab.scroll_button(DISABLED).fill", false, |r| {
            r.tab.scroll_button(OFF)
        }),
        ("list.container(DISABLED).fill", false, |r| {
            r.list.container(q(Plain, OFF))
        }),
        ("list.row(DISABLED).fill", false, |r| {
            r.list.row(q(Plain, OFF))
        }),
        ("list.highlight(DISABLED|SELECTED).fill", true, |r| {
            r.list.highlight(q(Plain, OFF | SEL))
        }),
        ("button.body(NONE).fill", false, |r| r.button.body(S::NONE)),
        ("button.body(CHECKED).fill", true, |r| {
            r.button.body(S::CHECKED)
        }),
        ("button.body(HOVER|CHECKED).fill", false, |r| {
            r.button.body(H | S::CHECKED)
        }),
        ("button.body(PRESSED|CHECKED).fill", false, |r| {
            r.button.body(P | S::CHECKED)
        }),
        ("button.body(CHECKED; variant=Flat).fill", true, |r| {
            r.button
                .body(native_theme::ButtonQuery::flat().with_state(S::CHECKED))
        }),
        (
            "button.body(HOVER|CHECKED; variant=Flat).fill",
            false,
            |r| {
                r.button
                    .body(native_theme::ButtonQuery::flat().with_state(H | S::CHECKED))
            },
        ),
        (
            "button.body(PRESSED|CHECKED; variant=Flat).fill",
            false,
            |r| {
                r.button
                    .body(native_theme::ButtonQuery::flat().with_state(P | S::CHECKED))
            },
        ),
        ("toolbar.button(CHECKED).fill", true, |r| {
            r.toolbar.button(S::CHECKED)
        }),
        ("toolbar.button(HOVER|CHECKED).fill", false, |r| {
            r.toolbar.button(H | S::CHECKED)
        }),
        ("toolbar.button(PRESSED|CHECKED).fill", false, |r| {
            r.toolbar.button(P | S::CHECKED)
        }),
        ("toolbar.button(NONE).fill", false, |r| {
            r.toolbar.button(S::NONE)
        }),
        ("toolbar.button(DISABLED).fill", false, |r| {
            r.toolbar.button(S::DISABLED)
        }),
        ("list.container(NONE).fill", false, |r| {
            r.list.container(q(Plain, S::NONE))
        }),
        ("list.row(NONE).fill", false, |r| {
            r.list.row(q(Plain, S::NONE))
        }),
        ("list.row(SELECTED).fill", false, |r| {
            r.list.row(q(Plain, SEL))
        }),
        ("list.row(HOVER).fill", false, |r| r.list.row(q(Plain, H))),
        ("list.row(HOVER|SELECTED).fill", false, |r| {
            r.list.row(q(Plain, H | SEL))
        }),
        ("list.row(UNFOCUSED_VIEW).fill", false, |r| {
            r.list.row(q(Plain, U))
        }),
        ("list.row(SELECTED|UNFOCUSED_VIEW).fill", false, |r| {
            r.list.row(q(Plain, SEL | U))
        }),
        ("list.row(HOVER|UNFOCUSED_VIEW).fill", false, |r| {
            r.list.row(q(Plain, H | U))
        }),
        ("list.row(HOVER|SELECTED|UNFOCUSED_VIEW).fill", false, |r| {
            r.list.row(q(Plain, H | SEL | U))
        }),
        ("list.item_focus(FOCUSED|FOCUS_VISIBLE).fill", false, |r| {
            r.list.item_focus(q(Plain, S::FOCUSED | S::FOCUS_VISIBLE))
        }),
        (
            "list.item_focus(HOVER|FOCUSED|FOCUS_VISIBLE).fill",
            false,
            |r| {
                r.list
                    .item_focus(q(Plain, H | S::FOCUSED | S::FOCUS_VISIBLE))
            },
        ),
        ("list.highlight(SELECTED).fill", true, |r| {
            r.list.highlight(q(Plain, SEL))
        }),
        ("list.highlight(HOVER).fill", true, |r| {
            r.list.highlight(q(Plain, H))
        }),
        ("list.highlight(HOVER|SELECTED).fill", true, |r| {
            r.list.highlight(q(Plain, H | SEL))
        }),
        ("list.highlight(SELECTED|UNFOCUSED_VIEW).fill", true, |r| {
            r.list.highlight(q(Plain, SEL | U))
        }),
        ("list.highlight(HOVER|UNFOCUSED_VIEW).fill", true, |r| {
            r.list.highlight(q(Plain, H | U))
        }),
        (
            "list.highlight(HOVER|SELECTED|UNFOCUSED_VIEW).fill",
            true,
            |r| r.list.highlight(q(Plain, H | SEL | U)),
        ),
        ("list.container(NONE; variant=Table).fill", false, |r| {
            r.list.container(q(Table, S::NONE))
        }),
        ("list.row(NONE; variant=Table).fill", false, |r| {
            r.list.row(q(Table, S::NONE))
        }),
        ("list.row(SELECTED; variant=Table).fill", false, |r| {
            r.list.row(q(Table, SEL))
        }),
        ("list.row(UNFOCUSED_VIEW; variant=Table).fill", false, |r| {
            r.list.row(q(Table, U))
        }),
        (
            "list.row(SELECTED|UNFOCUSED_VIEW; variant=Table).fill",
            false,
            |r| r.list.row(q(Table, SEL | U)),
        ),
        ("list.highlight(SELECTED; variant=Table).fill", true, |r| {
            r.list.highlight(q(Table, SEL))
        }),
        (
            "list.highlight(SELECTED|UNFOCUSED_VIEW; variant=Table).fill",
            true,
            |r| r.list.highlight(q(Table, SEL | U)),
        ),
        ("list.header(NONE; variant=Table).fill", false, |r| {
            r.list.header(q(Table, S::NONE))
        }),
        ("list.header(HOVER; variant=Table).fill", true, |r| {
            r.list.header(q(Table, H))
        }),
        (
            "list.header(HOVER|PRESSED; variant=Table).fill",
            true,
            |r| r.list.header(q(Table, H | P)),
        ),
        (
            "list.header_separator(NONE; variant=Table).fill",
            false,
            |r| r.list.header_separator(q(Table, S::NONE)),
        ),
    ]
};

/// The fills of [`DRAWN_FILLS`] the theme `r` states in a form egui cannot paint, as a
/// radial gradient, each a [`Note::Unmapped`] at its home, which the Theme tab lists beside
/// the atlas's notes: the drawing site draws egui's own there ([`drawn_fill`],
/// [`drawn_state_fill`]; 0.8.0 spec §10, rule 4).
pub(crate) fn drawn_fills_unmapped(r: &native_theme::ResolvedTheme) -> Vec<Note> {
    DRAWN_FILLS
        .iter()
        .filter_map(|&(home, ruled, part)| {
            let part = part(r);
            let read = if ruled {
                native_theme_egui::state_fill_of(&part, home)
            } else {
                native_theme_egui::fill_of(&part, home)
            };
            read.err().map(|e| Note::unmapped(e.home()))
        })
        .collect()
}

/// The value `build` gives for the installed 0.8.0 theme the window shows
/// (`OldAtlas::shown`: the scheme egui draws, for an inactive window while it is not
/// focused), as the gpui showcase's `support::value`; `None` without an installed 0.8.0
/// theme.
pub(crate) fn value<T>(
    ui: &egui::Ui,
    build: impl FnOnce(&native_theme::ResolvedTheme) -> T,
) -> Option<T> {
    let atlas = crate::app::OldAtlas::from_ctx(ui.ctx())?;
    atlas.shown(ui.ctx()).map(build)
}

/// Whether the rows of a list the showcase paints itself are drawn as a focused list's, `holds`
/// whether one of them has egui's focus, as `table::Table`'s are (`Table::focused`): where the
/// theme states `list.interaction` a press gives the list the focus, so while it has it; where it
/// states none egui gives none at a click, so unless the window is inactive or another widget
/// has the focus.
pub(crate) fn rows_focused(ui: &egui::Ui, holds: bool) -> bool {
    let stated = value(ui, |r| r.list.interaction).flatten().is_some();
    holds || !stated && ui.input(|i| i.focused) && ui.memory(egui::Memory::focused).is_none()
}

/// One of the layout metrics of the installed 0.8.0 theme (`layout.widget_gap`,
/// `container_margin` or `window_margin`; [`section_gap`] is the fourth), as `build` reads it from
/// the theme's layout: `None` where the theme states none, and without an installed 0.8.0 theme, as the
/// gpui showcase's `support::metric`.
pub(crate) fn metric(
    ui: &egui::Ui,
    build: fn(&native_theme::LayoutMetrics) -> Option<f32>,
) -> Option<f32> {
    value(ui, |r| build(&r.layout)).flatten()
}

/// The space between two sections of a page under the 0.8.0 theme `r`: `layout.section_gap`, and
/// where the theme states none (macos-tahoe) one line of its body text, the three showcases' own
/// (`native_theme_showcase_support::section_gap`).
pub(crate) fn section_gap(r: &native_theme::ResolvedTheme) -> f32 {
    let body = &r.typography.body;
    native_theme_showcase_support::section_gap(
        r.layout.section_gap,
        line_box(r, body, body.size_px),
    )
}

/// What Widget Info says of a section's heading where the installed 0.8.0 theme states no
/// `layout.section_gap`; `None` where it states one, and without a theme.
pub(crate) fn section_gap_note(ui: &egui::Ui) -> Option<String> {
    value(ui, |r| {
        r.layout.section_gap.is_none().then(|| {
            format!(
                "not stated by the theme (layout.section_gap): {}px, a line of the body's text, \
                 the showcase's own",
                section_gap(r)
            )
        })
    })
    .flatten()
}

/// `add`, a flat button the showcase lays itself in a `Role::Button` scope (the tab row's page
/// menu, an `egui::Button` with `frame_when_inactive(false)`), laid as the widgets crate's flat
/// button (`native_theme_egui_widgets::button::Button`, `ButtonKind::Flat`), the status bar's
/// side-panel toggle, lays itself: Ghost ([`ghost`]) inside `button.body(NONE; variant=Flat).margin`,
/// each side in whole points where the installed 0.8.0 theme states it. It is padded by the
/// scope's own `spacing.button_padding` and at least the scope's `interact_size.y` high.
pub(crate) fn flat_box<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let margin = value(ui, |r| {
        r.button.body(native_theme::ButtonQuery::flat()).margin
    })
    .map_or(egui::Margin::ZERO, |m| {
        let sides = [m.top, m.right, m.bottom, m.left].map(Some);
        native_theme_egui::convert::to_margin(egui::Margin::ZERO, sides)
    });
    let laid = egui::Frame::NONE.outer_margin(margin).show(ui, |ui| {
        ghost(ui);
        add(ui)
    });
    laid.inner
}

/// A line between two groups of a tool bar, in a «toolbar» scope's row, as high as `items`, the
/// items beside it: `toolbar.separator`'s fill, width and the room its margin gives it at both
/// sides, asked with `DISABLED` in a disabled `Ui` (kde-breeze K239); egui's own separator where
/// the theme states no fill or no width. Where the theme lays lines as Qt's raster does
/// (`layout.raster_rule` `QtRaster`) and the line is thinner than a device pixel, it is one
/// device column, floor(s × x) with x its column at scale 1, at the pen's share of its colour
/// (kde-more.md K239, K397; `native_theme_egui::pixels::ThinPen`).
pub(crate) fn tool_separator(ui: &mut egui::Ui, items: egui::Rangef) -> egui::Response {
    use native_theme::WidgetState as S;
    let state = if ui.is_enabled() {
        S::NONE
    } else {
        S::DISABLED
    };
    let stated = value(ui, |r| {
        let part = r.toolbar.separator(state);
        let width = part.min_size[0].filter(|w| w.is_finite() && *w > 0.0)?;
        Some((drawn_fill(&part)?, width, part.margin))
    });
    let Some((fill, width, margin)) = stated.flatten() else {
        return ui.add(egui::Separator::default().vertical());
    };
    let room = egui::vec2(margin.left + width + margin.right, items.span());
    let (rect, response) = ui.allocate_exact_size(room, egui::Sense::hover());
    let left = rect.left() + margin.left;
    let down = items.min + margin.top..=items.max - margin.bottom;
    let qt = value(ui, |r| r.layout.raster_rule) == Some(Some(native_theme::RasterRule::QtRaster));
    let ppp = ui.pixels_per_point();
    let thin = qt
        .then(|| native_theme_egui::pixels::ThinPen::at(left, width, ppp))
        .flatten();
    let (line, fill) = match thin {
        Some(pen) => {
            let (first, past) = pen.across();
            let s = native_theme_egui::pixels::device_scale(ppp);
            let column = (first / s) as f32..=(past / s) as f32;
            (egui::Rect::from_x_y_ranges(column, down), pen.color(fill))
        }
        None => (egui::Rect::from_x_y_ranges(left..=left + width, down), fill),
    };
    ui.painter()
        .rect_filled(line, egui::CornerRadius::ZERO, fill);
    response
}

/// Make the rest of `ui`, a «toolbar» scope inside
/// `native_theme_egui_widgets::button::in_tool_margin`, a toolbar button's: Ghost ([`ghost`]),
/// its own height, its content and padding, inside `toolbar.button(NONE).margin` where the theme
/// states one, centred in the row, the odd point below (kde-more.md K266), padded by the scope's own
/// `spacing.button_padding`, which the connector writes from `toolbar.button(NONE).padding` where
/// the theme states it, else from `button.body(NONE).padding`, with the line's width
/// (`native-theme-egui` style/base.rs, `button_padding_of`), outlined under the pointer and pressed
/// as the scope states (0.8.0 spec §10, rule 0), filled at rest in `toolbar.button(NONE).fill` where the installed 0.8.0
/// theme `r` states it ([`tool_rest_fill`]), as the connector's toolbar cell fills the scope's
/// resting entry, and transparent where it states none. Returns whether it is filled at rest, so
/// that a `Button::frame_when_inactive(false)` is framed at rest there. Its corners are the
/// scope's, `toolbar.button(NONE).corners` where stated.
pub(crate) fn toolbar_button(ui: &mut egui::Ui, r: Option<&native_theme::ResolvedTheme>) -> bool {
    ghost(ui);
    let rest = tool_rest_fill(r);
    if let Some(fill) = rest {
        ui.visuals_mut().widgets.inactive.weak_bg_fill = fill;
    }
    rest.is_some()
}

/// The fill `toolbar.button(NONE).fill` of the installed 0.8.0 theme `r` states for a toolbar
/// button at rest ([`drawn_fill`]), where it shows: one stated as none (kde-breeze,
/// kde-more.md K268) is no fill, as the widgets crate's tool button reads it.
pub(crate) fn tool_rest_fill(r: Option<&native_theme::ResolvedTheme>) -> Option<egui::Color32> {
    r.and_then(|r| drawn_fill(&r.toolbar.button(native_theme::WidgetState::NONE)))
        .filter(|fill| fill.a() > 0)
}

/// `button`, a toolbar button the showcase lays itself (an `egui::Button` inside
/// `native_theme_egui_widgets::button::in_tool_margin`), at least `toolbar.button(NONE).min_size`
/// of the installed 0.8.0 theme `r` each way it states one (adwaita's image button 34 x 34,
/// gnome-black-box.md GN-51), as the widgets crate's tool button takes it; where it states none,
/// and without an installed 0.8.0 theme, egui's own, none (`egui::Button::new`'s `min_size`).
/// One that shows its icon alone (`icon_alone`) is at least `toolbar.image_button_width` wide where
/// the theme states it, the padding of `ui`, the button's own, then its resting line alone beside
/// the icon, as the widgets crate's tool button lays one (macos-rows.md MAC-60.59).
pub(crate) fn tool_least_size<'a>(
    ui: &mut egui::Ui,
    button: egui::Button<'a>,
    r: Option<&native_theme::ResolvedTheme>,
    icon_alone: bool,
) -> egui::Button<'a> {
    let stated = |v: Option<f32>| v.filter(|v| v.is_finite() && *v > 0.0);
    let rest = r.map(|r| r.toolbar.button(native_theme::WidgetState::NONE));
    let least = rest.as_ref().map(|rest| rest.min_size.map(stated));
    let image = r
        .filter(|_| icon_alone)
        .and_then(|r| stated(r.toolbar.image_button_width));
    let least = match (rest, image) {
        (Some(rest), Some(image)) => {
            let [_, right, _, left] = native_theme_egui::edge_strokes_of(&rest);
            let drawn = [right, left].into_iter().flatten();
            ui.spacing_mut().button_padding.x = drawn.map(|line| line.width).fold(0.0, f32::max);
            least.map(|[width, height]| [Some(width.map_or(image, |w| w.max(image))), height])
        }
        _ => least,
    };
    match least {
        None | Some([None, None]) => button,
        Some([width, height]) => {
            let own = egui::Vec2::ZERO;
            button.min_size(egui::vec2(width.unwrap_or(own.x), height.unwrap_or(own.y)))
        }
    }
}

/// The height a tool button of `rect`, its frame, takes in its bar's row: the frame and the
/// margin above and below it, in the whole points the widgets crate lays it in
/// (`native_theme_egui_widgets::button::in_tool_margin`): `toolbar.button(NONE).margin` of the
/// installed 0.8.0 theme `r`, or `button.body(NONE).margin` for one drawn as a push button
/// (`pushed`, [`text_tool_pushed`]), none on a side the theme states none on.
pub(crate) fn tool_box_height(
    rect: egui::Rect,
    r: Option<&native_theme::ResolvedTheme>,
    pushed: bool,
) -> f32 {
    use native_theme::{PartStated, WidgetState as S};
    let margin = r.map(|r| {
        let part = if pushed {
            r.button.body(S::NONE)
        } else {
            r.toolbar.button(S::NONE)
        };
        let side = |bit, v: f32| part.stated.contains(bit).then_some(v.max(0.0));
        let sides = [
            side(PartStated::MARGIN_TOP, part.margin.top),
            None,
            side(PartStated::MARGIN_BOTTOM, part.margin.bottom),
            None,
        ];
        native_theme_egui::convert::to_margin(egui::Margin::ZERO, sides)
            .sum()
            .y
    });
    rect.height() + margin.unwrap_or_default()
}

/// `image`, a tool button's icon fitted in `size` square ([`role_image`]), in that square: the
/// image in its own shape in the middle of it, as `chrome::place_icon` places the icon. egui lays
/// an image in the size it fits to, which is no square for an icon that is not, an SF Symbol's
/// raster (on CI's macOS runner `pencil` drawn wider than it is tall, `doc.on.doc` taller than
/// wide), so a button of it alone would be as high and as wide as that shape and not as the
/// theme's icon size.
pub(crate) fn in_icon_square(image: egui::Image<'static>, size: f32) -> egui::Atom<'static> {
    let square = egui::ContainerAtom::new(image)
        .min_size(egui::Vec2::splat(size))
        .align2(egui::Align2::CENTER_CENTER);
    egui::Atom::container(square)
}

/// Whether a toolbar's button showing its text alone, no icon, is drawn as a push button: where
/// the installed 0.8.0 theme `r` states `toolbar.text_button_as_push_button` (adwaita,
/// gnome-black-box.md GN-51), the push button's look, padding, margin and least size, as the
/// widgets crate's tool button draws such a button (`ButtonKind::Tool`), and the gpui and iced
/// showcases theirs; without an installed 0.8.0 theme, a toolbar button's.
pub(crate) fn text_tool_pushed(r: Option<&native_theme::ResolvedTheme>) -> bool {
    r.is_some_and(|r| r.toolbar.text_button_as_push_button == Some(true))
}

/// What a toolbar's button drawn as a push button ([`text_tool_pushed`]) notes.
pub(crate) const PUSHED_TOOL_NOTE: (&str, &str) = (
    "form",
    "a push button, as the theme draws a toolbar's button of a text and no icon \
     (toolbar.text_button_as_push_button): the widgets crate's tool button, in button.body and \
     button.label",
);

/// Make the rest of `ui`, a «toolbar» scope in `RoleVariant::Disabled` inside
/// `native_theme_egui_widgets::button::in_tool_margin`, a disabled toolbar button's: Ghost
/// ([`ghost`]), its own height, centred in the row, and padded as [`toolbar_button`]'s, that keeps the fill the connector's Disabled toolbar cell gives the
/// scope's resting entry, which egui draws a disabled button in,
/// `toolbar.button(DISABLED).fill` where a rule states it for the state, else the Normal cell's
/// `toolbar.button(NONE).fill`, wherever the installed 0.8.0 theme `r` states a fill for
/// `DISABLED` that shows ([`drawn_fill`]), and Ghost, transparent, where it states none, or one as
/// none (kde-breeze, kde-more.md K223). Returns whether it
/// is filled. Its corners are the scope's, `toolbar.button(DISABLED).corners` where a rule states
/// it for the state, else `toolbar.button(NONE).corners` where stated; egui fades it all by the
/// scope's `disabled_alpha` (`Ui::disable`), 1 where the theme states a disabled label of its own
/// colour.
pub(crate) fn disabled_toolbar_button(
    ui: &mut egui::Ui,
    r: Option<&native_theme::ResolvedTheme>,
) -> bool {
    let cell = ui.visuals().widgets.inactive.weak_bg_fill;
    ghost(ui);
    let filled = r
        .and_then(|r| drawn_fill(&r.toolbar.button(native_theme::WidgetState::DISABLED)))
        .is_some_and(|fill| fill.a() > 0);
    if filled {
        ui.visuals_mut().widgets.inactive.weak_bg_fill = cell;
    }
    filled
}

/// A widget's state in a response, as a look drawn from its previous response keeps it:
/// `(hovered, pressed)`, or `(hovered, pressed, focused)` for a widget whose focused look is
/// its own.
pub(crate) trait ResponseState: Copy + Default + PartialEq + Send + Sync + 'static {
    /// The state `response` is in.
    fn of(response: &egui::Response) -> Self;
}

impl ResponseState for (bool, bool) {
    fn of(response: &egui::Response) -> Self {
        (response.hovered(), response.is_pointer_button_down_on())
    }
}

impl ResponseState for (bool, bool, bool) {
    fn of(response: &egui::Response) -> Self {
        (
            response.hovered(),
            response.is_pointer_button_down_on(),
            response.has_focus(),
        )
    }
}

/// The state of the widget `key` names in its previous response, as [`remember_state`] kept it
/// in the page's memory; none of its flags before its first response.
pub(crate) fn previous_state<S: ResponseState>(ui: &egui::Ui, key: egui::Id) -> S {
    ui.ctx().data(|d| d.get_temp::<S>(key)).unwrap_or_default()
}

/// Keep `response`'s state under `key` for the next pass, `was` the one [`previous_state`] gave
/// this pass; where it changed, one more pass, which draws the look of the state it is in now.
pub(crate) fn remember_state<S: ResponseState>(
    ui: &egui::Ui,
    key: egui::Id,
    was: S,
    response: &egui::Response,
) {
    let now = S::of(response);
    if now != was {
        ui.ctx().request_repaint();
    }
    ui.ctx().data_mut(|d| d.insert_temp(key, now));
}

/// The colour `toolbar.button_icon(<state>).color` of the installed 0.8.0 theme `r` states for a
/// toolbar button's icon in the state `(hovered, pressed)` of its previous response: pressed
/// `PRESSED`, else hovered `HOVER`, else at rest, where the theme states it; checked
/// (`checked`), the theme's answer for that state with `CHECKED` (`(<state> | CHECKED)`).
/// egui has no treatment of `CHECKED` for a button's image: a selected button changes only its
/// fills and text stroke (egui 0.38.0 `theme/default_style.rs`, `StyleProvider<ButtonStyle>`,
/// its `Button::CLASS_SELECTED` arm), and it draws the image as it is loaded
/// (`Button::image_tint_follows_text_color` is off by default, `widgets/button.rs`), so the icon takes the plain query's answer wherever it is stated,
/// a colour stated at rest holding in every state no rule states one for (0.8.0 spec §10, rule 0).
/// `None` where it states none, or none is installed, and the icon keeps the colour it is
/// loaded in. Never the label's: no rule makes the icon take it.
pub(crate) fn tool_icon_color(
    r: Option<&native_theme::ResolvedTheme>,
    (hovered, pressed): (bool, bool),
    checked: bool,
) -> Option<egui::Color32> {
    use native_theme::{IconStated, WidgetState};
    let r = r?;
    let state = if pressed {
        WidgetState::PRESSED
    } else if hovered {
        WidgetState::HOVER
    } else {
        WidgetState::NONE
    };
    let state = if checked {
        state | WidgetState::CHECKED
    } else {
        state
    };
    let icon = r.toolbar.button_icon(state);
    icon.stated
        .contains(IconStated::COLOR)
        .then(|| icon_colour(&icon))
}

/// The colour `toolbar.button_icon(DISABLED).color`, at its stated opacity, of the installed 0.8.0 theme `r` states for
/// a disabled toolbar button's icon, only where a rule states it for `DISABLED` (asked alone,
/// 0.8.0 spec §2, `from_state`), as [`tool_icon_color`] takes a checked one's: a colour stated at
/// rest is not the disabled state's. The icon loads in it, and egui fades the disabled button, the
/// icon with it, by the scope's `disabled_alpha` (`Ui::disable`). `None` where no rule states it,
/// and the icon loads in the scope's text colour, `toolbar.button_label(NONE).color` where
/// stated, which egui fades the same way, its own treatment of the state (0.8.0 spec §10, rule 0).
pub(crate) fn disabled_tool_icon_color(r: &native_theme::ResolvedTheme) -> Option<egui::Color32> {
    use native_theme::{IconStated, WidgetState};
    let icon = r.toolbar.button_icon(WidgetState::DISABLED);
    icon.from_state
        .contains(IconStated::COLOR)
        .then(|| icon_colour(&icon))
}

/// The colour of `icon`, its grey where its theme states `IconRenderingMode::Grayscale`, at the
/// stated opacity: kde-breeze's disabled icons are their grey at half of it.
pub(crate) fn icon_colour(icon: &native_theme::IconStyle) -> egui::Color32 {
    let colour = native_theme_egui::to_color32(if is_greyed(icon) {
        native_theme::icons::gray(icon.color)
    } else {
        icon.color
    });
    at_icon_opacity(colour, icon)
}

/// Whether the theme states that `icon` is drawn in the greys of its colours.
pub(crate) fn is_greyed(icon: &native_theme::IconStyle) -> bool {
    use native_theme::{IconRenderingMode, IconStated};
    icon.stated.contains(IconStated::RENDERING_MODE)
        && matches!(icon.rendering_mode, IconRenderingMode::Grayscale)
}

/// `colour` at the opacity the theme states for `icon`, as it is where it states none.
fn at_icon_opacity(colour: egui::Color32, icon: &native_theme::IconStyle) -> egui::Color32 {
    let stated = icon.stated.contains(native_theme::IconStated::OPACITY);
    if stated && icon.opacity.is_finite() {
        colour.gamma_multiply(icon.opacity.clamp(0.0, 1.0))
    } else {
        colour
    }
}

/// The picture of a disabled toolbar button's icon where the installed 0.8.0 theme `r` draws it
/// in the greys of its colours (`toolbar.button_icon(DISABLED)`'s `IconRenderingMode::Grayscale`,
/// as KDE's icon loader does, kde-more.md K224): the picture the enabled button shows, an icon of
/// one colour loaded in the enabled icon's ([`tool_icon_color`]) or else its label's, in its
/// greys, at the stated opacity. The colour stated for `DISABLED` is not its: that is the grey of
/// an icon in a tool bar, which KDE letters in the bar's own disabled text before it greys it, and
/// the button this is for, the Basic page's Save, stands alone. `None` where the theme states no
/// such mode or the icon has no greys.
pub(crate) fn disabled_tool_gray_image(
    ui: &egui::Ui,
    r: &native_theme::ResolvedTheme,
    (role, set): (IconRole, IconSet),
    icon_theme: Option<&str>,
    size: f32,
) -> Option<egui::Image<'static>> {
    let icon = r.toolbar.button_icon(native_theme::WidgetState::DISABLED);
    if !is_greyed(&icon) {
        return None;
    }
    let mut key = chrome_key(icons::IconKey::role(role, set), ui, icon_theme, size);
    let label = r.toolbar.button_label(native_theme::WidgetState::NONE);
    let enabled = tool_icon_color(Some(r), (false, false), false)
        .or_else(|| native_theme_egui::text_color_of(&label));
    if let Some(colour) = enabled {
        key = key.tint(colour);
    }
    Some(
        icons::custom_icon_to_gray_image(ui.ctx(), &role, &key)?
            .fit_to_exact_size(egui::Vec2::splat(size))
            .tint(at_icon_opacity(egui::Color32::WHITE, &icon)),
    )
}

/// The one colour an OS icon theme's icon on a disabled toolbar button is drawn in over its own
/// ([`role_image_in`]), as gpui draws an `Icon` in its one colour: [`disabled_tool_icon_color`]
/// where a rule states it, else `toolbar.button_label(DISABLED).color` where a rule states it for
/// `DISABLED` (asked alone, 0.8.0 spec §2, `from_state`), the label the toolbar's Disabled cell
/// letters the button in. `None` where neither, and the icon keeps the colours it loads in. An
/// icon the theme draws in its greys is [`disabled_tool_gray_image`]'s.
pub(crate) fn disabled_tool_tint(r: &native_theme::ResolvedTheme) -> Option<egui::Color32> {
    use native_theme::WidgetState;
    disabled_tool_icon_color(r).or_else(|| {
        native_theme_egui::state_text_color_of(&r.toolbar.button_label(WidgetState::DISABLED))
    })
}

/// What `load` gives in `ui` with the text colour `colour` where it is `Some`, so that an icon it
/// loads ([`role_image`], [`named_image`]), which takes the `Ui`'s text colour, is loaded in that
/// colour; `ui`'s own text colour stays after it.
pub(crate) fn loaded_in<T>(
    ui: &mut egui::Ui,
    colour: Option<egui::Color32>,
    load: impl FnOnce(&egui::Ui) -> T,
) -> T {
    let Some(colour) = colour else {
        return load(ui);
    };
    let own = ui.visuals().override_text_color;
    ui.visuals_mut().override_text_color = Some(colour);
    let loaded = load(ui);
    ui.visuals_mut().override_text_color = own;
    loaded
}

/// The height egui gives an icon-only tool button with a `size` tall icon in a `Role::Button`
/// scope over `ui`, padded by the scope's own `button_padding.y`: the icon
/// and, above and below it, the padding as egui frames a button, its inner margin whole points,
/// the padding rounded less the resting border's width rounded
/// (`Margin::from`, epaint 0.38.0 `margin.rs`, `impl From<Vec2> for Margin`;
/// `Frame::apply_stroke_and_expansion_without_layout_shift`, egui 0.38.0
/// `containers/frame.rs`), and the border's own width outside it
/// (`Frame::total_margin`). Without an installed atlas, the scope is `ui`'s own style.
pub(crate) fn tool_button_height(ui: &egui::Ui, size: f32) -> f32 {
    let mut style = (**ui.style()).clone();
    if let Some(modifier) = role_modifier(ui, Role::Button, RoleVariant::Normal) {
        modifier.apply(&mut style);
    }
    let padding = style.spacing.button_padding.y;
    let border = style.visuals.widgets.inactive.bg_stroke.width;
    size + 2.0 * (padding.round() + (-border).round() + border)
}

/// A toolbar button's icon size, `toolbar.button_icon(NONE).size`, where the installed 0.8.0
/// theme `r` states it; `None` where it does not, or none is installed: the button then shows
/// its label in place of its icon.
pub(crate) fn tool_icon_size(r: Option<&native_theme::ResolvedTheme>) -> Option<f32> {
    let icon = r?.toolbar.button_icon(native_theme::WidgetState::NONE);
    icon.stated
        .contains(native_theme::IconStated::SIZE)
        .then_some(icon.size)
}

/// `icons.sizes.small` of the installed 0.8.0 theme the window shows, the size of the chrome's
/// small icons (the status bar's toggle, the page menu's caret, a dialog's close button, the
/// error banner's icon); `None` where it states none, or none is installed: each then shows its
/// label in place of its icon, or the banner its text alone.
pub(crate) fn small_icon_size(ui: &egui::Ui) -> Option<f32> {
    value(ui, |r| r.icons.sizes.small).flatten()
}

/// Text in the installed 0.8.0 theme's text role `role`, its
/// size and line height through `native_theme_egui::text_role_font` and `native_theme_egui::text_role_line_height`, which
/// the theme's resolve has scaled already, its weight through [`weighted_family`], in the text
/// colour; without an installed 0.8.0 theme, egui's `Body` text.
pub(crate) fn role_text(
    ui: &egui::Ui,
    role: native_theme_egui::TextRole,
    text: impl Into<String>,
) -> egui::RichText {
    let colour = ui.visuals().text_color();
    let text = egui::RichText::new(text).color(colour);
    let Some((size, line_height, weight, body_weight)) = value(ui, |r| {
        (
            native_theme_egui::text_role_font(r, role).size,
            native_theme_egui::text_role_line_height(r, role),
            native_theme_egui::text_role_weight(r, role),
            native_theme_egui::font_weight(r),
        )
    }) else {
        return text;
    };
    let family = match body_weight {
        Ok(body_weight) => weighted_family(ui, weight, body_weight),
        Err(_) => egui::FontFamily::Proportional,
    };
    text.font(egui::FontId::new(size, family))
        .line_height(Some(line_height))
}

/// Where [`tab_bar`] keeps the shown part of the selected tab of the row `element` for what is
/// drawn after the tabs in the same pass (the line under them, open under it).
pub(crate) fn selected_tab_id(element: &str) -> egui::Id {
    egui::Id::unique(("selected tab", element))
}

/// A row of tabs, as `tab_bar` draws it.
pub(crate) struct TabBar<'a, T> {
    /// The row's kind, recorded as a container.
    pub kind: &'static str,
    /// Each tab's kind.
    pub tab_kind: &'static str,
    pub tabs: &'a [(T, &'static str)],
    pub current: T,
    /// The row's padding on its top, right, bottom and left side, where the caller has one
    /// ([`tab_bar_padding`]); none on a side left `None`, nor in a `QTabBar` that stands alone,
    /// whose tabs fill it: the padding is where a `QTabWidget` lays its bar (kde-more.md K249,
    /// K814).
    pub padding: [Option<f32>; 4],
    /// Whether the tabs scroll sideways where the row is too narrow for them, as the page
    /// tabs do; the trailing widgets stay at the row's right end.
    pub scroll: bool,
    /// Whether the strip spans the width it is given (the page and inspector tab rows), or is
    /// as wide as its tabs (the Basic page's), which then wrap onto a further line where the
    /// row is too narrow for them, as the page's other rows do.
    pub full_width: bool,
    /// The row's element in `docs/showcase-elements.toml`, and its tabs', in order: a tab past
    /// the end of `tab_elements` is not one of the list's.
    pub element: &'static str,
    pub tab_elements: &'a [&'static str],
    /// Whether the bar stands alone, no page under it (the Basic page's): a `QTabBar`'s line then
    /// lies under its tabs ([`bar_alone_line`]), not in a row below them.
    pub alone: bool,
    /// The chosen icon set and freedesktop icon theme the arrows of a row's scroll buttons are
    /// loaded from where it scrolls as GTK's notebook ([`notebook_button`]); `None` draws the
    /// buttons with no arrow.
    pub icons: Option<(IconSet, Option<&'a str>)>,
}

/// A tab row's padding, laid from the tab widget's own place: `tab.bar(NONE).padding` where the
/// theme states it (kde-breeze: the first tab 1 in from the widget's leading edge framed,
/// kde-more.md K814), `None` on a side it leaves unstated.
pub(crate) fn tab_bar_padding(ui: &egui::Ui) -> [Option<f32>; 4] {
    value(ui, |r| {
        native_theme_egui::padding_of(&r.tab.bar(native_theme::WidgetState::NONE))
    })
    .unwrap_or([None; 4])
}

/// Where the line under a tab bar with a page under it was laid in this pass, the bar's
/// `element`'s ([`tab_bar`]), for the page to place it.
pub(crate) fn page_line_id(element: &str) -> egui::Id {
    egui::Id::unique(("tab bar page line", element))
}

/// The line under a tab bar with a page under it, `tab.bar(NONE).stroke`'s bottom side
/// (`DISABLED`'s in a disabled bar) where the theme states the bar's stroke and the side, with
/// the selected tab's left and right side lines, `tab.tab(SELECTED).stroke`'s; `None` where it
/// states none or no width.
fn bar_page_line(
    ui: &egui::Ui,
    enabled: bool,
) -> Option<(egui::Stroke, Option<[Option<egui::Stroke>; 2]>)> {
    use native_theme::WidgetState as S;
    let state = if enabled { S::NONE } else { S::DISABLED };
    let line = value(ui, |r| {
        let bar = r.tab.bar(state);
        let [_, _, bottom, _] = native_theme_egui::edge_strokes_of(&bar);
        bottom.filter(|_| bar.stated.contains(native_theme::PartStated::STROKE))
    })
    .flatten()
    .filter(|line| line.width > 0.0)?;
    let sides = value(ui, |r| {
        let [_, right, _, left] = native_theme_egui::edge_strokes_of(&r.tab.tab(S::SELECTED));
        [left, right]
    });
    Some((line, sides))
}

/// `tab`'s columns inside its left and right `sides`' lines, where it has them.
fn inside_side_lines(tab: egui::Rect, sides: Option<[Option<egui::Stroke>; 2]>) -> egui::Rect {
    let Some([left, right]) = sides else {
        return tab;
    };
    let mut inside = tab;
    if let Some(left) = left {
        inside.min.x += left.width;
    }
    if let Some(right) = right {
        inside.max.x -= right.width;
    }
    inside
}

/// `row` filled in `colour` but where `open` crosses it.
fn paint_open_line(
    painter: &egui::Painter,
    row: egui::Rect,
    colour: egui::Color32,
    open: Option<egui::Rect>,
) {
    match open.map(|tab| tab.x_range().intersection(row.x_range())) {
        Some(gap) if gap.span() > 0.0 => {
            for span in [
                egui::Rangef::new(row.left(), gap.min),
                egui::Rangef::new(gap.max, row.right()),
            ] {
                if span.span() > 0.0 {
                    let part = egui::Rect::from_x_y_ranges(span, row.y_range());
                    painter.rect_filled(part, egui::CornerRadius::ZERO, colour);
                }
            }
        }
        _ => {
            painter.rect_filled(row, egui::CornerRadius::ZERO, colour);
        }
    }
}

/// The line a tab bar standing alone lies on, `tab.bar(NONE).stroke`'s bottom side
/// (`DISABLED`'s in a disabled bar), where the theme states the side and lays the bar as Qt's
/// `QTabBar` (`tab.layout` `TabLayout::QTabBar`): across the bar's device columns
/// (`native_theme_egui::pixels::DeviceBox::of_widget`), laid before the tabs, so their fills
/// cover it. At 1 and above on the bar's last device row in the line's colour (kde-more.md
/// K249); below 1, where the theme lays lines as Qt's raster does (`layout.raster_rule`
/// `QtRaster`), Qt's aliased thin pen at the bar's bottom, the row floor(s × y) at the pen's
/// share of its colour, cut to the bar's device rows (K440: the line drawn at the bar's height,
/// clipped by the bar; K239, K397: such a pen's row and share). `None` where the theme states
/// no such line or a value cannot be laid.
fn bar_alone_line(ui: &egui::Ui, bar: egui::Rect, enabled: bool) -> Option<egui::Shape> {
    use native_theme::WidgetState as S;
    use native_theme_egui::pixels::{DeviceBox, ThinPen};
    let state = if enabled { S::NONE } else { S::DISABLED };
    let (line, qt) = value(ui, |r| {
        let alone = r.tab.layout == Some(native_theme::TabLayout::QTabBar);
        let [_, _, bottom, _] = native_theme_egui::edge_strokes_of(&r.tab.bar(state));
        let qt = r.layout.raster_rule == Some(native_theme::RasterRule::QtRaster);
        bottom.filter(|_| alone).map(|line| (line, qt))
    })??;
    if !(line.width > 0.0 && line.color.a() > 0) {
        return None;
    }
    let ppp = ui.pixels_per_point();
    let device = DeviceBox::of_widget(bar, ppp)?;
    let thin = qt
        .then(|| ThinPen::at(bar.bottom(), line.width, ppp))
        .flatten();
    let (row, colour) = match thin {
        Some(pen) => (pen.across(), pen.color(line.color)),
        None => ((device.y.1 - 1.0, device.y.1), line.color),
    };
    let rect = DeviceBox::new(device.x, row, ppp)
        .intersect(device)
        .to_rect()?;
    Some(egui::Shape::rect_filled(
        rect,
        egui::CornerRadius::ZERO,
        colour,
    ))
}

/// The selected tab's line: its colour, its thickness, and the edge it lies along, the tab's
/// top one or else its bottom one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TabLine {
    pub colour: egui::Color32,
    pub width: f32,
    pub top: bool,
}

/// What a row of tabs ([`tab_bar`]) draws beyond what its `Role::Tab` scope carries, read from
/// the installed 0.8.0 theme ([`TabLook::of`]): the page and inspector tab rows' and the Basic
/// page's.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TabLook {
    /// The least tab width, which egui's `Button` never reads from the style.
    pub min_width: f32,
    /// What the row's Widget Info names for the gap where the theme states none.
    pub gap_unstated: Option<&'static str>,
    /// The selected tab's line, where the theme states one ([`tab_indicator`]).
    pub line: Option<TabLine>,
    /// The radius the selected tab's bottom corners curve out by into the bar, where the theme
    /// states a positive, finite one ([`tab_flares`]).
    pub flare: Option<f32>,
    /// Whether the selected tab is open to its page: no line along its bottom ([`open_to_page`]).
    pub open: bool,
    /// The selected tab's top corners' radius as the theme states it ([`stated_top_radius`]),
    /// which egui's whole-point `CornerRadius` cannot hold, for the tab laid as Qt's below 1.
    pub open_radius: Option<f32>,
    /// A tab's label, one line box tall, at the tab's weight ([`tab_label`]).
    pub label: fn(&egui::Ui, &'static str) -> egui::RichText,
    /// The focus line under a focused tab's label, by whether the tab is selected and whether
    /// its focus followed a key ([`focus_lines`]).
    pub focus: [[Option<native_theme_egui::FocusUnderline>; 2]; 2],
    /// Whether the bar's focus is always the selected tab's ([`focus_on_selected`]).
    pub one_stop: bool,
}

/// Whether `tab.tab` states a focus indicator for the selected tab and none for another: the look
/// of a platform whose focus is always on the selected tab (the 0.8.3 spec §2.6; kde-breeze K231).
fn focus_on_selected(r: &native_theme::ResolvedTheme) -> bool {
    use native_theme::{PartStated, WidgetState as S};
    let focused = S::FOCUSED | S::FOCUS_VISIBLE;
    let other = r.tab.tab(focused);
    r.tab.tab(focused | S::SELECTED).focus.is_some()
        && other.focus.is_none()
        && other.stated.contains(PartStated::FOCUS)
}

/// The focus line `tab.tab` states under a focused tab's label, `[selected][by key]`: the part
/// queried `FOCUSED`, and `FOCUS_VISIBLE` too for a focus that followed a key, `SELECTED` for the
/// selected tab (`native_theme_egui::focus_underline_of`; kde-breeze K164: under the selected
/// tab's label, keyboard only). egui's `Button` draws none, so [`tab_bar`] draws it.
fn focus_lines(
    r: &native_theme::ResolvedTheme,
) -> [[Option<native_theme_egui::FocusUnderline>; 2]; 2] {
    use native_theme::WidgetState as S;
    let of = |selected: bool, by_key: bool| {
        let mut state = S::FOCUSED;
        if selected {
            state = state.union(S::SELECTED);
        }
        if by_key {
            state = state.union(S::FOCUS_VISIBLE);
        }
        native_theme_egui::focus_underline_of(&r.tab.tab(state))
    };
    [
        [of(false, false), of(false, true)],
        [of(true, false), of(true, true)],
    ]
}

/// The fades `tab.tab` states for the tab `id` of the bar `bar` in this pass
/// (`native_theme_egui::FlagFades`), at the state its response had when the pass began, `SELECTED`
/// for the selected tab; none where no 0.8.0 theme is installed or it states none, so each change
/// is at once (kde-breeze K198, K203: an unselected tab's hover fill and the focus line).
fn tab_fades(
    ui: &egui::Ui,
    (id, bar): (egui::Id, egui::Id),
    selected: bool,
) -> Option<native_theme_egui::FlagFades> {
    use native_theme::WidgetState as S;
    let atlas = native_theme_egui::ThemeAtlas::from_ctx(ui.ctx())?;
    let r = atlas.resolved(ui.ctx())?;
    let mut state = S::NONE;
    if selected {
        state |= S::SELECTED;
    }
    if !ui.is_enabled() {
        state |= S::DISABLED;
    } else if let Some(last) = ui.ctx().read_response(id) {
        if last.hovered() {
            state |= S::HOVER;
        }
        if last.is_pointer_button_down_on() {
            state |= S::PRESSED;
        }
        if last.has_focus() {
            state |= S::FOCUSED;
            if native_theme_egui::focus_by_key(ui.ctx(), id) {
                state |= S::FOCUS_VISIBLE;
            }
        }
    }
    Some(native_theme_egui::FlagFades::of(
        ui.ctx(),
        (id.with("fades"), Some(bar)),
        r,
        r.tab.tab(S::NONE).stated_fades().unwrap_or_default(),
        state,
    ))
}

/// The chosen tab's outline under the pointer and pressed in the visuals of `ui`, its tab scope:
/// what the theme states for `tab.tab` at `SELECTED` with that state, the line it has at rest
/// where that is the same one; the scope's own where the theme states none for `SELECTED`. The
/// scope's hovered and pressed outline is `tab.tab(HOVER)`'s and `(PRESSED)`'s, an unselected
/// tab's, which kde-breeze and windows-11 state as none while the chosen tab keeps its own.
fn lay_selected_lines(ui: &mut egui::Ui) {
    use native_theme::WidgetState as S;
    let rest = ui.visuals().widgets.inactive.bg_stroke;
    let lines = value(ui, |r| {
        let at_rest = r.tab.tab(S::SELECTED);
        let stated = at_rest.stated.contains(native_theme::PartStated::STROKE);
        stated.then(|| {
            [S::HOVER, S::HOVER | S::PRESSED].map(|state| {
                let tab = r.tab.tab(S::SELECTED | state);
                if tab.stroke == at_rest.stroke {
                    Some(rest)
                } else {
                    // a tab open to its page has one line on its other three sides
                    let [top, ..] = native_theme_egui::edge_strokes_of(&tab);
                    top
                }
            })
        })
    })
    .flatten();
    let Some([hovered, pressed]) = lines else {
        return;
    };
    let w = &mut ui.visuals_mut().widgets;
    w.hovered.bg_stroke = hovered.unwrap_or(w.hovered.bg_stroke);
    w.active.bg_stroke = pressed.unwrap_or(w.active.bg_stroke);
}

/// What a disabled bar's tabs take beside their tab scope's `Disabled` look, in the visuals of
/// `ui`, that scope: a label nothing dims in the theme's disabled text, the chosen tab keeping its
/// selected one where that text could hardly be read on its fill
/// (`native_theme_egui::disabled_label`); and, for the tab under the pointer of Qt's bar, the
/// fills stated for `tab.tab` at `DISABLED` with `hover`.
fn lay_disabled_tabs(ui: &mut egui::Ui, hover: native_theme::WidgetState) {
    use native_theme::WidgetState as S;
    let off = S::DISABLED | hover;
    let alpha = ui.visuals().disabled_alpha();
    let ground = ui.stack().bg_color().blend(ui.visuals().panel_fill);
    let stated = value(ui, |r| {
        [off, off | S::SELECTED].map(|state| {
            let query =
                |q: native_theme::StyleQuery| native_theme::TabQuery::new(q.state).asking(q.asked);
            let label = native_theme_egui::disabled_label(
                r,
                state,
                alpha,
                ground,
                |q| r.tab.tab(query(q)),
                |q| r.tab.label(query(q)),
            );
            let lit = (hover != S::NONE).then(|| r.tab.tab(state));
            (
                lit.as_ref().and_then(drawn_fill),
                native_theme_egui::text_color_of(&label),
            )
        })
    });
    let Some([idle, selected]) = stated else {
        return;
    };
    let v = ui.visuals_mut();
    if let Some(fill) = idle.0 {
        v.widgets.inactive.weak_bg_fill = fill;
    }
    if let Some(color) = idle.1 {
        v.widgets.inactive.fg_stroke.color = color;
    }
    if let Some(fill) = selected.0 {
        v.selection.bg_fill = fill;
    }
    if let Some(color) = selected.1 {
        v.selection.stroke.color = color;
    }
}

/// The fill of an unselected tab on its way between two states' ([`tab_fades`]), the states'
/// the scope's entries as egui's `Button` picks among them, in every entry of `ui`.
fn lay_tab_fill(ui: &mut egui::Ui, fades: &native_theme_egui::FlagFades) {
    use native_theme::{PartStated, WidgetState as S};
    let w = &ui.visuals().widgets;
    let fill = fades.color(PartStated::FILL, |state| {
        let entry = if state.intersects(S::PRESSED | S::FOCUSED) {
            &w.active
        } else if state.contains(S::HOVER) {
            &w.hovered
        } else {
            &w.inactive
        };
        Some(entry.weak_bg_fill)
    });
    if let Some(fill) = fill {
        let w = &mut ui.visuals_mut().widgets;
        for entry in [&mut w.inactive, &mut w.hovered, &mut w.active] {
            entry.weak_bg_fill = fill;
        }
    }
}

/// The text line of a label in `style` of the 0.8.0 theme `r`, the height of the box Qt finds
/// for its text (`QTextLine::height()`, kde-more.md K173, K252): the body's line where the body
/// states one and `style` is the body's size; `None` otherwise. Not `style`'s own
/// `line_height`, which a widget states for its size rule (a tab's is the font height, K182).
pub(crate) fn text_line(
    r: &native_theme::ResolvedTheme,
    style: &native_theme::TextStyle,
) -> Option<f32> {
    let body = &r.typography.body;
    (body.stated.contains(native_theme::TextStated::LINE_HEIGHT) && style.size_px == body.size_px)
        .then_some(body.line_height)
}

/// A label's text box in the tab `tab`, as Breeze finds it (kde-more.md K252): `size`, the
/// label's advance by its text line, centred in the tab, each edge moved outward to a whole
/// logical pixel counted from the tab's top left corner, which is taken on the device pixel
/// egui paints it from at `pixels_per_point`.
pub(crate) fn text_box(tab: egui::Rect, size: egui::Vec2, pixels_per_point: f32) -> egui::Rect {
    let ppp = pixels_per_point;
    let device = |v: f32| (v * ppp + 0.5).floor() / ppp;
    let origin = egui::pos2(device(tab.left()), device(tab.top()));
    let text = egui::Rect::from_center_size(tab.center(), size);
    egui::Rect::from_min_max(
        egui::pos2(
            origin.x + (text.min.x - tab.min.x).floor(),
            origin.y + (text.min.y - tab.min.y).floor(),
        ),
        egui::pos2(
            origin.x + (text.max.x - tab.min.x).ceil(),
            origin.y + (text.max.y - tab.min.y).ceil(),
        ),
    )
}

/// A tab's focus line ([`TabLook::focus`]) under its label, its colour by the tab's `fades`
/// ([`tab_fades`]): under the label's text box in the tab ([`text_box`]), the label's advance
/// by its text line ([`text_line`], else the line egui lays it in), the line's device rectangle
/// `native_theme_egui::focus_underline_rect`'s (`FocusKind::Underline`); gone at once past the
/// time the theme gives it (`native_theme_egui::focus_in_time`).
fn tab_focus_line(
    ui: &egui::Ui,
    look: &TabLook,
    label: &'static str,
    selected: bool,
    (tab, fades): (&egui::Response, &native_theme_egui::FlagFades),
) {
    use native_theme::{PartStated, WidgetState as S};
    let [idle, chosen] = look.focus;
    let [by_program, by_key] = if selected { chosen } else { idle };
    let color = fades.color(PartStated::FOCUS, |state| {
        let line = if state.contains(S::FOCUS_VISIBLE) {
            by_key
        } else if state.contains(S::FOCUSED) {
            by_program.filter(|line| !line.keyboard_only)
        } else {
            None
        };
        Some(line.map_or(egui::Color32::TRANSPARENT, |line| line.color))
    });
    let Some((line, color)) = by_key.or(by_program).zip(color) else {
        return;
    };
    if color == egui::Color32::TRANSPARENT {
        return;
    }
    if tab.has_focus() && !native_theme_egui::focus_in_time(ui.ctx(), tab.id, line.timeout_ms) {
        return;
    }
    let galley = egui::WidgetText::from((look.label)(ui, label)).into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        egui::TextStyle::Button,
    );
    let size = galley.size();
    let line_box = value(ui, |r| text_line(r, &r.tab.label(S::NONE)))
        .flatten()
        .unwrap_or(size.y);
    let text = text_box(
        tab.rect,
        egui::vec2(size.x, line_box),
        ui.pixels_per_point(),
    );
    let ppp = ui.pixels_per_point();
    let raster = value(ui, |r| r.layout.raster_rule).flatten();
    if let Some(rect) = native_theme_egui::focus_underline_rect(text, &line, tab.rect, ppp, raster)
    {
        ui.painter().rect_filled(
            rect,
            egui::CornerRadius::ZERO,
            line.drawn_color(color, ppp, raster),
        );
    }
}

impl TabLook {
    /// The look the installed 0.8.0 theme `r` states, each unstated part egui's own (0.8.0 spec §10
    /// rule 0): at least `tab.tab(NONE).min_size[0]` wide, else no least width, as egui's
    /// `Button` has none (egui 0.38.0 `widgets/button.rs`, `Button::new`'s `min_size`, and
    /// `theme/default_style.rs`, `StyleProvider<ButtonStyle>`, a least width of 0); the tabs the scope's
    /// `item_spacing.x` apart, `tab.item_gap` where stated, else the layout's own; the line of
    /// [`indicator_line`]; the flares of [`outward_radius`], which [`tab_bar`] paints in
    /// the scope's selected tab's fill and outline, the ones the connector writes from
    /// `tab.tab(SELECTED)`; the labels [`tab_label`]. Without a 0.8.0 theme, egui's own tabs.
    pub(crate) fn of(r: Option<&native_theme::ResolvedTheme>) -> Self {
        Self {
            min_width: r
                .and_then(|r| r.tab.tab(native_theme::WidgetState::NONE).min_size[0])
                .unwrap_or_default(),
            gap_unstated: match r {
                Some(r) if r.tab.item_gap.is_some() => None,
                // the connector's base style spaces a row's widgets by the layout's gap
                Some(r) if r.layout.widget_gap.is_some() => Some(
                    "not stated by the theme (tab.item_gap): the gap between the widgets of a \
                     row (item_spacing.x), layout.widget_gap",
                ),
                _ => Some(
                    "not stated by the theme (tab.item_gap): egui's own, the gap between the \
                     widgets of a row (item_spacing.x)",
                ),
            },
            line: r.and_then(|r| indicator_line(r, true)),
            flare: r.and_then(outward_radius),
            open: r.is_some_and(open_to_page),
            open_radius: r.and_then(stated_top_radius),
            label: tab_label,
            focus: r.map(focus_lines).unwrap_or_default(),
            one_stop: r.is_some_and(focus_on_selected),
        }
    }
}

/// Whether the selected tab of the 0.8.0 theme `r` is open to its page: its stroke stated side by
/// side with no line along the bottom (`TabWidget`; kde-more.md K249), which egui's `Button`
/// closes, so [`tab_bar`] draws the other three sides itself ([`open_outline`]).
fn open_to_page(r: &native_theme::ResolvedTheme) -> bool {
    let selected = r.tab.tab(native_theme::WidgetState::SELECTED);
    match &selected.stroke {
        native_theme::Stroke::Complex(sides) => {
            sides.bottom.width == 0.0 || matches!(sides.bottom.paint, native_theme::Paint::None)
        }
        _ => false,
    }
}

/// The selected tab's top corners' radius as the 0.8.0 theme `r` states it, the larger of the
/// two where they differ; `None` where it states none that is finite.
fn stated_top_radius(r: &native_theme::ResolvedTheme) -> Option<f32> {
    let selected = r.tab.tab(native_theme::WidgetState::SELECTED);
    let radius = match selected.corners.radius {
        native_theme::CornerRadius::Uniform(radius) => radius,
        native_theme::CornerRadius::PerCorner {
            top_left,
            top_right,
            ..
        } => top_left.max(top_right),
        _ => return None,
    };
    radius.is_finite().then_some(radius)
}

/// An unselected tab's corners in a bar whose tabs join: `top`'s on the side where the tab ends
/// the bar, square where it meets another tab, as Breeze joins its tabs into one bar round only
/// at its outer ends (compare-egui-2's report, row 8, from Breeze's own picture). `ends` says
/// whether the tab is
/// the first and the last of the bar in its order, which `rtl` lays from the right.
pub(crate) fn outer_ends(
    top: egui::CornerRadius,
    (first, last): (bool, bool),
    rtl: bool,
) -> egui::CornerRadius {
    let (left, right) = if rtl { (last, first) } else { (first, last) };
    egui::CornerRadius {
        nw: if left { top.nw } else { 0 },
        ne: if right { top.ne } else { 0 },
        ..top
    }
}

/// The selected tab's outline `stroke` on its top and its two sides, as egui's `Button` lays it
/// inside `rect`, rounded by `corners`: the closed outline of a rectangle reaching below `rect`,
/// clipped at `rect`'s bottom, so the line stops there and the tab is open to its page.
fn open_outline(
    ui: &egui::Ui,
    rect: egui::Rect,
    stroke: egui::Stroke,
    corners: egui::CornerRadius,
) {
    let below = rect.with_max_y(rect.max.y + stroke.width + f32::from(corners.nw.max(corners.ne)));
    ui.painter()
        .with_clip_rect(rect.intersect(ui.clip_rect()))
        .rect_stroke(below, corners, stroke, egui::StrokeKind::Inside);
}

/// The selected tab open at its bottom below scale 1, laid once its bar's place is known
/// ([`lay_open_tab`]): the place reserved under its label, its rectangle and the clip of the
/// `Ui` it was laid in (a scrolling bar's view), its outline's pen and corners, its fill.
struct OpenTab {
    slot: egui::layers::ShapeIdx,
    rect: egui::Rect,
    clip: egui::Rect,
    stroke: egui::Stroke,
    corners: egui::CornerRadius,
    /// The top corners' radius as the theme states it ([`TabLook::open_radius`]).
    radius: Option<f32>,
    fill: egui::Color32,
}

/// The selected tab `open` in the bar `bar` filled `bar_fill`, laid in its reserved place as
/// Breeze's Qt paints its current tab below scale 1 (probe G1, kde-more.md K440;
/// `native_theme_egui::pixels::qt_current_tab`), its foot's line on the bar's last device row;
/// where that cannot be laid (a bar not opaque, a pen of a device pixel or more), its fill and
/// [`open_outline`]'s outline.
fn lay_open_tab(ui: &egui::Ui, open: OpenTab, bar: egui::Rect, bar_fill: egui::Color32) {
    use native_theme_egui::pixels::{QtTabColours, qt_current_tab};
    let OpenTab {
        slot,
        rect,
        clip,
        stroke,
        corners,
        radius,
        fill,
    } = open;
    let colours = QtTabColours {
        bar: bar_fill,
        fill,
        line: stroke.color,
    };
    let window = ui.ctx().content_rect();
    // the stated radius, which a whole-point `CornerRadius` would round (Breeze's 5.0005 path
    // radius under its 1.001 pen, `design-frame-pen.md` §1.2)
    let round = radius.unwrap_or_else(|| f32::from(corners.nw.max(corners.ne)));
    let pen = (stroke.width, round);
    let ppp = ui.pixels_per_point();
    let raster = value(ui, |r| r.layout.raster_rule).flatten();
    if let Some(shape) = qt_current_tab((rect, bar, window), pen, colours, (ppp, raster)) {
        ui.painter().with_clip_rect(clip).set(slot, shape);
        return;
    }
    let below = rect.with_max_y(rect.max.y + stroke.width + f32::from(corners.nw.max(corners.ne)));
    let shapes = vec![
        egui::Shape::rect_filled(rect, corners, fill),
        egui::Shape::rect_stroke(below, corners, stroke, egui::StrokeKind::Inside),
    ];
    ui.painter()
        .with_clip_rect(rect.intersect(clip))
        .set(slot, egui::Shape::Vec(shapes));
}

/// The selected tab's line on the 0.8.0 theme `r`: the selected tab's indicator,
/// `tab.indicator(SELECTED)`, with `DISABLED` in a bar that is not `enabled`, its `fill` the line's colour and its exact height (`min_size[1]`)
/// its thickness, a positive one, along `tab.indicator_side` (0.8.0 spec §5, notes to the table),
/// where the theme states all three; else no line, as egui's `Button` draws none.
pub(crate) fn indicator_line(r: &native_theme::ResolvedTheme, enabled: bool) -> Option<TabLine> {
    let mut state = native_theme::WidgetState::SELECTED;
    if !enabled {
        state |= native_theme::WidgetState::DISABLED;
    }
    indicator_line_at(r, state)
}

/// [`indicator_line`] of a tab in `state`: every tab whose `tab.indicator` states a fill for
/// its own state carries the line, an unselected one too (adwaita's hovered and pressed tab,
/// gnome-black-box.md GN-78, a translucent line over the hover fill).
pub(crate) fn indicator_line_at(
    r: &native_theme::ResolvedTheme,
    state: native_theme::WidgetState,
) -> Option<TabLine> {
    let indicator = r.tab.indicator(state);
    let colour = drawn_fill(&indicator)?;
    let width = indicator.min_size[1].filter(|w| w.is_finite() && *w > 0.0)?;
    let side = r.tab.indicator_side?;
    Some(TabLine {
        colour,
        width,
        top: side == native_theme::TabIndicatorSide::Top,
    })
}

/// The selected tab's line, where the theme states one ([`TabLook::line`]; docs/platform-facts.md
/// §2.11): a strip that thick across the tab's outer edge on that side, over its outline, as
/// Breeze fills its strip from the tab's frame; on top, rounded as the tab's top corners are:
/// the tab's own rounded shape filled and clipped to the strip, since epaint clamps a
/// rectangle's corners to half its shorter side, which would leave a thin strip square over
/// the tab's corners. egui's `Button` draws no such line, so the showcase paints it over the tab.
fn tab_indicator(
    ui: &egui::Ui,
    tab: egui::Rect,
    top_corners: egui::CornerRadius,
    line: Option<TabLine>,
) {
    let Some(TabLine { colour, width, top }) = line else {
        return;
    };
    if top {
        let strip = egui::Rect::from_min_max(tab.min, egui::pos2(tab.max.x, tab.min.y + width));
        let painter = ui.painter();
        painter
            .with_clip_rect(painter.clip_rect().intersect(strip))
            .rect_filled(tab, top_corners, colour);
    } else {
        let strip = egui::Rect::from_min_max(egui::pos2(tab.min.x, tab.max.y - width), tab.max);
        ui.painter()
            .rect_filled(strip, egui::CornerRadius::ZERO, colour);
    }
}

/// `tab.active_outward_corner_radius` of the installed 0.8.0 theme `r`, the radius the selected
/// tab's bottom corners curve out by into the bar (docs/platform-facts.md §2.11, WinUI 3's
/// `TabView`), where it states a positive, finite one: [`tab_bar`] draws the flares for it and
/// the Basic page's column rule makes room for them. `None` where it draws none: unstated, 0,
/// or not a finite length.
pub(crate) fn outward_radius(r: &native_theme::ResolvedTheme) -> Option<f32> {
    r.tab
        .active_outward_corner_radius
        .filter(|r| r.is_finite() && *r > 0.0)
}

/// The selected tab's outward corners, about its outer bounds `tab`, painted with `painter`
/// after every tab of the row, so over a neighbour's fill, and within the row's clip; `fill` and
/// `outline` the selected tab's, the tab scope's `Visuals::selection.bg_fill` and resting
/// `bg_stroke`, as egui draws a selected button (egui 0.38.0 `theme/default_style.rs`,
/// `StyleProvider<ButtonStyle>`, its `Button::CLASS_SELECTED` arm), `bottom_line` whether its line ([`TabLook::line`])
/// lies along its bottom edge. With `r` the radius and `w` the outline's width: first a strip
/// in `fill` over the
/// tab's bottom edge between its side edges, `[x0 + w, x1 - w] x [y1 - w, y1]`, since egui's
/// `Button` strokes all four sides alike, unless a bottom-side indicator covers that edge
/// already; then a flare at each foot, in an `r` by `r` square at the tab's bottom set `w` in
/// from its outer edge, as WinUI's outline lies just outside its fill: the left one's right edge
/// at `x0 + w`, the right one's left edge at `x1 - w`. Clipped to the square, about its upper
/// outer corner: an annulus from `max(r - w, 0)` out to `r * sqrt(2) + 1`, past the square's
/// far corner, in `fill`, and, where `w` is positive, over it one from
/// `max(r - w, 0)` to `r` in the outline's colour, the outline continued down the curve on the
/// disc's side to the bar's bottom edge. So the square less the quarter disc of radius `r`
/// shows in the fill and the band in the outline; at the square's top the band covers the side
/// edge's own column, so the two are one line, and below it the fill covers the side edge's
/// foot. epaint strokes a circle outside its radius (`epaint-0.36.2`
/// `src/tessellator.rs:1531`), so each annulus is a circle of its inner radius stroked as wide
/// as the annulus, and one from 0 is a disc. The flares are placed from `tab` rounded to
/// physical pixels, the rectangle epaint strokes the `Button`'s frame on (its stroke
/// `StrokeKind::Inside`, `egui-0.36.2` `src/containers/frame.rs:435-441`; `epaint-0.36.2`
/// `src/tessellator.rs:1830-1846`), as epaint draws a circle where it is given, so the curve
/// meets the side edge it continues. egui clips to whole physical pixels, rounding each edge of
/// a clip to the nearest (`egui-wgpu-0.36.2` `src/renderer.rs:1143-1151`, `egui_glow-0.36.2`
/// `src/painter.rs:771-780`), so at a fractional scale at most half a physical pixel of the
/// fill can show beside a square.
fn tab_flares(
    painter: &egui::Painter,
    tab: egui::Rect,
    r: f32,
    (fill, outline): (egui::Color32, egui::Stroke),
    bottom_line: bool,
) {
    use egui::emath::GuiRounding as _;
    let tab = tab.round_to_pixels(painter.pixels_per_point());
    let w = if outline.width.is_finite() {
        outline.width.max(0.0)
    } else {
        0.0
    };
    let outline = outline.color;
    if w > 0.0 && !bottom_line {
        let strip = egui::Rect::from_min_max(
            egui::pos2(tab.min.x + w, tab.max.y - w),
            egui::pos2(tab.max.x - w, tab.max.y),
        );
        painter.rect_filled(strip, egui::CornerRadius::ZERO, fill);
    }
    let top = tab.max.y - r;
    let far = r * std::f32::consts::SQRT_2 + 1.0;
    // The outline's inner radius, where the fill begins too.
    let inner = (r - w).max(0.0);
    let ring = |painter: &egui::Painter, centre: egui::Pos2, outer: f32, color| {
        if inner > 0.0 {
            painter.circle_stroke(centre, inner, egui::Stroke::new(outer - inner, color));
        } else {
            painter.circle_filled(centre, outer, color);
        }
    };
    // Each foot's square's left edge and its curve's centre.
    for (edge, centre) in [
        (tab.min.x + w - r, tab.min.x + w - r),
        (tab.max.x - w, tab.max.x - w + r),
    ] {
        let square = egui::Rect::from_min_size(egui::pos2(edge, top), egui::Vec2::splat(r));
        let clipped = painter.with_clip_rect(square);
        let centre = egui::pos2(centre, top);
        ring(&clipped, centre, far, fill);
        if w > 0.0 {
            ring(&clipped, centre, r, outline);
        }
    }
}

/// Scrolls a scrolling tab row so its selected tab, the `index`th, drawn at `tab`, shows whole
/// with its flares (`flare`, [`outward_radius`]), as the iced showcase's page tab strip scrolls
/// to the open tab (`reveal_open_tab`): once each time the selected tab, its place in the row or
/// the row's view changes, which a page opened from anywhere (`--tab`, the palette, a menu, a
/// click), a theme install and a window resize do, so a sideways scroll of the user's own stands
/// until then. Called while the row's scroll area lays its content out: egui scrolls that area,
/// the innermost round the target, the least that shows the target (egui 0.36.2
/// `src/containers/scroll_area.rs:1105-1139`), and the area takes the target on both axes, so
/// no area round the row scrolls for it (`:1086-1091`). The place and the view's width are kept
/// on egui's layout grid (`emath::GUI_ROUNDING`), on which egui lays them out, so a scroll,
/// which moves the tab and the row's content together, never reads as a change.
fn reveal_selected_tab(
    ui: &egui::Ui,
    kind: &str,
    index: usize,
    tab: egui::Rect,
    flare: Option<f32>,
) {
    let grid = |v: f32| (v / egui::emath::GUI_ROUNDING).round() as i64;
    let shown = (
        index,
        grid(tab.left() - ui.min_rect().left()),
        grid(tab.width()),
        grid(ui.clip_rect().width()),
    );
    let id = egui::Id::unique(kind).with("revealed tab");
    if ui.data(|d| d.get_temp::<(usize, i64, i64, i64)>(id)) != Some(shown) {
        ui.data_mut(|d| d.insert_temp(id, shown));
        let reach = egui::Vec2 {
            x: flare.unwrap_or_default(),
            ..egui::Vec2::ZERO
        };
        ui.scroll_to_rect(tab.expand2(reach), None);
    }
}

/// How far the first and the last tab a notebook row shows in overflow run under its scroll
/// buttons (`TabLayout::GtkNotebook`'s overflow; gnome-black-box.md GN-77: the first and the
/// last visible tab's boxes 1 px under the arrows).
const NOTEBOOK_TAB_UNDER_BUTTON: f32 = 1.0;

/// The kind a notebook row's scroll button is recorded as ([`notebook_button`]).
pub(crate) const NOTEBOOK_BUTTON_KIND: &str = "Scroll button · Tabs";

/// A row of tabs laid as GTK's notebook where it scrolls ([`notebook_row`]).
struct NotebookRow {
    /// Each tab's width at rest: its label's natural width in its padding, at least the tab's
    /// least width (`native_theme_egui_widgets::tab::least_width`), as [`tab_bar`] lays it.
    widths: Vec<f32>,
    /// The space between two tabs, the scope's `item_spacing.x` (`tab.item_gap`).
    gap: f32,
    /// Each scroll button's width, `tab.scroll_button(NONE).min_size[0]`.
    button: f32,
    /// Whether the tabs, with the bar's padding at both ends, are wider than the row.
    overflow: bool,
}

/// The tabs a notebook row in overflow shows ([`notebook_shown`]).
pub(crate) struct NotebookShown {
    /// The shown tabs' indices: as many whole tabs as fit between the buttons.
    pub(crate) range: std::ops::Range<usize>,
    /// What the shown tabs leave between the buttons, which they are widened to share (GN-77).
    pub(crate) left: f32,
}

impl NotebookShown {
    /// The room the tab `index` is widened by: none where it is not shown; else an equal share
    /// of what the shown tabs leave in whole pixels, the pixels left over going one each to the
    /// last of them and what is less than a pixel to the last one (GN-77's dumps: four tabs each
    /// widened by 6, and four by 1, 2, 2 and 2), as the iced showcase lays them.
    pub(crate) fn extra(&self, index: usize) -> f32 {
        let shown = self.range.len();
        let Some(k) = index
            .checked_sub(self.range.start)
            .filter(|&k| k < shown && self.left > 0.0)
        else {
            return 0.0;
        };
        let count = shown as f32;
        let each = (self.left / count).floor();
        let over = self.left - each * count;
        let whole = (over.floor() as usize).min(shown);
        let mut extra = each;
        if k >= shown.saturating_sub(whole) {
            extra += 1.0;
        }
        if k.checked_add(1) == Some(shown) {
            extra += over - whole as f32;
        }
        extra
    }
}

/// What a notebook row keeps from one pass to the next: the first tab it shows, and the
/// selected tab and the room, on egui's layout grid, it showed them for.
type NotebookKept = (usize, Option<usize>, i64);

/// The end of a notebook row a scroll button stands at ([`notebook_button`]), its arrow pointing
/// to its own end. The row is laid from the reading's start, mirrored from right to left as
/// GTK's strip is (GN-81a, [`notebook_layout`]): the button that scrolls back to the first tab
/// stands at the left end from left to right and at the right end from right to left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum NotebookEnd {
    /// The reading's start: scrolls back to the first tab.
    Back,
    /// The reading's end: scrolls on to the last tab.
    Forward,
}

impl NotebookEnd {
    /// The icon of this end's button, the chevron pointing to where the button stands: at the
    /// left end `ChevronStart`'s, at the right one `ChevronEnd`'s, the other way round in a
    /// `mirrored` strip.
    pub(crate) fn arrow(self, mirrored: bool) -> IconRole {
        match (self, mirrored) {
            (Self::Back, false) | (Self::Forward, true) => IconRole::ChevronStart,
            (Self::Forward, false) | (Self::Back, true) => IconRole::ChevronEnd,
        }
    }
}

/// The layout a notebook row lays its tabs in: from the left, or from the right where the strip
/// is `mirrored`, as GTK mirrors it from right to left (gnome-black-box.md GN-81a: the arrow on
/// the side of the last tab goes forward, the left one from right to left).
fn notebook_layout(mirrored: bool) -> egui::Layout {
    if mirrored {
        egui::Layout::right_to_left(egui::Align::Center)
    } else {
        egui::Layout::left_to_right(egui::Align::Center)
    }
}

/// `bar`'s tabs as GTK's notebook lays them (`tab.layout` `TabLayout::GtkNotebook`) in a row
/// that scrolls, in its tab scope `ui`, padded by `padding`, where the theme states the scroll
/// buttons' width (`tab.scroll_button(NONE).min_size[0]`, GN-77); `None` where it states none,
/// the row then scrolling in egui's scroll area beside its trailing widgets.
fn notebook_row<T>(
    ui: &egui::Ui,
    look: &TabLook,
    bar: &TabBar<'_, T>,
    padding: egui::Margin,
) -> Option<NotebookRow> {
    use native_theme::WidgetState as S;
    let button = value(ui, |r| r.tab.scroll_button(S::NONE).min_size[0])
        .flatten()
        .filter(|width| width.is_finite() && *width > NOTEBOOK_TAB_UNDER_BUTTON)?;
    let widths: Vec<f32> = bar
        .tabs
        .iter()
        .map(|(_, label)| {
            let words = (look.label)(ui, label);
            native_theme_egui_widgets::tab::least_width(ui, words).unwrap_or(look.min_width)
        })
        .collect();
    let gap = ui.spacing().item_spacing.x;
    let gaps: f32 = widths.iter().skip(1).map(|_| gap).sum();
    let need = padding.sum().x + widths.iter().sum::<f32>() + gaps;
    Some(NotebookRow {
        widths,
        gap,
        button,
        overflow: need > ui.available_width(),
    })
}

/// How many of `widths`, from the first, fit whole in `room`, `gap` apart: the first always,
/// wider than the room or not.
fn whole_tabs(widths: &[f32], gap: f32, room: f32) -> usize {
    let mut used: Option<f32> = None;
    let mut count: usize = 0;
    for &width in widths {
        let next = match used {
            Some(used) => used + gap + width,
            None => width,
        };
        if used.is_some() && next > room {
            break;
        }
        used = Some(next);
        count = count.saturating_add(1);
    }
    count
}

/// The tabs `row` shows in overflow in `room`, between its buttons: from the first tab kept
/// under `key` from the pass before; where the `selected` tab or the room changed since, moved
/// the least that shows the selected tab whole, once each time, by whole tabs and in one pass,
/// so a selected tab already shown moves nothing and one that was not comes in at the end it
/// came in from (`TabLayout::GtkNotebook`, "The strip's motion"; gnome-black-box.md GN-81a,
/// GN-81e, GN-81f: from tabs 3 to 6 shown, the 7th selected shows tabs 4 to 7, drawn whole in
/// one frame); never past the first from which the last tab shows, so the strip's end shows as
/// many tabs as fit.
fn notebook_shown(
    ui: &egui::Ui,
    key: egui::Id,
    row: &NotebookRow,
    room: f32,
    selected: Option<usize>,
) -> NotebookShown {
    let count = row.widths.len();
    let fits = |from: usize| whole_tabs(row.widths.get(from..).unwrap_or_default(), row.gap, room);
    let last_first = (0..count)
        .find(|&from| from.saturating_add(fits(from)) >= count)
        .unwrap_or_default();
    let grid = (room / egui::emath::GUI_ROUNDING).round() as i64;
    let kept = ui.data(|d| d.get_temp::<NotebookKept>(key));
    let reveal = kept.map(|(_, chosen, at)| (chosen, at)) != Some((selected, grid));
    let mut first = kept.map(|(first, _, _)| first).unwrap_or_default();
    if reveal && let Some(chosen) = selected {
        if chosen < first {
            first = chosen;
        } else if chosen >= first.saturating_add(fits(first)) {
            first = (first..=chosen)
                .find(|&from| from.saturating_add(fits(from)) > chosen)
                .unwrap_or(chosen);
        }
    }
    let first = first.min(last_first);
    ui.data_mut(|d| d.insert_temp::<NotebookKept>(key, (first, selected, grid)));
    let shown = fits(first);
    let end = first.saturating_add(shown);
    let widths = row.widths.get(first..end).unwrap_or_default();
    let used = widths.iter().sum::<f32>() + widths.iter().skip(1).map(|_| row.gap).sum::<f32>();
    NotebookShown {
        range: first..end,
        left: (room - used).max(0.0),
    }
}

/// The seconds from a left press held on a notebook row's scroll button to its first repeat:
/// about 500 ms (`TabInteraction::GtkNotebook`, "A held left button"; gnome-black-box.md GN-81b,
/// the shortest 500.4 ms, read under load).
const NOTEBOOK_REPEAT_DELAY: f64 = 0.5;

/// The seconds from one repeat of a held scroll button to the next: about 250 ms (GN-81b, the
/// shortest 249.8 ms), as [`NOTEBOOK_REPEAT_DELAY`].
const NOTEBOOK_REPEAT_INTERVAL: f64 = 0.25;

/// The key under which [`notebook_press`] keeps a held scroll button's [`NotebookHold`],
/// `response` the button's, until the release.
fn notebook_held_id(response: &egui::Response) -> egui::Id {
    response.id.with("notebook held")
}

/// A left press held on a notebook row's scroll button: the time of its next repeat, and the
/// time the press began (`PointerState::press_start_time`), so that a record a release left
/// behind (the row gone from overflow while held) never holds a later press elsewhere.
#[derive(Clone, Copy, Debug, PartialEq)]
struct NotebookHold {
    next: f64,
    start: Option<f64>,
}

impl NotebookHold {
    /// Whether the hold goes on: the primary button `down` in the press that began at `start`.
    fn holds(self, down: bool, start: Option<f64>) -> bool {
        down && self.start.is_some() && self.start == start
    }
}

/// What a press on a notebook row's scroll button at `end` does this pass where the theme states
/// `tab.interaction` `TabInteraction::GtkNotebook` (gnome-black-box.md GN-81), `response` the
/// button's, `enabled` whether the current tab, `index` of `count`, is not at the button's end
/// of the strip: the tab it makes current, if any, and whether it gives the focus to the
/// notebook. A left press makes the tab next to the current one current at the press, the
/// previous one at the back button and the next at the forward one, never going round (GN-81a);
/// held, the next step [`NOTEBOOK_REPEAT_DELAY`] after the press, then one every
/// [`NOTEBOOK_REPEAT_INTERVAL`], one a pass however late it comes, until the strip's end, where
/// the button is disabled (GN-81b); a middle press makes none current, a right press the first
/// tab at the back button and the last at the forward one (GN-81c). Every press, on a disabled
/// button too, gives the focus to the notebook. A hold dragged off its button repeats on until
/// the release, the button pressed throughout, and the release off it steps nothing (GN-82).
fn notebook_press(
    ui: &egui::Ui,
    response: &egui::Response,
    end: NotebookEnd,
    enabled: bool,
    (index, count): (usize, usize),
) -> (Option<usize>, bool) {
    use egui::PointerButton as B;
    let id = notebook_held_id(response);
    let step = match end {
        NotebookEnd::Back => index.checked_sub(1),
        NotebookEnd::Forward => index.checked_add(1).filter(|&next| next < count),
    };
    let step = step.filter(|_| enabled);
    let (pressed, now, down, start) = ui.input(|i| {
        let pressed = [B::Primary, B::Middle, B::Secondary]
            .into_iter()
            .find(|b| i.pointer.button_pressed(*b));
        (
            pressed,
            i.time,
            i.pointer.button_down(B::Primary),
            i.pointer.press_start_time(),
        )
    });
    if let Some(button) = pressed.filter(|_| response.hovered()) {
        let to = match button {
            B::Primary => {
                if step.is_some() {
                    let hold = NotebookHold {
                        next: now + NOTEBOOK_REPEAT_DELAY,
                        start,
                    };
                    ui.data_mut(|d| d.insert_temp(id, hold));
                    ui.ctx()
                        .request_repaint_after_secs(NOTEBOOK_REPEAT_DELAY as f32);
                }
                step
            }
            B::Secondary if enabled => match end {
                NotebookEnd::Back => Some(0),
                NotebookEnd::Forward => count.checked_sub(1),
            },
            _ => None,
        };
        return (to, true);
    }
    // held until the release, wherever the pointer is (GN-82): egui's own press on the button ends at
    // its longest click (`InputOptions::max_click_duration`), before GTK's hold does
    let held = ui.data(|d| d.get_temp::<NotebookHold>(id));
    let Some(NotebookHold { next, .. }) = held.filter(|hold| hold.holds(down, start)) else {
        ui.data_mut(|d| d.remove::<NotebookHold>(id));
        return (None, false);
    };
    if step.is_none() {
        // at the strip's end the repeat stops until the release
        return (None, false);
    }
    if now < next {
        ui.ctx().request_repaint_after_secs((next - now) as f32);
        return (None, false);
    }
    let on_time = next + NOTEBOOK_REPEAT_INTERVAL;
    let next = if on_time > now {
        on_time
    } else {
        now + NOTEBOOK_REPEAT_INTERVAL
    };
    ui.data_mut(|d| d.insert_temp(id, NotebookHold { next, start }));
    ui.ctx()
        .request_repaint_after_secs(NOTEBOOK_REPEAT_INTERVAL as f32);
    (step, false)
}

/// The tab the keys of a bar under `tab.interaction` `TabInteraction::GtkNotebook` make current
/// while it has the focus, the selected `tab` at `index` of `count` holding it
/// (gnome-black-box.md GN-81e): Left the previous tab and Right the next, Ctrl+Page Up the
/// previous and Ctrl+Page Down the next, each going round at the ends; Home the first tab and End
/// the last. Left and Right go to the tab drawn on their side: from right to left, where the
/// strip is `mirrored` (GN-81a), Left the next tab and Right the previous.
fn notebook_key(
    ui: &egui::Ui,
    tab: &egui::Response,
    (index, count): (usize, usize),
    mirrored: bool,
) -> Option<usize> {
    if !tab.has_focus() {
        tab.request_focus();
    }
    ui.memory_mut(|m| {
        let arrows = egui::EventFilter {
            horizontal_arrows: true,
            ..Default::default()
        };
        m.set_focus_lock_filter(tab.id, arrows);
    });
    let last = count.checked_sub(1)?;
    let previous = index.checked_sub(1).unwrap_or(last);
    let next = if index >= last {
        0
    } else {
        index.saturating_add(1)
    };
    let pressed = |modifiers, key| ui.input_mut(|i| i.consume_key(modifiers, key));
    use egui::{Key, Modifiers};
    let (back, on) = if mirrored {
        (Key::ArrowRight, Key::ArrowLeft)
    } else {
        (Key::ArrowLeft, Key::ArrowRight)
    };
    if pressed(Modifiers::NONE, back) || pressed(Modifiers::CTRL, Key::PageUp) {
        Some(previous)
    } else if pressed(Modifiers::NONE, on) || pressed(Modifiers::CTRL, Key::PageDown) {
        Some(next)
    } else if pressed(Modifiers::NONE, Key::Home) {
        Some(0)
    } else if pressed(Modifiers::NONE, Key::End) {
        Some(last)
    } else {
        None
    }
}

/// A scroll button of a notebook row at `rect`, the bar's full height and
/// `tab.scroll_button`'s width, at `end`, sensing a click, queried in its state: `DISABLED`
/// where it is not `enabled`, at the end the strip has reached, else pressed, hovered or at
/// rest. Its fill is `tab.scroll_button(<state>).fill` (adwaita: none at rest and disabled, a
/// layer of the window text hovered and pressed, GN-77) at its stated corners, egui's own
/// button fill and corners for that interaction where the theme states none; its arrow, where
/// the theme states `tab.scroll_arrow(<state>).size` and `icons` is given, the chosen set's
/// `ChevronStart` or `ChevronEnd` icon, pointing to its own end ([`NotebookEnd::arrow`]), as the
/// page menu's caret is the set's `NavDown` (`chrome::page_tabs`), at that
/// size in the arrow's colour (the text colour where it states none) and at its opacity (adwaita
/// 0.3 disabled, GN-77). A set that has no such icon leaves the button without an arrow.
fn notebook_button(
    ui: &egui::Ui,
    rect: egui::Rect,
    (end, mirrored): (NotebookEnd, bool),
    enabled: bool,
    icons: Option<(IconSet, Option<&str>)>,
) -> egui::Response {
    use native_theme::{IconStated, WidgetState as S};
    let response = ui.interact(
        rect,
        ui.scope_id().with(("notebook scroll button", end)),
        // press only, no focus stop: GTK's arrows never take the focus (GN-81a)
        egui::Sense::CLICK,
    );
    // pressed while egui's own press lasts and, past its longest click, while the hold
    // [`notebook_press`] keeps goes on, as GTK keeps a held button pressed (GN-81b), the pointer
    // off it too (GN-82)
    let (down, start) = ui.input(|i| {
        (
            i.pointer.button_down(egui::PointerButton::Primary),
            i.pointer.press_start_time(),
        )
    });
    let held = ui
        .data(|d| d.get_temp::<NotebookHold>(notebook_held_id(&response)))
        .is_some_and(|hold| hold.holds(down, start));
    let state = if !enabled {
        S::DISABLED
    } else if response.is_pointer_button_down_on() || held {
        S::PRESSED
    } else if response.hovered() {
        S::HOVER
    } else {
        S::NONE
    };
    let own = *ui.style().interact(&response);
    let stated = value(ui, |r| {
        let part = r.tab.scroll_button(state);
        (
            drawn_fill(&part),
            native_theme_egui::radius_of(&part),
            r.tab.scroll_arrow(state),
        )
    });
    let (fill, radius, arrow) = match stated {
        Some((fill, radius, arrow)) => (fill, radius, Some(arrow)),
        None => (None, None, None),
    };
    let corners = match radius {
        Some(radius) => native_theme_egui::convert::to_corner_radius(own.corner_radius, radius),
        None => own.corner_radius,
    };
    let fill = fill.unwrap_or(own.weak_bg_fill);
    if fill.a() > 0 {
        ui.painter().rect_filled(rect, corners, fill);
    }
    if let Some(arrow) = arrow.filter(|arrow| arrow.stated.contains(IconStated::SIZE))
        && let Some((set, icon_theme)) = icons
    {
        let role = end.arrow(mirrored);
        let colour = if arrow.stated.contains(IconStated::COLOR) {
            native_theme_egui::to_color32(arrow.color)
        } else {
            ui.visuals().text_color()
        };
        if let Some(image) = role_image_in(ui, (role, set), icon_theme, arrow.size, colour) {
            let opacity = native_theme_egui::convert::unit_interval(arrow.opacity);
            let place = egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(arrow.size));
            let tint = image.image_options().tint.gamma_multiply(opacity);
            image.tint(tint).paint_at(ui, place);
        }
    }
    let label = match end {
        NotebookEnd::Back => "Scroll back",
        NotebookEnd::Forward => "Scroll forward",
    };
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    response
}

/// Turns off, in `ui`, egui's fade of a scroll area's content toward an edge with more beyond it
/// (`ScrollFadeStyle`, strength 0.5 over 20 points) where the theme `r` states no such effect
/// (`layout.scroll_edge_fade`): it repaints the rows' text of a list or a table.
pub(crate) fn no_unstated_edge_fade(ui: &mut egui::Ui, r: Option<&native_theme::ResolvedTheme>) {
    if r.and_then(|r| r.layout.scroll_edge_fade) != Some(true) {
        ui.spacing_mut().scroll.fade.strength = 0.0;
    }
}

/// `show`, a scroll area nested in the page's, and the area brought into the page's view where a
/// widget inside it took an AccessKit `ScrollIntoView` request this pass: egui hands such a
/// request's scroll target to the innermost scroll area alone, which takes it and gives the
/// areas around it only a target set before it began (`ScrollArea::show`'s
/// `scroll_target[d].take()` and its restore of `saved_scroll_target`,
/// `egui-0.37.0/src/containers/scroll_area.rs`; the request's target, `Context::create_widget`,
/// `egui-0.37.0/src/context.rs`), so a widget the inner area scrolls to would stay where the page
/// shows nothing, under the status bar. The page's area takes the inner area's rect as its own
/// target here, after the inner one has ended, unanimated as the request's own target is
/// (`ScrollAnimation::none()`). The inner area centres the widget in its view as clipped by the
/// page's (`Prepared::end`'s `visible_range`, the size of `content_ui.clip_rect()`, below zero
/// where the area lies wholly outside), so an area the page's view cuts would scroll by the hidden
/// part, and a virtual row at its top would no longer be laid: in a pass with a request such an
/// area is laid with the page's clip let out over its height, and the pass is laid again in the
/// page's own. The request is handed to the inner area once more [`REPLAY_PASSES`] passes on,
/// where the page's scroll has landed, and the inner area centres the widget in what the page
/// shows of it.
pub(crate) fn nested_scroll<R>(
    ui: &mut egui::Ui,
    show: impl FnOnce(&mut egui::Ui) -> egui::scroll_area::ScrollAreaOutput<R>,
) -> egui::scroll_area::ScrollAreaOutput<R> {
    nested_scroll_in(ui, show, |out| out.inner_rect)
}

/// [`nested_scroll`] for a scroll area laid out inside what `show` returns, `rect` its rect: an
/// egui_extras table's body, which egui_extras always lays out in a `ScrollArea` of its own, one
/// that takes both scroll targets even where it scrolls neither way (egui_extras-0.37.0
/// `src/table.rs`, `Table::body`; `ScrollArea::show`, "We always take both scroll targets
/// regardless of which scroll axes are enabled").
pub(crate) fn nested_scroll_in<T>(
    ui: &mut egui::Ui,
    show: impl FnOnce(&mut egui::Ui) -> T,
    rect: impl FnOnce(&T) -> egui::Rect,
) -> T {
    let requests = |ui: &egui::Ui| -> Vec<egui::accesskit::ActionRequest> {
        ui.input(|i| {
            i.events
                .iter()
                .filter_map(|event| match event {
                    egui::Event::AccessKitActionRequest(request)
                        if request.action == egui::accesskit::Action::ScrollIntoView =>
                    {
                        Some(request.clone())
                    }
                    _ => None,
                })
                .collect()
        })
    };
    // The pass a request was taken on and the requests, handed back once, never again: an area
    // taller than the page's view stays clipped after the page's scroll.
    type Pending = (u64, Vec<egui::accesskit::ActionRequest>);
    let replay_id = ui.scope_id().with("nested scroll replay");
    let pass = ui.ctx().cumulative_pass_nr();
    let due = ui
        .data(|d| d.get_temp::<Pending>(replay_id))
        .is_some_and(|(at, _)| pass >= at.saturating_add(u64::from(REPLAY_PASSES)));
    let replay = if due {
        ui.data_mut(|d| d.remove_temp::<Pending>(replay_id))
    } else {
        None
    };
    let replaying = replay.is_some();
    if let Some((_, replay)) = replay {
        ui.ctx().input_mut(|i| {
            i.events
                .extend(replay.into_iter().map(egui::Event::AccessKitActionRequest))
        });
    }
    let view = ui.clip_rect();
    let before = requests(ui);
    // where the area lay the last pass
    let area_id = ui.scope_id().with("nested scroll area");
    let cut = ui
        .data(|d| d.get_temp::<egui::Rect>(area_id))
        .filter(|area| !before.is_empty() && !replaying && !view.contains_rect(*area));
    if let Some(area) = cut {
        let high = view.y_range();
        let high = egui::Rangef::new(high.min.min(area.top()), high.max.max(area.bottom()));
        ui.set_clip_rect(egui::Rect::from_x_y_ranges(view.x_range(), high));
        ui.ctx()
            .request_discard("a nested scroll area laid past the page's view");
    }
    let out = show(ui);
    ui.set_clip_rect(view);
    let area = rect(&out);
    ui.data_mut(|d| d.insert_temp(area_id, area));
    let after = requests(ui);
    let taken: Vec<_> = before.into_iter().filter(|r| !after.contains(r)).collect();
    if !taken.is_empty() {
        ui.scroll_to_rect_animation(area, None, egui::style::ScrollAnimation::none());
        if !replaying && !view.contains_rect(area) {
            ui.data_mut(|d| d.insert_temp::<Pending>(replay_id, (pass, taken)));
        }
    }
    if ui.data(|d| d.get_temp::<Pending>(replay_id)).is_some() {
        ui.ctx().request_repaint();
    }
    out
}

/// How many passes after a scroll area takes a target its content lies at it: it takes the
/// target at the end of a pass (`Prepared::end`), sets its offset at the start of the next one,
/// after it has placed its content (`ScrollArea::begin`'s `content_max_rect` before its
/// `offset_target`, `egui-0.37.0/src/containers/scroll_area.rs`), and places the content at it
/// the pass after.
pub(crate) const REPLAY_PASSES: u8 = 2;

/// The keys of a bar that is one focus stop ([`TabLook::one_stop`]) and has the focus: it is the
/// selected `tab`'s, the one at `index`, and Left and Right give the index of the tab at that side
/// of it. The row is laid from the left in both directions of reading, so the keys are not
/// mirrored.
fn step_tab(ui: &egui::Ui, tab: &egui::Response, index: usize) -> Option<usize> {
    if !tab.has_focus() {
        tab.request_focus();
    }
    ui.memory_mut(|m| {
        let arrows = egui::EventFilter {
            horizontal_arrows: true,
            ..Default::default()
        };
        m.set_focus_lock_filter(tab.id, arrows);
    });
    let pressed = |key| ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key));
    if pressed(egui::Key::ArrowLeft) {
        index.checked_sub(1)
    } else if pressed(egui::Key::ArrowRight) {
        index.checked_add(1)
    } else {
        None
    }
}

/// A row of tabs as the theme states them, in one `Role::Tab` scope (§10.4), its `Disabled` one
/// where `ui` is disabled: each tab a
/// `Button::new(label).selected(..)`, whose own flag picks the selected tab's colours (§6.2) —
/// the cell's `tab.tab(NONE).fill`, `tab.tab(SELECTED).fill` and `tab.label(SELECTED).color`,
/// `tab.tab(HOVER).fill` (in place of the idle fill, over the strip) and
/// `tab.label(HOVER).color`, `tab.tab(NONE).min_size[1]`, the tab's padding and font
/// (`tab.tab(<state>)`, `tab.label(<state>)`), as high as the scope lays a tab where the theme
/// states its label's line and padding (kde-more.md K252) — at least the larger of the tab's
/// least width and its label's natural width in its padding wide
/// (`native_theme_egui_widgets::tab::least_width`, kde-more.md K257; [`TabLook::min_width`]
/// without a 0.8.0 theme), which egui's `Button` never reads from the style (connector spec
/// §5.3, T18(a)), its label at that natural width (`native_theme_egui_widgets::tab::label`),
/// on a strip in `tab.bar(NONE).fill`, the tabs the scope's `item_spacing.x`
/// apart (`tab.item_gap` where stated). `tab.tab(SELECTED).stroke` is the selected tab's (docs/platform-facts.md §2.11: KDE
/// strokes the selected tab only, an unselected one with no pen; WinUI's selected tab alone has
/// a border), so an unselected tab's stroke is set per call to the scope's width in no colour,
/// which keeps every tab the size its padding gives; and a tab is rounded on its two top corners
/// only, as both platforms that state a tab radius round it (Breeze `CornersTop`, WinUI
/// `TopCornerRadiusFilterConverter`, §2.11), the model's one `tab.tab(SELECTED).corners` on
/// each, an unselected tab only at the bar's outer ends where the tabs join, no gap between them
/// ([`outer_ends`]). The selected tab carries the line the theme states for it ([`tab_indicator`]);
/// between two tabs lies the line `tab.separator` states
/// (`native_theme_egui_widgets::tab::separators`), and round a bar laid in no stated way
/// (`tab.layout` unstated) the one `tab.bar` states, its lower side on the tabs' last row and open
/// under the selected one (`native_theme_egui_widgets::tab::bar_line`). Where the theme states
/// `tab.active_outward_corner_radius` ([`TabLook::flare`]), the selected tab's bottom corners
/// curve out into the bar, WinUI 3's folder tabs ([`tab_flares`]): its bottom edge is covered and
/// a flare spreads its fill from each foot into the bar's bottom edge, its outline running on
/// down the curve, painted after every tab with the tabs' own painter, so within the scroll
/// area's clip where the row scrolls; the row keeps that radius free before its first tab and
/// after its last, inside that clip, so the end tabs' flares show.
/// Where the theme's focus is always the selected tab's ([`TabLook::one_stop`]), the bar is one
/// focus stop and Left and Right select ([`step_tab`]); else egui's own keys stay.
/// `trailing` adds what follows the tabs, none where the theme lays its bar as GTK's notebook
/// (`tab.layout` `TabLayout::GtkNotebook`; GN-77: no menu button). Where it does and states its
/// scroll buttons' width, a row that scrolls is the notebook's ([`notebook_row`]): with room for its tabs, they stand from the bar's padding; without, a scroll button at each
/// end ([`notebook_button`]), no bar padding at those ends, and between them only whole tabs,
/// widened to share the room ([`notebook_shown`]). Where the theme states GTK's notebook's
/// interaction (`tab.interaction` `TabInteraction::GtkNotebook`), the bar is one focus stop, its
/// keys GTK's ([`notebook_key`]), and the scroll buttons move the current tab and are disabled
/// at the end it has reached ([`notebook_press`]). Returns the tab clicked or stepped to.
pub(crate) fn tab_bar<T: Copy + PartialEq>(
    reg: &mut Registry,
    ui: &mut egui::Ui,
    look: &TabLook,
    bar: TabBar<'_, T>,
    trailing: impl FnOnce(&mut egui::Ui, &mut Registry),
) -> Option<T> {
    let min_width = look.min_width;
    let flare = look.flare;
    let mut picked = None;
    let off = !ui.is_enabled();
    let strip = scoped_container(
        reg,
        ui,
        Role::Tab,
        if off {
            RoleVariant::Disabled
        } else {
            RoleVariant::Normal
        },
        bar.kind,
        |ui, tab, reg| {
            let mut line = look.line;
            // The strip in `tab.bar(NONE).fill`, `DISABLED`'s in a disabled bar, the tab scope's
            // `panel_fill`.
            let strip_fill = ui.visuals().panel_fill;
            if off {
                line = value(ui, |r| indicator_line(r, false)).unwrap_or(line);
                lay_disabled_tabs(ui, native_theme::WidgetState::NONE);
            }
            let layout = value(ui, |r| r.tab.layout).flatten();
            let qt_bar = layout == Some(native_theme::TabLayout::QTabBar);
            let notebook = layout == Some(native_theme::TabLayout::GtkNotebook);
            let sides = if qt_bar && bar.alone {
                [None; 4]
            } else {
                bar.padding
            };
            let padding = native_theme_egui::convert::to_margin(egui::Margin::ZERO, sides);
            // GTK's notebook's keys and presses where the theme states them (GN-81): the bar one
            // focus stop, its selected tab's, as the notebook holds the focus and no tab does
            let gtk_keys = value(ui, |r| r.tab.interaction).flatten()
                == Some(native_theme::TabInteraction::GtkNotebook);
            // GTK mirrors the notebook's strip from right to left: its tabs from the right,
            // the arrow that goes forward at the left (GN-81a)
            let mirrored = notebook
                && value(ui, |r| r.context.direction) == Some(native_theme::Direction::Rtl);
            let one_stop = look.one_stop || gtk_keys;
            // the selected tab's response, which takes the focus a scroll button's press gives
            // the notebook
            let mut notebook_tab: Option<egui::Id> = None;
            // GTK's notebook where the row scrolls: its own row in place of the scroll area and
            // the trailing widgets, with no bar padding at an end with a button (GN-77)
            let gtk_row = if notebook && bar.scroll {
                notebook_row(ui, look, &bar, padding)
            } else {
                None
            };
            let overflow = gtk_row.as_ref().is_some_and(|row| row.overflow);
            let padding = if overflow {
                // none at the two ends, where the buttons stand
                let none = egui::Margin::ZERO;
                egui::Margin {
                    left: none.left,
                    right: none.right,
                    ..padding
                }
            } else {
                padding
            };
            let scrolls = bar.scroll && gtk_row.is_none();
            let mut shown_tabs = None;
            let strip = egui::Frame::NONE.fill(strip_fill).inner_margin(padding);
            let mut open_tab = None;
            // what the bar's line is open under: the selected tab and its flares, as shown
            let mut open_under = None;
            let mut base_slot = None;
            let mut notebook_slot = None;
            let out = strip.show(ui, |ui| {
                // the line a bar alone stands on, laid under the tabs once its place is known
                if bar.alone {
                    base_slot = Some(ui.painter().add(egui::Shape::Noop));
                }
                // GTK's notebook line, drawn before the tabs
                if notebook {
                    notebook_slot = Some(ui.painter().add(egui::Shape::Noop));
                }
                if bar.full_width {
                    ui.set_min_width(ui.available_width());
                }
                // `shown`: the tabs a notebook row in overflow shows, and the room each is
                // widened by; every tab where it is `None`
                let mut tabs = |ui: &mut egui::Ui,
                                reg: &mut Registry,
                                shown: Option<&NotebookShown>| {
                    // The scope's `tab.tab(SELECTED).stroke` width and corners.
                    let idle = ui.visuals().widgets.inactive;
                    let top = egui::CornerRadius {
                        sw: 0,
                        se: 0,
                        ..idle.corner_radius
                    };
                    // The flares in the selected tab's own fill and outline.
                    let flare_paint = (ui.visuals().selection.bg_fill, idle.bg_stroke);
                    let gap = ui.spacing().item_spacing.x;
                    let qt_bar = value(ui, |r| r.tab.interaction).flatten()
                        == Some(native_theme::TabInteraction::QTabBar);
                    // Room for the end tabs' flares, inside the row's clip.
                    if let Some(r) = flare {
                        ui.add_space(r);
                    }
                    // a pass that shows no selected tab keeps none of an earlier pass's
                    ui.ctx().data_mut(|d| {
                        d.remove::<egui::Rect>(selected_tab_id(bar.element));
                    });
                    let mut selected_tab = None;
                    let mut laid = Vec::with_capacity(bar.tabs.len());
                    // of the bar's tabs only the one left last fades out
                    let among = ui.scope_id().with(bar.kind);
                    let mut held = false;
                    let mut stop = None;
                    for (index, (value, label)) in bar.tabs.iter().enumerate() {
                        if shown.is_some_and(|shown| !shown.range.contains(&index)) {
                            continue;
                        }
                        let selected = *value == bar.current;
                        let other = one_stop && !selected;
                        // egui takes the focus from a tab that takes none
                        held |= ui.memory(|m| m.has_focus(ui.next_auto_id()));
                        let sense = if other {
                            egui::Sense::CLICK
                        } else {
                            egui::Sense::click()
                        };
                        let corners = if selected || gap > 0.0 {
                            top
                        } else {
                            let last = index.checked_add(1) == Some(bar.tabs.len());
                            let ends = (index == 0, last);
                            outer_ends(top, ends, ui.layout().prefer_right_to_left())
                        };
                        let words = (look.label)(ui, label);
                        // its label's natural width in the tab's padding, at least the tab's
                        // least width (kde-more.md K257)
                        let least = native_theme_egui_widgets::tab::least_width(ui, words.clone());
                        let words = native_theme_egui_widgets::tab::label(ui, words);
                        let mut wide = least.unwrap_or(min_width);
                        // a notebook row's shown tab widened by its share of the room left
                        if let Some(shown) = shown {
                            wide += shown.extra(index);
                        }
                        let button = egui::Button::new(words)
                            .sense(sense)
                            .selected(selected)
                            .min_size(egui::Vec2 {
                                x: wide,
                                ..egui::Vec2::ZERO
                            })
                            .corner_radius(corners);
                        let fades = tab_fades(ui, (ui.next_auto_id(), among), selected);
                        // a disabled tab lights up under the pointer in Qt's bar alone; elsewhere
                        // not, as egui hovers no disabled widget
                        let over = off
                            && qt_bar
                            && ui
                                .ctx()
                                .read_response(ui.next_auto_id())
                                .is_some_and(|last| last.contains_pointer());
                        let lined = selected && !off;
                        let rest = (over || lined).then(|| ui.visuals().clone());
                        if over {
                            lay_disabled_tabs(ui, native_theme::WidgetState::HOVER);
                        }
                        if lined {
                            lay_selected_lines(ui);
                        }
                        // the label on Qt's baseline row (kde-more.md K259)
                        let r = tab.add(reg, ui, bar.tab_kind, |ui| {
                            label_on_row(ui, selected, |ui: &mut egui::Ui| {
                                if selected && look.open {
                                    // egui's frame in no pen, at the state's width, so the tab
                                    // keeps its size; the outline open at the bottom over it
                                    let kept = ui.visuals().widgets.clone();
                                    let w = &mut ui.visuals_mut().widgets;
                                    for state in [&mut w.inactive, &mut w.hovered, &mut w.active] {
                                        state.bg_stroke.color = egui::Color32::TRANSPARENT;
                                    }
                                    // below 1 the tab, its fill too, in a place under its label,
                                    // laid once the bar's place is known ([`lay_open_tab`])
                                    let below = ui.pixels_per_point() < 1.0;
                                    let slot = below.then(|| ui.painter().add(egui::Shape::Noop));
                                    let fill = ui.visuals().selection.bg_fill;
                                    if below {
                                        ui.visuals_mut().selection.bg_fill =
                                            egui::Color32::TRANSPARENT;
                                    }
                                    let response = ui.add(button);
                                    ui.visuals_mut().widgets = kept;
                                    ui.visuals_mut().selection.bg_fill = fill;
                                    let stroke = ui.style().interact_selectable(&response, true);
                                    let rect = drawn_box(ui, true, &response);
                                    match slot {
                                        Some(slot) => {
                                            open_tab = Some(OpenTab {
                                                slot,
                                                rect,
                                                clip: ui.clip_rect(),
                                                stroke: stroke.bg_stroke,
                                                corners: top,
                                                radius: look.open_radius,
                                                fill,
                                            });
                                        }
                                        None => {
                                            open_outline(ui, rect, stroke.bg_stroke, top);
                                        }
                                    }
                                    return response;
                                }
                                if selected {
                                    return ui.add(button);
                                }
                                // An unselected tab's outline in no pen, each state's at its own
                                // width: egui's frame takes each state's width out of its inner
                                // margin (`Frame::apply_stroke_and_expansion_without_layout_shift`,
                                // egui 0.38.0 `containers/frame.rs`, called by
                                // `theme/default_style.rs`, `StyleProvider<ButtonStyle>`), which
                                // `Button::stroke` does not put back (`widgets/button.rs`,
                                // `Button::atom_ui`, `Frame::stroke` alone), so one pen for every
                                // state would size the tab by the state's width.
                                let kept = ui.visuals().widgets.clone();
                                let w = &mut ui.visuals_mut().widgets;
                                for state in [&mut w.inactive, &mut w.hovered, &mut w.active] {
                                    state.bg_stroke.color = egui::Color32::TRANSPARENT;
                                }
                                if let Some(fades) = fades.as_ref().filter(|f| f.is_drawn()) {
                                    lay_tab_fill(ui, fades);
                                }
                                let response = ui.add(button);
                                ui.visuals_mut().widgets = kept;
                                response
                            })
                        });
                        if let Some(rest) = rest {
                            *ui.visuals_mut() = rest;
                        }
                        // its box, `tab.tab`'s margin from its place
                        let drawn = drawn_box(ui, selected, &r);
                        if let Some(fades) = &fades {
                            tab_focus_line(ui, look, label, selected, (&r, fades));
                        }
                        if !selected {
                            use native_theme::WidgetState as S;
                            let mut state = S::NONE;
                            if r.hovered() {
                                state |= S::HOVER;
                            }
                            if r.is_pointer_button_down_on() {
                                state |= S::PRESSED;
                            }
                            if off {
                                state |= S::DISABLED;
                            }
                            let own =
                                self::value(ui, |theme| indicator_line_at(theme, state)).flatten();
                            tab_indicator(ui, drawn, top, own);
                        }
                        if selected {
                            tab_indicator(ui, drawn, top, line);
                            selected_tab = Some(drawn);
                            // the flares reach their radius less the tab's outline out of it
                            // ([`tab_flares`]; W-89: 3 for a radius of 4 and an outline of 1)
                            let reach = flare.map(|r| (r - flare_paint.1.width).max(0.0));
                            let open = drawn.expand2(egui::Vec2 {
                                x: reach.unwrap_or_default(),
                                ..egui::Vec2::ZERO
                            });
                            open_under = Some(open.intersect(ui.clip_rect()));
                            let shown = drawn.intersect(ui.clip_rect());
                            ui.ctx().data_mut(|d| {
                                d.insert_temp(selected_tab_id(bar.element), shown);
                            });
                            stop = Some((index, r.clone()));
                            notebook_tab = Some(r.id);
                            if scrolls {
                                reveal_selected_tab(ui, bar.kind, index, r.rect, flare);
                            }
                        }
                        if let Some(id) = bar.tab_elements.get(index) {
                            reg.tag(id, &r);
                        }
                        if r.clicked() {
                            picked = Some(*value);
                        }
                        laid.push((r, selected));
                    }
                    let neighbours = laid.iter().map(|(tab, selected)| (tab, *selected));
                    native_theme_egui_widgets::tab::separators(ui, neighbours);
                    if let Some((index, tab)) = stop.filter(|_| one_stop && held) {
                        let to = if gtk_keys {
                            notebook_key(ui, &tab, (index, bar.tabs.len()), mirrored)
                        } else {
                            step_tab(ui, &tab, index)
                        };
                        if let Some(to) = to {
                            picked = bar.tabs.get(to).map(|(value, _)| *value).or(picked);
                        }
                    }
                    if let Some(r) = flare {
                        // `r` after the last tab, whose spacing has moved the cursor `gap` on.
                        ui.add_space(r - gap);
                        if let Some(rect) = selected_tab {
                            let bottom_line = line.is_some_and(|line| !line.top);
                            tab_flares(ui.painter(), rect, r, flare_paint, bottom_line);
                        }
                    }
                };
                // The trailing widgets, each in a role scope of its own. None under GTK's
                // notebook, whatever its scroll buttons state (GN-77: no menu button).
                let trailing = |ui: &mut egui::Ui, reg: &mut Registry| {
                    if notebook {
                        return;
                    }
                    if !qt_bar {
                        ui.scope(|ui| trailing(ui, reg));
                        return;
                    }
                    // `QTabBar`'s row is as high as its tabs (kde-more.md K249), which a wider
                    // button box beside them does not stretch: the widgets stand on the row's
                    // middle in the room above and below it, and take their width alone
                    let row = ui.available_rect_before_wrap();
                    let high = row.y_range().expand(row.height());
                    let room = egui::Rect::from_x_y_ranges(row.x_range(), high);
                    let layout = *ui.layout();
                    let place = egui::UiBuilder::new().max_rect(room).layout(layout);
                    let mut over = ui.new_child(place);
                    trailing(&mut over, reg);
                    let middle = egui::Rangef::point(row.center().y);
                    let taken = egui::Rect::from_x_y_ranges(over.min_rect().x_range(), middle);
                    ui.advance_cursor_after_rect(taken);
                };
                match &gtk_row {
                    // GTK's notebook in overflow: the first and the last tab shown running
                    // `NOTEBOOK_TAB_UNDER_BUTTON` under a scroll button at each end, which is
                    // drawn once the bar's place is known, and only whole tabs between them,
                    // widened to share the room left; no menu (`TabLayout::GtkNotebook`, GN-77)
                    Some(row) if row.overflow => {
                        let lead = row.button - NOTEBOOK_TAB_UNDER_BUTTON;
                        let room = ui.available_width() - 2.0 * lead;
                        let selected = bar.tabs.iter().position(|(value, _)| *value == bar.current);
                        let key = egui::Id::unique(bar.kind).with("notebook first tab");
                        let shown = notebook_shown(ui, key, row, room, selected);
                        // from the reading's start, mirrored from right to left as GTK's strip
                        // (GN-81a), in a row, so the layout takes the row's height
                        ui.horizontal(|ui| {
                            ui.with_layout(notebook_layout(mirrored), |ui| {
                                ui.add_space(lead);
                                tabs(ui, reg, Some(&shown));
                            });
                        });
                        shown_tabs = Some(shown);
                    }
                    // GTK's notebook with room for its tabs: from the bar's padding at the
                    // reading's start, the rest of the bar left free, no menu (GN-80, GN-77)
                    Some(_) => {
                        ui.horizontal(|ui| {
                            ui.with_layout(notebook_layout(mirrored), |ui| {
                                tabs(ui, reg, None);
                            });
                        });
                    }
                    None if bar.scroll => {
                        // In a row, so the right-to-left layout takes the row's height, not the
                        // rest of the panel's.
                        ui.horizontal(|ui| {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    trailing(ui, reg);
                                    // No bar: the trailing page menu reaches every tab, and a
                                    // tab row scrolls without a scroll bar under it, as a
                                    // native tab bar does.
                                    egui::ScrollArea::horizontal()
                                        .id_salt(bar.kind)
                                        .auto_shrink([false, true])
                                        .scroll_bar_visibility(
                                            egui::scroll_area::ScrollBarVisibility::AlwaysHidden,
                                        )
                                        .show(ui, |ui| {
                                            ui.with_layout(
                                                egui::Layout::left_to_right(egui::Align::Center),
                                                |ui| tabs(ui, reg, None),
                                            );
                                        });
                                },
                            );
                        });
                    }
                    None if bar.full_width => {
                        ui.horizontal(|ui| {
                            tabs(ui, reg, None);
                            trailing(ui, reg);
                        });
                    }
                    None => {
                        ui.horizontal_wrapped(|ui| {
                            tabs(ui, reg, None);
                            trailing(ui, reg);
                        });
                    }
                }
            });
            if let Some(slot) = base_slot
                && let Some(line) = bar_alone_line(ui, out.response.rect, !off)
            {
                ui.painter().set(slot, line);
            }
            let line_id = page_line_id(bar.element);
            ui.ctx().data_mut(|d| d.remove::<egui::Rect>(line_id));
            // the line round a bar laid in no stated way, its lower side on the tabs' last row
            // and open under the selected tab and its flares (windows-rows.md W-89)
            if layout.is_none() {
                let tabs = out.response.rect;
                native_theme_egui_widgets::tab::bar_line(ui, tabs, open_under);
                if !bar.alone
                    && let Some((line, _)) = bar_page_line(ui, !off)
                {
                    let row = tabs.with_min_y(tabs.bottom() - line.width);
                    ui.ctx().data_mut(|d| d.insert_temp(line_id, row));
                }
            }
            if let Some(open) = open_tab {
                lay_open_tab(ui, open, out.response.rect, strip_fill);
            }
            // GTK's notebook: the line on the bar's last row, under the tabs, taking no room
            // (GN-46, GN-78)
            if let Some(slot) = notebook_slot
                && let Some((line, _)) = bar_page_line(ui, !off)
            {
                let tabs = out.response.rect;
                let row = egui::Rect::from_min_max(
                    egui::pos2(tabs.left(), tabs.bottom() - line.width),
                    tabs.right_bottom(),
                );
                let shape = egui::Shape::rect_filled(row, egui::CornerRadius::ZERO, line.color);
                ui.painter().set(slot, shape);
                ui.ctx().data_mut(|d| d.insert_temp(line_id, row));
            }
            // GTK's notebook in overflow: a scroll button at each end of the bar, its full
            // height, over the tabs; the one at the end the strip has reached disabled (GN-77),
            // where the theme states GTK's presses the end the current tab has reached (GN-81a)
            if let (Some(row), Some(shown)) = (&gtk_row, &shown_tabs) {
                let place = out.response.rect;
                let count = bar.tabs.len();
                let current = bar.tabs.iter().position(|(value, _)| *value == bar.current);
                let reached = |end| match (current, end) {
                    (Some(index), NotebookEnd::Back) => index > 0,
                    (Some(index), NotebookEnd::Forward) => index.saturating_add(1) < count,
                    (None, _) => false,
                };
                // the button that goes back at the reading's start, at the right from right to
                // left (GN-81a)
                let (start, finish) = (place.left(), place.right() - row.button);
                let (back_at, forward_at) = if mirrored {
                    (finish, start)
                } else {
                    (start, finish)
                };
                let ends = [
                    (NotebookEnd::Back, back_at, shown.range.start > 0),
                    (NotebookEnd::Forward, forward_at, shown.range.end < count),
                ];
                for (end, left, moves) in ends {
                    let enabled = if gtk_keys { reached(end) } else { moves };
                    let rect = egui::Rect::from_x_y_ranges(
                        egui::Rangef::new(left, left + row.button),
                        place.y_range(),
                    );
                    let response = notebook_button(ui, rect, (end, mirrored), enabled, bar.icons);
                    tab.record(reg, &response, NOTEBOOK_BUTTON_KIND);
                    let Some(index) = current.filter(|_| gtk_keys) else {
                        continue;
                    };
                    let (to, focus) = notebook_press(ui, &response, end, enabled, (index, count));
                    if focus && let Some(id) = notebook_tab {
                        ui.memory_mut(|m| m.request_focus(id));
                    }
                    if let Some(to) = to {
                        picked = bar.tabs.get(to).map(|(value, _)| *value).or(picked);
                    }
                }
            }
            // the line the tabs stand on where a page lies under `QTabBar`'s tabs: in a row of
            // its own under them, the bar one line taller (K249, K813, K814: a document-mode
            // `QTabWidget`'s line in the row under the 30 of its tabs), open under the selected
            // tab inside its own side lines, which meet it
            match bar_page_line(ui, !off).filter(|_| !bar.alone && qt_bar) {
                Some((line, sides)) => {
                    let tabs = out.response.rect;
                    // inside the bar's own padding at its two sides, as the framed pane's line
                    // starts at its left line (K814: at x 1, as tab 0)
                    let [_, right, _, left] = tab_bar_padding(ui).map(Option::unwrap_or_default);
                    let row = egui::Rect::from_min_max(
                        egui::pos2(tabs.left() + left, tabs.bottom()),
                        egui::pos2(tabs.right() - right, tabs.bottom() + line.width),
                    );
                    let open = ui
                        .ctx()
                        .data(|d| d.get_temp::<egui::Rect>(selected_tab_id(bar.element)))
                        .map(|tab| inside_side_lines(tab, sides));
                    paint_open_line(ui.painter(), row, line.color, open);
                    let below = ui.allocate_rect(row, egui::Sense::hover());
                    ui.ctx().data_mut(|d| d.insert_temp(line_id, row));
                    out.response.union(below)
                }
                None => out.response,
            }
        },
    );
    if let Some(note) = look.gap_unstated {
        reg.amend_last(|i| {
            i.not_themeable
                .push(("the gap between tabs", note.to_string()));
        });
    }
    reg.tag(bar.element, &strip);
    picked
}
