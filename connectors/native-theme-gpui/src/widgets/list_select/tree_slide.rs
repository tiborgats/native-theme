//! The sliding of a [`SelectingTree`](super::SelectingTree)'s rows as a
//! folder opens or closes (`tree.rows_transition`): its rows come out from
//! under its own, the lower end first, or go back there, and the rows below
//! move with them (kde-more.md K1309). gpui-component's tree puts the rows
//! at their new places at once, so those under the folder are drawn for the
//! while on a sheet from the folder's lower edge, which cuts them there. No
//! pointer is on any part of the sheet ([`Inert`]): what an application lays
//! in a row stands on it a second time, and a press goes to the tree's own
//! rows, which are at their new places already.

use std::collections::HashMap;
use std::rc::Rc;
use std::time::Instant;

use gpui::{
    AnyElement, InteractiveElement as _, IntoElement as _, ParentElement as _, SharedString,
    Styled as _, div, px,
};
use gpui_base::ScrollbarHandle as _;
use gpui_component::tree::{TreeEntry, TreeState};

use super::super::frame::Motion;
use super::super::popup::Inert;
use super::super::tree_place::TreePlace;

/// A tree's row as it was last drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Drawn {
    id: SharedString,
    depth: usize,
    /// Whether the folder was open; `None` for a row that is none.
    open: Option<bool>,
}

/// The rows a tree last drew and the folder whose rows slide.
#[derive(Default)]
pub(super) struct TreeSlide {
    drawn: Vec<Drawn>,
    running: Option<Running>,
}

/// A folder's rows on their way.
struct Running {
    folder: SharedString,
    opens: bool,
    /// The share of their height the rows showed when it began.
    from: f32,
    since: Instant,
    /// The folder's rows, all that show in it when it is open.
    own: Vec<(Rc<TreeEntry>, TreePlace)>,
    /// The rows below the folder's that the sheet has shown, by their index
    /// among the tree's: a copy of an entry copies all it holds, so each is
    /// made once.
    below: HashMap<usize, Rc<TreeEntry>>,
}

/// The rows from a folder's on as a slide has them now.
pub(super) struct SlideFrame {
    /// The folder's row, under which no row is drawn but by the sheet.
    pub(super) folder: usize,
    /// How high a row is, and the sheet.
    row: f32,
    high: f32,
    rows: Vec<SlideRow>,
}

/// A row on the sheet.
pub(super) struct SlideRow {
    /// Where its upper edge is, from the folder's lower.
    top: f32,
    /// Its index among the tree's rows, or the one it had.
    pub(super) ix: usize,
    /// Whether it is a row of the tree: one of a closing folder is no more.
    pub(super) stands: bool,
    pub(super) entry: Rc<TreeEntry>,
    pub(super) place: TreePlace,
}

impl Running {
    /// The share of their height the folder's rows show at `now`; `None`
    /// where they have arrived.
    fn share(&self, motion: Motion, now: Instant) -> Option<f32> {
        let passed = motion.passed(now.saturating_duration_since(self.since));
        let to = if self.opens { 1.0 } else { 0.0 };
        (passed < 1.0).then(|| self.from + (to - self.from) * motion.curve(passed))
    }
}

