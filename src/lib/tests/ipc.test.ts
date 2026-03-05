import { describe, expect, test, beforeEach } from 'vitest';
import { mockIPC, clearMocks } from '@tauri-apps/api/mocks';
import {
  loadFile,
  loadFolder,
  saveTranslation,
  validateJson,
  searchTranslations,
  type TranslationData,
  type FileTree,
  type ValidationResult,
  type SearchResult,
} from '$lib/ipc';

beforeEach(() => {
  clearMocks();
});

describe('Tauri IPC Commands', () => {
  describe('loadFile', () => {
    test('should return translation data for valid JSON file', async () => {
      const mockData: TranslationData = {
        path: '/test/translations/en.json',
        content: {
          greeting: 'Hello',
          farewell: 'Goodbye',
        },
        raw_content: '{"greeting": "Hello", "farewell": "Goodbye"}',
      };

      mockIPC((cmd) => {
        if (cmd === 'load_file') {
          return mockData;
        }
      });

      const result = await loadFile('/test/translations/en.json');
      
      console.log('ACTUAL:', JSON.stringify(result, null, 2));
      console.log('EXPECTED:', JSON.stringify(mockData, null, 2));
      expect(result).toEqual(mockData);
      expect(result).toHaveProperty('path');
      expect(result).toHaveProperty('content');
      expect(result).toHaveProperty('raw_content');
    });

    test('should return error for non-existent file', async () => {
      mockIPC((cmd) => {
        if (cmd === 'load_file') {
          return Promise.reject('File not found');
        }
      });

      await expect(loadFile('/non/existent.json')).rejects.toBe('File not found');
    });
  });

  describe('loadFolder', () => {
    test('should return file tree for valid folder', async () => {
      const mockFileTree: FileTree = {
        root: {
          name: 'translations',
          path: '/test/translations',
          is_dir: true,
          children: [
            {
              name: 'en.json',
              path: '/test/translations/en.json',
              is_dir: false,
              children: [],
              language: 'en',
            },
            {
              name: 'id.json',
              path: '/test/translations/id.json',
              is_dir: false,
              children: [],
              language: 'id',
            },
          ],
          language: null,
        },
        languages: ['en', 'id'],
      };

      mockIPC((cmd) => {
        if (cmd === 'load_folder') {
          return mockFileTree;
        }
      });

      const result = await loadFolder('/test/translations');
      
      console.log('ACTUAL:', JSON.stringify(result, null, 2));
      console.log('EXPECTED:', JSON.stringify(mockFileTree, null, 2));
      expect(result).toEqual(mockFileTree);
      expect(result.root.is_dir).toBe(true);
      expect(result.languages).toContain('en');
      expect(result.languages).toContain('id');
    });

    test('should return error for non-existent folder', async () => {
      mockIPC((cmd) => {
        if (cmd === 'load_folder') {
          return Promise.reject('Folder not found');
        }
      });

      await expect(loadFolder('/non/existent')).rejects.toBe('Folder not found');
    });
  });

  describe('saveTranslation', () => {
    test('should successfully save translation', async () => {
      mockIPC((cmd) => {
        if (cmd === 'save_translation') {
          return undefined;
        }
      });

      const content = JSON.stringify({ greeting: 'Hello' }, null, 2);
      const result = await saveTranslation('/test/translations/en.json', content);
      
      expect(result).toBeUndefined();
    });

    test('should return error on save failure', async () => {
      mockIPC((cmd) => {
        if (cmd === 'save_translation') {
          return Promise.reject('Permission denied');
        }
      });

      await expect(saveTranslation('/readonly/en.json', '{}')).rejects.toBe('Permission denied');
    });
  });

  describe('validateJson', () => {
    test('should return valid for correct JSON', async () => {
      const mockResult: ValidationResult = {
        valid: true,
        errors: [],
      };

      mockIPC((cmd) => {
        if (cmd === 'validate_json') {
          return mockResult;
        }
      });

      const result = await validateJson('{"key": "value"}');
      
      console.log('ACTUAL:', JSON.stringify(result, null, 2));
      console.log('EXPECTED:', JSON.stringify(mockResult, null, 2));
      expect(result).toEqual(mockResult);
      expect(result.valid).toBe(true);
      expect(result.errors).toHaveLength(0);
    });

    test('should return errors for invalid JSON', async () => {
      const mockResult: ValidationResult = {
        valid: false,
        errors: [
          {
            line: 1,
            column: 9,
            message: 'JSON parse error: expected ,',
            severity: 'error',
          },
        ],
      };

      mockIPC((cmd) => {
        if (cmd === 'validate_json') {
          return mockResult;
        }
      });

      const result = await validateJson('{"key": }');
      
      expect(result.valid).toBe(false);
      expect(result.errors).toHaveLength(1);
      expect(result.errors[0].severity).toBe('error');
    });

    test('should return warnings for empty translation values', async () => {
      const mockResult: ValidationResult = {
        valid: true,
        errors: [
          {
            line: null,
            column: null,
            message: "Empty translation value at 'greeting'",
            severity: 'warning',
          },
        ],
      };

      mockIPC((cmd) => {
        if (cmd === 'validate_json') {
          return mockResult;
        }
      });

      const result = await validateJson('{"greeting": ""}');
      
      expect(result.errors).toHaveLength(1);
      expect(result.errors[0].severity).toBe('warning');
    });
  });

  describe('searchTranslations', () => {
    test('should return search results', async () => {
      const mockResult: SearchResult = {
        query: 'hello',
        matches: [
          {
            file_path: '/test/translations/en.json',
            key_path: 'greeting',
            value: 'Hello',
            line_number: 1,
          },
          {
            file_path: '/test/translations/id.json',
            key_path: 'greeting',
            value: 'Halo',
            line_number: 1,
          },
        ],
        total_matches: 2,
      };

      mockIPC((cmd) => {
        if (cmd === 'search_translations') {
          return mockResult;
        }
      });

      const result = await searchTranslations('hello', ['/test/translations'], false);
      
      console.log('ACTUAL:', JSON.stringify(result, null, 2));
      console.log('EXPECTED:', JSON.stringify(mockResult, null, 2));
      expect(result).toEqual(mockResult);
      expect(result.query).toBe('hello');
      expect(result.total_matches).toBe(2);
      expect(result.matches).toHaveLength(2);
    });

    test('should return empty results for no matches', async () => {
      const mockResult: SearchResult = {
        query: 'xyz123',
        matches: [],
        total_matches: 0,
      };

      mockIPC((cmd) => {
        if (cmd === 'search_translations') {
          return mockResult;
        }
      });

      const result = await searchTranslations('xyz123', ['/test/translations'], false);
      
      expect(result.total_matches).toBe(0);
      expect(result.matches).toHaveLength(0);
    });
  });
});
