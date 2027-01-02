//! The tests of `popover`, `switch`, `dialog`, `combo_box`,
//! `segmented_control`, `card`, `expander`, `group_box`, `message`, `tag`,
//! `badge`, `breadcrumb` and `calendar`.

use super::*;
use crate::geometry::Edges;
use crate::layout::{ArrowSide, DialogButtonOrder, DialogButtonRole, LabelSide, TitleAlign};
use crate::motion::DialogEntranceStyle;
use crate::query::{CalendarDay, CalendarQuery, StatusQuery};
use crate::roles::StatusKind;
use crate::rules::Patched;
use crate::style::FontSize;
use std::sync::Arc;

#[test]
fn switch_getters_evaluate_their_rule_sets() {
    let track = part_rules(RED, GREEN, BLUE, ());
    let thumb = part_rules(GREEN, BLUE, RED, ());
    let label = text_rules(BLUE, RED);
    let [container, on_mark, off_mark] = [
        part_rules(BLUE, RED, GREEN, ()),
        part_rules(RED, BLUE, GREEN, ()),
        part_rules(BLUE, GREEN, RED, ()),
    ];
    let mut switch = SwitchWidget::new(
        WidgetOrigin::Native,
        track.clone(),
        thumb.clone(),
        label.clone(),
        Some(LabelSide::Trailing),
        Some(6.0),
        Some(false),
        Some(true),
        Some(1.0),
    );
    for state in states() {
        let parts = switch.parts(state);
        for unstated in [parts.container, parts.on_mark, parts.off_mark] {
            assert_eq!(unstated, PartStyle::default());
        }
    }
    switch.container = container.clone();
    switch.on_mark = on_mark.clone();
    switch.off_mark = off_mark.clone();
    assert!(switch.is_native());
    assert_eq!(switch.label_side, Some(LabelSide::Trailing));
    assert_eq!(switch.label_gap, Some(6.0));
    assert_eq!(switch.label_gap_stretches, Some(false));
    assert_eq!(switch.show_state_glyphs, Some(true));
    assert_eq!(switch.disabled_opacity, Some(1.0));
    for state in states() {
        let query = StyleQuery::new(state);
        assert_eq!(switch.track(query), track.eval(&query));
        assert_eq!(switch.thumb(query), thumb.eval(&query));
        assert_eq!(switch.label(query), label.eval(&query));
        assert_eq!(switch.container(query), container.eval(&query));
        assert_eq!(switch.on_mark(query), on_mark.eval(&query));
        assert_eq!(switch.off_mark(query), off_mark.eval(&query));
        assert_eq!(
            switch.parts(query),
            SwitchParts {
                track: switch.track(query),
                thumb: switch.thumb(query),
                label: switch.label(query),
                container: switch.container(query),
                on_mark: switch.on_mark(query),
                off_mark: switch.off_mark(query),
            }
        );
    }
}

#[test]
fn combo_box_getters_evaluate_their_rule_sets() {
    let field = part_rules(RED, GREEN, BLUE, ());
    let label = text_rules(BLUE, RED);
    let chevron = icon_rules(GREEN, BLUE);
    let combo_box = ComboBoxWidget::new(
        WidgetOrigin::Native,
        field.clone(),
        label.clone(),
        chevron.clone(),
        Some(20.0),
        None,
    );
    assert!(combo_box.is_native());
    assert_eq!(combo_box.arrow_area_width, Some(20.0));
    assert_eq!(combo_box.disabled_opacity, None);
    assert_eq!(combo_box.row_padding, None);
    assert_eq!(combo_box.first_row_padding, None);
    assert_eq!(combo_box.max_rows, None);
    assert_eq!(combo_box.swatch, None);
    for state in states() {
        let query = StyleQuery::new(state);
        assert_eq!(combo_box.field(query), field.eval(&query));
        assert_eq!(combo_box.label(query), label.eval(&query));
        assert_eq!(combo_box.edit_field(query), PartStyle::default());
        assert_eq!(combo_box.list(query), PartStyle::default());
        assert_eq!(combo_box.item(query), PartStyle::default());
        assert_eq!(combo_box.chevron(query), chevron.eval(&query));
        assert_eq!(combo_box.edit_chevron(query), IconStyle::default());
        assert_eq!(combo_box.item_label(query), TextStyle::default());
        assert_eq!(combo_box.placeholder(query), TextStyle::default());
        assert_eq!(
            combo_box.parts(query),
            ComboBoxParts {
                field: combo_box.field(query),
                edit_field: combo_box.edit_field(query),
                label: combo_box.label(query),
                list: combo_box.list(query),
                item: combo_box.item(query),
                item_label: combo_box.item_label(query),
                chevron: combo_box.chevron(query),
                edit_chevron: combo_box.edit_chevron(query),
                placeholder: combo_box.placeholder(query),
                arrow_button: combo_box.arrow_button(query),
                edit_arrow_button: combo_box.edit_arrow_button(query),
                item_icon: combo_box.item_icon(query),
                item_check: combo_box.item_check(query),
                selection_indicator: combo_box.selection_indicator(query),
            }
        );
    }
}

#[test]
fn segmented_control_getters_evaluate_their_rule_sets() {
    let track = part_rules(RED, GREEN, BLUE, ());
    let segment = part_rules(GREEN, BLUE, RED, ());
    let label = text_rules(BLUE, RED);
    let separator = part_rules(BLUE, RED, GREEN, ());
    let control = SegmentedControlWidget::new(
        WidgetOrigin::Synthesized,
        track.clone(),
        segment.clone(),
        label.clone(),
        separator.clone(),
        1.0,
        Some(0.5),
    );
    assert!(!control.is_native());
    assert_eq!(control.separator_width, 1.0);
    assert_eq!(control.disabled_opacity, Some(0.5));
    assert_eq!(control.segment_at_least_square, None);
    for state in states() {
        let query = StyleQuery::new(state);
        assert_eq!(control.track(query), track.eval(&query));
        assert_eq!(control.segment(query), segment.eval(&query));
        assert_eq!(control.label(query), label.eval(&query));
        assert_eq!(control.separator(query), separator.eval(&query));
        assert_eq!(
            control.parts(query),
            SegmentedControlParts {
                track: control.track(query),
                segment: control.segment(query),
                label: control.label(query),
                separator: control.separator(query),
                indicator: control.indicator(query),
            }
        );
    }
}

