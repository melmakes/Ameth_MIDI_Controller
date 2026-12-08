#![no_main]
#![no_std]

use panic_halt as _;

use bsp::hal;
use bsp::pac;
use xiao_m0 as bsp;

use bsp::entry;
use hal::{clock::GenericClockController, delay::Delay, fugit::ExtU32};
use hal::ehal::delay::DelayNs;
use hal::timer::TimerCounter;
use hal::timer_traits::InterruptDrivenTimer;
use pac::{CorePeripherals, Peripherals};

use smart_leds::{RGB8, SmartLedsWrite};

use ws2812_timer_delay as ws2812;

#[entry]
fn main() -> ! {   
   //basic setup for embedded stuff
    let mut peripherals = Peripherals::take().unwrap();
    let core = CorePeripherals::take().unwrap();
    let mut clocks = GenericClockController::with_external_32kosc(
        peripherals.GCLK,
        &mut peripherals.PM,
        &mut peripherals.SYSCTRL,
        &mut peripherals.NVMCTRL,
    );
    //getting pins
    let pins = bsp::Pins::new(peripherals.PORT);

    let mut delay = Delay::new(core.SYST, &mut clocks);

    //doing timers 
    let gclk0 = clocks.gclk0();
    let timer_clock = clocks.tcc2_tc3(&gclk0).unwrap();
    let mut timer = TimerCounter::tc3_(&timer_clock, peripherals.TC3, &mut peripherals.PM);
    timer.start(ExtU32::nanos(334_u32));

    //easier names than referencing pins every time
    let neopixel_pin = pins.a10.into_push_pull_output();
    
    //setting up ws2812 driver
    let mut neopixel = ws2812::Ws2812::new(timer, neopixel_pin);

    //list of fun colors
    let mut data: [RGB8;7] = [RGB8::default();7];
    data[0] = RGB8{r:255,g:0,b:0};//red
    data[1] = RGB8{r:255,g:127,b:0};//orange
    data[2] = RGB8{r:255,g:255,b:0};//yellow
    data[3] = RGB8{r:0,g:255,b:0};//green
    data[4] = RGB8{r:0,g:0,b:255};//blue
    data[5] = RGB8{r:75,g:0,b:130};//indigo
    data[6] = RGB8{r:148,g:0,b:211};//violet
    
    //list of all white
    let empty: [RGB8;7] = [RGB8::default();7];
    
    //ws.mode = 
    loop {

        //writes our designated colors?
        neopixel.write(data.iter().cloned())
            .expect("we need to be able to iterate");
        delay.delay_ms(500_u32);
        //writes white?
        neopixel.write(empty.iter().cloned())
            .expect("we need to be able to iterate after a delay");
        delay.delay_ms(500_u32);
    }
}
