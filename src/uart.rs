//! UART — like a phone call, just two people.
//!
//! Two wires (TX/RX crossed). No clock line: both sides agree on baud.
//! Typical: GPS, telemetry radio, debug log.

/// 8N1 framing of one byte: start bit (0), 8 data bits LSB-first, stop bit (1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// 10 bits: `[start][d0..d7][stop]`, LSB of the `u16` is the start bit.
    pub bits: u16,
}

impl Frame {
    pub fn encode(byte: u8) -> Self {
        let mut bits = 0u16;
        // start = 0 already at bit 0
        for i in 0..8 {
            if byte & (1 << i) != 0 {
                bits |= 1 << (i + 1);
            }
        }
        bits |= 1 << 9; // stop
        Self { bits }
    }

    pub fn decode(self) -> Result<u8, UartError> {
        if self.bits & 1 != 0 {
            return Err(UartError::BadStart);
        }
        if self.bits & (1 << 9) == 0 {
            return Err(UartError::BadStop);
        }
        let mut byte = 0u8;
        for i in 0..8 {
            if self.bits & (1 << (i + 1)) != 0 {
                byte |= 1 << i;
            }
        }
        Ok(byte)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UartError {
    BadStart,
    BadStop,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        for b in [0x00, 0x55, 0xAA, 0xFF, b'A'] {
            assert_eq!(Frame::encode(b).decode().unwrap(), b);
        }
    }

    #[test]
    fn rejects_bad_start() {
        let mut f = Frame::encode(0x42);
        f.bits |= 1; // corrupt start
        assert_eq!(f.decode(), Err(UartError::BadStart));
    }
}
