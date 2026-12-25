// The check of one line of probe QU's fixture (`tests/fixtures/qt-mnemonic-line.txt`,
// kde-more.md K667 to K671) against the line the rule draws for it, shared by
// `fonts::text_width::mnemonic_line`'s tests, which draw it from the faces' figures, and
// `tests/text_width.rs`, which draws it from the system's faces through
// `fonts::qt_mnemonic_line`; each includes it in a module of its own (`include!`, so no inner
// attribute or doc here).

use std::collections::BTreeMap;
use std::ops::Range;

use super::{MnemonicLineHost, QtMnemonicLine};

/// What a fixture line is drawn from: the scale, the face's name in the fixture, the whole pixel
/// size, the host, the unrounded baseline and the marked piece's edges (logical px).
pub(super) struct Drawing<'a> {
    pub(super) scale: f32,
    pub(super) face: &'a str,
    pub(super) px: i64,
    pub(super) host: MnemonicLineHost,
    pub(super) baseline: f32,
    pub(super) piece: Range<f32>,
}

impl<'a> Drawing<'a> {
    /// The drawing of the fixture line whose tab-separated fields are `fields`.
    pub(super) fn of(fields: &[&'a str]) -> Self {
        let number = |field: &str| field.parse::<i64>().unwrap();
        let logical = |field: &str| number(field) as f32 / 64.0;
        Self {
            scale: fields[2].parse().unwrap(),
            face: fields[3],
            px: number(fields[4]),
            host: match fields[5] {
                "title" => MnemonicLineHost::MenuBarTitle,
                "entry" => MnemonicLineHost::MenuEntry,
                "control" => MnemonicLineHost::Control,
                other => panic!("{}: the host {other}", fields[1]),
            },
            baseline: logical(fields[6]),
            piece: logical(fields[7])..logical(fields[8]),
        }
    }
}

/// The kind of the fixture line `fields`: `sweep`, `widget` or `kern`.
pub(super) fn kind<'a>(fields: &[&'a str]) -> &'a str {
    let kind = fields[1].split(' ').next().unwrap();
    assert!(
        matches!(kind, "sweep" | "widget" | "kern"),
        "the line {}",
        fields[1]
    );
    kind
}

/// A row a line was read in: its row (none where only the columns were read) and coverage
/// (none where only the columns were read in a row the probe's rule picked) and its first
/// and last column.
type ReadRow = (Option<i64>, Option<f64>, (i64, i64));

/// The rows and columns of a line as the rule paints them: each row with its coverage, and
/// the columns; `None` for the columns where the rule leaves the first one open.
pub(super) fn painted(line: QtMnemonicLine) -> (BTreeMap<i64, f64>, Option<(i64, i64)>) {
    let (top, bottom) = (f64::from(line.top), f64::from(line.top + line.height));
    if line.antialiased {
        let rows = (top.floor() as i64..bottom.ceil() as i64)
            .map(|row| {
                let covered = bottom.min(row as f64 + 1.0) - top.max(row as f64);
                (row, covered)
            })
            .collect();
        let columns = (
            f64::from(line.left).floor() as i64,
            f64::from(line.right).ceil() as i64 - 1,
        );
        (rows, Some(columns))
    } else {
        let rows = line.aliased_rows().unwrap().map(|row| (row, 1.0)).collect();
        let columns = line
            .aliased_columns()
            .map(|columns| (columns.start, columns.end - 1));
        (rows, columns)
    }
}

