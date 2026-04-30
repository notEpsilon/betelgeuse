use std::{
    fs, io,
    os::{fd::AsRawFd, unix::fs::OpenOptionsExt},
    path::Path,
};

use crate::OpenOptions;

use log::trace;

/// An owned file descriptor on Unix platforms.
///
/// This is a type alias for [`std::os::unix::io::OwnedFd`], representing
/// a file descriptor with ownership semantics. When dropped, the underlying
/// file descriptor is automatically closed via `close(2)`.
pub type OsFile = std::os::unix::io::OwnedFd;

/// A raw file descriptor on Unix platforms.
///
/// This is a type alias for [`std::os::unix::io::RawFd`], representing
/// a borrowed or unmanaged file descriptor (`int`).
///
/// Unlike [`OsFile`], this type does **not** manage the lifetime of the
/// underlying resource. The caller is responsible for ensuring the file
/// descriptor remains valid and is eventually closed.
pub type RawOsFile = std::os::unix::io::RawFd;

pub(crate) fn open_file(path: impl AsRef<Path>, opts: OpenOptions) -> io::Result<OsFile> {
    if !opts.read && !opts.write {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "open requires read and/or write access",
        ));
    }

    let path = path.as_ref();
    trace!("open path={}", path.display());

    let file = fs::OpenOptions::new()
        .read(opts.read)
        .write(opts.write)
        .create(opts.create)
        .truncate(opts.truncate)
        .mode(0o644)
        .open(path)?;

    let os_file = OsFile::from(file);
    trace!("open ok fd={}", os_file.as_raw_fd());

    Ok(os_file)
}
