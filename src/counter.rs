use std::collections::HashMap;


pub fn tally_from_file(file_path: &str) -> Result<usize, std::io::Error> {
    let content = std::fs::read_to_string(file_path)?;
    Ok(content.lines().count())
}

pub fn word_frequency(file_path: &str) -> Result<HashMap<String, usize>, std::io::Error> {
    let content = std::fs::read_to_string(file_path)?;
    let mut word_map: HashMap<String, usize> = HashMap::new();
    for word in content.to_lowercase().split_whitespace() {
        let count = word_map
            .entry(word.trim_end_matches(".|,;:!?\"'()[]{}").to_string())
            .or_insert(0);
        *count += 1;
    }
    Ok(word_map)
}
