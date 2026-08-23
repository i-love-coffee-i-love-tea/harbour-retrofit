import QtQuick 2.6
import Sailfish.Silica 1.0
import MapboxMap 1.0

Page {
    id: activityMapPage

    property int activityIndex
    property string colorBy: "speed"  // speed, hr, elevation, temperature

    // Color scale
    property var colorStops: {
        if (colorBy === "speed") return [[0, "#0000ff"], [3, "#00ff00"], [6, "#ffff00"], [10, "#ff0000"]]
        if (colorBy === "hr") return [[80, "#0000ff"], [120, "#00ff00"], [160, "#ffff00"], [200, "#ff0000"]]
        if (colorBy === "elevation") return [[0, "#00ff00"], [50, "#ffff00"], [100, "#ff8000"], [200, "#ff0000"]]
        if (colorBy === "temperature") return [[-10, "#0000ff"], [5, "#00ffff"], [15, "#00ff00"], [30, "#ff0000"]]
        return [[0, "#00ff00"]]
    }

    property real minValue: colorStops[0][0]
    property real maxValue: colorStops[colorStops.length - 1][0]
    property string unitLabel: {
        if (colorBy === "speed") return "km/h"
        if (colorBy === "hr") return "bpm"
        if (colorBy === "elevation") return "m"
        if (colorBy === "temperature") return "°C"
        return ""
    }

    function formatValue(v) {
        if (colorBy === "speed") return (v * 3.6).toFixed(1)
        return v.toFixed(0)
    }

    function buildGeoJson(points) {
        var features = []
        for (var i = 0; i < points.length - 1; i++) {
            var p1 = points[i]
            var p2 = points[i + 1]
            var props = {
                "speed": p1.speed,
                "hr": p1.hr,
                "elevation": p1.elevation,
                "temperature": p1.temperature
            }
            features.push({
                "type": "Feature",
                "properties": props,
                "geometry": {
                    "type": "LineString",
                    "coordinates": [[p1.lon, p1.lat], [p2.lon, p2.lat]]
                }
            })
        }
        return JSON.stringify({"type": "FeatureCollection", "features": features})
    }

    function buildColorExpression() {
        var stops = colorStops
        var expr = ["interpolate", ["linear"], ["get", colorBy]]
        for (var i = 0; i < stops.length; i++) {
            expr.push(stops[i][0])
            expr.push(stops[i][1])
        }
        return expr
    }

    function loadTrack() {
        var points = bridge.activity_points(activityIndex)
        if (points.length < 2) return

        var geojson = buildGeoJson(points)
        map.addSource("track", {"type": "geojson", "data": geojson})
        map.addLayer("track-line", {
            "type": "line",
            "source": "track",
            "layout": {"line-join": "round", "line-cap": "round"},
            "paint": {"line-color": "#00ff00", "line-width": 3}
        })
        map.setPaintProperty("track-line", "line-color", buildColorExpression())

        // Fit to track bounds
        var coords = []
        for (var i = 0; i < points.length; i++) {
            coords.push(QtPositioning.coordinate(points[i].lat, points[i].lon))
        }
        map.fitView(coords)
    }

    function updateColorBy() {
        map.setPaintProperty("track-line", "line-color", buildColorExpression())
    }

    Component.onCompleted: loadTrack()

    SilicaFlickable {
        anchors.fill: parent

        PageHeader {
            id: header
            title: "Activity Map"
            description: {
                var summary = bridge.activity_summary(activityIndex)
                var d = new Date(summary.start_time * 1000)
                return d.toLocaleDateString()
            }
        }

        MapboxMap {
            id: map
            anchors.top: header.bottom
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.bottom: colorSelector.top

            center: QtPositioning.coordinate(52.52, 13.405)
            zoomLevel: 12.0
            minimumZoomLevel: 2.0
            maximumZoomLevel: 19.0

            styleUrl: "https://demotiles.maplibre.org/style.json"
            cacheDatabaseDefaultPath: true
        }

        // Color-by selector
        Rectangle {
            id: colorSelector
            anchors.bottom: parent.bottom
            anchors.left: parent.left
            anchors.right: parent.right
            height: Theme.itemSizeLarge
            color: Theme.overlayBackgroundColor

            Row {
                anchors.centerIn: parent
                spacing: Theme.paddingMedium

                Repeater {
                    model: [
                        {"label": "Speed", "key": "speed"},
                        {"label": "HR", "key": "hr"},
                        {"label": "Elev", "key": "elevation"},
                        {"label": "Temp", "key": "temperature"}
                    ]

                    delegate: Rectangle {
                        width: btnLabel.width + Theme.paddingLarge
                        height: Theme.itemSizeSmall
                        radius: Theme.paddingSmall
                        color: colorBy === modelData.key ? Theme.highlightColor : Theme.primaryColor
                        opacity: colorBy === modelData.key ? 1.0 : 0.5

                        Label {
                            id: btnLabel
                            anchors.centerIn: parent
                            text: modelData.label
                            color: Theme.primaryColor
                            font.pixelSize: Theme.fontSizeSmall
                        }

                        MouseArea {
                            anchors.fill: parent
                            onClicked: {
                                colorBy = modelData.key
                                updateColorBy()
                            }
                        }
                    }
                }
            }
        }

        // Legend
        Rectangle {
            anchors.top: header.bottom
            anchors.topMargin: Theme.paddingSmall
            anchors.right: parent.right
            anchors.rightMargin: Theme.paddingSmall
            width: legendColumn.width + Theme.paddingMedium * 2
            height: legendColumn.height + Theme.paddingMedium * 2
            radius: Theme.paddingSmall
            color: Theme.overlayBackgroundColor
            opacity: 0.9

            Column {
                id: legendColumn
                anchors.centerIn: parent
                spacing: 2

                Label {
                    text: formatValue(maxValue) + " " + unitLabel
                    font.pixelSize: Theme.fontSizeExtraSmall
                    color: colorStops[colorStops.length - 1][1]
                    anchors.right: parent.right
                }

                // Color gradient bar
                Rectangle {
                    width: 20
                    height: 80
                    anchors.right: parent.right
                    gradient: Gradient {
                        GradientStop { position: 0.0; color: colorStops[colorStops.length - 1][1] }
                        GradientStop { position: 0.33; color: colorStops[Math.floor(colorStops.length * 0.66)][1] }
                        GradientStop { position: 0.66; color: colorStops[Math.floor(colorStops.length * 0.33)][1] }
                        GradientStop { position: 1.0; color: colorStops[0][1] }
                    }
                }

                Label {
                    text: formatValue(minValue) + " " + unitLabel
                    font.pixelSize: Theme.fontSizeExtraSmall
                    color: colorStops[0][1]
                    anchors.right: parent.right
                }
            }
        }
    }
}
