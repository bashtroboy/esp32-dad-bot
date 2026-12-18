use std::{
    thread,
    time::{Duration, Instant},
};

use anyhow::Result;
use embedded_graphics::{
    mono_font::{ascii::FONT_10X20, MonoTextStyle},
    pixelcolor::BinaryColor,
    prelude::*,
    primitives::{PrimitiveStyle, Rectangle},
    text::{Baseline, Text},
};
use esp_idf_hal::{
    delay::FreeRtos,
    gpio::{PinDriver, Pull},
    i2c::{I2cConfig, I2cDriver},
    peripherals::Peripherals,
    prelude::*,
};
use ssd1306::{
    I2CDisplayInterface, Ssd1306, mode::BufferedGraphicsMode, prelude::*, size::DisplaySize128x32,
};

const HEART: [&str; 7] = [
    "01100110", "11111111", "11111111", "11111111", "01111110", "00111100", "00011000",
];

fn draw_message<D>(display: &mut D, message: &str)
where
    D: DrawTarget<Color = BinaryColor>,
{
    let _ = display.clear(BinaryColor::Off);
    let style = MonoTextStyle::new(&FONT_10X20, BinaryColor::On);
    let width = message.chars().count() as i32 * 10;
    let x = (128 - width) / 2;
    let y = (32 - 20) / 2;
    let _ = Text::with_baseline(message, Point::new(x, y), style, Baseline::Top).draw(display);
}

fn draw_heart<D>(display: &mut D, scale: u32)
where
    D: DrawTarget<Color = BinaryColor>,
{
    let _ = display.clear(BinaryColor::Off);
    let x_offset = (128 - 8 * scale as i32) / 2;
    let y_offset = (32 - 7 * scale as i32) / 2;
    let fill = PrimitiveStyle::with_fill(BinaryColor::On);

    for (row, pixels) in HEART.iter().enumerate() {
        for (column, pixel) in pixels.bytes().enumerate() {
            if pixel == b'1' {
                let point = Point::new(
                    x_offset + column as i32 * scale as i32,
                    y_offset + row as i32 * scale as i32,
                );
                let _ = Rectangle::new(point, Size::new(scale, scale))
                    .into_styled(fill)
                    .draw(display);
            }
        }
    }
}

fn main() -> Result<()> {
    esp_idf_sys::link_patches();

    let peripherals = Peripherals::take()?;
    let pins = peripherals.pins;
    let i2c = I2cDriver::new(
        peripherals.i2c0,
        pins.gpio21,
        pins.gpio22,
        &I2cConfig::new().baudrate(400.kHz().into()),
    )?;

    let mut button = PinDriver::input(pins.gpio0)?;
    button.set_pull(Pull::Up)?;

    let interface = I2CDisplayInterface::new(i2c);
    let mut display: Ssd1306<_, DisplaySize128x32, BufferedGraphicsMode<DisplaySize128x32>> =
        Ssd1306::new(interface, DisplaySize128x32, DisplayRotation::Rotate0)
            .into_buffered_graphics_mode();
    display.init().unwrap();

    draw_message(&mut display, "Dad Bot");
    display.flush().unwrap();

    let mut was_pressed = false;
    loop {
        if button.is_low() && !was_pressed {
            FreeRtos::delay_ms(30);
            if button.is_low() {
                was_pressed = true;
                let started = Instant::now();
                let pulse = [2, 3, 4, 3, 2, 2];
                let mut frame = 0;

                while started.elapsed() < Duration::from_secs(3) {
                    draw_heart(&mut display, pulse[frame % pulse.len()]);
                    display.flush().unwrap();
                    thread::sleep(Duration::from_millis(150));
                    frame += 1;
                }

                draw_message(&mut display, "I love you");
                display.flush().unwrap();
                thread::sleep(Duration::from_secs(3));

                draw_message(&mut display, "Dad Bot");
                display.flush().unwrap();
            }
        } else if button.is_high() {
            was_pressed = false;
        }

        thread::sleep(Duration::from_millis(20));
    }
}
