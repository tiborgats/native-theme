// The Qt Quick sheet: the widgets of the kde-breeze preset that Qt Widgets lacks, drawn by
// Kirigami, its desktop style (qqc2-desktop-style) and kirigami-addons. quick_sheet.py loads it.
// Every item that a later comparison cuts out has an objectName "cell|<widget>|<state>|<note>";
// quick_sheet.py reads their boxes. Nothing here sets a colour, a size of a control or a font:
// the controls keep KDE's own.
import QtQuick
import QtQuick.Controls as C
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.kirigamiaddons.components as A

Kirigami.ApplicationWindow {
    id: win
    width: 1280
    height: 720
    visible: true
    title: "Breeze sheet (Qt Quick)"

    globalDrawer: Kirigami.GlobalDrawer {
        objectName: "cell|sidebar|selected|Kirigami.GlobalDrawer, modal: false; Home checked"
        modal: false
        collapsible: false
        isMenu: false
        actions: [
            Kirigami.Action { text: "Home"; icon.name: "go-home"; checkable: true; checked: true },
            Kirigami.Action { text: "Documents"; icon.name: "folder-documents"; checkable: true },
            Kirigami.Action { text: "Settings"; icon.name: "configure"; checkable: true },
            Kirigami.Action { text: "Disabled"; icon.name: "edit-delete"; enabled: false }
        ]
    }

    pageStack.initialPage: Kirigami.Page {
        id: page
        globalToolBarStyle: Kirigami.ApplicationHeaderStyle.None
        padding: 16

        RowLayout {
          anchors.left: parent.left
          anchors.top: parent.top
          spacing: 48

          GridLayout {
            columns: 2
            columnSpacing: 12
            rowSpacing: 14
            Layout.alignment: Qt.AlignTop

            C.Label { text: "switch" }
            RowLayout {
                spacing: 16
                C.Switch { objectName: "cell|switch|rest|"; text: "Off" }
                C.Switch { objectName: "cell|switch|checked|"; text: "On"; checked: true }
                C.Switch { objectName: "cell|switch|disabled|"; text: "Off"; enabled: false }
                C.Switch { objectName: "cell|switch|disabled checked|"; text: "On"; checked: true; enabled: false }
            }

            C.Label { text: "segmented_control" }
            RowLayout {
                spacing: 16
                // The template's root is a RowLayout, which a parent layout stretches to the
                // row's height unless told not to.
                A.SegmentedButton {
                    Layout.fillHeight: false
                    objectName: "cell|segmented_control|selected|kirigami-addons SegmentedButton, One checked"
                    actions: [
                        Kirigami.Action { text: "One"; checkable: true; checked: true },
                        Kirigami.Action { text: "Two"; checkable: true },
                        Kirigami.Action { text: "Three"; checkable: true }
                    ]
                }
                A.SegmentedButton {
                    Layout.fillHeight: false
                    objectName: "cell|segmented_control|disabled|One checked"
                    enabled: false
                    actions: [
                        Kirigami.Action { text: "One"; checkable: true; checked: true },
                        Kirigami.Action { text: "Two"; checkable: true }
                    ]
                }
            }

            C.Label { text: "message" }
            Column {
                // A Column, not a ColumnLayout: InlineMessage sets its own height from its
                // implicit height (InlineMessage.qml, onImplicitHeightChanged), which a layout
                // then does not follow, and the rows overlapped.
                spacing: 6
                Kirigami.InlineMessage { objectName: "cell|message|information|Kirigami.InlineMessage"; width: 360; visible: true; type: Kirigami.MessageType.Information; text: "Information: a message" }
                Kirigami.InlineMessage { objectName: "cell|message|positive|Kirigami.InlineMessage"; width: 360; visible: true; type: Kirigami.MessageType.Positive; text: "Positive: a message" }
                Kirigami.InlineMessage { objectName: "cell|message|warning|Kirigami.InlineMessage"; width: 360; visible: true; type: Kirigami.MessageType.Warning; text: "Warning: a message" }
                Kirigami.InlineMessage { objectName: "cell|message|error|Kirigami.InlineMessage"; width: 360; visible: true; type: Kirigami.MessageType.Error; text: "Error: a message" }
                Kirigami.InlineMessage { objectName: "cell|message|error, header|Kirigami.InlineMessage, position Header (the banner form)"; width: 360; visible: true; type: Kirigami.MessageType.Error; position: Kirigami.InlineMessage.Position.Header; text: "Error: a header message" }
                A.Banner { objectName: "cell|message|error, banner|kirigami-addons Banner (deprecated since 1.5.0)"; width: 360; visible: true; type: Kirigami.MessageType.Error; text: "Error: a banner" }
            }

            C.Label { text: "tag" }
            RowLayout {
                spacing: 16
                Kirigami.Chip { objectName: "cell|tag|rest|Kirigami.Chip, its defaults"; text: "Tag" }
                Kirigami.Chip { objectName: "cell|tag|checked|checkable"; text: "Checked"; checkable: true; checked: true }
                Kirigami.Chip { objectName: "cell|tag|disabled|"; text: "Disabled"; enabled: false }
            }

            C.Label { text: "badge" }
            RowLayout {
                spacing: 16
                Kirigami.Badge { objectName: "cell|badge|information|Kirigami.Badge"; text: "Information"; type: Kirigami.Badge.Type.Information }
                Kirigami.Badge { objectName: "cell|badge|positive|Kirigami.Badge"; text: "Positive"; type: Kirigami.Badge.Type.Positive }
                Kirigami.Badge { objectName: "cell|badge|warning|Kirigami.Badge"; text: "Warning"; type: Kirigami.Badge.Type.Warning }
                Kirigami.Badge { objectName: "cell|badge|error|Kirigami.Badge"; text: "Error"; type: Kirigami.Badge.Type.Error }
            }

            C.Label { text: "link" }
            RowLayout {
                spacing: 16
                Kirigami.UrlButton { objectName: "cell|link|rest|Kirigami.UrlButton"; url: "https://kde.org" }
                Kirigami.UrlButton { objectName: "cell|link|disabled|Kirigami.UrlButton"; url: "https://kde.org"; enabled: false }
            }

            C.Label { text: "spinner" }
            C.BusyIndicator { objectName: "cell|spinner|rest|BusyIndicator running: the frame at the moment of the grab"; running: true }
          }

          GridLayout {
            columns: 2
            columnSpacing: 12
            rowSpacing: 14
            Layout.alignment: Qt.AlignTop

            C.Label { text: "card" }
            Kirigami.Card {
                objectName: "cell|card|rest|Kirigami.Card with a banner title and a label"
                Layout.preferredWidth: 300
                Layout.preferredHeight: 100
                banner.title: "Card"
                contentItem: C.Label { text: "Card body" }
            }


            C.Label { text: "group_box" }
            RowLayout {
                spacing: 16
                C.GroupBox { objectName: "cell|group_box|rest|QQC2 GroupBox"; title: "Group box"; C.Label { text: "Content" } }
                C.GroupBox { objectName: "cell|group_box|disabled|QQC2 GroupBox"; title: "Disabled"; enabled: false; C.Label { text: "Content" } }
            }

            C.Label { text: "popover"; Layout.preferredHeight: 110; verticalAlignment: Text.AlignTop }
            Item { id: popoverSlot; Layout.preferredWidth: 220; Layout.preferredHeight: 110 }

            C.Label { text: "dialog"; Layout.preferredHeight: 170; verticalAlignment: Text.AlignTop }
            Item { id: dialogSlot; Layout.preferredWidth: 320; Layout.preferredHeight: 170 }
          }
        }

        C.Popup {
            objectName: "cell|popover|rest|QQC2 Popup, not modal"
            parent: popoverSlot
            x: 0
            y: 0
            width: 200
            height: 90
            visible: true
            modal: false
            closePolicy: C.Popup.NoAutoClose
            contentItem: C.Label { text: "Popover" }
        }

        Kirigami.Dialog {
            objectName: "cell|dialog|rest|Kirigami.Dialog, not modal, OK and Cancel"
            parent: dialogSlot
            x: 0
            y: 0
            visible: true
            modal: false
            closePolicy: C.Popup.NoAutoClose
            title: "Dialog"
            standardButtons: Kirigami.Dialog.Ok | Kirigami.Dialog.Cancel
            C.Label { text: "A dialog's text." }
        }
    }
}
