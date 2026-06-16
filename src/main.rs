use std::vec;

use nalgebra::{Point3, Rotation3, Transform3, Vector2, Vector3};
use tobj::LoadOptions;

fn main() {
    let mut render_target = RenderTarget::new(1280f32, 720f32);

    let cube = &tobj::load_obj(
        "model/cube.obj",
        &LoadOptions {
            single_index: false,
            triangulate: true,
            ignore_points: true,
            ignore_lines: true,
        },
    )
    .expect("Error opening obj")
    .0[0]; // Fully unwraps the entire LoadResult into a single cube

    let mut points: Vec<Vertex> = vec![];
    let mut colors: Vec<bmp::Pixel> = vec![];

    for f in 0..cube.mesh.indices.len() / 3 {
        let indices = &cube.mesh.indices[3 * f..=3 * f + 2];

        for i in indices {
            let x = cube.mesh.positions[(3 * i) as usize];
            let y = cube.mesh.positions[(3 * i + 1) as usize];
            let z = cube.mesh.positions[(3 * i + 2) as usize];

            points.push(Vertex::new(x, y, z));
        }

        colors.push(bmp::Pixel::new(
            rand::random(),
            rand::random(),
            rand::random(),
        ));
    }

    let mut model = Model::new(points, colors);

    for frame in 0..100 {
        let rotation = Rotation3::from_euler_angles(0.03f32, 0.03f32, 0.03f32);
        model.transform *= rotation;
        render(
            &model,
            &mut render_target,
            &format!("img/image-{}.bmp", frame),
        );
        render_target.clear();
        println!("Frame {}, completed", frame);
    }
}

fn render(model: &Model, target: &mut RenderTarget, file: &str) {
    for i in 0..model.verts.len() / 3 {
        let a = &model.verts[3 * i].to_screen(target.size, &model.transform);
        let b = &model.verts[3 * i + 1].to_screen(target.size, &model.transform);
        let c = &model.verts[3 * i + 2].to_screen(target.size, &model.transform);

        let mix = a.x.min(b.x.min(c.x));
        let miy = a.y.min(b.y.min(c.y));
        let max = a.x.max(b.x.max(c.x));
        let may = a.y.max(b.y.max(c.y));

        let block_start_x = mix.clamp(0f32, target.width - 1f32) as u32;
        let block_start_y = miy.clamp(0f32, target.height - 1f32) as u32;
        let block_end_x = max.ceil().clamp(0f32, target.width - 1f32) as u32;
        let block_end_y = may.ceil().clamp(0f32, target.height - 1f32) as u32;

        for y in block_start_y..=block_end_y {
            for x in block_start_x..block_end_x {
                if Model::is_point_in_triangle(&[a, b, c], &Vertex::new(x as f32, y as f32, 0f32)) {
                    target.buffer.set_pixel(x, y, model.colors[i]);
                }
            }
        }
    }

    target.buffer.save(file).unwrap();
}

pub struct Model {
    transform: Transform3<f32>,
    verts: Vec<Vertex>,
    colors: Vec<bmp::Pixel>,
}

impl Model {
    pub fn new(verts: Vec<Vertex>, colors: Vec<bmp::Pixel>) -> Self {
        Model {
            transform: Transform3::identity(),
            verts,
            colors,
        }
    }

    pub fn is_point_in_triangle(pts: &[&Vertex; 3], pt: &Vertex) -> bool {
        let side_ab = Model::point_in_line(&pts[0], &pts[1], pt);
        let side_bc = Model::point_in_line(&pts[1], &pts[2], pt);
        let side_ca = Model::point_in_line(&pts[2], &pts[0], pt);
        side_ab && side_bc && side_ca
    }

    pub fn point_in_line(a: &Vertex, b: &Vertex, pt: &Vertex) -> bool {
        let ap = a.get_direction_to(pt);
        let ab = a.get_direction_to(b);
        let ab_perp = Vector2::new(ab.y, -ab.x);
        ap.dot(&ab_perp) >= 0.0
    }
}

