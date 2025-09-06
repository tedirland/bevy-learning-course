// 🏙️ Lesson 1 Implementation Template
// Copy the relevant sections to your project files as you work through the lesson

// ============================================================================
// src/components/mod.rs - Component Definitions
// ============================================================================

use bevy::prelude::*;

// TODO: Implement Tile component
#[derive(Component, Debug, Clone, Copy)]
pub struct Tile {
    // HINT: What data does each tile need to store?
    // pub tile_type: ???,
    // pub tile_id: ???,
}

// TODO: Define TileType enum
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TileType {
    // HINT: What different types of urban tiles do we need?
    // Ground, ???, ???, ???, ???,
}

// TODO: Implement position component for tiles
#[derive(Component, Debug)]
pub struct TilePosition {
    // HINT: Grid coordinates
    // pub x: ???,
    // pub y: ???,
}

// TODO: Marker component for solid tiles
// HINT: Use a unit struct with derive(Component)

// TODO: Player components
#[derive(Component, Debug)]
pub struct Player;

#[derive(Component, Debug)]
pub struct PlayerController {
    // HINT: What parameters control player movement?
    // pub speed: ???,
    // pub acceleration: ???,
    // pub friction: ???,
}

// TODO: Velocity component
#[derive(Component, Debug)]
pub struct Velocity(pub Vec2);

// TODO: Health component
#[derive(Component, Debug)]
pub struct Health {
    // HINT: Current and maximum health
    // pub current: ???,
    // pub max: ???,
}

impl Health {
    pub fn new(max: f32) -> Self {
        // TODO: Initialize with full health
        Self {
            // current: ???,
            // max: ???,
        }
    }
}

// ============================================================================
// src/resources/mod.rs - Resource Definitions  
// ============================================================================

use bevy::prelude::*;
use crate::components::TileType;

// TODO: Implement TilemapAtlas resource
#[derive(Resource, Debug)]
pub struct TilemapAtlas {
    // HINT: Handle to texture atlas, tile size, atlas dimensions
    // pub texture_atlas: Handle<???>,
    // pub tile_size: ???,
    // pub atlas_size: ???,
}

// TODO: Implement UrbanLevel resource
#[derive(Resource, Debug)]
pub struct UrbanLevel {
    // HINT: Level dimensions and tile data
    // pub width: ???,
    // pub height: ???,
    // pub tiles: Vec<Vec<???>>,
    // pub tile_size: ???,
}

impl Default for UrbanLevel {
    fn default() -> Self {
        Self {
            // TODO: Sensible default values
            // width: ???,
            // height: ???,
            // tiles: vec![vec![???; ???]; ???],
            // tile_size: ???,
        }
    }
}

// TODO: Implement GameCamera resource
#[derive(Resource, Debug)]
pub struct GameCamera {
    // HINT: Target entity, offset, smoothing factor
    // pub follow_target: Option<???>,
    // pub offset: ???,
    // pub smoothing: ???,
}

impl Default for GameCamera {
    fn default() -> Self {
        Self {
            // TODO: Default camera settings
            // follow_target: ???,
            // offset: ???,
            // smoothing: ???,
        }
    }
}

// TODO: Implement GameSettings resource
#[derive(Resource, Debug)]
pub struct GameSettings {
    // HINT: Game configuration values
    // pub difficulty: ???,
    // pub player_speed: ???,
    // pub camera_zoom: ???,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            // TODO: Reasonable defaults
            // difficulty: ???,
            // player_speed: ???,
            // camera_zoom: ???,
        }
    }
}

// ============================================================================
// src/plugins/tilemap.rs - Tilemap Plugin Implementation
// ============================================================================

use bevy::prelude::*;
use crate::{
    components::*,
    resources::*,
};

pub struct TilemapPlugin;

impl Plugin for TilemapPlugin {
    fn build(&self, app: &mut App) {
        app
            // TODO: Initialize resources
            // HINT: Use .init_resource::<ResourceName>()
            
            // TODO: Add startup systems
            // HINT: Use .add_systems(Startup, (system1, system2.after(system1)))
            
            // TODO: Add update systems
            // HINT: Use .add_systems(Update, (system1, system2))
            ;
    }
}

// TODO: Implement asset loading system
fn load_tilemap_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut texture_atlases: ResMut<Assets<TextureAtlas>>,
) {
    info!("Loading tilemap assets...");
    
    // TODO: Load texture from assets/kenney_rpg-urban-pack/Tilemap/tilemap_packed.png
    // HINT: Use asset_server.load("path")
    let texture_handle = /* YOUR CODE HERE */;
    
    // TODO: Create TextureAtlas 
    // HINT: TextureAtlas::from_grid(texture, tile_size, columns, rows, padding, offset)
    // Kenney urban pack specs: 22x22 tiles, 16px each, 1px spacing
    let texture_atlas = /* YOUR CODE HERE */;
    
    let texture_atlas_handle = texture_atlases.add(texture_atlas);
    
    // TODO: Store in resource
    // HINT: Use commands.insert_resource()
    
    info!("Tilemap assets loaded successfully");
}

