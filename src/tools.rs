use crate::Error;

pub fn check_file_ext(file_name: &str) -> Result<(), Error> {
    let bytes = file_name.as_bytes();
    let len = bytes.len();
    if len < 5 || bytes[len - 1] != b'f' || bytes[len - 2] != b't'
        || bytes[len - 3] != b'm' || bytes[len - 4] != b'.' {
        return Err(Error::InvalidFileExtension);
    }
    Ok(())
}
