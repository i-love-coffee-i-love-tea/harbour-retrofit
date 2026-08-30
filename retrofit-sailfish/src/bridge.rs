use qmetaobject::*;
use retrofit_core::convert::ActivityPoint;
use retrofit_core::course::CoursePoint;
use retrofit_core::gpx::{read_gpx, write_gpx};
use retrofit_core::location::{encode_locations, parse_locations, LocationRecord};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// QML bridge exposing RetroFIT functionality to the UI.
#[derive(QObject)]
pub struct RetrofitBridge {
    base: qt_base_class!(trait QObject),

    // Properties
    watch_connected: qt_property!(bool; READ watch_connected NOTIFY watch_changed),
    watch_mount_path: qt_property!(String; READ watch_mount_path NOTIFY watch_changed),
    locations_count: qt_property!(i32; READ locations_count NOTIFY data_changed),
    locations_dirty: qt_property!(bool; READ locations_dirty NOTIFY data_changed),
    courses_count: qt_property!(i32; READ courses_count NOTIFY data_changed),
    activity_count: qt_property!(i32; READ activity_count NOTIFY data_changed),
    sync_activities_from: qt_property!(bool; READ sync_activities_from WRITE set_sync_activities_from NOTIFY settings_changed),
    sync_activities_to: qt_property!(bool; READ sync_activities_to WRITE set_sync_activities_to NOTIFY settings_changed),
    sync_locations_from: qt_property!(bool; READ sync_locations_from WRITE set_sync_locations_from NOTIFY settings_changed),
    sync_locations_to: qt_property!(bool; READ sync_locations_to WRITE set_sync_locations_to NOTIFY settings_changed),
    sync_courses_from: qt_property!(bool; READ sync_courses_from WRITE set_sync_courses_from NOTIFY settings_changed),
    sync_courses_to: qt_property!(bool; READ sync_courses_to WRITE set_sync_courses_to NOTIFY settings_changed),
    sync_status: qt_property!(String; READ sync_status NOTIFY data_changed),
    prune_gpx_export: qt_property!(bool; READ prune_gpx_export WRITE set_prune_gpx_export NOTIFY settings_changed),
    prune_gpx_epsilon: qt_property!(f64; READ prune_gpx_epsilon WRITE set_prune_gpx_epsilon NOTIFY settings_changed),
    device_firmware: qt_property!(String; READ device_firmware NOTIFY data_changed),
    device_serial: qt_property!(String; READ device_serial NOTIFY data_changed),
    device_battery: qt_property!(i32; READ device_battery NOTIFY data_changed),
    device_name: qt_property!(String; READ device_name NOTIFY data_changed),
    device_hardware_version: qt_property!(String; READ device_hardware_version NOTIFY data_changed),
    user_weight: qt_property!(f64; READ user_weight NOTIFY data_changed),
    user_height: qt_property!(f64; READ user_height NOTIFY data_changed),
    user_resting_hr: qt_property!(i32; READ user_resting_hr NOTIFY data_changed),
    user_gender: qt_property!(String; READ user_gender NOTIFY data_changed),
    user_age: qt_property!(i32; READ user_age NOTIFY data_changed),
    user_wake_time: qt_property!(String; READ user_wake_time NOTIFY data_changed),
    user_sleep_time: qt_property!(String; READ user_sleep_time NOTIFY data_changed),

    // Signals
    watch_changed: qt_signal!(),
    data_changed: qt_signal!(),
    error_occurred: qt_signal!(message: String),
    settings_changed: qt_signal!(),

    // Methods exposed to QML
    check_watch: qt_method!(fn(&mut self)),
    load_locations: qt_method!(fn(&mut self, path: String) -> bool),
    save_locations: qt_method!(fn(&self, path: String) -> bool),
    export_locations_gpx: qt_method!(fn(&self, path: String) -> bool),
    import_locations_gpx: qt_method!(fn(&mut self, path: String) -> bool),
    location_names: qt_method!(fn(&self) -> QVariantList),
    location_details: qt_method!(fn(&self, index: i32) -> QVariantMap),
    add_location: qt_method!(fn(&mut self, name: String, lat: f64, lon: f64, elevation: i32)),
    remove_location: qt_method!(fn(&mut self, index: i32)),
    sync_from_watch: qt_method!(fn(&mut self) -> bool),
    sync_to_watch: qt_method!(fn(&mut self) -> bool),
    load_activities: qt_method!(fn(&mut self) -> bool),
    activity_summary: qt_method!(fn(&self, index: i32) -> QVariantMap),
    activity_points: qt_method!(fn(&self, index: i32) -> QVariantList),
    course_details: qt_method!(fn(&self, index: i32) -> QVariantMap),
    all_location_coords: qt_method!(fn(&self) -> QVariantList),
    add_course: qt_method!(fn(&mut self, name: String, points: QVariantList) -> bool),
    request_tile: qt_method!(fn(&self, url: String)),
    take_tile: qt_method!(fn(&self, url: String) -> QString),
    flush_activities: qt_method!(fn(&mut self) -> bool),
    is_loading_activities: qt_method!(fn(&self) -> bool),
    load_courses: qt_method!(fn(&mut self) -> bool),
    load_device_info: qt_method!(fn(&mut self) -> bool),
    open_storage_settings: qt_method!(fn(&self)),
    metric_registry: qt_method!(fn(&self) -> QVariantList),
    activity_events: qt_method!(fn(&self, index: i32) -> QVariantList),
    export_activity_gpx: qt_method!(fn(&self, index: i32, path: String) -> bool),
    export_activity_csv: qt_method!(fn(&self, index: i32, path: String) -> bool),
    export_activity_course: qt_method!(fn(&self, index: i32, path: String) -> bool),
    search_places: qt_method!(fn(&self, query: String) -> QVariantList),

    // Internal state
    locations: Vec<LocationRecord>,
    courses: Vec<(String, Vec<CoursePoint>)>,
    activities: Vec<retrofit_core::convert::ActivitySummary>,
    activity_points_cache: Vec<Vec<ActivityPoint>>,
    activity_events_cache: Vec<Vec<retrofit_core::convert::ActivityEvent>>,
    mount_path: Option<PathBuf>,
    data_dir: PathBuf,
    tile_cache_dir: PathBuf,
    pending_tiles: Arc<Mutex<std::collections::HashMap<String, Option<String>>>>,
    pending_activities: Arc<Mutex<Vec<(retrofit_core::convert::ActivitySummary, Vec<ActivityPoint>, Vec<retrofit_core::convert::ActivityEvent>)>>>,
    loading_activities: bool,
    prune_gpx_export_enabled: bool,
    prune_gpx_epsilon_m: f64,
}