#[test]
fn card_getters_evaluate_their_rule_set() {
    let container = part_rules(RED, GREEN, BLUE, ());
    let card = CardWidget::new(WidgetOrigin::Native, container.clone());
    assert!(card.is_native());
    for state in states() {
        let query = StyleQuery::new(state);
        assert_eq!(card.container(query), container.eval(&query));
        assert_eq!(
            card.parts(query),
            CardParts {
                container: card.container(query),
            }
        );
    }
}

#[test]
fn expander_getters_evaluate_their_rule_sets() {
    let container = part_rules(RED, GREEN, BLUE, ());
    let header = part_rules(GREEN, BLUE, RED, ());
    let header_label = text_rules(BLUE, RED);
    let arrow = icon_rules(RED, GREEN);
    let expander = ExpanderWidget::new(
        WidgetOrigin::Native,
        container.clone(),
        header.clone(),
        header_label.clone(),
        arrow.clone(),
        Some(ArrowSide::Leading),
        Some(4.0),
        Some(16.0),
        Some(false),
    );
    assert!(expander.is_native());
    assert_eq!(expander.arrow_side, Some(ArrowSide::Leading));
    assert_eq!(expander.arrow_gap, Some(4.0));
    assert_eq!(expander.content_indent, Some(16.0));
    assert_eq!(expander.frame_enabled, Some(false));
    for state in states() {
        let query = StyleQuery::new(state);
        assert_eq!(expander.container(query), container.eval(&query));
        assert_eq!(expander.header(query), header.eval(&query));
        assert_eq!(expander.header_label(query), header_label.eval(&query));
        assert_eq!(expander.arrow(query), arrow.eval(&query));
        assert_eq!(
            expander.parts(query),
            ExpanderParts {
                container: expander.container(query),
                header: expander.header(query),
                header_label: expander.header_label(query),
                arrow: expander.arrow(query),
                arrow_button: expander.arrow_button(query),
                content: expander.content(query),
            }
        );
    }
}

/// Each getter and each part of `parts` is its own rule set's; what the
/// arrow's two sets alone make states nothing else.
#[test]
fn tree_getters_evaluate_their_rule_sets() {
    let arrow = icon_rules(RED, GREEN);
    let arrow_button = part_rules(RED, GREEN, BLUE, ());
    let mut tree = TreeWidget::new(WidgetOrigin::Native, arrow.clone(), arrow_button.clone());
    assert!(tree.is_native());
    assert_eq!((tree.indent, tree.arrow_gap), (None, None));
    let rest = tree.parts(WidgetState::NONE);
    assert_eq!(rest.row, PartStyle::default());
    assert_eq!(rest.highlight, PartStyle::default());
    assert_eq!(rest.selection_indicator, PartStyle::default());
    assert_eq!(rest.item_label, TextStyle::default());
    let row = part_rules(GREEN, BLUE, RED, ());
    let highlight = part_rules(BLUE, RED, GREEN, ());
    let selection_indicator = part_rules(BLUE, GREEN, RED, ());
    let item_label = text_rules(BLUE, RED);
    tree.row = row.clone();
    tree.highlight = highlight.clone();
    tree.selection_indicator = selection_indicator.clone();
    tree.item_label = item_label.clone();
    for state in states() {
        let query = StyleQuery::new(state);
        let parts = tree.parts(query);
        assert_eq!(tree.row(query), row.eval(&query));
        assert_eq!(tree.highlight(query), highlight.eval(&query));
        assert_eq!(
            tree.selection_indicator(query),
            selection_indicator.eval(&query)
        );
        assert_eq!(tree.item_label(query), item_label.eval(&query));
        assert_eq!(tree.arrow(query), arrow.eval(&query));
        assert_eq!(tree.arrow_button(query), arrow_button.eval(&query));
        assert_eq!(
            parts,
            TreeParts {
                row: tree.row(query),
                highlight: tree.highlight(query),
                selection_indicator: tree.selection_indicator(query),
                item_label: tree.item_label(query),
                arrow: tree.arrow(query),
                arrow_button: tree.arrow_button(query),
            }
        );
    }
}

#[test]
fn popover_holds_its_parts() {
    let panel = PartStyle {
        fill: Paint::Solid(RED),
        ..PartStyle::default()
    };
    let arrow = PartStyle {
        fill: Paint::Solid(GREEN),
        ..PartStyle::default()
    };
    let text = TextStyle {
        color: BLUE,
        ..TextStyle::default()
    };
    let popover = PopoverWidget::new(
        WidgetOrigin::Synthesized,
        panel.clone(),
        arrow.clone(),
        text.clone(),
    );
    assert!(!popover.is_native());
    assert_eq!(popover.panel, panel);
    assert_eq!(popover.arrow, arrow);
    assert_eq!(popover.text, text);
}

#[test]
fn dialog_holds_its_parts_and_metrics() {
    let panel = PartStyle {
        fill: Paint::Solid(RED),
        ..PartStyle::default()
    };
    let title = TextStyle {
        color: GREEN,
        ..TextStyle::default()
    };
    let body = TextStyle {
        color: BLUE,
        ..TextStyle::default()
    };
    let icon = IconStyle {
        color: RED,
        ..IconStyle::default()
    };
    let dialog = DialogWidget::new(
        WidgetOrigin::Native,
        panel.clone(),
        title.clone(),
        body.clone(),
        icon.clone(),
        12.0,
        Some(DialogButtonOrder::PrimaryLeft),
        Some(DialogEntranceStyle::FadeRise),
    );
    assert!(dialog.is_native());
    assert_eq!(dialog.panel, panel);
    assert_eq!(dialog.title, title);
    assert_eq!(dialog.body, body);
    assert_eq!(dialog.icon, icon);
    assert_eq!(dialog.button_gap, 12.0);
    assert_eq!(dialog.button_order, Some(DialogButtonOrder::PrimaryLeft));
    assert_eq!(dialog.entrance, Some(DialogEntranceStyle::FadeRise));
}

