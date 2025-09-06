# 🏙️ Urban RPG Course - Lesson 1: Tilemap World Setup

**Branch:** `bevy-course-urban-rpg-01`

## 🎯 Learning Objectives

By the end of this lesson, you'll understand:
- **Tilemap-based world creation** using texture atlases
- **Component-based entity design** for urban game objects
- **Camera systems** and smooth following mechanics
- **Resource management** for global game state
- **System organization** and plugin architecture

## 📚 What You'll Build

In this lesson, you create the foundation of an urban RPG platformer:
- Urban tilemap world using Kenney RPG Urban Pack
- Player character with basic movement
- Camera that smoothly follows the player
- Debug information system for development

## 🏗️ Code Structure

### New Components Added

**`src/components/mod.rs`**
```rust
// Tilemap components
struct Tile { tile_type: TileType, tile_id: u32 }
struct TilePosition { x: i32, y: i32 }
struct Solid; // For collision detection

// Player components  
struct PlayerController { speed, acceleration, friction }
```

### New Resources Added

**`src/resources/mod.rs`**
```rust
// Tilemap management
struct TilemapAtlas { texture_atlas, tile_size, atlas_size }
struct UrbanLevel { width, height, tiles, tile_mapping }

// Camera system
struct GameCamera { follow_target, offset, smoothing }

// Game configuration
struct GameSettings { difficulty, player_speed, camera_zoom }
```

### New Plugin Added

**`src/plugins/tilemap.rs`**
- `load_tilemap_assets()` - Loads Kenney urban tilemap as texture atlas
- `setup_urban_level()` - Creates a procedural urban scene
- `render_tilemap_system()` - Spawns tile entities for rendering

## 🎮 How It Works

### Tilemap System

1. **Asset Loading**: The tilemap plugin loads `kenney_rpg-urban-pack/Tilemap/tilemap_packed.png`
2. **Texture Atlas**: Creates a 22x22 atlas with 16px tiles and 1px spacing
3. **Level Generation**: Creates a 20x15 tile urban scene with streets and buildings
4. **Tile Rendering**: Spawns individual sprite entities for each tile

### Player System

1. **Player Spawning**: Creates player entity with multiple components
2. **Input Handling**: WASD/Arrow keys for movement with normalization
3. **Movement Physics**: Acceleration and friction for natural feel
4. **Boundary Checking**: Keeps player within city limits

### Camera System

1. **Target Following**: Camera smoothly tracks the player
2. **Smooth Movement**: Uses lerp for natural camera motion
3. **Zoom Control**: Configurable zoom level for pixel art

## 🔧 Key Techniques Demonstrated

### Component Composition
```rust
// Player entity built from multiple components
commands.spawn((
    Player,                    // Identity marker
    Health::new(100.0),       // RPG stats
    PlayerController { ... },  // Movement config
    Velocity(Vec2::ZERO),     // Current movement
    Sprite { ... },           // Visual representation
    Transform::from_xyz(...), // Position in world
    Name::new("Player"),      // Debug name
));
```

### Resource-Based Configuration
```rust
// Global game state accessible by all systems
app.init_resource::<GameCamera>()
   .init_resource::<GameSettings>();
```

### System Ordering
```rust
// Ensure proper initialization sequence
.add_systems(Startup, (
    setup_urban_game,
    spawn_player.after(setup_urban_game),
))
```

### Query Patterns
```rust
// Multiple ways to query entities
Query<(&mut Transform, &mut Velocity, &PlayerController), With<Player>>
Query<&Transform, (With<Player>, Without<Camera>)>
Query<(), With<Tile>> // Count-only query
```

## 🎯 Learning Outcomes

After completing this lesson:

✅ **Understand Tilemap Rendering**
- How texture atlases work for efficient tile rendering
- Tile-based level design patterns
- Performance considerations for large worlds

✅ **Master Component Design**  
- Building entities from multiple focused components
- Using marker components for entity identification
- Separating data from behavior

✅ **Camera System Implementation**
- Smooth camera following with interpolation  
- Configurable camera behavior through resources
- Proper layering and zoom handling

✅ **Resource Management**
- Global state vs entity-specific data
- Resource initialization and configuration
- Cross-system communication through resources

## 🐛 Common Issues & Solutions

### Tilemap Not Rendering
**Problem**: Tiles don't appear or appear incorrectly
**Solution**: Check that tilemap assets are in correct path and atlas dimensions match tilemap.txt

### Camera Not Following
**Problem**: Camera doesn't track player movement
**Solution**: Ensure `GameCamera.follow_target` is set to player entity ID

### Movement Feels Wrong
**Problem**: Player movement is too fast/slow/jerky
**Solution**: Adjust `PlayerController` values (speed, acceleration, friction)

### Linker Errors on macOS
**Problem**: Build fails with linker errors
**Solution**: Run `cargo clean` and ensure Xcode command line tools are installed

## 🎨 Customization Ideas

Try modifying these aspects to deepen your understanding:

**Level Design**
- Create different urban layouts in `setup_urban_level()`
- Add more tile types (doors, windows, decorations)
- Experiment with procedural generation

**Camera Behavior**
- Add camera shake effects
- Implement camera zones or boundaries
- Try different smoothing algorithms

**Player Movement** 
- Add jump mechanics (preview of Lesson 3)
- Implement different movement modes
- Add particle effects for footsteps

**Debug Features**
- Add more debug information
- Create visual debug overlays
- Add performance monitoring

## ⏭️ Next Lesson Preview

**Lesson 2: Animated Player Character**
- Sprite animation system with texture atlases
- Animation state machines (idle, walking, jumping)
- Enhanced input handling with buffering
- Character customization foundation

## 🎓 Reflection Questions

1. Why do we use texture atlases instead of individual tile images?
2. What are the benefits of component-based entity design?
3. How does the camera smoothing system work mathematically?
4. What performance considerations exist for large tilemap worlds?
5. How could you extend this tilemap system for multiple levels?

---

**Ready for more?** Switch to `bevy-course-urban-rpg-02` for animated characters!