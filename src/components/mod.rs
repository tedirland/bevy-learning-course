//! Components used within this project. Consider importing components using
//! the `crate::prelude::*` method instead of directly referencing the
//! `components` module.

use bevy::prelude::*;

// Urban RPG Course - Lesson 1: Tilemap Components

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct Velocity(pub Vec2);

#[derive(Component)]
pub struct PlayerController {
    pub speed: f32,
    pub acceleration: f32,
    pub friction: f32,
}

#[derive(Component)]  
pub struct Health {
    pub current: f32,
    pub maximum: f32,
}

impl Health {
    pub fn new(max_health: f32) -> Self {
        Self {
            current: max_health,
            maximum: max_health,
        }
    }
    
    pub fn is_alive(&self) -> bool {
        self.current > 0.0
    }
}

// Urban Tilemap Components

#[derive(Component)]
pub struct Tile {
    pub tile_type: TileType,
    pub tile_id: u32,
}

#[derive(Clone, PartialEq)]
pub enum TileType {
    Ground,
    Wall,
    Building,
    Street,
    Decoration,
    Interactive,
}

#[derive(Component)]
pub struct TilePosition {
    pub x: i32,
    pub y: i32,
}

impl TilePosition {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
    
    pub fn to_world_pos(&self, tile_size: f32) -> Vec3 {
        Vec3::new(
            self.x as f32 * tile_size,
            self.y as f32 * tile_size,
            0.0,
        )
    }
}

#[derive(Component)]
pub struct Solid;

#[derive(Component)]
pub struct Interactive {
    pub interaction_type: InteractionType,
}

#[derive(Clone)]
pub enum InteractionType {
    Door,
    Switch,
    Collectible,
    NPC,
}
