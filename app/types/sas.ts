// ---------------------------------------------------------------------------
// Mirrors the Rust structs serialized over Tauri IPC.
// Keep in sync with src-tauri/src/state.rs and serial_worker.rs.
// ---------------------------------------------------------------------------

export type WorkerMode = "Mock" | "Live";

/** Snapshot of EGM state returned by the `get_egm_state` command. */
export interface EgmState {
  address: number;
  isPolling: boolean;
  mode: WorkerMode;
  coinIn: number;
  coinOut: number;
  jackpotTotal: number;
  lastException: number | null;
  lastExceptionDesc: string | null;
  portName: string | null;
}

/** An entry in the HexTerminal scrollback log. */
export interface HexLogEntry {
  /** Monotonic counter used as React key. */
  id: number;
  timestamp: number;
  direction: "TX" | "RX" | "INFO" | "ERR";
  /** Formatted hex string, e.g. "01 80 FF". */
  bytes: string;
  label: string;
}

// ---------------------------------------------------------------------------
// Event payloads emitted by the Rust backend (`egm://` namespace).
// Keep in sync with src-tauri/src/serial_worker.rs.
// ---------------------------------------------------------------------------

/** Payload for `egm://poll-cycle` */
export interface PollCyclePayload {
  txBytes: number[];
  rxBytes: number[];
}

/** Payload for `egm://exception` */
export interface ExceptionPayload {
  exception: number;
  description: string;
  txBytes: number[];
  rxBytes: number[];
}

/** Payload for `egm://meter-update` */
export interface MeterUpdatePayload {
  coinIn: number;
  coinOut: number;
  jackpotTotal: number;
}

/** Payload for `egm://status-change` */
export interface StatusChangePayload {
  status: "polling" | "stopped" | "error";
  message: string;
}

/** Payload for `egm://serial-timeout` */
export interface SerialTimeoutPayload {
  message: string;
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/** Format a byte array as a space-separated hex string. */
export function formatHex(bytes: number[]): string {
  return bytes.map((b) => b.toString(16).padStart(2, "0").toUpperCase()).join(" ");
}

/** Return a CSS color token for a log entry direction. */
export function directionColor(direction: HexLogEntry["direction"]): string {
  switch (direction) {
    case "TX":   return "cyan.300";
    case "RX":   return "green.300";
    case "ERR":  return "red.400";
    case "INFO": return "gray.400";
  }
}
