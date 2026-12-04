pub mod error;
pub use error::Error;
pub(crate) mod tools;

pub fn parse(path: &str) -> Result<(), Error> {
    tools::check_file_ext(path)?;
    let bytes = std::fs::read(path)?;
    println!("{:?}", bytes);
    Ok(())
}

