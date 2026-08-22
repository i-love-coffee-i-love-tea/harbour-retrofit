use quick_xml::events::Event;
use quick_xml::name::QName;
use quick_xml::Reader;

use super::{GpxFile, Track, TrackPoint, TrackSegment, Waypoint};

/// Read a GPX file from XML bytes.
pub fn read_gpx(data: &[u8]) -> Result<GpxFile, String> {
    let mut reader = Reader::from_reader(data);

    let mut gpx = GpxFile::default();
    let mut buf = Vec::new();
    let mut in_wpt = false;
    let mut in_trk = false;
    let mut in_trkseg = false;
    let mut in_trkpt = false;
    let mut in_metadata = false;
    let mut in_author = false;
    let mut in_extensions = false;
    let mut in_trkpt_ext = false;
    let mut current_text = String::new();

    let mut wpt = Waypoint::default();
    let mut trkpt = TrackPoint::default();
    let mut trk = Track::default();
    let mut seg = TrackSegment::default();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => {
                let local = local_name(&e.name());

                match local.as_deref() {
                    Some("wpt") => {
                        in_wpt = true;
                        wpt = Waypoint::default();
                        if let Some(lat) = attr_f64(e, b"lat") {
                            wpt.lat = lat;
                        }
                        if let Some(lon) = attr_f64(e, b"lon") {
                            wpt.lon = lon;
                        }
                    }
                    Some("trk") => {
                        in_trk = true;
                        trk = Track::default();
                    }
                    Some("trkseg") => {
                        in_trkseg = true;
                        seg = TrackSegment::default();
                    }
                    Some("trkpt") => {
                        in_trkpt = true;
                        trkpt = TrackPoint::default();
                        if let Some(lat) = attr_f64(e, b"lat") {
                            trkpt.lat = lat;
                        }
                        if let Some(lon) = attr_f64(e, b"lon") {
                            trkpt.lon = lon;
                        }
                    }
                    Some("metadata") => {
                        in_metadata = true;
                    }
                    Some("author") => {
                        if in_metadata {
                            in_author = true;
                        }
                    }
                    Some("extensions") => {
                        in_extensions = true;
                    }
                    Some("TrackPointExtension") => {
                        if in_extensions && in_trkpt {
                            in_trkpt_ext = true;
                        }
                    }
                    _ => {}
                }
                current_text.clear();
            }
            Ok(Event::Empty(ref e)) => {
                let local = local_name(&e.name());

                match local.as_deref() {
                    Some("wpt") => {
                        wpt = Waypoint::default();
                        if let Some(lat) = attr_f64(e, b"lat") {
                            wpt.lat = lat;
                        }
                        if let Some(lon) = attr_f64(e, b"lon") {
                            wpt.lon = lon;
                        }
                        gpx.waypoints.push(wpt.clone());
                    }
                    Some("trkpt") => {
                        trkpt = TrackPoint::default();
                        if let Some(lat) = attr_f64(e, b"lat") {
                            trkpt.lat = lat;
                        }
                        if let Some(lon) = attr_f64(e, b"lon") {
                            trkpt.lon = lon;
                        }
                        seg.points.push(trkpt.clone());
                    }
                    _ => {}
                }
            }
            Ok(Event::End(ref e)) => {
                let local = local_name(&e.name());
                let text = current_text.trim().to_string();

                match local.as_deref() {
                    Some("wpt") => {
                        gpx.waypoints.push(wpt.clone());
                        in_wpt = false;
                    }
                    Some("trk") => {
                        gpx.tracks.push(trk.clone());
                        in_trk = false;
                    }
                    Some("trkseg") => {
                        trk.segments.push(seg.clone());
                        in_trkseg = false;
                    }
                    Some("trkpt") => {
                        seg.points.push(trkpt.clone());
                        in_trkpt = false;
                    }
                    Some("metadata") => {
                        in_metadata = false;
                    }
                    Some("author") => {
                        in_author = false;
                    }
                    Some("extensions") => {
                        in_extensions = false;
                        in_trkpt_ext = false;
                    }
                    Some("TrackPointExtension") => {
                        in_trkpt_ext = false;
                    }
                    Some("name") => {
                        if in_metadata && !in_author {
                            gpx.metadata.name = text.clone();
                        } else if in_wpt {
                            wpt.name = Some(text.clone());
                        } else if in_trk && !in_trkseg {
                            trk.name = text.clone();
                        }
                    }
                    Some("ele") => {
                        if let Ok(v) = text.parse::<f64>() {
                            if in_wpt {
                                wpt.ele = Some(v);
                            } else if in_trkpt {
                                trkpt.ele = Some(v);
                            }
                        }
                    }
                    Some("time") => {
                        if in_wpt {
                            wpt.time = Some(text.clone());
                        } else if in_trkpt {
                            trkpt.time = Some(text.clone());
                        } else if in_metadata {
                            gpx.metadata.time = text.clone();
                        }
                    }
                    Some("hr") => {
                        if in_trkpt_ext {
                            if let Ok(v) = text.parse::<u8>() {
                                trkpt.heart_rate = Some(v);
                            }
                        }
                    }
                    Some("cad") => {
                        if in_trkpt_ext {
                            if let Ok(v) = text.parse::<u8>() {
                                trkpt.cadence = Some(v);
                            }
                        }
                    }
                    Some("atemp") => {
                        if in_trkpt_ext {
                            if let Ok(v) = text.parse::<f64>() {
                                trkpt.temperature = Some(v);
                            }
                        }
                    }
                    _ => {}
                }
                current_text.clear();
            }
            Ok(Event::Text(ref e)) => {
                current_text.push_str(&e.unescape().unwrap_or_default());
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(format!("XML parse error: {}", e)),
            _ => {}
        }
        buf.clear();
    }

    Ok(gpx)
}