impl Default for RetrofitBridge {
    fn default() -> Self {
        Self {
            base: Default::default(),
            watch_connected: Default::default(),
            watch_mount_path: Default::default(),
            locations_count: Default::default(),
            courses_count: Default::default(),
            activity_count: Default::default(),
            sync_activities_from: true,
            sync_activities_to: false,
            sync_locations_from: true,
            sync_locations_to: true,
            sync_courses_from: true,
            sync_courses_to: true,
            sync_status: Default::default(),
            prune_gpx_export: Default::default(),
            prune_gpx_epsilon: Default::default(),
            watch_changed: Default::default(),
            data_changed: Default::default(),
            error_occurred: Default::default(),
            settings_changed: Default::default(),
            check_watch: Default::default(),
            load_locations: Default::default(),
            save_locations: Default::default(),
            export_locations_gpx: Default::default(),
            import_locations_gpx: Default::default(),
            location_names: Default::default(),
            location_details: Default::default(),
            add_location: Default::default(),
            remove_location: Default::default(),
            sync_from_watch: Default::default(),
            sync_to_watch: Default::default(),
            load_activities: Default::default(),
            activity_summary: Default::default(),
            activity_points: Default::default(),
            course_details: Default::default(),
            all_location_coords: Default::default(),
            add_course: Default::default(),
            request_tile: Default::default(),
            take_tile: Default::default(),
            locations: Default::default(),
            courses: Default::default(),
            activities: Default::default(),
            activity_points_cache: Default::default(),
            activity_events_cache: Default::default(),
            mount_path: Default::default(),
            data_dir: {
                let dir = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
                PathBuf::from(dir).join(".local").join("share").join("harbour-retrofit")
            },
            locations_dirty: false,
            tile_cache_dir: {
                let dir = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
                PathBuf::from(dir).join(".cache").join("harbour-retrofit").join("tiles")
            },
            pending_tiles: Arc::new(Mutex::new(std::collections::HashMap::new())),
            pending_activities: Arc::new(Mutex::new(Vec::new())),
            loading_activities: false,
            flush_activities: Default::default(),
            is_loading_activities: Default::default(),
            load_courses: Default::default(),
            load_device_info: Default::default(),
            open_storage_settings: Default::default(),
            metric_registry: Default::default(),
            activity_events: Default::default(),
            export_activity_gpx: Default::default(),
            export_activity_csv: Default::default(),
            export_activity_course: Default::default(),
            search_places: Default::default(),
            device_firmware: String::new(),
            device_serial: String::new(),
            device_battery: 0,
            device_name: String::new(),
            device_hardware_version: String::new(),
            user_weight: 0.0,
            user_height: 0.0,
            user_resting_hr: 0,
            user_gender: String::new(),
            user_age: 0,
            user_wake_time: String::new(),
            user_sleep_time: String::new(),
            prune_gpx_export_enabled: false,
            prune_gpx_epsilon_m: 10.0,
        }
    }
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

    fn prune_gpx_export(&self) -> bool {
        self.prune_gpx_export_enabled
    }

    fn set_prune_gpx_export(&mut self, value: bool) {
        self.prune_gpx_export_enabled = value;
        self.settings_changed();
    }

    fn prune_gpx_epsilon(&self) -> f64 {
        self.prune_gpx_epsilon_m
    }

    fn set_prune_gpx_epsilon(&mut self, value: f64) {
        self.prune_gpx_epsilon_m = value.max(1.0);
        self.settings_changed();
    }

    fn locations_count(&self) -> i32 {
        self.locations.len() as i32
    }

    fn locations_dirty(&self) -> bool {
        self.locations_dirty
    }

    fn courses_count(&self) -> i32 {
        self.courses.len() as i32
    }

    fn sync_activities_from(&self) -> bool { self.sync_activities_from }
    fn set_sync_activities_from(&mut self, v: bool) { self.sync_activities_from = v; self.settings_changed(); }
    fn sync_activities_to(&self) -> bool { self.sync_activities_to }
    fn set_sync_activities_to(&mut self, v: bool) { self.sync_activities_to = v; self.settings_changed(); }
    fn sync_locations_from(&self) -> bool { self.sync_locations_from }
    fn set_sync_locations_from(&mut self, v: bool) { self.sync_locations_from = v; self.settings_changed(); }
    fn sync_locations_to(&self) -> bool { self.sync_locations_to }
    fn set_sync_locations_to(&mut self, v: bool) { self.sync_locations_to = v; self.settings_changed(); }
    fn sync_courses_from(&self) -> bool { self.sync_courses_from }
    fn set_sync_courses_from(&mut self, v: bool) { self.sync_courses_from = v; self.settings_changed(); }
    fn sync_courses_to(&self) -> bool { self.sync_courses_to }
    fn set_sync_courses_to(&mut self, v: bool) { self.sync_courses_to = v; self.settings_changed(); }

    fn sync_status(&self) -> String {
        let act = std::fs::read_dir(self.data_dir.join("activities"))
            .map(|d| d.flatten().filter(|e| e.path().extension().map_or(false, |e| e.eq_ignore_ascii_case("fit"))).count())
            .unwrap_or(0);
        let loc = if self.data_dir.join("locations").join("LCTNS.FIT").exists() { 1 } else { 0 };
        let cou = std::fs::read_dir(self.data_dir.join("courses"))
            .map(|d| d.flatten().filter(|e| e.path().extension().map_or(false, |e| e.eq_ignore_ascii_case("fit"))).count())
            .unwrap_or(0);
        format!("Activities: {} · Locations: {} · Courses: {}", act, loc, cou)
    }

    fn device_firmware(&self) -> String {
        self.device_firmware.clone()
    }

    fn device_serial(&self) -> String {
        self.device_serial.clone()
    }

    fn device_battery(&self) -> i32 {
        self.device_battery
    }

    fn device_name(&self) -> String {
        self.device_name.clone()
    }

    fn device_hardware_version(&self) -> String {
        self.device_hardware_version.clone()
    }

    fn user_weight(&self) -> f64 {
        self.user_weight
    }

    fn user_height(&self) -> f64 {
        self.user_height
    }

    fn user_resting_hr(&self) -> i32 {
        self.user_resting_hr
    }

    fn user_gender(&self) -> String {
        self.user_gender.clone()
    }

    fn user_age(&self) -> i32 {
        self.user_age
    }

    fn user_wake_time(&self) -> String {
        self.user_wake_time.clone()
    }

    fn user_sleep_time(&self) -> String {
        self.user_sleep_time.clone()
    }

