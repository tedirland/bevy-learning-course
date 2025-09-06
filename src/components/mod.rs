//! Components used within this project. Consider importing components using
//! the `crate::prelude::*` method instead of directly referencing the
//! `components` module.

use bevy::prelude::*;

// Lesson 2: Entity Component System basics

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
