# Breeze's fades, frame by frame, 2026-12-16

What each frame of the installed Breeze style showed while its controls were hovered, pressed,
focused, disabled and left again: the readings that the fades of `kde-breeze` rest on
(`docs/todo_v0.8.3_correct-values-facts/kde-more.md`, K186 and K193 to K207), and that a
connector's test replays its own fades against (iced: `src/widgets/measured.rs`).

Measured by hand with PySide6 6.12.1 on Qt 6.12.1 and Breeze 6.8.4, Qt's `offscreen` platform, at
scales 1 and 2. A script sends an event to a control, then grabs it about every 8 ms and reads some
pixels. Nothing appeared on the desktop. The schemes are Breeze's own light and dark, and `test`:
Breeze Light with a red focus, a green hover and a blue selection colour, which tells the hover
from the focus where Breeze Light gives both one colour.

| File | What |
|---|---|
| `series.json` | the 678 lines of `bar.txt` that are time lines, with their 37 070 readings |
| `bar.txt` | per line, how many readings the analysis explained, of how many, and the run they were counted on. Its last sections, whose files are `.txt`, measure the check mark and are not in `series.json` |
| `series_export.py` | writes `series.json` from the runs, reading them through the analysis' own code |
| `SHA256SUMS` | the 76 runs `series.json` was read from, and the analysis (`run11b/analyse13.py`) |

The runs themselves (4.2 MB), the measuring scripts and the analysis are not in the repository; their
paths are those of the measurement folder, which `series_export.py` takes as its first argument.

## `series.json`

A list with one entry per line:

| Key | What |
|---|---|
| `script`, `line` | the section and the line of `bar.txt` |
| `run` | the run it was read from |
| `family` | what was measured: the contract's part, or `at once (…)` for a control without a fade |
| `explained` | the bar: a replay of the fades explains at least as many of the readings |
| `start` | each part's state before the first event |
| `changes` | `[ms, {part: state}]`, where the states change; `ms` is the first frame after the event |
| `probes` | per pixel its part and `layers`: `[property, [[state, [r, g, b]], …]]`, the look of each state the replay may need. The layers of a pixel add up (the scroll bar's line and fill on a pixel they cover partly) |
| `readings` | `[ms, probe, [r, g, b]]` |

A state is written in letters: `H` hovered, `P` pressed, `F` focused, `V` focus visible, `C` checked,
`S` selected, `D` disabled, `U` in an unfocused view, `W` hovered within. The looks are the colours
measured on settled pictures, but for the scroll bar's partly covered pixels, which are computed.

A tab's focus line is listed as kde-more.md K1009 measured it on the desktop (probe Q45): the bar
draws the selected tab's line for every focus, not only one a key moved, so the looks of `FS` and
`FHS` are the line's, as `FSV`'s and `FHSV`'s, and those of `S` and `HS` are without it. The line's
states are listed for a fade on `F` as well as on `V`: on these runs `F` and `V` change together,
and the analysis explains as many readings of every tab line with the line keyed to `F` and faded
on `F` as `bar.txt` counts (re-run 2026-12-25, `series_export.py`'s note). A connector looks each
state up as it stands.

## The criterion

Breeze's animation timer runs apart from the frames, so a reading is not expected at its exact ms. It
is explained where the events, each taken 0, 2, … 16 ms early and kept in order, make the replay show
its colour, within 2 steps on every channel, at some whole ms from 34 before the reading to 1 after it.
All events taken equally early are one replay at the events' own ms, read up to 17 ms after the
reading (`r10` in `bar.txt`).
