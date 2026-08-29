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
        property int pollCount: 0
        onTriggered: {
            pollCount++
            var path = bridge.take_tile(tileUrl)
            if (path.length > 0) {
                console.log("TILE: got path=" + path + " for " + tileUrl)
                tileImage.source = "file://" + path
                tile.tileLoaded = true
            } else if (pollCount <= 3 || pollCount % 25 === 0) {
                console.log("TILE: still waiting for " + tileUrl + " (poll " + pollCount + ")")
            }
        }
    }

    Rectangle {
        anchors.fill: parent
        color: "#4400ff00"
        visible: !tile.tileLoaded
    }

    Image {
        id: tileImage
        anchors.fill: parent
        fillMode: Image.Stretch
        smooth: false
        cache: true
        asynchronous: true
        onStatusChanged: {
            if (status === Image.Error) console.log("TILE: image error for " + tileUrl)
            if (status === Image.Ready) console.log("TILE: image ready " + tileUrl + " " + width + "x" + height)
        }
    }
}
