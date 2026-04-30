use std::{io, net::SocketAddr, os::fd::FromRawFd};

use log::trace;

/// An owned socket handle on Unix platforms.
///
/// This is a type alias for [`std::os::unix::io::OwnedFd`], representing
/// a socket file descriptor with ownership semantics.
///
/// When dropped, the underlying file descriptor is automatically closed
/// via `close(2)`.
pub type OsSocket = std::os::unix::io::OwnedFd;

/// A raw socket handle on Unix platforms.
///
/// This is a type alias for [`std::os::unix::io::RawFd`], representing
/// a borrowed or unmanaged socket file descriptor.
///
/// Unlike [`SocketHandle`], this type does **not** manage the lifetime of
/// the underlying resource.
pub type RawOsSocket = std::os::unix::io::RawFd;

/// Creates a non-blocking, close-on-exec **TCP** socket for `addr` (IPv4 or IPv6).
pub(crate) fn open_socket(addr: SocketAddr) -> io::Result<OsSocket> {
    let domain = match addr {
        SocketAddr::V4(_) => libc::AF_INET,
        SocketAddr::V6(_) => libc::AF_INET6,
    };

    trace!("socket domain={domain} type=SOCK_STREAM");
    let raw_fd = new_unix_socket(domain, libc::SOCK_STREAM)?;

    Ok(unsafe { OsSocket::from_raw_fd(raw_fd) })
}

/// Creates a new non-blocking, close-on-exec Unix domain socket.
fn new_unix_socket(domain: i32, sock_type: libc::c_int) -> io::Result<libc::c_int> {
    #[cfg(any(
        target_os = "android",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "hurd",
        target_os = "illumos",
        target_os = "linux",
        target_os = "netbsd",
        target_os = "openbsd",
        target_os = "solaris",
        target_os = "hermit",
        target_os = "cygwin",
    ))]
    let sock_type = sock_type | libc::SOCK_NONBLOCK | libc::SOCK_CLOEXEC;

    #[cfg(target_os = "nto")]
    let sock_type = sock_type | libc::SOCK_CLOEXEC;

    let fd = syscall!(socket(domain, sock_type, 0))?;

    #[cfg(any(
        target_os = "ios",
        target_os = "macos",
        target_os = "tvos",
        target_os = "visionos",
        target_os = "watchos",
    ))]
    if let Err(err) = syscall!(setsocketopt(
        fd,
        libc::SOL_SOCKET,
        libc::SO_NOSIGPIPE,
        &1 as *const libc::c_int as *const libc::c_void,
        size_of::<libc::c_int>() as libc::socklen_t
    )) {
        let _ = syscall!(close(fd));
        return Err(err);
    }

    #[cfg(any(
        target_os = "aix",
        target_os = "ios",
        target_os = "macos",
        target_os = "tvos",
        target_os = "visionos",
        target_os = "watchos",
        target_os = "espidf",
        target_os = "vita",
        target_os = "nto",
    ))]
    {
        if let Err(err) = syscall!(fcntl(fd, libc::F_SETFL, libc::O_NONBLOCK)) {
            let _ = syscall!(close(fd));
            return Err(err);
        }
        #[cfg(not(any(target_os = "espidf", target_os = "vita", target_os = "nto")))]
        if let Err(err) = syscall!(fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC)) {
            let _ = syscall!(close(fd));
            return Err(err);
        }
    }

    if domain == libc::AF_INET6 {
        if let Err(err) = syscall!(setsockopt(
            fd,
            libc::IPPROTO_IPV6,
            libc::IPV6_V6ONLY,
            &0 as *const libc::c_int as *const libc::c_void,
            size_of::<libc::c_int>() as libc::socklen_t
        )) {
            let _ = syscall!(close(fd));
            return Err(err);
        }
    }

    Ok(fd)
}
