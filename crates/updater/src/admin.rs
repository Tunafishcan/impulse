//! An executable where only an administrator may change it (Program Files): its update waits in the user's own folder until
//! Windows asks them, then an elevated Impulse puts it in place and ends.

use std::{
    env,
    ffi::{OsStr, OsString},
    fs::{self, OpenOptions},
    io::{self, ErrorKind},
    mem,
    os::windows::{
        ffi::OsStrExt,
        fs::OpenOptionsExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::{Path, PathBuf},
    ptr,
};

use anyhow::{Context, Result, ensure};
use windows_sys::{
    Win32::{
        Foundation::{ERROR_CANCELLED, WAIT_OBJECT_0},
        Storage::FileSystem::{DELETE, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, MOVEFILE_DELAY_UNTIL_REBOOT, MoveFileExW},
        System::Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject},
        UI::{
            Shell::{SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW},
            WindowsAndMessaging::SW_SHOWNORMAL,
        },
    },
    core::w,
};

use crate::{
    feed::{ASSET, ASSET_ZIP, Release},
    install::{MAX_SIZE, beside, get, stage, swap, verify},
};

/// The elevated Impulse's flag, followed by the kept release and its digest.
const INSTALL: &str = "--install";

/// Whether only an administrator may change `exe`, which may run, or its folder: a file moved there keeps the rights it
/// had, so each is asked.
pub fn protected(exe: &Path) -> bool {
    let shared = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;
    let file = OpenOptions::new().access_mode(DELETE).share_mode(shared).open(exe).err();
    let folder = disk::stage(exe.parent().unwrap_or(Path::new(""))).err().and_then(|e| e.downcast::<io::Error>().ok());
    [file, folder].into_iter().flatten().any(|e| e.kind() == ErrorKind::PermissionDenied)
}

/// Downloads the release into `dir` as it comes, for `install`. One there already is not fetched again.
pub fn keep(release: &Release, dir: &Path) -> Result<PathBuf> {
    let kept = dir.join(if release.zip { ASSET_ZIP } else { ASSET });
    if !disk::bounded_file(&kept, MAX_SIZE).is_ok_and(|body| verify(&body, &release.sha256).is_ok()) {
        disk::replace(&kept, &get(&release.url, &release.sha256, MAX_SIZE)?)?;
    }
    Ok(kept)
}

/// Asks Windows to let `exe` put `kept`, a release of digest `sha256`, in its own place, and waits for it. `false`: the
/// user declined.
pub fn install(exe: &Path, kept: &Path, sha256: &str) -> Result<bool> {
    let args = [INSTALL, kept.to_str().context("the release's path is not text")?, sha256];
    let Some(process) = elevated(exe, &line(&args))? else { return Ok(false) };
    let mut code = 0;
    // SAFETY: a live process handle, owned by `process`.
    let ended = unsafe {
        WaitForSingleObject(process.as_raw_handle(), INFINITE) == WAIT_OBJECT_0
            && GetExitCodeProcess(process.as_raw_handle(), &mut code) != 0
    };
    ensure!(ended, "the elevated install is lost: {}", io::Error::last_os_error());
    ensure!(code == 0, "the elevated install failed (exit {code})");
    let _ = fs::remove_file(kept);
    Ok(true)
}

/// The elevated side of `install`, when `args` ask for it: what the process ends with.
pub fn installing(mut args: impl Iterator<Item = OsString>) -> Option<i32> {
    args.find(|arg| arg == INSTALL)?;
    let (kept, sha256) = (PathBuf::from(args.next()?), args.next()?.into_string().ok()?);
    let done = env::current_exe().map_err(Into::into).and_then(|exe| {
        put(&exe, &kept, &sha256)?;
        // The Impulse that asked still runs from it, and will not be allowed to remove it.
        let old: Vec<u16> = beside(&exe, ".old").as_os_str().encode_wide().chain([0]).collect();
        // SAFETY: a NUL-terminated path that outlives the call.
        unsafe { MoveFileExW(old.as_ptr(), ptr::null(), MOVEFILE_DELAY_UNTIL_REBOOT) };
        anyhow::Ok(())
    });
    // The code is all the one that waits can log.
    Some(done.map_or_else(|e| e.downcast_ref().and_then(io::Error::raw_os_error).unwrap_or(1), |()| 0))
}

