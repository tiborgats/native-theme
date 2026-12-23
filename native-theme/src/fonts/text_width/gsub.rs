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
//! order, an extension lookup whose subtables are not all of one type or of the extension
//! type, feature variations, the formats and the 32-bit lists HarfBuzz reads for glyph ids
//! past 65,535, and more subtables than HarfBuzz checks in one table make the table unreadable
//! here (`None`).
//!
//! The work is bounded by the table's size. A lookup or a subtable named more than once is
//! read once, but what it holds is counted each time it is named, as the closures walk it each
//! time, against a budget of HarfBuzz's own allowance for the work of reading a table of that
//! size ([`budget`]); a table that asks for more does not read here (`None`). What is left of
//! the budget pays for the feature collections ([`Gsub::lookups`]), each record and index they
//! read; a collection that asks for more gives `None`.
//!
//! The closures are bounded by it too. One that applies the substitutions in HarfBuzz's rounds
//! ([`Gsub::reached_at_least`]) takes the items each round walks, before the round runs, of an
//! allowance of its own as large as the budget, and gives its seed alone (what it reaches at
//! least for certain) where they pass it: each lookup each time it is named, each of its
//! subtables, and in each its pairs, its ligatures and their components, or a delta's ranges,
//! in the face or past it, and its glyphs in the face. The others ([`Gsub::reached_at_most`],
//! [`Gsub::outputs_at_most`]) and the check of HarfBuzz's limits visit each lookup and each
//! subtable read once, however often it is named, which reading them has already paid for. So
//! one closure walks at most about four times the budget's items, besides a few passes over
//! the face's glyphs, and the auto-hinter's filing, of at most 56 closures of each bound and 27
//! collections of a feature's outputs, at most about 550 times the budget.
//!
//! So is the memory, by an allowance of its own ([`held`]), far under the budget: what is kept
//! of the parts read (a single substitution's coverage as its ranges, the pairs of glyphs and
//! the ligatures of the others, the lookups their rules name, the parts of each lookup, the
//! parts and lookups themselves and the maps that find them) is taken of it, each item at its
//! size, as it is read; and each closure that follows every substitution
//! ([`Gsub::reached_at_most`]) takes the substitutions it holds while it runs of an allowance
//! of the same size. A table or a closure that would hold more gives `None`.

use std::collections::{BTreeMap, BTreeSet};
use std::mem::size_of;

/// HarfBuzz's limit on the scripts one feature collection visits (`HB_MAX_SCRIPTS`, HarfBuzz
/// 15.2.0 `hb-limits.hh`, checked in `hb-ot-layout.cc`'s `hb_collect_features_context_t`).
const MAX_SCRIPTS: u32 = 500;
/// HarfBuzz's limit on the language systems one feature collection visits (`HB_MAX_LANGSYS`,
/// HarfBuzz 15.2.0 `hb-limits.hh`, checked as `MAX_SCRIPTS`).
const MAX_LANGSYS: u32 = 2_000;
/// HarfBuzz's limit on the feature indices one feature collection adds
/// (`HB_MAX_FEATURE_INDICES`, HarfBuzz 15.2.0 `hb-limits.hh`, checked as `MAX_SCRIPTS`).
const MAX_FEATURE_INDICES: u64 = 8_000;
/// HarfBuzz's limit on the lookups one round of a closure visits, a recursion of a rule's
/// lookup record a visit too (`HB_MAX_LOOKUP_VISIT_COUNT`, HarfBuzz 15.2.0 `hb-limits.hh`;
/// counted in `hb-ot-layout-gsubgpos.hh`'s `hb_closure_context_t::should_visit_lookup`, which
/// both `SubstLookup::closure` and `SubstLookup::dispatch_closure_recurse_func` ask, and reset
/// each round). HarfBuzz refuses a visit once the count before it is over the limit, so it
/// makes one more; the one more is not taken here.
const MAX_LOOKUP_VISITS: u64 = 35_000;
/// The subtables HarfBuzz checks in one table, each lookup's as often as the lookup list names
/// it, before it drops a lookup (`HB_SANITIZE_MAX_SUBTABLES`, HarfBuzz 15.2.0 `hb-sanitize.hh`,
/// `hb_sanitize_context_t::visit_subtables`, asked by `hb-ot-layout-common.hh`'s
/// `Lookup::sanitize`: the count so far, this lookup's added, must stay under it).
const MAX_SUBTABLES: u64 = 0x4000;
/// The rounds of one closure: HarfBuzz goes on while the glyphs grow and the rounds before
/// the one just done number at most `HB_CLOSURE_MAX_STAGES`, 16 (HarfBuzz 15.2.0
/// `hb-limits.hh`; `hb-ot-layout.cc`'s `hb_ot_layout_lookups_substitute_closure`, `while
/// (iteration_count++ <= HB_CLOSURE_MAX_STAGES && …)`: rounds 0 to 17).
const CLOSURE_ROUNDS: u64 = 18;
/// HarfBuzz's budget of one closure, in records walked, spent across its rounds
/// (`HB_BUDGET_LAYOUT_CLOSURE`, 2^28, HarfBuzz 15.2.0 `hb-limits.hh`; `HB_BUDGET_1` is 1).
const CLOSURE_BUDGET: u64 = 1 << 28;
/// The most glyphs a glyph set holds (glyph ids are 16-bit).
const GLYPH_IDS: u64 = 65_536;
/// A coverage of this many glyphs gives no single substitution of the first format in a
/// closure (HarfBuzz 15.2.0 `OT/Layout/GSUB/SingleSubstFormat1.hh`, `single_subst_closure`:
/// `pop >= mask`, the 16-bit mask).
const SINGLE_DELTA_MASK: usize = 0xFFFF;
/// `LangSys.requiredFeatureIndex` where there is none.
const NO_REQUIRED_FEATURE: u16 = 0xFFFF;
/// The lookup flag of a lookup followed by a mark filtering set.
const USE_MARK_FILTERING_SET: u16 = 0x0010;
/// HarfBuzz's allowance for the work of checking a table, per byte of it, at least, and at most
/// (`HB_SANITIZE_MAX_OPS_FACTOR`, `HB_SANITIZE_MAX_OPS_MIN`, `HB_SANITIZE_MAX_OPS_MAX`,
/// HarfBuzz 15.2.0 `hb-sanitize.hh`, `hb_sanitize_context_t::start_processing`).
const OPS_PER_BYTE: u64 = 64;
const OPS_MIN: u64 = 16_384;
const OPS_MAX: u64 = 0x3FFF_FFFF;
/// The bytes this reader may hold for a table, per byte of it ([`held`]): this reader's own
/// bound, about six times what the faces measured hold (Noto Sans's table of 11,960 bytes
/// holds 25,238 and its largest closure 33,640, Fira Mono's of 5,498 bytes 13,966 and 7,220:
/// 2.8 bytes a byte at most).
const HELD_PER_BYTE: u64 = 16;
/// The bytes this reader may hold for any table, at least: a closure of one substitution for
/// each glyph id.
const HELD_MIN: u64 = GLYPH_IDS * size_of::<(u16, Edge)>() as u64;
/// What an entry of a B-tree map is taken for, in times its key and value: a node of std's
/// maps other than the root holds 5 to 11 entries, its own header and, inside the tree, the
/// edges to its children besides, under three times the entries it holds.
const MAP_ENTRY: u64 = 3;

/// The formats of a coverage and of a class definition that HarfBuzz 15.2.0 reads for glyph
/// ids past 65,535, by default (`OT/Layout/Common/Coverage.hh`, `hb-ot-layout-common.hh`'s
/// `ClassDef`; `HB_NO_BEYOND_64K` is set only under `HB_MINI`), which this does not read.
const BEYOND_64K_COVERAGE_3: u16 = 3;
const BEYOND_64K_COVERAGE_4: u16 = 4;

// Lookup types.
const SINGLE: u16 = 1;
const MULTIPLE: u16 = 2;
const ALTERNATE: u16 = 3;
const LIGATURE: u16 = 4;
const CONTEXT: u16 = 5;
const CHAIN_CONTEXT: u16 = 6;
const EXTENSION: u16 = 7;
const REVERSE_CHAIN: u16 = 8;

/// What reaching a glyph leads to: a glyph a substitution gives for it, or a ligature it is a
/// component of (by its index).
#[derive(Clone, Copy, Debug)]
enum Edge {
    Glyph(u16),
    Ligature(u32),
}

/// A ligature: its first glyph, its glyph, and where its components after the first end in
/// the components of its subtable, which follow one another in its order.
type Ligature = (u16, u16, u32);

/// One substitution subtable, as the glyphs it takes and gives.
#[derive(Debug)]
enum Subtable {
    /// A single substitution of the first format: the glyphs of its coverage, as ranges in
    /// order, each moved by `delta`, a delta of 0 too, as HarfBuzz collects its output glyphs.
    /// `refusable` where HarfBuzz's closure may refuse the subtable (a delta whose coverage
    /// holds a run of consecutive glyphs longer than the delta, which it takes for a table that
    /// could grow without end); not `closes` where its closure never takes it (a delta over a
    /// coverage of [`SINGLE_DELTA_MASK`] glyphs or more).
    Delta {
        ranges: Vec<(u16, u16)>,
        delta: u16,
        refusable: bool,
        closes: bool,
    },
    /// A single substitution of the second format, a multiple or an alternate substitution:
    /// each input glyph and a glyph it gives, an input once for each glyph it gives.
    Pairs(Vec<(u16, u16)>),
    /// A ligature substitution: its ligatures and their components after the first.
    Ligatures {
        ligatures: Vec<Ligature>,
        components: Vec<u16>,
    },
    /// A reverse chaining substitution, without its context: each input glyph and its output.
    Reverse(Vec<(u16, u16)>),
}

/// One subtable as read, kept once however often it is named.
#[derive(Debug)]
struct Part {
    /// Its substitutions; `None` for a contextual subtable and one HarfBuzz does not read.
    subtable: Option<Subtable>,
    /// A contextual subtable (types 5 and 6), which recurses into `nested`.
    contextual: bool,
    /// The lookups its rules name, in order, each once.
    nested: Vec<u16>,
    /// The lookup records of its rules, each rule set counted as often as it is named.
    records: u64,
    /// The most budget one visit of it spends in HarfBuzz's closure.
    walk: u64,
    /// The most glyphs it outputs.
    outputs: u64,
    /// What reading it took of this reader's budget, taken again each time it is named.
    cost: u64,
}

/// One lookup, with the bounds of the work HarfBuzz's closure does on it.
#[derive(Debug, Default)]
struct Lookup {
    /// Its subtables of substitutions ([`Gsub::parts`]), in order, each once: a subtable named
    /// twice in one lookup outputs the same glyphs twice in one visit, and their order does not
    /// change what one visit outputs.
    parts: Vec<usize>,
    /// A contextual lookup, which recurses into `nested`.
    contextual: bool,
    /// The lookups its rules name, in order, each once.
    nested: Vec<u16>,
    /// The lookup records of its rules, each rule set counted as often as it is named: the
    /// most recursions one visit makes.
    records: u64,
    /// The most budget one visit spends.
    walk: u64,
    /// The most glyphs it outputs.
    outputs: u64,
    /// What one naming of it takes of this reader's budget.
    cost: u64,
}

