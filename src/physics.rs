use std::u32;

use macroquad::{math::Vec3, miniquad::VertexStep, rand::rand};

use crate::*;

const U32_MAX_AS_F32: f32 = u32::MAX as f32;

#[derive(Clone)]
pub struct Silly {
    pub position: Vec3,
    pub velocity: Vec3,
    pub gravity: Vec3,
    pub kind: SillyType,
    pub goal_position: Vec3,
}

#[derive(Clone)]
pub enum SillyType {
    Normal,
    MinSpeed,
    Boost,
    GoalSeeker,
    NoGravity,
}

impl Silly {
    pub fn special(&mut self) {
        match self.kind {
            SillyType::Normal | SillyType::Boost => (),
            SillyType::MinSpeed => {
                if self.velocity.length_squared() < 2. * 2. {
                    let l = self.velocity.length();
                    self.velocity *= 2. / l;
                }
            }
            SillyType::NoGravity => {
                if self.velocity.length_squared() == 0. {
                    self.velocity = Vec3::NEG_Y * 10.;
                }
            }
            SillyType::GoalSeeker => {
                let dir = (self.goal_position - self.position) * 5.;
                self.gravity = Vec3::NEG_Y * 80. + dir;
            }
        }
    }
    fn special_on_bounce(&mut self) {
        match self.kind {
            SillyType::Boost => {
                let t = self.velocity.length();
                self.velocity *= (t + 0.1) / t;
            }
            _ => (),
        }
    }
    pub fn new(kind: SillyType, goal_position: Vec3) -> Self {
        let mut temp = Silly {
            position: Vec3::ZERO,
            velocity: vec3(0., 0., 0.),
            gravity: vec3(0., -80., 0.),
            kind: kind.clone(),
            goal_position: goal_position,
        };
        match kind {
            SillyType::NoGravity => {
                temp.gravity = Vec3::ZERO;
                temp.velocity = vec3(0., -5., 0.);
            }
            _ => (),
        }
        temp
    }
    pub fn reset(&mut self) {
        *self = Silly::new(self.kind.clone(), self.goal_position);
    }
}

pub fn tick(dt: f32, thing: &mut Silly, planes: &Vec<Triangle>) {
    thing.velocity += thing.gravity * dt;
    let mut exit = false;
    let mut depth = 0;
    while !exit && depth < 100 {
        if let Some(x) = intersection_test(thing.position, thing.velocity, planes) {
            if x.0.distance(thing.position) < thing.velocity.length() * dt {
                // thing.velocity -= thing.velocity * x.0.distance(thing.position);
                let triangle = x.1;
                let normal = (triangle.vertices[1] - triangle.vertices[0])
                    .cross(triangle.vertices[2] - triangle.vertices[0])
                    .normalize();
                thing.position = x.0 + normal * 0.0001;
                thing.velocity = thing.velocity - normal.dot(thing.velocity) * normal * 2.;
            } else {
                exit = true;
            }
            thing.special_on_bounce();
            depth += 1;
        } else {
            exit = true;
        }
    }
    if depth >= 90 {
        println!("wtf");
    }
    thing.position += thing.velocity * dt;
}
