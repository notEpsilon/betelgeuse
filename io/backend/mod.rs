#[cfg(unix)]
#[allow(unused_macros)]
macro_rules! syscall {
    ($fn: ident ( $($arg: expr),* $(,)* ) ) => {{
        #[allow(unused_unsafe)]
        let res = unsafe { libc::$fn($($arg, )*) };
        if res < 0 {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(res)
        }
    }};
}

#[cfg(target_os = "linux")]
pub mod io_uring;

#[cfg(target_os = "linux")]
pub type PlatformBackend = io_uring::IoUringIO;

/// Returns `true` if a native I/O backend is available on this platform.
pub const fn is_platform_supported() -> bool {
    // TODO: re-check this list for compatible unix-based systems
    #[cfg(any(
        target_os = "linux",
    ))]
    {
        true
    }

    #[cfg(not(any(
        target_os = "linux",
    )))]
    {
        false
    }
}

pub fn platform_default() -> PlatformBackend {
    assert!(
        is_platform_supported(),
        "no backend available for this platform"
    );

    PlatformBackend::new().expect("failed to initialize platform native io backend")
}
