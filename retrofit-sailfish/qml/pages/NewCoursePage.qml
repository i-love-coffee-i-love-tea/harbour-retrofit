import QtQuick 2.6
import Sailfish.Silica 1.0
import MapboxMap 1.0

Page {
    id: newCoursePage

    property var coursePoints: []
    property int pointCount: coursePoints.length

    function addPoint(lat, lon) {
        coursePoints.push({"lat": lat, "lon": lon})
        updateMap()
    }

    function undoPoint() {
        if (coursePoints.length > 0) {
            coursePoints.pop()
            updateMap()
        }
    }

    function updateMap() {
        // Update line
        if (coursePoints.length >= 2) {
            var lineCoords = []
            for (var i = 0; i < coursePoints.length; i++) {
                lineCoords.push([coursePoints[i].lon, coursePoints[i].lat])
            }
            var lineGeojson = JSON.stringify({
                "type": "Feature",
                "properties": {},
                "geometry": {"type": "LineString", "coordinates": lineCoords}
            })

            if (map.querySourceExists("course-line")) {
                map.updateSource("course-line", {"type": "geojson", "data": lineGeojson})
            } else {
                map.addSource("course-line", {"type": "geojson", "data": lineGeojson})
                map.addLayer("course-line-layer", {
                    "type": "line",
                    "source": "course-line",
                    "layout": {"line-join": "round", "line-cap": "round"},
                    "paint": {"line-color": Theme.highlightColor, "line-width": 4}
                })
            }
        } else if (map.querySourceExists("course-line")) {
            map.removeLayer("course-line-layer")
            map.removeSource("course-line")
        }

        // Update points
        if (coursePoints.length >= 1) {
            var features = []
            for (var j = 0; j < coursePoints.length; j++) {
                features.push({
                    "type": "Feature",
                    "properties": {"index": j},
                    "geometry": {"type": "Point", "coordinates": [coursePoints[j].lon, coursePoints[j].lat]}
                })
            }
            var ptsGeojson = JSON.stringify({"type": "FeatureCollection", "features": features})

            if (map.querySourceExists("course-points")) {
                map.updateSource("course-points", {"type": "geojson", "data": ptsGeojson})
            } else {
                map.addSource("course-points", {"type": "geojson", "data": ptsGeojson})
                map.addLayer("course-point-circles", {
                    "type": "circle",
                    "source": "course-points",
                    "paint": {
                        "circle-color": Theme.highlightColor,
                        "circle-radius": 7,
                        "circle-stroke-color": "#ffffff",
                        "circle-stroke-width": 2
                    }
                })
            }
        } else if (map.querySourceExists("course-points")) {
            map.removeLayer("course-point-circles")
            map.removeSource("course-points")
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

        MapboxMap {
            id: map
            anchors.top: header.bottom
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.bottom: inputPanel.top

            center: QtPositioning.coordinate(52.52, 13.405)
            zoomLevel: 12.0
            minimumZoomLevel: 2.0
            maximumZoomLevel: 19.0

            styleUrl: "https://demotiles.maplibre.org/style.json"
            cacheDatabaseDefaultPath: true

            MapboxMapGestureArea {
                id: gestureArea
                map: map
                activeClickedGeo: true

                onClickedGeo: {
                    addPoint(geocoordinate.latitude, geocoordinate.longitude)
                }
            }
        }

        // Undo button
        Rectangle {
            visible: pointCount > 0
            anchors.bottom: inputPanel.top
            anchors.bottomMargin: Theme.paddingMedium
            anchors.horizontalCenter: parent.horizontalCenter
            width: undoLabel.width + Theme.paddingLarge * 2
            height: Theme.itemSizeSmall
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
                onClicked: undoPoint()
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
