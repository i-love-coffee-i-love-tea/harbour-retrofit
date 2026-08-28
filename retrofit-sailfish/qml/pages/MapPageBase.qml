import QtQuick 2.6
import Sailfish.Silica 1.0

Item {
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

        var latSpan = maxLat - minLat
        var lonSpan = maxLon - minLon
        var span = Math.max(latSpan, lonSpan)
        if (span > 0) {
            zoomLevel = Math.min(18, Math.max(2, Math.floor(-Math.log(span) / Math.LN2 + 7)))
        }
        scheduleTileUpdate()
    }

    function centerOn(lat, lon, zoom) {
        centerLat = lat
        centerLon = lon
        if (zoom) zoomLevel = zoom
        scheduleTileUpdate()
    }

    // Tile math
    function latToTileY(lat, zoom) {
        var latRad = lat * Math.PI / 180
        var n = Math.pow(2, zoom)
        var y = Math.floor((1 - Math.log(Math.tan(latRad) + 1 / Math.cos(latRad)) / Math.PI) / 2 * n)
        return Math.max(0, Math.min(n - 1, y))
    }

    function lonToTileX(lon, zoom) {
        var n = Math.pow(2, zoom)
        var x = Math.floor((lon + 180) / 360 * n) % n
        if (x < 0) x += n
        return x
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
        if (mapContainer.width === 0 || mapContainer.height === 0) return

        var z = zoomLevel
        var n = Math.pow(2, z)
        var centerTileX = lonToTileX(centerLon, z)
        var centerTileY = latToTileY(centerLat, z)

        var tilesX = Math.ceil(mapContainer.width / tileSize) + 2
        var tilesY = Math.ceil(mapContainer.height / tileSize) + 2
        var halfX = Math.ceil(tilesX / 2)
        var halfY = Math.ceil(tilesY / 2)

        var startX = Math.max(0, centerTileX - halfX)
        var startY = Math.max(0, centerTileY - halfY)
        var endX = Math.min(n - 1, centerTileX + halfX)
        var endY = Math.min(n - 1, centerTileY + halfY)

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

        for (var k in tileCache) {
            var t = tileCache[k]
            if (t.zoom === z) {
                t.x = centerPixelX + (t.tileX - centerTileX) * tileSize
                t.y = centerPixelY + (t.tileY - centerTileY) * tileSize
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
        } else {
            console.log("MAP: component error: " + component.errorString())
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

    Timer {
        id: tileUpdateTimer
        interval: 200
        onTriggered: updateTiles()
    }

    function scheduleTileUpdate() {
        tileUpdateTimer.restart()
    }

    // Map container — plain Item, no nested SilicaFlickable
    Item {
        id: mapContainer
        anchors.fill: parent
        clip: true

        onWidthChanged: {
            if (width > 0 && height > 0) scheduleTileUpdate()
        }
        onHeightChanged: {
            if (width > 0 && height > 0) scheduleTileUpdate()
        }

        // Pan + tap detection
        MouseArea {
            id: gestureArea
            anchors.fill: parent
            property real lastX: 0
            property real lastY: 0
            property real pressX: 0
            property real pressY: 0
            property bool isPanning: false

            onPressed: {
                lastX = mouse.x
                lastY = mouse.y
                pressX = mouse.x
                pressY = mouse.y
                isPanning = false
            }

            onPositionChanged: {
                var dx = mouse.x - lastX
                var dy = mouse.y - lastY
                if (Math.abs(mouse.x - pressX) > 10 || Math.abs(mouse.y - pressY) > 10) {
                    isPanning = true
                }
                if (isPanning) {
                    var z = zoomLevel
                    var lonPerPx = 360 / (Math.pow(2, z) * tileSize)
                    var latPerPx = 360 / (Math.pow(2, z) * tileSize) * Math.cos(centerLat * Math.PI / 180)

                    centerLon -= dx * lonPerPx
                    centerLat += dy * latPerPx

                    lastX = mouse.x
                    lastY = mouse.y
                    scheduleTileUpdate()
                }
            }

            onReleased: {
                if (!isPanning) {
                    var coord = pixelToLatLon(mouse.x, mouse.y)
                    mapClicked(coord.lat, coord.lon)
                    if (allowPlacement) {
                        pointPlaced(coord.lat, coord.lon)
                    }
                }
                isPanning = false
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
        z: 10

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
        z: 10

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
                    scheduleTileUpdate()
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
                    scheduleTileUpdate()
                }
            }
        }
    }
}
