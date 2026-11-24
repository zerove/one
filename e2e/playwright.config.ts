import { defineConfig } from '@playwright/test';

export default defineConfig({
  testDir: './tests',
  timeout: 30_000,
  use: {
    baseURL: 'http://127.0.0.1:9099',
  },
  webServer: [
    {
      command:
        'CORS_ORIGINS=http://127.0.0.1:9099 DATABASE_PATH=e2e-services.db BIND_ADDR=127.0.0.1:3000 ../target/release/server',
      url: 'http://127.0.0.1:3000/health',
      reuseExistingServer: false,
    },
    {
      command:
        'python3 -m http.server 9099 --bind 127.0.0.1 --directory ../target/dx/web-client/release/web/public',
      url: 'http://127.0.0.1:9099',
      reuseExistingServer: false,
    },
  ],
});
