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
    auto_sync_from_watch: qt_property!(bool; READ auto_sync_from_watch WRITE set_auto_sync_from_watch NOTIFY auto_sync_from_watch_changed),
    device_firmware: qt_property!(String; READ device_firmware NOTIFY data_changed),
    device_serial: qt_property!(String; READ device_serial NOTIFY data_changed),
    device_battery: qt_property!(i32; READ device_battery NOTIFY data_changed),
    user_weight: qt_property!(f64; READ user_weight NOTIFY data_changed),
    user_height: qt_property!(f64; READ user_height NOTIFY data_changed),
    user_resting_hr: qt_property!(i32; READ user_resting_hr NOTIFY data_changed),
    user_gender: qt_property!(String; READ user_gender NOTIFY data_changed),

    // Signals
    watch_changed: qt_signal!(),
    data_changed: qt_signal!(),
    error_occurred: qt_signal!(message: String),
    auto_sync_from_watch_changed: qt_signal!(),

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

    // Internal state
    locations: Vec<LocationRecord>,
    courses: Vec<(String, Vec<CoursePoint>)>,
    activities: Vec<retrofit_core::convert::ActivitySummary>,
    activity_points_cache: Vec<Vec<ActivityPoint>>,
    mount_path: Option<PathBuf>,
    auto_sync_from_watch_enabled: bool,
    tile_cache_dir: PathBuf,
    pending_tiles: Arc<Mutex<std::collections::HashMap<String, Option<String>>>>,
    pending_activities: Arc<Mutex<Vec<(retrofit_core::convert::ActivitySummary, Vec<ActivityPoint>)>>>,
    loading_activities: bool,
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
            auto_sync_from_watch: Default::default(),
            watch_changed: Default::default(),
            data_changed: Default::default(),
            error_occurred: Default::default(),
            auto_sync_from_watch_changed: Default::default(),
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
            mount_path: Default::default(),
            auto_sync_from_watch_enabled: true,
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
            device_firmware: String::new(),
            device_serial: String::new(),
            device_battery: 0,
            user_weight: 0.0,
            user_height: 0.0,
            user_resting_hr: 0,
            user_gender: String::new(),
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

    fn locations_count(&self) -> i32 {
        self.locations.len() as i32
    }

    fn locations_dirty(&self) -> bool {
        self.locations_dirty
    }

    fn courses_count(&self) -> i32 {
        self.courses.len() as i32
    }

    fn auto_sync_from_watch(&self) -> bool {
        self.auto_sync_from_watch_enabled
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

    fn set_auto_sync_from_watch(&mut self, enabled: bool) {
        if self.auto_sync_from_watch_enabled != enabled {
            self.auto_sync_from_watch_enabled = enabled;
            self.auto_sync_from_watch_changed();
        }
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

    /// Sync locations from watch (read from GARMIN/LOCATION/LCTNS.FIT).
    fn sync_from_watch(&mut self) -> bool {
        if let Some(ref mount) = self.mount_path {
            let lctns_path = mount.join("GARMIN").join("LOCATION").join("LCTNS.FIT");
            if lctns_path.exists() {
                let result = self.load_locations(lctns_path.to_string_lossy().to_string());
                if result {
                    self.locations_dirty = false;
                }
                result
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
    fn sync_to_watch(&mut self) -> bool {
        if let Some(ref mount) = self.mount_path {
            let newfiles_dir = mount.join("GARMIN").join("NEWFILES");
            if !newfiles_dir.exists() {
                if let Err(e) = std::fs::create_dir_all(&newfiles_dir) {
                    self.error_occurred(format!("Failed to create NEWFILES directory: {}", e));
                    return false;
                }
            }
            let lctns_path = newfiles_dir.join("LCTNS.FIT");
            let result = self.save_locations(lctns_path.to_string_lossy().to_string());
            if result {
                self.locations_dirty = false;
                self.data_changed();
            }
            result
        } else {
            self.error_occurred("Watch not connected".to_string());
            false
        }
    }

    /// Load activity files from watch (GARMIN/Activity/*.fit).
    fn load_activities(&mut self) -> bool {
        if let Some(ref mount) = self.mount_path {
            let activity_dir = mount.join("GARMIN").join("ACTIVITY");
            if !activity_dir.exists() {
                self.error_occurred("Activity directory not found on watch".to_string());
                return false;
            }

            self.activities.clear();
            self.activity_points_cache.clear();
            self.loading_activities = true;

            let pending = self.pending_activities.clone();

            std::thread::spawn(move || {
                match std::fs::read_dir(&activity_dir) {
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
                                if let Ok((points, laps)) = retrofit_core::convert::parse_activity(&data) {
                                    let filename = path.file_name()
                                        .map(|f| f.to_string_lossy().to_string())
                                        .unwrap_or_default();
                                    let summary = retrofit_core::convert::summarize_activity(&filename, &points, &laps);
                                    if let Ok(mut vec) = pending.lock() {
                                        vec.push((summary, points));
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
                    }, Vec::new()));
                }
            });
            true
        } else {
            self.error_occurred("Watch not connected".to_string());
            false
        }
    }

    fn flush_activities(&mut self) -> bool {
        let mut changed = false;
        if let Ok(mut pending) = self.pending_activities.lock() {
            while let Some((summary, points)) = pending.pop() {
                if summary.filename.is_empty() && summary.start_time_unix == 0 {
                    // Sentinel: loading complete — sort by start time, newest first
                    self.loading_activities = false;
                    let mut paired: Vec<_> = self.activities.drain(..)
                        .zip(self.activity_points_cache.drain(..))
                        .collect();
                    paired.sort_by(|a, b| b.0.start_time_unix.cmp(&a.0.start_time_unix));
                    for (s, p) in paired {
                        self.activities.push(s);
                        self.activity_points_cache.push(p);
                    }
                    changed = true;
                    continue;
                }
                self.activities.push(summary);
                self.activity_points_cache.push(points);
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
                list.push(map.to_qvariant());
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

    /// Load courses from watch (GARMIN/COURSES/*.FIT).
    fn load_courses(&mut self) -> bool {
        if let Some(ref mount) = self.mount_path {
            let courses_dir = mount.join("GARMIN").join("COURSES");
            if !courses_dir.exists() {
                return false;
            }
            match std::fs::read_dir(&courses_dir) {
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
        } else {
            false
        }
    }

    /// Load device info and user profile from watch.
    fn load_device_info(&mut self) -> bool {
        if let Some(ref mount) = self.mount_path {
            // Try settings file first for user profile
            let settings_path = mount.join("GARMIN").join("SETTINGS").join("SETTINGS.FIT");
            if settings_path.exists() {
                if let Ok(data) = std::fs::read(&settings_path) {
                    struct SettingsCallback {
                        weight: u16,
                        height: u16,
                        age: u8,
                        resting_hr: u8,
                        gender: u8,
                    }
                    impl retrofit_core::fit::parser::FitParserCallback for SettingsCallback {
                        fn on_message(&mut self, global_msg_num: u16, message: &retrofit_core::fit::message::DataMessage) {
                            if global_msg_num == 3 { // USER_PROFILE
                                if let Some(v) = message.get(4) { if let Some(w) = v.as_u16() { self.weight = w; } }
                                if let Some(v) = message.get(5) {
                                    // Try uint8 first, then uint16
                                    if let Some(h) = v.as_u8() { self.height = h as u16; }
                                    else if let Some(h) = v.as_u16() { self.height = h; }
                                }
                                if let Some(v) = message.get(6) { if let Some(a) = v.as_u8() { self.age = a; } }
                                if let Some(v) = message.get(22) { if let Some(hr) = v.as_u8() { self.resting_hr = hr; } }
                                if let Some(v) = message.get(1) { if let Some(g) = v.as_u8() { self.gender = g; } }
                            }
                        }
                    }
                    let mut cb = SettingsCallback { weight: 0, height: 0, age: 0, resting_hr: 0, gender: 0 };
                    if retrofit_core::fit::parser::parse_fit(&data, &mut cb).is_ok() {
                        self.user_weight = if cb.weight > 0 { cb.weight as f64 / 10.0 } else { 0.0 };
                        self.user_height = cb.height as f64;
                        self.user_resting_hr = cb.resting_hr as i32;
                        self.user_gender = if cb.gender == 1 { "Male".to_string() } else if cb.gender == 0 { "Female".to_string() } else { String::new() };
                        eprintln!("[bridge] load_device_info: weight_raw={} height_raw={} resting_hr={} gender={}", cb.weight, cb.height, cb.resting_hr, cb.gender);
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
        let _ = std::process::Command::new("dbus-send")
            .args(&[
                "--session",
                "--type=method_call",
                "--dest=com.jolla.settings",
                "/com/jolla/settings",
                "com.jolla.settings.openPage",
                "string:storage",
            ])
            .spawn();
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
