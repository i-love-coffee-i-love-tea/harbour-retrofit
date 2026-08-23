import QtQuick 2.6
import Sailfish.Silica 1.0

Page {
    id: aboutPage

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height

        Column {
            id: column
            width: parent.width

            PageHeader {
                title: "About"
            }

            DetailItem {
                label: "Version"
                value: "0.1.0"
            }

            DetailItem {
                label: "FIT Library"
                value: "RetroFIT"
            }

            DetailItem {
                label: "Author"
                value: "Steffen Kremsler"
            }
        }
    }
}
