import QtQuick 2.6
import Sailfish.Silica 1.0

Item {
    id: metricSelector

    property string selectedMetric: "speed"
    property var metricDefs: []
    property int selectedIndex: 0
    property bool hasSelection: true
    visible: hasSelection && metricDefs.length > 0
    implicitHeight: row.height

    onSelectedMetricChanged: {
        for (var i = 0; i < metricDefs.length; i++) {
            if (metricDefs[i].key === selectedMetric) {
                selectedIndex = i
                return
            }
        }
    }

    Row {
        id: row
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        spacing: Theme.paddingSmall

        Repeater {
            model: metricDefs
            Rectangle {
                width: lbl.width + Theme.paddingMedium
                height: lbl.height * 1.5 + Theme.paddingSmall
                radius: Theme.paddingSmall / 2
                color: index === selectedIndex ? Theme.highlightColor : "transparent"

                Label {
                    id: lbl
                    anchors.centerIn: parent
                    text: modelData.label
                    color: index === selectedIndex ? Theme.highlightDimmerColor : Theme.primaryColor
                    font.pixelSize: Theme.fontSizeExtraSmall
                }

                MouseArea {
                    anchors.fill: parent
                    onClicked: {
                        metricSelector.selectedMetric = modelData.key
                        metricSelector.selectedIndex = index
                    }
                }
            }
        }
    }
}
