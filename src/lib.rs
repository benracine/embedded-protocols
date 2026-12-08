//! Four chip-talk protocols as tiny, testable models.
//!
//! These are teaching sketches of the wire ideas — not HAL drivers.
//! Run `cargo run` for a walkthrough, or read each module's docs.

pub mod can;
pub mod i2c;
pub mod spi;
pub mod uart;

/// One-line "when do I pick this?" cheat sheet from the teaching graphic.
pub fn pick_in_five_seconds(need: Need) -> &'static str {
    match need {
        Need::MaxSpeed => "SPI — dedicated CS, tens of MHz, full duplex",
        Need::ManySensorsFewPins => "I2C — shared SDA/SCL, address each chip",
        Need::SimpleOneToOne => "UART — TX/RX crossed, agree on baud",
        Need::LongNoisyCables => "CAN — differential pair, lowest ID wins",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Need {
    MaxSpeed,
    ManySensorsFewPins,
    SimpleOneToOne,
    LongNoisyCables,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pick_sheet_matches_graphic() {
        assert!(pick_in_five_seconds(Need::MaxSpeed).starts_with("SPI"));
        assert!(pick_in_five_seconds(Need::ManySensorsFewPins).starts_with("I2C"));
        assert!(pick_in_five_seconds(Need::SimpleOneToOne).starts_with("UART"));
        assert!(pick_in_five_seconds(Need::LongNoisyCables).starts_with("CAN"));
    }
}
