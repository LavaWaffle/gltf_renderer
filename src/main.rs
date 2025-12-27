mod window;
use std::time::SystemTime;

use window::{Window, FrameBuffer};
mod model;
use model::*;

use glam::*;

fn from_u8_rgb(r: u8, g: u8, b: u8) -> u32 {
    let (r, g, b) = (r as u32, g as u32, b as u32);
    return (r << 16) | (g << 8) | b;
}

static POINTS: &[Vec2] = &[
    Vec2::new(0.3, 0.3),
    Vec2::new(0.7, 0.3),
    Vec2::new(0.5, 0.7),

    Vec2::new(0.1, 0.3),
    Vec2::new(0.5, 0.1),
    Vec2::new(0.2, 0.6),

    Vec2::new(0.5, 0.7),
    Vec2::new(0.9, 0.7),
    Vec2::new(0.5, 0.9),
];

// Use dot product to check internal area between vectors
fn edge_function(a: &Vec2, c: &Vec2, b: &Vec2) -> f32 {
    return ((c.x - a.x) * (b.y - a.y)) - ((c.y - a.y) * (b.x - a.x));
}
fn project(p: &Vec3, mvp: &Mat4) -> (Vec3, f32) {
    let proj_pos = *mvp * Vec4::from((*p, 1.0));
    let rec = 1.0 / proj_pos.w;
    let rec_pos = proj_pos * rec;
    return (rec_pos.xyz(), rec);
}

fn clip_to_screen_space(clip_space: &Vec2, screen_size: &Vec2) -> Vec2 {
    return (*clip_space * -0.5 + 0.5) * *screen_size;
}

fn draw_triangle(
    framebuffer: &mut FrameBuffer, 
    v0: &Vertex, v1: &Vertex, v2: &Vertex, 
    mvp: &Mat4,
    color: u32
) {
    let v0_clip_space = project(&v0.position, mvp);
    let v1_clip_space = project(&v1.position, mvp);
    let v2_clip_space = project(&v2.position, mvp);

    let screen_size = Vec2::new(framebuffer.width() as f32, framebuffer.height() as f32);
    let v0_screen_space = clip_to_screen_space(&v0_clip_space.0.xy(), &screen_size);
    let v1_screen_space = clip_to_screen_space(&v1_clip_space.0.xy(), &screen_size);
    let v2_screen_space = clip_to_screen_space(&v2_clip_space.0.xy(), &screen_size);

    let min = v0_screen_space.min(v1_screen_space.min(v2_screen_space)).max(Vec2::ZERO);
    let max = (v0_screen_space.max(v1_screen_space.max(v2_screen_space)) + 1.0).min(screen_size);

    for x in (min.x as usize)..(max.x as usize) {
        for y in (min.y as usize)..(max.y as usize) {
            let p = Vec2::new(x as f32 , y as f32);

            let a0 = edge_function(&v1_screen_space,&v2_screen_space,&p);
            let a1 = edge_function(&v2_screen_space, &v0_screen_space, &p);
            let a2 = edge_function(&v0_screen_space, &v1_screen_space, &p);
            let inside = a0 > 0.0 && a1 > 0.0 && a2 > 0.0;


            if inside {
                framebuffer.set_pixel(x,y, color);
            } 
        }
    }
}

fn draw_model(
    framebuffer: &mut FrameBuffer,
    model: &Model,
    mvp: &Mat4
) {
    for mesh in &model.meshes {
        for i in 0..(mesh.indices.len() / 3) {
            let v0 = mesh.vertices[mesh.indices[i * 3 + 0] as usize];
            let v1 = mesh.vertices[mesh.indices[i * 3 + 1] as usize];
            let v2 = mesh.vertices[mesh.indices[i * 3 + 2] as usize];

            draw_triangle(framebuffer, &v0, &v1, &v2, mvp, from_u8_rgb(200, 100, 100));

        }
    }
}

fn main() {
    let mut window = Window::new("Graphcs from scratch", 512, 512);

    let model = load_model("assets/DamagedHelmet/DamagedHelmet.gltf");

    let timer = SystemTime::now();


    
    while !window.should_close() {
        
        let framebuffer = window.framebuffer();
        
        framebuffer.clear(from_u8_rgb(20, 20, 20));
        
        let elapsed_time = timer.elapsed().unwrap().as_secs_f32();
        let model_matrix = Mat4::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), elapsed_time);
        let view_matrix = Mat4::from_translation(Vec3::new(0.0,0.0,-3.5));
        let proj_matrix = Mat4::perspective_rh((60.0f32).to_radians(), 1.0, 0.01, 300.0);
        let mvp = proj_matrix * view_matrix * model_matrix;

        draw_model(framebuffer, &model, &mvp);

        window.display();
    }
}
