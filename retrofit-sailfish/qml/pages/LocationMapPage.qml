import QtQuick 2.6
import Sailfish.Silica 1.0

Page {
    id: locationMapPage

    property var locationCoords: []

    function loadLocations() {
        locationCoords = bridge.all_location_coords()
        if (locationCoords.length > 0) {
            var coords = []
            for (var i = 0; i < locationCoords.length; i++) {
                coords.push(QtPositioning.coordinate(locationCoords[i].lat, locationCoords[i].lon))
            }
            map.fitToCoordinates(coords)
        }
        markersCanvas.requestPaint()
    }

    function findNearestLocation(lat, lon) {
        var threshold = 0.005
        var bestIdx = -1
        var bestDist = threshold
        for (var i = 0; i < locationCoords.length; i++) {
            var c = locationCoords[i]
            var dlat = Math.abs(c.lat - lat)
            var dlon = Math.abs(c.lon - lon)
            var dist = Math.sqrt(dlat * dlat + dlon * dlon)
            if (dist < bestDist) {
                bestDist = dist
                bestIdx = i
            }
        }
        return bestIdx
    }

    Component.onCompleted: loadLocations()

    SilicaFlickable {
        anchors.fill: parent

        PageHeader {
            id: header
            title: "Locations Map"
            description: locationCoords.length + " locations"
        }

        Item {
            id: mapArea
            anchors.top: header.bottom
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.bottom: parent.bottom

            MapPageBase {
                id: map
                anchors.fill: parent
                pageTitle: ""
                allowPlacement: false
                showUndo: false

                onMapClicked: {
                    var idx = findNearestLocation(lat, lon)
                    if (idx >= 0) {
                        var details = bridge.location_details(idx)
                        pageStack.push(Qt.resolvedUrl("LocationDetailPage.qml"), {
                            locationIndex: idx,
                            locationName: details.name || "",
                            locationLat: details.lat || 0,
                            locationLon: details.lon || 0,
                            locationElevation: details.elevation || 0
                        })
                    }
                }
            }

            // Markers overlay
            Canvas {
                id: markersCanvas
                anchors.fill: parent
                renderStrategy: Canvas.Cooperative

                onPaint: {
                    if (locationCoords.length === 0) return

                    var ctx = getContext("2d")
                    ctx.clearRect(0, 0, width, height)

                    for (var i = 0; i < locationCoords.length; i++) {
                        var loc = locationCoords[i]
                        var pixel = map.latLonToPixel(loc.lat, loc.lon)

                        // Draw marker circle
                        ctx.beginPath()
                        ctx.arc(pixel.x, pixel.y, 8, 0, Math.PI * 2)
                        ctx.fillStyle = Theme.highlightColor
                        ctx.fill()
                        ctx.strokeStyle = Theme.primaryColor
                        ctx.lineWidth = 2
                        ctx.stroke()

                        // Draw label
                        ctx.fillStyle = Theme.primaryColor
                        ctx.font = "11px sans-serif"
                        ctx.textAlign = "center"
                        ctx.fillText(loc.name, pixel.x, pixel.y + 20)
                    }
                }

                Connections {
                    target: map
                    function onCenterLatChanged() { markersCanvas.requestPaint() }
                    function onCenterLonChanged() { markersCanvas.requestPaint() }
                    function onZoomLevelChanged() { markersCanvas.requestPaint() }
                }
            }
        }
    }
}
