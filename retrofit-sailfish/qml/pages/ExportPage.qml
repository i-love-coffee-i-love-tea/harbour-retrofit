import QtQuick 2.6
import Sailfish.Silica 1.0

Page {
    id: exportPage

    property int activityIndex: -1
    property string exportFormat: ""
    property string defaultFilename: ""

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height

        Column {
            id: column
            width: parent.width

            PageHeader {
                title: "Export " + exportFormat.toUpperCase()
            }

            SectionHeader {
                text: "Save location"
            }

            Label {
                x: Theme.horizontalPageMargin
                text: "~/Documents/"
                color: Theme.highlightColor
                font.pixelSize: Theme.fontSizeMedium
            }

            SectionHeader {
                text: "Filename"
            }

            TextField {
                id: filenameField
                width: parent.width
                text: defaultFilename
                label: "Filename"
                EnterKey.iconSource: "image://theme/icon-m-enter-accept"
                EnterKey.onClicked: doExport()
            }

            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                text: "Export"
                onClicked: doExport()
            }
        }
    }

    function doExport() {
        var path = "/home/defaultuser/Documents/" + filenameField.text
        if (exportFormat === "gpx") {
            bridge.export_activity_gpx(activityIndex, path)
        } else if (exportFormat === "csv") {
            bridge.export_activity_csv(activityIndex, path)
        } else if (exportFormat === "course") {
            bridge.export_activity_course(activityIndex, path)
        }
        pageStack.pop()
    }
}