/// Asserts that `drawn`, the line the rule draws for the fixture line `fields`, cut at the
/// line's label where it names its edges, paints what the probe read: each row read within
/// 0.02 of the coverage; a row of coverage 0.5 or more spans the rule's columns, a fainter one
/// lies within them; where the rule leaves the first column open, either first column and the
/// rule's last. Whether the rule left the first column open; `None` where the cut is refused, a
/// title's band starting exactly at its edge on a device half, and nothing is compared.
pub(super) fn check(fields: &[&str], drawn: QtMnemonicLine) -> Option<bool> {
    let number = |field: &str| field.parse::<i64>().unwrap();
    let what = fields[1];
    let scale: f32 = fields[2].parse().unwrap();
    let mut drawn = drawn;
    if fields[9] != "-" || fields[10] != "-" {
        let edge = |field: &str, none: f32| {
            if field == "-" {
                none
            } else {
                scale * field.parse::<f32>().unwrap()
            }
        };
        let start = edge(fields[9], f32::NEG_INFINITY);
        let Some(cut) = drawn.cut_to_label(start, edge(fields[10], f32::INFINITY)) else {
            // K1027: a title's band starting exactly at its edge on a device half, whose column
            // Qt keeps or drops with no rule found, is refused: nothing to compare
            #[allow(
                clippy::float_cmp,
                reason = "the refused tie is a band starting exactly at the edge"
            )]
            let tie = drawn.left == start && (f64::from(start) - 0.5).fract() == 0.0;
            assert!(drawn.antialiased && tie, "{what}: a cut refused");
            return None;
        };
        drawn = cut;
    }
    let (rows, columns) = painted(drawn);
    let read: Vec<ReadRow> = fields[11]
        .split(',')
        .map(|row| {
            let parts: Vec<&str> = row.split(':').collect();
            assert!(
                parts.len() == 2 || parts.len() == 3,
                "{what}: the row {row}"
            );
            let (first, last) = parts[parts.len() - 1].split_once("..").unwrap_or(("", ""));
            let span = (number(first), number(last));
            let read = parts[0] != "-";
            let coverage = parts.get(2).and_then(|_| parts[1].parse::<f64>().ok());
            assert!(
                coverage.is_some() || parts.len() == 2 || parts[1] == "-",
                "{what}: the row {row}"
            );
            (read.then(|| number(parts[0])), coverage, span)
        })
        .collect();
    // the rows the probe's own rule picked, coverage 0.2 or more, where it read no coverage
    // (the kern case); every row of more than 0.02 where it read them all
    let picked = read
        .iter()
        .any(|(row, coverage, _)| row.is_some() && coverage.is_none());
    let least = if picked { 0.2 } else { 0.02 };
    for (row, coverage, span) in &read {
        if let Some(row) = row {
            assert!(
                rows.get(row).is_some_and(|rule| !picked || *rule >= least),
                "{what} at {scale}: row {row} drawn, not the rule's"
            );
        }
        if let (Some(row), Some(coverage)) = (row, coverage) {
            let rule = rows[row];
            assert!(
                (rule - coverage).abs() <= 0.02,
                "{what} at {scale}: row {row} {coverage}, the rule's {rule}"
            );
        }
        let Some(columns) = columns else {
            let first = (f64::from(drawn.left) - 0.5).floor() as i64 + 1;
            let last = (f64::from(drawn.right) - 0.5).floor() as i64;
            assert!(span.0 == first || span.0 == first - 1, "{what} at {scale}");
            assert_eq!(span.1, last, "{what} at {scale}");
            continue;
        };
        let coverage = coverage.or(row.map(|row| rows[&row]));
        match (row, coverage) {
            (Some(row), Some(coverage)) => {
                if coverage >= 0.5 {
                    assert_eq!(*span, columns, "{what} at {scale}: row {row}");
                } else {
                    assert!(
                        columns.0 <= span.0 && span.1 <= columns.1,
                        "{what} at {scale}: row {row} {span:?}, the rule's {columns:?}"
                    );
                }
            }
            _ => assert_eq!(*span, columns, "{what} at {scale}"),
        }
    }
    if read.iter().all(|(row, _, _)| row.is_some()) {
        for (row, coverage) in &rows {
            assert!(
                *coverage < least || read.iter().any(|(read, _, _)| *read == Some(*row)),
                "{what} at {scale}: row {row} not drawn"
            );
        }
    }
    Some(columns.is_none())
}
