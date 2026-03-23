// see https://www.youtube.com/watch?v=qjWkNZ0SXfo

mod engine;
mod models;
mod physics;
use engine::Camera;
use engine::*;
use models::*;
use physics::*;

use std::{f32::consts::PI, panic, time::Instant};

use macroquad::{
    file,
    prelude::{camera::mouse, *},
};

const GRAVITY: f32 = 1.0;
const SENSITIVITY: f32 = 0.5;
const GOAL_POSITION: Vec3 = vec3(1.5, -2.5, -14.4);
const DETERMINED_DT: f32 = 1. / 144.;

fn handle_camera(camera: &mut Camera, dt: f32, on_ground: &mut bool) {
    let camera_speed = if is_key_down(KeyCode::LeftShift) {
        50.0
    } else {
        200.0
    };
    let mut velocity = Vec3::ZERO;
    velocity.z += is_key_down(KeyCode::W) as i32 as f32;
    velocity.z -= is_key_down(KeyCode::S) as i32 as f32;
    velocity.x += is_key_down(KeyCode::D) as i32 as f32;
    velocity.x -= is_key_down(KeyCode::A) as i32 as f32;
    let velocity = velocity.try_normalize();
    if let Some(inside) = velocity {
        camera.velocity += vec3(
            inside.x * (-camera.angle.yaw).cos() - inside.z * (-camera.angle.yaw).sin(),
            inside.y,
            inside.x * (-camera.angle.yaw).sin() + inside.z * (-camera.angle.yaw).cos(),
        ) * dt
            * camera_speed;
    }
    camera.angle.yaw -= mouse_delta_position().x * SENSITIVITY;
    camera.angle.pitch += mouse_delta_position().y * SENSITIVITY;
    camera.angle.pitch = camera.angle.pitch.max(-PI / 2.0).min(PI / 2.0);
    camera.position += camera.velocity * dt;
    camera.velocity.x *= 0.9;
    camera.velocity.z *= 0.9;

    if is_key_down(KeyCode::Space) {
        camera.position.y += 10. * dt;
    }
    if is_key_down(KeyCode::LeftControl) {
        camera.position.y -= 10. * dt;
    }

    // if camera.position.y < 0.0 {
    //     camera.position.y = 0.0;
    //     camera.velocity.y = 0.0;
    //     *on_ground = true;
    // }
    // if is_key_pressed(KeyCode::Space) && *on_ground {
    //     camera.velocity.y = 30.;
    // }
    // camera.velocity.y -= GRAVITY * dt;
}

#[macroquad::main("BasicShapes")]
async fn main() {
    set_cursor_grab(true);
    show_mouse(false);
    let mut _timer = 0.0;
    let mut image = Image::gen_image_color(
        VIRTUAL_WIDTH.try_into().unwrap(),
        VIRTUAL_HEIGHT.try_into().unwrap(),
        WHITE,
    );
    let mut depth_buffer;
    let texture = Texture2D::from_image(&image);
    texture.set_filter(FilterMode::Nearest);
    let file_names = ["PLEASE", "basic", "crown", "hallways", "metaballs"];
    let mut model_index = 0;
    let mut last_point = None;

    let mut models = load_model_obj(file_names[model_index]).await;
    // let mut new_model = Model {
    //     vertices: vec![],
    //     normals: vec![],
    //     faces: vec![],
    //     _normal_indices: vec![],
    // };
    // for model in &mut models {
    //     let length = new_model.vertices.len();
    //     new_model.faces.append(
    //         &mut model
    //             .faces
    //             .iter()
    //             .map(|x| x.map(|y| y + length as u32))
    //             .collect::<Vec<_>>(),
    //     );
    //     new_model.normals.append(&mut model.normals);
    //     new_model.vertices.append(&mut model.vertices);
    // }

    let mut camera = Camera::default();
    camera.angle.order = Rotation_Order::RPY;
    let mut on_ground = true;
    let mut instant;
    let skybox = load_image("crown.png").await.ok();
    let goal = load_image("silly.png").await.ok();
    let mut things = vec![
        Silly::new(SillyType::NoGravity, GOAL_POSITION),
        Silly::new(SillyType::Boost, GOAL_POSITION),
        Silly::new(SillyType::GoalSeeker, GOAL_POSITION),
        Silly::new(SillyType::MinSpeed, GOAL_POSITION),
        Silly::new(SillyType::Normal, GOAL_POSITION),
    ];
    loop {
        let dt = get_frame_time();
        instant = Instant::now();

        clear_background(WHITE);

        image = Image::gen_image_color(VIRTUAL_WIDTH as u16, VIRTUAL_HEIGHT as u16, BLACK);
        depth_buffer = [100.0; VIRTUAL_WIDTH * VIRTUAL_HEIGHT];
        for i in &models {
            let faces = project_planes(i, &camera);
            draw_planes(
                &faces,
                image.get_image_data_mut(),
                &mut depth_buffer,
                &i.texture,
            );
            if let Some(point) = last_point {
                let t = camera_to_screen(transform(&point, &camera, &Rotation::default()), &camera);
                image.set_pixel(t.x as u32, t.y as u32, RED);
            }

            // draw_plane_outlines(&faces, &mut depth_buffer, image.get_image_data_mut());
            // draw_vertices(&i, &camera, image.get_image_data_mut(), &mut depth_buffer);
        }
        for thing in &mut things {
            tick(DETERMINED_DT, thing, &models[0].triangles);
            thing.special();
            draw_billboard(
                thing.position,
                vec2(0.5, 0.5),
                &skybox,
                &camera,
                image.get_image_data_mut(),
                &mut depth_buffer,
            );
        }
        draw_billboard(
            vec3(1.5, -2.5, -14.4),
            vec2(1.0, 1.0),
            &goal,
            &camera,
            image.get_image_data_mut(),
            &mut depth_buffer,
        );
        draw_billboard(
            vec3(0., 8., 0.),
            vec2(0.5, 0.5),
            &skybox,
            &camera,
            image.get_image_data_mut(),
            &mut depth_buffer,
        );
        camera.aspect_ratio = screen_height() / screen_width();
        camera.update();
        camera.FOV += mouse_wheel().1;

        // for j in &mut models {
        //     j.angle.roll += dt;
        //     j.angle.yaw += dt / 2.;
        //     j.angle.pitch += dt / 4.;
        // }

        handle_camera(&mut camera, dt, &mut on_ground);

        if is_key_pressed(KeyCode::E) {
            model_index += 1;
            model_index %= file_names.len();
            println!("{}", model_index);
            models = load_model_obj(file_names[model_index]).await;
            for thing in &mut things {
                thing.reset();
            }
        }
        if is_key_pressed(KeyCode::Q) {
            model_index -= 1;
            model_index %= file_names.len();
            println!("{}", model_index);
            models = load_model_obj(file_names[model_index]).await;
            for thing in &mut things {
                thing.reset();
            }
        }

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
            WHITE,
        );
        draw_fps();

        _timer += dt;

        next_frame().await
    }
}
