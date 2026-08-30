/// FIT epoch: 1989-12-31 12:00:00 UTC (631065600 seconds after Unix epoch)
pub const FIT_EPOCH_OFFSET: u64 = 631065600;

/// Convert a FIT timestamp (seconds since FIT epoch) to Unix timestamp
pub fn fit_timestamp_to_unix(fit_ts: u32) -> u64 {
    FIT_EPOCH_OFFSET + fit_ts as u64
}

/// Convert a Unix timestamp to FIT timestamp (seconds since FIT epoch)
pub fn unix_to_fit_timestamp(unix_ts: u64) -> u32 {
    (unix_ts - FIT_EPOCH_OFFSET) as u32
}

/// Convert semicircles to degrees
pub fn semicircles_to_degrees(semicircles: i32) -> f64 {
    semicircles as f64 * (180.0 / 2_147_483_648.0)
}

/// Convert degrees to semicircles
pub fn degrees_to_semicircles(degrees: f64) -> i32 {
    (degrees * (2_147_483_648.0 / 180.0)) as i32
}

/// Convert FIT elevation (uint16, scaled by 5, offset -500) to meters
pub fn fit_elevation_to_meters(fit_elev: u16) -> f64 {
    (fit_elev as f64 / 5.0) - 500.0
}

/// Convert meters to FIT elevation
pub fn meters_to_fit_elevation(meters: f64) -> u16 {
    ((meters + 500.0) * 5.0) as u16
}

/// Haversine distance between two lat/lon points in meters.
pub fn haversine_distance_m(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let r = 6_371_000.0; // Earth radius in meters
    let d_lat = (lat2 - lat1).to_radians();
    let d_lon = (lon2 - lon1).to_radians();
    let a = (d_lat / 2.0).sin().powi(2)
        + lat1.to_radians().cos() * lat2.to_radians().cos() * (d_lon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());
    r * c
}

/// Perpendicular distance from a point to a line (defined by two points) in meters.
fn perpendicular_distance_m(
    lat: f64, lon: f64,
    lat1: f64, lon1: f64,
    lat2: f64, lon2: f64,
) -> f64 {
    // For short distances, approximate with equirectangular projection
    let lat_mid = ((lat1 + lat2) / 2.0).to_radians();
    let cos_lat = lat_mid.cos();
    let x1 = lon1 * cos_lat;
    let x2 = lon2 * cos_lat;
    let x = lon * cos_lat;
    let dx = x2 - x1;
    let dy = lat2 - lat1;
    let len_sq = dx * dx + dy * dy;
    if len_sq < 1e-12 {
        return haversine_distance_m(lat, lon, lat1, lon1);
    }
    let t = ((x - x1) * dx + (lat - lat1) * dy) / len_sq;
    let t = t.max(0.0).min(1.0);
    let proj_lat = lat1 + t * dy;
    let proj_lon = lon1 + t * dx / cos_lat;
    haversine_distance_m(lat, lon, proj_lat, proj_lon)
}

/// Douglas-Peucker line simplification algorithm.
///
/// Takes a slice of (lat, lon) points and an epsilon distance in meters.
/// Returns a Vec of indices into the original slice that should be kept.
pub fn douglas_peucker(points: &[(f64, f64)], epsilon: f64) -> Vec<usize> {
    if points.len() <= 2 {
        return (0..points.len()).collect();
    }

    let mut keep = vec![false; points.len()];
    keep[0] = true;
    keep[points.len() - 1] = true;

    let mut stack = vec![(0, points.len() - 1)];

    while let Some((start, end)) = stack.pop() {
        if end <= start + 1 {
            continue;
        }

        let (lat1, lon1) = points[start];
        let (lat2, lon2) = points[end];

        let mut max_dist = 0.0;
        let mut max_idx = start;

        for i in (start + 1)..end {
            let (lat, lon) = points[i];
            let d = perpendicular_distance_m(lat, lon, lat1, lon1, lat2, lon2);
            if d > max_dist {
                max_dist = d;
                max_idx = i;
            }
        }

        if max_dist > epsilon {
            keep[max_idx] = true;
            stack.push((start, max_idx));
            stack.push((max_idx, end));
        }
    }

    keep.iter()
        .enumerate()
        .filter_map(|(i, &k)| if k { Some(i) } else { None })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_epoch_conversion() {
        assert_eq!(FIT_EPOCH_OFFSET, 631065600);
        assert_eq!(fit_timestamp_to_unix(0), 631065600);
        assert_eq!(unix_to_fit_timestamp(631065600), 0);
    }

    #[test]
    fn test_semicircles() {
        // 90 degrees = 1073741824 semicircles (2^30)
        let deg = semicircles_to_degrees(1_073_741_824);
        assert!((deg - 90.0).abs() < 0.001);

        let sc = degrees_to_semicircles(52.524844);
        let deg_back = semicircles_to_degrees(sc);
        assert!((deg_back - 52.524844).abs() < 0.0001);
    }

    #[test]
    fn test_elevation() {
        assert_eq!(meters_to_fit_elevation(0.0), 2500);
        assert!((fit_elevation_to_meters(2500) - 0.0).abs() < 0.01);

        let fit_elev = meters_to_fit_elevation(123.4);
        let meters_back = fit_elevation_to_meters(fit_elev);
        assert!((meters_back - 123.4).abs() < 0.2);
    }

    #[test]
    fn test_haversine() {
        // Berlin to Paris ~ 878 km
        let d = haversine_distance_m(52.52, 13.40, 48.85, 2.35);
        assert!((d - 878_000.0).abs() < 5000.0);
    }

    #[test]
    fn test_douglas_peucker_straight_line() {
        // Points on a straight line — only first and last should be kept
        let points = vec![
            (52.0, 13.0),
            (52.001, 13.001),
            (52.002, 13.002),
            (52.003, 13.003),
            (52.004, 13.004),
        ];
        let keep = douglas_peucker(&points, 10.0);
        assert_eq!(keep, vec![0, 4]);
    }

    #[test]
    fn test_douglas_peucker_with_deviation() {
        // Points with a significant deviation in the middle
        let points = vec![
            (52.0, 13.0),
            (52.001, 13.001),
            (52.01, 13.001), // deviates ~1km north
            (52.003, 13.003),
            (52.004, 13.004),
        ];
        let keep = douglas_peucker(&points, 100.0);
        assert!(keep.contains(&0));
        assert!(keep.contains(&2)); // the deviation point
        assert!(keep.contains(&4));
    }

    #[test]
    fn test_douglas_peucker_two_points() {
        let points = vec![(52.0, 13.0), (52.001, 13.001)];
        let keep = douglas_peucker(&points, 10.0);
        assert_eq!(keep, vec![0, 1]);
    }
}
