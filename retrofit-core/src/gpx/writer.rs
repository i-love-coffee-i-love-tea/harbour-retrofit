use super::{GpxFile, Track, TrackPoint, Waypoint};

/// Write a GPX file to XML bytes.
pub fn write_gpx(gpx: &GpxFile) -> Result<Vec<u8>, String> {
    let mut xml = String::new();
    xml.push_str("<?xml version='1.0' encoding='UTF-8' standalone='yes' ?>\n");
    xml.push_str("<gpx version=\"1.1\" creator=\"RetroFIT\"");
    xml.push_str(" xmlns=\"http://www.topografix.com/GPX/1/1\"");
    xml.push_str(" xmlns:gpxtpx=\"http://www.garmin.com/xmlschemas/TrackPointExtension/v1\"");
    xml.push_str(" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\"");
    xml.push_str(" xsi:schemaLocation=\"http://www.topografix.com/GPX/1/1");
    xml.push_str(" http://www.topografix.com/GPX/1/1/gpx.xsd\">\n");

    // Metadata
    if !gpx.metadata.name.is_empty() || !gpx.metadata.time.is_empty() {
        xml.push_str("  <metadata>\n");
        if !gpx.metadata.name.is_empty() {
            xml.push_str(&format!("    <name>{}</name>\n", escape_xml(&gpx.metadata.name)));
        }
        if !gpx.metadata.time.is_empty() {
            xml.push_str(&format!("    <time>{}</time>\n", gpx.metadata.time));
        }
        xml.push_str("  </metadata>\n");
    }

    // Waypoints
    for wpt in &gpx.waypoints {
        write_waypoint(&mut xml, wpt, "  ");
    }

    // Tracks
    for trk in &gpx.tracks {
        write_track(&mut xml, trk);
    }

    xml.push_str("</gpx>\n");
    Ok(xml.into_bytes())
}

fn write_waypoint(xml: &mut String, wpt: &Waypoint, indent: &str) {
    xml.push_str(&format!("{}<wpt lat=\"{}\" lon=\"{}\">\n", indent, wpt.lat, wpt.lon));
    if let Some(ele) = wpt.ele {
        xml.push_str(&format!("{}  <ele>{}</ele>\n", indent, ele));
    }
    if let Some(ref time) = wpt.time {
        xml.push_str(&format!("{}  <time>{}</time>\n", indent, time));
    }
    if let Some(ref name) = wpt.name {
        xml.push_str(&format!("{}  <name>{}</name>\n", indent, escape_xml(name)));
    }
    xml.push_str(&format!("{}</wpt>\n", indent));
}

fn write_track(xml: &mut String, trk: &Track) {
    xml.push_str("  <trk>\n");
    if !trk.name.is_empty() {
        xml.push_str(&format!("    <name>{}</name>\n", escape_xml(&trk.name)));
    }
    for seg in &trk.segments {
        xml.push_str("    <trkseg>\n");
        for pt in &seg.points {
            write_track_point(xml, pt);
        }
        xml.push_str("    </trkseg>\n");
    }
    xml.push_str("  </trk>\n");
}

