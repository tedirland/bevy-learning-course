# 🏙️ Urban RPG Platformer Course - "City Runner"

## 🎮 Course Overview

Welcome to the **Urban RPG Platformer Course**! This advanced Bevy course teaches you to build a complete 2D urban RPG platformer using professional game assets and modern game development patterns.

**Prerequisites:** Complete the basic [BEVY_COURSE.md](BEVY_COURSE.md) first, or have equivalent Bevy ECS knowledge.

## 🎯 What You'll Build: "City Runner"

A **2D urban RPG platformer** featuring:
- **Tilemap-based city levels** with streets, buildings, and urban environments
- **Character progression** with stats, leveling, and equipment
- **Interactive urban world** with NPCs, quests, and collectibles  
- **Professional UI** with interface audio feedback
- **Save/Load system** for persistent progression
- **Multiple city districts** to explore and conquer

## 🏗️ Asset Integration

This course uses professional assets from your collection:

### **Kenney RPG Urban Pack**
- **486 unique urban tiles** for building city environments
- **Tilemap system** with optimized sprite sheets
- **Urban themes**: streets, buildings, infrastructure, decorations
- **Modular design** for flexible level creation

### **Interface Audio Collection**
- **Professional UI sounds** for menu interactions
- **Toggle, select, scroll effects** for responsive feedback
- **Consistent audio theming** throughout the game

## 📚 Course Structure

### **Part 1: Urban World Foundation**

#### **Lesson 1: Tilemap-Based World Setup** 
*Branch: `bevy-course-urban-rpg-01`*

**🎯 Goal:** Create a tile-based urban world with proper camera and rendering

**Core Concepts:**
- **Tilemap Systems** - Loading and rendering tile-based levels
- **Asset Management** - Organizing and loading urban tile assets
- **Camera Control** - Following player through urban environments
- **Performance** - Efficient rendering of large tilemaps

**What You'll Build:**
- Basic urban level with streets and buildings
- Smooth camera following system
- Optimized tilemap rendering

**Key Learning:**
- Understand how modern 2D games handle large worlds
- Master Bevy's sprite and tilemap rendering
- Learn performance considerations for 2D games

---

#### **Lesson 2: Player Character & Urban Movement**
*Branch: `bevy-course-urban-rpg-02`*

**🎯 Goal:** Create an animated player character with smooth urban movement

**Core Concepts:**
- **Sprite Animation** - Character idle, walk, jump, and interaction animations
- **Input Buffering** - Responsive controls for platformer gameplay
- **State Machines** - Managing character animation states
- **Urban Movement** - Movement that feels natural in city environments

**What You'll Build:**
- Fully animated player character
- Smooth movement with acceleration/deceleration
- Animation state system
- Input responsiveness optimization

**Key Learning:**
- Professional character animation techniques
- Creating satisfying platformer movement
- Managing complex animation states in ECS

---

#### **Lesson 3: Physics & Urban Environment Interaction**
*Branch: `bevy-course-urban-rpg-03`*

**🎯 Goal:** Add realistic physics and environment interaction

**Core Concepts:**
- **Avian2D Physics** - Gravity, collisions, and realistic movement
- **Tilemap Collisions** - Detecting collisions with tile-based environments
- **Interactive Objects** - Doors, elevators, switches in urban setting
- **Environmental Physics** - Moving platforms, physics-based puzzles

**What You'll Build:**
- Physics-based player movement with gravity
- Collision system with urban tilemap
- Interactive urban objects (doors, elevators)
- Environmental hazards and moving platforms

**Key Learning:**
- Integrating physics engines with tilemaps
- Creating interactive environments
- Balancing realism with fun gameplay

---

### **Part 2: RPG Systems & Polish**

#### **Lesson 4: Professional UI & Audio Integration**
*Branch: `bevy-course-urban-rpg-04`*

**🎯 Goal:** Create polished UI with professional audio feedback

**Core Concepts:**
- **UI Layout Systems** - Creating responsive, scalable interfaces
- **Audio Systems** - Interface sound effects and spatial audio
- **Menu Architecture** - Inventory, character sheet, settings menus
- **Accessibility** - Visual and audio feedback for all interactions

**What You'll Build:**
- Complete HUD system (health, minimap, inventory)
- Character progression menus
- Settings and pause systems
- Professional audio feedback

**Key Learning:**
- Advanced Bevy UI techniques
- Audio system integration
- Professional UI/UX patterns for games

---

#### **Lesson 5: Character Progression & RPG Mechanics**
*Branch: `bevy-course-urban-rpg-05`*

**🎯 Goal:** Implement RPG progression and character customization

**Core Concepts:**
- **Stats & Attributes** - Health, speed, jump height, abilities
- **Experience System** - XP gain, leveling, skill point allocation
- **Equipment System** - Weapons, armor, accessories with stat bonuses
- **Inventory Management** - Item collection, storage, and usage

**What You'll Build:**
- Complete character stats system
- XP and leveling mechanics
- Equipment with visual changes
- Inventory management interface

**Key Learning:**
- Designing balanced progression systems
- Managing complex data relationships in ECS
- Creating engaging character customization

---

#### **Lesson 6: Urban NPCs & Quest System**
*Branch: `bevy-course-urban-rpg-06`*

**🎯 Goal:** Populate the city with interactive NPCs and quests

**Core Concepts:**
- **Dialog Systems** - Branching conversations with NPCs
- **Quest Management** - Objectives, progress tracking, rewards
- **NPC AI** - Behavioral patterns for city inhabitants
- **Story Integration** - Connecting gameplay with narrative

