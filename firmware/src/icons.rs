//! The built-in icons, drawn with embedded-graphics: what the device shows instead of text.
//! Each is designed on a 32x32 grid and drawn at a whole-number scale: 2 for a full-screen icon
//! (64 pixels tall), 1 for an overlay shown briefly over the song's picture.

use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::{
    Arc, Ellipse, Line, PrimitiveStyle, Rectangle, RoundedRectangle, Triangle,
};

use crate::frame::Frame;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Previous,
    Play,
    Pause,
    Next,
    /// 0 quiet, 1 medium, 2 loud.
    Volume(u8),
    /// The same three steps, for headphones.
    HeadphoneVolume(u8),
    Headphones,
    /// A song with no picture, or a picture that can't be read.
    MusicNote,
    /// The card is there but has no songs.
    EmptyCard,
    /// No card, or it can't be read.
    CardProblem,
}

/// Maps the 32x32 design grid onto the screen.
struct Grid {
    origin: Point,
    scale: i32,
}

impl Grid {
    fn p(&self, x: i32, y: i32) -> Point {
        self.origin + Point::new(x * self.scale, y * self.scale)
    }

    fn size(&self, w: u32, h: u32) -> Size {
        Size::new(w * self.scale as u32, h * self.scale as u32)
    }

    fn rect(&self, x: i32, y: i32, w: u32, h: u32) -> Rectangle {
        Rectangle::new(self.p(x, y), self.size(w, h))
    }

    fn fill(&self) -> PrimitiveStyle<BinaryColor> {
        PrimitiveStyle::with_fill(BinaryColor::On)
    }

    fn erase(&self) -> PrimitiveStyle<BinaryColor> {
        PrimitiveStyle::with_fill(BinaryColor::Off)
    }

    fn stroke(&self, width: u32) -> PrimitiveStyle<BinaryColor> {
        PrimitiveStyle::with_stroke(BinaryColor::On, width * self.scale as u32)
    }

    fn triangle(&self, a: (i32, i32), b: (i32, i32), c: (i32, i32)) -> Triangle {
        Triangle::new(self.p(a.0, a.1), self.p(b.0, b.1), self.p(c.0, c.1))
    }
}

/// Clears the screen and draws `icon` full-screen, centred.
pub fn full_screen(frame: &mut Frame, icon: Icon) {
    frame.clear();
    draw(frame, icon, Point::new(32, 0), 2);
}

/// Draws `icon` in a box in the middle of the screen, over whatever is there.
pub fn overlay(frame: &mut Frame, icon: Icon) {
    let outer = Rectangle::new(Point::new(40, 8), Size::new(48, 48));
    let corners = Size::new(6, 6);
    let _ = RoundedRectangle::with_equal_corners(outer, corners)
        .into_styled(PrimitiveStyle::with_fill(BinaryColor::On))
        .draw(frame);
    let inner = Rectangle::new(Point::new(42, 10), Size::new(44, 44));
    let _ = RoundedRectangle::with_equal_corners(inner, Size::new(4, 4))
        .into_styled(PrimitiveStyle::with_fill(BinaryColor::Off))
        .draw(frame);
    draw(frame, icon, Point::new(48, 16), 1);
}

