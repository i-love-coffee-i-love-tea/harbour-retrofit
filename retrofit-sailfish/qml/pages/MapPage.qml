import QtQuick 2.6
import QtPositioning 5.0
import Sailfish.Silica 1.0

Page {
    id: mapPage

    property string mode: "activities"  // "activities", "locations", "courses"
    property bool isActivities: mode === "activities"
    property bool isLocations: mode === "locations"
    property bool isCourses: mode === "courses"

    // Activities data
    property var activitySummaries: []
    property var loadedTracks: ({})
    property var loadedEvents: ({})
    property int selectedActivity: -1
    property string plotMetric: "speed"
    property real scrubPosition: -1
    property bool showEvents: false
    property var trackColors: ["#cc0000", "#0066cc", "#009933", "#cc6600", "#9900cc", "#009999", "#cc0066", "#666600"]
    property var metricDefs: []
    property var filteredMetricDefs: metricDefs

    // Locations data
    property var locationCoords: []
    property real initialLat: 0
    property real initialLon: 0

    // Courses data
    property var courseList: []

    property bool landscape: width > height

    function mc(key) {
        if (key === "speed") return { "label": "Speed", "unit": "km/h", "color": "#00cc66", "displayScale": 3.6 }
        if (key === "hr") return { "label": "HR", "unit": "bpm", "color": "#cc0000", "displayScale": 1.0 }
        if (key === "elevation") return { "label": "Elev", "unit": "m", "color": "#0066cc", "displayScale": 1.0 }
        if (key === "temperature") return { "label": "Temp", "unit": "\u00b0C", "color": "#cc6600", "displayScale": 1.0 }
        if (key === "cadence") return { "label": "Cadence", "unit": "spm", "color": "#9900cc", "displayScale": 1.0 }
        if (key === "power") return { "label": "Power", "unit": "W", "color": "#ff6600", "displayScale": 1.0 }
        return { "label": key, "unit": "", "color": "#888888", "displayScale": 1.0 }
    }

    function metricConfig(key) {
        return mc(key)
    }

    function updateFilteredMetrics(points) {
        if (!points || points.length === 0) {
            filteredMetricDefs = metricDefs
            return
        }
        // Check which metric keys have non-zero data in the track
        var available = {}
        for (var i = 0; i < points.length; i++) {
            var p = points[i]
            for (var j = 0; j < metricDefs.length; j++) {
                var key = metricDefs[j].key
                if (!available[key] && p[key] !== undefined && p[key] !== 0) {
                    available[key] = true
                }
            }
        }
        var filtered = []
        for (var k = 0; k < metricDefs.length; k++) {
            if (available[metricDefs[k].key]) {
                filtered.push(metricDefs[k])
            }
        }
        filteredMetricDefs = filtered
    }

    property int _pendingExportIndex: -1
    property string _pendingExportFormat: ""
    property string _pendingExportFilename: ""

    function openExport(activityIndex, format, filename) {
        _pendingExportIndex = activityIndex
        _pendingExportFormat = format
        _pendingExportFilename = filename
        exportTimer.start()
    }

    Timer {
        id: exportTimer
        interval: 1
        onTriggered: {
            pageStack.push(Qt.resolvedUrl("ExportPage.qml"), {
                "activityIndex": _pendingExportIndex,
                "exportFormat": _pendingExportFormat,
                "defaultFilename": _pendingExportFilename
            })
        }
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
        if (loadedTracks[index] !== undefined && loadedEvents[index] !== undefined) return
        loadedTracks[index] = bridge.activity_points(index)
        loadedEvents[index] = bridge.activity_events(index)
        console.log("Loaded " + loadedEvents[index].length + " events for activity " + index)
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
        updateFilteredMetrics(points)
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

    function loadCourses() {
        var count = bridge.courses_count
        var list = []
        for (var i = 0; i < count; i++) {
            list.push(bridge.course_details(i))
        }
        courseList = list
    }

    function centerOnLocation(lat, lon) {
        var activeMap = landscape ? mapLandscape : map
        activeMap.centerLat = lat
        activeMap.centerLon = lon
        activeMap.zoomLevel = Math.max(activeMap.zoomLevel, 12)
        activeMap.updateTiles()
    }

    function centerOnCourse(index) {
        var details = courseList[index]
        if (!details || !details.points || details.points.length === 0) return
        var pts = details.points
        var activeMap = landscape ? mapLandscape : map
        var minLat = 90, maxLat = -90, minLon = 180, maxLon = -180
        for (var i = 0; i < pts.length; i++) {
            if (pts[i].lat < minLat) minLat = pts[i].lat
            if (pts[i].lat > maxLat) maxLat = pts[i].lat
            if (pts[i].lon < minLon) minLon = pts[i].lon
            if (pts[i].lon > maxLon) maxLon = pts[i].lon
        }
        activeMap.centerLat = (minLat + maxLat) / 2
        activeMap.centerLon = (minLon + maxLon) / 2
        var latSpan = Math.max(maxLat - minLat, 0.001)
        var lonSpan = Math.max(maxLon - minLon, 0.001)
        var cosLat = Math.cos(activeMap.centerLat * Math.PI / 180)
        if (cosLat < 0.1) cosLat = 0.1
        var containerW = activeMap.width || 540
        var containerH = activeMap.height || 960
        var zoomW = Math.log(containerW * 360 / (lonSpan * 256 / cosLat)) / Math.LN2
        var zoomH = Math.log(containerH * 360 / (latSpan * 256)) / Math.LN2
        activeMap.zoomLevel = Math.min(18, Math.max(5, Math.floor(Math.min(zoomW, zoomH))))
        activeMap.updateTiles()
        markersCanvasPortrait.requestPaint()
        markersCanvasLandscape.requestPaint()
    }

    function paintLocationMarkers(ctx, activeMap) {
        ctx.clearRect(0, 0, ctx.canvas.width, ctx.canvas.height)
        for (var i = 0; i < locationCoords.length; i++) {
            var loc = locationCoords[i]
            if (Math.abs(loc.lat) < 5 && Math.abs(loc.lon) < 5) continue
            var pixel = activeMap.latLonToPixel(loc.lat, loc.lon)
            ctx.beginPath()
            ctx.arc(pixel.x, pixel.y, 8, 0, Math.PI * 2)
            ctx.fillStyle = "#cc0000"
            ctx.fill()
            ctx.strokeStyle = "#ffffff"
            ctx.lineWidth = 2
            ctx.stroke()
            ctx.fillStyle = "#ffffff"
            ctx.font = "bold 11px sans-serif"
            ctx.textAlign = "center"
            ctx.fillText(loc.name, pixel.x, pixel.y + 20)
        }
    }

    function paintCourseTracks(ctx, activeMap) {
        ctx.clearRect(0, 0, ctx.canvas.width, ctx.canvas.height)
        var colors = ["#0066cc", "#cc0000", "#009933", "#cc6600", "#9900cc"]
        for (var c = 0; c < courseList.length; c++) {
            var pts = courseList[c].points
            if (!pts || pts.length < 2) continue
            ctx.beginPath()
            var first = activeMap.latLonToPixel(pts[0].lat, pts[0].lon)
            ctx.moveTo(first.x, first.y)
            for (var j = 1; j < pts.length; j++) {
                var pixel = activeMap.latLonToPixel(pts[j].lat, pts[j].lon)
                ctx.lineTo(pixel.x, pixel.y)
            }
            ctx.strokeStyle = colors[c % colors.length]
            ctx.lineWidth = 3
            ctx.stroke()
        }
    }

    function findNearestLocation(lat, lon) {
        var threshold = 0.005
        var bestIdx = -1
        var bestDist = threshold
        for (var i = 0; i < locationCoords.length; i++) {
            var c = locationCoords[i]
            var dlat = Math.abs(c.lat - lat)
            var dlon = Math.abs(c.lon - lon)
            var dist = Math.sqrt(dlat * dlat + dlon * dlon)
            if (dist < bestDist) {
                bestDist = dist
                bestIdx = i
            }
        }
        return bestIdx
    }

    function getPointMetric(point) {
        return point[plotMetric] || 0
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
        var config = metricConfig(plotMetric)
        var scale = config.displayScale || 1.0
        var values = []
        for (var i = 0; i < points.length; i++) {
            values.push(getPointMetric(points[i]) * scale)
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

        // Event markers
        if (showEvents && loadedEvents[selectedActivity]) {
            var events = loadedEvents[selectedActivity]
            var firstTs = points[0].timestamp || 0
            var lastTs = points[points.length - 1].timestamp || 1
            var tsRange = lastTs - firstTs
            if (tsRange > 0) {
                for (var ei = 0; ei < events.length; ei++) {
                    var evt = events[ei]
                    var ex = pad + ((evt.timestamp - firstTs) / tsRange) * plotW
                    if (ex >= pad && ex <= pad + plotW) {
                        // Vertical line
                        ctx.strokeStyle = "#ffcc00"
                        ctx.globalAlpha = 0.4
                        ctx.lineWidth = 1
                        ctx.beginPath()
                        ctx.moveTo(ex, pad)
                        ctx.lineTo(ex, h - pad)
                        ctx.stroke()
                        ctx.globalAlpha = 1.0
                        var iconY = pad + 2
                        var iconSize = 14
                        if (evt.eventType === 0 && evt.eventAction === 0) {
                            // Timer start — right arrow (play)
                            ctx.fillStyle = "#00ff00"
                            ctx.beginPath()
                            ctx.moveTo(ex - iconSize / 2, iconY)
                            ctx.lineTo(ex + iconSize / 2, iconY + iconSize / 2)
                            ctx.lineTo(ex - iconSize / 2, iconY + iconSize)
                            ctx.closePath()
                            ctx.fill()
                        } else if (evt.eventType === 0 && evt.eventAction === 1) {
                            // Timer stop — square
                            ctx.fillStyle = "#ff0000"
                            ctx.fillRect(ex - iconSize / 2, iconY, iconSize, iconSize)
                        } else {
                            // Other events — yellow triangle
                            ctx.fillStyle = "#ffcc00"
                            ctx.beginPath()
                            ctx.moveTo(ex, iconY)
                            ctx.lineTo(ex - 6, iconY + 14)
                            ctx.lineTo(ex + 6, iconY + 14)
                            ctx.closePath()
                            ctx.fill()
                        }
                    }
                }
            }
        }
    }

    Component.onCompleted: {
        if (isActivities) {
            metricDefs = bridge.metric_registry()
            bridge.flush_activities()
            loadSummaries()
            if (bridge.is_loading_activities()) {
                pollTimer.start()
            } else if (activitySummaries.length === 0) {
                bridge.load_activities()
                pollTimer.start()
            } else if (selectedActivity < 0) {
                centerOnActivity(0)
            }
        } else if (isLocations) {
            locationCoords = bridge.all_location_coords()
            if (initialLat !== 0 || initialLon !== 0) {
                centerOnLocation(initialLat, initialLon)
            }
        } else if (isCourses) {
            loadCourses()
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
                if (activitySummaries.length > 0 && selectedActivity < 0) {
                    centerOnActivity(0)
                }
            }
        }
    }

    Connections {
        target: bridge
        onData_changed: loadSummaries()
        onError_occurred: console.log("RetroFIT: " + message)
    }

    SilicaFlickable {
        id: headerFlickable
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        height: header.height
        contentHeight: header.height
        clip: false
        z: 10

        PullDownMenu {
            MenuItem {
                text: "Add Location"
                visible: isLocations
                onClicked: pageStack.push(Qt.resolvedUrl("NewLocationPage.qml"))
            }
            MenuItem {
                text: "New Course"
                visible: isCourses
                onClicked: pageStack.push(Qt.resolvedUrl("NewCoursePage.qml"))
            }
        }

        PageHeader {
            id: header
            anchors.top: parent.top
            anchors.left: parent.left
            anchors.right: parent.right
            title: isActivities ? "Activities" : isLocations ? "Locations" : "Courses"
            description: isActivities ? (activitySummaries.length + " activities")
                        : isLocations ? (locationCoords.length + " locations" + (bridge.locations_dirty ? " (unsaved)" : ""))
                        : (courseList.length + " courses")
        }
    }

    // Portrait
    Column {
        anchors.top: headerFlickable.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        visible: !landscape

        Item {
            width: parent.width
            height: parent.height * (isActivities ? 0.50 : 0.65)

            MapPageBase {
                id: map
                anchors.fill: parent
                pageTitle: ""
                onMapClicked: {
                    if (isLocations) {
                        var idx = findNearestLocation(lat, lon)
                        if (idx >= 0) {
                            var details = bridge.location_details(idx)
                            pageStack.push(Qt.resolvedUrl("LocationDetailPage.qml"), {
                                locationIndex: idx,
                                locationName: details.name || "",
                                locationLat: details.lat || 0,
                                locationLon: details.lon || 0,
                                locationElevation: details.elevation || 0
                            })
                        }
                    }
                }
            }

            Canvas {
                id: trackCanvasPortrait
                anchors.fill: parent
                renderStrategy: Canvas.Cooperative
                z: 2
                onPaint: {
                    if (isActivities) {
                        if (Object.keys(loadedTracks).length === 0) return
                        paintTracks(getContext("2d"), map)
                    } else if (isLocations) {
                        paintLocationMarkers(getContext("2d"), map)
                    } else if (isCourses) {
                        paintCourseTracks(getContext("2d"), map)
                    }
                }
                Connections {
                    target: map
                    onCenterLatChanged: trackCanvasPortrait.requestPaint()
                    onCenterLonChanged: trackCanvasPortrait.requestPaint()
                    onZoomLevelChanged: trackCanvasPortrait.requestPaint()
                }
            }

            // Events toggle overlay on map (activities only)
            Rectangle {
                id: eventTogglePortrait
                visible: isActivities
                anchors.top: parent.top
                anchors.topMargin: Theme.paddingSmall
                anchors.right: parent.right
                anchors.rightMargin: Theme.paddingSmall
                width: Theme.itemSizeSmall
                height: Theme.itemSizeSmall
                radius: Theme.paddingSmall
                color: showEvents ? Theme.highlightColor : Theme.overlayBackgroundColor
                opacity: showEvents ? 1.0 : 0.7
                z: 3

                Label {
                    anchors.centerIn: parent
                    text: "EVT"
                    font.pixelSize: Theme.fontSizeTiny
                    font.bold: true
                    color: showEvents ? "#ffffff" : Theme.primaryColor
                }

                MouseArea {
                    anchors.fill: parent
                    onClicked: {
                        showEvents = !showEvents
                        plotCanvas.requestPaint()
                    }
                }
            }
        }

        Item {
            width: parent.width
            height: parent.height * 0.15
            visible: isActivities

            Canvas {
                id: plotCanvas
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.top: metricRow.bottom
                anchors.bottom: parent.bottom
                renderStrategy: Canvas.Cooperative
                onPaint: paintPlot(getContext("2d"))
            }

            MetricSelector {
                id: metricRow
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.top: parent.top
                z: 10
                metricDefs: filteredMetricDefs
                selectedMetric: plotMetric
                hasSelection: selectedActivity >= 0
                onSelectedMetricChanged: {
                    plotMetric = selectedMetric
                    plotCanvas.requestPaint()
                }
            }

            MouseArea {
                anchors.fill: plotCanvas
                preventStealing: true
                onPressed: {
                    updateScrub(mouse.x, plotCanvas.width)
                    longPressTimer.start()
                }
                onPositionChanged: {
                    updateScrub(mouse.x, plotCanvas.width)
                    longPressTimer.stop()
                }
                onReleased: longPressTimer.stop()
                onCanceled: longPressTimer.stop()
            }

            Timer {
                id: longPressTimer
                interval: 500
                onTriggered: {
                    if (selectedActivity >= 0 && loadedTracks[selectedActivity]) {
                        var pts = loadedTracks[selectedActivity]
                        if (pts.length > 0 && scrubPosition >= 0) {
                            var idx = Math.min(Math.floor(scrubPosition * (pts.length - 1)), pts.length - 1)
                            var pt = pts[idx]
                            map.centerLat = pt.lat
                            map.centerLon = pt.lon
                            map.zoomLevel = Math.min(18, map.zoomLevel + 3)
                            map.updateTiles()
                            repaintAll()
                        }
                    }
                }
            }
        }

        Item {
            width: parent.width
            height: parent.height * (isActivities ? 0.35 : 0.35)

            // Activities list
            ListView {
                anchors.fill: parent
                clip: true
                model: activitySummaries
                visible: isActivities
                delegate: ListItem {
                    width: parent.width
                    highlighted: index === selectedActivity
                    onClicked: centerOnActivity(index)
                    menu: ContextMenu {
                        MenuItem {
                            text: "Export GPX"
                            onClicked: openExport(index, "gpx", String(modelData.filename).replace(".FIT", ".gpx"))
                        }
                        MenuItem {
                            text: "Export CSV"
                            onClicked: openExport(index, "csv", String(modelData.filename).replace(".FIT", ".csv"))
                        }
                        MenuItem {
                            text: "Export as Course"
                            onClicked: openExport(index, "course", String(modelData.filename).replace(".FIT", "_course.FIT"))
                        }
                    }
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
                            color: parent.parent.highlighted ? Theme.highlightColor : Theme.primaryColor
                            font.pixelSize: Theme.fontSizeMedium
                            anchors.verticalCenter: parent.verticalCenter
                        }
                    }
                }
            }

            // Locations list
            ListView {
                anchors.fill: parent
                clip: true
                model: locationCoords
                visible: isLocations
                delegate: ListItem {
                    width: parent.width
                    onClicked: centerOnLocation(modelData.lat, modelData.lon)
                    menu: ContextMenu {
                        MenuItem {
                            text: "Copy Coordinates"
                            onClicked: {
                                var coord = modelData.lat.toFixed(6) + ", " + modelData.lon.toFixed(6)
                                Clipboard.text = coord
                            }
                        }
                    }
                    Label {
                        anchors.left: parent.left
                        anchors.leftMargin: Theme.horizontalPageMargin
                        anchors.verticalCenter: parent.verticalCenter
                        text: modelData.name
                        color: highlighted ? Theme.highlightColor : Theme.primaryColor
                        font.pixelSize: Theme.fontSizeMedium
                    }
                }
            }

            // Courses list
            ListView {
                anchors.fill: parent
                clip: true
                model: courseList
                visible: isCourses
                delegate: BackgroundItem {
                    width: parent.width
                    onClicked: centerOnCourse(index)
                    Label {
                        anchors.left: parent.left
                        anchors.leftMargin: Theme.horizontalPageMargin
                        anchors.verticalCenter: parent.verticalCenter
                        text: modelData.name || "Course " + (index + 1)
                        color: highlighted ? Theme.highlightColor : Theme.primaryColor
                        font.pixelSize: Theme.fontSizeMedium
                    }
                }
            }
        }
    }

    // Landscape
    Row {
        anchors.top: headerFlickable.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        visible: landscape

        Column {
            width: parent.width * (isActivities ? 0.30 : 0.35)
            height: parent.height

            // Activities list (landscape)
            ListView {
                width: parent.width
                height: parent.height
                clip: true
                model: activitySummaries
                visible: isActivities
                delegate: ListItem {
                    width: parent.width
                    height: Theme.itemSizeSmall
                    highlighted: index === selectedActivity
                    onClicked: centerOnActivity(index)
                    menu: ContextMenu {
                        MenuItem {
                            text: "Export GPX"
                            onClicked: {
                                var path = "/home/defaultuser/Documents/" + modelData.filename.replace(".FIT", ".gpx")
                                bridge.export_activity_gpx(index, path)
                            }
                        }
                    }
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
                            color: parent.parent.highlighted ? Theme.highlightColor : Theme.primaryColor
                            font.pixelSize: Theme.fontSizeSmall
                            truncationMode: TruncationMode.Fade
                            anchors.verticalCenter: parent.verticalCenter
                        }
                    }
                }
            }

            // Locations list (landscape)
            ListView {
                width: parent.width
                height: parent.height
                clip: true
                model: locationCoords
                visible: isLocations
                delegate: ListItem {
                    width: parent.width
                    height: Theme.itemSizeSmall
                    onClicked: centerOnLocation(modelData.lat, modelData.lon)
                    menu: ContextMenu {
                        MenuItem {
                            text: "Copy Coordinates"
                            onClicked: {
                                var coord = modelData.lat.toFixed(6) + ", " + modelData.lon.toFixed(6)
                                Clipboard.text = coord
                            }
                        }
                    }
                    Label {
                        anchors.left: parent.left
                        anchors.leftMargin: Theme.horizontalPageMargin
                        anchors.right: parent.right
                        anchors.rightMargin: Theme.paddingSmall
                        anchors.verticalCenter: parent.verticalCenter
                        text: modelData.name
                        color: highlighted ? Theme.highlightColor : Theme.primaryColor
                        font.pixelSize: Theme.fontSizeSmall
                        truncationMode: TruncationMode.Fade
                    }
                }
            }

            // Courses list (landscape)
            ListView {
                width: parent.width
                height: parent.height
                clip: true
                model: courseList
                visible: isCourses
                delegate: BackgroundItem {
                    width: parent.width
                    height: Theme.itemSizeSmall
                    onClicked: centerOnCourse(index)
                    Label {
                        anchors.left: parent.left
                        anchors.leftMargin: Theme.horizontalPageMargin
                        anchors.right: parent.right
                        anchors.rightMargin: Theme.paddingSmall
                        anchors.verticalCenter: parent.verticalCenter
                        text: modelData.name || "Course " + (index + 1)
                        color: highlighted ? Theme.highlightColor : Theme.primaryColor
                        font.pixelSize: Theme.fontSizeSmall
                        truncationMode: TruncationMode.Fade
                    }
                }
            }
        }

        Column {
            width: parent.width * (isActivities ? 0.70 : 0.65)
            height: parent.height

            Item {
                width: parent.width
                height: isActivities ? parent.height * 0.70 : parent.height

                MapPageBase {
                    id: mapLandscape
                    anchors.fill: parent
                    pageTitle: ""
                    onMapClicked: {
                        if (isLocations) {
                            var idx = findNearestLocation(lat, lon)
                            if (idx >= 0) {
                                var details = bridge.location_details(idx)
                                pageStack.push(Qt.resolvedUrl("LocationDetailPage.qml"), {
                                    locationIndex: idx,
                                    locationName: details.name || "",
                                    locationLat: details.lat || 0,
                                    locationLon: details.lon || 0,
                                    locationElevation: details.elevation || 0
                                })
                            }
                        }
                    }
                }

                Canvas {
                    id: trackCanvasLandscape
                    anchors.fill: parent
                    renderStrategy: Canvas.Cooperative
                    z: 2
                    onPaint: {
                        if (isActivities) {
                            if (Object.keys(loadedTracks).length === 0) return
                            paintTracks(getContext("2d"), mapLandscape)
                        } else if (isLocations) {
                            paintLocationMarkers(getContext("2d"), mapLandscape)
                        } else if (isCourses) {
                            paintCourseTracks(getContext("2d"), mapLandscape)
                        }
                    }
                    Connections {
                        target: mapLandscape
                        onCenterLatChanged: trackCanvasLandscape.requestPaint()
                        onCenterLonChanged: trackCanvasLandscape.requestPaint()
                        onZoomLevelChanged: trackCanvasLandscape.requestPaint()
                    }
                }

                // Events toggle overlay on landscape map (activities only)
                Rectangle {
                    visible: isActivities
                    anchors.top: parent.top
                    anchors.topMargin: Theme.paddingSmall
                    anchors.right: parent.right
                    anchors.rightMargin: Theme.paddingSmall
                    width: Theme.itemSizeSmall
                    height: Theme.itemSizeSmall
                    radius: Theme.paddingSmall
                    color: showEvents ? Theme.highlightColor : Theme.overlayBackgroundColor
                    opacity: showEvents ? 1.0 : 0.7
                    z: 3

                    Label {
                        anchors.centerIn: parent
                        text: "EVT"
                        font.pixelSize: Theme.fontSizeTiny
                        font.bold: true
                        color: showEvents ? "#ffffff" : Theme.primaryColor
                    }

                    MouseArea {
                        anchors.fill: parent
                        onClicked: {
                            showEvents = !showEvents
                            plotCanvasLandscape.requestPaint()
                        }
                    }
                }
            }

            // Plot area (landscape, activities only)
            Item {
                width: parent.width
                height: parent.height * 0.30
                visible: isActivities

                Canvas {
                    id: plotCanvasLandscape
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.top: metricRowLandscape.bottom
                    anchors.bottom: parent.bottom
                    renderStrategy: Canvas.Cooperative
                    onPaint: paintPlot(getContext("2d"))
                }

                MetricSelector {
                    id: metricRowLandscape
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.top: parent.top
                    z: 10
                    metricDefs: filteredMetricDefs
                    selectedMetric: plotMetric
                    hasSelection: selectedActivity >= 0
                    onSelectedMetricChanged: {
                        plotMetric = selectedMetric
                        plotCanvasLandscape.requestPaint()
                    }
                }

                MouseArea {
                    anchors.fill: plotCanvasLandscape
                    preventStealing: true
                    onPressed: {
                        updateScrub(mouse.x, plotCanvasLandscape.width)
                        longPressTimerLandscape.start()
                    }
                    onPositionChanged: {
                        updateScrub(mouse.x, plotCanvasLandscape.width)
                        longPressTimerLandscape.stop()
                    }
                    onReleased: longPressTimerLandscape.stop()
                    onCanceled: longPressTimerLandscape.stop()
                }

                Timer {
                    id: longPressTimerLandscape
                    interval: 500
                    onTriggered: {
                        if (selectedActivity >= 0 && loadedTracks[selectedActivity]) {
                            var pts = loadedTracks[selectedActivity]
                            if (pts.length > 0 && scrubPosition >= 0) {
                                var idx = Math.min(Math.floor(scrubPosition * (pts.length - 1)), pts.length - 1)
                                var pt = pts[idx]
                                mapLandscape.centerLat = pt.lat
                                mapLandscape.centerLon = pt.lon
                                mapLandscape.zoomLevel = Math.min(18, mapLandscape.zoomLevel + 3)
                                mapLandscape.updateTiles()
                                repaintAll()
                            }
                        }
                    }
                }
            }
        }
    }
}
