import { defineConfig } from '@playwright/test';

// 手工复用路径：自启卡住或已手动起服务时，先按 README 手动启动两个服务，
// 再设 E2E_REUSE_SERVER=1 跑 playwright test；默认自启保持 false 避免误连残留进程。
const reuseExistingServer = process.env.E2E_REUSE_SERVER === '1';

export default defineConfig({
  testDir: './tests',
  timeout: 30_000,
  use: {
    baseURL: 'http://127.0.0.1:9099',
  },
  webServer: [
    {
      command:
        'CORS_ORIGINS=http://127.0.0.1:9099 DATABASE_PATH=e2e-services.db BIND_ADDR=127.0.0.1:3000 AUTH_ENABLED=0 SEED_ADMIN_USERNAME=admin SEED_ADMIN_PASSWORD=admin-password ../target/release/server',
      url: 'http://127.0.0.1:3000/health',
      reuseExistingServer,
      // server 日志走 stdout：默认不转发，必须显式 pipe 才能看到启动失败原因。
      stdout: 'pipe',
      stderr: 'pipe',
      timeout: 30_000,
    },
    {
      command:
        'python3 -u spa_server.py 9099 ../target/dx/web-client/release/web/public',
      url: 'http://127.0.0.1:9099',
      reuseExistingServer,
      stdout: 'pipe',
      stderr: 'pipe',
      timeout: 15_000,
    },
  ],
});