/// Checked again: the user's folder is open to any program of theirs.
fn put(exe: &Path, kept: &Path, sha256: &str) -> Result<()> {
    let body = disk::bounded_file(kept, MAX_SIZE).context("read the release")?;
    verify(&body, sha256)?;
    stage(body, kept.extension() == Some(OsStr::new("zip")), exe)?;
    swap(exe)
}

/// Starts `exe` with `parameters` as administrator through UAC's prompt; `None` when the user declined it.
pub(crate) fn elevated(exe: &Path, parameters: &str) -> Result<Option<OwnedHandle>> {
    let wide = |text: &OsStr| text.encode_wide().chain([0]).collect::<Vec<u16>>();
    let (file, parameters) = (wide(exe.as_os_str()), wide(OsStr::new(parameters)));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpVerb: w!("runas"),
        lpFile: file.as_ptr(),
        lpParameters: parameters.as_ptr(),
        nShow: SW_SHOWNORMAL,
        ..Default::default()
    };
    // SAFETY: the strings are NUL-terminated and outlive the call; `info` carries its own size.
    if unsafe { ShellExecuteExW(&mut info) } != 0 {
        ensure!(!info.hProcess.is_null(), "Windows gave no process");
        // SAFETY: the call's own handle, and nobody else's.
        return Ok(Some(unsafe { OwnedHandle::from_raw_handle(info.hProcess) }));
    }
    let error = io::Error::last_os_error();
    if error.raw_os_error() == Some(ERROR_CANCELLED as i32) {
        return Ok(None);
    }
    Err(error).context("start the executable as administrator")
}

/// A command line of `args`, one holding a space quoted.
pub(crate) fn line(args: &[&str]) -> String {
    let quoted = args.iter().map(|arg| if arg.contains(' ') { format!("\"{arg}\"") } else { (*arg).to_owned() });
    quoted.collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use sha2::{Digest, Sha256};

    use super::*;
    use crate::install::tests::zipped;

    #[test]
    fn a_file_or_a_folder_of_the_systems_is_protected() {
        assert!(!protected(&env::current_exe().unwrap()));
        assert!(protected(&PathBuf::from(env::var_os("SystemRoot").unwrap()).join(r"System32\ping.exe")));
    }

    #[test]
    fn a_kept_release_takes_the_executables_place_only_as_its_digest_says() {
        let temp = tempfile::tempdir().unwrap();
        let (exe, kept) = (temp.path().join("Impulse.exe"), temp.path().join("kept").join(ASSET_ZIP));
        fs::create_dir(kept.parent().unwrap()).unwrap();
        fs::write(&exe, "old").unwrap();
        let zip = zipped(ASSET, b"new");
        fs::write(&kept, &zip).unwrap();
        assert!(put(&exe, &kept, &format!("{:x}", Sha256::digest(b"another"))).is_err());
        assert_eq!(fs::read(&exe).unwrap(), b"old");
        put(&exe, &kept, &format!("{:x}", Sha256::digest(&zip))).unwrap();
        assert_eq!(fs::read(&exe).unwrap(), b"new");
    }

    #[test]
    fn a_kept_release_is_not_fetched_again() {
        let temp = tempfile::tempdir().unwrap();
        let zip = zipped(ASSET, b"new");
        fs::write(temp.path().join(ASSET_ZIP), &zip).unwrap();
        // Nothing answers there: a fetch would fail.
        let release = |sha256| Release {
            version: crate::current(),
            pre: false,
            date: String::new(),
            notes: String::new(),
            url: "http://127.0.0.1:9/Impulse.zip".into(),
            sha256,
            zip: true,
        };
        assert_eq!(keep(&release(format!("{:x}", Sha256::digest(&zip))), temp.path()).unwrap(), temp.path().join(ASSET_ZIP));
        assert!(keep(&release("0".repeat(64)), temp.path()).is_err());
    }

    #[test]
    fn the_elevated_one_is_asked_whole_or_not_at_all() {
        assert_eq!(line(&["--install", r"C:\Users\A B\Impulse.zip", "ab"]), r#"--install "C:\Users\A B\Impulse.zip" ab"#);
        for args in [&[][..], &["--install"], &["--install", "x.zip"], &["--library"]] {
            assert_eq!(installing(args.iter().map(OsString::from)), None, "{args:?}");
        }
    }
}
