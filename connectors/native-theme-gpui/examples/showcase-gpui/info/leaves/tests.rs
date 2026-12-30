//! What the lines say, held against what is drawn.

/// The listed buttons' lines against the look each button is drawn with, in
/// every bundled theme, light and dark: its fill, line, shadows, corners and
/// its label's and icon's colours in its lasting state (disabled, on, a
/// dialog's default, primary), at rest, under the pointer, pressed and
/// focused from a key.
#[cfg(feature = "widgets")]
mod buttons {
    use native_theme::{
        ButtonQuery, ButtonVariant, IconStated, PartStated, PartStyle, Preset, ResolvedTheme,
        TextStated, Theme, ThemeContext, WidgetState,
    };
    use native_theme_gpui::widgets::{ButtonColors, ButtonLook};
    use native_theme_gpui::{stroke_color_of, stroke_width_of, text_color_of};
    use native_theme_showcase_support::values::{Styled, ruled_style};

    use crate::info::leaves::how;
    use crate::info::stated;
    use crate::support::drawn_fill;

    /// [`how`], or a stand-in for it.
    type How = fn(&str, &str) -> Option<&'static str>;

    /// How the showcase draws a listed button.
    struct Drawn {
        /// `Button::toolbar`: `toolbar.button*` in place of `button.*`.
        toolbar: bool,
        /// Its variant and the states it never leaves.
        query: ButtonQuery,
        /// Whether a click turns it on and off, so that it has the homes of
        /// both.
        switch: bool,
    }

    /// How `id` is drawn under `r`; `None` for what is no `widgets::Button`.
    fn drawn(id: &str, r: &ResolvedTheme) -> Option<Drawn> {
        let one = |toolbar, query| Drawn {
            toolbar,
            query,
            switch: false,
        };
        let standard = ButtonQuery::default();
        let id = id
            .strip_suffix(".label")
            .or_else(|| id.strip_suffix(".icon"))
            .unwrap_or(id);
        Some(match id {
            "basic.buttons.default" | "basic.buttons.tooltip" | "basic.buttons.toggle_off" => {
                one(false, standard)
            }
            "basic.buttons.primary" => one(false, ButtonVariant::Primary.into()),
            "basic.buttons.disabled" => one(false, standard.state(WidgetState::DISABLED)),
            "basic.buttons.toggle_on" => one(false, standard.state(WidgetState::CHECKED)),
            "basic.buttons.dialog_default" => {
                let query = standard.state(WidgetState::DEFAULT);
                let own = r.button.body(query).from_state.contains(PartStated::FILL);
                one(
                    false,
                    if own {
                        query
                    } else {
                        ButtonVariant::Primary.into()
                    },
                )
            }
            "basic.icons.copy"
            | "basic.icons.paste"
            | "basic.icons.delete"
            | "chrome.toolbar.command_palette"
            | "chrome.toolbar.reload_theme"
            | "chrome.toolbar.preferences" => one(true, standard),
            "basic.icons.save" => one(true, standard.state(WidgetState::DISABLED)),
            "basic.icons.edit" => Drawn {
                switch: true,
                ..one(true, standard)
            },
            "chrome.page_tabs.menu" => one(false, ButtonQuery::flat()),
            "chrome.status_bar.toggle" => Drawn {
                switch: true,
                ..one(false, ButtonQuery::flat())
            },
            _ => return None,
        })
    }

    /// `property` of `part` as text, to be compared; "None" where it draws
    /// or states nothing.
    fn of_part(part: &PartStyle, property: &str) -> Option<String> {
        let has = |bit| part.stated.contains(bit);
        Some(match property {
            "fill" => format!("{:?}", drawn_fill(part).filter(|fill| fill.a > 0.)),
            "stroke.color" => format!("{:?}", stroke_color_of(part)),
            "stroke.width" => format!("{:?}", stroke_width_of(part)),
            "corners" => format!("{:?}", has(PartStated::CORNERS).then_some(&part.corners)),
            "shadows" => format!("{:?}", part.shadows.as_deref().unwrap_or_default()),
            _ => return None,
        })
    }

    /// A home of the list: its part with the widget, its query and its
    /// property.
    fn parsed(home: &str) -> Option<(&str, &str, &str)> {
        let (head, after) = home.split_once('(')?;
        let (query, property) = after.split_once(").")?;
        Some((head, query, property))
    }

