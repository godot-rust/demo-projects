use godot::prelude::*;

mod main_scene;
mod mob;
mod player;
mod user_interface;

struct SquashTheCreeps;

#[gdextension]
unsafe impl ExtensionLibrary for SquashTheCreeps {}
