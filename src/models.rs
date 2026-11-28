use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct TaskMeta {
    pub created_at: DateTime<Local>,
    pub update_at: DateTime<Local>,
    pub context: Option<String>,
    pub project: Option<String>,
    pub schema_version: u32,
}

pub struct Note {
    pub id: i64,
    pub title: String,
    pub description: Option<String>,
    pub completed: bool,
    pub metadata: Option<TaskMeta>,
}

// Beautiful print for notes :3
impl Note {
    /// Build a box whose width grows to fit the longest line (title, description, etc.)
    pub fn pretty_print(&self) -> String {
        let mut lines: Vec<String> = Vec::new();

        lines.push(format!("Note #{}", self.id));
        lines.push(format!("Title: {}", self.title));

        match &self.description {
            Some(d) => lines.push(format!("Description: {}", d)),
            None => lines.push("Description: (none)".to_string()),
        }

        lines.push(format!("Completed: {}", self.completed));

        lines.push(String::new()); // separator

        match &self.metadata {
            Some(m) => {
                lines.push("Metadata:".to_string());
                lines.push(format!(
                    "  Created:  {}",
                    m.created_at.format("%Y-%m-%d %H:%M:%S")
                ));
                lines.push(format!(
                    "  Updated:  {}",
                    m.update_at.format("%Y-%m-%d %H:%M:%S")
                ));
                lines.push(format!(
                    "  Context:  {}",
                    m.context.as_deref().unwrap_or("(none)")
                ));
                lines.push(format!(
                    "  Project:  {}",
                    m.project.as_deref().unwrap_or("(none)")
                ));
                lines.push(format!("  Schema:   v{}", m.schema_version));
            }
            None => lines.push("Metadata: (none)".to_string()),
        }

        // Find the longest line so the box fits the content
        let content_width = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);

        let horiz = "─".repeat(content_width + 2);
        let top = format!("┌{}┐", horiz);
        let bottom = format!("└{}┘", horiz);

        let mut out = String::new();
        out.push_str(&top);
        out.push('\n');

        for line in &lines {
            // `{:<w$}` pads the field to `content_width`; the spaces around it in the
            // format string give us the inner padding.
            out.push_str(&format!("│ {:<w$} │\n", line, w = content_width));
        }

        out.push_str(&bottom);
        out
    }

    pub fn print(&self) {
        println!("{}", self.pretty_print());
    }
}

impl std::fmt::Display for Note {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.pretty_print())
    }
}