    /// What `r` gives at `home`, as text, and whether a rule states it for
    /// the home's state; `None` for a home this test does not hold.
    fn given(r: &ResolvedTheme, home: &str) -> Option<(String, bool)> {
        let (head, query, property) = parsed(home)?;
        let (widget, part) = head.split_once('.')?;
        let (style, _) = ruled_style(r, widget, part, query).ok().flatten()?;
        match style {
            Styled::Part(part) => {
                let bit = match property {
                    "fill" => PartStated::FILL,
                    "corners" => PartStated::CORNERS,
                    "shadows" => PartStated::SHADOWS,
                    _ => PartStated::STROKE,
                };
                Some((of_part(&part, property)?, part.from_state.contains(bit)))
            }
            Styled::Text(text) if property == "color" => {
                let ruled = text.from_state.contains(TextStated::COLOR);
                Some((format!("{:?}", text_color_of(&text)), ruled))
            }
            Styled::Icon(icon) if property == "color" => {
                let colour = icon.stated.contains(IconStated::COLOR);
                let colour = colour.then(|| stated(icon.color));
                Some((format!("{colour:?}"), colour.is_some()))
            }
            _ => None,
        }
    }

    /// What `button` draws at the pointer's and the focus's state of `home`,
    /// as text.
    fn painted(r: &ResolvedTheme, button: &Drawn, home: &str) -> Option<String> {
        let (head, query, property) = parsed(home)?;
        let states = query.split(';').next().unwrap_or_default();
        let has = |name: &str| states.split('|').any(|state| state == name);
        let mut at = button.query;
        if button.switch && has("CHECKED") {
            at = at.state(at.state | WidgetState::CHECKED);
        }
        if has("FOCUS_VISIBLE") {
            at = at.state(at.state | WidgetState::FOCUS_VISIBLE);
        }
        let look = ButtonLook::of(r, at, button.toolbar).ok()?;
        let colour = |of: ButtonColors| {
            let colour = match (has("PRESSED"), has("HOVER")) {
                (true, _) => of.pressed,
                (_, true) => of.hovered,
                _ => of.rest,
            };
            (property == "color").then(|| format!("{:?}", Some(colour)))
        };
        if head.ends_with("label") {
            return colour(look.label);
        }
        if head.ends_with("icon") {
            return colour(look.icon);
        }
        let body = match (has("PRESSED"), has("HOVER")) {
            (true, _) => look.body.pressed,
            (_, true) => look.body.hovered,
            _ => look.body.rest,
        };
        of_part(&body, property)
    }

    /// The first home `text` names.
    fn named(text: &str) -> Option<&str> {
        let from = text.find("button.").map(|at| {
            let before = text.get(..at).unwrap_or_default();
            if before.ends_with("toolbar.") {
                at.saturating_sub("toolbar.".len())
            } else {
                at
            }
        })?;
        let text = text.get(from..)?;
        let close = text.find(')')?;
        let after = text.get(close..)?;
        let end = after
            .find(|c: char| !(c.is_alphanumeric() || matches!(c, ')' | '.' | '_')))
            .unwrap_or(after.len());
        text.get(..close + end)
            .map(|home| home.trim_end_matches('.'))
    }

    /// `home` with what `text`, a line after its "through ", names added to
    /// its query: the state or the variant before its " alone".
    fn through(r: &ResolvedTheme, text: &str, home: &str) -> Option<String> {
        let (which, rest) = text.split_once(" alone")?;
        if let Some(asked) = rest.strip_prefix(" where a rule states ").and_then(named)
            && !given(r, asked).is_some_and(|(_, ruled)| ruled)
        {
            return through(r, rest.split_once("through ")?.1, home);
        }
        let (head, query, property) = parsed(home)?;
        Some(match which {
            "the flat variant" => format!("{head}({query}; variant=Flat).{property}"),
            "the primary variant" => format!("{head}({query}; variant=Primary).{property}"),
            state if query == "NONE" => format!("{head}({state}).{property}"),
            state => format!("{head}({query}|{state}).{property}"),
        })
    }

