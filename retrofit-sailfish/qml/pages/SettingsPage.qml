import QtQuick 2.6
import Sailfish.Silica 1.0

Page {
    id: settingsPage
    backNavigation: true
    showNavigationIndicator: true

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height

        Column {
            id: column
            width: parent.width

            PageHeader {
                title: "Settings"
            }

            SectionHeader {
                text: "Sync from Device"
            }

            TextSwitch {
                text: "Activities"
                description: "Sync activity files from device to phone"
                checked: bridge.sync_activities_from
                onCheckedChanged: bridge.sync_activities_from = checked
            }

            TextSwitch {
                text: "Locations"
                description: "Sync saved locations from device to phone"
                checked: bridge.sync_locations_from
                onCheckedChanged: bridge.sync_locations_from = checked
            }

            TextSwitch {
                text: "Courses"
                description: "Sync course files from device to phone"
                checked: bridge.sync_courses_from
                onCheckedChanged: bridge.sync_courses_from = checked
            }

            SectionHeader {
                text: "Sync to Device"
            }

            TextSwitch {
                text: "Activities"
                description: "Sync activity files from phone to device"
                checked: bridge.sync_activities_to
                onCheckedChanged: bridge.sync_activities_to = checked
            }

            TextSwitch {
                text: "Locations"
                description: "Sync saved locations from phone to device"
                checked: bridge.sync_locations_to
                onCheckedChanged: bridge.sync_locations_to = checked
            }

            TextSwitch {
                text: "Courses"
                description: "Sync course files from phone to device"
                checked: bridge.sync_courses_to
                onCheckedChanged: bridge.sync_courses_to = checked
            }

            SectionHeader {
                text: "Export"
            }

            TextSwitch {
                id: pruneSwitch
                text: "Simplify tracks on export"
                description: "Remove redundant points to reduce file size (applies to GPX and course export)"
                checked: bridge.prune_gpx_export
                onCheckedChanged: bridge.prune_gpx_export = checked
            }

            Slider {
                width: parent.width
                label: "Simplification tolerance"
                minimumValue: 1
                maximumValue: 100
                stepSize: 1
                value: bridge.prune_gpx_epsilon
                valueText: value + " m"
                enabled: pruneSwitch.checked
                opacity: enabled ? 1.0 : 0.4
                onValueChanged: bridge.prune_gpx_epsilon = value
            }
        }
    }
}
