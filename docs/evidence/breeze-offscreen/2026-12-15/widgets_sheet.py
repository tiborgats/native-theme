"""The Qt Widgets sheet: every widget of the kde-breeze preset that Qt Widgets or KDE
Frameworks' KWidgetsAddons has, drawn by the installed Breeze style.

Run through run.sh: ./run.sh <light|dark> widgets_sheet.py
Writes widgets_<scheme>.png (the sheet) and widgets_<scheme>.json (where each widget stands in
it), and prints what Qt reports to stdout (kept as widgets_<scheme>.txt).

A main window with a menu bar, a tool bar, a status bar and a grid of widgets in their rest
state and the states a page shows by itself (checked, disabled, selected). No widget has the
keyboard focus: a plain widget with no look of its own holds it. The popups (a menu, a combo
box's open list, a tooltip, a message box) are separate windows: each is grabbed alone and
painted into a column right of the main window, on the window colour. Offscreen, nothing
draws their shadows, and a message box has no title bar (KWin draws both on the desktop).
"""
import json
import sys

from PySide6.QtCore import QEventLoop, QPoint, QTimer, Qt
from PySide6.QtGui import QColor, QFontInfo, QIcon, QImage, QKeySequence, QPainter, QPalette
from PySide6.QtWidgets import (QApplication, QCheckBox, QComboBox, QFrame, QGridLayout,
                               QGroupBox, QHBoxLayout, QLabel, QLineEdit, QListWidget, QMainWindow, QMenu,
                               QMessageBox, QPlainTextEdit, QProgressBar, QPushButton, QRadioButton, QScrollBar,
                               QSlider, QSplitter, QTabBar, QTableWidget, QTableWidgetItem, QTabWidget, QToolTip,
                               QTreeWidget, QTreeWidgetItem, QVBoxLayout, QWidget)
from KWidgetsAddons import KCollapsibleGroupBox, KMessageWidget, KPageWidget, KPageView, KSeparator, KUrlLabel

SCHEME = sys.argv[-1]
if SCHEME not in ("light", "dark"):
    sys.exit("widgets_sheet.py: the last argument is light or dark (run it through run.sh)")

MARGIN = 16

app = QApplication(sys.argv[:1])


def wait(ms):
    loop = QEventLoop()
    QTimer.singleShot(ms, loop.quit)
    loop.exec()


# Every entry: (widget, preset widget, state, Qt class shown, note). The box is read once the
# window is laid out.
ENTRIES = []


def entry(w, widget, state, note=""):
    ENTRIES.append((w, widget, state, w.metaObject().className(), note))
    return w


def caption(text):
    lab = QLabel(text)
    lab.setObjectName("caption")
    return lab


def row(grid, r, text, widgets):
    grid.addWidget(caption(text), r, 0, Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter)
    box = QHBoxLayout()
    box.setSpacing(12)
    for w in widgets:
        box.addWidget(w, 0, Qt.AlignmentFlag.AlignVCenter)
    box.addStretch(1)
    grid.addLayout(box, r, 1)


def icon(name):
    i = QIcon.fromTheme(name)
    if i.isNull():
        print("missing icon", name)
    return i


win = QMainWindow()
win.setWindowTitle("Breeze sheet")

# Menu bar, tool bar, status bar.
mb = win.menuBar()
for t in ("File", "Edit", "View", "Help"):
    mb.addMenu(t)
entry(mb, "menu_bar", "rest", "titles File, Edit, View, Help")

tb = win.addToolBar("Main")
tb.setObjectName("main-toolbar")
tb.addAction(icon("document-new"), "New")
tb.addAction(icon("document-open"), "Open")
tb.addAction(icon("document-save"), "Save")
tb.addSeparator()
bold = tb.addAction(icon("format-text-bold"), "Bold")
bold.setCheckable(True)
bold.setChecked(True)
delete = tb.addAction(icon("edit-delete"), "Delete")
delete.setEnabled(False)
entry(tb, "toolbar", "rest", "New, Open, Save; a separator; Bold checked; Delete disabled")
for a, state in ((bold, "checked"), (delete, "disabled")):
    entry(tb.widgetForAction(a), "toolbar", "button " + state, a.text())
