#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! sigmaos-fwupd — firmware update CLI.
//!
//! Usage:
//!   sigmaos-fwupd devices            # list firmware devices
//!   sigmaos-fwupd updates            # check for updates
//!   sigmaos-fwupd install <id> [ver] [--allow-reboot] [--yes]
//!   sigmaos-fwupd refresh [--yes]

use firmware_installation as lib;
use std::process::ExitCode;

fn run(argv: &[String]) -> ExitCode {
    match std::process::Command::new(&argv[0])
        .args(&argv[1..])
        .status()
    {
        Ok(s) if s.success() => ExitCode::SUCCESS,
        Ok(s) => ExitCode::from(s.code().unwrap_or(1) as u8),
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: sigmaos-fwupd <devices|updates|install|refresh> ...");
        return ExitCode::from(2);
    }
    let yes = args.iter().any(|a| a == "--yes");
    match args[1].as_str() {
        "devices" => match lib::get_devices() {
            Ok(v) => {
                for d in &v {
                    println!(
                        "{:<20} {:<30} {:<12} {} {}",
                        d.device_id,
                        d.name,
                        d.version,
                        d.vendor,
                        if d.updateable { "[updatable]" } else { "" }
                    );
                }
                println!("{} device(s)", v.len());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("{e}");
                ExitCode::FAILURE
            }
        },
        "updates" => match lib::check_updates() {
            Ok(t) => {
                print!("{t}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("{e}");
                ExitCode::FAILURE
            }
        },
        "install" => {
            let Some(id) = args.get(2) else {
                eprintln!(
                    "usage: sigmaos-fwupd install <device-id> [version] [--allow-reboot] [--yes]"
                );
                return ExitCode::from(2);
            };
            let ver = args
                .get(3)
                .filter(|a| !a.starts_with('-'))
                .map(String::as_str);
            let argv = lib::install_argv(id, args.iter().any(|a| a == "--allow-reboot"), ver);
            if !yes {
                println!("# plan: {}", argv.join(" "));
                return ExitCode::SUCCESS;
            }
            run(&argv)
        }
        "refresh" => {
            let argv = lib::refresh_argv();
            if !yes {
                println!("# plan: {}", argv.join(" "));
                return ExitCode::SUCCESS;
            }
            run(&argv)
        }
        _ => {
            eprintln!("usage: sigmaos-fwupd <devices|updates|install|refresh> ...");
            ExitCode::from(2)
        }
    }
}
