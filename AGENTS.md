# AGENTS.md

## Use This File For

- Repo-wide workflow and placement decisions.
- Open `docs/ARCHITECTURE.md` only when the task spans crates, touches runtime boundaries, or you need repo orientation.
- Prefer module-local docs over broad repo exploration when working in one area.

## Core Rules

- Keep changes surgical and behavior-preserving.
- Use Conventional Commits (`type(scope): subject`).
- Match CI expectations in `.github/workflows/`.
- Rust uses 4-space indentation, snake_case functions, PascalCase types, and `anyhow::Result<T>` with `.with_context()` on fallible paths.
- Measure before optimizing.
- Prefer ownership and borrowing by default; introduce `Rc<T>`/`Arc<T>` only for genuine shared ownership.
- When ownership or lifetimes get tangled, first prefer explicit handles/IDs plus an owning context.
- Use `Rc<T>` only for single-threaded sharing and `Arc<T>` only for cross-thread/task sharing; prefer immutable sharing and narrowly scoped interior mutability.
- Break back-references or task-parent links with `Weak<T>`/`Arc::downgrade()` so cycles do not leak memory or keep state alive unexpectedly.
- Do not reach for raw pointers, custom `Send`/`Sync`, or lifetime-branding patterns unless simpler handle-based designs are insufficient; document the invariant if you do.
- If this repo includes or adds C/C++ surfaces, follow [`docs/development/CPP_CORE_GUIDELINES_ADOPTION.md`](docs/development/CPP_CORE_GUIDELINES_ADOPTION.md).

## Verification

Use `./scripts/check-dev.sh` during development. Do not use `./scripts/check.sh` for routine iteration.

| If you changed...                                                        | Run                                    |
| ------------------------------------------------------------------------ | -------------------------------------- |
| A focused code path and you want the default fast gate                   | `./scripts/check-dev.sh`               |
| Logic covered by tests or you added tests                                | `./scripts/check-dev.sh --test`        |
| Multiple crates or shared code                                           | `./scripts/check-dev.sh --workspace`   |
| Extra lint-sensitive code paths                                          | `./scripts/check-dev.sh --lints`       |
| GitHub workflows or workflow-security-sensitive scripts                  | `./scripts/check.sh workflow-security` |
| Ast-grep rules or scan scaffolding (`sgconfig.yml`, `rules/`)            | `vtcode check ast-grep`                |
| PTY/TUI harness paths called out in `docs/harness/QUALITY_SCORE.md`      | `./scripts/check.sh harness`           |
| Release validation, final PR validation, or reviewer/CI explicitly asked | `./scripts/check.sh`                   |

Use `cargo check`, `cargo nextest run`, `cargo fmt`, and `cargo clippy` when you need a narrower command for a specific crate or faster debugging loop.

## Code Placement

Repository shape:

- Main code lives in `src/`, `vtcode-core/`, `vtcode-tui/`, and `tests/`.

Choose placement before adding code:

| Situation                                                               | Preferred location                              |
| ----------------------------------------------------------------------- | ----------------------------------------------- |
| Reusable logic that does not need to live in the core runtime           | An existing smaller crate, or a new small crate |
| Code tightly coupled to existing `vtcode-core` runtime responsibilities | `vtcode-core`                                   |
| Unsure whether new reusable logic belongs in `vtcode-core`              | Keep it out of `vtcode-core` by default         |

## Implementation Notes

- Prefer simple algorithms and control flow until the workload justifies extra complexity.
- Keep new abstractions proportional to current use; do not generalize single-use code.
- Preserve existing APIs and behavior unless the task requires a change.

## VTCode Workbench — Invariantes y Axiomas

This section documents the architectural invariants, axioms, and red lines for
the VTCode Workbench project (web/desktop renderers built on top of the existing
VTCode runtime).

### Axiomas del proyecto

1. **No reimplementamos, reutilizamos.** Toda lógica que no dependa del render de
   terminal se extrae de `vtcode-tui` y se reutiliza en web/desktop.
2. **vtcode-core y vtcode-commons no se tocan.** Son upstream. Los crates nuevos
   dependen de ellos pero no los modifican.
3. **vtcode-tui sigue funcionando sin cambios.** Es un renderer paralelo. Las
   extracciones se hacen por copia/fork, no por refactor del original.
4. **Toda feature visible vive primero en `vtcode-workbench-ui-core`.** Acciones,
   estado, efectos, snapshots. Luego cada renderer la pinta a su manera.
5. **La línea roja es Ratatui/Crossterm.** Si un módulo importa `ratatui::*` o
   `crossterm::*` directa o transitivamente, es TUI-RENDER-ONLY, salvo los
   tipos protocolarios `Inline*` consumidos a través del adapter del host.
