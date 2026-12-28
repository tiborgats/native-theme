# Breeze's sheets, drawn offscreen, 2026-12-15

The sheets of KDE's own controls that the showcases are compared with under `kde-breeze`
([the 0.8.3 specification](../../../archive/todo_v0.8.3_kde-spec.md), §6 "The comparison with Breeze"):
every widget the preset states, and the new widgets of the specification's §2.7 that KDE has,
light and dark, in their rest state and in the states a page shows by itself (checked,
disabled, selected). Hovered, pressed and focused are not drawn here: the lanes' tests compare
them. Drawn by KDE's own code on Qt's `offscreen` platform: nothing appeared on the desktop.
The scripts use Qt, KDE Frameworks, Breeze and Kirigami as installed programs; no code is
copied from them.

| | |
|---|---|
| Packages (`pacman -Q`) | breeze 6.8.4-1.1, plasma-integration 6.8.4-1.1, qt6-base 6.12.1-1.1, qt6-declarative 6.12.1-1.1, pyside6 6.12.1-1.1, kirigami 6.32.0-1.1, qqc2-desktop-style 6.32.0-1.1, kirigami-addons 1.16.2-1.1, kwidgetsaddons 6.32.0-1.1 (KDE Frameworks 6.32, with its Python module `KWidgetsAddons`), kcolorscheme 6.32.0-1.1, noto-fonts 1:2026.12.01-1; Python 3.14.10 |
| Qt | platform `offscreen`, `QT_SCALE_FACTOR=1`, logical DPI 96, dpr 1; Noto Sans 10 pt = 13 px (each `*.txt`) |
| Styles | the `breeze` widget style (`Breeze::Style`); `org.kde.desktop` for Qt Quick; Qt Quick's software renderer (`quick_*.txt`: graphics API `Software`) |
| Platform theme | Plasma's, `QT_QPA_PLATFORMTHEME=kde` |
| Colours, fonts, icons | a private `kdeglobals`: the installed `/usr/share/color-schemes/BreezeLight.colors` or `BreezeDark.colors`, the fonts and widget style of [`../2026-11-13/`](../2026-11-13/README.md)'s recipe, and the icon theme Plasma's own global themes name with them, `breeze` and `breeze-dark` (`/usr/share/plasma/look-and-feel/org.kde.breeze.desktop` and `org.kde.breezedark.desktop`, `contents/defaults`). Nothing of the user's configuration is read |
| Breeze's own settings | defaults: no `breezerc`, `XDG_CONFIG_DIRS` names an empty folder, `HOME` a private empty folder |

