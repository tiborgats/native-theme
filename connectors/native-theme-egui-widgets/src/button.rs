//! [`Button`]: egui's button in the theme's look of the state it is in, on or off.

use std::borrow::Cow;

use native_theme_egui::convert::to_corner_radius;
use native_theme_egui::egui;
use native_theme_egui::native_theme::fonts::{
    MnemonicControlKind, MnemonicEffect, MnemonicLineHost,
};
use native_theme_egui::native_theme::{
    ButtonQuery, Direction, IconStyle, PartStated, PartStyle, ResolvedTheme as NtResolvedTheme,
    Stroke, StyleQuery, TextStated, TextStyle, ToolbarButtonFocus, WholePixelCentring, WidgetState,
};
use native_theme_egui::stroke_color_over;
use native_theme_egui::{Note, Role, ThemeAtlas};

use crate::dialog::row_button;
use crate::menu::mnemonic::{self, Keep, Marked};
use crate::{
    dialog, fade, keys, layers, look, motion, part_boxes, reads, scope, small_parts, text,
};

/// Which button a [`Button`] is: which of the theme's parts it is drawn from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ButtonKind {
    /// A push button: `button.body`, `.label` and `.icon`.
    #[default]
    Push,
    /// The default button of a dialog: the push button's parts asked with `DEFAULT`. In a
    /// [`dialog::Dialog`] Enter presses it where no widget takes the key.
    Default,
    /// A primary button: the push button's parts in the `Primary` variant.
    Primary,
    /// A flat button: the push button's parts in the `Flat` variant, its frame hidden at rest
    /// while it is off.
    Flat,
    /// A tool bar's button: `toolbar.button`, `.button_label` and `.button_icon`, with the line
    /// of `toolbar.text_button_stroke` where it shows a text and its state has none, its frame
    /// hidden at rest while it is off unless the theme fills or lines it at rest, and out of the Tab
    /// order where the theme says (`toolbar.button_focus`), whose press leaves the keyboard focus
    /// where it is or takes it, as the theme says there too. It is padded by the toolbar
    /// scope's `spacing.button_padding` (`toolbar.button(NONE).padding` inside its line) where the
    /// theme states it, else by `button.body(NONE).padding`, its left and its top side, laid inside
    /// `toolbar.button(NONE).margin` where the theme states it, its own height, its content,
    /// padding and margin, centred in a row ([`in_tool_margin`]).
    Tool,
}

/// A button whose fill, outline, corners, label and icon colour are the theme's in the state it
/// is drawn in, whether it is on (selected) or not.
///
/// **Tier W.** egui's own `Button` in the role's scope (`Role::Button`, or `Role::Toolbar` for
/// [`ButtonKind::Tool`]; `Selected` while on, `Disabled` while disabled), prepared for the pass:
/// the state is read from the button's response of the previous pass, where egui reads it
/// (`Context::read_response`), and the theme's look at that state, with `CHECKED` while on and
/// `DEFAULT` for [`ButtonKind::Default`], is written into the scope's `widgets.inactive`,
/// `.hovered` and `.active`, and while on into its `selection`, which egui's selected button is
/// painted from. egui's default style paints a selected button in `selection.bg_fill` and
/// `selection.stroke` in every state, and picks one look for a press and a focus alike
/// (`Response::widget_state`); this button takes each state's own: a press `PRESSED`, a focus
/// that followed a key `FOCUS_VISIBLE`, any other focus `FOCUSED`
/// ([`native_theme_egui::focus_by_key`]). A state's value is read only where a rule states it
/// for that state, while on a rule for `CHECKED` (spec §10, rules 0 and 0a); each value the
/// theme does not state so keeps the scope's own look of that state: egui's selected button's
/// fill and label while on, and a primary button's while off, the entry egui draws the state in
/// otherwise, and for a flat button the flat button's states as the connector lays them
/// (`native_theme_egui::flat_button`). `Button::selected` is called where the application said the
/// button is on or off, so a screen reader hears it as a toggle; layout, interaction and the
/// rest of its accessibility are egui's.
///
/// Its fill and outline change from one state to another by the fades the part states
/// (`fades` of `button.body`, or of `toolbar.button`: kde-breeze's line and pressed fill come at
/// once and leave over 100 ms), else over the part's `transition`; its label, its icon and
/// whatever no fade names change at once.
///
/// Its contents stand together in the middle of a button wider than they are, in every layout,
/// unless one of them grows (`egui::AtomExt::atom_grow`); egui has them in the middle of a row's
/// button only.
///
/// A push button's frame stands inside `button.body(NONE).margin` of its variant where the theme
/// states it, the box it takes in its `Ui` that much larger (kde-more.md K180, K262: Breeze's
/// frame 1 inside a box 84 wide at least); the response is the frame's.
///
/// A button that shows a text is at least `button.body(NONE).min_size[0]` of its variant wide;
/// one that shows an icon alone has no least width from the theme
/// (Breeze 6.8.4 `Style::pushButtonSizeFromContents`). A tool button is at least
/// `toolbar.button(NONE).min_size` each way the theme states it (gnome-black-box.md GN-51,
/// GN-13: adwaita's image button 34 x 34), its content and padding where it states none; one
/// drawn as a push button takes the push button's. One that shows an image alone is
/// `toolbar.image_button_width` wide where the theme states it, the image in its middle, and wider
/// only where the image asks for more inside its line (macos-rows.md MAC-60.59: 40 on macOS 15,
/// 36 on 27, its padding beside a title alone). Where the theme states
/// `button.even_label_box`, the box round all lines of a text is even each way, but in a tool
/// button and a [`Self::small`] one. A tool button that shows a text alone keeps
/// `toolbar.button_label_spaces` advances of its font's space beside it, each rounded to a whole
/// point, its label in the middle (kde-more.md K258: Qt's `QToolButton` adds two); the label's
/// natural width and the space's advance as Qt gives them in its face
/// (`native_theme_egui::fonts::natural_width`, `native_theme_egui::fonts::space_advance`), and
/// egui's own where those rules do not reach the face.
///
/// A disabled button opens the role's `Disabled` scope and is faded by egui, the crate's default
/// (see *Disabled* in the crate's documentation). Tab goes past a button, and its keys are then
/// nobody's, where the theme states `button.takes_tab` `false` and, of a bar's, no
/// `toolbar.button_focus`. A disabled tool button that is on, where the
/// theme states no fill for `CHECKED` and no opacity dims it (material-3), has the disabled
/// button's own fill, none where unstated, not egui's selected button's, which would show it as
/// enabled.
///
/// With no atlas installed, it renders plain `egui::Button`.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct Button<'a> {
    atoms: egui::Atoms<'a>,
    kind: ButtonKind,
    selected: Option<bool>,
    enabled: bool,
    small: bool,
    min_size: egui::Vec2,
    image_disabled: Option<egui::Image<'a>>,
    image_lightened: Option<egui::Image<'a>>,
    image_tint_follows_icon_color: bool,
    tab_stop: bool,
    /// Whether it goes without a bar's line round a text ([`Button::unlined`]).
    unlined: bool,
    /// The label written with Qt's `&` marks, where it opted in ([`Button::mnemonic`]).
    marked: Option<Marked>,
    /// Whether the button is cut to the room it is given ([`Button::cut_to_room`]).
    cut: bool,
    /// Whether it stands in a dialog's button row ([`Button::in_dialog_row`]).
    in_row: bool,
}

impl<'a> Button<'a> {
    /// A push button showing `atoms`: a text, an image, or both, as `egui::Button::new` takes
    /// them.
    pub fn new(atoms: impl egui::IntoAtoms<'a>) -> Self {
        Self {
            atoms: atoms.into_atoms(),
            kind: ButtonKind::Push,
            selected: None,
            enabled: true,
            small: false,
            min_size: egui::Vec2::ZERO,
            image_disabled: None,
            image_lightened: None,
            image_tint_follows_icon_color: false,
            tab_stop: false,
            unlined: false,
            marked: None,
            cut: false,
            in_row: false,
        }
    }

    /// A button of a dialog's button row, what `dialog.button` states in place of
    /// `button.body`'s.
    pub(crate) fn in_dialog_row(mut self) -> Self {
        self.in_row = true;
        self
    }

    /// Lays the button no wider than the room its `Ui` gives it: a label wider than that room is
    /// cut, and the theme's least width (`button.body(NONE).min_size[0]`) gives way to the room,
    /// as a row of buttons sharing a footer lays one wider than its share (K1070).
    pub(crate) fn cut_to_room(mut self) -> Self {
        self.cut = true;
        self
    }

    /// A push button showing `label` written with Qt's mnemonics, as
    /// [`crate::menu::Item::mnemonic`] reads it: `&x` marks x, `&&` is a literal `&`
    /// (`native_theme::fonts::qt_mnemonic`, K599 to K602), shown with its marks stripped. Where
    /// the theme states a mode (`typography.mnemonic_underline`, kde-breeze), the marked character
    /// is underlined while the mode shows the line, one solid row in the label's colour at scale
    /// 1 and two at 2 (K627; Qt's band where the theme states `typography.mnemonic_line`
    /// `qt_band`, K667 to K669), the label then shaped in pieces split at its mark and centred on
    /// the width the pieces are drawn in (K707), the line cut 2 logical pixels inside the
    /// button's rect, its margin within, kerning or not (K708); and Alt with its letter, while
    /// every menu is closed, clicks it, the focus where it was (K616), or, where other controls,
    /// titles of the window's bar or shortcuts handed in (`menu::alt_shortcuts`) share the
    /// letter, gives it the focus alone on its turn (K621, K622, K691), by core's
    /// `fonts::mnemonic_in_window`. A disabled button takes no letter and leaves every tie
    /// (K623), as one not laid does (K624). Where the theme states no mode, the marks are
    /// stripped alone, no line and no key.
    pub fn mnemonic(label: impl Into<egui::RichText>) -> Self {
        let mut button = Self::new(());
        button.marked = Some(Marked::new(label));
        button
    }

