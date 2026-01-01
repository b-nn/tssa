use macroquad::prelude::*;

pub const VIRTUAL_WIDTH: usize = 1920 / 4;
pub const VIRTUAL_HEIGHT: usize = 1080 / 4;
const DISABLE_BACKFACE_CULLING: bool = true;

fn project(point: &Vec3, camera: &Camera) -> Option<Vec3> {
    global_to_screen(rotate(
        move_point(*point, -camera.position),
        camera.angle_xz,
        camera.angle_y,
    ))
}

fn global_to_screen(point: Vec3) -> Option<Vec3> {
    if point.z < 0.001 {
        return None;
    }
    let z = point.z.max(0.01);
    let x = ((point.x / z + 1.0) / 2.0) * VIRTUAL_WIDTH as f32;
    let y = ((point.y / z - 1.0) / -2.0) * VIRTUAL_HEIGHT as f32;
    Some(Vec3 { x: x, y: y, z: z })
}

fn rotate(point: Vec3, angle_xz: f32, angle_y: f32) -> Vec3 {
    let temp = Vec3 {
        x: point.x * angle_xz.cos() - point.z * angle_xz.sin(),
        y: point.y,
        z: point.x * angle_xz.sin() + point.z * angle_xz.cos(),
    };
    Vec3 {
        x: temp.x,
        y: temp.y * angle_y.cos() - temp.z * angle_y.sin(),
        z: temp.y * angle_y.sin() + temp.z * angle_y.cos(),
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

pub fn draw_planes(
    faces: &Vec<[Vec3; 3]>,
    image: &mut [[u8; 4]],
    depth_buffer: &mut [f32; (VIRTUAL_HEIGHT * VIRTUAL_WIDTH) as usize],
) {
    for face in faces {
        let vertici = face.map(|x| x.xy());
        let depth = face.map(|x| x.z);
        let min_depth = depth[0].min(depth[1]).min(depth[2]);
        let min = (min_x(&vertici), min_y(&vertici));
        let max = (max_x(&vertici), max_y(&vertici));
        for x in min.0..max.0 {
            for y in min.1..max.1 {
                if depth_buffer[(x + VIRTUAL_WIDTH * y) as usize] < min_depth {
                    continue;
                }
                let pixel = vec2(x as f32, y as f32);
                let total_area =
                    signed_area_triangle(vertici[1] - vertici[0], vertici[2] - vertici[0]).abs();
                let weight2 =
                    signed_area_triangle(vertici[1] - vertici[0], pixel - vertici[0]) / total_area;
                let weight1 =
                    signed_area_triangle(vertici[0] - vertici[2], pixel - vertici[0]) / total_area;
                let weight0 =
                    signed_area_triangle(vertici[2] - vertici[1], pixel - vertici[1]) / total_area;
                let true_depth = 1.
                    / (1. / depth[0] * weight0.abs()
                        + 1. / depth[1] * weight1.abs()
                        + 1. / depth[2] * weight2.abs());
                if depth_buffer[(x + VIRTUAL_WIDTH * y) as usize] < true_depth {
                    continue;
                }

                if weight0.signum() == weight1.signum() && weight1.signum() == weight2.signum() {
                    depth_buffer[(x + VIRTUAL_WIDTH * y) as usize] = true_depth;
                    image[(x + VIRTUAL_WIDTH * y) as usize] = [
                        (true_depth * 55.) as u8,
                        (true_depth * 55.) as u8,
                        (true_depth * 55.) as u8,
                        255,
                    ];
                }
            }
        }
    }
}

pub fn project_planes(
    points: &Vec<Vec3>,
    faces: &Vec<[u32; 3]>,
    camera: &Camera,
) -> Vec<[Vec3; 3]> {
    let mut new_faces: Vec<[Vec3; 3]> = vec![];
    for pair in faces {
        let point1 = project(&points[pair[0] as usize], camera);
        let point2 = project(&points[pair[1] as usize], camera);
        let point3 = project(&points[pair[2] as usize], camera);
        if let (Some(p1), Some(p2), Some(p3)) = (point1, point2, point3) {
            if signed_area_triangle((p3 - p1).xy(), (p2 - p1).xy()) <= 0.
                || DISABLE_BACKFACE_CULLING
            {
                new_faces.push([p1, p2, p3]);
            }
        }
    }
    new_faces.sort_by(|first, second| {
        let avg1 = first[0].z + first[1].z + first[2].z;
        let avg2 = second[0].z + second[1].z + second[2].z;
        avg1.total_cmp(&avg2)
    });
    // new_faces.reverse();

    new_faces
}

pub fn draw_vertices(
    points: &Vec<Vec3>,
    camera: &Camera,
    image: &mut [[u8; 4]],
    depth_buffer: &mut [f32; VIRTUAL_HEIGHT * VIRTUAL_WIDTH],
) {
    for point in points {
        let temp = project(point, camera);
        if let Some(point) = temp {
            if point.x as usize >= VIRTUAL_WIDTH || point.x as usize <= 1 {
                continue;
            };
            if point.y as usize >= VIRTUAL_HEIGHT || point.y as usize <= 1 {
                continue;
            };
            let array_position =
                point.round().x as usize + point.y.round() as usize * VIRTUAL_WIDTH;
            if array_position < VIRTUAL_WIDTH + 1
                || array_position >= VIRTUAL_WIDTH * VIRTUAL_HEIGHT
            {
                continue;
            }
            if depth_buffer[array_position] >= point.z - 0.1 {
                image[array_position] = [0, 0, 255, 255];
                image[array_position - 1] = [0, 0, 255, 255];
                image[array_position - VIRTUAL_WIDTH] = [0, 0, 255, 255];
                image[array_position - VIRTUAL_WIDTH - 1] = [0, 0, 255, 255];
            }
        }
    }
}

pub struct Camera {
    pub position: Vec3,
    pub velocity: Vec3,
    pub angle_xz: f32,
    pub angle_y: f32,
}