The colour schemes are breeze 6.8.4's as installed, not the files of breeze `f0b1d753` that the
earlier runs fetched, so the `kdeglobals` differ from theirs in their sha256. The colours are the
same: the installed files equal breeze's tag `v6.8.4` byte for byte, and between `f0b1d753` and `v6.8.4`
both files differ only in translated `Name[…]` lines (compared 2026-12-15 on invent.kde.org's raw files). The installed files'
sha256: `BreezeLight.colors` c46470b75e7df3e1ebff344748b92347f8d5adfa306aef9c91c4d2edae2cd6df,
`BreezeDark.colors` 11fce1d8ab97b529162e50eb200d1a93fab65c7612f9bebd0230a6a348d0cc21; the
`kdeglobals` that `make_kdeglobals.sh` makes from them:
d184038f081fb1428a062f2c7840e0910ef285ba7cab18bf5dd9215f0f53192d (light),
89e2585a2158cc665fc27af63a72eb1b788947d6fed8da22a0d02e74241ca9c8 (dark).

## How to run

From this folder (each run takes a few seconds):

```sh
for s in light dark; do
  ./run.sh $s widgets_sheet.py > widgets_$s.txt
  ./run.sh $s quick_sheet.py > quick_$s.txt
done
```

- `run.sh <light|dark> <script>` makes the `kdeglobals` with `make_kdeglobals.sh` in a temporary
  folder, sets the environment above, runs the script under `nice -n 19 ionice -c 3` with the
  scheme as its last argument, and removes the folder.
- `widgets_sheet.py` → `widgets_<scheme>.png`, `widgets_<scheme>.json`: Qt Widgets and
  KWidgetsAddons. A `QMainWindow` with a menu bar, a tool bar, a status bar and the widgets in a
  grid; the main window is active, and a plain widget with no look of its own holds the focus,
  so nothing shows a focus look. The popups are separate windows: the tooltip, the menu, the
  combo box's open list and the message box are each grabbed alone and painted, in that order,
  into a column right of the main window on the window colour. The grabs of the tooltip, the
  menu and the list have transparent corners (alpha 0 at their corner pixel, each `*.txt`), so
  the window colour shows there.
- `quick_sheet.py` with `quick_sheet.qml` → `quick_<scheme>.png`, `quick_<scheme>.json`:
  Kirigami, its desktop style and kirigami-addons, in a `Kirigami.ApplicationWindow` of
  1280 × 720 whose sidebar is a docked `GlobalDrawer`; the popover and the dialog are open,
  not modal, in their own places.

The JSON files hold each widget's box: `[x, y, width, height]` in the picture's pixels, with the
preset's widget, the state, the Qt or QML class and a note. A popup's box is the whole popup.
The boxes are the same in light and dark (checked: equal lists). Two runs give the same pixels
but for the two animated widgets, whose frame is the one at the moment of the grab: the busy
progress bar (54 pixels differed between two runs) and the spinner (343 light, 250 dark).

## What the sheets hold

From `widgets_light.json` and `quick_light.json` (x, y, width × height):

| widget | sheet | states and boxes |
|---|---|---|
| `badge` | quick | `Kirigami.Badge`: information 290,430,83x23; positive 389,430,60x23; warning 465,430,63x23; error 544,430,44x23 |
| `button` | widgets | rest 110,92,84x34; default (primary) 206,92,84x34; flat 302,92,84x34; checked 398,92,84x34; disabled 494,92,84x34; rest with icon 590,92,84x34 |
| `card` | quick | `Kirigami.Card`: rest 776,16,320x100 |
| `checkbox` | widgets | rest 110,136,45x22; checked 167,136,43x22; half-checked 222,136,60x22; disabled 294,136,45x22; disabled checked 351,136,43x22 |
| `combo_box` | widgets | rest 110,316,108x32; editable 230,316,86x32; disabled 328,316,89x32; open list 1406,232,108x91 |
| `dialog` | widgets | `QMessageBox`: rest 1406,339,234x124 |
| `dialog` | quick | `Kirigami.Dialog`: rest 776,316,192x119 |
| `expander` | widgets | `KCollapsibleGroupBox`: expanded 773,482,120x74; collapsed 905,508,120x22; disabled 1037,482,120x74 |
| `group_box` | widgets | `QGroupBox`: rest 110,663,130x60; checked (checkable) 252,662,130x62; flat 394,663,130x60; disabled 536,663,130x60 |
| `group_box` | quick | QQC2 `GroupBox`: rest 776,130,77x48; disabled 869,130,65x48 |
| `input` | widgets | rest 110,200,150x32; placeholder 272,200,150x32; disabled 434,200,150x32 |
| `link` | widgets | `QLabel` link: rest 110,584,34x18; disabled 156,584,78x18; `KUrlLabel`: rest 246,584,59x18 |
| `link` | quick | `Kirigami.UrlButton`: rest 290,467,112x18; disabled 418,467,112x18 |
| `list` | widgets | selected (a view without the focus) 773,182,130x110; alternate rows 915,182,110x110; disabled 1037,182,110x110; tree with header 773,302,190x110; its header 775,304,165x30; table (grid, headers, a cell selected) 975,302,190x110 |
| `menu` | widgets | rest 1406,58,205x158: an item with an icon and a shortcut, a plain, a checked and a disabled item, a separator, a submenu |
| `menu_bar` | widgets | rest 0,0,1390x30 |
| `message` | widgets | `KMessageWidget`: information 773,566,360x40; positive 773,612,360x40; warning 773,658,360x40; error 773,704,360x40 |
| `message` | quick | `Kirigami.InlineMessage`: information 290,95,360x42; positive 290,143,360x42; warning 290,191,360x42; error 290,239,360x42; error at position Header 290,287,360x41; kirigami-addons `Banner` (deprecated since 1.5.0), error 290,334,360x40 |
| `popover` | quick | QQC2 `Popup`: rest 776,192,200x90 |
| `progress_bar` | widgets | rest 110,448,120x26; rest without text 242,448,120x26; disabled 374,448,120x26; busy 506,448,120x26 |
| `radio` | widgets | rest 110,168,45x22; checked 167,168,43x22; disabled 222,168,45x22; disabled checked 279,168,43x22 |
| `scrollbar` | widgets | rest horizontal 110,518,160x21; rest vertical 282,484,21x90; disabled horizontal 315,518,160x21 |
| `segmented_control` | quick | kirigami-addons `SegmentedButton`: selected 290,51,121x30; disabled 427,51,75x30 |
| `separator` | widgets | `QFrame` HLine 110,630,140x3; VLine 262,612,3x40; `KSeparator` 277,631,140x1 |
| `sidebar` | widgets | `KPageWidget`, face FlatList (a settings dialog's side list), selected 773,754,420x170 |
| `sidebar` | quick | `Kirigami.GlobalDrawer`, docked, selected 0,0,144x720 |
| `slider` | widgets | rest 110,388,140x20; rest with ticks 262,386,140x23; disabled 414,388,140x20; rest vertical 566,358,20x80 |
| `spinner` | quick | QQC2 `BusyIndicator`: rest 290,499,36x36 |
| `splitter` | widgets | rest 773,422,240x50; its handle 882,422,5x50 |
| `status_bar` | widgets | rest 0,957,1390x23 |
| `switch` | quick | QQC2 `Switch`: rest 290,16,63x21; checked 369,16,61x21; disabled 446,16,63x21; disabled checked 525,16,61x21 |
| `tab` | widgets | `QTabWidget` (the fourth tab disabled) 773,92,360x80; its bar 774,92,320x31; a closable `QTabBar` in document mode 1145,117,229x30 |
| `tag` | quick | `Kirigami.Chip`: rest 290,388,62x28; checked 368,388,93x28; disabled 477,388,93x28 |
| `text_area` | widgets | rest 110,242,150x64; placeholder 272,242,150x64; disabled 434,242,150x64 |
| `toolbar` | widgets | rest 0,30,1390x46; its buttons: rest 16,36,34x34; checked 126,36,34x34; disabled 160,36,34x34 |
| `tooltip` | widgets | rest 1406,16,62x26 |

The Qt Widgets sheet is 1656 × 980 (its main window 1390 × 980, wider than the showcases'
1280 × 720 so that every widget has its natural size); the Qt Quick sheet is 1280 × 720. The tool
bar shows icons only: the platform theme's default tool button style, left as it is. The
captions at the left of each row are labels of the same toolkit and belong to no box.

## What is not drawn, and why

- **Shadows.** Kirigami leaves its shadows out under Qt Quick's software renderer, the one in use
  here: the card's, the popover's, the dialog's and the drawer's are not in the picture. The
  shadows of Breeze's menus, tooltips and combo box lists, and of windows, are drawn on the desktop
  through the compositor, not by the widget: none is in the grabs either. They are compared with
  the formula (the specification's §4), not with these pictures.
- **The window's title bar and frame** (`window`): KWin's decoration draws them, and the offscreen
  platform has none; the message box has no title bar for the same reason. The specification
  compares them by one window capture.
- **The breadcrumb** (§2.7, K125, K126): KDE's is KIO's `KUrlNavigator`, and KIO has no Python
  module installed (`import KIOWidgets` fails; the installed KDE modules are KCoreAddons,
  KGuiAddons, KJobWidgets, KNotifications, KStatusNotifierItem, KUnitConversion, KWidgetsAddons
  and KXmlGui). Neither Kirigami nor kirigami-addons has a breadcrumb. Not drawn.
- **KIO's Places panel**, the side panel the preset's `sidebar` cites: the same reason. The sheets
  show KWidgetsAddons' `KPageWidget` (FlatList) and Kirigami's `GlobalDrawer` instead.
- **The focus ring and the caret**: they show only with the focus, which no widget has here.
- **Hovered, pressed, focused, an open submenu**: not states a page shows by itself.
