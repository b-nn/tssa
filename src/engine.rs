use crate::models::{self, Model, Triangle};
use macroquad::prelude::*;
use std::{ops::Neg, slice::from_raw_parts};

// if the resolution is too high, it dies when image gets converted into a 1 dimensional array (you
// can't put too much memory on the stack apparently
pub const VIRTUAL_WIDTH: usize = 1920 / 4;
pub const VIRTUAL_HEIGHT: usize = 1080 / 4;
const DISABLE_BACKFACE_CULLING: bool = false;
const NEAR_PLANE: f32 = 0.001;

pub trait Drawable {
    fn draw(&self, state: &mut State);
}

pub struct Camera {
    pub position: Vec3,
    pub velocity: Vec3,
    pub angle: Rotation,
    pub FOV: f32,
    pub aspect_ratio: f32, // expressed in height:width, aka 16:9 would be 9:16
    width_multiplier: f32,
    height_multiplier: f32,
}

pub struct State {
    pub camera: Camera,
    depth_buffer: [[f32; VIRTUAL_WIDTH]; VIRTUAL_HEIGHT],
    image: [[[u8; 4]; VIRTUAL_WIDTH]; VIRTUAL_HEIGHT],
    texture: Texture2D,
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

fn flatten_image(image: &[[[u8; 4]; VIRTUAL_WIDTH]; VIRTUAL_HEIGHT]) -> &[u8] {
    unsafe {
        let ptr = image as *const _ as *const u8;
        let len = std::mem::size_of_val(image);
        std::slice::from_raw_parts(ptr, len)
    }
}

impl State {
    pub fn reset_image(&mut self) {
        self.image = [[[0, 0, 0, 0]; VIRTUAL_WIDTH]; VIRTUAL_HEIGHT];
        self.depth_buffer = [[100.0; VIRTUAL_WIDTH]; VIRTUAL_HEIGHT];
    }
    pub fn draw_model(&mut self, model: &Model) {
        let faces = project_planes(model, &self.camera);
        draw_planes(
            &faces,
            &mut self.image,
            &mut self.depth_buffer,
            &model.texture,
        );
    }
    pub fn draw_billboard(&mut self, position: Vec3, size: Vec2, texture: &Option<Image>) {
        draw_billboard(
            position,
            size,
            texture,
            &self.camera,
            &mut self.image,
            &mut self.depth_buffer,
        );
    }
    pub fn render_to_screen(&mut self) {
        self.texture.update_from_bytes(
            VIRTUAL_WIDTH as u32,
            VIRTUAL_HEIGHT as u32,
            flatten_image(&self.image),
        );
        draw_texture_ex(
            &self.texture,
            0.,
            0.,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(screen_width(), screen_height())),
                ..Default::default()
            },
        );
    }
    pub fn draw(&mut self, object: &dyn Drawable) {
        object.draw(self);
    }
    pub fn init() -> Self {
        let temp_image = Image::gen_image_color(
            VIRTUAL_WIDTH.try_into().unwrap(),
            VIRTUAL_HEIGHT.try_into().unwrap(),
            WHITE,
        );
        let texture = Texture2D::from_image(&temp_image);
        texture.set_filter(FilterMode::Nearest);
        State {
            camera: Camera::default(),
            depth_buffer: [[100.0; VIRTUAL_WIDTH]; VIRTUAL_HEIGHT],
            image: [[[12, 20, 22, 255]; VIRTUAL_WIDTH]; VIRTUAL_HEIGHT],
            texture: texture,
        }
    }
}

#[derive(Clone)]
pub struct Rotation {
    pub roll: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub order: Rotation_Order,
}

#[derive(Clone)]
pub enum Rotation_Order {
    RPY,
    YPR,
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
            order: Rotation_Order::RPY,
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
                Rotation_Order::RPY => Rotation_Order::YPR,
                Rotation_Order::YPR => Rotation_Order::RPY,
            },
        }
    }
}

