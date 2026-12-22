//! A face's `GSUB` read for the auto-hinter's coverage (K251): the lookups FreeType's
//! auto-hinter asks HarfBuzz for under a script and a feature, and the glyphs their
//! substitutions reach, as HarfBuzz collects them (`hb_ot_layout_collect_lookups`,
//! `hb_ot_layout_lookup_collect_glyphs`, `hb_ot_layout_lookups_substitute_closure`). Written
//! from HarfBuzz 15.2.0's behaviour (`hb-ot-layout.cc`, `hb-ot-layout-gsubgpos.hh`,
//! `hb-limits.hh`, `OT/Layout/GSUB/*.hh`); no code taken from it.
//!
//! HarfBuzz's closure follows a contextual lookup's rules only where their context lies in the
//! glyphs reached so far; this reader does not follow contexts, and gives two bounds instead:
//! the glyphs the closure reaches at least ([`Gsub::reached_at_least`], the substitutions that
//! need no context, applied in HarfBuzz's rounds and order, and only where HarfBuzz's limits
//! on the work of one closure cannot cut it short) and the glyphs it reaches at most
//! ([`Gsub::reached_at_most`], every substitution of every lookup it can reach, applied to
//! every glyph reached, contexts ignored). Data this cannot read, a coverage that is not in
//! order, an extension of mixed or extended types and feature variations make the table
//! unreadable here (`None`).

use std::collections::BTreeSet;

/// HarfBuzz's limit on the scripts one feature collection visits (`HB_MAX_SCRIPTS`).
const MAX_SCRIPTS: u32 = 500;
/// HarfBuzz's limit on the language systems one feature collection visits (`HB_MAX_LANGSYS`).
const MAX_LANGSYS: u32 = 2_000;
/// HarfBuzz's limit on the feature indices one feature collection adds
/// (`HB_MAX_FEATURE_INDICES`).
const MAX_FEATURE_INDICES: u64 = 8_000;
/// HarfBuzz's limit on the lookups one round of a closure visits
/// (`HB_MAX_LOOKUP_VISIT_COUNT`).
const MAX_LOOKUP_VISITS: usize = 35_000;
/// The rounds of one closure: HarfBuzz goes on while the glyphs grow and the rounds before
/// the one just done number at most `HB_CLOSURE_MAX_STAGES`, 16.
const CLOSURE_ROUNDS: u64 = 18;
/// HarfBuzz's budget of one closure, in records walked (`HB_BUDGET_LAYOUT_CLOSURE`, 2^28).
const CLOSURE_BUDGET: u64 = 1 << 28;
/// The most glyphs a glyph set holds (glyph ids are 16-bit).
const GLYPH_IDS: u64 = 65_536;
/// A coverage of this many glyphs gives no single substitution of the first format
/// (HarfBuzz's `single_subst_closure`: the population against the 16-bit mask).
const SINGLE_DELTA_MASK: usize = 0xFFFF;
/// `LangSys.requiredFeatureIndex` where there is none.
const NO_REQUIRED_FEATURE: u16 = 0xFFFF;
/// The lookup flag of a lookup followed by a mark filtering set.
const USE_MARK_FILTERING_SET: u16 = 0x0010;

// Lookup types.
const SINGLE: u16 = 1;
const MULTIPLE: u16 = 2;
const ALTERNATE: u16 = 3;
const LIGATURE: u16 = 4;
const CONTEXT: u16 = 5;
const CHAIN_CONTEXT: u16 = 6;
const EXTENSION: u16 = 7;
const REVERSE_CHAIN: u16 = 8;

/// A ligature: its components after the first, and its glyph.
type Ligature = (Vec<u16>, u16);

/// One substitution subtable, as the glyphs it takes and gives.
#[derive(Debug)]
enum Subtable {
    /// A single substitution: each input glyph and its output. `refusable` where HarfBuzz may
    /// refuse the subtable (a delta whose coverage holds a run of consecutive glyphs longer
    /// than the delta, which it takes for a table that could grow without end).
    Single {
        pairs: Vec<(u16, u16)>,
        refusable: bool,
    },
    /// A multiple or an alternate substitution: each input glyph and the glyphs it gives.
    Many(Vec<(u16, Vec<u16>)>),
    /// A ligature substitution: each first glyph and its ligatures, each the components after
    /// the first and the ligature glyph.
    Ligatures(Vec<(u16, Vec<Ligature>)>),
    /// A reverse chaining substitution, without its context: each input glyph and its output.
    Reverse(Vec<(u16, u16)>),
}

/// One lookup, with the bounds of the work HarfBuzz's closure does on it.
#[derive(Debug, Default)]
struct Lookup {
    subtables: Vec<Subtable>,
    /// A contextual lookup (types 5 and 6), which recurses into `nested`.
    contextual: bool,
    /// The lookups its rules name.
    nested: Vec<u16>,
    /// The lookup records of its rules, each rule set counted as often as it is named: the
    /// most recursions one visit makes.
    records: u64,
    /// The most budget one visit spends.
    walk: u64,
    /// The most glyphs it outputs.
    outputs: u64,
}

/// A face's `GSUB` table.
#[derive(Debug)]
pub(super) struct Gsub<'a> {
    data: &'a [u8],
    scripts: usize,
    features: usize,
    lookups: Vec<Lookup>,
    glyphs: usize,
}

/// What one feature collection has visited, with HarfBuzz's counts.
#[derive(Debug, Default)]
struct Collection {
    scripts: BTreeSet<usize>,
    languages: BTreeSet<usize>,
    script_count: u32,
    language_count: u32,
    feature_index_count: u64,
    /// The feature indices a feature tag allows, `None` for all.
    filter: Option<BTreeSet<u16>>,
    features: BTreeSet<u16>,
}

