// fn main(){
//     println!("Hello world\n"); // a keyword end with ! is actually called macro in Rust
//     return;
// }

#![no_std]
#![no_main]

use panic_halt as _;

use cortex_m_rt::entry;

#[entry]
fn main() -> ! {
    loop {
        // your code goes here
    }
}