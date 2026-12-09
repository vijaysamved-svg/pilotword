//! LaTeX (`.tex`) import and export via `craft-latex`.

use pilotword_doc::{Document, SectionProps};

pub use craft_latex::{escape_text, latex_to_linear, linear_to_latex};

pub fn import(bytes: &[u8]) -> Document {
    pilotword_docx::from_shared_model(craft_latex::import(bytes)).unwrap_or_default()
}

pub fn import_on(bytes: &[u8], page: &SectionProps) -> Document {
    let mut d = import(bytes);
    d.last_section = page.clone();
    d
}

pub fn parse(text: &str) -> craft_flow::Flow {
    craft_latex::parse(text)
}

pub fn export(doc: &Document) -> String {
    match pilotword_docx::to_shared_model(doc) {
        Ok(shared) => our_header(craft_latex::export(&shared)),
        Err(_) => String::new(),
    }
}

/// The shared LaTeX writer opens every file with a "% Written by <its app> (<its web page>)." comment:
/// files from PilotWord say PilotWord, with no web address.
fn our_header(tex: String) -> String {
    match tex.split_once('\n') {
        Some((first, rest)) if first.starts_with("% Written by ") => format!("% Written by PilotWord.\n{rest}"),
        _ => tex,
    }
}