impl<'a> Gsub<'a> {
    /// The table `data` of a face of `glyphs` glyphs; `None` where it does not read.
    pub(super) fn parse(data: &'a [u8], glyphs: u16) -> Option<Self> {
        let major = u16_at(data, 0)?;
        let minor = u16_at(data, 2)?;
        if major != 1 {
            return None;
        }
        if minor >= 1 && u32_at(data, 10)? != 0 {
            return None;
        }
        let mut gsub = Self {
            data,
            scripts: usize::from(u16_at(data, 4)?),
            features: usize::from(u16_at(data, 6)?),
            lookups: Vec::new(),
            glyphs: usize::from(glyphs),
        };
        let list = usize::from(u16_at(data, 8)?);
        let count = u16_at(data, list)?;
        for index in 0..count {
            let lookup = match gsub.link(list, record(list, 2, index)?)? {
                Some(at) => gsub.lookup(at)?,
                None => Lookup::default(),
            };
            gsub.lookups.push(lookup);
        }
        Some(gsub)
    }

    /// The lookups of the features under the first of `scripts` found and each after it, in
    /// every language system: all features, or those of tag `feature`; `None` where the table
    /// does not read.
    pub(super) fn lookups(
        &self,
        scripts: &[[u8; 4]],
        feature: Option<[u8; 4]>,
    ) -> Option<BTreeSet<u16>> {
        let mut collection = Collection::default();
        if let Some(tag) = feature {
            let mut filter = BTreeSet::new();
            let count = u16_at(self.data, self.features)?;
            for index in 0..count {
                let at = record(self.features, 6, index)?;
                if self.data.get(at..at.checked_add(4)?)? == tag.as_slice() {
                    filter.insert(index);
                }
            }
            collection.filter = Some(filter);
        }
        for &tag in scripts {
            if let Some(script) = self.script(tag)? {
                self.collect_script(&mut collection, script)?;
            }
        }
        let mut lookups = BTreeSet::new();
        let count = u16_at(self.data, self.features)?;
        for &index in &collection.features {
            if index >= count {
                continue;
            }
            let Some(feature) = self.link(
                self.features,
                record(self.features, 6, index)?.checked_add(4)?,
            )?
            else {
                continue;
            };
            let indices = u16_at(self.data, feature.checked_add(2)?)?;
            for i in 0..indices {
                lookups.insert(u16_at(self.data, record(feature, 2, i)?.checked_add(2)?)?);
            }
        }
        Some(lookups)
    }

    /// The glyphs the closure of `lookups` from `seed` reaches at least (a glyph `true`); the
    /// seed alone where HarfBuzz's limits could cut the closure short.
    pub(super) fn reached_at_least(&self, lookups: &BTreeSet<u16>, seed: &[bool]) -> Vec<bool> {
        let mut glyphs = seed.to_vec();
        if !self.closure_completes(lookups) {
            return glyphs;
        }
        for _ in 0..CLOSURE_ROUNDS {
            let mut grew = false;
            for &index in lookups {
                let Some(lookup) = self.lookups.get(usize::from(index)) else {
                    continue;
                };
                if lookup.contextual {
                    continue;
                }
                let mut output = Vec::new();
                for subtable in &lookup.subtables {
                    match subtable {
                        Subtable::Single {
                            refusable: true, ..
                        }
                        | Subtable::Reverse(_) => {}
                        _ => outputs(subtable, &glyphs, &mut output),
                    }
                }
                for glyph in output {
                    if let Some(slot) = glyphs.get_mut(usize::from(glyph)) {
                        grew |= !*slot;
                        *slot = true;
                    }
                }
            }
            if !grew {
                break;
            }
        }
        glyphs
    }

    /// The glyphs the closure of `lookups` from `seed` reaches at most: every substitution of
    /// every lookup they and their rules name, applied until nothing grows.
    pub(super) fn reached_at_most(&self, lookups: &BTreeSet<u16>, seed: &[bool]) -> Vec<bool> {
        let reachable = self.reachable(lookups);
        let mut glyphs = seed.to_vec();
        loop {
            let mut grew = false;
            for &index in &reachable {
                let Some(lookup) = self.lookups.get(usize::from(index)) else {
                    continue;
                };
                let mut output = Vec::new();
                for subtable in &lookup.subtables {
                    outputs(subtable, &glyphs, &mut output);
                }
                for glyph in output {
                    if let Some(slot) = glyphs.get_mut(usize::from(glyph)) {
                        grew |= !*slot;
                        *slot = true;
                    }
                }
            }
            if !grew {
                return glyphs;
            }
        }
    }

    /// Every glyph `lookups` and the lookups their rules name can output, whatever their
    /// input: what HarfBuzz's collection of their output glyphs gives at most.
    pub(super) fn outputs_at_most(&self, lookups: &BTreeSet<u16>) -> Vec<bool> {
        let mut glyphs = vec![false; self.glyphs];
        for index in self.reachable(lookups) {
            let Some(lookup) = self.lookups.get(usize::from(index)) else {
                continue;
            };
            let mut output = Vec::new();
            for subtable in &lookup.subtables {
                all_outputs(subtable, &mut output);
            }
            for glyph in output {
                if let Some(slot) = glyphs.get_mut(usize::from(glyph)) {
                    *slot = true;
                }
            }
        }
        glyphs
    }

    /// `lookups` and every lookup their rules name, and theirs.
    fn reachable(&self, lookups: &BTreeSet<u16>) -> BTreeSet<u16> {
        let mut reachable = lookups.clone();
        let mut pending: Vec<u16> = lookups.iter().copied().collect();
        while let Some(index) = pending.pop() {
            let Some(lookup) = self.lookups.get(usize::from(index)) else {
                continue;
            };
            for &nested in &lookup.nested {
                if reachable.insert(nested) {
                    pending.push(nested);
                }
            }
        }
        reachable
    }

