use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::sas_protocol::SasException;

/// Weighted pool of exceptions the mock EGM can randomly generate.
const MOCK_EXCEPTIONS: &[(SasException, u32)] = &[
    (SasException::SlaveAck,          60), // Most common: simple ACK
    (SasException::CoinCreditWagered,  8),
    (SasException::CoinCreditWon,      5),
    (SasException::ReelsStopped,       5),
    (SasException::EgmDoorOpened,      3),
    (SasException::EgmDoorClosed,      3),
    (SasException::DropDoorOpened,     2),
    (SasException::BillAccepted,       4),
    (SasException::HandpayIsPending,   2),
    (SasException::GeneralTilt,        1),
    (SasException::PowerReset,         1),
];

/// Mutable internal state of the simulated EGM.
/// Not exposed over IPC; the authoritative frontend state lives in `AppState::egm`.
pub struct MockEgmState {
    /// Number of poll cycles processed.
    pub tick_count: u64,
    /// Simulated credit meters (raw credit units, not formatted).
    pub coin_in: u64,
    pub coin_out: u64,
    pub jackpot_total: u64,
}

impl Default for MockEgmState {
    fn default() -> Self {
        Self {
            tick_count: 0,
            coin_in: 0,
            coin_out: 0,
            jackpot_total: 0,
        }
    }
}

/// Result of one mock poll cycle.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MockEgmResponse {
    pub exception: u8,
    pub description: &'static str,
    /// Simulated bytes the host sent to the EGM.
    pub tx_bytes: Vec<u8>,
    /// Simulated bytes the EGM returned.
    pub rx_bytes: Vec<u8>,
    /// Set when meters changed this tick.
    pub meter_delta: Option<MeterDelta>,
}

/// Incremental meter changes for this tick.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeterDelta {
    pub coin_in: u64,
    pub coin_out: u64,
    pub jackpot_total: u64,
}

/// Simulate one 40 ms EGM poll cycle.
///
/// This function is deterministic given the RNG state and has no I/O side-effects,
/// making it straightforwardly unit-testable.
pub fn tick(state: &mut MockEgmState, address: u8) -> MockEgmResponse {
    state.tick_count += 1;
    let mut rng = rand::rng();

    // Pick a weighted random exception.
    let exception = weighted_pick(&mut rng);
    let ex_byte = exception.as_byte();

    // Simulate TX (what the host sends): just the address byte in a General Poll.
    let tx_bytes = vec![address];
    // Simulate RX (what the EGM returns): the exception byte.
    let rx_bytes = vec![ex_byte];

    // Occasionally update simulated meters (every ~25 ticks ≈ 1 second).
    let meter_delta = if state.tick_count % 25 == 0 {
        let d_in: u64 = rng.random_range(0..=5);
        let d_out: u64 = rng.random_range(0..=3);
        let d_jp: u64 = if rng.random_range(0u32..100) < 2 { 1 } else { 0 }; // 2% chance

        state.coin_in        += d_in;
        state.coin_out       += d_out;
        state.jackpot_total  += d_jp;

        Some(MeterDelta {
            coin_in: state.coin_in,
            coin_out: state.coin_out,
            jackpot_total: state.jackpot_total,
        })
    } else {
        None
    };

    MockEgmResponse {
        exception: ex_byte,
        description: exception.description(),
        tx_bytes,
        rx_bytes,
        meter_delta,
    }
}

/// Pick a random exception from the weighted pool.
fn weighted_pick(rng: &mut impl Rng) -> SasException {
    let total: u32 = MOCK_EXCEPTIONS.iter().map(|(_, w)| w).sum();
    let mut roll: u32 = rng.random_range(0..total);
    for &(ref ex, weight) in MOCK_EXCEPTIONS {
        if roll < weight {
            return *ex;
        }
        roll -= weight;
    }
    SasException::SlaveAck
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tick_returns_valid_response() {
        let mut state = MockEgmState::default();
        let response = tick(&mut state, 0x01);
        assert!(!response.tx_bytes.is_empty());
        assert!(!response.rx_bytes.is_empty());
        assert_eq!(state.tick_count, 1);
    }

    #[test]
    fn test_meter_delta_at_25_ticks() {
        let mut state = MockEgmState::default();
        for i in 0..25 {
            let r = tick(&mut state, 0x01);
            if i == 24 {
                // 25th tick — should have a meter delta
                assert!(r.meter_delta.is_some(), "expected meter delta at tick 25");
            }
        }
    }
}