/// `content_padding`: where the header and the footer state theirs, the content's own sides between
/// the two, and at an end without its area at least that area's outer side; else the one padding
/// round the whole. A side left unstated stays so. Without the rule, kde-breeze's and macOS'
/// dialogs without buttons would end at their text.
#[test]
fn a_dialog_s_content_ends_it_where_an_area_is_missing() {
    let sides = |panel, header, footer| {
        let mut dialog = DialogWidget::unstated(WidgetOrigin::Native);
        dialog.panel.apply(&PartProp::Padding(panel));
        dialog.header_padding = header;
        dialog.footer_padding = footer;
        [(true, true), (false, true), (true, false), (false, false)]
            .map(|(header, footer)| dialog.content_padding(header, footer))
    };
    let (own, head, foot) = (
        Edges::new(1.0, 2.0, 3.0, 4.0),
        Edges::new(10.0, 20.0, 30.0, 40.0),
        Edges::new(50.0, 60.0, 70.0, 80.0),
    );
    let round = |top, bottom| [Some(top), Some(2.0), Some(bottom), Some(4.0)];
    assert_eq!(
        sides(own, Some(head), Some(foot)),
        [
            round(1.0, 3.0),
            round(10.0, 3.0),
            round(1.0, 70.0),
            round(10.0, 70.0)
        ]
    );
    assert_eq!(sides(own, Some(head), None), [round(1.0, 3.0); 4]);
    assert_eq!(sides(own, None, None), [round(1.0, 3.0); 4]);
    let larger = Edges::new(90.0, 2.0, 91.0, 4.0);
    assert_eq!(
        sides(larger, Some(head), Some(foot)),
        [round(90.0, 91.0); 4]
    );
    let mut dialog = DialogWidget::unstated(WidgetOrigin::Native);
    dialog.header_padding = Some(head);
    dialog.footer_padding = Some(foot);
    assert_eq!(dialog.content_padding(false, false), [None; 4]);
}

/// Of each preset, the room between a dialog's text and its buttons' boxes, a line's own row aside,
/// and the room round a text with neither title nor buttons: kde-breeze 8 (kde-more.md K136: 0
/// below the content where there are buttons), adwaita 21 (gnome-rows.md GN-92.18), macOS 16
/// (macos-rows.md F2D-2.3), windows-11 48 (windows-rows.md W-39). Without the content's lower side
/// over a footer, adwaita's were 12 and windows-11's 24.
#[test]
fn each_preset_s_text_and_buttons_are_apart_as_measured() {
    for (preset, between, round) in [
        (Preset::KdeBreeze, 8.0, [8.0, 8.0, 8.0, 8.0]),
        (Preset::Adwaita, 21.0, [32.0, 24.0, 24.0, 24.0]),
        (Preset::MacosMonterey, 16.0, [20.0, 16.0, 16.0, 16.0]),
        (Preset::MacosTahoe, 16.0, [20.0, 16.0, 16.0, 16.0]),
        (Preset::MacosGoldenGate, 16.0, [20.0, 16.0, 16.0, 16.0]),
        (Preset::Windows11, 48.0, [24.0, 24.0, 24.0, 24.0]),
    ] {
        let dialog = crate::Theme::preset(preset)
            .resolve(&ThemeContext::light())
            .dialog;
        let [_, _, below, _] = dialog.content_padding(true, true);
        let apart = below.zip(dialog.footer_padding).map(|(own, f)| own + f.top);
        assert_eq!(apart, Some(between), "{preset:?}");
        let alone = dialog.content_padding(false, false);
        assert_eq!(alone, round.map(Some), "{preset:?}");
    }
}

/// `button_places`: by `button_roles` where it names every role in use, the application's order
/// inside one role; `button_order` swapping Accept and Reject where the two disagree; by
/// `button_order` alone for accepting and rejecting buttons where `button_roles` is unstated or
/// leaves a role in use out; else `None`.
#[test]
fn a_dialog_s_buttons_take_their_places_by_role() {
    use DialogButtonRole::{Accept, Apply, Destructive, Help, Reject};
    let mut dialog = DialogWidget::unstated(WidgetOrigin::Native);
    let places = |dialog: &DialogWidget, roles: &[DialogButtonRole]| {
        dialog.button_places(roles).map(|places| places.main)
    };
    assert_eq!(places(&dialog, &[Accept, Reject]), None);
    assert_eq!(places(&dialog, &[]), None);
    dialog.button_order = Some(DialogButtonOrder::PrimaryRight);
    assert_eq!(places(&dialog, &[Accept, Reject]), Some(vec![1, 0]));
    assert_eq!(
        places(&dialog, &[Reject, Accept, Reject]),
        Some(vec![0, 2, 1])
    );
    assert_eq!(places(&dialog, &[Accept, Apply, Reject]), None);
    assert_eq!(places(&dialog, &[]), Some(vec![]));
    dialog.button_roles = Some(Arc::from([Help, Reject, Apply, Accept]));
    assert_eq!(
        places(&dialog, &[Accept, Apply, Help, Reject]),
        Some(vec![2, 3, 1, 0])
    );
    assert_eq!(places(&dialog, &[Accept, Destructive, Reject]), None);
    dialog.button_order = Some(DialogButtonOrder::PrimaryLeft);
    assert_eq!(
        places(&dialog, &[Accept, Apply, Help, Reject]),
        Some(vec![2, 0, 1, 3])
    );
    assert_eq!(places(&dialog, &[Reject, Accept]), Some(vec![1, 0]));
    dialog.button_order = None;
    assert_eq!(
        places(&dialog, &[Accept, Apply, Help, Reject]),
        Some(vec![2, 3, 1, 0])
    );
    assert_eq!(places(&dialog, &[Accept, Destructive]), None);
    dialog.button_roles = Some(Arc::from([Apply, Help]));
    dialog.button_order = Some(DialogButtonOrder::PrimaryLeft);
    assert_eq!(places(&dialog, &[Help, Apply]), Some(vec![1, 0]));
    assert_eq!(places(&dialog, &[Reject, Accept]), Some(vec![1, 0]));
}

/// adwaita states no `button_roles`: an accepting and a rejecting button stand by its
/// `button_order`, Cancel before OK; with an Apply button no source places them (`None`).
#[test]
fn adwaita_places_only_an_accepting_and_a_rejecting_button() {
    use DialogButtonRole::{Accept, Apply, Reject};
    let theme = crate::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let dialog = &theme.dialog;
    assert_eq!(dialog.button_roles, None);
    assert_eq!(
        dialog
            .button_places(&[Accept, Reject])
            .map(|places| places.main),
        Some(vec![1, 0])
    );
    assert_eq!(dialog.button_places(&[Accept, Apply, Reject]), None);
}

