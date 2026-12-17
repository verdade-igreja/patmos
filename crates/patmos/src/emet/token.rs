//! Where Patmos keeps the Emet token: out of the library database, and never behind a prompt.
//!
//! The projection computer is shared and volunteers do not type a system password, so the
//! store must open silently. Windows keeps the token in Credential Manager. macOS and Linux
//! keep it in `emet-token` beside the library, readable by this user only: the macOS builds
//! are unsigned, and the Keychain would ask for the login password after every update.

use std::io;
use std::path::{Path, PathBuf};

const FILE_NAME: &str = "emet-token";

/// The token's place for one library folder.
pub(crate) struct TokenStore {
    #[cfg_attr(windows, allow(dead_code))]
    file: PathBuf,
    #[cfg(windows)]
    target: String,
}

impl TokenStore {
    /// The store that belongs with the library kept in `dir`.
    pub(crate) fn beside(dir: &Path) -> Self {
        Self {
            file: dir.join(FILE_NAME),
            #[cfg(windows)]
            target: format!("Patmos Emet token ({})", dir.display()),
        }
    }

    /// The saved token, or an empty string when there is none.
    pub(crate) fn read(&self) -> io::Result<String> {
        #[cfg(windows)]
        let token = credential::read(&self.target);
        #[cfg(not(windows))]
        let token = match std::fs::read_to_string(&self.file) {
            Ok(text) => Ok(text.trim().to_owned()),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(String::new()),
            Err(err) => Err(err),
        };
        token
    }

    /// Saves `token`. An empty token removes the saved one.
    pub(crate) fn write(&self, token: &str) -> io::Result<()> {
        let token = token.trim();
        #[cfg(windows)]
        let done = if token.is_empty() {
            credential::delete(&self.target)
        } else {
            credential::write(&self.target, token)
        };
        #[cfg(not(windows))]
        let done = if token.is_empty() {
            match std::fs::remove_file(&self.file) {
                Err(err) if err.kind() != io::ErrorKind::NotFound => Err(err),
                _ => Ok(()),
            }
        } else {
            write_private(&self.file, token)
        };
        done
    }
}

/// Writes a sibling file readable by this user only, then renames it over `path`, so the token
/// is never readable by others, not even for a moment, and a crash leaves the old one whole.
#[cfg(not(windows))]
fn write_private(path: &Path, token: &str) -> io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

    let staged = path.with_extension("new");
    let _ = std::fs::remove_file(&staged);
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&staged)?;
    file.write_all(token.as_bytes())?;
    file.sync_all()?;
    drop(file);
    std::fs::set_permissions(&staged, std::fs::Permissions::from_mode(0o600))?;
    std::fs::rename(&staged, path)
}

/// Credential Manager: a generic credential, kept for this Windows user on this computer.
/// Reading and writing it never shows a prompt.
#[cfg(windows)]
mod credential {
    use std::io;

    const CRED_TYPE_GENERIC: u32 = 1;
    const CRED_PERSIST_LOCAL_MACHINE: u32 = 2;
    const ERROR_NOT_FOUND: i32 = 1168;

    #[repr(C)]
    struct FileTime {
        low: u32,
        high: u32,
    }

    /// `CREDENTIALW`.
    #[repr(C)]
    struct Credential {
        flags: u32,
        kind: u32,
        target_name: *mut u16,
        comment: *mut u16,
        last_written: FileTime,
        blob_size: u32,
        blob: *mut u8,
        persist: u32,
        attribute_count: u32,
        attributes: *mut core::ffi::c_void,
        target_alias: *mut u16,
        user_name: *mut u16,
    }

    #[cfg(target_pointer_width = "64")]
    const _: () = assert!(std::mem::size_of::<Credential>() == 80);

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn CredReadW(
            target: *const u16,
            kind: u32,
            flags: u32,
            credential: *mut *mut Credential,
        ) -> i32;
        fn CredWriteW(credential: *const Credential, flags: u32) -> i32;
        fn CredDeleteW(target: *const u16, kind: u32, flags: u32) -> i32;
        fn CredFree(buffer: *const core::ffi::c_void);
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn not_found(err: &io::Error) -> bool {
        err.raw_os_error() == Some(ERROR_NOT_FOUND)
    }

    pub(super) fn read(target: &str) -> io::Result<String> {
        let target = wide(target);
        let mut found: *mut Credential = std::ptr::null_mut();
        // SAFETY: `target` ends in a zero; on success `found` is freed with `CredFree` below.
        let ok = unsafe { CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &raw mut found) };
        if ok == 0 {
            let err = io::Error::last_os_error();
            return if not_found(&err) {
                Ok(String::new())
            } else {
                Err(err)
            };
        }
        // SAFETY: `found` points at the credential Windows allocated; the blob is
        // `blob_size` bytes long, and both are read before `CredFree`.
        let bytes = unsafe {
            let credential = &*found;
            let bytes = if credential.blob.is_null() {
                Vec::new()
            } else {
                std::slice::from_raw_parts(credential.blob, credential.blob_size as usize).to_vec()
            };
            CredFree(found.cast());
            bytes
        };
        String::from_utf8(bytes)
            .map(|text| text.trim().to_owned())
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))
    }

    pub(super) fn write(target: &str, token: &str) -> io::Result<()> {
        let mut target = wide(target);
        let mut user = wide("Patmos");
        let mut blob = token.as_bytes().to_vec();
        let blob_size = u32::try_from(blob.len())
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidInput, err))?;
        let credential = Credential {
            flags: 0,
            kind: CRED_TYPE_GENERIC,
            target_name: target.as_mut_ptr(),
            comment: std::ptr::null_mut(),
            last_written: FileTime { low: 0, high: 0 },
            blob_size,
            blob: blob.as_mut_ptr(),
            persist: CRED_PERSIST_LOCAL_MACHINE,
            attribute_count: 0,
            attributes: std::ptr::null_mut(),
            target_alias: std::ptr::null_mut(),
            user_name: user.as_mut_ptr(),
        };
        // SAFETY: every pointer in `credential` borrows a buffer that lives past this call.
        if unsafe { CredWriteW(&raw const credential, 0) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    pub(super) fn delete(target: &str) -> io::Result<()> {
        let target = wide(target);
        // SAFETY: `target` ends in a zero.
        if unsafe { CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) } == 0 {
            let err = io::Error::last_os_error();
            if !not_found(&err) {
                return Err(err);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::TokenStore;

    #[test]
    fn a_saved_token_reads_back_and_an_empty_one_removes_it() {
        let dir = tempfile::TempDir::new().expect("dir");
        let store = TokenStore::beside(dir.path());
        assert_eq!(store.read().expect("read"), "");

        store.write(" segredo \n").expect("write");
        assert_eq!(store.read().expect("read"), "segredo");
        store.write("outro").expect("replace");
        assert_eq!(store.read().expect("read"), "outro");

        store.write("").expect("remove");
        assert_eq!(store.read().expect("read"), "");
        store.write("").expect("removing nothing is fine");
    }

    #[cfg(unix)]
    #[test]
    fn the_file_is_readable_by_this_user_only() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::TempDir::new().expect("dir");
        let store = TokenStore::beside(dir.path());
        store.write("segredo").expect("write");
        let mode = std::fs::metadata(dir.path().join(super::FILE_NAME))
            .expect("file")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }
}
