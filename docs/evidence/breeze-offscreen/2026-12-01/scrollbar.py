"""K-S3/K-S4 and K-S1: QScrollBars of a QListWidget under breeze, offscreen.

Args: <scheme>. Every line is a pixel read back from the top-level window's grab() or a number
Qt returned, except lines marked "computed". The handle rectangle is Qt's
subControlRect(SC_ScrollBarSlider) for an option built from the live scroll bar.

Handle states (vertical bar of the list, value 0):
  unfocused off-bar  : QLineEdit focused, pointer on the line edit
  unfocused on-bar   : QLineEdit focused, pointer on the vertical bar's groove (not the handle)
  unfocused on-handle: QLineEdit focused, pointer on the handle
  focused off-bar    : list focused, pointer on the line edit
  focused on-bar     : list focused, pointer on the groove
  focused on-handle  : list focused, pointer on the handle
Separator (S1): for LTR and RTL windows, the columns/rows at each edge of both bars.
"""
import sys
from collections import Counter

from PySide6.QtCore import QPoint, QRect, Qt
from PySide6.QtGui import QPalette
from PySide6.QtTest import QTest
from PySide6.QtWidgets import (QAbstractItemView, QApplication, QLineEdit, QFrame, QListWidget, QScrollArea, QStyle, QStyleOptionSlider,
                               QVBoxLayout, QWidget)

from pc import SCHEME, cfg, cfg_hex, header, out, palette_dump, px, wait

app = QApplication(sys.argv[:1])
header(app)
pal = app.palette()
palette_dump(pal)
cp = cfg()
for grp in ("Colors:View", "Colors:Window", "Colors:Button", "Colors:Selection"):
    out(f"cfg [{grp}] DecorationFocus {cfg_hex(cp, grp, 'DecorationFocus')} DecorationHover {cfg_hex(cp, grp, 'DecorationHover')}"
        f" ForegroundInactive {cfg_hex(cp, grp, 'ForegroundInactive')}")
out("cfg [KDE] frameContrast", cp["KDE"].get("frameContrast", "(absent)"))


def build(direction, kind="list"):
    win = QWidget()
    win.setLayoutDirection(direction)
    lay = QVBoxLayout(win)
    le = QLineEdit("focus here")
    lay.addWidget(le)
    if kind == "list":
        lw = QListWidget()
        lw.setHorizontalScrollMode(QAbstractItemView.ScrollPerPixel)
        for i in range(80):
            lw.addItem(f"Row {i} " + "wide " * 120)
    else:
        lw = QScrollArea()
        content = QWidget()
        content.setMinimumSize(3000, 3000)
        lw.setWidget(content)
        if kind == "scrollarea-noframe":
            lw.setFrameShape(QFrame.NoFrame)
    lw.setVerticalScrollBarPolicy(Qt.ScrollBarAlwaysOn)
    lw.setHorizontalScrollBarPolicy(Qt.ScrollBarAlwaysOn)
    lay.addWidget(lw)
    win.resize(420, 360)
    win.move(100, 100)
    win.show()
    win.activateWindow()
    win.raise_()
    wait(800)
    return win, le, lw


def slider_rect(sb):
    opt = QStyleOptionSlider()
    opt.initFrom(sb)
    opt.subControls = QStyle.SC_All
    opt.orientation = sb.orientation()
    opt.minimum = sb.minimum()
    opt.maximum = sb.maximum()
    opt.sliderPosition = sb.sliderPosition()
    opt.sliderValue = sb.value()
    opt.singleStep = sb.singleStep()
    opt.pageStep = sb.pageStep()
    opt.upsideDown = sb.invertedAppearance()
    if sb.orientation() == Qt.Horizontal:
        opt.state |= QStyle.State_Horizontal
    return sb.style().subControlRect(QStyle.CC_ScrollBar, opt, QStyle.SC_ScrollBarSlider, sb)


def to_win(win, w, r):
    p = w.mapTo(win, r.topLeft())
    return QRect(p.x(), p.y(), r.width(), r.height())


def colours(img, pts):
    c = Counter(px(img, x, y) for x, y in pts)
    return ", ".join(f"{k} x{v}" for k, v in c.most_common())