6. **El protocolo InlineCommand/InlineEvent NO se mueve a vtcode-commons.** Se
   conserva donde está y se consume vía adapters. `vtcode-web-server` puede
   depender del subset protocolario de `vtcode-tui`; los renderers web/desktop
   no.
7. **Fork-in-workspace, no git dependency.** Los crates del workbench comparten
   workspace con el original para compilación rápida y acceso a tipos internos.
8. **Renderer-agnostic primero.** `vtcode-workbench-ui-core` no depende de
   Ratatui, Crossterm, Leptos, WASM, ni Tauri.

### Invariantes del contrato UiState

- `reduce(state, UiAction) → (UiState, Vec<UiEffect>)` — reducer puro, sin side effects.
- `apply_runtime_event(state, RuntimeEvent) → (UiState, Vec<UiEffect>)` — aplica eventos del runtime.
- `UiSnapshot` es serializable (serde) — siempre se puede producir una vista inmutable del estado.
- `RuntimeBridge` tiene exactamente 3 métodos: `execute_effects`, `subscribe`, `is_alive`.

### Invariantes de tipos

- `EditingMode` tiene 2 variantes: `Edit`, `Plan` (alineado con `vtcode-commons`).
  La versión local en ui-core añade `Serialize/Deserialize` que commons no tiene.
- `ChangeType` (Added, Modified, Deleted, Renamed) está unificado — `ChangeTypeValue` fue eliminado.
- Los identificadores son newtypes: `ToolCallId(String)`, `SessionId(String)`, `SuggestionId(String)`.
- `UiSnapshot` no contiene tipos TUI — es renderer-agnostic.

### Invariantes host/runtime

- El runtime de VTCode se reutiliza como librería embebida; **no** se ejecuta
  como subproceso para web/desktop.
- Existen varios hosts válidos y coexistentes: `vtcode` (CLI/TUI),
  `vtcode-web-server` (web) y futuros hosts desktop.
- El seam host↔runtime actual es `InlineSession` + `InlineHandle` +
  `InlineCommand` + `InlineEvent`.
- `vtcode-web-server` es host, no renderer. Puede importar el seam
  protocolario de `vtcode-tui`, pero nunca el runner/render loop terminal.
- `vtcode-workbench-leptos` y `vtcode-workbench-desktop` son renderers; no
  pueden depender de `vtcode-tui`.

### vtcode-tui protocol-safe subset

> **Regla**: el host web puede depender de un subset explícito de `vtcode-tui`
> solo para montar el runtime sobre el seam existente. Ese permiso no se
> extiende al renderer web ni al renderer desktop.

#### ALLOWED — solo para `vtcode-web-server`

- `vtcode_tui::app::InlineCommand`
- `vtcode_tui::app::InlineEvent`
- `vtcode_tui::app::InlineHandle`
- `vtcode_tui::app::InlineSession`
- Tipos auxiliares estrictamente requeridos por el seam `Inline*` cuando el
  runtime los emita o consuma (`InlineMessageKind`, `InlineSegment`,
  `InlineTextStyle`, `InlineLinkRange`, `InlineHeaderContext`, `InlineTheme`,
  `InlineListItem`, `InlineListSearchConfig`, `InlineListSelection`,
  `SecurePromptConfig`, `SlashCommandItem`).

#### FORBIDDEN — para `vtcode-web-server`, `vtcode-workbench-leptos` y desktop

- `run_tui`
- `spawn_session_with_options`
- `spawn_session_with_host`
- `core_tui::runner::*`
- `core_tui::widgets::*`
- `ratatui::*`
- `crossterm::*`
- raw mode, alternate screen y cleanup de terminal
- `AppSession` y cualquier event loop/render loop de terminal

#### NEEDS-WRAPPER — no usar directo sin justificar

- `SessionOptions`
- tipos de overlays/transients
- palette/file-picker configs procedentes de `vtcode-tui`
- `AppearanceConfig` y cualquier config con semántica de terminal

#### Estado validado

- `vtcode-web-server` hoy no importa `vtcode_tui`.
- `vtcode-workbench-leptos` hoy no importa `vtcode_tui`.
- Cualquier nueva importación de `vtcode_tui` fuera de `vtcode-web-server`
  requiere justificación explícita y revisión arquitectónica.

### Línea roja — Clasificación de vtcode-tui

> **Regla**: Un módulo es REUTILIZABLE si y solo si no importa `ratatui::*` ni
> `crossterm::*` directa o transitivamente. Todo lo demás es TUI-RENDER-ONLY.

#### REUTILIZABLE — Lógica pura (zero dependencias de render)

