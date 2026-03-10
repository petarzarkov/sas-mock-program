# PROJECT BLUEPRINT: Modern SAS (Slot Accounting System) Test Program

**Project Goal:** Build a modern, cross-platform desktop application to replace the legacy IGT SAS Test Program. The app will communicate with Electronic Gaming Machines (EGMs) over a serial connection using the SAS protocol (19.2 Kbaud, 9-bit wakeup). 

**Core Tech Stack:**
* **Application Framework:** Tauri
* **Backend / Systems Logic:** Rust
* **Frontend / UI:** React (TypeScript) via Vite, styled with Chakra UI components.
* **Key Rust Crates:** `serialport` (for hardware I/O), `tokio` (for async channels), `crc` (for SAS CRC-16 calculation), `serde` / `serde_json` (for serialization).

---

### 1. Architecture & Separation of Concerns



**The Rust Backend (The Engine):**
Must operate completely independently of the UI thread to maintain the strict timing constraints of the SAS protocol.
* **Serial Worker Thread:** A dedicated OS thread (spawned via `std::thread` or Tokio task) responsible for the continuous 40ms polling loop. It handles the 9-bit protocol workaround by dynamically switching serial parity (Mark=1 for address bytes, Space=0 for data bytes).
* **The Parser:** Uses exhaustive Rust `enum` and `match` statements to safely decode incoming single-byte exceptions and multi-byte long poll responses from the EGM. 
* **State Manager:** Maintains the current known state of the EGM (meters, door statuses, error states).

**The Tauri IPC Bridge (The Middleware):**
* **Commands (Frontend -> Backend):** Uses `#[tauri::command]` functions to allow the UI to request actions (e.g., `start_polling()`, `send_long_poll(poll_id)`, `change_sas_address(addr)`).
* **Events (Backend -> Frontend):** The Rust backend uses Tauri's `Window::emit` to push real-time events to the frontend asynchronously (e.g., `egm-exception-received`, `meter-updated`, `serial-timeout`).

**The React Frontend (The Dashboard):**
A purely declarative UI that reacts to state emitted by the Rust backend, utilizing Chakra UI for rapid, accessible component design.
* **Command Terminal:** A live-scrolling log component (using Chakra's `Box` and `Text`) showing RX/TX hex bytes, color-coded based on event type.
* **Meter Grid:** Real-time updating Chakra `Card` or `Stat` components for accounting meters (Coin In, Coin Out, Jackpots).
* **Control Panel:** Modern Chakra `Switch`, `Select`, and `Button` components for General Polls, Long Polls, and COM port configuration.

---

### 2. Implementation Phases

**Phase 1: Project Scaffolding & UI Foundation**
* Initialize the Tauri project with React and TypeScript.
* Install and configure Chakra UI (`@chakra-ui/react`, `@emotion/react`, `@emotion/styled`, `framer-motion`).
* Build the static UI layout using Chakra's layout components (`Flex`, `Grid`): a sidebar for EGM controls, a main view for meters, and a bottom panel for the live hex terminal.

**Phase 2: Rust Serial Engine & Mocking**
* Create the dedicated Rust worker thread for serial communication.
* Implement a "Mock EGM" mode to simulate development without physical hardware. Create a loop that generates fake EGM ACKs (0x01) and random exceptions (e.g., 0x11, 0x81) every 40ms.
* Establish the cross-thread channels (`mpsc`) to send commands from Tauri commands to the serial worker thread and emit events to the frontend.

**Phase 3: SAS Protocol Structs & CRC**
* Define the core `SasException` enum containing standard SAS exceptions (0x01 to 0xFF).
* Implement the specific SAS CRC-16 algorithm (polynomial `0x8005`, initial value `0000`) for validating long poll responses.

**Phase 4: Live Serial Integration**
* Integrate the `serialport` crate logic to read and write to physical COM/tty ports.
* Implement the Mark/Space parity flipping logic to simulate the 9th wakeup bit for the EGM address byte, ensuring strict timing between the address byte and subsequent data bytes.