//! Domain layer - Core business entities, value objects, and domain events
//! This crate contains no external dependencies on frameworks or infrastructure

pub mod entities;
pub mod value_objects;
pub mod enums;
pub mod errors;
pub mod events;

pub use entities::*;
pub use value_objects::*;
pub use enums::*;
pub use errors::*;
pub use events::*;