use ratatui::buffer::Buffer;
use ratatui::style::{Color, Modifier};
use ratatui::text::Span;

/// Columns a wide (Chinese, Japanese or Korean) character takes.
const WIDE_COLUMNS: usize = 2;

/// Resolved 24-bit RGB color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub fn hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }
}

impl From<[u8; 3]> for Rgb {
    fn from([r, g, b]: [u8; 3]) -> Self {
        Self(r, g, b)
    }
}

/// One resolved terminal cell ready for SVG serialization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    pub symbol: String,
    pub fg: Rgb,
    pub bg: Rgb,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub dim: bool,
}

impl Cell {
    pub fn is_blank(&self) -> bool {
        self.symbol.trim().is_empty()
    }
}

/// Resolved `width × height` cell grid of a single rendered frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid {
    pub width: u16,
    pub height: u16,
    pub background: Rgb,
    cells: Vec<Cell>,
}

impl Grid {
    pub fn from_buffer(buffer: &Buffer, default_fg: Rgb, default_bg: Rgb) -> Self {
        let area = buffer.area;
        let mut cells = Vec::with_capacity(usize::from(area.width) * usize::from(area.height));
        for y in 0..area.height {
            let mut wide: Option<Cell> = None;
            for x in 0..area.width {
                let source = &buffer[(area.x + x, area.y + y)];
                let own = convert(source, default_fg, default_bg);
                let cell = match wide.take() {
                    Some(covering) if own.is_blank() => second_half(covering),
                    _ => own,
                };
                wide = is_wide(&cell.symbol).then(|| cell.clone());
                cells.push(cell);
            }
        }
        Self {
            width: area.width,
            height: area.height,
            background: default_bg,
            cells,
        }
    }

    pub fn row(&self, y: u16) -> &[Cell] {
        let width = usize::from(self.width);
        let start = usize::from(y) * width;
        &self.cells[start..start + width]
    }
}

fn is_wide(symbol: &str) -> bool {
    Span::raw(symbol).width() == WIDE_COLUMNS
}

/// The column after a wide character. Ratatui resets that buffer cell, but a terminal paints the
/// character and its background over both columns. A character that something drew there later
/// is not blank and stays.
fn second_half(covering: Cell) -> Cell {
    Cell {
        symbol: " ".to_owned(),
        ..covering
    }
}

fn convert(cell: &ratatui::buffer::Cell, default_fg: Rgb, default_bg: Rgb) -> Cell {
    let fg = resolve(cell.fg, default_fg);
    let bg = resolve(cell.bg, default_bg);
    let modifier = cell.modifier;
    let (fg, bg) = if modifier.contains(Modifier::REVERSED) {
        (bg, fg)
    } else {
        (fg, bg)
    };
    Cell {
        symbol: cell.symbol().to_owned(),
        fg,
        bg,
        bold: modifier.contains(Modifier::BOLD),
        italic: modifier.contains(Modifier::ITALIC),
        underline: modifier.contains(Modifier::UNDERLINED),
        dim: modifier.contains(Modifier::DIM),
    }
}

/// Resolves a Ratatui color to RGB, falling back to `default` for `Color::Reset`.
pub fn resolve(color: Color, default: Rgb) -> Rgb {
    match color {
        Color::Rgb(r, g, b) => Rgb(r, g, b),
        Color::Reset => default,
        Color::Indexed(index) => indexed(index),
        Color::Black => indexed(0),
        Color::Red => indexed(1),
        Color::Green => indexed(2),
        Color::Yellow => indexed(3),
        Color::Blue => indexed(4),
        Color::Magenta => indexed(5),
        Color::Cyan => indexed(6),
        Color::Gray => indexed(7),
        Color::DarkGray => indexed(8),
        Color::LightRed => indexed(9),
        Color::LightGreen => indexed(10),
        Color::LightYellow => indexed(11),
        Color::LightBlue => indexed(12),
        Color::LightMagenta => indexed(13),
        Color::LightCyan => indexed(14),
        Color::White => indexed(15),
    }
}

/// RGB values of the 16 named ANSI colors used when resolving `Color::Black..=Color::White`.
pub const ANSI16_PALETTE: [[u8; 3]; 16] = [
    [0, 0, 0],
    [205, 49, 49],
    [13, 188, 121],
    [229, 229, 16],
    [36, 114, 200],
    [188, 63, 188],
    [17, 168, 205],
    [229, 229, 229],
    [102, 102, 102],
    [241, 76, 76],
    [35, 209, 139],
    [245, 245, 67],
    [59, 142, 234],
    [214, 112, 214],
    [41, 184, 219],
    [255, 255, 255],
];

fn indexed(index: u8) -> Rgb {
    match index {
        0..=15 => Rgb::from(ANSI16_PALETTE[usize::from(index)]),
        16..=231 => {
            let cube = index - 16;
            let level = |value: u8| if value == 0 { 0 } else { 55 + value * 40 };
            Rgb(level(cube / 36), level(cube / 6 % 6), level(cube % 6))
        }
        232..=255 => {
            let gray = 8 + (index - 232) * 10;
            Rgb(gray, gray, gray)
        }
    }
}
