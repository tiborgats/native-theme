import QtQuick
import QtQuick.Controls as C
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.kirigamiaddons.components as A
Window { id: w; width: 700; height: 520; visible: true; color: Kirigami.Theme.backgroundColor
 ColumnLayout { id: col; anchors.fill: parent; anchors.margins: 20
  Kirigami.InlineMessage { Layout.fillWidth: true; visible: true; text: "Message"; type: Kirigami.MessageType.Error }
  C.Switch { text: "Switch"; checked: true }
  Kirigami.UrlButton { url: "https://kde.org" }
  Kirigami.Card { Layout.preferredWidth: 300; Layout.preferredHeight: 100; banner.title: "Card"; contentItem: C.Label { text: "Card body" } }
  Kirigami.Chip { text: "Tag" }
  C.BusyIndicator { running: true }
  A.SegmentedButton { actions: [ Kirigami.Action { text: "One"; checkable: true; checked: true }, Kirigami.Action { text: "Two"; checkable: true } ] }
 }
 C.Popup { x: 400; y: 150; width: 200; height: 100; visible: true; contentItem: C.Label { text: "Popup" } }
}