/// A face's `GSUB` table.
#[derive(Debug)]
pub(super) struct Gsub<'a> {
    data: &'a [u8],
    scripts: usize,
    features: usize,
    /// Each lookup of the lookup list, as an index into `read`; `None` for a null offset.
    lookups: Vec<Option<usize>>,
    /// The lookups read, each once.
    read: Vec<Lookup>,
    /// The subtables read, each once.
    parts: Vec<Part>,
    glyphs: usize,
    /// What is left of the budget.
    budget: u64,
    /// The bytes the table may hold ([`held`]), and what is left of them.
    allowance: u64,
    held: u64,
    /// The lookups read, by their offset.
    read_at: BTreeMap<usize, usize>,
    /// The subtables read, by their lookup type and offset.
    parts_at: BTreeMap<(u16, usize), usize>,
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
    /// The table `data` of a face of `glyphs` glyphs; `None` where it does not read or asks for
    /// more work than its [`budget`].
    pub(super) fn parse(data: &'a [u8], glyphs: u16) -> Option<Self> {
        let major = u16_at(data, 0)?;
        let minor = u16_at(data, 2)?;
        if major != 1 {
            return None;
        }
        if minor >= 1 && u32_at(data, 10)? != 0 {
            return None;
        }
        // version 1.2's lists of 32-bit offsets, which HarfBuzz reads in place of the others
        if minor >= 2
            && [14, 18, 22]
                .into_iter()
                .any(|at| u32_at(data, at) != Some(0))
        {
            return None;
        }
        let list = usize::from(u16_at(data, 8)?);
        let count = u16_at(data, list)?;
        let allowance = held(data.len());
        let mut gsub = Self {
            data,
            scripts: usize::from(u16_at(data, 4)?),
            features: usize::from(u16_at(data, 6)?),
            lookups: Vec::new(),
            read: Vec::new(),
            parts: Vec::new(),
            glyphs: usize::from(glyphs),
            budget: budget(data.len()),
            allowance,
            held: allowance,
            read_at: BTreeMap::new(),
            parts_at: BTreeMap::new(),
        };
        gsub.hold::<Option<usize>>(usize::from(count))?;
        gsub.lookups.reserve_exact(usize::from(count));
        let mut subtables = 0_u64;
        for index in 0..count {
            let lookup = match gsub.link(list, record(list, 2, index)?)? {
                Some(at) => {
                    subtables =
                        subtables.saturating_add(u64::from(u16_at(data, at.checked_add(4)?)?));
                    if subtables >= MAX_SUBTABLES {
                        return None;
                    }
                    Some(gsub.named_lookup(at)?)
                }
                None => None,
            };
            gsub.lookups.push(lookup);
        }
        Some(gsub)
    }

    /// Lookup `index` of the lookup list; `None` past it or for a null offset.
    fn lookup_of(&self, index: u16) -> Option<&Lookup> {
        self.read.get(self.read_of(index)?)
    }

    /// Where lookup `index` of the lookup list is in `read`; `None` past it or for a null
    /// offset.
    fn read_of(&self, index: u16) -> Option<usize> {
        *self.lookups.get(usize::from(index))?
    }

    /// Takes `cost` of the budget; `None` where less is left.
    fn spend(&mut self, cost: u64) -> Option<()> {
        self.budget = self.budget.checked_sub(cost)?;
        Some(())
    }

    /// Takes `items` items of `T` of the bytes the table may hold; `None` where fewer are left.
    fn hold<T>(&mut self, items: usize) -> Option<()> {
        self.held = self.held.checked_sub(bytes_of::<T>(items)?)?;
        Some(())
    }

    /// The lookup at `at` as the lookup list names it: read the first time, its cost taken again
    /// each time after.
    fn named_lookup(&mut self, at: usize) -> Option<usize> {
        // the naming itself
        self.spend(1)?;
        if let Some(&read) = self.read_at.get(&at) {
            let cost = self.read.get(read)?.cost;
            self.spend(cost)?;
            return Some(read);
        }
        let before = self.budget;
        let mut lookup = self.lookup(at)?;
        lookup.cost = before.checked_sub(self.budget)?;
        self.hold::<Lookup>(1)?;
        self.hold::<(usize, usize)>(usize::try_from(MAP_ENTRY).ok()?)?;
        let read = self.read.len();
        self.read.push(lookup);
        self.read_at.insert(at, read);
        Some(read)
    }

    /// The subtable at `at` of lookup type `kind` as a lookup names it: read the first time, its
    /// cost taken again each time after.
    fn named_subtable(&mut self, kind: u16, at: usize) -> Option<usize> {
        // the naming itself
        self.spend(1)?;
        if let Some(&part) = self.parts_at.get(&(kind, at)) {
            let cost = self.parts.get(part)?.cost;
            self.spend(cost)?;
            return Some(part);
        }
        let before = self.budget;
        let mut part = self.subtable(kind, at)?;
        part.cost = before.checked_sub(self.budget)?;
        self.hold::<Part>(1)?;
        self.hold::<((u16, usize), usize)>(usize::try_from(MAP_ENTRY).ok()?)?;
        let index = self.parts.len();
        self.parts.push(part);
        self.parts_at.insert((kind, at), index);
        Some(index)
    }

    /// The lookups of the features under the first of `scripts` found and each after it, in
    /// every language system: all features, or those of tag `feature`; `None` where the table
    /// does not read, or where the records and indices read pass what is left of the budget.
    pub(super) fn lookups(
        &mut self,
        scripts: &[[u8; 4]],
        feature: Option<[u8; 4]>,
    ) -> Option<BTreeSet<u16>> {
        let mut collection = Collection::default();
        if let Some(tag) = feature {
            let mut filter = BTreeSet::new();
            let count = u16_at(self.data, self.features)?;
            self.spend(u64::from(count))?;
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
        let count = u16_at(self.data, self.features)?;
        self.spend(u64::try_from(collection.features.len()).ok()?)?;
        // each feature table once, however many records name it
        let mut tables = BTreeSet::new();
        for &index in &collection.features {
            if index >= count {
                continue;
            }
            if let Some(feature) = self.link(
                self.features,
                record(self.features, 6, index)?.checked_add(4)?,
            )? {
                tables.insert(feature);
            }
        }
        let mut lookups = BTreeSet::new();
        for feature in tables {
            let indices = u16_at(self.data, feature.checked_add(2)?)?;
            self.spend(u64::from(indices))?;
            for i in 0..indices {
                lookups.insert(u16_at(self.data, record(feature, 2, i)?.checked_add(2)?)?);
            }
        }
        Some(lookups)
    }

    /// The glyphs the closure of `lookups` from `seed` reaches at least (a glyph `true`); the
    /// seed alone where HarfBuzz's limits could cut the closure short, and where its rounds
    /// would walk more items than an allowance of the table's [`budget`].
    pub(super) fn reached_at_least(&self, lookups: &BTreeSet<u16>, seed: &[bool]) -> Vec<bool> {
        let mut glyphs = seed.to_vec();
        if !self.closure_completes(lookups) {
            return glyphs;
        }
        // the items one round walks, each lookup as often as it is named: the same each round
        let face = u16::try_from(seed.len()).unwrap_or(u16::MAX);
        let mut round: u64 = 0;
        for &index in lookups {
            round = round.saturating_add(1);
            let Some(lookup) = self.lookup_of(index).filter(|lookup| !lookup.contextual) else {
                continue;
            };
            for subtable in self.substitutions(lookup) {
                round = round.saturating_add(walked(subtable, face));
            }
        }
        let mut allowance = budget(self.data.len());
        // what a lookup outputs for glyphs not yet reached, applied after it
        let mut added = vec![false; glyphs.len()];
        let mut output = Vec::new();
        for _ in 0..CLOSURE_ROUNDS {
            let Some(left) = allowance.checked_sub(round) else {
                return seed.to_vec();
            };
            allowance = left;
            let mut grew = false;
            for &index in lookups {
                let Some(lookup) = self.lookup_of(index) else {
                    continue;
                };
                if lookup.contextual {
                    continue;
                }
                for subtable in self.substitutions(lookup) {
                    match subtable {
                        Subtable::Delta {
                            refusable: true, ..
                        }
                        | Subtable::Reverse(_) => {}
                        _ => outputs(subtable, &glyphs, &mut |glyph| {
                            let at = usize::from(glyph);
                            if glyphs.get(at) == Some(&false)
                                && let Some(slot) = added.get_mut(at)
                                && !*slot
                            {
                                *slot = true;
                                output.push(at);
                            }
                        }),
                    }
                }
                for at in output.drain(..) {
                    if let (Some(slot), Some(added)) = (glyphs.get_mut(at), added.get_mut(at)) {
                        *slot = true;
                        *added = false;
                        grew = true;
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
    /// every lookup they and their rules name, applied until nothing grows. Found glyph by
    /// glyph, each glyph reached taking the substitutions of its own once, so the work is that
    /// of the substitutions and the glyphs once, however long a chain of them runs. `None`
    /// where the substitutions of the glyphs of the face, held while it runs, would take more
    /// than the bytes the table may hold.
    pub(super) fn reached_at_most(
        &self,
        lookups: &BTreeSet<u16>,
        seed: &[bool],
    ) -> Option<Vec<bool>> {
        let parts = self.reachable_parts(lookups);
        let subtables = || {
            parts
                .iter()
                .filter_map(|&part| self.parts.get(part)?.subtable.as_ref())
        };
        // only a glyph of the face is reached
        let face = u16::try_from(seed.len()).unwrap_or(u16::MAX);
        let (mut edge_count, mut ligature_count) = (0_usize, 0_usize);
        for subtable in subtables() {
            match subtable {
                Subtable::Delta { closes: false, .. } => {}
                Subtable::Delta { ranges, .. } => {
                    for &(first, last) in ranges {
                        let last = last.min(face.saturating_sub(1));
                        if first < face && first <= last {
                            edge_count = edge_count
                                .checked_add(usize::from(last.checked_sub(first)?))?
                                .checked_add(1)?;
                        }
                    }
                }
                Subtable::Pairs(pairs) | Subtable::Reverse(pairs) => {
                    edge_count = edge_count.checked_add(pairs.len())?;
                }
                Subtable::Ligatures {
                    ligatures,
                    components,
                } => {
                    ligature_count = ligature_count.checked_add(ligatures.len())?;
                    edge_count = edge_count
                        .checked_add(ligatures.len())?
                        .checked_add(components.len())?;
                }
            }
        }
        let held = bytes_of::<(u16, Edge)>(edge_count)?
            .checked_add(bytes_of::<(u32, u16)>(ligature_count)?)?;
        if held > self.allowance {
            return None;
        }
        // each glyph's substitutions: the glyph it gives, or a ligature it is a component of
        let mut edges: Vec<(u16, Edge)> = Vec::with_capacity(edge_count);
        let mut ligatures: Vec<(u32, u16)> = Vec::with_capacity(ligature_count);
        for subtable in subtables() {
            match subtable {
                Subtable::Delta { closes: false, .. } => {}
                Subtable::Delta { ranges, delta, .. } => {
                    for &(first, last) in ranges {
                        let last = last.min(face.saturating_sub(1));
                        if first < face && first <= last {
                            edges.extend(
                                (first..=last)
                                    .map(|input| (input, Edge::Glyph(input.wrapping_add(*delta)))),
                            );
                        }
                    }
                }
                Subtable::Pairs(pairs) | Subtable::Reverse(pairs) => {
                    edges.extend(
                        pairs
                            .iter()
                            .map(|&(input, output)| (input, Edge::Glyph(output))),
                    );
                }
                Subtable::Ligatures { .. } => {
                    for (first, ligature, rest) in ligature_rules(subtable) {
                        let components: BTreeSet<u16> =
                            rest.iter().copied().chain([first]).collect();
                        let index = u32::try_from(ligatures.len()).ok()?;
                        ligatures.push((u32::try_from(components.len()).ok()?, ligature));
                        edges.extend(
                            components
                                .into_iter()
                                .map(|component| (component, Edge::Ligature(index))),
                        );
                    }
                }
            }
        }
        edges.sort_unstable_by_key(|&(input, _)| input);

        /// Marks `glyph` reached, to be followed, unless it is already or past the face's.
        fn reach(glyph: u16, glyphs: &mut [bool], pending: &mut Vec<u16>) {
            if let Some(slot) = glyphs.get_mut(usize::from(glyph))
                && !*slot
            {
                *slot = true;
                pending.push(glyph);
            }
        }
        let mut glyphs = vec![false; seed.len()];
        let mut pending = Vec::new();
        for (glyph, &seeded) in (0..=u16::MAX).zip(seed) {
            if seeded {
                reach(glyph, &mut glyphs, &mut pending);
            }
        }
        while let Some(glyph) = pending.pop() {
            let from = edges.partition_point(|&(input, _)| input < glyph);
            let to = edges.partition_point(|&(input, _)| input <= glyph);
            for &(_, edge) in edges.get(from..to).unwrap_or_default() {
                match edge {
                    Edge::Glyph(output) => reach(output, &mut glyphs, &mut pending),
                    Edge::Ligature(index) => {
                        let Some((missing, ligature)) = usize::try_from(index)
                            .ok()
                            .and_then(|index| ligatures.get_mut(index))
                        else {
                            continue;
                        };
                        *missing = missing.saturating_sub(1);
                        if *missing == 0 {
                            reach(*ligature, &mut glyphs, &mut pending);
                        }
                    }
                }
            }
        }
        Some(glyphs)
    }

    /// Every glyph `lookups` and the lookups their rules name can output, whatever their
    /// input: what HarfBuzz's collection of their output glyphs gives at most. Each subtable
    /// read is visited once, its outputs taken as runs of glyphs, and the glyphs of the face
    /// once.
    pub(super) fn outputs_at_most(&self, lookups: &BTreeSet<u16>) -> Vec<bool> {
        // at each glyph, the runs of outputs that start there less those that end before it
        let mut starts = vec![0_i64; self.glyphs.saturating_add(1)];
        for part in self.reachable_parts(lookups) {
            let Some(subtable) = self.parts.get(part).and_then(|part| part.subtable.as_ref())
            else {
                continue;
            };
            all_outputs(subtable, &mut |first, last| {
                let first = usize::from(first);
                if first >= self.glyphs {
                    return;
                }
                let after = usize::from(last)
                    .min(self.glyphs.saturating_sub(1))
                    .saturating_add(1);
                if let Some(start) = starts.get_mut(first) {
                    *start = start.saturating_add(1);
                }
                if let Some(end) = starts.get_mut(after) {
                    *end = end.saturating_sub(1);
                }
            });
        }
        let mut open = 0_i64;
        starts
            .iter()
            .take(self.glyphs)
            .map(|&start| {
                open = open.saturating_add(start);
                open > 0
            })
            .collect()
    }

    /// The subtables read of every lookup `lookups` and their rules reach, each once.
    fn reachable_parts(&self, lookups: &BTreeSet<u16>) -> BTreeSet<usize> {
        let mut parts = BTreeSet::new();
        for read in self.reachable(lookups) {
            if let Some(lookup) = self.read.get(read) {
                parts.extend(lookup.parts.iter().copied());
            }
        }
        parts
    }

    /// The substitutions of `lookup`'s subtables.
    fn substitutions<'s>(&'s self, lookup: &'s Lookup) -> impl Iterator<Item = &'s Subtable> {
        lookup
            .parts
            .iter()
            .filter_map(|&part| self.parts.get(part)?.subtable.as_ref())
    }

    /// The lookups read (their places in `read`) that `lookups` and every lookup their rules
    /// name reach, and theirs: each lookup read visited once, however often the lookup list
    /// names it.
    fn reachable(&self, lookups: &BTreeSet<u16>) -> BTreeSet<usize> {
        let mut reachable = BTreeSet::new();
        let mut pending = Vec::new();
        let reach = |index: u16, reachable: &mut BTreeSet<usize>, pending: &mut Vec<usize>| {
            if let Some(read) = self.read_of(index)
                && reachable.insert(read)
            {
                pending.push(read);
            }
        };
        for &index in lookups {
            reach(index, &mut reachable, &mut pending);
        }
        while let Some(read) = pending.pop() {
            let Some(lookup) = self.read.get(read) else {
                continue;
            };
            for &nested in &lookup.nested {
                reach(nested, &mut reachable, &mut pending);
            }
        }
        reachable
    }

    /// Whether HarfBuzz's closure of `lookups` runs to its end: one round visits no more
    /// lookups than its limit (each lookup of `lookups`, a null one too, and each recursion of
    /// a rule's lookup record, as HarfBuzz counts both), no rule recurses into a lookup that
    /// recurses again, and every round together spends no more than its budget (bounded from
    /// above: each visit's walk, and for each recursion the glyphs it charges and the walk of
    /// the lookup it enters).
    fn closure_completes(&self, lookups: &BTreeSet<u16>) -> bool {
        let glyphs = u64::try_from(self.glyphs).unwrap_or(u64::MAX);
        let mut visits = u64::try_from(lookups.len()).unwrap_or(u64::MAX);
        let mut round: u64 = 0;
        // each contextual lookup read's nested walk and outputs, found once
        let mut found: BTreeMap<usize, (u64, u64)> = BTreeMap::new();
        for &index in lookups {
            let Some(read) = self.read_of(index) else {
                continue;
            };
            let Some(lookup) = self.read.get(read) else {
                continue;
            };
            round = round.saturating_add(lookup.walk);
            if !lookup.contextual {
                continue;
            }
            visits = visits.saturating_add(lookup.records);
            let (walk, output) = match found.get(&read) {
                Some(&nested) => nested,
                None => {
                    let (mut walk, mut output) = (0_u64, 0_u64);
                    for &nested in &lookup.nested {
                        let Some(nested) = self.lookup_of(nested) else {
                            continue;
                        };
                        if nested.contextual {
                            return false;
                        }
                        walk = walk.max(nested.walk);
                        output = output.saturating_add(nested.outputs);
                    }
                    found.insert(read, (walk, output));
                    (walk, output)
                }
            };
            let recursion = glyphs
                .saturating_add(output.min(GLYPH_IDS).saturating_mul(2))
                .saturating_add(walk);
            round = round.saturating_add(lookup.records.saturating_mul(recursion));
        }
        visits <= MAX_LOOKUP_VISITS && round.saturating_mul(CLOSURE_ROUNDS) <= CLOSURE_BUDGET
    }

    /// The script of tag `tag`, found as HarfBuzz finds it (a binary search of the script
    /// list); `Some(None)` where there is none.
    fn script(&mut self, tag: [u8; 4]) -> Option<Option<usize>> {
        let key = u32::from_be_bytes(tag);
        let count = i64::from(u16_at(self.data, self.scripts)?);
        let (mut min, mut max) = (0_i64, count.checked_sub(1)?);
        while min <= max {
            self.spend(1)?;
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
    fn collect_script(&mut self, collection: &mut Collection, script: usize) -> Option<()> {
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
        self.spend(u64::from(count))?;
        for index in 0..count {
            let at = record(script, 6, index)?.checked_add(2)?;
            if let Some(language) = self.link(script, at.checked_add(4)?)? {
                self.collect_language(collection, language)?;
            }
        }
        Some(())
    }

    /// Collects the features of the language system at `language`.
    fn collect_language(&mut self, collection: &mut Collection, language: usize) -> Option<()> {
        self.spend(1)?;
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
        let data = self.data;
        let index =
            |i: u16| -> Option<u16> { u16_at(data, record(language, 2, i)?.checked_add(4)?) };
        match &mut collection.filter {
            None => {
                if required != NO_REQUIRED_FEATURE && collection.add_feature_indices(1) {
                    collection.features.insert(required);
                }
                if collection.add_feature_indices(u64::from(count)) {
                    self.spend(u64::from(count))?;
                    for i in 0..count {
                        collection.features.insert(index(i)?);
                    }
                }
            }
            Some(filter) => {
                if filter.is_empty() {
                    return Some(());
                }
                self.spend(u64::from(count))?;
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
    fn lookup(&mut self, at: usize) -> Option<Lookup> {
        let kind = u16_at(self.data, at)?;
        let flag = u16_at(self.data, at.checked_add(2)?)?;
        let count = u16_at(self.data, at.checked_add(4)?)?;
        // each subtable offset read, a null one or an extension skipped too (kept though
        // `MAX_SUBTABLES` bounds these offsets under the least budget: the spend is the
        // budget's rule, which every item read follows)
        self.spend(u64::from(count))?;
        if flag & USE_MARK_FILTERING_SET != 0 {
            u16_at(self.data, record(at.checked_add(4)?, 2, count)?)?;
        }
        let mut lookup = Lookup::default();
        let (mut parts, mut nested) = (BTreeSet::new(), BTreeSet::new());
        let mut extended = None;
        for index in 0..count {
            let subtable = self.link(at, record(at, 2, index)?.checked_add(4)?)?;
            let (kind, subtable) = if kind == EXTENSION {
                // HarfBuzz takes an extension lookup whose subtables are not all of one type
                // for broken (`Lookup::sanitize`), a null one or one of another format than
                // the first of type 0 (`Extension::get_type`)
                let format_1 = match subtable {
                    Some(subtable) => u16_at(self.data, subtable)? == 1,
                    None => false,
                };
                let inner = match subtable {
                    Some(subtable) if format_1 => u16_at(self.data, subtable.checked_add(2)?)?,
                    _ => 0,
                };
                if inner == EXTENSION || extended.is_some_and(|kind| kind != inner) {
                    return None;
                }
                extended = Some(inner);
                let Some(subtable) = subtable.filter(|_| format_1) else {
                    continue;
                };
                lookup.walk = lookup.walk.saturating_add(1);
                let offset = usize::try_from(u32_at(self.data, subtable.checked_add(4)?)?).ok()?;
                if offset == 0 {
                    continue;
                }
                (inner, subtable.checked_add(offset)?)
            } else {
                let Some(subtable) = subtable else {
                    continue;
                };
                (kind, subtable)
            };
            let part = self.named_subtable(kind, subtable)?;
            let read = self.parts.get(part)?;
            lookup.contextual |= read.contextual;
            nested.extend(read.nested.iter().copied());
            lookup.records = lookup.records.saturating_add(read.records);
            lookup.walk = lookup.walk.saturating_add(read.walk);
            lookup.outputs = lookup.outputs.saturating_add(read.outputs);
            if read.subtable.is_some() {
                parts.insert(part);
            }
        }
        self.hold::<usize>(parts.len())?;
        self.hold::<u16>(nested.len())?;
        lookup.parts = parts.into_iter().collect();
        lookup.nested = nested.into_iter().collect();
        Some(lookup)
    }

    /// Reads the subtable at `at` of lookup type `kind`.
    fn subtable(&mut self, kind: u16, at: usize) -> Option<Part> {
        let format = u16_at(self.data, at)?;
        let mut walk = Walk::default();
        let mut rules = Rules::default();
        let mut contextual = false;
        let subtable = match (kind, format) {
            (SINGLE, 1) => {
                let ranges = self.coverage(at, 2, &mut walk)?;
                let delta = u16_at(self.data, at.checked_add(4)?)?;
                let closes = glyph_count(&ranges) < SINGLE_DELTA_MASK;
                // the delta as a signed number, how far it moves a glyph
                let distance = u32::from(delta.min(delta.wrapping_neg()));
                let refusable = longest_run(&ranges) > distance;
                self.hold::<(u16, u16)>(ranges.len())?;
                Some(Subtable::Delta {
                    ranges,
                    delta,
                    refusable,
                    closes,
                })
            }
            (SINGLE, 2) => {
                let coverage = self.coverage(at, 2, &mut walk)?;
                let substitutes = self.glyph_array(at.checked_add(4)?, &mut walk)?;
                Some(Subtable::Pairs(self.pairs(&coverage, &substitutes)?))
            }
            (MULTIPLE | ALTERNATE, 1) => {
                let coverage = self.coverage(at, 2, &mut walk)?;
                let sets = self.offsets(at, 4, &mut walk)?;
                let mut pairs = Vec::new();
                for (glyph, set) in glyphs_of(&coverage).zip(sets) {
                    let Some(set) = set else {
                        continue;
                    };
                    let glyphs = self.glyph_array(set, &mut walk)?;
                    self.hold::<(u16, u16)>(glyphs.len())?;
                    pairs.extend(glyphs.into_iter().map(|output| (glyph, output)));
                }
                pairs.shrink_to_fit();
                Some(Subtable::Pairs(pairs))
            }
            (LIGATURE, 1) => {
                let coverage = self.coverage(at, 2, &mut walk)?;
                let sets = self.offsets(at, 4, &mut walk)?;
                let (mut ligatures, mut components) = (Vec::new(), Vec::new());
                for (first, set) in glyphs_of(&coverage).zip(sets) {
                    let Some(set) = set else {
                        continue;
                    };
                    for ligature in self.offsets(set, 0, &mut walk)?.into_iter().flatten() {
                        let glyph = u16_at(self.data, ligature)?;
                        let count = u16_at(self.data, ligature.checked_add(2)?)?;
                        let rest = self.glyphs_at(
                            ligature.checked_add(4)?,
                            count.saturating_sub(1),
                            &mut walk,
                        )?;
                        self.hold::<Ligature>(1)?;
                        self.hold::<u16>(rest.len())?;
                        components.extend(rest);
                        ligatures.push((first, glyph, u32::try_from(components.len()).ok()?));
                    }
                }
                ligatures.shrink_to_fit();
                components.shrink_to_fit();
                Some(Subtable::Ligatures {
                    ligatures,
                    components,
                })
            }
            (CONTEXT | CHAIN_CONTEXT, 1..=3) => {
                contextual = true;
                self.context(&mut rules, kind == CHAIN_CONTEXT, format, at, &mut walk)?;
                None
            }
            (REVERSE_CHAIN, 1) => {
                let coverage = self.coverage(at, 2, &mut walk)?;
                let backtrack = self.offsets(at, 4, &mut walk)?;
                let after_backtrack = after_array(at.checked_add(4)?, backtrack.len())?;
                for coverage in backtrack.into_iter().flatten() {
                    self.check_coverage_at(coverage, &mut walk)?;
                }
                let lookahead = self.offsets_at(at, after_backtrack, &mut walk)?;
                let after_lookahead = after_array(after_backtrack, lookahead.len())?;
                for coverage in lookahead.into_iter().flatten() {
                    self.check_coverage_at(coverage, &mut walk)?;
                }
                let substitutes = self.glyph_array(after_lookahead, &mut walk)?;
                Some(Subtable::Reverse(self.pairs(&coverage, &substitutes)?))
            }
            // the formats HarfBuzz 15.2.0 reads for glyph ids past 65,535, by default (its
            // `HB_NO_BEYOND_64K` is set only under `HB_MINI`, `hb-config.hh`; `SingleSubst.hh`,
            // `MultipleSubst.hh`, `AlternateSubst.hh`, `LigatureSubst.hh`,
            // `ReverseChainSingleSubst.hh`, `hb-ot-layout-gsubgpos.hh`'s `Context` and
            // `ChainContext`): not read here
            (SINGLE, 3 | 4)
            | (MULTIPLE | ALTERNATE | LIGATURE | REVERSE_CHAIN, 2)
            | (CONTEXT, 4..=6)
            | (CHAIN_CONTEXT, 4 | 5) => return None,
            // HarfBuzz skips any other format of these types, and any other type
            _ => None,
        };
        let glyphs = u64::try_from(self.glyphs).ok()?;
        self.hold::<u16>(rules.nested.len())?;
        Some(Part {
            outputs: subtable.as_ref().map_or(Some(0), |subtable| {
                u64::try_from(output_count(subtable)).ok()
            })?,
            subtable,
            contextual,
            nested: rules.nested.into_iter().collect(),
            records: rules.records,
            walk: 2_u64
                .saturating_add(glyphs)
                .saturating_add(walk.records.saturating_mul(3)),
            cost: 0,
        })
    }

    /// The glyphs of a coverage's `ranges` each with its substitute in `substitutes`, held.
    fn pairs(&mut self, ranges: &[(u16, u16)], substitutes: &[u16]) -> Option<Vec<(u16, u16)>> {
        let count = glyph_count(ranges).min(substitutes.len());
        self.hold::<(u16, u16)>(count)?;
        let mut pairs = Vec::with_capacity(count);
        pairs.extend(glyphs_of(ranges).zip(substitutes.iter().copied()));
        Some(pairs)
    }

    /// Reads a contextual subtable (`chain` for type 6) of `format` at `at`: the lookups its
    /// rules name, and its records and walk.
    fn context(
        &mut self,
        rules: &mut Rules,
        chain: bool,
        format: u16,
        at: usize,
        walk: &mut Walk,
    ) -> Option<()> {
        match format {
            1 | 2 => {
                self.check_coverage(at, 2, walk)?;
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
                        self.rule(rules, chain, rule, walk)?;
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
                            self.check_coverage_at(coverage, walk)?;
                        }
                    }
                    self.records(rules, position, walk)?;
                } else {
                    let count = u16_at(self.data, position)?;
                    let records = u16_at(self.data, position.checked_add(2)?)?;
                    self.walked(walk, u64::from(count).saturating_add(u64::from(records)))?;
                    let coverages_at = position.checked_add(4)?;
                    for i in 0..count {
                        let at_offset = coverages_at.checked_add(usize::from(i).checked_mul(2)?)?;
                        if let Some(coverage) = self.link(at, at_offset)? {
                            self.check_coverage_at(coverage, walk)?;
                        }
                    }
                    let records_at =
                        coverages_at.checked_add(usize::from(count).checked_mul(2)?)?;
                    self.lookup_records(rules, records_at, records, walk)?;
                }
            }
        }
        Some(())
    }

    /// Reads a rule of a contextual subtable's first or second format at `at`.
    fn rule(&mut self, rules: &mut Rules, chain: bool, at: usize, walk: &mut Walk) -> Option<()> {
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
                self.walked(walk, u64::from(count).saturating_add(1))?;
                position = position
                    .checked_add(2)?
                    .checked_add(usize::from(listed).checked_mul(2)?)?;
                if position > self.data.len() {
                    return None;
                }
            }
            self.records(rules, position, walk)
        } else {
            let count = u16_at(self.data, at)?;
            let records = u16_at(self.data, at.checked_add(2)?)?;
            self.walked(
                walk,
                u64::from(count)
                    .saturating_add(u64::from(records))
                    .saturating_add(1),
            )?;
            let records_at = at
                .checked_add(4)?
                .checked_add(usize::from(count.saturating_sub(1)).checked_mul(2)?)?;
            self.lookup_records(rules, records_at, records, walk)
        }
    }

    /// Reads a count of lookup records at `at` and the records after it.
    fn records(&mut self, rules: &mut Rules, at: usize, walk: &mut Walk) -> Option<()> {
        let count = u16_at(self.data, at)?;
        self.lookup_records(rules, at.checked_add(2)?, count, walk)
    }

    /// Reads `count` lookup records at `at`.
    fn lookup_records(
        &mut self,
        rules: &mut Rules,
        at: usize,
        count: u16,
        walk: &mut Walk,
    ) -> Option<()> {
        self.walked(walk, u64::from(count))?;
        rules.records = rules.records.saturating_add(u64::from(count));
        for i in 0..count {
            let record = at.checked_add(usize::from(i).checked_mul(4)?)?;
            rules
                .nested
                .insert(u16_at(self.data, record.checked_add(2)?)?);
        }
        Some(())
    }

    /// Counts `records` walked into `walk`, and takes them of the budget.
    fn walked(&mut self, walk: &mut Walk, records: u64) -> Option<()> {
        walk.add(records);
        self.spend(records)
    }

    /// The coverage whose offset from `base` lies at `base + at`; empty for a null offset.
    fn coverage(&mut self, base: usize, at: usize, walk: &mut Walk) -> Option<Vec<(u16, u16)>> {
        match self.link(base, base.checked_add(at)?)? {
            Some(coverage) => self.coverage_at(coverage, walk),
            None => Some(Vec::new()),
        }
    }

    /// The glyphs of the coverage at `at`, in order, as ranges of consecutive glyphs; `None`
    /// where they are not in order, or a range's coverage index is not the count before it.
    fn coverage_at(&mut self, at: usize, walk: &mut Walk) -> Option<Vec<(u16, u16)>> {
        let format = u16_at(self.data, at)?;
        let count = u16_at(self.data, at.checked_add(2)?)?;
        self.walked(walk, u64::from(count).saturating_add(1))?;
        let mut ranges: Vec<(u16, u16)> = Vec::new();
        match format {
            1 => {
                for glyph in self.glyphs_at(at.checked_add(4)?, count, walk)? {
                    match ranges.last_mut() {
                        Some((_, last)) if *last >= glyph => return None,
                        Some((_, last)) if last.checked_add(1) == Some(glyph) => *last = glyph,
                        _ => ranges.push((glyph, glyph)),
                    }
                }
            }
            2 => {
                let mut glyphs = 0_usize;
                for i in 0..count {
                    let range = at
                        .checked_add(4)?
                        .checked_add(usize::from(i).checked_mul(6)?)?;
                    let start = u16_at(self.data, range)?;
                    let end = u16_at(self.data, range.checked_add(2)?)?;
                    let index = usize::from(u16_at(self.data, range.checked_add(4)?)?);
                    if start > end
                        || ranges.last().is_some_and(|&(_, last)| last >= start)
                        || index != glyphs
                    {
                        return None;
                    }
                    // a range's glyphs are walked one by one
                    let length = usize::from(end.checked_sub(start)?).checked_add(1)?;
                    self.spend(u64::try_from(length).ok()?)?;
                    glyphs = glyphs.checked_add(length)?;
                    ranges.push((start, end));
                }
            }
            BEYOND_64K_COVERAGE_3 | BEYOND_64K_COVERAGE_4 => return None,
            // HarfBuzz reads no other format: an empty coverage
            _ => {}
        }
        Some(ranges)
    }

    /// Checks the coverage whose offset from `base` lies at `base + at` reads as
    /// [`Gsub::coverage_at`] reads it, range by range, its records counted; for a coverage whose
    /// glyphs are matched and not held (a context's).
    fn check_coverage(&mut self, base: usize, at: usize, walk: &mut Walk) -> Option<()> {
        match self.link(base, base.checked_add(at)?)? {
            Some(coverage) => self.check_coverage_at(coverage, walk),
            None => Some(()),
        }
    }

    /// [`Gsub::check_coverage`] of the coverage at `at`.
    fn check_coverage_at(&mut self, at: usize, walk: &mut Walk) -> Option<()> {
        let format = u16_at(self.data, at)?;
        let count = u16_at(self.data, at.checked_add(2)?)?;
        self.walked(walk, u64::from(count).saturating_add(1))?;
        match format {
            1 => {
                self.walked(walk, u64::from(count))?;
                let mut last = None;
                for i in 0..count {
                    let glyph = u16_at(self.data, record(at.checked_add(2)?, 2, i)?)?;
                    if last.is_some_and(|last| last >= glyph) {
                        return None;
                    }
                    last = Some(glyph);
                }
            }
            2 => {
                let (mut glyphs, mut last) = (0_usize, None);
                for i in 0..count {
                    let range = record(at.checked_add(2)?, 6, i)?;
                    let start = u16_at(self.data, range)?;
                    let end = u16_at(self.data, range.checked_add(2)?)?;
                    let index = usize::from(u16_at(self.data, range.checked_add(4)?)?);
                    if start > end || last.is_some_and(|last| last >= start) || index != glyphs {
                        return None;
                    }
                    glyphs = glyphs.checked_add(usize::from(end.checked_sub(start)?))?;
                    glyphs = glyphs.checked_add(1)?;
                    last = Some(end);
                }
            }
            BEYOND_64K_COVERAGE_3 | BEYOND_64K_COVERAGE_4 => return None,
            // HarfBuzz reads no other format: an empty coverage
            _ => {}
        }
        Some(())
    }

    /// Checks the class definition at `at` reads, and counts its records.
    fn class_def(&mut self, at: usize, walk: &mut Walk) -> Option<()> {
        let format = u16_at(self.data, at)?;
        let (count, size, start) = match format {
            1 => (u16_at(self.data, at.checked_add(4)?)?, 2, 6),
            2 => (u16_at(self.data, at.checked_add(2)?)?, 6, 4),
            BEYOND_64K_COVERAGE_3 | BEYOND_64K_COVERAGE_4 => return None,
            // HarfBuzz reads no other format: every glyph of class 0
            _ => return Some(()),
        };
        self.walked(walk, u64::from(count).saturating_add(1).saturating_mul(2))?;
        let end = at
            .checked_add(start)?
            .checked_add(usize::from(count).checked_mul(size)?)?;
        (end <= self.data.len()).then_some(())
    }

    /// The glyphs of a count-prefixed glyph array at `at`.
    fn glyph_array(&mut self, at: usize, walk: &mut Walk) -> Option<Vec<u16>> {
        let count = u16_at(self.data, at)?;
        self.walked(walk, 1)?;
        self.glyphs_at(at.checked_add(2)?, count, walk)
    }

    /// `count` glyph ids at `at`.
    fn glyphs_at(&mut self, at: usize, count: u16, walk: &mut Walk) -> Option<Vec<u16>> {
        self.walked(walk, u64::from(count))?;
        (0..count)
            .map(|i| u16_at(self.data, at.checked_add(usize::from(i).checked_mul(2)?)?))
            .collect()
    }

    /// The count-prefixed offsets at `base + at`, each from `base`, `None` for a null one.
    fn offsets(&mut self, base: usize, at: usize, walk: &mut Walk) -> Option<Vec<Option<usize>>> {
        self.offsets_at(base, base.checked_add(at)?, walk)
    }

    /// The count-prefixed offsets at `at`, each from `base`.
    fn offsets_at(
        &mut self,
        base: usize,
        at: usize,
        walk: &mut Walk,
    ) -> Option<Vec<Option<usize>>> {
        let count = u16_at(self.data, at)?;
        self.walked(walk, u64::from(count).saturating_add(1))?;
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

/// The lookups a contextual subtable's rules name, each once, and its lookup records, counted
/// while it is read.
#[derive(Debug, Default)]
struct Rules {
    nested: BTreeSet<u16>,
    records: u64,
}

/// Each glyph `subtable` outputs for the input glyphs in `glyphs`, given to `output`.
fn outputs(subtable: &Subtable, glyphs: &[bool], output: &mut impl FnMut(u16)) {
    let has = |glyph: u16| glyphs.get(usize::from(glyph)) == Some(&true);
    match subtable {
        Subtable::Delta { closes: false, .. } => {}
        Subtable::Delta { ranges, delta, .. } => {
            // only a glyph of the face is in `glyphs`
            let face = u16::try_from(glyphs.len()).unwrap_or(u16::MAX);
            for &(first, last) in ranges {
                if first < face {
                    for input in first..=last.min(face.saturating_sub(1)) {
                        if has(input) {
                            output(input.wrapping_add(*delta));
                        }
                    }
                }
            }
        }
        Subtable::Pairs(pairs) | Subtable::Reverse(pairs) => {
            for &(input, glyph) in pairs {
                if has(input) {
                    output(glyph);
                }
            }
        }
        Subtable::Ligatures { .. } => {
            for (first, ligature, rest) in ligature_rules(subtable) {
                if has(first) && rest.iter().all(|&glyph| has(glyph)) {
                    output(ligature);
                }
            }
        }
    }
}

/// Each glyph `subtable` can output, given to `output` as runs of glyphs, first and last: a
/// delta's range by range (one moved past the last glyph id in two runs, as the ids wrap),
/// another's glyph by glyph.
fn all_outputs(subtable: &Subtable, output: &mut impl FnMut(u16, u16)) {
    match subtable {
        Subtable::Delta { ranges, delta, .. } => {
            for &(first, last) in ranges {
                if first > last {
                    continue;
                }
                let (start, end) = (first.wrapping_add(*delta), last.wrapping_add(*delta));
                if start <= end {
                    output(start, end);
                } else {
                    output(start, u16::MAX);
                    output(0, end);
                }
            }
        }
        Subtable::Pairs(pairs) | Subtable::Reverse(pairs) => {
            for &(_, glyph) in pairs {
                output(glyph, glyph);
            }
        }
        Subtable::Ligatures { ligatures, .. } => {
            for &(_, ligature, _) in ligatures {
                output(ligature, ligature);
            }
        }
    }
}

/// The items one visit of `subtable` walks in [`Gsub::reached_at_least`] in a face of `face`
/// glyphs: the subtable itself, a delta's ranges, each compared whether it lies in the face,
/// and its glyphs of the face, a pair, a ligature and each of its components.
fn walked(subtable: &Subtable, face: u16) -> u64 {
    let items = match subtable {
        Subtable::Delta { ranges, .. } => ranges
            .iter()
            .filter(|&&(first, _)| first < face)
            .map(|&(first, last)| {
                usize::from(last.min(face.saturating_sub(1)).saturating_sub(first))
                    .saturating_add(1)
            })
            .fold(ranges.len(), usize::saturating_add),
        Subtable::Pairs(pairs) | Subtable::Reverse(pairs) => pairs.len(),
        Subtable::Ligatures {
            ligatures,
            components,
        } => ligatures.len().saturating_add(components.len()),
    };
    u64::try_from(items).map_or(u64::MAX, |items| items.saturating_add(1))
}

/// How many glyphs `subtable` outputs at most, one for each of its substitutions.
fn output_count(subtable: &Subtable) -> usize {
    match subtable {
        Subtable::Delta { ranges, .. } => glyph_count(ranges),
        Subtable::Pairs(pairs) | Subtable::Reverse(pairs) => pairs.len(),
        Subtable::Ligatures { ligatures, .. } => ligatures.len(),
    }
}

/// The ligatures of a ligature substitution, each its first glyph, its glyph and its
/// components after the first; none for another subtable.
fn ligature_rules(subtable: &Subtable) -> impl Iterator<Item = (u16, u16, &[u16])> {
    let (ligatures, components): (&[Ligature], &[u16]) = match subtable {
        Subtable::Ligatures {
            ligatures,
            components,
        } => (ligatures, components),
        _ => (&[], &[]),
    };
    let mut start = 0;
    ligatures.iter().map(move |&(first, glyph, end)| {
        let end = usize::try_from(end).unwrap_or(usize::MAX);
        let rest = components.get(start..end).unwrap_or_default();
        start = end;
        (first, glyph, rest)
    })
}

/// The glyphs of a coverage's `ranges`, in order.
fn glyphs_of(ranges: &[(u16, u16)]) -> impl Iterator<Item = u16> {
    ranges.iter().flat_map(|&(first, last)| first..=last)
}

/// How many glyphs a coverage's `ranges` hold.
fn glyph_count(ranges: &[(u16, u16)]) -> usize {
    ranges
        .iter()
        .map(|&(first, last)| usize::from(last.saturating_sub(first)).saturating_add(1))
        .fold(0, usize::saturating_add)
}

/// The longest run of consecutive glyph ids in a coverage's `ranges` (in order).
fn longest_run(ranges: &[(u16, u16)]) -> u32 {
    let (mut longest, mut run, mut last) = (0_u32, 0_u32, None::<u16>);
    for &(first, end) in ranges {
        let length = u32::from(end.saturating_sub(first)).saturating_add(1);
        run = match last {
            Some(last) if last.checked_add(1) == Some(first) => run.saturating_add(length),
            _ => length,
        };
        longest = longest.max(run);
        last = Some(end);
    }
    longest
}

/// The bytes `items` items of `T` take; `None` past `u64`.
fn bytes_of<T>(items: usize) -> Option<u64> {
    u64::try_from(items.checked_mul(size_of::<T>())?).ok()
}

/// The bytes this reader may hold for a table of `bytes` bytes: [`HELD_PER_BYTE`] a byte, and
/// at least [`HELD_MIN`]. Taken item by item at each item's size, a map's entries at
/// [`MAP_ENTRY`] times theirs. While a subtable's pairs or ligatures are read, their vectors
/// may hold three times their items as they grow (the buffer they leave and the one twice as
/// large they move to), until they are shrunk to their items; no closure runs then. A closure
/// that follows every substitution holds as much again as the table while it runs. So the most
/// bytes held per byte of table, past [`HELD_MIN`], are 48 while the table is read and 32
/// while a closure runs: a table of 2 MB holds under 100 MB. Besides, the vectors of the
/// lookups and the parts read, of at most 65,535 and 16,383 entries, may hold twice their
/// entries as they grow, and a few sets of at most 65,536 glyph or lookup ids each are held
/// while one lookup or one closure is read.
fn held(bytes: usize) -> u64 {
    u64::try_from(bytes)
        .map_or(u64::MAX, |bytes| bytes.saturating_mul(HELD_PER_BYTE))
        .max(HELD_MIN)
}

/// The work a table of `bytes` bytes may ask of this reader, in items walked: HarfBuzz's
/// allowance for checking a table of that size, 64 a byte, at least 16,384 and at most
/// 0x3FFF_FFFF ([`OPS_PER_BYTE`], [`OPS_MIN`], [`OPS_MAX`]). A table HarfBuzz reads is one
/// whose every offset, shared or not, it has checked within that allowance, each time it is
/// named.
fn budget(bytes: usize) -> u64 {
    u64::try_from(bytes)
        .map_or(OPS_MAX, |bytes| bytes.saturating_mul(OPS_PER_BYTE))
        .clamp(OPS_MIN, OPS_MAX)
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

    /// A closure's glyphs: those reached at least, or at most, none where that is `None` (no
    /// closure at most reaches no glyph, as it reaches its seed).
    trait Reached {
        fn set(&self) -> &[bool];
    }

    impl Reached for Vec<bool> {
        fn set(&self) -> &[bool] {
            self
        }
    }

    impl Reached for Option<Vec<bool>> {
        fn set(&self) -> &[bool] {
            self.as_deref().unwrap_or_default()
        }
    }

    fn set(glyphs: &[u16]) -> Vec<bool> {
        let mut set = vec![false; usize::from(GLYPHS)];
        for &glyph in glyphs {
            set[usize::from(glyph)] = true;
        }
        set
    }

    fn glyphs(set: &impl Reached) -> Vec<u16> {
        (0..GLYPHS)
            .filter(|&glyph| set.set().get(usize::from(glyph)) == Some(&true))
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
        let mut gsub = Gsub::parse(&table, GLYPHS).unwrap();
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

    /// HarfBuzz collects the output glyphs of every delta: of 0, which gives each glyph itself,
    /// and over a coverage of 0xFFFF glyphs or more, which its closure never takes.
    #[test]
    fn every_delta_outputs_its_glyphs() {
        let table = gsub(&[], &[], &[lookup(1, &[single_delta(&[5, 6], 0)])]);
        let zero = Gsub::parse(&table, GLYPHS).unwrap();
        let all = lookups(&[0]);
        assert_eq!(glyphs(&zero.outputs_at_most(&all)), [5, 6]);
        assert_eq!(glyphs(&zero.reached_at_least(&all, &set(&[5]))), [5]);
        assert_eq!(glyphs(&zero.reached_at_most(&all, &set(&[5]))), [5]);
        // by 1 over 0 to `last`, the table padded to 2 KB so that its budget holds the range
        let wide = |last: u16| {
            let mut subtable = words(&[1, 6, 1]);
            subtable.extend(words(&[2, 1, 0, last, 0]));
            let mut table = gsub(&[], &[], &[lookup(1, &[subtable])]);
            table.resize(2048, 0);
            table
        };
        let (mask, below) = (wide(0xFFFE), wide(0xFFFD));
        let (mask, below) = (
            Gsub::parse(&mask, GLYPHS).unwrap(),
            Gsub::parse(&below, GLYPHS).unwrap(),
        );
        assert_eq!(
            glyphs(&mask.outputs_at_most(&all)),
            (1..GLYPHS).collect::<Vec<_>>()
        );
        assert_eq!(glyphs(&mask.reached_at_least(&all, &set(&[1]))), [1]);
        assert_eq!(glyphs(&mask.reached_at_most(&all, &set(&[1]))), [1]);
        assert_eq!(
            glyphs(&below.reached_at_most(&all, &set(&[1]))),
            (1..GLYPHS).collect::<Vec<_>>()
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

    /// A table of no scripts or features whose lookup list names one lookup `lookups` times,
    /// that lookup of `kind` naming one `subtable` `subtables` times.
    fn shared(lookups: u16, kind: u16, subtables: u16, subtable: &[u8]) -> Vec<u8> {
        let mut table = words(&[1, 0, 10, 12, 14, 0, 0, lookups]);
        table.extend(words(&vec![2 + 2 * lookups; usize::from(lookups)]));
        table.extend(words(&[kind, 0, subtables]));
        table.extend(words(&vec![6 + 2 * subtables; usize::from(subtables)]));
        table.extend_from_slice(subtable);
        table
    }

    /// The review's table: a thousand lookup offsets to one lookup of a thousand subtable
    /// offsets to one single substitution over 65,534 glyphs, a million subtables' work from
    /// 4 KB, past what HarfBuzz allows a table of that size.
    #[test]
    fn a_table_naming_its_parts_past_its_size_does_not_read() {
        // a single substitution of the first format, by 1, over a range of 1 to 65,534
        let mut single = words(&[1, 6, 1]);
        single.extend(words(&[2, 1, 1, 65_534, 0]));
        let table = shared(1000, 1, 1000, &single);
        let start = std::time::Instant::now();
        assert!(Gsub::parse(&table, u16::MAX).is_none());
        println!(
            "1000 x 1000 single substitutions, {} bytes: {:?}",
            table.len(),
            start.elapsed()
        );
        // a chained context of the first format, its thousand rule sets one set of a thousand
        // offsets to one rule of one lookup record: the header, the coverage of glyph 1 at
        // 2006, the rule set at 2012 and its rule 2002 after it
        let mut context = words(&[1, 2006, 1000]);
        context.extend(words(&vec![2012; 1000]));
        context.extend(words(&[1, 1, 1]));
        context.extend(words(&[1000]));
        context.extend(words(&vec![2002; 1000]));
        context.extend(words(&[0, 1, 0, 1, 0, 0]));
        let table = shared(1, 6, 1, &context);
        let start = std::time::Instant::now();
        assert!(Gsub::parse(&table, u16::MAX).is_none());
        println!(
            "1000 x 1000 context rules, {} bytes: {:?}",
            table.len(),
            start.elapsed()
        );
    }

    /// A single substitution of the second format over a coverage of the second format, 3 to 5
    /// by 10 to 12; a range whose coverage index is not the count before it, and ranges out of
    /// order, do not read.
    #[test]
    fn a_coverage_of_ranges_reads_glyph_by_glyph() {
        let ranges = |coverage: &[u16]| {
            let mut subtable = words(&[2, 12, 3, 10, 11, 12]);
            subtable.extend(words(coverage));
            gsub(&[], &[], &[lookup(1, &[subtable])])
        };
        let table = ranges(&[2, 1, 3, 5, 0]);
        let gsub = Gsub::parse(&table, GLYPHS).unwrap();
        let all = lookups(&[0]);
        assert_eq!(glyphs(&gsub.reached_at_least(&all, &set(&[4]))), [4, 11]);
        assert_eq!(
            glyphs(&gsub.reached_at_most(&all, &set(&[3, 5]))),
            [3, 5, 10, 12]
        );
        assert_eq!(glyphs(&gsub.outputs_at_most(&all)), [10, 11, 12]);
        let two = ranges(&[2, 2, 3, 3, 0, 4, 5, 1]);
        let two = Gsub::parse(&two, GLYPHS).unwrap();
        assert_eq!(glyphs(&two.reached_at_least(&all, &set(&[5]))), [5, 12]);
        assert!(Gsub::parse(&ranges(&[2, 2, 3, 3, 0, 4, 5, 2]), GLYPHS).is_none());
        assert!(Gsub::parse(&ranges(&[2, 2, 4, 5, 0, 3, 3, 2]), GLYPHS).is_none());
        assert!(Gsub::parse(&ranges(&[2, 1, 5, 3, 0]), GLYPHS).is_none());
    }

    /// A multiple and an alternate substitution, 3 to 7 and 8, read alike.
    #[test]
    fn a_multiple_or_an_alternate_substitution_gives_each_of_its_glyphs() {
        // the header, the sequence or alternate set at 8, the coverage at 14
        let mut subtable = words(&[1, 14, 1, 8]);
        subtable.extend(words(&[2, 7, 8]));
        subtable.extend(words(&[1, 1, 3]));
        for kind in [MULTIPLE, ALTERNATE] {
            let table = gsub(&[], &[], &[lookup(kind, &[subtable.clone()])]);
            let gsub = Gsub::parse(&table, GLYPHS).unwrap();
            let all = lookups(&[0]);
            assert_eq!(glyphs(&gsub.reached_at_least(&all, &set(&[3]))), [3, 7, 8]);
            assert_eq!(glyphs(&gsub.reached_at_most(&all, &set(&[3]))), [3, 7, 8]);
            assert_eq!(glyphs(&gsub.reached_at_least(&all, &set(&[4]))), [4]);
            assert_eq!(glyphs(&gsub.outputs_at_most(&all)), [7, 8]);
        }
    }

    /// A contextual lookup 0 of `kind` with `subtable`, its rules naming lookup 1, which
    /// substitutes 3 by 9: the closure reaches 9 at most, not at least.
    fn assert_context(kind: u16, subtable: Vec<u8>) {
        let table = gsub(
            &[],
            &[],
            &[lookup(kind, &[subtable]), lookup(1, &[single(&[(3, 9)])])],
        );
        let gsub = Gsub::parse(&table, GLYPHS).unwrap();
        let context = gsub.lookup_of(0).unwrap();
        assert!(context.contextual);
        assert_eq!(context.nested, [1]);
        assert_eq!(context.records, 1);
        assert!(context.parts.is_empty());
        let all = lookups(&[0]);
        assert_eq!(glyphs(&gsub.reached_at_least(&all, &set(&[3]))), [3]);
        assert_eq!(glyphs(&gsub.reached_at_most(&all, &set(&[3]))), [3, 9]);
        assert_eq!(glyphs(&gsub.outputs_at_most(&all)), [9]);
    }

    #[test]
    fn a_context_of_glyphs_names_its_rules_lookups() {
        // the header, the rule set at 8, its rule at 12 (3 then 4, lookup 1 on the first), the
        // coverage at 22
        let mut subtable = words(&[1, 22, 1, 8]);
        subtable.extend(words(&[1, 4]));
        subtable.extend(words(&[2, 1, 4, 0, 1]));
        subtable.extend(words(&[1, 1, 3]));
        assert_context(CONTEXT, subtable);
        // chained: the header, the rule set at 8, its rule at 12 (no backtrack, 3 then 4, no
        // lookahead, lookup 1 on the first), the coverage at 26
        let mut subtable = words(&[1, 26, 1, 8]);
        subtable.extend(words(&[1, 4]));
        subtable.extend(words(&[0, 2, 4, 0, 1, 0, 1]));
        subtable.extend(words(&[1, 1, 3]));
        assert_context(CHAIN_CONTEXT, subtable);
    }

    #[test]
    fn a_context_of_classes_names_its_rules_lookups() {
        // the header (class set 0 none, class set 1 at 12), its rule at 16 (one glyph, lookup
        // 1 on it), a class definition of the second format at 24 (3 is class 1), the
        // coverage at 34
        let mut subtable = words(&[2, 34, 24, 2, 0, 12]);
        subtable.extend(words(&[1, 4]));
        subtable.extend(words(&[1, 1, 0, 1]));
        subtable.extend(words(&[2, 1, 3, 3, 1]));
        subtable.extend(words(&[1, 1, 3]));
        assert_context(CONTEXT, subtable);
        // the same with a class definition of the first format at 24 (from 3, one glyph, of
        // class 1), the coverage at 32
        let mut subtable = words(&[2, 32, 24, 2, 0, 12]);
        subtable.extend(words(&[1, 4]));
        subtable.extend(words(&[1, 1, 0, 1]));
        subtable.extend(words(&[1, 3, 1, 1]));
        subtable.extend(words(&[1, 1, 3]));
        assert_context(CONTEXT, subtable);
        // chained: the header (three class definitions, class set 1 at 16), its rule at 20
        // (no backtrack, one glyph, no lookahead, lookup 1 on it), the input class definition
        // at 32, the coverage at 42; the backtrack and lookahead class definitions none
        let mut subtable = words(&[2, 42, 0, 32, 0, 2, 0, 16]);
        subtable.extend(words(&[1, 4]));
        subtable.extend(words(&[0, 1, 0, 1, 0, 1]));
        subtable.extend(words(&[2, 1, 3, 3, 1]));
        subtable.extend(words(&[1, 1, 3]));
        assert_context(CHAIN_CONTEXT, subtable);
        // a class definition whose ranges run past the table does not read
        let mut subtable = words(&[2, 34, 24, 2, 0, 12]);
        subtable.extend(words(&[1, 4]));
        subtable.extend(words(&[1, 1, 0, 1]));
        subtable.extend(words(&[2, 100, 3, 3, 1]));
        subtable.extend(words(&[1, 1, 3]));
        let table = gsub(&[], &[], &[lookup(CONTEXT, &[subtable])]);
        assert!(Gsub::parse(&table, GLYPHS).is_none());
    }

    #[test]
    fn a_context_of_coverages_names_its_records_lookups() {
        // one coverage at 12, lookup 1 on it
        let mut subtable = words(&[3, 1, 1, 12, 0, 1]);
        subtable.extend(words(&[1, 1, 3]));
        assert_context(CONTEXT, subtable);
    }

    /// A reverse chaining substitution, 3 to 12 after a 4: never in the closure at least, as
    /// HarfBuzz follows it only where its context is reached.
    #[test]
    fn a_reverse_chaining_substitution_counts_at_most() {
        // the header, the coverage at 14, the backtrack's coverage at 20
        let mut subtable = words(&[1, 14, 1, 20, 0, 1, 12]);
        subtable.extend(words(&[1, 1, 3]));
        subtable.extend(words(&[1, 1, 4]));
        let table = gsub(&[], &[], &[lookup(REVERSE_CHAIN, &[subtable])]);
        let gsub = Gsub::parse(&table, GLYPHS).unwrap();
        let all = lookups(&[0]);
        assert_eq!(glyphs(&gsub.reached_at_least(&all, &set(&[3, 4]))), [3, 4]);
        assert_eq!(glyphs(&gsub.reached_at_most(&all, &set(&[3]))), [3, 12]);
        assert_eq!(glyphs(&gsub.outputs_at_most(&all)), [12]);
    }

    /// A closure HarfBuzz may stop short reaches its seed at least: a rule recursing into a
    /// lookup that recurses again, and more work than its budget.
    #[test]
    fn a_closure_harfbuzz_may_cut_short_reaches_its_seed_at_least() {
        // lookup 0 substitutes 1 by 2; lookup 1 a context of lookup 0, lookup 2 of lookup 1
        let table = gsub(
            &[],
            &[],
            &[
                lookup(1, &[single(&[(1, 2)])]),
                lookup(6, &[chained(&[1], 0)]),
                lookup(6, &[chained(&[1], 1)]),
            ],
        );
        let gsub = Gsub::parse(&table, GLYPHS).unwrap();
        assert_eq!(
            glyphs(&gsub.reached_at_least(&lookups(&[0, 1]), &set(&[1]))),
            [1, 2]
        );
        assert_eq!(
            glyphs(&gsub.reached_at_least(&lookups(&[0, 2]), &set(&[1]))),
            [1]
        );
        assert_eq!(
            glyphs(&gsub.reached_at_most(&lookups(&[0, 2]), &set(&[1]))),
            [1, 2]
        );
        // in a face of 65,535 glyphs each recursion charges every glyph: 240 recursions spend
        // over the budget in 18 rounds, 2 do not
        let mut seed = vec![false; usize::from(u16::MAX)];
        seed[1] = true;
        for (named, reached) in [(1, true), (120, false)] {
            let table = recursing(named, 2);
            let gsub = Gsub::parse(&table, u16::MAX).unwrap();
            let least = gsub.reached_at_least(&lookups(&[0, 1]), &seed);
            assert_eq!(least[2], reached, "{named}");
            let most = gsub.reached_at_most(&lookups(&[0, 1]), &seed);
            assert_eq!(most.set().get(2), Some(&true));
        }
    }

    /// Lookup 0 substitutes 1 by 2; lookup 1 names `named` times one chained context of
    /// `records` lookup records, each of lookup 0.
    fn recursing(named: u16, records: u16) -> Vec<u8> {
        let mut context = words(&[3, 0, 1, 12 + 4 * records, 0, records]);
        context.extend(words(&vec![0; 2 * usize::from(records)]));
        context.extend(words(&[1, 1, 1]));
        let mut recursing = words(&[6, 0, named]);
        recursing.extend(words(&vec![6 + 2 * named; usize::from(named)]));
        recursing.extend(context);
        gsub(&[], &[], &[lookup(1, &[single(&[(1, 2)])]), recursing])
    }

    /// HarfBuzz counts a recursion into a rule's lookup as a visit, and a lookup past the list
    /// too: 35,000 visits in a round complete, 35,001 may not (5,833 namings of a context of six
    /// records, within the subtables HarfBuzz checks).
    #[test]
    fn a_closure_of_more_visits_than_harfbuzz_makes_reaches_its_seed_at_least() {
        let table = recursing(5_833, 6);
        let gsub = Gsub::parse(&table, GLYPHS).unwrap();
        assert_eq!(gsub.lookup_of(1).map(|lookup| lookup.records), Some(34_998));
        assert_eq!(
            glyphs(&gsub.reached_at_least(&lookups(&[0, 1]), &set(&[1]))),
            [1, 2]
        );
        assert_eq!(
            glyphs(&gsub.reached_at_least(&lookups(&[0, 1, 7]), &set(&[1]))),
            [1]
        );
        assert_eq!(
            glyphs(&gsub.reached_at_most(&lookups(&[0, 1, 7]), &set(&[1]))),
            [1, 2]
        );
    }

    /// Round 5's review, input A: the closure of 17 lookups, each substituting one glyph by the
    /// next in falling order (lookup 16 substitutes 1 by 2, lookup 0 17 by 18), grows by one
    /// glyph a round; the lookup list names besides, `named` times, one delta of 1,000 over
    /// glyphs 0 to 999 of a face of 1,000, whose outputs fall past the face; the table padded
    /// to 240,000 bytes. Named once, the closure runs its 17 rounds; named 14,700 times, one
    /// round walks 14.7 million glyphs and the second passes the closure's allowance, and the
    /// closure gives its seed at once instead of 18 rounds' work.
    #[test]
    fn a_closure_of_rounds_past_its_allowance_reaches_its_seed_at_least() {
        const SMALL: u16 = 17;
        let growing = |named: u16| {
            let small: Vec<Vec<u8>> = (0..SMALL)
                .map(|index| lookup(1, &[single(&[(SMALL - index, SMALL + 1 - index)])]))
                .collect();
            let mut delta = words(&[1, 6, 1_000]);
            delta.extend(words(&[2, 1, 0, 999, 0]));
            let delta = lookup(1, &[delta]);
            let count = SMALL + named;
            let mut at = 2 + 2 * usize::from(count);
            let mut offsets = Vec::new();
            let mut bodies = Vec::new();
            for body in small.iter().chain([&delta]) {
                offsets.push(u16::try_from(at).unwrap());
                bodies.extend_from_slice(body);
                at += body.len();
            }
            let last = offsets.pop().unwrap();
            offsets.extend(std::iter::repeat_n(last, usize::from(named)));
            let mut table = words(&[1, 0, 10, 12, 14, 0, 0, count]);
            table.extend(words(&offsets));
            table.extend(bodies);
            table.resize(240_000, 0);
            table
        };
        let mut seed = vec![false; 1_000];
        seed[1] = true;
        for (named, reached) in [(1, 1..=18), (14_700, 1..=1)] {
            let table = growing(named);
            let gsub = Gsub::parse(&table, 1_000).unwrap();
            let all: BTreeSet<u16> = (0..SMALL + named).collect();
            assert!(gsub.closure_completes(&all), "{named}");
            let start = std::time::Instant::now();
            let least = gsub.reached_at_least(&all, &seed);
            println!("a delta named {named} times: {:?}", start.elapsed());
            let least: Vec<u16> = (0..1_000)
                .filter(|&glyph| least[usize::from(glyph)])
                .collect();
            assert_eq!(least, reached.collect::<Vec<u16>>(), "{named}");
        }
    }

    /// Round 6's review, must 1: input A's 17 growing lookups in a face of 80 glyphs, and,
    /// named 165 times, a delta whose coverage is 30,000 ranges of one glyph each, at glyphs
    /// 80, 82, 84 and on, all past the face. A round walks the delta's ranges each time it is
    /// named, though none lies in the face: about 4.95 million items, so the third round passes
    /// the closure's allowance (64 for each of the table's about 180,800 bytes) and the closure
    /// gives its seed, where charging only the glyphs in the face let all 18 rounds run.
    #[test]
    fn a_delta_s_ranges_past_the_face_are_charged_each_round() {
        const SMALL: u16 = 17;
        const NAMED: u16 = 165;
        const RANGES: u16 = 30_000;
        const FACE: u16 = 80;
        let mut delta = words(&[1, 6, 1, 2, RANGES]);
        delta.extend(words(
            &(0..RANGES)
                .flat_map(|index| [FACE + 2 * index, FACE + 2 * index, index])
                .collect::<Vec<_>>(),
        ));
        let delta = lookup(1, &[delta]);
        let small: Vec<Vec<u8>> = (0..SMALL)
            .map(|index| lookup(1, &[single(&[(SMALL - index, SMALL + 1 - index)])]))
            .collect();
        let count = SMALL + NAMED;
        let mut at = 2 + 2 * usize::from(count);
        let mut offsets = Vec::new();
        let mut bodies = Vec::new();
        for body in small.iter().chain([&delta]) {
            offsets.push(u16::try_from(at).unwrap());
            bodies.extend_from_slice(body);
            at += body.len();
        }
        let last = offsets.pop().unwrap();
        offsets.extend(std::iter::repeat_n(last, usize::from(NAMED)));
        let mut table = words(&[1, 0, 10, 12, 14, 0, 0, count]);
        table.extend(words(&offsets));
        table.extend(bodies);
        let gsub = Gsub::parse(&table, FACE).unwrap();
        let all: BTreeSet<u16> = (0..count).collect();
        assert!(gsub.closure_completes(&all));
        let mut seed = vec![false; usize::from(FACE)];
        seed[1] = true;
        let least = gsub.reached_at_least(&all, &seed);
        let least: Vec<u16> = (0..FACE)
            .filter(|&glyph| least[usize::from(glyph)])
            .collect();
        assert_eq!(least, [1]);
    }

    /// Round 5's review, input B: the lookup list names 1,000 times one chained context of
    /// 16,000 lookup records, of lookups 0 to 15,999; the table padded to 256,000 bytes. Each
    /// closure and collection of outputs visits the context's records once, not once for each
    /// of its namings: the filing's 56 closures of each bound and 27 collections run at once.
    #[test]
    fn a_context_named_many_times_is_visited_once() {
        const NAMED: u16 = 1_000;
        const RECORDS: u16 = 16_000;
        let mut context = words(&[3, 0, 1, 12 + 4 * RECORDS, 0, RECORDS]);
        context.extend(words(
            &(0..RECORDS)
                .flat_map(|index| [0, index])
                .collect::<Vec<_>>(),
        ));
        context.extend(words(&[1, 1, 1]));
        let mut table = words(&[1, 0, 10, 12, 14, 0, 0, NAMED]);
        table.extend(words(&vec![2 + 2 * NAMED; usize::from(NAMED)]));
        table.extend(words(&[CHAIN_CONTEXT, 0, 1, 8]));
        table.extend(context);
        table.resize(256_000, 0);
        let gsub = Gsub::parse(&table, GLYPHS).unwrap();
        let all: BTreeSet<u16> = (0..NAMED).collect();
        // the lookup and its context read once, and one lookup reached
        assert_eq!((gsub.read.len(), gsub.parts.len()), (1, 1));
        assert_eq!(gsub.reachable(&all).len(), 1);
        let start = std::time::Instant::now();
        for _ in 0..56 {
            assert_eq!(glyphs(&gsub.reached_at_least(&all, &set(&[1]))), [1]);
            assert_eq!(glyphs(&gsub.reached_at_most(&all, &set(&[1]))), [1]);
        }
        for _ in 0..27 {
            assert!(glyphs(&gsub.outputs_at_most(&all)).is_empty());
        }
        println!(
            "a context of 16,000 records named 1,000 times, 139 closures: {:?}",
            start.elapsed()
        );
    }

    /// The review's table of a feature collection past its size: `cyrl`, `grek` and `latn` name
    /// one script of 2,001 language systems at distinct offsets in an area of `0xFFFF`, each
    /// listing 65,535 feature indices of `0xFFFF`; the nine feature tags exist and no system
    /// lists them; the lookup list is empty.
    #[test]
    fn a_feature_collection_past_the_table_s_size_does_not_read() {
        const SYSTEMS: u16 = 2_001;
        // the header, the script list at 10, the feature list at 30, the lookup list at 90,
        // the script at 92, the area after it
        let mut table = words(&[1, 0, 10, 30, 90]);
        table.extend(words(&[3]));
        for tag in [b"cyrl", b"grek", b"latn"] {
            table.extend_from_slice(tag);
            table.extend(words(&[82]));
        }
        table.extend(words(&[9]));
        for tag in [
            b"c2cp", b"c2sc", b"ordn", b"pcap", b"sinf", b"smcp", b"subs", b"sups", b"titl",
        ] {
            table.extend_from_slice(tag);
            table.extend(words(&[56]));
        }
        table.extend(words(&[0, 0]));
        table.extend(words(&[0]));
        let systems = 4 + 6 * SYSTEMS;
        table.extend(words(&[0, SYSTEMS]));
        for system in 0..SYSTEMS {
            table.extend_from_slice(b"dflt");
            table.extend(words(&[systems + 2 * system]));
        }
        table.resize(
            table.len() + 2 * usize::from(SYSTEMS) + 6 + 2 * 65_535,
            0xFF,
        );
        let mut gsub = Gsub::parse(&table, u16::MAX).unwrap();
        let start = std::time::Instant::now();
        assert_eq!(gsub.lookups(&[*b"cyrl"], Some(*b"smcp")), None);
        println!(
            "2001 language systems of 65,535 indices, {} bytes: {:?}",
            table.len(),
            start.elapsed()
        );
    }

    /// The review's lookup list: 10,900 lookups, 7,000 of them distinct, each an extension of
    /// 65,535 subtables whose offsets are null or name no extension of the first format. The
    /// first lookup's subtables pass the subtables HarfBuzz checks ([`MAX_SUBTABLES`]), which
    /// refuses the table before any lookup is read; the spend on each subtable offset a lookup
    /// reads no longer decides alone (the offsets read under that limit are fewer than the least
    /// budget).
    #[test]
    fn a_lookup_list_of_null_offsets_past_its_size_does_not_read() {
        const NAMED: u16 = 10_900;
        const DISTINCT: u16 = 7_000;
        let mut table = words(&[1, 0, 10, 12, 14, 0, 0, NAMED]);
        let first = 2 + 2 * NAMED;
        table.extend(words(
            &(0..NAMED)
                .map(|named| first + 6 * (named % DISTINCT))
                .collect::<Vec<_>>(),
        ));
        for _ in 0..DISTINCT {
            table.extend(words(&[EXTENSION, 0, u16::MAX]));
        }
        table.resize(table.len() + 2 * 65_535, 0);
        let start = std::time::Instant::now();
        assert!(Gsub::parse(&table, u16::MAX).is_none());
        println!(
            "10,900 lookups of 65,535 null offsets, {} bytes: {:?}",
            table.len(),
            start.elapsed()
        );
    }

    /// A table of one single substitution lookup of `subtables` subtables 6 bytes apart, each
    /// `header` (given the offset from it to the coverage) and then the glyphs after it, all of
    /// one coverage of glyphs 0 to 65,533, padded with zeros to `size` bytes.
    fn overlapping(subtables: u16, header: impl Fn(u16) -> [u16; 3], size: usize) -> Vec<u8> {
        let first = 6 + 2 * subtables;
        let mut table = words(&[1, 0, 10, 12, 14, 0, 0, 1, 4, 1, 0, subtables]);
        table.extend(words(
            &(0..subtables)
                .map(|subtable| first + 6 * subtable)
                .collect::<Vec<_>>(),
        ));
        for subtable in 0..subtables {
            table.extend(words(&header(6 * (subtables - subtable))));
        }
        table.extend(words(&[2, 1, 0, 65_533, 0]));
        table.resize(size, 0);
        table
    }

    /// The review's table of overlapping arrays: 800 single substitutions of the second
    /// format 6 bytes apart, each of one coverage of 65,534 glyphs and 65,535 substitutes, the
    /// array of each running over those after it and 1.7 MB of padding. Within the budget, it
    /// would hold 52 million pairs, and a closure as many substitutions; it holds at most
    /// 16 bytes a byte and gives `None`.
    #[test]
    fn a_table_of_overlapping_arrays_past_its_held_bytes_does_not_read() {
        let table = overlapping(800, |coverage| [2, coverage, u16::MAX], 1_700_000);
        let start = std::time::Instant::now();
        assert!(Gsub::parse(&table, u16::MAX).is_none());
        println!(
            "800 overlapping arrays of 65,535 substitutes, {} bytes: {:?}",
            table.len(),
            start.elapsed()
        );
    }

    /// A closure that follows every substitution holds one for each glyph of a delta's
    /// coverage: one delta over 65,534 glyphs, within the bytes any table may hold, reaches
    /// its glyphs; twenty in a table of 32 KB, read within its budget and its held bytes, would
    /// hold over 15 MB and give `None`.
    #[test]
    fn a_closure_past_the_held_bytes_is_none() {
        let mut seed = vec![false; usize::from(u16::MAX)];
        seed[1] = true;
        let one = overlapping(1, |coverage| [1, coverage, 1], 32_768);
        let one = Gsub::parse(&one, u16::MAX).unwrap();
        let most = one.reached_at_most(&lookups(&[0]), &seed).unwrap();
        assert!(most[2] && most[65_534]);
        let twenty = overlapping(20, |coverage| [1, coverage, 1], 32_768);
        let twenty = Gsub::parse(&twenty, u16::MAX).unwrap();
        assert!(twenty.allowance - twenty.held < HELD_MIN);
        assert_eq!(twenty.reached_at_most(&lookups(&[0]), &seed), None);
        assert_eq!(twenty.reached_at_least(&lookups(&[0]), &seed), seed);
    }

    /// The review's contexts of wide coverages: 2,300 chained contexts of the third format, each
    /// of a backtrack, an input and a lookahead coverage of 500 glyphs as one range, read within
    /// the budget of their 42 KB, as each coverage is checked range by range.
    #[test]
    fn contexts_of_wide_coverages_read_within_the_budget() {
        const RULES: u16 = 2_300;
        let first = 6 + 2 * RULES;
        let mut table = words(&[1, 0, 10, 12, 14, 0, 0, 1, 4, CHAIN_CONTEXT, 0, RULES]);
        table.extend(words(
            &(0..RULES).map(|rule| first + 16 * rule).collect::<Vec<_>>(),
        ));
        for rule in 0..RULES {
            let coverage = 16 * (RULES - rule);
            table.extend(words(&[
                3,
                1,
                coverage,
                1,
                coverage + 10,
                1,
                coverage + 20,
                0,
            ]));
        }
        for start in [100, 600, 1100] {
            table.extend(words(&[2, 1, start, start + 499, 0]));
        }
        let gsub = Gsub::parse(&table, GLYPHS).unwrap();
        assert!(gsub.lookup_of(0).unwrap().contextual);
        assert_eq!(gsub.lookup_of(0).unwrap().records, 0);
    }

    /// The formats HarfBuzz 15.2.0 reads beyond 64K glyphs by default (`HB_NO_BEYOND_64K` is
    /// set only under `HB_MINI`), which this does not read, make the table unreadable here:
    /// single substitutions 3 and 4, multiple, alternate and ligature 2, contexts 4 to 6,
    /// chained contexts 4 and 5, reverse chaining 2. A format HarfBuzz does not read either
    /// is skipped by both.
    #[test]
    fn a_format_harfbuzz_reads_beyond_64k_does_not_read() {
        let table = |kind: u16, format: u16| {
            gsub(
                &[],
                &[],
                &[lookup(kind, &[words(&[format, 0, 0, 0, 0, 0])])],
            )
        };
        for (kind, format) in [
            (SINGLE, 3),
            (SINGLE, 4),
            (MULTIPLE, 2),
            (ALTERNATE, 2),
            (LIGATURE, 2),
            (CONTEXT, 4),
            (CONTEXT, 5),
            (CONTEXT, 6),
            (CHAIN_CONTEXT, 4),
            (CHAIN_CONTEXT, 5),
            (REVERSE_CHAIN, 2),
        ] {
            assert!(
                Gsub::parse(&table(kind, format), GLYPHS).is_none(),
                "{kind} {format}"
            );
            let extended = gsub(
                &[],
                &[],
                &[lookup(
                    EXTENSION,
                    &[extension(kind, &words(&[format, 0, 0]))],
                )],
            );
            assert!(Gsub::parse(&extended, GLYPHS).is_none(), "{kind} {format}");
        }
        for (kind, format) in [
            (SINGLE, 5),
            (MULTIPLE, 3),
            (LIGATURE, 0),
            (CONTEXT, 7),
            (CHAIN_CONTEXT, 6),
            (REVERSE_CHAIN, 3),
            (9, 1),
        ] {
            assert!(
                Gsub::parse(&table(kind, format), GLYPHS).is_some(),
                "{kind} {format}"
            );
        }
    }

    /// Coverages and class definitions of formats 3 and 4, read by HarfBuzz beyond 64K glyphs,
    /// make the table unreadable here; of format 5, which HarfBuzz does not read, they are
    /// empty.
    #[test]
    fn a_coverage_or_a_class_definition_beyond_64k_does_not_read() {
        for (format, reads) in [(3, false), (4, false), (5, true)] {
            // a single substitution of the second format, its coverage at 8
            let single = gsub(
                &[],
                &[],
                &[lookup(SINGLE, &[words(&[2, 8, 1, 9, format, 0])])],
            );
            assert_eq!(Gsub::parse(&single, GLYPHS).is_some(), reads, "{format}");
            // a context of glyphs, its coverage at 8
            let context = gsub(
                &[],
                &[],
                &[lookup(CONTEXT, &[words(&[1, 8, 0, 0, format, 0])])],
            );
            assert_eq!(Gsub::parse(&context, GLYPHS).is_some(), reads, "{format}");
            // a context of classes: the coverage at 8, the class definition at 12
            let classes = gsub(
                &[],
                &[],
                &[lookup(CONTEXT, &[words(&[2, 8, 12, 0, 1, 0, format, 0])])],
            );
            assert_eq!(Gsub::parse(&classes, GLYPHS).is_some(), reads, "{format}");
        }
    }

    /// HarfBuzz checks each lookup's subtables as the lookup list names it, and drops what
    /// comes once 0x4000 are named (`HB_SANITIZE_MAX_SUBTABLES`, `Lookup::sanitize`): a table
    /// naming that many does not read here.
    #[test]
    fn a_table_of_more_subtables_than_harfbuzz_checks_does_not_read() {
        let subtable = single(&[(1, 2)]);
        assert!(Gsub::parse(&shared(1, SINGLE, 0x3FFF, &subtable), GLYPHS).is_some());
        assert!(Gsub::parse(&shared(1, SINGLE, 0x4000, &subtable), GLYPHS).is_none());
        assert!(Gsub::parse(&shared(3, SINGLE, 0x1555, &subtable), GLYPHS).is_some());
        assert!(Gsub::parse(&shared(2, SINGLE, 0x2000, &subtable), GLYPHS).is_none());
    }

    /// HarfBuzz takes an extension lookup whose subtables are not all of one type for broken
    /// (`Lookup::sanitize`), a null subtable or an extension of another format of type 0: such
    /// a lookup does not read here. A table of version 1.2 whose 32-bit lists HarfBuzz reads
    /// does not read either.
    #[test]
    fn what_harfbuzz_takes_for_broken_or_reads_otherwise_does_not_read() {
        let ext = extension(SINGLE, &single(&[(1, 2)]));
        let mut null = words(&[EXTENSION, 0, 2, 10, 0]);
        null.extend_from_slice(&ext);
        assert!(Gsub::parse(&gsub(&[], &[], &[null]), GLYPHS).is_none());
        let other = words(&[2, SINGLE, 0, 8]);
        let mixed = lookup(EXTENSION, &[ext.clone(), other.clone()]);
        assert!(Gsub::parse(&gsub(&[], &[], &[mixed]), GLYPHS).is_none());
        let all_other = lookup(EXTENSION, &[other.clone(), other]);
        assert!(Gsub::parse(&gsub(&[], &[], &[all_other]), GLYPHS).is_some());
        // version 1.2, empty lists at 26, 28 and 30, no 32-bit list or one
        let plain = words(&[1, 2, 26, 28, 30, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert!(Gsub::parse(&plain, GLYPHS).is_some());
        for list in [8, 10, 12] {
            let mut wide = plain.clone();
            wide[2 * list + 1] = 26;
            assert!(Gsub::parse(&wide, GLYPHS).is_none(), "{list}");
        }
    }

    /// A part named more than once is read once and counts as often as it is named, within
    /// the budget.
    #[test]
    fn a_shared_part_reads_as_its_copies() {
        let table = shared(3, 1, 3, &single(&[(1, 2)]));
        let shared = Gsub::parse(&table, GLYPHS).unwrap();
        assert_eq!((shared.read.len(), shared.parts.len()), (1, 1));
        for index in 0..3 {
            assert_eq!(
                glyphs(&shared.reached_at_least(&lookups(&[index]), &set(&[1]))),
                [1, 2]
            );
        }
        assert_eq!(glyphs(&shared.outputs_at_most(&lookups(&[0, 1, 2]))), [2]);
        let three = || lookup(1, &vec![single(&[(1, 2)]); 3]);
        let copied = gsub(&[], &[], &[three(), three(), three()]);
        let copies = Gsub::parse(&copied, GLYPHS).unwrap();
        assert_eq!((copies.read.len(), copies.parts.len()), (3, 9));
        for index in 0..3 {
            assert_eq!(
                copies.lookup_of(index).map(|lookup| lookup.walk),
                shared.lookup_of(index).map(|lookup| lookup.walk)
            );
        }
        assert_eq!(
            budget(table.len()) - shared.budget,
            budget(copied.len()) - copies.budget
        );
    }
}