pub fn transform(point: &Vec3, camera: &Camera, local_angle: &Rotation) -> Vec3 {
    rotate(
        move_point(rotate(*point, local_angle), -camera.position),
        &camera.angle,
    )
}
pub fn transform_triangle(mut tri: Triangle, camera: &Camera, local_angle: &Rotation) -> Triangle {
    for point in &mut tri.vertices {
        *point = transform(point, camera, local_angle);
    }
    tri
}

pub fn camera_to_screen(point: Vec3, camera: &Camera) -> Vec3 {
    if point.z < NEAR_PLANE - 0.0005 {
        return Vec3::ZERO;
    };
    let width = camera.width_multiplier;
    let height = camera.height_multiplier;
    let z = point.z;
    let x = ((point.x * width / z + 1.0) / 2.0) * VIRTUAL_WIDTH as f32;
    let y = ((point.y * height / z - 1.0) / -2.0) * VIRTUAL_HEIGHT as f32;
    Vec3 { x: x, y: y, z: z }
}

fn rotate(point: Vec3, rotation: &Rotation) -> Vec3 {
    match rotation.order {
        Rotation_Order::RPY => {
            let temp = Vec3 {
                x: point.x * rotation.roll.cos() - point.y * rotation.roll.sin(),
                y: point.x * rotation.roll.sin() + point.y * rotation.roll.cos(),
                z: point.z,
            };
            let temp = Vec3 {
                x: temp.x * rotation.yaw.cos() - temp.z * rotation.yaw.sin(),
                y: temp.y,
                z: temp.x * rotation.yaw.sin() + temp.z * rotation.yaw.cos(),
            };
            Vec3 {
                x: temp.x,
                y: temp.y * rotation.pitch.cos() - temp.z * rotation.pitch.sin(),
                z: temp.y * rotation.pitch.sin() + temp.z * rotation.pitch.cos(),
            }
        }
        Rotation_Order::YPR => {
            let temp = Vec3 {
                x: point.x,
                y: point.y * rotation.pitch.cos() - point.z * rotation.pitch.sin(),
                z: point.y * rotation.pitch.sin() + point.z * rotation.pitch.cos(),
            };
            let temp = Vec3 {
                x: temp.x * rotation.yaw.cos() - point.z * rotation.yaw.sin(),
                y: temp.y,
                z: temp.x * rotation.yaw.sin() + point.z * rotation.yaw.cos(),
            };
            Vec3 {
                x: temp.x * rotation.roll.cos() - temp.y * rotation.roll.sin(),
                y: temp.x * rotation.roll.sin() + temp.y * rotation.roll.cos(),
                z: temp.z,
            }
        }
    }
}

fn move_point(point: Vec3, movement: Vec3) -> Vec3 {
    return Vec3 {
        x: point.x + movement.x,
        y: point.y + movement.y,
        z: point.z + movement.z,
    };
}

fn vec2_to_3(vec: Vec2) -> Vec3 {
    vec3(vec.x, vec.y, 0.0)
}

// negative when second is to the right compared to first,
// otherwise positive
fn signed_area_triangle(first: Vec2, second: Vec2) -> f32 {
    vec2_to_3(first).cross(vec2_to_3(second)).z / 2.0
}

fn max_x(vertici: &[Vec2; 3]) -> usize {
    vertici[0]
        .x
        .max(vertici[1].x)
        .max(vertici[2].x)
        .min(VIRTUAL_WIDTH as f32)
        .ceil() as usize
}

fn max_y(vertici: &[Vec2; 3]) -> usize {
    vertici[0]
        .y
        .max(vertici[1].y)
        .max(vertici[2].y)
        .min(VIRTUAL_HEIGHT as f32)
        .ceil() as usize
}

fn min_x(vertici: &[Vec2; 3]) -> usize {
    vertici[0]
        .x
        .min(vertici[1].x)
        .min(vertici[2].x)
        .max(0.)
        .floor() as usize
}

