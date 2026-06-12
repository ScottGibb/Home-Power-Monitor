pub mod delays;
pub mod liquid_crystal_screen;
pub mod mock_screen;
pub mod sync_ftdi_screen;
use liquid_crystal::Parallel;
pub type LcdInterface<T> = Parallel<T, T, T, T, T, T, T>;