    /// Keeps a tool button in the Tab order whatever `toolbar.button_focus` says, for one
    /// that stands in no tool bar.
    pub(crate) fn tab_stop(mut self) -> Self {
        self.tab_stop = true;
        self
    }

    /// Draws a tool button that shows a text without `toolbar.text_button_stroke`, for one that
    /// stands in no tool bar.
    #[cfg(any(feature = "datepicker", test))]
    pub(crate) fn unlined(mut self) -> Self {
        self.unlined = true;
        self
    }

    /// Which button it is; [`ButtonKind::Push`] unless set.
    pub fn kind(mut self, kind: ButtonKind) -> Self {
        self.kind = kind;
        self
    }

    /// Whether the button is on: drawn in the theme's look with `CHECKED`, and reported to
    /// assistive technology as a toggle in that state (`egui::Button::selected`).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    /// `false` shows the disabled button and ignores input.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// As high as the text, as `egui::Button::small`.
    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }

    /// The least size, as `egui::Button::min_size`, beside the theme's own least width.
    pub fn min_size(mut self, min_size: egui::Vec2) -> Self {
        self.min_size = min_size;
        self
    }

    /// The picture drawn in place of the button's first image while the button is disabled, where
    /// the theme draws the icon in the greys of its colours (`IconRenderingMode::Grayscale`):
    /// `native_theme::icons::gray_icon` of the icon's data, which egui's tint cannot make. For
    /// an icon in its own colours, without [`Self::image_tint_follows_icon_color`].
    pub fn image_disabled(mut self, image: egui::Image<'a>) -> Self {
        self.image_disabled = Some(image);
        self
    }

    /// The picture drawn in place of the button's first image in an enabled state where the
    /// theme draws the icon with its colours lightened (`IconRenderingMode::Lightened`, kde-breeze's
    /// hovered and pressed tool button, kde-more.md K268): `native_theme::icons::lightened_icon`
    /// of the icon's data (the connector's `icons::custom_icon_to_lightened_image`), which egui's
    /// tint cannot make. For an icon in its own colours, without
    /// [`Self::image_tint_follows_icon_color`]: an icon of one colour takes the colour the theme
    /// states, lightened already.
    pub fn image_lightened(mut self, image: egui::Image<'a>) -> Self {
        self.image_lightened = Some(image);
        self
    }

    /// Whether an image in the button takes the state's icon colour (`button.icon`, or
    /// `toolbar.button_icon`) as its tint, where the theme states one, else the colour the
    /// button letters its label in at the state (egui's own
    /// `Button::image_tint_follows_text_color`), that one
    /// `native_theme::icons::lightened` where the theme draws the icon lightened
    /// (`IconRenderingMode::Lightened`). Off by default, as egui's: egui's tint
    /// multiplies, so switch it on only for an image of one colour loaded white: the connector's
    /// `icons::custom_icon_to_image_in(ctx, provider, key, Color32::WHITE)`, which gives none for
    /// an icon in several colours, and makes white a Breeze icon too, whose own stylesheet a
    /// key's tint (`icons::IconKey::tint`) does not reach; an image in other colours, drawn
    /// untinted, keeps them only with this off. An image with a tint of its
    /// own, not `Color32::WHITE`, keeps it. Either way the image is drawn at the opacity the
    /// theme states for the icon at the state. An image laid in a nested `egui::ContainerAtom`
    /// (an icon in a box of its own) takes the colour too where an atlas is installed; without
    /// one, egui's own tint reaches the button's own images alone.
    pub fn image_tint_follows_icon_color(mut self, follows: bool) -> Self {
        self.image_tint_follows_icon_color = follows;
        self
    }
}

/// `egui::Button` of `atoms` with the button's own settings: `selected` where given, the frame
/// hidden at rest for a flat or tool button that is not on, unless `filled_at_rest` (a tool
/// button the theme fills at rest), `small` and `min_size`.
fn egui_button<'a>(
    atoms: egui::Atoms<'a>,
    kind: ButtonKind,
    selected: Option<bool>,
    filled_at_rest: bool,
    (small, min_size): (bool, egui::Vec2),
) -> egui::Button<'a> {
    let mut button = egui::Button::new(atoms).min_size(min_size);
    if small {
        button = button.small();
    }
    if let Some(selected) = selected {
        button = button.selected(selected);
    }
    if matches!(kind, ButtonKind::Flat | ButtonKind::Tool)
        && selected != Some(true)
        && !filled_at_rest
    {
        button = button.frame_when_inactive(false);
    }
    button
}

/// Whether there is a text in `atoms`, not an icon alone.
fn shows_text(atoms: &egui::Atoms<'_>) -> bool {
    atoms.iter_texts().any(|text| !text.is_empty())
}

/// Whether `atoms` show an image, one laid in a nested `egui::ContainerAtom` too (an icon in a
/// box of its own).
fn shows_image(atoms: &egui::Atoms<'_>) -> bool {
    atoms.iter().any(|atom| match &atom.kind {
        egui::AtomKind::Image(_) => true,
        egui::AtomKind::Container(container) => shows_image(&container.atoms),
        _ => false,
    })
}

/// Whether `atoms` show an image, or what is painted in the place of one, and no text, one laid in
/// a nested `egui::ContainerAtom` counted too.
fn shows_image_alone(atoms: &egui::Atoms<'_>) -> bool {
    fn letters(atoms: &egui::Atoms<'_>) -> bool {
        atoms.iter().any(|atom| match &atom.kind {
            egui::AtomKind::Text(text) => !text.is_empty(),
            egui::AtomKind::Container(container) => letters(&container.atoms),
            _ => false,
        })
    }
    let pictured = |atom: &egui::Atom<'_>| !matches!(atom.kind, egui::AtomKind::Text(_));
    atoms.iter().any(pictured) && !letters(atoms)
}

/// Each image of `atoms` through `map`, told whether it is laid in a nested
/// `egui::ContainerAtom` ([`shows_image`]), where egui's `Atoms::map_images` reaches the
/// button's own images alone.
fn map_images<'a>(
    atoms: &mut egui::Atoms<'a>,
    map: &mut dyn FnMut(egui::Image<'a>, bool) -> egui::Image<'a>,
) {
    map_images_in(atoms, map, false);
}

/// [`map_images`] of `atoms`, laid in a nested container where `nested`.
fn map_images_in<'a>(
    atoms: &mut egui::Atoms<'a>,
    map: &mut dyn FnMut(egui::Image<'a>, bool) -> egui::Image<'a>,
    nested: bool,
) {
    atoms.map_kind(|kind| match kind {
        egui::AtomKind::Image(image) => egui::AtomKind::Image(map(image, nested)),
        egui::AtomKind::Container(mut container) => {
            map_images_in(&mut container.atoms, map, true);
            egui::AtomKind::Container(container)
        }
        kind => kind,
    });
}

/// `image`, an icon fitted in `side` square, as a button's atom in that square: the image in its
/// own shape in the middle of it, in a nested `egui::ContainerAtom` ([`map_images`] reaches it).
/// egui lays an image in the size it fits to, which is no square for an icon that is not, an SF
/// Symbol's raster, so a button of it would be as high and as wide as that shape; an image atom
/// of the square's size (`egui::AtomExt::atom_size`) is painted across the whole square,
/// stretched.
pub(crate) fn in_icon_square(image: egui::Image<'_>, side: f32) -> egui::Atom<'_> {
    let square = egui::ContainerAtom::new(image)
        .min_size(egui::Vec2::splat(side))
        .align2(egui::Align2::CENTER_CENTER);
    egui::Atom::container(square)
}

/// The room a text-only tool button keeps beside its label, `toolbar.button_label_spaces`, in
/// advances of the space: `None` where the theme states none, `Err(home)` where it states one
/// that is no length.
pub(crate) fn label_spaces(r: &NtResolvedTheme) -> Result<Option<f32>, &'static str> {
    match r.toolbar.button_label_spaces {
        None => Ok(None),
        Some(spaces) => scope::length(spaces)
            .map(Some)
            .ok_or("toolbar.button_label_spaces"),
    }
}

/// The width of a tool button that shows an image alone, `toolbar.image_button_width`: `None`
/// where the theme states none, `Err(home)` where it states one that is no length.
pub(crate) fn image_width(r: &NtResolvedTheme) -> Result<Option<f32>, &'static str> {
    match r.toolbar.image_button_width {
        None => Ok(None),
        Some(width) => scope::length(width)
            .map(Some)
            .ok_or("toolbar.image_button_width"),
    }
}

