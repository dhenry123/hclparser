// authors dhenry for mytinydc.com
// Licence MIT

use clap::Parser;
use serde_json::Value;
use std::fs::File;
use std::io;
use std::io::Read;
use std::path::Path;

#[derive(Parser, Debug)]
#[command(version, about, long_about)]
pub struct Args {
    #[arg(short = 'f', long)]
    pub hcl_file: String,
}

fn main() -> io::Result<()> {
    let args = Args::parse();

    let hcl_file = args.hcl_file;

    // Check if the file exists
    if !Path::new(&hcl_file).exists() {
        eprintln!("Error: The file '{}' does not exist.", hcl_file);
        std::process::exit(1);
    }

    // Open the file
    let mut file = File::open(hcl_file)?;

    // Create a string to hold the file's content
    let mut content = String::new();

    // Read the file's content into the string
    file.read_to_string(&mut content)?;

    // Parse
    let value: Value = hcl::from_str(&content).unwrap();

    // Render on stdout
    println!("{}", value);
    Ok(())
}
