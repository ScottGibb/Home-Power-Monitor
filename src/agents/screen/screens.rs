pub mod delays;
#[cfg(feature = "screen")]
pub mod liquid_crystal_screen;
pub mod mock_screen;
#[cfg(feature = "ftdi-screen")]
pub mod sync_ftdi_screen;

#[cfg(any(feature = "screen", feature = "ftdi-screen"))]
use liquid_crystal::Parallel;

#[cfg(any(feature = "screen", feature = "ftdi-screen"))]
pub type LcdInterface<T> = Parallel<T, T, T, T, T, T, T>;
