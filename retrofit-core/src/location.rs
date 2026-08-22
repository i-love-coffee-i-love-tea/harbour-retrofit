use crate::fit::encoder::{EncodedMessage, FitEncoder};
use crate::fit::message::DataMessage;
use crate::fit::parser::{parse_fit, FitParserCallback};
use crate::fit::profile::{file_type, location_fields, manufacturer, mesg_num};
use crate::fit::types::FitValue;
use crate::fit_util;

/// A single location record (waypoint stored on the watch).
#[derive(Debug, Clone)]
pub struct LocationRecord {
    pub name: String,
    pub lat_deg: f64,
    pub lon_deg: f64,
    pub elevation_m: u16,
    pub index: u16,
}

impl LocationRecord {
    pub fn new(name: &str, lat_deg: f64, lon_deg: f64, elevation_m: u16, index: u16) -> Self {
        Self {
            name: name.to_string(),
            lat_deg,
            lon_deg,
            elevation_m,
            index,
        }
    }
}

/// Parse a LCTNS.FIT file and extract location records.
pub fn parse_locations(data: &[u8]) -> Result<Vec<LocationRecord>, String> {
    struct LocationCallback {
        locations: Vec<LocationRecord>,
    }

    impl FitParserCallback for LocationCallback {
        fn on_message(&mut self, global_msg_num: u16, message: &DataMessage) {
            if global_msg_num != mesg_num::LOCATION {
                return;
            }

            let name = message
                .get(location_fields::NAME)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();

            let lat_sc = message
                .get(location_fields::POSITION_LAT)
                .and_then(|v| v.as_i32())
                .unwrap_or(0);

            let lon_sc = message
                .get(location_fields::POSITION_LONG)
                .and_then(|v| v.as_i32())
                .unwrap_or(0);

            let alt_raw = message
                .get(location_fields::ALTITUDE)
                .and_then(|v| v.as_u16())
                .unwrap_or(0);

            let idx = message
                .get(location_fields::MESSAGE_INDEX)
                .and_then(|v| v.as_u16())
                .unwrap_or(0);

            let lat_deg = fit_util::semicircles_to_degrees(lat_sc);
            let lon_deg = fit_util::semicircles_to_degrees(lon_sc);
            let elevation_m = fit_util::fit_elevation_to_meters(alt_raw) as u16;

            self.locations
                .push(LocationRecord::new(&name, lat_deg, lon_deg, elevation_m, idx));
        }
    }

    let mut cb = LocationCallback {
        locations: Vec::new(),
    };
    parse_fit(data, &mut cb)?;
    Ok(cb.locations)
}

