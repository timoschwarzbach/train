use bevy::prelude::*;

use crate::camera::CameraPlugin;
mod camera;
use crate::demo::DemoPlugin;
mod demo;
mod platform;
mod rail;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, CameraPlugin, DemoPlugin))
        .run();
}
