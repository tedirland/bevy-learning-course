# 🏙️ Lesson 1: Step-by-Step Implementation Guide
**Tilemap World Setup - Urban RPG Course**

**Branch:** `bevy-course-urban-rpg-01`

---

## 📋 Before You Start

### Prerequisites Checklist
- [ ] Completed basic Bevy course or equivalent knowledge
- [ ] Rust toolchain installed with nightly version
- [ ] Project running with `cargo run --features dev`
- [ ] Assets extracted to `assets/` directory

### Expected Time Investment
- **Core Implementation**: 45-60 minutes
- **Challenges & Extensions**: 30-45 minutes
- **Total**: 1.5-2 hours

---

## 🎯 Part 1: Foundation Setup (15 minutes)

### Step 1.1: Create Tilemap Components

**File:** `src/components/mod.rs`

**What you're building:** Component definitions for tilemap entities

```rust
// Add these imports at the top
use bevy::prelude::*;

// TODO: Add these components to your existing components
#[derive(Component, Debug, Clone, Copy)]
pub struct Tile {
    pub tile_type: TileType,
    pub tile_id: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TileType {
    Ground,
    Wall,
    Building,
    Street,
    Decoration,
}

#[derive(Component, Debug)]
pub struct TilePosition {
    pub x: i32,
    pub y: i32,
}

#[derive(Component, Debug)]
pub struct Solid; // Marker for collision detection

// Player components
#[derive(Component, Debug)]
pub struct Player;

#[derive(Component, Debug)]
pub struct PlayerController {
    pub speed: f32,
    pub acceleration: f32,
    pub friction: f32,
}

#[derive(Component, Debug)]
pub struct Velocity(pub Vec2);

#[derive(Component, Debug)]
pub struct Health {
    pub current: f32,
    pub max: f32,
}

impl Health {
    pub fn new(max: f32) -> Self {
        Self { current: max, max }
    }
}
```

**🧪 Test Step 1.1:**
```bash
cargo check
# Should compile without errors
```

---

### Step 1.2: Create Tilemap Resources

**File:** `src/resources/mod.rs`

**What you're building:** Global state for tilemap management

```rust
// Add these imports
use bevy::prelude::*;
use crate::components::TileType;

// TODO: Add these resources
#[derive(Resource, Debug)]
pub struct TilemapAtlas {
    pub texture_atlas: Handle<TextureAtlas>,
    pub tile_size: Vec2,
    pub atlas_size: UVec2,
}

#[derive(Resource, Debug)]
pub struct UrbanLevel {
    pub width: i32,
    pub height: i32,
    pub tiles: Vec<Vec<TileType>>,
    pub tile_size: f32,
}

impl Default for UrbanLevel {
    fn default() -> Self {
        Self {
            width: 20,
            height: 15,
            tiles: vec![vec![TileType::Ground; 20]; 15],
            tile_size: 16.0,
        }
    }
}

#[derive(Resource, Debug)]
pub struct GameCamera {
    pub follow_target: Option<Entity>,
    pub offset: Vec2,
    pub smoothing: f32,
}

impl Default for GameCamera {
    fn default() -> Self {
        Self {
            follow_target: None,
            offset: Vec2::ZERO,
            smoothing: 2.0,
        }
    }
}

#[derive(Resource, Debug)]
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
            camera_zoom: 1.0,
        }
    }
}
```

**🧪 Test Step 1.2:**
```bash
cargo check
# Should compile without errors
```

---

## 🗺️ Part 2: Tilemap System Implementation (20 minutes)

### Step 2.1: Create Tilemap Plugin Structure

**File:** `src/plugins/tilemap.rs`

**What you're building:** Plugin that handles all tilemap functionality

