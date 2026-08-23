import QtQuick 2.6
import Sailfish.Silica 1.0

Page {
    id: settingsPage
    backNavigation: true
    showNavigationIndicator: true

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height

        Column {
            id: column
            width: parent.width

            PageHeader {
                title: "Settings"
            }

            SectionHeader {
                text: "Watch Connection"
            }

            DetailItem {
                label: "Status"
                value: bridge.watch_connected ? "Connected" : "Disconnected"
            }

            DetailItem {
                label: "Mount Path"
                value: bridge.watch_mount_path || "N/A"
            }

            TextSwitch {
                text: "Auto-sync from watch"
                description: "Automatically load locations when watch is connected"
                checked: bridge.auto_sync_from_watch
                onCheckedChanged: bridge.auto_sync_from_watch = checked
            }

            Button {
                text: "Check for Watch"
                anchors.horizontalCenter: parent.horizontalCenter
                onClicked: bridge.check_watch()
            }
        }
    }
}
