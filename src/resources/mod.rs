//! Resources used throughout the urban RPG game
//! Resources are global state that can be accessed by any system

use bevy::prelude::*;
use std::collections::HashMap;

use crate::components::TileType;

// Urban RPG Course - Lesson 1: Tilemap Resources

#[derive(Resource)]
pub struct TilemapAtlas {
    pub texture_atlas: Handle<TextureAtlas>,
    pub tile_size: f32,
    pub atlas_size: (u32, u32),
}

#[derive(Resource)]
pub struct UrbanLevel {
    pub width: u32,
    pub height: u32,
    pub tiles: Vec<Vec<Option<u32>>>, // tile_id, None = empty
    pub tile_mapping: HashMap<u32, TileType>,
}

impl UrbanLevel {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            tiles: vec![vec![None; width as usize]; height as usize],
            tile_mapping: HashMap::new(),
        }
    }
    
    pub fn set_tile(&mut self, x: u32, y: u32, tile_id: u32, tile_type: TileType) {
        if x < self.width && y < self.height {
            self.tiles[y as usize][x as usize] = Some(tile_id);
            self.tile_mapping.insert(tile_id, tile_type);
        }
    }
    
    pub fn get_tile(&self, x: u32, y: u32) -> Option<u32> {
        if x < self.width && y < self.height {
            self.tiles[y as usize][x as usize]
        } else {
            None
        }
    }
    
    pub fn get_tile_type(&self, tile_id: u32) -> Option<&TileType> {
        self.tile_mapping.get(&tile_id)
    }
}

#[derive(Resource)]
pub struct GameCamera {
    pub follow_target: Option<Entity>,
    pub offset: Vec3,
    pub smoothing: f32,
}

impl Default for GameCamera {
    fn default() -> Self {
        Self {
            follow_target: None,
            offset: Vec3::ZERO,
            smoothing: 2.0,
        }
    }
}

#[derive(Resource, Default)]
pub struct GameScore {
    pub points: u32,
    pub high_score: u32,
}

#[derive(Resource)]
pub struct GameSettings {
    pub difficulty: f32,
    pub player_speed: f32,
    pub camera_zoom: f32,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            difficulty: 1.0,
            player_speed: 200.0,
            camera_zoom: 2.0, // 2x zoom for pixel art
        }
    }
}