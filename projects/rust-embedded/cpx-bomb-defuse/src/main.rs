#![no_std]
#![no_main]

use circuit_playground_express as bsp;
use cpx_bomb_defuse::game::{
    beep_interval_ms, button_action, countdown_pixels, is_correct_input, round_duration_ms, Action,
    GameMode, GameState, TOTAL_PIXELS,
};
use cpx_bomb_defuse::sound::{pulse_on, FEEDBACK_PULSE_MS, TICK_PULSE_MS};

use bsp::ehal::digital::InputPin;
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
const GREEN: RGB8 = RGB8 { r: 0, g: 24, b: 0 };
const RED: RGB8 = RGB8 { r: 32, g: 0, b: 0 };
const BLUE: RGB8 = RGB8 { r: 0, g: 0, b: 24 };
const ORANGE: RGB8 = RGB8 { r: 28, g: 10, b: 0 };
const PURPLE: RGB8 = RGB8 { r: 16, g: 0, b: 22 };
const TICK: RGB8 = RGB8 {
    r: 16,
    g: 16,
    b: 16,
};
const LOOP_MS: u32 = 20;
const FEEDBACK_MS: u32 = 800;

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
    let mut button_a = pins.d4.into_pull_down_input();
    let mut button_b = pins.d5.into_pull_down_input();
    let mut delay = Delay::new(core.SYST, &mut clocks);
    let gclk0 = clocks.gclk0();
    let timer_clock = clocks.tcc2_tc3(&gclk0).unwrap();
    let mut timer = TimerCounter::tc3_(&timer_clock, peripherals.tc3, &mut peripherals.pm);
    InterruptDrivenTimer::start(&mut timer, 1.micros());
    let neopixel_pin: bsp::NeoPixel = pins.d8.into();
    let mut neopixel = ws2812::Ws2812::new(timer, neopixel_pin);
    let mut index = 0usize;
    let mut state = GameState::new();
    let mut expected = Action::A;
    let mut elapsed_ms = 0u32;
    let mut feedback_ms = 0u32;
    let mut ignore_buttons_until_released = false;
    let mut tick_elapsed_ms = 0u32;
    let mut tick_pulse_ms = 0u32;

    loop {
        let actual = button_action(
            button_a.is_high().unwrap_or(false),
            button_b.is_high().unwrap_or(false),
        );

        match state.mode {
            GameMode::Idle => {
                if actual.is_some() {
                    state = state.start_round();
                    expected = Action::from_index((state.score % 3) as u8);
                    elapsed_ms = 0;
                    tick_elapsed_ms = 0;
                    ignore_buttons_until_released = true;
                } else {
                    show_idle(&mut neopixel, index);
                    index = (index + 1) % LED_COUNT;
                    DelayNs::delay_ms(&mut delay, 500);
                    continue;
                }
            }
            GameMode::Running => {
                if ignore_buttons_until_released {
                    ignore_buttons_until_released = actual.is_some();
                } else if actual.is_some() {
                    if is_correct_input(expected, actual) {
                        state = state.succeed();
                    } else {
                        state = state.fail();
                    }
                    feedback_ms = 0;
                } else if elapsed_ms >= round_duration_ms(state.level, TOTAL_PIXELS) {
                    state = state.fail();
                    feedback_ms = 0;
                } else {
                    let duration_ms = round_duration_ms(state.level, TOTAL_PIXELS);
                    let count = countdown_pixels(elapsed_ms, duration_ms, TOTAL_PIXELS);
                    show_round(&mut neopixel, expected, count, tick_pulse_ms > 0);
                    elapsed_ms += LOOP_MS;
                    tick_elapsed_ms += LOOP_MS;
                    tick_pulse_ms = tick_pulse_ms.saturating_sub(LOOP_MS);
                    if tick_elapsed_ms >= beep_interval_ms(state.level) {
                        tick_elapsed_ms = 0;
                        tick_pulse_ms = TICK_PULSE_MS;
                    }
                }
            }
            GameMode::Success => {
                show_solid(
                    &mut neopixel,
                    if pulse_on(feedback_ms, FEEDBACK_PULSE_MS) {
                        GREEN
                    } else {
                        OFF
                    },
                );
                feedback_ms += LOOP_MS;
                if feedback_ms >= FEEDBACK_MS {
                    state = GameState::with_score(state.score);
                }
            }
            GameMode::Failure => {
                show_solid(
                    &mut neopixel,
                    if pulse_on(feedback_ms, FEEDBACK_PULSE_MS) {
                        RED
                    } else {
                        OFF
                    },
                );
                feedback_ms += LOOP_MS;
                if feedback_ms >= FEEDBACK_MS {
                    state = GameState::new();
                }
            }
        }

        DelayNs::delay_ms(&mut delay, LOOP_MS);
    }
}

fn show_idle<W>(neopixel: &mut W, index: usize)
where
    W: SmartLedsWrite<Color = RGB8>,
{
    let mut pixels = [OFF; LED_COUNT];
    pixels[index] = IDLE_BLUE;
    neopixel.write(pixels.iter().cloned()).ok();
}

fn show_round<W>(neopixel: &mut W, expected: Action, count: u8, tick_pulse: bool)
where
    W: SmartLedsWrite<Color = RGB8>,
{
    let mut pixels = [OFF; LED_COUNT];
    let color = color_for_action(expected);
    let limit = count as usize;
    let mut index = 0usize;
    while index < limit && index < LED_COUNT {
        pixels[index] = color;
        index += 1;
    }
    if tick_pulse {
        pixels[LED_COUNT - 1] = TICK;
    }
    neopixel.write(pixels.iter().cloned()).ok();
}

fn show_solid<W>(neopixel: &mut W, color: RGB8)
where
    W: SmartLedsWrite<Color = RGB8>,
{
    neopixel.write([color; LED_COUNT].iter().cloned()).ok();
}

const fn color_for_action(action: Action) -> RGB8 {
    match action {
        Action::A => BLUE,
        Action::B => ORANGE,
        Action::Combo => PURPLE,
    }
}
