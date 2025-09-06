#![allow(unused)]

use avian2d::{math::*, prelude::*};
use bevy::{app::App, prelude::*};

use crate::prelude::random_number;

// Lesson 1: Hello Bevy - Your first systems

#[derive(Resource, Default)]
struct FrameCount(u32);

impl FrameCount {
    fn increment(&mut self, value: u32) {
        self.0 += value;
    }

    fn get(&self) -> u32 {
        self.0
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.insert_resource(FrameCount(0))
        .add_systems(Startup, hello_bevy_system)
        .add_systems(Update, frame_counter_system);
}

fn hello_bevy_system() {
    println!("🎮 Hello from Bevy!");
    println!("🚀 Your game development journey begins now!");
    info!("This message uses Bevy's logging system");
    info!("You're running Lesson 1 - Hello Bevy!");
    info!("This is Ted's message");
}

fn frame_counter_system(mut frame_count: ResMut<FrameCount>) {
    frame_count.increment(1);

    // Only print every 60 frames (roughly once per second at 60 FPS)
    if frame_count.0 % 450 == 0 {
        info!(
            "Frame: {} - Systems are running every frame!",
            frame_count.0
        );
    }
}
