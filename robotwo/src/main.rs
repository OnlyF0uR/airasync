#![no_std]
#![no_main]

mod hello_world_program;

use airasync::Node;
use hello_world_program::HelloWorldProgram;

#[unsafe(no_mangle)]
pub extern "C" fn main() -> ! {
    let mut hello_program = HelloWorldProgram::new();
    let mut robo1_node = Node::new("ai-1");

    robo1_node.add_program("hello_world", &mut hello_program);
    robo1_node.run();

    loop {}
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
