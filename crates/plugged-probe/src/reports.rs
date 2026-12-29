// SPDX-License-Identifier: AGPL-3.0-or-later

//! Guard native file picker results before any Fleet read or report write.
//! Never follow links or try to open a network path to find out if it works.
use std::io::{self, Read, Write};
use std::path::{Component, Path};

const LIMIT: u64 = 16 << 20;

fn denied() -> io::Error {
    io::Error::new(
        io::ErrorKind::PermissionDenied,
        "Choose an ordinary local file",
    )
}

#[cfg(windows)]
#[allow(unsafe_code)]
fn local_volume(path: &Path) -> bool {
    use std::path::Prefix;
    use windows::{Win32::Storage::FileSystem::GetDriveTypeW, core::PCWSTR};
    let Some(Component::Prefix(p)) = path.components().next() else {
        return false;
    };
    let Prefix::Disk(letter) = p.kind() else {
        return false;
    };
    let root = [letter as u16, b':' as u16, b'\\' as u16, 0];
    // SAFETY: GetDriveTypeW queries the type of this NUL-terminated drive root.
    // Allow removable, fixed, CD and RAM disks only. Reject mapped network drives.
    matches!(
        unsafe { GetDriveTypeW(PCWSTR(root.as_ptr())) },
        2 | 3 | 5 | 6
    )
}

#[cfg(target_os = "linux")]
fn local_volume(path: &Path) -> bool {
    // Check the mount table without touching the selected mount. Unknown
    // filesystems (including remote FUSE and automounts) fail closed.
    let Ok(table) = std::fs::read_to_string("/proc/self/mountinfo") else {
        return false;
    };
    table
        .lines()
        .filter_map(|line| {
            let (fields, info) = line.split_once(" - ")?;
            let root = fields
                .split_whitespace()
                .nth(4)?
                .replace("\\040", " ")
                .replace("\\011", "\t")
                .replace("\\012", "\n")
                .replace("\\134", "\\");
            path.starts_with(&root)
                .then_some((root.len(), info.split_whitespace().next()?))
        })
        .max_by_key(|v| v.0)
        .is_some_and(|(_, fs)| {
            matches!(
                fs,
                "ext2"
                    | "ext3"
                    | "ext4"
                    | "btrfs"
                    | "xfs"
                    | "overlay"
                    | "tmpfs"
                    | "exfat"
                    | "vfat"
                    | "ntfs3"
                    | "f2fs"
                    | "zfs"
                    | "iso9660"
                    | "squashfs"
                    | "udf"
                    | "ramfs"
                    | "bcachefs"
            )
        })
}

#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
fn local_volume(path: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let Some(dir) = path.parent() else {
        return false;
    };
    let Ok(name) = std::ffi::CString::new(dir.as_os_str().as_bytes()) else {
        return false;
    };
    let mut info = std::mem::MaybeUninit::<libc::statfs>::uninit();
    // SAFETY: statfs reads the enclosing filesystem flags into a valid output buffer.
    unsafe {
        libc::statfs(name.as_ptr(), info.as_mut_ptr()) == 0
            && info.assume_init().f_flags & libc::MNT_LOCAL as u32 != 0
    }
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn local_volume(_: &Path) -> bool {
    false
}

fn validate(path: &Path, saving: bool) -> io::Result<()> {
    if !path.is_absolute() || path.file_name().is_none() ||
       path.components().any(|c| matches!(c,Component::ParentDir) ||
           matches!(c,Component::Normal(name) if cfg!(windows) && name.to_string_lossy().contains(':'))) ||
       !local_volume(path) { return Err(denied()); }
    // Walk from the root so a redirected parent is rejected before its children.
    for part in path.ancestors().collect::<Vec<_>>().into_iter().rev() {
        let meta = match part.symlink_metadata() {
            Err(e) if saving && part == path && e.kind() == io::ErrorKind::NotFound => {
                return Ok(());
            }
            other => other?,
        };
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            // Reparse points and offline/recall-on-access cloud placeholders.
            if meta.file_attributes() & (0x400 | 0x1000 | 0x40000 | 0x400000) != 0 {
                return Err(denied());
            }
        }
        if meta.is_symlink() || (part == path && !meta.is_file()) {
            return Err(denied());
        }
    }
    Ok(())
}

/// Read a bounded local JSON file. Never enumerate a directory.
pub fn read(path: &Path) -> io::Result<Vec<u8>> {
    if !path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("json"))
    {
        return Err(denied());
    }
    validate(path, false)?;
    let mut data = Vec::new();
    std::fs::File::open(path)?
        .take(LIMIT + 1)
        .read_to_end(&mut data)?;
    if data.len() as u64 > LIMIT {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "File exceeds 16 MiB",
        ));
    }
    Ok(data)
}

/// Only save on a direct user action. Private files get a new name and
/// user-only permissions on Unix, never a pre-existing file's permissions.
pub fn save(path: &Path, text: &str, private: bool) -> io::Result<()> {
    validate(path, true)?;
    let mut options = std::fs::OpenOptions::new();
    options
        .write(true)
        .create(true)
        .truncate(true)
        .create_new(private);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)?.write_all(text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reject_redirected_paths_before_opening() {
        for path in [
            r"\\server\share\report.json",
            r"\\?\UNC\server\share\x.json",
            r"\\.\pipe\test.json",
            "../report.json",
            "report.json",
            r"C:\folder\..\name.json",
            r"C:\file:stream.json",
        ] {
            assert!(validate(Path::new(path), true).is_err());
        }
    }

    #[test]
    fn local_round_trip_and_no_private_overwrite() {
        let tmp = std::env::temp_dir().canonicalize().unwrap();
        #[cfg(windows)]
        let tmp = std::path::PathBuf::from(tmp.to_string_lossy().trim_start_matches(r"\\?\"));
        let dir = tmp.join(format!("plugged-local-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("report.JSON");
        save(&path, "{}", true).unwrap();
        assert!(save(&path, "second", true).is_err());
        assert_eq!(read(&path).unwrap(), b"{}");
        assert!(read(&dir).is_err());
        let f = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
        f.set_len(LIMIT + 1).unwrap();
        drop(f);
        assert!(read(&path).is_err());
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
