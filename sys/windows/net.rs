/// An owned socket handle on Windows platforms.
///
/// This is a type alias for [`std::os::windows::io::OwnedSocket`], representing
/// a Winsock `SOCKET` with ownership semantics.
///
/// When dropped, the underlying socket is automatically closed via
/// `closesocket`.
pub type OsSocket = std::os::windows::io::OwnedSocket;

/// A raw socket handle on Windows platforms.
///
/// This is a type alias for [`std::os::windows::io::RawSocket`], representing
/// a borrowed or unmanaged Winsock `SOCKET`.
///
/// Unlike [`OsSocket`], this type does **not** manage the lifetime of
/// the underlying resource.
pub type RawOsSocket = std::os::windows::io::RawSocket;
