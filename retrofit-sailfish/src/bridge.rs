use qmetaobject::*;
use retrofit_core::course::CoursePoint;
use retrofit_core::gpx::{read_gpx, write_gpx};
use retrofit_core::location::{encode_locations, parse_locations, LocationRecord};
use std::path::PathBuf;

/// QML bridge exposing RetroFIT functionality to the UI.
#[derive(QObject, Default)]
pub struct RetrofitBridge {
    base: qt_base_class!(trait QObject),

    // Properties
    watch_connected: qt_property!(bool; READ watch_connected NOTIFY watch_changed),
    watch_mount_path: qt_property!(String; READ watch_mount_path NOTIFY watch_changed),
    locations_count: qt_property!(i32; READ locations_count NOTIFY data_changed),
    courses_count: qt_property!(i32; READ courses_count NOTIFY data_changed),

    // Signals
    watch_changed: qt_signal!(),
    data_changed: qt_signal!(),
    error_occurred: qt_signal!(message: String),

    // Internal state
    locations: Vec<LocationRecord>,
    courses: Vec<(String, Vec<CoursePoint>)>,
    mount_path: Option<PathBuf>,
}

impl RetrofitBridge {
    fn watch_connected(&self) -> bool {
        self.mount_path.is_some()
    }

    fn watch_mount_path(&self) -> String {
        self.mount_path
            .as_ref()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default()
    }

    fn locations_count(&self) -> i32 {
        self.locations.len() as i32
    }

    fn courses_count(&self) -> i32 {
        self.courses.len() as i32
    }

    /// Check for connected Garmin watch via USB.
    fn check_watch(&mut self) {
        match crate::mount::find_garmin_mount() {
            Some(path) => {
                self.mount_path = Some(path);
                self.watch_changed();
            }
            None => {
                if self.mount_path.is_some() {
                    self.mount_path = None;
                    self.watch_changed();
                }
            }
        }
    }

    /// Load locations from a FIT file.
    fn load_locations(&mut self, path: String) -> bool {
        match std::fs::read(&path) {
            Ok(data) => match parse_locations(&data) {
                Ok(locs) => {
                    self.locations = locs;
                    self.data_changed();
                    true
                }
                Err(e) => {
                    self.error_occurred(format!("Failed to parse locations: {}", e));
                    false
                }
            },
            Err(e) => {
                self.error_occurred(format!("Failed to read file: {}", e));
                false
            }
        }
    }

    /// Save locations to a FIT file.
    fn save_locations(&self, path: String) -> bool {
        match encode_locations(&self.locations) {
            Ok(bytes) => match std::fs::write(&path, bytes) {
                Ok(_) => true,
                Err(e) => {
                    self.error_occurred(format!("Failed to write file: {}", e));
                    false
                }
            },
            Err(e) => {
                self.error_occurred(format!("Failed to encode locations: {}", e));
                false
            }
        }
    }

    /// Export locations to GPX file.
    fn export_locations_gpx(&self, path: String) -> bool {
        let gpx = retrofit_core::convert::fit_to_gpx::locations_to_gpx(
            &self.locations,
            "RetroFIT Locations",
        );
        match write_gpx(&gpx) {
            Ok(xml) => match std::fs::write(&path, xml) {
                Ok(_) => true,
                Err(e) => {
                    self.error_occurred(format!("Failed to write GPX: {}", e));
                    false
                }
            },
            Err(e) => {
                self.error_occurred(format!("Failed to create GPX: {}", e));
                false
            }
        }
    }

    /// Import locations from GPX file.
    fn import_locations_gpx(&mut self, path: String) -> bool {
        match std::fs::read(&path) {
            Ok(data) => match read_gpx(&data) {
                Ok(gpx) => {
                    self.locations = retrofit_core::convert::gpx_to_fit::gpx_to_locations(&gpx);
                    self.data_changed();
                    true
                }
                Err(e) => {
                    self.error_occurred(format!("Failed to parse GPX: {}", e));
                    false
                }
            },
            Err(e) => {
                self.error_occurred(format!("Failed to read GPX: {}", e));
                false
            }
        }
    }

    /// Get location names as a QStringList for QML ListView.
    fn location_names(&self) -> QVariantList {
        let mut list = QVariantList::default();
        for loc in &self.locations {
            list.push(loc.name.to_qvariant());
        }
        list
    }

    /// Get location details as a QVariantMap for QML.
    fn location_details(&self, index: i32) -> QVariantMap {
        let mut map = QVariantMap::default();
        if let Some(loc) = self.locations.get(index as usize) {
            map.insert("name".into(), loc.name.to_qvariant());
            map.insert("lat".into(), loc.lat_deg.to_qvariant());
            map.insert("lon".into(), loc.lon_deg.to_qvariant());
            map.insert("elevation".into(), (loc.elevation_m as f64).to_qvariant());
            map.insert("index".into(), (loc.index as i32).to_qvariant());
        }
        map
    }

    /// Add a new location.
    fn add_location(&mut self, name: String, lat: f64, lon: f64, elevation: i32) {
        let index = self.locations.len() as u16;
        self.locations
            .push(LocationRecord::new(&name, lat, lon, elevation as u16, index));
        self.data_changed();
    }

    /// Remove a location by index.
    fn remove_location(&mut self, index: i32) {
        if index >= 0 && (index as usize) < self.locations.len() {
            self.locations.remove(index as usize);
            // Re-index remaining locations
            for (i, loc) in self.locations.iter_mut().enumerate() {
                loc.index = i as u16;
            }
            self.data_changed();
        }
    }

    /// Sync locations from watch (read from GARMIN/LOCATION/LCTNS.FIT).
    fn sync_from_watch(&mut self) -> bool {
        if let Some(ref mount) = self.mount_path {
            let lctns_path = mount.join("GARMIN").join("LOCATION").join("LCTNS.FIT");
            if lctns_path.exists() {
                self.load_locations(lctns_path.to_string_lossy().to_string())
            } else {
                self.error_occurred("LCTNS.FIT not found on watch".to_string());
                false
            }
        } else {
            self.error_occurred("Watch not connected".to_string());
            false
        }
    }

    /// Sync locations to watch (write to GARMIN/NEWFILES/LCTNS.FIT).
    fn sync_to_watch(&self) -> bool {
        if let Some(ref mount) = self.mount_path {
            let newfiles_dir = mount.join("GARMIN").join("NEWFILES");
            if !newfiles_dir.exists() {
                if let Err(e) = std::fs::create_dir_all(&newfiles_dir) {
                    self.error_occurred(format!("Failed to create NEWFILES directory: {}", e));
                    return false;
                }
            }
            let lctns_path = newfiles_dir.join("LCTNS.FIT");
            self.save_locations(lctns_path.to_string_lossy().to_string())
        } else {
            self.error_occurred("Watch not connected".to_string());
            false
        }
    }
}
