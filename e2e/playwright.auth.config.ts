import { defineConfig } from '@playwright/test';

// 真实鉴权浏览器 E2E 专用配置（不污染默认 playwright.config.ts 的 AUTH_ENABLED=0 门禁）。
// 与默认 config 的差异：服务端 AUTH_ENABLED=1、SEED_ADMIN_* 植入、独立 DATABASE_PATH、
// 后端端口 3100（避开 3000/9099 既有占用）、前端端口 9110；前端产物 index.html 将
// __APP_CONFIG__.apiBaseUrl（硬编码 127.0.0.1:3000）经 spa_server.py 的
// SPA_API_BASE_URL 运行时重写为 3100（见 spa_server.py 顶部注释）。
// 运行：scripts/e2e-auth.sh（自启自清）或 PRODUCTION_AUTH=1 npx playwright test -c playwright.auth.config.ts production-auth.spec.ts
const reuseExistingServer = process.env.E2E_REUSE_SERVER === '1';
const dbPath = process.env.AUTH_E2E_DATABASE_PATH || 'e2e-auth.db';

export default defineConfig({
  testDir: './tests',
  // 本机高负载（load~30）下 WASM 冷启动可超默认 30s 致首个 fill 超时；
  // 放宽 Auth 专用配置的单测超时（断言不变），默认 config 不动。
  timeout: 180_000,
  use: {
    baseURL: 'http://127.0.0.1:9110',
  },
  webServer: [
    {
      command:
        `CORS_ORIGINS=http://127.0.0.1:9110 DATABASE_PATH=${dbPath} BIND_ADDR=127.0.0.1:3100 AUTH_ENABLED=1 SEED_ADMIN_USERNAME=admin SEED_ADMIN_PASSWORD=admin-password ../target/release/server`,
      url: 'http://127.0.0.1:3100/health',
      reuseExistingServer,
      stdout: 'pipe',
      stderr: 'pipe',
      timeout: 120_000,
    },
    {
      command:
        'SPA_API_BASE_URL=http://127.0.0.1:3100 python3 -u spa_server.py 9110 ../target/dx/web-client/release/web/public',
      url: 'http://127.0.0.1:9110',
      reuseExistingServer,
      stdout: 'pipe',
      stderr: 'pipe',
      timeout: 60_000,
    },
  ],
});
