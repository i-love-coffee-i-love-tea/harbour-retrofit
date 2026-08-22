use std::path::PathBuf;

/// Find the GARMIN mount point by parsing /proc/mounts.
///
/// Looks for a filesystem with label "GARMIN" or a mount point containing "GARMIN".
pub fn find_garmin_mount() -> Option<PathBuf> {
    let mounts = std::fs::read_to_string("/proc/mounts").ok()?;

    for line in mounts.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 2 {
            let mount_point = parts[1];
            // Check if mount point contains GARMIN (case-insensitive)
            if mount_point.to_uppercase().contains("GARMIN") {
                let path = PathBuf::from(mount_point);
                if path.exists() {
                    return Some(path);
                }
            }
        }
    }

    None
}

/// Check if a path looks like a Garmin device mount.
pub fn is_garmin_mount(path: &PathBuf) -> bool {
    let garmin_dir = path.join("GARMIN");
    garmin_dir.exists() && garmin_dir.is_dir()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_garmin_mount() {
        // This test will only pass if a GARMIN device is actually mounted
        match find_garmin_mount() {
            Some(path) => {
                println!("Found GARMIN mount: {}", path.display());
                assert!(path.exists());
                assert!(is_garmin_mount(&path));
            }
            None => {
                println!("No GARMIN mount found (expected if no device connected)");
            }
        }
    }

    #[test]
    fn test_is_garmin_mount() {
        // Test with a non-existent path
        let path = PathBuf::from("/nonexistent");
        assert!(!is_garmin_mount(&path));
    }
}
