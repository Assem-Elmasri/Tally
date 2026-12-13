use crate::counter;
use std::{collections::HashMap, thread};

pub fn parallize(
    files_path: &[String],
) -> Result<HashMap<String, usize>, Box<dyn std::error::Error>> {
    let aggregated_hash = HashMap::new();

    for file in files_path {
        let handle = thread::spawn(|| {
            counter::word_frequency(file)
        });

        handle.join();
    }

    Ok(aggregated_hash)
}