fn min_y(vertici: &[Vec2; 3]) -> usize {
    vertici[0]
        .y
        .min(vertici[1].y)
        .min(vertici[2].y)
        .max(0.)
        .floor() as usize
}

fn xy_in_bounds(x: usize, y: usize) -> bool {
    if x < 0 || y < 0 {
        return false;
    }
    if x >= VIRTUAL_WIDTH || y >= VIRTUAL_HEIGHT {
        return false;
    }
    true
}

fn vec2_in_bounds(vector: Vec2) -> Option<(usize, usize)> {
    let x = vector.x as usize;
    let y = vector.y as usize;
    if x < 0 || y < 0 {
        return None;
    }
    if x >= VIRTUAL_WIDTH || y >= VIRTUAL_HEIGHT {
        return None;
    }
    Some((x, y))
}

fn get_color(
    texture: &[[u8; 4]],
    coordinates: Vec2,
    width: usize,
    height: usize,
) -> Option<[u8; 4]> {
    let x = ((coordinates.x * width as f32) as usize).clamp(0, width);
    let y = ((coordinates.y * height as f32) as usize).clamp(0, height);
    let index = x + y * width;
    if index >= width * height {
        return None;
    }
    Some(texture[index])
}

pub fn draw_planes(
    faces: &Vec<Triangle>,
    image: &mut [[[u8; 4]; VIRTUAL_WIDTH]; VIRTUAL_HEIGHT],
    depth_buffer: &mut [[f32; VIRTUAL_WIDTH]; VIRTUAL_HEIGHT],
    texture: &Option<Image>,
) {
    for face in faces {
        let vertici = face.vertices.map(|x| x.xy());
        let depth = face.vertices.map(|x| x.z);
        let min_depth = depth[0].min(depth[1]).min(depth[2]);
        let min = (min_x(&vertici), min_y(&vertici));
        let max = (max_x(&vertici), max_y(&vertici));
        for x in min.0..max.0 {
            for y in min.1..max.1 {
                let c = x;
                let r = y;
                if depth_buffer[r][c] < min_depth {
                    continue;
                }
                let pixel = vec2(x as f32, y as f32);
                let weight2 = signed_area_triangle(vertici[1] - vertici[0], pixel - vertici[0]);
                let weight1 = signed_area_triangle(vertici[0] - vertici[2], pixel - vertici[0]);
                if weight1.signum() != weight2.signum() {
                    continue;
                }
                let weight0 = signed_area_triangle(vertici[2] - vertici[1], pixel - vertici[1]);
                if weight0.signum() != weight1.signum() {
                    continue;
                }
                let total_area = weight1 + weight0 + weight2;
                let true_depth = 1.
                    / (1. / depth[0] * (weight0 / total_area)
                        + 1. / depth[1] * (weight1 / total_area)
                        + 1. / depth[2] * (weight2 / total_area));

                if xy_in_bounds(x, y) {
                    if depth_buffer[r][c] < true_depth {
                        continue;
                    }

                    depth_buffer[r][c] = true_depth;
                    match texture {
                        // WARNING: THE WEIGHTS MUST BE DIVIDED BY THE TOTAL_AREA AFTER BEING
                        // USED!!!!!! OTHERWISE THEY WILL SCALE BASED ON THE VISUAL AREA!!!!!
                        Some(texture) => {
                            let coordinate = (face.texture_coordinates[0] * weight0
                                + face.texture_coordinates[1] * weight1
                                + face.texture_coordinates[2] * weight2)
                                / total_area;
                            let color = match get_color(
                                texture.get_image_data(),
                                coordinate,
                                texture.width(),
                                texture.height(),
                            ) {
                                None => [0, 255, 255, 255],
                                Some(x) => x,
                            };

                            image[r][c] = [color[0], color[1], color[2], 255];
                        }
                        None => {
                            let hmm = (face.normals[0] * weight0
                                + face.normals[1] * weight1
                                + face.normals[2] * weight2)
                                / total_area;
                            image[r][c] = [
                                (hmm.x * 122. + 122.) as u8,
                                (hmm.y * 122. + 122.) as u8,
                                (hmm.z * 122. + 122.) as u8,
                                255,
                            ];
                        }
                    }
                }
            }
        }
    }
}

