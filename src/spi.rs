//! SPI — like a direct hotline, one CS per desk.
//!
//! Shared SCLK / MOSI / MISO; +1 chip-select pin per device.
//! Full duplex, tens of MHz. Typical: IMU, flash, SD, display.

/// One full-duplex shift: master and slave exchange a byte on the same clocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transfer {
    pub mosi: u8,
    pub miso: u8,
}

impl Transfer {
    /// On each rising edge, shift out MSB of MOSI and sample MISO.
    /// Mode 0 style: sample on rising, change on falling — modeled as one swap.
    pub fn exchange(master_out: u8, slave_out: u8) -> Self {
        Self {
            mosi: master_out,
            miso: slave_out,
        }
    }
}

/// Master with N chip-selects: only the selected slave sees the clocks.
#[derive(Debug)]
pub struct Master {
    slaves: Vec<Option<u8>>,
}

impl Master {
    pub fn with_slots(n: usize) -> Self {
        Self {
            slaves: vec![None; n],
        }
    }

    pub fn plug(&mut self, cs: usize, initial: u8) -> Result<(), SpiError> {
        let slot = self.slaves.get_mut(cs).ok_or(SpiError::BadCs)?;
        *slot = Some(initial);
        Ok(())
    }

    pub fn transfer(&mut self, cs: usize, master_out: u8) -> Result<u8, SpiError> {
        let slot = self.slaves.get_mut(cs).ok_or(SpiError::BadCs)?;
        let slave = slot.as_mut().ok_or(SpiError::EmptyCs)?;
        let t = Transfer::exchange(master_out, *slave);
        *slave = t.mosi; // toy: slave latches what it heard
        Ok(t.miso)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpiError {
    BadCs,
    EmptyCs,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cs_picks_the_desk() {
        let mut m = Master::with_slots(2);
        m.plug(0, 0x11).unwrap(); // IMU
        m.plug(1, 0x22).unwrap(); // FLASH

        assert_eq!(m.transfer(0, 0xAA).unwrap(), 0x11);
        assert_eq!(m.transfer(1, 0xBB).unwrap(), 0x22);
        // after exchange, IMU now holds 0xAA
        assert_eq!(m.transfer(0, 0x00).unwrap(), 0xAA);
    }
}