/// The width a button of `atoms` takes with `spaces` advances of its font's space beside its
/// text, each rounded to a whole point, halves up (kde-more.md K258: `QToolButton::sizeHint`
/// adds two to a text-only label): egui's frame margin, each text at its natural width as Qt
/// sizes a label (`native_theme_egui::fonts::natural_width`, K257, where the theme states
/// `typography.text_metrics`; as egui lays it where it states none or that rule does not reach
/// its face or text) and the gaps between them, and that room. `None` where
/// `atoms` is no text alone, an icon among them or no text at all. The space's advance is Qt's in
/// the text's face (`native_theme_egui::fonts::space_advance`, K258), and egui's own, rounded,
/// where the theme states no `typography.text_metrics` or that rule does not reach the face, as the model allows a connector without that face's
/// reading (`ToolbarWidget::button_label_spaces`).
fn spaced_width(ui: &egui::Ui, atoms: &egui::Atoms<'_>, spaces: f32) -> Option<f32> {
    if shows_image(atoms) || !shows_text(atoms) {
        return None;
    }
    let font = text::button_font(ui.style());
    let extend = egui::TextWrapMode::Extend;
    let mut wide = scope::button_margin(ui.style(), &ui.visuals().widgets.inactive)
        .sum()
        .x;
    // the face the first text is laid in, whose space the room counts
    let mut spaced = None;
    for (at, atom) in atoms.iter().enumerate() {
        if at > 0 {
            wide += ui.spacing().icon_spacing;
        }
        let sized =
            (atom.clone()).into_sized(ui, egui::Vec2::INFINITY, Some(extend), font.clone().into());
        let natural = match &sized.kind {
            egui::SizedAtomKind::Text(galley) => {
                let laid = galley.job.sections.first();
                spaced = spaced.or_else(|| laid.map(|s| s.format.font_id.clone()));
                atom.size
                    .is_none()
                    .then(|| text::natural_width(ui.ctx(), galley))
                    .flatten()
            }
            _ => None,
        };
        wide += natural.unwrap_or(sized.size.x);
    }
    let font = spaced.unwrap_or(font);
    let space = text::qt_width(ui.ctx(), &font, " ", text::QtWidth::Space).unwrap_or_else(|| {
        // the toolkit's own advance where the rule does not reach the face
        let own = ui.fonts_mut(|fonts| fonts.glyph_width(&font, ' '));
        (own + 0.5).floor()
    });
    Some(wide + spaces * space)
}

/// Puts `atoms` in the order a widget shows them in from right to left, the first at the right;
/// the text egui cuts or wraps to the room, the first where none is marked
/// (`egui-0.38.0/src/atomics/container_atom.rs`, `ContainerAtom::measure`), stays that one.
pub(crate) fn from_right(atoms: &mut egui::Atoms<'_>) {
    if !atoms.any_shrink() {
        let first = atoms
            .iter_mut()
            .find(|atom| matches!(atom.kind, egui::AtomKind::Text(_)));
        if let Some(text) = first {
            text.shrink = true;
        }
    }
    atoms.reverse();
}

/// `atoms` so that they stand together in the middle of a button wider than they are, and whether
/// they are for a button without a gap of its own: egui has them at the side the layout of `ui`
/// begins at (`egui-0.38.0/src/atomics/container_atom.rs`,
/// `SizedContainerAtom::paint_at_with_selection`), the platform in the middle in every layout
/// (kde-more.md K246). They then stand between two atoms that grow, egui's gaps atoms among them.
/// Left as they are where the layout centres them, and where one of them grows.
fn in_the_middle<'a>(ui: &egui::Ui, atoms: egui::Atoms<'a>) -> (egui::Atoms<'a>, bool) {
    let centred = ui.layout().horizontal_align() == egui::Align::Center;
    if centred || atoms.iter().any(|atom| atom.grow) {
        return (atoms, false);
    }
    let mut middle = egui::Atoms::new(egui::Atom::grow());
    for (at, atom) in atoms.into_iter().enumerate() {
        if at > 0 {
            middle.push_right(egui::Atom {
                size: Some(egui::vec2(ui.spacing().icon_spacing, 0.0)),
                ..Default::default()
            });
        }
        middle.push_right(atom);
    }
    middle.push_right(egui::Atom::grow());
    (middle, true)
}

/// Lays each text of `atoms`, a label in the style `label`, with the style's gap between its
/// lines ([`text::gapped`]) and, where `even`, in a box of even width and height round all of
/// them (`button.even_label_box`, kde-more.md K180), in a button at least `min_width` wide; a
/// text wrapped or cut to the room there is, as egui does it
/// (`egui-0.38.0/src/atomics/container_atom.rs`, `ContainerAtom::measure`), no wider than that
/// room. A text given a size by the application keeps it.
fn own_label(
    ui: &egui::Ui,
    atoms: &mut egui::Atoms<'_>,
    min_width: f32,
    (label, even): (&TextStyle, bool),
) {
    let is_text = |atom: &egui::Atom<'_>| {
        matches!(atom.kind, egui::AtomKind::Text(_))
            && atom.size.is_none()
            && atom.max_size.x.is_infinite()
    };
    let font = text::button_font(ui.style());
    let mode = ui.wrap_mode();
    let extend = egui::TextWrapMode::Extend;
    let shrinks = if mode == extend {
        None
    } else {
        let own = atoms.iter().position(|atom| atom.shrink);
        own.or_else(|| atoms.iter().position(is_text))
    };
    let mut used = scope::button_margin(ui.style(), &ui.visuals().widgets.inactive)
        .sum()
        .x;
    for (at, atom) in atoms.iter().enumerate() {
        if at > 0 {
            used += ui.spacing().icon_spacing;
        }
        if shrinks.is_some() && shrinks != Some(at) {
            let room = egui::Vec2::INFINITY;
            let sized = atom
                .clone()
                .into_sized(ui, room, Some(extend), font.clone().into());
            used += sized.size.x;
        }
    }
    let room = ui.available_width().max(min_width) - used;
    for (at, atom) in atoms.iter_mut().enumerate() {
        if !is_text(atom) {
            continue;
        }
        let egui::AtomKind::Text(words) = std::mem::take(&mut atom.kind) else {
            continue;
        };
        let (mode, room) = if shrinks == Some(at) {
            (mode, room)
        } else {
            (extend, f32::INFINITY)
        };
        let galley = words.into_galley(ui, Some(mode), room, font.clone());
        let galley = text::gapped(galley, Some(label));
        if even {
            let size = galley.size();
            let even = |length: f32| (0.5 * length).ceil() + (0.5 * length).ceil();
            let width = even(size.x).min(room.max(size.x));
            atom.size = Some(egui::vec2(width, even(size.y)));
        }
        atom.kind = egui::AtomKind::Text(galley.into());
    }
}