    /// Whether HarfBuzz's closure of `lookups` runs to its end: one round visits no more
    /// lookups than its limit, no rule recurses into a lookup that recurses again, and every
    /// round together spends no more than its budget (bounded from above: each visit's walk,
    /// and for each recursion the glyphs it charges and the walk of the lookup it enters).
    fn closure_completes(&self, lookups: &BTreeSet<u16>) -> bool {
        if lookups.len() > MAX_LOOKUP_VISITS {
            return false;
        }
        let glyphs = u64::try_from(self.glyphs).unwrap_or(u64::MAX);
        let mut round: u64 = 0;
        for &index in lookups {
            let Some(lookup) = self.lookups.get(usize::from(index)) else {
                continue;
            };
            round = round.saturating_add(lookup.walk);
            if !lookup.contextual {
                continue;
            }
            let (mut walk, mut output) = (0_u64, 0_u64);
            for &nested in &lookup.nested {
                let Some(nested) = self.lookups.get(usize::from(nested)) else {
                    continue;
                };
                if nested.contextual {
                    return false;
                }
                walk = walk.max(nested.walk);
                output = output.saturating_add(nested.outputs);
            }
            let recursion = glyphs
                .saturating_add(output.min(GLYPH_IDS).saturating_mul(2))
                .saturating_add(walk);
            round = round.saturating_add(lookup.records.saturating_mul(recursion));
        }
        round.saturating_mul(CLOSURE_ROUNDS) <= CLOSURE_BUDGET
    }

    /// The script of tag `tag`, found as HarfBuzz finds it (a binary search of the script
    /// list); `Some(None)` where there is none.
    fn script(&self, tag: [u8; 4]) -> Option<Option<usize>> {
        let key = u32::from_be_bytes(tag);
        let count = i64::from(u16_at(self.data, self.scripts)?);
        let (mut min, mut max) = (0_i64, count.checked_sub(1)?);
        while min <= max {
            let mid = min.checked_add(max)?.checked_div(2)?;
            let at = record(self.scripts, 6, u16::try_from(mid).ok()?)?;
            let found = u32_at(self.data, at)?;
            if key < found {
                max = mid.checked_sub(1)?;
            } else if key > found {
                min = mid.checked_add(1)?;
            } else {
                return self.link(self.scripts, at.checked_add(4)?);
            }
        }
        Some(None)
    }

    /// Collects the features of the script at `script`: its default language system and
    /// each other.
    fn collect_script(&self, collection: &mut Collection, script: usize) -> Option<()> {
        let default = u16_at(self.data, script)?;
        let count = u16_at(self.data, script.checked_add(2)?)?;
        if default == 0 && count == 0 {
            return Some(());
        }
        let visits = collection.script_count;
        collection.script_count = visits.saturating_add(1);
        if visits > MAX_SCRIPTS || !collection.scripts.insert(script) {
            return Some(());
        }
        if default != 0 {
            self.collect_language(collection, script.checked_add(usize::from(default))?)?;
        }
        for index in 0..count {
            let at = record(script, 6, index)?.checked_add(2)?;
            if let Some(language) = self.link(script, at.checked_add(4)?)? {
                self.collect_language(collection, language)?;
            }
        }
        Some(())
    }

    /// Collects the features of the language system at `language`.
    fn collect_language(&self, collection: &mut Collection, language: usize) -> Option<()> {
        let required = u16_at(self.data, language.checked_add(2)?)?;
        let count = u16_at(self.data, language.checked_add(4)?)?;
        if required == NO_REQUIRED_FEATURE && count == 0 {
            return Some(());
        }
        let visits = collection.language_count;
        collection.language_count = visits.saturating_add(1);
        if visits > MAX_LANGSYS || !collection.languages.insert(language) {
            return Some(());
        }
        let index =
            |i: u16| -> Option<u16> { u16_at(self.data, record(language, 2, i)?.checked_add(4)?) };
        match &mut collection.filter {
            None => {
                if required != NO_REQUIRED_FEATURE && collection.add_feature_indices(1) {
                    collection.features.insert(required);
                }
                if collection.add_feature_indices(u64::from(count)) {
                    for i in 0..count {
                        collection.features.insert(index(i)?);
                    }
                }
            }
            Some(filter) => {
                if filter.is_empty() {
                    return Some(());
                }
                for i in 0..count {
                    let feature = index(i)?;
                    if filter.remove(&feature) {
                        collection.features.insert(feature);
                    }
                }
            }
        }
        Some(())
    }

    /// The lookup at `at`.
    fn lookup(&self, at: usize) -> Option<Lookup> {
        let kind = u16_at(self.data, at)?;
        let flag = u16_at(self.data, at.checked_add(2)?)?;
        let count = u16_at(self.data, at.checked_add(4)?)?;
        if flag & USE_MARK_FILTERING_SET != 0 {
            u16_at(self.data, record(at.checked_add(4)?, 2, count)?)?;
        }
        let mut lookup = Lookup::default();
        let mut extended = None;
        for index in 0..count {
            let Some(subtable) = self.link(at, record(at, 2, index)?.checked_add(4)?)? else {
                continue;
            };
            let (kind, subtable) = if kind == EXTENSION {
                if u16_at(self.data, subtable)? != 1 {
                    continue;
                }
                let inner = u16_at(self.data, subtable.checked_add(2)?)?;
                if inner == EXTENSION || extended.is_some_and(|kind| kind != inner) {
                    return None;
                }
                extended = Some(inner);
                lookup.walk = lookup.walk.saturating_add(1);
                let offset = usize::try_from(u32_at(self.data, subtable.checked_add(4)?)?).ok()?;
                if offset == 0 {
                    continue;
                }
                (inner, subtable.checked_add(offset)?)
            } else {
                (kind, subtable)
            };
            self.subtable(&mut lookup, kind, subtable)?;
        }
        Some(lookup)
    }

