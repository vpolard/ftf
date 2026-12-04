use mtf::Error;

fn main() -> Result<(), Error> {
    mtf::parse("docs/sample.mtf")?;
    Ok(())
}