```rust
use bevy::prelude::*;
use crate::{
    components::*,
    resources::*,
};

pub struct TilemapPlugin;

impl Plugin for TilemapPlugin {
    fn build(&self, app: &mut App) {
        app
            // Initialize resources
            .init_resource::<UrbanLevel>()
            .init_resource::<GameCamera>()
            .init_resource::<GameSettings>()
            // Add systems
            .add_systems(Startup, (
                load_tilemap_assets,
                setup_urban_level.after(load_tilemap_assets),
            ))
            .add_systems(Update, (
                render_tilemap_system,
                update_camera_system,
            ));
    }
}

// TODO: Implement these functions (next steps)
fn load_tilemap_assets() {
    // Step 2.2
}

fn setup_urban_level() {
    // Step 2.3
}

fn render_tilemap_system() {
    // Step 2.4
}

fn update_camera_system() {
    // Step 2.5
}
```

**🧪 Test Step 2.1:**
```bash
cargo check
# Will show errors for unimplemented functions - this is expected
```

---

### Step 2.2: Implement Asset Loading

**Replace the `load_tilemap_assets` function:**

```rust
fn load_tilemap_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut texture_atlases: ResMut<Assets<TextureAtlas>>,
) {
    info!("Loading tilemap assets...");
    
    // TODO: Load the tilemap texture
    let texture_handle = asset_server.load("kenney_rpg-urban-pack/Tilemap/tilemap_packed.png");
    
    // TODO: Create texture atlas
    // Kenney urban pack: 22x22 tiles, 16px each, 1px spacing
    let texture_atlas = TextureAtlas::from_grid(
        texture_handle,
        Vec2::new(16.0, 16.0), // tile_size
        22,                    // columns
        22,                    // rows
        Some(Vec2::new(1.0, 1.0)), // padding
        Some(Vec2::new(0.0, 0.0)), // offset
    );
    
    let texture_atlas_handle = texture_atlases.add(texture_atlas);
    
    // TODO: Store atlas in resource
    commands.insert_resource(TilemapAtlas {
        texture_atlas: texture_atlas_handle,
        tile_size: Vec2::new(16.0, 16.0),
        atlas_size: UVec2::new(22, 22),
    });
    
    info!("Tilemap assets loaded successfully");
}
```

**🧪 Test Step 2.2:**
```bash
cargo run --features dev
# Check console: Should see "Tilemap assets loaded successfully"
```

---

### Step 2.3: Generate Urban Level Layout

**Replace the `setup_urban_level` function:**

```rust
fn setup_urban_level(
    mut urban_level: ResMut<UrbanLevel>,
) {
    info!("Setting up urban level...");
    
    // TODO: Create a simple urban layout
    let width = 20;
    let height = 15;
    let mut tiles = vec![vec![TileType::Ground; width]; height];
    
    // TODO: Add streets (horizontal and vertical)
    for x in 0..width {
        tiles[7][x] = TileType::Street; // Main horizontal street
        tiles[12][x] = TileType::Street; // Bottom street
    }
    
    for y in 0..height {
        tiles[y][10] = TileType::Street; // Main vertical street
        tiles[y][15] = TileType::Street; // Side street
    }
    
    // TODO: Add some buildings
    // Top-left block
    for y in 2..6 {
        for x in 2..8 {
            tiles[y][x] = TileType::Building;
        }
    }
    
    // Top-right block
    for y in 2..6 {
        for x in 12..18 {
            tiles[y][x] = TileType::Building;
        }
    }
    
    // Bottom block
    for y in 9..12 {
        for x in 5..15 {
            tiles[y][x] = TileType::Building;
        }
    }
    
    // TODO: Add some decorations
    tiles[1][1] = TileType::Decoration; // Street lamp
    tiles[1][18] = TileType::Decoration;
    tiles[13][3] = TileType::Decoration;
    tiles[13][16] = TileType::Decoration;
    
    // Update resource
    urban_level.width = width as i32;
    urban_level.height = height as i32;
    urban_level.tiles = tiles;
    
    info!("Urban level layout created: {}x{}", width, height);
}
```

**🧪 Test Step 2.3:**
```bash
cargo run --features dev
# Check console: Should see "Urban level layout created: 20x15"
```

---

### Step 2.4: Implement Tile Rendering

**Replace the `render_tilemap_system` function:**

