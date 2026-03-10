# Architecture

## System Overview

```
┌─────────────────────────────────────────────────────────────────────────┐
│  React Frontend (Vite + TypeScript + Chakra UI)                         │
│                                                                         │
│  ┌─────────────────┐  ┌──────────────────┐  ┌───────────────────────┐  │
│  │  ControlPanel   │  │   MeterGrid      │  │    HexTerminal        │  │
│  │  (invoke cmds)  │  │  (display state) │  │  (scrolling log)      │  │
│  └────────┬────────┘  └──────────────────┘  └───────────────────────┘  │
│           │                 ▲                          ▲                │
│           │          useTauriEvents hook               │                │
│           │          (listen + useReducer)             │                │
└───────────┼─────────────────┼──────────────────────────┼───────────────┘
            │   invoke()      │  events (listen)         │
            ▼                 │                          │
┌─────────────────────────────────────────────────────────────────────────┐
│  Tauri IPC Bridge (Rust)                                                │
│                                                                         │
│  Commands: start_polling, stop_polling, send_long_poll,                 │
│            change_sas_address, set_worker_mode, get_egm_state           │
│                                                                         │
│  Events: egm://poll-cycle, egm://exception, egm://meter-update,         │
│          egm://status-change, egm://serial-timeout                      │
└───────────┬─────────────────────────────────────────────────────────────┘
            │  mpsc::SyncSender<WorkerCommand>
            ▼
┌─────────────────────────────────────────────────────────────────────────┐
│  Worker Thread (std::thread, 40 ms loop)                                │
│                                                                         │
│  ┌──────────────────────────┐    ┌──────────────────────────────────┐  │
│  │  mock_egm::tick()        │    │  Phase 4: serialport I/O         │  │
│  │  (random exceptions,     │    │  (Mark/Space parity switching)   │  │
│  │   simulated meters)      │    │  (gated by live-serial feature)  │  │
│  └──────────────────────────┘    └──────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────────────┘
            │  app_handle.emit()
            └──────────► Frontend events
```

---

## Thread Model

### Why `std::thread` instead of a Tokio task?

The SAS protocol mandates a strict 40 ms inter-poll interval. A Tokio task using `tokio::time::sleep` is subject to the runtime's executor scheduling, which can introduce jitter under load — particularly on a desktop OS without real-time guarantees.

By spawning a **dedicated OS thread** (`std::thread::spawn`) and using `std::thread::sleep(Duration::from_millis(40))`, the polling loop runs with minimal interference from async executor scheduling.

Tauri commands can still be `async` (they run on Tokio) while the worker thread is synchronous. The two communicate via an `mpsc::SyncSender<WorkerCommand>` channel which is `Send + 'static`.

### Thread lifecycle

1. `start_polling` command spawns the thread and stores the `SyncSender` in `AppState::worker_tx`.
2. The thread loops until it receives `WorkerCommand::Stop` or the channel is closed.
3. `stop_polling` command sends `WorkerCommand::Stop` and clears `worker_tx`.
4. The thread exits naturally — no `unsafe` or forced termination.

---

## State Ownership

### `AppState` (Tauri-managed)

```rust
pub struct AppState {
    pub egm:       Mutex<EgmState>,
    pub worker_tx: Mutex<Option<SyncSender<WorkerCommand>>>,
}
```

- Registered once in `main.rs` via `.manage(AppState::new())`.
- All Tauri commands receive it as `state: State<'_, AppState>`.
- `Mutex` ensures commands from multiple concurrent invocations don't race.

### `EgmState` (authoritative copy in Rust)

The Rust backend owns the authoritative EGM state. The React frontend maintains a **mirror** that is updated by:

1. The initial `get_egm_state` command on app load.
2. Subsequent `egm://exception`, `egm://meter-update`, and `egm://status-change` events.

The frontend does **not** send state back to Rust; all mutations go through named commands.

