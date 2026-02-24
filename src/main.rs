#![no_std]
#![no_main]
#![allow(dead_code)]

use cortex_m_rt::entry;
use panic_halt as _;
use stm32f4xx_hal::{gpio, hal, pac, prelude::*};

fn blink_n<const P: char, const N: u8, MODE>(
    n: u8,
    led: &mut gpio::Pin<{ P }, N, gpio::Output<MODE>>,
    delay: &mut impl hal::delay::DelayNs,
) -> () {
    for _ in 0..n {
        led.set_low();
        delay.delay_ms(50);
        led.set_high();
        delay.delay_ms(100);
    }
}

#[entry]
fn main() -> ! {
    if let (Some(dp), Some(cp)) = (
        pac::Peripherals::take(),
        cortex_m::peripheral::Peripherals::take(),
    ) {
        let mut rcc = dp.RCC.constrain();
        let gpioc = dp.GPIOC.split(&mut rcc);
        let mut led = gpioc.pc13.into_push_pull_output();

        let mut delay = cp.SYST.delay(&rcc.clocks);
        led.set_high();

        loop {
            blink_n(3, &mut led, &mut delay);
            delay.delay_ms(500);
        }
    }

    // let systick = &mut cp.SYST;
    // systick.set_clock_source(syst::SystClkSource::Core);
    // systick.set_reload(8_000_000 - 1);
    // systick.clear_current();
    // systick.enable_interrupt();
    // systick.enable_counter();

    loop {
        cortex_m::asm::nop();
    }
}

// #[exception]
// fn SysTick() {
//     led::led_toggle();
// }