```rust
fn render_tilemap_system(
    mut commands: Commands,
    tilemap_atlas: Option<Res<TilemapAtlas>>,
    urban_level: Res<UrbanLevel>,
    existing_tiles: Query<Entity, With<Tile>>,
) {
    // Only run once when assets are loaded
    if tilemap_atlas.is_none() || !existing_tiles.is_empty() {
        return;
    }
    
    let atlas = tilemap_atlas.unwrap();
    info!("Rendering tilemap with {} tiles...", urban_level.tiles.len() * urban_level.tiles[0].len());
    
    // TODO: Render each tile as a sprite entity
    for (row, tile_row) in urban_level.tiles.iter().enumerate() {
        for (col, tile_type) in tile_row.iter().enumerate() {
            
            // TODO: Map tile type to atlas index
            let atlas_index = match tile_type {
                TileType::Ground => 0,      // Grass tile
                TileType::Street => 88,     // Road tile  
                TileType::Building => 44,   // Building tile
                TileType::Wall => 22,       // Wall tile
                TileType::Decoration => 66, // Decoration tile
            };
            
            // TODO: Calculate world position
            let world_x = (col as f32 - urban_level.width as f32 / 2.0) * urban_level.tile_size;
            let world_y = (row as f32 - urban_level.height as f32 / 2.0) * urban_level.tile_size;
            
            // TODO: Spawn tile entity
            commands.spawn((
                Tile {
                    tile_type: *tile_type,
                    tile_id: atlas_index,
                },
                TilePosition {
                    x: col as i32,
                    y: row as i32,
                },
                SpriteSheetBundle {
                    texture_atlas: atlas.texture_atlas.clone(),
                    sprite: TextureAtlasSprite::new(atlas_index),
                    transform: Transform::from_translation(Vec3::new(world_x, -world_y, 0.0)),
                    ..default()
                },
                Name::new(format!("Tile_{}_{}", col, row)),
            ));
            
            // Add collision for solid tiles
            if matches!(tile_type, TileType::Building | TileType::Wall) {
                commands.entity(commands.get_entity().unwrap()).insert(Solid);
            }
        }
    }
    
    info!("Tilemap rendering complete!");
}
```

**🧪 Test Step 2.4:**
```bash
cargo run --features dev
# Should see: Urban tilemap with streets and buildings rendered!
```

---

## 🎮 Part 3: Player and Camera Systems (15 minutes)

### Step 3.1: Add Tilemap Plugin to Game

**File:** `src/plugins/mod.rs`

```rust
// TODO: Add this line
pub mod tilemap;
```

**File:** `src/plugins/game.rs` - Add to the `GamePlugin::build` method:

```rust
impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app
            // TODO: Add tilemap plugin
            .add_plugins(crate::plugins::tilemap::TilemapPlugin)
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
```

### Step 3.2: Implement Player Spawning

**Add these systems to `src/plugins/game.rs`:**

```rust
fn spawn_player(
    mut commands: Commands,
    mut game_camera: ResMut<GameCamera>,
) {
    info!("Spawning player character...");
    
    // TODO: Spawn player entity
    let player_entity = commands.spawn((
        Player,
        Health::new(100.0),
        PlayerController {
            speed: 200.0,
            acceleration: 800.0,
            friction: 600.0,
        },
        Velocity(Vec2::ZERO),
        SpriteBundle {
            sprite: Sprite {
                color: Color::srgb(0.2, 0.6, 0.9), // Blue player
                custom_size: Some(Vec2::new(14.0, 14.0)),
                ..default()
            },
            transform: Transform::from_translation(Vec3::new(0.0, 0.0, 1.0)),
            ..default()
        },
        Name::new("Player"),
    )).id();
    
    // TODO: Set camera to follow player
    game_camera.follow_target = Some(player_entity);
    
    info!("Player spawned at origin");
}

fn setup_camera(
    mut commands: Commands,
) {
    // TODO: Spawn 2D camera with appropriate zoom
    commands.spawn((
        Camera2dBundle {
            projection: OrthographicProjection {
                scale: 0.5, // Zoom in for pixel art
                ..default()
            },
            ..default()
        },
        Name::new("GameCamera"),
    ));
    
    info!("Game camera initialized");
}
```

### Step 3.3: Implement Player Movement

