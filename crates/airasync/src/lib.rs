#![no_std]

pub mod prelude {
    pub use crate::Node;
}

/// Represents a single robot node
pub struct Node<'a> {
    pub id: &'static str,
    pub programs: heapless::Vec<&'a mut dyn airasync_program::prelude::Program, 16>,
    pub program_registry: heapless::index_map::FnvIndexMap<&'static str, usize, 16>,
}

impl<'a> Node<'a> {
    /// Initializes a node with the given ID
    pub fn new(id: &'static str) -> Self {
        // Setup network, program scheduler, compute layer, etc.
        // This hooks into the underlying crates automatically
        Node {
            id,
            programs: heapless::Vec::new(),
            program_registry: heapless::index_map::FnvIndexMap::new(),
        }
    }

    pub fn add_program(
        &mut self,
        signature: &'static str,
        program: &'a mut dyn airasync_program::prelude::Program,
    ) {
        let index = self.programs.len();
        let _ = self.programs.push(program);
        let _ = self.program_registry.insert(signature, index);
    }

    /// Get a program by its signature
    pub fn get_program(
        &mut self,
        signature: &'static str,
    ) -> Option<&mut &'a mut dyn airasync_program::prelude::Program> {
        self.program_registry
            .get(signature)
            .and_then(|&index| self.programs.get_mut(index))
    }

    /// Starts the node main loop
    pub fn run(&mut self) {
        // Main node running
        loop {}
    }
}
