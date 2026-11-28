use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(author, version, about = "CLI TODO Tracker")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    #[command(about = "Create a new note")]
    New {
        #[arg(short, long)]
        title: String,
        #[arg(short, long)]
        description: Option<String>,
        #[arg(short, long)]
        context: Option<String>,
        #[arg(short, long)]
        project: Option<String>,
    },
    #[command(about = "List all or show one note")]
    List {
        #[arg(short, long)]
        id: Option<i64>,
    },
    #[command(about = "Delete a note by ID")]
    Delete { id: i64 },
    #[command(about = "Update an existing note by ID")]
    Update {
        id: i64,
        #[command(flatten)]
        fields: UpdateFields,
    },
}

#[derive(Args, Debug)]
#[group(required = true, multiple = true)]
pub struct UpdateFields {
    #[arg(short, long)]
    pub title: Option<String>,
    #[arg(short, long)]
    pub description: Option<String>,
    #[arg(long)]
    pub done: Option<bool>,
    #[arg(short, long)]
    pub context: Option<String>,
    #[arg(short, long)]
    pub project: Option<String>,
}
