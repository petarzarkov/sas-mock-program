# SAS Protocol Reference

> **Target version:** SAS 5.02 (compatible with most IGT EGMs manufactured 1994–2010)
> **Baud rate:** 19.2 Kbaud (19,200 bps)
> **Framing:** 8 data bits, No parity (with 9th-bit wakeup workaround — see below), 1 stop bit

---

## 1. Overview

**SAS (Slot Accounting System)** is a serial communication protocol developed by IGT for connecting Electronic Gaming Machines (EGMs) to a host system. It operates over RS-232 at 19,200 bps and uses a master/slave model where:

- **Host (Master):** The SAS test program; initiates all communication.
- **EGM (Slave):** Responds only when addressed.

Key characteristics:
- **Polling-based:** The host sends a General Poll every ~40 ms.
- **Addressed:** Each EGM has a 1-byte address (0x01–0x7F; 0x00 = broadcast).
- **9-bit framing:** The 9th bit (mark/space) differentiates address bytes from data bytes.

---

## 2. 9-Bit Wakeup Mechanism

Standard RS-232 UARTs use 8-bit framing. SAS requires a 9th "wakeup" bit on the address byte to wake up all EGMs simultaneously. IGT's workaround:

| Byte type | Parity setting | Effective 9th bit |
|-----------|---------------|-------------------|
| Address byte | **Mark** (parity bit always = 1) | 1 → EGM wakes up |
| Data bytes | **Space** (parity bit always = 0) | 0 → normal data |

### Timing constraint
The switch from Mark to Space parity **must occur within ~5 ms** of the address byte being sent. On Linux, this means:

```rust
port.set_parity(Parity::Mark)?;
port.write_all(&[address])?;
// Switch parity immediately — no sleep here!
port.set_parity(Parity::Space)?;
port.write_all(&data_bytes)?;
```

> ⚠️ Not all USB-to-RS-232 adapters support Mark/Space parity. Verify with your adapter's datasheet before Phase 4.

---

## 3. General Poll Cycle

A General Poll wakes the addressed EGM and asks if it has any pending exceptions.

### Frame format

```
Host → EGM:  [ADDR]
             └── 1 byte, Mark parity (wakeup bit)

EGM → Host:  [EXCEPTION_BYTE]
             └── 1 byte, Space parity
                 0x01 = ACK (no exception)
                 0x11–0xFF = named exception code
```

### Timing

```
T=0ms    Host sends [ADDR] with Mark parity
T≈0ms    Host immediately switches to Space parity
T≈1ms    EGM receives address, wakes up
T≈2ms    EGM responds with exception byte
T=40ms   Next poll cycle begins
```

The 40 ms cycle gives ~38 ms of idle time between polls. SAS allows the host to send Long Polls within this window.

---

## 4. Exception Codes Reference

| Hex | Name | Description |
|-----|------|-------------|
| 0x00 | No Activity | EGM has nothing to report |
| 0x01 | Slave ACK | General acknowledgement (most common) |
| 0x10 | General Tilt | EGM has encountered an unspecified tilt condition |
| 0x11 | EGM Door Opened | Main door has been opened |
| 0x12 | EGM Door Closed | Main door has been closed |
| 0x17 | Drop Door Opened | Drop bucket door opened |
| 0x18 | Drop Door Closed | Drop bucket door closed |
| 0x19 | Card Cage Opened | Logic card cage opened |
| 0x1A | Card Cage Closed | Logic card cage closed |
| 0x45 | Power Reset | EGM has been power-cycled |
| 0x51 | Coin/Credit Wagered | A coin or credit bet was placed |
| 0x52 | Coin/Credit Won | Credits were won |
| 0x53 | Handpay Pending | A jackpot handpay is waiting for attendant |
| 0x54 | Handpay Reset | Handpay has been paid and reset |
| 0x61 | RAM Error Detected | Non-volatile RAM checksum failure |
| 0x67 | Bill Accepted | Currency bill accepted by validator |
| 0x68 | Bill Rejected | Currency bill rejected by validator |
| 0x81 | Reel N Tilted | A specific reel has tilted |
| 0x83 | Reels Stopped | All reels have stopped spinning |

