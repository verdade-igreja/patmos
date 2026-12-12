//! Open the system file manager with a file selected.
//!
//! Windows uses Explorer, macOS uses Finder, and other Unix desktops use the FreeDesktop file
//! manager interface, then the folder itself when that interface is missing.

use std::io::Error;
use std::path::Path;
use std::process::Command;

/// Shows `path` in the system file manager. The path is the stored media file.
pub fn show_in_folder(path: &Path) -> Result<(), Error> {
    let path = if path.exists() {
        path.canonicalize()?
    } else {
        path.to_path_buf()
    };
    show(&path)
}

fn show(path: &Path) -> Result<(), Error> {
    #[cfg(windows)]
    {
        Command::new("explorer")
            .arg(format!("/select,{}", path.display()))
            .spawn()?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        let status = Command::new("open").arg("-R").arg(path).status()?;
        if status.success() {
            Ok(())
        } else {
            Err(Error::other(format!("open exited {status}")))
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let uri = file_uri(path);
        let dbus = Command::new("dbus-send")
            .args([
                "--session",
                "--dest=org.freedesktop.FileManager1",
                "--type=method_call",
                "/org/freedesktop/FileManager1",
                "org.freedesktop.FileManager1.ShowItems",
                &format!("array:string:{uri}"),
                "string:",
            ])
            .status();
        if dbus.is_ok_and(|status| status.success()) {
            return Ok(());
        }
        let folder = path.parent().unwrap_or(path);
        let status = Command::new("xdg-open").arg(folder).status()?;
        if status.success() {
            Ok(())
        } else {
            Err(Error::other(format!("xdg-open exited {status}")))
        }
    }
}

/// `file://` URI for a local path. Spaces and other reserved bytes are percent-encoded.
#[cfg(all(unix, not(target_os = "macos")))]
fn file_uri(path: &Path) -> String {
    let text = path.to_string_lossy();
    let mut out = String::from("file://");
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[cfg(all(test, unix, not(target_os = "macos")))]
mod tests {
    use super::*;

    #[test]
    fn a_path_with_a_space_is_a_file_uri() {
        let uri = file_uri(Path::new("/tmp/minha pasta/clip.mp4"));
        assert_eq!(uri, "file:///tmp/minha%20pasta/clip.mp4");
    }
}
