use macroquad::prelude::*;

#[derive(Debug)]
pub struct Model {
    pub vertices: Vec<Vec3>,
    pub faces: Vec<[u32; 3]>,
    pub _normals: Vec<Vec3>,
    pub _normal_indices: Vec<[u32; 3]>,
}

pub fn load_model_obj(file_name: &str) -> Vec<Model> {
    let file = tobj::load_obj(format!("{}.obj", file_name), &tobj::GPU_LOAD_OPTIONS)
        .unwrap()
        .0;
    let models = file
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
            let normals = x
                .mesh
                .normals
                .chunks(3)
                .map(|x| vec3(x[0], x[1], x[2]))
                .collect::<Vec<_>>();
            let normal_indices = x
                .mesh
                .normal_indices
                .chunks(3)
                .map(|x| [x[0], x[1], x[2]])
                .collect::<Vec<_>>();
            Model {
                vertices: points,
                faces: faces,
                _normals: normals,
                _normal_indices: normal_indices,
            }
        })
        .collect::<Vec<_>>();
    return models;
}