#[derive(Debug)]
pub struct Vertex {
    x: f32,
    y: f32,
    z: f32,
}

impl Vertex {
    pub fn new(x: f32, y: f32, z: f32) -> Vertex {
        Vertex { x, y, z }
    }

    pub fn get_direction_to(&self, pt: &Vertex) -> Vector2<f32> {
        Vector2::new(pt.x - self.x, pt.y - self.y)
    }

    pub fn to_screen(&self, size: (f32, f32), transform: &Transform3<f32>) -> Vertex {
        let world_vert = transform.transform_point(&Point3::from(self));

        let screen_height = 5f32;
        let pixels_per_world_unit = size.1 / screen_height;

        let pixel_offset = (
            world_vert.x * pixels_per_world_unit,
            world_vert.y * pixels_per_world_unit,
        );
        let new_size = (
            size.0 / 2f32 + pixel_offset.0,
            size.1 / 2f32 + pixel_offset.1,
        );

        Vertex::new(new_size.0, new_size.1, 0f32)
    }
}

impl From<Vector3<f32>> for Vertex {
    fn from(value: Vector3<f32>) -> Self {
        Self {
            x: value.x,
            y: value.y,
            z: value.z,
        }
    }
}

impl From<Vertex> for Vector3<f32> {
    fn from(value: Vertex) -> Self {
        Self::new(value.x, value.y, value.z)
    }
}

impl From<&Vertex> for Point3<f32> {
    fn from(value: &Vertex) -> Self {
        Self::new(value.x, value.y, value.z)
    }
}

pub struct RenderTarget {
    buffer: bmp::Image,
    width: f32,
    height: f32,
    size: (f32, f32),
}

impl RenderTarget {
    pub fn new(x: f32, y: f32) -> Self {
        RenderTarget {
            buffer: bmp::Image::new(x as u32, y as u32),
            width: x,
            height: y,
            size: (x, y),
        }
    }

    pub fn clear(&mut self) {
        self.buffer = bmp::Image::new(self.width as u32, self.height as u32);
    }
}

// #[derive(Debug)]
// pub struct Transform {
//     pub yaw: f32,
//     pub pitch: f32,
// }

// impl Transform {
//     pub fn to_world_point(&self, pt: &Vertex) -> Vertex {

//         let (ihat, jhat, khat) = self.get_basis_vectors();
//         Transform::transform_vector(ihat, jhat, khat, pt)
//     }

//     pub fn get_basis_vectors(&self) -> (Vector3<f32>, Vector3<f32>, Vector3<f32>) {
//         let ihat_yaw = Vector3::<f32>::new(self.yaw.cos(), 0f32, self.yaw.sin());
//         let jhat_yaw = Vector3::<f32>::new(0f32, 1f32, 0f32);
//         let khat_yaw = Vector3::<f32>::new(-self.yaw.sin(), 0f32, self.yaw.cos());

//         let ihat_pitch = Vector3::<f32>::new(1f32, 0f32, 0f32);
//         let jhat_pitch = Vector3::<f32>::new( 0f32, self.pitch.cos(), -self.pitch.sin());
//         let khat_pitch = Vector3::<f32>::new(0f32, self.pitch.sin(), self.pitch.cos());

//         let ihat = Transform::transform_vector(ihat_yaw, jhat_yaw, khat_yaw, &Vertex::from(ihat_pitch));
//         let jhat = Transform::transform_vector(ihat_yaw, jhat_yaw, khat_yaw, &Vertex::from(jhat_pitch));
//         let khat = Transform::transform_vector(ihat_yaw, jhat_yaw, khat_yaw, &Vertex::from(khat_pitch));
//         (Vector3::from(ihat), Vector3::from(jhat), Vector3::from(khat))
//     }

//     pub fn transform_vector(ihat: Vector3<f32>, jhat: Vector3<f32>, khat: Vector3<f32>, pt: &Vertex) -> Vertex {
//         Vertex::from(pt.x * ihat + pt.y * jhat + pt.z * khat)
//     }
// }