impl TreeSlide {
    /// `tree` is about to be drawn at `now`, its rows at `places`: a folder
    /// opened or closed since, and nothing else, begins to slide where the
    /// theme has them move by `motion`, from where its rows are if they were
    /// still on their way. What the sheet then shows; `None` where no row
    /// slides, and where the folder's row is out of view. Without a `motion`
    /// the rows are not even looked at, and the first frame with one again
    /// slides nothing.
    pub(super) fn frame(
        &mut self,
        tree: &TreeState,
        places: &[TreePlace],
        motion: Option<Motion>,
        now: Instant,
    ) -> Option<SlideFrame> {
        let Some(motion) = motion else {
            *self = Self::default();
            return None;
        };
        let rows: Vec<Drawn> = (0..)
            .map_while(|row| tree.entry(row))
            .map(|entry| Drawn {
                id: entry.item().id.clone(),
                depth: entry.depth(),
                open: entry.is_folder().then(|| entry.is_expanded()),
            })
            .collect();
        let count = self.drawn.len();
        if rows != self.drawn {
            self.running = turned(&self.drawn, &rows).and_then(|(folder, opens)| {
                let (entry, place) = (tree.entry(folder)?, places.get(folder)?);
                let id = entry.item().id.clone();
                let begun = self.running.take().filter(|begun| begun.folder == id);
                let from = match (begun.and_then(|begun| begun.share(motion, now)), opens) {
                    (Some(share), _) => share,
                    (None, true) => 0.0,
                    (None, false) => 1.0,
                };
                let own = own_rows(entry);
                let of_own = TreePlace::of(own.iter());
                Some(Running {
                    folder: id,
                    opens,
                    from,
                    since: now,
                    own: own
                        .into_iter()
                        .zip(of_own)
                        .map(|(entry, own)| (Rc::new(entry), own.under(*place)))
                        .collect(),
                    below: HashMap::new(),
                })
            });
            self.drawn = rows;
        }
        let frame = self.drawn_now(tree, places, motion, now, count);
        if frame.is_none() {
            self.running = None;
        }
        frame
    }

    /// What the sheet shows at `now`, the list last laid out with `count`
    /// rows.
    fn drawn_now(
        &mut self,
        tree: &TreeState,
        places: &[TreePlace],
        motion: Motion,
        now: Instant,
        count: usize,
    ) -> Option<SlideFrame> {
        let running = self.running.as_mut()?;
        let share = running.share(motion, now)?;
        let folder = self.drawn.iter().position(|row| row.id == running.folder)?;
        let handle = tree.scroll_handle();
        let laid = handle.0.borrow().last_item_size.filter(|_| count > 0)?;
        let row = f32::from(laid.contents.height) / count as f32;
        let high = f32::from(laid.item.height);
        let top = folder as f32 * row + f32::from(handle.offset().y);
        if row <= 0.0 || top + row <= 0.0 || top >= high {
            return None;
        }
        let own = running.own.len();
        let shown = share * own as f32 * row;
        let hidden = own as f32 * row - shown;
        let in_view = |top: &f32| top + row > 0.0 && *top < high;
        let first = folder.saturating_add(1);
        let below = if running.opens {
            first.saturating_add(own)
        } else {
            first
        };
        let mut rows: Vec<SlideRow> = running
            .own
            .iter()
            .enumerate()
            .map(|(at, own)| (at, at as f32 * row - hidden, own))
            .filter(|(_, top, _)| in_view(top))
            .map(|(at, top, (entry, place))| SlideRow {
                top,
                ix: first.saturating_add(at),
                stands: running.opens,
                entry: entry.clone(),
                place: *place,
            })
            .collect();
        rows.extend(
            (below..)
                .enumerate()
                .map(|(at, ix)| (at as f32 * row + shown, ix))
                .take_while(|(top, _)| in_view(top))
                .map_while(|(top, ix)| {
                    let kept = running.below.get(&ix).cloned();
                    let entry = match kept {
                        Some(entry) => entry,
                        None => {
                            let entry = Rc::new(tree.entry(ix)?.clone());
                            running.below.insert(ix, entry.clone());
                            entry
                        }
                    };
                    Some(SlideRow {
                        top,
                        ix,
                        stands: true,
                        entry,
                        place: *places.get(ix)?,
                    })
                }),
        );
        Some(SlideFrame {
            folder,
            row,
            high,
            rows,
        })
    }
}

impl SlideFrame {
    /// The sheet under the folder's row, for that row to hold: each of its
    /// rows as `draw` gives it.
    pub(super) fn sheet(&self, mut draw: impl FnMut(&SlideRow) -> AnyElement) -> AnyElement {
        let sheet = div()
            .id("native-tree-sheet")
            .debug_selector(|| "native-tree-sheet".into())
            .absolute()
            .top(px(self.row))
            .left_0()
            .w_full()
            .h(px(self.high))
            .overflow_hidden()
            .children(self.rows.iter().enumerate().map(|(at, row)| {
                div()
                    .id(("native-tree-slide", at))
                    .debug_selector(|| format!("native-tree-slide-{}", row.entry.item().id))
                    .absolute()
                    .top(px(row.top))
                    .left_0()
                    .w_full()
                    .h(px(self.row))
                    .child(draw(row))
            }));
        Inert(sheet.into_any_element()).into_any_element()
    }
}

