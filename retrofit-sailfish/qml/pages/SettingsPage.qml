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
                text: "Device Connection"
            }

            TextSwitch {
                text: "Auto-sync from device"
                description: "Automatically load locations when device is connected"
                checked: bridge.auto_sync_from_watch
                onCheckedChanged: bridge.auto_sync_from_watch = checked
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