entry(tb.widgetForAction(tb.actions()[0]), "toolbar", "button rest", "New")

sb = win.statusBar()
sb.showMessage("Ready")
perm = QLabel("Line 1, Column 1")
sb.addPermanentWidget(perm)
entry(sb, "status_bar", "rest", "a message and one permanent label")

central = QWidget()
central.setFocusPolicy(Qt.FocusPolicy.StrongFocus)  # holds the focus, draws nothing of its own
win.setCentralWidget(central)
outer = QHBoxLayout(central)
outer.setContentsMargins(MARGIN, MARGIN, MARGIN, MARGIN)
outer.setSpacing(24)
left = QGridLayout()
right = QGridLayout()
for g in (left, right):
    g.setHorizontalSpacing(12)
    g.setVerticalSpacing(10)
outer.addLayout(left, 1)
outer.addLayout(right, 1)

# ---- left column ----
r = 0
b_rest = entry(QPushButton("Button"), "button", "rest")
b_def = QPushButton("Default")
b_def.setDefault(True)
entry(b_def, "button", "default (primary)", "QPushButton::setDefault(true)")
b_flat = QPushButton("Flat")
b_flat.setFlat(True)
entry(b_flat, "button", "flat", "QPushButton::setFlat(true)")
b_chk = QPushButton("Checked")
b_chk.setCheckable(True)
b_chk.setChecked(True)
entry(b_chk, "button", "checked")
b_dis = QPushButton("Disabled")
b_dis.setEnabled(False)
entry(b_dis, "button", "disabled")
b_icon = entry(QPushButton(icon("document-save"), "Icon"), "button", "rest with icon", "icon document-save")
row(left, r, "button", [b_rest, b_def, b_flat, b_chk, b_dis, b_icon]); r += 1

cbs = []
for text, st, en, state in (("Off", Qt.CheckState.Unchecked, True, "rest"), ("On", Qt.CheckState.Checked, True, "checked"),
                            ("Partly", Qt.CheckState.PartiallyChecked, True, "half-checked"),
                            ("Off", Qt.CheckState.Unchecked, False, "disabled"),
                            ("On", Qt.CheckState.Checked, False, "disabled checked")):
    c = QCheckBox(text)
    c.setTristate(st == Qt.CheckState.PartiallyChecked)
    c.setCheckState(st)
    c.setEnabled(en)
    cbs.append(entry(c, "checkbox", state))
row(left, r, "checkbox", cbs); r += 1

rbs = []
for text, on, en, state in (("Off", False, True, "rest"), ("On", True, True, "checked"), ("Off", False, False, "disabled"),
                            ("On", True, False, "disabled checked")):
    rb = QRadioButton(text)
    rb.setAutoExclusive(False)
    rb.setChecked(on)
    rb.setEnabled(en)
    rbs.append(entry(rb, "radio", state))
row(left, r, "radio", rbs); r += 1

e1 = entry(QLineEdit("Text"), "input", "rest")
e2 = QLineEdit()
e2.setPlaceholderText("Placeholder")
entry(e2, "input", "placeholder")
e3 = QLineEdit("Disabled")
e3.setEnabled(False)
entry(e3, "input", "disabled")
for e in (e1, e2, e3):
    e.setFixedWidth(150)
row(left, r, "input", [e1, e2, e3]); r += 1

t1 = QPlainTextEdit("First line\nSecond line")
entry(t1, "text_area", "rest")
t2 = QPlainTextEdit()
t2.setPlaceholderText("Placeholder")
entry(t2, "text_area", "placeholder")
t3 = QPlainTextEdit("Disabled")
t3.setEnabled(False)
entry(t3, "text_area", "disabled")
for t in (t1, t2, t3):
    t.setFixedSize(150, 64)
row(left, r, "text_area", [t1, t2, t3]); r += 1