    /// Reads the subtable at `at` of lookup type `kind` into `lookup`.
    fn subtable(&self, lookup: &mut Lookup, kind: u16, at: usize) -> Option<()> {
        let format = u16_at(self.data, at)?;
        let mut walk = Walk::default();
        let subtable = match (kind, format) {
            (SINGLE, 1) => {
                let coverage = self.coverage(at, 2, &mut walk)?;
                let delta = u16_at(self.data, at.checked_add(4)?)?;
                let pairs = if coverage.len() >= SINGLE_DELTA_MASK || delta == 0 {
                    Vec::new()
                } else {
                    coverage
                        .iter()
                        .map(|&glyph| (glyph, glyph.wrapping_add(delta)))
                        .collect()
                };
                // the delta as a signed number, how far it moves a glyph
                let distance = u32::from(delta.min(delta.wrapping_neg()));
                let refusable = longest_run(&coverage) > distance;
                Some(Subtable::Single { pairs, refusable })
            }
            (SINGLE, 2) => {
                let coverage = self.coverage(at, 2, &mut walk)?;
                let substitutes = self.glyph_array(at.checked_add(4)?, &mut walk)?;
                let pairs = coverage.into_iter().zip(substitutes).collect();
                Some(Subtable::Single {
                    pairs,
                    refusable: false,
                })
            }
            (MULTIPLE | ALTERNATE, 1) => {
                let coverage = self.coverage(at, 2, &mut walk)?;
                let sets = self.offsets(at, 4, &mut walk)?;
                let mut many = Vec::new();
                for (glyph, set) in coverage.into_iter().zip(sets) {
                    let glyphs = match set {
                        Some(set) => self.glyph_array(set, &mut walk)?,
                        None => Vec::new(),
                    };
                    many.push((glyph, glyphs));
                }
                Some(Subtable::Many(many))
            }
            (LIGATURE, 1) => {
                let coverage = self.coverage(at, 2, &mut walk)?;
                let sets = self.offsets(at, 4, &mut walk)?;
                let mut ligatures = Vec::new();
                for (glyph, set) in coverage.into_iter().zip(sets) {
                    let mut set_ligatures = Vec::new();
                    if let Some(set) = set {
                        for ligature in self.offsets(set, 0, &mut walk)?.into_iter().flatten() {
                            let glyph = u16_at(self.data, ligature)?;
                            let count = u16_at(self.data, ligature.checked_add(2)?)?;
                            let rest = self.glyphs_at(
                                ligature.checked_add(4)?,
                                count.saturating_sub(1),
                                &mut walk,
                            )?;
                            set_ligatures.push((rest, glyph));
                        }
                    }
                    ligatures.push((glyph, set_ligatures));
                }
                Some(Subtable::Ligatures(ligatures))
            }
            (CONTEXT | CHAIN_CONTEXT, 1..=3) => {
                lookup.contextual = true;
                self.context(lookup, kind == CHAIN_CONTEXT, format, at, &mut walk)?;
                None
            }
            (REVERSE_CHAIN, 1) => {
                let coverage = self.coverage(at, 2, &mut walk)?;
                let backtrack = self.offsets(at, 4, &mut walk)?;
                let after_backtrack = after_array(at.checked_add(4)?, backtrack.len())?;
                for coverage in backtrack.into_iter().flatten() {
                    self.coverage_at(coverage, &mut walk)?;
                }
                let lookahead = self.offsets_at(at, after_backtrack, &mut walk)?;
                let after_lookahead = after_array(after_backtrack, lookahead.len())?;
                for coverage in lookahead.into_iter().flatten() {
                    self.coverage_at(coverage, &mut walk)?;
                }
                let substitutes = self.glyph_array(after_lookahead, &mut walk)?;
                Some(Subtable::Reverse(
                    coverage.into_iter().zip(substitutes).collect(),
                ))
            }
            // HarfBuzz reads no other type or format
            _ => None,
        };
        let glyphs = u64::try_from(self.glyphs).ok()?;
        lookup.walk = lookup
            .walk
            .saturating_add(2)
            .saturating_add(glyphs)
            .saturating_add(walk.records.saturating_mul(3));
        if let Some(subtable) = subtable {
            let mut output = Vec::new();
            all_outputs(&subtable, &mut output);
            lookup.outputs = lookup
                .outputs
                .saturating_add(u64::try_from(output.len()).ok()?);
            lookup.subtables.push(subtable);
        }
        Some(())
    }

