import QtQuick 2.6
import QtLocation 5.0
import Sailfish.Silica 1.0

Page {
    id: mapPageBase

    // Configuration
    property bool allowPlacement: false
    property bool showUndo: false
    property string pageTitle: "Map"

    // Map state
    property var placedPoints: []

    // Tile configuration
    property int tileSize: 256
    property int zoomLevel: 10
    property real centerLat: 52.52
    property real centerLon: 13.405

    // Signals
    signal pointPlaced(real lat, real lon)
    signal undoRequested()
    signal mapClicked(real lat, real lon)

    // Public methods
    function fitToCoordinates(coords) {
        if (coords.length === 0) return
        var minLat = 90, maxLat = -90, minLon = 180, maxLon = -180
        for (var i = 0; i < coords.length; i++) {
            var c = coords[i]
            if (c.latitude < minLat) minLat = c.latitude
            if (c.latitude > maxLat) maxLat = c.latitude
            if (c.longitude < minLon) minLon = c.longitude
            if (c.longitude > maxLon) maxLon = c.longitude
        }
        centerLat = (minLat + maxLat) / 2
        centerLon = (minLon + maxLon) / 2

        // Calculate zoom to fit bounds
        var latSpan = maxLat - minLat
        var lonSpan = maxLon - minLon
        var span = Math.max(latSpan, lonSpan)
        if (span > 0) {
            zoomLevel = Math.min(18, Math.max(2, Math.floor(-Math.log(span) / Math.LN2 + 7)))
        }
        updateTiles()
    }

    function centerOn(lat, lon, zoom) {
        centerLat = lat
        centerLon = lon
        if (zoom) zoomLevel = zoom
        updateTiles()
    }

    // Tile math
    function latToTileY(lat, zoom) {
        var latRad = lat * Math.PI / 180
        return Math.floor((1 - Math.log(Math.tan(latRad) + 1 / Math.cos(latRad)) / Math.PI) / 2 * Math.pow(2, zoom))
    }

    function lonToTileX(lon, zoom) {
        return Math.floor((lon + 180) / 360 * Math.pow(2, zoom))
    }

    function tileYToLat(y, zoom) {
        var n = Math.PI - 2 * Math.PI * y / Math.pow(2, zoom)
        return 180 / Math.PI * Math.atan(0.5 * (Math.exp(n) - Math.exp(-n)))
    }

    function tileXToLon(x, zoom) {
        return x / Math.pow(2, zoom) * 360 - 180
    }

    // Tile management
    property var tileCache: ({})

    function updateTiles() {
        var z = zoomLevel
        var centerTileX = lonToTileX(centerLon, z)
        var centerTileY = latToTileY(centerLat, z)

        // Calculate visible tile range
        var tilesX = Math.ceil(mapContainer.width / tileSize) + 2
        var tilesY = Math.ceil(mapContainer.height / tileSize) + 2
        var halfX = Math.ceil(tilesX / 2)
        var halfY = Math.ceil(tilesY / 2)

        var startX = centerTileX - halfX
        var startY = centerTileY - halfY
        var endX = centerTileX + halfX
        var endY = centerTileY + halfY

        // Remove tiles outside visible range
        var toRemove = []
        for (var key in tileCache) {
            var tile = tileCache[key]
            if (tile.zoom !== z || tile.tileX < startX || tile.tileX > endX || tile.tileY < startY || tile.tileY > endY) {
                toRemove.push(key)
            }
        }
        for (var r = 0; r < toRemove.length; r++) {
            tileCache[toRemove[r]].destroy()
            delete tileCache[toRemove[r]]
        }

        // Add missing tiles
        for (var tx = startX; tx <= endX; tx++) {
            for (var ty = startY; ty <= endY; ty++) {
                var tileKey = z + "/" + tx + "/" + ty
                if (!tileCache[tileKey]) {
                    addTile(tx, ty, z)
                }
            }
        }

        // Position tiles
        var centerPixelX = mapContainer.width / 2
        var centerPixelY = mapContainer.height / 2
        var centerTilePixelX = (centerTileX - lonToTileX(centerLon, z)) * tileSize
        var centerTilePixelY = (centerTileY - latToTileY(centerLat, z)) * tileSize

        for (var k in tileCache) {
            var t = tileCache[k]
            if (t.zoom === z) {
                t.x = centerPixelX + (t.tileX - centerTileX) * tileSize - centerTilePixelX
                t.y = centerPixelY + (t.tileY - centerTileY) * tileSize - centerTilePixelY
            }
        }
    }

    function addTile(tx, ty, z) {
        var tileKey = z + "/" + tx + "/" + ty
        var url = "https://tile.openstreetmap.org/" + z + "/" + tx + "/" + ty + ".png"

        var component = Qt.createComponent("MapTile.qml")
        if (component.status === Component.Ready) {
            var tile = component.createObject(mapContainer, {
                "tileX": tx,
                "tileY": ty,
                "zoom": z,
                "tileUrl": url,
                "tileSize": tileSize
            })
            tileCache[tileKey] = tile
        }
    }

    function clearTiles() {
        for (var key in tileCache) {
            tileCache[key].destroy()
        }
        tileCache = {}
    }

    // Coordinate to pixel conversion
    function latLonToPixel(lat, lon) {
        var z = zoomLevel
        var tileX = lonToTileX(lon, z)
        var tileY = latToTileY(lat, z)
        var centerTileX = lonToTileX(centerLon, z)
        var centerTileY = latToTileY(centerLat, z)

        var centerPixelX = mapContainer.width / 2
        var centerPixelY = mapContainer.height / 2

        var pixelX = centerPixelX + (tileX - centerTileX) * tileSize
        var pixelY = centerPixelY + (tileY - centerTileY) * tileSize

        // Add sub-tile precision
        var lonFraction = (lon + 180) / 360 * Math.pow(2, z) - tileX
        var latRad = lat * Math.PI / 180
        var latFraction = (1 - Math.log(Math.tan(latRad) + 1 / Math.cos(latRad)) / Math.PI) / 2 * Math.pow(2, z) - tileY

        pixelX += lonFraction * tileSize
        pixelY += latFraction * tileSize

        return {"x": pixelX, "y": pixelY}
    }

    function pixelToLatLon(px, py) {
        var z = zoomLevel
        var centerPixelX = mapContainer.width / 2
        var centerPixelY = mapContainer.height / 2

        var dx = px - centerPixelX
        var dy = py - centerPixelY

        var centerTileX = lonToTileX(centerLon, z)
        var centerTileY = latToTileY(centerLat, z)

        var tileX = centerTileX + dx / tileSize
        var tileY = centerTileY + dy / tileSize

        var lon = tileX / Math.pow(2, z) * 360 - 180
        var n = Math.PI - 2 * Math.PI * tileY / Math.pow(2, z)
        var lat = 180 / Math.PI * Math.atan(0.5 * (Math.exp(n) - Math.exp(-n)))

        return {"lat": lat, "lon": lon}
    }

    Component.onCompleted: updateTiles()

    SilicaFlickable {
        anchors.fill: parent

        PageHeader {
            id: pageHeader
            title: mapPageBase.pageTitle
        }

        // Map container
        Item {
            id: mapContainer
            anchors.top: pageHeader.bottom
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.bottom: parent.bottom
            clip: true

            // Gesture handling
            MouseArea {
                id: gestureArea
                anchors.fill: parent
                property real lastX: 0
                property real lastY: 0
                property bool isPanning: false
                property real pinchStartDist: 0
                property int pinchStartZoom: 0

                onPressed: {
                    lastX = mouse.x
                    lastY = mouse.y
                    isPanning = true
                }

                onPositionChanged: {
                    if (isPanning) {
                        var dx = mouse.x - lastX
                        var dy = mouse.y - lastY

                        // Convert pixel delta to coordinate delta
                        var z = zoomLevel
                        var lonPerPx = 360 / (Math.pow(2, z) * tileSize)
                        var latPerPx = 360 / (Math.pow(2, z) * tileSize) * Math.cos(centerLat * Math.PI / 180)

                        centerLon -= dx * lonPerPx
                        centerLat += dy * latPerPx

                        lastX = mouse.x
                        lastY = mouse.y
                        updateTiles()
                    }
                }

                onReleased: {
                    if (isPanning && Math.abs(mouse.x - lastX) < 5 && Math.abs(mouse.y - lastY) < 5) {
                        // This was a click, not a pan
                        var coord = pixelToLatLon(mouse.x, mouse.y)
                        mapClicked(coord.lat, coord.lon)
                        if (allowPlacement) {
                            pointPlaced(coord.lat, coord.lon)
                        }
                    }
                    isPanning = false
                }

                // Zoom with scroll wheel
                onWheel: {
                    if (wheel.angleDelta.y > 0) {
                        zoomLevel = Math.min(18, zoomLevel + 1)
                    } else if (wheel.angleDelta.y < 0) {
                        zoomLevel = Math.max(2, zoomLevel - 1)
                    }
                    updateTiles()
                }
            }

            // Pinch to zoom
            MultiPointTouchArea {
                anchors.fill: parent
                minimumTouchPoints: 2
                maximumTouchPoints: 2

                property real initialDist: 0
                property int initialZoom: 0

                touchPoints: [
                    TouchPoint { id: touch1 },
                    TouchPoint { id: touch2 }
                ]

                onPressed: {
                    var dx = touch2.x - touch1.x
                    var dy = touch2.y - touch1.y
                    initialDist = Math.sqrt(dx * dx + dy * dy)
                    initialZoom = zoomLevel
                }

                onUpdated: {
                    var dx = touch2.x - touch1.x
                    var dy = touch2.y - touch1.y
                    var dist = Math.sqrt(dx * dx + dy * dy)
                    var scale = dist / initialDist
                    var newZoom = Math.round(initialZoom + Math.log(scale) / Math.LN2)
                    newZoom = Math.max(2, Math.min(18, newZoom))
                    if (newZoom !== zoomLevel) {
                        zoomLevel = newZoom
                        updateTiles()
                    }
                }
            }
        }

        // Undo button overlay
        Rectangle {
            visible: mapPageBase.showUndo && mapPageBase.placedPoints.length > 0
            anchors.bottom: parent.bottom
            anchors.bottomMargin: Theme.paddingLarge
            anchors.horizontalCenter: parent.horizontalCenter
            width: undoLabel.width + Theme.paddingLarge * 2
            height: Theme.itemSizeMedium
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
                onClicked: mapPageBase.undoRequested()
            }
        }

        // Zoom controls
        Column {
            anchors.right: parent.right
            anchors.rightMargin: Theme.paddingSmall
            anchors.verticalCenter: parent.verticalCenter
            spacing: Theme.paddingSmall

            Rectangle {
                width: Theme.itemSizeSmall
                height: Theme.itemSizeSmall
                radius: width / 2
                color: Theme.highlightBackgroundColor
                opacity: 0.9

                Label {
                    anchors.centerIn: parent
                    text: "+"
                    color: Theme.primaryColor
                    font.pixelSize: Theme.fontSizeLarge
                }

                MouseArea {
                    anchors.fill: parent
                    onClicked: {
                        zoomLevel = Math.min(18, zoomLevel + 1)
                        updateTiles()
                    }
                }
            }

            Rectangle {
                width: Theme.itemSizeSmall
                height: Theme.itemSizeSmall
                radius: width / 2
                color: Theme.highlightBackgroundColor
                opacity: 0.9

                Label {
                    anchors.centerIn: parent
                    text: "−"
                    color: Theme.primaryColor
                    font.pixelSize: Theme.fontSizeLarge
                }

                MouseArea {
                    anchors.fill: parent
                    onClicked: {
                        zoomLevel = Math.max(2, zoomLevel - 1)
                        updateTiles()
                    }
                }
            }
        }
    }
}
