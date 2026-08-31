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
                label: "Author"
                value: "Steffen Kremsler"
            }

            SectionHeader {
                text: "How it works"
            }

            Label {
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                text: "RetroFIT manages data from Garmin devices that use USB mass storage. Connect your device via USB and mount the storage to get started."
                wrapMode: Text.WordWrap
                color: Theme.secondaryColor
                font.pixelSize: Theme.fontSizeSmall
            }

            SectionHeader {
                text: "Data storage"
            }

            Label {
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                text: "Local data is stored at:\n~/.local/share/harbour-retrofit/\n\n" +
                      "  activities/  — activity FIT files\n" +
                      "  locations/   — saved locations\n" +
                      "  courses/     — course FIT files\n\n" +
                      "Map tiles are cached at:\n~/.cache/harbour-retrofit/tiles/"
                wrapMode: Text.WordWrap
                color: Theme.secondaryColor
                font.pixelSize: Theme.fontSizeSmall
                font.family: "monospace"
            }

            SectionHeader {
                text: "Sync"
            }

            Label {
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                text: "Nothing is synced automatically. You are always in full control.\n\n" +
                      "On startup, the app loads previously synced data from local storage. " +
                      "No data is read from or written to the device unless you explicitly choose to.\n\n" +
                      "Use \"Sync from Device\" in the pull-down menu to copy files from the device to your phone. " +
                      "Use \"Sync to Device\" to copy files from your phone to the device.\n\n" +
                      "Settings control which data types (activities, locations, courses) are included in each direction.\n\n" +
                      "Files that already exist are never overwritten. " +
                      "Sync only copies new files — existing files on both the phone and the device are left untouched."
                wrapMode: Text.WordWrap
                color: Theme.secondaryColor
                font.pixelSize: Theme.fontSizeSmall
            }

            SectionHeader {
                text: "Supported data"
            }

            Label {
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                text: "Activities: GPS tracks with heart rate, speed, elevation, temperature, and cadence.\n\n" +
                      "Locations: Named waypoints saved on the device.\n\n" +
                      "Courses: Routes for navigation on the device."
                wrapMode: Text.WordWrap
                color: Theme.secondaryColor
                font.pixelSize: Theme.fontSizeSmall
            }

            Item { width: 1; height: Theme.paddingLarge }
        }
    }
}
