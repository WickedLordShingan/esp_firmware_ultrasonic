#![allow(unused)]
#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use esp_hal::clock::CpuClock;
use esp_hal::gpio::{Input, InputConfig, Level, Output, OutputConfig};
use esp_hal::main;
use esp_hal::time::{Duration, Instant};
use esp_println::println;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

fn wait_micros(ms: u64) {
    let start = Instant::now();
    while start.elapsed() < Duration::from_micros(ms) {}
}

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[main]

fn main() -> ! {
    // generator version: 1.3.0
    // generator parameters: --chip esp32c3 -o esp32c3-mini-1

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    // The following pins are used to bootstrap the chip. They are available
    // for use, but check the datasheet of the module for more information on them.
    // - GPIO2
    // - GPIO8
    // - GPIO9
    // These GPIO pins are in use by some feature of the module and should not be used.
    let echo_p = peripherals.GPIO3;
    let trig_p = peripherals.GPIO4;
    let _ = peripherals.GPIO13;
    let _ = peripherals.GPIO14;
    let _ = peripherals.GPIO15;
    let _ = peripherals.GPIO16;
    let _ = peripherals.GPIO17;

    let mut trig = Output::new(trig_p, Level::Low, OutputConfig::default());
    let mut echo = Input::new(echo_p, InputConfig::default());
    loop {
        trig.set_low();
        wait_micros(2);
        trig.set_high();
        // println!("trig fired");
        wait_micros(10);
        trig.set_low();
        // wait_micros(50000);
        // println!("echo state: {}", echo.is_high());

        // Wait for echo to be high
        let rise_wait = Instant::now();
        while echo.is_low() && rise_wait.elapsed() < Duration::from_micros(30000) {
            // println!("here");
        }
        if echo.is_low() {
            println!("NOTHING NOTHING NOTHING");
            wait_micros(500 * 1000);
            continue;
        }

        //Echo is now high
        let start = Instant::now();
        while echo.is_high() && start.elapsed() < Duration::from_micros(30000) {}
        let time = start.elapsed();

        let distance = time.as_micros() * 340 / (10000 * 2);
        println!("THERE IS ONE AT {distance} cm's");
        wait_micros(500 * 1000);
    }

    // for inspiration have a look at the examples at https://github.com/esp-rs/esp-hal/tree/esp-hal-v1.1.0/examples
}