    /// Reads a contextual subtable (`chain` for type 6) of `format` at `at`: the lookups its
    /// rules name, and its records and walk.
    fn context(
        &self,
        lookup: &mut Lookup,
        chain: bool,
        format: u16,
        at: usize,
        walk: &mut Walk,
    ) -> Option<()> {
        match format {
            1 | 2 => {
                self.coverage(at, 2, walk)?;
                let sets_at = if format == 1 {
                    4
                } else {
                    let class_defs: u16 = if chain { 3 } else { 1 };
                    for i in 0..class_defs {
                        if let Some(class_def) = self.link(
                            at,
                            at.checked_add(4)?
                                .checked_add(usize::from(i).checked_mul(2)?)?,
                        )? {
                            self.class_def(class_def, walk)?;
                        }
                    }
                    4_usize.checked_add(usize::from(class_defs).checked_mul(2)?)?
                };
                for set in self.offsets(at, sets_at, walk)?.into_iter().flatten() {
                    for rule in self.offsets(set, 0, walk)?.into_iter().flatten() {
                        self.rule(lookup, chain, rule, walk)?;
                    }
                }
            }
            _ => {
                let mut position = at.checked_add(2)?;
                let sequences: u16 = if chain { 3 } else { 1 };
                if chain {
                    for _ in 0..sequences {
                        let coverages = self.offsets_at(at, position, walk)?;
                        position = after_array(position, coverages.len())?;
                        for coverage in coverages.into_iter().flatten() {
                            self.coverage_at(coverage, walk)?;
                        }
                    }
                    self.records(lookup, position, walk)?;
                } else {
                    let count = u16_at(self.data, position)?;
                    let records = u16_at(self.data, position.checked_add(2)?)?;
                    walk.add(u64::from(count).saturating_add(u64::from(records)));
                    let coverages_at = position.checked_add(4)?;
                    for i in 0..count {
                        let at_offset = coverages_at.checked_add(usize::from(i).checked_mul(2)?)?;
                        if let Some(coverage) = self.link(at, at_offset)? {
                            self.coverage_at(coverage, walk)?;
                        }
                    }
                    let records_at =
                        coverages_at.checked_add(usize::from(count).checked_mul(2)?)?;
                    self.lookup_records(lookup, records_at, records, walk)?;
                }
            }
        }
        Some(())
    }

    /// Reads a rule of a contextual subtable's first or second format at `at`.
    fn rule(&self, lookup: &mut Lookup, chain: bool, at: usize, walk: &mut Walk) -> Option<()> {
        if chain {
            let mut position = at;
            for sequence in 0..3 {
                let count = u16_at(self.data, position)?;
                // the input sequence lists the glyphs after the first
                let listed = if sequence == 1 {
                    count.saturating_sub(1)
                } else {
                    count
                };
                walk.add(u64::from(count).saturating_add(1));
                position = position
                    .checked_add(2)?
                    .checked_add(usize::from(listed).checked_mul(2)?)?;
                if position > self.data.len() {
                    return None;
                }
            }
            self.records(lookup, position, walk)
        } else {
            let count = u16_at(self.data, at)?;
            let records = u16_at(self.data, at.checked_add(2)?)?;
            walk.add(
                u64::from(count)
                    .saturating_add(u64::from(records))
                    .saturating_add(1),
            );
            let records_at = at
                .checked_add(4)?
                .checked_add(usize::from(count.saturating_sub(1)).checked_mul(2)?)?;
            self.lookup_records(lookup, records_at, records, walk)
        }
    }

    /// Reads a count of lookup records at `at` and the records after it.
    fn records(&self, lookup: &mut Lookup, at: usize, walk: &mut Walk) -> Option<()> {
        let count = u16_at(self.data, at)?;
        self.lookup_records(lookup, at.checked_add(2)?, count, walk)
    }

    /// Reads `count` lookup records at `at`.
    fn lookup_records(
        &self,
        lookup: &mut Lookup,
        at: usize,
        count: u16,
        walk: &mut Walk,
    ) -> Option<()> {
        walk.add(u64::from(count));
        lookup.records = lookup.records.saturating_add(u64::from(count));
        for i in 0..count {
            let record = at.checked_add(usize::from(i).checked_mul(4)?)?;
            lookup
                .nested
                .push(u16_at(self.data, record.checked_add(2)?)?);
        }
        Some(())
    }

    /// The coverage whose offset from `base` lies at `base + at`; empty for a null offset.
    fn coverage(&self, base: usize, at: usize, walk: &mut Walk) -> Option<Vec<u16>> {
        match self.link(base, base.checked_add(at)?)? {
            Some(coverage) => self.coverage_at(coverage, walk),
            None => Some(Vec::new()),
        }
    }

    /// The glyphs of the coverage at `at`, in order; `None` where they are not in order, or
    /// a range's coverage index is not the count before it.
    fn coverage_at(&self, at: usize, walk: &mut Walk) -> Option<Vec<u16>> {
        let format = u16_at(self.data, at)?;
        let count = u16_at(self.data, at.checked_add(2)?)?;
        walk.add(u64::from(count).saturating_add(1));
        let mut glyphs: Vec<u16> = Vec::new();
        match format {
            1 => {
                for glyph in self.glyphs_at(at.checked_add(4)?, count, walk)? {
                    if glyphs.last().is_some_and(|&last| last >= glyph) {
                        return None;
                    }
                    glyphs.push(glyph);
                }
            }
            2 => {
                for i in 0..count {
                    let range = at
                        .checked_add(4)?
                        .checked_add(usize::from(i).checked_mul(6)?)?;
                    let start = u16_at(self.data, range)?;
                    let end = u16_at(self.data, range.checked_add(2)?)?;
                    let index = usize::from(u16_at(self.data, range.checked_add(4)?)?);
                    if start > end
                        || glyphs.last().is_some_and(|&last| last >= start)
                        || index != glyphs.len()
                    {
                        return None;
                    }
                    glyphs.extend(start..=end);
                }
            }
            // HarfBuzz reads no other format: an empty coverage
            _ => {}
        }
        Some(glyphs)
    }

    /// Checks the class definition at `at` reads, and counts its records.
    fn class_def(&self, at: usize, walk: &mut Walk) -> Option<()> {
        let format = u16_at(self.data, at)?;
        let (count, size, start) = match format {
            1 => (u16_at(self.data, at.checked_add(4)?)?, 2, 6),
            2 => (u16_at(self.data, at.checked_add(2)?)?, 6, 4),
            _ => return Some(()),
        };
        walk.add(u64::from(count).saturating_add(1).saturating_mul(2));
        let end = at
            .checked_add(start)?
            .checked_add(usize::from(count).checked_mul(size)?)?;
        (end <= self.data.len()).then_some(())
    }

