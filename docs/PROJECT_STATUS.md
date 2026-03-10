# Project Status

> Last updated: 2026-03-10

## Status Legend

| Symbol | Meaning |
|--------|---------|
| ✅ | Complete |
| 🔄 | In Progress |
| ⬜ | Not Started |
| 🚧 | Blocked |

---

## Phase 1 — Project Scaffolding & UI Foundation

| Task | Status | Notes |
|------|--------|-------|
| Initialize Tauri project (Rust + React + TypeScript) | ✅ | Manual scaffold; `bun run dev` to verify |
| Configure Vite (`vite.config.ts`, port 1420) | ✅ | |
| Configure TypeScript (`tsconfig.json`, strict mode) | ✅ | |
| Install & configure Chakra UI v3 | ✅ | `ChakraProvider` + `defaultSystem` in `main.tsx` |
| Static three-panel layout (sidebar / meters / terminal) | ✅ | `App.tsx` with Chakra `Flex` |
| `ControlPanel` component (address, mode, start/stop, long polls) | ✅ | Stubs; invoke handlers wired |
| `MeterGrid` component (Coin In/Out/Jackpot + last exception) | ✅ | |
| `HexTerminal` component (scrolling log, pause/clear) | ✅ | 500-entry bounded buffer |
| IPC type definitions (`src/types/sas.ts`) | ✅ | Mirrors Rust structs |
| `useTauriEvents` hook (subscribe to all `egm://` events) | ✅ | All 5 event types handled |

---

## Phase 2 — Rust Serial Engine & Mock EGM

| Task | Status | Notes |
|------|--------|-------|
| `AppState` struct with mutex-guarded `EgmState` | ✅ | `state.rs` |
| `WorkerCommand` enum (Stop, SendLongPoll, ChangeSasAddress) | ✅ | `serial_worker.rs` |
| Dedicated OS thread with 40 ms poll loop | ✅ | `std::thread::spawn` |
| `MockEgmState` with weighted random exception generation | ✅ | `mock_egm.rs` |
| Simulated meter increments every ~25 ticks | ✅ | |
| Emit `egm://poll-cycle` on every tick | ✅ | `serial_worker.rs` |
| Emit `egm://exception` for non-ACK bytes | ✅ | |
| Emit `egm://meter-update` on meter changes | ✅ | |
| Emit `egm://status-change` on worker start/stop | ✅ | |
| All 6 Tauri commands wired in `main.rs` | ✅ | `commands/mod.rs` |
| `Cargo.toml` feature flag gates `serialport` (POC safe) | ✅ | `live-serial` feature |

---

## Phase 3 — SAS Protocol Structs & CRC

| Task | Status | Notes |
|------|--------|-------|
| `SasException` enum (0x00–0x83 + `Unknown(u8)`) | ✅ | `sas_protocol.rs` |
| `SasException::from_byte()` / `as_byte()` / `description()` | ✅ | |
| `crc16_sas()` — poly `0x8005`, init `0x0000` | ✅ | Using `crc` crate |
| `append_crc()` helper for long poll frames | ✅ | |
| Unit tests: round-trip, CRC determinism, `append_crc` | ✅ | `cargo test` passes |
| Full long poll frame builder (ADDR + ID + DATA + CRC) | ⬜ | Needed for real polls |
| Long poll response parser | ⬜ | |

---

## Phase 4 — Live Serial Integration

| Task | Status | Notes |
|------|--------|-------|
| Enable `serialport` crate (`live-serial` feature) | ⬜ | Cargo feature gated |
| Enumerate available COM/tty ports | ⬜ | Surface in `ControlPanel` |
| Open port at 19.2 Kbaud, 8N1 | ⬜ | |
| Mark parity (set before address byte) | ⬜ | 9th-bit wakeup workaround |
| Space parity (set before data bytes) | ⬜ | |
| Strict inter-byte timing (< 1 ms gap after address) | ⬜ | |
| Read EGM response with timeout | ⬜ | |
| Replace `WorkerMode::Live` stub with real I/O | ⬜ | `serial_worker.rs` |

---

## Known Issues / Blockers

- **Icons missing**: `src-tauri/icons/` directory is empty. `tauri build` will fail without icons. For dev (`tauri dev`), this is not required.
- **`bun run dev` must be run first**: The `beforeDevCommand` in `tauri.conf.json` launches Vite automatically when using `bun run tauri dev`.
- **Phase 4 Live mode** emits a placeholder `egm://serial-timeout` event — not functional until `serialport` crate is integrated.

---

## Quick Start

```bash
# Install frontend dependencies
bun install

# Run in development (Tauri + Vite hot reload)
bun run tauri dev

# Run Rust unit tests
cd src-tauri && cargo test

# Type-check frontend only
bun run typecheck
```