/// Draws `icon` with its 32x32 grid's top-left corner at `origin`, `scale` pixels per unit.
pub fn draw(frame: &mut Frame, icon: Icon, origin: Point, scale: i32) {
    let g = Grid { origin, scale };
    let _ = match icon {
        Icon::Play => g
            .triangle((8, 4), (8, 28), (27, 16))
            .into_styled(g.fill())
            .draw(frame),
        Icon::Pause => {
            let _ = g.rect(7, 5, 7, 22).into_styled(g.fill()).draw(frame);
            g.rect(18, 5, 7, 22).into_styled(g.fill()).draw(frame)
        }
        Icon::Next => {
            let _ = g
                .triangle((2, 7), (2, 25), (14, 16))
                .into_styled(g.fill())
                .draw(frame);
            let _ = g
                .triangle((14, 7), (14, 25), (26, 16))
                .into_styled(g.fill())
                .draw(frame);
            g.rect(26, 7, 4, 18).into_styled(g.fill()).draw(frame)
        }
        Icon::Previous => {
            let _ = g.rect(2, 7, 4, 18).into_styled(g.fill()).draw(frame);
            let _ = g
                .triangle((18, 7), (18, 25), (6, 16))
                .into_styled(g.fill())
                .draw(frame);
            g.triangle((30, 7), (30, 25), (18, 16))
                .into_styled(g.fill())
                .draw(frame)
        }
        Icon::Volume(level) => {
            speaker(&g, frame);
            bars(&g, frame, level)
        }
        Icon::HeadphoneVolume(level) => {
            headphones(&g, frame, 2, 14);
            bars(&g, frame, level)
        }
        Icon::Headphones => headphones(&g, frame, 3, 26),
        Icon::MusicNote => {
            // Two beamed eighth notes.
            let _ = Ellipse::new(g.p(3, 21), g.size(11, 8))
                .into_styled(g.fill())
                .draw(frame);
            let _ = Ellipse::new(g.p(17, 18), g.size(11, 8))
                .into_styled(g.fill())
                .draw(frame);
            let _ = g.rect(11, 6, 3, 19).into_styled(g.fill()).draw(frame);
            let _ = g.rect(25, 3, 3, 19).into_styled(g.fill()).draw(frame);
            let _ = g
                .triangle((11, 6), (28, 3), (28, 8))
                .into_styled(g.fill())
                .draw(frame);
            g.triangle((11, 6), (11, 11), (28, 8))
                .into_styled(g.fill())
                .draw(frame)
        }
        Icon::EmptyCard => sd_card(&g, frame),
        Icon::CardProblem => {
            let _ = sd_card(&g, frame);
            let _ = Line::new(g.p(3, 5), g.p(29, 29))
                .into_styled(g.stroke(3))
                .draw(frame);
            Line::new(g.p(29, 5), g.p(3, 29))
                .into_styled(g.stroke(3))
                .draw(frame)
        }
    };
}

/// A loudspeaker on the left half of the grid.
fn speaker(g: &Grid, frame: &mut Frame) {
    let _ = g.rect(1, 12, 6, 9).into_styled(g.fill()).draw(frame);
    let _ = g
        .triangle((5, 16), (14, 5), (14, 27))
        .into_styled(g.fill())
        .draw(frame);
}

/// Headphones: a band over two ear cups, `width` grid units wide from x = 1.
fn headphones(
    g: &Grid,
    frame: &mut Frame,
    band: u32,
    width: i32,
) -> Result<(), core::convert::Infallible> {
    let _ = Arc::new(
        g.p(1, 6),
        (width as u32) * g.scale as u32,
        180.0.deg(),
        180.0.deg(),
    )
    .into_styled(g.stroke(band))
    .draw(frame);
    let cup = (width / 3).max(4);
    let _ = g
        .rect(1, 15, cup as u32, 12)
        .into_styled(g.fill())
        .draw(frame);
    g.rect(1 + width - cup, 15, cup as u32, 12)
        .into_styled(g.fill())
        .draw(frame)
}

/// Three bars getting taller, filled up to `level` (0 to 2), on the right half of the grid.
fn bars(g: &Grid, frame: &mut Frame, level: u8) -> Result<(), core::convert::Infallible> {
    for i in 0..3 {
        let h = 8 + 8 * i as u32;
        let r = g.rect(17 + 5 * i, 28 - h as i32, 4, h);
        let style = if i as u8 <= level {
            g.fill()
        } else {
            g.stroke(1)
        };
        let _ = r.into_styled(style).draw(frame);
    }
    Ok(())
}

/// An SD card outline: a rectangle with the top-right corner cut off, and its contacts.
fn sd_card(g: &Grid, frame: &mut Frame) -> Result<(), core::convert::Infallible> {
    let _ = g.rect(7, 3, 18, 26).into_styled(g.stroke(2)).draw(frame);
    let _ = g
        .triangle((19, 2), (26, 2), (26, 9))
        .into_styled(g.erase())
        .draw(frame);
    let _ = Line::new(g.p(19, 4), g.p(24, 9))
        .into_styled(g.stroke(2))
        .draw(frame);
    for x in [10, 13, 16] {
        let _ = g.rect(x, 6, 2, 5).into_styled(g.fill()).draw(frame);
    }
    Ok(())
}
