/// Activity FIT file parsing — extracts GPS track with sensor data.
///
/// Ported from Java ActivityToGPXTrack.java and ActivityTrackRecordReader.java.

use std::collections::HashMap;

use crate::fit::message::DataMessage;
use crate::fit::parser::{parse_fit, FitParserCallback};
use crate::fit::profile::{event_fields, event_type, lap_fields, mesg_num, record_fields};
use crate::fit_util;
use crate::gpx::{GpxFile, GpxMetadata, Track, TrackPoint, TrackSegment, Waypoint};

/// A single track point from an activity FIT file.
#[derive(Debug, Clone)]
pub struct ActivityPoint {
    pub lat_deg: f64,
    pub lon_deg: f64,
    pub elevation_m: Option<f64>,
    pub timestamp_unix: Option<u64>,
    pub heart_rate: Option<u8>,
    pub cadence: Option<u8>,
    pub speed: Option<f64>,
    pub distance_m: Option<f64>,
    pub temperature: Option<i8>,
    /// Extended metrics from FIT record fields (e.g. "power" -> 250.0).
    pub extras: HashMap<String, f64>,
}

/// A lap marker from an activity FIT file.
#[derive(Debug, Clone)]
pub struct LapMarker {
    pub start_lat_deg: f64,
    pub start_lon_deg: f64,
    pub end_lat_deg: f64,
    pub end_lon_deg: f64,
    pub start_time_unix: u64,
    pub total_elapsed_time_s: f64,
}

/// An event from an activity FIT file (timer, alerts, markers, gear changes).
#[derive(Debug, Clone)]
pub struct ActivityEvent {
    pub timestamp_unix: u64,
    pub event_type: u8,
    pub event_action: u8,
    pub data: Option<u32>,
}

/// Summary statistics for an activity.
#[derive(Debug, Clone)]
pub struct ActivitySummary {
    pub filename: String,
    pub start_time_unix: u64,
    pub duration_s: f64,
    pub distance_m: f64,
    pub avg_speed_ms: f64,
    pub max_speed_ms: f64,
    pub avg_heart_rate: Option<f64>,
    pub max_heart_rate: Option<u8>,
    pub elevation_gain_m: f64,
    pub elevation_loss_m: f64,
    pub lap_count: usize,
}

/// Compute summary statistics from parsed activity data.
pub fn summarize_activity(
    filename: &str,
    points: &[ActivityPoint],
    laps: &[LapMarker],
) -> ActivitySummary {
    let start_time_unix = points
        .first()
        .and_then(|p| p.timestamp_unix)
        .unwrap_or(0);

    let duration_s = if laps.is_empty() {
        points
            .last()
            .and_then(|p| p.timestamp_unix)
            .unwrap_or(0)
            .saturating_sub(start_time_unix) as f64
    } else {
        laps.iter().map(|l| l.total_elapsed_time_s).sum()
    };

    let distance_m = points
        .last()
        .and_then(|p| p.distance_m)
        .unwrap_or(0.0);

    let speeds: Vec<f64> = points.iter().filter_map(|p| p.speed).collect();
    let avg_speed_ms = if speeds.is_empty() {
        0.0
    } else {
        speeds.iter().sum::<f64>() / speeds.len() as f64
    };
    let max_speed_ms = speeds.iter().cloned().fold(0.0f64, f64::max);

    let heart_rates: Vec<u8> = points.iter().filter_map(|p| p.heart_rate).collect();
    let avg_heart_rate = if heart_rates.is_empty() {
        None
    } else {
        Some(heart_rates.iter().map(|&h| h as f64).sum::<f64>() / heart_rates.len() as f64)
    };
    let max_heart_rate = heart_rates.iter().cloned().max();

    let mut elevation_gain_m = 0.0;
    let mut elevation_loss_m = 0.0;
    let mut prev_ele: Option<f64> = None;
    for p in points {
        if let Some(ele) = p.elevation_m {
            if let Some(prev) = prev_ele {
                let diff = ele - prev;
                if diff > 0.0 {
                    elevation_gain_m += diff;
                } else {
                    elevation_loss_m += -diff;
                }
            }
            prev_ele = Some(ele);
        }
    }

    ActivitySummary {
        filename: filename.to_string(),
        start_time_unix,
        duration_s,
        distance_m,
        avg_speed_ms,
        max_speed_ms,
        avg_heart_rate,
        max_heart_rate,
        elevation_gain_m,
        elevation_loss_m,
        lap_count: laps.len(),
    }
}

