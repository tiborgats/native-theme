//! What a widget draws of a part whose corners or line the theme leaves
//! unstated: the theme's other value for it, else iced's own or, for a tab,
//! `iced_aw`'s, as the style of iced's widget draws it.

use native_theme::{Orientation, Preset, ResolvedTheme, ThemeContext, WidgetState};

use super::*;
use crate::paint::{AW_TAB_LINE, Look};
use crate::{Mapped, to_color};

type Read = fn(&ResolvedTheme) -> Mapped<Vec<Look>>;

/// The presets of a column each in the tables. kde-breeze, whose lines and
/// corners are measured, is in none.
const PRESETS: [Preset; 7] = [
    Preset::Adwaita,
    Preset::MacosMonterey,
    Preset::MacosTahoe,
    Preset::MacosGoldenGate,
    Preset::Windows11,
    Preset::Material3,
    Preset::Ios13,
];

/// `preset`'s themes, light and dark.
fn themes(preset: Preset) -> [ResolvedTheme; 2] {
    [ThemeContext::light(), ThemeContext::dark()]
        .map(|context| native_theme::Theme::preset(preset).resolve(&context))
}

/// Each look of `read`, by its name, in each of [`PRESETS`] and both
/// schemes, where `wrong` finds a fault in it.
fn faults(
    (name, read): (&str, Read),
    wrong: impl Fn(usize, &Look) -> Option<String>,
) -> Result<Vec<String>, crate::Unmapped> {
    let mut faults = Vec::new();
    for (column, preset) in PRESETS.into_iter().enumerate() {
        for r in themes(preset) {
            let looks = read(&r)?;
            assert!(!looks.is_empty(), "{name}, {preset:?}: no look");
            faults.extend(
                (looks.iter().filter_map(|look| wrong(column, look)))
                    .map(|fault| format!("{name}, {preset:?}: {fault}")),
            );
        }
    }
    Ok(faults)
}

fn slider_parts(r: &ResolvedTheme, part: impl Fn(&slider::PartsLook) -> Look) -> Mapped<Vec<Look>> {
    let mut looks = Vec::new();
    for orientation in [Orientation::Horizontal, Orientation::Vertical] {
        let slider = slider::slider_look(r, orientation)?;
        looks.extend(slider.states.iter().flatten().map(&part));
        looks.push(part(&slider.disabled));
    }
    Ok(looks)
}

fn tabs(r: &ResolvedTheme, alone: bool, selected: bool) -> Mapped<Vec<Look>> {
    let look = tab_bar::tab_bar_look(r, true)?;
    let tabs = match look.alone_tabs {
        Some((tabs, _)) if alone => tabs,
        _ => look.tabs,
    };
    Ok((tabs.into_iter().zip(tab_bar::tab_states()))
        .filter(|(_, (flags, _))| flags.contains(WidgetState::SELECTED) == selected)
        .map(|(tab, _)| tab.look)
        .collect())
}

fn side_bar_items(r: &ResolvedTheme) -> Mapped<Vec<Look>> {
    let rows = side_bar::side_bar_look(r, true)?.view.rows;
    Ok((rows.iter().map(|row| row.look.highlight().clone())).collect())
}

