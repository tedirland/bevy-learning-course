#![allow(unused)]

//! Urban RPG Course - Lesson 1: Game Systems
//! 
//! This module contains the core game logic for our urban RPG platformer.
//! In Lesson 1, we focus on:
//! - Setting up the game world with tilemaps
//! - Spawning a basic player character 
//! - Camera follow system
//! - Basic movement and world interaction

use bevy::{app::App, prelude::*};

use crate::prelude::*;

pub(crate) fn plugin(app: &mut App) {
    app
        // Initialize game resources
        .init_resource::<GameCamera>()
        .init_resource::<GameSettings>()
        
        // Startup systems - run once at game start
        .add_systems(Startup, (
            setup_urban_game,
            spawn_player.after(setup_urban_game),
        ))
        
        // Update systems - run every frame
        .add_systems(Update, (
            basic_player_movement,
            camera_follow_system,
            debug_info_system,
        ));
}

/// Setup the urban RPG game world
/// 
/// This system initializes the game state and provides information about
/// what the player can expect in this lesson.
fn setup_urban_game(mut camera: ResMut<GameCamera>) {
    info!("🏙️ Urban RPG Platformer - Lesson 1");
    info!("=================================");
    info!("🎯 Learning Objectives:");
    info!("  • Understand tilemap-based world creation");
    info!("  • Learn about texture atlases and efficient rendering");
    info!("  • Explore camera systems and world navigation");
    info!("  • Practice component-based entity design");
    info!("");
    info!("🎮 Controls (coming in Lesson 2):");
    info!("  • WASD / Arrow Keys - Move player");
    info!("  • Mouse - Look around");
    info!("");
    info!("📚 What's happening:");
    info!("  • Urban tilemap is being generated from Kenney assets");
    info!("  • Player character spawned in the city");
    info!("  • Camera system following player movement");
    info!("  • Basic movement system active");
    info!("");
    
    // Configure camera to follow player (will be set when player spawns)
    camera.smoothing = 3.0; // Smooth camera following
    camera.offset = Vec3::new(0.0, 0.0, 999.9); // Z offset for proper layering
}

/// Spawn the player character in the urban world
/// 
/// This creates our main character entity with all the components needed
/// for basic functionality. The player starts with basic urban RPG components.
fn spawn_player(
    mut commands: Commands, 
    asset_server: Res<AssetServer>,
    mut camera: ResMut<GameCamera>,
    settings: Res<GameSettings>,
) {
    info!("👤 Spawning player character...");
    
    // Spawn player entity with urban RPG components
    let player_entity = commands.spawn((
        // Identity components
        Player,
        
        // RPG stats (basic starting stats)
        Health::new(100.0),
        PlayerController {
            speed: settings.player_speed,
            acceleration: 800.0,
            friction: 600.0,
        },
        
        // Movement components
        Velocity(Vec2::ZERO),
        
        // Visual components - using Bevy logo as placeholder
        // In Lesson 2, we'll replace this with proper character sprites
        Sprite {
            image: asset_server.load("textures/bevy.png"),
            color: Color::srgb(0.2, 0.8, 1.0), // Cyan tint for player
            ..default()
        },
        
        // Transform - start player in center of urban world
        Transform::from_xyz(0.0, 0.0, 10.0), // Higher Z for proper layering above tiles
        
        // Name for debugging
        Name::new("Player"),
    )).id();
    
    // Configure camera to follow this player
    camera.follow_target = Some(player_entity);
    
    info!("✅ Player spawned! Entity ID: {:?}", player_entity);
    info!("🎮 Player starting stats:");
    info!("  • Health: 100 HP");
    info!("  • Speed: {} units/sec", settings.player_speed);
    info!("  • Position: Center of urban world");
}

/// Basic player movement system
/// 
/// This provides simple keyboard movement for the player character.
/// In Lesson 2, we'll expand this with proper animation and more sophisticated
/// input handling.
fn basic_player_movement(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut player_query: Query<(&mut Transform, &mut Velocity, &PlayerController), With<Player>>,
) {
    for (mut transform, mut velocity, controller) in &mut player_query {
        let mut input_vector = Vec2::ZERO;
        
        // Gather input - WASD and arrow keys
        if keyboard_input.pressed(KeyCode::KeyW) || keyboard_input.pressed(KeyCode::ArrowUp) {
            input_vector.y += 1.0;
        }
        if keyboard_input.pressed(KeyCode::KeyS) || keyboard_input.pressed(KeyCode::ArrowDown) {
            input_vector.y -= 1.0;
        }
        if keyboard_input.pressed(KeyCode::KeyA) || keyboard_input.pressed(KeyCode::ArrowLeft) {
            input_vector.x -= 1.0;
        }
        if keyboard_input.pressed(KeyCode::KeyD) || keyboard_input.pressed(KeyCode::ArrowRight) {
            input_vector.x += 1.0;
        }
        
        // Normalize input to prevent faster diagonal movement
        if input_vector.length() > 0.0 {
            input_vector = input_vector.normalize();
        }
        
        // Apply movement with acceleration/deceleration
        let target_velocity = input_vector * controller.speed;
        let velocity_diff = target_velocity - velocity.0;
        
        if input_vector.length() > 0.0 {
            // Accelerate towards target velocity
            let acceleration = controller.acceleration * time.delta_secs();
            velocity.0 += velocity_diff.normalize_or_zero() * acceleration.min(velocity_diff.length());
        } else {
            // Apply friction when no input
            let friction = controller.friction * time.delta_secs();
            let friction_force = velocity.0.normalize_or_zero() * friction;
            
            if velocity.0.length() > friction {
                velocity.0 -= friction_force;
            } else {
                velocity.0 = Vec2::ZERO;
            }
        }
        
        // Apply velocity to position
        transform.translation.x += velocity.0.x * time.delta_secs();
        transform.translation.y += velocity.0.y * time.delta_secs();
        
        // Keep player in reasonable bounds (rough city limits)
        // In Lesson 3, we'll replace this with proper collision detection
        transform.translation.x = transform.translation.x.clamp(-400.0, 400.0);
        transform.translation.y = transform.translation.y.clamp(-300.0, 300.0);
    }
}