c1 = QComboBox()
c1.addItems(["Combo box", "Second", "Third"])
entry(c1, "combo_box", "rest")
c2 = QComboBox()
c2.setEditable(True)
c2.addItems(["Editable", "Second"])
entry(c2, "combo_box", "editable")
c3 = QComboBox()
c3.addItems(["Disabled"])
c3.setEnabled(False)
entry(c3, "combo_box", "disabled")
row(left, r, "combo_box", [c1, c2, c3]); r += 1

s1 = QSlider(Qt.Orientation.Horizontal)
s1.setValue(40)
entry(s1, "slider", "rest", "value 40 of 0-99")
s2 = QSlider(Qt.Orientation.Horizontal)
s2.setValue(40)
s2.setTickPosition(QSlider.TickPosition.TicksBelow)
s2.setTickInterval(10)
entry(s2, "slider", "rest with ticks", "ticks below, every 10")
s3 = QSlider(Qt.Orientation.Horizontal)
s3.setValue(40)
s3.setEnabled(False)
entry(s3, "slider", "disabled")
for s in (s1, s2, s3):
    s.setFixedWidth(140)
s4 = QSlider(Qt.Orientation.Vertical)
s4.setValue(40)
s4.setFixedHeight(80)
entry(s4, "slider", "rest vertical")
row(left, r, "slider", [s1, s2, s3, s4]); r += 1

p1 = QProgressBar()
p1.setValue(40)
entry(p1, "progress_bar", "rest", "40 %, text shown")
p2 = QProgressBar()
p2.setValue(40)
p2.setTextVisible(False)
entry(p2, "progress_bar", "rest without text", "40 %")
p3 = QProgressBar()
p3.setValue(40)
p3.setEnabled(False)
entry(p3, "progress_bar", "disabled")
p4 = QProgressBar()
p4.setRange(0, 0)
entry(p4, "progress_bar", "busy", "animated: the frame at the moment of the grab")
for p in (p1, p2, p3, p4):
    p.setFixedWidth(120)
row(left, r, "progress_bar", [p1, p2, p3, p4]); r += 1

sc1 = QScrollBar(Qt.Orientation.Horizontal)
sc1.setRange(0, 100)
sc1.setPageStep(30)
sc1.setValue(20)
sc1.setFixedWidth(160)
entry(sc1, "scrollbar", "rest horizontal", "range 0-100, page 30, value 20")
sc2 = QScrollBar(Qt.Orientation.Vertical)
sc2.setRange(0, 100)
sc2.setPageStep(30)
sc2.setValue(20)
sc2.setFixedHeight(90)
entry(sc2, "scrollbar", "rest vertical", "range 0-100, page 30, value 20")
sc3 = QScrollBar(Qt.Orientation.Horizontal)
sc3.setRange(0, 100)
sc3.setPageStep(30)
sc3.setValue(20)
sc3.setFixedWidth(160)
sc3.setEnabled(False)
entry(sc3, "scrollbar", "disabled horizontal")
row(left, r, "scrollbar", [sc1, sc2, sc3]); r += 1

l1 = QLabel('<a href="https://kde.org">A link</a>')
entry(l1, "link", "rest", "QLabel with rich text")
l2 = QLabel('<a href="https://kde.org">Disabled link</a>')
l2.setEnabled(False)
entry(l2, "link", "disabled", "QLabel with rich text")
l3 = KUrlLabel()
l3.setText("KUrlLabel")
l3.setUrl("https://kde.org")
entry(l3, "link", "rest", "KWidgetsAddons' KUrlLabel")
row(left, r, "link", [l1, l2, l3]); r += 1

h = QFrame()
h.setFrameShape(QFrame.Shape.HLine)
h.setFrameShadow(QFrame.Shadow.Sunken)
h.setFixedWidth(140)
entry(h, "separator", "horizontal", "QFrame HLine, Sunken (Designer's Line)")
v = QFrame()
v.setFrameShape(QFrame.Shape.VLine)
v.setFrameShadow(QFrame.Shadow.Sunken)
v.setFixedHeight(40)
entry(v, "separator", "vertical", "QFrame VLine, Sunken")
ks = KSeparator(Qt.Orientation.Horizontal)
ks.setFixedWidth(140)
entry(ks, "separator", "horizontal", "KWidgetsAddons' KSeparator")
row(left, r, "separator", [h, v, ks]); r += 1