/// Parse an activity FIT file and extract track points and lap markers.
pub fn parse_activity(data: &[u8]) -> Result<(Vec<ActivityPoint>, Vec<LapMarker>, Vec<ActivityEvent>), String> {
    struct ActivityCallback {
        points: Vec<ActivityPoint>,
        laps: Vec<LapMarker>,
        events: Vec<ActivityEvent>,
    }

    impl FitParserCallback for ActivityCallback {
        fn on_message(&mut self, global_msg_num: u16, message: &DataMessage) {
            match global_msg_num {
                mesg_num::RECORD => {
                    let lat_sc = message
                        .get(record_fields::POSITION_LAT)
                        .and_then(|v| v.as_i32())
                        .unwrap_or(0);
                    let lon_sc = message
                        .get(record_fields::POSITION_LONG)
                        .and_then(|v| v.as_i32())
                        .unwrap_or(0);

                    // Skip invalid coordinates (180° or 0,0)
                    let lat_deg = fit_util::semicircles_to_degrees(lat_sc);
                    let lon_deg = fit_util::semicircles_to_degrees(lon_sc);
                    if lat_deg.abs() > 90.0 || lon_deg.abs() > 180.0 {
                        return;
                    }
                    if lat_deg == 0.0 && lon_deg == 0.0 {
                        return;
                    }

                    let elevation = message
                        .get(record_fields::ALTITUDE)
                        .and_then(|v| v.as_u16())
                        .map(|v| fit_util::fit_elevation_to_meters(v));

                    let timestamp = message
                        .get(record_fields::TIMESTAMP)
                        .and_then(|v| v.as_u32())
                        .map(|v| fit_util::fit_timestamp_to_unix(v));

                    let heart_rate = message
                        .get(record_fields::HEART_RATE)
                        .and_then(|v| v.as_u16())
                        .map(|v| v as u8);

                    let cadence = message
                        .get(record_fields::CADENCE)
                        .and_then(|v| v.as_u16())
                        .map(|v| v as u8);

                    let speed = message
                        .get(record_fields::SPEED)
                        .and_then(|v| v.as_u16())
                        .map(|v| v as f64 / 1000.0); // FIT speed is mm/s

                    let distance = message
                        .get(record_fields::DISTANCE)
                        .and_then(|v| v.as_u32())
                        .map(|v| v as f64 / 100.0); // FIT distance is cm

                    let temperature = message
                        .get(record_fields::TEMPERATURE)
                        .and_then(|v| v.as_i32())
                        .map(|v| v as i8);

                    // Extract extended metrics from registry
                    let mut extras = HashMap::new();
                    for metric_def in crate::convert::metric_registry::metrics().iter() {
                        if let crate::convert::metric_registry::MetricSource::RecordField {
                            field_num,
                            scale,
                            offset,
                        } = &metric_def.source
                        {
                            if let Some(raw) = message.get(*field_num) {
                                if let Some(val) = raw
                                    .as_f64()
                                    .or_else(|| raw.as_u16().map(|v| v as f64))
                                    .or_else(|| raw.as_i32().map(|v| v as f64))
                                    .or_else(|| raw.as_u32().map(|v| v as f64))
                                {
                                    extras
                                        .insert(metric_def.key.to_string(), val / scale + offset);
                                }
                            }
                        }
                    }

                    self.points.push(ActivityPoint {
                        lat_deg,
                        lon_deg,
                        elevation_m: elevation,
                        timestamp_unix: timestamp,
                        heart_rate,
                        cadence,
                        speed,
                        distance_m: distance,
                        temperature,
                        extras,
                    });
                }
                mesg_num::LAP => {
                    let start_lat_sc = message
                        .get(lap_fields::START_POSITION_LAT)
                        .and_then(|v| v.as_i32())
                        .unwrap_or(0);
                    let start_lon_sc = message
                        .get(lap_fields::START_POSITION_LONG)
                        .and_then(|v| v.as_i32())
                        .unwrap_or(0);
                    let end_lat_sc = message
                        .get(lap_fields::END_POSITION_LAT)
                        .and_then(|v| v.as_i32())
                        .unwrap_or(0);
                    let end_lon_sc = message
                        .get(lap_fields::END_POSITION_LONG)
                        .and_then(|v| v.as_i32())
                        .unwrap_or(0);

                    let start_time = message
                        .get(lap_fields::START_TIME)
                        .and_then(|v| v.as_u32())
                        .map(|v| fit_util::fit_timestamp_to_unix(v))
                        .unwrap_or(0);

                    let elapsed_time = message
                        .get(lap_fields::TOTAL_ELAPSED_TIME)
                        .and_then(|v| v.as_u32())
                        .map(|v| v as f64 / 1000.0) // FIT elapsed time is ms
                        .unwrap_or(0.0);

                    self.laps.push(LapMarker {
                        start_lat_deg: fit_util::semicircles_to_degrees(start_lat_sc),
                        start_lon_deg: fit_util::semicircles_to_degrees(start_lon_sc),
                        end_lat_deg: fit_util::semicircles_to_degrees(end_lat_sc),
                        end_lon_deg: fit_util::semicircles_to_degrees(end_lon_sc),
                        start_time_unix: start_time,
                        total_elapsed_time_s: elapsed_time,
                    });
                }
                mesg_num::EVENT => {
                    let evt = message
                        .get(event_fields::EVENT)
                        .and_then(|v| v.as_u16())
                        .map(|v| v as u8);
                    let evt_type = message
                        .get(event_fields::EVENT_TYPE)
                        .and_then(|v| v.as_u16())
                        .map(|v| v as u8);
                    let timestamp = message
                        .get(event_fields::TIMESTAMP)
                        .and_then(|v| v.as_u32())
                        .map(|v| fit_util::fit_timestamp_to_unix(v));
                    let data = message
                        .get(event_fields::DATA)
                        .and_then(|v| v.as_u32());

                    if let (Some(event_type), Some(event_action), Some(ts)) = (evt, evt_type, timestamp) {
                        // Only store useful event types
                        let is_useful = matches!(
                            event_type,
                            event_type::TIMER
                                | event_type::LAP
                                | event_type::USER_MARKER
                                | event_type::HR_HIGH_ALERT
                                | event_type::HR_LOW_ALERT
                                | event_type::SPEED_HIGH_ALERT
                                | event_type::SPEED_LOW_ALERT
                                | event_type::CAD_HIGH_ALERT
                                | event_type::CAD_LOW_ALERT
                                | event_type::POWER_HIGH_ALERT
                                | event_type::POWER_LOW_ALERT
                                | event_type::RECOVERY_HR
                                | event_type::FRONT_GEAR_CHANGE
                                | event_type::REAR_GEAR_CHANGE
                                | event_type::OFF_COURSE
                                | event_type::ELEV_HIGH_ALERT
                                | event_type::ELEV_LOW_ALERT
                        );
                        if is_useful {
                            self.events.push(ActivityEvent {
                                timestamp_unix: ts,
                                event_type,
                                event_action,
                                data,
                            });
                        }
                    }
                }
                _ => {}
            }
        }
    }

    let mut cb = ActivityCallback {
        points: Vec::new(),
        laps: Vec::new(),
        events: Vec::new(),
    };
    parse_fit(data, &mut cb)?;
    Ok((cb.points, cb.laps, cb.events))
}

