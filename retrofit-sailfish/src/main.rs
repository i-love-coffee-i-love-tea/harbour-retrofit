use qmetaobject::*;
use std::ffi::CStr;

mod bridge;
mod dbus_mount;
mod mount;

fn main() {
    let mut app = sailors::sailfishapp::QmlApp::application("harbour-retrofit".into());
    app.set_quit_on_last_window_closed(false);
    app.promote_gui_app_to_qml_context("RootApp".into());

    let uri = CStr::from_bytes_with_nul(b"harbour.retrofit\0").unwrap();
    let name = CStr::from_bytes_with_nul(b"RetrofitBridge\0").unwrap();
    qml_register_type::<bridge::RetrofitBridge>(uri, 1, 0, name);

    app.set_source(sailors::sailfishapp::QmlApp::path_to(
        "qml/harbour-retrofit.qml".into(),
    ));
    app.show_full_screen();
    app.exec();
}
