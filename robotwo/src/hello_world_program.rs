use airasync_program::prelude::{Program, ProgramStatus};

pub struct HelloWorldProgram {
    counter: u32,
}

impl HelloWorldProgram {
    pub fn new() -> Self {
        Self { counter: 0 }
    }
}

impl Program for HelloWorldProgram {
    fn run(&mut self) -> (ProgramStatus, &'static [u8]) {
        self.counter += 1;

        if self.counter < 10 {
            (ProgramStatus::Ok, b"Hello World!")
        } else {
            (ProgramStatus::Ok, b"Hello World program completed")
        }
    }
}