// clips triangles to the near plane, must be fed a list to append the new triangles created by the
// clipping process (clipping may require a triangle to be split into 2)
fn clip_and_project(list: &mut Vec<Triangle>, mut candidate: Triangle) {
    let t = candidate.vertices;
    match (
        t[0].z < NEAR_PLANE,
        t[1].z < NEAR_PLANE,
        t[2].z < NEAR_PLANE,
    ) {
        (true, true, true) => (),
        (false, false, false) => list.push(candidate),
        (false, false, true) | (false, true, false) | (true, false, false) => {
            while candidate.vertices[0].z > NEAR_PLANE {
                candidate.rotate();
            }
            let t = candidate.vertices;
            assert!(t[0].z != t[1].z && t[0].z != t[2].z);
            let weight1_to_0 = (NEAR_PLANE - t[1].z) / (t[0].z - t[1].z);
            let weight2_to_0 = (NEAR_PLANE - t[2].z) / (t[0].z - t[2].z);
            let vertices = candidate.vertices;
            let texture = candidate.texture_coordinates;
            let normals = candidate.normals;

            candidate.vertices[1].lerp_in_place(t[0], weight1_to_0);
            candidate.vertices[2].lerp_in_place(t[0], weight2_to_0);
            let anchor = candidate.normals[0];
            candidate.normals[1].lerp_in_place(anchor, weight1_to_0);
            candidate.normals[2].lerp_in_place(anchor, weight2_to_0);
            let anchor = candidate.texture_coordinates[0];
            candidate.texture_coordinates[1].lerp_in_place(anchor, weight1_to_0);
            candidate.texture_coordinates[2].lerp_in_place(anchor, weight2_to_0);
            let new1 = Triangle {
                vertices: [vertices[1], vertices[2], candidate.vertices[2]],
                normals: [normals[1], normals[2], candidate.normals[2]],
                texture_coordinates: [texture[1], texture[2], candidate.texture_coordinates[2]],
            };
            let new2 = Triangle {
                vertices: [vertices[1], candidate.vertices[2], candidate.vertices[1]],
                normals: [normals[1], candidate.normals[2], candidate.normals[1]],
                texture_coordinates: [
                    texture[1],
                    candidate.texture_coordinates[2],
                    candidate.texture_coordinates[2],
                ],
            };
            list.push(new1);
            list.push(new2);
        }
        (false, true, true) | (true, true, false) | (true, false, true) => {
            while candidate.vertices[0].z < NEAR_PLANE {
                candidate.rotate();
            }
            let t = candidate.vertices;
            assert!(t[0].z != t[1].z && t[0].z != t[2].z);
            let weight1_to_0 = (NEAR_PLANE - t[1].z) / (t[0].z - t[1].z);
            let weight2_to_0 = (NEAR_PLANE - t[2].z) / (t[0].z - t[2].z);

            candidate.vertices[1].lerp_in_place(t[0], weight1_to_0);
            candidate.vertices[2].lerp_in_place(t[0], weight2_to_0);
            let anchor = candidate.normals[0];
            candidate.normals[1].lerp_in_place(anchor, weight1_to_0);
            candidate.normals[2].lerp_in_place(anchor, weight2_to_0);
            let anchor = candidate.texture_coordinates[0];
            candidate.texture_coordinates[1].lerp_in_place(anchor, weight1_to_0);
            candidate.texture_coordinates[2].lerp_in_place(anchor, weight2_to_0);
            list.push(candidate);
            // when weight = 0 then it's at t[1]
        }
    }
}

