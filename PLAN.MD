# PLAN.MD - i18n-editor Application Development Plan

## Project Overview

i18n-editor is a desktop application for editing multiple JSON i18n (internationalization) resource files. Built with Tauri + SvelteKit + TypeScript, it provides a modern, intuitive interface for managing translation files across multiple languages.

## Research Summary

Based on research of existing i18n editors, key findings include:

### Popular i18n Editors
- **BabelEdit**: Multi-format support, machine translation integration, advanced tools
- **Localazy**: Web-based, real-time collaboration, multi-format support
- **Locize**: Live editing, context-aware translation
- **SimpleLocalize**: Context actions, comments, quick reviews

### Common Features Expected
- Side-by-side bilingual editing
- File tree navigation and management
- Search and filter functionality
- Batch operations and bulk editing
- Validation and quality assurance
- Collaboration features (comments, reviews)
- AI/machine translation integration
- Import/export capabilities

## Core Features to Implement

### 1. Multi-Language JSON Editing
- **Side-by-side translation editor**: Compare and edit translations between languages
- **Multiple file support**: Open and edit multiple JSON files simultaneously
- **Real-time preview**: See changes instantly as you edit
- **Syntax validation**: Built-in JSON syntax and i18n structure validation

### 2. Flexible File Loading
- **Folder-based loading**: Open entire language folders (e.g., `en/`, `id/`)
- **Individual file support**: Load specific JSON files
- **Recursive directory scanning**: Support nested folder structures
- **File type detection**: Automatically detect JSON translation files

### 3. Explorer Tree
- **Hierarchical file tree**: Navigate through translation files and folders
- **Search and filter**: Find files and translations quickly
- **Status indicators**: Show translation completeness and review status
- **Drag and drop**: Reorganize files and folders

### 4. Advanced Editing Features
- **Search and replace**: Find text across all languages
- **Batch operations**: Multi-select editing, bulk operations
- **Translation memory**: Context-aware suggestions from previous translations
- **Quality assurance**: Spell checking, consistency validation

### 5. User Interface
- **Modern, intuitive design**: Clean interface with minimal learning curve
- **Responsive layout**: Works well on different screen sizes
- **Keyboard shortcuts**: Efficient navigation and editing
- **Dark/light theme support**: User preference options

## Technical Architecture

### Frontend (SvelteKit)
- **Components**: Reusable UI components for editor, tree, and navigation
- **State management**: Svelte stores for application state
- **Routing**: SvelteKit routing for different views
- **Styling**: Modern CSS with theming support

### Backend (Tauri + Rust)
- **File operations**: Read, write, and manage JSON files
- **Validation**: JSON schema validation and syntax checking
- **Search**: Efficient search across multiple files
- **IPC**: Communication between frontend and backend

### Data Flow
1. User selects files/folders via file dialog
2. Backend scans and loads JSON files
3. Frontend displays file tree and translation editor
4. User makes edits in real-time
5. Backend validates and saves changes
6. File tree updates to reflect changes

## Implementation Phases

### Phase 1: Core Foundation (Week 1-2)
- Set up Tauri + SvelteKit project structure
- Implement basic file loading (individual files)
- Create file tree component
- Build basic JSON editor
- Add JSON syntax validation

### Phase 2: Multi-Language Support (Week 3-4)
- Implement folder-based loading
- Create side-by-side translation editor
- Add multi-language file management
- Implement search and filter functionality
- Add basic batch operations

### Phase 3: Advanced Features (Week 5-6)
- Add translation memory and suggestions
- Implement quality assurance tools
- Add spell checking
- Create import/export functionality
- Add keyboard shortcuts

### Phase 4: Polish and Optimization (Week 7-8)
- Add themes and customization
- Implement performance optimizations
- Add keyboard navigation
- Create documentation
- Final testing and bug fixes

## File Structure

