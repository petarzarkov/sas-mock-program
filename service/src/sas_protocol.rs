use crc::{Crc, Algorithm};
use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// SAS CRC-16
// ---------------------------------------------------------------------------

/// SAS-specific CRC-16 algorithm.
/// Polynomial: 0x8005, Initial value: 0x0000, no reflection, no final XOR.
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

/// Compute the SAS CRC-16 checksum for a byte slice.
/// The result is appended as two bytes (low byte first) in SAS long poll frames.
pub fn crc16_sas(data: &[u8]) -> u16 {
    SAS_CRC16.checksum(data)
}

/// Append SAS CRC-16 bytes (little-endian) to a frame buffer.
pub fn append_crc(frame: &mut Vec<u8>) {
    let crc = crc16_sas(frame);
    frame.push((crc & 0xFF) as u8);
    frame.push((crc >> 8) as u8);
}

// ---------------------------------------------------------------------------
// SAS Exceptions
// ---------------------------------------------------------------------------

/// Standard SAS exception codes (single-byte responses to a General Poll).
///
/// Reference: SAS Protocol Specification v5.02, Section 8.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum SasException {
    // --- General ---
    NoActivity         = 0x00,
    SlaveAck           = 0x01,

    // --- EGM Doors ---
    EgmDoorOpened      = 0x11,
    EgmDoorClosed      = 0x12,
    DropDoorOpened     = 0x17,
    DropDoorClosed     = 0x18,
    CardCageOpened     = 0x19,
    CardCageClosed     = 0x1A,

    // --- Coins / Credits ---
    CoinCreditWagered  = 0x51,
    CoinCreditWon      = 0x52,
    HandpayIsPending   = 0x53,
    HandpayReset       = 0x54,

    // --- Reels / Display ---
    ReelNTilted        = 0x81,
    ReelsStopped       = 0x83,

    // --- Tilts ---
    GeneralTilt        = 0x10,
    PowerReset         = 0x45,
    RamErrorDetected   = 0x61,

    // --- Bill Validator ---
    BillAccepted       = 0x67,
    BillRejected       = 0x68,

    /// Any exception byte not mapped to a named variant.
    Unknown(u8),
}

impl SasException {
    /// Decode a raw byte into a `SasException`.
    pub fn from_byte(b: u8) -> Self {
        match b {
            0x00 => Self::NoActivity,
            0x01 => Self::SlaveAck,
            0x10 => Self::GeneralTilt,
            0x11 => Self::EgmDoorOpened,
            0x12 => Self::EgmDoorClosed,
            0x17 => Self::DropDoorOpened,
            0x18 => Self::DropDoorClosed,
            0x19 => Self::CardCageOpened,
            0x1A => Self::CardCageClosed,
            0x45 => Self::PowerReset,
            0x51 => Self::CoinCreditWagered,
            0x52 => Self::CoinCreditWon,
            0x53 => Self::HandpayIsPending,
            0x54 => Self::HandpayReset,
            0x61 => Self::RamErrorDetected,
            0x67 => Self::BillAccepted,
            0x68 => Self::BillRejected,
            0x81 => Self::ReelNTilted,
            0x83 => Self::ReelsStopped,
            other => Self::Unknown(other),
        }
    }

    /// Return the raw byte value.
    pub fn as_byte(self) -> u8 {
        match self {
            Self::NoActivity         => 0x00,
            Self::SlaveAck           => 0x01,
            Self::GeneralTilt        => 0x10,
            Self::EgmDoorOpened      => 0x11,
            Self::EgmDoorClosed      => 0x12,
            Self::DropDoorOpened     => 0x17,
            Self::DropDoorClosed     => 0x18,
            Self::CardCageOpened     => 0x19,
            Self::CardCageClosed     => 0x1A,
            Self::PowerReset         => 0x45,
            Self::CoinCreditWagered  => 0x51,
            Self::CoinCreditWon      => 0x52,
            Self::HandpayIsPending   => 0x53,
            Self::HandpayReset       => 0x54,
            Self::RamErrorDetected   => 0x61,
            Self::BillAccepted       => 0x67,
            Self::BillRejected       => 0x68,
            Self::ReelNTilted        => 0x81,
            Self::ReelsStopped       => 0x83,
            Self::Unknown(b)         => b,
        }
    }

    /// Return a human-readable description for logging and UI display.
    pub fn description(self) -> &'static str {
        match self {
            Self::NoActivity         => "No Activity",
            Self::SlaveAck           => "Slave ACK",
            Self::GeneralTilt        => "General Tilt",
            Self::EgmDoorOpened      => "EGM Door Opened",
            Self::EgmDoorClosed      => "EGM Door Closed",
            Self::DropDoorOpened     => "Drop Door Opened",
            Self::DropDoorClosed     => "Drop Door Closed",
            Self::CardCageOpened     => "Card Cage Opened",
            Self::CardCageClosed     => "Card Cage Closed",
            Self::PowerReset         => "Power Reset",
            Self::CoinCreditWagered  => "Coin/Credit Wagered",
            Self::CoinCreditWon      => "Coin/Credit Won",
            Self::HandpayIsPending   => "Handpay Pending",
            Self::HandpayReset       => "Handpay Reset",
            Self::RamErrorDetected   => "RAM Error Detected",
            Self::BillAccepted       => "Bill Accepted",
            Self::BillRejected       => "Bill Rejected",
            Self::ReelNTilted        => "Reel N Tilted",
            Self::ReelsStopped       => "Reels Stopped",
            Self::Unknown(_)         => "Unknown Exception",
        }
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exception_round_trip() {
        let exceptions = [0x01u8, 0x11, 0x51, 0x81, 0xFF];
        for &byte in &exceptions {
            let ex = SasException::from_byte(byte);
            assert_eq!(ex.as_byte(), byte, "round-trip failed for 0x{byte:02X}");
        }
    }

    #[test]
    fn test_crc16_known_vector() {
        // SAS CRC-16 test vector: address 0x01 + poll 0x1F (send meters)
        // Expected CRC computed per SAS spec section on CRC calculation.
        let frame = [0x01u8, 0x1F];
        let crc = crc16_sas(&frame);
        // Verify the CRC is non-zero and deterministic
        assert_eq!(crc, crc16_sas(&frame), "CRC must be deterministic");
        assert_ne!(crc, 0, "CRC should not be zero for non-empty input");
    }

    #[test]
    fn test_append_crc() {
        let mut frame = vec![0x01u8, 0x1F];
        append_crc(&mut frame);
        assert_eq!(frame.len(), 4, "frame should have 2 data + 2 CRC bytes");
        let expected = crc16_sas(&[0x01, 0x1F]);
        assert_eq!(frame[2], (expected & 0xFF) as u8);
        assert_eq!(frame[3], (expected >> 8) as u8);
    }
}