| Módulo | Ruta en vtcode-tui | Estado |
|--------|--------------------|--------|
| TrustManager | `core_tui/app/session/trust.rs` | ✅ Extraído a `ui-core/infrastructure/tui_logic/trust.rs` |
| FilePalette | `core_tui/app/session/file_palette/` | ✅ Extraído a `ui-core/infrastructure/tui_logic/file_palette/` |
| InputManager | `core_tui/session/input_manager.rs` | ✅ Extraído a `ui-core/infrastructure/tui_logic/input.rs` |
| ListNavigator | `core_tui/session/list_navigator.rs` | ✅ Extraído a `ui-core/infrastructure/tui_logic/list_nav.rs` |
| ScrollManager | `core_tui/session/scroll.rs` | ✅ Extraído a `ui-core/infrastructure/tui_logic/scroll.rs` |
| SlashPalette parsing | `core_tui/app/session/slash_palette.rs` | ✅ Extraído a `ui-core/infrastructure/tui_logic/slash_palette.rs` |
| AgentPalette | `core_tui/app/session/agent_palette.rs` | Reusable — estado puro, sin ratatui |
| Spinner | `core_tui/session/spinner.rs` | Reusable — sin ratatui |
| Error types | `core_tui/session/error.rs` | Reusable — tipos de error puros |
| Performance cache | `core_tui/session/performance.rs` | Reusable — LRU cache thread-safe |
| Fuzzy search | `ui/search.rs` | Reusable — nucleo-matcher |
| FileColorizer | `ui/file_colorizer.rs` | Reusable — anstyle, sin ratatui |
| Syntax highlight | `ui/syntax_highlight.rs` | Reusable — syntect + anstyle, sin ratatui |
| Markdown parsing | `ui/markdown/` (parsing, tables, code_blocks, links) | Reusable — pulldown-cmark, sin ratatui |
| Theme | `ui/theme.rs` | Reusable — fachada sobre vtcode_theme |
| Diff utils | `utils/diff.rs` | Reusable — anstyle, sin ratatui |
| ANSI parser | `utils/ansi_parser.rs` | Reusable — sin ratatui |
| TerminalCapabilities | `core_tui/session/terminal_capabilities.rs` | Reusable — sin ratatui |
| ContentPart | `core_tui/types/content.rs` | Extraído via input.rs |
| OverlayRequest | `core_tui/types/overlay.rs` | No extraído |
| Selection types | `core_tui/types/selection.rs` | No extraído |
| Diff types | `core_tui/app/types/diff.rs` | Parcialmente en ui-core |
| App overlay types | `core_tui/app/types/overlay.rs` | No extraído |
| Plan types | `core_tui/app/types/plan.rs` | No extraído |
| SlashCommandItem | `core_tui/app/types/slash.rs` | Ya via commons |

#### TUI-RENDER-ONLY — Excluido del workbench

| Módulo | Razón |
|--------|-------|
| `core_tui/widgets/` (todos) | Widgets Ratatui |
| `core_tui/runner/` (todos) | Event loop, terminal setup |
| `core_tui/session.rs` | Monolito con ratatui::Frame |
| `core_tui/session/impl_*.rs` (8 archivos) | use super::* → Session → ratatui |
| `core_tui/app/session/mod.rs` | AppSession con ratatui |
| `core_tui/app/session/impl_*.rs` (2 archivos) | use super::* → AppSession → ratatui |
| `core_tui/app/session/render/` | Render de overlays con ratatui |
| `core_tui/app/session/palette.rs` | Key handling con ratatui::crossterm::event |
| `core_tui/app/session/history_picker.rs` | Key handling con ratatui::crossterm::event |
| `core_tui/app/session/slash.rs` | Slash overlay con ratatui |
| `core_tui/app/session/local_agents.rs` | Local agents con ratatui::crossterm::event |
| `core_tui/app/session/diff_preview.rs` | Diff preview con ratatui |
| `core_tui/app/session/transcript_review.rs` | Transcript review con ratatui |
| `core_tui/app/session/layout.rs` | Layout con ratatui::layout |
| `core_tui/app/session/transient.rs` | Depende de AppSession |
| `core_tui/app/session/events.rs` | ratatui::crossterm::event::KeyModifiers |
| `core_tui/types/protocol.rs` | Protocol-safe solo para hosts vía adapter; no para renderers |
| `core_tui/app/types/protocol.rs` | Protocol-safe solo para hosts vía adapter; no para renderers |
| `core_tui/session/message_renderer.rs` | ratatui::text::Span |
| `core_tui/session/message.rs` | ratatui::text::Line |
| `core_tui/session/vim/` (todos) | Vim keybindings + vtcode_vim |
| `core_tui/session/header.rs`, `input.rs`, `inline_list.rs`, `list_panel.rs` | Widgets ratatui |
| `core_tui/session/navigation.rs` | ratatui::widgets::Clear |
| `core_tui/session/mouse_selection.rs` | ratatui::buffer + crossterm::clipboard |
| `core_tui/session/transcript_links.rs` | ratatui types |
| `core_tui/session/reflow/`, `render/`, `modal/` | Ratatui widgets |
| `core_tui/alternate_screen.rs` | crossterm terminal ops |
| `core_tui/style.rs`, `language_badge.rs`, `log.rs` | Ratatui style/log |
| `core_tui/theme_parser.rs` | Tema → ratatui |
| `ui/interactive_list/`, `ui/tui/` | Ratatui + crossterm |
| `config/` (archivos con KeyboardEnhancementFlags) | crossterm event |

