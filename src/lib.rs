pub mod engine;
pub mod models;
pub mod physics;
use crate::models::{Billboard, Model};
use macroquad::prelude::*;
use std::ops::Neg;

#[derive(Clone)]
pub struct Rotation {
    pub roll: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub order: RotationOrder,
}

#[derive(Clone)]
pub enum RotationOrder {
    RPY,
    YPR,
}

pub trait Renderer {
    fn present(&mut self);
    fn clear_image(&mut self, color: Color);
    fn draw_model(&mut self, model: &Model);
    fn draw_billboard(&mut self, billboard: &Billboard);
}

pub trait Drawable {
    fn draw(&self, renderer: &mut Box<dyn Renderer>);
}

#[allow(non_snake_case)]
pub struct Camera {
    pub position: Vec3,
    pub velocity: Vec3,
    pub angle: Rotation,
    pub FOV: f32,
    pub aspect_ratio: f32, // expressed in height:width, aka 16:9 would be 9:16
    width_multiplier: f32,
    height_multiplier: f32,
}

impl Camera {
    pub fn update(&mut self) {
        self.width_multiplier = (self.FOV.min(160.).max(20.) / 2.).to_radians().tan();
        self.height_multiplier = self.aspect_ratio * self.width_multiplier;
        self.width_multiplier = 1. / self.width_multiplier;
        self.height_multiplier = 1. / self.height_multiplier;
    }
    pub fn default() -> Self {
        let mut t = Camera {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            angle: Rotation::default(),
            aspect_ratio: 9. / 16.,
            FOV: 90.,
            width_multiplier: 0.,
            height_multiplier: 0.,
        };
        t.update();
        t
    }
}

trait Lerp<T> {
    fn lerp_in_place(&mut self, point: T, t: f32);
}

impl Lerp<Vec2> for Vec2 {
    fn lerp_in_place(&mut self, point: Vec2, t: f32) {
        *self = *self * (1. - t) + point * t;
    }
}

impl Lerp<Vec3> for Vec3 {
    fn lerp_in_place(&mut self, point: Vec3, t: f32) {
        *self = *self * (1. - t) + point * t;
    }
}

impl std::fmt::Debug for Rotation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Rotation")
            .field("roll", &self.roll)
            .field("yaw", &self.yaw)
            .field("pitch", &self.pitch)
            .finish()
    }
}

impl Default for Rotation {
    fn default() -> Self {
        Self {
            roll: 0.,
            yaw: 0.,
            pitch: 0.,
            order: RotationOrder::RPY,
        }
    }
}

impl Neg for Rotation {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Rotation {
            roll: -self.roll,
            yaw: -self.yaw,
            pitch: -self.pitch,
            order: match self.order {
                RotationOrder::RPY => RotationOrder::YPR,
                RotationOrder::YPR => RotationOrder::RPY,
            },
        }
    }
}
