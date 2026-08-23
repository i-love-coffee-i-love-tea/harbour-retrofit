import QtQuick 2.6
import Sailfish.Silica 1.0

Page {
    id: activityMapPage

    property int activityIndex
    property string colorBy: "speed"
    property var activityPoints: []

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

    function getColorForValue(value) {
        var stops = colorStops
        if (value <= stops[0][0]) return stops[0][1]
        if (value >= stops[stops.length - 1][0]) return stops[stops.length - 1][1]

        for (var i = 0; i < stops.length - 1; i++) {
            if (value >= stops[i][0] && value <= stops[i + 1][0]) {
                var t = (value - stops[i][0]) / (stops[i + 1][0] - stops[i][0])
                return interpolateColor(stops[i][1], stops[i + 1][1], t)
            }
        }
        return stops[0][1]
    }

    function interpolateColor(color1, color2, t) {
        var r1 = parseInt(color1.substr(1, 2), 16)
        var g1 = parseInt(color1.substr(3, 2), 16)
        var b1 = parseInt(color1.substr(5, 2), 16)
        var r2 = parseInt(color2.substr(1, 2), 16)
        var g2 = parseInt(color2.substr(3, 2), 16)
        var b2 = parseInt(color2.substr(5, 2), 16)

        var r = Math.round(r1 + (r2 - r1) * t)
        var g = Math.round(g1 + (g2 - g1) * t)
        var b = Math.round(b1 + (b2 - b1) * t)

        return "#" + ((1 << 24) + (r << 16) + (g << 8) + b).toString(16).slice(1)
    }

    function getPointValue(point) {
        if (colorBy === "speed") return point.speed
        if (colorBy === "hr") return point.hr
        if (colorBy === "elevation") return point.elevation
        if (colorBy === "temperature") return point.temperature
        return 0
    }

    function loadActivity() {
        activityPoints = bridge.activity_points(activityIndex)
        if (activityPoints.length > 0) {
            var coords = []
            for (var i = 0; i < activityPoints.length; i++) {
                coords.push(QtPositioning.coordinate(activityPoints[i].lat, activityPoints[i].lon))
            }
            map.fitToCoordinates(coords)
        }
        trackCanvas.requestPaint()
    }

    Component.onCompleted: loadActivity()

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

        // Map with track overlay
        Item {
            id: mapArea
            anchors.top: header.bottom
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.bottom: colorSelector.top

            MapPageBase {
                id: map
                anchors.fill: parent
                pageTitle: ""
                allowPlacement: false
                showUndo: false

                onMapClicked: {
                    // Could show point details here
                }
            }

            // Track overlay canvas
            Canvas {
                id: trackCanvas
                anchors.fill: parent
                renderStrategy: Canvas.Cooperative

                onPaint: {
                    if (activityPoints.length < 2) return

                    var ctx = getContext("2d")
                    ctx.clearRect(0, 0, width, height)
                    ctx.lineWidth = 4
                    ctx.lineCap = "round"
                    ctx.lineJoin = "round"

                    for (var i = 0; i < activityPoints.length - 1; i++) {
                        var p1 = activityPoints[i]
                        var p2 = activityPoints[i + 1]

                        var pixel1 = map.latLonToPixel(p1.lat, p1.lon)
                        var pixel2 = map.latLonToPixel(p2.lat, p2.lon)

                        var value = getPointValue(p1)
                        ctx.strokeStyle = getColorForValue(value)

                        ctx.beginPath()
                        ctx.moveTo(pixel1.x, pixel1.y)
                        ctx.lineTo(pixel2.x, pixel2.y)
                        ctx.stroke()
                    }
                }

                Connections {
                    target: map
                    function onCenterLatChanged() { trackCanvas.requestPaint() }
                    function onCenterLonChanged() { trackCanvas.requestPaint() }
                    function onZoomLevelChanged() { trackCanvas.requestPaint() }
                }
            }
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
                                trackCanvas.requestPaint()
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
