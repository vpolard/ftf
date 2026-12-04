use std::io::{ Error as IoError, ErrorKind };

#[derive(Debug)]
pub enum Error {
    InvalidFileExtension,
    FileNotFound,
    PermissionDenied,
    IsADirectory,
    Unknown,
}

impl From<IoError> for Error {
    fn from(e: IoError) -> Self {
        match e.kind() {
            ErrorKind::NotFound => Error::FileNotFound,
            ErrorKind::PermissionDenied => Error::PermissionDenied,
            ErrorKind::IsADirectory => Error::IsADirectory,
            _ => Error::Unknown
        }
    }
}