fn local_name(name: &QName) -> Option<String> {
    let bytes = name.local_name().into_inner();
    String::from_utf8(bytes.to_vec()).ok()
}

fn attr_f64(e: &quick_xml::events::BytesStart, name: &[u8]) -> Option<f64> {
    for attr in e.attributes().flatten() {
        if attr.key.as_ref() == name {
            let val = std::str::from_utf8(&attr.value).ok()?;
            return val.parse::<f64>().ok();
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_locations_gpx() {
        let path = "/home/gobuki/garmin-sync/locations.gpx";
        let data = match std::fs::read(path) {
            Ok(d) => d,
            Err(_) => {
                eprintln!("Skipping test: {} not found", path);
                return;
            }
        };

        let gpx = read_gpx(&data).expect("Failed to parse GPX");
        assert!(!gpx.waypoints.is_empty(), "Should have waypoints");
        assert_eq!(gpx.metadata.name, "$FILE_META_NAME");

        for wpt in &gpx.waypoints {
            assert!(wpt.name.is_some(), "Waypoint should have a name");
            println!("  Waypoint: {:?} ({}, {})", wpt.name, wpt.lat, wpt.lon);
        }

        println!("Parsed {} waypoints, {} tracks", gpx.waypoints.len(), gpx.tracks.len());
    }

    #[test]
    fn test_parse_minimal_gpx() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<gpx version="1.1" creator="test" xmlns="http://www.topografix.com/GPX/1/1">
  <wpt lat="52.5" lon="13.4">
    <name>Berlin</name>
    <ele>34.0</ele>
  </wpt>
  <trk>
    <name>Test Track</name>
    <trkseg>
      <trkpt lat="52.5" lon="13.4">
        <ele>34.0</ele>
        <time>2024-01-01T12:00:00Z</time>
      </trkpt>
    </trkseg>
  </trk>
</gpx>"#;

        let gpx = read_gpx(xml.as_bytes()).expect("Failed to parse minimal GPX");
        assert_eq!(gpx.waypoints.len(), 1);
        assert_eq!(gpx.waypoints[0].name.as_deref(), Some("Berlin"));
        assert_eq!(gpx.waypoints[0].lat, 52.5);
        assert_eq!(gpx.waypoints[0].lon, 13.4);
        assert_eq!(gpx.waypoints[0].ele, Some(34.0));

        assert_eq!(gpx.tracks.len(), 1);
        assert_eq!(gpx.tracks[0].name, "Test Track");
        assert_eq!(gpx.tracks[0].segments.len(), 1);
        assert_eq!(gpx.tracks[0].segments[0].points.len(), 1);
    }

    #[test]
    fn test_parse_garmin_extensions() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<gpx version="1.1" creator="test" xmlns="http://www.topografix.com/GPX/1/1"
     xmlns:gpxtpx="http://www.garmin.com/xmlschemas/TrackPointExtension/v1">
  <trk>
    <name>HR Track</name>
    <trkseg>
      <trkpt lat="52.5" lon="13.4">
        <time>2024-01-01T12:00:00Z</time>
        <extensions>
          <gpxtpx:TrackPointExtension>
            <gpxtpx:hr>145</gpxtpx:hr>
            <gpxtpx:cad>82</gpxtpx:cad>
            <gpxtpx:atemp>23.5</gpxtpx:atemp>
          </gpxtpx:TrackPointExtension>
        </extensions>
      </trkpt>
    </trkseg>
  </trk>
</gpx>"#;

        let gpx = read_gpx(xml.as_bytes()).expect("Failed to parse GPX with extensions");
        assert_eq!(gpx.tracks.len(), 1);
        let pt = &gpx.tracks[0].segments[0].points[0];
        assert_eq!(pt.heart_rate, Some(145));
        assert_eq!(pt.cadence, Some(82));
        assert_eq!(pt.temperature, Some(23.5));
    }
}