---

## IPC Bridge Reference

### Commands (Frontend → Backend)

| Command | Parameters | Returns | Description |
|---------|-----------|---------|-------------|
| `start_polling` | — | `Result<(), String>` | Spawn worker, begin 40 ms loop |
| `stop_polling` | — | `Result<(), String>` | Send Stop to worker |
| `send_long_poll` | `poll_id: u8` | `Result<(), String>` | Queue a SAS long poll |
| `change_sas_address` | `addr: u8` | `Result<(), String>` | Update address (0–127) |
| `set_worker_mode` | `mode: String` | `Result<(), String>` | Switch Mock ↔ Live (requires stopped) |
| `get_egm_state` | — | `Result<EgmState, String>` | Snapshot for initial hydration |

### Events (Backend → Frontend)

| Event | Payload type | Frequency | Description |
|-------|-------------|-----------|-------------|
| `egm://poll-cycle` | `PollCyclePayload` | Every 40 ms | Raw TX/RX bytes for HexTerminal |
| `egm://exception` | `ExceptionPayload` | On non-ACK | Named SAS exception |
| `egm://meter-update` | `MeterUpdatePayload` | ~Every 1 s | Changed meter values |
| `egm://status-change` | `StatusChangePayload` | On start/stop/error | Worker lifecycle |
| `egm://serial-timeout` | `{ message: string }` | On timeout | No EGM response (Phase 4) |

The `egm://` prefix is a naming convention to avoid collision with Tauri's internal event namespace.

---

## Mock Mode Architecture

The `mock` Cargo feature (default) enables hardware-free development:

```toml
[features]
default      = ["mock"]
mock         = []
live-serial  = ["dep:serialport"]
```

- `serialport` is an **optional dependency** that is only compiled with `--features live-serial`.
- `mock_egm::tick()` produces random exceptions from a weighted pool and increments simulated meters every 25 ticks (~1 second).
- The function has **no I/O side-effects** and is testable with `cargo test`.
- The `WorkerMode::Live` branch in `serial_worker.rs` is a stub that emits a timeout event.

---

## Frontend Data Flow

```
useTauriEvents()
  ├── listen("egm://poll-cycle")   → dispatchLog (TX + RX rows)
  ├── listen("egm://exception")    → dispatchLog + dispatchEgm (lastException)
  ├── listen("egm://meter-update") → dispatchEgm (coinIn/Out/jackpot)
  ├── listen("egm://status-change")→ dispatchEgm (isPolling) + dispatchLog (INFO)
  └── listen("egm://serial-timeout")→ dispatchLog (ERR)

App.tsx
  ├── { egmState, setEgmState } → ControlPanel (reads + mutates via invoke)
  ├── { egmState }              → MeterGrid   (read-only display)
  └── { logEntries, clearLog } → HexTerminal (read-only + clear action)
```

No global state library (Redux, Zustand, etc.) is used. The state is small enough to live in `useReducer` inside `useTauriEvents` and flow down as props.

---

## Key Decisions & Rationale

| Decision | Rationale |
|----------|-----------|
| `std::thread` for worker, not Tokio task | Avoids async scheduler jitter; 40 ms timing must be reliable |
| `mpsc::SyncSender` (bounded) | Prevents unbounded command queue growth if the frontend fires commands faster than the worker processes them |
| `serialport` as optional Cargo feature | Allows POC builds on machines without serial drivers; no `build.rs` native linking overhead in dev |
| Single `useTauriEvents` hook | Keeps all Tauri imports in one file; simplifies future testing by mocking one module |
| `egm://` event namespace | Avoids collisions with Tauri's own `tauri://` and `window://` event prefixes |
| Chakra UI v3 | Current major version; `defaultSystem` removes the need for custom theme boilerplate |
| 500-entry HexTerminal cap | Prevents unbounded DOM growth at 25 rows/second (~20 seconds of visible history) |
