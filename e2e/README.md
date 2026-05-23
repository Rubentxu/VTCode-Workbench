# VTCode E2E Test Suite

End-to-end tests for VTCode Workbench using Playwright.

## Structure

```
e2e/
├── playwright.config.ts   # Playwright configuration
├── package.json           # Node dependencies
├── README.md              # This file
└── tests/
    ├── server.spec.ts     # Server startup, health, static files
    ├── websocket.spec.ts   # WebSocket connection and messaging
    ├── ui.spec.ts         # UI components rendering
    ├── session.spec.ts    # Session lifecycle
    ├── adapters.spec.ts   # Bridge adapter behavior
    ├── headless.spec.ts   # Headless runtime integration
    └── overlay.spec.ts    # Overlay system (approval, wizard, diff, file palette)
```

## Setup

```bash
cd e2e
npm install
npx playwright install chromium  # or --all for all browsers
```

## Running Tests

```bash
# Run all tests
npm test

# Run with UI (headed)
npm run test:headed

# Run with Playwright UI mode
npm run test:ui

# Run with debug mode
npm run test:debug

# Run tests against a running server
cargo run -p vtcode-web-server &
sleep 3
npx playwright test
```

## Test Coverage

### server.spec.ts
- Health endpoint (`/health`) returns 200
- Static files served correctly
- WebSocket endpoint exists
- API sessions endpoint returns JSON

### websocket.spec.ts
- WebSocket connection established
- Messages received after connection
- Invalid JSON handled gracefully
- JSON messages properly formatted

### ui.spec.ts
- Header visible with app title
- Sidebar toggle works
- Composer textarea accepts input
- Submit clears input
- Timeline/conversation area exists
- No console errors on load

### session.spec.ts
- Session starts in idle state
- Composer accepts text and submits
- Enter key submits, Shift+Enter adds newline
- Session displays provider/model info

### adapters.spec.ts
- Header metadata shows session info
- Approval UI for tool calls
- Transient overlays render correctly
- Permission prompt flow
- Settings panel exists
- Theme applied correctly

### overlay.spec.ts
- Overlay container exists in DOM
- Overlay elements hidden by default
- UI remains functional with overlays
- No console errors during operation
- ShowOverlay rendering structure
- Overlay dismissal does not crash
- Approval dialog infrastructure
- Approval response via WebSocket
- Wizard UI elements exist
- Wizard step navigation
- Wizard next/previous controls
- Wizard completion closes overlay
- Diff overlay infrastructure
- Diff content area and accept/reject buttons
- Diff navigation works
- File palette infrastructure
- File list area exists
- File search input exists
- File selection via keyboard
- File palette closes on selection
- WebSocket receives overlay events
- Overlay response messages sent correctly
- Transient response messages sent correctly
- Multiple overlay interactions
- Overlay close command handled
- Overlay state persists during session
- Overlay dismissal returns focus
- Rapid overlay open/close handled

### headless.spec.ts
- Runtime task starts on connection
- Commands flow to headless runtime
- Events flow back to web-server
- InlineCommand translation
- InlineEvent translation
- UI remains responsive during operations

## CI/CD

In CI, tests run with:
- 2 retries on failure
- Single worker
- Chromium only (for speed)

## Notes

- Tests use `http://127.0.0.1:3000` as base URL
- WebServer is auto-started by Playwright if not running
- Some tests check for presence of elements rather than behavior
  (actual runtime behavior depends on LLM configuration)
