# i18n-editor

A desktop application for editing multiple JSON i18n (internationalization) resource files. Built with Tauri + SvelteKit + TypeScript.

## Features

- **Multi-language Support**: Edit JSON translation files for multiple languages simultaneously
- **Real-time Preview**: See changes instantly as you edit translations
- **Validation**: Built-in validation for JSON syntax and i18n structure
- **Cross-platform**: Available for Windows, macOS, and Linux

## Getting Started

### Prerequisites

- Node.js (v18 or higher)
- Rust (for Tauri backend)
- Bun or npm/yarn for package management

### Installation

1. Clone the repository:
```bash
git clone <repository-url>
cd i18n-editor
```

2. Install dependencies:
```bash
bun install
```

3. Build and run:
```bash
bun run dev
```

## Project Structure

```
i18n-editor/
├── src/                    # SvelteKit frontend
├── src-tauri/             # Rust Tauri backend
├── static/                # Static assets
├── package.json           # Node.js dependencies
├── svelte.config.js       # SvelteKit configuration
├── tauri.conf.json        # Tauri configuration
└── README.md             # This file
```

## Development

### Available Scripts

- `bun run dev` - Start development server
- `bun run build` - Build for production
- `bun run check` - Type checking
- `bun run tauri` - Tauri CLI commands

### Adding New Features

1. Frontend changes: Edit files in `src/`
2. Backend changes: Edit files in `src-tauri/src/`
3. Run `bun run check` to verify TypeScript compilation

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Test thoroughly
5. Submit a pull request

## License

MIT License - see LICENSE file for details

## Support

For issues and questions:
- Create an issue on GitHub
- Check the Tauri documentation: https://tauri.app/
- Check SvelteKit documentation: https://kit.svelte.dev/