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
                text: "Map View"
                enabled: bridge.locations_count > 0
                onClicked: pageStack.push(Qt.resolvedUrl("LocationMapPage.qml"))
            }
            MenuItem {
                text: "Activities"
                enabled: bridge.watch_connected
                onClicked: pageStack.push(Qt.resolvedUrl("ActivityPage.qml"))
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
                height: Theme.itemSizeMedium
                color: bridge.watch_connected ? "#204020" : "#402020"

                Label {
                    anchors.centerIn: parent
                    text: bridge.watch_connected
                        ? "Watch: " + bridge.watch_mount_path
                        : "No watch connected"
                    color: Theme.primaryColor
                    font.pixelSize: Theme.fontSizeMedium
                }
            }

            // Locations section
            SectionHeader {
                text: "Locations (" + bridge.locations_count + ")"
            }

            Repeater {
                model: bridge.locations_count

                delegate: ListItem {
                    contentHeight: Theme.itemSizeMedium

                    Label {
                        anchors.left: parent.left
                        anchors.leftMargin: Theme.horizontalPageMargin
                        anchors.verticalCenter: parent.verticalCenter
                        text: {
                            var details = bridge.location_details(index)
                            return details.name || "Location " + index
                        }
                        color: Theme.primaryColor
                    }

                    onClicked: {
                        var details = bridge.location_details(index)
                        pageStack.push(Qt.resolvedUrl("LocationDetailPage.qml"), {
                            locationIndex: index,
                            locationName: details.name || "",
                            locationLat: details.lat || 0,
                            locationLon: details.lon || 0,
                            locationElevation: details.elevation || 0
                        })
                    }
                }
            }

            // Empty state
            Label {
                visible: bridge.locations_count === 0
                width: parent.width
                horizontalAlignment: Text.AlignHCenter
                text: "No locations loaded"
                color: Theme.secondaryColor
                font.pixelSize: Theme.fontSizeLarge
                topPadding: Theme.itemSizeLarge
            }
        }
    }
}
