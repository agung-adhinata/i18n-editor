# AGENTS.md

## Overview

This project is a Tauri + SvelteKit desktop application for editing JSON i18n translation files.

## Important Notes

### Always Check package.json

Before running any commands, always check `package.json` to understand:
- Available scripts in the `scripts` section
- Dependencies and their versions
- Test framework configuration

This project uses **Vitest** for testing (not bun's built-in test runner).

### Bun Usage

This project uses **bun** as the package manager and dev server.

**Important:** Use `bun run test` instead of `bun test`.

**Why:** Bun has a built-in test runner (`bun test`) that conflicts with Vitest. Using `bun test` will fail because the Tauri mocks require a jsdom environment which bun's test runner doesn't support properly. The correct command is:

```bash
# Run tests (uses Vitest)
bun run test

# Or use npm
npm run test

# Watch mode
bun run test:watch
```

### Available Scripts

From `package.json`:
- `bun run dev` - Start development server
- `bun run build` - Build for production
- `bun run check` - Type checking
- `bun run tauri` - Tauri CLI commands
- `bun run test` - Run tests with Vitest

## Rust Backend

The Rust commands are located in `src-tauri/src/commands/`. Each command is documented with its function, expected output, and notes.
