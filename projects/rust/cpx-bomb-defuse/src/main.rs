#![cfg_attr(feature = "firmware", no_std)]
#![cfg_attr(feature = "firmware", no_main)]

#[cfg(feature = "firmware")]
compile_error!("Phase 2 will add the CPX HAL firmware entry point.");

#[cfg(not(feature = "firmware"))]
fn main() {}
