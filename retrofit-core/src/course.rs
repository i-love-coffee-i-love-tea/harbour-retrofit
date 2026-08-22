use crate::fit::encoder::{EncodedMessage, FitEncoder};
use crate::fit::message::DataMessage;
use crate::fit::parser::{parse_fit, FitParserCallback};
use crate::fit::profile::{course_fields, course_point_fields, file_type, manufacturer, mesg_num};
use crate::fit::types::FitValue;
use crate::fit_util;

/// A course point (waypoint within a course).
#[derive(Debug, Clone)]
pub struct CoursePoint {
    pub name: String,
    pub lat_deg: f64,
    pub lon_deg: f64,
    pub timestamp_unix: u64,
    pub distance_m: u32,
}

impl CoursePoint {
    pub fn new(
        name: &str,
        lat_deg: f64,
        lon_deg: f64,
        timestamp_unix: u64,
        distance_m: u32,
    ) -> Self {
        Self {
            name: name.to_string(),
            lat_deg,
            lon_deg,
            timestamp_unix,
            distance_m,
        }
    }
}

/// Parse a course FIT file and extract course name + points.
pub fn parse_course(data: &[u8]) -> Result<(String, Vec<CoursePoint>), String> {
    struct CourseCallback {
        course_name: String,
        points: Vec<CoursePoint>,
    }

    impl FitParserCallback for CourseCallback {
        fn on_message(&mut self, global_msg_num: u16, message: &DataMessage) {
            match global_msg_num {
                mesg_num::COURSE => {
                    self.course_name = message
                        .get(course_fields::NAME)
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                }
                mesg_num::COURSE_POINT => {
                    let name = message
                        .get(course_point_fields::NAME)
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();

                    let lat_sc = message
                        .get(course_point_fields::POSITION_LAT)
                        .and_then(|v| v.as_i32())
                        .unwrap_or(0);

                    let lon_sc = message
                        .get(course_point_fields::POSITION_LONG)
                        .and_then(|v| v.as_i32())
                        .unwrap_or(0);

                    let timestamp = message
                        .get(course_point_fields::TIMESTAMP)
                        .and_then(|v| v.as_u32())
                        .unwrap_or(0);

                    let distance = message
                        .get(course_point_fields::DISTANCE)
                        .and_then(|v| v.as_u32())
                        .unwrap_or(0);

                    let lat = fit_util::semicircles_to_degrees(lat_sc);
                    let lon = fit_util::semicircles_to_degrees(lon_sc);
                    let timestamp_unix = fit_util::fit_timestamp_to_unix(timestamp);

                    self.points.push(CoursePoint::new(
                        &name,
                        lat,
                        lon,
                        timestamp_unix,
                        distance / 100, // scaled by 100 in FIT
                    ));
                }
                _ => {}
            }
        }
    }

    let mut cb = CourseCallback {
        course_name: String::new(),
        points: Vec::new(),
    };
    parse_fit(data, &mut cb)?;
    Ok((cb.course_name, cb.points))
}

