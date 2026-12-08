//! Teaching walkthrough: UART · I2C · SPI · CAN

use embedded_protocols::{
    can::{self, Frame as CanFrame},
    i2c::{AddressByte, Bus, Dir},
    pick_in_five_seconds, spi::Master, uart::Frame as UartFrame, Need,
};

fn main() {
    println!("embedded-protocols — four ways chips talk\n");

    println!("UART  (phone call, 2 people)");
    let framed = UartFrame::encode(b'H');
    let bits = framed.bits;
    let ch = framed.decode().unwrap() as char;
    println!("  encode 'H' → 8N1 bits 0b{bits:010b} → {ch:?}");

    println!("\nI2C   (roll call by address)");
    let mut bus = Bus::default();
    bus.attach(0x76).unwrap();
    bus.attach(0x1E).unwrap();
    let baro = AddressByte::new(0x76, Dir::Read).unwrap();
    println!(
        "  call baro 0x76 read (addr byte 0x{:02X}) → ACK={}",
        baro.raw,
        bus.call(baro)
    );
    println!(
        "  call eeprom 0x50 → ACK={}",
        bus.call(AddressByte::new(0x50, Dir::Write).unwrap())
    );

    println!("\nSPI   (hotline + CS per chip)");
    let mut master = Master::with_slots(2);
    master.plug(0, 0x11).unwrap();
    master.plug(1, 0x22).unwrap();
    println!("  CS0 (IMU)  exchange 0xAA → got 0x{:02X}", master.transfer(0, 0xAA).unwrap());
    println!("  CS1 (FLASH) exchange 0xBB → got 0x{:02X}", master.transfer(1, 0xBB).unwrap());

    println!("\nCAN   (meeting, lowest ID first)");
    let pending = [
        CanFrame::new(0x20, 2).unwrap(),
        CanFrame::new(0x30, 3).unwrap(),
        CanFrame::new(0x10, 1).unwrap(),
    ];
    let win = can::bus_winner(&pending).unwrap();
    println!("  pending IDs 0x20, 0x30, 0x10 → winner ID 0x{:02X}", win.id);

    println!("\nPick in 5 seconds:");
    for need in [
        Need::MaxSpeed,
        Need::ManySensorsFewPins,
        Need::SimpleOneToOne,
        Need::LongNoisyCables,
    ] {
        println!("  • {}", pick_in_five_seconds(need));
    }
}
