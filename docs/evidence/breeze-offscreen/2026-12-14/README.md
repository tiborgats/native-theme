# Breeze rendered offscreen, 2026-12-14

Two small runs for the [0.8.3 specification](../../../archive/todo_v0.8.3_kde-spec.md), on Qt's `offscreen` platform: nothing
appeared on the desktop. No images are kept.

| | |
|---|---|
| Packages (`pacman -Q`) | breeze 6.8.4-1.1, qt6-base 6.12.1-1.1, qt6-declarative 6.12.1-1.1, pyside6 6.12.1-1.1, kirigami and qqc2-desktop-style 6.32.0-1.1, kirigami-addons 1.16.2-1.1 |
| Set-up | as [`../2026-11-20/`](../2026-11-20/README.md), with the light `kdeglobals` rebuilt as [`../2026-11-13/`](../2026-11-13/README.md) says (the same sha256) |

- `list_text.py` → `list_text_light.txt`: where the text of a row stands in a combo box's open list and in a
  `QListWidget`. "ink" is the first and last dark pixel counted from the row's corner; the letter H begins 1 px after
  its origin. So the text begins **3** from the row's edge in the combo box's list, in rows of 30 (the first 31), and
  6 in a framed list view, in rows of 24. It is kde-more.md's K132.
- `sheet.py` with `sheet.qml`: a trial whether KDE's Qt Quick controls can be drawn offscreen for the comparison with
  Breeze. They can: an inline message, a switch, a link, a card, a chip, a busy indicator, a segmented control and a
  popup were drawn in the desktop style. The shadows of card and popup were not: Kirigami leaves them out under Qt
  Quick's software renderer, which was the one in use also when Vulkan was asked for.
