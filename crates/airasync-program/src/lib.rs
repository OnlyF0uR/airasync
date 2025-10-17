#![no_std]

mod program;
mod status;

pub mod prelude {
    pub use crate::program::Program;
    pub use crate::status::ProgramStatus;
}
