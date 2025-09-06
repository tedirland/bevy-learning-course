# Bevy Game Development Course

Welcome to your comprehensive Bevy learning course! This course uses your existing project structure to teach you Bevy game development through hands-on practice. We'll start with the fundamentals and progressively build a complete game.

## Course Overview

This course is designed for developers who have some Rust experience but are new to Bevy or need a refresher. Each lesson builds upon the previous one, transforming your empty `game.rs` plugin into a fully functional game.

## Prerequisites

- Basic Rust knowledge (variables, functions, structs, enums, traits)
- Familiarity with ownership and borrowing concepts
- Your development environment is already set up (as evidenced by this working project!)

## Course Structure

### Part 1: Bevy Fundamentals (Lessons 1-4)
**Master the core concepts that make Bevy tick**

- **[Lesson 1: Hello Bevy](#lesson-1-hello-bevy)** - Understand the architecture and run your first systems
- **[Lesson 2: Entity Component System](#lesson-2-entity-component-system)** - Create entities and components
- **[Lesson 3: Systems & Queries](#lesson-3-systems--queries)** - Write systems that manipulate game state
- **[Lesson 4: Resources & Events](#lesson-4-resources--events)** - Global state and system communication

### Part 2: Building Your Game (Lessons 5-8)
**Create the core mechanics of a simple but complete game**

- **[Lesson 5: Player Movement](#lesson-5-player-movement)** - Implement keyboard-controlled player
- **[Lesson 6: Physics Integration](#lesson-6-physics-integration)** - Leverage Avian2D for realistic movement
- **[Lesson 7: Spawning Objects](#lesson-7-spawning-objects)** - Create enemies and collectibles
- **[Lesson 8: Collision Detection](#lesson-8-collision-detection)** - Handle entity interactions

### Part 3: Game Polish & Advanced Features (Lessons 9-12)
**Transform your prototype into a polished game experience**

- **[Lesson 9: UI Systems](#lesson-9-ui-systems)** - Create HUD, health bars, and score displays
- **[Lesson 10: Audio & Assets](#lesson-10-audio--assets)** - Add sound effects and music
- **[Lesson 11: Game States](#lesson-11-game-states)** - Implement menus, pause, and game over screens
- **[Lesson 12: Advanced Features](#lesson-12-advanced-features)** - Particle effects, animations, and final polish

## How to Use This Course

### Git Branch Strategy
Each lesson corresponds to a git branch:
- `lesson-01` through `lesson-12` contain the completed code for each lesson
- `main` remains your starting point
- Switch between branches to see progressive development: `git checkout lesson-05`

### Running Examples
```bash
# Development mode with all features
cargo run --features dev

# Release mode
cargo run --release

# Web version (requires trunk)
trunk serve --open
```

### Course Navigation
- Each lesson includes theory, practical examples, and exercises
- Code is heavily commented to explain Bevy concepts
- **Try the exercises** - they reinforce learning and explore concepts further
- Use `git diff lesson-04 lesson-05` to see exactly what changed between lessons

## Learning Path

### New to Game Development?
Start with Lesson 1 and work through sequentially. Each lesson introduces concepts you'll need for the next.

### Familiar with Game Development?
You might want to:
- Skim Lessons 1-2 for Bevy-specific architecture
- Focus on Lessons 3-4 for ECS patterns
- Jump to Lessons 5+ for hands-on game building

### Want to Focus on Specific Topics?
- **ECS Architecture**: Lessons 2-3
- **Input & Movement**: Lessons 5-6  
- **Game Feel**: Lessons 8, 10, 12
- **UI & Polish**: Lessons 9, 11

## What You'll Build

By the end of this course, you'll have created a complete 2D game featuring:
- Smooth player movement with physics
- Enemy AI and spawning systems
- Collision detection and response
- Particle effects and visual polish
- Full UI with menus and game states
- Sound effects and background music
- Asset loading and management

## Getting Help

### Debugging Tips
- Use `cargo run --features dev` for development tools
- Check the browser console for web builds
- The `debug` plugin provides helpful overlays

### Common Issues
- **Compilation Errors**: Make sure you're using the correct Rust nightly version (see `rust-toolchain.toml`)
- **Asset Loading**: Assets should be in the `assets/` directory
- **Physics Issues**: Remember that gravity is set to zero in this project

### Additional Resources
- [Official Bevy Documentation](https://docs.rs/bevy/)
- [Bevy Examples](https://github.com/bevyengine/bevy/tree/main/examples)
- [Bevy Community Discord](https://discord.gg/bevy)

---

## Ready to Start?

Jump to [Lesson 1: Hello Bevy](#lesson-1-hello-bevy) to begin your journey into Bevy game development!

---

# Lesson 1: Hello Bevy

## Understanding Your Project Architecture

Before we start coding, let's understand what you already have. This project uses a **plugin-based architecture** - one of Bevy's most powerful organizational patterns.

### The Big Picture

```
main.rs → AppPlugin → Individual Feature Plugins
                   ├── Default (Bevy core systems)
                   ├── Camera (2D camera setup)
                   ├── Input (mouse/keyboard handling)
                   ├── Physics (Avian2D integration)
                   ├── Fonts (text rendering)
                   ├── Game (YOUR CODE GOES HERE!)
                   └── Dev Tools (debug helpers)
```

### Key Files Tour

Let's examine the architecture:

**`src/main.rs`** - The entry point
```rust
use bevy::prelude::*;
use starter::AppPlugin;

fn main() {
    App::new().add_plugins(AppPlugin).run();
}
```

**`src/lib.rs`** - The orchestrator  
This is where all plugins come together. Your game logic will be added to the `GamePlugin`.

**`src/plugins/game.rs`** - Your playground  
Currently empty - this is where we'll build our game!

### Your First System

Let's add your very first system to see Bevy in action. We'll create a simple "hello world" that runs once when the game starts.

Open `src/plugins/game.rs` and replace the empty plugin with:

```rust
#![allow(unused)]

use avian2d::{math::*, prelude::*};
use bevy::{app::App, prelude::*};

use crate::prelude::random_number;

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Startup, hello_bevy_system);
}

fn hello_bevy_system() {
    println!("🎮 Hello from Bevy!");
    println!("🚀 Your game development journey begins now!");
    info!("This message uses Bevy's logging system");
}
```

### Understanding Systems

A **system** is just a function that Bevy calls automatically. Systems are the building blocks of your game logic.

- `Startup` systems run once when the app starts
- `Update` systems run every frame
- Systems can take **parameters** to access game data

### Run Your First System

```bash
cargo run --features dev
```

You should see your messages in the console! The `info!` macro uses Bevy's built-in logging system.

### Exercise 1.1: System Scheduling

Add a second system that runs every frame:

```rust
pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Startup, hello_bevy_system)
       .add_systems(Update, frame_counter_system);
}

fn frame_counter_system() {
    // This will print every frame - be prepared for spam!
    println!("Frame updated!");
}
```

**Question**: What happens when you run this? Why might this be problematic?

### Exercise 1.2: Using Resources

Resources are global data that persists between frames. Let's create a proper frame counter:

```rust
#[derive(Resource)]
struct FrameCount(u32);

pub(crate) fn plugin(app: &mut App) {
    app.insert_resource(FrameCount(0))
       .add_systems(Startup, hello_bevy_system)
       .add_systems(Update, frame_counter_system);
}

fn frame_counter_system(mut frame_count: ResMut<FrameCount>) {
    frame_count.0 += 1;
    
    // Only print every 60 frames (roughly once per second at 60 FPS)
    if frame_count.0 % 60 == 0 {
        info!("Frame: {}", frame_count.0);
    }
}
```

### Key Concepts Learned

1. **Systems** - Functions that Bevy calls to run your game logic
2. **Scheduling** - When systems run (Startup, Update, etc.)
3. **Resources** - Global data that persists between frames
4. **System Parameters** - How systems access game data (`ResMut<T>`)

### What's Next?

In Lesson 2, we'll learn about **Entities and Components** - the core of Bevy's Entity Component System (ECS). We'll spawn our first game objects!

---

# Lesson 2: Entity Component System

## The Heart of Bevy

Bevy uses an **Entity Component System (ECS)** architecture. This might feel different if you're coming from object-oriented game development, but it's incredibly powerful for game logic.

### ECS Concepts

- **Entity**: A unique ID representing a "thing" in your game (player, enemy, bullet, etc.)
- **Component**: Data attached to entities (position, health, velocity, etc.)  
- **System**: Functions that operate on entities with specific components

Think of it like a database:
- Entities are row IDs
- Components are columns
- Systems are queries that process matching rows

### Creating Your First Components

Let's start building a simple game. We'll create a player that can move around the screen.

First, let's define some components. Add this to `src/components/mod.rs`:

```rust
use bevy::prelude::*;

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct Velocity(pub Vec2);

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
```

### Spawning Your First Entity

Now let's spawn a player entity. Update `src/plugins/game.rs`:

```rust
#![allow(unused)]

use avian2d::{math::*, prelude::*};
use bevy::{app::App, prelude::*};

use crate::prelude::*;

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Startup, (hello_bevy_system, spawn_player))
       .add_systems(Update, movement_system);
}

fn hello_bevy_system() {
    println!("🎮 Hello from Bevy!");
    info!("Spawning game entities...");
}

fn spawn_player(mut commands: Commands, asset_server: Res<AssetServer>) {
    // Spawn the player entity
    commands.spawn((
        // Components that define our player
        Player,
        Health::new(100.0),
        Velocity(Vec2::ZERO),
        
        // Bevy's built-in components for rendering
        Sprite {
            image: asset_server.load("textures/bevy.png"),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
    
    info!("Player spawned!");
}

fn movement_system(mut query: Query<(&mut Transform, &Velocity)>) {
    for (mut transform, velocity) in &mut query {
        // Move the entity based on its velocity
        transform.translation.x += velocity.0.x;
        transform.translation.y += velocity.0.y;
    }
}
```

### Understanding Queries

The `Query<(&mut Transform, &Velocity)>` in our movement system means:
- Find all entities that have **both** Transform and Velocity components
- Give me mutable access to Transform, read-only access to Velocity
- Iterate through all matching entities

### Required Components (Bevy 0.16 Feature)

Notice how we don't manually add `Transform` to every entity? That's because `Sprite` has a **required component** relationship with `Transform`. Bevy automatically adds it!

### Exercise 2.1: Multiple Entities

Let's spawn multiple entities to see the ECS in action:

```rust
fn spawn_player(mut commands: Commands, asset_server: Res<AssetServer>) {
    // Player
    commands.spawn((
        Player,
        Health::new(100.0),
        Velocity(Vec2::new(1.0, 0.5)), // Give the player some velocity
        Sprite {
            image: asset_server.load("textures/bevy.png"),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 1.0),
    ));
    
    // Some moving objects without the Player component
    for i in 0..3 {
        commands.spawn((
            Velocity(Vec2::new(-0.5, i as f32 * 0.3)),
            Sprite {
                image: asset_server.load("textures/bevy.png"),
                color: Color::srgb(1.0, 0.5, 0.5), // Tint them red
                ..default()
            },
            Transform::from_xyz(300.0, i as f32 * 100.0 - 100.0, 0.0),
        ));
    }
}
```

Run this and watch multiple entities move across the screen!

### Exercise 2.2: Component Queries with Filters

What if we want a system that only affects the player? Use query filters:

```rust
fn player_system(mut query: Query<&mut Health, With<Player>>) {
    for mut health in &mut query {
        // This only runs for entities with the Player component
        info!("Player health: {:.1}/{:.1}", health.current, health.maximum);
    }
}
```

Add this system to see it in action. Notice how `With<Player>` filters the query.

### Exercise 2.3: Entity Commands

Sometimes you need to modify entities in more complex ways. Let's add a system that removes entities when they go off-screen:

```rust
fn cleanup_system(
    mut commands: Commands,
    query: Query<(Entity, &Transform), Without<Player>>,
) {
    for (entity, transform) in &query {
        // Remove entities that have moved too far off-screen
        if transform.translation.x < -400.0 || transform.translation.x > 400.0 {
            commands.entity(entity).despawn();
        }
    }
}
```

Don't forget to add it to your plugin:

```rust
pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Startup, (hello_bevy_system, spawn_player))
       .add_systems(Update, (movement_system, player_system, cleanup_system));
}
```

### Key Concepts Learned

1. **Components** - Data structs that you attach to entities
2. **Entities** - Unique IDs that own a collection of components
3. **Spawning** - Creating entities with `commands.spawn()`
4. **Queries** - How systems find and process entities
5. **Filters** - Restricting queries with `With<T>`, `Without<T>`
6. **Commands** - Deferred operations like spawning and despawning

### What's Next?

In Lesson 3, we'll learn more advanced query patterns and system organization. We'll also start making our player controllable!

---

# Lesson 3: Systems & Queries

## Mastering Bevy's Query System

Queries are how your systems find and manipulate the entities they care about. Understanding query patterns is crucial for effective Bevy development.

### Advanced Query Patterns

Let's explore different ways to query for entities:

```rust
// Multiple components (AND relationship)
Query<(&Transform, &mut Velocity, &Health)>

// Optional components
Query<(&Transform, Option<&Velocity>)>

// With/Without filters  
Query<&mut Transform, (With<Player>, Without<Enemy>)>

// Entity IDs
Query<(Entity, &Transform), With<Player>>

// Change detection
Query<&Transform, Changed<Velocity>>
```

### Building a Better Movement System

Let's improve our game with more sophisticated systems. Update your `src/plugins/game.rs`:

```rust
#![allow(unused)]

use avian2d::{math::*, prelude::*};
use bevy::{app::App, prelude::*};

use crate::prelude::*;

#[derive(Resource)]
struct GameTimer(Timer);

pub(crate) fn plugin(app: &mut App) {
    app.insert_resource(GameTimer(Timer::from_seconds(2.0, TimerMode::Repeating)))
       .add_systems(Startup, (setup_game, spawn_player))
       .add_systems(Update, (
           movement_system,
           boundary_system,
           spawn_enemies_system,
           cleanup_system,
       ));
}

fn setup_game() {
    info!("🎮 Game starting!");
    info!("Use arrow keys to move (coming in the next lesson!)");
}

fn spawn_player(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        Player,
        Health::new(100.0),
        Velocity(Vec2::ZERO),
        Sprite {
            image: asset_server.load("textures/bevy.png"),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 1.0),
    ));
    
    info!("Player spawned at center");
}

fn movement_system(
    time: Res<Time>,
    mut query: Query<(&mut Transform, &Velocity)>,
) {
    for (mut transform, velocity) in &mut query {
        // Use delta time for frame-rate independent movement
        transform.translation.x += velocity.0.x * time.delta_secs();
        transform.translation.y += velocity.0.y * time.delta_secs();
    }
}

fn boundary_system(
    mut query: Query<(&mut Transform, &mut Velocity), Without<Player>>,
) {
    for (mut transform, mut velocity) in &mut query {
        // Bounce off screen edges
        if transform.translation.x > 350.0 || transform.translation.x < -350.0 {
            velocity.0.x *= -1.0;
            transform.translation.x = transform.translation.x.clamp(-350.0, 350.0);
        }
        
        if transform.translation.y > 250.0 || transform.translation.y < -250.0 {
            velocity.0.y *= -1.0;
            transform.translation.y = transform.translation.y.clamp(-250.0, 250.0);
        }
    }
}

fn spawn_enemies_system(
    time: Res<Time>,
    mut timer: ResMut<GameTimer>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    if timer.0.tick(time.delta()).just_finished() {
        let x = random_number(-300.0, 300.0);
        let y = random_number(-200.0, 200.0);
        let vel_x = random_number(-50.0, 50.0);
        let vel_y = random_number(-50.0, 50.0);
        
        commands.spawn((
            Health::new(25.0),
            Velocity(Vec2::new(vel_x, vel_y)),
            Sprite {
                image: asset_server.load("textures/bevy.png"),
                color: Color::srgb(1.0, 0.3, 0.3),
                ..default()
            },
            Transform::from_xyz(x, y, 0.0),
        ));
        
        info!("Enemy spawned at ({:.1}, {:.1})", x, y);
    }
}

fn cleanup_system(
    mut commands: Commands,
    query: Query<(Entity, &Transform), (Without<Player>, With<Health>)>,
) {
    for (entity, transform) in &query {
        let pos = transform.translation;
        
        // Clean up entities that are far off screen
        if pos.x.abs() > 500.0 || pos.y.abs() > 400.0 {
            commands.entity(entity).despawn();
        }
    }
}
```

### System Organization & Ordering

Notice how we organize multiple systems:

```rust
.add_systems(Update, (
    movement_system,
    boundary_system, 
    spawn_enemies_system,
    cleanup_system,
))
```

Systems in the same tuple run in **parallel** when possible. Sometimes you need explicit ordering:

```rust
.add_systems(Update, (
    movement_system,
    boundary_system.after(movement_system),
    cleanup_system.after(boundary_system),
))
```

### Exercise 3.1: Change Detection

Bevy can detect when components change. This is useful for expensive operations that should only run when needed:

```rust
fn health_changed_system(query: Query<(Entity, &Health), Changed<Health>>) {
    for (entity, health) in &query {
        info!("Entity {:?} health changed to {:.1}", entity, health.current);
        
        if !health.is_alive() {
            info!("Entity {:?} has died!", entity);
        }
    }
}
```

### Exercise 3.2: Complex Queries

Let's create a system that finds the closest enemy to the player:

```rust
fn find_closest_enemy_system(
    player_query: Query<&Transform, With<Player>>,
    enemy_query: Query<(Entity, &Transform), (With<Health>, Without<Player>)>,
) {
    // Get player position
    let Ok(player_transform) = player_query.get_single() else {
        return; // No player found
    };
    
    let player_pos = player_transform.translation;
    
    // Find closest enemy
    let mut closest_distance = f32::INFINITY;
    let mut closest_entity = None;
    
    for (entity, enemy_transform) in &enemy_query {
        let distance = player_pos.distance(enemy_transform.translation);
        
        if distance < closest_distance {
            closest_distance = distance;
            closest_entity = Some(entity);
        }
    }
    
    if let Some(entity) = closest_entity {
        info!("Closest enemy {:?} is {:.1} units away", entity, closest_distance);
    }
}
```

### Exercise 3.3: System Parameters

Systems can take many different parameters:

```rust
fn complex_system(
    time: Res<Time>,                          // Built-in resource
    asset_server: Res<AssetServer>,           // Asset loading
    mut commands: Commands,                   // Spawn/despawn entities  
    mut timer: ResMut<GameTimer>,             // Mutable resource
    query: Query<&Transform, With<Player>>,   // Read-only query
    mut enemies: Query<&mut Health, Without<Player>>, // Mutable query
) {
    // System logic here
}
```

### Understanding System Parameters

- `Res<T>` - Read-only access to resource
- `ResMut<T>` - Mutable access to resource
- `Query<...>` - Query entities and their components
- `Commands` - Schedule entity/component changes
- `EventReader<T>` / `EventWriter<T>` - Handle events (next lesson!)

### Key Concepts Learned

1. **Query Patterns** - Different ways to find entities
2. **System Ordering** - Controlling when systems run
3. **Change Detection** - Responding only to modifications
4. **Resource Access** - Using global game state
5. **Frame-rate Independence** - Using `Time` for smooth movement

### What's Next?

In Lesson 4, we'll learn about **Resources and Events** - how different parts of your game communicate with each other. We'll also start adding player input!

---

# Lesson 4: Resources & Events

## Global State and Communication

Resources and Events are Bevy's mechanisms for managing global state and enabling different systems to communicate with each other.

### Resources: Global Game State

Resources are global data that any system can access. They're perfect for:
- Game settings and configuration
- Score and statistics
- Shared state that doesn't belong to any specific entity

Let's add some game-wide resources:

```rust
// Add to src/resources/mod.rs
use bevy::prelude::*;

#[derive(Resource)]
pub struct GameScore {
    pub points: u32,
    pub high_score: u32,
}

impl Default for GameScore {
    fn default() -> Self {
        Self {
            points: 0,
            high_score: 1000, // Starting high score
        }
    }
}

#[derive(Resource)]
pub struct GameSettings {
    pub difficulty: f32,
    pub enemy_spawn_rate: f32,
    pub player_speed: f32,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            difficulty: 1.0,
            enemy_spawn_rate: 2.0,
            player_speed: 200.0,
        }
    }
}
```

### Events: System Communication

Events let systems communicate without direct coupling. Common patterns:
- Player takes damage → Update UI, play sound, check for death
- Enemy destroyed → Add to score, spawn particle effect, play sound
- Level completed → Save progress, show victory screen

Let's define some game events. Add to `src/components/mod.rs`:

```rust
use bevy::prelude::*;

// Existing components...

// Game Events
#[derive(Event)]
pub struct EnemySpawned {
    pub entity: Entity,
    pub position: Vec3,
}

#[derive(Event)]
pub struct EnemyDestroyed {
    pub entity: Entity,
    pub position: Vec3,
    pub points_awarded: u32,
}

#[derive(Event)]
pub struct PlayerDamaged {
    pub entity: Entity,
    pub damage: f32,
    pub source: Vec3, // Where the damage came from
}
```

### Putting It All Together

Let's update our game plugin to use resources and events:

```rust
#![allow(unused)]

use avian2d::{math::*, prelude::*};
use bevy::{app::App, prelude::*};

use crate::prelude::*;

#[derive(Resource)]
struct EnemySpawnTimer(Timer);

pub(crate) fn plugin(app: &mut App) {
    app
        // Initialize resources
        .init_resource::<GameScore>()
        .init_resource::<GameSettings>()
        .insert_resource(EnemySpawnTimer(Timer::from_seconds(2.0, TimerMode::Repeating)))
        
        // Register events
        .add_event::<EnemySpawned>()
        .add_event::<EnemyDestroyed>()
        .add_event::<PlayerDamaged>()
        
        // Systems
        .add_systems(Startup, (setup_game, spawn_player))
        .add_systems(Update, (
            movement_system,
            boundary_system,
            enemy_spawning_system,
            collision_system,
            cleanup_system,
            // Event handlers
            handle_enemy_spawned,
            handle_enemy_destroyed,
            handle_player_damaged,
            // UI updates
            score_display_system,
        ));
}

fn setup_game(mut score: ResMut<GameScore>) {
    info!("🎮 Game starting!");
    info!("Score: {} | High Score: {}", score.points, score.high_score);
}

fn spawn_player(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        Player,
        Health::new(100.0),
        Velocity(Vec2::ZERO),
        Sprite {
            image: asset_server.load("textures/bevy.png"),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 1.0),
    ));
}

fn movement_system(
    time: Res<Time>,
    mut query: Query<(&mut Transform, &Velocity)>,
) {
    for (mut transform, velocity) in &mut query {
        transform.translation.x += velocity.0.x * time.delta_secs();
        transform.translation.y += velocity.0.y * time.delta_secs();
    }
}

fn boundary_system(
    mut query: Query<(&mut Transform, &mut Velocity), Without<Player>>,
) {
    for (mut transform, mut velocity) in &mut query {
        if transform.translation.x > 350.0 || transform.translation.x < -350.0 {
            velocity.0.x *= -1.0;
            transform.translation.x = transform.translation.x.clamp(-350.0, 350.0);
        }
        
        if transform.translation.y > 250.0 || transform.translation.y < -250.0 {
            velocity.0.y *= -1.0;
            transform.translation.y = transform.translation.y.clamp(-250.0, 250.0);
        }
    }
}

fn enemy_spawning_system(
    time: Res<Time>,
    settings: Res<GameSettings>,
    mut timer: ResMut<EnemySpawnTimer>,
    mut commands: Commands,
    mut spawn_events: EventWriter<EnemySpawned>,
    asset_server: Res<AssetServer>,
) {
    // Adjust timer based on game settings
    timer.0.set_duration(Duration::from_secs_f32(1.0 / settings.enemy_spawn_rate));
    
    if timer.0.tick(time.delta()).just_finished() {
        let x = random_number(-300.0, 300.0);
        let y = random_number(-200.0, 200.0);
        let vel_x = random_number(-50.0, 50.0) * settings.difficulty;
        let vel_y = random_number(-50.0, 50.0) * settings.difficulty;
        
        let entity = commands.spawn((
            Health::new(25.0 * settings.difficulty),
            Velocity(Vec2::new(vel_x, vel_y)),
            Sprite {
                image: asset_server.load("textures/bevy.png"),
                color: Color::srgb(1.0, 0.3, 0.3),
                ..default()
            },
            Transform::from_xyz(x, y, 0.0),
        )).id();
        
        // Send event that enemy was spawned
        spawn_events.send(EnemySpawned {
            entity,
            position: Vec3::new(x, y, 0.0),
        });
    }
}

fn collision_system(
    mut commands: Commands,
    player_query: Query<(Entity, &Transform), With<Player>>,
    enemy_query: Query<(Entity, &Transform, &Health), (Without<Player>, With<Health>)>,
    mut destroy_events: EventWriter<EnemyDestroyed>,
    mut damage_events: EventWriter<PlayerDamaged>,
) {
    let Ok((player_entity, player_transform)) = player_query.get_single() else {
        return;
    };
    
    let player_pos = player_transform.translation;
    
    for (enemy_entity, enemy_transform, enemy_health) in &enemy_query {
        let enemy_pos = enemy_transform.translation;
        let distance = player_pos.distance(enemy_pos);
        
        // Simple collision detection (within 50 units)
        if distance < 50.0 {
            // Destroy the enemy
            commands.entity(enemy_entity).despawn();
            
            // Send events
            destroy_events.send(EnemyDestroyed {
                entity: enemy_entity,
                position: enemy_pos,
                points_awarded: (enemy_health.maximum as u32) * 10,
            });
            
            damage_events.send(PlayerDamaged {
                entity: player_entity,
                damage: 10.0,
                source: enemy_pos,
            });
        }
    }
}

fn cleanup_system(
    mut commands: Commands,
    query: Query<(Entity, &Transform), (Without<Player>, With<Health>)>,
) {
    for (entity, transform) in &query {
        let pos = transform.translation;
        if pos.x.abs() > 500.0 || pos.y.abs() > 400.0 {
            commands.entity(entity).despawn();
        }
    }
}

// Event Handlers

fn handle_enemy_spawned(mut events: EventReader<EnemySpawned>) {
    for event in events.read() {
        info!("🔴 Enemy spawned at ({:.1}, {:.1})", 
              event.position.x, event.position.y);
    }
}

fn handle_enemy_destroyed(
    mut events: EventReader<EnemyDestroyed>,
    mut score: ResMut<GameScore>,
) {
    for event in events.read() {
        score.points += event.points_awarded;
        
        if score.points > score.high_score {
            score.high_score = score.points;
            info!("🎉 New high score: {}", score.high_score);
        }
        
        info!("💥 Enemy destroyed! +{} points (Total: {})", 
              event.points_awarded, score.points);
    }
}

fn handle_player_damaged(
    mut events: EventReader<PlayerDamaged>,
    mut player_query: Query<&mut Health, With<Player>>,
) {
    for event in events.read() {
        if let Ok(mut health) = player_query.get_mut(event.entity) {
            health.current -= event.damage;
            
            info!("💔 Player took {} damage! Health: {:.1}/{:.1}", 
                  event.damage, health.current, health.maximum);
            
            if !health.is_alive() {
                info!("💀 Player has died!");
            }
        }
    }
}

fn score_display_system(
    score: Res<GameScore>,
    settings: Res<GameSettings>,
) {
    // This runs every frame, but we'll only print occasionally
    // In a real game, this would update UI elements
    
    static mut LAST_PRINT: u32 = 0;
    unsafe {
        if score.points != LAST_PRINT {
            info!("📊 Score: {} | Difficulty: {:.1}x", score.points, settings.difficulty);
            LAST_PRINT = score.points;
        }
    }
}
```

### Exercise 4.1: Dynamic Difficulty

Make the game get harder as the score increases:

```rust
fn difficulty_scaling_system(
    score: Res<GameScore>,
    mut settings: ResMut<GameSettings>,
) {
    let new_difficulty = 1.0 + (score.points as f32 / 500.0);
    
    if (new_difficulty - settings.difficulty).abs() > 0.1 {
        settings.difficulty = new_difficulty;
        settings.enemy_spawn_rate = 1.0 + (new_difficulty - 1.0) * 0.5;
        info!("📈 Difficulty increased to {:.1}x", settings.difficulty);
    }
}
```

### Exercise 4.2: Event Chains

Events can trigger other events, creating complex gameplay chains:

```rust
#[derive(Event)]
pub struct ScoreThresholdReached {
    pub threshold: u32,
    pub total_score: u32,
}

fn score_threshold_system(
    mut events: EventWriter<ScoreThresholdReached>,
    score: Res<GameScore>,
) {
    // Check for score milestones
    let thresholds = [100, 500, 1000, 2500, 5000];
    
    for &threshold in &thresholds {
        if score.points >= threshold && score.points - threshold < 100 {
            events.send(ScoreThresholdReached {
                threshold,
                total_score: score.points,
            });
        }
    }
}

fn handle_score_threshold(mut events: EventReader<ScoreThresholdReached>) {
    for event in events.read() {
        info!("🎯 Milestone reached: {} points!", event.threshold);
        // Could trigger bonus spawns, power-ups, etc.
    }
}
```

### Key Concepts Learned

1. **Resources** - Global game state accessible by any system
2. **Events** - Decoupled communication between systems
3. **Event Readers/Writers** - How to send and receive events
4. **Event Chains** - Events triggering other events
5. **Dynamic Systems** - Systems that adapt based on game state

### What's Next?

In Lesson 5, we'll make the player controllable! We'll learn about input handling and make our game truly interactive.

---

# Lesson 5: Player Movement

*Coming soon! This lesson will cover:*
- Input handling with bevy_enhanced_input
- Keyboard and mouse controls
- Smooth player movement
- Input buffering and responsiveness

Stay tuned for the complete course implementation!