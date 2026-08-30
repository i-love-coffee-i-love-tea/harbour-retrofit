import QtQuick 2.6
import QtPositioning 5.0
import Sailfish.Silica 1.0

Page {
    id: newCoursePage

    property var coursePoints: []
    property int pointCount: coursePoints.length
    property var searchResults: []
    property bool searching: false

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

    function doSearch(query) {
        if (query.length < 2) {
            searchResults = []
            return
        }
        searching = true
        searchResults = bridge.search_places(query)
        searching = false
    }

    function selectSearchResult(index) {
        var result = searchResults[index]
        map.centerLat = result.lat
        map.centerLon = result.lon
        map.zoomLevel = 14
        map.updateTiles()
        searchResults = []
        searchField.text = result.displayName
        searchField.focus = false
    }

    Column {
        id: headerCol
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        z: 1

        PageHeader {
            id: header
            title: "New Course"
            description: pointCount + " points"
        }
    }

    MapPageBase {
        id: map
        anchors.top: headerCol.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: inputPanel.top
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
        anchors.fill: map
        renderStrategy: Canvas.Cooperative
        z: 2

        onPaint: {
            var ctx = getContext("2d")
            ctx.clearRect(0, 0, width, height)

            if (coursePoints.length === 0) return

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

                ctx.fillStyle = "#ffffff"
                ctx.font = "bold 10px sans-serif"
                ctx.textAlign = "center"
                ctx.textBaseline = "middle"
                ctx.fillText((j + 1).toString(), px.x, px.y)
            }
        }

        Timer {
            id: repaintTimer
            interval: 50
            repeat: false
            onTriggered: courseCanvas.requestPaint()
        }

        Connections {
            target: map
            onCenterLatChanged: repaintTimer.restart()
            onCenterLonChanged: repaintTimer.restart()
            onZoomLevelChanged: repaintTimer.restart()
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
        z: 3

        Column {
            id: inputColumn
            anchors.left: parent.left
            anchors.leftMargin: Theme.horizontalPageMargin
            anchors.right: parent.right
            anchors.rightMargin: Theme.horizontalPageMargin
            anchors.verticalCenter: parent.verticalCenter
            spacing: Theme.paddingSmall

            TextField {
                id: searchField
                width: parent.width
                placeholderText: "Search place or coordinates"
                label: "Search"
                EnterKey.iconSource: "image://theme/icon-m-enter-accept"
                EnterKey.onClicked: {
                    doSearch(text)
                    focus = false
                }
                onTextChanged: {
                    if (text.length >= 3) {
                        searchDebounce.restart()
                    } else {
                        searchResults = []
                    }
                }
            }

            Timer {
                id: searchDebounce
                interval: 500
                onTriggered: doSearch(searchField.text)
            }

            // Search results
            ListView {
                width: parent.width
                height: Math.min(searchResults.length * Theme.itemSizeSmall, parent.parent.parent.height * 0.3)
                visible: searchResults.length > 0
                clip: true
                model: searchResults
                delegate: BackgroundItem {
                    width: parent.width
                    height: Theme.itemSizeSmall
                    onClicked: selectSearchResult(index)
                    Label {
                        anchors.left: parent.left
                        anchors.leftMargin: Theme.horizontalPageMargin
                        anchors.right: parent.right
                        anchors.rightMargin: Theme.horizontalPageMargin
                        anchors.verticalCenter: parent.verticalCenter
                        text: modelData.displayName
                        color: highlighted ? Theme.highlightColor : Theme.primaryColor
                        font.pixelSize: Theme.fontSizeSmall
                        truncationMode: TruncationMode.Fade
                    }
                }
            }

            TextField {
                id: nameField
                width: parent.width
                placeholderText: "Course name"
                label: "Name"
                visible: searchResults.length === 0
                EnterKey.iconSource: "image://theme/icon-m-enter-accept"
                EnterKey.onClicked: focus = false
            }

            Row {
                anchors.horizontalCenter: parent.horizontalCenter
                spacing: Theme.paddingMedium
                visible: searchResults.length === 0

                Button {
                    text: "Undo"
                    enabled: pointCount > 0
                    onClicked: undoPoint()
                }

                Button {
                    text: "Save Course"
                    enabled: pointCount >= 2
                    onClicked: saveCourse()
                }
            }
        }
    }
}