> See the full SAS 5.02 specification for the complete 0x00–0xFF table.

### Implementation status in `sas_protocol.rs`

All exceptions above are implemented in the `SasException` enum. Unrecognised bytes fall through to `SasException::Unknown(u8)`.

---

## 5. Long Poll Format

Long Polls allow the host to request detailed information (meters, game configuration, etc.) from the EGM.

### Request frame

```
[ADDR][POLL_ID][DATA...][CRC_LO][CRC_HI]
  │      │       │         │       │
  │      │       │         └───────┴── SAS CRC-16, little-endian
  │      │       └─────────────────── Optional parameter bytes (poll-dependent)
  │      └─────────────────────────── Long poll command byte
  └────────────────────────────────── EGM address, Space parity
```

### Response frame

```
[ADDR][POLL_ID][DATA...][CRC_LO][CRC_HI]
```

The EGM echoes the address and poll ID, followed by the response data, followed by its own CRC.

### Common long poll IDs

| Poll ID | Name | Description |
|---------|------|-------------|
| 0x1E | Send ROM Signature | Request game ROM checksum |
| 0x1F | Send Meters | Coin In, Coin Out, Jackpot, Games Played |
| 0x2F | Send Bill Meters | Bill-by-denomination accounting |
| 0x56 | Send Total Games Played | Total lifetime game count |
| 0x57 | Send Games Won | Total games where credits were won |
| 0x6F | Send Current Credits | Current credit meter value |

---

## 6. CRC-16 Algorithm

SAS uses a non-standard CRC-16 variant. Do **not** use standard CRC-16/BUYPASS or CRC-16/CCITT.

### Parameters

| Parameter | Value |
|-----------|-------|
| Width | 16 bits |
| Polynomial | `0x8005` |
| Initial value | `0x0000` |
| Input reflection | No |
| Output reflection | No |
| Final XOR | `0x0000` |

### Implementation

```rust
use crc::{Crc, Algorithm};

const SAS_CRC16: Crc<u16> = Crc::<u16>::new(&Algorithm {
    width: 16,
    poly: 0x8005,
    init: 0x0000,
    refin: false,
    refout: false,
    xorout: 0x0000,
    check: 0xFEE8,
    residue: 0x0000,
});

pub fn crc16_sas(data: &[u8]) -> u16 {
    SAS_CRC16.checksum(data)
}
```

### Test vector

For the frame `[0x01, 0x1F]` (address 1, poll "Send Meters"):
- The CRC is appended as two bytes, **low byte first** (little-endian).
- The exact CRC value should be verified against a known SAS implementation or the spec document.

To verify in your code:
```rust
let frame = vec![0x01u8, 0x1F];
let crc = crc16_sas(&frame);
println!("CRC: 0x{:04X}  LO=0x{:02X}  HI=0x{:02X}", crc, crc & 0xFF, crc >> 8);
```

---

## 7. Known Timing Constraints

| Constraint | Value | Notes |
|-----------|-------|-------|
| General poll interval | 40 ms | Can be reduced to ~10 ms for some EGM types |
| Address-to-data gap | < 5 ms | Time between Mark and Space parity byte |
| Inter-byte gap in long poll | < 5 ms | EGM resets state if gap too large |
| EGM response timeout | 100 ms | Host should re-poll after this window |
| Wakeup hold time | ~1 ms | EGM needs time to process address byte |

> Timing values are approximate. Consult the specific EGM model's SAS implementation guide for exact values.

---

## 8. References

- **IGT SAS Protocol Specification v5.02** — Primary reference (contact IGT or locate via industry sources)
- **IGT SAS Protocol Specification v6.02** — Adds AFT (Accounting File Transfer) and bonusing
- [crc crate documentation](https://docs.rs/crc) — Rust CRC library used in this implementation
- [serialport crate documentation](https://docs.rs/serialport) — Rust serial port library (Phase 4)
- `src-tauri/src/sas_protocol.rs` — This project's implementation
- `src-tauri/src/mock_egm.rs` — Mock EGM exception simulator
