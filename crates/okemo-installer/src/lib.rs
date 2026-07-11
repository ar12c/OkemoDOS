use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Eq, PartialEq)]
pub struct Disk {
    pub device: PathBuf,
    pub model: String,
    pub size_bytes: u64,
}

pub fn discover_disks(sys_block: &Path) -> io::Result<Vec<Disk>> {
    let mut disks = Vec::new();

    for entry in fs::read_dir(sys_block)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with("loop")
            || name.starts_with("ram")
            || name.starts_with("sr")
            || name.starts_with("zram")
            || name.starts_with("dm-")
        {
            continue;
        }

        let path = entry.path();
        if !path.join("device").exists() {
            continue;
        }
        let Ok(size) = fs::read_to_string(path.join("size")) else {
            continue;
        };
        let Ok(sectors) = size.trim().parse::<u64>() else {
            continue;
        };
        let model = fs::read_to_string(path.join("device/model"))
            .unwrap_or_else(|_| "Unknown disk".to_owned())
            .trim()
            .to_owned();

        disks.push(Disk {
            device: Path::new("/dev").join(name.as_ref()),
            model,
            size_bytes: sectors.saturating_mul(512),
        });
    }

    disks.sort_by(|left, right| left.device.cmp(&right.device));
    Ok(disks)
}

pub fn format_size(bytes: u64) -> String {
    const GIB: u64 = 1024 * 1024 * 1024;
    const MIB: u64 = 1024 * 1024;

    if bytes >= GIB {
        format!("{:.1} GiB", bytes as f64 / GIB as f64)
    } else {
        format!("{:.1} MiB", bytes as f64 / MIB as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::format_size;

    #[test]
    fn formats_disk_sizes() {
        assert_eq!(format_size(500 * 1024 * 1024), "500.0 MiB");
        assert_eq!(format_size(16 * 1024 * 1024 * 1024), "16.0 GiB");
    }
}
