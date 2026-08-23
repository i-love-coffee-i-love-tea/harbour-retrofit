import QtQuick 2.6
import Sailfish.Silica 1.0

Page {
    id: activityDetailPage
    property int activityIndex

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height

        Column {
            id: column
            width: parent.width

            property var summary: bridge.activity_summary(activityIndex)

            PageHeader {
                title: "Activity Details"
                description: {
                    var d = new Date(column.summary.start_time * 1000)
                    return d.toLocaleDateString()
                }
            }

            SectionHeader {
                text: "Overview"
            }

            DetailItem {
                label: "Date"
                value: {
                    var d = new Date(column.summary.start_time * 1000)
                    return d.toLocaleDateString() + " " + d.toLocaleTimeString()
                }
            }

            DetailItem {
                label: "Duration"
                value: {
                    var s = column.summary.duration_s
                    var h = Math.floor(s / 3600)
                    var m = Math.floor((s % 3600) / 60)
                    var sec = Math.floor(s % 60)
                    if (h > 0) return h + "h " + m + "m " + sec + "s"
                    if (m > 0) return m + "m " + sec + "s"
                    return sec + "s"
                }
            }

            DetailItem {
                label: "Distance"
                value: (column.summary.distance_m / 1000).toFixed(3) + " km"
            }

            DetailItem {
                label: "Laps"
                value: column.summary.lap_count
            }

            SectionHeader {
                text: "Speed"
            }

            DetailItem {
                label: "Average Speed"
                value: (column.summary.avg_speed_ms * 3.6).toFixed(1) + " km/h"
            }

            DetailItem {
                label: "Max Speed"
                value: (column.summary.max_speed_ms * 3.6).toFixed(1) + " km/h"
            }

            DetailItem {
                label: "Avg Pace"
                value: {
                    var mps = column.summary.avg_speed_ms
                    if (mps <= 0) return "N/A"
                    var minPerKm = 1000 / (mps * 60)
                    var min = Math.floor(minPerKm)
                    var sec = Math.floor((minPerKm - min) * 60)
                    return min + ":" + (sec < 10 ? "0" : "") + sec + " /km"
                }
            }

            SectionHeader {
                text: "Heart Rate"
            }

            DetailItem {
                label: "Average HR"
                value: column.summary.avg_hr > 0
                    ? Math.round(column.summary.avg_hr) + " bpm"
                    : "N/A"
            }

            DetailItem {
                label: "Max HR"
                value: column.summary.max_hr > 0
                    ? Math.round(column.summary.max_hr) + " bpm"
                    : "N/A"
            }

            SectionHeader {
                text: "Elevation"
            }

            DetailItem {
                label: "Elevation Gain"
                value: "+" + column.summary.elevation_gain.toFixed(1) + " m"
            }

            DetailItem {
                label: "Elevation Loss"
                value: "-" + column.summary.elevation_loss.toFixed(1) + " m"
            }

            DetailItem {
                label: "Net Elevation"
                value: {
                    var net = column.summary.elevation_gain - column.summary.elevation_loss
                    return (net >= 0 ? "+" : "") + net.toFixed(1) + " m"
                }
            }

            Item { width: 1; height: Theme.paddingMedium }

            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                text: "View on Map"
                onClicked: pageStack.push(Qt.resolvedUrl("ActivityMapPage.qml"), {
                    activityIndex: activityDetailPage.activityIndex
                })
            }
        }
    }
}
