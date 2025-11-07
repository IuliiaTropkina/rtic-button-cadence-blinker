
#![cfg(all(feature = "firmware", target_arch = "riscv32"))]

#![no_std]
#![no_main]

// Bring in panic handler
use panic_rtt_target as _;

#[rtic::app(device = esp32c3, dispatchers = [FROM_CPU_INTR0, FROM_CPU_INTR1])]
mod app {
    use esp_hal::{
        self as _,
        config::{WatchdogConfig, WatchdogStatus},
        delay::Delay,
        gpio::{Event, Input, InputConfig, Pull},
        timer::timg::TimerGroup,
        Config,
    };
    use esp_hal::gpio::interconnect::OutputSignal;
    use esp_hal::time::{Duration, Instant};
    use rtt_target::{rprintln, rtt_init_print};
    use pressing_and_blinking::{DurationBuffer, BUFFER_LEN};
    
    #[shared]
    struct Shared {
        press_count: u32,
        avg_interval: Duration,
        avg_press_duration: Duration,
    }

    #[local]
    struct Local {
        button: Input<'static>,
        led_pin: OutputSignal,
        duration_press_old: Duration,
        intervals: DurationBuffer,
        press_durations: DurationBuffer,
        watchdog: esp_hal::timer::timg::Wdt<esp_hal::peripherals::TIMG0>,
    }

    #[init]
    fn init(_: init::Context) -> (Shared, Local) {
        rtt_init_print!();
        rprintln!(env!("CARGO_CRATE_NAME"));

        let config_w = Config::default().with_watchdog(
            WatchdogConfig::default().with_timg0(WatchdogStatus::Enabled(Duration::from_secs(50))),
        );
        let peripherals = esp_hal::init(config_w);

        let config = InputConfig::default().with_pull(Pull::Up);
        let mut button = Input::new(peripherals.GPIO9, config);
        button.listen(Event::AnyEdge);

        let (_, led_pin) = peripherals.GPIO7.split();
        led_pin.set_to_push_pull_output();

        let duration_press_old = Duration::from_millis(0);
        let timg0 = TimerGroup::new(peripherals.TIMG0);
        let watchdog = timg0.wdt;

        rprintln!("Watchdog started");

        (
            Shared {
                press_count: 0,
                avg_interval: Duration::from_millis(0),
                avg_press_duration: Duration::from_millis(0),
            },
            Local {
                button,
                led_pin,
                duration_press_old,
                intervals: DurationBuffer::new(),
                press_durations: DurationBuffer::new(),
                watchdog,
            },
        )
    }

    #[task(
        binds = GPIO,
        shared = [press_count, avg_interval, avg_press_duration],
        local = [button, duration_press_old, intervals, watchdog, press_durations]
    )]
    fn button(mut cx: button::Context) {
        cx.local.button.clear_interrupt();
        cx.local.watchdog.feed();

        if cx.local.button.is_low() {
            rprintln!("button pressed");
            let now = Instant::now();
            let duration_press_now: Duration = now.duration_since_epoch();

            cx.shared.press_count.lock(|press_count| {
                if *press_count >= 1 {
                    let interval_press = duration_press_now - *cx.local.duration_press_old;

                    cx.local
                        .intervals
                        .insert(*press_count as usize - 1, interval_press.as_micros() as u64);

                    cx.shared.avg_interval.lock(|avg_interval| {
                        let updated_us = cx.local.intervals.average();
                        *avg_interval = Duration::from_micros(updated_us);
                    });
                }
                *press_count += 1;
            });

            *cx.local.duration_press_old = duration_press_now;

            cx.shared.press_count.lock(|press_count| {
                if *press_count >= BUFFER_LEN as u32 {
                    blink::spawn().ok();
                }
            });
        } else {
            rprintln!("button released");
            let now = Instant::now();
            let duration_release_now: Duration = now.duration_since_epoch();

            let interval_release = duration_release_now - *cx.local.duration_press_old;
            cx.shared.press_count.lock(|press_count| {
                cx.local
                    .press_durations
                    .insert(*press_count as usize - 1, interval_release.as_micros() as u64);
            });

            cx.shared.avg_press_duration.lock(|avg_press_duration| {
                let updated_us = cx.local.press_durations.average();
                *avg_press_duration = Duration::from_micros(updated_us);
            });
        }
    }

    #[task(shared = [avg_interval, avg_press_duration], local = [led_pin])]
    async fn blink(mut cx: blink::Context) {
        let delay = Delay::new();
        loop {
            let on_time_ms = cx
                .shared
                .avg_press_duration
                .lock(|avg_press_duration| avg_press_duration.as_millis() as u32);
            cx.local.led_pin.set_output_high(true);
            delay.delay_millis(on_time_ms);

            cx.local.led_pin.set_output_high(false);
            let interval_ms = cx
                .shared
                .avg_interval
                .lock(|avg_interval| avg_interval.as_millis() as u32);
            delay.delay_millis(interval_ms);
        }
    }
}
