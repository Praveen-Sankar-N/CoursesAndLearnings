// #![no_std]
// #![no_main]

// use core::panic::PanicInfo;
// use core::ptr;

// #[unsafe(no_mangle)]
// pub unsafe extern "C" fn reset_handler() -> ! {
//     extern "C" {
//         static mut __sbss: u32;
//         static mut __ebss: u32;
//         static __sidata: u32;
//         static mut __sdata: u32;
//         static mut __edata: u32;
//     }

//     unsafe {
//         let mut bss = ptr::addr_of_mut!(__sbss);
//         let ebss = ptr::addr_of_mut!(__ebss);
//         while bss < ebss {
//             bss.write_volatile(0);
//             bss = bss.add(1);
//         }

//         let mut src = ptr::addr_of!(__sidata);
//         let mut dst = ptr::addr_of_mut!(__sdata);
//         let edata = ptr::addr_of_mut!(__edata);
//         while dst < edata {
//             dst.write_volatile(src.read_volatile());
//             src = src.add(1);
//             dst = dst.add(1);
//         }
//     }

//     loop {
//         core::hint::spin_loop();
//     }
// }

// #[used]
// #[unsafe(link_section = ".vector_table")]
// pub static VECTOR_TABLE: [Option<unsafe extern "C" fn() -> !>; 1] = [
//     Some(reset_handler),
// ];

// #[panic_handler] // When a panic occurs (panic_handler calls this function), this function is called. It will loop indefinitely.
//                  // The panic handler is required when using #![no_std] because the standard library's panic handler is not available.
// fn panic(_info: &PanicInfo) -> ! {
//     loop {
//         core::hint::spin_loop();
//     }
// }
#![no_std]
#![no_main]

use core::panic::PanicInfo;
use core::ptr;

#[repr(C)]
pub union Vector {
    handler: unsafe extern "C" fn() -> !,
    reserved: usize,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn reset_handler() -> ! {
    extern "C" {
        static mut __sbss: u32;
        static mut __ebss: u32;
        static __sidata: u32;
        static mut __sdata: u32;
        static mut __edata: u32;
    }

    unsafe {
        let mut bss = ptr::addr_of_mut!(__sbss);
        let ebss = ptr::addr_of_mut!(__ebss);
        while bss < ebss {
            bss.write_volatile(0);
            bss = bss.add(1);
        }

        let mut src = ptr::addr_of!(__sidata);
        let mut dst = ptr::addr_of_mut!(__sdata);
        let edata = ptr::addr_of_mut!(__edata);
        while dst < edata {
            dst.write_volatile(src.read_volatile());
            src = src.add(1);
            dst = dst.add(1);
        }
    }

    loop {
        core::hint::spin_loop();
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hard_fault_handler() -> ! {
    loop {
        core::hint::spin_loop();
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn default_handler() -> ! {
    loop {
        core::hint::spin_loop();
    }
}

#[used]
#[unsafe(link_section = ".vector_table")]
pub static VECTOR_TABLE: [Vector; 15] = [
    Vector { handler: reset_handler },      // 0x04: Reset
    Vector { handler: default_handler },    // 0x08: NMI
    Vector { handler: hard_fault_handler }, // 0x0C: HardFault
    Vector { handler: default_handler },    // 0x10: MemManage
    Vector { handler: default_handler },    // 0x14: BusFault
    Vector { handler: default_handler },    // 0x18: UsageFault
    Vector { reserved: 0 },                 // 0x1C: Reserved
    Vector { reserved: 0 },                 // 0x20: Reserved
    Vector { reserved: 0 },                 // 0x24: Reserved
    Vector { reserved: 0 },                 // 0x28: Reserved
    Vector { handler: default_handler },    // 0x2C: SVCall
    Vector { handler: default_handler },    // 0x30: DebugMonitor
    Vector { reserved: 0 },                 // 0x34: Reserved
    Vector { handler: default_handler },    // 0x38: PendSV
    Vector { handler: default_handler },    // 0x3C: SysTick
];

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
