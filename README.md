# Dad Bot

A small Rust program for an ESP32 DevKit V1 with a 0.91" I2C OLED screen.

- On startup the screen shows **Dad Bot**.
- Press the **BOOT** button: a beating heart shows for 3 seconds, then **I love you** for 3 seconds, then it goes back to **Dad Bot**.

The heart is drawn pixel by pixel, because the screen's font has no emoji.

## Hardware

- ESP32 DevKit V1 (30-pin)
- 0.91" OLED, SSD1306, 128x32, I2C address `0x3C`

## Wiring

On the DevKit V1, a pin labeled `Dxx` is the same as `GPIOxx`.

| OLED pin | Board label | GPIO   |
|----------|-------------|--------|
| SDA      | D21         | GPIO21 |
| SCL      | D22         | GPIO22 |
| VCC      | 3V3         | -      |
| GND      | GND         | -      |

All four pins are on the same edge of the board. D21 and D22 are not next to each other: RX0 and TX0 sit between them. Power the screen from 3V3, not VIN (VIN is 5V).

The button is the onboard **BOOT** button (GPIO0, pressed = low), so it needs no wiring.

## Set up the toolchain (once)

```sh
cargo install espup ldproxy espflash
espup install
```

`rust-toolchain.toml` selects the `esp` toolchain that `espup` installs. The first build downloads and compiles ESP-IDF v5.2.3 into `.embuild/`, which takes several minutes.

## Build and flash

Connect the board over USB, then run:

```sh
source ~/export-esp.sh
cargo run --release
```

This builds the firmware, flashes it with `espflash` and opens the serial monitor (press Ctrl+C to exit).

## Troubleshooting

- **Blank screen:** check that SDA and SCL aren't swapped. Some modules use I2C address `0x3D` instead of `0x3C`.
- **Errors in the editor saying `core` can't be found:** the editor is using the stable toolchain instead of `esp`. Run `source ~/export-esp.sh` in the shell you start your editor from.
