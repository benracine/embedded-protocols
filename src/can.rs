//! CAN — like a meeting: urgent (lowest ID) talks first.
//!
//! Two-wire differential bus (CAN_H / CAN_L), 120Ω ends, no master.
//! Anyone may start; arbitration: dominant 0 beats recessive 1, bit by bit.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Frame {
    /// 11-bit standard ID. Lower ID = higher priority.
    pub id: u16,
    pub data: u8,
}

impl Frame {
    pub fn new(id: u16, data: u8) -> Result<Self, CanError> {
        if id > 0x7FF {
            return Err(CanError::IdOutOfRange);
        }
        Ok(Self { id, data })
    }
}

/// Who wins when two nodes talk at once? Lowest ID, bit by bit.
pub fn arbitrate(a: Frame, b: Frame) -> Frame {
    if a.id <= b.id {
        a
    } else {
        b
    }
}

/// Contended bus: all pending frames, winner is lowest ID.
pub fn bus_winner(pending: &[Frame]) -> Option<Frame> {
    pending.iter().copied().min_by_key(|f| f.id)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanError {
    IdOutOfRange,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowest_id_wins() {
        let esc = Frame::new(0x10, 1).unwrap();
        let gps = Frame::new(0x20, 2).unwrap();
        let battery = Frame::new(0x30, 3).unwrap();
        assert_eq!(bus_winner(&[gps, battery, esc]), Some(esc));
        assert_eq!(arbitrate(gps, esc), esc);
    }
}
