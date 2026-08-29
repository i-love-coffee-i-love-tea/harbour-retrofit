use std::process::Command;
use std::time::Instant;

fn main() {
    let url = "https://tile.openstreetmap.org/10/512/340.png";

    // Test 1: minreq with rustls
    println!("=== Test 1: minreq (https-rustls) ===");
    let start = Instant::now();
    match minreq::get(url)
        .with_header("User-Agent", "tile-test/0.1")
        .with_timeout(10)
        .send()
    {
        Ok(resp) => {
            let bytes = resp.into_bytes();
            println!("  OK: {} bytes in {:?}", bytes.len(), start.elapsed());
            if bytes.len() > 4 {
                println!("  Header: {:02x} {:02x} {:02x} {:02x}", bytes[0], bytes[1], bytes[2], bytes[3]);
            }
        }
        Err(e) => {
            println!("  FAILED: {} in {:?}", e, start.elapsed());
        }
    }

    // Test 2: curl via subprocess
    println!("\n=== Test 2: curl (subprocess) ===");
    let start = Instant::now();
    match Command::new("curl")
        .args(["-s", "-o", "/tmp/tile-test.png", "-w", "%{http_code}", url, "-H", "User-Agent: tile-test/0.1"])
        .output()
    {
        Ok(output) => {
            let code = String::from_utf8_lossy(&output.stdout);
            println!("  HTTP {} in {:?}", code.trim(), start.elapsed());
            if let Ok(meta) = std::fs::metadata("/tmp/tile-test.png") {
                println!("  File: {} bytes", meta.len());
                if let Ok(bytes) = std::fs::read("/tmp/tile-test.png") {
                    if bytes.len() > 4 {
                        println!("  Header: {:02x} {:02x} {:02x} {:02x}", bytes[0], bytes[1], bytes[2], bytes[3]);
                    }
                }
            }
        }
        Err(e) => {
            println!("  FAILED: {}", e);
        }
    }
}
