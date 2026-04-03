use crate::graphic::Buffer;

pub struct Screen {
    pub(crate) z_distance: u32,
    pub(crate) width: u32,
    pub(crate) height: u32,
}

impl Screen {
    pub fn size(&self) -> u32 {
        self.width * self.height
    }
}

impl Screen {
    pub fn move_cursor_to_head() {
        print!("\x1b[H");
    }

    pub fn print_buffer(&self, graphic: &Buffer<char>) {
        for k in &graphic.buffer {
            print!("{}", k);
        }
    }
}