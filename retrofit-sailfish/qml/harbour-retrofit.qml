import QtQuick 2.6
import Sailfish.Silica 1.0
import harbour.retrofit 1.0
import "pages"
import "cover"

ApplicationWindow {
    id: app
    _defaultPageOrientations: Orientation.All

    Component.onCompleted: {
        pageStack.forceActiveFocus()
        bridge.load_locations_from_local()
        bridge.load_activities()
        bridge.load_courses()
        bridge.check_watch()
    }

    Timer {
        id: activityFlushTimer
        interval: 200
        running: true
        repeat: true
        onTriggered: {
            bridge.flush_activities()
            if (!bridge.is_loading_activities()) {
                activityFlushTimer.stop()
            }
        }
    }

    Connections {
        target: RootApp
        onLastWindowClosed: Qt.quit()
    }

    RetrofitBridge {
        id: bridge

        onError_occurred: {
            notification.text = message
            notification.show()
        }

        onWatch_changed: {
            if (watch_connected) {
                bridge.load_device_info()
            }
        }
    }

    Timer {
        interval: 5000
        running: true
        repeat: true
        onTriggered: bridge.check_watch()
    }

    initialPage: Component { MainPage {} }
    cover: Component { CoverPage {} }

    Rectangle {
        id: notification
        property alias text: notificationLabel.text

        function show() {
            notification.opacity = 1.0
            hideTimer.start()
        }

        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        height: Theme.itemSizeMedium
        color: Theme.highlightBackgroundColor
        opacity: 0.0
        z: 100

        Behavior on opacity { FadeAnimator {} }

        Label {
            id: notificationLabel
            anchors.centerIn: parent
            color: Theme.primaryColor
            font.pixelSize: Theme.fontSizeMedium
        }

        Timer {
            id: hideTimer
            interval: 3000
            onTriggered: notification.opacity = 0.0
        }

        MouseArea {
            anchors.fill: parent
            enabled: notification.opacity > 0
            onClicked: notification.opacity = 0.0
        }
    }
}
