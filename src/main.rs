#![no_std]
#![no_main]

use cortex_m::peripheral::{self, Peripherals, syst};
use cortex_m_rt::{entry, exception};
use panic_halt as _;

mod gpio;
mod led;
mod reg;

#[entry]
fn main() -> ! {
    led::init();

    let mut peripherals = Peripherals::take().unwrap();
    let systick = &mut peripherals.SYST;
    systick.set_clock_source(syst::SystClkSource::Core);
    systick.set_reload(8_000_000 - 1);
    systick.clear_current();
    systick.enable_interrupt();
    systick.enable_counter();

    led::led_on();

    loop {}
}

#[exception]
fn SysTick() {
    led::led_toggle();
}
