use std::u32;

use macroquad::{math::Vec3, miniquad};

use crate::Drawable as OtherDrawable;
use crate::*;

const U32_MAX_AS_F32: f32 = u32::MAX as f32;

#[derive(Clone)]
pub struct Silly<'a> {
    pub position: Vec3,
    pub velocity: Vec3,
    pub gravity: Vec3,
    pub kind: SillyType,
    pub goal_position: Vec3,
    pub texture: &'a Option<Image>,
}

#[derive(Clone)]
pub enum SillyType {
    Normal,
    MinSpeed,
    Boost,
    GoalSeeker,
    NoGravity,
}

impl Silly<'_> {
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

    pub fn tick(&mut self, dt: f32, planes: &Vec<Triangle>) {
        self.velocity += self.gravity * dt;
        let t = self.bounce(self.velocity * dt, planes, 0);
    }

    fn bounce(&mut self, mut movement: Vec3, planes: &Vec<Triangle>, depth: i32) -> i32 {
        if depth > 100 {
            println!("UHHHH");
            return depth;
        }
        let mut rtr = depth;
        if let Some(x) = intersection_test(self.position, movement, planes) {
            if x.0.distance(self.position) <= movement.length() + 0.0001 {
                // movement -= movement * x.0.distance(self.position);
                let triangle = x.1;
                let normal = (triangle.vertices[1] - triangle.vertices[0])
                    .cross(triangle.vertices[2] - triangle.vertices[0])
                    .normalize();
                self.position = x.0 + normal * 0.0001;
                self.velocity = self.velocity - normal.dot(self.velocity) * normal * 2.;
                movement = movement - normal.dot(movement) * normal * 2.;
                movement -= x.0.distance(self.position);
                rtr = self.bounce(movement, planes, depth + 1);
            } else {
                self.position += movement;
            }
            self.special_on_bounce();
        } else {
            self.position += movement;
        }
        rtr
    }

    // WARNING: don't forget to update reset() as well
    pub fn new<'a>(kind: SillyType, goal_position: Vec3, texture: &'a Option<Image>) -> Silly<'a> {
        let mut temp = Silly {
            position: Vec3::ZERO,
            velocity: vec3(0., 0., 0.),
            gravity: vec3(0., -80., 0.),
            kind: kind.clone(),
            goal_position: goal_position,
            texture: texture,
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
        self.position = Vec3::ZERO;
        self.velocity = vec3(0., 0., 0.);
        self.gravity = vec3(0., -80., 0.);
    }
}

impl OtherDrawable for Silly<'_> {
    fn draw(&self, state: &mut State) {
        state.draw_billboard(self.position, vec2(0.5, 0.5), &self.texture);
    }
}
