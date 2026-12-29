//! Self-contained Windows installer & uninstaller for SL mk2 x Ableton Live 12.
//!
//! Embeds the prebuilt native Rust engine (`sl-mk2-ableton.exe`) and the
//! Ableton Live 12 Python Remote Script (`SL_mk2_Link/*.py`) at compile time,
//! requiring zero external files, ZIP extraction, PowerShell policies, or Rust
//! on the user's machine.

use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::Duration;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const REMOTE_SCRIPT_DIR_NAME: &str = "SL_mk2_Link";
const ENGINE_EXE_NAME: &str = "sl-mk2-ableton.exe";

const EMBEDDED_FILES: &[(&str, &[u8])] = &[
    (
        "__init__.py",
        include_bytes!("../../SL_mk2_Link/__init__.py"),
    ),
    ("config.py", include_bytes!("../../SL_mk2_Link/config.py")),
    (
        "live_state.py",
        include_bytes!("../../SL_mk2_Link/live_state.py"),
    ),
    (
        "bridge_surface.py",
        include_bytes!("../../SL_mk2_Link/bridge_surface.py"),
    ),
    (
        ENGINE_EXE_NAME,
        include_bytes!("../../sl_mk2_bridge_rs/target/release/sl-mk2-ableton.exe"),
    ),
];

#[cfg(windows)]
mod win_console {
    #[link(name = "kernel32")]
    extern "system" {
        fn SetConsoleOutputCP(w_code_page_id: u32) -> i32;
        fn SetConsoleTitleW(lp_console_title: *const u16) -> i32;
    }

