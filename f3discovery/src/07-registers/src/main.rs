#![no_main]
#![no_std]

use aux7::stm32f3xx_hal::hal::blocking::serial::write;
#[allow(unused_imports)]
use aux7::{entry, iprint, iprintln};
use core::ptr::write_volatile;
use cortex_m::asm::delay;

#[entry]
fn main() -> ! {
    aux7::init();

    loop {
        unsafe {
            // A magic address!
            const GPIOE_BSRR: u32 = 0x48001018;
            const CYCLES_PER_MS: u32 = 8_000;

            // Turn on the "North" LED (red)
            // for n in 8..16 {
            //     *(GPIOE_BSRR as *mut u32) = 1 << n;
            //     delay(40 * CYCLES_PER_MS);
            // }
            // for n in 8..16 {
            //     *(GPIOE_BSRR as *mut u32) = 1 << n + 16;
            //     delay(40 * CYCLES_PER_MS);
            // }

            // with violatile
            for n in 8..16 {
                write_volatile(GPIOE_BSRR as *mut u32, 1 << n);
                delay(40 * CYCLES_PER_MS);
            }
            for n in 8..16 {
                write_volatile(GPIOE_BSRR as *mut u32, 1 << (n + 16));
                delay(40 * CYCLES_PER_MS);
            }
        }
    }
}
