use tally::counter;

struct Args {
    files: Vec<String>,
}

fn init_args() -> Args {
    let args: Vec<String> = std::env::args().collect();
    Args {
        files: args[1..].to_vec(),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = init_args();

    let wrd_freq = counter::word_frequency(&args.files[0])?;

    println!("Word Frequency: {:?}", wrd_freq);

    for arg in args.files {
        let line_count = counter::tally_from_file(&arg).unwrap_or_else(|_| {
            eprintln!("Failed to tally file: {}", arg);
            std::process::exit(1);
        });
        println!("{}: {}", arg, line_count);
    }
    
    Ok(())
}