```rust
fn player_movement_system(
    time: Res<Time>,
    input: Res<ButtonInput<KeyCode>>,
    mut player_query: Query<
        (&mut Transform, &mut Velocity, &PlayerController),
        With<Player>
    >,
) {
    for (mut transform, mut velocity, controller) in player_query.iter_mut() {
        let mut input_vector = Vec2::ZERO;
        
        // TODO: Handle input
        if input.pressed(KeyCode::KeyA) || input.pressed(KeyCode::ArrowLeft) {
            input_vector.x -= 1.0;
        }
        if input.pressed(KeyCode::KeyD) || input.pressed(KeyCode::ArrowRight) {
            input_vector.x += 1.0;
        }
        if input.pressed(KeyCode::KeyW) || input.pressed(KeyCode::ArrowUp) {
            input_vector.y += 1.0;
        }
        if input.pressed(KeyCode::KeyS) || input.pressed(KeyCode::ArrowDown) {
            input_vector.y -= 1.0;
        }
        
        // TODO: Normalize diagonal movement
        if input_vector.length() > 0.0 {
            input_vector = input_vector.normalize();
        }
        
        // TODO: Apply acceleration and friction
        let target_velocity = input_vector * controller.speed;
        let acceleration = if input_vector.length() > 0.0 {
            controller.acceleration
        } else {
            controller.friction
        };
        
        velocity.0 = velocity.0.move_towards(target_velocity, acceleration * time.delta_seconds());
        
        // TODO: Update position
        transform.translation += velocity.0.extend(0.0) * time.delta_seconds();
    }
}

fn camera_follow_system(
    game_camera: Res<GameCamera>,
    player_query: Query<&Transform, (With<Player>, Without<Camera>)>,
    mut camera_query: Query<&mut Transform, (With<Camera>, Without<Player>)>,
    time: Res<Time>,
) {
    // TODO: Get player position
    let Some(target_entity) = game_camera.follow_target else { return; };
    let Ok(player_transform) = player_query.get(target_entity) else { return; };
    let Ok(mut camera_transform) = camera_query.get_single_mut() else { return; };
    
    // TODO: Smooth camera movement
    let target_position = player_transform.translation + game_camera.offset.extend(0.0);
    camera_transform.translation = camera_transform.translation.lerp(
        target_position,
        game_camera.smoothing * time.delta_seconds()
    );
}
```

**🧪 Test Step 3.3:**
```bash
cargo run --features dev
# Should be able to move blue player around the urban map with WASD!
```

---

## 🏆 Part 4: Coding Challenges

Now that you have the basic system working, let's enhance it with progressive challenges!

### Challenge 1: Enhanced Urban Layout (15 minutes)
**Difficulty: ⭐⭐⭐**

Modify `setup_urban_level()` to create a more interesting city:

```rust
// TODO: Your challenge - enhance the urban layout
// Requirements:
// 1. Add at least 3 different building sizes
// 2. Create a park area (different ground type)
// 3. Add a river or canal running through the city
// 4. Place decorative elements strategically

// HINTS:
// - Create new TileType variants like Park, Water
// - Use nested loops for different building shapes
// - Consider city planning principles (parks near residential)
```

**Success Criteria:**
- [ ] City has distinct districts/zones
- [ ] Varied building sizes create visual interest
- [ ] Natural features add character
- [ ] Player can navigate all areas

---

### Challenge 2: Tile-Based Collision System (20 minutes)
**Difficulty: ⭐⭐⭐⭐**

Add collision detection so player can't walk through buildings:

```rust
// TODO: Add collision detection system
// Requirements:
// 1. Player stops when hitting solid tiles
// 2. Smooth collision response (no teleporting)
// 3. Player can slide along walls
// 4. Debug visualization for collision boxes

fn player_collision_system(
    urban_level: Res<UrbanLevel>,
    mut player_query: Query<(&mut Transform, &mut Velocity), With<Player>>,
    tile_query: Query<(&Tile, &TilePosition), With<Solid>>,
) {
    // YOUR IMPLEMENTATION HERE
    // HINTS:
    // - Convert player position to tile coordinates
    // - Check surrounding tiles for collisions
    // - Use tile_size for collision bounds
    // - Separate X and Y movement for smooth sliding
}
```