// TODO: Implement level setup system
fn setup_urban_level(
    mut urban_level: ResMut<UrbanLevel>,
) {
    info!("Setting up urban level...");
    
    let width = 20;
    let height = 15;
    
    // TODO: Initialize tile grid
    // HINT: vec![vec![TileType::Ground; width]; height]
    let mut tiles = /* YOUR CODE HERE */;
    
    // TODO: Add horizontal streets
    // HINT: Use nested loops or direct indexing
    // Make streets at rows 7 and 12
    
    // TODO: Add vertical streets  
    // HINT: Make streets at columns 10 and 15
    
    // TODO: Add building blocks
    // HINT: Use nested loops to fill rectangular areas
    // Suggested locations:
    // - Top-left: rows 2-5, cols 2-7
    // - Top-right: rows 2-5, cols 12-17
    // - Bottom: rows 9-11, cols 5-14
    
    // TODO: Add decorations
    // HINT: Place individual decoration tiles at strategic locations
    
    // TODO: Update resource
    urban_level.width = width as i32;
    urban_level.height = height as i32;
    urban_level.tiles = tiles;
    
    info!("Urban level layout created: {}x{}", width, height);
}

// TODO: Implement tilemap rendering system
fn render_tilemap_system(
    mut commands: Commands,
    tilemap_atlas: Option<Res<TilemapAtlas>>,
    urban_level: Res<UrbanLevel>,
    existing_tiles: Query<Entity, With<Tile>>,
) {
    // TODO: Only run once when assets are loaded and no tiles exist
    // HINT: Check if tilemap_atlas.is_some() && existing_tiles.is_empty()
    
    // TODO: Get atlas reference
    let atlas = /* YOUR CODE HERE */;
    
    info!("Rendering tilemap...");
    
    // TODO: Iterate through all tiles
    // HINT: Use enumerate() to get row and column indices
    for (row, tile_row) in /* YOUR CODE HERE */ {
        for (col, tile_type) in /* YOUR CODE HERE */ {
            
            // TODO: Map tile type to atlas index
            // HINT: Use match statement
            let atlas_index = match tile_type {
                // TileType::Ground => ???,
                // TileType::Street => ???,
                // TileType::Building => ???,
                // TileType::Wall => ???,
                // TileType::Decoration => ???,
            };
            
            // TODO: Calculate world position
            // HINT: Center tiles around origin
            // (col - width/2) * tile_size for X
            // (row - height/2) * tile_size for Y (negate Y for correct orientation)
            let world_x = /* YOUR CODE HERE */;
            let world_y = /* YOUR CODE HERE */;
            
            // TODO: Spawn tile entity
            // HINT: Use commands.spawn() with a tuple of components
            let tile_entity = commands.spawn((
                // Tile component
                // TilePosition component  
                // SpriteSheetBundle
                // Name component
            )).id();
            
            // TODO: Add Solid component for buildings and walls
            // HINT: Use matches!() macro and commands.entity().insert()
        }
    }
    
    info!("Tilemap rendering complete!");
}

// TODO: Implement camera update system
fn update_camera_system(
    game_camera: Res<GameCamera>,
    player_query: Query<&Transform, (With<Player>, Without<Camera>)>,
    mut camera_query: Query<&mut Transform, (With<Camera>, Without<Player>)>,
    time: Res<Time>,
) {
    // TODO: Get camera target entity
    // HINT: Use pattern matching on Option
    
    // TODO: Get player and camera transforms
    // HINT: Use query.get() methods with error handling
    
    // TODO: Calculate target position with offset
    // HINT: player_position + camera_offset.extend(0.0)
    
    // TODO: Smooth camera movement
    // HINT: Use Vec3::lerp() with smoothing factor and delta time
}

// ============================================================================
// src/plugins/game.rs - Player Systems (Add to existing GamePlugin)
// ============================================================================

// Add to GamePlugin::build() method:
/*
impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app
            // TODO: Add TilemapPlugin
            .add_plugins(/* YOUR CODE HERE */)
            
            .add_systems(Startup, (
                spawn_player,
                setup_camera,
            ))
            .add_systems(Update, (
                player_movement_system,
                camera_follow_system,
            ));
    }
}
*/

// TODO: Implement player spawning system
fn spawn_player(
    mut commands: Commands,
    mut game_camera: ResMut<GameCamera>,
) {
    info!("Spawning player character...");
    
    // TODO: Spawn player entity with components
    let player_entity = commands.spawn((
        // Player marker
        // Health component
        // PlayerController component
        // Velocity component
        // SpriteBundle (blue colored sprite)
        // Transform (at origin with Z=1)
        // Name component
    )).id();
    
    // TODO: Set camera target
    // HINT: game_camera.follow_target = Some(player_entity);
    
    info!("Player spawned at origin");
}

