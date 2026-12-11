use tally::tally_from_file;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    for arg in args[1..].iter() {
        let line_count = tally_from_file(arg).unwrap_or_else(|_| {
            eprintln!("Failed to tally file: {}", arg);
            std::process::exit(1);
        });
        println!("{}: {}", arg, line_count);
    }
}