/// Encode location records into a FIT file (LCTNS.FIT format).
pub fn encode_locations(locations: &[LocationRecord]) -> Result<Vec<u8>, String> {
    let mut encoder = FitEncoder::new();

    // FileId message
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as u32;
    encoder.add_message(EncodedMessage::new(mesg_num::FILE_ID, vec![
        (0, FitValue::Enum(file_type::LOCATIONS)),
        (1, FitValue::Uint16(manufacturer::GARMIN)),
        (2, FitValue::Uint16(2050)), // Fenix 5S
        (3, FitValue::Uint32(0)),
        (4, FitValue::Uint32(now)),
        (5, FitValue::Uint16(0xFFFF)),
    ]));

    // FileCreator message
    encoder.add_message(EncodedMessage::new(mesg_num::FILE_CREATOR, vec![
        (0, FitValue::Uint16(240)),
        (1, FitValue::Uint8(255)),
    ]));

    // Location messages
    for loc in locations {
        let lat_sc = fit_util::degrees_to_semicircles(loc.lat_deg);
        let lon_sc = fit_util::degrees_to_semicircles(loc.lon_deg);
        let alt_raw = fit_util::meters_to_fit_elevation(loc.elevation_m as f64);

        encoder.add_message(EncodedMessage::new(mesg_num::LOCATION, vec![
            (location_fields::NAME, FitValue::String(loc.name.clone())),
            (location_fields::POSITION_LAT, FitValue::Sint32(lat_sc)),
            (location_fields::POSITION_LONG, FitValue::Sint32(lon_sc)),
            (location_fields::ALTITUDE, FitValue::Uint16(alt_raw)),
            (location_fields::MESSAGE_INDEX, FitValue::Uint16(loc.index)),
        ]));
    }

    encoder.assemble()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_lctns_fit() {
        let path = "/home/gobuki/garmin-sync/LCTNS.FIT";
        let data = match std::fs::read(path) {
            Ok(d) => d,
            Err(_) => {
                eprintln!("Skipping test: {} not found", path);
                return;
            }
        };

        let locations = parse_locations(&data).expect("Failed to parse LCTNS.FIT");
        assert!(!locations.is_empty(), "LCTNS.FIT should contain locations");

        for loc in &locations {
            assert!(!loc.name.is_empty(), "Location should have a name");
            assert!(
                loc.lat_deg >= -90.0 && loc.lat_deg <= 90.0,
                "Invalid latitude: {}",
                loc.lat_deg
            );
            assert!(
                loc.lon_deg >= -180.0 && loc.lon_deg <= 180.0,
                "Invalid longitude: {}",
                loc.lon_deg
            );
            println!(
                "  Location: {} ({}, {}) elev={}m idx={}",
                loc.name, loc.lat_deg, loc.lon_deg, loc.elevation_m, loc.index
            );
        }

        println!("Parsed {} locations from LCTNS.FIT", locations.len());
    }

    #[test]
    fn test_encode_and_reparse_locations() {
        let locations = vec![
            LocationRecord::new("Berlin HBF", 52.524844, 13.369741, 34, 0),
            LocationRecord::new("Brandenburger Tor", 52.516275, 13.377704, 38, 1),
        ];

        let fit_bytes = encode_locations(&locations).expect("Failed to encode locations");
        assert!(!fit_bytes.is_empty());
        assert!(fit_bytes.len() > 14, "FIT file should have at least a header");

        // Verify FIT magic at offset 8-11
        assert_eq!(&fit_bytes[8..12], b".FIT");

        // Re-parse and verify
        let reparsed = parse_locations(&fit_bytes).expect("Failed to re-parse encoded locations");
        assert_eq!(reparsed.len(), 2);
        assert_eq!(reparsed[0].name, "Berlin HBF");
        assert!((reparsed[0].lat_deg - 52.524844).abs() < 0.001);
        assert!((reparsed[0].lon_deg - 13.369741).abs() < 0.001);
        assert_eq!(reparsed[1].name, "Brandenburger Tor");
    }

    #[test]
    fn test_encode_locations_for_java() {
        // Write a FIT file that the Java library should be able to read
        let locations = vec![
            LocationRecord::new("TestLoc1", 48.135125, 11.581981, 520, 0),
            LocationRecord::new("TestLoc2", 47.376951, 8.541694, 432, 1),
            LocationRecord::new("TestLoc3", 52.520008, 13.404954, 34, 2),
        ];

        let fit_bytes = encode_locations(&locations).expect("Failed to encode");

        let out_path = "/tmp/retrofit_rust_locations.fit";
        std::fs::write(out_path, &fit_bytes).expect("Failed to write test file");
        println!("Wrote {} bytes to {}", fit_bytes.len(), out_path);
        println!("Java can verify: FitFile.load(\"{}\")", out_path);
    }

    #[test]
    fn test_parse_java_generated_locations() {
        let path = "/tmp/java_locations.fit";
        let data = match std::fs::read(path) {
            Ok(d) => d,
            Err(_) => {
                eprintln!("Skipping test: {} not found (run RustCrossCheckTest first)", path);
                return;
            }
        };

        let locations = parse_locations(&data).expect("Failed to parse Java-generated locations");
        assert_eq!(locations.len(), 3, "Should have 3 locations");
        assert_eq!(locations[0].name, "Berlin HBF");
        assert!((locations[0].lat_deg - 52.524844).abs() < 0.001);
        assert!((locations[0].lon_deg - 13.369741).abs() < 0.001);
        assert_eq!(locations[1].name, "Brandenb. Tor");
        assert_eq!(locations[2].name, "Alexanderplatz");
        println!(
            "Successfully parsed {} locations from Java-generated file",
            locations.len()
        );
    }
}