#### BORDERLINE — Lógica mayormente pura con coupling menor

| Módulo | Coupling | Estrategia |
|--------|----------|-----------|
| `core_tui/types/protocol.rs` | Los enums son puros pero InlineHandle/InlineSession usan mpsc + AppearanceConfig | NO se mueve. Bridge pattern: RuntimeBridgeTui traduce. |
| `core_tui/app/types/protocol.rs` | Igual que arriba | Bridge pattern |
| `core_tui/session/input_manager.rs` | Campo MouseSelectionState (usa crossterm::clipboard) | La lógica de text/cursor/historia es reusable. MouseSelectionState se reemplaza con trait o se elimina en ui-core. |
| `core_tui/session/config.rs` | AppearanceConfig tiene campos TUI-specific | Extraer SessionConfig/KeyBindingConfig/BehaviorConfig puros. AppearanceConfig se queda en TUI. |

#### Dependencias Cargo de vtcode-tui

| Dependencia | Categoría |
|-------------|----------|
| ratatui, crossterm, vtcode-vim | **TUI-ONLY** |
| vtcode-commons, vtcode-config, vtcode-theme, vtcode-terminal-detection | **REUSABLE** |
| nucleo-matcher, hashbrown, serde, tokio (mpsc), anstyle, unicode-segmentation, pulldown-cmark, syntect, regex, chrono, uuid, tracing, anyhow | **REUSABLE** |

#### Protocolo InlineCommand/InlineEvent

El protocolo vive en `core_tui/types/protocol.rs` y `core_tui/app/types/protocol.rs`.
**NO se mueve a vtcode-commons.** El bridge `RuntimeBridgeTui` traduce entre
InlineCommand/InlineEvent y UiAction/UiEffect/RuntimeEvent. Razones:
- `InlineCommand::SetAppearance` usa `AppearanceConfig` (TUI-specific)
- `InlineHandle` tiene 40+ métodos sobre canales `tokio::sync::mpsc`
- Mover rompería upstream sin beneficio
- El host web puede reutilizarlo como seam estable, pero debe encapsularlo en
  un adapter y no filtrar `Inline*` hacia `ui-core` ni hacia Leptos.

#### Crate dependencies — reglas estrictas

```
vtcode-core                ← no importa nada de renderer
vtcode-commons             ← no importa nada de renderer
vtcode-theme               ← no importa ratatui/crossterm (usa anstyle)
vtcode-tui                 ← importa vtcode-core, vtcode-commons, vtcode-theme
vtcode-workbench-ui-core   ← importa vtcode-commons, vtcode-theme (NO vtcode-core, NO vtcode-tui)
vtcode-workbench-leptos    ← importa vtcode-workbench-ui-core, vtcode-commons, vtcode-theme
vtcode-workbench-desktop   ← importa vtcode-workbench-ui-core, vtcode-commons, vtcode-theme
vtcode-web-server          ← importa vtcode-workbench-ui-core, vtcode-core, vtcode-commons, vtcode-theme, subset protocolario de vtcode-tui
```
## Command Output

Protect context usage. **Any command with unknown or potentially large output must be byte-capped.**

Default pattern:

```bash
COMMAND 2>&1 | head -c 4000
```

<!-- codemod-skill-discovery:begin -->

## Codemod Skill Discovery

This section is managed by `codemod` CLI.

- Core skill: `.agents/skills/codemod/SKILL.md`
- Package skills: `.agents/skills/<package-skill>/SKILL.md`
- Codemod MCP: use it for JSSG authoring guidance, CLI/workflow guidance, import-helper guidance, and semantic-analysis-aware codemod work.
- List installed Codemod skills: `npx codemod ai list --harness codex --format json`

<!-- codemod-skill-discovery:end -->