/// Camera follow system
/// 
/// This system makes the camera smoothly follow the player around the urban world.
/// It demonstrates how to create smooth camera movement that feels natural.
fn camera_follow_system(
    camera_config: Res<GameCamera>,
    settings: Res<GameSettings>,
    time: Res<Time>,
    player_query: Query<&Transform, (With<Player>, Without<Camera>)>,
    mut camera_query: Query<&mut Transform, (With<Camera>, Without<Player>)>,
) {
    let Some(target_entity) = camera_config.follow_target else {
        return; // No target to follow
    };
    
    let Ok(player_transform) = player_query.get(target_entity) else {
        return; // Target entity doesn't exist or doesn't have Transform
    };
    
    let Ok(mut camera_transform) = camera_query.get_single_mut() else {
        return; // No camera found
    };
    
    // Calculate target camera position
    let target_position = player_transform.translation + camera_config.offset;
    
    // Smooth camera movement using lerp
    let smoothing = camera_config.smoothing * time.delta_secs();
    camera_transform.translation = camera_transform.translation.lerp(target_position, smoothing);
    
    // Apply camera zoom
    camera_transform.scale = Vec3::splat(1.0 / settings.camera_zoom);
}

/// Debug information system
/// 
/// This system provides helpful debug information about the current game state.
/// It runs periodically to avoid spamming the console.
fn debug_info_system(
    time: Res<Time>,
    mut last_debug_time: Local<f32>,
    player_query: Query<(&Transform, &Velocity, &Health), With<Player>>,
    camera_query: Query<&Transform, (With<Camera>, Without<Player>)>,
    tile_query: Query<(), With<Tile>>,
) {
    // Only print debug info every 2 seconds
    if time.elapsed_secs() - *last_debug_time < 2.0 {
        return;
    }
    *last_debug_time = time.elapsed_secs();
    
    if let Ok((player_transform, velocity, health)) = player_query.get_single() {
        let tile_count = tile_query.iter().count();
        let camera_pos = camera_query.get_single()
            .map(|t| t.translation)
            .unwrap_or(Vec3::ZERO);
        
        info!("🔍 Debug Info:");
        info!("  📍 Player Position: ({:.1}, {:.1})", 
              player_transform.translation.x, player_transform.translation.y);
        info!("  🚀 Player Velocity: ({:.1}, {:.1})", velocity.0.x, velocity.0.y);
        info!("  💖 Player Health: {:.0}/{:.0}", health.current, health.maximum);
        info!("  📹 Camera Position: ({:.1}, {:.1})", camera_pos.x, camera_pos.y);
        info!("  🏗️ Tiles Rendered: {}", tile_count);
        info!("  ⏱️ Game Time: {:.1}s", time.elapsed_secs());
    }
}

// Helper functions and utilities

/// Calculate distance between two positions
#[allow(dead_code)]
fn distance_between(a: Vec3, b: Vec3) -> f32 {
    (a - b).length()
}

/// Check if a point is within bounds
#[allow(dead_code)]
fn is_within_bounds(position: Vec3, bounds: Vec2) -> bool {
    position.x.abs() <= bounds.x && position.y.abs() <= bounds.y
}

/*
📚 LESSON 1 LEARNING NOTES:

This lesson demonstrates several key Bevy concepts:

1. **Plugin Organization**: How to structure game logic in plugins
2. **Resource Management**: Using GameCamera and GameSettings as global state
3. **System Ordering**: Using .after() to ensure proper initialization order
4. **Component Composition**: Player entity built from multiple components
5. **Query Patterns**: Different ways to query and filter entities
6. **Frame-rate Independence**: Using Time::delta_secs() for smooth movement
7. **Debug Systems**: How to create helpful development tools

Next Lesson Preview:
- Proper character sprites and animation
- Enhanced input handling with buffering
- Sprite atlas loading and management
- Animation state machines
- More sophisticated movement physics

Try This:
- Experiment with different PlayerController values
- Modify the camera smoothing and offset
- Add more debug information to the debug_info_system
- Try changing the player bounds in basic_player_movement
*/