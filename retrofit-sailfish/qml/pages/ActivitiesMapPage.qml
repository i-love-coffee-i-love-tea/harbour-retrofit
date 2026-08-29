import QtQuick 2.6
import QtPositioning 5.0
import Sailfish.Silica 1.0

Page {
    id: activitiesMapPage

    property var activitySummaries: []
    property var loadedTracks: ({})
    property int selectedActivity: -1
    property bool landscape: width > height
    property string plotMetric: "speed"
    property real scrubPosition: -1
    property var trackColors: ["#cc0000", "#0066cc", "#009933", "#cc6600", "#9900cc", "#009999", "#cc0066", "#666600"]

    function mc(key) {
        if (key === "speed") return { "label": "Speed", "unit": "km/h", "color": "#00cc66", "scale": 3.6 }
        if (key === "hr") return { "label": "HR", "unit": "bpm", "color": "#cc0000", "scale": 1.0 }
        if (key === "elevation") return { "label": "Elev", "unit": "m", "color": "#0066cc", "scale": 1.0 }
        if (key === "temperature") return { "label": "Temp", "unit": "°C", "color": "#cc6600", "scale": 1.0 }
        return { "label": key, "unit": "", "color": "#888888", "scale": 1.0 }
    }

    function loadSummaries() {
        var count = bridge.activity_count
        var summaries = []
        for (var i = 0; i < count; i++) {
            summaries.push(bridge.activity_summary(i))
        }
        activitySummaries = summaries
    }

    function loadTrack(index) {
        if (loadedTracks[index] !== undefined) return
        loadedTracks[index] = bridge.activity_points(index)
        repaintAll()
    }

    function repaintAll() {
        trackCanvasPortrait.requestPaint()
        trackCanvasLandscape.requestPaint()
        plotCanvas.requestPaint()
        plotCanvasLandscape.requestPaint()
    }

    function centerOnActivity(index) {
        loadTrack(index)
        selectedActivity = index
        var points = loadedTracks[index]
        if (!points || points.length === 0) return
        var activeMap = landscape ? mapLandscape : map
        console.log("ACT: landscape=" + landscape + " activeMap=" + activeMap + " map=" + map + " mapLandscape=" + mapLandscape)
        var minLat = 90, maxLat = -90, minLon = 180, maxLon = -180
        for (var i = 0; i < points.length; i++) {
            var p = points[i]
            if (p.lat < minLat) minLat = p.lat
            if (p.lat > maxLat) maxLat = p.lat
            if (p.lon < minLon) minLon = p.lon
            if (p.lon > maxLon) maxLon = p.lon
        }
        activeMap.centerLat = (minLat + maxLat) / 2
        activeMap.centerLon = (minLon + maxLon) / 2
        var latSpan = Math.max(maxLat - minLat, 0.001)
        var lonSpan = Math.max(maxLon - minLon, 0.001)
        var cosLat = Math.cos(activeMap.centerLat * Math.PI / 180)
        if (cosLat < 0.1) cosLat = 0.1
        // Exact zoom where span fills container: z = log2(containerPx * 360 / (span * tileSize))
        var containerW = activeMap.width || 540
        var containerH = activeMap.height || 960
        var zoomW = Math.log(containerW * 360 / (lonSpan * 256 / cosLat)) / Math.LN2
        var zoomH = Math.log(containerH * 360 / (latSpan * 256)) / Math.LN2
        var newZoom = Math.min(18, Math.max(5, Math.floor(Math.min(zoomW, zoomH))))
        console.log("ACT: centerOnActivity " + index + " latSpan=" + latSpan.toFixed(4) + " lonSpan=" + lonSpan.toFixed(4) + " zoomW=" + zoomW.toFixed(1) + " zoomH=" + zoomH.toFixed(1) + " -> zoom=" + newZoom)
        activeMap.zoomLevel = newZoom
        activeMap.updateTiles()
        repaintAll()
    }

    function formatDate(ts) {
        var d = new Date(ts * 1000)
        return d.toLocaleDateString(undefined, {day: '2-digit', month: '2-digit'})
    }

    function formatDistance(m) {
        return (m / 1000).toFixed(1) + " km"
    }

    function getPointMetric(point) {
        if (plotMetric === "speed") return point.speed
        if (plotMetric === "hr") return point.hr
        if (plotMetric === "elevation") return point.elevation
        if (plotMetric === "temperature") return point.temperature
        return 0
    }

    function updateScrub(mouseX, canvasWidth) {
        var pad = 4
        var plotW = canvasWidth - pad * 2
        if (plotW <= 0) return
        scrubPosition = Math.max(0, Math.min(1, (mouseX - pad) / plotW))
        repaintAll()
    }

    function paintTracks(ctx, activeMap) {
        ctx.clearRect(0, 0, ctx.canvas.width, ctx.canvas.height)
        ctx.lineCap = "round"
        ctx.lineJoin = "round"
        for (var idx in loadedTracks) {
            var points = loadedTracks[idx]
            if (!points || points.length < 2) continue
            ctx.strokeStyle = trackColors[parseInt(idx) % trackColors.length]
            ctx.lineWidth = parseInt(idx) === selectedActivity ? 5 : 3
            ctx.globalAlpha = parseInt(idx) === selectedActivity ? 1.0 : 0.4
            ctx.beginPath()
            var px0 = activeMap.latLonToPixel(points[0].lat, points[0].lon)
            ctx.moveTo(px0.x, px0.y)
            for (var i = 1; i < points.length; i++) {
                var px = activeMap.latLonToPixel(points[i].lat, points[i].lon)
                ctx.lineTo(px.x, px.y)
            }
            ctx.stroke()
        }
        ctx.globalAlpha = 1.0

        // Scrub marker on map
        if (scrubPosition >= 0 && selectedActivity >= 0 && loadedTracks[selectedActivity]) {
            var pts = loadedTracks[selectedActivity]
            var si = Math.min(Math.floor(scrubPosition * (pts.length - 1)), pts.length - 1)
            var sp = pts[si]
            var spx = activeMap.latLonToPixel(sp.lat, sp.lon)
            ctx.beginPath()
            ctx.arc(spx.x, spx.y, 10, 0, Math.PI * 2)
            ctx.fillStyle = "#ffffff"
            ctx.globalAlpha = 0.8
            ctx.fill()
            ctx.strokeStyle = trackColors[selectedActivity % trackColors.length]
            ctx.lineWidth = 3
            ctx.globalAlpha = 1.0
            ctx.stroke()
        }
    }

    function paintPlot(ctx) {
        var w = ctx.canvas.width
        var h = ctx.canvas.height
        ctx.clearRect(0, 0, w, h)
        if (selectedActivity < 0 || !loadedTracks[selectedActivity]) return
        var points = loadedTracks[selectedActivity]
        if (points.length < 2) return
        var config = mc(plotMetric)
        var values = []
        for (var i = 0; i < points.length; i++) {
            values.push(getPointMetric(points[i]) * config.scale)
        }
        var minVal = values[0], maxVal = values[0], sum = 0
        for (var j = 0; j < values.length; j++) {
            if (values[j] < minVal) minVal = values[j]
            if (values[j] > maxVal) maxVal = values[j]
            sum += values[j]
        }
        var avgVal = sum / values.length
        var range = maxVal - minVal
        if (range < 1) range = 1
        var pad = 4
        var plotW = w - pad * 2
        var plotH = h - pad * 2
        ctx.fillStyle = config.color
        ctx.globalAlpha = 0.2
        ctx.beginPath()
        ctx.moveTo(pad, h - pad)
        for (var k = 0; k < values.length; k++) {
            ctx.lineTo(pad + (k / (values.length - 1)) * plotW, h - pad - ((values[k] - minVal) / range) * plotH)
        }
        ctx.lineTo(pad + plotW, h - pad)
        ctx.closePath()
        ctx.fill()
        ctx.globalAlpha = 1.0
        ctx.strokeStyle = config.color
        ctx.lineWidth = 2
        ctx.beginPath()
        for (var l = 0; l < values.length; l++) {
            var px = pad + (l / (values.length - 1)) * plotW
            var py = h - pad - ((values[l] - minVal) / range) * plotH
            if (l === 0) ctx.moveTo(px, py)
            else ctx.lineTo(px, py)
        }
        ctx.stroke()
        // Labels
        ctx.fillStyle = "#ffffff"
        ctx.font = "bold 20px sans-serif"
        ctx.textAlign = "right"
        ctx.fillText("max " + maxVal.toFixed(1) + " " + config.unit, pad + plotW - 2, pad + 20)
        ctx.fillText("avg " + avgVal.toFixed(1) + " " + config.unit, pad + plotW - 2, pad + (h - pad * 2) / 2)
        ctx.fillText("min " + minVal.toFixed(1) + " " + config.unit, pad + plotW - 2, h - pad - 2)

        // Scrub line
        if (scrubPosition >= 0) {
            var sx = pad + scrubPosition * plotW
            var si = Math.min(Math.floor(scrubPosition * (values.length - 1)), values.length - 1)
            var sv = values[si]
            var sy = h - pad - ((sv - minVal) / range) * plotH

            ctx.strokeStyle = "#ffffff"
            ctx.globalAlpha = 0.7
            ctx.lineWidth = 1
            ctx.beginPath()
            ctx.moveTo(sx, pad)
            ctx.lineTo(sx, h - pad)
            ctx.stroke()

            ctx.beginPath()
            ctx.arc(sx, sy, 5, 0, Math.PI * 2)
            ctx.fillStyle = "#ffffff"
            ctx.globalAlpha = 0.9
            ctx.fill()

            ctx.globalAlpha = 1.0
            ctx.fillStyle = "#ffffff"
            ctx.font = "bold 18px sans-serif"
            ctx.textAlign = "left"
            ctx.fillText(sv.toFixed(1) + " " + config.unit, sx + 8, pad + 18)
        }
    }

    Component.onCompleted: {
        bridge.flush_activities()
        loadSummaries()
        if (bridge.is_loading_activities()) {
            pollTimer.start()
        } else if (activitySummaries.length === 0) {
            bridge.load_activities()
            pollTimer.start()
        }
    }

    Timer {
        id: pollTimer
        interval: 200
        repeat: true
        onTriggered: {
            if (bridge.flush_activities()) {
                loadSummaries()
            }
            if (!bridge.is_loading_activities()) {
                pollTimer.stop()
            }
        }
    }

    Connections {
        target: bridge
        onData_changed: loadSummaries()
    }

    PageHeader {
        id: header
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        title: "Activities"
        description: activitySummaries.length + " activities"
        z: 1
    }

    // Portrait
    Column {
        anchors.top: header.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        visible: !landscape

        Item {
            width: parent.width
            height: parent.height * 0.50

            MapPageBase {
                id: map
                anchors.fill: parent
                pageTitle: ""
            }

            Canvas {
                id: trackCanvasPortrait
                anchors.fill: parent
                renderStrategy: Canvas.Cooperative
                z: 2
                onPaint: {
                    if (Object.keys(loadedTracks).length === 0) return
                    paintTracks(getContext("2d"), map)
                }
                Connections {
                    target: map
                    onCenterLatChanged: trackCanvasPortrait.requestPaint()
                    onCenterLonChanged: trackCanvasPortrait.requestPaint()
                    onZoomLevelChanged: trackCanvasPortrait.requestPaint()
                }
            }
        }

        Item {
            width: parent.width
            height: parent.height * 0.15

            Canvas {
                id: plotCanvas
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.top: metricRow.bottom
                anchors.bottom: parent.bottom
                renderStrategy: Canvas.Cooperative
                onPaint: paintPlot(getContext("2d"))
            }

            MouseArea {
                anchors.fill: plotCanvas
                preventStealing: true
                onPressed: updateScrub(mouse.x, plotCanvas.width)
                onPositionChanged: updateScrub(mouse.x, plotCanvas.width)
            }

            Row {
                id: metricRow
                anchors.left: parent.left
                anchors.leftMargin: Theme.horizontalPageMargin
                anchors.right: parent.right
                anchors.top: parent.top
                spacing: Theme.paddingSmall

                Repeater {
                    model: ["speed", "hr", "elevation", "temperature"]
                    delegate: Rectangle {
                        width: metricLabel.width + Theme.paddingMedium
                        height: metricLabel.height + Theme.paddingSmall
                        radius: Theme.paddingSmall / 2
                        color: plotMetric === modelData ? mc(modelData).color : "transparent"
                        opacity: plotMetric === modelData ? 1.0 : 0.5
                        Label {
                            id: metricLabel
                            anchors.centerIn: parent
                            text: mc(modelData).label
                            color: plotMetric === modelData ? "#ffffff" : mc(modelData).color
                            font.pixelSize: Theme.fontSizeExtraSmall
                        }
                        MouseArea {
                            anchors.fill: parent
                            onClicked: {
                                plotMetric = modelData
                                plotCanvas.requestPaint()
                            }
                        }
                    }
                }
            }
        }

        Item {
            width: parent.width
            height: parent.height * 0.35

            ListView {
                anchors.fill: parent
                clip: true
                model: activitySummaries
                delegate: BackgroundItem {
                    width: parent.width
                    highlighted: index === selectedActivity
                    onClicked: centerOnActivity(index)
                    Row {
                        anchors.left: parent.left
                        anchors.leftMargin: Theme.horizontalPageMargin
                        anchors.verticalCenter: parent.verticalCenter
                        spacing: Theme.paddingMedium
                        Rectangle {
                            width: 12; height: 12; radius: 6
                            color: trackColors[index % trackColors.length]
                            anchors.verticalCenter: parent.verticalCenter
                        }
                        Label {
                            text: formatDate(modelData.start_time) + "  " + formatDistance(modelData.distance_m)
                            color: highlighted ? Theme.highlightColor : Theme.primaryColor
                            font.pixelSize: Theme.fontSizeMedium
                            anchors.verticalCenter: parent.verticalCenter
                        }
                    }
                }
            }
        }
    }

    // Landscape
    Row {
        anchors.top: header.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        visible: landscape

        Column {
            width: parent.width * 0.30
            height: parent.height

            ListView {
                width: parent.width
                height: parent.height
                clip: true
                model: activitySummaries
                delegate: BackgroundItem {
                    width: parent.width
                    height: Theme.itemSizeSmall
                    highlighted: index === selectedActivity
                    onClicked: centerOnActivity(index)
                    Row {
                        anchors.left: parent.left
                        anchors.leftMargin: Theme.horizontalPageMargin
                        anchors.right: parent.right
                        anchors.rightMargin: Theme.paddingSmall
                        anchors.verticalCenter: parent.verticalCenter
                        spacing: Theme.paddingSmall
                        Rectangle {
                            width: 10; height: 10; radius: 5
                            color: trackColors[index % trackColors.length]
                            anchors.verticalCenter: parent.verticalCenter
                        }
                        Label {
                            text: formatDate(modelData.start_time) + " " + formatDistance(modelData.distance_m)
                            color: highlighted ? Theme.highlightColor : Theme.primaryColor
                            font.pixelSize: Theme.fontSizeSmall
                            truncationMode: TruncationMode.Fade
                            anchors.verticalCenter: parent.verticalCenter
                        }
                    }
                }
            }
        }

        Column {
            width: parent.width * 0.70
            height: parent.height

            Item {
                width: parent.width
                height: parent.height * 0.70

                MapPageBase {
                    id: mapLandscape
                    anchors.fill: parent
                    pageTitle: ""
                }

                Canvas {
                    id: trackCanvasLandscape
                    anchors.fill: parent
                    renderStrategy: Canvas.Cooperative
                    z: 2
                    onPaint: {
                        if (Object.keys(loadedTracks).length === 0) return
                        paintTracks(getContext("2d"), mapLandscape)
                    }
                    Connections {
                        target: mapLandscape
                        onCenterLatChanged: trackCanvasLandscape.requestPaint()
                        onCenterLonChanged: trackCanvasLandscape.requestPaint()
                        onZoomLevelChanged: trackCanvasLandscape.requestPaint()
                    }
                }
            }

            Item {
                width: parent.width
                height: parent.height * 0.30

                Canvas {
                    id: plotCanvasLandscape
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.top: metricRowLandscape.bottom
                    anchors.bottom: parent.bottom
                    renderStrategy: Canvas.Cooperative
                    onPaint: paintPlot(getContext("2d"))
                }

                MouseArea {
                    anchors.fill: plotCanvasLandscape
                    preventStealing: true
                    onPressed: updateScrub(mouse.x, plotCanvasLandscape.width)
                    onPositionChanged: updateScrub(mouse.x, plotCanvasLandscape.width)
                }

                Row {
                    id: metricRowLandscape
                    anchors.left: parent.left
                    anchors.leftMargin: Theme.horizontalPageMargin
                    anchors.right: parent.right
                    anchors.top: parent.top
                    spacing: Theme.paddingSmall

                    Repeater {
                        model: ["speed", "hr", "elevation", "temperature"]
                        delegate: Rectangle {
                            width: metricLabelL.width + Theme.paddingMedium
                            height: metricLabelL.height + Theme.paddingSmall
                            radius: Theme.paddingSmall / 2
                            color: plotMetric === modelData ? mc(modelData).color : "transparent"
                            opacity: plotMetric === modelData ? 1.0 : 0.5
                            Label {
                                id: metricLabelL
                                anchors.centerIn: parent
                                text: mc(modelData).label
                                color: plotMetric === modelData ? "#ffffff" : mc(modelData).color
                                font.pixelSize: Theme.fontSizeExtraSmall
                            }
                            MouseArea {
                                anchors.fill: parent
                                onClicked: {
                                    plotMetric = modelData
                                    plotCanvasLandscape.requestPaint()
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