```
i18n-editor/
├── src/
│   ├── lib/
│   │   ├── stores/           # Svelte stores for state management
│   │   ├── utils/            # Utility functions
│   │   └── validators/       # JSON and i18n validators
│   ├── routes/
│   │   └── +
│   │       ├── layout.ts      # Main layout
│   │       └── page.svelte    # Main page
│   ├── components/
│   │   ├── file-tree/
│   │   │   └── FileTree.svelte
│   │   ├── editor/
│   │   │   ├── SideBySideEditor.svelte
│   │   │   └── TranslationEditor.svelte
│   │   ├── navigation/
│   │   │   └── Navigation.svelte
│   │   ├── toolbar/
│   │   │   └── Toolbar.svelte
│   │   └── status/
│   │       └── StatusBar.svelte
│   └── app.html
├── src-tauri/
│   ├── src/
│   │   ├── main.rs          # Tauri main entry point
│   │   ├── lib.rs           # Rust library
│   │   └── commands/
│   │       └── mod.rs        # Rust commands for IPC
│   └── tauri.conf.json
├── static/
├── package.json
├── svelte.config.js
├── tauri.conf.json
└── README.md
```

## Key Components

### FileTree Component
- Displays hierarchical file structure
- Supports folder and file selection
- Shows file status (untranslated, reviewed, etc.)
- Implements search and filter functionality

### SideBySideEditor Component
- Displays source and target languages side by side
- Real-time editing with validation
- Shows translation status and quality indicators
- Supports keyboard navigation

### TranslationEditor Component
- Individual language editor
- Syntax highlighting for JSON
- Context-aware suggestions
- Validation and error highlighting

## API Design

### Frontend API
```typescript
interface FileTree {
  files: FileNode[];
  selected: FileNode[];
  search(query: string): void;
  filter(status: FileStatus): void;
}

interface TranslationEditor {
  source: TranslationData;
  target: TranslationData;
  edit(key: string, value: string): void;
  validate(): ValidationResult[];
}
```

### Backend API (Rust Commands)
```rust
#[tauri::command]
async fn load_files(paths: Vec<PathBuf>) -> Result<FileTree>;

#[tauri::command]
async fn save_translation(file_path: PathBuf, data: TranslationData) -> Result<()>;

#[tauri::command]
async fn search_translations(query: String) -> Result<SearchResult>;

#[tauri::command]
async fn validate_json(content: String) -> Result<ValidationResult>;
```

## User Workflow

1. **Launch Application**: User opens i18n-editor
2. **Load Files**: User selects folder or individual JSON files
3. **Explore**: File tree shows available translation files
4. **Edit**: User selects files and edits translations in side-by-side view
5. **Validate**: Real-time validation shows errors and warnings
6. **Save**: Changes are saved automatically or on user action
7. **Export**: User can export translations if needed

## Success Metrics

- **Loading Performance**: Load 100+ files in under 2 seconds
- **Editing Responsiveness**: Real-time editing with <50ms latency
- **Validation Accuracy**: 100% accurate JSON syntax validation
- **User Satisfaction**: Intuitive interface with minimal learning curve
- **Cross-platform Compatibility**: Works seamlessly on Windows, macOS, Linux

## Risks and Mitigations

### Risk: Large File Performance
- **Mitigation**: Implement lazy loading and virtual scrolling
- **Mitigation**: Optimize JSON parsing and validation

### Risk: Complex File Structures
- **Mitigation**: Implement recursive directory scanning
- **Mitigation**: Add progress indicators for loading

### Risk: User Data Loss
- **Mitigation**: Implement auto-save functionality
- **Mitigation**: Add undo/redo support
- **Mitigation**: Create backup before major operations

## Next Steps

1. Set up development environment
2. Implement Phase 1 core foundation
3. Create basic UI components
4. Test file loading and basic editing
5. Iterate based on user feedback

This plan provides a comprehensive roadmap for developing a modern, feature-rich i18n editor that meets user expectations and industry standards.