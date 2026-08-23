use std::path::PathBuf;

/// Find a connected Garmin watch by scanning mounted filesystems.
///
/// Looks for any mount point containing a GARMIN directory (the standard
/// Garmin device layout). Falls back to checking common mount locations.
pub fn find_garmin_mount() -> Option<PathBuf> {
    // Scan /proc/mounts for any mount that has a GARMIN directory
    match std::fs::read_to_string("/proc/mounts") {
        Ok(mounts) => {
            eprintln!("[mount] /proc/mounts readable, {} lines", mounts.lines().count());
            for line in mounts.lines() {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    let mount_point = PathBuf::from(parts[1]);
                    let garmin_path = mount_point.join("GARMIN");
                    if garmin_path.is_dir() {
                        eprintln!("[mount] Found GARMIN at {}", mount_point.display());
                        return Some(mount_point);
                    }
                }
            }
            eprintln!("[mount] No GARMIN directory found in /proc/mounts");
        }
        Err(e) => eprintln!("[mount] Cannot read /proc/mounts: {}", e),
    }

    // Fallback: check common Sailfish mount points directly
    let media_dirs = ["/run/media/defaultuser/disk", "/run/media/defaultuser"];
    for dir in &media_dirs {
        eprintln!("[mount] Checking fallback: {}", dir);
        match std::fs::read_dir(dir) {
            Ok(entries) => {
                for entry in entries.flatten() {
                    let path = entry.path();
                    eprintln!("[mount]   entry: {}", path.display());
                    if path.join("GARMIN").is_dir() {
                        eprintln!("[mount] Found GARMIN at {}", path.display());
                        return Some(path);
                    }
                }
            }
            Err(e) => eprintln!("[mount]   Cannot read {}: {}", dir, e),
        }
    }

    eprintln!("[mount] No Garmin watch found");
    None
}

/// Check if a path looks like a Garmin device mount.
#[cfg(test)]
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
