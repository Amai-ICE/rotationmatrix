use crate::graphic::Graphic;
use crate::screen::Screen;

#[derive(Copy, Clone)]
pub struct Surface {
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) z: f64,
}

pub struct Surfaces {
    pub(crate) surfaces: Vec<Surface>,
}

pub struct Box {
    front_back: Surface,
    up_bottom: Surface,
    left_right: Surface,
}

pub struct Cube {
    box_surfaces: Box,
}

impl Box {
    pub fn calculate_box(&self, rotation: Surface, graphic: &mut Graphic, screen: &Screen) {
        self.left_right.calculate_surface(&Surface { x: rotation.x, y: rotation.y, z: -rotation.z }, '#', screen, graphic);
        self.left_right.calculate_surface(&Surface { x: -rotation.x, y: -rotation.y, z: rotation.z }, '@', screen, graphic);
        self.up_bottom.calculate_surface(&Surface { x: rotation.z, y: rotation.y, z: rotation.x }, 'B', screen, graphic);
        self.up_bottom.calculate_surface(&Surface { x: -rotation.z, y: rotation.y, z: -rotation.x }, '.', screen, graphic);
        self.front_back.calculate_surface(&Surface { x: rotation.x, y: rotation.z, z: rotation.y }, '!', screen, graphic);
        self.front_back.calculate_surface(&Surface { x: rotation.x, y: -rotation.z, z: -rotation.y }, '~', screen, graphic);
    }
    pub fn rotate_x(&mut self, rotation: f64) {
        self.left_right.x += rotation;
        self.up_bottom.x += rotation;
        self.front_back.x += rotation;
    }
    pub fn rotate_y(&mut self, rotation: f64) {
        self.left_right.y += rotation;
        self.up_bottom.y += rotation;
        self.front_back.y += rotation;
    }
    pub fn rotate_z(&mut self, rotation: f64) {
        self.left_right.z += rotation;
        self.up_bottom.z += rotation;
        self.front_back.z += rotation;
    }
}

impl Cube {
    pub fn new(width: f64) -> Cube {
        let surface = Surface { x: width, y: width, z: width };
        Cube { box_surfaces: Box { front_back: surface, up_bottom: surface, left_right: surface } }
    }

    pub fn calculate_box(&self, rotation: Surface, graphic: &mut Graphic, screen: &Screen) {
        self.box_surfaces.calculate_box(rotation, graphic, screen);
    }

    pub fn rotate_x(&mut self, rotation: f64) {
        self.box_surfaces.rotate_x(rotation)
    }
    pub fn rotate_y(&mut self, rotation: f64) {
        self.box_surfaces.rotate_y(rotation)
    }
    pub fn rotate_z(&mut self, rotation: f64) {
        self.box_surfaces.rotate_z(rotation)
    }
}

impl Surface {
    const K1: f64 = 60.0;

    pub fn new(x: f64, y: f64, z: f64) -> Surface {
        Surface { x, y, z }
    }

    fn calculate_x(&self, matrix: &Surface) -> f64 {
        matrix.y * self.x.sin() * self.y.sin() * self.z.cos() -
            matrix.z * self.x.cos() * self.y.sin() * self.z.cos() +
            matrix.y * self.x.cos() * self.z.sin() +
            matrix.z * self.x.sin() * self.z.sin() +
            matrix.x * self.y.cos() * self.z.cos()
    }

    fn calculate_y(&self, matrix: &Surface) -> f64 {
        matrix.y * self.x.cos() * self.z.cos()
            + matrix.z * self.x.sin() * self.z.cos()
            - matrix.y * self.x.sin() * self.y.sin() * self.z.sin()
            + matrix.z * self.x.cos() * self.y.sin() * self.z.sin()
            - matrix.x * self.y.cos() * self.z.sin()
    }

    fn calculate_z(&self, matrix: &Surface) -> f64 {
        matrix.z * self.x.cos() * self.y.cos()
            - matrix.y * self.x.sin() * self.y.cos()
            + matrix.x * self.y.sin()
    }

    pub fn calculate_surface(&self, rotation: &Surface, char: char, screen: &Screen, graphic: &mut Graphic) {
        let x = self.calculate_x(&rotation);
        let y = self.calculate_y(&rotation);
        let z = self.calculate_z(&rotation) + screen.z_distance as f64;

        if z <= 0.0 {
            return;
        }

        let ooz = 1.0 / z;

        let x = (screen.width as f64 / 2.0 + Surface::K1 * ooz * x * 2.0).floor() as i32;
        let y = (screen.height as f64 / 2.0 + Surface::K1 * ooz * y).floor() as i32;
        let width = screen.width as i32;
        let height = screen.height as i32;

        if x < 0 || x >= width || y < 0 || y >= height {
            return;
        }

        let idx = x + y * width;

        if graphic.z_buffer.buffer[idx as usize] < ooz {
            graphic.z_buffer.buffer[idx as usize] = ooz;
            graphic.buffer.buffer[idx as usize] = char;
        }
    }
}