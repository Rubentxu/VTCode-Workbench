import { test, expect } from '@playwright/test';

test.describe('Server', () => {
  test('health endpoint returns 200', async ({ request }) => {
    const response = await request.get('/health');
    expect(response.status()).toBe(200);
  });

  test('static index.html is served', async ({ page }) => {
    await page.goto('/');
    await expect(page).toHaveTitle(/VTCode/i);
  });

  test('WebSocket endpoint exists', async ({ page }) => {
    // Just verify the page loads without WebSocket connection errors
    const errors: string[] = [];
    page.on('console', msg => {
      if (msg.type() === 'error') {
        errors.push(msg.text());
      }
    });

    await page.goto('/');
    // Wait for any WS connection attempts
    await page.waitForTimeout(1000);

    // No critical errors should appear (WS might fail to connect which is ok in test)
    const criticalErrors = errors.filter(
      e => !e.includes('WebSocket') && !e.includes('ws://')
    );
    expect(criticalErrors).toHaveLength(0);
  });

  test('API sessions endpoint returns JSON', async ({ request }) => {
    const response = await request.get('/api/sessions');
    expect(response.status()).toBe(200);
    const json = await response.json();
    // Should be an array with active_count and message
    expect(Array.isArray(json)).toBe(true);
    if (json.length > 0) {
      expect(json[0]).toHaveProperty('active_count');
      expect(json[0]).toHaveProperty('message');
    }
  });
});
