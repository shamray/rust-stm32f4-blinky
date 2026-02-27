#![no_std]
#![no_main]
#![allow(dead_code)]

use core::cell::{Cell, RefCell};

use cortex_m::interrupt::Mutex;
use cortex_m_rt::{entry, exception};
use panic_halt as _;
use stm32f4xx_hal::{
    gpio, hal,
    pac::{self, interrupt},
    prelude::*,
    timer,
};

fn blink_n<const P: char, const N: u8, MODE>(
    n: u8,
    led: &mut gpio::Pin<{ P }, N, gpio::Output<MODE>>,
    delay: &mut impl hal::delay::DelayNs,
) -> () {
    for _ in 0..n {
        led.set_low();
        delay.delay_ms(200);
        led.set_high();
        delay.delay_ms(300);
    }
}

type LedPin = gpio::PC13<gpio::Output<gpio::PushPull>>;
static G_LED: Mutex<RefCell<Option<LedPin>>> = Mutex::new(RefCell::new(None));
static GLOBAL_DUTY_CYCLE: Mutex<Cell<f32>> = Mutex::new(Cell::new(0.0));
static PWM_IN: Mutex<RefCell<Option<timer::PwmInput<pac::TIM3>>>> = Mutex::new(RefCell::new(None));

#[entry]
fn main() -> ! {
    if let (Some(dp), Some(cp)) = (
        pac::Peripherals::take(),
        cortex_m::peripheral::Peripherals::take(),
    ) {
        let mut rcc = dp.RCC.constrain();
        let gpioc = dp.GPIOC.split(&mut rcc);
        let gpioa = dp.GPIOA.split(&mut rcc);
        let mut led = gpioc.pc13.into_push_pull_output();

        led.set_high(); // Turn off

        let mut delay = cp.SYST.delay(&rcc.clocks);
        // led.set_high();

        let pa6 = gpioa.pa6.into_alternate();
        let monitor = timer::Timer::new(dp.TIM3, &mut rcc).pwm_input(50.Hz(), pa6);
        cortex_m::interrupt::free(|cs| {
            PWM_IN.borrow(cs).replace(Some(monitor));
        });
        unsafe {
            cortex_m::peripheral::NVIC::unmask(pac::Interrupt::TIM3);
        }

        loop {
            let duty = cortex_m::interrupt::free(|cs| GLOBAL_DUTY_CYCLE.borrow(cs).get());
            let blinks = match duty {
                ..1333.0 => 1,
                1333.0..1667.0 => 2,
                1667.0.. => 3,
                _ => 9,
            };
            blink_n(blinks, &mut led, &mut delay);
            delay.delay_ms(1500);
            cortex_m::asm::nop();
        }
    }

    loop {
        cortex_m::asm::nop();
    }
}

#[interrupt]
fn TIM3() {
    cortex_m::interrupt::free(|cs| {
        if let Some(monitor) = PWM_IN.borrow(cs).borrow_mut().as_mut() {
            if !monitor.is_valid_capture() {
                return;
            }
            // get_duty_cycle_clocks() = pulse width in timer ticks
            // get_period_clocks()     = full period in timer ticks
            let pulse_ticks = monitor.get_duty_cycle_clocks();
            let period_ticks = monitor.get_period_clocks();

            // Convert pulse to microseconds using the ratio to the known period
            // Period should be ~20ms = 20000us
            let pulse_us = (pulse_ticks as f32 / period_ticks as f32) * 20000.0;

            GLOBAL_DUTY_CYCLE.borrow(cs).set(pulse_us);
        }
    });
}
