//! I2C — like a teacher's roll call, by name.
//!
//! Two shared wires: SDA + SCL (plus pull-ups). Master addresses each chip.
//! Typical: baro 0x76, compass 0x1E, EEPROM 0x50.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Write = 0,
    Read = 1,
}

/// 7-bit address + R/W bit as placed on the bus after START.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AddressByte {
    pub raw: u8,
}

impl AddressByte {
    pub fn new(addr_7bit: u8, dir: Dir) -> Result<Self, I2cError> {
        if addr_7bit > 0x7F {
            return Err(I2cError::AddressOutOfRange);
        }
        Ok(Self {
            raw: (addr_7bit << 1) | (dir as u8),
        })
    }

    pub fn address(self) -> u8 {
        self.raw >> 1
    }

    pub fn dir(self) -> Dir {
        if self.raw & 1 == 0 {
            Dir::Write
        } else {
            Dir::Read
        }
    }
}

/// Tiny shared bus: who ACKs when the master calls a name.
#[derive(Debug, Default)]
pub struct Bus {
    listeners: Vec<u8>,
}

impl Bus {
    pub fn attach(&mut self, addr_7bit: u8) -> Result<(), I2cError> {
        if addr_7bit > 0x7F {
            return Err(I2cError::AddressOutOfRange);
        }
        if !self.listeners.contains(&addr_7bit) {
            self.listeners.push(addr_7bit);
        }
        Ok(())
    }

    /// Returns true if some chip ACKed the address byte.
    pub fn call(&self, addr: AddressByte) -> bool {
        self.listeners.contains(&addr.address())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum I2cError {
    AddressOutOfRange,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roll_call() {
        let mut bus = Bus::default();
        bus.attach(0x76).unwrap(); // baro
        bus.attach(0x1E).unwrap(); // compass

        let baro = AddressByte::new(0x76, Dir::Read).unwrap();
        assert!(bus.call(baro));
        assert!(!bus.call(AddressByte::new(0x50, Dir::Write).unwrap()));
    }

    #[test]
    fn address_packing() {
        let a = AddressByte::new(0x50, Dir::Write).unwrap();
        assert_eq!(a.raw, 0xA0);
        assert_eq!(a.dir(), Dir::Write);
    }
}
