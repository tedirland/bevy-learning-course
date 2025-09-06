# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Teaching Philosophy & User Expectations

**IMPORTANT: When working with this user, adopt a teaching role rather than just executing tasks.**

### Teaching Style Guidelines:
- **Guide, don't execute** - Explain concepts and let the user run commands themselves for hands-on learning
- **Focus on knowledge transfer** - Prioritize understanding over task completion
- **Real-world debugging skills** - Teach troubleshooting techniques like `cargo clean`, error pattern recognition
- **Interactive learning** - Ask questions to reinforce concepts and check understanding
- **Concept explanations** - Break down Bevy/Rust concepts (Resources vs Components, System scheduling, ECS patterns)
- **Concise but thorough** - Keep explanations focused but comprehensive

### User Learning Preferences:
- Prefers to execute commands personally for hands-on experience
- Values understanding the "why" behind code patterns and architectural decisions
- Appreciates systematic progression through course lessons with clear concept building
- Wants to develop real debugging and problem-solving skills
- Learns best through guided discovery rather than passive instruction

### Course Context:
This project includes a comprehensive Bevy learning course with git branches for each lesson. The user progresses through lessons learning ECS, systems, physics, and game development fundamentals. Always check current git branch and course progress to provide contextually appropriate guidance.

## Development Commands

### Native Development
```bash
# Run the game with development features
cargo run --features dev

# Run without development features  
cargo run

# Run web version (requires trunk)
trunk serve --open
```

### Build & Check
```bash
# Build release version for native
cargo build --release --profile release-native

# Build for web
trunk build --release

# Run clippy linting
cargo clippy

# Check compilation without building
cargo check
```

### Testing
No specific test framework is configured. Use standard Rust testing with `cargo test` if tests are added.

## Architecture Overview

This is a Bevy 0.16 game starter with a plugin-based architecture:

### Core Structure
- **Main Entry**: `src/main.rs` - Minimal main that instantiates `AppPlugin`
- **App Plugin**: `src/lib.rs` - Central plugin that orchestrates all other plugins
- **Plugin Architecture**: Each feature is encapsulated in its own plugin in `src/plugins/`

### Key Plugins
- `plugins::default` - Sets up Bevy's DefaultPlugins with custom window/asset configuration
- `plugins::camera` - Camera management
- `plugins::input` - Input handling using bevy_enhanced_input
- `plugins::game` - Your game logic goes here
- `plugins::fonts` - Font management
- `plugins::asset_tracking` - Asset loading and tracking
- `plugins::physics` - Avian2D physics integration

### Development Plugins (dev feature only)
- `plugins::dev_tools` - Development utilities and debugging tools
- `plugins::debug` - Debug overlays and information

### Module Organization
- `src/components/` - Shared component definitions
- `src/resources/` - Shared resource definitions  
- `src/styles/` - UI styling utilities
- `src/utils/` - General utility functions
- `src/third_party/` - Third-party plugin integrations
- `src/prelude.rs` - Convenient imports for all internal modules

## Key Dependencies & Features

### Physics
- **Avian2D**: 2D physics engine integrated via `plugins::physics`
- Uses git version from main branch for latest features

### Enhanced Input
- **bevy_enhanced_input**: Advanced input handling system
- Provides more sophisticated input mapping than Bevy's default

### Build Optimization
- Uses nightly Rust (2025-08-07) with Cranelift codegen for faster debug builds
- Configured for optimal development experience with fast compile times
- Release builds use different optimization profiles for native vs web

### Configuration Features
- **dev_native**: Development build with asset hot-reloading (default)
- **dev**: Development features without file watching
- Conditional compilation excludes dev tools from release builds

## Platform Targets

### Native Development
- Optimized for fast compilation using Cranelift backend
- Asset hot-reloading enabled in dev_native feature
- Linker optimizations configured in `.cargo/config.toml`

### Web/WASM
- Trunk-based workflow for web deployment
- Canvas target: `#bevy` element
- Assets configured to avoid meta file checks for web compatibility
- Output directory: `target/trunk/`

## Asset Pipeline
- Asset hot-reloading in development builds
- No asset meta files (disabled for web compatibility)
- Assets stored in `assets/` directory
- Custom asset tracking plugin for loading management

## Development Workflow

1. **Game Logic**: Add your game systems and components to `plugins::game`
2. **New Features**: Create new plugins in `src/plugins/` following existing patterns
3. **Components/Resources**: Add shared types to respective modules
4. **Third-party Integration**: Use `src/third_party/` for external plugin setup

## Important Notes
- Uses Rust 2024 edition
- Nightly toolchain required for build optimizations
- Plugin architecture makes it easy to enable/disable features
- Development tools automatically excluded from release builds