impl egui::Widget for Button<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let Self {
            mut atoms,
            kind,
            selected,
            enabled,
            small,
            min_size,
            image_disabled,
            image_lightened,
            image_tint_follows_icon_color,
            tab_stop,
            unlined,
            marked,
            cut,
            in_row,
        } = self;
        let atlas = ThemeAtlas::from_ctx(ui.ctx());
        let Some(r) = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx())) else {
            if let Some(marked) = &marked {
                let font = egui::FontSelection::FontId(text::button_font(ui.style()));
                atoms = egui::Atoms::new(marked.stripped(ui, font));
            }
            let button = egui_button(atoms, kind, selected, false, (small, min_size))
                .image_tint_follows_text_color(image_tint_follows_icon_color);
            let response = ui.add_enabled(enabled, button);
            dialog::keep_button(ui, kind, &response);
            return response;
        };
        // a push button in a dialog clicks on Enter (K177), a tool button never
        let enter = if kind != ButtonKind::Tool && dialog::takes_enter(ui) {
            keys::Enter::Clicks
        } else {
            keys::Enter::Presses
        };
        let on = selected == Some(true);
        let role = match kind {
            ButtonKind::Tool => Role::Toolbar,
            _ => Role::Button,
        };
        // what gives a bar's button the focus; one that stands in no bar keeps egui's own rule
        let focus = r
            .toolbar
            .button_focus
            .filter(|_| kind == ButtonKind::Tool && !tab_stop);
        let skips_tab = match focus {
            Some(focus) => focus == ToolbarButtonFocus::Never,
            None => keys::passed_by(r),
        };
        // a bar's button of a text and no image drawn as a push button where the theme says so
        // (`toolbar.text_button_as_push_button`, GN-51): the push button's scope, look, padding,
        // margin and least size, still the bar's in its keys, focus and place in the bar
        let tool = kind == ButtonKind::Tool;
        let kind = if tool
            && r.toolbar.text_button_as_push_button == Some(true)
            && shows_text(&atoms)
            && !shows_image(&atoms)
        {
            ButtonKind::Push
        } else {
            kind
        };
        let role = if kind == ButtonKind::Tool {
            role
        } else {
            Role::Button
        };
        // the line of a bar's button that shows a text, where its state has none of its own
        let in_bar = kind == ButtonKind::Tool && !tab_stop && !unlined;
        let texted = marked.is_some() || shows_text(&atoms);
        let line = (r.toolbar.text_button_stroke.as_ref()).filter(|_| in_bar && texted);
        // a fill stated as none shows no frame, but for the line stated beside it
        let filled_at_rest = kind == ButtonKind::Tool && {
            let rest = r.toolbar.button(WidgetState::NONE);
            let lined = line.is_some_and(|line| *line != Stroke::None)
                && !rest.stated.contains(PartStated::STROKE);
            lined || (rest.stated.contains(PartStated::FILL) && small_parts::shows(&rest))
        };
        // the margin round the button's frame, inside its box; one the theme states in a form
        // egui cannot lay out is none, egui's own, and `crate::fills_unmapped` notes it
        // (`Look::noted`)
        let row = row_button::of(r).filter(|_| in_row && kind != ButtonKind::Tool);
        let (rest, _, _) = Look::parts(r, kind, WidgetState::NONE, WidgetState::NONE);
        let rest = match row {
            Some(own) => row_button::over(rest, own),
            None => rest,
        };
        let margin = match row {
            Some(_) => row_button::margin(&rest),
            None => box_margin(r, kind),
        };
        let margin = margin.unwrap_or(egui::Margin::ZERO);
        let caller = fade::Caller::of(ui);
        let lay = |ui: &mut egui::Ui| {
            scope::open_selected(ui, role, on, enabled, |ui| {
                if cut {
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                }
                if kind == ButtonKind::Tool {
                    // its own height, not the toolbar cell's `interact_size.y`, the bar's
                    // (`toolbar.bar(NONE).min_size[1]`) where stated ([`in_tool_box`])
                    ui.spacing_mut().interact_size.y = 0.0;
                    pad_as_push(ui, r);
                }
                if let Some(own) = row {
                    row_button::lay(ui, own, &rest);
                }
                // The id egui's `Button::atom_ui` styles the button by: the scope's next.
                let id = ui.next_auto_id();
                keys::add(ui, id, enter, |ui, press| {
                    // Alt and its letter of this pass (K616, K621): clicked below, or focused
                    // now, before it is laid
                    let effect = marked.as_ref().and_then(|_| mnemonic::control_key(ui, id));
                    if effect == Some(MnemonicEffect::Focus) {
                        ui.memory_mut(|m| m.request_focus(id));
                    }
                    let mut state = look::pass_state(ui, id);
                    if press.held {
                        state |= WidgetState::PRESSED;
                    }
                    if on {
                        state |= WidgetState::CHECKED;
                    }
                    if kind == ButtonKind::Default {
                        state |= WidgetState::DEFAULT;
                    }
                    if kind == ButtonKind::Flat {
                        // the flat button's own look of each state, as the connector lays it
                        let scheme = ui.ctx().theme();
                        let _ = native_theme_egui::flat_button(r, scheme, ui.visuals_mut());
                    }
                    let look_at = |state: WidgetState| {
                        let look = Look::of(r, kind, state, &mut Vec::new()).lined(line, state);
                        match row {
                            Some(own) => look.in_row(own),
                            None => look,
                        }
                    };
                    let look = look_at(state);
                    // at rest egui paints no frame of such a button (`Button::frame_when_inactive`)
                    let frameless = |state: WidgetState| {
                        matches!(kind, ButtonKind::Flat | ButtonKind::Tool)
                            && !on
                            && !filled_at_rest
                            && !state.intersects(FRAMED)
                    };
                    let ((fill, line), changing) =
                        motion::shown(ui.ctx(), (id, None), r, (&rest, &look.body), state, |at| {
                            if frameless(at) {
                                return (egui::Color32::TRANSPARENT, egui::Stroke::NONE);
                            }
                            look_at(at).frame(ui.visuals(), at, kind, on)
                        });
                    look.lay(ui.visuals_mut(), state, kind, on);
                    if changing {
                        let line = egui::Stroke {
                            color: stroke_color_over(&look.body, line.color, Some(fill)),
                            ..line
                        };
                        lay_frame(ui.visuals_mut(), on, (fill, line));
                    }
                    let (_, words, icon) = Look::parts(r, kind, state, WidgetState::NONE);
                    let white = egui::Color32::WHITE;
                    // the colour egui letters the label in at the state, as laid above
                    // (`Look::lay`): the selection's where the button is on
                    let lettered = if on {
                        ui.visuals().selection.stroke.color
                    } else {
                        ui.visuals().widgets.inactive.text_color()
                    };
                    let lit_ink = reads::unstated_ink(&icon, lettered);
                    let ink = look.icon.or_else(|| {
                        if let Some(lit) = lit_ink {
                            return Some(reads::at_icon_opacity(lit, &icon));
                        }
                        let faded = reads::at_icon_opacity(white, &icon) != white;
                        let label = look.label.filter(|_| faded)?;
                        Some(reads::at_icon_opacity(label, &icon))
                    });
                    let disabled = state.contains(WidgetState::DISABLED);
                    let mut grey = image_disabled.filter(|_| disabled);
                    let mut lit = image_lightened.filter(|_| !disabled);
                    let mut tints = Vec::new();
                    // the tints of those in one colour, not a picture's
                    let mut inks = Vec::new();
                    map_images(&mut atoms, &mut |image, nested| {
                        let follows =
                            image_tint_follows_icon_color && image.image_options().tint == white;
                        if follows {
                            inks.push(ink.unwrap_or(lettered));
                        }
                        let image = match ink {
                            Some(ink) if follows => image.tint(ink),
                            // egui tints the button's own images alone in the colour it letters
                            // the label in (`Button::image_tint_follows_text_color`)
                            None if follows && nested => image.tint(lettered),
                            None if follows => image,
                            _ => reads::picture(image, (grey.take(), lit.take()), &icon),
                        };
                        tints.push(image.image_options().tint);
                        image
                    });
                    // a marked label laid as Qt lays it while its line shows: split at its mark
                    // and centred on the pieces' width (K637, K707)
                    let mut underlined = None;
                    if let Some(marked) = &marked {
                        let font = egui::FontSelection::FontId(text::button_font(ui.style()));
                        let shown = mnemonic::line_shown(ui, r);
                        let galley = marked.galley(ui, r, font, shown, Keep::Centre);
                        atoms = egui::Atoms::new(egui::WidgetText::from(galley.clone()));
                        underlined = Some((marked, galley, shown));
                    }
                    if r.context.direction == Direction::Rtl {
                        from_right(&mut atoms);
                    }
                    let framed = filled_at_rest || changing;
                    let min_size = match rest.min_size[0].and_then(scope::length) {
                        Some(width) if kind != ButtonKind::Tool && shows_text(&atoms) => {
                            let width = if cut {
                                width.min(ui.available_width())
                            } else {
                                width
                            };
                            min_size.max(egui::vec2(width, 0.0))
                        }
                        _ => min_size,
                    };
                    // a tool button's least size, `toolbar.button(NONE).min_size`, each way the
                    // theme states it (adwaita's image button 34 x 34, GN-51); where it states
                    // none, the button is its content and padding, as egui's in the bar's scope
                    let min_size = if kind == ButtonKind::Tool {
                        let [width, height] = rest.min_size.map(|v| v.and_then(scope::length));
                        egui::vec2(
                            width.map_or(min_size.x, |width| min_size.x.max(width)),
                            height.map_or(min_size.y, |height| min_size.y.max(height)),
                        )
                    } else {
                        min_size
                    };
                    // one that shows an image alone is as wide as the theme states, no padding
                    // beside the image counted, but never narrower than the image inside its line,
                    // which egui takes out of the padding
                    let alone = image_width(r)
                        .ok()
                        .flatten()
                        .filter(|_| kind == ButtonKind::Tool && shows_image_alone(&atoms));
                    let min_size = match alone {
                        Some(width) => {
                            let [_, right, _, left] = native_theme_egui::edge_strokes_of(&rest);
                            let drawn = [right, left].into_iter().flatten();
                            let line = drawn.map(|line| line.width).fold(0.0, f32::max);
                            ui.spacing_mut().button_padding.x = line;
                            min_size.max(egui::vec2(width, 0.0))
                        }
                        None => min_size,
                    };
                    let spaces = label_spaces(r).ok().flatten();
                    let spaced = spaces
                        .filter(|_| kind == ButtonKind::Tool)
                        .and_then(|spaces| spaced_width(ui, &atoms, spaces));
                    let min_size = match spaced {
                        Some(width) => min_size.max(egui::vec2(width, 0.0)),
                        None => min_size,
                    };
                    let even =
                        r.button.even_label_box == Some(true) && kind != ButtonKind::Tool && !small;
                    if even || text::line_gap(Some(&words)).is_some() {
                        own_label(ui, &mut atoms, min_size.x, (&words, even));
                    }
                    // a push button's label without an icon starts at Qt's pen (K325, K350)
                    let at_qt_pen =
                        kind != ButtonKind::Tool && !shows_image(&atoms) && underlined.is_none();
                    // an icon and a text beside it at Qt's places, left to right, a tool button
                    // only where it is not raised on hover alone, as K350 measured them
                    let at_qt_places = shows_image(&atoms)
                        && shows_text(&atoms)
                        && underlined.is_none()
                        && r.context.direction != Direction::Rtl
                        && (kind != ButtonKind::Tool || filled_at_rest);
                    let (atoms, gapless) = in_the_middle(ui, atoms);
                    let mut button = egui_button(atoms, kind, selected, framed, (small, min_size))
                        .image_tint_follows_text_color(
                            image_tint_follows_icon_color && ink.is_none(),
                        );
                    if gapless {
                        button = button.gap(0.0);
                    }
                    // in a bar whose buttons take no focus the program gives none either
                    if skips_tab && (focus.is_some() || keys::no_stop(ui, id, true)) {
                        button = button.sense(egui::Sense::CLICK);
                    }
                    // the body's outer layers under it, in the state it is drawn in (the 0.8.3
                    // spec, E10): egui draws its box `expansion` beyond the response, in the
                    // selectable look (`egui::Button::atom_ui`)
                    let first = text::next_shape(ui);
                    let slot = layers::Slot::take(ui);
                    let mut response = text::settled(ui, Some(&words), |ui| {
                        if at_qt_pen {
                            text::pens_centred(ui, |ui| ui.add(button))
                        } else if at_qt_places {
                            let tool = kind == ButtonKind::Tool;
                            text::icon_beside_text(ui, tool, |ui| ui.add(button))
                        } else {
                            ui.add(button)
                        }
                    });
                    if !tool || r.toolbar.button_focus == Some(ToolbarButtonFocus::TabAndClick) {
                        keys::focus_at_press(&response, r);
                    }
                    let _ = keys::click_let_go(&mut response, r, false);
                    let visuals = ui.style().interact_selectable(&response, on);
                    let rect = response.rect.expand(visuals.expansion);
                    let body = if tool {
                        part_boxes::tool_box(&look.body, rect)
                    } else {
                        Cow::Borrowed(&look.body)
                    };
                    slot.fill(ui, &body, layers::Drawn::boxed(rect, &visuals));
                    part_boxes::restate(ui, first, rect, &body);
                    let lines = text::next_shape(ui);
                    if let Some((marked, galley, true)) = &underlined {
                        if kind == ButtonKind::Tool {
                            // a tool button's line: the rule's rows and columns (K1029)
                            let host = MnemonicLineHost::ToolButton;
                            marked.underline(ui, r, first, galley, host);
                        } else {
                            // the button's rect as Qt's widget holds it, its margin within (K149)
                            let at = response.rect;
                            let button = egui::Rect::from_min_max(
                                egui::pos2(
                                    at.left() - f32::from(margin.left),
                                    at.top() - f32::from(margin.top),
                                ),
                                egui::pos2(
                                    at.right() + f32::from(margin.right),
                                    at.bottom() + f32::from(margin.bottom),
                                ),
                            );
                            marked.underline_in_button(ui, r, (first, galley), button);
                        }
                    }
                    if disabled {
                        let mut own = Look::own_disabled(r, kind, state);
                        if let Some(row) = row {
                            // one look in every state: the fade dims it
                            own.fill &= !row.stated.contains(PartStated::FILL);
                            own.line &= !row.stated.contains(PartStated::STROKE);
                        }
                        let v = ui.visuals();
                        let frame = if on {
                            v.selection.bg_fill
                        } else {
                            v.widgets.inactive.weak_bg_fill
                        };
                        let line = v.widgets.inactive.bg_stroke.color;
                        let taken = caller.taken(ui);
                        let ground = fade::ground_of(r, ui.stack().bg_color());
                        // a label or an icon in one colour that is dimmed with an opaque frame
                        // fades with it as one
                        let filled = !own.fill && (framed || !frameless(state));
                        let on_frame = |mark| {
                            let (alpha, _) = taken.filter(|_| filled)?;
                            fade::on_fill(ground, frame, mark, alpha)
                        };
                        let colors = [
                            own.fill.then_some(fade::own(frame)),
                            own.line.then_some(fade::own(line)),
                            own.label.then_some(fade::own(lettered)),
                        ];
                        fade::settle(ui, first, taken, colors);
                        if let Some((_, before)) = taken {
                            let label = on_frame(lettered).filter(|_| !own.label);
                            // the line under a marked letter, not the frame's in its colour
                            fade::settle(ui, lines, taken, [label]);
                            let pictures: Vec<_> = if own.icon {
                                tints.into_iter().map(fade::own).collect()
                            } else {
                                inks.into_iter().filter_map(on_frame).collect()
                            };
                            let faded = (ui.opacity(), before);
                            fade::lift(ui.painter(), first, faded, label, &pictures);
                        }
                    }
                    if let Some(marked) = &marked {
                        if effect == Some(MnemonicEffect::Click) && response.enabled() {
                            // clicked, the focus where it was (K616)
                            use egui::response::Flags;
                            response.flags.set(Flags::FAKE_PRIMARY_CLICKED, true);
                        }
                        let offered = (marked.mark(), response.enabled());
                        mnemonic::offer(ui, response.id, offered, MnemonicControlKind::Button);
                    }
                    response
                })
            })
        };
        let response = if tool {
            in_tool_box(ui, margin, lay)
        } else {
            in_margin(ui, margin, lay)
        };
        focus_at_press(ui, focus, &response);
        let kind = if tool { ButtonKind::Tool } else { kind };
        dialog::keep_button(ui, kind, &response);
        response
    }
}

