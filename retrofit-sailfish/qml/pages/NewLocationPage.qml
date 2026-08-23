import QtQuick 2.6
import Sailfish.Silica 1.0
import MapboxMap 1.0

Page {
    id: newLocationPage

    property real placedLat: 0
    property real placedLon: 0
    property bool hasPlacedPin: false

    function placePin(lat, lon) {
        placedLat = lat
        placedLon = lon
        hasPlacedPin = true

        var geojson = JSON.stringify({
            "type": "Feature",
            "properties": {},
            "geometry": {"type": "Point", "coordinates": [lon, lat]}
        })

        if (map.querySourceExists("pin")) {
            map.updateSource("pin", {"type": "geojson", "data": geojson})
        } else {
            map.addSource("pin", {"type": "geojson", "data": geojson})
            map.addLayer("pin-marker", {
                "type": "circle",
                "source": "pin",
                "paint": {
                    "circle-color": "#ff4444",
                    "circle-radius": 10,
                    "circle-stroke-color": "#ffffff",
                    "circle-stroke-width": 3
                }
            })
        }
    }

    function removePin() {
        hasPlacedPin = false
        placedLat = 0
        placedLon = 0
        if (map.querySourceExists("pin")) {
            map.removeLayer("pin-marker")
            map.removeSource("pin")
        }
    }

    function saveLocation() {
        if (!hasPlacedPin) return
        var name = nameField.text.trim() || "Location"
        var elev = parseInt(elevationField.text) || 0
        bridge.add_location(name, placedLat, placedLon, elev)
        notification.text = "Location saved"
        notification.show()
        pageStack.pop()
    }

    SilicaFlickable {
        anchors.fill: parent

        PageHeader {
            id: header
            title: "New Location"
            description: hasPlacedPin ? placedLat.toFixed(6) + ", " + placedLon.toFixed(6) : "Tap map to place"
        }

        MapboxMap {
            id: map
            anchors.top: header.bottom
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.bottom: inputPanel.top

            center: QtPositioning.coordinate(52.52, 13.405)
            zoomLevel: 12.0
            minimumZoomLevel: 2.0
            maximumZoomLevel: 19.0

            styleUrl: "https://demotiles.maplibre.org/style.json"
            cacheDatabaseDefaultPath: true

            MapboxMapGestureArea {
                id: gestureArea
                map: map
                activeClickedGeo: true

                onClickedGeo: {
                    placePin(geocoordinate.latitude, geocoordinate.longitude)
                }
            }
        }

        // Undo button
        Rectangle {
            visible: hasPlacedPin
            anchors.bottom: inputPanel.top
            anchors.bottomMargin: Theme.paddingMedium
            anchors.horizontalCenter: parent.horizontalCenter
            width: undoLabel.width + Theme.paddingLarge * 2
            height: Theme.itemSizeSmall
            radius: Theme.paddingSmall
            color: Theme.highlightBackgroundColor
            opacity: 0.9

            Label {
                id: undoLabel
                anchors.centerIn: parent
                text: "Undo"
                color: Theme.primaryColor
                font.pixelSize: Theme.fontSizeMedium
            }

            MouseArea {
                anchors.fill: parent
                onClicked: removePin()
            }
        }

        // Input panel
        Rectangle {
            id: inputPanel
            anchors.bottom: parent.bottom
            anchors.left: parent.left
            anchors.right: parent.right
            height: inputColumn.height + Theme.paddingMedium * 2
            color: Theme.overlayBackgroundColor

            Column {
                id: inputColumn
                anchors.left: parent.left
                anchors.leftMargin: Theme.horizontalPageMargin
                anchors.right: parent.right
                anchors.rightMargin: Theme.horizontalPageMargin
                anchors.verticalCenter: parent.verticalCenter
                spacing: Theme.paddingSmall

                TextField {
                    id: nameField
                    width: parent.width
                    placeholderText: "Location name"
                    label: "Name"
                    EnterKey.iconSource: "image://theme/icon-m-enter-next"
                    EnterKey.onClicked: elevationField.focus = true
                }

                TextField {
                    id: elevationField
                    width: parent.width
                    placeholderText: "0"
                    label: "Elevation (m)"
                    inputMethodHints: Qt.ImhDigitsOnly
                    EnterKey.iconSource: "image://theme/icon-m-enter-accept"
                    EnterKey.onClicked: focus = false
                }

                Button {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: "Save Location"
                    enabled: hasPlacedPin
                    onClicked: saveLocation()
                }
            }
        }
    }
}
