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
}