/// What a press on a tool bar's button does to the keyboard focus (`toolbar.button_focus`): it
/// goes to the button, or stays where it is, as in the field the button acts on; where the theme
/// states nothing egui's own, which takes it from the widget that had it and gives it to none.
fn focus_at_press(ui: &egui::Ui, focus: Option<ToolbarButtonFocus>, button: &egui::Response) {
    if !button.enabled() {
        return;
    }
    match focus {
        Some(ToolbarButtonFocus::Never | ToolbarButtonFocus::Tab) => {
            native_theme_egui::keep_focus_at_press(ui.ctx(), button.id);
        }
        Some(ToolbarButtonFocus::TabAndClick) => {
            // a press and its release in one pass are a click already
            let on_it = button.is_pointer_button_down_on() || button.clicked();
            if on_it && ui.input(|i| i.pointer.primary_pressed()) {
                button.request_focus();
            }
        }
        _ => {}
    }
}

/// `add`, an application's own button in a tool bar (an `egui::Button`), laid out as a
/// [`ButtonKind::Tool`] button lays itself, so the two stand alike in one bar: inside
/// `toolbar.button(NONE).margin` of the installed theme (kde-more.md K149: Breeze's widget box
/// is 1 wider a side than the frame it draws), the button its own height, its content and
/// padding, not the height the calling `Ui` makes a button (`interact_size.y`, a tool bar's the
/// bar's, `toolbar.bar(NONE).min_size[1]`, where stated): the `Ui` handed to `add` makes one no
/// height, so open a role scope, which sets a style of its own, round this call, not inside
/// `add`. In a row the box is centred, as KDE's tool bar lays a text-only button beside a taller
/// icon button (kde-more.md K266: 30 high at y 8 in a row of 34 at 10 pt), the odd point the
/// row leaves below it; the row's height is the tallest box the row's tool buttons took in the
/// last pass, at least the row's `interact_size.y` and what the row holds before the box. No
/// margin where the theme states none, as egui's button has none, nor where
/// it states one egui's whole-point margin cannot hold, which [`crate::fills_unmapped`] notes.
/// Where the theme states no padding for a tool button, the `Ui` handed to `add` pads one as the
/// push button, as the tool button is ([`ButtonKind::Tool`]). What `add` shows is not read, so a
/// button of an image alone keeps its padding where the theme states `toolbar.image_button_width`:
/// that width is for the application to give (`egui::Button::min_size`, the `Ui`'s
/// `spacing.button_padding.x` the button's line alone). Without an installed atlas, `add`
/// alone, as the tool button is egui's button there.
pub fn in_tool_margin<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    let Some(r) = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx())) else {
        return add(ui);
    };
    let margin = tool_margin(r).unwrap_or(egui::Margin::ZERO);
    in_tool_box(ui, margin, |ui| {
        ui.spacing_mut().interact_size.y = 0.0;
        pad_as_push(ui, r);
        add(ui)
    })
}

/// Pads a tool button in the rest of `ui` as the push button where `toolbar.button(NONE)` states
/// no padding of its own (the windows, macos and material presets): `button.body(NONE).padding`
/// without the push button's line, which a tool button has not (windows-11: a 16 point icon in
/// 38 x 26), its left side at both sides and its top side above and below, since egui pads a
/// button by one pair (`Spacing::button_padding`). An axis the push button leaves unstated, and
/// all of it where the toolbar states a side, keeps the scope's own.
fn pad_as_push(ui: &mut egui::Ui, r: &NtResolvedTheme) {
    let stated = native_theme_egui::padding_of(&r.toolbar.button(WidgetState::NONE));
    if stated.iter().any(Option::is_some) {
        return;
    }
    let [top, _, _, left] = native_theme_egui::padding_of(&r.button.body(WidgetState::NONE));
    let padding = &mut ui.spacing_mut().button_padding;
    if let Some(left) = left.and_then(scope::length) {
        padding.x = left;
    }
    if let Some(top) = top.and_then(scope::length) {
        padding.y = top;
    }
}

/// The tallest tool button box a row took in its last pass, and in this pass so far.
#[derive(Clone, Copy, Debug, Default)]
struct ToolRow {
    pass: u64,
    last: f32,
    now: f32,
}

