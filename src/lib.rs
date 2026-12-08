#![forbid(unsafe_code)]
//! SigmaOS-firmware-installation — fwupd/LVFS firmware management.
//!
//! Wraps `fwupdmgr` for device listing, updates, and LVFS metadata;
//! parses `fwupdmgr get-devices` output into device records.

#[derive(Debug, Clone)]
pub struct FirmwareDevice {
    pub device_id: String,
    pub name: String,
    pub version: String,
    pub vendor: String,
    pub flags: Vec<String>,
    pub updateable: bool,
    pub raw: String,
}

/// Parse `fwupdmgr get-devices` output blocks.
/// Devices separated by blank lines; fields "Key:  value".
pub fn parse_devices(text: &str) -> Vec<FirmwareDevice> {
    let mut out = Vec::new();
    let mut cur: Option<FirmwareDevice> = None;
    for line in text.lines() {
        let t = line.trim_end();
        if t.trim().is_empty() {
            if let Some(d) = cur.take() {
                if !d.device_id.is_empty() {
                    out.push(d);
                }
            }
            continue;
        }
        // device header lines like "UEFI Device: ..." or "Device:" sections
        if cur.is_none() {
            cur = Some(FirmwareDevice {
                device_id: String::new(),
                name: String::new(),
                version: String::new(),
                vendor: String::new(),
                flags: Vec::new(),
                updateable: false,
                raw: String::new(),
            });
        }
        let d = cur.as_mut().unwrap();
        d.raw.push_str(line);
        d.raw.push('\n');
        if let Some((k, v)) = t.split_once(':') {
            let k = k.trim();
            let v = v.trim().to_string();
            match k {
                "Device ID" | "Id" => d.device_id = v,
                "Name" | "Summary" => d.name = v,
                "Current version" | "Version" => d.version = v,
                "Vendor" => d.vendor = v,
                "Flags" => {
                    d.flags = v.split(',').map(|s| s.trim().to_string()).collect();
                    d.updateable = d
                        .flags
                        .iter()
                        .any(|f| f.contains("updatable") || f.contains("supported"));
                }
                _ => {}
            }
        }
    }
    if let Some(d) = cur.take() {
        if !d.device_id.is_empty() {
            out.push(d);
        }
    }
    out
}

/// `fwupdmgr get-devices` backend.
pub fn get_devices() -> Result<Vec<FirmwareDevice>, String> {
    let out = std::process::Command::new("fwupdmgr")
        .args(["get-devices", "--no-unreported-check"])
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err("fwupdmgr failed".into());
    }
    Ok(parse_devices(&String::from_utf8_lossy(&out.stdout)))
}

/// Update check backend.
pub fn check_updates() -> Result<String, String> {
    let out = std::process::Command::new("fwupdmgr")
        .args(["refresh", "--force"])
        .output()
        .map_err(|e| e.to_string())?;
    let _ = out;
    let out2 = std::process::Command::new("fwupdmgr")
        .args(["get-updates"])
        .output()
        .map_err(|e| e.to_string())?;
    Ok(String::from_utf8_lossy(&out2.stdout).into_owned())
}

/// Install plan for a device (dry-run argv).
pub fn install_argv(device_id: &str, allow_reboot: bool, version: Option<&str>) -> Vec<String> {
    let mut v = vec!["fwupdmgr".into(), "install".into(), device_id.into()];
    if let Some(ver) = version {
        v.push(ver.into());
    }
    if allow_reboot {
        v.push("--allow-reboot".into());
    }
    v
}

/// Refresh plan.
pub fn refresh_argv() -> Vec<String> {
    vec!["fwupdmgr".into(), "refresh".into(), "--force".into()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_devices_blocks() {
        let t = "Device ID:          abc-123\nName:              SSD Firmware\n\
                 Current version:   1.2.3\nVendor:            Samsung\n\
                 Flags:             updatable,registered\n\n\
                 Device ID:          def-456\nName:              NIC\n\
                 Current version:   4.5.6\nVendor:            Intel\nFlags: internal\n";
        let v = parse_devices(t);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].device_id, "abc-123");
        assert_eq!(v[0].name, "SSD Firmware");
        assert!(v[0].updateable);
        assert!(!v[1].updateable);
    }

    #[test]
    fn install_argv_shape() {
        let a = install_argv("abc", true, Some("1.0"));
        assert_eq!(
            a,
            vec!["fwupdmgr", "install", "abc", "1.0", "--allow-reboot"]
        );
        let r = refresh_argv();
        assert!(r.contains(&"--force".to_string()));
    }
}