gb1 = QGroupBox("Group box")
QVBoxLayout(gb1).addWidget(QLabel("Content"))
entry(gb1, "group_box", "rest")
gb2 = QGroupBox("Checkable")
gb2.setCheckable(True)
gb2.setChecked(True)
QVBoxLayout(gb2).addWidget(QLabel("Content"))
entry(gb2, "group_box", "checked", "checkable")
gb3 = QGroupBox("Flat")
gb3.setFlat(True)
QVBoxLayout(gb3).addWidget(QLabel("Content"))
entry(gb3, "group_box", "flat")
gb4 = QGroupBox("Disabled")
QVBoxLayout(gb4).addWidget(QLabel("Content"))
gb4.setEnabled(False)
entry(gb4, "group_box", "disabled")
for g in (gb1, gb2, gb3, gb4):
    g.setFixedWidth(130)
row(left, r, "group_box", [gb1, gb2, gb3, gb4]); r += 1
left.setRowStretch(r, 1)

# ---- right column ----
r = 0
tw = QTabWidget()
for t in ("Current", "Second", "Third", "Disabled"):
    page = QWidget()
    QVBoxLayout(page).addWidget(QLabel(f"{t} tab's page"))
    tw.addTab(page, t)
tw.setTabEnabled(3, False)
tw.setFixedSize(360, 80)
entry(tw, "tab", "rest", "QTabWidget: the first tab current, the fourth disabled")
entry(tw.tabBar(), "tab", "bar", "the QTabWidget's bar")
tbar = QTabBar()
tbar.setDocumentMode(True)
tbar.setTabsClosable(True)
for t in ("Document", "Other"):
    tbar.addTab(icon("text-plain"), t)
tbar.setFixedWidth(tbar.sizeHint().width())
entry(tbar, "tab", "closable, document mode", "QTabBar, the first tab current")
row(right, r, "tab", [tw, tbar]); r += 1

lw = QListWidget()
lw.addItems([f"Row {i}" for i in range(1, 9)])
lw.setCurrentRow(1)
lw.setFixedSize(130, 110)
entry(lw, "list", "selected", "row 2 selected, the view without the focus; rows past the end scroll")
lw2 = QListWidget()
lw2.addItems([f"Row {i}" for i in range(1, 5)])
lw2.setAlternatingRowColors(True)
lw2.setFixedSize(110, 110)
entry(lw2, "list", "alternate rows", "nothing selected")
lw3 = QListWidget()
lw3.addItems([f"Row {i}" for i in range(1, 5)])
lw3.setCurrentRow(1)
lw3.setEnabled(False)
lw3.setFixedSize(110, 110)
entry(lw3, "list", "disabled", "row 2 selected")
row(right, r, "list", [lw, lw2, lw3]); r += 1

tr = QTreeWidget()
tr.setHeaderLabels(["Name", "Size"])
for n, s in (("Folder", ""), ("File", "1 KiB")):
    it = QTreeWidgetItem([n, s])
    tr.addTopLevelItem(it)
tr.topLevelItem(0).addChild(QTreeWidgetItem(["Inner", "2 KiB"]))
tr.expandAll()
tr.setCurrentItem(tr.topLevelItem(1))
tr.setFixedSize(190, 110)
entry(tr, "list", "tree with header", "QTreeWidget: 'File' selected")
entry(tr.header(), "list", "header", "the tree's QHeaderView")
tbl = QTableWidget(3, 2)
tbl.setHorizontalHeaderLabels(["A", "B"])
for i in range(3):
    for j in range(2):
        tbl.setItem(i, j, QTableWidgetItem(f"{i + 1}{'AB'[j]}"))
