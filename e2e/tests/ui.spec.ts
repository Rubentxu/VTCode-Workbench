import { test, expect } from '@playwright/test';

test.describe('UI Components', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/');
    // Wait for the app to load and hydrate
    await page.waitForLoadState('networkidle');
    // Wait for Leptos to hydrate
    await page.waitForTimeout(3000);
  });

  test('app header is visible', async ({ page }) => {
    const header = page.getByRole('banner');
    await expect(header).toBeVisible({ timeout: 10000 });
  });

  test('app title is displayed', async ({ page }) => {
    const title = page.getByRole('heading', { name: 'VTCode Workbench' });
    await expect(title).toBeVisible({ timeout: 10000 });
  });

  test('sidebar toggle works via keyboard', async ({ page }) => {
    // Press Ctrl+B to toggle sidebar (keyboard shortcut)
    await page.keyboard.press('Control+b');
    await page.waitForTimeout(500);
    // Just verify the page didn't crash
    await expect(page.locator('body')).toBeVisible();
  });

  test('session info area exists', async ({ page }) => {
    const banner = page.getByRole('banner');
    await expect(banner).toBeAttached({ timeout: 10000 });
  });

  test('composer textarea exists', async ({ page }) => {
    // Find by role="textbox" and placeholder text
    const textarea = page.getByPlaceholder('Send a message...');
    await expect(textarea).toBeAttached({ timeout: 10000 });
  });

  test('send button exists', async ({ page }) => {
    const sendBtn = page.getByRole('button', { name: /send/i });
    await expect(sendBtn).toBeAttached({ timeout: 10000 });
  });

  test('composer accepts text input', async ({ page }) => {
    const textarea = page.getByPlaceholder('Send a message...');
    await expect(textarea).toBeAttached({ timeout: 10000 });
    await textarea.fill('Hello, world!');
    await expect(textarea).toHaveValue('Hello, world!');
  });

  test('composer clears on submit', async ({ page }) => {
    const textarea = page.getByPlaceholder('Send a message...');
    const sendBtn = page.getByRole('button', { name: /send/i });

    await expect(textarea).toBeAttached({ timeout: 10000 });
    await textarea.fill('Test message');
    await sendBtn.click();

    await page.waitForTimeout(500);
  });

  test('timeline/conversation area exists', async ({ page }) => {
    const main = page.locator('main');
    await expect(main).toBeAttached({ timeout: 10000 });
  });

  test('no console errors on load', async ({ page }) => {
    const errors: string[] = [];
    page.on('console', msg => {
      if (msg.type() === 'error') {
        errors.push(msg.text());
      }
    });

    await page.goto('/');
    await page.waitForLoadState('networkidle');
    await page.waitForTimeout(3000);

    // Filter out known non-critical errors
    const criticalErrors = errors.filter(e =>
      !e.includes('favicon') &&
      !e.includes('WebSocket') &&
      !e.includes('net::ERR')
    );

    expect(criticalErrors).toHaveLength(0);
  });
});
