use crate::course::CoursePoint;
use crate::gpx::GpxFile;
use crate::location::LocationRecord;

/// Convert GPX waypoints to FIT location records.
///
/// Names are prefixed with zero-padded index (e.g., "000 Berlin HBF").
pub fn gpx_to_locations(gpx: &GpxFile) -> Vec<LocationRecord> {
    gpx.waypoints
        .iter()
        .enumerate()
        .map(|(i, wpt)| {
            let name = wpt
                .name
                .clone()
                .unwrap_or_else(|| format!("Waypoint {}", i));
            let ele = wpt.ele.unwrap_or(0.0) as u16;
            LocationRecord::new(&format!("{:03} {}", i, name), wpt.lat, wpt.lon, ele, i as u16)
        })
        .collect()
}

/// Convert GPX waypoints to FIT course points.
///
/// Distance is cumulative Haversine distance from the previous point.
pub fn gpx_to_course(gpx: &GpxFile, course_name: &str) -> (String, Vec<CoursePoint>) {
    let mut points = Vec::new();
    let mut cumulative_distance: u32 = 0;

    for (i, wpt) in gpx.waypoints.iter().enumerate() {
        let name = wpt
            .name
            .clone()
            .unwrap_or_else(|| format!("Point {}", i));

        let timestamp = wpt
            .time
            .as_ref()
            .and_then(|t| chrono::DateTime::parse_from_rfc3339(t).ok())
            .map(|dt| dt.timestamp() as u64)
            .unwrap_or(0);

        if i > 0 {
            let prev = &gpx.waypoints[i - 1];
            let dist = haversine_distance(prev.lat, prev.lon, wpt.lat, wpt.lon);
            cumulative_distance += dist as u32;
        }

        points.push(CoursePoint::new(
            &name,
            wpt.lat,
            wpt.lon,
            timestamp,
            cumulative_distance,
        ));
    }

    let name = if course_name.is_empty() {
        gpx.metadata.name.clone()
    } else {
        course_name.to_string()
    };

    (name, points)
}

/// Haversine distance in meters between two points (degrees input).
fn haversine_distance(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let r = 6_371_000.0; // Earth radius in meters
    let d_lat = (lat2 - lat1).to_radians();
    let d_lon = (lon2 - lon1).to_radians();
    let a = (d_lat / 2.0).sin().powi(2)
        + lat1.to_radians().cos() * lat2.to_radians().cos() * (d_lon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());
    r * c
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpx::{GpxMetadata, Waypoint};

    #[test]
    fn test_gpx_to_locations() {
        let gpx = GpxFile {
            metadata: GpxMetadata::default(),
            waypoints: vec![
                Waypoint {
                    lat: 52.524844,
                    lon: 13.369741,
                    ele: Some(34.0),
                    time: None,
                    name: Some("Berlin HBF".to_string()),
                },
                Waypoint {
                    lat: 48.135125,
                    lon: 11.581981,
                    ele: Some(520.0),
                    time: None,
                    name: Some("Munich".to_string()),
                },
            ],
            tracks: vec![],
        };

        let locations = gpx_to_locations(&gpx);
        assert_eq!(locations.len(), 2);
        assert_eq!(locations[0].name, "000 Berlin HBF");
        assert!((locations[0].lat_deg - 52.524844).abs() < 0.0001);
        assert_eq!(locations[0].elevation_m, 34);
        assert_eq!(locations[0].index, 0);
        assert_eq!(locations[1].name, "001 Munich");
        assert_eq!(locations[1].elevation_m, 520);
        assert_eq!(locations[1].index, 1);
    }

    #[test]
    fn test_gpx_to_course() {
        let gpx = GpxFile {
            metadata: GpxMetadata {
                name: "Test Course".to_string(),
                ..Default::default()
            },
            waypoints: vec![
                Waypoint {
                    lat: 52.524844,
                    lon: 13.369741,
                    ele: None,
                    time: Some("2024-01-01T12:00:00Z".to_string()),
                    name: Some("Start".to_string()),
                },
                Waypoint {
                    lat: 52.516275,
                    lon: 13.377704,
                    ele: None,
                    time: Some("2024-01-01T12:10:00Z".to_string()),
                    name: Some("Waypoint1".to_string()),
                },
                Waypoint {
                    lat: 52.510000,
                    lon: 13.380000,
                    ele: None,
                    time: Some("2024-01-01T12:20:00Z".to_string()),
                    name: Some("End".to_string()),
                },
            ],
            tracks: vec![],
        };

        let (name, points) = gpx_to_course(&gpx, "");
        assert_eq!(name, "Test Course");
        assert_eq!(points.len(), 3);
        assert_eq!(points[0].name, "Start");
        assert_eq!(points[0].distance_m, 0);
        assert_eq!(points[1].name, "Waypoint1");
        assert!(points[1].distance_m > 0, "Should have non-zero distance");
        assert_eq!(points[2].name, "End");
        assert!(points[2].distance_m > points[1].distance_m, "Cumulative distance should increase");
    }

    #[test]
    fn test_haversine_distance() {
        // Berlin HBF to Brandenburger Tor ~1.5km
        let dist = haversine_distance(52.524844, 13.369741, 52.516275, 13.377704);
        assert!(dist > 1000.0 && dist < 2000.0, "Distance should be ~1.5km, got {}", dist);

        // Same point should be 0
        let dist = haversine_distance(52.5, 13.4, 52.5, 13.4);
        assert!(dist < 0.01, "Same point distance should be ~0, got {}", dist);
    }
}