pub fn project_planes(model: &Model, camera: &Camera) -> Vec<Triangle> {
    if model.triangles.len() == 0 {
        return vec![];
    }
    let mut new_faces: Vec<Triangle> = vec![];
    let triangles = model
        .triangles
        .iter()
        .map(|x| transform_triangle(x.clone(), camera, &model.angle));
    for face in triangles {
        clip_and_project(&mut new_faces, face);
    }
    for tri in &mut new_faces {
        tri.vertices = tri.vertices.map(|x| camera_to_screen(x, camera));
    }
    if !DISABLE_BACKFACE_CULLING {
        new_faces = new_faces
            .iter()
            .filter_map(|x| {
                if signed_area_triangle(
                    (x.vertices[2] - x.vertices[0]).xy(),
                    (x.vertices[1] - x.vertices[0]).xy(),
                ) > 0.
                {
                    None
                } else {
                    Some(x.clone())
                }
            })
            .collect::<Vec<_>>();
    }
    new_faces.sort_by(|first, second| {
        let avg1 = first.vertices[0].z + first.vertices[1].z + first.vertices[2].z;
        let avg2 = second.vertices[0].z + second.vertices[1].z + second.vertices[2].z;
        avg1.total_cmp(&avg2)
    });
    // new_faces.reverse();

    new_faces
}

// pub fn draw_vertices(
//     model: &Model,
//     camera: &Camera,
//     image: &mut [[[u8; 4]; VIRTUAL_WIDTH]; VIRTUAL_HEIGHT],
//     depth_buffer: &mut [[f32;VIRTUAL_WIDTH]; VIRTUAL_HEIGHT],
// ) {
//     let projected_points = model
//         .vertices
//         .iter()
//         .filter_map(|x| camera_to_screen(transform(x, camera, &model.angle)));
//     for point in projected_points {
//         if let (Some(array_position), Some(array_position2)) = (
//             vec2_to_index(point.xy()),
//             vec2_to_index(point.xy() - vec2(1., 1.)),
//         ) {
//             if depth_buffer[array_position] >= point.z - 0.1 {
//                 image[array_position] = [0, 0, 255, 255];
//                 image[array_position - 1] = [0, 0, 255, 255];
//                 image[array_position2 + 1] = [0, 0, 255, 255];
//                 image[array_position2] = [0, 0, 255, 255];
//             }
//         }
//     }
// }

pub fn draw_plane_outlines(
    faces: &Vec<Triangle>,
    depth_buffer: &mut [[f32; VIRTUAL_WIDTH]; VIRTUAL_HEIGHT],
    image: &mut [[[u8; 4]; VIRTUAL_WIDTH]; VIRTUAL_HEIGHT],
) {
    for face in faces {
        let vertici = face.vertices.map(|x| x.xy());
        let depth = face.vertices.map(|x| x.z);
        let mut valid_triangle = true;
        for index in 0..3 {
            let vertex = vertici[index];
            let depth = depth[index];
            if let Some(point) = vec2_in_bounds(vertex) {
                if depth_buffer[point.0][point.1] <= depth - 0.10 {
                    valid_triangle = false;
                }
            }
        }
        if !valid_triangle {
            continue;
        }
        draw_line_software(depth_buffer, image, vertici[0], vertici[1]);
        draw_line_software(depth_buffer, image, vertici[2], vertici[1]);
        draw_line_software(depth_buffer, image, vertici[2], vertici[0]);
    }
}

// I added software to the end because macroquad already had a draw_line() function
fn draw_line_software(
    depth_buffer: &mut [[f32; VIRTUAL_WIDTH]; VIRTUAL_HEIGHT],
    image: &mut [[[u8; 4]; VIRTUAL_WIDTH]; VIRTUAL_HEIGHT],
    point1: Vec2,
    point2: Vec2,
) {
    let direction = point2 - point1;
    for t in (0..=1000).map(|x| x as f32 / 1000.) {
        let position = point1 + direction * t;
        if let Some(point) = vec2_in_bounds(position) {
            image[point.1][point.0] = [0, 0, 0, 255];
        }
    }
}

