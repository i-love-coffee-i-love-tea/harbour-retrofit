/// Data-driven metric registry — single source of truth for parsing and display.
///
/// Each metric defines which FIT record field to read, how to convert it,
/// and how to display it (label, unit, color, color stops).

use std::sync::OnceLock;

/// How to extract and convert a FIT record field value.
#[derive(Debug, Clone)]
pub enum MetricSource {
    /// Read from a FIT record field number, apply scale/offset.
    RecordField {
        field_num: u8,
        scale: f64,
        offset: f64,
    },
    /// Computed from an existing ActivityPoint core field.
    CoreField(&'static str),
}

/// Category for UI grouping in the metric selector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetricCategory {
    Cardio,
    Pace,
    Power,
    Elevation,
    Environment,
}

/// Definition of a single plottable metric.
#[derive(Debug, Clone)]
pub struct MetricDef {
    pub key: &'static str,
    pub label: &'static str,
    pub unit: &'static str,
    pub color: &'static str,
    pub category: MetricCategory,
    pub source: MetricSource,
    pub color_stops: &'static [(f64, &'static str)],
    /// Multiply raw value by this for display (e.g. speed: 3.6 for m/s → km/h).
    pub display_scale: f64,
}

/// Access the metric registry. Initialized once on first call.
pub fn metrics() -> &'static [MetricDef] {
    static METRICS: OnceLock<Vec<MetricDef>> = OnceLock::new();
    METRICS.get_or_init(|| vec![
    // --- Core fields (already parsed) ---
    MetricDef {
        key: "speed",
        label: "Speed",
        unit: "km/h",
        color: "#00cc66",
        category: MetricCategory::Pace,
        source: MetricSource::CoreField("speed"),
        color_stops: &[(0.0, "#0000ff"), (3.0, "#00ff00"), (6.0, "#ffff00"), (10.0, "#ff0000")],
        display_scale: 3.6,
    },
    MetricDef {
        key: "hr",
        label: "HR",
        unit: "bpm",
        color: "#cc0000",
        category: MetricCategory::Cardio,
        source: MetricSource::CoreField("hr"),
        color_stops: &[(80.0, "#0000ff"), (120.0, "#00ff00"), (160.0, "#ffff00"), (200.0, "#ff0000")],
        display_scale: 1.0,
    },
    MetricDef {
        key: "elevation",
        label: "Elev",
        unit: "m",
        color: "#0066cc",
        category: MetricCategory::Elevation,
        source: MetricSource::CoreField("elevation"),
        color_stops: &[(0.0, "#00ff00"), (50.0, "#ffff00"), (100.0, "#ff8000"), (200.0, "#ff0000")],
        display_scale: 1.0,
    },
    MetricDef {
        key: "temperature",
        label: "Temp",
        unit: "\u{00b0}C",
        color: "#cc6600",
        category: MetricCategory::Environment,
        source: MetricSource::CoreField("temperature"),
        color_stops: &[(-10.0, "#0000ff"), (5.0, "#00ffff"), (15.0, "#00ff00"), (30.0, "#ff0000")],
        display_scale: 1.0,
    },
    MetricDef {
        key: "cadence",
        label: "Cadence",
        unit: "spm",
        color: "#9900cc",
        category: MetricCategory::Pace,
        source: MetricSource::CoreField("cadence"),
        color_stops: &[(0.0, "#0000ff"), (60.0, "#00ff00"), (90.0, "#ffff00"), (120.0, "#ff0000")],
        display_scale: 1.0,
    },
    // --- Extended metrics from FIT record fields ---
    MetricDef {
        key: "power",
        label: "Power",
        unit: "W",
        color: "#ff6600",
        category: MetricCategory::Power,
        source: MetricSource::RecordField { field_num: 7, scale: 1.0, offset: 0.0 },
        color_stops: &[(0.0, "#0000ff"), (100.0, "#00ff00"), (200.0, "#ffff00"), (400.0, "#ff0000")],
        display_scale: 1.0,
    },
    MetricDef {
        key: "vertical_speed",
        label: "V.Speed",
        unit: "m/s",
        color: "#009999",
        category: MetricCategory::Elevation,
        source: MetricSource::RecordField { field_num: 35, scale: 1000.0, offset: 0.0 },
        color_stops: &[(-2.0, "#0000ff"), (0.0, "#00ff00"), (2.0, "#ffff00"), (5.0, "#ff0000")],
        display_scale: 1.0,
    },
    MetricDef {
        key: "gps_accuracy",
        label: "GPS Acc",
        unit: "m",
        color: "#888888",
        category: MetricCategory::Environment,
        source: MetricSource::RecordField { field_num: 27, scale: 1.0, offset: 0.0 },
        color_stops: &[(0.0, "#00ff00"), (5.0, "#ffff00"), (10.0, "#ff8000"), (20.0, "#ff0000")],
        display_scale: 1.0,
    },
    MetricDef {
        key: "vertical_oscillation",
        label: "V.Osc",
        unit: "mm",
        color: "#cc0066",
        category: MetricCategory::Elevation,
        source: MetricSource::RecordField { field_num: 39, scale: 10.0, offset: 0.0 },
        color_stops: &[(0.0, "#00ff00"), (50.0, "#ffff00"), (80.0, "#ff8000"), (120.0, "#ff0000")],
        display_scale: 1.0,
    },
    MetricDef {
        key: "ground_contact_time",
        label: "GCT",
        unit: "ms",
        color: "#666600",
        category: MetricCategory::Pace,
        source: MetricSource::RecordField { field_num: 40, scale: 10.0, offset: 0.0 },
        color_stops: &[(150.0, "#00ff00"), (200.0, "#ffff00"), (250.0, "#ff8000"), (350.0, "#ff0000")],
        display_scale: 1.0,
    },
    MetricDef {
        key: "stride_length",
        label: "Stride",
        unit: "m",
        color: "#006699",
        category: MetricCategory::Pace,
        source: MetricSource::RecordField { field_num: 46, scale: 100.0, offset: 0.0 },
        color_stops: &[(0.5, "#0000ff"), (1.0, "#00ff00"), (1.5, "#ffff00"), (2.0, "#ff0000")],
        display_scale: 1.0,
    },
    MetricDef {
        key: "enhanced_speed",
        label: "E.Speed",
        unit: "km/h",
        color: "#33cc33",
        category: MetricCategory::Pace,
        source: MetricSource::RecordField { field_num: 73, scale: 3.6, offset: 0.0 },
        color_stops: &[(0.0, "#0000ff"), (3.0, "#00ff00"), (6.0, "#ffff00"), (10.0, "#ff0000")],
        display_scale: 1.0,
    },
    MetricDef {
        key: "enhanced_altitude",
        label: "E.Alt",
        unit: "m",
        color: "#3366cc",
        category: MetricCategory::Elevation,
        source: MetricSource::RecordField { field_num: 78, scale: 1.0, offset: -500.0 },
        color_stops: &[(0.0, "#00ff00"), (50.0, "#ffff00"), (100.0, "#ff8000"), (200.0, "#ff0000")],
        display_scale: 1.0,
    },
    MetricDef {
        key: "fractional_cadence",
        label: "F.Cadence",
        unit: "rpm",
        color: "#9933cc",
        category: MetricCategory::Pace,
        source: MetricSource::RecordField { field_num: 32, scale: 128.0, offset: 0.0 },
        color_stops: &[(0.0, "#0000ff"), (30.0, "#00ff00"), (60.0, "#ffff00"), (90.0, "#ff0000")],
        display_scale: 1.0,
    },
    ])
}

