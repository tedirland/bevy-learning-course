//! Urban RPG Course - Lesson 1: Tilemap System
//! 
//! This plugin handles loading and rendering urban tilemaps using the Kenney RPG Urban Pack.
//! It demonstrates professional tilemap-based level design patterns.

use bevy::prelude::*;

use crate::{
    components::{Tile, TilePosition, TileType, Solid},
    resources::{TilemapAtlas, UrbanLevel},
};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Startup, (
        load_tilemap_assets,
        setup_urban_level,
    ).chain()) // Chain ensures assets load before level setup
    .add_systems(Update, render_tilemap_system);
}

/// Load the urban tilemap texture atlas
/// 
/// This system loads the Kenney urban tilemap and creates a texture atlas.
/// The atlas allows us to efficiently render many tiles using a single texture.
fn load_tilemap_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut texture_atlases: ResMut<Assets<TextureAtlas>>,
) {
    info!("🏙️ Loading urban tilemap assets...");
    
    // Load the packed tilemap texture
    let texture_handle = asset_server.load("kenney_rpg-urban-pack/Tilemap/tilemap_packed.png");
    
    // Create texture atlas
    // Based on tilemap.txt: 16px tiles with 1px spacing
    // The packed tilemap is arranged in a grid
    let texture_atlas = TextureAtlas::from_grid(
        texture_handle,
        UVec2::splat(16), // Each tile is 16x16 pixels
        22, // 22 columns (estimated from the pack)
        22, // 22 rows (estimated from the pack) 
        Some(UVec2::splat(1)), // 1px spacing between tiles
        None, // No offset
    );
    
    let atlas_handle = texture_atlases.add(texture_atlas);
    
    // Store the atlas resource for use in other systems
    commands.insert_resource(TilemapAtlas {
        texture_atlas: atlas_handle,
        tile_size: 16.0, // 16px tiles
        atlas_size: (22, 22),
    });
    
    info!("✅ Urban tilemap assets loaded!");
}

/// Create a simple urban level for demonstration
/// 
/// This creates a basic street scene with buildings, demonstrating different tile types
/// and how to organize level data.
fn setup_urban_level(mut commands: Commands) {
    info!("🏗️ Building urban level...");
    
    // Create a simple level: 20x15 tiles
    let mut level = UrbanLevel::new(20, 15);
    
    // Define our tile mapping (these IDs correspond to tiles in the Kenney pack)
    // Note: You'll need to adjust these IDs based on the actual tilemap layout
    let ground_tile = 0;   // Basic ground tile
    let wall_tile = 22;    // Wall/building tile  
    let street_tile = 44;  // Street tile
    let building_tile = 66; // Building tile
    
    // Build a simple urban scene
    for y in 0..15 {
        for x in 0..20 {
            let tile_id = if y < 3 {
                // Bottom rows: street
                street_tile
            } else if y < 8 && (x < 5 || x > 15) {
                // Building areas on sides
                building_tile
            } else if y < 8 {
                // Middle area: walkable ground
                ground_tile
            } else {
                // Top area: more buildings
                if x % 4 == 0 || x % 4 == 1 {
                    building_tile
                } else {
                    ground_tile
                }
            };
            
            let tile_type = match tile_id {
                _ if tile_id == street_tile => TileType::Street,
                _ if tile_id == building_tile => TileType::Building,
                _ if tile_id == wall_tile => TileType::Wall,
                _ => TileType::Ground,
            };
            
            level.set_tile(x, y, tile_id, tile_type);
        }
    }
    
    commands.insert_resource(level);
    info!("🏙️ Urban level ready!");
}

/// Render the tilemap by spawning tile entities
/// 
/// This system reads the level data and creates sprite entities for each tile.
/// In a production game, you'd use more efficient tilemap rendering, but this
/// approach is educational and shows the ECS patterns clearly.
fn render_tilemap_system(
    mut commands: Commands,
    tilemap_atlas: Option<Res<TilemapAtlas>>,
    level: Option<Res<UrbanLevel>>,
    mut rendered: Local<bool>, // Only render once
) {
    // Only run once when both resources are available
    if *rendered {
        return;
    }
    
    let Some(atlas) = tilemap_atlas else {
        return;
    };
    
    let Some(level) = level else {
        return;
    };
    
    info!("🎨 Rendering urban tilemap...");
    
    let tile_size = atlas.tile_size;
    
    // Spawn tile entities
    for y in 0..level.height {
        for x in 0..level.width {
            if let Some(tile_id) = level.get_tile(x, y) {
                let world_pos = Vec3::new(
                    (x as f32 - level.width as f32 / 2.0) * tile_size,
                    (y as f32 - level.height as f32 / 2.0) * tile_size,
                    0.0,
                );
                
                // Determine if tile is solid (for future collision detection)
                let tile_type = level.get_tile_type(tile_id).unwrap_or(&TileType::Ground);
                let is_solid = matches!(tile_type, TileType::Building | TileType::Wall);
                
                let mut entity_commands = commands.spawn((
                    Sprite {
                        image: atlas.texture_atlas.clone(),
                        texture_atlas: Some(TextureAtlas {
                            layout: atlas.texture_atlas.clone(),
                            index: tile_id as usize,
                        }),
                        ..default()
                    },
                    Transform::from_translation(world_pos),
                    Tile {
                        tile_type: tile_type.clone(),
                        tile_id,
                    },
                    TilePosition::new(x as i32, y as i32),
                ));
                
                // Add Solid component for collision detection
                if is_solid {
                    entity_commands.insert(Solid);
                }
            }
        }
    }
    
    *rendered = true;
    info!("✅ Urban tilemap rendered! {} tiles loaded", 
          level.width * level.height);
}