/// A widget with nothing stated states nothing at rest or in a state.
#[test]
fn the_unstated_controls_and_panels_state_nothing() {
    let theme = nothing_stated(Preset::KdeBreeze, ThemeContext::light());
    for state in states() {
        let q = StyleQuery::new(state);
        let switch = theme.switch.parts(q);
        assert!(switch.track.stated.is_empty() && switch.thumb.stated.is_empty());
        assert!(switch.label.stated.is_empty());
        let combo_box = theme.combo_box.parts(q);
        assert!(combo_box.field.stated.is_empty() && combo_box.label.stated.is_empty());
        assert!(combo_box.chevron.stated.is_empty() && combo_box.edit_chevron.stated.is_empty());
        assert!(combo_box.item_label.stated.is_empty());
        let control = theme.segmented_control.parts(q);
        assert!(control.track.stated.is_empty() && control.segment.stated.is_empty());
        assert!(control.label.stated.is_empty() && control.separator.stated.is_empty());
        assert!(theme.card.parts(q).container.stated.is_empty());
        let expander = theme.expander.parts(q);
        assert!(expander.container.stated.is_empty() && expander.header.stated.is_empty());
        assert!(expander.header_label.stated.is_empty() && expander.arrow.stated.is_empty());
        assert!(expander.content.stated.is_empty());
        let tree = theme.tree.parts(q);
        assert!(tree.row.stated.is_empty() && tree.item_label.stated.is_empty());
        assert!(tree.highlight.stated.is_empty() && tree.selection_indicator.stated.is_empty());
        assert!(tree.arrow.stated.is_empty() && tree.arrow_button.stated.is_empty());
    }
    let popover = &theme.popover;
    assert!(popover.panel.stated.is_empty() && popover.arrow.stated.is_empty());
    assert!(popover.text.stated.is_empty());
    let dialog = &theme.dialog;
    assert!(dialog.panel.stated.is_empty() && dialog.title.stated.is_empty());
    assert!(dialog.body.stated.is_empty() && dialog.icon.stated.is_empty());
    assert!(theme.switch.is_native() && popover.is_native() && dialog.is_native());
    assert_eq!(theme.switch.label_side, None);
    assert_eq!(theme.switch.label_gap, None);
    assert_eq!(theme.switch.label_gap_stretches, None);
    assert_eq!(theme.switch.show_state_glyphs, None);
    assert_eq!(theme.switch.disabled_opacity, None);
    assert_eq!(dialog.button_order, None);
    assert_eq!(dialog.default_button, None);
    assert_eq!(dialog.entrance, None);
    assert!(theme.combo_box.is_native() && theme.segmented_control.is_native());
    assert_eq!(theme.combo_box.arrow_area_width, None);
    assert_eq!(theme.combo_box.disabled_opacity, None);
    assert_eq!(theme.segmented_control.disabled_opacity, None);
    assert!(theme.card.is_native() && theme.expander.is_native());
    assert_eq!(theme.expander.arrow_side, None);
    assert_eq!(theme.expander.arrow_gap, None);
    assert_eq!(theme.expander.content_indent, None);
    assert_eq!(theme.expander.frame_enabled, None);
}

#[test]
fn the_new_widgets_getters_evaluate_their_rule_sets() {
    let container = part_rules(RED, GREEN, BLUE, ());
    let item = part_rules(GREEN, BLUE, RED, ());
    let text = text_rules(BLUE, RED);
    let group_box = GroupBoxWidget::new(
        WidgetOrigin::Native,
        container.clone(),
        text.clone(),
        Some(TitleAlign::Center),
        Some(Edges::all(2.0)),
    );
    let tag = TagWidget::new(WidgetOrigin::Native, container.clone(), text.clone());
    let breadcrumb = BreadcrumbWidget::new(
        WidgetOrigin::Synthesized,
        container.clone(),
        item.clone(),
        text.clone(),
        Some(16.0),
    );
    assert!(group_box.is_native() && tag.is_native() && !breadcrumb.is_native());
    assert_eq!(group_box.title_align, Some(TitleAlign::Center));
    assert_eq!(group_box.title_padding, Some(Edges::all(2.0)));
    assert_eq!(breadcrumb.arrow_room, Some(16.0));
    for state in states() {
        let query = StyleQuery::new(state);
        assert_eq!(group_box.container(query), container.eval(&query));
        assert_eq!(group_box.title(query), text.eval(&query));
        assert_eq!(
            group_box.parts(query),
            GroupBoxParts {
                container: group_box.container(query),
                title: group_box.title(query),
            }
        );
        assert_eq!(tag.container(query), container.eval(&query));
        assert_eq!(tag.label(query), text.eval(&query));
        assert_eq!(
            tag.parts(query),
            TagParts {
                container: tag.container(query),
                label: tag.label(query),
            }
        );
        assert_eq!(breadcrumb.item(query), item.eval(&query));
        assert_eq!(breadcrumb.item_label(query), text.eval(&query));
        assert_eq!(
            breadcrumb.parts(query),
            BreadcrumbParts {
                container: breadcrumb.container(query),
                item: breadcrumb.item(query),
                item_label: breadcrumb.item_label(query),
            }
        );
    }

    let error = Some(StatusKind::Error);
    let container = part_rules(RED, GREEN, BLUE, error);
    let label = text_rules(BLUE, RED);
    let icon = icon_rules(GREEN, BLUE);
    let mut message = MessageWidget::new(
        WidgetOrigin::Native,
        container.clone(),
        label.clone(),
        icon.clone(),
        Some(8.0),
    );
    let symbol = icon_rules(BLUE, RED);
    message.symbol = symbol.clone();
    let badge = BadgeWidget::new(WidgetOrigin::Native, container.clone(), label.clone());
    assert!(message.is_native() && badge.is_native());
    assert_eq!(message.icon_text_gap, Some(8.0));
    assert_eq!(message.fill_corners, None);
    for kind in [StatusKind::Error, StatusKind::Information] {
        let query = StatusQuery::new(WidgetState::PRESSED).variant(kind);
        assert_eq!(message.container(query), container.eval(&query));
        assert_eq!(message.label(query), label.eval(&query));
        assert_eq!(message.icon(query), icon.eval(&query));
        assert_eq!(message.symbol(query), symbol.eval(&query));
        assert_eq!(
            message.parts(query),
            MessageParts {
                container: message.container(query),
                label: message.label(query),
                icon: message.icon(query),
                symbol: message.symbol(query),
            }
        );
        assert_eq!(badge.container(query), container.eval(&query));
        assert_eq!(
            badge.parts(query),
            BadgeParts {
                container: badge.container(query),
                label: badge.label(query),
            }
        );
    }
    let pressed = |kind| message.container(StatusQuery::new(WidgetState::PRESSED).variant(kind));
    assert_eq!(pressed(StatusKind::Error).fill, Paint::Solid(BLUE));
    assert_eq!(pressed(StatusKind::Information).fill, Paint::Solid(RED));
    assert_eq!(
        StatusQuery::new(WidgetState::NONE).variant,
        StatusKind::Information
    );
    assert_eq!(
        StatusQuery::from(StatusKind::Warning).variant,
        StatusKind::Warning
    );
}

