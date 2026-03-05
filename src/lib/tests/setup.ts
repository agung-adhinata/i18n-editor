import { randomFillSync } from 'node:crypto';
import { beforeAll, afterEach } from 'vitest';
import { clearMocks } from '@tauri-apps/api/mocks';

beforeAll(() => {
  Object.defineProperty(globalThis, 'crypto', {
    value: {
      getRandomValues: (buffer: Uint8Array) => {
        return randomFillSync(buffer);
      },
    },
  });
});

afterEach(() => {
  clearMocks();
});
