use qmetaobject::*;
use std::ffi::CStr;
use std::path::PathBuf;

mod bridge;
mod mount;

fn main() {
    let mut app = sailors::sailfishapp::QmlApp::application("harbour-retrofit".into());
    app.set_quit_on_last_window_closed(false);
    app.promote_gui_app_to_qml_context("RootApp".into());

    let uri = CStr::from_bytes_with_nul(b"harbour.retrofit\0").unwrap();
    let name = CStr::from_bytes_with_nul(b"RetrofitBridge\0").unwrap();
    qml_register_type::<bridge::RetrofitBridge>(uri, 1, 0, name);

    // Resolve QML path relative to the binary's directory, not the working directory.
    // SailfishApp::pathTo() resolves to ~/share/<app>/ which doesn't match our layout.
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."));
    let qml_path = exe_dir.join("qml").join("harbour-retrofit.qml");
    let qml_url = QUrl::from_local_file(qml_path.to_string_lossy().as_ref());
    app.set_source(qml_url);
    app.show_full_screen();
    app.exec();
}
