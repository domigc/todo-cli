mod models;
use models::{Note, TaskMeta};
mod parser;
use parser::{Cli, Commands};

use anyhow::{Result, bail};
use chrono::prelude::*;
use clap::Parser;

use rusqlite::Connection;

fn initialize_db(path: &'static str) -> Result<Connection> {
    let conn = Connection::open(path)?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS notes (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            description TEXT,
            completed INTEGER NOT NULL DEFAULT 0,
            metadata BLOB
        );",
        (),
    )?;

    // Migrate databases created before the `completed` column existed.
    let has_completed: i64 = conn.query_row(
        "SELECT COUNT(*) FROM pragma_table_info('notes') WHERE name = 'completed'",
        [],
        |row| row.get(0),
    )?;
    if has_completed == 0 {
        conn.execute(
            "ALTER TABLE notes ADD COLUMN completed INTEGER NOT NULL DEFAULT 0",
            (),
        )?;
    }

    Ok(conn)
}

fn create_note(
    db: &Connection,
    title: String,
    description: Option<String>,
    context: Option<String>,
    project: Option<String>,
) -> Result<Note> {
    let metadata = TaskMeta {
        created_at: Local::now(),
        update_at: Local::now(),
        context,
        project,
        schema_version: 1,
    };
    let metadata_json = serde_json::to_vec(&metadata)?;

    db.execute(
        "INSERT INTO notes (title, description, completed, metadata) VALUES (?1, ?2, ?3, ?4)",
        (title.clone(), description.clone(), 0i64, metadata_json),
    )?;

    let id = db.last_insert_rowid();
    Ok(Note {
        id,
        title,
        description,
        completed: false,
        metadata: Some(metadata),
    })
}

fn delete_note(db: &Connection, id: i64) -> Result<()> {
    let deleted_rows = db.execute("DELETE FROM notes WHERE id = ?1", (id,))?;
    if deleted_rows <= 0 {
        bail!("Couldn't delete note (id is wrong?)")
    }
    Ok(())
}

fn get_all_notes(db: &Connection) -> Result<Vec<Note>> {
    let mut stmt = db.prepare("SELECT id, title, description, completed, metadata FROM notes")?;
    let mut rows = stmt.query([])?;
    let mut notes = Vec::new();

    while let Some(row) = rows.next()? {
        let completed: i64 = row.get(3)?;
        let metadata_bytes: Option<Vec<u8>> = row.get(4)?;

        let metadata = match metadata_bytes {
            Some(bytes) => Some(serde_json::from_slice::<TaskMeta>(&bytes)?),
            None => None,
        };

        notes.push(Note {
            id: row.get(0)?,
            title: row.get(1)?,
            description: row.get(2)?,
            completed: completed != 0,
            metadata,
        });
    }

    Ok(notes)
}

fn get_note_by_id(db: &Connection, id: i64) -> Result<Note> {
    let mut stmt =
        db.prepare("SELECT id, title, description, completed, metadata FROM notes WHERE id = ?1")?;

    let mut rows = stmt.query((id,))?;

    if let Some(row) = rows.next()? {
        let id: i64 = row.get(0)?;
        let title: String = row.get(1)?;
        let description: Option<String> = row.get(2)?;
        let completed: i64 = row.get(3)?;
        let metadata_bytes: Option<Vec<u8>> = row.get(4)?;

        let metadata = match metadata_bytes {
            Some(bytes) => Some(serde_json::from_slice::<TaskMeta>(&bytes)?),
            None => None,
        };

        Ok(Note {
            id,
            title,
            description,
            completed: completed != 0,
            metadata,
        })
    } else {
        bail!("Note not found.")
    }
}

fn update_note(
    db: &Connection,
    id: i64,
    title: Option<String>,
    description: Option<String>,
    done: Option<bool>,
    context: Option<String>,
    project: Option<String>,
) -> Result<Note> {
    let original_note = get_note_by_id(db, id)?;

    let new_title = title.unwrap_or(original_note.title);
    let new_description = description.or(original_note.description);
    let new_completed = done.unwrap_or(original_note.completed);

    let mut metadata = original_note.metadata.unwrap_or(TaskMeta {
        created_at: Local::now(),
        update_at: Local::now(),
        context: None,
        project: None,
        schema_version: 1,
    });
    metadata.update_at = Local::now();
    if let Some(c) = context {
        metadata.context = Some(c);
    }
    if let Some(p) = project {
        metadata.project = Some(p);
    }
    let metadata_json = serde_json::to_vec(&metadata)?;

    db.execute(
        "UPDATE notes SET title = ?1, description = ?2, completed = ?3, metadata = ?4 WHERE id = ?5",
        (new_title.clone(), new_description.clone(), new_completed as i64, metadata_json, id),
    )?;

    Ok(Note {
        id,
        title: new_title,
        description: new_description,
        completed: new_completed,
        metadata: Some(metadata),
    })
}

fn main() {
    let db = match initialize_db("./notes.db") {
        Ok(conn) => conn,
        Err(e) => {
            eprintln!("Couldn't initialize db: {e}");
            std::process::exit(-1);
        }
    };

    let cli = Cli::parse();

    match cli.command {
        Commands::New {
            title,
            description,
            context,
            project,
        } => match create_note(&db, title, description, context, project) {
            Ok(note) => {
                println!("Successfully created note:");
                note.print();
            }
            Err(e) => {
                eprintln!("Couldn't create note: {e}");
                std::process::exit(-1);
            }
        },
        Commands::Delete { id } => match delete_note(&db, id) {
            Ok(()) => {
                println!("Successfully deleted note.");
            }
            Err(e) => {
                eprintln!("Couldn't delete note: {e}");
                std::process::exit(-1);
            }
        },
        Commands::List { id: Some(id) } => match get_note_by_id(&db, id) {
            Ok(note) => note.print(),
            Err(e) => {
                eprintln!("Error searching note: {e}");
                std::process::exit(-1);
            }
        },
        Commands::List { id: None } => match get_all_notes(&db) {
            Ok(notes) => {
                for note in notes {
                    note.print();
                }
            }
            Err(e) => {
                eprintln!("Error listing notes: {e}");
                std::process::exit(-1);
            }
        },
        Commands::Update { id, fields } => match update_note(
            &db,
            id,
            fields.title,
            fields.description,
            fields.done,
            fields.context,
            fields.project,
        ) {
            Ok(note) => {
                println!("Successfully updated note:");
                note.print();
            }
            Err(e) => {
                eprintln!("Couldn't update note: {e}");
                std::process::exit(-1);
            }
        },
    }
}