tbl.setCurrentCell(1, 0)
tbl.setFixedSize(190, 110)
entry(tbl, "list", "table", "QTableWidget: grid, both headers, cell 2A selected")
row(right, r, "list (views)", [tr, tbl]); r += 1

sp = QSplitter(Qt.Orientation.Horizontal)
for t in ("Left pane", "Right pane"):
    f = QLabel(t)
    f.setFrameShape(QFrame.Shape.StyledPanel)
    f.setAlignment(Qt.AlignmentFlag.AlignCenter)
    sp.addWidget(f)
sp.setFixedSize(240, 50)
entry(sp, "splitter", "rest", "two framed labels")
entry(sp.handle(1), "splitter", "handle")
row(right, r, "splitter", [sp]); r += 1

x1 = KCollapsibleGroupBox()
x1.setMinimumWidth(120)
x1.setTitle("Expanded")
QVBoxLayout(x1).addWidget(QLabel("Content"))
x1.setExpanded(True)
entry(x1, "expander", "expanded", "KWidgetsAddons' KCollapsibleGroupBox")
x2 = KCollapsibleGroupBox()
x2.setMinimumWidth(120)
x2.setTitle("Collapsed")
QVBoxLayout(x2).addWidget(QLabel("Content"))
x2.setExpanded(False)
entry(x2, "expander", "collapsed", "KWidgetsAddons' KCollapsibleGroupBox")
x3 = KCollapsibleGroupBox()
x3.setMinimumWidth(120)
x3.setTitle("Disabled")
QVBoxLayout(x3).addWidget(QLabel("Content"))
x3.setExpanded(True)
x3.setEnabled(False)
entry(x3, "expander", "disabled", "expanded")
row(right, r, "expander", [x1, x2, x3]); r += 1

msgs = QVBoxLayout()
msgw = QWidget()
msgw.setLayout(msgs)
msgs.setContentsMargins(0, 0, 0, 0)
msgs.setSpacing(6)
for kind, text in ((KMessageWidget.MessageType.Information, "Information"), (KMessageWidget.MessageType.Positive, "Positive"),
                   (KMessageWidget.MessageType.Warning, "Warning"), (KMessageWidget.MessageType.Error, "Error")):
    m = KMessageWidget(f"{text}: a message")
    m.setMessageType(kind)
    m.setCloseButtonVisible(False)
    m.setWordWrap(False)
    m.setFixedWidth(360)
    msgs.addWidget(m)
    entry(m, "message", text.lower(), "KWidgetsAddons' KMessageWidget, no close button, no icon set")
row(right, r, "message", [msgw]); r += 1

pw = KPageWidget()
pw.setFaceType(KPageView.FaceType.FlatList)
pages = []
for name, ic in (("General", "configure"), ("Appearance", "preferences-desktop-theme"), ("Network", "network-wired")):
    item = pw.addPage(QLabel(f"{name} page"), name)
    item.setIcon(icon(ic))
    pages.append(item)
pw.setCurrentPage(pages[0])
pw.setFixedSize(420, 170)
entry(pw, "sidebar", "selected", "KWidgetsAddons' KPageWidget, face FlatList (a settings dialog's side list), first page current")
row(right, r, "sidebar", [pw]); r += 1
right.setRowStretch(r, 1)

win.resize(1280, 980)
win.show()
win.activateWindow()
central.setFocus()
wait(700)
main_img = win.grab().toImage()
active_at_grab = win.isActiveWindow()
focus_at_grab = type(app.focusWidget()).__name__ if app.focusWidget() else None
main_boxes = []
for w, widget, state, cls, note in ENTRIES:
    pos = w.mapTo(win, QPoint(0, 0))
    main_boxes.append(dict(widget=widget, state=state, qt_class=cls, box=[pos.x(), pos.y(), w.width(), w.height()],
                           note=note, popup=False))

# ---- popups, each grabbed alone ----
popups = []