fn write_track_point(xml: &mut String, pt: &TrackPoint) {
    xml.push_str(&format!("      <trkpt lat=\"{}\" lon=\"{}\">\n", pt.lat, pt.lon));
    if let Some(ele) = pt.ele {
        xml.push_str(&format!("        <ele>{}</ele>\n", ele));
    }
    if let Some(ref time) = pt.time {
        xml.push_str(&format!("        <time>{}</time>\n", time));
    }
    // Garmin TrackPointExtension
    if pt.heart_rate.is_some() || pt.cadence.is_some() || pt.temperature.is_some() {
        xml.push_str("        <extensions>\n");
        xml.push_str("          <gpxtpx:TrackPointExtension>\n");
        if let Some(hr) = pt.heart_rate {
            xml.push_str(&format!("            <gpxtpx:hr>{}</gpxtpx:hr>\n", hr));
        }
        if let Some(cad) = pt.cadence {
            xml.push_str(&format!("            <gpxtpx:cad>{}</gpxtpx:cad>\n", cad));
        }
        if let Some(temp) = pt.temperature {
            xml.push_str(&format!("            <gpxtpx:atemp>{}</gpxtpx:atemp>\n", temp));
        }
        xml.push_str("          </gpxtpx:TrackPointExtension>\n");
        xml.push_str("        </extensions>\n");
    }
    xml.push_str("      </trkpt>\n");
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpx::reader::read_gpx;
    use crate::gpx::{GpxMetadata, TrackSegment};

    #[test]
    fn test_write_minimal_gpx() {
        let gpx = GpxFile {
            metadata: GpxMetadata {
                name: "Test".to_string(),
                time: "2024-01-01T12:00:00Z".to_string(),
            },
            waypoints: vec![Waypoint {
                lat: 52.5,
                lon: 13.4,
                ele: Some(34.0),
                time: Some("2024-01-01T12:00:00Z".to_string()),
                name: Some("Berlin".to_string()),
            }],
            tracks: vec![],
        };

        let xml = write_gpx(&gpx).expect("Failed to write GPX");
        let xml_str = String::from_utf8(xml).unwrap();

        assert!(xml_str.contains("version=\"1.1\""));
        assert!(xml_str.contains("creator=\"RetroFIT\""));
        assert!(xml_str.contains("<name>Test</name>"));
        assert!(xml_str.contains("lat=\"52.5\""));
        assert!(xml_str.contains("lon=\"13.4\""));
        assert!(xml_str.contains("<ele>34</ele>"));
        assert!(xml_str.contains("<name>Berlin</name>"));
    }

    #[test]
    fn test_write_track_with_extensions() {
        let gpx = GpxFile {
            metadata: GpxMetadata::default(),
            waypoints: vec![],
            tracks: vec![Track {
                name: "HR Track".to_string(),
                segments: vec![TrackSegment {
                    points: vec![TrackPoint {
                        lat: 52.5,
                        lon: 13.4,
                        ele: Some(34.0),
                        time: Some("2024-01-01T12:00:00Z".to_string()),
                        heart_rate: Some(145),
                        cadence: Some(82),
                        temperature: Some(23.5),
                    }],
                }],
            }],
        };

        let xml = write_gpx(&gpx).expect("Failed to write GPX");
        let xml_str = String::from_utf8(xml).unwrap();

        assert!(xml_str.contains("<name>HR Track</name>"));
        assert!(xml_str.contains("<gpxtpx:hr>145</gpxtpx:hr>"));
        assert!(xml_str.contains("<gpxtpx:cad>82</gpxtpx:cad>"));
        assert!(xml_str.contains("<gpxtpx:atemp>23.5</gpxtpx:atemp>"));
    }

    #[test]
    fn test_roundtrip_gpx() {
        let gpx = GpxFile {
            metadata: GpxMetadata {
                name: "Roundtrip Test".to_string(),
                time: "2024-01-01T12:00:00Z".to_string(),
            },
            waypoints: vec![
                Waypoint {
                    lat: 52.524844,
                    lon: 13.369741,
                    ele: Some(34.0),
                    time: Some("2024-01-01T12:00:00Z".to_string()),
                    name: Some("Berlin HBF".to_string()),
                },
                Waypoint {
                    lat: 48.135125,
                    lon: 11.581981,
                    ele: Some(520.0),
                    time: Some("2024-01-01T13:00:00Z".to_string()),
                    name: Some("Munich".to_string()),
                },
            ],
            tracks: vec![Track {
                name: "Test Track".to_string(),
                segments: vec![TrackSegment {
                    points: vec![TrackPoint {
                        lat: 52.5,
                        lon: 13.4,
                        ele: Some(34.0),
                        time: Some("2024-01-01T12:00:00Z".to_string()),
                        heart_rate: Some(120),
                        cadence: None,
                        temperature: None,
                    }],
                }],
            }],
        };

        let xml = write_gpx(&gpx).expect("Failed to write GPX");
        let reparsed = read_gpx(&xml).expect("Failed to reparse GPX");

        assert_eq!(reparsed.metadata.name, "Roundtrip Test");
        assert_eq!(reparsed.waypoints.len(), 2);
        assert_eq!(reparsed.waypoints[0].name.as_deref(), Some("Berlin HBF"));
        assert!((reparsed.waypoints[0].lat - 52.524844).abs() < 0.0001);
        assert_eq!(reparsed.waypoints[1].name.as_deref(), Some("Munich"));

        assert_eq!(reparsed.tracks.len(), 1);
        assert_eq!(reparsed.tracks[0].name, "Test Track");
        assert_eq!(reparsed.tracks[0].segments[0].points[0].heart_rate, Some(120));
    }

    #[test]
    fn test_write_locations_to_gpx() {
        // Simulate converting FIT locations to GPX waypoints
        use crate::location::LocationRecord;

        let locations = vec![
            LocationRecord::new("Berlin HBF", 52.524844, 13.369741, 34, 0),
            LocationRecord::new("Munich", 48.135125, 11.581981, 520, 1),
        ];

        let gpx = GpxFile {
            metadata: GpxMetadata {
                name: "Locations".to_string(),
                time: "2024-01-01T12:00:00Z".to_string(),
            },
            waypoints: locations
                .iter()
                .map(|loc| Waypoint {
                    lat: loc.lat_deg,
                    lon: loc.lon_deg,
                    ele: Some(loc.elevation_m as f64),
                    time: None,
                    name: Some(loc.name.clone()),
                })
                .collect(),
            tracks: vec![],
        };

        let xml = write_gpx(&gpx).expect("Failed to write GPX");
        let xml_str = String::from_utf8(xml).unwrap();

        assert!(xml_str.contains("<name>Berlin HBF</name>"));
        assert!(xml_str.contains("<name>Munich</name>"));
        assert!(xml_str.contains("lat=\"52.524844\""));
        assert!(xml_str.contains("lat=\"48.135125\""));
    }
}