    /// Check for connected Garmin watch via USB.
    fn check_watch(&mut self) {
        match crate::mount::find_garmin_mount() {
            Some(path) => {
                eprintln!("[bridge] check_watch: found mount at {}, current state: {}",
                    path.display(), self.mount_path.is_some());
                if self.mount_path.is_none() {
                    eprintln!("[bridge] check_watch: transitioning to connected");
                    self.mount_path = Some(path);
                    self.watch_changed();
                }
            }
            None => {
                // Try to auto-mount the watch via UDisks2
                if self.auto_mount_watch() {
                    // Re-scan after mount attempt
                    if let Some(path) = crate::mount::find_garmin_mount() {
                        eprintln!("[bridge] check_watch: auto-mounted, found at {}", path.display());
                        self.mount_path = Some(path);
                        self.watch_changed();
                        return;
                    }
                }
                eprintln!("[bridge] check_watch: no mount found, current state: {}",
                    self.mount_path.is_some());
                if self.mount_path.is_some() {
                    eprintln!("[bridge] check_watch: transitioning to disconnected");
                    self.mount_path = None;
                    self.watch_changed();
                }
            }
        }
    }

    /// Try to auto-mount the Garmin watch via UDisks2 D-Bus.
    fn auto_mount_watch(&self) -> bool {
        let garmin_link = std::path::Path::new("/dev/disk/by-label/GARMIN");
        if !garmin_link.exists() {
            return false;
        }
        let device = match std::fs::canonicalize(garmin_link) {
            Ok(p) => p.to_string_lossy().to_string(),
            Err(_) => return false,
        };
        eprintln!("[bridge] auto_mount_watch: found GARMIN at {}, mounting via D-Bus", device);

        match crate::dbus_mount::udisks_mount(&device) {
            Ok(path) => {
                eprintln!("[bridge] auto_mount_watch: mounted at {}", path);
                true
            }
            Err(e) => {
                eprintln!("[bridge] auto_mount_watch: error: {}", e);
                false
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
        self.locations_dirty = true;
        self.data_changed();
    }

    /// Remove a location by index.
    fn remove_location(&mut self, index: i32) {
        if index >= 0 && (index as usize) < self.locations.len() {
            self.locations.remove(index as usize);
            for (i, loc) in self.locations.iter_mut().enumerate() {
                loc.index = i as u16;
            }
            self.locations_dirty = true;
            self.data_changed();
        }
    }

    /// Ensure local data directories exist.
    fn ensure_data_dirs(&self) {
        let _ = std::fs::create_dir_all(self.data_dir.join("activities"));
        let _ = std::fs::create_dir_all(self.data_dir.join("locations"));
        let _ = std::fs::create_dir_all(self.data_dir.join("courses"));
    }

    /// Sync data from watch to local storage (based on sync settings).
    fn sync_from_watch(&mut self) -> bool {
        let mount = match self.mount_path.clone() {
            Some(m) => m,
            None => { self.error_occurred("Watch not connected".to_string()); return false; }
        };
        self.ensure_data_dirs();
        let mut synced_any = false;

        // Activities: copy .fit files from watch to local
        if self.sync_activities_from {
            let src = mount.join("GARMIN").join("ACTIVITY");
            let dst = self.data_dir.join("activities");
            if src.exists() {
                if let Ok(entries) = std::fs::read_dir(&src) {
                    let mut copied = 0;
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if path.extension().map_or(false, |e| e.eq_ignore_ascii_case("fit")) {
                            let fname = path.file_name().unwrap();
                            let target = dst.join(fname);
                            if !target.exists() {
                                if std::fs::copy(&path, &target).is_ok() { copied += 1; }
                            }
                        }
                    }
                    if copied > 0 { synced_any = true; }
                }
            }
        }

        // Locations: copy LCTNS.FIT
        if self.sync_locations_from {
            let src = mount.join("GARMIN").join("LOCATION").join("LCTNS.FIT");
            if src.exists() {
                let dst = self.data_dir.join("locations").join("LCTNS.FIT");
                if std::fs::copy(&src, &dst).is_ok() {
                    self.load_locations_from_local();
                    synced_any = true;
                }
            }
        }

        // Courses: copy .fit files
        if self.sync_courses_from {
            let src = mount.join("GARMIN").join("COURSES");
            let dst = self.data_dir.join("courses");
            if src.exists() {
                if let Ok(entries) = std::fs::read_dir(&src) {
                    let mut copied = 0;
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if path.extension().map_or(false, |e| e.eq_ignore_ascii_case("fit")) {
                            let fname = path.file_name().unwrap();
                            let target = dst.join(fname);
                            if !target.exists() {
                                if std::fs::copy(&path, &target).is_ok() { copied += 1; }
                            }
                        }
                    }
                    if copied > 0 { synced_any = true; }
                }
            }
        }

        self.data_changed();
        synced_any
    }

