pub struct Buffer<T> {
    pub(crate) buffer: Vec::<T>,
}
pub struct Graphic {
    pub(crate) z_buffer: Buffer<f64>,
    pub(crate) buffer: Buffer<char>,
}

impl Graphic {
    pub fn initialize() {
        Self::clear_screen();
        Self::hide_cursor();
    }

    fn clear_screen() {
        print!("\x1b[2J");
    }

    fn hide_cursor() {
        print!("\x1B[?25l");
    }
}
