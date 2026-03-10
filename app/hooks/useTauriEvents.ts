import { useEffect, useReducer, useRef } from "react";
import { listen } from "@tauri-apps/api/event";

import {
  EgmState,
  ExceptionPayload,
  formatHex,
  HexLogEntry,
  MeterUpdatePayload,
  PollCyclePayload,
  SerialTimeoutPayload,
  StatusChangePayload,
} from "@/types/sas";

// ---------------------------------------------------------------------------
// Log reducer
// ---------------------------------------------------------------------------

const MAX_LOG_ENTRIES = 500;

type LogAction =
  | { type: "append"; entry: Omit<HexLogEntry, "id" | "timestamp"> }
  | { type: "clear" };

let logCounter = 0;

function logReducer(state: HexLogEntry[], action: LogAction): HexLogEntry[] {
  switch (action.type) {
    case "append": {
      const entry: HexLogEntry = {
        ...action.entry,
        id: ++logCounter,
        timestamp: Date.now(),
      };
      const next = [...state, entry];
      return next.length > MAX_LOG_ENTRIES ? next.slice(-MAX_LOG_ENTRIES) : next;
    }
    case "clear":
      return [];
    default:
      return state;
  }
}

// ---------------------------------------------------------------------------
// EGM state reducer
// ---------------------------------------------------------------------------

type EgmAction =
  | { type: "set"; state: EgmState }
  | { type: "meter_update"; payload: MeterUpdatePayload }
  | { type: "exception"; payload: ExceptionPayload }
  | { type: "status"; payload: StatusChangePayload };

function egmReducer(state: EgmState, action: EgmAction): EgmState {
  switch (action.type) {
    case "set":
      return action.state;
    case "meter_update":
      return {
        ...state,
        coinIn: action.payload.coinIn,
        coinOut: action.payload.coinOut,
        jackpotTotal: action.payload.jackpotTotal,
      };
    case "exception":
      return {
        ...state,
        lastException: action.payload.exception,
        lastExceptionDesc: action.payload.description,
      };
    case "status":
      return {
        ...state,
        isPolling: action.payload.status === "polling",
      };
    default:
      return state;
  }
}

// ---------------------------------------------------------------------------
// Default EGM state (matches Rust Default impl)
// ---------------------------------------------------------------------------

const DEFAULT_EGM_STATE: EgmState = {
  address: 1,
  isPolling: false,
  mode: "Mock",
  coinIn: 0,
  coinOut: 0,
  jackpotTotal: 0,
  lastException: null,
  lastExceptionDesc: null,
  portName: null,
};

// ---------------------------------------------------------------------------
// Hook
// ---------------------------------------------------------------------------

export interface TauriEventState {
  logEntries: HexLogEntry[];
  egmState: EgmState;
  isConnected: boolean;
  clearLog: () => void;
  setEgmState: (s: EgmState) => void;
}

/**
 * Central hook that subscribes to all `egm://` Tauri events.
 *
 * Returns reactive state for the HexTerminal and MeterGrid components.
 * All Tauri `listen()` calls are cleaned up on unmount.
 */
export function useTauriEvents(): TauriEventState {
  const [logEntries, dispatchLog] = useReducer(logReducer, []);
  const [egmState, dispatchEgm] = useReducer(egmReducer, DEFAULT_EGM_STATE);
  const isConnected = egmState.isPolling;

  // Store unlisten callbacks so we can clean them up.
  const unlisteners = useRef<Array<() => void>>([]);

  useEffect(() => {
    const setup = async () => {
      // egm://poll-cycle — raw hex bytes every 40 ms.
      const ul1 = await listen<PollCyclePayload>("egm://poll-cycle", (event) => {
        const p = event.payload;
        dispatchLog({ type: "append", entry: { direction: "TX", bytes: formatHex(p.txBytes), label: "Poll" } });
        dispatchLog({ type: "append", entry: { direction: "RX", bytes: formatHex(p.rxBytes), label: "Response" } });
      });

      // egm://exception — named SAS exception.
      const ul2 = await listen<ExceptionPayload>("egm://exception", (event) => {
        const p = event.payload;
        dispatchEgm({ type: "exception", payload: p });
        dispatchLog({
          type: "append",
          entry: {
            direction: "RX",
            bytes: `0x${p.exception.toString(16).padStart(2, "0").toUpperCase()}`,
            label: p.description,
          },
        });
      });

      // egm://meter-update — meter values changed.
      const ul3 = await listen<MeterUpdatePayload>("egm://meter-update", (event) => {
        dispatchEgm({ type: "meter_update", payload: event.payload });
      });

      // egm://status-change — worker started/stopped/errored.
      const ul4 = await listen<StatusChangePayload>("egm://status-change", (event) => {
        const p = event.payload;
        dispatchEgm({ type: "status", payload: p });
        dispatchLog({
          type: "append",
          entry: { direction: "INFO", bytes: "", label: p.message },
        });
      });

      // egm://serial-timeout — no EGM response within timeout window.
      const ul5 = await listen<SerialTimeoutPayload>("egm://serial-timeout", (event) => {
        dispatchLog({
          type: "append",
          entry: { direction: "ERR", bytes: "", label: `Timeout: ${event.payload.message}` },
        });
      });

      unlisteners.current = [ul1, ul2, ul3, ul4, ul5];
    };

    setup().catch(console.error);

    return () => {
      unlisteners.current.forEach((ul) => ul());
      unlisteners.current = [];
    };
  }, []);

  const clearLog = () => dispatchLog({ type: "clear" });
  const setEgmState = (s: EgmState) => dispatchEgm({ type: "set", state: s });

  return { logEntries, egmState, isConnected, clearLog, setEgmState };
}
