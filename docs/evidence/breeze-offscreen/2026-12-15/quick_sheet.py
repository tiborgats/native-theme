"""The Qt Quick sheet: loads quick_sheet.qml under KDE's desktop style (org.kde.desktop) and
grabs its window.

Run through run.sh: ./run.sh <light|dark> quick_sheet.py
Writes quick_<scheme>.png and quick_<scheme>.json (where each widget stands in it), and prints
what Qt reports to stdout (kept as quick_<scheme>.txt).

Every object whose objectName starts with "cell|" is a widget to cut out. An item's box is the
item's own rectangle mapped to the window; a popup's (the popover, the dialog, the global
drawer) is its popup item's, the rectangle the popup occupies. Kirigami draws no shadows under
Qt Quick's software renderer, which is the one the offscreen platform gives (printed below):
the card's, the popover's and the dialog's shadows are not in the picture.
"""
import json
import os
import sys

from PySide6.QtCore import QEventLoop, QObject, QPointF, QTimer
from PySide6.QtGui import QFontInfo
from PySide6.QtQml import QQmlApplicationEngine
from PySide6.QtQuick import QQuickItem, QQuickWindow
from PySide6.QtQuickControls2 import QQuickStyle
from PySide6.QtWidgets import QApplication

SCHEME = sys.argv[-1]
if SCHEME not in ("light", "dark"):
    sys.exit("quick_sheet.py: the last argument is light or dark (run it through run.sh)")

QQuickStyle.setStyle("org.kde.desktop")
app = QApplication(sys.argv[:1])


def wait(ms):
    loop = QEventLoop()
    QTimer.singleShot(ms, loop.quit)
    loop.exec()


engine = QQmlApplicationEngine()
engine.warnings.connect(lambda ws: [print("qml warning:", w.toString()) for w in ws])
engine.load(os.path.join(os.path.dirname(os.path.abspath(__file__)), "quick_sheet.qml"))
roots = engine.rootObjects()
if not roots:
    sys.exit("quick_sheet.py: quick_sheet.qml did not load")
win = roots[0]
# Long enough for the opening animations (InlineMessage, Dialog, Popup: 200 ms and less).
wait(2000)

img = win.grabWindow()
boxes = []
for obj in win.findChildren(QObject):
    name = obj.objectName()
    if not name.startswith("cell|"):
        continue
    _, widget, state, note = name.split("|", 3)
    if isinstance(obj, QQuickItem):
        item, kind = obj, "item"
    else:
        content = obj.property("contentItem")
        item = content.parentItem() if content is not None else None
        kind = "popup"
        if item is None:
            print("no popup item for", name)
            continue
    p = item.mapToScene(QPointF(0, 0))
    box = [round(p.x()), round(p.y()), round(item.width()), round(item.height())]
    exact = all(abs(v - round(v)) < 1e-6 for v in (p.x(), p.y(), item.width(), item.height()))
    boxes.append(dict(widget=widget, state=state, qml_type=obj.metaObject().className(), box=box, note=note,
                      popup=kind == "popup", whole_pixels=exact, visible=bool(item.isVisible())))

boxes.sort(key=lambda b: (b["widget"], b["box"][1], b["box"][0]))
png = f"quick_{SCHEME}.png"
img.save(png)
with open(f"quick_{SCHEME}.json", "w") as f:
    json.dump(dict(picture=png, size=[img.width(), img.height()], boxes=boxes), f, indent=1)
    f.write("\n")

scr = app.primaryScreen()
print("scheme", SCHEME)
print("platform", app.platformName(), "| quick style", QQuickStyle.name(), "| widget style", app.style().name())
print("graphics api", win.rendererInterface().graphicsApi().name, "| scene graph backend", QQuickWindow.sceneGraphBackend() or "(default)")
print("screen logicalDPI", scr.logicalDotsPerInch(), "dpr", scr.devicePixelRatio())
fi = QFontInfo(app.font())
print("font", app.font().family(), app.font().pointSizeF(), "pt =", fi.pixelSize(), "px")
print("window", img.width(), "x", img.height(), "| colour at (1279, 719)", img.pixelColor(img.width() - 1, img.height() - 1).name())
for b in boxes:
    if not b["whole_pixels"] or not b["visible"]:
        print("note:", b["widget"], b["state"], "whole pixels", b["whole_pixels"], "visible", b["visible"])
print("wrote", png, f"quick_{SCHEME}.json", len(boxes), "boxes")