pub fn intersection_test(
    origin: Vec3,
    direction: Vec3,
    triangles: &Vec<Triangle>,
) -> Option<(Vec3, &Triangle)> {
    let mut minimum: Option<(Vec3, &Triangle)> = None;
    for triangle in triangles {
        if let Some(x) = moller_trumbore_intersection(origin, direction, triangle) {
            if let Some(y) = minimum {
                if x.distance(origin) < y.0.distance(origin) {
                    minimum = Some((x, triangle));
                }
            } else {
                minimum = Some((x, triangle));
            }
        }
    }
    minimum
}

pub fn draw_skybox(camera: &Camera) {
    let inverse_angle = -camera.angle.clone();
    for x in 0..VIRTUAL_WIDTH {
        for y in 0..VIRTUAL_HEIGHT {
            let local_x = x as f32 / VIRTUAL_WIDTH as f32 * 2. - 1.;
            let local_y = y as f32 / VIRTUAL_HEIGHT as f32 * 2. - 1.;
        }
    }
}

fn moller_trumbore_intersection(
    origin: Vec3,
    direction: Vec3,
    triangle: &Triangle,
) -> Option<Vec3> {
    let e1 = triangle.vertices[1] - triangle.vertices[0];
    let e2 = triangle.vertices[2] - triangle.vertices[0];

    let ray_cross_e2 = direction.cross(e2);
    let det = e1.dot(ray_cross_e2);

    if det > -f32::EPSILON && det < f32::EPSILON {
        return None; // This ray is parallel to this triangle.
    }

    let inv_det = 1.0 / det;
    let s = origin - triangle.vertices[0];
    let u = inv_det * s.dot(ray_cross_e2);
    if u < 0.0 || u > 1.0 {
        return None;
    }

    let s_cross_e1 = s.cross(e1);
    let v = inv_det * direction.dot(s_cross_e1);
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    // At this stage we can compute t to find out where the intersection point is on the line.
    let t = inv_det * e2.dot(s_cross_e1);

    if t > f32::EPSILON {
        // ray intersection
        let intersection_point = origin + direction * t;
        return Some(intersection_point);
    } else {
        // This means that there is a line intersection but not a ray intersection.
        return None;
    }
}

pub fn draw_billboard(
    position: Vec3,
    size: Vec2,
    texture: &Option<Image>,
    camera: &Camera,
    image: &mut [[[u8; 4]; VIRTUAL_WIDTH]; VIRTUAL_HEIGHT],
    depth_buffer: &mut [[f32; VIRTUAL_WIDTH]; VIRTUAL_HEIGHT],
) {
    let mut position_in_camera_space = transform(&position, camera, &Rotation::default());
    position_in_camera_space.x -= size.x / 2.;
    position_in_camera_space.y += size.y / 2.;
    let top_left = camera_to_screen(position_in_camera_space.clone(), camera);
    position_in_camera_space.x += size.x;
    let top_right = camera_to_screen(position_in_camera_space.clone(), camera);
    position_in_camera_space.y -= size.y;
    let bottom_right = camera_to_screen(position_in_camera_space.clone(), camera);
    position_in_camera_space.x -= size.x;
    let bottom_left = camera_to_screen(position_in_camera_space.clone(), camera);
    let first_tri = Triangle {
        vertices: [bottom_left, top_right, top_left],
        normals: [Vec3::ZERO, Vec3::ZERO, Vec3::ZERO],
        texture_coordinates: [vec2(0., 1.), vec2(1., 0.), vec2(0., 0.)],
    };
    let second_tri = Triangle {
        vertices: [bottom_left, bottom_right, top_right],
        normals: [Vec3::NEG_Z, Vec3::NEG_Z, Vec3::NEG_Z],
        texture_coordinates: [vec2(0., 1.), vec2(1., 1.), vec2(1., 0.)],
    };
    draw_planes(&vec![first_tri, second_tri], image, depth_buffer, texture);
}
