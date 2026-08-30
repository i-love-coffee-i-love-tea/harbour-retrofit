use clap::{Parser, Subcommand};
use std::path::PathBuf;

use retrofit_core::convert::{activity_to_gpx, gpx_to_course, gpx_to_locations, parse_activity};
use retrofit_core::course::parse_course;
use retrofit_core::gpx::{read_gpx, write_gpx};
use retrofit_core::location::{encode_locations, parse_locations};

#[derive(Parser)]
#[command(name = "retrofit")]
#[command(about = "RetroFIT — FIT file conversion and management tool")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Convert FIT activity to GPX track with HR/cadence/temperature
    ActivityToGpx {
        /// Input FIT file
        input: PathBuf,
        /// Output GPX file
        output: PathBuf,
    },
    /// Convert FIT locations to GPX waypoints
    LocationsToGpx {
        /// Input FIT file
        input: PathBuf,
        /// Output GPX file
        output: PathBuf,
    },
    /// Convert FIT course to GPX waypoints
    CourseToGpx {
        /// Input FIT file
        input: PathBuf,
        /// Output GPX file
        output: PathBuf,
    },
    /// Convert GPX waypoints to FIT locations
    GpxToLocations {
        /// Input GPX file
        input: PathBuf,
        /// Output FIT file
        output: PathBuf,
    },
    /// Convert GPX waypoints to FIT course
    GpxToCourse {
        /// Input GPX file
        input: PathBuf,
        /// Course name
        #[arg(short, long, default_value = "")]
        name: String,
        /// Output FIT file
        output: PathBuf,
    },
}

fn main() {
    env_logger::init();
    let cli = Cli::parse();

    let result = match cli.command {
        Commands::ActivityToGpx { input, output } => cmd_activity_to_gpx(&input, &output),
        Commands::LocationsToGpx { input, output } => cmd_locations_to_gpx(&input, &output),
        Commands::CourseToGpx { input, output } => cmd_course_to_gpx(&input, &output),
        Commands::GpxToLocations { input, output } => cmd_gpx_to_locations(&input, &output),
        Commands::GpxToCourse { input, name, output } => cmd_gpx_to_course(&input, &name, &output),
    };

    if let Err(e) = result {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

fn cmd_activity_to_gpx(input: &PathBuf, output: &PathBuf) -> Result<(), String> {
    let data = std::fs::read(input).map_err(|e| format!("Failed to read {}: {}", input.display(), e))?;
    let (points, laps, _events) = parse_activity(&data)?;
    let track_name = input.file_stem().unwrap().to_str().unwrap_or("activity");
    let gpx = activity_to_gpx(track_name, &points, &laps);
    let xml = write_gpx(&gpx)?;
    std::fs::write(output, xml).map_err(|e| format!("Failed to write {}: {}", output.display(), e))?;
    println!("Converted {} track points, {} laps to {}", points.len(), laps.len(), output.display());
    Ok(())
}

fn cmd_locations_to_gpx(input: &PathBuf, output: &PathBuf) -> Result<(), String> {
    let data = std::fs::read(input).map_err(|e| format!("Failed to read {}: {}", input.display(), e))?;
    let locations = parse_locations(&data)?;
    let gpx = retrofit_core::convert::fit_to_gpx::locations_to_gpx(
        &locations,
        input.file_stem().unwrap().to_str().unwrap_or("locations"),
    );
    let xml = write_gpx(&gpx)?;
    std::fs::write(output, xml).map_err(|e| format!("Failed to write {}: {}", output.display(), e))?;
    println!("Converted {} locations to {}", locations.len(), output.display());
    Ok(())
}

fn cmd_course_to_gpx(input: &PathBuf, output: &PathBuf) -> Result<(), String> {
    let data = std::fs::read(input).map_err(|e| format!("Failed to read {}: {}", input.display(), e))?;
    let (name, points) = parse_course(&data)?;
    let gpx = retrofit_core::convert::fit_to_gpx::course_to_gpx(&name, &points);
    let xml = write_gpx(&gpx)?;
    std::fs::write(output, xml).map_err(|e| format!("Failed to write {}: {}", output.display(), e))?;
    println!("Converted {} course points to {}", points.len(), output.display());
    Ok(())
}

fn cmd_gpx_to_locations(input: &PathBuf, output: &PathBuf) -> Result<(), String> {
    let data = std::fs::read(input).map_err(|e| format!("Failed to read {}: {}", input.display(), e))?;
    let gpx = read_gpx(&data)?;
    let locations = gpx_to_locations(&gpx);
    let fit_bytes = encode_locations(&locations)?;
    std::fs::write(output, fit_bytes).map_err(|e| format!("Failed to write {}: {}", output.display(), e))?;
    println!("Converted {} waypoints to {}", locations.len(), output.display());
    Ok(())
}

fn cmd_gpx_to_course(input: &PathBuf, name: &str, output: &PathBuf) -> Result<(), String> {
    let data = std::fs::read(input).map_err(|e| format!("Failed to read {}: {}", input.display(), e))?;
    let gpx = read_gpx(&data)?;
    let (course_name, points) = gpx_to_course(&gpx, name);
    let fit_bytes = retrofit_core::course::encode_course(&course_name, &points)?;
    std::fs::write(output, fit_bytes).map_err(|e| format!("Failed to write {}: {}", output.display(), e))?;
    println!("Converted {} waypoints to {}", points.len(), output.display());
    Ok(())
}
