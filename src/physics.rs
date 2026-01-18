use std::u32;

use macroquad::{math::Vec3, miniquad::VertexStep, rand::rand};

use crate::*;

const U32_MAX_AS_F32: f32 = u32::MAX as f32;

#[derive(Clone)]
pub struct Silly {
    pub position: Vec3,
    pub velocity: Vec3,
    pub gravity: Vec3,
}

pub enum Silly_Type {
    Normal,
    MinSpeed,
    Boost,
    GoalSeeker,
    NoGravity,
}

impl Default for Silly {
    fn default() -> Self {
        Silly {
            position: Vec3::ZERO,
            velocity: vec3(
                rand() as f32 / U32_MAX_AS_F32 / 3.,
                rand() as f32 / U32_MAX_AS_F32 / 3.,
                rand() as f32 / U32_MAX_AS_F32 / 3.,
            ),
            gravity: vec3(0., -80., 0.),
        }
    }
}

pub fn tick(
    dt: f32,
    gravity: &mut Vec3,
    position: &mut Vec3,
    velocity: &mut Vec3,
    planes: &Vec<Triangle>,
) {
    *velocity += *gravity * dt;
    let mut exit = false;
    let mut depth = 0;
    while !exit && depth < 100 {
        if let Some(x) = intersection_test(*position, *velocity, planes) {
            if x.0.distance_squared(*position) < velocity.length_squared() * dt * dt {
                *velocity -= *velocity * x.0.distance(*position);
                let triangle = x.1;
                let normal = (triangle.vertices[1] - triangle.vertices[0])
                    .cross(triangle.vertices[2] - triangle.vertices[0])
                    .normalize();
                *position = x.0 + normal * 0.00001;
                *velocity = *velocity - normal.dot(*velocity) * normal * 2.;
            } else {
                exit = true;
            }
            depth += 1;
        } else {
            exit = true;
        }
    }
    if depth >= 100 {
        println!("wtf");
    }
    *position += *velocity * dt;
}
