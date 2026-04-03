use crate::matrix::{Cube, Surface};
use crate::screen::Screen;
use std::thread::sleep;
use std::time::Duration;

mod matrix;
mod screen;
mod graphic;

fn main() {
    const CUBE_WIDTH: i32 = 10;

    const SURFACE_SIZE: f64 = CUBE_WIDTH as f64 * 1.0;

    let surface = matrix::Surface::new(SURFACE_SIZE, SURFACE_SIZE, CUBE_WIDTH as f64);

    let mut cube = Cube::new(CUBE_WIDTH as f64);
    let ascii_code = ' ';
    let sample_step = 0.4;
    let screen = Screen { z_distance: 100, width: 80, height: 44 };


    graphic::Graphic::initialize();

    loop {
        let mut graphic = graphic::Graphic {
            z_buffer: graphic::Buffer { buffer: vec![0.0; screen.size() as usize] },
            buffer: graphic::Buffer { buffer: vec![ascii_code; screen.size() as usize] },
        };
        let mut cube_rotation = surface;
        cube_rotation.x = -surface.x * 1.01;
        loop {
            if cube_rotation.x >= surface.x * 1.01 {
                break;
            }
            cube_rotation.x += sample_step;
            cube_rotation.y = -surface.y;
            loop {
                if cube_rotation.y >= surface.y {
                    break;
                }
                cube_rotation.y += sample_step;

                cube.calculate_box(Surface { z: cube_rotation.z, ..cube_rotation }, &mut graphic, &screen);
            }
        }
        Screen::move_cursor_to_head();
        screen.print_buffer(&graphic.buffer);

        cube.rotate_x(0.005);
        cube.rotate_y(0.005);
        cube.rotate_z(0.01);
        
        sleep(Duration::from_micros(1000));
    }
}
