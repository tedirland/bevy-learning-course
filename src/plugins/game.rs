#![allow(unused)]

use avian2d::{math::*, prelude::*};
use bevy::{app::App, prelude::*};

use crate::prelude::*;

// Lesson 2: Entity Component System basics

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Startup, (hello_bevy_system, spawn_player))
       .add_systems(Update, movement_system);
}

fn hello_bevy_system() {
    println!("🎮 Lesson 2: Entity Component System!");
    info!("Learning about entities, components, and spawning");
}

fn spawn_player(mut commands: Commands, asset_server: Res<AssetServer>) {
    // Spawn the player entity with multiple components
    commands.spawn((
        // Custom components
        Player,
        Health::new(100.0),
        Velocity(Vec2::new(50.0, 25.0)), // Give it some velocity to see movement
        
        // Bevy's built-in components for rendering
        Sprite {
            image: asset_server.load("textures/bevy.png"),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 1.0),
    ));
    
    // Spawn some moving entities without the Player component
    for i in 0..3 {
        commands.spawn((
            Velocity(Vec2::new(-30.0, i as f32 * 20.0 - 20.0)),
            Health::new(50.0),
            Sprite {
                image: asset_server.load("textures/bevy.png"),
                color: Color::srgb(0.8, 0.3, 0.3), // Tint them red
                ..default()
            },
            Transform::from_xyz(300.0, i as f32 * 100.0 - 100.0, 0.0),
        ));
    }
    
    info!("Player and entities spawned! Watch them move!");
}

fn movement_system(
    time: Res<Time>,
    mut query: Query<(&mut Transform, &Velocity)>,
) {
    for (mut transform, velocity) in &mut query {
        // Move entities based on their velocity
        // Using delta time for frame-rate independent movement
        transform.translation.x += velocity.0.x * time.delta_secs();
        transform.translation.y += velocity.0.y * time.delta_secs();
    }
}