# ------------------------------------------------------------------ handle colours (LTR)
win, le, lw = build(Qt.LeftToRight)
vsb = lw.verticalScrollBar()
vsb.setValue(0)
wait(300)
sr = slider_rect(vsb)
out(f"vertical bar {vsb.width()}x{vsb.height()} at (win) {to_win(win, vsb, vsb.rect()).getRect()}; slider rect (bar coords) {sr.getRect()}")
handle_c = sr.center()
# Breeze's handle: the slider rect minus the 1 px separator, 8 px wide, centred; the centre row and the
# pixel at the slider rect's centre are read, plus the whole row across the bar at that height.
groove_pt = QPoint(vsb.width() // 2, vsb.height() - 30)
off_pt = QPoint(le.width() // 2, le.height() // 2)


def handle_report(tag):
    img = win.grab().toImage()
    br = to_win(win, vsb, vsb.rect())
    cx, cy = br.left() + handle_c.x(), br.top() + handle_c.y()
    row = [px(img, x, cy) for x in range(br.left(), br.right() + 1)]
    col = [px(img, cx, y) for y in range(br.top() + sr.top() - 2, br.top() + sr.top() + 6)]
    out(f"{tag}: lw.hasFocus {lw.hasFocus()} focusWidget {type(app.focusWidget()).__name__} | vsb.underMouse {vsb.underMouse()}"
        f" | window active {win.isActiveWindow()}")
    out(f"{tag}: handle centre (win {cx},{cy}) {px(img, cx, cy)}")
    out(f"{tag}: row across the bar y={cy} x={br.left()}..{br.right()}: {' '.join(row)}")
    out(f"{tag}: column x={cx} through the handle's top y={br.top() + sr.top() - 2}..: {' '.join(col)}")
    gy = br.top() + groove_pt.y() + 10
    out(f"{tag}: groove row y={gy} (below the handle): {' '.join(px(img, x, gy) for x in range(br.left(), br.right() + 1))}")
    return px(img, cx, cy)


results = {}
for focus_name, fw in [("unfocused", le), ("focused", lw)]:
    fw.setFocus()
    wait(500)
    for where, (w, pt) in [("off-bar", (le, off_pt)), ("on-bar", (vsb, groove_pt)), ("on-handle", (vsb, handle_c)),
                           ("off-bar again", (le, off_pt))]:
        QTest.mouseMove(w, pt)
        wait(900)
        results[(focus_name, where)] = handle_report(f"{focus_name} {where}")
out("SUMMARY handle centres: " + " | ".join(f"{k[0]} {k[1]} {v}" for k, v in results.items()))

# ------------------------------------------------------------------ S1 separator, LTR and RTL
win.close()
wait(200)
for kind, dname, d in [(k, n, dd) for k in ("list", "scrollarea", "scrollarea-noframe") for n, dd in [("LTR", Qt.LeftToRight), ("RTL", Qt.RightToLeft)]]:
    dname = f"{kind} {dname}"
    win, le, lw = build(d, kind)
    vp = lw.viewport()
    out(f"S1 {dname}: frameShape {lw.frameShape().name}")
    out(f"S1 {dname}: viewport backgroundRole {vp.backgroundRole().name} autoFill {vp.autoFillBackground()} | owner {type(lw).__name__}")
    le.setFocus()
    QTest.mouseMove(le, QPoint(le.width() // 2, le.height() // 2))
    wait(800)
    img = win.grab().toImage()
    for oname, sb in [("vertical", lw.verticalScrollBar()), ("horizontal", lw.horizontalScrollBar())]:
        br = to_win(win, sb, sb.rect())
        s = slider_rect(sb)
        out(f"S1 {dname} {oname}: bar (win) x={br.left()}..{br.right()} y={br.top()}..{br.bottom()} ({sb.width()}x{sb.height()}),"
            f" layoutDirection {sb.layoutDirection().name}, slider rect (bar) {s.getRect()}")
        L, T, R, B = br.left(), br.top(), br.right(), br.bottom()
        for nm, pts in [("col x=0 (left)", [(L, y) for y in range(T, B + 1)]),
                        ("col x=1", [(L + 1, y) for y in range(T, B + 1)]),
                        ("col x=w-2", [(R - 1, y) for y in range(T, B + 1)]),
                        ("col x=w-1 (right)", [(R, y) for y in range(T, B + 1)]),
                        ("row y=0 (top)", [(x, T) for x in range(L, R + 1)]),
                        ("row y=1", [(x, T + 1) for x in range(L, R + 1)]),
                        ("row y=h-2", [(x, B - 1) for x in range(L, R + 1)]),
                        ("row y=h-1 (bottom)", [(x, B) for x in range(L, R + 1)])]:
            out(f"S1 {dname} {oname}: {nm}: {colours(img, pts)}")
        if oname == "vertical":
            y = B - 20
            out(f"S1 {dname} {oname}: row y={y} x={L - 2}..{R + 2}: {' '.join(px(img, x, y) for x in range(L - 2, R + 3))}")
        else:
            x = (L + R) // 2
            out(f"S1 {dname} {oname}: column x={x} y={T - 2}..{B + 2}: {' '.join(px(img, x, y) for y in range(T - 2, B + 3))}")
    win.close()
    wait(200)
out("done")
