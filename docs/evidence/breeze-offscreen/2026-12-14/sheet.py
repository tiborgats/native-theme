import sys
from PySide6.QtWidgets import QApplication
from PySide6.QtQml import QQmlApplicationEngine
from PySide6.QtQuick import QQuickWindow
from PySide6.QtCore import QTimer
from PySide6.QtQuickControls2 import QQuickStyle
QQuickStyle.setStyle("org.kde.desktop")
app = QApplication(sys.argv)
e = QQmlApplicationEngine(); e.load("sheet.qml")
r = e.rootObjects()
if not r: sys.exit("no root")
def shot():
    i = r[0].grabWindow(); print("api", r[0].rendererInterface().graphicsApi(), i.width(), i.height()); i.save(sys.argv[1]); app.quit()
QTimer.singleShot(1500, shot); app.exec()