/// KDE spec §2.7: a preset that has not read its platform for the five new widgets leaves every
/// part and metric unstated, and their origin `Native`; what `windows-11` and macOS' have read is
/// the next two tests'.
#[test]
fn the_new_widgets_state_nothing_in_the_other_presets() {
    let kinds = [
        StatusKind::Error,
        StatusKind::Warning,
        StatusKind::Success,
        StatusKind::Information,
    ];
    for preset in Preset::ALL.iter().filter(|preset| {
        !matches!(
            preset,
            Preset::KdeBreeze
                | Preset::Windows11
                | Preset::Adwaita
                | Preset::MacosMonterey
                | Preset::MacosTahoe
                | Preset::MacosGoldenGate
        )
    }) {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let theme = crate::Theme::preset(*preset).resolve(&ctx);
            let at = format!("{preset:?} {:?}", ctx.scheme);
            for state in states() {
                let group_box = theme.group_box.parts(state);
                assert_eq!(group_box.container, PartStyle::default(), "{at}");
                assert_eq!(group_box.title, TextStyle::default(), "{at}");
                let tag = theme.tag.parts(state);
                assert_eq!(tag.container, PartStyle::default(), "{at}");
                assert_eq!(tag.label, TextStyle::default(), "{at}");
                let breadcrumb = theme.breadcrumb.parts(state);
                assert_eq!(breadcrumb.container, PartStyle::default(), "{at}");
                assert_eq!(breadcrumb.item, PartStyle::default(), "{at}");
                assert_eq!(breadcrumb.item_label, TextStyle::default(), "{at}");
                for kind in kinds {
                    let query = StatusQuery::new(state).variant(kind);
                    let message = theme.message.parts(query);
                    assert_eq!(message.container, PartStyle::default(), "{at}");
                    assert_eq!(message.label, TextStyle::default(), "{at}");
                    assert_eq!(message.icon, IconStyle::default(), "{at}");
                    assert_eq!(message.symbol, IconStyle::default(), "{at}");
                    let badge = theme.badge.parts(query);
                    assert_eq!(badge.container, PartStyle::default(), "{at}");
                    assert_eq!(badge.label, TextStyle::default(), "{at}");
                }
            }
            assert_eq!(theme.group_box.title_align, None, "{at}");
            assert_eq!(theme.group_box.title_padding, None, "{at}");
            assert_eq!(theme.message.icon_text_gap, None, "{at}");
            assert_eq!(theme.message.fill_corners, None, "{at}");
            assert_eq!(theme.breadcrumb.arrow_room, None, "{at}");
            assert!(
                theme.group_box.is_native() && theme.message.is_native(),
                "{at}"
            );
            assert!(theme.tag.is_native() && theme.badge.is_native(), "{at}");
            assert!(theme.breadcrumb.is_native(), "{at}");
            assert_eq!(
                theme.calendar,
                CalendarWidget::unstated(WidgetOrigin::Native),
                "{at}"
            );
            assert_eq!(
                theme.rich_text,
                RichTextWidget::unstated(WidgetOrigin::Native),
                "{at}"
            );
        }
    }
}

