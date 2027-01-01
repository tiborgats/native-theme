//! GTK's open list where it scrolls: the page keys, and a pointer that rests over it (GN-28,
//! GN-86.2).

use super::models::{GTK, WIN_UI, combo, rest};
use super::*;

use egui::Key;

const WORDS: [&str; 26] = [
    "Alpha", "Bravo", "Charlie", "Delta", "Echo", "Foxtrot", "Golf", "Hotel", "India", "Juliett",
    "Kilo", "Lima", "Mike", "November", "Oscar", "Papa", "Quebec", "Romeo", "Sierra", "Tango",
    "Uniform", "Victor", "Whiskey", "Xray", "Yankee", "Zulu",
];

/// The drop-down of the 26 words, "Bravo" chosen.
fn words() -> Combo {
    let mut combo = combo(GTK, false).focused();
    combo.rows = WORDS.map(Item::from).to_vec();
    rest(&mut combo);
    combo
}

/// [`words`] with its list opened by Space and at rest.
fn opened() -> Combo {
    let mut list = words();
    list.press(Key::Space);
    rest(&mut list);
    assert!(list.is_open());
    list
}

/// The row Return takes.
fn taken(mut list: Combo) -> &'static str {
    list.press(Key::Enter);
    WORDS[list.selected]
}

/// The first Page Down marks the row with the focus, the next ones go on by the rows whole in
/// view less one, which ten of kde-breeze's list are. Were a page all of them, the second would
/// go to "Kilo"; were the list not scrolled, the third would find the same page.
#[test]
fn page_down_goes_a_page_less_one_row() {
    for (times, want) in [(0, "Bravo"), (1, "Alpha"), (2, "Juliett"), (3, "Sierra")] {
        let mut list = opened();
        for _ in 0..times {
            list.press(Key::PageDown);
            rest(&mut list);
        }
        assert_eq!(taken(list), want, "{times} times");
    }
}

/// A list that scrolls under a pointer that rests leaves the mark where End put it. Were the row
/// that comes under the pointer marked, Return would take it.
#[test]
fn a_row_that_scrolls_under_the_pointer_takes_no_mark() -> TestResult {
    let mut list = opened();
    list.frame(moved(list.row("Charlie")?));
    rest(&mut list);
    list.press(Key::End);
    rest(&mut list);
    assert!(list.row("Charlie").is_err(), "the list has scrolled");
    assert_eq!(taken(list), "Zulu");
    Ok(())
}

/// A list that opens under a pointer that rests keeps the mark on the chosen row, and a move of
/// the pointer to another row then takes it. Were the row it opens under marked, Return would
/// take "Charlie".
#[test]
fn a_list_that_opens_under_the_pointer_keeps_its_mark() -> TestResult {
    let list = opened();
    let (charlie, echo) = (list.row("Charlie")?, list.row("Echo")?);
    for (to, want) in [(None, "Bravo"), (Some(echo), "Echo")] {
        let mut list = words();
        list.frame(moved(charlie));
        list.press(Key::Space);
        rest(&mut list);
        assert!(list.is_open());
        if let Some(to) = to {
            list.frame(moved(to));
            rest(&mut list);
        }
        assert_eq!(taken(list), want);
    }
    Ok(())
}

/// The first frame of a list that knows its rows shows the one it opens at, plain and editable:
/// "Victor", the chosen one, and under GTK's model "Alpha", the first, with "Victor" marked. Asked
/// for in the first pass that draws it, the row came two frames later, the list at its top until
/// then.
#[test]
fn the_first_frame_shows_the_row_the_list_opens_at() -> TestResult {
    for (patch, editable, key, at) in [
        ("", false, Key::F4, "Victor"),
        ("", true, Key::F4, "Victor"),
        (WIN_UI, false, Key::F4, "Victor"),
        (WIN_UI, true, Key::F4, "Victor"),
        (GTK, false, Key::Space, "Alpha"),
    ] {
        let case = format!("{patch}, editable {editable}");
        let mut list = combo(patch, editable);
        list.rows = WORDS.map(Item::from).to_vec();
        list.selected = WORDS.iter().position(|w| *w == "Victor").ok_or("no row")?;
        list.text = "Victor".to_owned();
        rest(&mut list);
        let mut list = list.focused();
        list.press(key);
        list.frame(idle());
        assert!(list.is_open(), "{case}");
        let first = list.row(at);
        assert!(first.is_ok(), "{case}: {first:?}");
        rest(&mut list);
        assert_eq!(list.row(at), first, "{case}: at rest");
    }
    Ok(())
}

/// The pointer that leaves the list and comes back to the same row marks it again. Were the row
/// it was on last not forgotten as it leaves, Home's mark would stay.
#[test]
fn the_pointer_comes_back_to_a_row() -> TestResult {
    let mut list = opened();
    let charlie = list.row("Charlie")?;
    list.frame(moved(charlie));
    rest(&mut list);
    list.frame(moved(list.rect.right_bottom() + egui::vec2(200.0, 200.0)));
    rest(&mut list);
    list.press(Key::Home);
    rest(&mut list);
    list.frame(moved(charlie));
    rest(&mut list);
    assert_eq!(taken(list), "Charlie");
    Ok(())
}