    /// The home the line of `id`'s `home` says is drawn there under `r`;
    /// `None` where it says that none is.
    fn said(
        r: &ResolvedTheme,
        how: How,
        id: &str,
        home: &str,
    ) -> Result<Option<String>, &'static str> {
        let own = || Ok(Some(home.to_string()));
        let Some(line) = how(id, home) else {
            return own();
        };
        if line.starts_with("not drawn") || line.starts_with("gpui: lays out the box") {
            return Ok(None);
        }
        let states = |home: &str| given(r, home).is_some_and(|(_, ruled)| ruled);
        let none = |home: &str| given(r, home).is_some_and(|(value, _)| value == "None");
        let other = |rest: &str| {
            let (_, other) = rest
                .split_once("else ")
                .ok_or("says nothing for the theme that does not")?;
            if other.starts_with("not drawn") {
                return Ok(None);
            }
            named(other)
                .map(|home| Some(home.to_string()))
                .ok_or("names no home the theme's value then comes from")
        };
        if line.contains("where stated, else") && none(home) {
            return Ok(None);
        }
        if line.contains("where toolbar.button(NONE) states none") {
            let (_, _, property) = parsed(home).ok_or("is of no ruled home")?;
            return if none(&format!("toolbar.button(NONE).{property}")) {
                own()
            } else {
                Ok(None)
            };
        }
        if let Some((_, rest)) = line.split_once("through ")
            && let Some(home) = through(r, rest, home)
        {
            return said(r, how, id, &home);
        }
        if let Some((_, rest)) = line.split_once("where a rule states a fill for CHECKED") {
            let (head, query, _) = parsed(home).ok_or("is of no ruled home")?;
            let axes = query.split_once("; ").map(|(_, axes)| format!("; {axes}"));
            let checked = format!("{head}(CHECKED{}).fill", axes.unwrap_or_default());
            let clear = rest
                .strip_prefix(" or ")
                .filter(|or| or.contains(" is none"))
                .and_then(named)
                .is_some_and(none);
            return if states(&checked) || clear {
                own()
            } else {
                other(rest)
            };
        }
        if let Some((_, rest)) = line.split_once("where a rule states it for ") {
            return if states(home) { own() } else { other(rest) };
        }
        for (words, wanted) in [
            ("where a rule states ", true),
            ("where no rule states ", false),
        ] {
            if let Some((_, rest)) = line.split_once(words)
                && let Some(asked) = named(rest)
            {
                return if states(asked) == wanted {
                    own()
                } else {
                    other(rest)
                };
            }
        }
        own()
    }

    /// How many lines of `how` were held against a theme, and the wrong ones.
    fn held(how: How) -> (usize, Vec<String>) {
        let mut held = 0usize;
        let mut wrong = Vec::new();
        for &preset in Preset::ALL {
            for context in [ThemeContext::light(), ThemeContext::dark()] {
                let r = Theme::preset(preset).resolve(&context);
                for element in crate::elements::elements() {
                    let id = element.id.as_str();
                    let Some(button) = drawn(id, &r) else {
                        let bodies = ["button.body(", "toolbar.button("];
                        let lists = |home: &String| bodies.iter().any(|b| home.starts_with(b));
                        if id != "chrome.info.copy" && element.homes.iter().any(lists) {
                            wrong.push(format!("{id} is held by no row of this test"));
                        }
                        continue;
                    };
                    for home in &element.homes {
                        // Save's icon stands alone: the showcase greys it.
                        let save = id.starts_with("basic.icons.save");
                        if (save && home.starts_with("toolbar.button_icon"))
                            || given(&r, home).is_none()
                        {
                            continue;
                        }
                        let whose =
                            format!("{} {:?}: {id} {home}", preset.as_str(), context.scheme);
                        let line = how(id, home).unwrap_or_default();
                        let source = match said(&r, how, id, home) {
                            Ok(Some(source)) => source,
                            Ok(None) => continue,
                            Err(fault) => {
                                wrong.push(format!("{whose}: {fault}: {line}"));
                                continue;
                            }
                        };
                        held += 1;
                        let source = given(&r, &source).map(|(value, _)| value);
                        let painted = painted(&r, &button, home);
                        if source != painted {
                            wrong.push(format!(
                                "{whose}: drawn {painted:?}, said {source:?}: {line}"
                            ));
                        }
                    }
                }
            }
        }
        (held, wrong)
    }

    #[test]
    fn a_listed_buttons_lines_say_what_it_draws() {
        let (held, wrong) = held(how);
        assert!(held > 0, "no line was held against a theme");
        assert!(
            wrong.is_empty(),
            "{} lines:\n{}",
            wrong.len(),
            wrong.join("\n")
        );
    }
}

/// Without the `widgets` feature nothing theme-drawn stands in the window, and
/// no shown line says that it does.
#[cfg(not(feature = "widgets"))]
#[test]
fn no_shown_line_names_a_theme_drawn_control() {
    use super::{NO_WIDGETS, OF_BOTH, shown};

    // The showcase's own looks, which both builds have.
    let own = ["TableLook", "PanelLook"];
    let mut wrong = Vec::new();
    for element in crate::elements::elements() {
        for home in &element.homes {
            let line = shown(&element.id, home).unwrap_or_default();
            if line == NO_WIDGETS || OF_BOTH.iter().any(|both| line.contains(both)) {
                continue;
            }
            let names = line.split(|c: char| !(c.is_alphanumeric() || c == '_'));
            for name in names {
                if name == "widgets" || (name.ends_with("Look") && !own.contains(&name)) {
                    wrong.push(format!("{} {home}: {name}: {line}", element.id));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert_eq!(
        shown("basic.buttons.default", "button.body(NONE).fill"),
        Some(NO_WIDGETS)
    );
}
