// C wrapper around libsailfishapp for Rust FFI
#include <sailfishapp.h>
#include <QQuickView>
#include <QGuiApplication>
#include <QUrl>
#include <QString>
#include <QFileInfo>
#include <QDBusMessage>
#include <QDBusConnection>
#include <QDBusInterface>

extern "C" {
    // Create QGuiApplication via sailfishapp
    void* sailfish_app_create(int* argc, char** argv) {
        auto* app = SailfishApp::application(*argc, argv);
        app->setQuitOnLastWindowClosed(false);
        return app;
    }

    // Create QQuickView via sailfishapp
    void* sailfish_create_view() {
        return SailfishApp::createView();
    }

    // Set QML source on the view (absolute path)
    void sailfish_view_set_source(void* view, const char* qml_path) {
        QFileInfo fi(QString::fromUtf8(qml_path));
        QUrl url = QUrl::fromLocalFile(fi.absoluteFilePath());
        static_cast<QQuickView*>(view)->setSource(url);
    }

    // Show the view fullscreen
    void sailfish_view_show(void* view) {
        static_cast<QQuickView*>(view)->showFullScreen();
    }

    // Execute the application event loop
    int sailfish_app_exec() {
        return QGuiApplication::exec();
    }

    // Open Sailfish OS storage settings page via D-Bus
    void open_storage_settings() {
        QDBusInterface iface(
            "com.jolla.settings",
            "/com/jolla/settings/ui",
            "com.jolla.settings.ui",
            QDBusConnection::sessionBus()
        );
        iface.call("showPage", "system_settings/system/storage");
    }
}