/// What `windows-11` has read of the five new widgets and the calendar (windows.md W-18 to W-21,
/// W-27, W-63, W-64, E86, E88), and that it states nothing else of them: a property one of them
/// gains here without a row fails.
#[test]
fn windows_11_states_what_it_has_read_of_the_new_widgets() {
    use crate::geometry::{CornerRadius, Corners, Stroke};
    use crate::style::{PartStated, TextStated};
    let srgb8 = |rgba: u32| {
        let [r, g, b, a] = rgba.to_be_bytes();
        Color::from_srgb8(r, g, b, a)
    };
    let padding = PartStated::PADDING_TOP
        | PartStated::PADDING_RIGHT
        | PartStated::PADDING_BOTTOM
        | PartStated::PADDING_LEFT;
    // Per kind: the message's fill and its icon's colour.
    let light = [
        (StatusKind::Error, 0xfde7_e9ff, 0xc42b_1cff),
        (StatusKind::Warning, 0xfff4_ceff, 0x9d5d_00ff),
        (StatusKind::Success, 0xdff6_ddff, 0x0f7b_0fff),
        (StatusKind::Information, 0xf6f6_f680, 0x0078_d4ff),
    ];
    let dark = [
        (StatusKind::Error, 0x4427_26ff, 0xff99_a4ff),
        (StatusKind::Warning, 0x4335_19ff, 0xfce1_00ff),
        (StatusKind::Success, 0x393d_1bff, 0x6ccb_5fff),
        (StatusKind::Information, 0xffff_ff08, 0x4cc2_ffff),
    ];
    for (ctx, kinds, line, accent, crumb) in [
        (
            ThemeContext::light(),
            light,
            0x0000_000f,
            0x0067_c0ff,
            [0x0000_00e4, 0x0000_009e, 0x0000_0072],
        ),
        (
            ThemeContext::dark(),
            dark,
            0x0000_0019,
            0x4cc2_ffff,
            [0xffff_ffff, 0xffff_ffc5, 0xffff_ff87],
        ),
    ] {
        let theme = crate::Theme::preset(Preset::Windows11).resolve(&ctx);
        let at = format!("{:?}", ctx.scheme);

        let group_box = theme.group_box.parts(WidgetState::NONE);
        assert_eq!(
            group_box.container.stated,
            PartStated::FILL | PartStated::STROKE | PartStated::SHADOWS | padding,
            "{at}"
        );
        assert_eq!(group_box.container.fill, Paint::None, "{at}");
        assert_eq!(group_box.container.padding, Edges::ZERO, "{at}");
        assert_eq!(theme.group_box.title_align, Some(TitleAlign::Start), "{at}");
        assert_eq!(theme.group_box.title_padding, Some(Edges::ZERO), "{at}");

        for state in states() {
            let tag = theme.tag.parts(state);
            assert_eq!(tag.container, PartStyle::default(), "{at}");
            assert_eq!(tag.label, TextStyle::default(), "{at}");
        }
        assert_eq!(
            theme.rich_text,
            RichTextWidget::unstated(WidgetOrigin::Native),
            "{at}"
        );

        for (kind, fill, icon) in kinds {
            let message = theme.message.parts(StatusQuery::from(kind));
            let container = &message.container;
            assert_eq!(
                container.stated,
                PartStated::FILL | PartStated::STROKE | PartStated::CORNERS | padding,
                "{at} {kind:?}"
            );
            assert_eq!(container.fill, Paint::Solid(srgb8(fill)), "{at} {kind:?}");
            assert_eq!(
                container.stroke,
                Stroke::uniform(1.0, srgb8(line)),
                "{at} {kind:?}"
            );
            assert_eq!(container.corners, Corners::uniform(4.0), "{at}");
            assert_eq!(container.min_size, [None, Some(48.0)], "{at}");
            assert_eq!(container.padding, Edges::new(0.0, 0.0, 0.0, 16.0), "{at}");
            assert_eq!(message.icon.color, srgb8(icon), "{at} {kind:?}");
            assert_eq!(message.icon.size, 16.0, "{at}");

            let badge = theme.badge.parts(StatusQuery::from(kind));
            let container = &badge.container;
            assert_eq!(
                container.stated,
                PartStated::FILL | PartStated::STROKE | PartStated::CORNERS | padding,
                "{at} {kind:?}"
            );
            assert_eq!(container.stroke, Stroke::None, "{at} {kind:?}");
            assert_eq!(container.fill, Paint::Solid(srgb8(accent)), "{at} {kind:?}");
            assert_eq!(container.corners.radius, CornerRadius::Pill, "{at}");
            assert_eq!(container.min_size, [Some(16.0); 2], "{at}");
            assert_eq!(container.max_size, [None, Some(16.0)], "{at}");
            assert_eq!(container.padding, Edges::new(0.0, 4.0, 2.0, 4.0), "{at}");
            assert_eq!(badge.label.size_px, 11.0, "{at}");
        }
        assert_eq!(theme.message.icon_text_gap, Some(14.0), "{at}");
        assert_eq!(theme.message.fill_corners, None, "{at}");
        assert_eq!(theme.message.icon_centred_up_to, None, "{at}");
        assert_eq!(theme.badge.icon_text_gap, None, "{at}");

        for (state, color) in [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED]
            .into_iter()
            .zip(crumb)
        {
            let breadcrumb = theme.breadcrumb.parts(state);
            // Both state that they draw nothing of their own.
            let nothing = PartStated::FILL | PartStated::STROKE;
            assert_eq!(
                breadcrumb.container.stated,
                nothing | PartStated::SHADOWS | PartStated::FOCUS | padding,
                "{at} {state:?}"
            );
            assert_eq!(
                breadcrumb.item.stated,
                nothing | PartStated::CORNERS | padding,
                "{at} {state:?}"
            );
            for part in [&breadcrumb.container, &breadcrumb.item] {
                assert_eq!(part.fill, Paint::None, "{at} {state:?}");
                assert_eq!(part.stroke, Stroke::None, "{at} {state:?}");
            }
            assert_eq!(breadcrumb.container.shadows, None, "{at} {state:?}");
            assert_eq!(breadcrumb.container.focus, None, "{at} {state:?}");
            assert_eq!(breadcrumb.container.padding, Edges::ZERO, "{at} {state:?}");
            assert_eq!(breadcrumb.item.padding, Edges::symmetric(3.0, 1.0), "{at}");
            assert!(breadcrumb.item_label.stated.contains(TextStated::COLOR));
            assert_eq!(breadcrumb.item_label.color, srgb8(color), "{at} {state:?}");
        }
        assert_eq!(theme.breadcrumb.arrow_room, Some(16.0), "{at}");

        let calendar = &theme.calendar;
        assert_eq!(calendar.title.weight, 600, "{at}");
        assert_eq!(
            calendar.popup.stated,
            PartStated::FILL
                | PartStated::STROKE
                | PartStated::CORNERS
                | PartStated::SHADOWS
                | PartStated::TRANSITION
                | padding,
            "{at}"
        );
        assert_eq!(calendar.popup.corners, Corners::uniform(8.0), "{at}");
        let exit = calendar.popup_exit_transition.map(|goes| goes.duration_ms);
        assert!(calendar.popup_entrance_slide.is_some(), "{at}");
        assert_eq!(exit, Some(0), "{at}");
        assert_eq!(
            calendar.container.stated,
            PartStated::FILL | PartStated::STROKE | PartStated::CORNERS,
            "{at}"
        );
        // Everything but what is checked above, the days (the preset's own test checks them) and
        // the metrics is as unstated.
        let mut want = CalendarWidget::unstated(WidgetOrigin::Native);
        want.title = calendar.title.clone();
        want.weekday_label = calendar.weekday_label.clone();
        want.refused_day_strike = calendar.refused_day_strike;
        want.popup = calendar.popup.clone();
        want.popup_entrance_slide = calendar.popup_entrance_slide;
        want.popup_exit_transition = calendar.popup_exit_transition;
        want.container = calendar.container.clone();
        want.day = calendar.day.clone();
        want.day_label = calendar.day_label.clone();
        want.cell_min_height = Some(42.0);
        want.highlight_margin = Some(Edges::all(1.0));
        assert_eq!(*calendar, want, "{at}");
    }
}

