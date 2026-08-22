pub mod reader;
pub mod writer;

pub use reader::read_gpx;
pub use writer::write_gpx;

/// A parsed GPX file with waypoints and tracks.
#[derive(Debug, Clone, Default)]
pub struct GpxFile {
    pub metadata: GpxMetadata,
    pub waypoints: Vec<Waypoint>,
    pub tracks: Vec<Track>,
}

/// GPX metadata.
#[derive(Debug, Clone, Default)]
pub struct GpxMetadata {
    pub name: String,
    pub time: String,
}

/// A waypoint (wpt, rtept) or track point (trkpt).
#[derive(Debug, Clone, Default)]
pub struct Waypoint {
    pub lat: f64,
    pub lon: f64,
    pub ele: Option<f64>,
    pub time: Option<String>,
    pub name: Option<String>,
}

/// A track with segments.
#[derive(Debug, Clone, Default)]
pub struct Track {
    pub name: String,
    pub segments: Vec<TrackSegment>,
}

/// A track segment containing track points.
#[derive(Debug, Clone, Default)]
pub struct TrackSegment {
    pub points: Vec<TrackPoint>,
}

/// A track point with optional sensor data.
#[derive(Debug, Clone, Default)]
pub struct TrackPoint {
    pub lat: f64,
    pub lon: f64,
    pub ele: Option<f64>,
    pub time: Option<String>,
    pub heart_rate: Option<u8>,
    pub cadence: Option<u8>,
    pub temperature: Option<f64>,
}
