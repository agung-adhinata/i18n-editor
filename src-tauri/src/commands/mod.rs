pub mod file_ops;
pub mod models;
pub mod search;
pub mod validation;

use crate::commands::models::{FileTree, SearchResult, TranslationData, ValidationResult};
use std::path::PathBuf;

/// Load a single JSON translation file.
/// Output: TranslationData { path, content: HashMap, raw_content }
/// Note: Returns error if file doesn't exist or has invalid JSON.
#[tauri::command]
pub async fn load_file(path: PathBuf) -> Result<TranslationData, String> {
    file_ops::load_file(&path)
}

/// Load a folder and scan for JSON translation files.
/// Output: FileTree { root: FileNode, languages: Vec<String> }
/// Note: Automatically detects language from folder/file names (e.g., "en/", "id.json").
#[tauri::command]
pub async fn load_folder(path: PathBuf) -> Result<FileTree, String> {
    file_ops::load_folder(&path)
}

/// Save JSON content to a file.
/// Output: ()
/// Note: Overwrites existing file. Returns error on write failure.
#[tauri::command]
pub async fn save_translation(path: PathBuf, content: String) -> Result<(), String> {
    file_ops::save_file(&path, &content)
}

/// Validate JSON syntax and i18n structure.
/// Output: ValidationResult { valid: bool, errors: Vec<ValidationError> }
/// Note: Checks for empty values, unclosed tags, and interpolation mismatches.
#[tauri::command]
pub async fn validate_json(content: String) -> ValidationResult {
    validation::validate_json(&content)
}

/// Search for text across multiple JSON translation files.
/// Output: SearchResult { query, matches: Vec<SearchMatch>, total_matches }
#[tauri::command]
pub async fn search_translations(
    query: String,
    paths: Vec<PathBuf>,
    case_sensitive: bool,
) -> SearchResult {
    search::search_in_files(&query, &paths, case_sensitive)
}
