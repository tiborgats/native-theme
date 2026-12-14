import sys
from PySide6.QtWidgets import QApplication, QComboBox, QWidget, QVBoxLayout, QListWidget, QStyle
from PySide6.QtGui import QFontMetrics
app = QApplication(sys.argv)
w = QWidget(); lay = QVBoxLayout(w); c = QComboBox(); c.addItems(["HHH"]*12); l = QListWidget(); l.addItems(["HHH"]*3)
lay.addWidget(c); lay.addWidget(l); w.resize(300, 300); w.show(); app.processEvents()
print("style", app.style().objectName(), "bearing H", QFontMetrics(app.font()).leftBearing("H"), "line", QFontMetrics(app.font()).height(),
      "FocusFrameHMargin", app.style().pixelMetric(QStyle.PM_FocusFrameHMargin))
def ink(v, tag):
    img = v.viewport().grab().toImage()
    for row in range(3):
        r = v.visualRect(v.model().index(row, 0))
        pts = [(x - r.left(), y - r.top()) for x in range(r.left(), r.left() + 80) for y in range(r.top(), r.bottom() + 1) if img.pixelColor(x, y).lightness() < 110]
        print(tag, "row", row, r.x(), r.y(), r.width(), r.height(), "ink x", min(p[0] for p in pts), max(p[0] for p in pts), "y", min(p[1] for p in pts), max(p[1] for p in pts))
ink(l, "QListWidget")
c.showPopup(); app.processEvents(); v = c.view(); ink(v, "combo list")
print("popup window", v.window().width(), v.window().height(), "combo", c.width(), c.height(), "view in window", v.mapTo(v.window(), v.rect().topLeft()), "viewport offset", v.viewport().pos())
print("delegate", type(v.itemDelegate()).__name__, v.itemDelegate().metaObject().className())