/// `add`, a tool button, laid inside `margin` as [`in_margin`] lays it; in a row, where the theme
/// states `toolbar.item_centring` `OddPixelBelow` (elsewhere the row's own centring), its box is
/// grown to the row's height, the room it adds above the button half of it rounded down to a
/// whole point, so the odd point is below (kde-more.md K266), the rest below it, a part of a
/// point that is left inside the box under the button, and the row's own centring
/// (`Align::Center`) has nothing left to move: the row is the tallest box the row's tool buttons
/// took in the last pass, at least the row's `interact_size.y`, the least height of a row egui
/// lays (`Ui::horizontal`), and what the row holds before the box; the button's box is its height
/// in the last pass, and a box with none yet is not grown. A pass that lays a box otherwise than
/// its height in this pass asks, or finds one taller than the row the tool boxes before it were
/// grown to, is discarded, so the pass shown is laid by the heights the boxes take; a box as tall
/// as the row or taller, alone, asks nothing. A row whose tallest box shrank keeps the old height
/// for one pass.
fn in_tool_box<R>(
    ui: &mut egui::Ui,
    margin: egui::Margin,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    let odd_below = atlas
        .as_ref()
        .and_then(|atlas| atlas.resolved(ui.ctx()))
        .is_some_and(|r| r.toolbar.item_centring == Some(WholePixelCentring::OddPixelBelow));
    if !ui.layout().is_horizontal() || !odd_below {
        return in_margin(ui, margin, add);
    }
    let ctx = ui.ctx().clone();
    let pass = ctx.cumulative_pass_nr();
    // a line of a wrapping row by its top from the row's own, which stays where the row scrolls
    let line = ui.cursor().top() - ui.max_rect().top();
    let row_key = ui
        .unique_id()
        .with(("native_theme_egui_widgets::tool row", line.to_bits()));
    let own_key = ui
        .next_auto_id()
        .with("native_theme_egui_widgets::tool box");
    let mut row = ctx
        .data(|d| d.get_temp::<ToolRow>(row_key))
        .unwrap_or_default();
    if row.pass != pass {
        row = ToolRow {
            pass,
            last: row.now,
            now: 0.0,
        };
    }
    let own = ctx.data(|d| d.get_temp::<f32>(own_key));
    let tall = row
        .last
        .max(ui.spacing().interact_size.y)
        .max(ui.min_rect().height());
    // the margin round the button, and what is left below it of a room that is no whole number
    // of points, which the box takes inside it under the button
    let around = |own: f32| {
        // whole points, as egui's margin holds them; the casts saturate
        let room = (tall - own).max(0.0);
        let above = (room * 0.5).floor();
        let below = room - above;
        let grown = egui::Margin {
            top: margin.top.saturating_add(above as i8),
            bottom: margin.bottom.saturating_add(below as i8),
            ..margin
        };
        (grown, below.fract())
    };
    let (grown, under) = own.map_or((margin, 0.0), around);
    let added = grown.sum().y - margin.sum().y + under;
    // the button at the box's top, its own height: a row centring across fills the row's height
    // (`egui::Layout::next_frame_ignore_wrap`)
    let (inner, size) = boxed(ui, grown, |ui| {
        let top =
            egui::Layout::from_main_dir_and_cross_align(ui.layout().main_dir(), egui::Align::Min);
        let inner = ui.with_layout(top, add).inner;
        if under > 0.0 {
            ui.set_min_height(ui.min_rect().height() + under);
        }
        inner
    });
    let height = size.y - added;
    // a box laid otherwise than its height asks, or one that makes the row taller than the tool
    // boxes laid before it in this pass were grown to
    // a part of a point that moves the box by less than half a device pixel moves nothing drawn
    let (asks, under_asked) = around(height);
    let shifts = (under - under_asked).abs() * ctx.pixels_per_point() >= 0.5;
    let moves = grown != asks || shifts || (row.now > 0.0 && height > tall);
    row.now = row.now.max(height);
    ctx.data_mut(|d| {
        d.insert_temp(row_key, row);
        d.insert_temp(own_key, height);
    });
    if moves {
        ctx.request_discard("a tool button is centred in its row by its height");
    }
    inner
}

/// `add` laid out inside `margin`: the room round it is the widget's own, as Qt counts a tool
/// button's margin in its size (Breeze 6.8.4 `Style::toolButtonSizeFromContents`); without one,
/// `add` alone. In a row that wraps, a new line starts before the box where the width it took in
/// the last pass no longer fits beside what the line holds, as before egui's own widgets: egui
/// lays a `Frame` where the cursor stands, its size not asked. The box is laid in the row's
/// width, the room egui's own button measures in ([`scope::Room::Row`]), so its content takes
/// what it needs, never a label wrapped to what the line leaves; a pass that finds the box
/// another width than the last one is discarded, so the pass shown wraps by the width the box
/// takes ([`scope::in_row`]).
pub(crate) fn in_margin<R>(
    ui: &mut egui::Ui,
    margin: egui::Margin,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    if margin == egui::Margin::ZERO {
        return add(ui);
    }
    scope::in_row(ui, scope::Room::Row, |ui| {
        let (inner, size) = framed(ui, margin, add);
        (inner, size.x)
    })
}

/// [`in_margin`]'s box, laid also where `margin` is none, and the size it takes, the margin with
/// it.
fn boxed<R>(
    ui: &mut egui::Ui,
    margin: egui::Margin,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> (R, egui::Vec2) {
    let mut size = egui::Vec2::ZERO;
    let inner = scope::in_row(ui, scope::Room::Row, |ui| {
        let (inner, taken) = framed(ui, margin, add);
        size = taken;
        (inner, taken.x)
    });
    (inner, size)
}

/// `add` laid out inside `margin`, as a frame of which nothing is painted, and the size of the
/// box it takes, the margin with it.
fn framed<R>(
    ui: &mut egui::Ui,
    margin: egui::Margin,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> (R, egui::Vec2) {
    let mut room = egui::Frame::NONE.outer_margin(margin).begin(ui);
    let inner = add(&mut room.content_ui);
    let taken = room.allocate_space(ui);
    (inner, taken.rect.size())
}

/// A tool button's margin, `toolbar.button(NONE).margin`: each side where the theme states it
/// (kde-more.md K149: Breeze's widget box is 1 wider a side than the frame it draws), none where
/// it does not, as egui's button has none; `Err(home)` at the first side stated as no length
/// egui's whole-point margin holds, not finite or past its `i8`.
pub(crate) fn tool_margin(r: &NtResolvedTheme) -> Result<egui::Margin, &'static str> {
    margin_of(
        &r.toolbar.button(WidgetState::NONE),
        Homes {
            top: "toolbar.button(NONE).margin.top",
            right: "toolbar.button(NONE).margin.right",
            bottom: "toolbar.button(NONE).margin.bottom",
            left: "toolbar.button(NONE).margin.left",
        },
    )
}

/// The margin round a button of `kind`'s frame, inside its box: a tool button's [`tool_margin`],
/// a push button's its kind's resting `button.body` margin (kde-more.md K180, K261, K262:
/// Breeze's frame 1 inside the box Qt lays, a dialog's footer padding and gap counted from the
/// boxes), each side where the theme states it, none where it does not, as egui's button has
/// none; `Err(home)` at the first side stated as no length egui's whole-point margin holds.
pub(crate) fn box_margin(
    r: &NtResolvedTheme,
    kind: ButtonKind,
) -> Result<egui::Margin, &'static str> {
    let homes = match kind {
        ButtonKind::Tool => return tool_margin(r),
        ButtonKind::Push | ButtonKind::Default => Homes {
            top: "button.body(NONE).margin.top",
            right: "button.body(NONE).margin.right",
            bottom: "button.body(NONE).margin.bottom",
            left: "button.body(NONE).margin.left",
        },
        ButtonKind::Primary => Homes {
            top: "button.body(NONE; variant=Primary).margin.top",
            right: "button.body(NONE; variant=Primary).margin.right",
            bottom: "button.body(NONE; variant=Primary).margin.bottom",
            left: "button.body(NONE; variant=Primary).margin.left",
        },
        ButtonKind::Flat => Homes {
            top: "button.body(NONE; variant=Flat).margin.top",
            right: "button.body(NONE; variant=Flat).margin.right",
            bottom: "button.body(NONE; variant=Flat).margin.bottom",
            left: "button.body(NONE; variant=Flat).margin.left",
        },
    };
    let (rest, _, _) = Look::parts(r, kind, WidgetState::NONE, WidgetState::NONE);
    margin_of(&rest, homes)
}

/// The homes of a part's four margin sides.
pub(crate) struct Homes {
    pub(crate) top: &'static str,
    pub(crate) right: &'static str,
    pub(crate) bottom: &'static str,
    pub(crate) left: &'static str,
}

/// `part`'s margin: each side where the theme states it, none where it does not; `Err` with the
/// side's home of `homes` at the first side stated as no length egui's whole-point margin holds,
/// not finite or past its `i8`.
pub(crate) fn margin_of(
    part: &PartStyle,
    Homes {
        top,
        right,
        bottom,
        left,
    }: Homes,
) -> Result<egui::Margin, &'static str> {
    let m = &part.margin;
    let side = |bit: PartStated, v: f32, home: &'static str| {
        if !part.stated.contains(bit) {
            return Ok(None);
        }
        scope::length(v)
            .filter(|v| *v <= f32::from(i8::MAX))
            .map(Some)
            .ok_or(home)
    };
    let sides = [
        side(PartStated::MARGIN_TOP, m.top, top)?,
        side(PartStated::MARGIN_RIGHT, m.right, right)?,
        side(PartStated::MARGIN_BOTTOM, m.bottom, bottom)?,
        side(PartStated::MARGIN_LEFT, m.left, left)?,
    ];
    Ok(native_theme_egui::convert::to_margin(
        egui::Margin::ZERO,
        sides,
    ))
}

/// The theme's look of a button at one state: each value where the theme states it for that
/// state ([`Look::of`]).
#[derive(Debug)]
pub(crate) struct Look {
    body: PartStyle,
    pub(crate) fill: Option<egui::Color32>,
    pub(crate) stroke_color: Option<egui::Color32>,
    pub(crate) stroke_width: Option<f32>,
    corners: Option<f32>,
    pub(crate) label: Option<egui::Color32>,
    pub(crate) icon: Option<egui::Color32>,
}

