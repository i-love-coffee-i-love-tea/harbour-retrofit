import QtQuick 2.6
import Sailfish.Silica 1.0

Page {
    id: detailPage

    property int locationIndex
    property string locationName
    property double locationLat
    property double locationLon
    property double locationElevation

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height

        PullDownMenu {
            MenuItem {
                text: "Delete Location"
                onClicked: {
                    remorse.execute("Deleting", function() {
                        bridge.remove_location(locationIndex)
                        pageStack.pop()
                    })
                }
            }
        }

        Column {
            id: column
            width: parent.width

            PageHeader {
                title: locationName
            }

            DetailItem {
                label: "Latitude"
                value: locationLat.toFixed(6)
            }

            DetailItem {
                label: "Longitude"
                value: locationLon.toFixed(6)
            }

            DetailItem {
                label: "Elevation"
                value: locationElevation.toFixed(1) + " m"
            }

            DetailItem {
                label: "Index"
                value: locationIndex.toString()
            }

            Item { width: 1; height: Theme.paddingMedium }

            Row {
                anchors.horizontalCenter: parent.horizontalCenter
                spacing: Theme.paddingLarge

                Button {
                    text: "Show on Map"
                    onClicked: {
                        pageStack.push(Qt.resolvedUrl("MapPage.qml"), {
                            mode: "locations",
                            initialLat: locationLat,
                            initialLon: locationLon
                        })
                    }
                }

                Button {
                    text: "Copy Coordinates"
                    onClicked: {
                        Clipboard.text = locationLat.toFixed(6) + ", " + locationLon.toFixed(6)
                        notification.text = "Coordinates copied"
                        notification.show()
                    }
                }
            }

            Item { width: 1; height: Theme.paddingMedium }

            Row {
                anchors.horizontalCenter: parent.horizontalCenter
                spacing: Theme.paddingLarge

                Button {
                    text: "Copy All"
                    onClicked: {
                        Clipboard.text = locationName + "\n" +
                            locationLat.toFixed(6) + ", " + locationLon.toFixed(6) + "\n" +
                            "Elevation: " + locationElevation.toFixed(1) + " m"
                        notification.text = "Location copied"
                        notification.show()
                    }
                }
            }
        }
    }

    RemorseItem { id: remorse }
}
