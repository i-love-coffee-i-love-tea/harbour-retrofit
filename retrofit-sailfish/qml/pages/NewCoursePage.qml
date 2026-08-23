import QtQuick 2.6
import Sailfish.Silica 1.0

Page {
    id: newCoursePage

    property var coursePoints: []
    property int pointCount: coursePoints.length

    function addPoint(lat, lon) {
        coursePoints.push({"lat": lat, "lon": lon})
        coursePointsChanged()
        courseCanvas.requestPaint()
    }

    function undoPoint() {
        if (coursePoints.length > 0) {
            coursePoints.pop()
            coursePointsChanged()
            courseCanvas.requestPaint()
        }
    }

    function saveCourse() {
        if (coursePoints.length < 2) return
        var name = nameField.text.trim() || "Course"
        bridge.add_course(name, coursePoints)
        notification.text = "Course saved with " + coursePoints.length + " points"
        notification.show()
        pageStack.pop()
    }

    SilicaFlickable {
        anchors.fill: parent

        PageHeader {
            id: header
            title: "New Course"
            description: pointCount + " points"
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
                placedPoints: coursePoints

                onPointPlaced: addPoint(lat, lon)
                onUndoRequested: undoPoint()
            }

            // Course overlay
            Canvas {
                id: courseCanvas
                anchors.fill: parent
                renderStrategy: Canvas.Cooperative

                onPaint: {
                    var ctx = getContext("2d")
                    ctx.clearRect(0, 0, width, height)

                    if (coursePoints.length === 0) return

                    // Draw line connecting points
                    if (coursePoints.length >= 2) {
                        ctx.beginPath()
                        var firstPixel = map.latLonToPixel(coursePoints[0].lat, coursePoints[0].lon)
                        ctx.moveTo(firstPixel.x, firstPixel.y)

                        for (var i = 1; i < coursePoints.length; i++) {
                            var pixel = map.latLonToPixel(coursePoints[i].lat, coursePoints[i].lon)
                            ctx.lineTo(pixel.x, pixel.y)
                        }

                        ctx.strokeStyle = Theme.highlightColor
                        ctx.lineWidth = 4
                        ctx.lineCap = "round"
                        ctx.lineJoin = "round"
                        ctx.stroke()
                    }

                    // Draw points
                    for (var j = 0; j < coursePoints.length; j++) {
                        var pt = coursePoints[j]
                        var px = map.latLonToPixel(pt.lat, pt.lon)

                        ctx.beginPath()
                        ctx.arc(px.x, px.y, 7, 0, Math.PI * 2)
                        ctx.fillStyle = Theme.highlightColor
                        ctx.fill()
                        ctx.strokeStyle = "#ffffff"
                        ctx.lineWidth = 2
                        ctx.stroke()

                        // Draw point number
                        ctx.fillStyle = "#ffffff"
                        ctx.font = "bold 10px sans-serif"
                        ctx.textAlign = "center"
                        ctx.textBaseline = "middle"
                        ctx.fillText((j + 1).toString(), px.x, px.y)
                    }
                }

                Connections {
                    target: map
                    function onCenterLatChanged() { courseCanvas.requestPaint() }
                    function onCenterLonChanged() { courseCanvas.requestPaint() }
                    function onZoomLevelChanged() { courseCanvas.requestPaint() }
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
                    placeholderText: "Course name"
                    label: "Name"
                    EnterKey.iconSource: "image://theme/icon-m-enter-accept"
                    EnterKey.onClicked: focus = false
                }

                Button {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: "Save Course"
                    enabled: pointCount >= 2
                    onClicked: saveCourse()
                }
            }
        }
    }
}
