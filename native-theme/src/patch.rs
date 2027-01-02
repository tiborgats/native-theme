//! Tier 2 of customization (spec §7): a [`ThemePatch`], the sparse changes an
//! application lays over a resolved theme (resolution step 3, spec §6).
//!
//! Three sparse mirrors of the part styles, [`PartPatch`], [`TextPatch`] and
//! [`IconPatch`], each an `Option` per property that turns into the rule
//! engine's properties through `to_props`; a sparse mirror of the colour
//! roles, [`ColorPatch`]; and per widget an entry of [`WidgetPatchMap`]: an
//! `Option` per direct metric and, for a ruled widget, the rules appended to
//! its parts (each a [`RuleSelector`] and the patch of every part it states),
//! for a static widget the unconditional patch of each part. Every one of
//! them is `#[non_exhaustive]`, with `new()` and one chained setter per field.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::color::Color;
use super::error::Error;
use super::geometry::{CornerRadius, Corners, Cursor, Edges, ShadowLayer, Stroke, Transform};
use super::layout::LayoutMetrics;
use super::layout::{
    ArrowSide, ContextMenuDismissal, DialogAreaLinePlacement, DialogButtonAlign, DialogButtonOrder,
    DialogButtonRole, DialogButtonShares, DialogDefaultButton, DialogPlacement, DialogTextAlign,
    DialogTitlePlacement, HeaderLinePlacement, LabelSide, MenuCheckStyle, OverlayDialogPlacement,
    PopupPlacement, RasterRule, TabIndicatorSide, TitleAlign, TitlePlacement, WholePixelCentring,
};
use super::marks::{MarkShape, Marks};
use super::motion::{
    CaretSpec, DialogEntranceStyle, DragRule, PanelSlide, PanelUnroll, Timing, TooltipCharTime,
    TooltipReshowFrom, Transition, UiTimings,
};
use super::paint::{BlendMode, GradientStop, Paint, PaintLayer};
use super::query::{
    ButtonShape, ButtonVariant, CalendarDay, ControlSize, GroupPosition, InputVariant, ListVariant,
    Orientation, Surface, TabVariant, WidgetState,
};
use super::required::RequiredValue;
use super::roles::{
    AccentColors, ColorRoles, RoleOrigin, SelectionColors, StatusColors, StatusKind, SurfaceColors,
};
use super::rules::{
    BaseOnly, ButtonMatcher, IconProp, ListMatcher, PartProp, Patched, RuleSelector, RuleSet,
    TextProp,
};
use super::style::{
    FlagFade, FocusIndicator, FocusTravel, FontStyle, FontWidth, IconRenderingMode, IconStated,
    IconStyle, PartClip, PartStyle, RippleSpec, TextDecoration, TextStated, TextStyle,
};
use super::typography::{MnemonicLinePlacement, MnemonicUnderline, TextMetrics, Typography};
use super::widgets::{
    ArcMotion, IndeterminateMotion, RowCheckPlacement, ScrollbarReveal, SidebarWidth,
    SpinnerDiameters, SpinnerSpokes, StepButtons, ToolbarButtonFocus,
};
use super::widgets::{
    BadgeWidget, BevelFrame, BreadcrumbWidget, CalendarWidget, CaretTyping, ComboBoxInteraction,
    DateTablePlacement, DayStrike, GroupBoxWidget, InputInteraction, ListInteraction, MarkReveal,
    MenuInteraction, MessageWidget, ProgressLabelLayout, ProgressShortFill, RichTextLayout,
    RichTextWidget, SelectedEdgeFill, SidebarInteraction, TagWidget,
};
use super::widgets::{
    ButtonInteraction, CalendarInteraction, DialogInteraction, DotReveal, ScrollbarInteraction,
    SlideFill, SliderInteraction, TabInteraction, TabLayout, ToolbarLayout, TooltipDismissal,
};
use super::widgets::{
    ButtonWidget, CardWidget, CheckboxWidget, ColorSwatch, ComboBoxWidget, DialogWidget,
    ExpanderWidget, InputWidget, LinkWidget, ListWidget, MenuBarWidget, MenuSection, MenuWidget,
    PopoverWidget, ProgressBarWidget, ProgressStripes, RadioWidget, ResolvedTheme, ScrollbarWidget,
    SegmentedControlWidget, SeparatorWidget, SidebarWidget, SliderWidget, SpinnerKind,
    SpinnerWidget, SplitterWidget, StatusBarWidget, SwitchWidget, TabWidget, ToolbarWidget,
    TooltipWidget, TreeWidget,
};

use super::window::WindowChrome;

