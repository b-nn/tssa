// see https://www.youtube.com/watch?v=qjWkNZ0SXfo

use std::{f32::consts::PI, time::Instant, vec};

use macroquad::prelude::*;

const GRAVITY: f32 = 80.0;
const VIRTUAL_WIDTH: u32 = 1920 / 4;
const VIRTUAL_HEIGHT: u32 = 1080 / 4;

const USE_ANTIALIASING: bool = false;

// fn limit_point(point: Vec2) -> Vec2 {
//     let mut point = vec2(point.x, point.y);
//     if point.x < 0.0 {
//         point.x = 0.0;
//     }
//     if point.x > screen_width() {
//         point.x = screen_width();
//     }
//     if point.y < 0.0 {
//         point.y = 0.0;
//     }
//     if point.y > screen_height() {
//         point.y = screen_height();
//     }
//     point
// }

fn array_to_point(arr: &[f32]) -> Vec3 {
    Vec3 {
        x: arr[0],
        y: arr[1],
        z: arr[2],
    }
}

fn project(point: &Vec3, camera: &Camera) -> (Vec2, f32) {
    global_to_screen(rotate(
        move_point(*point, -camera.position),
        camera.angle_xz,
        camera.angle_y,
    ))
}

fn global_to_screen(point: Vec3) -> (Vec2, f32) {
    if !USE_ANTIALIASING {
        let z = point.z.max(0.01);
        let x = ((point.x / z + 1.0) / 2.0) * VIRTUAL_WIDTH as f32;
        let y = ((point.y / z - 1.0) / -2.0) * VIRTUAL_HEIGHT as f32;
        (Vec2 { x: x, y: y }, point.length())
    } else {
        let z = point.z.max(0.01);
        let x = point.x / z;
        let y = point.y / z;
        (Vec2 { x: x, y: y }, point.length())
    }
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

fn draw_vertices(points: &Vec<&[f32]>, camera: &Camera) {
    for point in points {
        let point = &array_to_point(point);
        let temp = project(point, camera);
        draw_circle(temp.0.x, temp.0.y, 4.0, BLUE);
    }
}

fn vec2_to_3(vec: Vec2) -> Vec3 {
    vec3(vec.x, vec.y, 0.0)
}

fn project_planes(
    points: &Vec<Vec3>,
    faces: &Vec<[u32; 3]>,
    camera: &Camera,
) -> Vec<([Vec2; 3], f32)> {
    let mut new_faces: Vec<([Vec2; 3], f32)> = vec![];
    for pair in faces {
        let mid_point =
            (points[pair[0] as usize] + points[pair[1] as usize] + points[pair[2] as usize]) / 3.0;
        let point1 = project(&points[pair[0] as usize], camera);
        let point2 = project(&points[pair[1] as usize], camera);
        let point3 = project(&points[pair[2] as usize], camera);
        let visual_midpoint = project(&mid_point, camera);
        if on_the_right(point1.0 - visual_midpoint.0, point2.0 - visual_midpoint.0) {
            new_faces.push(([point1.0, point2.0, point3.0], visual_midpoint.1));
        }
    }
    new_faces.sort_by(|first, second| first.1.total_cmp(&second.1));
    new_faces.reverse();

    new_faces
}

fn on_the_right(first: Vec2, second: Vec2) -> bool {
    vec2_to_3(first).cross(vec2_to_3(second)).z >= 0.0
}

fn max_x(vertici: &[Vec2; 3]) -> u32 {
    vertici[0]
        .x
        .max(vertici[1].x)
        .max(vertici[2].x)
        .min(VIRTUAL_WIDTH as f32)
        .ceil() as u32
}

fn max_y(vertici: &[Vec2; 3]) -> u32 {
    vertici[0]
        .y
        .max(vertici[1].y)
        .max(vertici[2].y)
        .min(VIRTUAL_HEIGHT as f32)
        .ceil() as u32
}

fn min_x(vertici: &[Vec2; 3]) -> u32 {
    vertici[0]
        .x
        .min(vertici[1].x)
        .min(vertici[2].x)
        .max(0.)
        .floor() as u32
}

fn min_y(vertici: &[Vec2; 3]) -> u32 {
    vertici[0]
        .y
        .min(vertici[1].y)
        .min(vertici[2].y)
        .max(0.)
        .floor() as u32
}

fn draw_planes_from_screenspace(faces: &Vec<([Vec2; 3], f32)>, image: &mut Image) {
    for face in faces {
        let vertici = face.0;
        let depth = face.1 / 10.;
        let min = (min_x(&vertici), min_y(&vertici));
        let max = (max_x(&vertici), max_y(&vertici));
        for x in min.0..max.0 {
            for y in min.1..max.1 {
                let pixel = vec2(x as f32, y as f32);
                if on_the_right(vertici[1] - vertici[0], pixel - vertici[0])
                    && on_the_right(vertici[2] - vertici[1], pixel - vertici[1])
                    && on_the_right(vertici[0] - vertici[2], pixel - vertici[2])
                {
                    image.set_pixel(
                        x,
                        y,
                        Color {
                            r: 0.,
                            g: depth,
                            b: 0.,
                            a: 1.,
                        },
                    );
                }
            }
        }
        // if !(vertici[0].x < 0. || vertici[0].x > VIRTUAL_WIDTH as f32) {
        //     if !(vertici[0].y < 0. || vertici[0].y > VIRTUAL_HEIGHT as f32) {
        //         image.set_pixel(vertici[0].x as u32, vertici[0].y as u32, BLACK);
        //     }
        // }
        // if !(vertici[1].x < 0. || vertici[1].x > VIRTUAL_WIDTH as f32) {
        //     if !(vertici[1].y < 0. || vertici[1].y > VIRTUAL_HEIGHT as f32) {
        //         image.set_pixel(vertici[1].x as u32, vertici[1].y as u32, BLACK);
        //     }
        // }
        // if !(vertici[2].x < 0. || vertici[2].x > VIRTUAL_WIDTH as f32) {
        //     if !(vertici[2].y < 0. || vertici[2].y > VIRTUAL_HEIGHT as f32) {
        //         image.set_pixel(vertici[2].x as u32, vertici[2].y as u32, BLACK);
        //     }
        // }
    }
}

fn draw_planes(points: &Vec<Vec3>, faces: &Vec<[u32; 3]>, camera: &Camera) {
    let mut new_faces: Vec<([Vec2; 3], f32)> = vec![];
    for pair in faces {
        let mid_point =
            (points[pair[0] as usize] + points[pair[1] as usize] + points[pair[2] as usize]) / 3.0;
        let point1 = project(&points[pair[0] as usize], camera);
        let point2 = project(&points[pair[1] as usize], camera);
        let point3 = project(&points[pair[2] as usize], camera);
        let visual_midpoint = project(&mid_point, camera);
        if !on_the_right(point1.0 - visual_midpoint.0, point2.0 - visual_midpoint.0) {
            new_faces.push(([point1.0, point2.0, point3.0], visual_midpoint.1));
        }
    }
    new_faces.sort_by(|first, second| first.1.total_cmp(&second.1));
    new_faces.reverse();

    for face in &new_faces {
        draw_triangle_lines(
            face.0[0],
            face.0[1],
            face.0[2],
            if USE_ANTIALIASING {
                (-face.1 * 9.0 + 0.01).max(0.001)
            } else {
                (-face.1 / 3.0 + 5.0).max(1.0)
            },
            BLUE,
        );
        draw_triangle(face.0[0], face.0[1], face.0[2], GREEN);
    }
}

struct Camera {
    position: Vec3,
    velocity: Vec3,
    angle_xz: f32,
    angle_y: f32,
}

struct Model {
    vertices: Vec<Vec3>,
    faces: Vec<[u32; 3]>,
}

#[macroquad::main("BasicShapes")]
async fn main() {
    set_cursor_grab(true);
    show_mouse(false);
    let mut timer = 0.0;
    let mut image = Image::gen_image_color(
        VIRTUAL_WIDTH.try_into().unwrap(),
        VIRTUAL_HEIGHT.try_into().unwrap(),
        WHITE,
    );
    let texture = Texture2D::from_image(&image);
    texture.set_filter(FilterMode::Nearest);
    let render_target_not_mq = render_target_msaa(VIRTUAL_WIDTH, VIRTUAL_HEIGHT);
    render_target_not_mq.texture.set_filter(FilterMode::Linear);

    let model = tobj::load_obj("basic.obj", &tobj::GPU_LOAD_OPTIONS)
        .unwrap()
        .0;
    let mut camera = Camera {
        position: Vec3::ZERO,
        velocity: Vec3::ZERO,
        angle_xz: 0.0,
        angle_y: 0.0,
    };
    let models = model
        .iter()
        .map(|x| {
            let points = x
                .mesh
                .positions
                .chunks(3)
                .map(|x| vec3(x[0], x[1], x[2]))
                .collect::<Vec<_>>();
            let faces = x
                .mesh
                .indices
                .chunks(3)
                .map(|x| [x[0], x[1], x[2]])
                .collect::<Vec<_>>();
            Model {
                vertices: points,
                faces: faces,
            }
        })
        .collect::<Vec<_>>();
    let mut on_ground = true;
    let mut instant = Instant::now();
    loop {
        let dt = get_frame_time();
        instant = Instant::now();

        let camera_speed = if is_key_down(KeyCode::LeftShift) {
            1000.0
        } else {
            400.0
        };
        let mut velocity = Vec3::ZERO;
        velocity.z += is_key_down(KeyCode::W) as i32 as f32;
        velocity.z -= is_key_down(KeyCode::S) as i32 as f32;
        velocity.x += is_key_down(KeyCode::D) as i32 as f32;
        velocity.x -= is_key_down(KeyCode::A) as i32 as f32;
        let velocity = velocity.try_normalize();
        if let Some(inside) = velocity {
            camera.velocity += vec3(
                inside.x * (-camera.angle_xz).cos() - inside.z * (-camera.angle_xz).sin(),
                inside.y,
                inside.x * (-camera.angle_xz).sin() + inside.z * (-camera.angle_xz).cos(),
            ) * dt
                * camera_speed;
        }
        camera.angle_xz -= mouse_delta_position().x;
        camera.angle_y += mouse_delta_position().y * if USE_ANTIALIASING { -1.0 } else { 1.0 };
        camera.angle_y = camera.angle_y.max(-PI / 2.0).min(PI / 2.0);
        camera.position += camera.velocity * dt;
        camera.velocity.x *= 0.9;
        camera.velocity.z *= 0.9;

        if camera.position.y < 0.0 {
            camera.position.y = 0.0;
            camera.velocity.y = 0.0;
            on_ground = true;
        }
        if on_ground && is_key_pressed(KeyCode::Space) {
            camera.velocity.y = 30.0;
            on_ground = false;
        }
        camera.velocity.y -= GRAVITY * dt;

        // if USE_ANTIALIASING {
        //     set_camera(&Camera2D {
        //         render_target: Some(render_target_not_mq.clone()),
        //         ..Default::default()
        //     });
        // }

        clear_background(WHITE);

        // for i in &models {
        //     // draw_vertices(&points, time);
        //     draw_planes(&i.vertices, &i.faces, &camera);
        // }

        //draw_planes(&points, &faces, time);
        // if USE_ANTIALIASING {
        //     set_default_camera();

        //     clear_background(WHITE);

        //     draw_texture_ex(
        //         &render_target_not_mq.texture,
        //         0.,
        //         0.,
        //         WHITE,
        //         DrawTextureParams {
        //             dest_size: Some(vec2(screen_width(), screen_height())),
        //             ..Default::default()
        //         },
        //     );
        // }

        image = Image::gen_image_color(VIRTUAL_WIDTH as u16, VIRTUAL_HEIGHT as u16, WHITE);
        for i in &models {
            // draw_vertices(&points, time);
            let faces = project_planes(&i.vertices, &i.faces, &camera);
            draw_planes_from_screenspace(&faces, &mut image);
        }

        // for x in 0..VIRTUAL_WIDTH {
        //     for y in 0..VIRTUAL_HEIGHT {
        //         image.set_pixel(
        //             x,
        //             y,
        //             Color {
        //                 r: x as f32,
        //                 g: y as f32,
        //                 b: timer / 255.0,
        //                 a: 255.0,
        //             },
        //         );
        //     }
        // }

        texture.update(&image);
        draw_texture_ex(
            &texture,
            0.,
            0.,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(screen_width(), screen_height())),
                ..Default::default()
            },
        );
        draw_text(
            &format!("{}", instant.elapsed().as_micros() as f64 / 1000.),
            0.,
            50.,
            22.,
            BLACK,
        );
        draw_fps();

        timer += dt;

        next_frame().await
    }
}
