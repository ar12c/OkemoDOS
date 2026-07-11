use std::path::Path;

use okemo_installer::{discover_disks, format_size};

fn main() {
    println!("OkemoDOS Installer 0.1\n");
    println!("Detected installation targets:");

    match discover_disks(Path::new("/sys/block")) {
        Ok(disks) if disks.is_empty() => println!("  No supported disks found."),
        Ok(disks) => {
            for disk in disks {
                println!(
                    "  {}  {:>10}  {}",
                    disk.device.display(),
                    format_size(disk.size_bytes),
                    disk.model
                );
            }
        }
        Err(error) => {
            eprintln!("  Disk discovery failed: {error}");
            std::process::exit(1);
        }
    }

    println!("\nDisk installation is not enabled in this development image.");
    println!("No disks have been modified.");
}
