import { defineConfig, devices } from '@playwright/test';

export default defineConfig({
  testDir: './tests',
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 2 : 0,
  workers: process.env.CI ? 1 : undefined,
  reporter: 'list',

  use: {
    baseURL: 'http://127.0.0.1:3000',
    trace: 'on-first-retry',
    screenshot: 'only-on-failure',
  },

  projects: [
    {
      name: 'chromium',
      use: { ...devices['Desktop Chrome'] },
    },
  ],

  webServer: {
    command: 'cd /home/rubentxu/Proyectos/rust/VTCode && cargo run -p vtcode-web-server',
    url: 'http://127.0.0.1:3000',
    reuseExistingServer: true,
    timeout: 300 * 1000,
    stdout: 'ignore',
    stderr: 'pipe',
  },
});
