# MAGI-NOTES
**NERV-01 TERMINAL MEMORY BANK**

A bare-metal, terminal-based persistent storage matrix engineered in pure Rust. Built using clap and serde, this CLI application acts as a high-speed, JSON-backed memory allocator for terminal environments.

## Architecture
- Storage Matrix: Local JSON serialization at ~/.magi_notes.json
- I/O Optimization: Utilizes BufReader and BufWriter for efficient disk reads/writes.
- Aesthetic: Integrated ANSI escape codes matching the NERV MAGI terminal prompt system.

## Command Interface
- magi-notes add '<record>': Allocates a new record to the matrix (BALTHASAR).
- magi-notes list: Queries and prints all allocated memory records (CASPAR).
- magi-notes purge <id>: Permanently wipes a specific record ID from the OS kernel (MELCHIOR).
- magi-notes nuke: Critical override. Formats the entire local drive storage array.
