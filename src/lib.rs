pub mod icm42688p_defs;
pub mod register_bus;

mod icm42688p;

pub use icm42688p::Icm42688p;
pub use icm42688p_defs::{accel, gyro};
pub use register_bus::RegisterBus;