/// Look up a metric definition by key.
pub fn metric_by_key(key: &str) -> Option<&'static MetricDef> {
    metrics().iter().find(|m| m.key == key)
}

/// Get all metric keys for a given category.
pub fn metrics_in_category(cat: MetricCategory) -> Vec<&'static MetricDef> {
    metrics().iter().filter(|m| m.category == cat).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metric_registry_has_all_core_metrics() {
        let keys: Vec<&str> = metrics().iter().map(|m| m.key).collect();
        assert!(keys.contains(&"speed"));
        assert!(keys.contains(&"hr"));
        assert!(keys.contains(&"elevation"));
        assert!(keys.contains(&"temperature"));
        assert!(keys.contains(&"cadence"));
    }

    #[test]
    fn test_metric_registry_has_extended_metrics() {
        let keys: Vec<&str> = metrics().iter().map(|m| m.key).collect();
        assert!(keys.contains(&"power"));
        assert!(keys.contains(&"vertical_speed"));
        assert!(keys.contains(&"stride_length"));
        assert!(keys.contains(&"ground_contact_time"));
        assert!(keys.contains(&"vertical_oscillation"));
        assert!(keys.contains(&"gps_accuracy"));
        assert!(keys.contains(&"enhanced_speed"));
        assert!(keys.contains(&"enhanced_altitude"));
        assert!(keys.contains(&"fractional_cadence"));
    }

    #[test]
    fn test_metric_by_key_returns_correct_metric() {
        let m = metric_by_key("power").unwrap();
        assert_eq!(m.label, "Power");
        assert_eq!(m.unit, "W");
        assert_eq!(m.color, "#ff6600");
    }

    #[test]
    fn test_metric_by_key_returns_none_for_unknown() {
        assert!(metric_by_key("nonexistent").is_none());
    }

    #[test]
    fn test_metrics_in_category_groups_correctly() {
        let cardio = metrics_in_category(MetricCategory::Cardio);
        assert!(cardio.iter().any(|m| m.key == "hr"));
        assert!(!cardio.iter().any(|m| m.key == "speed"));

        let power = metrics_in_category(MetricCategory::Power);
        assert!(power.iter().any(|m| m.key == "power"));
        assert_eq!(power.len(), 1);
    }

    #[test]
    fn test_all_metrics_have_required_fields() {
        for m in metrics().iter() {
            assert!(!m.key.is_empty(), "key empty");
            assert!(!m.label.is_empty(), "label empty for {}", m.key);
            assert!(!m.unit.is_empty(), "unit empty for {}", m.key);
            assert!(!m.color.is_empty(), "color empty for {}", m.key);
            assert!(!m.color_stops.is_empty(), "color_stops empty for {}", m.key);
        }
    }

    #[test]
    fn test_core_field_metrics_use_core_field_source() {
        let speed = metric_by_key("speed").unwrap();
        match &speed.source {
            MetricSource::CoreField(_) => {}
            _ => panic!("speed should be CoreField"),
        }
    }

    #[test]
    fn test_record_field_metrics_have_valid_field_numbers() {
        let power = metric_by_key("power").unwrap();
        match &power.source {
            MetricSource::RecordField { field_num, .. } => {
                assert_eq!(*field_num, 7);
            }
            _ => panic!("power should be RecordField"),
        }

        let vs = metric_by_key("vertical_speed").unwrap();
        match &vs.source {
            MetricSource::RecordField { field_num, .. } => {
                assert_eq!(*field_num, 35);
            }
            _ => panic!("vertical_speed should be RecordField"),
        }
    }

    #[test]
    fn test_total_metric_count() {
        assert_eq!(metrics().len(), 14);
    }
}
