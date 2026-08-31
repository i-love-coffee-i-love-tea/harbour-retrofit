// C wrapper around libsailfishapp for Rust FFI
#include <sailfishapp.h>
#include <QQuickView>
#include <QGuiApplication>
#include <QUrl>
#include <QString>
#include <QFileInfo>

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
}