/// What macOS' presets have read of the five new widgets and the calendar (measured/macos.md A16,
/// A17; macos.md 96; measured/macos-rows.md MAC-CTL-6.1, 7.1, 13.1, 13.2, MAC-60.6, 60.7, 60.20,
/// 60.21, 60.23), and that they state nothing else of them: a property one of them gains here
/// without a row fails.
#[test]
fn the_macos_presets_state_what_they_have_read_of_the_new_widgets() {
    use crate::geometry::{Corners, Stroke, StrokeAlign};
    use crate::style::{PartStated, TextStated};
    let srgb8 = |rgba: u32| {
        let [r, g, b, a] = rgba.to_be_bytes();
        Color::from_srgb8(r, g, b, a)
    };
    // Per preset and scheme: the box's fill, its line and its corners (their curve: fits.md C16),
    // the token's fill.
    let (circle, curve) = (Corners::uniform(5.0), Corners::continuous(12.0));
    let rows = [
        (
            Preset::MacosMonterey,
            [
                (0x0000_0008, Some(0x0000_0013), circle, 0xb2d7_ffff),
                (0xffff_ff08, Some(0xffff_ff26), circle, 0x2491_ff56),
            ],
        ),
        (
            Preset::MacosTahoe,
            [
                (0x0000_0008, None, curve, 0xb2db_ffff),
                (0xffff_ff08, None, curve, 0x133e_60ff),
            ],
        ),
        (
            Preset::MacosGoldenGate,
            [
                (0x0000_0008, None, curve, 0xaad6_ffe5),
                (0xffff_ff08, None, curve, 0x0f3f_65e4),
            ],
        ),
    ];
    let frame = PartStated::FILL | PartStated::STROKE | PartStated::CORNERS;
    let padding = PartStated::PADDING_TOP
        | PartStated::PADDING_RIGHT
        | PartStated::PADDING_BOTTOM
        | PartStated::PADDING_LEFT;
    for (preset, schemes) in rows {
        for ((ctx, text, muted), (box_fill, box_line, box_corners, tag_fill)) in [
            (ThemeContext::light(), 0x0000_00d8, 0x0000_007f),
            (ThemeContext::dark(), 0xffff_ffd8, 0xffff_ff8c),
        ]
        .into_iter()
        .zip(schemes)
        {
            let theme = crate::Theme::preset(preset).resolve(&ctx);
            for state in states() {
                let at = format!("{preset:?} {:?} {state:?}", ctx.scheme);

                let group_box = theme.group_box.parts(state);
                let container = &group_box.container;
                let box_stated = frame | PartStated::SHADOWS | padding;
                assert_eq!(container.stated, box_stated, "{at}");
                assert_eq!(container.shadows, None, "{at}");
                assert_eq!(container.padding, Edges::all(5.0), "{at}");
                assert_eq!(container.fill, Paint::Solid(srgb8(box_fill)), "{at}");
                // the line's own pixels, the fill ends at its inner edge
                let line = box_line.map_or(Stroke::None, |line| {
                    Stroke::uniform_aligned(1.0, srgb8(line), StrokeAlign::Outside)
                });
                assert_eq!(container.stroke, line, "{at}");
                assert_eq!(container.corners, box_corners, "{at}");
                // the line of 11 pt, its baseline 11 below the top of its 14 (MAC-60.6, 61.2)
                let title = TextStyle {
                    color: srgb8(text),
                    size_px: 11.0,
                    defined_size: Some(FontSize::Pt(11.0)),
                    centre_baseline: Some(4.0),
                    line_gap: Some(0.0),
                    stated: TextStated::COLOR | TextStated::SIZE_PX,
                    ..TextStyle::default()
                };
                assert_eq!(group_box.title, title, "{at}");

                let font = TextStated::FAMILY
                    | TextStated::SIZE_PX
                    | TextStated::WEIGHT
                    | TextStated::STYLE
                    | TextStated::COLOR;
                let tag = theme.tag.parts(state);
                let container = &tag.container;
                assert_eq!(container.stated, frame | padding, "{at}");
                assert_eq!(container.padding, Edges::symmetric(0.0, 15.5), "{at}");
                assert_eq!(container.fill, Paint::Solid(srgb8(tag_fill)), "{at}");
                assert_eq!(container.stroke, Stroke::None, "{at}");
                assert_eq!(container.corners, Corners::uniform(4.0), "{at}");
                assert_eq!(container.min_size, [None, Some(15.0)], "{at}");
                assert_eq!(container.max_size, [None; 2], "{at}");
                assert_eq!(tag.label.stated, font, "{at}");
                assert_eq!(tag.label.color, srgb8(text), "{at}");
                assert_eq!(tag.label.centre_baseline, Some(4.5), "{at}");

                let breadcrumb = theme.breadcrumb.parts(state);
                let mut nothing = PartStyle {
                    stated: frame | PartStated::SHADOWS | padding,
                    corners: Corners::uniform(0.0),
                    ..PartStyle::default()
                };
                assert_eq!(breadcrumb.item, nothing, "{at}");
                nothing.min_size = [None, Some(22.0)];
                assert_eq!(breadcrumb.container, nothing, "{at}");
                assert_eq!(breadcrumb.item_label.stated, font, "{at}");
                assert_eq!(breadcrumb.item_label.color, srgb8(muted), "{at}");
                assert_eq!(breadcrumb.item_label.centre_baseline, Some(5.0), "{at}");
            }
            let at = format!("{preset:?} {:?}", ctx.scheme);
            assert_eq!(theme.breadcrumb.arrow_room, Some(16.0), "{at}");
            assert!(theme.group_box.is_native() && theme.tag.is_native(), "{at}");
            assert!(theme.breadcrumb.is_native(), "{at}");
            let native = WidgetOrigin::Native;
            assert_eq!(theme.message, MessageWidget::unstated(native), "{at}");
            assert_eq!(theme.badge, BadgeWidget::unstated(native), "{at}");
            assert_eq!(theme.rich_text, RichTextWidget::unstated(native), "{at}");
            let calendar = &theme.calendar;
            let coloured = |rgba| TextStyle {
                color: srgb8(rgba),
                stated: TextStated::COLOR,
                ..TextStyle::default()
            };
            let mut want = CalendarWidget::unstated(native);
            want.title = coloured(text);
            want.weekday_label = coloured(muted);
            want.cell_min_height = Some(18.0);
            want.container = calendar.container.clone();
            want.day = calendar.day.clone();
            want.day_label = calendar.day_label.clone();
            if ctx.scheme == Scheme::Light {
                // the panel a date field opens it in, read in light alone (MAC-63.2, MAC-65.43)
                let radius = match preset {
                    Preset::MacosMonterey => 5.5,
                    _ => 5.0,
                };
                want.popup = PartStyle {
                    fill: Paint::Solid(srgb8(0xffff_ffff)),
                    shadows: theme.popover.panel.shadows.clone(),
                    corners: Corners::uniform(radius),
                    stated: frame | PartStated::SHADOWS,
                    ..PartStyle::default()
                };
            }
            assert_eq!(*calendar, want, "{at}");
        }
    }
}

