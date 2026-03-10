# Next Steps

## Immediate — Verify the Scaffold Builds

Before writing more features, confirm the full build chain works end-to-end.

1. **Install dependencies**
   ```bash
   bun install
   ```

2. **Check TypeScript types**
   ```bash
   bun run typecheck
   ```

3. **Run Rust unit tests**
   ```bash
   cd src-tauri && cargo test
   ```

4. **Launch the dev app**
   ```bash
   bun run tauri dev
   ```
   Expected: A Tauri window opens. Clicking "Start Polling" should flood the HexTerminal with `TX: 01` / `RX: 01` (SlaveACK) rows and occasionally show exception names. The MeterGrid counters should increment every ~1 second.

5. **Add Tauri icons** (required for `tauri build`, not `tauri dev`)
   ```bash
   # Requires a source PNG at 1024x1024 (or any square size)
   bunx tauri icon path/to/icon.png
   ```

---

## Phase 2 — Polish & Complete

| Task | Priority |
|------|----------|
| Display `egm://status-change` as a toast / banner in the UI | Medium |
| Show per-exception frequency counter in MeterGrid | Low |
| Make the mock exception weights configurable via UI slider | Low |
| Add a "Turbo" mode (reduce poll interval to 10 ms for stress testing) | Low |

---

## Phase 3 — Complete SAS Protocol Layer

| Task | Notes |
|------|-------|
| Expand `SasException` to cover the full 0x00–0xFF range | `sas_protocol.rs` |
| Implement full long poll frame builder | `ADDR` + `POLL_ID` + `DATA` + `CRC_LO` + `CRC_HI` |
| Implement long poll response parser | Validate CRC, extract meter fields |
| Wire `WorkerCommand::SendLongPoll` to use the frame builder | `serial_worker.rs` |
| Verify CRC against real SAS test vectors from the spec | `sas_protocol.rs` tests |
| Display long poll response data in a dedicated UI panel | New `LongPollPanel` component |

---

## Phase 4 — Live Serial Prerequisites

Phase 4 should only start when:
- Phase 3 is fully complete and tested.
- A physical EGM is available for testing.
- A USB-to-RS-232 adapter that supports Mark/Space parity (not all do) is on hand.

| Task | Notes |
|------|-------|
| Enable `live-serial` Cargo feature | Add to `Cargo.toml` default or pass `--features live-serial` |
| Enumerate COM ports | Use `serialport::available_ports()`, surface in `ControlPanel` |
| Open port at 19.2 Kbaud, 8N1 | `serialport::new(port, 19200).data_bits(DataBits::Eight)...` |
| Implement Mark parity before address byte | `port.set_parity(Parity::Mark)?` |
| Implement Space parity before data bytes | `port.set_parity(Parity::Space)?` |
| Enforce < 5 ms gap between address and data bytes | Measure with oscilloscope or logic analyser |
| Implement read-with-timeout | `port.set_timeout(Duration::from_millis(100))?` |
| Replace `WorkerMode::Live` stub | Wire all of the above into `serial_worker.rs` |

---

## UI Polish (Non-blocking)

These can be worked on at any time and do not block any phase:

- Dark / light mode toggle (Chakra `useColorModeValue` or CSS override)
- Export HexTerminal log to `.txt` file via Tauri FS API
- Persist user settings (SAS address, mode) across sessions via Tauri store plugin
- Add keyboard shortcut: `Space` = toggle polling
- Replace placeholder Tauri icon with a custom slot-machine or chip icon

---

## Explicitly Out of Scope for POC

The following will **not** be implemented during the POC phase:

- Installer packaging (`.msi`, `.dmg`, `.AppImage`)
- Auto-update mechanism
- Multi-EGM support (multiple simultaneous serial connections)
- AFT (Accounting File Transfer) / SAS 6.x bonus features
- EGM configuration persistence on the EGM side
- Network/IP transport (SAS is RS-232 only in this implementation)
- CI/CD pipeline or automated end-to-end tests
