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
                text: "About"
                onClicked: pageStack.push(Qt.resolvedUrl("AboutPage.qml"))
            }
            MenuItem {
                text: "Device"
                onClicked: pageStack.push(Qt.resolvedUrl("DevicePage.qml"))
            }
            MenuItem {
                text: "Settings"
                onClicked: pageStack.push(Qt.resolvedUrl("SettingsPage.qml"))
            }
            MenuItem {
                text: "New Course"
                onClicked: pageStack.push(Qt.resolvedUrl("NewCoursePage.qml"))
            }
            MenuItem {
                text: "Add Location"
                onClicked: pageStack.push(Qt.resolvedUrl("NewLocationPage.qml"))
            }
            MenuItem {
                text: "Locations"
                enabled: bridge.locations_count > 0
                onClicked: pageStack.push(Qt.resolvedUrl("LocationMapPage.qml"))
            }
            MenuItem {
                text: "Activities"
                enabled: bridge.watch_connected
                onClicked: pageStack.push(Qt.resolvedUrl("ActivitiesMapPage.qml"))
            }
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
                description: bridge.watch_connected ? "Device connected" : "No device"
            }

            Row {
                x: Theme.horizontalPageMargin
                spacing: Theme.paddingMedium

                Image {
                    anchors.verticalCenter: parent.verticalCenter
                    source: bridge.watch_connected ? "image://theme/icon-m-watch" : "image://theme/icon-m-usb"
                    opacity: 0.8
                }

                Label {
                    anchors.verticalCenter: parent.verticalCenter
                    text: bridge.watch_connected
                        ? bridge.watch_mount_path
                        : "No device connected"
                    color: Theme.secondaryColor
                    font.pixelSize: Theme.fontSizeSmall
                }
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

            Label {
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                text: bridge.sync_status
                color: Theme.secondaryColor
                font.pixelSize: Theme.fontSizeSmall
                visible: bridge.sync_status !== "" && !bridge.syncing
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
                        { "label": "Locations" + (bridge.locations_count > 0 ? " (" + bridge.locations_count + ")" : ""), "icon": "icon-m-location", "page": "LocationMapPage.qml", "enabled": bridge.locations_count > 0 },
                        { "label": "Add Location",  "icon": "icon-m-add",     "page": "NewLocationPage.qml",  "enabled": true },
                        { "label": "New Course",     "icon": "icon-m-add",     "page": "NewCoursePage.qml",    "enabled": true },
                        { "label": "Activities" + (bridge.activity_count > 0 ? " (" + bridge.activity_count + ")" : ""), "icon": "icon-m-clock", "page": "ActivitiesMapPage.qml", "enabled": true },
                        { "label": "Device",         "icon": "icon-m-watch",   "page": "DevicePage.qml",       "enabled": true },
                        { "label": "Settings",       "icon": "icon-m-setting", "page": "SettingsPage.qml",     "enabled": true },
                        { "label": "About",          "icon": "icon-m-about",   "page": "AboutPage.qml",        "enabled": true }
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
                            onClicked: pageStack.push(Qt.resolvedUrl(modelData.page))
                        }
                    }
                }
            }
        }
    }
}