/// The folder that alone was opened or closed between the rows `before` and
/// those `now`, and whether it opened; `None` where they differ otherwise,
/// or where it holds no rows.
fn turned(before: &[Drawn], now: &[Drawn]) -> Option<(usize, bool)> {
    let folder = before.iter().zip(now).position(|(was, is)| was != is)?;
    let (was, is) = (before.get(folder)?, now.get(folder)?);
    let opens = is.open?;
    if was.id != is.id || was.depth != is.depth || was.open != Some(!opens) {
        return None;
    }
    let (long, short) = if opens { (now, before) } else { (before, now) };
    let after = folder.checked_add(1)?;
    let (long, short) = (long.get(after..)?, short.get(after..)?);
    let own = long.iter().take_while(|row| row.depth > is.depth).count();
    (own > 0 && long.get(own..) == Some(short)).then_some((folder, opens))
}

/// The rows that show in `folder` when it is open, its open folders' too, as
/// gpui-base's tree lists them.
fn own_rows(folder: &TreeEntry) -> Vec<TreeEntry> {
    let children = |entry: &TreeEntry| -> Vec<TreeEntry> {
        let depth = entry.depth().saturating_add(1);
        let items = entry.item().children.iter().rev();
        items
            .map(|item| TreeEntry::new(item.clone(), depth))
            .collect()
    };
    let (mut rows, mut waiting) = (Vec::new(), children(folder));
    while let Some(entry) = waiting.pop() {
        if entry.is_expanded() {
            waiting.extend(children(&entry));
        }
        rows.push(entry);
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &'static str, depth: usize, open: Option<bool>) -> Drawn {
        Drawn {
            id: id.into(),
            depth,
            open,
        }
    }

    /// A folder opened or closed alone slides; another change of the rows,
    /// and a folder without rows, does not.
    #[test]
    fn one_folder_s_turn_is_told_from_other_changes() {
        let closed = [row("a", 0, Some(false)), row("b", 0, None)];
        let open = [
            row("a", 0, Some(true)),
            row("a1", 1, Some(true)),
            row("a11", 2, None),
            row("b", 0, None),
        ];
        assert_eq!(turned(&closed, &open), Some((0, true)));
        assert_eq!(turned(&open, &closed), Some((0, false)));
        assert_eq!(turned(&open, &open), None, "nothing changed");
        assert_eq!(turned(&[], &open), None, "the first frame");
        let another = [
            row("a", 0, Some(true)),
            row("a1", 1, None),
            row("c", 0, None),
        ];
        assert_eq!(turned(&closed, &another), None, "another row below");
        let empty = [row("a", 0, Some(true)), row("b", 0, None)];
        assert_eq!(turned(&closed, &empty), None, "no rows in it");
    }

    /// A folder's rows are its open folders' too, in their order, each a
    /// level deeper than what holds it.
    #[test]
    fn a_folder_s_own_rows_are_listed_in_order() {
        use gpui_component::tree::TreeItem;
        let item = TreeItem::new("a", "a")
            .child(
                TreeItem::new("a1", "a1")
                    .expanded(true)
                    .child(TreeItem::new("a11", "a11")),
            )
            .child(TreeItem::new("a2", "a2").child(TreeItem::new("a21", "a21")))
            .child(TreeItem::new("a3", "a3"));
        let rows = own_rows(&TreeEntry::new(item, 1));
        let listed: Vec<(&str, usize)> = rows
            .iter()
            .map(|entry| (entry.item().id.as_ref(), entry.depth()))
            .collect();
        assert_eq!(listed, [("a1", 2), ("a11", 3), ("a2", 2), ("a3", 2)]);
    }
}