/// Which parts of a disabled button the theme dims by a look of their own ([`Look::own_disabled`]).
#[derive(Clone, Copy, Debug)]
struct OwnDisabled {
    fill: bool,
    line: bool,
    label: bool,
    icon: bool,
}

/// A pen as the theme states it: its colour and width; no colour where its width is not
/// positive, which draws no line; `(None, None)` where it states neither in a form egui can
/// draw as one stroke ([`reads::stroke_color_of`], [`reads::stroke_width_of`]).
fn pen_of(part: &PartStyle) -> (Option<egui::Color32>, Option<f32>) {
    match (reads::stroke_width_of(part), reads::stroke_color_of(part)) {
        (Some(width), _) if width <= 0.0 => (None, Some(width)),
        (Some(width), Some(color)) => (Some(color), Some(width)),
        _ => (None, None),
    }
}

impl Look {
    /// The parts a button of `kind` is drawn from at `state`, the query asking about `asked`
    /// (spec §2, `from_state`: [`WidgetState::NONE`] asks about every flag of the query).
    fn parts(
        r: &NtResolvedTheme,
        kind: ButtonKind,
        state: WidgetState,
        asked: WidgetState,
    ) -> (PartStyle, TextStyle, IconStyle) {
        let b = &r.button;
        let of = |q: ButtonQuery| {
            let q = q.asking(asked);
            (b.body(q), b.label(q), b.icon(q))
        };
        match kind {
            ButtonKind::Push | ButtonKind::Default => of(ButtonQuery::new(state)),
            ButtonKind::Primary => of(ButtonQuery::primary().state(state)),
            ButtonKind::Flat => of(ButtonQuery::flat().state(state)),
            ButtonKind::Tool => {
                let t = &r.toolbar;
                let q = StyleQuery::new(state).asking(asked);
                (t.button(q), t.button_label(q), t.button_icon(q))
            }
        }
    }

    /// This look with what `own`, `dialog.button`, states in place of its own.
    fn in_row(mut self, own: &PartStyle) -> Self {
        let none = &mut Vec::new();
        self.fill = reads::fill(own, "dialog.button.fill", none).or(self.fill);
        self.corners = reads::corners(own, "dialog.button.corners", none).or(self.corners);
        if let (color, Some(width)) = pen_of(own) {
            (self.stroke_color, self.stroke_width) = (color, Some(width));
        }
        self.body = row_button::over(self.body, own);
        self
    }

    /// This look at `state` of a bar's button that shows a text, in the line `line` where
    /// `toolbar.button` states none for the state (one stated as none stays none). With no fill
    /// stated, the line stands round none at rest, as the frame egui then hides has none.
    fn lined(mut self, line: Option<&Stroke>, state: WidgetState) -> Self {
        let Some(line) = line else {
            return self;
        };
        let has = |bit| self.body.stated.contains(bit);
        let (filled, own) = (has(PartStated::FILL), has(PartStated::STROKE));
        if !filled && !state.intersects(FRAMED.union(WidgetState::CHECKED)) {
            self.fill = Some(egui::Color32::TRANSPARENT);
        }
        if !own {
            self.body.stroke = line.clone();
            self.body.stated |= PartStated::STROKE;
            (self.stroke_color, self.stroke_width) = pen_of(&self.body);
        }
        self
    }

    /// The parts the theme gives a disabled look of their own in a button of `kind` at `state`
    /// ([`fade::own_disabled`]).
    fn own_disabled(r: &NtResolvedTheme, kind: ButtonKind, state: WidgetState) -> OwnDisabled {
        let body = |q| Self::parts(r, kind, q, WidgetState::NONE).0;
        let label = |q| Self::parts(r, kind, q, WidgetState::NONE).1;
        let icon = |q| {
            let (_, _, icon) = Self::parts(r, kind, q, WidgetState::NONE);
            icon
        };
        let (home, _) = Self::homes(kind, state.contains(WidgetState::CHECKED));
        let fill = |q| reads::fill_of(&body(q), home).ok().flatten();
        // a rule for the disabled button that names no variant answers for a primary one too: the
        // plain button's resting label from it is dimmed by the fade, as on the plain button
        let plain = reads::text_color_of(&r.button.label(WidgetState::NONE))
            .filter(|_| kind == ButtonKind::Primary);
        let lettered = fade::own_disabled_label(state, label);
        OwnDisabled {
            fill: fade::own_disabled(state, fill).is_some(),
            line: fade::own_disabled(state, |q| pen_of(&body(q)).0).is_some(),
            label: lettered.is_some_and(|own| Some(own) != plain),
            icon: fade::own_disabled_icon(state, icon),
        }
    }

    /// The homes of a button's fill and corners, which a [`Note::Unmapped`] names, on or off.
    fn homes(kind: ButtonKind, on: bool) -> (&'static str, &'static str) {
        match (kind, on) {
            (ButtonKind::Push, false) => ("button.body(NONE).fill", "button.body(NONE).corners"),
            (ButtonKind::Push, true) => {
                ("button.body(CHECKED).fill", "button.body(CHECKED).corners")
            }
            (ButtonKind::Default, false) => {
                ("button.body(DEFAULT).fill", "button.body(DEFAULT).corners")
            }
            (ButtonKind::Default, true) => (
                "button.body(DEFAULT|CHECKED).fill",
                "button.body(DEFAULT|CHECKED).corners",
            ),
            (ButtonKind::Primary, false) => (
                "button.body(NONE; variant=Primary).fill",
                "button.body(NONE; variant=Primary).corners",
            ),
            (ButtonKind::Primary, true) => (
                "button.body(CHECKED; variant=Primary).fill",
                "button.body(CHECKED; variant=Primary).corners",
            ),
            (ButtonKind::Flat, false) => (
                "button.body(NONE; variant=Flat).fill",
                "button.body(NONE; variant=Flat).corners",
            ),
            (ButtonKind::Flat, true) => (
                "button.body(CHECKED; variant=Flat).fill",
                "button.body(CHECKED; variant=Flat).corners",
            ),
            (ButtonKind::Tool, false) => {
                ("toolbar.button(NONE).fill", "toolbar.button(NONE).corners")
            }
            (ButtonKind::Tool, true) => (
                "toolbar.button(CHECKED).fill",
                "toolbar.button(CHECKED).corners",
            ),
        }
    }

    /// The look of a button of `kind` at `state`, `CHECKED` in it where the button is on and
    /// `DEFAULT` for [`ButtonKind::Default`], each value where the theme states it for that
    /// state, `None` where it does not, and the scope's own look of the state stays there
    /// (spec §10, rules 0 and 0a):
    ///
    /// - off, at rest: the kind's resting values, by every rule;
    /// - off, in another state (under the pointer, pressed, focused, disabled): each value a
    ///   rule for the state states (spec §2, `from_state`);
    /// - on, at rest: each value a rule for `CHECKED` states;
    /// - on, in another state: the theme's answer for the state with `CHECKED`, each value
    ///   where the theme states it for `CHECKED` by either of spec §2's two queries (a rule for
    ///   `CHECKED`, or the state's own query asking `CHECKED`), so a rule for the state alone,
    ///   which the scope's own look of the state already holds, does not change it. A fill or a
    ///   label colour so stated in a form egui cannot draw keeps the one stated at rest while on,
    ///   as egui's selected button keeps its fill and label in every state; an outline so stated
    ///   is the scope's own. A tool button that is on whose label colour the toolbar so states
    ///   in neither is lettered, disabled, in the toolbar's disabled label where a rule for
    ///   `DISABLED` states it, else, where the toolbar states the fill, in
    ///   `button.label(CHECKED).color` where a rule for `CHECKED` states it, the checked button
    ///   text the table of homes keeps for both (`button.checked_text_color`); with no fill
    ///   stated both are the scope's selection colours, never that text on another part's fill
    ///   (but in a disabled tool button nothing fades: [`Look::off_fill`]).
    ///
    /// Each fill or corners the theme states in a form egui cannot draw is read as unstated and
    /// noted in `unmapped` ([`reads::fill`], [`reads::corners`]). The icon's colour is the
    /// theme's answer for the state wherever it is stated.
    pub(crate) fn of(
        r: &NtResolvedTheme,
        kind: ButtonKind,
        state: WidgetState,
        unmapped: &mut Vec<Note>,
    ) -> Self {
        let on = state.contains(WidgetState::CHECKED);
        let held = state & (WidgetState::CHECKED | WidgetState::DEFAULT);
        let at_rest = state.difference(held).is_empty();
        let (fill_home, corners_home) = Self::homes(kind, on);
        if !on && at_rest {
            let (body, label, icon) = Self::parts(r, kind, state, WidgetState::NONE);
            return Self {
                fill: reads::fill(&body, fill_home, unmapped),
                stroke_color: reads::stroke_color_of(&body),
                stroke_width: reads::stroke_width_of(&body),
                corners: reads::corners(&body, corners_home, unmapped),
                label: reads::text_color_of(&label),
                icon: reads::icon(&icon),
                body,
            };
        }
        // the button's passing flags, which a rule for `DEFAULT` alone does not state a value
        // for (spec §2's two queries ask about these)
        let passing = state.difference(held);
        let (rest_body, rest_label, _) = Self::parts(r, kind, held, WidgetState::CHECKED);
        let asked = if on { WidgetState::CHECKED } else { passing };
        let (body, label, icon) = Self::parts(r, kind, state, asked);
        // off, a rule for the passing flags alone also states a value for them
        let (body_ruled, label_ruled) = if on {
            (body.from_state, label.from_state)
        } else {
            let (alone_body, alone_label, _) = Self::parts(r, kind, passing, WidgetState::NONE);
            (
                body.from_state | alone_body.from_state,
                label.from_state | alone_label.from_state,
            )
        };
        // whether the theme states a property for this state: off, a rule for the state; at
        // rest while on, a rule for `CHECKED`; else stated so at rest while on, or the state's
        // own query asking `CHECKED`
        let ruled = |rest: bool, own: bool| own || (on && rest);
        let rest_fill = (on && rest_body.from_state.contains(PartStated::FILL))
            .then(|| reads::fill(&rest_body, fill_home, unmapped))
            .flatten();
        let rest_label = (on && rest_label.from_state.contains(TextStated::COLOR))
            .then(|| reads::text_color_of(&rest_label))
            .flatten();
        let (_, rest_width) = pen_of(&rest_body);
        let rest_pen =
            on && rest_body.from_state.contains(PartStated::STROKE) && rest_width.is_some();
        let fill = ruled(rest_fill.is_some(), body_ruled.contains(PartStated::FILL))
            .then(|| reads::fill(&body, fill_home, unmapped))
            .flatten()
            .or(rest_fill);
        let label_color = ruled(
            rest_label.is_some(),
            label_ruled.contains(TextStated::COLOR),
        )
        .then(|| reads::text_color_of(&label))
        .flatten()
        .or(rest_label)
        .or_else(|| {
            if kind != ButtonKind::Tool || !on {
                return None;
            }
            // a tool button that is on, whose checked label the toolbar states for no state:
            // disabled, the toolbar's disabled label where a rule for `DISABLED` states one (the
            // tool bar's disabled text, which the checked button text would hide); else the
            // checked button text a rule for `CHECKED` states, the table of homes' one home of
            // both (`button.checked_text_color`)
            let off = r.toolbar.button_label(
                StyleQuery::new(state.difference(WidgetState::CHECKED))
                    .asking(WidgetState::DISABLED),
            );
            if state.contains(WidgetState::DISABLED) && off.from_state.contains(TextStated::COLOR) {
                reads::text_color_of(&off)
            } else {
                // over the toolbar's own fill alone: on egui's selection colour, its text
                fill.and_then(|_| reads::state_text_color_of(&r.button.label(held)))
            }
        });
        let (stroke_color, stroke_width) =
            if ruled(rest_pen, body_ruled.contains(PartStated::STROKE)) {
                pen_of(&body)
            } else {
                (None, None)
            };
        let corners = ruled(
            rest_body.from_state.contains(PartStated::CORNERS),
            body_ruled.contains(PartStated::CORNERS),
        )
        .then(|| reads::corners(&body, corners_home, unmapped))
        .flatten();
        Self {
            fill,
            stroke_color,
            stroke_width,
            corners,
            label: label_color,
            icon: reads::icon(&icon),
            body,
        }
    }

