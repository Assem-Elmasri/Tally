fn tally(input: &str) -> usize {
    input.lines().count()
}
pub fn tally_from_file(file_path: &str) -> Result<usize, std::io::Error> {
    let content = std::fs::read_to_string(file_path)?;
    Ok(tally(&content))
}
