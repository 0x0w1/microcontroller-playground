#![no_std]
#![no_main]

use circuit_playground_express as bsp;

use bsp::entry;
use bsp::hal;
use bsp::pac;
use hal::clock::GenericClockController;
use hal::delay::Delay;
use hal::ehal::delay::DelayNs;
use hal::fugit::ExtU32;
use hal::timer::TimerCounter;
use hal::timer_traits::InterruptDrivenTimer;
use pac::{CorePeripherals, Peripherals};
use panic_halt as _;
use smart_leds::{SmartLedsWrite, RGB8};
use ws2812_timer_delay as ws2812;

const LED_COUNT: usize = 10;
const IDLE_BLUE: RGB8 = RGB8 { r: 0, g: 0, b: 12 };
const OFF: RGB8 = RGB8 { r: 0, g: 0, b: 0 };

#[entry]
fn main() -> ! {
    let mut peripherals = Peripherals::take().unwrap();
    let core = CorePeripherals::take().unwrap();
    let mut clocks = GenericClockController::with_internal_32kosc(
        peripherals.gclk,
        &mut peripherals.pm,
        &mut peripherals.sysctrl,
        &mut peripherals.nvmctrl,
    );
    let pins = bsp::Pins::new(peripherals.port);
    let mut delay = Delay::new(core.SYST, &mut clocks);
    let gclk0 = clocks.gclk0();
    let timer_clock = clocks.tcc2_tc3(&gclk0).unwrap();
    let mut timer = TimerCounter::tc3_(&timer_clock, peripherals.tc3, &mut peripherals.pm);
    InterruptDrivenTimer::start(&mut timer, 1.micros());
    let neopixel_pin: bsp::NeoPixel = pins.d8.into();
    let mut neopixel = ws2812::Ws2812::new(timer, neopixel_pin);
    let mut index = 0usize;

    loop {
        let mut pixels = [OFF; LED_COUNT];
        pixels[index] = IDLE_BLUE;
        neopixel.write(pixels.iter().cloned()).unwrap();
        index = (index + 1) % LED_COUNT;
        DelayNs::delay_ms(&mut delay, 500);
    }
}
