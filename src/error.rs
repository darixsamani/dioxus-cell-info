//! Error type shared by the whole crate.

use std::fmt;

/// Everything that can go wrong when talking to the platform.
#[derive(Debug)]
pub enum Error {
    /// The current target has no cellular backend (anything but Android, unless
    /// the `mock` feature is enabled).
    Unsupported,
    /// The JNI bridge could not reach the Kotlin side (class not found, JVM
    /// not attached, missing Gradle module...). The message explains why.
    Bridge(String),
    /// The Kotlin side answered with an error (missing permission, security
    /// exception, unavailable telephony service...).
    Native(String),
    /// The JSON returned by the native side could not be parsed.
    Parse(serde_json::Error),
}

/// `Result` alias used by every fallible function of the crate.
pub type Result<T> = std::result::Result<T, Error>;

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Unsupported => write!(
                f,
                "cellular information is only available on Android (enable the `mock` feature for simulated data)"
            ),
            Error::Bridge(msg) => write!(f, "native bridge error: {msg}"),
            Error::Native(msg) => write!(f, "{msg}"),
            Error::Parse(err) => write!(f, "invalid JSON from the native side: {err}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Parse(err) => Some(err),
            _ => None,
        }
    }
}

impl From<serde_json::Error> for Error {
    fn from(err: serde_json::Error) -> Self {
        Error::Parse(err)
    }
}