**What You'll Build:**
- Interactive NPCs throughout the city
- Quest journal and tracking system
- Dialog trees with choices and consequences
- Story-driven progression

**Key Learning:**
- Creating engaging NPC interactions
- Quest design and implementation
- Narrative systems in games

---

#### **Lesson 7: Combat & Challenge Systems**
*Branch: `bevy-course-urban-rpg-07`*

**🎯 Goal:** Add combat mechanics and urban challenges

**Core Concepts:**
- **Combat System** - Melee attacks, combos, special abilities
- **Enemy AI** - Urban-themed enemies with varied behaviors
- **Challenge Design** - Platforming challenges, puzzles, boss fights
- **Feedback Systems** - Visual and audio feedback for combat

**What You'll Build:**
- Engaging combat system
- Variety of urban enemies
- Boss fights and special encounters
- Particle effects and screen shake

**Key Learning:**
- Designing satisfying combat mechanics
- Creating varied and interesting AI
- Adding "game juice" for better feel

---

#### **Lesson 8: Save System & Multiple Districts**
*Branch: `bevy-course-urban-rpg-08`*

**🎯 Goal:** Complete the game with persistence and expanded world

**Core Concepts:**
- **Save/Load System** - Persistent progress and world state
- **Level Transitions** - Moving between city districts
- **World Building** - Creating distinct areas with unique themes
- **Performance Optimization** - Handling larger game worlds

**What You'll Build:**
- Complete save/load functionality
- Multiple city districts to explore
- Seamless level transitions
- Optimized performance for full game

**Key Learning:**
- Implementing game persistence
- Managing large game worlds
- Performance optimization techniques
- Shipping a complete game

---

## 🛠 Development Environment

### Branch Strategy
Each lesson has its own branch with complete, working code:
```bash
# Start with basics
git checkout bevy-course-urban-rpg-01

# Progress through lessons
git checkout bevy-course-urban-rpg-02
git checkout bevy-course-urban-rpg-03
# ... etc

# Compare lessons to see changes
git diff bevy-course-urban-rpg-02 bevy-course-urban-rpg-03
```

### Asset Organization
```
assets/
├── kenney_rpg-urban-pack/
│   ├── Tiles/                 # Individual tile sprites
│   ├── Tilemap/               # Packed tilemap sheets
│   └── Preview.png            # Asset reference
├── audio/
│   └── interface_audio/       # UI sound effects
└── game_assets/               # Your custom additions
```

### Key Commands
```bash
# Run with full development features
cargo run --features dev

# Performance testing
cargo run --release

# Asset hot-reloading for rapid iteration
cargo run --features dev_native
```

---

## 🎓 Learning Objectives

By completing this course, you'll master:

### **Technical Skills:**
- **Advanced ECS Patterns** - Complex component relationships and system coordination
- **Tilemap-Based Game Development** - Industry-standard 2D world building
- **Physics Integration** - Realistic movement and collision systems
- **Audio Programming** - Spatial audio and interface sound design
- **UI/UX Design** - Creating professional game interfaces

### **Game Design Skills:**
- **RPG Progression Systems** - Balancing character growth and player engagement
- **Level Design** - Creating interesting and varied urban environments  
- **Quest and Narrative Design** - Integrating story with gameplay mechanics
- **Combat Design** - Creating satisfying and balanced combat systems

### **Professional Development:**
- **Asset Integration** - Working with professional art assets
- **Performance Optimization** - Maintaining smooth gameplay in complex worlds
- **Project Organization** - Structuring large game projects
- **Save/Load Systems** - Game persistence and state management

---

## 🏆 Course Progression

### **Recommended Path:**
1. **Complete basic Bevy course first** - Master ECS fundamentals
2. **Work through lessons sequentially** - Each builds on previous concepts
3. **Experiment between lessons** - Try modifications and extensions
4. **Build your own features** - Add personal touches and ideas

### **Time Investment:**
- **Each lesson: 2-4 hours** of focused development
- **Complete course: 20-30 hours** including experimentation
- **Bonus projects: Unlimited** - extend into your own game!

### **Prerequisites Check:**
- ✅ Comfortable with Rust fundamentals
- ✅ Basic understanding of Bevy ECS
- ✅ Game development concepts (components, systems, resources)
- ✅ Completed basic [BEVY_COURSE.md](BEVY_COURSE.md) or equivalent

---

## 🚀 Getting Started

Ready to build your urban RPG platformer?

```bash
# Start with the first lesson
git checkout bevy-course-urban-rpg-01

# Run the game
cargo run --features dev

# Open the lesson guide
# (Each branch contains specific lesson instructions)
```

**Next Step:** Check out `bevy-course-urban-rpg-01` and begin building your urban world!

---

## 🌟 What Makes This Course Special

### **Real Asset Integration**
- Learn to work with professional game assets
- Understand asset optimization and organization
- Practice industry-standard asset pipelines

### **Complete Game Development**
- Build a full, playable game from start to finish
- Learn professional development patterns
- Create something you can share and be proud of

### **Advanced Bevy Techniques**
- Master complex ECS patterns
- Integrate multiple plugins and systems
- Optimize for performance and maintainability

### **RPG Design Mastery**
- Understand progression system design
- Learn to balance gameplay mechanics
- Create engaging player experiences

---

*Ready to dive in? Switch to `bevy-course-urban-rpg-01` and start your urban adventure!* 🏙️✨