import QtQuick 2.6
import QtPositioning 5.0
import Sailfish.Silica 1.0

Page {
    id: locationMapPage

    property var locationCoords: []
    property bool landscape: width > height
    property real initialLat: 0
    property real initialLon: 0

    function loadLocations() {
        locationCoords = bridge.all_location_coords()
        if (initialLat !== 0 || initialLon !== 0) {
            centerOnLocation(initialLat, initialLon)
        }
        markersCanvasPortrait.requestPaint()
        markersCanvasLandscape.requestPaint()
    }

    function centerOnLocation(lat, lon) {
        var activeMap = landscape ? mapLandscape : map
        activeMap.centerLat = lat
        activeMap.centerLon = lon
        activeMap.zoomLevel = Math.max(activeMap.zoomLevel, 12)
        activeMap.scheduleTileUpdate()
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

    function paintMarkers(ctx, activeMap) {
        ctx.clearRect(0, 0, ctx.canvas.width, ctx.canvas.height)
        for (var i = 0; i < locationCoords.length; i++) {
            var loc = locationCoords[i]
            if (Math.abs(loc.lat) < 5 && Math.abs(loc.lon) < 5) continue
            var pixel = activeMap.latLonToPixel(loc.lat, loc.lon)

            ctx.beginPath()
            ctx.arc(pixel.x, pixel.y, 8, 0, Math.PI * 2)
            ctx.fillStyle = "#cc0000"
            ctx.fill()
            ctx.strokeStyle = "#ffffff"
            ctx.lineWidth = 2
            ctx.stroke()

            ctx.fillStyle = "#ffffff"
            ctx.font = "bold 11px sans-serif"
            ctx.textAlign = "center"
            ctx.fillText(loc.name, pixel.x, pixel.y + 20)
        }
    }

    Component.onCompleted: loadLocations()

    PageHeader {
        id: header
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        title: "Locations"
        description: locationCoords.length + " locations" + (bridge.locations_dirty ? " (unsaved)" : "")
        z: 1
    }

    // Portrait: map on top, list on bottom
    Column {
        id: portraitLayout
        anchors.top: header.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        visible: !landscape

        Item {
            id: mapPortraitContainer
            width: parent.width
            height: parent.height * 0.65

            MapPageBase {
                id: map
                anchors.fill: parent
                pageTitle: ""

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

            Canvas {
                id: markersCanvasPortrait
                anchors.fill: parent
                renderStrategy: Canvas.Cooperative
                z: 2

                onPaint: {
                    if (locationCoords.length === 0) return
                    paintMarkers(getContext("2d"), map)
                }

                Connections {
                    target: map
                    onCenterLatChanged: markersCanvasPortrait.requestPaint()
                    onCenterLonChanged: markersCanvasPortrait.requestPaint()
                    onZoomLevelChanged: markersCanvasPortrait.requestPaint()
                }
            }
        }

        ListView {
            width: parent.width
            height: parent.height * 0.35
            clip: true
            model: locationCoords

            delegate: BackgroundItem {
                width: parent.width
                onClicked: centerOnLocation(modelData.lat, modelData.lon)

                Label {
                    anchors.left: parent.left
                    anchors.leftMargin: Theme.horizontalPageMargin
                    anchors.verticalCenter: parent.verticalCenter
                    text: modelData.name
                    color: highlighted ? Theme.highlightColor : Theme.primaryColor
                    font.pixelSize: Theme.fontSizeMedium
                }
            }
        }
    }

    // Landscape: list on left, map on right
    Row {
        id: landscapeLayout
        anchors.top: header.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        visible: landscape

        ListView {
            width: parent.width * 0.35
            height: parent.height
            clip: true
            model: locationCoords

            delegate: BackgroundItem {
                width: parent.width
                height: Theme.itemSizeSmall
                onClicked: centerOnLocation(modelData.lat, modelData.lon)

                Label {
                    anchors.left: parent.left
                    anchors.leftMargin: Theme.horizontalPageMargin
                    anchors.right: parent.right
                    anchors.rightMargin: Theme.paddingSmall
                    anchors.verticalCenter: parent.verticalCenter
                    text: modelData.name
                    color: highlighted ? Theme.highlightColor : Theme.primaryColor
                    font.pixelSize: Theme.fontSizeSmall
                    truncationMode: TruncationMode.Fade
                }
            }
        }

        Item {
            id: mapLandscapeContainer
            width: parent.width * 0.65
            height: parent.height

            MapPageBase {
                id: mapLandscape
                anchors.fill: parent
                pageTitle: ""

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

            Canvas {
                id: markersCanvasLandscape
                anchors.fill: parent
                renderStrategy: Canvas.Cooperative
                z: 2

                onPaint: {
                    if (locationCoords.length === 0) return
                    paintMarkers(getContext("2d"), mapLandscape)
                }

                Connections {
                    target: mapLandscape
                    onCenterLatChanged: markersCanvasLandscape.requestPaint()
                    onCenterLonChanged: markersCanvasLandscape.requestPaint()
                    onZoomLevelChanged: markersCanvasLandscape.requestPaint()
                }
            }
        }
    }
}
