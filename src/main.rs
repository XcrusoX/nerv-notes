use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::env;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, BufWriter};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
struct Note {
    id: usize,
    body: String,
}

#[derive(Parser)]
#[command(name = "magi-notes")]
#[command(version = "1.0")]
#[command(about = "NERV-01 Terminal Notes CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Add a new note
    Add { note: String },
    /// List all stored notes
    List,
    /// Remove a note by ID
    Purge {
        /// Exact ID of the note to delete
        id: usize,
    },
    /// Delete the entire notes file
    Nuke,
}

fn get_storage_path() -> io::Result<PathBuf> {
    let home = env::var("HOME")
        .map_err(|_| io::Error::new(io::ErrorKind::NotFound, "HOME is not set"))?;
    Ok(PathBuf::from(home).join(".magi_notes.json"))
}

fn load_notes(path: &Path) -> io::Result<Vec<Note>> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    Ok(serde_json::from_reader(reader).unwrap_or_default())
}

fn save_notes(path: &Path, notes: &[Note]) -> io::Result<()> {
    let file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)?;
    let writer = BufWriter::new(file);
    serde_json::to_writer_pretty(writer, notes).map_err(io::Error::other)
}

fn add_note(notes: &mut Vec<Note>, body: String) -> usize {
    let next_id = notes.last().map_or(1, |n| n.id + 1);
    notes.push(Note { id: next_id, body });
    next_id
}

fn purge_note(notes: &mut Vec<Note>, id: usize) -> bool {
    let before = notes.len();
    notes.retain(|n| n.id != id);
    notes.len() < before
}

fn main() -> io::Result<()> {
    let cli = Cli::parse();
    let storage_path = get_storage_path()?;
    let mut notes = load_notes(&storage_path)?;

    match cli.command {
        Commands::Add { note } => {
            let next_id = add_note(&mut notes, note);
            save_notes(&storage_path, &notes)?;
            println!("\x1b[1;32m[BALTHASAR]\x1b[0m record [{next_id}] saved.");
        }
        Commands::List => {
            println!("\x1b[1;36m[CASPAR]\x1b[0m stored records:\n");
            if notes.is_empty() {
                println!("  (empty)");
            } else {
                for note in &notes {
                    println!("  \x1b[1;34m[{:03}]\x1b[0m {}", note.id, note.body);
                }
            }
        }
        Commands::Purge { id } => {
            if purge_note(&mut notes, id) {
                save_notes(&storage_path, &notes)?;
                println!("\x1b[1;31m[MELCHIOR]\x1b[0m record [{id}] deleted.");
            } else {
                println!("\x1b[1;33m[MAGI]\x1b[0m record [{id}] not found.");
            }
        }
        Commands::Nuke => {
            if storage_path.exists() {
                fs::remove_file(&storage_path)?;
            }
            println!("\x1b[1;31m[SYSTEM]\x1b[0m all notes cleared.");
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_notes_path(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        env::temp_dir().join(format!("magi_notes_{name}_{nanos}.json"))
    }

    #[test]
    fn add_and_purge_updates_ids_and_list() {
        let mut notes = Vec::new();
        assert_eq!(add_note(&mut notes, "check bvh".to_string()), 1);
        assert_eq!(add_note(&mut notes, "test io_uring".to_string()), 2);
        assert!(purge_note(&mut notes, 1));
        assert!(!purge_note(&mut notes, 99));
        assert_eq!(add_note(&mut notes, "push changes".to_string()), 3);
        assert_eq!(notes.len(), 2);
    }

    #[test]
    fn save_and_load_round_trip() {
        let path = temp_notes_path("round_trip");
        let notes = vec![Note {
            id: 1,
            body: "sync ramiel".to_string(),
        }];

        save_notes(&path, &notes).unwrap();
        let loaded = load_notes(&path).unwrap();
        let _ = fs::remove_file(&path);

        assert_eq!(loaded, notes);
    }
}