/// The days of macOS' graphical date picker, the same on all three (macos-rows.md MAC-61.15): the
/// chosen one without the focus, today's and another month's number. A chosen one with the focus and
/// one that cannot be chosen were not read: they state no colour and are the list's.
#[test]
fn the_macos_calendar_s_days_are_the_ones_read() {
    use crate::geometry::Corners;
    use crate::style::{PartStated, TextStated};
    let colour = |rgba: u32| {
        let [r, g, b, a] = rgba.to_be_bytes();
        Color::from_srgb8(r, g, b, a)
    };
    let (none, selected) = (WidgetState::NONE, WidgetState::SELECTED);
    let unfocused = selected | WidgetState::UNFOCUSED_VIEW;
    let (today, other) = (CalendarDay::Today, CalendarDay::OtherMonth);
    for preset in [
        Preset::MacosMonterey,
        Preset::MacosTahoe,
        Preset::MacosGoldenGate,
    ] {
        for (ctx, [ground, chosen, text, others, todays]) in [
            (
                ThemeContext::light(),
                [
                    0xffff_ffff_u32,
                    0xdcdc_dcff,
                    0x0000_00d8,
                    0x0000_0042,
                    0x0060_e5ff,
                ],
            ),
            (
                ThemeContext::dark(),
                [
                    0xffff_ff0d,
                    0x4646_46ff,
                    0xffff_ffd8,
                    0xffff_ff3f,
                    0x26a0_ffff,
                ],
            ),
        ] {
            let at = format!("{preset:?} {:?}", ctx.scheme);
            let theme = crate::Theme::preset(preset).resolve(&ctx);
            let calendar = &theme.calendar;
            assert_eq!(calendar.container.stated, PartStated::FILL, "{at}");
            assert_eq!(calendar.container.fill, Paint::Solid(colour(ground)));
            let day = calendar.day(unfocused);
            assert_eq!(day.fill, Paint::Solid(colour(chosen)), "{at}");
            assert_eq!(day.min_size, [Some(19.0), Some(16.0)], "{at}");
            assert_eq!(day.corners, Corners::uniform(3.0), "{at}");
            for state in [none, selected] {
                let day = calendar.day(state);
                assert!(!day.stated.contains(PartStated::FILL), "{at} {state:?}");
            }
            let number = |query: CalendarQuery| {
                let label = calendar.day_label(query);
                let coloured = label.stated.contains(TextStated::COLOR);
                coloured.then_some(label.color)
            };
            for (query, want) in [
                (CalendarQuery::new(none), Some(text)),
                (CalendarQuery::new(unfocused), Some(text)),
                (CalendarQuery::new(none).variant(other), Some(others)),
                (CalendarQuery::new(none).variant(today), Some(todays)),
                (CalendarQuery::new(unfocused).variant(today), Some(todays)),
                (CalendarQuery::new(selected), None),
                (CalendarQuery::new(selected).variant(today), None),
                (CalendarQuery::new(WidgetState::DISABLED), None),
            ] {
                assert_eq!(number(query), want.map(colour), "{at} {query:?}");
            }
        }
    }
}

/// Design run 6's additions (C1 to C6): a preset other than `kde-breeze` and `adwaita` states none
/// of them but what `windows-11` has read: its exits (windows.md E18, E74 to E77), a dialog that
/// may reach the window's edge (E141) and its fonts' baselines (windows-rows.md W-122), and the
/// macOS presets' baselines (macos-rows.md MAC-60.6) and exits (MAC-60.32, MAC-60.35, MAC-60.38,
/// the tooltip's MAC-64.7, MAC-65.32, MAC-67.9).
#[test]
fn design_run_6_s_additions_are_unstated_in_the_other_presets() {
    use crate::motion::Timing;
    let exit = |duration_ms, delay_ms, timing| Transition {
        duration_ms,
        delay_ms,
        timing,
    };
    for preset in Preset::ALL
        .iter()
        .filter(|preset| !matches!(preset, Preset::KdeBreeze | Preset::Adwaita))
    {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let theme = crate::Theme::preset(*preset).resolve(&ctx);
            let at = format!("{preset:?} {:?}", ctx.scheme);
            let default_curve = Timing::CubicBezier(0.25, 0.1, 0.25, 1.0);
            let [menu, list, dialog, popover] = match preset {
                Preset::Windows11 => [
                    Some(exit(83, 0, Timing::Linear)),
                    Some(exit(83, 84, Timing::Linear)),
                    Some(exit(167, 0, Timing::CubicBezier(0.0, 0.0, 0.0, 1.0))),
                    Some(exit(83, 0, Timing::Linear)),
                ],
                Preset::MacosMonterey | Preset::MacosTahoe | Preset::MacosGoldenGate => [
                    Some(exit(236, 0, default_curve)),
                    Some(exit(236, 0, default_curve)),
                    Some(exit(260, 0, Timing::Linear)),
                    Some(exit(
                        274,
                        0,
                        Timing::Spring {
                            mass: 1.0,
                            stiffness: 322.3,
                            damping: 30.52,
                        },
                    )),
                ],
                _ => [None; 4],
            };
            assert_eq!(theme.menu.exit_transition, menu, "{at}");
            let windows = *preset == Preset::Windows11;
            let tooltip = match preset {
                Preset::Windows11 => Some(exit(167, 0, Timing::Linear)),
                Preset::MacosMonterey | Preset::MacosTahoe | Preset::MacosGoldenGate => {
                    Some(exit(500, 0, Timing::Linear))
                }
                _ => None,
            };
            assert_eq!(theme.tooltip.exit_transition, tooltip, "{at}");
            assert_eq!(theme.popover.exit_transition, popover, "{at}");
            assert_eq!(theme.combo_box.list_exit_transition, list, "{at}");
            assert_eq!(theme.dialog.exit_transition, dialog, "{at}");
            let margin = windows.then_some(0.0);
            assert_eq!(theme.dialog.window_margin, margin, "{at}");
            assert_eq!(theme.dialog.width_from_content, None, "{at}");
            assert_eq!(theme.spinner.fade, None, "{at}");
            let fonts = &theme.typography;
            let desktop = !matches!(preset, Preset::Ios13 | Preset::Material3);
            assert_eq!(fonts.body.centre_baseline.is_some(), desktop, "{at}");
            assert_eq!(fonts.monospace.centre_baseline.is_some(), desktop, "{at}");
        }
    }
}

// Spec §1, "Thread safety & traits".
#[test]
fn controls_and_panels_are_clone_debug_eq_send_sync() {
    assert_send_sync_clone_debug_eq::<GroupBoxWidget>();
    assert_send_sync_clone_debug_eq::<CalendarWidget>();
    assert_send_sync_clone_debug_eq::<RichTextWidget>();
    assert_send_sync_clone_debug_eq::<MessageWidget>();
    assert_send_sync_clone_debug_eq::<TagWidget>();
    assert_send_sync_clone_debug_eq::<BadgeWidget>();
    assert_send_sync_clone_debug_eq::<BreadcrumbWidget>();
    assert_send_sync_clone_debug_eq::<SwitchWidget>();
    assert_send_sync_clone_debug_eq::<PopoverWidget>();
    assert_send_sync_clone_debug_eq::<DialogWidget>();
    assert_send_sync_clone_debug_eq::<ComboBoxWidget>();
    assert_send_sync_clone_debug_eq::<SegmentedControlWidget>();
    assert_send_sync_clone_debug_eq::<CardWidget>();
    assert_send_sync_clone_debug_eq::<ExpanderWidget>();
    assert_send_sync_clone_debug_eq::<TreeWidget>();
}
