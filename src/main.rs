#![no_std]
#![no_main]

use arduino_hal::default_serial;
use panic_halt as _;

mod lcd;
use crate::lcd::LCD;

mod protocols;
use crate::protocols::{GPIOTransfer,SerialTransfer};

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);
    // let mut lcd = LCD::new(
    //     pins.d12.downgrade().into_output(),
    //     pins.d7.downgrade().into_output(),
    //     [
    //         pins.d2.downgrade().into_output(), // D4
    //         pins.d3.downgrade().into_output(), // D5
    //         pins.d4.downgrade().into_output(), // D6
    //         pins.d5.downgrade().into_output()  // D7
    //     ]
    // );

    let serial = SerialTransfer::new(
        pins.d4.downgrade().into_output(),
        pins.d3.downgrade().into_output(),
        pins.d2.downgrade().into_output()
    );

    
    let mut lcd = LCD::new(serial);
    let serial_monitor = default_serial!(dp, pins, 57600);
    
    lcd.print("Hello, World!");
  

    let mut led = pins.d13.into_output();

    loop {
        led.toggle();
        arduino_hal::delay_ms(1000);
    }
}
