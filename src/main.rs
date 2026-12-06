#![no_std]
#![no_main]

use core::cell::RefCell;

use cortex_m::prelude::_embedded_hal_digital_InputPin;
use defmt::info;
use defmt_rtt as _;
use embassy_embedded_hal::shared_bus::blocking::spi::SpiDeviceWithConfig;
use embassy_executor::Spawner;
use embassy_stm32::{
    Config, bind_interrupts,
    exti::{ExtiInput, InterruptHandler},
    gpio::{Level, Output, Pull, Speed},
    interrupt::typelevel::EXTI4_15,
    spi::{self, Spi},
    time::mhz,
};
use embassy_sync::blocking_mutex::{self, raw::CriticalSectionRawMutex};
use embassy_time::{Delay, Timer};
use panic_probe as _;
use s2lp::{S2lp, packet_format::Basic};

bind_interrupts!(struct Irqs {
    EXTI4_15 => InterruptHandler<EXTI4_15>;
}
);

#[embassy_executor::main]
async fn main(spawner: Spawner) -> ! {
    let p = embassy_stm32::init(Config::default());

    let mut spi_config = spi::Config::default();

    //spi_config.bit_order = spi::BitOrder::MsbFirst;
    //spi_config.frequency = mhz(1);
    //spi_config.mode = spi::MODE_0;
    //spi_config.miso_pull = Pull::Up;

    let spi_bus = Spi::new_blocking(p.SPI1, p.PB3, p.PA7, p.PA6, spi_config);
    let cs = Output::new(p.PB6, Level::High, Speed::VeryHigh);
    let sdn = Output::new(p.PA8, Level::High, Speed::VeryHigh);

    let spi_mutex = blocking_mutex::CriticalSectionMutex::new(RefCell::new(spi_bus));

    let spi = SpiDeviceWithConfig::new(&spi_mutex, cs, spi_config);

    let gpio_1_pin = ExtiInput::new(p.PA4, p.EXTI4, Pull::None, Irqs);

    let s2 = S2lp::new(spi, sdn, gpio_1_pin, s2lp::GpioNumber::Gpio1, Delay);

    let s2_config = s2lp::states::shutdown::Config {
        xtal_frequency: 50_000_000,
        base_frequency: 868_000_000,
        modulation: s2lp::ll::ModulationType::Fsk4,
        datarate: 1_000,
        frequency_deviation: 500_000,
        bandwidth: 700_000,
    };

    let s2 = s2.init(s2_config).await.unwrap();
    let s2 = s2.set_format(&Basic).unwrap();

    loop {
        info!("Hey");
        Timer::after_millis(500).await;
    }
}
