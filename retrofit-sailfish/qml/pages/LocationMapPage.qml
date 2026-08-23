import QtQuick 2.6
import Sailfish.Silica 1.0
import MapboxMap 1.0

Page {
    id: locationMapPage

    property var locationCoords: []

    function loadLocations() {
        var coords = bridge.all_location_coords()
        locationCoords = coords
        if (coords.length === 0) return

        // Build GeoJSON for all locations
        var features = []
        for (var i = 0; i < coords.length; i++) {
            features.push({
                "type": "Feature",
                "properties": {"name": coords[i].name, "index": i},
                "geometry": {"type": "Point", "coordinates": [coords[i].lon, coords[i].lat]}
            })
        }
        var geojson = JSON.stringify({"type": "FeatureCollection", "features": features})

        map.addSource("locations", {"type": "geojson", "data": geojson})
        map.addLayer("location-circles", {
            "type": "circle",
            "source": "locations",
            "paint": {
                "circle-color": Theme.highlightColor,
                "circle-radius": 8,
                "circle-stroke-color": Theme.primaryColor,
                "circle-stroke-width": 2
            }
        })
        map.addLayer("location-labels", {
            "type": "symbol",
            "source": "locations",
            "layout": {
                "text-field": ["get", "name"],
                "text-size": 11,
                "text-offset": [0, 1.5],
                "text-anchor": "top"
            },
            "paint": {
                "text-color": Theme.primaryColor,
                "text-halo-color": Theme.overlayBackgroundColor,
                "text-halo-width": 1
            }
        })

        // Fit to show all locations
        var fitCoords = []
        for (var j = 0; j < coords.length; j++) {
            fitCoords.push(QtPositioning.coordinate(coords[j].lat, coords[j].lon))
        }
        map.fitView(fitCoords)
    }

    function findNearestLocation(lat, lon) {
        var threshold = 0.005 // ~500m threshold for tap detection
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

    Component.onCompleted: loadLocations()

    SilicaFlickable {
        anchors.fill: parent

        PageHeader {
            id: header
            title: "Locations Map"
            description: locationCoords.length + " locations"
        }

        MapboxMap {
            id: map
            anchors.top: header.bottom
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.bottom: parent.bottom

            center: QtPositioning.coordinate(52.52, 13.405)
            zoomLevel: 10.0
            minimumZoomLevel: 2.0
            maximumZoomLevel: 19.0

            styleUrl: "https://demotiles.maplibre.org/style.json"
            cacheDatabaseDefaultPath: true

            MapboxMapGestureArea {
                id: gestureArea
                map: map
                activeClickedGeo: true

                onClickedGeo: {
                    var idx = findNearestLocation(geocoordinate.latitude, geocoordinate.longitude)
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
    }
}
