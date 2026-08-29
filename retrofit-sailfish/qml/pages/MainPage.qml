import QtQuick 2.6
import Sailfish.Silica 1.0

Page {
    id: mainPage

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height

        PullDownMenu {
            MenuItem {
                text: "About"
                onClicked: pageStack.push(Qt.resolvedUrl("AboutPage.qml"))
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
                text: "Sync from Watch"
                enabled: bridge.watch_connected
                onClicked: {
                    if (bridge.sync_from_watch()) {
                        notification.text = "Locations loaded from watch"
                        notification.show()
                    }
                }
            }
            MenuItem {
                text: "Sync to Watch"
                enabled: bridge.watch_connected && bridge.locations_count > 0
                onClicked: {
                    if (bridge.sync_to_watch()) {
                        notification.text = "Locations saved to watch"
                        notification.show()
                    }
                }
            }
        }

        Column {
            id: column
            width: parent.width

            PageHeader {
                title: "RetroFIT"
                description: bridge.watch_connected ? "Watch connected" : "No watch"
            }

            // Watch status
            Rectangle {
                width: parent.width
                height: watchStatusColumn.height + Theme.paddingLarge * 2
                color: bridge.watch_connected ? "#204020" : "#402020"

                Column {
                    id: watchStatusColumn
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: Theme.paddingSmall

                    Label {
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: bridge.watch_connected
                            ? "Watch: " + bridge.watch_mount_path
                            : "No watch connected"
                        color: Theme.primaryColor
                        font.pixelSize: Theme.fontSizeMedium
                    }

                    Button {
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: "Open Storage Settings"
                        visible: !bridge.watch_connected
                        onClicked: bridge.open_storage_settings()
                    }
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
                        { "label": "Locations" + (bridge.locations_count > 0 ? " (" + bridge.locations_count + ")" : ""), "page": "LocationMapPage.qml", "enabled": bridge.locations_count > 0 },
                        { "label": "Add Location",  "page": "NewLocationPage.qml",  "enabled": true },
                        { "label": "New Course",     "page": "NewCoursePage.qml",    "enabled": true },
                        { "label": "Activities" + (bridge.activity_count > 0 ? " (" + bridge.activity_count + ")" : ""), "page": "ActivitiesMapPage.qml", "enabled": bridge.watch_connected },
                        { "label": "Settings",       "page": "SettingsPage.qml",     "enabled": true },
                        { "label": "About",          "page": "AboutPage.qml",        "enabled": true }
                    ]

                    delegate: Rectangle {
                        width: (parent.width - Theme.horizontalPageMargin * 2 - Theme.paddingMedium) / 2
                        height: Theme.itemSizeMedium
                        radius: Theme.paddingMedium
                        color: modelData.enabled ? Theme.highlightBackgroundColor : Theme.overlayBackgroundColor
                        opacity: modelData.enabled ? 0.8 : 0.3

                        Label {
                            anchors.centerIn: parent
                            text: modelData.label
                            color: Theme.primaryColor
                            font.pixelSize: Theme.fontSizeMedium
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