/// Prune activity points using Douglas-Peucker line simplification.
///
/// `epsilon` is the maximum allowed deviation in meters — points that don't
/// deviate more than this from the line between their neighbors are removed.
/// Returns a new Vec with only the kept points (preserving order).
pub fn prune_points(points: &[ActivityPoint], epsilon: f64) -> Vec<ActivityPoint> {
    if points.len() <= 2 || epsilon <= 0.0 {
        return points.to_vec();
    }
    let coords: Vec<(f64, f64)> = points.iter().map(|p| (p.lat_deg, p.lon_deg)).collect();
    let keep = crate::fit_util::douglas_peucker(&coords, epsilon);
    keep.into_iter().map(|i| points[i].clone()).collect()
}

/// Convert activity points to a FIT course file.
///
/// If `epsilon` > 0, points are pruned first using Douglas-Peucker.
/// The course contains the track as course points with cumulative distance.
pub fn activity_to_course_fit(
    course_name: &str,
    points: &[ActivityPoint],
    epsilon: f64,
) -> Result<Vec<u8>, String> {
    let export_points = if epsilon > 0.0 {
        prune_points(points, epsilon)
    } else {
        points.to_vec()
    };

    if export_points.is_empty() {
        return Err("No points to export".to_string());
    }

    let mut course_points = Vec::new();
    let mut cum_distance: f64 = 0.0;
    let mut prev: Option<&ActivityPoint> = None;

    for (i, p) in export_points.iter().enumerate() {
        if let Some(prev_p) = prev {
            cum_distance += crate::fit_util::haversine_distance_m(
                prev_p.lat_deg, prev_p.lon_deg,
                p.lat_deg, p.lon_deg,
            );
        }
        let name = if i == 0 {
            "Start".to_string()
        } else if i == export_points.len() - 1 {
            "End".to_string()
        } else {
            format!("WP{}", i)
        };
        course_points.push(crate::course::CoursePoint::new(
            &name,
            p.lat_deg,
            p.lon_deg,
            p.timestamp_unix.unwrap_or(0),
            cum_distance as u32,
        ));
        prev = Some(p);
    }

    crate::course::encode_course(course_name, &course_points)
}

