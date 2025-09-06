# 🎮 Bevy Learning Course

A comprehensive, hands-on Bevy game development learning course designed for systematic skill building. This repository demonstrates a structured approach to mastering Bevy's Entity Component System (ECS) through progressive lessons with real-world debugging scenarios.

## 🌟 **What Makes This Course Special**

- **Progressive Git Branches** - Each lesson is a separate branch showing incremental development
- **Real Debugging Scenarios** - Learn to solve actual compilation and configuration issues
- **Teaching-First Approach** - Designed for guided discovery rather than passive consumption
- **Production Setup** - Uses nightly Rust with optimized build configurations
- **Complete Documentation** - Includes teaching philosophy and development workflows

## 🎯 **Course Structure**

### **Part 1: Bevy Fundamentals**
| Lesson | Branch | Focus | Key Concepts |
|--------|--------|-------|--------------|
| 1 | `lesson-01` | Hello Bevy | Systems, Resources, Scheduling |
| 2 | `lesson-02` | Entity Component System | Spawning Entities, Components, Queries |
| 3 | `lesson-03` | Systems & Queries | Advanced Patterns, Filters, Cleanup |
| 4 | `lesson-04` | Resources & Events | Global State, Communication |

### **Part 2: Interactive Game Development**
| Lesson | Branch | Focus | Key Concepts |
|--------|--------|-------|--------------|
| 5 | `lesson-05-player-input` | Player Movement | Input Handling, Keyboard Controls |
| 6 | `lesson-06` | Physics Integration | Avian2D Physics, Realistic Movement |
| 7 | `lesson-07` | Game Objects | Enemies, Collectibles, Spawning |
| 8 | `lesson-08` | Collision Systems | Entity Interactions, Game Logic |

### **Part 3: Polish & Production** *(Coming Soon)*
| Lesson | Branch | Focus | Key Concepts |
|--------|--------|-------|--------------|
| 9 | `lesson-09` | UI Systems | HUD, Health Bars, Menus |
| 10 | `lesson-10` | Audio & Assets | Sound Effects, Music, Asset Management |
| 11 | `lesson-11` | Game States | Menus, Pause, Game Over |
| 12 | `lesson-12` | Advanced Features | Particles, Animations, Final Polish |

## 🚀 **Quick Start**

### **Prerequisites**
- Basic Rust knowledge (variables, functions, structs, traits)
- Understanding of ownership and borrowing concepts
- Development environment set up

### **Getting Started**
```bash
git clone https://github.com/YOUR_USERNAME/bevy-learning-course.git
cd bevy-learning-course

# Start with Lesson 1
git checkout lesson-01
cargo run --features dev
```

### **Following the Course**
1. **Read the theory** in `BEVY_COURSE.md`
2. **Switch to lesson branch**: `git checkout lesson-02`
3. **Run the code**: `cargo run --features dev`
4. **Compare changes**: `git diff lesson-01 lesson-02`
5. **Experiment** with the concepts

## 🎓 **Teaching Philosophy**

This course emphasizes:
- **Hands-on learning** over passive consumption
- **Understanding "why"** behind architectural decisions
- **Real debugging skills** through actual problem-solving
- **Systematic progression** with clear concept building
- **Interactive discovery** rather than rote memorization

See [`CLAUDE.md`](CLAUDE.md) for complete teaching guidelines.

## 🛠 **Development Setup**

### **Optimized for Learning**
- **Nightly Rust** with Cranelift backend for fast debug builds
- **Hot reloading** for rapid iteration
- **Development tools** built-in for debugging
- **Cross-platform** support (Native + Web/WASM)

### **Key Commands**
```bash
# Development with hot reloading
cargo run --features dev

# Release build
cargo run --release

# Web version (requires trunk)
trunk serve --open

# Clean build (fixes configuration issues)
cargo clean
```

## 📚 **Course Resources**

- **[`BEVY_COURSE.md`](BEVY_COURSE.md)** - Complete course guide with theory and examples
- **[`CLAUDE.md`](CLAUDE.md)** - Project documentation and teaching philosophy
- **Asset Files** - Sprites, fonts, and audio for hands-on examples
- **Branch History** - See exact code changes between lessons

## 🐛 **Common Issues & Solutions**

### **Compilation Problems**
```bash
# Clear cached build artifacts
cargo clean

# Ensure correct Rust toolchain
rustup show
```

### **Linker Issues on macOS**
The project includes optimized linker configuration. If you encounter linker errors, see the troubleshooting steps in Lesson 1.

### **Web Build Issues**
```bash
# Install trunk if needed
cargo install trunk

# Ensure wasm target is installed
rustup target add wasm32-unknown-unknown
```

## 🎮 **What You'll Build**

By the end of this course, you'll have created:
- **Interactive 2D Game** with player controls
- **Physics-Based Movement** using Avian2D
- **Enemy AI Systems** with spawning and behaviors
- **Collision Detection** and response systems
- **Complete UI** with menus and HUD elements
- **Audio Integration** with sound effects and music
- **Polished Game Experience** with particles and animations

## 🌟 **Contributing**

This is a learning resource! Contributions welcome:
- **Bug fixes** in lesson code
- **Additional exercises** for each lesson
- **Platform-specific setup guides**
- **Translations** of course materials
- **Advanced lesson ideas**

## 📄 **License**

This project is licensed under the terms in [`LICENSE.txt`](LICENSE.txt).

## 🙏 **Acknowledgments**

Inspired by excellent Bevy learning resources:
- [`bevy_new_2d`](https://github.com/TheBevyFlock/bevy_new_2d) - Project structure
- [`bevy-space`](https://github.com/perlindgren/bevy-space) - Educational approach
- [`sobevy`](https://codeberg.org/doomy/sobevy) - Build optimizations
- [Bevy Community](https://bevyengine.org/community/) - Ongoing support and inspiration

---

## 🎯 **Current Status**

**✅ Completed Lessons:**
- Lesson 1: Systems, Resources, and Debugging
- Lesson 2: Entity Component System Basics  
- Lesson 3: Advanced Queries and System Organization
- Lesson 5: Interactive Player Movement

**🚧 In Development:**
- Lesson 4: Resources & Events
- Lessons 6-12: Game mechanics and polish

**🎮 Ready to start learning Bevy? Check out [Lesson 1](../../tree/lesson-01)!**