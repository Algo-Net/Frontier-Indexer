pub mod character;
pub mod core;
pub mod creation;
pub mod currency;
pub mod generic_module;
pub mod inventory;
pub mod killmail;
pub mod metadata;
pub mod power;
pub mod variant;

pub use character::*;
pub use core::*;
pub use creation::*;
pub use currency::*;
pub use generic_module::*;
pub use inventory::*;
pub use killmail::*;
pub use metadata::*;
pub use power::*;
pub use variant::*;

pub fn is_newer(incoming: (i64, u64), current: (i64, u64)) -> bool {
    incoming >= current
}
