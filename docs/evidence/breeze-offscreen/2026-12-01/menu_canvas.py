"""K-MS side claim "#ffffffb2 on transparent canvas": Breeze's CE_MenuItem drawn by the style on a
transparent ARGB32_Premultiplied image (widget None), the label "HEH" and the shortcut "Ctrl+H",
Noto Sans Bold 36, with the application palette and with WindowText set to #ffffff. Pixels are
read back with QImage.pixelColor (straight alpha). Args: <scheme>."""
import sys
from PySide6.QtCore import QRect, Qt
from PySide6.QtGui import QColor, QFont, QFontMetrics, QImage, QPainter, QPalette
from PySide6.QtWidgets import QApplication, QStyle, QStyleOptionMenuItem
from pc import header, hexc, out
from collections import Counter
app = QApplication(sys.argv[:1])
header(app)
f = QFont("Noto Sans", 36); f.setBold(True)
for name, wt in [("app palette", None), ("WindowText #ffffff", "#ffffff")]:
    pal = QPalette(app.palette())
    if wt:
        pal.setColor(QPalette.WindowText, QColor(wt))
    opt = QStyleOptionMenuItem()
    opt.rect = QRect(0, 0, 316, 75)
    opt.text = "HEH\tCtrl+H"
    opt.menuItemType = QStyleOptionMenuItem.Normal
    opt.checkType = QStyleOptionMenuItem.NotCheckable
    opt.font = f
    opt.fontMetrics = QFontMetrics(f)
    opt.palette = pal
    opt.state = QStyle.State_Enabled | QStyle.State_Active
    opt.tabWidth = 0
    opt.maxIconWidth = 0
    opt.direction = Qt.LeftToRight
    img = QImage(316, 75, QImage.Format_ARGB32_Premultiplied)
    img.fill(Qt.transparent)
    p = QPainter(img)
    app.style().drawControl(QStyle.CE_MenuItem, opt, p, None)
    p.end()
    left = Counter(hexc(img.pixelColor(x, y)) for y in range(75) for x in range(0, 130) if img.pixelColor(x, y).alpha() > 0)
    right = Counter(hexc(img.pixelColor(x, y)) for y in range(75) for x in range(130, 316) if img.pixelColor(x, y).alpha() > 0)
    out(f"{name}: WindowText {pal.color(QPalette.WindowText).name()} | label side most frequent {left.most_common(3)} | shortcut side most frequent {right.most_common(3)}")