// TODO: Implement camera setup system
fn setup_camera(
    mut commands: Commands,
) {
    // TODO: Spawn 2D camera
    // HINT: Camera2dBundle with OrthographicProjection scale for zoom
    
    info!("Game camera initialized");
}

// TODO: Implement player movement system
fn player_movement_system(
    time: Res<Time>,
    input: Res<ButtonInput<KeyCode>>,
    mut player_query: Query<
        (&mut Transform, &mut Velocity, &PlayerController),
        With<Player>
    >,
) {
    for (mut transform, mut velocity, controller) in player_query.iter_mut() {
        // TODO: Handle input
        let mut input_vector = Vec2::ZERO;
        
        // HINT: Check input.pressed() for WASD and arrow keys
        // if input.pressed(KeyCode::KeyA) { ... }
        
        // TODO: Normalize diagonal movement
        // HINT: Check if input_vector.length() > 0.0 and normalize
        
        // TODO: Calculate target velocity
        // HINT: input_vector * controller.speed
        
        // TODO: Apply acceleration/friction
        // HINT: Use move_towards() with appropriate acceleration
        
        // TODO: Update position
        // HINT: transform.translation += velocity * time.delta_seconds()
    }
}

// TODO: Implement camera follow system  
fn camera_follow_system(
    game_camera: Res<GameCamera>,
    player_query: Query<&Transform, (With<Player>, Without<Camera>)>,
    mut camera_query: Query<&mut Transform, (With<Camera>, Without<Player>)>,
    time: Res<Time>,
) {
    // TODO: Get components with error handling
    // HINT: Use pattern matching and early returns
    
    // TODO: Calculate smooth camera movement
    // HINT: Use lerp with camera smoothing and delta time
}

// ============================================================================
// CHALLENGE TEMPLATES
// ============================================================================

// Challenge 1: Enhanced Urban Layout
/*
fn create_enhanced_urban_layout() -> Vec<Vec<TileType>> {
    // TODO: Create a more interesting city layout
    // Requirements:
    // 1. At least 3 different building sizes
    // 2. Park areas with different ground
    // 3. River or canal feature
    // 4. Strategic decorative elements
    
    // STARTER CODE:
    let width = 25; // Larger city
    let height = 20;
    let mut tiles = vec![vec![TileType::Ground; width]; height];
    
    // TODO: Your creative city design here!
    
    tiles
}
*/

// Challenge 2: Collision System
/*
fn player_collision_system(
    urban_level: Res<UrbanLevel>,
    mut player_query: Query<(&mut Transform, &mut Velocity), With<Player>>,
    tile_query: Query<(&Tile, &TilePosition), With<Solid>>,
) {
    // TODO: Implement tile-based collision
    // HINT: Convert player position to tile coordinates
    // HINT: Check surrounding tiles for Solid component  
    // HINT: Prevent movement into solid tiles
}
*/

// Challenge 3: Interactive Elements
/*
#[derive(Component)]
pub struct Interactive {
    pub interaction_type: InteractionType,
    pub range: f32,
    pub is_active: bool,
}

#[derive(Debug, Clone)]
pub enum InteractionType {
    StreetLamp,
    Door { is_open: bool },
    InfoSign { message: String },
}

fn interaction_system(
    player_query: Query<&Transform, With<Player>>,
    mut interactive_query: Query<
        (&Transform, &mut Interactive, &mut TextureAtlasSprite),
        Without<Player>
    >,
) {
    // TODO: Check distance between player and interactive objects
    // TODO: Update interactive states based on proximity
    // TODO: Change sprites/colors for visual feedback
}
*/

// Challenge 4: Minimap System
/*
#[derive(Component)]
pub struct Minimap;

#[derive(Component)]  
pub struct MinimapTile {
    pub world_position: Vec2,
    pub tile_type: TileType,
}

fn setup_minimap_ui(mut commands: Commands) {
    // TODO: Create UI overlay for minimap
    // HINT: Use NodeBundle with appropriate styling
}

fn update_minimap_system(
    player_query: Query<&Transform, With<Player>>,
    // TODO: Add necessary query parameters for minimap updates
) {
    // TODO: Update player position indicator on minimap
}

fn toggle_minimap_system(
    input: Res<ButtonInput<KeyCode>>,
    mut minimap_query: Query<&mut Visibility, With<Minimap>>,
) {
    // TODO: Show/hide minimap when M key is pressed
    // HINT: Use input.just_pressed() and toggle Visibility
}
*/

// ============================================================================
// TESTING HELPERS
// ============================================================================

/*
// Add these to your systems for debugging:

fn debug_player_position(
    player_query: Query<&Transform, With<Player>>,
) {
    for transform in player_query.iter() {
        println!("Player position: {:?}", transform.translation);
    }
}

fn debug_tile_count(
    tile_query: Query<(), With<Tile>>,
) {
    println!("Total tiles rendered: {}", tile_query.iter().count());
}

fn debug_camera_position(
    camera_query: Query<&Transform, With<Camera>>,
) {
    for transform in camera_query.iter() {
        println!("Camera position: {:?}", transform.translation);
    }
}
*/