    /// The glyphs of a count-prefixed glyph array at `at`.
    fn glyph_array(&self, at: usize, walk: &mut Walk) -> Option<Vec<u16>> {
        let count = u16_at(self.data, at)?;
        walk.add(1);
        self.glyphs_at(at.checked_add(2)?, count, walk)
    }

    /// `count` glyph ids at `at`.
    fn glyphs_at(&self, at: usize, count: u16, walk: &mut Walk) -> Option<Vec<u16>> {
        walk.add(u64::from(count));
        (0..count)
            .map(|i| u16_at(self.data, at.checked_add(usize::from(i).checked_mul(2)?)?))
            .collect()
    }

    /// The count-prefixed offsets at `base + at`, each from `base`, `None` for a null one.
    fn offsets(&self, base: usize, at: usize, walk: &mut Walk) -> Option<Vec<Option<usize>>> {
        self.offsets_at(base, base.checked_add(at)?, walk)
    }

    /// The count-prefixed offsets at `at`, each from `base`.
    fn offsets_at(&self, base: usize, at: usize, walk: &mut Walk) -> Option<Vec<Option<usize>>> {
        let count = u16_at(self.data, at)?;
        walk.add(u64::from(count).saturating_add(1));
        (0..count)
            .map(|i| self.link(base, record(at, 2, i)?))
            .collect()
    }

    /// The 16-bit offset at `at` taken from `base`: `Some(None)` for a null one.
    fn link(&self, base: usize, at: usize) -> Option<Option<usize>> {
        match u16_at(self.data, at)? {
            0 => Some(None),
            offset => Some(Some(base.checked_add(usize::from(offset))?)),
        }
    }
}

impl Collection {
    /// Adds `count` to the feature indices taken and tells whether they are still within
    /// HarfBuzz's limit.
    fn add_feature_indices(&mut self, count: u64) -> bool {
        self.feature_index_count = self.feature_index_count.saturating_add(count);
        self.feature_index_count <= MAX_FEATURE_INDICES
    }
}

/// The budget a subtable's visit spends, counted while it is read.
#[derive(Debug, Default)]
struct Walk {
    records: u64,
}

impl Walk {
    fn add(&mut self, records: u64) {
        self.records = self.records.saturating_add(records);
    }
}

/// The glyphs `subtable` outputs for the input glyphs in `glyphs`, into `output`.
fn outputs(subtable: &Subtable, glyphs: &[bool], output: &mut Vec<u16>) {
    let has = |glyph: u16| glyphs.get(usize::from(glyph)) == Some(&true);
    match subtable {
        Subtable::Single { pairs, .. } | Subtable::Reverse(pairs) => output.extend(
            pairs
                .iter()
                .filter(|&&(input, _)| has(input))
                .map(|&(_, glyph)| glyph),
        ),
        Subtable::Many(sets) => {
            for (input, set) in sets {
                if has(*input) {
                    output.extend_from_slice(set);
                }
            }
        }
        Subtable::Ligatures(sets) => {
            for (first, ligatures) in sets {
                if !has(*first) {
                    continue;
                }
                for (rest, ligature) in ligatures {
                    if rest.iter().all(|&glyph| has(glyph)) {
                        output.push(*ligature);
                    }
                }
            }
        }
    }
}

/// Every glyph `subtable` can output, into `output`.
fn all_outputs(subtable: &Subtable, output: &mut Vec<u16>) {
    match subtable {
        Subtable::Single { pairs, .. } | Subtable::Reverse(pairs) => {
            output.extend(pairs.iter().map(|&(_, glyph)| glyph));
        }
        Subtable::Many(sets) => {
            for (_, set) in sets {
                output.extend_from_slice(set);
            }
        }
        Subtable::Ligatures(sets) => {
            for (_, ligatures) in sets {
                output.extend(ligatures.iter().map(|&(_, ligature)| ligature));
            }
        }
    }
}

/// The longest run of consecutive glyph ids in `glyphs` (in order).
fn longest_run(glyphs: &[u16]) -> u32 {
    let (mut longest, mut run, mut last) = (0_u32, 0_u32, None::<u16>);
    for &glyph in glyphs {
        run = match last {
            Some(last) if last.checked_add(1) == Some(glyph) => run.saturating_add(1),
            _ => 1,
        };
        longest = longest.max(run);
        last = Some(glyph);
    }
    longest
}

/// Where a count-prefixed array of `count` 16-bit items at `at` ends.
fn after_array(at: usize, count: usize) -> Option<usize> {
    at.checked_add(2)?.checked_add(count.checked_mul(2)?)
}

/// The place of item `index` of an array of `size`-byte records after a 16-bit count at `at`.
fn record(at: usize, size: usize, index: u16) -> Option<usize> {
    at.checked_add(2)?
        .checked_add(usize::from(index).checked_mul(size)?)
}

/// The big-endian 16-bit number at `at`.
pub(super) fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    let bytes = data.get(at..at.checked_add(2)?)?;
    Some(u16::from_be_bytes(bytes.try_into().ok()?))
}

/// The big-endian 32-bit number at `at`.
pub(super) fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    let bytes = data.get(at..at.checked_add(4)?)?;
    Some(u32::from_be_bytes(bytes.try_into().ok()?))
}

/// Hand-built `GSUB` tables.
#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]
pub(super) mod build {
    /// `words` as big-endian bytes.
    pub(in super::super) fn words(words: &[u16]) -> Vec<u8> {
        words.iter().flat_map(|word| word.to_be_bytes()).collect()
    }

    fn offset(bytes: usize) -> u16 {
        u16::try_from(bytes).expect("a 16-bit offset")
    }

    fn count(items: usize) -> u16 {
        u16::try_from(items).expect("a 16-bit count")
    }

