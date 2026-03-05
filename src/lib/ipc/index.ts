import { invoke } from '@tauri-apps/api/core';

export interface FileNode {
  name: string;
  path: string;
  is_dir: boolean;
  children: FileNode[];
  language: string | null;
}

export interface TranslationData {
  path: string;
  content: Record<string, unknown>;
  raw_content: string;
}

export interface ValidationError {
  line: number | null;
  column: number | null;
  message: string;
  severity: 'error' | 'warning' | 'info';
}

export interface ValidationResult {
  valid: boolean;
  errors: ValidationError[];
}

export interface SearchMatch {
  file_path: string;
  key_path: string;
  value: string;
  line_number: number | null;
}

export interface SearchResult {
  query: string;
  matches: SearchMatch[];
  total_matches: number;
}

export interface FileTree {
  root: FileNode;
  languages: string[];
}

export async function loadFile(path: string): Promise<TranslationData> {
  return await invoke<TranslationData>('load_file', { path });
}

export async function loadFolder(path: string): Promise<FileTree> {
  return await invoke<FileTree>('load_folder', { path });
}

export async function saveTranslation(path: string, content: string): Promise<void> {
  return await invoke<void>('save_translation', { path, content });
}

export async function validateJson(content: string): Promise<ValidationResult> {
  return await invoke<ValidationResult>('validate_json', { content });
}

export async function searchTranslations(
  query: string,
  paths: string[],
  caseSensitive: boolean = false
): Promise<SearchResult> {
  return await invoke<SearchResult>('search_translations', {
    query,
    paths,
    case_sensitive: caseSensitive,
  });
}
