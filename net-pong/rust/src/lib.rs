use godot::prelude::*;

mod ball;
mod lobby;
mod paddle;
mod pong;

struct NetPong;

#[gdextension]
unsafe impl ExtensionLibrary for NetPong {}
