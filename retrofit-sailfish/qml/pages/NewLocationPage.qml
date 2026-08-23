import QtQuick 2.6
import Sailfish.Silica 1.0

Page {
    id: newLocationPage

    property real placedLat: 0
    property real placedLon: 0
    property bool hasPlacedPin: false

    function placePin(lat, lon) {
        placedLat = lat
        placedLon = lon
        hasPlacedPin = true
        pinCanvas.requestPaint()
    }

    function removePin() {
        hasPlacedPin = false
        placedLat = 0
        placedLon = 0
        pinCanvas.requestPaint()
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

        Item {
            id: mapArea
            anchors.top: header.bottom
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.bottom: inputPanel.top

            MapPageBase {
                id: map
                anchors.fill: parent
                pageTitle: ""
                allowPlacement: true
                showUndo: true
                placedPoints: hasPlacedPin ? [{"lat": placedLat, "lon": placedLon}] : []

                onPointPlaced: placePin(lat, lon)
                onUndoRequested: removePin()
            }

            // Pin overlay
            Canvas {
                id: pinCanvas
                anchors.fill: parent
                renderStrategy: Canvas.Cooperative

                onPaint: {
                    var ctx = getContext("2d")
                    ctx.clearRect(0, 0, width, height)

                    if (!hasPlacedPin) return

                    var pixel = map.latLonToPixel(placedLat, placedLon)

                    // Draw pin
                    ctx.beginPath()
                    ctx.arc(pixel.x, pixel.y - 10, 10, 0, Math.PI * 2)
                    ctx.fillStyle = "#ff4444"
                    ctx.fill()
                    ctx.strokeStyle = "#ffffff"
                    ctx.lineWidth = 3
                    ctx.stroke()

                    // Draw pin point
                    ctx.beginPath()
                    ctx.moveTo(pixel.x - 6, pixel.y - 2)
                    ctx.lineTo(pixel.x, pixel.y + 8)
                    ctx.lineTo(pixel.x + 6, pixel.y - 2)
                    ctx.fillStyle = "#ff4444"
                    ctx.fill()
                }

                Connections {
                    target: map
                    function onCenterLatChanged() { pinCanvas.requestPaint() }
                    function onCenterLonChanged() { pinCanvas.requestPaint() }
                    function onZoomLevelChanged() { pinCanvas.requestPaint() }
                }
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
