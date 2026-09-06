use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::env;
use std::fs::{self, File, OpenOptions};
use std::io::{BufReader, BufWriter};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Debug)]
struct Note {
    id: usize,
    body: String,
}

#[derive(Parser)]
#[command(name = "magi-notes")]
#[command(version = "1.00")]
#[command(about = "NERV-01 TERMINAL MEMORY BANK", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// new record allocation
    Add { note: String },
    /// list all allocations
    List,
    /// to delete allocation
    Purge {
        /// exact id of record allocation
        id: usize,
    },
    /// format the entire drive
    Nuke,
}

/// path resolution
fn get_storage_path() -> PathBuf {
    let home = env::var("HOME").expect("\x1b[1;31m[SYSTEM PANIC]\x1b[0m HOME DIRECTORY NOT FOUND ");
    let mut path = PathBuf::from(home);
    path.push(".magi_notes.json");
    path
}

fn load_matrix(path: &PathBuf) -> Vec<Note> {
    if !path.exists() {
        return Vec::new();
    }
    let file = File::open(path).expect("\x1b[1;31m[SYSTEM-PANIC]\x1b[0m FAILED TO OPEN MATRIX");
    let reader = BufReader::new(file);
    serde_json::from_reader(reader).unwrap_or_else(|_| Vec::new())
}

fn save_matrix(path: &PathBuf, notes: &Vec<Note>) {
    let file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)
        .expect("\x1b[1;31m[SYSTEM-PANIC]\x1b[0m FAILED TO ACQUIRE WRITE LOCK");
    let writer = BufWriter::new(file);
    serde_json::to_writer_pretty(writer, notes)
        .expect("\x1b[1;31m[SYSTEM-PANIC]\x1b[0m JSON SERIALIZATION FAILED");
}

fn main() {
    let cli = Cli::parse();
    let storage_path = get_storage_path();
    let mut matrix = load_matrix(&storage_path);

    match &cli.command {
        Commands::Add { note } => {
            let next_id = matrix.last().map_or(1, |n| n.id + 1);
            matrix.push(Note {
                id: next_id,
                body: note.clone(),
            });
            save_matrix(&storage_path, &matrix);
            println!(
                "\x1b[1;32m[BALTHASAR]\x1b[0m RECORD SECURED : ID [{}] WRITTEN TO STORAGE MATRIX.",
                next_id
            );
        }
        Commands::List => {
            println!("\x1b[1;36m[CASPAR]\x1b[0m QUERYING STORAGE MATRIX...\n");
            if matrix.is_empty() {
                println!("  \x1b[1;33m[ARENA]\x1b[0m NO RECORDS FOUND IN ALLOCATED MEMORY.");
            } else {
                for note in &matrix {
                    println!("  \x1b[1;34m[{:03}]\x1b[0m {}", note.id, note.body);
                }
            }
            println!("\n\x1b[1;32m[SYSTEM]\x1b[0m QUERY COMPLETE.");
        }
        Commands::Purge { id } => {
            let initial_len = matrix.len();
            matrix.retain(|n| n.id != *id);

            if matrix.len() < initial_len {
                save_matrix(&storage_path, &matrix);
                println!(
                    "\x1b[1;31m[MELCHIOR]\x1b[0m RECORD ID [{}] PERMANENTLY WIPED FROM OS KERNEL.",
                    id
                );
            } else {
                println!(
                    "\x1b[1;33m[ARENA]\x1b[0m RECORD ID [{}] NOT FOUND. PURGE ABORTED.",
                    id
                );
            }
        }
        Commands::Nuke => {
            if storage_path.exists() {
                fs::remove_file(&storage_path).expect("FAILED TO DELETE STORAGE");
            }
            println!(
                "\x1b[1;31m[SYSTEM]\x1b[0m CRITICAL OVERRIDE. ALL MEMORY ARENAS WIPED AND DESTROYED."
            );
        }
    }
}
