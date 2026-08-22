use crate::course::CoursePoint;
use crate::gpx::{GpxFile, GpxMetadata, Track, TrackPoint, TrackSegment, Waypoint};
use crate::location::LocationRecord;

/// Convert FIT location records to a GPX file with waypoints.
pub fn locations_to_gpx(locations: &[LocationRecord], name: &str) -> GpxFile {
    let waypoints = locations
        .iter()
        .map(|loc| Waypoint {
            lat: loc.lat_deg,
            lon: loc.lon_deg,
            ele: Some(loc.elevation_m as f64),
            time: None,
            name: Some(loc.name.clone()),
        })
        .collect();

    GpxFile {
        metadata: GpxMetadata {
            name: name.to_string(),
            time: chrono::Utc::now().to_rfc3339(),
        },
        waypoints,
        tracks: vec![],
    }
}

/// Convert FIT course points to a GPX file with waypoints.
pub fn course_to_gpx(course_name: &str, points: &[CoursePoint]) -> GpxFile {
    let waypoints = points
        .iter()
        .map(|pt| Waypoint {
            lat: pt.lat_deg,
            lon: pt.lon_deg,
            ele: None,
            time: Some(
                chrono::DateTime::from_timestamp(pt.timestamp_unix as i64, 0)
                    .map(|dt| dt.to_rfc3339())
                    .unwrap_or_default(),
            ),
            name: Some(pt.name.clone()),
        })
        .collect();

    GpxFile {
        metadata: GpxMetadata {
            name: course_name.to_string(),
            time: chrono::Utc::now().to_rfc3339(),
        },
        waypoints,
        tracks: vec![],
    }
}

/// Convert FIT activity track points to a GPX file with a track.
pub fn activity_to_gpx(
    track_name: &str,
    points: &[(f64, f64, Option<f64>, Option<String>, Option<u8>, Option<u8>, Option<f64>)],
) -> GpxFile {
    let track_points: Vec<TrackPoint> = points
        .iter()
        .map(|(lat, lon, ele, time, hr, cad, temp)| TrackPoint {
            lat: *lat,
            lon: *lon,
            ele: *ele,
            time: time.clone(),
            heart_rate: *hr,
            cadence: *cad,
            temperature: *temp,
        })
        .collect();

    GpxFile {
        metadata: GpxMetadata {
            name: track_name.to_string(),
            time: chrono::Utc::now().to_rfc3339(),
        },
        waypoints: vec![],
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
    fn test_locations_to_gpx() {
        let locations = vec![
            LocationRecord::new("Berlin HBF", 52.524844, 13.369741, 34, 0),
            LocationRecord::new("Munich", 48.135125, 11.581981, 520, 1),
        ];

        let gpx = locations_to_gpx(&locations, "My Locations");
        assert_eq!(gpx.metadata.name, "My Locations");
        assert_eq!(gpx.waypoints.len(), 2);
        assert_eq!(gpx.waypoints[0].name.as_deref(), Some("Berlin HBF"));
        assert!((gpx.waypoints[0].lat - 52.524844).abs() < 0.0001);
        assert_eq!(gpx.waypoints[0].ele, Some(34.0));
        assert_eq!(gpx.waypoints[1].name.as_deref(), Some("Munich"));
        assert_eq!(gpx.waypoints[1].ele, Some(520.0));
        assert!(gpx.tracks.is_empty());
    }

    #[test]
    fn test_course_to_gpx() {
        let points = vec![
            CoursePoint::new("Start", 52.524844, 13.369741, 1700000000, 0),
            CoursePoint::new("End", 48.135125, 11.581981, 1700003600, 300000),
        ];

        let gpx = course_to_gpx("My Course", &points);
        assert_eq!(gpx.metadata.name, "My Course");
        assert_eq!(gpx.waypoints.len(), 2);
        assert_eq!(gpx.waypoints[0].name.as_deref(), Some("Start"));
        assert!(gpx.waypoints[0].time.is_some());
    }

    #[test]
    fn test_activity_to_gpx() {
        let points = vec![
            (52.5, 13.4, Some(34.0), Some("2024-01-01T12:00:00Z".to_string()), Some(120), None, None),
            (52.6, 13.5, Some(36.0), Some("2024-01-01T12:01:00Z".to_string()), Some(125), None, None),
        ];

        let gpx = activity_to_gpx("Morning Run", &points);
        assert_eq!(gpx.metadata.name, "Morning Run");
        assert!(gpx.waypoints.is_empty());
        assert_eq!(gpx.tracks.len(), 1);
        assert_eq!(gpx.tracks[0].name, "Morning Run");
        assert_eq!(gpx.tracks[0].segments[0].points.len(), 2);
        assert_eq!(gpx.tracks[0].segments[0].points[0].heart_rate, Some(120));
    }
}
