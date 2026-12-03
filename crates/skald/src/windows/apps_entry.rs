//! The entry Skald's setup makes in Settings › Apps (D-103): a key under the user's Uninstall key, named by
//! the setup's fixed id, whose version Windows shows beside Skald's name. A Skald that updated itself in
//! place (D-99) is newer than the setup that wrote the entry, so each start writes its own version into the
//! entry that names its folder. A Skald the setup did not install, as an unpacked zip, Scoop or winget,
//! finds no entry naming its folder and leaves the registry alone.

use std::path::Path;
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows_sys::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegGetValueW, RegSetKeyValueW,
};

use crate::say::Line;

/// The key the setup writes, from its `AppId` in packaging/windows/skald.iss; Inno Setup adds `_is1`.
const ENTRY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{D25FBA40-26D9-4E42-A5FF-06EAE068CAA5}_is1";
/// The folder the setup installed into, with a backslash at its end.
const LOCATION: &str = "InstallLocation";
const VERSION: &str = "DisplayVersion";

/// Writes this build's version into the setup's entry when the entry names this build's folder and shows
/// another version; says why it could not.
pub(crate) fn follow() -> Option<Line> {
    let executable = std::env::current_exe().ok()?;
    let folder = executable.parent()?;
    follow_in(ENTRY, folder, env!("CARGO_PKG_VERSION"))
        .err()
        .map(|error| Line::AppsEntryFailed(error.to_string()))
}

/// As [`follow`], for the entry under `key` and the build in `folder`; whether the version was written.
fn follow_in(key: &str, folder: &Path, version: &str) -> std::io::Result<bool> {
    let Some(location) = read(key, LOCATION)? else {
        return Ok(false);
    };
    if !same_folder(&location, folder) || read(key, VERSION)?.as_deref() == Some(version) {
        return Ok(false);
    }
    write(key, VERSION, version)?;
    Ok(true)
}

/// Whether the entry's folder is this one: Windows compares paths without regard to case, and the setup
/// writes the folder with a backslash at its end.
fn same_folder(location: &str, folder: &Path) -> bool {
    let plain = |path: &str| path.trim_end_matches(['\\', '/']).to_lowercase();
    plain(location) == plain(&folder.to_string_lossy())
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// A string value under the user's `key`, or `None` when the key or the value is not there.
fn read(key: &str, name: &str) -> std::io::Result<Option<String>> {
    let (key, name) = (wide(key), wide(name));
    let mut size = 0u32;
    // Safety: NUL-terminated names; the first call asks only for the size.
    let asked = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            &mut size,
        )
    };
    if asked == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if asked != ERROR_SUCCESS {
        return Err(std::io::Error::from_raw_os_error(asked as i32));
    }
    let mut buffer = vec![0u16; (size as usize).div_ceil(2)];
    // Safety: as above, with a buffer of the size the first call gave.
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            buffer.as_mut_ptr().cast(),
            &mut size,
        )
    };
    if read != ERROR_SUCCESS {
        return Err(std::io::Error::from_raw_os_error(read as i32));
    }
    let text = String::from_utf16_lossy(&buffer);
    Ok(Some(text.trim_end_matches('\0').to_owned()))
}

fn write(key: &str, name: &str, text: &str) -> std::io::Result<()> {
    let (key, name, data) = (wide(key), wide(name), wide(text));
    // Safety: NUL-terminated names and a NUL-terminated string of the size given, in bytes.
    let written = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            REG_SZ,
            data.as_ptr().cast(),
            (data.len() * size_of::<u16>()) as u32,
        )
    };
    if written != ERROR_SUCCESS {
        return Err(std::io::Error::from_raw_os_error(written as i32));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use windows_sys::Win32::System::Registry::RegDeleteTreeW;

    use super::*;

    /// A key of its own under the user's hive for one test, removed when dropped.
    struct ScratchKey(String);

    impl ScratchKey {
        fn new(name: &str) -> Self {
            Self(format!(
                r"Software\icebit-skald-test\{}-{name}",
                std::process::id()
            ))
        }
    }

    impl Drop for ScratchKey {
        fn drop(&mut self) {
            let key = wide(&self.0);
            // Safety: a NUL-terminated name under the user's own hive.
            unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, key.as_ptr()) };
        }
    }

    #[test]
    fn folders_match_without_regard_to_case_or_the_closing_backslash() {
        let folder = Path::new(r"C:\Users\Kari\AppData\Local\Programs\Skald");
        assert!(same_folder(
            r"C:\Users\Kari\AppData\Local\Programs\Skald\",
            folder
        ));
        assert!(same_folder(
            r"c:\users\kari\appdata\local\programs\skald",
            folder
        ));
        assert!(!same_folder(
            r"C:\Users\Kari\AppData\Local\Programs\Skald-old\",
            folder
        ));
        assert!(!same_folder(r"D:\Skald\", folder));
    }

    #[test]
    fn the_entry_naming_this_folder_takes_this_version_and_no_other_entry_is_touched() {
        let entry = ScratchKey::new("entry");
        let folder = Path::new(r"C:\Users\Kari\AppData\Local\Programs\Skald");

        assert!(
            !follow_in(&entry.0, folder, "0.1.2").unwrap(),
            "no entry: a zip, Scoop or winget"
        );
        assert_eq!(read(&entry.0, VERSION).unwrap(), None);

        write(
            &entry.0,
            LOCATION,
            r"C:\Users\Kari\AppData\Local\Programs\Skald\",
        )
        .unwrap();
        write(&entry.0, VERSION, "0.1.1").unwrap();
        assert!(follow_in(&entry.0, folder, "0.1.2").unwrap());
        assert_eq!(read(&entry.0, VERSION).unwrap().as_deref(), Some("0.1.2"));
        assert!(
            !follow_in(&entry.0, folder, "0.1.2").unwrap(),
            "the same version is not written again"
        );

        let elsewhere = Path::new(r"C:\Users\Kari\Downloads\skald-0.1.3-windows-x86_64");
        assert!(!follow_in(&entry.0, elsewhere, "0.1.3").unwrap());
        assert_eq!(
            read(&entry.0, VERSION).unwrap().as_deref(),
            Some("0.1.2"),
            "a Skald from another folder leaves the entry alone"
        );
    }
}