/// Encode course points into a FIT course file.
pub fn encode_course(course_name: &str, points: &[CoursePoint]) -> Result<Vec<u8>, String> {
    let mut encoder = FitEncoder::new();

    // FileId
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as u32;
    encoder.add_message(EncodedMessage::new(mesg_num::FILE_ID, vec![
        (0, FitValue::Enum(file_type::COURSE)),
        (1, FitValue::Uint16(manufacturer::GARMIN)),
        (2, FitValue::Uint16(2050)),
        (3, FitValue::Uint32(0)),
        (4, FitValue::Uint32(now)),
        (5, FitValue::Uint16(0xFFFF)),
    ]));

    // FileCreator
    encoder.add_message(EncodedMessage::new(mesg_num::FILE_CREATOR, vec![
        (0, FitValue::Uint16(240)),
        (1, FitValue::Uint8(255)),
    ]));

    // Course
    encoder.add_message(EncodedMessage::new(mesg_num::COURSE, vec![
        (course_fields::NAME, FitValue::String(course_name.to_string())),
    ]));

    // CoursePoints
    for (i, pt) in points.iter().enumerate() {
        let lat_sc = fit_util::degrees_to_semicircles(pt.lat_deg);
        let lon_sc = fit_util::degrees_to_semicircles(pt.lon_deg);
        let fit_ts = fit_util::unix_to_fit_timestamp(pt.timestamp_unix);

        encoder.add_message(EncodedMessage::new(mesg_num::COURSE_POINT, vec![
            (course_point_fields::MESSAGE_INDEX, FitValue::Uint16(i as u16)),
            (course_point_fields::TIMESTAMP, FitValue::Uint32(fit_ts)),
            (course_point_fields::POSITION_LAT, FitValue::Sint32(lat_sc)),
            (course_point_fields::POSITION_LONG, FitValue::Sint32(lon_sc)),
            (course_point_fields::DISTANCE, FitValue::Uint32(pt.distance_m * 100)),
            (course_point_fields::TYPE, FitValue::Enum(0)), // GENERIC
            (course_point_fields::NAME, FitValue::String(pt.name.clone())),
        ]));
    }

    encoder.assemble()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_and_reparse_course() {
        let points = vec![
            CoursePoint::new("Start", 52.524844, 13.369741, 1700000000, 0),
            CoursePoint::new("Waypoint1", 52.516275, 13.377704, 1700000600, 500),
            CoursePoint::new("End", 52.510000, 13.380000, 1700001200, 1200),
        ];

        let fit_bytes = encode_course("running", &points).expect("Failed to encode course");
        assert!(!fit_bytes.is_empty());

        // Verify FIT magic at offset 8-11
        assert_eq!(&fit_bytes[8..12], b".FIT");

        // Re-parse
        let (name, reparsed) = parse_course(&fit_bytes).expect("Failed to re-parse course");
        assert_eq!(name, "running");
        assert_eq!(reparsed.len(), 3);
        assert_eq!(reparsed[0].name, "Start");
        assert!((reparsed[0].lat_deg - 52.524844).abs() < 0.01);
        assert_eq!(reparsed[1].name, "Waypoint1");
        assert_eq!(reparsed[2].name, "End");
    }

    #[test]
    fn test_encode_course_for_java() {
        let points = vec![
            CoursePoint::new("Munich", 48.135125, 11.581981, 1700000000, 0),
            CoursePoint::new("Zurich", 47.376951, 8.541694, 1700003600, 300000),
            CoursePoint::new("Berlin", 52.520008, 13.404954, 1700007200, 800000),
        ];

        let fit_bytes = encode_course("cycling", &points).expect("Failed to encode");

        let out_path = "/tmp/retrofit_rust_course.fit";
        std::fs::write(out_path, &fit_bytes).expect("Failed to write test file");
        println!("Wrote {} bytes to {}", fit_bytes.len(), out_path);
        println!("Java can verify: FitFile.load(\"{}\")", out_path);
    }

    #[test]
    fn test_parse_known_good_course() {
        let test_dir = "/home/gobuki/RetroFIT/retrofit-sdk/src/test/resources/known-good";
        let entries = match std::fs::read_dir(test_dir) {
            Ok(e) => e,
            Err(_) => {
                eprintln!("Skipping test: {} not found", test_dir);
                return;
            }
        };

        let mut course_files = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().map(|e| e == "FIT").unwrap_or(false) {
                course_files.push(path);
            }
        }

        assert!(!course_files.is_empty(), "Should find FIT files in known-good");

        for path in &course_files {
            let data = std::fs::read(path).expect("Failed to read file");
            match parse_course(&data) {
                Ok((name, points)) => {
                    println!(
                        "  {:?}: name='{}', {} course points",
                        path.file_name().unwrap(),
                        name,
                        points.len()
                    );
                }
                Err(e) => {
                    // Not all FIT files are courses
                    println!("  {:?}: not a course ({})", path.file_name().unwrap(), e);
                }
            }
        }
    }
}
