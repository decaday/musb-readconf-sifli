#![no_std]
#![no_main]

// --- Base dependencies from blinky example ---
use defmt::*;
use defmt_rtt as _;
use panic_probe as _;
use embassy_time::Timer;
use embassy_executor::Spawner;
use sifli_hal::gpio;
use sifli_hal::pac::HPSYS_CFG;
use sifli_hal::peripherals;
use sifli_hal::rcc::{self, enable_and_reset, ConfigOption, DllConfig, RccEnableReset, UsbConfig, UsbSel};

use musb_readconf::{Configuration, MusbInstance, regs};

struct SiFliUsbInstance;

impl MusbInstance for SiFliUsbInstance {
    fn regs() -> regs::Usb {
        unsafe { regs::Usb::from_ptr((0x5004_7000) as _ ) }
    }
}


#[embassy_executor::main(entry="cortex_m_rt::entry")]
async fn main(_spawner: Spawner) {
    let mut config = sifli_hal::Config::default();
    // 240MHz Dll1 Freq = (stg + 1) * 24MHz
    config.rcc.dll1 = ConfigOption::Update(DllConfig { enable: true, stg: 9, div2: false });
    config.rcc.usb = ConfigOption::Update(UsbConfig { sel: UsbSel::ClkSys, div: 4 });
    let p = sifli_hal::init(config);
    info!("Hello World from SF32!");
    rcc::test_print_clocks();

    // --- MUSB Configuration Reading ---
    info!("Reading MUSB IP Core Configuration...");

    enable_and_reset::<peripherals::USBC>();
    // HPSYS_CFG.usbcr().modify(|w| {
    //     w.set_usb_en(true);
    // });

    Timer::after_millis(100).await;

    // Call our library's `read` function, passing our MusbInstance implementation.
    let musb_config = Configuration::read::<SiFliUsbInstance>();

    // Print the detailed configuration report using defmt.
    musb_config.print_defmt();

    // --- Original Blinky Logic ---
    info!("Configuration reading complete. Starting LED blinky loop.");

    // SF32LB52-DevKit-LCD LED pin
    let mut led = gpio::Output::new(p.PA26, gpio::Level::Low);
    
    loop {
        info!("led on!");
        led.set_high();
        Timer::after_secs(2).await;

        info!("led off!");
        led.set_low();
        Timer::after_secs(2).await;
    }
}
