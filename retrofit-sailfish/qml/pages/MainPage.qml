import QtQuick 2.6
import Sailfish.Silica 1.0

Page {
    id: mainPage

    Timer {
        interval: 200
        running: bridge.syncing
        repeat: true
        onTriggered: bridge.flush_activities()
    }

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height

        PullDownMenu {
            MenuItem {
                text: "Sync from Device"
                enabled: bridge.watch_connected && !bridge.syncing
                onClicked: bridge.sync_from_watch()
            }
            MenuItem {
                text: "Sync to Device"
                enabled: bridge.watch_connected && !bridge.syncing
                onClicked: bridge.sync_to_watch()
            }
        }

        Column {
            id: column
            width: parent.width

            PageHeader {
                title: "RetroFIT"
            }

            // Connection status banner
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
                            text: bridge.watch_connected ? "Mounted" : "Not mounted"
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
                        text: "Connect your device via USB and mount the storage to sync data"
                        color: Theme.secondaryColor
                        font.pixelSize: Theme.fontSizeSmall
                        wrapMode: Text.WordWrap
                        horizontalAlignment: Text.AlignHCenter
                        visible: !bridge.watch_connected
                    }
                }
            }

            Row {
                x: Theme.horizontalPageMargin
                spacing: Theme.paddingMedium
                visible: bridge.syncing

                BusyIndicator {
                    anchors.verticalCenter: parent.verticalCenter
                    size: BusyIndicatorSize.Small
                    running: bridge.syncing
                }

                Label {
                    anchors.verticalCenter: parent.verticalCenter
                    text: bridge.sync_progress_text
                    color: Theme.highlightColor
                    font.pixelSize: Theme.fontSizeSmall
                }
            }

            // Quick actions
            Grid {
                width: parent.width
                columns: 2
                spacing: Theme.paddingMedium
                leftPadding: Theme.horizontalPageMargin
                rightPadding: Theme.horizontalPageMargin
                topPadding: Theme.paddingLarge

                Repeater {
                    model: [
                        { "label": "Activities" + (bridge.activity_count > 0 ? " (" + bridge.activity_count + ")" : ""), "icon": "icon-m-clock", "page": "MapPage.qml", "mode": "activities", "enabled": true },
                        { "label": "Locations" + (bridge.locations_count > 0 ? " (" + bridge.locations_count + ")" : ""), "icon": "icon-m-location", "page": "MapPage.qml", "mode": "locations", "enabled": true },
                        { "label": "Courses" + (bridge.courses_count > 0 ? " (" + bridge.courses_count + ")" : ""), "icon": "icon-m-send", "page": "MapPage.qml", "mode": "courses", "enabled": true },
                        { "label": "Device",         "icon": "icon-m-watch",   "page": "DevicePage.qml",       "mode": "", "enabled": true },
                        { "label": "Settings",       "icon": "icon-m-setting", "page": "SettingsPage.qml",     "mode": "", "enabled": true },
                        { "label": "About",          "icon": "icon-m-about",   "page": "AboutPage.qml",        "mode": "", "enabled": true }
                    ]

                    delegate: Rectangle {
                        width: (parent.width - Theme.horizontalPageMargin * 2 - Theme.paddingMedium) / 2
                        height: Theme.itemSizeMedium
                        radius: Theme.paddingMedium
                        color: modelData.enabled ? Theme.highlightBackgroundColor : Theme.overlayBackgroundColor
                        opacity: modelData.enabled ? 0.8 : 0.3

                        Row {
                            anchors.left: parent.left
                            anchors.leftMargin: Theme.horizontalPageMargin
                            anchors.verticalCenter: parent.verticalCenter
                            spacing: Theme.paddingMedium

                            Image {
                                anchors.verticalCenter: parent.verticalCenter
                                source: "image://theme/" + modelData.icon
                                opacity: modelData.enabled ? 1.0 : 0.3
                            }

                            Label {
                                anchors.verticalCenter: parent.verticalCenter
                                text: modelData.label
                                color: Theme.primaryColor
                                font.pixelSize: Theme.fontSizeMedium
                            }
                        }

                        MouseArea {
                            anchors.fill: parent
                            enabled: modelData.enabled
                            onClicked: {
                                if (modelData.mode) {
                                    pageStack.push(Qt.resolvedUrl(modelData.page), {"mode": modelData.mode})
                                } else {
                                    pageStack.push(Qt.resolvedUrl(modelData.page))
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
