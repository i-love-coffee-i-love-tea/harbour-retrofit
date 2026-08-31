import QtQuick 2.6
import Sailfish.Silica 1.0

Page {
    id: devicePage

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height

        PullDownMenu {
            MenuItem {
                text: "Check for Device"
                onClicked: bridge.check_watch()
            }
        }

        Column {
            id: column
            width: parent.width

            PageHeader {
                title: "Device"
            }

            // Connection status
            Rectangle {
                width: parent.width
                height: statusColumn.height + Theme.paddingLarge * 2
                color: bridge.watch_connected ? "#204020" : "#402020"

                Column {
                    id: statusColumn
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: Theme.paddingSmall

                    Row {
                        anchors.horizontalCenter: parent.horizontalCenter
                        spacing: Theme.paddingMedium

                        Image {
                            anchors.verticalCenter: parent.verticalCenter
                            source: bridge.watch_connected ? "image://theme/icon-m-watch" : "image://theme/icon-m-usb"
                            opacity: 0.8
                        }

                        Label {
                            anchors.verticalCenter: parent.verticalCenter
                            text: bridge.watch_connected ? "Connected" : "Disconnected"
                            color: Theme.highlightColor
                            font.pixelSize: Theme.fontSizeLarge
                        }
                    }

                    Label {
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: bridge.watch_mount_path || ""
                        visible: bridge.watch_connected
                        color: Theme.secondaryColor
                        font.pixelSize: Theme.fontSizeSmall
                    }

                    Label {
                        x: Theme.horizontalPageMargin
                        width: parent.width - 2 * Theme.horizontalPageMargin
                        text: "Connect your watch via USB and mount the storage to sync data"
                        color: Theme.secondaryColor
                        font.pixelSize: Theme.fontSizeSmall
                        wrapMode: Text.WordWrap
                        horizontalAlignment: Text.AlignHCenter
                        visible: !bridge.watch_connected
                    }
                }
            }

            SectionHeader {
                text: "Device Info"
                visible: bridge.watch_connected
            }

            DetailItem {
                label: "Device"
                value: bridge.device_name || "Unknown"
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

            DetailItem {
                label: "Hardware"
                value: bridge.device_hardware_version || "Unknown"
                visible: bridge.watch_connected
            }

            DetailItem {
                label: "Battery"
                value: bridge.device_battery > 0 ? bridge.device_battery + "%" : "Unknown"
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

            DetailItem {
                label: "Wake Time"
                value: bridge.user_wake_time || "Unknown"
                visible: bridge.watch_connected
            }

            DetailItem {
                label: "Sleep Time"
                value: bridge.user_sleep_time || "Unknown"
                visible: bridge.watch_connected
            }
        }
    }
}
