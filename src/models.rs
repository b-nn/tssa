use crate::Rotation;
use macroquad::prelude::*;

#[derive(Debug)]
pub struct Model {
    pub triangles: Vec<Triangle>,
    pub texture: Option<Image>,
    pub angle: Rotation,
}

#[derive(Debug, Clone)]
pub struct Triangle {
    pub vertices: [Vec3; 3],
    pub normals: [Vec3; 3],
    pub texture_coordinates: [Vec2; 3],
}

pub struct Billboard {
    pub position: Vec3,
    pub size: Vec2,
    pub texture: Option<Image>,
}

impl Triangle {
    pub fn rotate(&mut self) {
        let temp = (
            self.vertices[0],
            self.normals[0],
            self.texture_coordinates[0],
        );
        self.vertices[0] = self.vertices[1];
        self.normals[0] = self.normals[1];
        self.texture_coordinates[0] = self.texture_coordinates[1];
        self.vertices[1] = self.vertices[2];
        self.normals[1] = self.normals[2];
        self.texture_coordinates[1] = self.texture_coordinates[2];
        self.vertices[2] = temp.0;
        self.normals[2] = temp.1;
        self.texture_coordinates[2] = temp.2;
    }
}

pub async fn load_model_obj(file_name: &str) -> Vec<Model> {
    let temp = load_texture(&format!("{}.png", file_name)).await;
    println!("{:?}", temp);
    let texture = temp.ok();
    let file = tobj::load_obj(format!("{}.obj", file_name), &tobj::GPU_LOAD_OPTIONS)
        .unwrap()
        .0;
    let models = file
        .iter()
        .map(|x| {
            let vertici_temp = x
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
            let normals = x
                .mesh
                .normals
                .chunks(3)
                .map(|x| vec3(x[0], x[1], x[2]))
                .collect::<Vec<_>>();
            // let normal_indices = x
            //     .mesh
            //     .normal_indices
            //     .chunks(3)
            //     .map(|x| [x[0], x[1], x[2]])
            //     .collect::<Vec<_>>();
            let text_coordinates = x
                .mesh
                .texcoords
                .chunks(2)
                .map(|x| vec2(x[0], x[1]))
                .collect::<Vec<_>>();

            Model {
                triangles: faces
                    .iter()
                    .map(|x| Triangle {
                        vertices: [
                            vertici_temp[x[0] as usize],
                            vertici_temp[x[1] as usize],
                            vertici_temp[x[2] as usize],
                        ],
                        normals: [
                            normals[x[0] as usize],
                            normals[x[1] as usize],
                            normals[x[2] as usize],
                        ],
                        texture_coordinates: [
                            text_coordinates[x[0] as usize],
                            text_coordinates[x[1] as usize],
                            text_coordinates[x[2] as usize],
                        ],
                    })
                    .collect(),
                texture: match &texture {
                    Some(x) => Some(x.get_texture_data()),
                    None => None,
                },
                angle: Rotation::default(),
            }
        })
        .collect::<Vec<_>>();

    return models;
}
