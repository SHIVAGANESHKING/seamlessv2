use anyhow::{Result, Error as E};
use std::fs;
use std::path::Path;

pub fn load_document<P: AsRef<Path>>(path: P) -> Result<String> {
    let path = path.as_ref();
    match path.extension().and_then(|s| s.to_str()) {
        Some("pdf") => extract_text_from_pdf(path),
        Some("txt") => extract_text_from_txt(path),
        _ => Err(E::msg("Unsupported file type")),
    }
}

fn extract_text_from_pdf<P: AsRef<Path>>(path: P) -> Result<String> {
    pdf_extract::extract_text(path).map_err(|e| E::msg(format!("Failed to extract text from PDF: {}", e)))
}

fn extract_text_from_txt<P: AsRef<Path>>(path: P) -> Result<String> {
    fs::read_to_string(path).map_err(|e| E::msg(format!("Failed to read text from file: {}", e)))
}