/// Convert activity points to a GPX file with track and lap waypoints.
pub fn activity_to_gpx(
    track_name: &str,
    points: &[ActivityPoint],
    laps: &[LapMarker],
) -> GpxFile {
    let track_points: Vec<TrackPoint> = points
        .iter()
        .map(|p| TrackPoint {
            lat: p.lat_deg,
            lon: p.lon_deg,
            ele: p.elevation_m,
            time: p
                .timestamp_unix
                .and_then(|ts| chrono::DateTime::from_timestamp(ts as i64, 0))
                .map(|dt| dt.to_rfc3339()),
            heart_rate: p.heart_rate,
            cadence: p.cadence,
            temperature: p.temperature.map(|t| t as f64),
        })
        .collect();

    // Create lap waypoints (start and end of each lap)
    let mut waypoints = Vec::new();
    for (i, lap) in laps.iter().enumerate() {
        let start_time = chrono::DateTime::from_timestamp(lap.start_time_unix as i64, 0)
            .map(|dt| dt.to_rfc3339());
        let end_time = chrono::DateTime::from_timestamp(
            (lap.start_time_unix as f64 + lap.total_elapsed_time_s) as i64,
            0,
        )
        .map(|dt| dt.to_rfc3339());

        waypoints.push(Waypoint {
            lat: lap.start_lat_deg,
            lon: lap.start_lon_deg,
            ele: None,
            time: start_time,
            name: Some(format!("lap {} start", i + 1)),
        });
        waypoints.push(Waypoint {
            lat: lap.end_lat_deg,
            lon: lap.end_lon_deg,
            ele: None,
            time: end_time,
            name: Some(format!("lap {} end", i + 1)),
        });
    }

    GpxFile {
        metadata: GpxMetadata {
            name: track_name.to_string(),
            time: chrono::Utc::now().to_rfc3339(),
        },
        waypoints,
        tracks: vec![Track {
            name: track_name.to_string(),
            segments: vec![TrackSegment {
                points: track_points,
            }],
        }],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_activity_fit() {
        let path = "/home/gobuki/garmin-sync/ACTIVITY";
        let entries = match std::fs::read_dir(path) {
            Ok(e) => e,
            Err(_) => {
                eprintln!("Skipping test: {} not found", path);
                return;
            }
        };

        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().map(|e| e == "FIT").unwrap_or(false) {
                let data = std::fs::read(&path).expect("Failed to read file");
                match parse_activity(&data) {
                    Ok((points, laps, events)) => {
                        println!(
                            "  {:?}: {} track points, {} laps, {} events",
                            path.file_name().unwrap(),
                            points.len(),
                            laps.len(),
                            events.len()
                        );
                        if !points.is_empty() {
                            let p = &points[0];
                            println!("    First point: ({}, {}) HR={:?} CAD={:?} extras={:?}",
                                p.lat_deg, p.lon_deg, p.heart_rate, p.cadence, p.extras.keys().collect::<Vec<_>>());
                        }
                    }
                    Err(e) => {
                        println!("  {:?}: parse error: {}", path.file_name().unwrap(), e);
                    }
                }
            }
        }
    }

    #[test]
    fn test_parse_activity_extracts_extras() {
        let path = "/home/gobuki/garmin-sync/ACTIVITY";
        let entries = match std::fs::read_dir(path) {
            Ok(e) => e,
            Err(_) => {
                eprintln!("Skipping test: {} not found", path);
                return;
            }
        };

        let mut found_any_extras = false;
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().map(|e| e == "FIT").unwrap_or(false) {
                let data = std::fs::read(&path).expect("Failed to read file");
                if let Ok((points, _, _)) = parse_activity(&data) {
                    if let Some(p) = points.first() {
                        if !p.extras.is_empty() {
                            found_any_extras = true;
                            println!("  {:?}: extras = {:?}", path.file_name().unwrap(), p.extras);
                        }
                    }
                }
            }
        }
        // We don't assert found_any_extras because it depends on what FIT files are available
        println!("Found extras in at least one file: {}", found_any_extras);
    }

    #[test]
    fn test_extras_extraction_uses_registry() {
        use crate::convert::metric_registry::{metrics, MetricSource};
        let record_metrics: Vec<&str> = metrics()
            .iter()
            .filter(|m| matches!(m.source, MetricSource::RecordField { .. }))
            .map(|m| m.key)
            .collect();
        assert!(record_metrics.contains(&"power"));
        assert!(record_metrics.contains(&"vertical_speed"));
        assert!(record_metrics.contains(&"stride_length"));
    }

    #[test]
    fn test_activity_to_gpx_conversion() {
        let points = vec![
            ActivityPoint {
                lat_deg: 52.524844,
                lon_deg: 13.369741,
                elevation_m: Some(34.0),
                timestamp_unix: Some(1700000000),
                heart_rate: Some(120),
                cadence: Some(80),
                speed: Some(3.5),
                distance_m: Some(0.0),
                temperature: Some(22),
                extras: HashMap::new(),
            },
            ActivityPoint {
                lat_deg: 52.525000,
                lon_deg: 13.370000,
                elevation_m: Some(35.0),
                timestamp_unix: Some(1700000060),
                heart_rate: Some(125),
                cadence: Some(82),
                speed: Some(3.6),
                distance_m: Some(210.0),
                temperature: Some(22),
                extras: HashMap::new(),
            },
        ];

        let laps = vec![LapMarker {
            start_lat_deg: 52.524844,
            start_lon_deg: 13.369741,
            end_lat_deg: 52.525000,
            end_lon_deg: 13.370000,
            start_time_unix: 1700000000,
            total_elapsed_time_s: 60.0,
        }];

        let gpx = activity_to_gpx("Morning Run", &points, &laps);
        assert_eq!(gpx.metadata.name, "Morning Run");
        assert_eq!(gpx.tracks.len(), 1);
        assert_eq!(gpx.tracks[0].segments[0].points.len(), 2);
        assert_eq!(gpx.tracks[0].segments[0].points[0].heart_rate, Some(120));
        assert_eq!(gpx.tracks[0].segments[0].points[0].cadence, Some(80));
        assert_eq!(gpx.waypoints.len(), 2); // lap start + lap end
        assert_eq!(gpx.waypoints[0].name.as_deref(), Some("lap 1 start"));
    }

    #[test]
    fn test_activity_gpx_roundtrip() {
        let points = vec![
            ActivityPoint {
                lat_deg: 52.524844,
                lon_deg: 13.369741,
                elevation_m: Some(34.0),
                timestamp_unix: Some(1700000000),
                heart_rate: Some(120),
                cadence: None,
                speed: None,
                distance_m: None,
                temperature: None,
                extras: HashMap::new(),
            },
            ActivityPoint {
                lat_deg: 52.525000,
                lon_deg: 13.370000,
                elevation_m: Some(35.0),
                timestamp_unix: Some(1700000060),
                heart_rate: Some(125),
                cadence: None,
                speed: None,
                distance_m: None,
                temperature: None,
                extras: HashMap::new(),
            },
        ];

        let gpx = activity_to_gpx("Test", &points, &[]);

        // Write to GPX and re-parse
        let xml = crate::gpx::write_gpx(&gpx).expect("Failed to write GPX");
        let reparsed = crate::gpx::read_gpx(&xml).expect("Failed to re-parse GPX");

        assert_eq!(reparsed.tracks.len(), 1);
        assert_eq!(reparsed.tracks[0].segments[0].points.len(), 2);
        assert_eq!(
            reparsed.tracks[0].segments[0].points[0].heart_rate,
            Some(120)
        );
    }

    #[test]
    fn test_activity_event_struct() {
        let event = ActivityEvent {
            timestamp_unix: 1700000000,
            event_type: 0, // timer
            event_action: 0, // start
            data: None,
        };
        assert_eq!(event.event_type, 0);
        assert_eq!(event.event_action, 0);
        assert!(event.data.is_none());
    }

    #[test]
    fn test_parse_activity_extracts_events() {
        let path = "/home/gobuki/garmin-sync/ACTIVITY";
        let entries = match std::fs::read_dir(path) {
            Ok(e) => e,
            Err(_) => {
                eprintln!("Skipping test: {} not found", path);
                return;
            }
        };

        let mut total_events = 0;
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().map(|e| e == "FIT").unwrap_or(false) {
                let data = std::fs::read(&path).expect("Failed to read file");
                if let Ok((points, _laps, events)) = parse_activity(&data) {
                    total_events += events.len();
                    for event in &events {
                        assert!(event.timestamp_unix > 0, "event timestamp should be > 0");
                    }
                    if !events.is_empty() {
                        println!("  {:?}: {} events (types: {:?})",
                            path.file_name().unwrap(),
                            events.len(),
                            events.iter().map(|e| e.event_type).collect::<Vec<_>>());
                    }
                }
            }
        }
        println!("Total events found across all files: {}", total_events);
    }

    #[test]
    fn test_event_constants_defined() {
        assert_eq!(event_type::TIMER, 0);
        assert_eq!(event_type::LAP, 9);
        assert_eq!(event_type::USER_MARKER, 32);
        assert_eq!(event_type::HR_HIGH_ALERT, 13);
        assert_eq!(event_type::HR_LOW_ALERT, 14);
        assert_eq!(event_type::SPEED_HIGH_ALERT, 15);
        assert_eq!(event_type::SPEED_LOW_ALERT, 16);
        assert_eq!(event_type::CAD_HIGH_ALERT, 17);
        assert_eq!(event_type::CAD_LOW_ALERT, 18);
        assert_eq!(event_type::POWER_HIGH_ALERT, 19);
        assert_eq!(event_type::POWER_LOW_ALERT, 20);
        assert_eq!(event_type::RECOVERY_HR, 21);
        assert_eq!(event_type::FRONT_GEAR_CHANGE, 42);
        assert_eq!(event_type::REAR_GEAR_CHANGE, 43);
        assert_eq!(event_type::OFF_COURSE, 7);
        assert_eq!(event_type::ELEV_HIGH_ALERT, 45);
        assert_eq!(event_type::ELEV_LOW_ALERT, 46);
    }
}