    pub fn init(title: &str) {
        unsafe {
            SetConsoleOutputCP(65001);
            let wide: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
            SetConsoleTitleW(wide.as_ptr());
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Action {
    Interactive,
    Install,
    Uninstall,
}

#[derive(Debug, Clone)]
struct CliOptions {
    action: Action,
    user_library: Option<PathBuf>,
    non_interactive: bool,
}

fn parse_args() -> CliOptions {
    let mut opts = CliOptions {
        action: Action::Interactive,
        user_library: None,
        non_interactive: false,
    };
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--install" | "-i" => opts.action = Action::Install,
            "--uninstall" | "-u" => opts.action = Action::Uninstall,
            "--yes" | "-y" => opts.non_interactive = true,
            "--path" | "-p" => {
                if let Some(p) = args.next() {
                    opts.user_library = Some(PathBuf::from(p));
                }
            }
            "--help" | "-h" => {
                println!("SL mk2 x Ableton Live 12 Setup ({})", VERSION);
                println!();
                println!("Usage:");
                println!("  Double-click to run interactively, or pass CLI flags:");
                println!("  --install, -i        Install or update SL_mk2_Link");
                println!("  --uninstall, -u      Remove SL_mk2_Link from Ableton Live");
                println!("  --path, -p <dir>     Custom Ableton User Library path");
                println!("  --yes, -y            Exit immediately without waiting for Enter");
                std::process::exit(0);
            }
            _ => {}
        }
    }
    opts
}

fn default_user_library() -> Option<PathBuf> {
    let profile = env::var_os("USERPROFILE")?;
    Some(
        PathBuf::from(profile)
            .join("Documents")
            .join("Ableton")
            .join("User Library"),
    )
}

fn stop_running_engines() {
    #[cfg(windows)]
    {
        let _ = Command::new("taskkill")
            .args(["/F", "/IM", ENGINE_EXE_NAME])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        thread::sleep(Duration::from_millis(250));
    }
}

fn install_to(user_library: &Path) -> io::Result<PathBuf> {
    stop_running_engines();

    let remote_scripts = user_library.join("Remote Scripts");
    let dest_dir = remote_scripts.join(REMOTE_SCRIPT_DIR_NAME);

    fs::create_dir_all(&remote_scripts)?;

    if dest_dir.exists() {
        fs::remove_dir_all(&dest_dir)?;
    }
    fs::create_dir_all(&dest_dir)?;

    for (name, bytes) in EMBEDDED_FILES {
        let out_path = dest_dir.join(name);
        fs::write(&out_path, bytes)?;
    }

    Ok(dest_dir)
}

fn uninstall_from(user_library: &Path) -> io::Result<Vec<PathBuf>> {
    stop_running_engines();

    let target = user_library
        .join("Remote Scripts")
        .join(REMOTE_SCRIPT_DIR_NAME);
    let mut removed = Vec::new();
    if target.exists() {
        fs::remove_dir_all(&target)?;
        removed.push(target);
    }
    Ok(removed)
}

fn prompt_line(label: &str) -> String {
    print!("{}", label);
    let _ = io::stdout().flush();
    let mut buf = String::new();
    let _ = io::stdin().read_line(&mut buf);
    buf.trim().to_string()
}

fn wait_for_enter() {
    println!();
    let _ = prompt_line("Press Enter to close...");
}

fn print_banner() {
    println!("============================================================");
    println!("  SL mk2 x Ableton Live 12 -- Setup ({})", VERSION);
    println!("  Studiologic SL73 mk2 / SL88 mk2 / SL88 GT mk2");
    println!("============================================================");
    println!();
}

fn print_ableton_steps(dest_dir: &Path) {
    println!();
    println!("[OK] Installed successfully!");
    println!("     Folder: {}", dest_dir.display());
    println!();
    println!("Next steps in Ableton Live 12:");
    println!("  1. Restart Ableton Live 12 (nothing else to launch).");
    println!("  2. Open Settings (Ctrl + ,) -> Link, Tempo & MIDI:");
    println!("       - Control Surface : SL_mk2_Link");
    println!("       - Input           : None");
    println!("       - Output          : None");
    println!("  3. Under MIDI Ports:");
    println!("       - Input  'SL'          : Track ON  (for normal keyboard mode)");
    println!("       - Input  'SL (Port 3)' : Track ON  (required to play notes in App Mode!),");
    println!("                                Sync & Remote OFF");
    println!("       - Output 'SL (Port 3)' : all checkboxes OFF");
    println!("  4. On your SL mk2, press APP -> select 'Ableton Live'!");
    println!();
    println!("You can safely delete this setup file afterwards.");
}

fn main() {
    #[cfg(windows)]
    win_console::init(&format!("SL mk2 x Ableton Live 12 - Setup ({})", VERSION));

    let opts = parse_args();
    print_banner();

    let mut user_library = match opts.user_library.or_else(default_user_library) {
        Some(p) => p,
        None => {
            eprintln!("[ERROR] Could not detect USERPROFILE. Pass --path <Ableton User Library>.");
            if !opts.non_interactive {
                wait_for_enter();
            }
            std::process::exit(1);
        }
    };

    let chosen_action = if opts.action != Action::Interactive {
        opts.action
    } else {
        loop {
            let exists_hint = if user_library.exists() {
                "found"
            } else {
                "will be created"
            };
            println!(
                "Ableton User Library ({}):\n  {}",
                exists_hint,
                user_library.display()
            );
            println!();
            println!("  [1] Install / Update SL_mk2_Link   (default: press Enter)");
            println!("  [2] Uninstall SL_mk2_Link");
            println!("  [3] Change Ableton User Library path");
            println!();
            let choice = prompt_line("Choice [1]: ");
            match choice.as_str() {
                "" | "1" | "i" | "I" => break Action::Install,
                "2" | "u" | "U" => break Action::Uninstall,
                "3" => {
                    let custom = prompt_line("Enter Ableton User Library path: ");
                    let trimmed = custom.trim_matches('"').trim();
                    if !trimmed.is_empty() {
                        user_library = PathBuf::from(trimmed);
                    }
                    println!();
                }
                _ => {
                    println!("Please enter 1, 2, or 3.\n");
                }
            }
        }
    };

    let exit_code = match chosen_action {
        Action::Install | Action::Interactive => {
            println!("Installing SL_mk2_Link ({} files)...", EMBEDDED_FILES.len());
            match install_to(&user_library) {
                Ok(dest_dir) => {
                    print_ableton_steps(&dest_dir);
                    0
                }
                Err(err) => {
                    eprintln!("\n[ERROR] Installation failed: {}", err);
                    eprintln!("Make sure Ableton Live is closed and try again.");
                    1
                }
            }
        }
        Action::Uninstall => {
            println!("Removing SL_mk2_Link...");
            match uninstall_from(&user_library) {
                Ok(removed) if removed.is_empty() => {
                    println!("\n[OK] Nothing to remove (SL_mk2_Link was not installed).");
                    0
                }
                Ok(removed) => {
                    println!("\n[OK] Uninstalled cleanly:");
                    for p in removed {
                        println!("     Removed: {}", p.display());
                    }
                    0
                }
                Err(err) => {
                    eprintln!("\n[ERROR] Uninstall failed: {}", err);
                    eprintln!("Make sure Ableton Live is closed and try again.");
                    1
                }
            }
        }
    };

    if !opts.non_interactive {
        wait_for_enter();
    }
    std::process::exit(exit_code);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_embedded_payloads_non_empty() {
        assert_eq!(EMBEDDED_FILES.len(), 5);
        for (name, data) in EMBEDDED_FILES {
            assert!(!data.is_empty(), "Embedded file {} is empty", name);
        }
        // Verify PE header ('MZ') on embedded Windows binary
        let exe = EMBEDDED_FILES
            .iter()
            .find(|(n, _)| *n == ENGINE_EXE_NAME)
            .unwrap()
            .1;
        assert_eq!(&exe[0..2], b"MZ");
    }

    #[test]
    fn test_install_and_uninstall_roundtrip() {
        let tmp = env::temp_dir().join(format!("sl_mk2_setup_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);

        let installed = install_to(&tmp).expect("install_to should succeed");
        assert!(installed.join("__init__.py").is_file());
        assert!(installed.join("bridge_surface.py").is_file());
        assert!(installed.join(ENGINE_EXE_NAME).is_file());

        let removed = uninstall_from(&tmp).expect("uninstall_from should succeed");
        assert_eq!(removed.len(), 1);
        assert!(!installed.exists());

        let _ = fs::remove_dir_all(&tmp);
    }
}
