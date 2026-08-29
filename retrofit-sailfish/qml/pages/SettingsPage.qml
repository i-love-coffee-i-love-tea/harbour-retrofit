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

            SectionHeader {
                text: "Device Info"
                visible: bridge.watch_connected
            }

            DetailItem {
                label: "Serial Number"
                value: bridge.device_serial || "Unknown"
                visible: bridge.watch_connected
            }

            DetailItem {
                label: "Firmware"
                value: bridge.device_firmware || "Unknown"
                visible: bridge.watch_connected
            }

            SectionHeader {
                text: "User Profile"
                visible: bridge.watch_connected
            }

            DetailItem {
                label: "Weight"
                value: bridge.user_weight > 0 ? bridge.user_weight.toFixed(1) + " kg" : "Unknown"
                visible: bridge.watch_connected
            }

            DetailItem {
                label: "Height"
                value: bridge.user_height > 0 ? bridge.user_height.toFixed(0) + " cm" : "Unknown"
                visible: bridge.watch_connected
            }

            DetailItem {
                label: "Resting HR"
                value: bridge.user_resting_hr > 0 ? bridge.user_resting_hr + " bpm" : "Unknown"
                visible: bridge.watch_connected
            }

            DetailItem {
                label: "Gender"
                value: bridge.user_gender || "Unknown"
                visible: bridge.watch_connected
            }
        }
    }
}
