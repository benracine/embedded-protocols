# embedded-protocols

Hands-on Rust sketches of **UART · I2C · SPI · CAN** — the four ways chips talk.

**[Open the interactive viewer](https://benracine.github.io/embedded-protocols/)** · or open [`docs/index.html`](docs/index.html) locally.

<p align="center">
  <img src="assets/firmware-101-serial-protocols.jpg" alt="FIRMWARE 101 · Serial Protocols: UART vs I2C vs SPI vs CAN" width="900" />
</p>

Those four panels are the syllabus. Each module in this crate is a tiny, testable model of the *idea* on the wire — not a board HAL. The same teaching points drive the browser viewer (no build step — plain HTML).

| Protocol | Analogy | What the code explores |
|----------|---------|------------------------|
| **UART** | Phone call · 2 people | 8N1 start/data/stop framing |
| **I2C** | Roll call · by name | 7-bit address + R/W, who ACKs |
| **SPI** | Hotline · one CS per desk | Full-duplex byte exchange, CS select |
| **CAN** | Meeting · urgent first | Lowest ID wins arbitration |

## Quick start

```sh
cargo run
cargo test
```

### Viewer on GitHub Pages

Static site in `docs/`. After the repo is on GitHub: **Settings → Pages → Deploy from branch → `/docs`**.  
Until then: `python3 -m http.server -d docs` and open http://localhost:8000.

## Pick in 5 seconds

```text
Need max speed          → SPI
Many sensors, few pins  → I2C
Simple 1-to-1 link      → UART
Long, noisy cables      → CAN
```

Same cheat sheet lives in `pick_in_five_seconds()`.

## Layout

```text
src/
  uart.rs   # TX/RX, baud agreement, 8N1
  i2c.rs    # SDA/SCL roll call by address
  spi.rs    # SCLK/MOSI/MISO + CS
  can.rs    # differential bus, ID priority
  main.rs   # short walkthrough
```

## Scope

Teaching models only: enough structure to remember which wires and which selection rule each protocol uses. No GPIO, no `embedded-hal`, no real timing.
