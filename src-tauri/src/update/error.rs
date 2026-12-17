use std::fmt;

#[derive(Debug)]
pub struct Error<> {
    message: &'static str,
    error: tauri_plugin_updater::Error,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.message, self.error)
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.error)
    }
}

impl Error {
    pub fn new(message: &'static str, error: tauri_plugin_updater::Error) -> Self {
        Self { message, error }
    }
}
