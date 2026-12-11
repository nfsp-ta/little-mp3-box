//! A whole screen in the display's own layout (the `.pic` frame layout): 8 pages of 128 bytes,
//! the lowest bit at the top. Pictures from the card are copied in as they are, and the built-in
//! icons are drawn into it with embedded-graphics.

use core::convert::Infallible;

use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;
use mp3box_format::pic::{self, FRAME_BYTES, HEIGHT, WIDTH};

#[derive(Clone)]
pub struct Frame(pub [u8; FRAME_BYTES]);

impl Frame {
    pub const fn blank() -> Frame {
        Frame([0; FRAME_BYTES])
    }

    pub fn clear(&mut self) {
        self.0.fill(0);
    }
}

impl OriginDimensions for Frame {
    fn size(&self) -> Size {
        Size::new(WIDTH as u32, HEIGHT as u32)
    }
}

impl DrawTarget for Frame {
    type Color = BinaryColor;
    type Error = Infallible;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Infallible>
    where
        I: IntoIterator<Item = Pixel<BinaryColor>>,
    {
        for Pixel(p, color) in pixels {
            if p.x >= 0 && p.y >= 0 {
                pic::set_pixel(&mut self.0, p.x as usize, p.y as usize, color.is_on());
            }
        }
        Ok(())
    }
}