    /// A coverage of the first format.
    fn coverage(glyphs: &[u16]) -> Vec<u8> {
        let mut table = words(&[1, count(glyphs.len())]);
        table.extend(words(glyphs));
        table
    }

    /// A single substitution of the first format: `glyphs` each moved by `delta`.
    pub(in super::super) fn single_delta(glyphs: &[u16], delta: u16) -> Vec<u8> {
        let mut table = words(&[1, 6, delta]);
        table.extend(coverage(glyphs));
        table
    }

    /// A single substitution of the second format: each pair's glyph to its other.
    pub(in super::super) fn single(pairs: &[(u16, u16)]) -> Vec<u8> {
        let header = 6 + 2 * pairs.len();
        let mut table = words(&[2, offset(header), count(pairs.len())]);
        table.extend(words(
            &pairs.iter().map(|&(_, output)| output).collect::<Vec<_>>(),
        ));
        table.extend(coverage(
            &pairs.iter().map(|&(input, _)| input).collect::<Vec<_>>(),
        ));
        table
    }

    /// A ligature substitution of one ligature: `first` followed by `rest` to `ligature`.
    pub(in super::super) fn ligature(first: u16, rest: &[u16], ligature: u16) -> Vec<u8> {
        let mut table = words(&[1, offset(16 + 2 * rest.len()), 1, 8, 1, 4]);
        table.extend(words(&[ligature, count(rest.len() + 1)]));
        table.extend(words(rest));
        table.extend(coverage(&[first]));
        table
    }

    /// A chained context substitution of the third format: on each of `glyphs`, lookup
    /// `nested`.
    pub(in super::super) fn chained(glyphs: &[u16], nested: u16) -> Vec<u8> {
        let mut table = words(&[3, 0, 1, 16, 0, 1, 0, nested]);
        table.extend(coverage(glyphs));
        table
    }

    /// An extension subtable of `kind` around `subtable`.
    pub(in super::super) fn extension(kind: u16, subtable: &[u8]) -> Vec<u8> {
        let mut table = words(&[1, kind, 0, 8]);
        table.extend_from_slice(subtable);
        table
    }

    /// A lookup of `kind` with `subtables`.
    pub(in super::super) fn lookup(kind: u16, subtables: &[Vec<u8>]) -> Vec<u8> {
        let mut at = 6 + 2 * subtables.len();
        let mut table = words(&[kind, 0, count(subtables.len())]);
        for subtable in subtables {
            table.extend(words(&[offset(at)]));
            at += subtable.len();
        }
        for subtable in subtables {
            table.extend_from_slice(subtable);
        }
        table
    }

    /// Tables, each after a count and an offset from the list's start per item, an item's
    /// record its tag (where given) and offset.
    fn list(items: &[(Option<[u8; 4]>, Vec<u8>)]) -> Vec<u8> {
        let record = |tag: &Option<[u8; 4]>| if tag.is_some() { 6 } else { 2 };
        let mut at = 2 + items.iter().map(|(tag, _)| record(tag)).sum::<usize>();
        let mut table = words(&[count(items.len())]);
        for (tag, item) in items {
            if let Some(tag) = tag {
                table.extend_from_slice(tag);
            }
            table.extend(words(&[offset(at)]));
            at += item.len();
        }
        for (_, item) in items {
            table.extend_from_slice(item);
        }
        table
    }

    /// A `GSUB` table: its scripts (in tag order), each with a default language system of
    /// those features; its features, each of those lookups; its lookups.
    pub(in super::super) fn gsub(
        scripts: &[([u8; 4], &[u16])],
        features: &[([u8; 4], &[u16])],
        lookups: &[Vec<u8>],
    ) -> Vec<u8> {
        let scripts = list(
            &scripts
                .iter()
                .map(|&(tag, features)| {
                    let mut script = words(&[4, 0, 0, 0xFFFF, count(features.len())]);
                    script.extend(words(features));
                    (Some(tag), script)
                })
                .collect::<Vec<_>>(),
        );
        let features = list(
            &features
                .iter()
                .map(|&(tag, lookups)| {
                    let mut feature = words(&[0, count(lookups.len())]);
                    feature.extend(words(lookups));
                    (Some(tag), feature)
                })
                .collect::<Vec<_>>(),
        );
        let lookups = list(
            &lookups
                .iter()
                .map(|lookup| (None, lookup.clone()))
                .collect::<Vec<_>>(),
        );
        let feature_at = 10 + scripts.len();
        let lookup_at = feature_at + features.len();
        let mut table = words(&[1, 0, 10, offset(feature_at), offset(lookup_at)]);
        table.extend(scripts);
        table.extend(features);
        table.extend(lookups);
        table
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]
mod tests {
    use super::build::{chained, extension, gsub, ligature, lookup, single, single_delta, words};
    use super::*;

    const GLYPHS: u16 = 20;

    fn set(glyphs: &[u16]) -> Vec<bool> {
        let mut set = vec![false; usize::from(GLYPHS)];
        for &glyph in glyphs {
            set[usize::from(glyph)] = true;
        }
        set
    }

    fn glyphs(set: &[bool]) -> Vec<u16> {
        (0..GLYPHS)
            .filter(|&glyph| set[usize::from(glyph)])
            .collect()
    }

    fn lookups(indices: &[u16]) -> BTreeSet<u16> {
        indices.iter().copied().collect()
    }

