//! Cross-platform primitives used by the server lifecycle.
//!
//! The ACP/RPC layers are platform independent. Only locking, process
//! supervision, file permissions and browser launching live here.

use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result};

#[derive(Clone, Copy)]
enum LockKind {
    Shared,
    Exclusive,
}

pub struct FileLock {
    file: File,
}

impl FileLock {
    pub fn shared(root: &Path, name: &str) -> Result<Self> {
        let file = open_lock(root, name)?;
        sys::lock(&file, LockKind::Shared)?;
        Ok(Self { file })
    }

    pub fn exclusive(root: &Path, name: &str) -> Result<Self> {
        let file = open_lock(root, name)?;
        sys::lock(&file, LockKind::Exclusive)?;
        Ok(Self { file })
    }

    pub fn try_exclusive(root: &Path, name: &str) -> Result<Option<Self>> {
        let file = open_lock(root, name)?;
        match sys::try_lock(&file) {
            Ok(()) => Ok(Some(Self { file })),
            Err(error) if sys::is_would_block(&error) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }
}

impl Drop for FileLock {
    fn drop(&mut self) {
        let _ = sys::unlock(&self.file);
    }
}

fn open_lock(root: &Path, name: &str) -> Result<File> {
    fs::create_dir_all(root.join("run"))?;
    Ok(OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(root.join("run").join(name))?)
}

pub fn atomic_write(path: &Path, data: impl AsRef<[u8]>) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
    fs::write(&tmp, data)?;
    #[cfg(windows)]
    {
        let _ = fs::remove_file(path);
    }
    fs::rename(&tmp, path)
        .with_context(|| format!("rename {} -> {}", tmp.display(), path.display()))?;
    Ok(())
}

pub fn pid_alive(pid: u32) -> bool {
    sys::pid_alive(pid)
}

pub fn prepare_detached(command: &mut Command) {
    sys::prepare_detached(command);
}

pub fn terminate_process_tree(pid: u32) {
    sys::terminate_process_tree(pid, false);
}

pub fn kill_process_tree(pid: u32) {
    sys::terminate_process_tree(pid, true);
}

pub fn set_secret_permissions(path: &Path) -> Result<()> {
    sys::set_secret_permissions(path)
}

pub fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn open_browser(url: &str) {
    sys::open_browser(url);
}

#[cfg(unix)]
mod sys {
    use super::*;
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::process::CommandExt;

    pub fn lock(file: &File, kind: LockKind) -> std::io::Result<()> {
        let op = match kind {
            LockKind::Shared => libc::LOCK_SH,
            LockKind::Exclusive => libc::LOCK_EX,
        };
        let rc = unsafe { libc::flock(file.as_raw_fd(), op) };
        if rc == 0 {
            Ok(())
        } else {
            Err(std::io::Error::last_os_error())
        }
    }

    pub fn try_lock(file: &File) -> std::io::Result<()> {
        let rc = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
        if rc == 0 {
            Ok(())
        } else {
            Err(std::io::Error::last_os_error())
        }
    }

    pub fn is_would_block(error: &std::io::Error) -> bool {
        error.raw_os_error() == Some(libc::EWOULDBLOCK)
    }

    pub fn unlock(file: &File) -> std::io::Result<()> {
        let rc = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_UN) };
        if rc == 0 {
            Ok(())
        } else {
            Err(std::io::Error::last_os_error())
        }
    }

    pub fn pid_alive(pid: u32) -> bool {
        pid > 0 && unsafe { libc::kill(pid as i32, 0) == 0 }
    }

    pub fn prepare_detached(command: &mut Command) {
        unsafe {
            command.pre_exec(|| {
                if libc::setsid() == -1 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
    }

    pub fn terminate_process_tree(pid: u32, force: bool) {
        if pid == 0 {
            return;
        }
        let signal = if force { libc::SIGKILL } else { libc::SIGTERM };
        unsafe {
            libc::kill(-(pid as i32), signal);
        }
    }

    pub fn set_secret_permissions(path: &Path) -> Result<()> {
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
        Ok(())
    }

    pub fn open_browser(url: &str) {
        let _ = Command::new("xdg-open")
            .arg(url)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}

#[cfg(windows)]
mod sys {
    use super::*;
    use std::os::windows::io::AsRawHandle;
    use std::os::windows::process::CommandExt;
    use windows_sys::core::BOOL;
    use windows_sys::Win32::Foundation::{CloseHandle, FALSE, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{
        LockFileEx, UnlockFileEx, LOCKFILE_EXCLUSIVE_LOCK, LOCKFILE_FAIL_IMMEDIATELY,
    };
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

    const ERROR_LOCK_VIOLATION: i32 = 33;

    fn lock_flags(kind: LockKind, immediate: bool) -> u32 {
        let mut flags = match kind {
            LockKind::Shared => 0,
            LockKind::Exclusive => LOCKFILE_EXCLUSIVE_LOCK,
        };
        if immediate {
            flags |= LOCKFILE_FAIL_IMMEDIATELY;
        }
        flags
    }

    fn lock_inner(file: &File, kind: LockKind, immediate: bool) -> std::io::Result<()> {
        let mut overlapped: windows_sys::Win32::System::IO::OVERLAPPED =
            unsafe { std::mem::zeroed() };
        let ok: BOOL = unsafe {
            LockFileEx(
                file.as_raw_handle() as HANDLE,
                lock_flags(kind, immediate),
                0,
                1,
                0,
                &mut overlapped,
            )
        };
        if ok == FALSE {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    pub fn lock(file: &File, kind: LockKind) -> std::io::Result<()> {
        lock_inner(file, kind, false)
    }

    pub fn try_lock(file: &File) -> std::io::Result<()> {
        lock_inner(file, LockKind::Exclusive, true)
    }

    pub fn is_would_block(error: &std::io::Error) -> bool {
        error.raw_os_error() == Some(ERROR_LOCK_VIOLATION)
    }

    pub fn unlock(file: &File) -> std::io::Result<()> {
        let mut overlapped: windows_sys::Win32::System::IO::OVERLAPPED =
            unsafe { std::mem::zeroed() };
        let ok: BOOL =
            unsafe { UnlockFileEx(file.as_raw_handle() as HANDLE, 0, 1, 0, &mut overlapped) };
        if ok == FALSE {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    pub fn pid_alive(pid: u32) -> bool {
        if pid == 0 {
            return false;
        }
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, pid);
            if handle == INVALID_HANDLE_VALUE || handle.is_null() {
                return false;
            }
            CloseHandle(handle);
            true
        }
    }

    pub fn prepare_detached(command: &mut Command) {
        const DETACHED_PROCESS: u32 = 0x00000008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x00000200;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        command.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW);
    }

    pub fn terminate_process_tree(pid: u32, _force: bool) {
        if pid == 0 {
            return;
        }
        let _ = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .output();
    }

    pub fn set_secret_permissions(_path: &Path) -> Result<()> {
        // Windows inherits the creating user's ACL; the secret is stored in
        // the per-user data root, so no additional ACL surgery is needed.
        Ok(())
    }

    pub fn open_browser(url: &str) {
        let _ = Command::new("cmd")
            .args(["/C", "start", "", url])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}