    /// Sync data from local storage to watch (based on sync settings).
    fn sync_to_watch(&mut self) -> bool {
        let mount = match self.mount_path.clone() {
            Some(m) => m,
            None => { self.error_occurred("Watch not connected".to_string()); return false; }
        };
        self.ensure_data_dirs();
        let mut synced_any = false;

        // Activities: copy local .fit files to watch
        if self.sync_activities_to {
            let src = self.data_dir.join("activities");
            let dst = mount.join("GARMIN").join("NEWFILES");
            if !dst.exists() { let _ = std::fs::create_dir_all(&dst); }
            if src.exists() {
                if let Ok(entries) = std::fs::read_dir(&src) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if path.extension().map_or(false, |e| e.eq_ignore_ascii_case("fit")) {
                            let fname = path.file_name().unwrap();
                            let target = dst.join(fname);
                            if !target.exists() {
                                if std::fs::copy(&path, &target).is_ok() { synced_any = true; }
                            }
                        }
                    }
                }
            }
        }

        // Locations: copy LCTNS.FIT to watch
        if self.sync_locations_to {
            let src = self.data_dir.join("locations").join("LCTNS.FIT");
            if src.exists() {
                let dst = mount.join("GARMIN").join("NEWFILES");
                if !dst.exists() { let _ = std::fs::create_dir_all(&dst); }
                if std::fs::copy(&src, dst.join("LCTNS.FIT")).is_ok() {
                    synced_any = true;
                }
            }
        }

        // Courses: copy local .fit files to watch
        if self.sync_courses_to {
            let src = self.data_dir.join("courses");
            let dst = mount.join("GARMIN").join("NEWFILES");
            if !dst.exists() { let _ = std::fs::create_dir_all(&dst); }
            if src.exists() {
                if let Ok(entries) = std::fs::read_dir(&src) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if path.extension().map_or(false, |e| e.eq_ignore_ascii_case("fit")) {
                            let fname = path.file_name().unwrap();
                            let target = dst.join(fname);
                            if !target.exists() {
                                if std::fs::copy(&path, &target).is_ok() { synced_any = true; }
                            }
                        }
                    }
                }
            }
        }

        synced_any
    }

    /// Load locations from local data directory.
    fn load_locations_from_local(&mut self) -> bool {
        let path = self.data_dir.join("locations").join("LCTNS.FIT");
        if path.exists() {
            self.load_locations(path.to_string_lossy().to_string())
        } else {
            false
        }
    }

    /// Load activity files from local data directory.
    fn load_activities(&mut self) -> bool {
        self.ensure_data_dirs();
        let activity_dir = self.data_dir.join("activities");
        if !activity_dir.exists() || std::fs::read_dir(&activity_dir).map_or(true, |mut d| d.next().is_none()) {
            // Fall back to watch if local is empty and watch is connected
            if let Some(ref mount) = self.mount_path {
                let watch_dir = mount.join("GARMIN").join("ACTIVITY");
                if watch_dir.exists() {
                    return self.load_activities_from_dir(&watch_dir);
                }
            }
            return false;
        }
        self.load_activities_from_dir(&activity_dir)
    }

    fn load_activities_from_dir(&mut self, activity_dir: &std::path::Path) -> bool {
        self.activities.clear();
        self.activity_points_cache.clear();
        self.loading_activities = true;

        let pending = self.pending_activities.clone();
        let dir = activity_dir.to_path_buf();

        std::thread::spawn(move || {
            match std::fs::read_dir(&dir) {
                    Ok(entries) => {
                        let mut fit_files: Vec<_> = entries.flatten()
                            .filter(|e| e.path().extension().map_or(false, |e| e.eq_ignore_ascii_case("fit")))
                            .map(|e| e.path())
                            .collect();
                        // Sort by modification time, newest first
                        fit_files.sort_by(|a, b| {
                            let ta = std::fs::metadata(a).and_then(|m| m.modified()).ok();
                            let tb = std::fs::metadata(b).and_then(|m| m.modified()).ok();
                            tb.cmp(&ta)
                        });

                        for path in fit_files {
                            if let Ok(data) = std::fs::read(&path) {
                                if let Ok((points, laps, events)) = retrofit_core::convert::parse_activity(&data) {
                                    let filename = path.file_name()
                                        .map(|f| f.to_string_lossy().to_string())
                                        .unwrap_or_default();
                                    let summary = retrofit_core::convert::summarize_activity(&filename, &points, &laps);
                                    if let Ok(mut vec) = pending.lock() {
                                        vec.push((summary, points, events));
                                    }
                                }
                            }
                        }
                    }
                    Err(_) => {}
                }
                // Sentinel: loading complete
                if let Ok(mut vec) = pending.lock() {
                    vec.push((retrofit_core::convert::ActivitySummary {
                        filename: String::new(),
                        start_time_unix: 0,
                        duration_s: 0.0,
                        distance_m: 0.0,
                        avg_speed_ms: 0.0,
                        max_speed_ms: 0.0,
                        avg_heart_rate: None,
                        max_heart_rate: None,
                        elevation_gain_m: 0.0,
                        elevation_loss_m: 0.0,
                        lap_count: 0,
                    }, Vec::new(), Vec::new()));
                }
            });
        true
    }

    fn flush_activities(&mut self) -> bool {
        let mut changed = false;
        if let Ok(mut pending) = self.pending_activities.lock() {
            while let Some((summary, points, events)) = pending.pop() {
                if summary.filename.is_empty() && summary.start_time_unix == 0 {
                    // Sentinel: loading complete — sort by start time, newest first
                    self.loading_activities = false;
                    let mut paired: Vec<_> = self.activities.drain(..)
                        .zip(self.activity_points_cache.drain(..))
                        .zip(self.activity_events_cache.drain(..))
                        .map(|((s, p), e)| (s, p, e))
                        .collect();
                    paired.sort_by(|a, b| b.0.start_time_unix.cmp(&a.0.start_time_unix));
                    for (s, p, e) in paired {
                        self.activities.push(s);
                        self.activity_points_cache.push(p);
                        self.activity_events_cache.push(e);
                    }
                    changed = true;
                    continue;
                }
                self.activities.push(summary);
                self.activity_points_cache.push(points);
                self.activity_events_cache.push(events);
                changed = true;
            }
        }
        if changed {
            self.data_changed();
        }
        changed
    }

    fn is_loading_activities(&self) -> bool {
        self.loading_activities
    }

    /// Get number of loaded activities.
    fn activity_count(&self) -> i32 {
        self.activities.len() as i32
    }

    /// Get activity summary as a QVariantMap for QML.
    fn activity_summary(&self, index: i32) -> QVariantMap {
        let mut map = QVariantMap::default();
        if let Some(act) = self.activities.get(index as usize) {
            map.insert("filename".into(), act.filename.to_qvariant());
            map.insert("start_time".into(), (act.start_time_unix as f64).to_qvariant());
            map.insert("duration_s".into(), act.duration_s.to_qvariant());
            map.insert("distance_m".into(), act.distance_m.to_qvariant());
            map.insert("avg_speed_ms".into(), act.avg_speed_ms.to_qvariant());
            map.insert("max_speed_ms".into(), act.max_speed_ms.to_qvariant());
            map.insert("avg_hr".into(), act.avg_heart_rate.unwrap_or(0.0).to_qvariant());
            map.insert("max_hr".into(), act.max_heart_rate.map(|h| h as f64).unwrap_or(0.0).to_qvariant());
            map.insert("elevation_gain".into(), act.elevation_gain_m.to_qvariant());
            map.insert("elevation_loss".into(), act.elevation_loss_m.to_qvariant());
            map.insert("lap_count".into(), (act.lap_count as i32).to_qvariant());
        }
        map
    }

    /// Get activity track points as a QVariantList for map rendering.
    fn activity_points(&self, index: i32) -> QVariantList {
        let mut list = QVariantList::default();
        if let Some(points) = self.activity_points_cache.get(index as usize) {
            for p in points {
                let mut map = QVariantMap::default();
                map.insert("lat".into(), p.lat_deg.to_qvariant());
                map.insert("lon".into(), p.lon_deg.to_qvariant());
                map.insert("speed".into(), p.speed.unwrap_or(0.0).to_qvariant());
                map.insert("hr".into(), (p.heart_rate.unwrap_or(0) as f64).to_qvariant());
                map.insert("elevation".into(), p.elevation_m.unwrap_or(0.0).to_qvariant());
                map.insert("temperature".into(), (p.temperature.unwrap_or(0) as f64).to_qvariant());
                map.insert("cadence".into(), (p.cadence.unwrap_or(0) as f64).to_qvariant());
                map.insert("timestamp".into(), (p.timestamp_unix.unwrap_or(0) as f64).to_qvariant());
                for (key, &val) in &p.extras {
                    map.insert(key.clone().into(), val.to_qvariant());
                }
                list.push(map.to_qvariant());
            }
        }
        list
    }

    /// Get metric registry definitions for QML.
    fn metric_registry(&self) -> QVariantList {
        use retrofit_core::convert::metric_registry::{metrics, MetricSource};
        let mut list = QVariantList::default();
        for m in metrics().iter() {
            let mut map = QVariantMap::default();
            map.insert("key".into(), m.key.to_string().to_qvariant());
            map.insert("label".into(), m.label.to_string().to_qvariant());
            map.insert("unit".into(), m.unit.to_string().to_qvariant());
            map.insert("color".into(), m.color.to_string().to_qvariant());
            let cat = match m.category {
                retrofit_core::convert::metric_registry::MetricCategory::Cardio => "Cardio",
                retrofit_core::convert::metric_registry::MetricCategory::Pace => "Pace",
                retrofit_core::convert::metric_registry::MetricCategory::Power => "Power",
                retrofit_core::convert::metric_registry::MetricCategory::Elevation => "Elevation",
                retrofit_core::convert::metric_registry::MetricCategory::Environment => "Environment",
            };
            map.insert("category".into(), cat.to_string().to_qvariant());
            map.insert("displayScale".into(), m.display_scale.to_qvariant());
            let is_core = matches!(m.source, MetricSource::CoreField(_));
            map.insert("isCore".into(), is_core.to_qvariant());
            let mut stops = QVariantList::default();
            for &(val, col) in m.color_stops {
                let mut pair = QVariantList::default();
                pair.push(val.to_qvariant());
                pair.push(col.to_string().to_qvariant());
                stops.push(pair.to_qvariant());
            }
            map.insert("colorStops".into(), stops.to_qvariant());
            list.push(map.to_qvariant());
        }
        list
    }

    /// Get activity events as a QVariantList for QML.
    fn activity_events(&self, index: i32) -> QVariantList {
        let mut list = QVariantList::default();
        if let Some(events) = self.activity_events_cache.get(index as usize) {
            for e in events {
                let mut map = QVariantMap::default();
                map.insert("timestamp".into(), (e.timestamp_unix as f64).to_qvariant());
                map.insert("eventType".into(), (e.event_type as f64).to_qvariant());
                map.insert("eventAction".into(), (e.event_action as f64).to_qvariant());
                if let Some(d) = e.data {
                    map.insert("data".into(), (d as f64).to_qvariant());
                }
                list.push(map.to_qvariant());
            }
        }
        list
    }

    /// Export an activity to GPX format.
    fn export_activity_gpx(&self, index: i32, path: String) -> bool {
        if let (Some(points), Some(summary)) = (
            self.activity_points_cache.get(index as usize),
            self.activities.get(index as usize),
        ) {
            let export_points = if self.prune_gpx_export_enabled {
                let original = points.len();
                let pruned = retrofit_core::convert::prune_points(points, self.prune_gpx_epsilon_m);
                self.error_occurred(format!("Pruned: {} -> {} points (epsilon={}m)", original, pruned.len(), self.prune_gpx_epsilon_m));
                pruned
            } else {
                points.clone()
            };
            let gpx = retrofit_core::convert::activity_to_gpx(&summary.filename, &export_points, &[]);
            match retrofit_core::gpx::write_gpx(&gpx) {
                Ok(xml) => {
                    if std::fs::write(&path, xml).is_ok() {
                        self.error_occurred(format!("Exported to {}", path));
                        true
                    } else {
                        self.error_occurred(format!("Failed to write {}", path));
                        false
                    }
                }
                Err(e) => {
                    self.error_occurred(format!("GPX export error: {}", e));
                    false
                }
            }
        } else {
            self.error_occurred("Activity not found".to_string());
            false
        }
    }

    /// Export an activity track points as CSV.
    fn export_activity_csv(&self, index: i32, path: String) -> bool {
        if let Some(points) = self.activity_points_cache.get(index as usize) {
            let mut csv = String::from("timestamp,lat,lon,elevation,speed,heart_rate,cadence,temperature,distance_m\n");
            for p in points {
                csv.push_str(&format!(
                    "{},{},{},{},{},{},{},{},{}\n",
                    p.timestamp_unix.unwrap_or(0),
                    p.lat_deg,
                    p.lon_deg,
                    p.elevation_m.unwrap_or(0.0),
                    p.speed.unwrap_or(0.0),
                    p.heart_rate.unwrap_or(0),
                    p.cadence.unwrap_or(0),
                    p.temperature.unwrap_or(0),
                    p.distance_m.unwrap_or(0.0),
                ));
            }
            if std::fs::write(&path, csv).is_ok() {
                self.error_occurred(format!("Exported CSV to {}", path));
                true
            } else {
                self.error_occurred(format!("Failed to write {}", path));
                false
            }
        } else {
            self.error_occurred("Activity not found".to_string());
            false
        }
    }

    /// Export an activity as a FIT course file.
    fn export_activity_course(&self, index: i32, path: String) -> bool {
        if let (Some(points), Some(summary)) = (
            self.activity_points_cache.get(index as usize),
            self.activities.get(index as usize),
        ) {
            let epsilon = if self.prune_gpx_export_enabled {
                self.prune_gpx_epsilon_m
            } else {
                0.0
            };
            let original = points.len();
            match retrofit_core::convert::activity_to_course_fit(&summary.filename, points, epsilon) {
                Ok(fit_bytes) => {
                    let pruned_info = if epsilon > 0.0 {
                        let pruned = retrofit_core::convert::prune_points(points, epsilon);
                        format!(" ({} -> {} points)", original, pruned.len())
                    } else {
                        String::new()
                    };
                    if std::fs::write(&path, &fit_bytes).is_ok() {
                        self.error_occurred(format!("Exported course to {}{}", path, pruned_info));
                        true
                    } else {
                        self.error_occurred(format!("Failed to write {}", path));
                        false
                    }
                }
                Err(e) => {
                    self.error_occurred(format!("Course export error: {}", e));
                    false
                }
            }
        } else {
            self.error_occurred("Activity not found".to_string());
            false
        }
    }

    /// Search for places using Nominatim (OpenStreetMap geocoding).
    fn search_places(&self, query: String) -> QVariantList {
        let mut list = QVariantList::default();
        if query.trim().is_empty() {
            return list;
        }

        // Check if query looks like coordinates (e.g., "52.52,13.40" or "52.52 13.40")
        let coord_parts: Vec<&str> = if query.contains(',') {
            query.split(',').map(|s| s.trim()).collect()
        } else {
            query.split_whitespace().collect()
        };
        if coord_parts.len() == 2 {
            if let (Ok(lat), Ok(lon)) = (coord_parts[0].parse::<f64>(), coord_parts[1].parse::<f64>()) {
                if lat >= -90.0 && lat <= 90.0 && lon >= -180.0 && lon <= 180.0 {
                    let mut map = QVariantMap::default();
                    map.insert("displayName".into(), format!("{}, {}", lat, lon).to_qvariant());
                    map.insert("lat".into(), lat.to_qvariant());
                    map.insert("lon".into(), lon.to_qvariant());
                    list.push(map.to_qvariant());
                    return list;
                }
            }
        }

        // Use Nominatim for address search
        let url = format!(
            "https://nominatim.openstreetmap.org/search?q={}&format=json&limit=5&addressdetails=1",
            urlencoding::encode(&query)
        );
        let response = minreq::get(&url)
            .with_header("User-Agent", "harbour-retrofit/0.1")
            .with_timeout(5)
            .send();

        match response {
            Ok(resp) => {
                if let Ok(body) = resp.as_str() {
                    if let Ok(results) = serde_json::from_str::<serde_json::Value>(body) {
                        if let Some(arr) = results.as_array() {
                            for item in arr {
                                let display_name = item["display_name"].as_str().unwrap_or("").to_string();
                                let lat = item["lat"].as_str().unwrap_or("0").parse::<f64>().unwrap_or(0.0);
                                let lon = item["lon"].as_str().unwrap_or("0").parse::<f64>().unwrap_or(0.0);
                                let mut map = QVariantMap::default();
                                map.insert("displayName".into(), display_name.to_qvariant());
                                map.insert("lat".into(), lat.to_qvariant());
                                map.insert("lon".into(), lon.to_qvariant());
                                list.push(map.to_qvariant());
                            }
                        }
                    }
                }
            }
            Err(e) => {
                self.error_occurred(format!("Search error: {}", e));
            }
        }
        list
    }

    /// Get course details as a QVariantMap for QML.
    fn course_details(&self, index: i32) -> QVariantMap {
        let mut map = QVariantMap::default();
        if let Some((name, points)) = self.courses.get(index as usize) {
            map.insert("name".into(), name.to_qvariant());
            let mut pts = QVariantList::default();
            for p in points {
                let mut m = QVariantMap::default();
                m.insert("lat".into(), p.lat_deg.to_qvariant());
                m.insert("lon".into(), p.lon_deg.to_qvariant());
                pts.push(m.to_qvariant());
            }
            map.insert("points".into(), pts.to_qvariant());
        }
        map
    }

    /// Get all location coordinates for map overview.
    fn all_location_coords(&self) -> QVariantList {
        let mut list = QVariantList::default();
        for loc in &self.locations {
            let mut map = QVariantMap::default();
            map.insert("name".into(), loc.name.to_qvariant());
            map.insert("lat".into(), loc.lat_deg.to_qvariant());
            map.insert("lon".into(), loc.lon_deg.to_qvariant());
            list.push(map.to_qvariant());
        }
        list
    }

    /// Add a new course from map-placed points.
    fn add_course(&mut self, name: String, points: QVariantList) -> bool {
        let mut course_points = Vec::new();
        let mut i = 0;
        for pt in &points {
            let map = pt.to_qvariantmap();
            let lat = f64::from_qvariant(map.value("lat".into(), QVariant::default()))
                .unwrap_or(0.0);
            let lon = f64::from_qvariant(map.value("lon".into(), QVariant::default()))
                .unwrap_or(0.0);
            course_points.push(CoursePoint {
                name: format!("WP{}", i + 1),
                lat_deg: lat,
                lon_deg: lon,
                timestamp_unix: 0,
                distance_m: 0,
            });
            i += 1;
        }
        self.courses.push((name, course_points));
        self.data_changed();
        true
    }

    /// Load courses from local data directory (falls back to watch if local is empty).
    fn load_courses(&mut self) -> bool {
        self.ensure_data_dirs();
        let courses_dir = self.data_dir.join("courses");
        let dir = if courses_dir.exists() && std::fs::read_dir(&courses_dir).map_or(false, |mut d| d.next().is_some()) {
            courses_dir
        } else if let Some(ref mount) = self.mount_path {
            mount.join("GARMIN").join("COURSES")
        } else {
            return false;
        };
        if !dir.exists() { return false; }
        match std::fs::read_dir(&dir) {
            Ok(entries) => {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().map_or(false, |e| e.eq_ignore_ascii_case("fit")) {
                        if let Ok(data) = std::fs::read(&path) {
                            if let Ok((name, points)) = retrofit_core::course::parse_course(&data) {
                                if !points.is_empty() {
                                    self.courses.push((name, points));
                                }
                            }
                        }
                    }
                }
                self.data_changed();
                true
            }
            Err(_) => false,
        }
    }

    /// Load device info and user profile from watch.
    fn load_device_info(&mut self) -> bool {
        if let Some(ref mount) = self.mount_path {
            // Read SETTINGS.FIT for user profile + device name
            let settings_path = mount.join("GARMIN").join("SETTINGS").join("SETTINGS.FIT");
            if settings_path.exists() {
                if let Ok(data) = std::fs::read(&settings_path) {
                    struct SettingsCallback {
                        weight: u16,
                        height: u16,
                        age: u8,
                        resting_hr: u8,
                        gender: u8,
                        wake_time: u32,
                        sleep_time: u32,
                        device_name: String,
                    }
                    impl retrofit_core::fit::parser::FitParserCallback for SettingsCallback {
                        fn on_message(&mut self, global_msg_num: u16, message: &retrofit_core::fit::message::DataMessage) {
                            if global_msg_num == 3 { // USER_PROFILE
                                if let Some(v) = message.get(1) { if let Some(g) = v.as_u8() { self.gender = g; } }
                                if let Some(v) = message.get(2) { if let Some(a) = v.as_u8() { self.age = a; } }
                                if let Some(v) = message.get(3) {
                                    if let Some(h) = v.as_u8() { self.height = h as u16; }
                                    else if let Some(h) = v.as_u16() { self.height = h; }
                                }
                                if let Some(v) = message.get(4) { if let Some(w) = v.as_u16() { self.weight = w; } }
                                if let Some(v) = message.get(8) { if let Some(hr) = v.as_u8() { self.resting_hr = hr; } }
                                if let Some(v) = message.get(28) { if let Some(t) = v.as_u32() { self.wake_time = t; } }
                                if let Some(v) = message.get(29) { if let Some(t) = v.as_u32() { self.sleep_time = t; } }
                            }
                            if global_msg_num == 127 { // DEVICE_SETTINGS (Garmin extension)
                                if let Some(v) = message.get(3) {
                                    if let retrofit_core::fit::types::FitValue::String(s) = v {
                                        if !s.is_empty() { self.device_name = s.clone(); }
                                    }
                                }
                            }
                        }
                    }
                    let mut cb = SettingsCallback { weight: 0, height: 0, age: 0, resting_hr: 0, gender: 0, wake_time: 0, sleep_time: 0, device_name: String::new() };
                    if retrofit_core::fit::parser::parse_fit(&data, &mut cb).is_ok() {
                        self.user_weight = if cb.weight > 0 { cb.weight as f64 / 10.0 } else { 0.0 };
                        self.user_height = cb.height as f64;
                        self.user_resting_hr = cb.resting_hr as i32;
                        self.user_age = cb.age as i32;
                        self.user_gender = if cb.gender == 1 { "Male".to_string() } else if cb.gender == 0 { "Female".to_string() } else { String::new() };
                        self.user_wake_time = if cb.wake_time > 0 && cb.wake_time < 86400 {
                            format!("{:02}:{:02}", cb.wake_time / 3600, (cb.wake_time % 3600) / 60)
                        } else { String::new() };
                        self.user_sleep_time = if cb.sleep_time > 0 && cb.sleep_time < 86400 {
                            format!("{:02}:{:02}", cb.sleep_time / 3600, (cb.sleep_time % 3600) / 60)
                        } else { String::new() };
                        if !cb.device_name.is_empty() {
                            self.device_name = cb.device_name;
                        }
                    }
                }
            }

            // Read DEVICE.FIT for hardware version and battery
            let device_fit_path = mount.join("GARMIN").join("DEVICE.FIT");
            if device_fit_path.exists() {
                if let Ok(data) = std::fs::read(&device_fit_path) {
                    struct DeviceFitCallback {
                        hardware_version: u8,
                        battery_level: u8,
                        battery_voltage: u16,
                        battery_status: u8,
                        serial: u32,
                        product: u16,
                        software_version: u16,
                    }
                    impl retrofit_core::fit::parser::FitParserCallback for DeviceFitCallback {
                        fn on_message(&mut self, global_msg_num: u16, message: &retrofit_core::fit::message::DataMessage) {
                            if global_msg_num == 0 { // FILE_ID
                                if let Some(v) = message.get(3) { if let Some(s) = v.as_u32() { self.serial = s; } }
                                if let Some(v) = message.get(2) { if let Some(p) = v.as_u16() { self.product = p; } }
                            }
                            if global_msg_num == 49 { // FILE_CREATOR
                                if let Some(v) = message.get(0) { if let Some(s) = v.as_u16() { self.software_version = s; } }
                            }
                            if global_msg_num == 23 { // DEVICE_INFO
                                if let Some(v) = message.get(6) { if let Some(h) = v.as_u8() { self.hardware_version = h; } }
                                if let Some(v) = message.get(32) { if let Some(b) = v.as_u8() { self.battery_level = b; } }
                                if let Some(v) = message.get(10) { if let Some(v) = v.as_u16() { self.battery_voltage = v; } }
                                if let Some(v) = message.get(11) { if let Some(s) = v.as_u8() { self.battery_status = s; } }
                            }
                        }
                    }
                    let mut cb = DeviceFitCallback { hardware_version: 0, battery_level: 0, battery_voltage: 0, battery_status: 0, serial: 0, product: 0, software_version: 0 };
                    if retrofit_core::fit::parser::parse_fit(&data, &mut cb).is_ok() {
                        if cb.hardware_version > 0 {
                            self.device_hardware_version = format!("v{}", cb.hardware_version);
                        }
                        if cb.battery_level > 0 && cb.battery_level <= 100 {
                            self.device_battery = cb.battery_level as i32;
                        } else if cb.battery_voltage > 0 {
                            self.device_battery = (cb.battery_voltage as f64 / 256.0 * 100.0) as i32;
                            if self.device_battery > 100 { self.device_battery = 100; }
                        }
                        // Also use DEVICE.FIT for serial/product if not yet set from activity files
                        if self.device_serial.is_empty() || self.device_serial == "Unknown" {
                            if cb.serial > 0 { self.device_serial = format!("{}", cb.serial); }
                        }
                    }
                }
            }

            // Try activity files for device info
            let mut paths: Vec<PathBuf> = Vec::new();
            let activity_dir = mount.join("GARMIN").join("ACTIVITY");
            if let Ok(entries) = std::fs::read_dir(&activity_dir) {
                for entry in entries.flatten().take(3) {
                    let path = entry.path();
                    if path.extension().map_or(false, |e| e.eq_ignore_ascii_case("fit")) {
                        paths.push(path);
                    }
                }
            }
            let lctns = mount.join("GARMIN").join("LOCATION").join("LCTNS.FIT");
            if lctns.exists() {
                paths.push(lctns);
            }

            for path in &paths {
                if let Ok(data) = std::fs::read(path) {
                    struct DeviceCallback {
                        serial: u32,
                        product: u16,
                        manufacturer: u16,
                        software_version: u16,
                    }
                    impl retrofit_core::fit::parser::FitParserCallback for DeviceCallback {
                        fn on_message(&mut self, global_msg_num: u16, message: &retrofit_core::fit::message::DataMessage) {
                            match global_msg_num {
                                0 => { // FILE_ID
                                    if let Some(v) = message.get(3) { if let Some(s) = v.as_u32() { self.serial = s; } }
                                    if let Some(v) = message.get(2) { if let Some(p) = v.as_u16() { self.product = p; } }
                                    if let Some(v) = message.get(1) { if let Some(m) = v.as_u16() { self.manufacturer = m; } }
                                }
                                49 => { // FILE_CREATOR
                                    if let Some(v) = message.get(0) { if let Some(s) = v.as_u16() { self.software_version = s; } }
                                }
                                _ => {}
                            }
                        }
                    }
                    let mut cb = DeviceCallback { serial: 0, product: 0, manufacturer: 0, software_version: 0 };
                    if retrofit_core::fit::parser::parse_fit(&data, &mut cb).is_ok() {
                        self.device_serial = if cb.serial > 0 { format!("{}", cb.serial) } else { "Unknown".to_string() };
                        let product_name = match cb.product {
                            // Fenix
                            2050 => "Fenix 5S",
                            2173 => "Fenix 5",
                            2174 => "Fenix 5X",
                            2691 => "Fenix 6S",
                            2697 => "Fenix 6",
                            2713 => "Fenix 6X",
                            3108 => "Fenix 7S",
                            3109 => "Fenix 7",
                            3110 => "Fenix 7X",
                            3930 => "Fenix 8",
                            3931 => "Fenix 8S",
                            3932 => "Fenix 8X",
                            // Epix
                            3943 => "Epix Gen 2",
                            // Forerunner
                            1018 => "Forerunner 235",
                            1199 => "Forerunner 245",
                            1325 => "Forerunner 255",
                            1446 => "Forerunner 265",
                            1567 => "Forerunner 955",
                            1652 => "Forerunner 965",
                            2337 => "Forerunner 55",
                            2348 => "Forerunner 45S",
                            2398 => "Forerunner 645",
                            2413 => "Forerunner 735XT",
                            2431 => "Forerunner 745",
                            2432 => "Forerunner 935",
                            2604 => "Forerunner 945",
                            // Venu
                            2889 => "Venu",
                            2890 => "Venu SQ",
                            3005 => "Venu 2",
                            3006 => "Venu 2S",
                            3007 => "Venu 2 Plus",
                            3321 => "Venu 3",
                            3322 => "Venu 3S",
                            // Vivoactive
                            2347 => "Vivoactive 4S",
                            // Instinct
                            2605 => "Instinct 2",
                            2606 => "Instinct 2S",
                            2607 => "Instinct 2X",
                            _ => "Garmin Watch",
                        };
                        self.device_firmware = format!("{} v{}", product_name, cb.software_version as f64 / 100.0);
                        eprintln!("[bridge] load_device_info: serial={} product={} sw={}", cb.serial, cb.product, cb.software_version);
                        self.data_changed();
                        return true;
                    }
                }
            }
            self.data_changed();
            eprintln!("[bridge] load_device_info: no valid FIT file found");
            false
        } else {
            false
        }
    }

    /// Open Sailfish OS storage settings page via D-Bus.
    fn open_storage_settings(&self) {
        if let Err(e) = crate::dbus_mount::open_storage_settings() {
            eprintln!("[bridge] open_storage_settings: {}", e);
        }
    }

    /// Request a map tile download. Returns immediately; emits tile_ready when done.
    fn request_tile(&self, url: String) {
        // Derive cache path from URL
        let path_suffix = url
            .split("://")
            .nth(1)
            .map(|s| s.splitn(2, '/').nth(1).unwrap_or(s))
            .unwrap_or(&url)
            .to_string();
        let cache_path = self.tile_cache_dir.join(&path_suffix);

        // If cached and valid, nothing to do — take_tile will find it
        if Self::is_valid_tile_cache(&cache_path) {
            return;
        }

        // Remove corrupt cache entry if present
        if cache_path.exists() {
            let _ = std::fs::remove_file(&cache_path);
        }

        // Mark as pending
        {
            let mut pending = self.pending_tiles.lock().unwrap();
            if pending.contains_key(&url) {
                return; // already in-flight
            }
            pending.insert(url.clone(), None);
        }

        // Spawn background download
        let pending = self.pending_tiles.clone();
        let tile_cache_dir = self.tile_cache_dir.clone();
        let url_clone = url.clone();
        let log_path = self.tile_cache_dir.join("../tile-debug.log");
        std::thread::spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _ = std::fs::write(&log_path, format!("downloading: {}\n", url_clone));
                match minreq::get(&url_clone)
                    .with_header("User-Agent", "RetroFIT/0.1 (Sailfish OS; map tiles)")
                    .with_timeout(30)
                    .send()
                {
                    Ok(resp) => {
                        let bytes = resp.into_bytes();
                        let _ = std::fs::write(&log_path, format!("got {} bytes\n", bytes.len()));
                        let is_png = bytes.len() > 8
                            && bytes[0] == 0x89
                            && bytes[1] == 0x50
                            && bytes[2] == 0x4E
                            && bytes[3] == 0x47;
                        if !is_png {
                            let _ = std::fs::write(&log_path, format!("not PNG: {} bytes\n", bytes.len()));
                            return false;
                        }
                        let path = tile_cache_dir.join(&path_suffix);
                        if let Some(parent) = path.parent() {
                            let _ = std::fs::create_dir_all(parent);
                        }
                        match std::fs::write(&path, &bytes) {
                            Ok(_) => {
                                let mut map = pending.lock().unwrap();
                                map.insert(url_clone.clone(), Some(path.to_string_lossy().to_string()));
                                let _ = std::fs::write(&log_path, format!("saved: {}\n", path.display()));
                                return true;
                            }
                            Err(e) => {
                                let _ = std::fs::write(&log_path, format!("write failed: {}\n", e));
                            }
                        }
                        false
                    }
                    Err(e) => {
                        let _ = std::fs::write(&log_path, format!("download failed: {}\n", e));
                        false
                    }
                }
            }));
            match result {
                Ok(true) => {}
                Ok(false) => {
                    let mut map = pending.lock().unwrap();
                    map.insert(url_clone, None);
                }
                Err(e) => {
                    let _ = std::fs::write(&log_path, format!("panic: {:?}\n", e));
                    let mut map = pending.lock().unwrap();
                    map.insert(url_clone, None);
                }
            }
        });
    }

    /// Check if a cached tile file is valid (exists, non-empty, PNG header).
    fn is_valid_tile_cache(path: &PathBuf) -> bool {
        if !path.exists() {
            return false;
        }
        match std::fs::metadata(path) {
            Ok(m) => {
                if m.len() < 100 {
                    return false; // too small to be a real tile
                }
            }
            Err(_) => return false,
        }
        // Check PNG magic bytes
        match std::fs::read(path) {
            Ok(bytes) => {
                bytes.len() > 8
                    && bytes[0] == 0x89
                    && bytes[1] == 0x50
                    && bytes[2] == 0x4E
                    && bytes[3] == 0x47
            }
            Err(_) => false,
        }
    }

    /// Check if a tile is ready. Returns local path if available, empty string otherwise.
    /// For cached tiles, returns immediately. For in-flight downloads, checks the pending map.
    fn take_tile(&self, url: String) -> QString {
        // Check cache first
        let path_suffix = url
            .split("://")
            .nth(1)
            .map(|s| s.splitn(2, '/').nth(1).unwrap_or(s))
            .unwrap_or(&url);
        let cache_path = self.tile_cache_dir.join(path_suffix);
        let valid = Self::is_valid_tile_cache(&cache_path);
        let _ = std::fs::write(self.tile_cache_dir.join("debug.log"),
            format!("url={} suffix={} path={} exists={} valid={}\n",
                url, path_suffix, cache_path.display(), cache_path.exists(), valid));
        if valid {
            return cache_path.to_string_lossy().to_string().into();
        }
        // Check if download completed
        let mut map = self.pending_tiles.lock().unwrap();
        if let Some(Some(path)) = map.get(&url) {
            let result = path.clone();
            map.remove(&url);
            return result.into();
        }
        QString::default()
    }
}
