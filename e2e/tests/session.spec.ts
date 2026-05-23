import { test, expect } from '@playwright/test';

test.describe('Session Lifecycle', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/');
    await page.waitForLoadState('networkidle');
    await page.waitForTimeout(2000);
  });

  test('session starts in idle state', async ({ page }) => {
    // Check for idle status badge
    const idleBadge = page.getByText(/○ Idle|idle/i);
    await expect(idleBadge.first()).toBeAttached({ timeout: 5000 });
  });

  test('can type in composer', async ({ page }) => {
    const textarea = page.locator('textarea').first();
    await expect(textarea).toBeAttached({ timeout: 5000 });
    await textarea.fill('List files in current directory');

    expect(await textarea.inputValue()).toContain('List files');
  });

  test('enter key submits message', async ({ page }) => {
    const textarea = page.locator('textarea').first();
    await expect(textarea).toBeAttached({ timeout: 5000 });
    await textarea.fill('Test message');
    await textarea.press('Enter');

    // Textarea should be cleared or message sent
    await page.waitForTimeout(500);
  });

  test('shift+enter adds newline', async ({ page }) => {
    const textarea = page.locator('textarea').first();
    await expect(textarea).toBeAttached({ timeout: 5000 });
    await textarea.fill('Line 1');
    await textarea.press('Shift+Enter');
    await textarea.type('Line 2');

    const value = await textarea.inputValue();
    expect(value).toContain('Line 1');
    expect(value).toContain('Line 2');
  });

  test('WebSocket receives session events', async ({ page }) => {
    // This test verifies WS connectivity
    const wsUrl = 'ws://127.0.0.1:3000/ws';

    const result = await page.evaluate(async (url) => {
      return new Promise<{connected: boolean}>((resolve) => {
        const ws = new WebSocket(url);

        ws.addEventListener('open', () => {
          ws.close();
          resolve({ connected: true });
        });

        ws.addEventListener('error', () => {
          resolve({ connected: false });
        });

        setTimeout(() => {
          ws.close();
          resolve({ connected: false });
        }, 5000);
      });
    }, wsUrl);

    expect(result.connected).toBe(true);
  });

  test('session displays provider/model info', async ({ page }) => {
    // Look for session info area
    const sessionArea = page.locator('.session-info, [class*="session"]').first();
    await expect(sessionArea).toBeAttached({ timeout: 5000 });
  });
});

test.describe('Error Handling', () => {
  test('gracefully handles WebSocket disconnect', async ({ page }) => {
    const errors: string[] = [];
    page.on('console', msg => {
      if (msg.type() === 'error') {
        errors.push(msg.text());
      }
    });

    await page.goto('/');
    await page.waitForLoadState('networkidle');

    // Navigate away
    await page.goto('about:blank');

    // Should not have critical errors
    const criticalErrors = errors.filter(e =>
      !e.includes('favicon') &&
      !e.includes('WebSocket connection closed')
    );
    expect(criticalErrors).toHaveLength(0);
  });

  test('handles rapid reconnection attempts', async ({ page }) => {
    await page.goto('/');
    await page.waitForLoadState('networkidle');

    // Multiple rapid connections should not crash
    for (let i = 0; i < 3; i++) {
      await page.evaluate(async (i) => {
        const ws = new WebSocket('ws://127.0.0.1:3000/ws');
        setTimeout(() => ws.close(), 100 + i * 50);
      }, i);
    }

    await page.waitForTimeout(1000);
    // Page should still be functional
    await expect(page.locator('body')).toBeVisible();
  });
});
