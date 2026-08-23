import QtQuick 2.6

Item {
    id: tile

    property int tileX: 0
    property int tileY: 0
    property int zoom: 0
    property string tileUrl: ""
    property int tileSize: 256

    width: tileSize
    height: tileSize

    Image {
        id: tileImage
        anchors.fill: parent
        source: tile.tileUrl
        fillMode: Image.Stretch
        smooth: false
        cache: true
        asynchronous: true

        // OSM tile usage policy: show attribution
        sourceSize.width: tileSize
        sourceSize.height: tileSize

        Rectangle {
            visible: tileImage.status !== Image.Ready
            anchors.fill: parent
            color: "#f0f0f0"

            Label {
                anchors.centerIn: parent
                text: "..."
                color: "#999"
                font.pixelSize: 12
            }
        }
    }
}
