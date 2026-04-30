/// An owned handle to a file or I/O object on Windows.
///
/// This is a type alias for [`std::os::windows::io::OwnedHandle`], representing
/// a Windows `HANDLE` with ownership semantics. When dropped, the underlying
/// handle is automatically released via `CloseHandle`.
pub type OsFile = std::os::windows::io::OwnedHandle;

/// A raw Windows handle to a file or I/O object.
///
/// This is a type alias for [`std::os::windows::io::RawHandle`], representing
/// a borrowed or unmanaged `HANDLE`.
///
/// Unlike [`OsFile`], this type does **not** manage the lifetime of the
/// underlying resource. The caller is responsible for ensuring the handle
/// remains valid and is eventually released.
pub type RawOsFile = std::os::windows::io::RawHandle;