/// The radii of every corner of each part the presets leave unstated, those
/// 0.8.2's styles had: iced's own 2 for a slider's rail and a scroll bar's
/// groove and handle; the groove's for a progress bar's filled part; the
/// menu's panel's for a drop-down's rows, whose list has them too, and the
/// popover's where that panel states none (ios-13); else none.
#[test]
fn unstated_corners_are_the_styles_own() -> text_field::tests::TestResult {
    // Under material-3 and ios-13, the last of `PRESETS`, which state none
    // of them.
    const SILENT: usize = PRESETS.len() - 2;
    let table: [(&str, Read, [f32; 2]); 10] = [
        (
            "slider, groove",
            |r| slider_parts(r, |parts| parts.track.clone()),
            [2.0; 2],
        ),
        (
            "slider, filled part",
            |r| slider_parts(r, |parts| parts.active_track.clone()),
            [2.0; 2],
        ),
        (
            "progress bar, groove",
            |r| {
                [true, false]
                    .into_iter()
                    .map(|enabled| Ok(progress_bar::progress_bar_look(r, enabled)?.track))
                    .collect()
            },
            [0.0, 10.0],
        ),
        (
            "progress bar, filled part, busy too",
            |r| {
                let [on, off] = [true, false].map(|on| progress_bar::progress_bar_look(r, on));
                let (on, off) = (on?, off?);
                Ok(vec![on.fill, on.busy, off.fill, off.busy])
            },
            [0.0, 10.0],
        ),
        (
            "scroll bar, groove and handle",
            |r| {
                let mut looks = Vec::new();
                for view in [WidgetState::NONE, scroll::DISABLED_VIEW] {
                    for bar in *scroll::scroll_look(r, view)?.bars {
                        looks.extend(bar.tracks);
                        looks.extend(bar.thumbs);
                    }
                }
                Ok(looks)
            },
            [2.0; 2],
        ),
        (
            "drop-down, list",
            |r| Ok(vec![drop_down::drop_down_look(r)?.list.panel]),
            [4.0, 13.0],
        ),
        (
            "drop-down, row",
            |r| {
                let rows = drop_down::drop_down_look(r)?.list.rows;
                Ok((rows.iter().map(|row| row.highlight().clone())).collect())
            },
            [4.0, 0.0],
        ),
        (
            "tab bar, unselected tab",
            |r| Ok([tabs(r, false, false)?, tabs(r, true, false)?].concat()),
            [0.0; 2],
        ),
        ("side bar, item", side_bar_items, [0.0; 2]),
        (
            "side bar, panel",
            |r| {
                let look = side_bar::side_bar_look(r, true)?;
                Ok(vec![look.view.frame.rest().clone()])
            },
            [0.0; 2],
        ),
    ];
    let mut wrong = Vec::new();
    for (name, read, radii) in table {
        wrong.extend(faults((name, read), |column, look| {
            let want = radii.get(column.checked_sub(SILENT)?).copied()?;
            (look.radii() != [want; 4]).then(|| format!("{:?}, not {want}", look.radii()))
        })?);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// The width of the line of a part the presets leave without one in every
/// state: `iced_aw`'s grey 1 px round a tab of a bar alone, as 0.8.2's
/// `styles::aw::tab_bar` left it; none round a tab over its pages, which
/// 0.8.2's showcase drew as iced's flat buttons; none round a side bar's
/// item, which no platform outlines, `widgets::SideBar` standing for no
/// widget of 0.8.2. `None` in the table: the theme states the line.
#[test]
fn an_unstated_line_is_the_styles_own() -> text_field::tests::TestResult {
    let (width, grey) = AW_TAB_LINE;
    let macos = Some(0.0);
    let over_pages = [None, macos, macos, macos, None, None, Some(0.0)];
    // macos-golden-gate states a selected tab's.
    let own = Some(width);
    let alone = [None, own, own, None, None, None, own];
    let table: [(&str, Read, [Option<f32>; PRESETS.len()]); 5] = [
        (
            "tab bar alone, unselected tab",
            |r| tabs(r, true, false),
            alone,
        ),
        (
            "tab bar alone, selected tab",
            |r| tabs(r, true, true),
            alone,
        ),
        (
            "tab bar over pages, unselected tab",
            |r| tabs(r, false, false),
            over_pages,
        ),
        (
            "tab bar over pages, selected tab",
            |r| tabs(r, false, true),
            over_pages,
        ),
        ("side bar, item", side_bar_items, [Some(0.0); PRESETS.len()]),
    ];
    let mut wrong = Vec::new();
    for (name, read, widths) in table {
        wrong.extend(faults((name, read), |column, look| {
            let want = widths.get(column).copied().flatten()?;
            let border = look.border();
            let fine = border.width == want && (want == 0.0 || border.color == to_color(grey));
            (!fine).then(|| format!("{border:?}, not {want} wide"))
        })?);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    for r in themes(Preset::KdeBreeze) {
        assert_eq!(tab_bar::tab_bar_look(&r, true)?.alone_tabs, None);
        assert!(
            side_bar_items(&r)?
                .iter()
                .all(|item| item.border().color != to_color(grey)),
            "kde-breeze states its items' lines"
        );
    }
    Ok(())
}

/// [`AW_TAB_LINE`] is the line `iced_aw`'s own `TabBar` has.
#[cfg(feature = "iced_aw")]
#[test]
fn the_tab_line_is_iced_aws() {
    let (width, grey) = AW_TAB_LINE;
    let grey = to_color(grey);
    let tab = iced_aw::style::tab_bar::Style::default();
    assert_eq!(
        (tab.tab_label_border_width, tab.tab_label_border_color),
        (width, grey)
    );
}
