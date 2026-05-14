// see https://www.youtube.com/watch?v=qjWkNZ0SXfo

use engine::*;
use models::load_model_obj;
use physics::*;
use tssa::Camera;
use tssa::models::Billboard;
use tssa::*;

use std::{f32::consts::PI, time::Instant};

use macroquad::prelude::*;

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
    let file_names = [
        "../PLEASE",
        "../basic",
        "../crown",
        "../hallways",
        "../metaballs",
    ];
    let mut model_index = 0;

    let mut renderer = SoftwareRasterizer::init();

    let mut models = load_model_obj(file_names[model_index]).await;

    let mut on_ground = true;
    let mut instant;
    let skybox = load_image("crown.png").await.ok();
    let goal = load_image("silly.png").await.ok();
    let mut things = vec![
        // Silly::new(SillyType::NoGravity, GOAL_POSITION, &skybox),
        // Silly::new(SillyType::Boost, GOAL_POSITION, &skybox),
        // Silly::new(SillyType::GoalSeeker, GOAL_POSITION, &skybox),
        // Silly::new(SillyType::MinSpeed, GOAL_POSITION, &skybox),
        Silly::new(SillyType::Normal, GOAL_POSITION, &skybox),
    ];

    let goal_bill = Billboard {
        position: vec3(1.5, -2.5, -14.4),
        size: vec2(1.0, 1.0),
        texture: goal,
    };
    let skybox = Billboard {
        position: vec3(0., 8., 0.),
        size: vec2(3.0, 3.0),
        texture: skybox.clone(),
    };

    loop {
        let dt = get_frame_time();
        instant = Instant::now();

        clear_background(BLACK);

        renderer.clear_image(BLACK);
        for i in &models {
            renderer.draw_model(i);
        }
        for thing in &mut things {
            if is_key_down(KeyCode::Enter) {
                thing.tick(DETERMINED_DT, &models[0].triangles);
            }
            thing.special();
            renderer.draw_billboard(&thing.as_billboard());
        }
        renderer.draw_billboard(&goal_bill);
        renderer.draw_billboard(&skybox);
        renderer.camera.aspect_ratio = screen_height() / screen_width();
        renderer.camera.update();
        renderer.camera.FOV += mouse_wheel().1;

        // for j in &mut models {
        //     j.angle.roll += dt;
        //     j.angle.yaw += dt / 2.;
        //     j.angle.pitch += dt / 4.;
        // }

        handle_camera(&mut renderer.camera, dt, &mut on_ground);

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
        if is_key_down(KeyCode::Escape) {
            break;
        }

        renderer.present();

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
