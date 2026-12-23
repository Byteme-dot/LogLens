use std::{fs, io::Error};

fn main() {
    let file_path = "test-data/sample.log";

    println!("LogLens - Log Analyzer");
    println!("-----------------------");

    match read_log_file(file_path) {
        Ok(contents) => {
            println!("Successfully loaded log file!\n");
            println!("{}", contents);
        }
        Err(error) => {
            println!("Failed to read log file!");
            println!("Reason: {}", error);
        }
    }
}

fn read_log_file(path: &str) -> Result<String, Error> {
    fs::read_to_string(path) // No semicolon so this wil be returned
}