import QtQuick 2.6
import Sailfish.Silica 1.0

Page {
    id: activityPage

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height

        PullDownMenu {
            MenuItem {
                text: "Refresh"
                onClicked: bridge.load_activities()
            }
        }

        Column {
            id: column
            width: parent.width

            PageHeader {
                title: "Activities"
                description: bridge.activity_count + " activities"
            }

            Repeater {
                model: bridge.activity_count

                delegate: ListItem {
                    contentHeight: detailColumn.height + Theme.paddingMedium * 2

                    Column {
                        id: detailColumn
                        anchors.left: parent.left
                        anchors.leftMargin: Theme.horizontalPageMargin
                        anchors.right: parent.right
                        anchors.rightMargin: Theme.horizontalPageMargin
                        anchors.verticalCenter: parent.verticalCenter
                        spacing: Theme.paddingSmall

                        property var summary: bridge.activity_summary(index)

                        Label {
                            text: {
                                var d = new Date(summary.start_time * 1000)
                                return d.toLocaleDateString() + " " + d.toLocaleTimeString([], {hour: '2-digit', minute:'2-digit'})
                            }
                            color: Theme.highlightColor
                            font.pixelSize: Theme.fontSizeMedium
                        }

                        Row {
                            width: parent.width
                            spacing: Theme.paddingLarge

                            Label {
                                text: {
                                    var km = summary.distance_m / 1000
                                    return km.toFixed(2) + " km"
                                }
                                color: Theme.primaryColor
                                font.pixelSize: Theme.fontSizeSmall
                            }

                            Label {
                                text: {
                                    var h = Math.floor(summary.duration_s / 3600)
                                    var m = Math.floor((summary.duration_s % 3600) / 60)
                                    var s = Math.floor(summary.duration_s % 60)
                                    if (h > 0) return h + "h " + m + "m " + s + "s"
                                    if (m > 0) return m + "m " + s + "s"
                                    return s + "s"
                                }
                                color: Theme.primaryColor
                                font.pixelSize: Theme.fontSizeSmall
                            }

                            Label {
                                text: summary.lap_count + " laps"
                                color: Theme.secondaryColor
                                font.pixelSize: Theme.fontSizeSmall
                            }
                        }

                        Row {
                            width: parent.width
                            spacing: Theme.paddingLarge

                            Label {
                                text: {
                                    var kmh = summary.avg_speed_ms * 3.6
                                    return "Avg: " + kmh.toFixed(1) + " km/h"
                                }
                                color: Theme.secondaryColor
                                font.pixelSize: Theme.fontSizeExtraSmall
                            }

                            Label {
                                text: {
                                    var kmh = summary.max_speed_ms * 3.6
                                    return "Max: " + kmh.toFixed(1) + " km/h"
                                }
                                color: Theme.secondaryColor
                                font.pixelSize: Theme.fontSizeExtraSmall
                            }
                        }

                        Row {
                            width: parent.width
                            spacing: Theme.paddingLarge

                            Label {
                                visible: summary.avg_hr > 0
                                text: "HR avg: " + Math.round(summary.avg_hr) + " bpm"
                                color: Theme.secondaryColor
                                font.pixelSize: Theme.fontSizeExtraSmall
                            }

                            Label {
                                visible: summary.max_hr > 0
                                text: "HR max: " + Math.round(summary.max_hr) + " bpm"
                                color: Theme.secondaryColor
                                font.pixelSize: Theme.fontSizeExtraSmall
                            }
                        }

                        Row {
                            width: parent.width
                            spacing: Theme.paddingLarge

                            Label {
                                text: "Elev +" + summary.elevation_gain.toFixed(0) + "m"
                                color: Theme.secondaryColor
                                font.pixelSize: Theme.fontSizeExtraSmall
                            }

                            Label {
                                text: "Elev -" + summary.elevation_loss.toFixed(0) + "m"
                                color: Theme.secondaryColor
                                font.pixelSize: Theme.fontSizeExtraSmall
                            }
                        }
                    }

                    onClicked: pageStack.push(Qt.resolvedUrl("ActivityDetailPage.qml"), {
                        activityIndex: index
                    })
                }
            }

            // Empty state
            Label {
                visible: bridge.activity_count === 0
                width: parent.width
                horizontalAlignment: Text.AlignHCenter
                text: "No activities found"
                color: Theme.secondaryColor
                font.pixelSize: Theme.fontSizeLarge
                topPadding: Theme.itemSizeLarge
            }
        }
    }
}
