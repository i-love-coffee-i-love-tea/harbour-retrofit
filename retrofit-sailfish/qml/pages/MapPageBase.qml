import QtQuick 2.6
import Sailfish.Silica 1.0
import MapboxMap 1.0

Page {
    id: mapPageBase

    // Configuration
    property bool allowPlacement: false
    property bool showUndo: false
    property string pageTitle: "Map"

    // Map state
    property var placedPoints: []

    // Signals
    signal pointPlaced(real lat, real lon)
    signal undoRequested()

    // Public methods
    function fitToCoordinates(coords) {
        if (coords.length > 0) {
            map.fitView(coords)
        }
    }

    function addTrackSource(sourceId, geojson) {
        map.addSource(sourceId, {"type": "geojson", "data": geojson})
    }

    function addLineLayer(layerId, sourceId, color, width) {
        map.addLayer(layerId, {"type": "line", "source": sourceId,
            "layout": {"line-join": "round", "line-cap": "round"},
            "paint": {"line-color": color, "line-width": width || 3}})
    }

    function addCircleLayer(layerId, sourceId, color, radius) {
        map.addLayer(layerId, {"type": "circle", "source": sourceId,
            "paint": {"circle-color": color, "circle-radius": radius || 6}})
    }

    function setLinePaintProperty(layerId, property, value) {
        map.setPaintProperty(layerId, property, value)
    }

    function removeMapLayer(layerId) {
        map.removeLayer(layerId)
    }

    function removeMapSource(sourceId) {
        map.removeSource(sourceId)
    }

    function updateSource(sourceId, geojson) {
        map.updateSource(sourceId, {"type": "geojson", "data": geojson})
    }

    function centerOn(lat, lon, zoom) {
        map.center = QtPositioning.coordinate(lat, lon)
        if (zoom) map.zoomLevel = zoom
    }

    SilicaFlickable {
        anchors.fill: parent

        PullDownMenu {
            id: pullDownMenu
            visible: false
        }

        PageHeader {
            id: pageHeader
            title: mapPageBase.pageTitle
        }

        MapboxMap {
            id: map
            anchors.top: pageHeader.bottom
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.bottom: parent.bottom

            center: QtPositioning.coordinate(52.52, 13.405) // Berlin default
            zoomLevel: 10.0
            minimumZoomLevel: 2.0
            maximumZoomLevel: 19.0

            // Free OSM style via MapLibre demo tiles
            styleUrl: "https://demotiles.maplibre.org/style.json"

            cacheDatabaseDefaultPath: true

            MapboxMapGestureArea {
                id: gestureArea
                map: map
                activeClickedGeo: mapPageBase.allowPlacement

                onClickedGeo: {
                    if (mapPageBase.allowPlacement) {
                        mapPageBase.pointPlaced(geocoordinate.latitude, geocoordinate.longitude)
                    }
                }
            }
        }

        // Undo button overlay
        Rectangle {
            visible: mapPageBase.showUndo && mapPageBase.placedPoints.length > 0
            anchors.bottom: parent.bottom
            anchors.bottomMargin: Theme.paddingLarge
            anchors.horizontalCenter: parent.horizontalCenter
            width: undoLabel.width + Theme.paddingLarge * 2
            height: Theme.itemSizeMedium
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
                onClicked: mapPageBase.undoRequested()
            }
        }
    }
}
