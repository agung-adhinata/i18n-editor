use crate::commands::models::{SearchMatch, SearchResult};
use std::fs;
use std::path::Path;

pub fn search_in_files(
    query: &str,
    paths: &[std::path::PathBuf],
    case_sensitive: bool,
) -> SearchResult {
    let mut matches = Vec::new();
    let search_query = if case_sensitive {
        query.to_string()
    } else {
        query.to_lowercase()
    };

    for path in paths {
        search_recursive(path, &search_query, case_sensitive, &mut matches);
    }

    let total_matches = matches.len();

    SearchResult {
        query: query.to_string(),
        matches,
        total_matches,
    }
}

fn search_recursive(
    path: &Path,
    query: &str,
    case_sensitive: bool,
    matches: &mut Vec<SearchMatch>,
) {
    if path.is_dir() {
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.filter_map(|e| e.ok()) {
                let entry_path = entry.path();
                search_recursive(&entry_path, query, case_sensitive, matches);
            }
        }
    } else if path.is_file() && path.extension().map_or(false, |ext| ext == "json") {
        if let Ok(content) = fs::read_to_string(path) {
            search_in_content(path, query, case_sensitive, &content, matches);
        }
    }
}

fn search_in_content(
    path: &Path,
    query: &str,
    case_sensitive: bool,
    content: &str,
    matches: &mut Vec<SearchMatch>,
) {
    let lines: Vec<&str> = content.lines().collect();

    for (line_idx, line) in lines.iter().enumerate() {
        let search_line = if case_sensitive {
            line.to_string()
        } else {
            line.to_lowercase()
        };

        if search_line.contains(query) {
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(line) {
                extract_matches_from_json(
                    &json,
                    path,
                    query,
                    case_sensitive,
                    line_idx + 1,
                    matches,
                );
            } else {
                matches.push(SearchMatch {
                    file_path: path.to_string_lossy().to_string(),
                    key_path: String::new(),
                    value: line.to_string(),
                    line_number: Some(line_idx + 1),
                });
            }
        }
    }
}

fn extract_matches_from_json(
    value: &serde_json::Value,
    path: &Path,
    query: &str,
    case_sensitive: bool,
    line_number: usize,
    matches: &mut Vec<SearchMatch>,
) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, val) in map {
                extract_matches_from_json(val, path, query, case_sensitive, line_number, matches);

                let val_str = val.as_str().unwrap_or_default();
                let search_val = if case_sensitive {
                    val_str.to_string()
                } else {
                    val_str.to_lowercase()
                };

                if search_val.contains(query) {
                    matches.push(SearchMatch {
                        file_path: path.to_string_lossy().to_string(),
                        key_path: key.clone(),
                        value: val_str.to_string(),
                        line_number: Some(line_number),
                    });
                }
            }
        }
        serde_json::Value::Array(arr) => {
            for val in arr {
                extract_matches_from_json(val, path, query, case_sensitive, line_number, matches);
            }
        }
        _ => {}
    }
}
