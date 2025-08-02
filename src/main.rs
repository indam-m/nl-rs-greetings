use chrono::Local;
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::{BufReader, BufWriter, Write};
use std::path::PathBuf;

// This is a simple Rust CLI tool that greets in Dutch and logs the greetings to a JSON file.

/// CLI tool to greet in Dutch and log it
#[derive(Parser)]
#[command(name = "nl-rs-greetings")]
#[command(version = "1.0")]
#[command(about = "Say Dutch greetings & log them!", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Greet a person and log it
    Greet {
        /// Name to greet
        name: String,
    },
    /// List all past greetings
    List,
}

#[derive(Serialize, Deserialize, Debug)]
struct Greeting {
    name: String,
    timestamp: String,
}

const GREETING_FILE: &str = "greetings.json";

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Greet { name } => {
            let greeting = Greeting {
                name: name.clone(),
                timestamp: Local::now().to_rfc3339(),
            };

            println!("Goedemorgen, {}! 👋", name);

            let mut greetings = load_greetings();
            greetings.push(greeting);
            save_greetings(&greetings);
        }
        Commands::List => {
            let greetings = load_greetings();
            if greetings.is_empty() {
                println!("No greetings found yet.");
            } else {
                for g in greetings {
                    println!("👋 {} at {}", g.name, g.timestamp);
                }
            }
        }
    }
}

fn load_greetings() -> Vec<Greeting> {
    let path = PathBuf::from(GREETING_FILE);
    if !path.exists() {
        return vec![];
    }

    let file = OpenOptions::new().read(true).open(path).unwrap();
    let reader = BufReader::new(file);
    serde_json::from_reader(reader).unwrap_or_else(|_| vec![])
}

fn save_greetings(greetings: &Vec<Greeting>) {
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(GREETING_FILE)
        .unwrap();

    let writer = BufWriter::new(file);
    serde_json::to_writer_pretty(writer, greetings).unwrap();
}
