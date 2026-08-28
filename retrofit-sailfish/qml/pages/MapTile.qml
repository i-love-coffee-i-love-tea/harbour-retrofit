import QtQuick 2.6

Item {
    id: tile

    property int tileX: 0
    property int tileY: 0
    property int zoom: 0
    property string tileUrl: ""
    property int tileSize: 256
    property bool tileLoaded: false

    width: tileSize
    height: tileSize

    Component.onCompleted: {
        console.log("TILE: onCompleted bridge=" + bridge + " url=" + tileUrl)
        if (bridge) {
            bridge.request_tile(tileUrl)
        }
    }

    Timer {
        interval: 200
        running: !tile.tileLoaded && typeof bridge !== "undefined"
        repeat: true
        onTriggered: {
            var path = bridge.take_tile(tileUrl)
            if (path.length > 0) {
                tileImage.source = "file://" + path
                tile.tileLoaded = true
            }
        }
    }

    Image {
        id: tileImage
        anchors.fill: parent
        fillMode: Image.Stretch
        smooth: false
        cache: true
        asynchronous: true
    }
}
