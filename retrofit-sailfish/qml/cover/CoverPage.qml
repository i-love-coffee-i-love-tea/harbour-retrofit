import QtQuick 2.6
import Sailfish.Silica 1.0

CoverBackground {
    id: coverPage

    Column {
        anchors.centerIn: parent
        spacing: Theme.paddingMedium

        Label {
            id: titleLabel
            text: "RetroFIT"
            font.pixelSize: Theme.fontSizeLarge
            color: Theme.highlightColor
            anchors.horizontalCenter: parent.horizontalCenter
        }

        Label {
            text: bridge.watch_connected ? "Device connected" : "No device"
            font.pixelSize: Theme.fontSizeSmall
            color: Theme.secondaryHighlightColor
            anchors.horizontalCenter: parent.horizontalCenter
        }

        Label {
            text: bridge.locations_count + " locations"
            font.pixelSize: Theme.fontSizeSmall
            color: Theme.secondaryColor
            anchors.horizontalCenter: parent.horizontalCenter
        }

        Label {
            text: bridge.activity_count + " activities"
            font.pixelSize: Theme.fontSizeSmall
            color: Theme.secondaryColor
            anchors.horizontalCenter: parent.horizontalCenter
        }
    }

    CoverActionList {
        id: coverActions

        CoverAction {
            iconSource: "image://theme/icon-cover-sync"
            onTriggered: {
                if (bridge.watch_connected) {
                    bridge.sync_from_watch()
                }
            }
        }
    }
}