    /// Every kind of button, on and off, at rest: a [`Note::Unmapped`] in `unmapped` at each
    /// fill or corners the theme states in a form egui cannot draw.
    pub(crate) fn noted(r: &NtResolvedTheme, unmapped: &mut Vec<Note>) {
        for kind in [
            ButtonKind::Push,
            ButtonKind::Default,
            ButtonKind::Primary,
            ButtonKind::Flat,
            ButtonKind::Tool,
        ] {
            let rest = match kind {
                ButtonKind::Default => WidgetState::DEFAULT,
                _ => WidgetState::NONE,
            };
            for state in [rest, rest | WidgetState::CHECKED] {
                let _ = Self::of(r, kind, state, unmapped);
            }
        }
        for kind in [
            ButtonKind::Push,
            ButtonKind::Primary,
            ButtonKind::Flat,
            ButtonKind::Tool,
        ] {
            if let Err(home) = box_margin(r, kind) {
                unmapped.push(Note::unmapped(home));
            }
        }
        for stated in [label_spaces(r), image_width(r)] {
            if let Err(home) = stated {
                unmapped.push(Note::unmapped(home));
            }
        }
    }

    /// Write this look into `visuals`: one look in `widgets.inactive`, `.hovered` and
    /// `.active`, so egui's own pick of a slot from its `widget_state` draws it, starting from
    /// the scope's slot of `state` (a press `active`, the pointer over it `hovered`, else
    /// `inactive`: a focus is no press, and the platforms keep the resting fill on it, where
    /// egui picks `active` for it), each stated value over it; and where the button is `on`, the
    /// fill and the label's colour into `selection`, which egui paints a selected button's fill
    /// and label from. A primary button that is off starts from that slot filled and lettered
    /// as egui's selected button, `selection`'s, the scope's own look of a primary button, in
    /// which the connector draws it (`RoleVariant`). The outline is composited over the fill
    /// drawn, as the connector hands egui a translucent one ([`stroke_color_over`]).
    fn lay(&self, visuals: &mut egui::Visuals, state: WidgetState, kind: ButtonKind, on: bool) {
        let mut slot = self.slot(visuals, state, kind, on);
        let (drawn, _) = self.frame(visuals, state, kind, on);
        if let Some(color) = self.stroke_color {
            slot.bg_stroke.color = stroke_color_over(&self.body, color, Some(drawn));
        }
        visuals.widgets.inactive = slot;
        visuals.widgets.hovered = slot;
        visuals.widgets.active = slot;
        if on {
            let off = self.off_fill(visuals, state, kind);
            let label = self.label.or_else(|| off.map(|_| slot.text_color()));
            visuals.selection.bg_fill = drawn;
            if let Some(label) = label {
                visuals.selection.stroke.color = label;
            }
        }
    }

    /// The fill of a disabled tool button that is on where the theme states none for `CHECKED`
    /// and nothing fades the button (a `disabled_alpha` of 1): the disabled button's own, none
    /// where that is unstated, as the bar's scope keeps egui's selection colours, which would
    /// show it as an enabled one that is on (a push button's scope has the disabled button's
    /// there). `None` for every other button.
    fn off_fill(
        &self,
        visuals: &egui::Visuals,
        state: WidgetState,
        kind: ButtonKind,
    ) -> Option<egui::Color32> {
        let as_enabled = kind == ButtonKind::Tool
            && state.contains(WidgetState::DISABLED | WidgetState::CHECKED)
            && self.fill.is_none()
            && visuals.disabled_alpha() >= 1.0;
        as_enabled.then(|| {
            let (home, _) = Self::homes(kind, true);
            let own = reads::fill_of(&self.body, home).ok().flatten();
            own.unwrap_or(egui::Color32::TRANSPARENT)
        })
    }

    /// The fill and the line a button in this look shows at `state`, the line's colour as the
    /// theme states it, not composited over the fill ([`Look::lay`]).
    fn frame(
        &self,
        visuals: &egui::Visuals,
        state: WidgetState,
        kind: ButtonKind,
        on: bool,
    ) -> motion::Shown {
        let slot = self.slot(visuals, state, kind, on);
        let fill = match (on, self.fill) {
            (true, None) => {
                let own = self.off_fill(visuals, state, kind);
                own.unwrap_or(visuals.selection.bg_fill)
            }
            _ => slot.weak_bg_fill,
        };
        (fill, slot.bg_stroke)
    }

    /// The scope's slot of `state` with this look over it ([`Look::lay`]), the line's colour as
    /// the theme states it.
    fn slot(
        &self,
        visuals: &egui::Visuals,
        state: WidgetState,
        kind: ButtonKind,
        on: bool,
    ) -> egui::style::WidgetVisuals {
        let widgets = &visuals.widgets;
        let mut slot = if state.contains(WidgetState::PRESSED) {
            widgets.active
        } else if state.contains(WidgetState::HOVER) {
            widgets.hovered
        } else {
            widgets.inactive
        };
        if kind == ButtonKind::Primary && !on {
            slot.weak_bg_fill = visuals.selection.bg_fill;
            slot.bg_fill = visuals.selection.bg_fill;
            slot.fg_stroke = visuals.selection.stroke;
        }
        if let Some(fill) = self.fill {
            slot.weak_bg_fill = fill;
            slot.bg_fill = fill;
        }
        if let Some(color) = self.stroke_color {
            slot.bg_stroke.color = color;
        }
        match self.stroke_width {
            // a stroke stated as none is no outline (spec §10, rule 2)
            Some(width) if width <= 0.0 => slot.bg_stroke = egui::Stroke::NONE,
            Some(width) => slot.bg_stroke.width = width,
            None => {}
        }
        if let Some(radius) = self.corners {
            slot.corner_radius = to_corner_radius(slot.corner_radius, radius);
        }
        if let Some(label) = self.label {
            slot.fg_stroke.color = label;
        }
        slot
    }
}

/// The states egui draws a button in with its frame (`Response::widget_state`, not `Inactive`).
const FRAMED: WidgetState = WidgetState::HOVER
    .union(WidgetState::PRESSED)
    .union(WidgetState::FOCUSED)
    .union(WidgetState::FOCUS_VISIBLE);

/// `fill` and `line` as the frame of the button drawn next, in whatever slot egui picks of
/// `visuals`.
fn lay_frame(visuals: &mut egui::Visuals, on: bool, (fill, line): motion::Shown) {
    let widgets = &mut visuals.widgets;
    for slot in [
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
    ] {
        slot.weak_bg_fill = fill;
        slot.bg_fill = fill;
        slot.bg_stroke = line;
    }
    if on {
        visuals.selection.bg_fill = fill;
    }
}
