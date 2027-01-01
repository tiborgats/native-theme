//! `mapping.toml` against the homes of the model itself: every home a bundled preset states, in
//! either scheme (`homes::stated_homes`, walked from the theme's serialised form), is held by a
//! row or by a `[[groups]]` entry ([`Holders`]), and neither a row nor a pattern of a group is
//! left over from a home the model no longer has.

use std::collections::{BTreeMap, BTreeSet};

use native_theme_showcase_support::homes::{canonical, stated_homes};
use native_theme_showcase_support::values::home_value;

use super::combinations;
use crate::mapping_doc::{Holder, Holders, Manifest};
use crate::mapping_tests::HAND_ONLY;

/// The homes the bundled presets state, each with the presets and schemes that state it.
fn stated() -> Result<BTreeMap<String, Vec<String>>, Box<dyn std::error::Error>> {
    let mut stated: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for c in &combinations()? {
        for home in stated_homes(&c.json) {
            stated.entry(home).or_default().push(c.label());
        }
    }
    Ok(stated)
}

/// Whether `home` is one no row holds by the table of homes' own word.
fn is_hand_only(home: &str) -> bool {
    HAND_ONLY.iter().any(|(hand, _)| *hand == home)
}

/// Every home a bundled preset states is held by a row, by its own or that of the entry it is a
/// field of, or by a group. Without it a home new to the model, or newly stated by a preset,
/// would reach no row, and Widget Info would know nothing of what becomes of it.
#[test]
fn every_home_a_preset_states_is_held() -> Result<(), Box<dyn std::error::Error>> {
    let manifest = Manifest::load();
    let holders = Holders::new(&manifest);
    let stated = stated()?;
    assert!(!stated.is_empty(), "the presets state no home");
    let unheld: Vec<String> = stated
        .iter()
        .filter(|(home, _)| !is_hand_only(home) && holders.of(home).is_none())
        .map(|(home, on)| format!("{home} ({})", on.join(", ")))
        .collect();
    assert!(
        unheld.is_empty(),
        "{} homes the presets state and mapping.toml lacks; a home the build writes gets a row \
         with its sinks, any other a row or a pattern of [[groups]] with its verdict:\n{}",
        unheld.len(),
        unheld.join("\n")
    );
    Ok(())
}

/// Every pattern of a group holds a home a bundled preset states, no row and no earlier pattern
/// holding it first, and every home a row holds beside its own (`also`) is stated by one.
/// Without it a pattern would stay, and hide the next home of its shape, once its homes have
/// rows or are gone.
#[test]
fn every_pattern_of_a_group_holds_a_home() -> Result<(), Box<dyn std::error::Error>> {
    let manifest = Manifest::load();
    let holders = Holders::new(&manifest);
    let stated = stated()?;
    let mut holding: BTreeSet<(usize, &str)> = BTreeSet::new();
    for home in stated.keys() {
        if let Some(Holder::Group(n, pattern)) = holders.of(home) {
            holding.insert((n, pattern));
        }
    }
    let mut idle = Vec::new();
    for (n, group) in manifest.groups.iter().enumerate() {
        for pattern in &group.patterns {
            if !holding.contains(&(n, pattern.as_str())) {
                idle.push(format!("group {n}: `{pattern}` holds no stated home"));
            }
        }
    }
    let named: BTreeSet<String> = stated.keys().map(|home| canonical(home)).collect();
    for (home, row) in &manifest.rows {
        for also in &row.also {
            if !named.contains(&canonical(also)) {
                idle.push(format!("{home}: also {also}, which no preset states"));
            }
        }
    }
    assert!(idle.is_empty(), "{}", idle.join("\n"));
    Ok(())
}

/// Every row's key is a home of the model, read on a bundled preset as Widget Info reads it,
/// stated there or not. Without it a row would outlive the field it was written for.
#[test]
fn every_row_s_key_is_a_home_of_the_model() -> Result<(), Box<dyn std::error::Error>> {
    let manifest = Manifest::load();
    let combinations = combinations()?;
    let mut problems = Vec::new();
    for home in manifest.rows.keys() {
        let mut why = BTreeSet::new();
        let read = combinations.iter().any(|c| {
            home_value(home, &c.resolved, &c.json, &|_, font| font.family.clone())
                .map_err(|e| why.insert(e))
                .is_ok()
        });
        if !read {
            problems.push(format!("{home}: {why:?}"));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    Ok(())
}
