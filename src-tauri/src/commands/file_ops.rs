use crate::commands::models::{FileNode, FileTree, TranslationData};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

const JSON_EXTENSIONS: &[&str] = &["json"];

fn is_json_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| JSON_EXTENSIONS.contains(&ext.to_lowercase().as_str()))
        .unwrap_or(false)
}

fn detect_language_from_path(path: &Path) -> Option<String> {
    let path_str = path.to_string_lossy().to_string();

    let parts: Vec<&str> = path_str.split(['/', '\\']).collect();

    for part in &parts {
        if part.len() == 2 || part.len() == 3 {
            if part.chars().all(|c| c.is_alphabetic()) {
                return Some(part.to_string());
            }
        }
    }

    if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
        if stem.len() == 2 || stem.len() == 3 {
            if stem.chars().all(|c| c.is_alphabetic()) {
                return Some(stem.to_string());
            }
        }
    }

    None
}

fn build_file_tree_recursive(path: &Path, depth: usize) -> FileNode {
    let name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string_lossy().to_string());

    let is_dir = path.is_dir();

    let mut children = Vec::new();
    let mut language = None;

    if is_dir {
        if let Ok(entries) = fs::read_dir(path) {
            let mut entries: Vec<_> = entries.filter_map(|e| e.ok()).collect();
            entries.sort_by(|a, b| {
                let a_is_dir = a.path().is_dir();
                let b_is_dir = b.path().is_dir();
                match (a_is_dir, b_is_dir) {
                    (true, false) => std::cmp::Ordering::Less,
                    (false, true) => std::cmp::Ordering::Greater,
                    _ => a.file_name().cmp(&b.file_name()),
                }
            });

            for entry in entries {
                let entry_path = entry.path();
                if entry_path.is_dir() {
                    children.push(build_file_tree_recursive(&entry_path, depth + 1));
                } else if is_json_file(&entry_path) {
                    children.push(FileNode {
                        name: entry.file_name().to_string_lossy().to_string(),
                        path: entry_path.to_string_lossy().to_string(),
                        is_dir: false,
                        children: Vec::new(),
                        language: detect_language_from_path(&entry_path),
                    });
                }
            }
        }
    } else {
        language = detect_language_from_path(path);
    }

    FileNode {
        name,
        path: path.to_string_lossy().to_string(),
        is_dir,
        children,
        language,
    }
}

fn collect_json_files(node: &FileNode, files: &mut Vec<String>) {
    if !node.is_dir {
        if node.path.ends_with(".json") {
            files.push(node.path.clone());
        }
    }
    for child in &node.children {
        collect_json_files(child, files);
    }
}

fn collect_languages(node: &FileNode, languages: &mut std::collections::HashSet<String>) {
    if let Some(lang) = &node.language {
        languages.insert(lang.clone());
    }
    for child in &node.children {
        collect_languages(child, languages);
    }
}

pub fn load_file(path: &std::path::Path) -> Result<TranslationData, String> {
    if !path.exists() {
        return Err(format!("File not found: {}", path.display()));
    }

    let content = fs::read_to_string(path).map_err(|e| format!("Failed to read file: {}", e))?;

    let parsed: serde_json::Value =
        serde_json::from_str(&content).map_err(|e| format!("Invalid JSON: {}", e))?;

    let content_map = if let serde_json::Value::Object(map) = parsed {
        map.into_iter().map(|(k, v)| (k, v)).collect()
    } else {
        HashMap::new()
    };

    Ok(TranslationData {
        path: path.to_string_lossy().to_string(),
        content: content_map,
        raw_content: content,
    })
}

pub fn load_folder(path: &std::path::Path) -> Result<FileTree, String> {
    if !path.exists() {
        return Err(format!("Folder not found: {}", path.display()));
    }

    if !path.is_dir() {
        return Err(format!("Not a directory: {}", path.display()));
    }

    let root = build_file_tree_recursive(path, 0);

    let mut languages = std::collections::HashSet::new();
    collect_languages(&root, &mut languages);

    let mut lang_vec: Vec<String> = languages.into_iter().collect();
    lang_vec.sort();

    Ok(FileTree {
        root,
        languages: lang_vec,
    })
}

pub fn save_file(path: &std::path::Path, content: &str) -> Result<(), String> {
    fs::write(path, content).map_err(|e| format!("Failed to write file: {}", e))
}