    #[test]
    fn the_lookups_of_a_script_and_a_feature_are_its_features_lookups() {
        let table = gsub(
            &[(*b"cyrl", &[1]), (*b"latn", &[0, 1, 2])],
            &[(*b"liga", &[0]), (*b"smcp", &[1, 3]), (*b"sups", &[2])],
            &[],
        );
        let gsub = Gsub::parse(&table, GLYPHS).unwrap();
        assert_eq!(
            gsub.lookups(&[*b"latn"], None),
            Some(lookups(&[0, 1, 2, 3]))
        );
        assert_eq!(
            gsub.lookups(&[*b"latn"], Some(*b"smcp")),
            Some(lookups(&[1, 3]))
        );
        assert_eq!(gsub.lookups(&[*b"cyrl"], None), Some(lookups(&[1, 3])));
        assert_eq!(
            gsub.lookups(&[*b"grek", *b"cyrl"], Some(*b"sups")),
            Some(lookups(&[]))
        );
        assert_eq!(gsub.lookups(&[*b"grek"], None), Some(lookups(&[])));
        assert_eq!(gsub.lookups(&[], None), Some(lookups(&[])));
    }

    #[test]
    fn a_closure_follows_substitutions_round_by_round() {
        // 1 -> 2 in lookup 1, 2 -> 3 in lookup 0: 3 only in a second round; 4 + 3 -> 5 needs 4
        let table = gsub(
            &[],
            &[],
            &[
                lookup(1, &[single(&[(2, 3)])]),
                lookup(1, &[single(&[(1, 2)])]),
                lookup(4, &[ligature(3, &[4], 5)]),
            ],
        );
        let gsub = Gsub::parse(&table, GLYPHS).unwrap();
        let all = lookups(&[0, 1, 2]);
        assert_eq!(glyphs(&gsub.reached_at_least(&all, &set(&[1]))), [1, 2, 3]);
        assert_eq!(glyphs(&gsub.reached_at_most(&all, &set(&[1]))), [1, 2, 3]);
        assert_eq!(
            glyphs(&gsub.reached_at_least(&all, &set(&[1, 4]))),
            [1, 2, 3, 4, 5]
        );
        assert_eq!(glyphs(&gsub.outputs_at_most(&all)), [2, 3, 5]);
    }

    #[test]
    fn a_glyph_past_the_face_s_is_not_reached() {
        let table = gsub(&[], &[], &[lookup(1, &[single(&[(1, 25)])])]);
        let gsub = Gsub::parse(&table, GLYPHS).unwrap();
        let all = lookups(&[0]);
        assert_eq!(glyphs(&gsub.reached_at_least(&all, &set(&[1]))), [1]);
        assert_eq!(glyphs(&gsub.reached_at_most(&all, &set(&[1]))), [1]);
    }

    #[test]
    fn a_delta_harfbuzz_may_refuse_counts_at_most() {
        // a run of two consecutive glyphs moved by 1 onto itself: HarfBuzz refuses it when its
        // glyphs are both reached; by 5 it never does
        let table = gsub(
            &[],
            &[],
            &[
                lookup(1, &[single_delta(&[5, 6], 1)]),
                lookup(1, &[single_delta(&[5, 6], 5)]),
            ],
        );
        let gsub = Gsub::parse(&table, GLYPHS).unwrap();
        assert_eq!(
            glyphs(&gsub.reached_at_least(&lookups(&[0]), &set(&[5]))),
            [5]
        );
        assert_eq!(
            glyphs(&gsub.reached_at_most(&lookups(&[0]), &set(&[5]))),
            [5, 6, 7]
        );
        assert_eq!(
            glyphs(&gsub.reached_at_least(&lookups(&[1]), &set(&[5]))),
            [5, 10]
        );
    }

    #[test]
    fn a_contextual_substitution_counts_at_most() {
        let table = gsub(
            &[],
            &[],
            &[
                lookup(6, &[chained(&[1], 1)]),
                lookup(1, &[single(&[(1, 7)])]),
            ],
        );
        let gsub = Gsub::parse(&table, GLYPHS).unwrap();
        let context = lookups(&[0]);
        assert_eq!(glyphs(&gsub.reached_at_least(&context, &set(&[1]))), [1]);
        assert_eq!(glyphs(&gsub.reached_at_most(&context, &set(&[1]))), [1, 7]);
        assert_eq!(glyphs(&gsub.outputs_at_most(&context)), [7]);
    }

    #[test]
    fn an_extension_is_read_through() {
        let table = gsub(&[], &[], &[lookup(7, &[extension(1, &single(&[(1, 2)]))])]);
        let gsub = Gsub::parse(&table, GLYPHS).unwrap();
        assert_eq!(
            glyphs(&gsub.reached_at_least(&lookups(&[0]), &set(&[1]))),
            [1, 2]
        );
    }

    #[test]
    fn a_table_harfbuzz_would_read_otherwise_does_not_read() {
        // extensions of two types in one lookup, an extension of an extension, a coverage out
        // of order, and feature variations
        let mixed = gsub(
            &[],
            &[],
            &[lookup(
                7,
                &[
                    extension(1, &single(&[(1, 2)])),
                    extension(4, &ligature(1, &[2], 3)),
                ],
            )],
        );
        assert!(Gsub::parse(&mixed, GLYPHS).is_none());
        let nested = gsub(&[], &[], &[lookup(7, &[extension(7, &single(&[(1, 2)]))])]);
        assert!(Gsub::parse(&nested, GLYPHS).is_none());
        let unordered = gsub(&[], &[], &[lookup(1, &[single(&[(3, 4), (1, 2)])])]);
        assert!(Gsub::parse(&unordered, GLYPHS).is_none());
        // version 1.1, empty lists at 14, 16 and 18, feature variations at 20 or none
        let varied = words(&[1, 1, 14, 16, 18, 0, 20, 0, 0, 0, 0]);
        assert!(Gsub::parse(&varied, GLYPHS).is_none());
        let plain = words(&[1, 1, 14, 16, 18, 0, 0, 0, 0, 0]);
        assert!(Gsub::parse(&plain, GLYPHS).is_some());
        assert!(Gsub::parse(&plain[..9], GLYPHS).is_none());
    }
}