/// A struct of sparse fields, its `new()` (the patch that states nothing) and
/// one chained setter per field. A field is `opt` (an `Option` the setter
/// fills), `all` (a nested patch the setter replaces), `list` (rules the
/// setter `rule` appends to) or `selector` (a rule's [`RuleSelector`], whose
/// setter and the setters of its states and axes write it).
///
/// With the `serde` feature the struct derives `Serialize` and `Deserialize`
/// (every field may be left out, an unknown key is an error, a field that
/// states nothing is not written), unless it begins with `manual_serde`: a
/// rule, whose selector's fields its own impls spell.
macro_rules! sparse {
    (
        manual_serde
        $(#[$meta:meta])*
        pub struct $name:ident {
            $( $(#[$fmeta:meta])* $field:ident : $kind:ident $ty:ty ),* $(,)?
        }
    ) => {
        sparse! {
            @struct [cfg_attr(any(), allow(unused))] [cfg_attr(any(), allow(unused))]
            $(#[$meta])*
            pub struct $name { $( $(#[$fmeta])* $field : $kind $ty, )* }
        }
    };
    (
        $(#[$meta:meta])*
        pub struct $name:ident {
            $( $(#[$fmeta:meta])* $field:ident : $kind:ident $ty:ty ),* $(,)?
        }
    ) => {
        sparse! {
            @struct
            [cfg_attr(
                feature = "serde",
                derive(serde::Serialize, serde::Deserialize),
                serde(default, deny_unknown_fields)
            )]
            [cfg_attr(feature = "serde", serde(skip_serializing_if = "crate::serial::Skip::skip"))]
            $(#[$meta])*
            pub struct $name { $( $(#[$fmeta])* $field : $kind $ty, )* }
        }
    };
    (
        @struct [$smeta:meta] [$fattr:meta]
        $(#[$meta:meta])*
        pub struct $name:ident {
            $( $(#[$fmeta:meta])* $field:ident : $kind:ident $ty:ty ),* $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Debug, Default, PartialEq)]
        #[$smeta]
        #[non_exhaustive]
        pub struct $name {
            $( $(#[$fmeta])* #[$fattr] pub $field: sparse!(@type $kind $ty), )*
        }

        #[cfg(feature = "serde")]
        impl crate::serial::Skip for $name {
            fn skip(&self) -> bool {
                *self == Self::default()
            }
        }

        impl $name {
            /// The patch that states nothing.
            #[must_use]
            pub fn new() -> Self {
                Self::default()
            }

            $( sparse!(@setter $kind $field $ty); )*
        }
    };
    (@type opt $ty:ty) => { Option<$ty> };
    (@type all $ty:ty) => { $ty };
    (@type list $ty:ty) => { Vec<$ty> };
    (@type selector $ty:ty) => { $ty };
    (@setter opt $field:ident $ty:ty) => {
        #[doc = concat!("This patch with `", stringify!($field), "` stated.")]
        #[must_use]
        pub fn $field(mut self, value: $ty) -> Self {
            self.$field = Some(value);
            self
        }
    };
    (@setter all $field:ident $ty:ty) => {
        #[doc = concat!("This patch with `", stringify!($field), "` replaced.")]
        #[must_use]
        pub fn $field(mut self, value: $ty) -> Self {
            self.$field = value;
            self
        }
    };
    (@setter list $field:ident $ty:ty) => {
        /// This patch with `rule` appended to its rules.
        #[must_use]
        pub fn rule(mut self, rule: $ty) -> Self {
            self.$field.push(rule);
            self
        }
    };
    (@setter selector $field:ident $ty:ty) => {
        /// This rule with its selector replaced.
        #[must_use]
        pub fn $field(mut self, value: $ty) -> Self {
            self.$field = value;
            self
        }

        /// This rule, applying only where every one of `states` is set.
        #[must_use]
        pub fn states(mut self, states: WidgetState) -> Self {
            self.$field.required_states = states;
            self
        }

        /// This rule, applying only where none of `states` is set.
        #[must_use]
        pub fn not_states(mut self, states: WidgetState) -> Self {
            self.$field.forbidden_states = states;
            self
        }

        /// This rule, limited to `size`.
        #[must_use]
        pub fn size(mut self, size: ControlSize) -> Self {
            self.$field.size = Some(size);
            self
        }

        /// This rule, limited to `surface`.
        #[must_use]
        pub fn surface(mut self, surface: Surface) -> Self {
            self.$field.surface = Some(surface);
            self
        }

        /// This rule, limited to `position`.
        #[must_use]
        pub fn position(mut self, position: GroupPosition) -> Self {
            self.$field.position = Some(position);
            self
        }

        /// This rule, limited to `orientation`.
        #[must_use]
        pub fn orientation(mut self, orientation: Orientation) -> Self {
            self.$field.orientation = Some(orientation);
            self
        }
    };
}

/// The patch type of one widget's entry in [`WidgetPatchMap`]: for a ruled
/// widget, its rule type (a selector and a patch per part) and its entry (the
/// direct metrics and the rules); for a static widget, its entry (the direct
/// metrics and an unconditional patch per part). A metric of `set` is a plain
/// field of the widget, one of `opt` an `Option`; each names the check
/// [`validate`](ThemePatch::validate) runs on it. A ruled part marked
/// `as signed` may have a negative padding (KDE spec §2: it stands for a
/// line's width), which is checked as finite only; a `fixed` part of a ruled
/// widget is a style that holds in every state, patched unconditionally.
macro_rules! widget_patch {
    (
        ruled $widget:ident : $Widget:ident, $Patch:ident, $Rule:ident<$M:ty> {
            parts { $( $part:ident : $PartPatch:ident $(as $mode:ident)? ),* $(,)? }
            $( fixed { $( $fixed:ident : $FixedPatch:ident ),* $(,)? } )?
            set { $( $set:ident : $set_ty:ty => $set_check:ident ),* $(,)? }
            opt { $( $opt:ident : $opt_ty:ty => $opt_check:ident ),* $(,)? }
        }
    ) => {
        sparse! {
            manual_serde
            #[doc = concat!(
                "A rule appended to the parts of `", stringify!($widget),
                "`: where its selector matches, each part's patch applies, after the preset's rules ",
                "and under each part's exclusive groups as the preset declared them, so a rule meant ",
                "only for an enabled widget states `not_states(DISABLED)`."
            )]
            pub struct $Rule {
                /// Where the rule applies.
                selector: selector RuleSelector<$M>,
                $(
                    #[doc = concat!("The properties of `", stringify!($part), "`.")]
                    $part: all $PartPatch,
                )*
            }
        }

        sparse! {
            #[doc = concat!(
                "The patch of `", stringify!($widget),
                "`: its direct metrics and the rules appended to its parts."
            )]
            pub struct $Patch {
                $(
                    #[doc = concat!("`", stringify!($set), "`, where stated.")]
                    $set: opt $set_ty,
                )*
                $(
                    #[doc = concat!("`", stringify!($opt), "`, where stated.")]
                    $opt: opt $opt_ty,
                )*
                $($(
                    #[doc = concat!("The properties of `", stringify!($fixed), "`.")]
                    $fixed: all $FixedPatch,
                )*)?
                /// The rules, appended in order.
                rules: list $Rule,
            }
        }

        impl $Patch {
            /// The first invalid value, its path under `path`.
            fn check(&self, path: &str) -> Result<(), Error> {
                $(
                    if let Some(value) = &self.$set {
                        check::$set_check(&format!("{path}.{}", stringify!($set)), value)?;
                    }
                )*
                $(
                    if let Some(value) = &self.$opt {
                        check::$opt_check(&format!("{path}.{}", stringify!($opt)), value)?;
                    }
                )*
                $($( self.$fixed.check(&format!("{path}.{}", stringify!($fixed)))?; )*)?
                for (index, rule) in self.rules.iter().enumerate() {
                    $(
                        PartCheck::check_part(
                            &rule.$part,
                            &format!("{path}.rules[{index}].{}", stringify!($part)),
                            padding_check!($($mode)?),
                        )?;
                        if let Some(key) = PartCheck::base_only(&rule.$part)
                            && !rule.selector.required_states.is_empty()
                        {
                            return Err(Error::InvalidTheme {
                                path: format!("{path}.rules[{index}].{}.{key}", stringify!($part)),
                                reason: "read at the part's base: a rule that requires a state \
                                         may not state it"
                                    .to_owned(),
                            });
                        }
                    )*
                }
                Ok(())
            }

            /// Sets the metrics this patch states, applies each fixed part's
            /// properties onto the part and appends its rules to each ruled
            /// part, in order; a rule that states nothing of a part appends
            /// nothing to it. A value that is not finite is left out, and so
            /// is a property read only at the part's base (`fades`) in a rule
            /// that requires a state, as a theme file is refused for it.
            fn apply_to(&self, widget: &mut $Widget) {
                $( if let Some(value) = self.$set.filter(Finite::all_finite) { widget.$set = value; } )*
                $(
                    if let Some(value) = self.$opt.as_ref().filter(|value| value.all_finite()).cloned() {
                        widget.$opt = Some(value);
                    }
                )*
                $($(
                    for prop in self.$fixed.to_props().filter(Finite::all_finite) {
                        widget.$fixed.apply(&prop);
                    }
                )*)?
                $(
                    widget.$part.append(self.rules.iter().filter_map(|rule| {
                        let at_base = rule.selector.required_states.is_empty();
                        let props: Vec<_> = rule
                            .$part
                            .to_props()
                            .filter(Finite::all_finite)
                            .filter(|prop| at_base || !BaseOnly::base_only(prop))
                            .collect();
                        (!props.is_empty()).then_some((rule.selector, props))
                    }));
                )*
            }
        }

        impl RescaledWidget for $Widget {
            fn rescale(&mut self, rescale: &Rescale) {
                $( rescale.rules(&mut self.$part); )*
                $($( rescale.style(&mut self.$fixed); )*)?
            }
        }

        /// A `[[widgets.<widget>.rules]]` entry: the selector's fields that
        /// limit the rule, then each part's patch that states anything.
        #[cfg(feature = "serde")]
        impl serde::Serialize for $Rule {
            fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                use serde::ser::SerializeMap;

                let mut map = s.serialize_map(None)?;
                crate::serial::write_selector(&mut map, &self.selector)?;
                $(
                    if self.$part != $PartPatch::default() {
                        map.serialize_entry(stringify!($part), &self.$part)?;
                    }
                )*
                map.end()
            }
        }

        /// A `[[widgets.<widget>.rules]]` entry; an unknown key is an error.
        #[cfg(feature = "serde")]
        impl<'de> serde::Deserialize<'de> for $Rule {
            fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                struct V;

                impl<'de> serde::de::Visitor<'de> for V {
                    type Value = $Rule;

                    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        f.write_str(concat!("a rule of `", stringify!($widget), "`"))
                    }

                    fn visit_map<A: serde::de::MapAccess<'de>>(
                        self,
                        mut map: A,
                    ) -> Result<$Rule, A::Error> {
                        let mut rule = $Rule::default();
                        while let Some(key) = map.next_key::<String>()? {
                            if crate::serial::read_selector(&mut rule.selector, &key, &mut map)? {
                                continue;
                            }
                            match key.as_str() {
                                $( stringify!($part) => rule.$part = map.next_value()?, )*
                                _ => {
                                    return Err(serde::de::Error::custom(format_args!(
                                        "unknown field `{key}` in a rule of `{}`",
                                        stringify!($widget)
                                    )));
                                }
                            }
                        }
                        Ok(rule)
                    }
                }

                d.deserialize_map(V)
            }
        }
    };
    (
        static $widget:ident : $Widget:ident, $Patch:ident {
            parts { $( $part:ident : $PartPatch:ident ),* $(,)? }
            $( levels { $( $level:ident : [$LevelPatch:ident; $count:literal] ),* $(,)? } )?
            set { $( $set:ident : $set_ty:ty => $set_check:ident ),* $(,)? }
            opt { $( $opt:ident : $opt_ty:ty => $opt_check:ident ),* $(,)? }
        }
    ) => {
        sparse! {
            #[doc = concat!(
                "The patch of `", stringify!($widget),
                "`: its direct metrics and the properties of each part, applied unconditionally."
            )]
            pub struct $Patch {
                $(
                    #[doc = concat!("`", stringify!($set), "`, where stated.")]
                    $set: opt $set_ty,
                )*
                $(
                    #[doc = concat!("`", stringify!($opt), "`, where stated.")]
                    $opt: opt $opt_ty,
                )*
                $(
                    #[doc = concat!("The properties of `", stringify!($part), "`.")]
                    $part: all $PartPatch,
                )*
                $($(
                    #[doc = concat!(
                        "The properties of each of `", stringify!($level), "`: all ",
                        stringify!($count), ", in order (a theme file lists exactly ",
                        stringify!($count), ")."
                    )]
                    #[cfg_attr(feature = "serde", serde(with = "crate::serial::exact"))]
                    $level: all [$LevelPatch; $count],
                )*)?
            }
        }

        impl $Patch {
            /// The first invalid value, its path under `path`.
            fn check(&self, path: &str) -> Result<(), Error> {
                $(
                    if let Some(value) = &self.$set {
                        check::$set_check(&format!("{path}.{}", stringify!($set)), value)?;
                    }
                )*
                $(
                    if let Some(value) = &self.$opt {
                        check::$opt_check(&format!("{path}.{}", stringify!($opt)), value)?;
                    }
                )*
                $( self.$part.check(&format!("{path}.{}", stringify!($part)))?; )*
                $($(
                    for (index, level) in self.$level.iter().enumerate() {
                        level.check(&format!("{path}.{}[{index}]", stringify!($level)))?;
                    }
                )*)?
                Ok(())
            }

            /// Sets the metrics this patch states and applies each part's
            /// properties onto the part. A value that is not finite is left
            /// out.
            fn apply_to(&self, widget: &mut $Widget) {
                $( if let Some(value) = self.$set.filter(Finite::all_finite) { widget.$set = value; } )*
                $(
                    if let Some(value) = self.$opt.as_ref().filter(|value| value.all_finite()).cloned() {
                        widget.$opt = Some(value);
                    }
                )*
                $(
                    for prop in self.$part.to_props().filter(Finite::all_finite) {
                        widget.$part.apply(&prop);
                    }
                )*
                $($(
                    for (style, level) in widget.$level.iter_mut().zip(&self.$level) {
                        for prop in level.to_props().filter(Finite::all_finite) {
                            style.apply(&prop);
                        }
                    }
                )*)?
            }
        }

        impl RescaledWidget for $Widget {
            fn rescale(&mut self, _rescale: &Rescale) {
                $( _rescale.style(&mut self.$part); )*
                $($( for style in &mut self.$level { _rescale.style(style); } )*)?
            }
        }
    };
}

// ---------------------------------------------------------------------------
// The part, text and icon patches
// ---------------------------------------------------------------------------

sparse! {
    /// A sparse [`PartStyle`]: each property it
    /// states becomes a [`PartProp`].
    pub struct PartPatch {
        /// `fill`.
        fill: opt Paint,
        /// `stroke`.
        stroke: opt Stroke,
        /// `stroke_inset`: the stroke's centre line this far inside the
        /// outline, finite and `>= 0.0`.
        stroke_inset: opt f32,
        /// `clip`: where the fill and the stroke are cut.
        clip: opt PartClip,
        /// `corners`.
        corners: opt Corners,
        /// `shadows`.
        #[cfg_attr(feature = "serde", serde(with = "crate::serial::nullable"))]
        shadows: opt Option<Arc<[ShadowLayer]>>,
        /// `opacity`.
        opacity: opt f32,
        /// `transform`.
        transform: opt Transform,
        /// `padding`, all four sides.
        padding: opt Edges,
        /// `margin`, all four sides.
        margin: opt Edges,
        /// `min_size`, per dimension: a `Some` replaces, a `None` keeps.
        #[cfg_attr(feature = "serde", serde(with = "crate::serial::dims"))]
        min_size: opt [Option<f32>; 2],
        /// `max_size`, per dimension: a `Some` replaces, a `None` keeps.
        #[cfg_attr(feature = "serde", serde(with = "crate::serial::dims"))]
        max_size: opt [Option<f32>; 2],
        /// `focus`.
        #[cfg_attr(feature = "serde", serde(with = "crate::serial::nullable"))]
        focus: opt Option<Arc<FocusIndicator>>,
        /// `ripple`.
        #[cfg_attr(feature = "serde", serde(with = "crate::serial::nullable"))]
        ripple: opt Option<Arc<RippleSpec>>,
        /// `transition`.
        #[cfg_attr(feature = "serde", serde(with = "crate::serial::nullable"))]
        transition: opt Option<Transition>,
        /// `cursor`.
        cursor: opt Cursor,
        /// `fades`, the part's fades that follow state flags, read at the
        /// part's base: a rule that requires a state may not state them.
        #[cfg_attr(feature = "serde", serde(with = "crate::serial::nullable"))]
        fades: opt Option<Arc<[FlagFade]>>,
    }
}

impl PartPatch {
    /// The properties this patch states, in field order.
    pub fn to_props(&self) -> impl Iterator<Item = PartProp> {
        [
            self.fill.clone().map(PartProp::Fill),
            self.stroke.clone().map(PartProp::Stroke),
            self.stroke_inset.map(PartProp::StrokeInset),
            self.clip.map(PartProp::Clip),
            self.corners.map(PartProp::Corners),
            self.shadows.clone().map(PartProp::Shadows),
            self.opacity.map(PartProp::Opacity),
            self.transform.map(PartProp::Transform),
            self.padding.map(PartProp::Padding),
            self.margin.map(PartProp::Margin),
            self.min_size.map(PartProp::MinSize),
            self.max_size.map(PartProp::MaxSize),
            self.focus.clone().map(PartProp::Focus),
            self.ripple.clone().map(PartProp::Ripple),
            self.transition.map(PartProp::Transition),
            self.cursor.map(PartProp::Cursor),
            self.fades.clone().map(PartProp::Fades),
        ]
        .into_iter()
        .flatten()
    }

    /// The first invalid value, its path under `path`; its padding a size.
    fn check(&self, path: &str) -> Result<(), Error> {
        self.check_part(path, check::size)
    }
}

/// The checks of a part's patch, its padding's sides by `padding`: a size,
/// or a finite number for a part whose padding may be negative.
trait PartCheck {
    fn check_part(&self, path: &str, padding: check::Side) -> Result<(), Error>;

    /// The key of a property it states that is read only at the part's base,
    /// which a rule that requires a state may not state.
    fn base_only(&self) -> Option<&'static str> {
        None
    }
}

/// The check of a ruled part's padding: `signed` where it may be negative.
macro_rules! padding_check {
    () => {
        check::size
    };
    (signed) => {
        check::finite
    };
}

impl PartCheck for PartPatch {
    fn check_part(&self, path: &str, padding_side: check::Side) -> Result<(), Error> {
        let at = |field: &str| format!("{path}.{field}");
        if let Some(fill) = &self.fill {
            check::paint(&at("fill"), fill)?;
        }
        if let Some(stroke) = &self.stroke {
            check::stroke(&at("stroke"), stroke)?;
        }
        if let Some(inset) = &self.stroke_inset {
            check::size(&at("stroke_inset"), inset)?;
        }
        if let Some(corners) = &self.corners {
            check::corners(&at("corners"), corners)?;
        }
        if let Some(Some(shadows)) = &self.shadows {
            for (index, layer) in shadows.iter().enumerate() {
                check::shadow(&format!("{path}.shadows[{index}]"), layer)?;
            }
        }
        if let Some(opacity) = &self.opacity {
            check::unit(&at("opacity"), opacity)?;
        }
        if let Some(transform) = &self.transform {
            check::transform(&at("transform"), transform)?;
        }
        if let Some(padding) = &self.padding {
            check::edges(&at("padding"), padding, padding_side)?;
        }
        if let Some(margin) = &self.margin {
            check::edges(&at("margin"), margin, check::finite)?;
        }
        if let Some(size) = &self.min_size {
            check::dimensions(&at("min_size"), size)?;
        }
        if let Some(size) = &self.max_size {
            check::dimensions(&at("max_size"), size)?;
        }
        if let Some(Some(focus)) = &self.focus {
            check::focus(&at("focus"), focus)?;
        }
        if let Some(Some(ripple)) = &self.ripple {
            check::color(&at("ripple.color"), &ripple.color)?;
        }
        if let Some(Some(transition)) = &self.transition {
            check::transition(&at("transition"), transition)?;
        }
        if let Some(Some(fades)) = &self.fades {
            for (index, fade) in fades.iter().enumerate() {
                check::fade(&format!("{path}.fades[{index}]"), fade)?;
            }
        }
        Ok(())
    }

    fn base_only(&self) -> Option<&'static str> {
        self.fades.is_some().then_some("fades")
    }
}

sparse! {
    /// A sparse [`TextStyle`]: each property it
    /// states becomes a [`TextProp`].
    pub struct TextPatch {
        /// `family`.
        family: opt Arc<str>,
        /// `color`.
        color: opt Color,
        /// `size_px`; it also clears `defined_size`.
        size_px: opt f32,
        /// `weight`.
        weight: opt u16,
        /// `style`.
        style: opt FontStyle,
        /// `width`.
        width: opt FontWidth,
        /// `line_height`.
        line_height: opt f32,
        /// `letter_spacing`.
        letter_spacing: opt f32,
        /// `optical_size`.
        #[cfg_attr(feature = "serde", serde(with = "crate::serial::nullable"))]
        optical_size: opt Option<f32>,
        /// `decoration`.
        decoration: opt TextDecoration,
        /// `blend_mode`.
        blend_mode: opt BlendMode,
        /// `plate`.
        #[cfg_attr(feature = "serde", serde(with = "crate::serial::nullable"))]
        plate: opt Option<Color>,
        /// `centre_baseline`, applied after every other property, so after
        /// those of the face and the size, which clear it.
        centre_baseline: opt f32,
        /// `line_gap`, applied as `centre_baseline` is.
        line_gap: opt f32,
    }
}

impl TextPatch {
    /// The properties this patch states, in field order.
    pub fn to_props(&self) -> impl Iterator<Item = TextProp> {
        [
            self.family.clone().map(TextProp::Family),
            self.color.map(TextProp::Color),
            self.size_px.map(TextProp::SizePx),
            self.weight.map(TextProp::Weight),
            self.style.map(TextProp::Style),
            self.width.map(TextProp::Width),
            self.line_height.map(TextProp::LineHeight),
            self.letter_spacing.map(TextProp::LetterSpacing),
            self.optical_size.map(TextProp::OpticalSize),
            self.decoration.map(TextProp::Decoration),
            self.blend_mode.map(TextProp::BlendMode),
            self.plate.map(TextProp::Plate),
            self.centre_baseline.map(TextProp::CentreBaseline),
            self.line_gap.map(TextProp::LineGap),
        ]
        .into_iter()
        .flatten()
    }

    /// The first invalid value, its path under `path`.
    fn check(&self, path: &str) -> Result<(), Error> {
        let at = |field: &str| format!("{path}.{field}");
        if let Some(color) = &self.color {
            check::color(&at("color"), color)?;
        }
        if let Some(size) = &self.size_px {
            check::size(&at("size_px"), size)?;
        }
        if let Some(height) = &self.line_height {
            check::size(&at("line_height"), height)?;
        }
        if let Some(spacing) = &self.letter_spacing {
            check::finite(&at("letter_spacing"), spacing)?;
        }
        if let Some(Some(size)) = &self.optical_size {
            check::size(&at("optical_size"), size)?;
        }
        if let Some(decoration) = &self.decoration {
            check::decoration(&at("decoration"), decoration)?;
        }
        if let Some(Some(plate)) = &self.plate {
            check::color(&at("plate"), plate)?;
        }
        if let Some(offset) = &self.centre_baseline {
            check::finite(&at("centre_baseline"), offset)?;
        }
        if let Some(gap) = &self.line_gap {
            check::finite(&at("line_gap"), gap)?;
        }
        Ok(())
    }
}

sparse! {
    /// A sparse [`IconStyle`]: each property it
    /// states becomes an [`IconProp`].
    pub struct IconPatch {
        /// `size`.
        size: opt f32,
        /// `color`.
        color: opt Color,
        /// `opacity`.
        opacity: opt f32,
        /// `weight`.
        weight: opt u16,
        /// `rendering_mode`.
        rendering_mode: opt IconRenderingMode,
        /// `stroke_width`.
        #[cfg_attr(feature = "serde", serde(with = "crate::serial::nullable"))]
        stroke_width: opt Option<f32>,
        /// `blend_mode`.
        blend_mode: opt BlendMode,
        /// `fades`, the icon's fades that follow state flags, read at the
        /// icon's base: a rule that requires a state may not state them.
        #[cfg_attr(feature = "serde", serde(with = "crate::serial::nullable"))]
        fades: opt Option<Arc<[FlagFade<IconStated>]>>,
        /// `plate`.
        #[cfg_attr(feature = "serde", serde(with = "crate::serial::nullable"))]
        plate: opt Option<Color>,
    }
}

impl IconPatch {
    /// The properties this patch states, in field order.
    pub fn to_props(&self) -> impl Iterator<Item = IconProp> {
        [
            self.size.map(IconProp::Size),
            self.color.map(IconProp::Color),
            self.opacity.map(IconProp::Opacity),
            self.weight.map(IconProp::Weight),
            self.rendering_mode.map(IconProp::RenderingMode),
            self.stroke_width.map(IconProp::StrokeWidth),
            self.blend_mode.map(IconProp::BlendMode),
            self.fades.clone().map(IconProp::Fades),
            self.plate.map(IconProp::Plate),
        ]
        .into_iter()
        .flatten()
    }

    /// The first invalid value, its path under `path`.
    fn check(&self, path: &str) -> Result<(), Error> {
        let at = |field: &str| format!("{path}.{field}");
        if let Some(size) = &self.size {
            check::size(&at("size"), size)?;
        }
        if let Some(color) = &self.color {
            check::color(&at("color"), color)?;
        }
        if let Some(opacity) = &self.opacity {
            check::unit(&at("opacity"), opacity)?;
        }
        if let Some(Some(width)) = &self.stroke_width {
            check::size(&at("stroke_width"), width)?;
        }
        if let Some(Some(plate)) = &self.plate {
            check::color(&at("plate"), plate)?;
        }
        if let Some(Some(fades)) = &self.fades {
            for (index, fade) in fades.iter().enumerate() {
                check::fade(&format!("{path}.fades[{index}]"), fade)?;
            }
        }
        Ok(())
    }
}

impl PartCheck for TextPatch {
    fn check_part(&self, path: &str, _padding: check::Side) -> Result<(), Error> {
        self.check(path)
    }
}

impl PartCheck for IconPatch {
    fn check_part(&self, path: &str, _padding: check::Side) -> Result<(), Error> {
        self.check(path)
    }

    fn base_only(&self) -> Option<&'static str> {
        self.fades.is_some().then_some("fades")
    }
}

// ---------------------------------------------------------------------------
// The colour roles' patch
// ---------------------------------------------------------------------------

sparse! {
    /// A sparse [`SurfaceColors`].
    pub struct SurfacePatch {
        /// `background`.
        background: opt Color,
        /// `foreground`.
        foreground: opt Color,
        /// `foreground_muted`.
        foreground_muted: opt Color,
        /// `border`.
        border: opt Color,
        /// `divider`.
        divider: opt Color,
    }
}

sparse! {
    /// A sparse [`SelectionColors`].
    pub struct SelectionPatch {
        /// `background`.
        background: opt Color,
        /// `foreground`.
        foreground: opt Color,
        /// `unfocused_background`.
        unfocused_background: opt Color,
        /// `unfocused_foreground`.
        unfocused_foreground: opt Color,
    }
}

sparse! {
    /// A sparse [`AccentColors`].
    pub struct AccentPatch {
        /// `fill`.
        fill: opt Color,
        /// `foreground`.
        foreground: opt Color,
        /// `standalone`.
        standalone: opt Color,
    }
}

sparse! {
    /// A sparse [`StatusColors`]; a status colour it changes takes the
    /// origin [`Custom`](RoleOrigin::Custom).
    pub struct StatusPatch {
        /// `fill`.
        fill: opt Color,
        /// `foreground`.
        foreground: opt Color,
        /// `standalone`.
        standalone: opt Color,
    }
}

sparse! {
    /// A sparse [`ColorRoles`]: each role it states
    /// replaces the resolved one. Only the role changes: widget parts already
    /// derived from it keep their colours (a [`Palette`](super::Palette)
    /// recolours coherently).
    pub struct ColorPatch {
        /// `window`.
        window: all SurfacePatch,
        /// `view`.
        view: all SurfacePatch,
        /// `header`.
        header: all SurfacePatch,
        /// `sidebar`.
        sidebar: all SurfacePatch,
        /// `card`.
        card: all SurfacePatch,
        /// `dialog`.
        dialog: all SurfacePatch,
        /// `popover`.
        popover: all SurfacePatch,
        /// `tooltip`.
        tooltip: all SurfacePatch,
        /// `osd`.
        osd: all SurfacePatch,
        /// `selection`.
        selection: all SelectionPatch,
        /// `text_selection`.
        text_selection: all SelectionPatch,
        /// `find_highlight`.
        find_highlight: opt Color,
        /// `scrim`.
        scrim: opt Color,
        /// `spelling_error`.
        spelling_error: opt Color,
        /// `accent`.
        accent: all AccentPatch,
        /// `focus_ring`.
        focus_ring: opt Color,
        /// `caret`.
        caret: opt Color,
        /// `link`.
        link: opt Color,
        /// `link_visited`.
        link_visited: opt Color,
        /// `disabled_text`.
        disabled_text: opt Color,
        /// `shadow`.
        shadow: opt Color,
        /// `disabled_opacity`.
        disabled_opacity: opt f32,
        /// `error`.
        error: all StatusPatch,
        /// `warning`.
        warning: all StatusPatch,
        /// `success`.
        success: all StatusPatch,
        /// `info`.
        info: all StatusPatch,
    }
}

impl SurfacePatch {
    /// The first invalid value, its path under `path`.
    fn check(&self, path: &str) -> Result<(), Error> {
        check::colors(
            path,
            [
                ("background", &self.background),
                ("foreground", &self.foreground),
                ("foreground_muted", &self.foreground_muted),
                ("border", &self.border),
                ("divider", &self.divider),
            ],
        )
    }
}

impl SelectionPatch {
    /// The first invalid value, its path under `path`.
    fn check(&self, path: &str) -> Result<(), Error> {
        check::colors(
            path,
            [
                ("background", &self.background),
                ("foreground", &self.foreground),
                ("unfocused_background", &self.unfocused_background),
                ("unfocused_foreground", &self.unfocused_foreground),
            ],
        )
    }
}

impl AccentPatch {
    /// The first invalid value, its path under `path`.
    fn check(&self, path: &str) -> Result<(), Error> {
        check::colors(
            path,
            [
                ("fill", &self.fill),
                ("foreground", &self.foreground),
                ("standalone", &self.standalone),
            ],
        )
    }
}

impl StatusPatch {
    /// The first invalid value, its path under `path`.
    fn check(&self, path: &str) -> Result<(), Error> {
        check::colors(
            path,
            [
                ("fill", &self.fill),
                ("foreground", &self.foreground),
                ("standalone", &self.standalone),
            ],
        )
    }
}

impl ColorPatch {
    /// The first invalid value, its path under `path`.
    fn check(&self, path: &str) -> Result<(), Error> {
        let at = |field: &str| format!("{path}.{field}");
        for (field, surface) in [
            ("window", &self.window),
            ("view", &self.view),
            ("header", &self.header),
            ("sidebar", &self.sidebar),
            ("card", &self.card),
            ("dialog", &self.dialog),
            ("popover", &self.popover),
            ("tooltip", &self.tooltip),
            ("osd", &self.osd),
        ] {
            surface.check(&at(field))?;
        }
        self.selection.check(&at("selection"))?;
        self.text_selection.check(&at("text_selection"))?;
        self.accent.check(&at("accent"))?;
        check::colors(
            path,
            [
                ("find_highlight", &self.find_highlight),
                ("scrim", &self.scrim),
                ("spelling_error", &self.spelling_error),
                ("focus_ring", &self.focus_ring),
                ("caret", &self.caret),
                ("link", &self.link),
                ("link_visited", &self.link_visited),
                ("disabled_text", &self.disabled_text),
                ("shadow", &self.shadow),
            ],
        )?;
        if let Some(opacity) = &self.disabled_opacity {
            check::unit(&at("disabled_opacity"), opacity)?;
        }
        for (field, status) in [
            ("error", &self.error),
            ("warning", &self.warning),
            ("success", &self.success),
            ("info", &self.info),
        ] {
            status.check(&at(field))?;
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// The layout's, the timings', the caret's, the window's and the marks' patches
// ---------------------------------------------------------------------------

sparse! {
    /// A sparse [`LayoutMetrics`]: the scrolling behaviour, the popups' and
    /// overlay dialogs' placement, the context menu's dismissal and the
    /// raster rule it states.
    pub struct LayoutPatch {
        /// `scroll_edge_fade`.
        scroll_edge_fade: opt bool,
        /// `scroll_chaining`.
        scroll_chaining: opt bool,
        /// `overscroll`.
        overscroll: opt bool,
        /// `popup_placement`.
        popup_placement: opt PopupPlacement,
        /// `context_menu_dismissal`.
        context_menu_dismissal: opt ContextMenuDismissal,
        /// `overlay_dialog_placement`.
        overlay_dialog_placement: opt OverlayDialogPlacement,
        /// `raster_rule`.
        raster_rule: opt RasterRule,
    }
}

impl LayoutPatch {
    /// The flags and the placements it states written.
    fn apply_to(&self, layout: &mut LayoutMetrics) {
        set_some(&mut layout.scroll_edge_fade, self.scroll_edge_fade);
        set_some(&mut layout.scroll_chaining, self.scroll_chaining);
        set_some(&mut layout.overscroll, self.overscroll);
        set_some(&mut layout.popup_placement, self.popup_placement);
        set_some(
            &mut layout.context_menu_dismissal,
            self.context_menu_dismissal,
        );
        set_some(
            &mut layout.overlay_dialog_placement,
            self.overlay_dialog_placement,
        );
        set_some(&mut layout.raster_rule, self.raster_rule);
    }
}

sparse! {
    /// A sparse [`UiTimings`]: the timings it states of the tooltip, of a
    /// menu and a submenu, of a number field's arrows, of a view's row reveal, of a
    /// long press and of a tab bar's slide, and the rule a drag starts by.
    pub struct TimingsPatch {
        /// `drag_rule`.
        drag_rule: opt DragRule,
        /// `tooltip_reshow_from`.
        tooltip_reshow_from: opt TooltipReshowFrom,
        /// `tooltip_reshow_delay_ms`.
        tooltip_reshow_delay_ms: opt u32,
        /// `tooltip_linger_ms`.
        tooltip_linger_ms: opt u32,
        /// `menu_linger_ms`.
        menu_linger_ms: opt u32,
        /// `tooltip_hide_per_char`.
        tooltip_hide_per_char: opt TooltipCharTime,
        /// `menu_hover_close_ms`.
        menu_hover_close_ms: opt u32,
        /// `spin_repeat_delay_ms`.
        spin_repeat_delay_ms: opt u32,
        /// `spin_repeat_interval_ms`.
        spin_repeat_interval_ms: opt u32,
        /// `row_reveal_extra_ms`.
        row_reveal_extra_ms: opt u32,
        /// `long_press_clicks`.
        long_press_clicks: opt bool,
        /// `tab_slide`.
        tab_slide: opt Transition,
    }
}

impl TimingsPatch {
    /// The timings it states written.
    fn apply_to(&self, timings: &mut UiTimings) {
        set_some(&mut timings.drag_rule, self.drag_rule);
        set_some(&mut timings.tooltip_reshow_from, self.tooltip_reshow_from);
        set_some(
            &mut timings.tooltip_reshow_delay_ms,
            self.tooltip_reshow_delay_ms,
        );
        set_some(&mut timings.tooltip_linger_ms, self.tooltip_linger_ms);
        set_some(&mut timings.menu_linger_ms, self.menu_linger_ms);
        set_some(
            &mut timings.tooltip_hide_per_char,
            self.tooltip_hide_per_char,
        );
        set_some(&mut timings.menu_hover_close_ms, self.menu_hover_close_ms);
        set_some(&mut timings.spin_repeat_delay_ms, self.spin_repeat_delay_ms);
        set_some(
            &mut timings.spin_repeat_interval_ms,
            self.spin_repeat_interval_ms,
        );
        set_some(&mut timings.row_reveal_extra_ms, self.row_reveal_extra_ms);
        set_some(&mut timings.long_press_clicks, self.long_press_clicks);
        set_some(&mut timings.tab_slide, self.tab_slide);
    }
}

sparse! {
    /// A sparse [`CaretSpec`]: the fade it states.
    pub struct CaretPatch {
        /// `fade_ms`; without effect where the theme states no
        /// [`blink_on_ms`](CaretSpec::blink_on_ms) and
        /// [`blink_off_ms`](CaretSpec::blink_off_ms), which a theme file
        /// cannot state: they come from the preset or the system.
        fade_ms: opt u32,
    }
}

impl CaretPatch {
    /// The fade it states written.
    fn apply_to(&self, caret: &mut CaretSpec) {
        set_some(&mut caret.fade_ms, self.fade_ms);
    }
}

sparse! {
    /// A sparse [`WindowChrome`]: the title's place and the application's
    /// content in an inactive window's title bar it states.
    pub struct WindowPatch {
        /// `title_align`.
        title_align: opt TitleAlign,
        /// `inactive_content_opacity`, in `0.0..=1.0`.
        inactive_content_opacity: opt f32,
    }
}

impl WindowPatch {
    /// The first invalid value, its path under `path`.
    fn check(&self, path: &str) -> Result<(), Error> {
        match &self.inactive_content_opacity {
            Some(opacity) => check::unit(&format!("{path}.inactive_content_opacity"), opacity),
            None => Ok(()),
        }
    }

    /// What it states written, a number where finite.
    fn apply_to(&self, window: &mut WindowChrome) {
        set_some(&mut window.title_align, self.title_align);
        set_some(
            &mut window.inactive_content_opacity,
            self.inactive_content_opacity.filter(Finite::all_finite),
        );
    }
}

sparse! {
    /// A sparse [`Marks`]: each shape it states replaces the resolved one.
    pub struct MarksPatch {
        /// `check`.
        check: opt MarkShape,
        /// `mixed`.
        mixed: opt MarkShape,
        /// `arrow`.
        arrow: opt MarkShape,
    }
}

impl MarksPatch {
    /// The first invalid value, its path under `path` (not `check`, which is
    /// the setter of the check mark).
    fn check_shapes(&self, path: &str) -> Result<(), Error> {
        for (field, shape) in [
            ("check", &self.check),
            ("mixed", &self.mixed),
            ("arrow", &self.arrow),
        ] {
            if let Some(shape) = shape {
                check::mark(&format!("{path}.{field}"), shape)?;
            }
        }
        Ok(())
    }

    /// The shapes it states written, where finite.
    fn apply_to(&self, marks: &mut Marks) {
        for (slot, shape) in [
            (&mut marks.check, &self.check),
            (&mut marks.mixed, &self.mixed),
            (&mut marks.arrow, &self.arrow),
        ] {
            if let Some(shape) = shape.as_ref().filter(|shape| shape.all_finite()) {
                *slot = Some(shape.clone());
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The widgets' patches
// ---------------------------------------------------------------------------

widget_patch! {
    ruled button: ButtonWidget, ButtonPatch, ButtonRule<ButtonMatcher> {
        parts { body: PartPatch, label: TextPatch, icon: IconPatch }
        set { icon_text_gap: f32 => size }
        opt {
            icon_inset: f32 => size,
            disabled_opacity: f32 => unit,
            even_label_box: bool => none,
            interaction: ButtonInteraction => none,
            takes_tab: bool => none,
        }
    }
}

widget_patch! {
    ruled input: InputWidget, InputPatch, InputRule<Option<InputVariant>> {
        parts {
            field: PartPatch,
            text: TextPatch,
            placeholder: TextPatch,
            helper_text: TextPatch,
            step_arrow: IconPatch,
            step_button: PartPatch,
        }
        set {}
        opt {
            disabled_opacity: f32 => unit,
            step_buttons: StepButtons => step_buttons,
            text_box_height: f32 => size,
            wheel_steps: bool => none,
            interaction: InputInteraction => none,
            caret_typing: CaretTyping => none,
            password_mask: char => none,
            password_reveal_ms: u32 => none,
        }
    }
}

widget_patch! {
    ruled checkbox: CheckboxWidget, CheckboxPatch, CheckboxRule<()> {
        parts { indicator: PartPatch, checkmark: IconPatch, label: TextPatch, container: PartPatch }
        set { label_gap: f32 => size }
        opt {
            disabled_opacity: f32 => unit,
            checked_fill_alpha: f32 => unit,
            hover_line_over: bool => none,
            check_reveal: MarkReveal => none,
            check_reveal_transition: Transition => transition,
        }
    }
}

widget_patch! {
    ruled radio: RadioWidget, RadioPatch, RadioRule<()> {
        parts { indicator: PartPatch, dot: PartPatch, label: TextPatch, container: PartPatch }
        set { label_gap: f32 => size }
        opt {
            disabled_opacity: f32 => unit,
            checked_fill_alpha: f32 => unit,
            hover_line_over: bool => none,
            dot_reveal: DotReveal => none,
        }
    }
}

widget_patch! {
    ruled switch: SwitchWidget, SwitchPatch, SwitchRule<()> {
        parts {
            track: PartPatch,
            thumb: PartPatch,
            label: TextPatch,
            container: PartPatch,
            on_mark: PartPatch,
            off_mark: PartPatch,
        }
        set {}
        opt {
            label_side: LabelSide => none,
            label_gap: f32 => size,
            label_gap_stretches: bool => none,
            show_state_glyphs: bool => none,
            disabled_opacity: f32 => unit,
            thumb_inset: f32 => size,
            slide_fill: SlideFill => none,
        }
    }
}

widget_patch! {
    ruled slider: SliderWidget, SliderPatch, SliderRule<()> {
        parts {
            track: PartPatch,
            active_track: PartPatch,
            thumb: PartPatch,
            thumb_dot: PartPatch,
            tick: PartPatch,
            container: PartPatch,
        }
        set { tick_length: f32 => size }
        opt {
            disabled_opacity: f32 => unit,
            tick_length_above_only: f32 => size,
            interaction: SliderInteraction => none,
        }
    }
}

widget_patch! {
    ruled progress_bar: ProgressBarWidget, ProgressBarPatch, ProgressBarRule<()> {
        parts { track: PartPatch, fill: PartPatch, label: TextPatch }
        set {}
        opt {
            indeterminate_period_ms: u32 => none,
            indeterminate_stripes: ProgressStripes => stripes,
            indeterminate_ignores_motion: bool => none,
            indeterminate_reversed: bool => none,
            label_gap: f32 => size,
            label_end_inset: f32 => size,
            label_layout: ProgressLabelLayout => none,
            short_fill: ProgressShortFill => none,
            indeterminate_motion: IndeterminateMotion => indeterminate_motion,
            indeterminate_rest_ms: u32 => none,
        }
    }
}

widget_patch! {
    ruled scrollbar: ScrollbarWidget, ScrollbarPatch, ScrollbarRule<()> {
        parts { track: PartPatch, thumb: PartPatch }
        set { min_thumb_length: f32 => size, overlay_mode: bool => none }
        opt {
            idle_line_weight: f32 => unit,
            track_painted_width: f32 => size,
            interaction: ScrollbarInteraction => none,
            reveal: ScrollbarReveal => none,
            reveal_transition: Transition => transition,
            hide_transition: Transition => transition,
        }
    }
}

widget_patch! {
    ruled tab: TabWidget, TabPatch, TabRule<Option<TabVariant>> {
        parts {
            bar: PartPatch,
            tab: PartPatch,
            label: TextPatch,
            indicator: PartPatch,
            close_button: PartPatch,
            close_icon: IconPatch,
            scroll_button: PartPatch,
            scroll_arrow: IconPatch,
            separator: PartPatch,
        }
        set {}
        opt {
            item_gap: f32 => size,
            indicator_side: TabIndicatorSide => none,
            active_outward_corner_radius: f32 => size,
            layout: TabLayout => none,
            interaction: TabInteraction => none,
        }
    }
}

widget_patch! {
    ruled menu: MenuWidget, MenuPatch, MenuRule<()> {
        parts {
            panel: PartPatch,
            item: PartPatch,
            item_label: TextPatch,
            shortcut: TextPatch,
            icon: IconPatch,
            check: IconPatch,
            submenu_arrow: IconPatch,
            separator: PartPatch,
            scroller: PartPatch,
            scroller_arrow: IconPatch,
        }
        fixed { section_label: TextPatch }
        set { icon_text_gap: f32 => size }
        opt {
            check_style: MenuCheckStyle => none,
            check_column: [f32; 2] => sizes,
            submenu_offset: [f32; 2] => finites,
            section: MenuSection => section,
            arrow_column: [f32; 2] => sizes,
            label_inset: f32 => size,
            exit_transition: Transition => transition,
            unroll: PanelUnroll => unroll,
            submenu_unroll: PanelUnroll => unroll,
            interaction: MenuInteraction => none,
            label_centring: WholePixelCentring => none,
            shortcut_gap: f32 => size,
            trailing_padding_without_shortcuts: f32 => size,
            width_columns: [f32; 2] => sizes,
            check_shape: MarkShape => mark,
            submenu_arrow_shape: MarkShape => mark,
            scroll_step_ms: u32 => positive,
            page_scroll: f32 => unit,
        }
    }
}

widget_patch! {
    ruled menu_bar: MenuBarWidget, MenuBarPatch, MenuBarRule<()> {
        parts { bar: PartPatch, item: PartPatch, item_label: TextPatch }
        set {}
        opt { item_gap: f32 => size, menu_offset: [f32; 2] => finites }
    }
}

widget_patch! {
    ruled list: ListWidget, ListPatch, ListRule<ListMatcher> {
        parts {
            container: PartPatch,
            row: PartPatch,
            highlight: PartPatch,
            item_label: TextPatch,
            header: PartPatch,
            header_label: TextPatch,
            header_separator: PartPatch,
            sort_arrow: IconPatch,
            item_icon: IconPatch,
            header_rest: PartPatch,
            item_focus: PartPatch,
            item_check: PartPatch,
            drop_indicator: PartPatch,
            selection_indicator: PartPatch,
        }
        set { grid_color: Color => color }
        opt {
            grid_shown: bool => none,
            grid_width: f32 => size,
            alternate_rows: bool => none,
            ascending_arrow_up: bool => none,
            icon_inset: f32 => size,
            icon_text_gap: f32 => size,
            icon_size: f32 => size,
            icon_room: f32 => size,
            sort_arrow_gap: f32 => size,
            sorted_header_weight: u16 => none,
            header_align: TitleAlign => none,
            grid_color_disabled: Color => color,
            grid_line_after_last_column: bool => none,
            rows_end_at_last_column: bool => none,
            striped_highlight_fills_row: bool => none,
            selected_edge_fills: Arc<[SelectedEdgeFill]> => edge_fills,
            header_line_placement: HeaderLinePlacement => none,
            header_min_section_size: f32 => size,
            interaction: ListInteraction => none,
            takes_focus_at_press: bool => none,
            selects_at_press: bool => none,
        }
    }
}

widget_patch! {
    ruled tree: TreeWidget, TreePatch, TreeRule<()> {
        parts {
            row: PartPatch,
            highlight: PartPatch,
            selection_indicator: PartPatch,
            item_label: TextPatch,
            arrow: IconPatch,
            arrow_button: PartPatch,
        }
        set {}
        opt {
            indent: f32 => size,
            arrow_gap: f32 => size,
            arrow_icon_gap: f32 => size,
            arrow_shape: MarkShape => mark,
            arrow_mirrored: bool => none,
            toggles_at_press: bool => none,
            highlight_after_arrow: bool => none,
            branch_line: Stroke => stroke,
            branch_line_disabled: Stroke => stroke,
            branch_line_arrow_room: f32 => size,
            rows_transition: Transition => transition,
        }
    }
}

widget_patch! {
    ruled sidebar: SidebarWidget, SidebarPatch, SidebarRule<()> {
        parts {
            container: PartPatch,
            item: PartPatch,
            item_label: TextPatch,
            item_icon: IconPatch,
            section_header: TextPatch,
            item_focus: PartPatch,
            selection_indicator: PartPatch,
        }
        set {}
        opt {
            item_gap: f32 => size,
            width: SidebarWidth => sidebar_width,
            icon_inset: f32 => size,
            icon_text_gap: f32 => size,
            icon_room: f32 => size,
            section_header_height: f32 => size,
            section_header_room_above: f32 => size,
            section_header_inset: f32 => size,
            interaction: SidebarInteraction => none,
            selects_at_press: bool => none,
        }
    }
}

widget_patch! {
    ruled toolbar: ToolbarWidget, ToolbarPatch, ToolbarRule<()> {
        parts {
            bar: PartPatch,
            button: PartPatch,
            button_label: TextPatch,
            button_icon: IconPatch,
            separator: PartPatch,
            handle: PartPatch,
            extension_button: PartPatch,
            extension_arrow: IconPatch,
        }
        set {}
        opt {
            item_gap: f32 => size,
            button_focus: ToolbarButtonFocus => none,
            button_label_spaces: f32 => size,
            item_centring: WholePixelCentring => none,
            layout: ToolbarLayout => none,
            menu_arrow_room: f32 => size,
            image_button_width: f32 => size,
            text_button_as_push_button: bool => none,
            text_button_stroke: Stroke => stroke,
        }
    }
}

widget_patch! {
    ruled combo_box: ComboBoxWidget, ComboBoxPatch, ComboBoxRule<()> {
        parts {
            field: PartPatch,
            edit_field: PartPatch,
            label: TextPatch,
            list: PartPatch as signed,
            item: PartPatch,
            item_label: TextPatch,
            chevron: IconPatch,
            edit_chevron: IconPatch,
            placeholder: TextPatch,
            arrow_button: PartPatch,
            edit_arrow_button: PartPatch,
            item_icon: IconPatch,
            item_check: IconPatch,
            selection_indicator: PartPatch,
        }
        set {}
        opt {
            arrow_area_width: f32 => size,
            text_end_room: f32 => size,
            edit_arrow_inset: f32 => size,
            arrow_inset: f32 => size,
            edit_height: f32 => size,
            disabled_opacity: f32 => unit,
            row_padding: Edges => padding,
            first_row_padding: Edges => padding,
            item_icon_text_gap: f32 => size,
            item_icon_room: f32 => size,
            max_rows: u32 => positive,
            swatch: ColorSwatch => swatch,
            list_exit_transition: Transition => transition,
            list_unroll: PanelUnroll => unroll,
            list_exit_unroll: PanelUnroll => unroll,
            list_enter_reaches_parent: bool => none,
            edit_list_as_plain: bool => none,
            edit_focus: FocusIndicator => focus,
            edit_arrow_focus: FocusIndicator => focus,
            interaction: ComboBoxInteraction => none,
            chevron_shape: MarkShape => mark,
            item_check_placement: RowCheckPlacement => check_placement,
        }
    }
}

widget_patch! {
    ruled segmented_control: SegmentedControlWidget, SegmentedControlPatch, SegmentedControlRule<()> {
        parts {
            track: PartPatch,
            segment: PartPatch,
            label: TextPatch,
            separator: PartPatch,
            indicator: PartPatch,
        }
        set { separator_width: f32 => size }
        opt {
            disabled_opacity: f32 => unit,
            segment_gap: f32 => finite,
            segment_at_least_square: bool => none,
            wraps: bool => none,
        }
    }
}

widget_patch! {
    ruled expander: ExpanderWidget, ExpanderPatch, ExpanderRule<()> {
        parts {
            container: PartPatch,
            header: PartPatch,
            header_label: TextPatch,
            arrow: IconPatch,
            arrow_button: PartPatch,
            content: PartPatch,
        }
        set {}
        opt {
            arrow_side: ArrowSide => none,
            arrow_gap: f32 => size,
            content_indent: f32 => size,
            frame_enabled: bool => none,
            arrow_shape: MarkShape => mark,
            arrow_focus: FocusIndicator => focus,
        }
    }
}

widget_patch! {
    ruled card: CardWidget, CardPatch, CardRule<()> {
        parts { container: PartPatch }
        set {}
        opt {}
    }
}

widget_patch! {
    ruled splitter: SplitterWidget, SplitterPatch, SplitterRule<()> {
        parts { handle: PartPatch, grip: PartPatch }
        set { divider_width: f32 => size }
        opt { grab_width: f32 => size }
    }
}

widget_patch! {
    ruled link: LinkWidget, LinkPatch, LinkRule<()> {
        parts { container: PartPatch, label: TextPatch }
        set {}
        opt {}
    }
}

widget_patch! {
    ruled group_box: GroupBoxWidget, GroupBoxPatch, GroupBoxRule<()> {
        parts { container: PartPatch, title: TextPatch }
        set {}
        opt {
            title_align: TitleAlign => none,
            title_padding: Edges => title_padding,
            title_placement: TitlePlacement => none,
        }
    }
}

widget_patch! {
    ruled message: MessageWidget, MessagePatch, MessageRule<Option<StatusKind>> {
        parts { container: PartPatch, label: TextPatch, icon: IconPatch, symbol: IconPatch }
        set {}
        opt {
            icon_text_gap: f32 => size,
            fill_corners: Corners => corners,
            icon_centred_up_to: f32 => size,
            label_align: TitleAlign => none,
        }
    }
}

widget_patch! {
    ruled tag: TagWidget, TagPatch, TagRule<()> {
        parts { container: PartPatch, label: TextPatch }
        set {}
        opt { remove_gap: f32 => size }
    }
}

widget_patch! {
    ruled badge: BadgeWidget, BadgePatch, BadgeRule<Option<StatusKind>> {
        parts { container: PartPatch, label: TextPatch }
        set {}
        opt { icon_text_gap: f32 => size }
    }
}

widget_patch! {
    ruled breadcrumb: BreadcrumbWidget, BreadcrumbPatch, BreadcrumbRule<()> {
        parts { container: PartPatch, item: PartPatch, item_label: TextPatch }
        set {}
        opt { arrow_room: f32 => size }
    }
}

widget_patch! {
    ruled calendar: CalendarWidget, CalendarPatch, CalendarRule<Option<CalendarDay>> {
        parts { day: PartPatch, day_label: TextPatch }
        fixed {
            title: TextPatch,
            weekday_label: TextPatch,
            year_popup: PartPatch,
            popup: PartPatch,
            container: PartPatch,
        }
        set {}
        opt {
            holiday: Color => color,
            cell_min_height: f32 => size,
            cell_extra_width: f32 => size,
            highlight_margin: Edges => padding,
            refused_day_fill: Color => color,
            refused_day_hover_fill: Color => color,
            refused_day_strike: DayStrike => strike,
            year_bevel: BevelFrame => bevel,
            year_field_chars: f32 => positive,
            table_placement: DateTablePlacement => none,
            popup_entrance_slide: PanelSlide => slide,
            popup_exit_transition: Transition => transition,
            popup_date_actions: bool => none,
            interaction: CalendarInteraction => none,
        }
    }
}

widget_patch! {
    static rich_text: RichTextWidget, RichTextPatch {
        parts {
            code: PartPatch,
            code_label: TextPatch,
            bullet: PartPatch,
            number: TextPatch,
            quote: PartPatch,
            quote_label: TextPatch,
            rule: PartPatch,
            table: PartPatch,
            table_cell: PartPatch,
            table_header: TextPatch,
            link: TextPatch,
            task_box: PartPatch,
        }
        levels { headings: [TextPatch; 6] }
        set {}
        opt {
            number_align: TitleAlign => none,
            list_indent: f32 => size,
            bullet_gap: f32 => size,
            layout: RichTextLayout => none,
            block_spacing: f32 => size,
        }
    }
}

widget_patch! {
    static status_bar: StatusBarWidget, StatusBarPatch {
        parts { bar: PartPatch, label: TextPatch, separator: PartPatch }
        set {}
        opt { item_gap: f32 => size }
    }
}

widget_patch! {
    static popover: PopoverWidget, PopoverPatch {
        parts { panel: PartPatch, arrow: PartPatch, text: TextPatch }
        set {}
        opt {
            entrance_scale: f32 => size,
            entrance_slide: PanelSlide => slide,
            exit_transition: Transition => transition,
        }
    }
}

widget_patch! {
    static dialog: DialogWidget, DialogPatch {
        parts {
            panel: PartPatch,
            title: TextPatch,
            body: TextPatch,
            icon: IconPatch,
            button_row: PartPatch,
            button: PartPatch,
        }
        set { button_gap: f32 => size }
        opt {
            button_order: DialogButtonOrder => none,
            button_roles: Arc<[DialogButtonRole]> => distinct_roles,
            default_button: DialogDefaultButton => none,
            button_align: DialogButtonAlign => none,
            entrance: DialogEntranceStyle => none,
            entrance_distance: f32 => size,
            entrance_scale: f32 => positive,
            entrance_transition: Transition => transition,
            entrance_fade_transition: Transition => transition,
            exit_transition: Transition => transition,
            scrim_transition: Transition => transition,
            window_margin: f32 => size,
            width_from_content: bool => none,
            placement: DialogPlacement => none,
            button_icons: bool => none,
            header_padding: Edges => padding,
            footer_padding: Edges => padding,
            header_footer_from_outer_edge: bool => none,
            area_line: Stroke => stroke,
            area_line_placement: DialogAreaLinePlacement => none,
            area_line_shade: f32 => size,
            close_button: bool => none,
            title_placement: DialogTitlePlacement => none,
            title_close_gap: f32 => size,
            button_row_stacks: bool => none,
            button_row_shares: DialogButtonShares => button_shares,
            button_row_max: u32 => positive,
            button_stack_gap: f32 => size,
            button_stack_cancel_gap: f32 => size,
            text_align: DialogTextAlign => text_align,
            interaction: DialogInteraction => none,
        }
    }
}

widget_patch! {
    static tooltip: TooltipWidget, TooltipPatch {
        parts { panel: PartPatch, text: TextPatch }
        set {}
        opt {
            glides: bool => none,
            exit_transition: Transition => transition,
            dismissal: TooltipDismissal => none,
        }
    }
}

widget_patch! {
    static spinner: SpinnerWidget, SpinnerPatch {
        parts {}
        set {
            color: Color => color,
            diameter: f32 => size,
            min_diameter: f32 => size,
            stroke_width: f32 => size,
        }
        opt {
            period_ms: f32 => positive,
            kind: SpinnerKind => none,
            room: f32 => size,
            icon_sizes: Arc<[f32]> => ascending_sizes,
            disabled_color: Color => color,
            fade: Transition => transition,
            ring_color: Color => color,
            spokes: SpinnerSpokes => spokes,
            arc_motion: ArcMotion => arc_motion,
            ignores_motion: bool => none,
            max_diameter: f32 => size,
            diameters: SpinnerDiameters => spinner_diameters,
            stroke_scales: bool => none,
        }
    }
}

widget_patch! {
    static separator: SeparatorWidget, SeparatorPatch {
        parts {}
        set { color: Color => color, thickness: f32 => size }
        opt { inset: f32 => size, margin: f32 => finite }
    }
}

impl ButtonRule {
    /// This rule, limited to the buttons of `variant`.
    #[must_use]
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.selector.matcher.variant = Some(variant);
        self
    }

    /// This rule, limited to the buttons of `shape`.
    #[must_use]
    pub fn shape(mut self, shape: ButtonShape) -> Self {
        self.selector.matcher.shape = Some(shape);
        self
    }
}

impl InputRule {
    /// This rule, limited to the fields of `variant`.
    #[must_use]
    pub fn variant(mut self, variant: InputVariant) -> Self {
        self.selector.matcher = Some(variant);
        self
    }
}

impl TabRule {
    /// This rule, limited to the tab bars of `variant`.
    #[must_use]
    pub fn variant(mut self, variant: TabVariant) -> Self {
        self.selector.matcher = Some(variant);
        self
    }
}

impl MessageRule {
    /// This rule, limited to the messages of `kind`.
    #[must_use]
    pub fn variant(mut self, kind: StatusKind) -> Self {
        self.selector.matcher = Some(kind);
        self
    }
}

impl CalendarRule {
    /// This rule, limited to the days `day` names.
    #[must_use]
    pub fn variant(mut self, day: CalendarDay) -> Self {
        self.selector.matcher = Some(day);
        self
    }
}

impl BadgeRule {
    /// This rule, limited to the badges of `kind`.
    #[must_use]
    pub fn variant(mut self, kind: StatusKind) -> Self {
        self.selector.matcher = Some(kind);
        self
    }
}

impl ListRule {
    /// This rule, limited to the lists of `variant`.
    #[must_use]
    pub fn variant(mut self, variant: ListVariant) -> Self {
        self.selector.matcher.variant = Some(variant);
        self
    }

    /// This rule, limited to the alternate rows (`true`) or the others.
    #[must_use]
    pub fn alternate(mut self, alternate: bool) -> Self {
        self.selector.matcher.alternate = Some(alternate);
        self
    }
}

sparse! {
    /// The widgets' patches, one entry per widget of a
    /// [`ResolvedTheme`].
    pub struct WidgetPatchMap {
        /// `button`.
        button: all ButtonPatch,
        /// `input`.
        input: all InputPatch,
        /// `text_area`.
        text_area: all InputPatch,
        /// `checkbox`.
        checkbox: all CheckboxPatch,
        /// `radio`.
        radio: all RadioPatch,
        /// `switch`.
        switch: all SwitchPatch,
        /// `slider`.
        slider: all SliderPatch,
        /// `progress_bar`.
        progress_bar: all ProgressBarPatch,
        /// `scrollbar`.
        scrollbar: all ScrollbarPatch,
        /// `tab`.
        tab: all TabPatch,
        /// `menu`.
        menu: all MenuPatch,
        /// `menu_bar`.
        menu_bar: all MenuBarPatch,
        /// `list`.
        list: all ListPatch,
        /// `tree`.
        tree: all TreePatch,
        /// `sidebar`.
        sidebar: all SidebarPatch,
        /// `toolbar`.
        toolbar: all ToolbarPatch,
        /// `status_bar`.
        status_bar: all StatusBarPatch,
        /// `combo_box`.
        combo_box: all ComboBoxPatch,
        /// `segmented_control`.
        segmented_control: all SegmentedControlPatch,
        /// `expander`.
        expander: all ExpanderPatch,
        /// `card`.
        card: all CardPatch,
        /// `popover`.
        popover: all PopoverPatch,
        /// `dialog`.
        dialog: all DialogPatch,
        /// `tooltip`.
        tooltip: all TooltipPatch,
        /// `spinner`.
        spinner: all SpinnerPatch,
        /// `splitter`.
        splitter: all SplitterPatch,
        /// `separator`.
        separator: all SeparatorPatch,
        /// `link`.
        link: all LinkPatch,
        /// `group_box`.
        group_box: all GroupBoxPatch,
        /// `message`.
        message: all MessagePatch,
        /// `tag`.
        tag: all TagPatch,
        /// `badge`.
        badge: all BadgePatch,
        /// `breadcrumb`.
        breadcrumb: all BreadcrumbPatch,
        /// `calendar`.
        calendar: all CalendarPatch,
        /// `rich_text`.
        rich_text: all RichTextPatch,
    }
}

/// Runs the macro `$callback` on the field names of every entry of
/// [`WidgetPatchMap`].
macro_rules! for_each_widget {
    ($callback:ident) => {
        $callback!(
            button input text_area checkbox radio switch slider progress_bar scrollbar tab menu
            menu_bar list tree sidebar toolbar status_bar combo_box segmented_control expander card
            popover dialog tooltip spinner splitter separator link group_box message tag badge
            breadcrumb calendar rich_text
        )
    };
}

impl WidgetPatchMap {
    /// The first invalid value, its path under `path`.
    fn check(&self, path: &str) -> Result<(), Error> {
        macro_rules! check_each {
            ($($widget:ident)*) => {
                $( self.$widget.check(&format!("{path}.{}", stringify!($widget)))?; )*
            };
        }
        for_each_widget!(check_each);
        let bar = &self.progress_bar;
        if let (Some(motion), Some(period_ms)) =
            (&bar.indeterminate_motion, bar.indeterminate_period_ms)
        {
            check::indeterminate_cycle(
                &format!("{path}.progress_bar.indeterminate_motion"),
                motion,
                period_ms,
            )?;
        }
        Ok(())
    }

    /// Each widget's patch applied onto the widget of `theme`.
    fn apply_to(&self, theme: &mut ResolvedTheme) {
        macro_rules! apply_each {
            ($($widget:ident)*) => {
                $( self.$widget.apply_to(&mut theme.$widget); )*
            };
        }
        for_each_widget!(apply_each);
    }
}

// ---------------------------------------------------------------------------
// The application (resolution step 3)
// ---------------------------------------------------------------------------

/// A value of a patch whose every number is finite. `with_patch` does not
/// validate: a value that is not finite is not applied, and the rest of the
/// patch is (spec §6, resolution step 3).
trait Finite {
    fn all_finite(&self) -> bool;
}

/// The values of a patch that hold no number.
macro_rules! finite_without_numbers {
    ($($ty:ty),* $(,)?) => {
        $(
            impl Finite for $ty {
                fn all_finite(&self) -> bool {
                    true
                }
            }
        )*
    };
}

finite_without_numbers!(
    bool,
    u16,
    u32,
    char,
    TabLayout,
    ToolbarLayout,
    ToolbarButtonFocus,
    DragRule,
    TooltipReshowFrom,
    TooltipCharTime,
    TabIndicatorSide,
    ArrowSide,
    LabelSide,
    DialogButtonOrder,
    DialogButtonRole,
    DialogDefaultButton,
    DialogButtonAlign,
    DialogButtonShares,
    DialogTextAlign,
    DialogEntranceStyle,
    DialogAreaLinePlacement,
    DialogPlacement,
    DialogTitlePlacement,
    TitlePlacement,
    HeaderLinePlacement,
    DateTablePlacement,
    RichTextLayout,
    ListInteraction,
    SidebarInteraction,
    MenuInteraction,
    ComboBoxInteraction,
    InputInteraction,
    CaretTyping,
    WholePixelCentring,
    ProgressLabelLayout,
    ProgressShortFill,
    MarkReveal,
    ButtonInteraction,
    DialogInteraction,
    CalendarInteraction,
    TooltipDismissal,
    TabInteraction,
    SliderInteraction,
    ScrollbarInteraction,
    ScrollbarReveal,
    DotReveal,
    SlideFill,
    MenuCheckStyle,
    OverlayDialogPlacement,
    PopupPlacement,
    RasterRule,
    ContextMenuDismissal,
    PartClip,
    SpinnerKind,
    TitleAlign,
);

impl Finite for ProgressStripes {
    fn all_finite(&self) -> bool {
        self.width.is_finite() && self.color.all_finite() && self.disabled_color.all_finite()
    }
}

impl Finite for IndeterminateMotion {
    fn all_finite(&self) -> bool {
        match self {
            Self::Slide { length } => length.is_finite(),
            Self::GrowShrink => true,
            Self::Segments(segments) => segments.iter().all(|segment| {
                [segment.length, segment.from, segment.to].all_finite()
                    && segment.timing.all_finite()
            }),
        }
    }
}

impl Finite for SpinnerDiameters {
    fn all_finite(&self) -> bool {
        [self.mini, self.small, self.large].all_finite()
            && self.extra_large.is_none_or(f32::is_finite)
    }
}

impl Finite for SpinnerSpokes {
    fn all_finite(&self) -> bool {
        self.length.is_finite() && self.width.is_finite() && self.opacities.all_finite()
    }
}

impl Finite for StepButtons {
    fn all_finite(&self) -> bool {
        match self {
            Self::Column {
                inset,
                width,
                height,
            } => inset.is_finite() && width.is_finite() && height.is_finite(),
            Self::Row {
                inset,
                button_width,
                button_height,
            } => inset.is_finite() && button_width.is_finite() && button_height.is_finite(),
        }
    }
}

impl Finite for SidebarWidth {
    fn all_finite(&self) -> bool {
        match self {
            Self::Fixed(width) => width.is_finite(),
            Self::Fraction {
                of_window,
                min,
                max,
            } => of_window.is_finite() && min.is_finite() && max.is_none_or(f32::is_finite),
        }
    }
}

impl Finite for RowCheckPlacement {
    fn all_finite(&self) -> bool {
        match self {
            Self::Leading { inset, room } => inset.is_finite() && room.is_finite(),
            Self::Trailing => true,
        }
    }
}

impl Finite for PanelUnroll {
    fn all_finite(&self) -> bool {
        self.hidden.is_finite() && self.transition.all_finite()
    }
}

impl Finite for PanelSlide {
    fn all_finite(&self) -> bool {
        self.distance.is_finite() && self.transition.all_finite()
    }
}

impl Finite for ArcMotion {
    fn all_finite(&self) -> bool {
        self.min_degrees.is_finite() && self.max_degrees.is_finite()
    }
}

impl Finite for SelectedEdgeFill {
    fn all_finite(&self) -> bool {
        self.scale.is_finite()
            && self.cover.is_finite()
            && self.focused.all_finite()
            && self.unfocused.all_finite()
    }
}

impl Finite for BevelFrame {
    fn all_finite(&self) -> bool {
        self.light.all_finite()
            && self.mid.all_finite()
            && self.dark.all_finite()
            && self.line_width.is_finite()
            && self.mid_width.is_finite()
    }
}

impl Finite for DayStrike {
    fn all_finite(&self) -> bool {
        self.color.all_finite() && self.width.is_finite() && self.side_em.is_finite()
    }
}

impl Finite for MenuSection {
    fn all_finite(&self) -> bool {
        self.padding.all_finite() && self.min_height.is_finite() && self.gap.is_finite()
    }
}

impl Finite for ColorSwatch {
    fn all_finite(&self) -> bool {
        self.field_inset.all_finite()
            && self.row_inset.is_finite()
            && self.radius.is_finite()
            && self.highlight_margin.all_finite()
            && self.text_inset.is_finite()
            && self.dark_text_above.is_finite()
    }
}

impl Finite for TextDecoration {
    fn all_finite(&self) -> bool {
        self.color.all_finite() && self.thickness.all_finite()
    }
}

impl Finite for MarkShape {
    fn all_finite(&self) -> bool {
        match self {
            Self::Lines { lines, .. } => lines.all_finite(),
            Self::Boxes {
                boxes,
                corner_radius,
            } => boxes.all_finite() && corner_radius.is_finite(),
        }
    }
}

impl Finite for f32 {
    fn all_finite(&self) -> bool {
        self.is_finite()
    }
}

impl<T: Finite> Finite for Option<T> {
    fn all_finite(&self) -> bool {
        self.as_ref().is_none_or(Finite::all_finite)
    }
}

impl<T: Finite> Finite for [T] {
    fn all_finite(&self) -> bool {
        self.iter().all(Finite::all_finite)
    }
}

impl<T: Finite, const N: usize> Finite for [T; N] {
    fn all_finite(&self) -> bool {
        self.iter().all(Finite::all_finite)
    }
}

impl<T: Finite + ?Sized> Finite for Arc<T> {
    fn all_finite(&self) -> bool {
        (**self).all_finite()
    }
}

impl Finite for Color {
    fn all_finite(&self) -> bool {
        [self.r, self.g, self.b, self.a].all_finite()
    }
}

impl Finite for Paint {
    fn all_finite(&self) -> bool {
        match self {
            Self::None => true,
            Self::Solid(color) => color.all_finite(),
            Self::Complex(complex) => complex.layers.all_finite(),
        }
    }
}

impl Finite for PaintLayer {
    fn all_finite(&self) -> bool {
        match self {
            Self::Solid { color, .. } => color.all_finite(),
            Self::LinearGradient {
                angle_deg, stops, ..
            } => angle_deg.is_finite() && stops.all_finite(),
            Self::RadialGradient {
                center,
                radius,
                stops,
                ..
            } => center.all_finite() && radius.is_finite() && stops.all_finite(),
            Self::Material(material) => {
                [
                    material.blur_radius,
                    material.saturation,
                    material.luminosity_opacity,
                    material.noise_opacity,
                ]
                .all_finite()
                    && material.tint.all_finite()
                    && material.fallback.all_finite()
            }
        }
    }
}

impl Finite for GradientStop {
    fn all_finite(&self) -> bool {
        self.offset.is_finite() && self.color.all_finite()
    }
}

impl Finite for Stroke {
    fn all_finite(&self) -> bool {
        match self {
            Self::None => true,
            Self::Uniform { width, color, .. } => width.is_finite() && color.all_finite(),
            Self::Complex(complex) => {
                [&complex.top, &complex.right, &complex.bottom, &complex.left]
                    .into_iter()
                    .all(|side| side.width.is_finite() && side.paint.all_finite())
            }
        }
    }
}

impl Finite for Corners {
    fn all_finite(&self) -> bool {
        match self.radius {
            CornerRadius::None | CornerRadius::Pill => true,
            CornerRadius::Uniform(r) => r.is_finite(),
            CornerRadius::PerCorner {
                top_left,
                top_right,
                bottom_right,
                bottom_left,
            } => [top_left, top_right, bottom_right, bottom_left].all_finite(),
            CornerRadius::Concentric { inset, min_radius } => [inset, min_radius].all_finite(),
        }
    }
}

impl Finite for ShadowLayer {
    fn all_finite(&self) -> bool {
        [self.offset_x, self.offset_y, self.blur, self.spread].all_finite()
            && self.color.all_finite()
    }
}

impl Finite for Transform {
    fn all_finite(&self) -> bool {
        self.scale.all_finite()
            && self.rotation_deg.is_finite()
            && self.translation.all_finite()
            && self.origin.all_finite()
    }
}

impl Finite for Edges {
    fn all_finite(&self) -> bool {
        [self.top, self.right, self.bottom, self.left].all_finite()
    }
}

impl Finite for FocusIndicator {
    fn all_finite(&self) -> bool {
        self.stroke.all_finite()
            && self.inner_stroke.all_finite()
            && self.offset.is_finite()
            && self.offset_sides.all_finite()
            && self.corners.all_finite()
            && self.transition.all_finite()
            && self.exit_transition.all_finite()
            && self.travel.all_finite()
    }
}

impl Finite for FocusTravel {
    fn all_finite(&self) -> bool {
        self.outer.is_finite() && self.inner.is_finite()
    }
}

impl Finite for Transition {
    fn all_finite(&self) -> bool {
        self.timing.all_finite()
    }
}

impl Finite for Timing {
    fn all_finite(&self) -> bool {
        match *self {
            Self::CubicBezier(x1, y1, x2, y2) => [x1, y1, x2, y2].all_finite(),
            Self::Spring {
                mass,
                stiffness,
                damping,
            } => [mass, stiffness, damping].all_finite(),
            Self::Linear
            | Self::Steps(_)
            | Self::SineInOut
            | Self::ExpoOut
            | Self::QuadInOut
            | Self::QuartOut => true,
        }
    }
}

impl Finite for PartProp {
    fn all_finite(&self) -> bool {
        match self {
            Self::Fill(paint) => paint.all_finite(),
            Self::Stroke(stroke) => stroke.all_finite(),
            Self::Corners(corners) => corners.all_finite(),
            Self::Shadows(shadows) => shadows.all_finite(),
            Self::Opacity(opacity) => opacity.is_finite(),
            Self::Transform(transform) => transform.all_finite(),
            Self::Padding(edges)
            | Self::PaddingSides(edges, _)
            | Self::Margin(edges)
            | Self::MarginSides(edges, _) => edges.all_finite(),
            Self::MinSize(size) | Self::MaxSize(size) => size.all_finite(),
            Self::Focus(focus) => focus.all_finite(),
            Self::Ripple(ripple) => ripple
                .as_ref()
                .is_none_or(|ripple| ripple.color.all_finite()),
            Self::Transition(transition) => transition.all_finite(),
            Self::Fades(fades) => fades
                .iter()
                .flat_map(|fades| fades.iter())
                .all(|fade| fade.transition.all_finite()),
            Self::Cursor(_) | Self::Clip(_) => true,
            Self::StrokeInset(inset) => inset.is_finite(),
        }
    }
}

impl Finite for TextProp {
    fn all_finite(&self) -> bool {
        match self {
            Self::Color(color) => color.all_finite(),
            Self::SizePx(value)
            | Self::LineHeight(value)
            | Self::LetterSpacing(value)
            | Self::CentreBaseline(value)
            | Self::LineGap(value) => value.is_finite(),
            Self::OpticalSize(size) => size.all_finite(),
            Self::Plate(plate) => plate.all_finite(),
            Self::Decoration(decoration) => {
                decoration.color.all_finite() && decoration.thickness.all_finite()
            }
            Self::Family(_)
            | Self::Weight(_)
            | Self::Style(_)
            | Self::Width(_)
            | Self::BlendMode(_) => true,
        }
    }
}

impl Finite for IconProp {
    fn all_finite(&self) -> bool {
        match self {
            Self::Size(value) | Self::Opacity(value) => value.is_finite(),
            Self::Color(color) => color.all_finite(),
            Self::StrokeWidth(width) => width.all_finite(),
            Self::Plate(plate) => plate.all_finite(),
            Self::Fades(fades) => fades
                .iter()
                .flat_map(|fades| fades.iter())
                .all(|fade| fade.transition.all_finite()),
            Self::Weight(_) | Self::RenderingMode(_) | Self::BlendMode(_) => true,
        }
    }
}

/// `value` written into `slot` where stated and finite.
fn set<T: Copy + Finite>(slot: &mut T, value: Option<T>) {
    if let Some(value) = value.filter(Finite::all_finite) {
        *slot = value;
    }
}

/// `value` written into the optional `slot` where stated and finite.
fn set_some<T: Copy + Finite>(slot: &mut Option<T>, value: Option<T>) {
    if let Some(value) = value.filter(Finite::all_finite) {
        *slot = Some(value);
    }
}

impl SurfacePatch {
    fn apply_to(&self, roles: &mut SurfaceColors) {
        set_some(&mut roles.background, self.background);
        set_some(&mut roles.foreground, self.foreground);
        set_some(&mut roles.foreground_muted, self.foreground_muted);
        set_some(&mut roles.border, self.border);
        set_some(&mut roles.divider, self.divider);
    }
}

impl SelectionPatch {
    fn apply_to(&self, roles: &mut SelectionColors) {
        set(&mut roles.background, self.background);
        set(&mut roles.foreground, self.foreground);
        set_some(&mut roles.unfocused_background, self.unfocused_background);
        set_some(&mut roles.unfocused_foreground, self.unfocused_foreground);
    }
}

impl AccentPatch {
    fn apply_to(&self, roles: &mut AccentColors) {
        set(&mut roles.fill, self.fill);
        set(&mut roles.foreground, self.foreground);
        set_some(&mut roles.standalone, self.standalone);
    }
}

impl StatusPatch {
    /// The roles it states written, the status taking the origin `Custom`
    /// where it writes any.
    fn apply_to(&self, roles: &mut StatusColors) {
        let writes = [self.fill, self.foreground, self.standalone]
            .into_iter()
            .flatten()
            .any(|color| color.all_finite());
        if !writes {
            return;
        }
        set(&mut roles.fill, self.fill);
        set(&mut roles.foreground, self.foreground);
        set_some(&mut roles.standalone, self.standalone);
        roles.origin = RoleOrigin::Custom;
    }
}

impl ColorPatch {
    /// The roles it states written; nothing derived from them changes.
    fn apply_to(&self, roles: &mut ColorRoles) {
        self.window.apply_to(&mut roles.window);
        self.view.apply_to(&mut roles.view);
        self.header.apply_to(&mut roles.header);
        self.sidebar.apply_to(&mut roles.sidebar);
        self.card.apply_to(&mut roles.card);
        self.dialog.apply_to(&mut roles.dialog);
        self.popover.apply_to(&mut roles.popover);
        self.tooltip.apply_to(&mut roles.tooltip);
        self.osd.apply_to(&mut roles.osd);
        self.selection.apply_to(&mut roles.selection);
        self.text_selection.apply_to(&mut roles.text_selection);
        set_some(&mut roles.find_highlight, self.find_highlight);
        set_some(&mut roles.scrim, self.scrim);
        set_some(&mut roles.spelling_error, self.spelling_error);
        self.accent.apply_to(&mut roles.accent);
        set(&mut roles.focus_ring, self.focus_ring);
        set(&mut roles.caret, self.caret);
        set(&mut roles.link, self.link);
        set_some(&mut roles.link_visited, self.link_visited);
        set(&mut roles.disabled_text, self.disabled_text);
        set(&mut roles.shadow, self.shadow);
        set(&mut roles.disabled_opacity, self.disabled_opacity);
        self.error.apply_to(&mut roles.error);
        self.warning.apply_to(&mut roles.warning);
        self.success.apply_to(&mut roles.success);
        self.info.apply_to(&mut roles.info);
    }
}

/// What one patch's walk over every part changes: the font families it
/// replaces, each as (the family it replaces, the new one), and the scales.
struct Rescale {
    ui: Option<(Arc<str>, Arc<str>)>,
    mono: Option<(Arc<str>, Arc<str>)>,
    corner: Option<f32>,
    spacing: Option<f32>,
}

impl Rescale {
    /// The walk of `patch` over a theme of `typography`: the UI family it
    /// replaces is the body's, the monospace one the monospace slot's; each
    /// scale clamped again as the setters clamp it (the fields are public);
    /// `None` where the patch states no family and no scale.
    fn new(patch: &ThemePatch, typography: &Typography) -> Option<Self> {
        let rescale = Self {
            ui: patch
                .font_family
                .clone()
                .map(|new| (typography.body.family.clone(), new)),
            mono: patch
                .monospace_family
                .clone()
                .map(|new| (typography.monospace.family.clone(), new)),
            corner: patch.corner_scale.map(clamped_scale),
            spacing: patch.spacing_scale.map(clamped_scale),
        };
        let changes = rescale.ui.is_some()
            || rescale.mono.is_some()
            || rescale.corner.is_some()
            || rescale.spacing.is_some();
        changes.then_some(rescale)
    }

    /// The new family of a text whose family is `family`: the UI family's
    /// replacement where it is the replaced UI family, else the monospace
    /// one's where it is the replaced monospace family.
    fn family(&self, family: &str) -> Option<&Arc<str>> {
        [&self.ui, &self.mono]
            .into_iter()
            .flatten()
            .find(|(old, _)| **old == *family)
            .map(|(_, new)| new)
    }

    /// Whether the walk gives a text in `family` another family.
    fn replaces(&self, family: &Arc<str>) -> bool {
        self.family(family).is_some_and(|new| new != family)
    }

    /// Whether the walk gives a text that states no family, drawn in the
    /// body's, another family.
    fn replaces_unstated(&self) -> bool {
        self.ui.as_ref().is_some_and(|(old, new)| old != new)
    }

    fn corners(&self, corners: &mut Corners) {
        let Some(k) = self.corner else {
            return;
        };
        corners.radius = match corners.radius {
            CornerRadius::Uniform(r) => CornerRadius::Uniform(scaled(r, k)),
            CornerRadius::PerCorner {
                top_left,
                top_right,
                bottom_right,
                bottom_left,
            } => CornerRadius::PerCorner {
                top_left: scaled(top_left, k),
                top_right: scaled(top_right, k),
                bottom_right: scaled(bottom_right, k),
                bottom_left: scaled(bottom_left, k),
            },
            CornerRadius::Concentric { inset, min_radius } => CornerRadius::Concentric {
                inset,
                min_radius: scaled(min_radius, k),
            },
            other => other,
        };
    }

    /// A padding or a margin: each side scaled but a negative one, which
    /// stands for a line's width and lines are not scaled (KDE spec §2).
    fn padding(&self, edges: &mut Edges) {
        let Some(k) = self.spacing else {
            return;
        };
        let side = |value: f32| if value < 0.0 { value } else { scaled(value, k) };
        *edges = Edges::new(
            side(edges.top),
            side(edges.right),
            side(edges.bottom),
            side(edges.left),
        );
    }

    fn optional_padding(&self, edges: &mut Option<Edges>) {
        if let Some(edges) = edges {
            self.padding(edges);
        }
    }

    fn gap(&self, gap: &mut f32) {
        if let Some(k) = self.spacing {
            *gap = scaled(*gap, k);
        }
    }

    fn optional_gap(&self, gap: &mut Option<f32>) {
        if let Some(gap) = gap {
            self.gap(gap);
        }
    }

    /// `rules` with its base and every property rescaled, where this walk
    /// changes anything of its kind, after the properties that belong to a
    /// face the walk replaces are taken out.
    fn rules<T: Rescaled, M: Clone>(&self, rules: &mut RuleSet<T, T::Prop, M>) {
        if T::touched(self) {
            let replaced = T::replaces_a_stated_family(self, rules.props());
            rules.retain(|base, own, prop| T::kept(self, replaced, base, own, prop));
            rules.edit(
                |base| base.rescale(self),
                |prop| T::rescale_prop(prop, self),
            );
        }
    }

    fn style<T: Rescaled>(&self, style: &mut T) {
        style.rescale(self);
    }

    /// A framed view's container rescaled but its padding: the frame's blank
    /// pixel inside its line, part of the frame's width, and lines are not
    /// scaled (KDE spec §2).
    fn frame<M>(&self, rules: &mut RuleSet<PartStyle, PartProp, M>) {
        rules.edit(
            |base| {
                self.corners(&mut base.corners);
                self.padding(&mut base.margin);
            },
            |prop| match prop {
                PartProp::Padding(_) | PartProp::PaddingSides(..) => {}
                prop => PartStyle::rescale_prop(prop, self),
            },
        );
    }

    /// The walk over the whole theme: the typography slots (the body and the
    /// monospace slot take their own new family and never the other's, even
    /// where the UI and the monospace family are one), the layout's radii and
    /// gaps, the widgets' parts, `*_gap` metrics and the separator's margin,
    /// and the window chrome. A text field's placeholder that states no
    /// family is taken as drawn in the body's, as any other text; where it
    /// is drawn in its text's other family, the step after the patch's rules
    /// takes its offsets away as that family changes
    /// ([`ResolvedTheme::apply_patch`], step 4).
    fn theme(&self, theme: &mut ResolvedTheme) {
        let typography = &mut theme.typography;
        for slot in [
            &mut typography.display,
            &mut typography.title1,
            &mut typography.title2,
            &mut typography.title3,
            &mut typography.title4,
            &mut typography.headline,
            &mut typography.callout,
            &mut typography.subheadline,
            &mut typography.caption,
        ]
        .into_iter()
        .flatten()
        {
            self.style(slot);
        }
        for (slot, family) in [
            (&mut typography.body, &self.ui),
            (&mut typography.monospace, &self.mono),
        ] {
            if let Some((_, new)) = family {
                if *new != slot.family {
                    slot.centre_baseline = None;
                    slot.line_gap = None;
                }
                slot.family = new.clone();
                slot.stated |= TextStated::FAMILY;
            }
        }

        let layout = &mut theme.layout;
        if let Some(k) = self.corner {
            layout.corner_radius = scaled(layout.corner_radius, k);
            layout.corner_radius_lg = scaled(layout.corner_radius_lg, k);
        }
        for gap in [
            &mut layout.widget_gap,
            &mut layout.container_margin,
            &mut layout.window_margin,
            &mut layout.section_gap,
        ] {
            self.optional_gap(gap);
        }

        macro_rules! rescale_each {
            ($($widget:ident)*) => {
                $( theme.$widget.rescale(self); )*
            };
        }
        let list_container = theme.list.container.clone();
        // Its padding holds its frame's lines, and lines are not scaled (KDE spec §2).
        let year_popup_padding = theme.calendar.year_popup.padding;
        for_each_widget!(rescale_each);
        theme.list.container = list_container;
        self.frame(&mut theme.list.container);
        theme.calendar.year_popup.padding = year_popup_padding;
        self.gap(&mut theme.button.icon_text_gap);
        self.optional_gap(&mut theme.button.icon_inset);
        self.gap(&mut theme.checkbox.label_gap);
        self.gap(&mut theme.radio.label_gap);
        self.optional_gap(&mut theme.switch.label_gap);
        self.optional_gap(&mut theme.switch.thumb_inset);
        self.optional_gap(&mut theme.tab.item_gap);
        self.gap(&mut theme.menu.icon_text_gap);
        self.optional_gap(&mut theme.menu_bar.item_gap);
        self.optional_gap(&mut theme.status_bar.item_gap);
        self.optional_gap(&mut theme.menu.shortcut_gap);
        self.optional_gap(&mut theme.menu.trailing_padding_without_shortcuts);
        self.optional_gap(&mut theme.dialog.title_close_gap);
        self.optional_gap(&mut theme.sidebar.item_gap);
        self.optional_gap(&mut theme.toolbar.item_gap);
        self.optional_gap(&mut theme.expander.arrow_gap);
        self.gap(&mut theme.dialog.button_gap);
        self.optional_gap(&mut theme.dialog.button_stack_gap);
        self.optional_gap(&mut theme.dialog.button_stack_cancel_gap);
        self.optional_gap(&mut theme.separator.margin);
        self.optional_gap(&mut theme.message.icon_text_gap);
        self.optional_gap(&mut theme.badge.icon_text_gap);
        self.optional_gap(&mut theme.tag.remove_gap);
        if let Some(corners) = &mut theme.message.fill_corners {
            self.corners(corners);
        }
        self.optional_gap(&mut theme.list.icon_inset);
        self.optional_gap(&mut theme.list.icon_text_gap);
        self.optional_gap(&mut theme.list.icon_room);
        self.optional_gap(&mut theme.list.sort_arrow_gap);
        self.optional_gap(&mut theme.tree.arrow_gap);
        self.optional_gap(&mut theme.tree.arrow_icon_gap);
        self.optional_gap(&mut theme.sidebar.icon_inset);
        self.optional_gap(&mut theme.sidebar.icon_text_gap);
        self.optional_gap(&mut theme.sidebar.icon_room);
        self.optional_gap(&mut theme.sidebar.section_header_room_above);
        self.optional_gap(&mut theme.sidebar.section_header_inset);
        self.optional_padding(&mut theme.dialog.header_padding);
        self.optional_padding(&mut theme.dialog.footer_padding);
        self.optional_padding(&mut theme.group_box.title_padding);
        self.optional_padding(&mut theme.combo_box.row_padding);
        self.optional_padding(&mut theme.combo_box.first_row_padding);
        self.optional_gap(&mut theme.combo_box.item_icon_text_gap);
        self.optional_gap(&mut theme.combo_box.item_icon_room);
        if let Some(RowCheckPlacement::Leading { inset, room }) =
            &mut theme.combo_box.item_check_placement
        {
            self.gap(inset);
            self.gap(room);
        }
        self.optional_gap(&mut theme.dialog.window_margin);
        self.optional_padding(&mut theme.calendar.highlight_margin);
        self.optional_gap(&mut theme.rich_text.list_indent);
        self.optional_gap(&mut theme.rich_text.bullet_gap);
        self.optional_gap(&mut theme.rich_text.block_spacing);
        if let Some(column) = &mut theme.menu.check_column {
            column.iter_mut().for_each(|length| self.gap(length));
        }
        if let Some(column) = &mut theme.menu.arrow_column {
            column.iter_mut().for_each(|length| self.gap(length));
        }
        if let Some(rooms) = &mut theme.menu.width_columns {
            rooms.iter_mut().for_each(|length| self.gap(length));
        }
        self.optional_gap(&mut theme.menu.label_inset);
        if let Some(section) = &mut theme.menu.section {
            self.padding(&mut section.padding);
            self.gap(&mut section.gap);
        }

        let window = &mut theme.window;
        window.edit_parts(|part| self.style(part), |text| self.style(text));
        self.rules(&mut window.caption_button);
        self.rules(&mut window.caption_icon);
        self.optional_padding(&mut window.frame_borders);
    }
}

/// A style a patch's walk rescales, with the kind of property its rules
/// state.
trait Rescaled {
    /// The property kind.
    type Prop: Clone;

    /// Whether the walk changes anything of this kind.
    fn touched(rescale: &Rescale) -> bool;

    fn rescale(&mut self, rescale: &Rescale);

    fn rescale_prop(prop: &mut Self::Prop, rescale: &Rescale);

    /// Whether the walk replaces what one of `props`, the properties of a
    /// rule set's rules, states.
    fn replaces_a_stated_family(_rescale: &Rescale, _props: &[Self::Prop]) -> bool {
        false
    }

    /// Whether `prop`, a property of a rule of the properties `own` over the
    /// base `base`, stays after the walk; `replaced` is whether the walk
    /// replaces what a rule of the set states
    /// ([`replaces_a_stated_family`](Self::replaces_a_stated_family)).
    fn kept(
        _rescale: &Rescale,
        _replaced: bool,
        _base: &Self,
        _own: &[Self::Prop],
        _prop: &Self::Prop,
    ) -> bool {
        true
    }
}

impl Rescaled for PartStyle {
    type Prop = PartProp;

    fn touched(rescale: &Rescale) -> bool {
        rescale.corner.is_some() || rescale.spacing.is_some()
    }

    /// The corners, the padding and the margin; never a stroke, a width or a
    /// size.
    fn rescale(&mut self, rescale: &Rescale) {
        rescale.corners(&mut self.corners);
        rescale.padding(&mut self.padding);
        rescale.padding(&mut self.margin);
    }

    fn rescale_prop(prop: &mut PartProp, rescale: &Rescale) {
        match prop {
            PartProp::Corners(corners) => rescale.corners(corners),
            PartProp::Padding(edges) | PartProp::PaddingSides(edges, _) => rescale.padding(edges),
            PartProp::Margin(edges) | PartProp::MarginSides(edges, _) => rescale.padding(edges),
            _ => {}
        }
    }
}

impl Rescaled for TextStyle {
    type Prop = TextProp;

    fn touched(rescale: &Rescale) -> bool {
        rescale.ui.is_some() || rescale.mono.is_some()
    }

    /// The family, where it is stated and one the walk replaces. A text that
    /// states none is taken as drawn in the body's family, a text field's
    /// placeholder too (it is drawn in its text's, and where that is another,
    /// this clears more than it needs to): where the walk replaces that, the
    /// baseline offset and the line gap, which belong to the old face, are
    /// cleared.
    fn rescale(&mut self, rescale: &Rescale) {
        if !self.stated.contains(TextStated::FAMILY) {
            if rescale.replaces_unstated() {
                self.centre_baseline = None;
                self.line_gap = None;
            }
            return;
        }
        if let Some(new) = rescale.family(&self.family) {
            if *new != self.family {
                self.centre_baseline = None;
                self.line_gap = None;
            }
            self.family = new.clone();
        }
    }

    fn rescale_prop(prop: &mut TextProp, rescale: &Rescale) {
        if let TextProp::Family(family) = prop
            && let Some(new) = rescale.family(family)
        {
            *family = new.clone();
        }
    }

    /// Whether the walk replaces a family a rule of the set states.
    fn replaces_a_stated_family(rescale: &Rescale, props: &[TextProp]) -> bool {
        props
            .iter()
            .any(|prop| matches!(prop, TextProp::Family(family) if rescale.replaces(family)))
    }

    /// A rule's baseline offset and line gap go where the walk replaces the
    /// face they belong to: a rule that states its own family is drawn in it
    /// wherever it applies, so its go where the walk replaces that family;
    /// every other rule's where the walk replaces a family a rule of the set
    /// states (`replaced`), as such a rule is drawn in that family where both
    /// apply, else where it replaces the base's family, else the body's,
    /// which a text that states no family is taken as drawn in.
    fn kept(
        rescale: &Rescale,
        replaced: bool,
        base: &Self,
        own: &[TextProp],
        prop: &TextProp,
    ) -> bool {
        if !matches!(prop, TextProp::CentreBaseline(_) | TextProp::LineGap(_)) {
            return true;
        }
        let own_family = own.iter().rev().find_map(|prop| match prop {
            TextProp::Family(family) => Some(family),
            _ => None,
        });
        if let Some(family) = own_family {
            return !rescale.replaces(family);
        }
        if replaced {
            return false;
        }
        let replaced = if base.stated.contains(TextStated::FAMILY) {
            rescale.replaces(&base.family)
        } else {
            rescale.replaces_unstated()
        };
        !replaced
    }
}

impl Rescaled for IconStyle {
    type Prop = IconProp;

    fn touched(_rescale: &Rescale) -> bool {
        false
    }

    fn rescale(&mut self, _rescale: &Rescale) {}

    fn rescale_prop(_prop: &mut IconProp, _rescale: &Rescale) {}
}

/// A widget whose parts a patch's walk rescales.
trait RescaledWidget {
    fn rescale(&mut self, rescale: &Rescale);
}

impl ResolvedTheme {
    /// Apply `patch` onto this resolved theme, in the same way
    /// [`Theme::with_patch`](super::Theme::with_patch) does (useful inside a
    /// transform closure).
    ///
    /// Application order:
    /// 1. `color_overrides` (colour roles only; already-derived widget parts
    ///    keep their colours)
    /// 2. `font_family` / `monospace_family` replacements and `corner_scale` /
    ///    `spacing_scale` rescaling (stroke widths, `border_width`,
    ///    `border_opacity`, and `min_size` are never rescaled)
    /// 3. `widget_rules` (appended after the preset's rules), static widget
    ///    part patches, and direct widget metrics
    /// 4. the lengths the preset derived from a text's font, where the patch
    ///    changed that text at rest: one derived from the text line (an
    ///    editable combo box's height, a tab's padding above and below its
    ///    label) derived again from the patched line (the tab's taken away
    ///    where that line leaves no room above it), and one derived from
    ///    the face's own metrics (that tab padding, which also takes the
    ///    tab's height from the face, a text field's `text_box_height`, a
    ///    calendar's `cell_min_height`) taken away, unstated, where the patch
    ///    changes the face's family, size, weight, slant or width, as a
    ///    text's `centre_baseline` is; a length the patch states itself stays
    ///    as it states it. A text field's placeholder is drawn in the text's
    ///    face but for the parts of it the placeholder states: where the
    ///    patch changes what the field's text states of its face, at rest or
    ///    in any rule, every `centre_baseline` and `line_gap` the placeholder
    ///    had is taken away; those the patch's own rules state stay. Of the
    ///    lengths an earlier patch stated, a later one that changes the face
    ///    takes a text field's `text_box_height` away and keeps an editable
    ///    combo box's height, a calendar's `cell_min_height` and a tab's
    ///    padding. A list's `selected_edge_fills`, read under a table's
    ///    view, row and highlight fills, are taken away where a list rule of
    ///    the patch states one of those fills and the patch states no edge
    ///    fills of its own; a rule that names a variant other than a table
    ///    keeps them, and so does a row's or the highlight's fill in a rule
    ///    that requires a state
    ///    [`ListWidget::selected_edge_fill`] gives `None` for. A busy progress
    ///    bar's `indeterminate_motion` is taken away, unstated, where one of its
    ///    segments ends after the `indeterminate_period_ms` the bar has after
    ///    the patch: [`ThemePatch::validate`] refuses such a pair where one
    ///    patch states both, and sees no other
    /// 5. `custom_colors` and `custom_metrics`
    ///
    /// Because scales run before widget rules, a patch's scales do not rescale
    /// the rules it appends.
    ///
    /// This method does not return validation errors ([`ThemePatch::validate`]
    /// is the strict check): non-finite values are ignored, scales are clamped
    /// to their valid bounds, and scaled results stay finite.
    pub fn apply_patch(&mut self, patch: &ThemePatch) {
        let sources = font_derived::FontSources::of(self);
        patch.color_overrides.apply_to(&mut self.colors);
        if let Some(rescale) = Rescale::new(patch, &self.typography) {
            rescale.theme(self);
        }
        if let Some(decoration) = patch.composition_underline.filter(Finite::all_finite) {
            self.typography.composition_underline = Some(decoration);
        }
        if let Some(mode) = patch.mnemonic_underline {
            self.typography.mnemonic_underline = Some(mode);
        }
        if let Some(metrics) = patch.text_metrics {
            self.typography.text_metrics = Some(metrics);
        }
        if let Some(line) = patch.mnemonic_line {
            self.typography.mnemonic_line = Some(line);
        }
        if let Some(ms) = patch.mnemonic_delay_ms {
            self.typography.mnemonic_delay_ms = Some(ms);
        }
        patch.layout.apply_to(&mut self.layout);
        patch.timings.apply_to(&mut self.timings);
        patch.caret.apply_to(&mut self.caret);
        patch.window.apply_to(&mut self.window);
        patch.marks.apply_to(&mut self.marks);
        patch.widget_rules.apply_to(self);
        sources.follow(self, patch);
        follow_edge_fills(&mut self.list, &patch.widget_rules.list);
        follow_cycle(&mut self.progress_bar);
        self.state_required(patch);
        self.custom_colors.extend(
            patch
                .custom_colors
                .iter()
                .filter(|(_, color)| color.all_finite())
                .map(|(key, color)| (key.clone(), *color)),
        );
        self.custom_metrics.extend(
            patch
                .custom_metrics
                .iter()
                .filter(|(_, value)| value.is_finite())
                .map(|(key, value)| (key.clone(), *value)),
        );
    }
}

/// `list`, which `patch` has been applied to, its
/// [`selected_edge_fills`](ListWidget::selected_edge_fills) taken away where
/// a rule of `patch` states a fill they may be drawn over and `patch` states
/// none of its own: the view's fill, or a row's or the highlight's under no
/// state of a row that [`ListWidget::selected_edge_fill`] gives `None` for,
/// in a rule that names no variant other than a table.
fn follow_edge_fills(list: &mut ListWidget, patch: &ListPatch) {
    let states_fill = |part: &PartPatch| part.fill.as_ref().is_some_and(Finite::all_finite);
    let stated = patch
        .selected_edge_fills
        .as_ref()
        .is_some_and(|fills| fills.all_finite());
    let reaches = patch.rules.iter().any(|rule| {
        let selector = &rule.selector;
        let in_table = selector
            .matcher
            .variant
            .is_none_or(|variant| variant == ListVariant::Table);
        let row_read = !selector
            .required_states
            .intersects(ListWidget::EDGE_FILL_UNREAD);
        in_table
            && (states_fill(&rule.container)
                || (row_read && (states_fill(&rule.row) || states_fill(&rule.highlight))))
    });
    if reaches && !stated {
        list.selected_edge_fills = None;
    }
}

/// `bar`, which a patch has been applied to, its
/// [`indeterminate_motion`](ProgressBarWidget::indeterminate_motion) taken
/// away where one of its segments ends after the cycle it now has: the period
/// and the segments may come from two patches, or from the preset and a patch,
/// each valid alone.
fn follow_cycle(bar: &mut ProgressBarWidget) {
    if let (Some(motion), Some(period_ms)) =
        (&bar.indeterminate_motion, bar.indeterminate_period_ms)
        && check::indeterminate_cycle("progress_bar.indeterminate_motion", motion, period_ms)
            .is_err()
    {
        bar.indeterminate_motion = None;
    }
}

impl ResolvedTheme {
    /// The [`RequiredValue`]s `patch` sets, finite, taken out of the
    /// unstated set: set, they are stated, also at the default.
    fn state_required(&mut self, patch: &ThemePatch) {
        let spinner = &patch.widget_rules.spinner;
        let colors = &patch.color_overrides;
        let stated = [
            (
                RequiredValue::SpinnerStrokeWidth,
                spinner.stroke_width.is_some_and(f32::is_finite),
            ),
            (
                RequiredValue::SpinnerMinDiameter,
                spinner.min_diameter.is_some_and(f32::is_finite),
            ),
            (
                RequiredValue::StatusForeground(StatusKind::Error),
                colors.error.foreground.is_some_and(|c| c.all_finite()),
            ),
            (
                RequiredValue::StatusForeground(StatusKind::Warning),
                colors.warning.foreground.is_some_and(|c| c.all_finite()),
            ),
            (
                RequiredValue::StatusForeground(StatusKind::Success),
                colors.success.foreground.is_some_and(|c| c.all_finite()),
            ),
            (
                RequiredValue::StatusForeground(StatusKind::Information),
                colors.info.foreground.is_some_and(|c| c.all_finite()),
            ),
            (
                RequiredValue::ShadowColor,
                colors.shadow.is_some_and(|c| c.all_finite()),
            ),
        ];
        for (value, set) in stated {
            if set {
                self.unstated.remove(value);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// ThemePatch
// ---------------------------------------------------------------------------

/// Sparse overrides layered over a resolved theme.
///
/// Applied by [`Theme::with_patch`](super::Theme::with_patch) after the preset
/// builder and before transforms, or directly via
/// [`ResolvedTheme::apply_patch`]. Within a patch, colour overrides apply
/// first, then font families and corner/spacing scales, then widget rules and
/// metrics, and finally custom tokens — so a patch's scales do not rescale the
/// widget rules it appends.
///
/// `with_patch` skips non-finite values silently so resolution never emits
/// `NaN`. Call [`validate`](Self::validate) (or `ThemePatch::from_toml` with
/// the `toml` feature) for strict validation. Appended rules share the target
/// widget's exclusive state groups: for a rule that should apply only when
/// enabled, add `.not_states(WidgetState::DISABLED)`.
///
/// ```rust
/// use native_theme::{ButtonRule, ButtonVariant, Color, Paint, PartPatch, ThemePatch, WidgetState};
///
/// let orange = Color::from_srgb8(0xff, 0x66, 0x00, 0xff);
/// let patch = ThemePatch::new().button(
///     ButtonRule::new()
///         .variant(ButtonVariant::Primary)
///         .states(WidgetState::HOVER)
///         .body(PartPatch::new().fill(Paint::Solid(orange))),
/// );
/// assert!(patch.validate().is_ok());
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(from = "PatchFile", into = "PatchFile")
)]
#[non_exhaustive]
pub struct ThemePatch {
    /// The factor of every concrete corner radius.
    pub corner_scale: Option<f32>,
    /// The factor of the spacing: the global gaps, every part's padding and
    /// margin, and the widgets' `*_gap` metrics; not a negative padding or
    /// margin, nor a list container's padding, which stand for a line's
    /// width.
    pub spacing_scale: Option<f32>,
    /// The UI font family, replacing the resolved one wherever it stands.
    pub font_family: Option<Arc<str>>,
    /// The monospace font family, replacing the resolved one wherever it
    /// stands.
    pub monospace_family: Option<Arc<str>>,
    /// The underline of text being composed by an input method, replacing
    /// the resolved one.
    pub composition_underline: Option<TextDecoration>,
    /// When the line under a label's mnemonic shows, replacing the resolved
    /// mode.
    pub mnemonic_underline: Option<MnemonicUnderline>,
    /// How a text's width is measured for a control's size, replacing the
    /// resolved rule.
    pub text_metrics: Option<TextMetrics>,
    /// Where and how thick a mnemonic's line is drawn, replacing the
    /// resolved rule.
    pub mnemonic_line: Option<MnemonicLinePlacement>,
    /// How long Alt is held before the mnemonics' lines show, in
    /// milliseconds, replacing the resolved time.
    pub mnemonic_delay_ms: Option<u32>,
    /// The colour roles it replaces.
    pub color_overrides: ColorPatch,
    /// The layout's scrolling behaviour it states.
    pub layout: LayoutPatch,
    /// The timings it states.
    pub timings: TimingsPatch,
    /// The caret's fade it states.
    pub caret: CaretPatch,
    /// What it states of the window: the title's place and the opacity of the
    /// application's content in an inactive window's title bar.
    pub window: WindowPatch,
    /// The mark shapes it replaces.
    pub marks: MarksPatch,
    /// Per widget: the rules appended to a ruled widget's parts, the
    /// unconditional patches of a static widget's parts, and the direct
    /// metrics.
    pub widget_rules: WidgetPatchMap,
    /// The application's own colour tokens, merged into the resolved
    /// theme's.
    pub custom_colors: BTreeMap<String, Color>,
    /// The application's own metric tokens, merged into the resolved theme's.
    pub custom_metrics: BTreeMap<String, f32>,
}

/// A theme patch as a TOML file lays it out (spec §7): `[metrics]`,
/// `[typography]`, `[colors]`, `[layout]`, `[timings]`, `[caret]`,
/// `[window]`, `[marks]`, `[widgets]`, `[custom_colors]` and
/// `[custom_metrics]`, each may be left out.
#[cfg(feature = "serde")]
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct PatchFile {
    #[serde(skip_serializing_if = "crate::serial::is_default")]
    pub(crate) metrics: MetricsSection,
    #[serde(skip_serializing_if = "crate::serial::is_default")]
    pub(crate) typography: TypographySection,
    #[serde(skip_serializing_if = "crate::serial::is_default")]
    pub(crate) colors: ColorPatch,
    #[serde(skip_serializing_if = "crate::serial::is_default")]
    pub(crate) layout: LayoutPatch,
    #[serde(skip_serializing_if = "crate::serial::is_default")]
    pub(crate) timings: TimingsPatch,
    #[serde(skip_serializing_if = "crate::serial::is_default")]
    pub(crate) caret: CaretPatch,
    #[serde(skip_serializing_if = "crate::serial::is_default")]
    pub(crate) window: WindowPatch,
    #[serde(skip_serializing_if = "crate::serial::is_default")]
    pub(crate) marks: MarksPatch,
    #[serde(skip_serializing_if = "crate::serial::is_default")]
    pub(crate) widgets: WidgetPatchMap,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) custom_colors: BTreeMap<String, Color>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) custom_metrics: BTreeMap<String, f32>,
}

/// The `[metrics]` section.
#[cfg(feature = "serde")]
#[derive(Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct MetricsSection {
    #[serde(skip_serializing_if = "Option::is_none")]
    corner_scale: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    spacing_scale: Option<f32>,
}

/// The `[typography]` section.
#[cfg(feature = "serde")]
#[derive(Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct TypographySection {
    #[serde(skip_serializing_if = "Option::is_none")]
    font_family: Option<Arc<str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    monospace_family: Option<Arc<str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    composition_underline: Option<TextDecoration>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mnemonic_underline: Option<MnemonicUnderline>,
    #[serde(skip_serializing_if = "Option::is_none")]
    text_metrics: Option<TextMetrics>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mnemonic_line: Option<MnemonicLinePlacement>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mnemonic_delay_ms: Option<u32>,
}

#[cfg(feature = "serde")]
impl From<PatchFile> for ThemePatch {
    fn from(file: PatchFile) -> Self {
        Self {
            corner_scale: file.metrics.corner_scale,
            spacing_scale: file.metrics.spacing_scale,
            font_family: file.typography.font_family,
            monospace_family: file.typography.monospace_family,
            composition_underline: file.typography.composition_underline,
            mnemonic_underline: file.typography.mnemonic_underline,
            text_metrics: file.typography.text_metrics,
            mnemonic_line: file.typography.mnemonic_line,
            mnemonic_delay_ms: file.typography.mnemonic_delay_ms,
            color_overrides: file.colors,
            layout: file.layout,
            timings: file.timings,
            caret: file.caret,
            window: file.window,
            marks: file.marks,
            widget_rules: file.widgets,
            custom_colors: file.custom_colors,
            custom_metrics: file.custom_metrics,
        }
    }
}

#[cfg(feature = "serde")]
impl From<ThemePatch> for PatchFile {
    fn from(patch: ThemePatch) -> Self {
        Self {
            metrics: MetricsSection {
                corner_scale: patch.corner_scale,
                spacing_scale: patch.spacing_scale,
            },
            typography: TypographySection {
                font_family: patch.font_family,
                monospace_family: patch.monospace_family,
                composition_underline: patch.composition_underline,
                mnemonic_underline: patch.mnemonic_underline,
                text_metrics: patch.text_metrics,
                mnemonic_line: patch.mnemonic_line,
                mnemonic_delay_ms: patch.mnemonic_delay_ms,
            },
            colors: patch.color_overrides,
            layout: patch.layout,
            timings: patch.timings,
            caret: patch.caret,
            window: patch.window,
            marks: patch.marks,
            widgets: patch.widget_rules,
            custom_colors: patch.custom_colors,
            custom_metrics: patch.custom_metrics,
        }
    }
}

/// A scale as the setters take it: clamped to the finite values `>= 0.0`
/// (`-0.0` taken as `0.0`), and `1.0` (no change) where it is not a number.
fn clamped_scale(scale: f32) -> f32 {
    if scale.is_nan() {
        1.0
    } else if scale <= 0.0 {
        0.0
    } else {
        scale.min(f32::MAX)
    }
}

/// `value` scaled by `k`, kept finite: clamped to `±f32::MAX`.
fn scaled(value: f32, k: f32) -> f32 {
    (value * k).clamp(-f32::MAX, f32::MAX)
}

/// One shortcut per ruled widget: `ThemePatch::new().button(rule)` appends
/// `rule` to the button's rules.
macro_rules! rule_shortcuts {
    ($( $widget:ident : $Rule:ident ),* $(,)?) => {
        impl ThemePatch {
            $(
                #[doc = concat!("This patch with `rule` appended to the rules of `", stringify!($widget), "`.")]
                #[must_use]
                pub fn $widget(mut self, rule: $Rule) -> Self {
                    self.widget_rules.$widget.rules.push(rule);
                    self
                }
            )*
        }
    };
}

rule_shortcuts! {
    button: ButtonRule,
    input: InputRule,
    text_area: InputRule,
    checkbox: CheckboxRule,
    radio: RadioRule,
    switch: SwitchRule,
    slider: SliderRule,
    progress_bar: ProgressBarRule,
    scrollbar: ScrollbarRule,
    tab: TabRule,
    menu: MenuRule,
    menu_bar: MenuBarRule,
    list: ListRule,
    tree: TreeRule,
    sidebar: SidebarRule,
    toolbar: ToolbarRule,
    combo_box: ComboBoxRule,
    segmented_control: SegmentedControlRule,
    expander: ExpanderRule,
    card: CardRule,
    splitter: SplitterRule,
    link: LinkRule,
    group_box: GroupBoxRule,
    message: MessageRule,
    tag: TagRule,
    badge: BadgeRule,
    breadcrumb: BreadcrumbRule,
    calendar: CalendarRule,
}

impl ThemePatch {
    /// The patch that states nothing.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// This patch with the corner radii scaled by `scale`, clamped to the
    /// finite values `>= 0.0` (`1.0` where it is not a number).
    #[must_use]
    pub fn corner_scale(mut self, scale: f32) -> Self {
        self.corner_scale = Some(clamped_scale(scale));
        self
    }

    /// This patch with the spacing scaled by `scale`, clamped to the finite
    /// values `>= 0.0` (`1.0` where it is not a number).
    #[must_use]
    pub fn spacing_scale(mut self, scale: f32) -> Self {
        self.spacing_scale = Some(clamped_scale(scale));
        self
    }

    /// This patch with the UI font family `family`.
    #[must_use]
    pub fn font_family(mut self, family: impl Into<Arc<str>>) -> Self {
        self.font_family = Some(family.into());
        self
    }

    /// This patch with the monospace font family `family`.
    #[must_use]
    pub fn monospace_family(mut self, family: impl Into<Arc<str>>) -> Self {
        self.monospace_family = Some(family.into());
        self
    }

    /// This patch with the underline of text being composed `decoration`.
    #[must_use]
    pub fn composition_underline(mut self, decoration: TextDecoration) -> Self {
        self.composition_underline = Some(decoration);
        self
    }

    /// This patch with the mnemonics' line shown in the mode `mode`.
    #[must_use]
    pub fn mnemonic_underline(mut self, mode: MnemonicUnderline) -> Self {
        self.mnemonic_underline = Some(mode);
        self
    }

    /// This patch with a text's width measured for a control's size by
    /// `metrics`.
    #[must_use]
    pub fn text_metrics(mut self, metrics: TextMetrics) -> Self {
        self.text_metrics = Some(metrics);
        self
    }

    /// This patch with a mnemonic's line drawn by `line`.
    #[must_use]
    pub fn mnemonic_line(mut self, line: MnemonicLinePlacement) -> Self {
        self.mnemonic_line = Some(line);
        self
    }

    /// This patch with the mnemonics' lines shown once Alt has been held for
    /// `ms` milliseconds.
    #[must_use]
    pub fn mnemonic_delay_ms(mut self, ms: u32) -> Self {
        self.mnemonic_delay_ms = Some(ms);
        self
    }

    /// This patch with its colour overrides replaced.
    #[must_use]
    pub fn color_overrides(mut self, colors: ColorPatch) -> Self {
        self.color_overrides = colors;
        self
    }

    /// This patch with its layout patch replaced.
    #[must_use]
    pub fn layout(mut self, layout: LayoutPatch) -> Self {
        self.layout = layout;
        self
    }

    /// This patch with its timings patch replaced.
    #[must_use]
    pub fn timings(mut self, timings: TimingsPatch) -> Self {
        self.timings = timings;
        self
    }

    /// This patch with its caret patch replaced.
    #[must_use]
    pub fn caret(mut self, caret: CaretPatch) -> Self {
        self.caret = caret;
        self
    }

    /// This patch with its window patch replaced.
    #[must_use]
    pub fn window(mut self, window: WindowPatch) -> Self {
        self.window = window;
        self
    }

    /// This patch with its marks patch replaced.
    #[must_use]
    pub fn marks(mut self, marks: MarksPatch) -> Self {
        self.marks = marks;
        self
    }

    /// This patch with its widget patches replaced: the whole map, the
    /// rules appended before through the shortcuts (`ThemePatch::button`
    /// and the others) included.
    #[must_use]
    pub fn widget_rules(mut self, widgets: WidgetPatchMap) -> Self {
        self.widget_rules = widgets;
        self
    }

    /// This patch with the custom colour `key` set to `color`.
    #[must_use]
    pub fn custom_color(mut self, key: impl Into<String>, color: Color) -> Self {
        self.custom_colors.insert(key.into(), color);
        self
    }

    /// This patch with the custom metric `key` set to `value`.
    #[must_use]
    pub fn custom_metric(mut self, key: impl Into<String>, value: f32) -> Self {
        self.custom_metrics.insert(key.into(), value);
        self
    }

    /// The strict check: every number finite, every size (a scale, a radius,
    /// a width, a blur, a padding, a gap, a font or icon size) `>= 0.0`, every
    /// opacity (a colour's alpha included) in `0.0..=1.0`, every timing a
    /// curve that can be drawn. The first value that fails is returned as [`Error::InvalidTheme`], its path as a TOML
    /// file would name it (`widgets.button.rules[0].body.opacity`).
    ///
    /// A static widget's entry holds no rule, so a state selector on a static
    /// widget cannot be written into a patch.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidTheme`] for the first invalid value.
    pub fn validate(&self) -> Result<(), Error> {
        if let Some(scale) = &self.corner_scale {
            check::size("metrics.corner_scale", scale)?;
        }
        if let Some(scale) = &self.spacing_scale {
            check::size("metrics.spacing_scale", scale)?;
        }
        if let Some(decoration) = &self.composition_underline {
            check::decoration("typography.composition_underline", decoration)?;
        }
        self.color_overrides.check("colors")?;
        if let Some(slide) = &self.timings.tab_slide {
            check::transition("timings.tab_slide", slide)?;
        }
        self.window.check("window")?;
        self.marks.check_shapes("marks")?;
        self.widget_rules.check("widgets")?;
        for (key, color) in &self.custom_colors {
            check::color(&format!("custom_colors.{key}"), color)?;
        }
        for (key, value) in &self.custom_metrics {
            check::finite(&format!("custom_metrics.{key}"), value)?;
        }
        Ok(())
    }
}

/// The checks of [`ThemePatch::validate`], each returning the
/// [`Error::InvalidTheme`] of the value at `path` where it fails.
pub(crate) mod check {
    use super::{
        ArcMotion, BevelFrame, Color, ColorSwatch, CornerRadius, Corners, DayStrike,
        DialogButtonRole, DialogButtonShares, DialogTextAlign, Edges, Error, FlagFade,
        FocusIndicator, GradientStop, IndeterminateMotion, MarkShape, MenuSection, Paint,
        PaintLayer, PanelSlide, PanelUnroll, ProgressStripes, RowCheckPlacement, SelectedEdgeFill,
        ShadowLayer, SidebarWidth, SpinnerDiameters, SpinnerSpokes, StepButtons, Stroke,
        TextDecoration, Timing, Transform, Transition,
    };
    use crate::style::{IconStated, PartStated};
    use std::sync::Arc;

    /// The check of one number, a side of [`edges`].
    pub(super) type Side = fn(&str, &f32) -> Result<(), Error>;

    fn invalid(path: &str, reason: &str) -> Error {
        Error::InvalidTheme {
            path: path.to_owned(),
            reason: reason.to_owned(),
        }
    }

    /// A value without a numeric check.
    pub(super) fn none<T>(_path: &str, _value: &T) -> Result<(), Error> {
        Ok(())
    }

    /// A finite number.
    pub(super) fn finite(path: &str, value: &f32) -> Result<(), Error> {
        if value.is_finite() {
            Ok(())
        } else {
            Err(invalid(path, "not a finite number"))
        }
    }

    /// A size: finite and `>= 0.0`.
    pub(super) fn size(path: &str, value: &f32) -> Result<(), Error> {
        finite(path, value)?;
        if *value >= 0.0 {
            Ok(())
        } else {
            Err(invalid(path, "negative"))
        }
    }

    /// A number above zero: a width or a count that 0 would leave nothing
    /// of.
    pub(super) fn positive<T: Copy + Into<f64>>(path: &str, value: &T) -> Result<(), Error> {
        let value: f64 = (*value).into();
        if !value.is_finite() {
            Err(invalid(path, "not a finite number"))
        } else if value > 0.0 {
            Ok(())
        } else {
            Err(invalid(path, "not above zero"))
        }
    }

    /// An opacity: finite and in `0.0..=1.0`.
    pub(super) fn unit(path: &str, value: &f32) -> Result<(), Error> {
        finite(path, value)?;
        if (0.0..=1.0).contains(value) {
            Ok(())
        } else {
            Err(invalid(path, "outside 0.0..=1.0"))
        }
    }

    /// A colour: finite channels, its alpha an opacity.
    pub(crate) fn color(path: &str, color: &Color) -> Result<(), Error> {
        finite(&format!("{path}.r"), &color.r)?;
        finite(&format!("{path}.g"), &color.g)?;
        finite(&format!("{path}.b"), &color.b)?;
        unit(&format!("{path}.a"), &color.a)
    }

    /// The colours of `fields` that are stated, each under `path`.
    pub(super) fn colors<const N: usize>(
        path: &str,
        fields: [(&str, &Option<Color>); N],
    ) -> Result<(), Error> {
        for (field, value) in fields {
            if let Some(color) = value {
                self::color(&format!("{path}.{field}"), color)?;
            }
        }
        Ok(())
    }

    pub(super) fn paint(path: &str, paint: &Paint) -> Result<(), Error> {
        match paint {
            Paint::None => Ok(()),
            Paint::Solid(color) => self::color(path, color),
            Paint::Complex(complex) => {
                for (index, layer) in complex.layers.iter().enumerate() {
                    paint_layer(&format!("{path}.layers[{index}]"), layer)?;
                }
                Ok(())
            }
        }
    }

    fn gradient_stops(path: &str, stops: &[GradientStop]) -> Result<(), Error> {
        for (index, stop) in stops.iter().enumerate() {
            finite(&format!("{path}.stops[{index}].offset"), &stop.offset)?;
            self::color(&format!("{path}.stops[{index}].color"), &stop.color)?;
        }
        Ok(())
    }

    fn paint_layer(path: &str, layer: &PaintLayer) -> Result<(), Error> {
        let at = |field: &str| format!("{path}.{field}");
        match layer {
            PaintLayer::Solid { color, .. } => self::color(&at("color"), color),
            PaintLayer::LinearGradient {
                angle_deg, stops, ..
            } => {
                finite(&at("angle_deg"), angle_deg)?;
                gradient_stops(path, stops)
            }
            PaintLayer::RadialGradient {
                center,
                radius,
                stops,
                ..
            } => {
                for value in center {
                    finite(&at("center"), value)?;
                }
                size(&at("radius"), radius)?;
                gradient_stops(path, stops)
            }
            PaintLayer::Material(material) => {
                size(&at("blur_radius"), &material.blur_radius)?;
                self::color(&at("tint"), &material.tint)?;
                finite(&at("saturation"), &material.saturation)?;
                unit(&at("luminosity_opacity"), &material.luminosity_opacity)?;
                unit(&at("noise_opacity"), &material.noise_opacity)?;
                self::color(&at("fallback"), &material.fallback)
            }
        }
    }

    pub(super) fn stroke(path: &str, stroke: &Stroke) -> Result<(), Error> {
        match stroke {
            Stroke::None => Ok(()),
            Stroke::Uniform { width, color, .. } => {
                size(&format!("{path}.width"), width)?;
                self::color(&format!("{path}.color"), color)
            }
            Stroke::Complex(complex) => {
                for (side, value) in [
                    ("top", &complex.top),
                    ("right", &complex.right),
                    ("bottom", &complex.bottom),
                    ("left", &complex.left),
                ] {
                    size(&format!("{path}.{side}.width"), &value.width)?;
                    paint(&format!("{path}.{side}.paint"), &value.paint)?;
                }
                Ok(())
            }
        }
    }

    pub(super) fn corners(path: &str, corners: &Corners) -> Result<(), Error> {
        let radius = format!("{path}.radius");
        match &corners.radius {
            CornerRadius::Uniform(r) => size(&radius, r),
            CornerRadius::PerCorner {
                top_left,
                top_right,
                bottom_right,
                bottom_left,
            } => {
                for r in [top_left, top_right, bottom_right, bottom_left] {
                    size(&radius, r)?;
                }
                Ok(())
            }
            CornerRadius::Concentric { inset, min_radius } => {
                finite(&format!("{radius}.inset"), inset)?;
                size(&format!("{radius}.min_radius"), min_radius)
            }
            _ => Ok(()),
        }
    }

    pub(super) fn shadow(path: &str, layer: &ShadowLayer) -> Result<(), Error> {
        finite(&format!("{path}.offset_x"), &layer.offset_x)?;
        finite(&format!("{path}.offset_y"), &layer.offset_y)?;
        size(&format!("{path}.blur"), &layer.blur)?;
        finite(&format!("{path}.spread"), &layer.spread)?;
        self::color(&format!("{path}.color"), &layer.color)
    }

    pub(super) fn transform(path: &str, transform: &Transform) -> Result<(), Error> {
        let [sx, sy] = &transform.scale;
        let [tx, ty] = &transform.translation;
        let [ox, oy] = &transform.origin;
        for (field, value) in [
            ("scale", sx),
            ("scale", sy),
            ("rotation_deg", &transform.rotation_deg),
            ("translation", tx),
            ("translation", ty),
            ("origin", ox),
            ("origin", oy),
        ] {
            finite(&format!("{path}.{field}"), value)?;
        }
        Ok(())
    }

    /// The four sides of `edges`, each checked by `side`.
    pub(super) fn edges(path: &str, edges: &Edges, side: Side) -> Result<(), Error> {
        side(&format!("{path}.top"), &edges.top)?;
        side(&format!("{path}.right"), &edges.right)?;
        side(&format!("{path}.bottom"), &edges.bottom)?;
        side(&format!("{path}.left"), &edges.left)
    }

    /// A padding: four sizes.
    pub(super) fn padding(path: &str, value: &Edges) -> Result<(), Error> {
        edges(path, value, size)
    }

    /// A group box's title's distances: sizes, but the one below it, which a
    /// title that reaches over its frame has negative.
    pub(super) fn title_padding(path: &str, value: &Edges) -> Result<(), Error> {
        finite(&format!("{path}.bottom"), &value.bottom)?;
        let bottom = value.bottom.max(0.0);
        padding(path, &Edges { bottom, ..*value })
    }

    /// Each number of `value` checked by `check`, its path `path[index]`.
    fn each(path: &str, value: &[f32], check: Side) -> Result<(), Error> {
        value
            .iter()
            .enumerate()
            .try_for_each(|(index, number)| check(&format!("{path}[{index}]"), number))
    }

    /// A fixed number of sizes.
    pub(super) fn sizes<const N: usize>(path: &str, value: &[f32; N]) -> Result<(), Error> {
        each(path, value, size)
    }

    /// A pair of finite numbers.
    pub(super) fn finites(path: &str, value: &[f32; 2]) -> Result<(), Error> {
        each(path, value, finite)
    }

    /// Sizes, each larger than the one before it.
    pub(super) fn ascending_sizes(path: &str, value: &Arc<[f32]>) -> Result<(), Error> {
        each(path, value, size)?;
        match value
            .iter()
            .zip(value.iter().enumerate().skip(1))
            .find(|(before, (_, size))| before >= size)
        {
            Some((_, (index, _))) => Err(invalid(
                &format!("{path}[{index}]"),
                "not larger than the size before it",
            )),
            None => Ok(()),
        }
    }

    /// Roles, each named once.
    pub(super) fn distinct_roles(path: &str, value: &Arc<[DialogButtonRole]>) -> Result<(), Error> {
        match value
            .iter()
            .enumerate()
            .find(|&(index, role)| value.iter().take(index).any(|before| before == role))
        {
            Some((index, _)) => Err(invalid(
                &format!("{path}[{index}]"),
                "a role named before it",
            )),
            None => Ok(()),
        }
    }

    /// A button row's shares: at least one where it names their number.
    pub(super) fn button_shares(path: &str, value: &DialogButtonShares) -> Result<(), Error> {
        match value {
            DialogButtonShares::EqualUpToNatural => Ok(()),
            DialogButtonShares::Equal { min_shares } => {
                positive(&format!("{path}.equal.min_shares"), min_shares)
            }
        }
    }

    /// Where a dialog's texts stand: at least one line where it counts them.
    pub(super) fn text_align(path: &str, value: &DialogTextAlign) -> Result<(), Error> {
        match value {
            DialogTextAlign::Start | DialogTextAlign::Center | DialogTextAlign::StartWithBody => {
                Ok(())
            }
            DialogTextAlign::StartWithContent { body_lines } => {
                positive(&format!("{path}.start_with_content.body_lines"), body_lines)
            }
        }
    }

    /// A number field's step buttons: the three numbers sizes, in either
    /// form.
    pub(super) fn step_buttons(path: &str, value: &StepButtons) -> Result<(), Error> {
        match value {
            StepButtons::Column {
                inset,
                width,
                height,
            } => {
                size(&format!("{path}.column.inset"), inset)?;
                size(&format!("{path}.column.width"), width)?;
                size(&format!("{path}.column.height"), height)
            }
            StepButtons::Row {
                inset,
                button_width,
                button_height,
            } => {
                size(&format!("{path}.row.inset"), inset)?;
                size(&format!("{path}.row.button_width"), button_width)?;
                size(&format!("{path}.row.button_height"), button_height)
            }
        }
    }

    /// The place of a row's check mark: a leading one's inset and room
    /// sizes.
    pub(super) fn check_placement(path: &str, value: &RowCheckPlacement) -> Result<(), Error> {
        match value {
            RowCheckPlacement::Leading { inset, room } => {
                size(&format!("{path}.leading.inset"), inset)?;
                size(&format!("{path}.leading.room"), room)
            }
            RowCheckPlacement::Trailing => Ok(()),
        }
    }

    /// A selected row's edge fills: each scale above 0, each cover at least
    /// 1/2 and below 1, each scale, edge and cover (to the hundredth
    /// [`ListWidget::selected_edge_fill`](crate::ListWidget::selected_edge_fill)
    /// matches) named once, each colour a colour.
    pub(super) fn edge_fills(path: &str, value: &Arc<[SelectedEdgeFill]>) -> Result<(), Error> {
        for (index, fill) in value.iter().enumerate() {
            let at = format!("{path}[{index}]");
            positive(&format!("{at}.scale"), &fill.scale)?;
            let cover = format!("{at}.cover");
            if !fill.cover.is_finite() {
                return Err(invalid(&cover, "not a finite share"));
            }
            if fill.cover < 0.5 {
                return Err(invalid(&cover, "below 1/2"));
            }
            if fill.cover >= 1.0 {
                return Err(invalid(&cover, "not below 1"));
            }
            if value.iter().take(index).any(|before| {
                before.scale == fill.scale
                    && before.edge == fill.edge
                    && crate::widgets::hundredths(before.cover)
                        == crate::widgets::hundredths(fill.cover)
            }) {
                return Err(invalid(&cover, "a scale, edge and cover named before it"));
            }
            self::color(&format!("{at}.focused"), &fill.focused)?;
            self::color(&format!("{at}.unfocused"), &fill.unfocused)?;
        }
        Ok(())
    }

    /// A progress bar's stripes: a width above zero, a colour, and the
    /// disabled bar's where stated.
    pub(super) fn stripes(path: &str, value: &ProgressStripes) -> Result<(), Error> {
        positive(&format!("{path}.width"), &value.width)?;
        self::color(&format!("{path}.color"), &value.color)?;
        match &value.disabled_color {
            Some(color) => self::color(&format!("{path}.disabled_color"), color),
            None => Ok(()),
        }
    }

    /// A raised frame: three colours, its lines' width above zero, its
    /// middle's a size.
    pub(super) fn bevel(path: &str, value: &BevelFrame) -> Result<(), Error> {
        self::color(&format!("{path}.light"), &value.light)?;
        self::color(&format!("{path}.mid"), &value.mid)?;
        self::color(&format!("{path}.dark"), &value.dark)?;
        positive(&format!("{path}.line_width"), &value.line_width)?;
        size(&format!("{path}.mid_width"), &value.mid_width)
    }

    /// The line over a day that cannot be chosen: a colour, and a width and a
    /// square's side above zero.
    pub(super) fn strike(path: &str, value: &DayStrike) -> Result<(), Error> {
        self::color(&format!("{path}.color"), &value.color)?;
        positive(&format!("{path}.width"), &value.width)?;
        positive(&format!("{path}.side_em"), &value.side_em)
    }

    /// A menu's heading: its padding, least height and gap, each a size.
    pub(super) fn section(path: &str, value: &MenuSection) -> Result<(), Error> {
        padding(&format!("{path}.padding"), &value.padding)?;
        size(&format!("{path}.min_height"), &value.min_height)?;
        size(&format!("{path}.gap"), &value.gap)
    }

    /// A colour combo box's swatch: its field inset finite, which may be
    /// negative, its row inset, radius, highlight margin and text inset
    /// sizes, its text's threshold in `0.0..=1.0`, its row limit above zero.
    pub(super) fn swatch(path: &str, value: &ColorSwatch) -> Result<(), Error> {
        edges(&format!("{path}.field_inset"), &value.field_inset, finite)?;
        size(&format!("{path}.row_inset"), &value.row_inset)?;
        size(&format!("{path}.radius"), &value.radius)?;
        padding(&format!("{path}.highlight_margin"), &value.highlight_margin)?;
        size(&format!("{path}.text_inset"), &value.text_inset)?;
        unit(&format!("{path}.dark_text_above"), &value.dark_text_above)?;
        positive(&format!("{path}.max_rows"), &value.max_rows)
    }

    /// A text decoration: its colour and thickness, where stated.
    pub(super) fn decoration(path: &str, value: &TextDecoration) -> Result<(), Error> {
        if let Some(color) = &value.color {
            self::color(&format!("{path}.color"), color)?;
        }
        if let Some(thickness) = &value.thickness {
            size(&format!("{path}.thickness"), thickness)?;
        }
        Ok(())
    }

    /// A mark's shape: finite points, the boxes' sizes and their corner
    /// radius sizes.
    pub(super) fn mark(path: &str, value: &MarkShape) -> Result<(), Error> {
        match value {
            MarkShape::Lines { lines, .. } => {
                for (index, line) in lines.iter().enumerate() {
                    for (point_index, point) in line.iter().enumerate() {
                        finites(&format!("{path}.lines[{index}][{point_index}]"), point)?;
                    }
                }
                Ok(())
            }
            MarkShape::Boxes {
                boxes,
                corner_radius,
            } => {
                for (index, [left, top, width, height]) in boxes.iter().enumerate() {
                    let at = |item: usize| format!("{path}.boxes[{index}][{item}]");
                    finite(&at(0), left)?;
                    finite(&at(1), top)?;
                    size(&at(2), width)?;
                    size(&at(3), height)?;
                }
                size(&format!("{path}.corner_radius"), corner_radius)
            }
        }
    }

    /// A `[width, height]` pair, each stated dimension a size.
    pub(super) fn dimensions(path: &str, value: &[Option<f32>; 2]) -> Result<(), Error> {
        for dimension in value.iter().flatten() {
            size(path, dimension)?;
        }
        Ok(())
    }

    pub(super) fn focus(path: &str, focus: &FocusIndicator) -> Result<(), Error> {
        stroke(&format!("{path}.stroke"), &focus.stroke)?;
        stroke(&format!("{path}.inner_stroke"), &focus.inner_stroke)?;
        finite(&format!("{path}.offset"), &focus.offset)?;
        if let Some(sides) = &focus.offset_sides {
            finite(&format!("{path}.offset_sides"), sides)?;
        }
        if let Some(c) = &focus.corners {
            corners(&format!("{path}.corners"), c)?;
        }
        if let Some(value) = &focus.transition {
            transition(&format!("{path}.transition"), value)?;
        }
        if let Some(travel) = &focus.travel {
            size(&format!("{path}.travel.outer"), &travel.outer)?;
            size(&format!("{path}.travel.inner"), &travel.inner)?;
        }
        match &focus.exit_transition {
            Some(value) => transition(&format!("{path}.exit_transition"), value),
            None => Ok(()),
        }
    }

    pub(super) fn transition(path: &str, transition: &Transition) -> Result<(), Error> {
        timing(&format!("{path}.timing"), &transition.timing)
    }

    fn timing(path: &str, value: &Timing) -> Result<(), Error> {
        match value {
            Timing::CubicBezier(x1, y1, x2, y2) => {
                for value in [x1, y1, x2, y2] {
                    finite(path, value)?;
                }
                if [x1, x2].iter().all(|x| (0.0..=1.0).contains(*x)) {
                    Ok(())
                } else {
                    Err(invalid(path, "x1 or x2 outside 0 to 1 draws no curve"))
                }
            }
            Timing::Spring {
                mass,
                stiffness,
                damping,
            } => {
                positive(path, mass)?;
                positive(path, stiffness)?;
                size(path, damping)
            }
            Timing::Steps(0) => Err(invalid(path, "0 steps draw no curve")),
            _ => Ok(()),
        }
    }

    /// A busy bar's motion: a sliding segment above 0 and at most the bar
    /// long; of several segments at least one, each length above zero, each
    /// place a finite number, each start before its end.
    pub(super) fn indeterminate_motion(
        path: &str,
        value: &IndeterminateMotion,
    ) -> Result<(), Error> {
        match value {
            IndeterminateMotion::Slide { length } => {
                share(&format!("{path}.slide.length"), length, 1.0)
            }
            IndeterminateMotion::GrowShrink => Ok(()),
            IndeterminateMotion::Segments(segments) => {
                let path = format!("{path}.segments");
                if segments.is_empty() {
                    return Err(invalid(&path, "no segment"));
                }
                segments
                    .iter()
                    .enumerate()
                    .try_for_each(|(index, segment)| {
                        let at = format!("{path}[{index}]");
                        positive(&format!("{at}.length"), &segment.length)?;
                        finite(&format!("{at}.from"), &segment.from)?;
                        finite(&format!("{at}.to"), &segment.to)?;
                        if segment.start_ms >= segment.end_ms {
                            return Err(invalid(&format!("{at}.end_ms"), "not after start_ms"));
                        }
                        timing(&format!("{at}.timing"), &segment.timing)
                    })
            }
        }
    }

    /// Each segment of a busy bar's motion over within the cycle of
    /// `period_ms`.
    pub(super) fn indeterminate_cycle(
        path: &str,
        value: &IndeterminateMotion,
        period_ms: u32,
    ) -> Result<(), Error> {
        let IndeterminateMotion::Segments(segments) = value else {
            return Ok(());
        };
        match segments
            .iter()
            .position(|segment| segment.end_ms > period_ms)
        {
            Some(index) => Err(invalid(
                &format!("{path}.segments[{index}].end_ms"),
                "after the cycle, indeterminate_period_ms",
            )),
            None => Ok(()),
        }
    }

    /// A part of a whole: above zero, at most `most`.
    fn share(path: &str, value: &f32, most: f32) -> Result<(), Error> {
        positive(path, value)?;
        if *value <= most {
            Ok(())
        } else {
            Err(invalid(path, &format!("above {most}")))
        }
    }

    /// A spinner's diameters in the control sizes: sizes.
    pub(super) fn spinner_diameters(path: &str, value: &SpinnerDiameters) -> Result<(), Error> {
        size(&format!("{path}.mini"), &value.mini)?;
        size(&format!("{path}.small"), &value.small)?;
        size(&format!("{path}.large"), &value.large)?;
        value.extra_large.as_ref().map_or(Ok(()), |extra_large| {
            size(&format!("{path}.extra_large"), extra_large)
        })
    }

    /// A spinner's wheel: a spoke at most half the diameter long and at most
    /// the diameter wide, at least one opacity.
    pub(super) fn spokes(path: &str, value: &SpinnerSpokes) -> Result<(), Error> {
        share(&format!("{path}.length"), &value.length, 0.5)?;
        share(&format!("{path}.width"), &value.width, 1.0)?;
        let opacities = format!("{path}.opacities");
        if value.opacities.is_empty() {
            return Err(invalid(&opacities, "no spoke"));
        }
        each(&opacities, &value.opacities, unit)
    }

    /// A sidebar's width: a part of the window above 0 and at most 1, the
    /// greatest width not below the least.
    pub(super) fn sidebar_width(path: &str, value: &SidebarWidth) -> Result<(), Error> {
        match value {
            SidebarWidth::Fixed(width) => size(&format!("{path}.fixed"), width),
            SidebarWidth::Fraction {
                of_window,
                min,
                max,
            } => {
                let path = format!("{path}.fraction");
                share(&format!("{path}.of_window"), of_window, 1.0)?;
                size(&format!("{path}.min"), min)?;
                let Some(max) = max else {
                    return Ok(());
                };
                let at = format!("{path}.max");
                size(&at, max)?;
                if max < min {
                    return Err(invalid(&at, "below min"));
                }
                Ok(())
            }
        }
    }

    /// A panel's unrolling: a part of its height, and a transition.
    pub(super) fn unroll(path: &str, value: &PanelUnroll) -> Result<(), Error> {
        unit(&format!("{path}.hidden"), &value.hidden)?;
        transition(&format!("{path}.transition"), &value.transition)
    }

    /// A panel's slide: a size, and a transition.
    pub(super) fn slide(path: &str, value: &PanelSlide) -> Result<(), Error> {
        size(&format!("{path}.distance"), &value.distance)?;
        transition(&format!("{path}.transition"), &value.transition)
    }

    /// A spinner's growing arc: lengths in `0.0..=360.0`, the greatest not
    /// below the least, a cycle above zero.
    pub(super) fn arc_motion(path: &str, value: &ArcMotion) -> Result<(), Error> {
        for (name, degrees) in [
            ("min_degrees", value.min_degrees),
            ("max_degrees", value.max_degrees),
        ] {
            let at = format!("{path}.{name}");
            size(&at, &degrees)?;
            if degrees > 360.0 {
                return Err(invalid(&at, "above 360"));
            }
        }
        if value.max_degrees < value.min_degrees {
            return Err(invalid(&format!("{path}.max_degrees"), "below min_degrees"));
        }
        if (value.grow_ms, value.shrink_ms, value.rest_ms) == (0, 0, 0) {
            return Err(invalid(path, "a cycle of no length"));
        }
        Ok(())
    }

    /// The property bits of a fade: those no reader can mix between two
    /// looks, which a fade may not name.
    pub(super) trait FadeProperties: Copy {
        /// The properties no reader can mix.
        const UNMIXED: Self;
        /// Their names, as the error says them.
        const UNMIXED_NAMES: &'static str;
        /// Whether no property is named.
        fn none(self) -> bool;
        /// Whether a property of `other` is named.
        fn names_any(self, other: Self) -> bool;
    }

    impl FadeProperties for PartStated {
        const UNMIXED: Self = PartStated::CURSOR
            .union(PartStated::FADES)
            .union(PartStated::TRANSITION)
            .union(PartStated::RIPPLE)
            .union(PartStated::MIN_SIZE)
            .union(PartStated::MAX_SIZE)
            .union(PartStated::STROKE_INSET)
            .union(PartStated::CLIP);
        const UNMIXED_NAMES: &'static str = "cursor, fades, transition, ripple, min_size, max_size, stroke_inset and clip are not mixed \
             between two looks";
        fn none(self) -> bool {
            self.is_empty()
        }
        fn names_any(self, other: Self) -> bool {
            self.intersects(other)
        }
    }

    impl FadeProperties for IconStated {
        const UNMIXED: Self = IconStated::RENDERING_MODE
            .union(IconStated::BLEND_MODE)
            .union(IconStated::WEIGHT)
            .union(IconStated::FADES);
        const UNMIXED_NAMES: &'static str =
            "rendering_mode, blend_mode, weight and fades are not mixed between two looks";
        fn none(self) -> bool {
            self.is_empty()
        }
        fn names_any(self, other: Self) -> bool {
            self.intersects(other)
        }
    }

    /// A fade that can come on (a flag outside `unless`), draws a property,
    /// names none that no reader can mix, and has a valid transition.
    pub(super) fn fade<P: FadeProperties>(path: &str, fade: &FlagFade<P>) -> Result<(), Error> {
        if fade.flags.difference(fade.unless).is_empty() {
            return Err(invalid(
                &format!("{path}.flags"),
                "no flag outside `unless`: the fade is never on",
            ));
        }
        if fade.properties.none() {
            return Err(invalid(&format!("{path}.properties"), "no property"));
        }
        if fade.properties.names_any(P::UNMIXED) {
            return Err(invalid(&format!("{path}.properties"), P::UNMIXED_NAMES));
        }
        transition(&format!("{path}.transition"), &fade.transition)
    }
}

mod font_derived;
#[cfg(test)]
mod tests;
