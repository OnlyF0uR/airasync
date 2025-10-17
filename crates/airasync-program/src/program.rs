use crate::status::ProgramStatus;

pub trait Program {
    fn run(&mut self) -> (ProgramStatus, &'static [u8]);
}