QToolTip.showText(b_rest.mapToGlobal(QPoint(4, 4)), "A tooltip", b_rest)
wait(300)
tips = [w for w in QApplication.topLevelWidgets() if w.inherits("QTipLabel") and w.isVisible()]
if tips:
    popups.append((tips[0].metaObject().className(), tips[0].grab().toImage(), "tooltip", "rest", "QToolTip"))
else:
    print("tooltip: no visible QTipLabel after showText")

QToolTip.hideText()

menu = QMenu()
menu.addAction(icon("document-open"), "Open").setShortcut(QKeySequence("Ctrl+O"))
menu.addAction("Plain item")
ck = menu.addAction("Checked item")
ck.setCheckable(True)
ck.setChecked(True)
dis = menu.addAction("Disabled item")
dis.setEnabled(False)
menu.addSeparator()
sub = menu.addMenu("Submenu")
sub.addAction("Inner")
menu.popup(QPoint(0, 0))
wait(400)
popups.append((menu.metaObject().className(), menu.grab().toImage(), "menu", "rest", "QMenu: icon and shortcut, plain, checked, disabled, separator, submenu"))

menu.hide()
c1.showPopup()
wait(400)
clist = c1.view().window()
popups.append((clist.metaObject().className(), clist.grab().toImage(), "combo_box", "open list", "the open list of the first combo box, its first row current"))

c1.hidePopup()
mbox = QMessageBox(QMessageBox.Icon.Information, "Message box", "A message box's text.",
                   QMessageBox.StandardButton.Ok | QMessageBox.StandardButton.Cancel)
mbox.setInformativeText("Its informative text.")
mbox.show()
wait(500)
popups.append((mbox.metaObject().className(), mbox.grab().toImage(), "dialog", "rest", "QMessageBox, Information icon, OK and Cancel; no title bar offscreen"))

grabs = popups

col_w = max(g[1].width() for g in grabs) + 2 * MARGIN
height = max(main_img.height(), sum(g[1].height() + MARGIN for g in grabs) + MARGIN)
canvas = QImage(main_img.width() + col_w, height, QImage.Format.Format_ARGB32)
window_colour = app.palette().color(QPalette.ColorGroup.Active, QPalette.ColorRole.Window)
canvas.fill(window_colour)
painter = QPainter(canvas)
painter.drawImage(0, 0, main_img)
boxes = []
y = MARGIN
x0 = main_img.width() + MARGIN
for p, img, widget, state, note in grabs:
    painter.drawImage(x0, y, img)
    boxes.append(dict(widget=widget, state=state, qt_class=p, box=[x0, y, img.width(), img.height()],
                      note=note, popup=True))
    y += img.height() + MARGIN
painter.end()

boxes.extend(main_boxes)
boxes.sort(key=lambda b: (b["widget"], b["box"][1], b["box"][0]))
png = f"widgets_{SCHEME}.png"
canvas.save(png)
with open(f"widgets_{SCHEME}.json", "w") as f:
    json.dump(dict(picture=png, size=[canvas.width(), canvas.height()],
                   main_window=[0, 0, main_img.width(), main_img.height()], boxes=boxes), f, indent=1)
    f.write("\n")

# What Qt reports, for the README.
scr = app.primaryScreen()
print("scheme", SCHEME)
print("platform", app.platformName(), "| style", app.style().name(), app.style().metaObject().className())
print("screen logicalDPI", scr.logicalDotsPerInch(), "dpr", scr.devicePixelRatio())
fi = QFontInfo(app.font())
print("font", app.font().family(), app.font().pointSizeF(), "pt =", fi.pixelSize(), "px")
print("icon theme", QIcon.themeName())
print("window colour", window_colour.name(), "| main window active at its grab", active_at_grab,
      "| focus widget at its grab", focus_at_grab)
print("main window", main_img.width(), "x", main_img.height(), "| sheet", canvas.width(), "x", canvas.height())
for p, img, widget, state, note in grabs:
    print("popup", widget, state, p, img.width(), "x", img.height(),
          "| alpha in corner", QColor(img.pixelColor(0, 0)).alpha())
print("wrote", png, f"widgets_{SCHEME}.json", len(boxes), "boxes")