**Success Criteria:**
- [ ] Player cannot pass through buildings
- [ ] Movement feels smooth (no jittering)
- [ ] Player can slide along walls
- [ ] No performance issues with collision checks

---

### Challenge 3: Interactive Urban Elements (25 minutes)
**Difficulty: ⭐⭐⭐⭐⭐**

Add interactive objects that respond to player proximity:

```rust
// TODO: Create interactive urban elements
// Requirements:
// 1. Street lamps that light up when player approaches
// 2. Doors that open/close with animation
// 3. Information signs that display text
// 4. Sound effects for interactions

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
    // YOUR IMPLEMENTATION HERE
}
```

**Success Criteria:**
- [ ] At least 3 different interaction types implemented
- [ ] Visual feedback for interactive elements
- [ ] Smooth activation/deactivation
- [ ] Clear indication of interactive range

---

### Challenge 4: Minimap System (30 minutes)
**Difficulty: ⭐⭐⭐⭐⭐**

Create a minimap showing the player's location in the city:

```rust
// TODO: Implement minimap system
// Requirements:
// 1. Small map overlay in corner of screen
// 2. Different colors for different tile types
// 3. Player position indicator
// 4. Toggleable with 'M' key

#[derive(Component)]
pub struct Minimap;

#[derive(Component)]
pub struct MinimapTile {
    pub world_position: Vec2,
    pub tile_type: TileType,
}

fn setup_minimap_ui(/* your parameters */) {
    // Create UI overlay
}

fn update_minimap_system(/* your parameters */) {
    // Update player position on minimap
}

fn toggle_minimap_system(/* your parameters */) {
    // Show/hide minimap with M key
}
```

**Success Criteria:**
- [ ] Minimap accurately represents the world
- [ ] Player dot moves correctly
- [ ] Clean UI presentation
- [ ] Toggle functionality works
- [ ] Performance optimized (doesn't lag)

---

## 🎯 Bonus Challenges

### Bonus 1: Procedural City Generation
Generate random but realistic city layouts instead of hardcoded ones.

### Bonus 2: Day/Night Cycle
Add lighting effects and time-based visual changes.

### Bonus 3: Particle Effects
Add visual flair like dust when walking, sparks from street lamps.

### Bonus 4: Audio Integration
Add footstep sounds, ambient city noise, interaction sounds.

---

## ✅ Completion Checklist

**Core Implementation:**
- [ ] Tilemap renders correctly with urban layout
- [ ] Player moves smoothly with WASD controls
- [ ] Camera follows player with smooth interpolation
- [ ] No compilation errors or warnings
- [ ] Console shows proper initialization messages

**Code Quality:**
- [ ] All TODO comments addressed
- [ ] Proper component organization
- [ ] Resource management working
- [ ] Systems run in correct order

**Challenges Completed:**
- [ ] Challenge 1: Enhanced Urban Layout
- [ ] Challenge 2: Tile-Based Collision System
- [ ] Challenge 3: Interactive Urban Elements
- [ ] Challenge 4: Minimap System
- [ ] Bonus challenges (optional)

---

## 🎓 Learning Reflection

Before moving to Lesson 2, reflect on these questions:

1. **ECS Understanding**: How do components, systems, and resources work together in your tilemap implementation?

2. **Performance Considerations**: What happens if you increase the city size to 100x100 tiles? What would you optimize?

3. **Architecture Decisions**: Why did we use individual entities for each tile instead of a single tilemap entity?

4. **Extension Planning**: How would you add multiple levels/floors to your urban world?

5. **Code Organization**: How does the plugin architecture help with code maintainability?

**Write your answers in a comment block in `src/plugins/tilemap.rs` before proceeding!**

---

## ⏭️ Next Steps

Ready for Lesson 2? You'll learn:
- **Sprite Animation** - Bringing your player character to life
- **Animation State Machines** - Managing complex animation flows  
- **Enhanced Input** - Input buffering and advanced controls
- **Character Customization** - Multiple character sprites and equipment

```bash
git checkout bevy-course-urban-rpg-02
```

**Congratulations on completing Lesson 1!** 🎉 You've built a solid foundation for your urban RPG platformer.