//! Pure SVG renderer and deterministic PNG rasterizer for Ratatui cell buffers and SVG art.

mod grid;
mod raster;
mod shapes;
mod strip;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

pub use ratatui::buffer::Buffer;

pub use grid::{ANSI16_PALETTE, Cell, Grid, Rgb, resolve};
pub use raster::{
    Canvas, MAX_PIXELS, MAX_SCALE, Png, SnapshotError, SvgTree, check_canvas, png_of,
};
pub use shapes::is_drawn;
pub use strip::{StripLayout, StripTile, compose_strip};

/// Default cell width in CSS pixels.
pub const CELL_WIDTH: u32 = 9;
/// Default cell height in CSS pixels.
pub const CELL_HEIGHT: u32 = 19;
const DEFAULT_BASELINE: u32 = 14;
const DEFAULT_FONT_SIZE: u32 = 15;
const DEFAULT_FG: Rgb = Rgb(232, 236, 244);
const DEFAULT_BG: Rgb = Rgb(24, 28, 38);
const POINTER_OUTER_COLOR: &str = "#000000";
const POINTER_INNER_COLOR: &str = "#ffd400";
const POINTER_INNER_OFFSET: f64 = 0.5;
const POINTER_OUTER_OFFSET: f64 = 1.5;
/// Default font stack preferring the embedded `oXySol Mono` font with monospace fallbacks.
pub const DEFAULT_FONT_FAMILY: &str = "'oXySol Mono','Cascadia Mono','DejaVu Sans Mono','Menlo','Consolas','Liberation Mono',monospace";

/// Rendering options for [`render`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub font_family: String,
    pub cell_width: u32,
    pub cell_height: u32,
    pub title: Option<String>,
    pub default_fg: Rgb,
    pub default_bg: Rgb,
    /// Cell `(column, row)` to frame with a contrasting overlay outline when inside the grid.
    pub pointer: Option<(u16, u16)>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            font_family: DEFAULT_FONT_FAMILY.to_owned(),
            cell_width: CELL_WIDTH,
            cell_height: CELL_HEIGHT,
            title: None,
            default_fg: DEFAULT_FG,
            default_bg: DEFAULT_BG,
            pointer: None,
        }
    }
}

impl Options {
    /// Replaces the default `Color::Reset` foreground and background with resolved RGB triples.
    pub fn with_colors(mut self, fg: [u8; 3], bg: [u8; 3]) -> Self {
        self.default_fg = Rgb::from(fg);
        self.default_bg = Rgb::from(bg);
        self
    }

    /// Sets an optional `(column, row)` cell to frame with a contrasting pointer overlay.
    pub fn with_pointer(mut self, cell: Option<(u16, u16)>) -> Self {
        self.pointer = cell;
        self
    }
}

/// Renders `buffer` into a deterministic, self-contained SVG document.
pub fn render(buffer: &Buffer, options: &Options) -> String {
    let grid = Grid::from_buffer(buffer, options.default_fg, options.default_bg);
    render_grid(&grid, options)
}

/// Renders a pre-resolved [`Grid`] into an SVG document.
pub fn render_grid(grid: &Grid, options: &Options) -> String {
    let mut body = String::new();
    for y in 0..grid.height {
        body.push_str(&render_span(
            grid,
            y,
            0,
            usize::from(grid.width),
            false,
            options,
        ));
    }
    render_document(grid, "", &body, options)
}

/// Wraps rendered SVG `body` and optional CSS `style` in the root `<svg>` element.
pub fn render_document(grid: &Grid, style: &str, body: &str, options: &Options) -> String {
    let width = u32::from(grid.width) * options.cell_width;
    let height = u32::from(grid.height) * options.cell_height;
    let background = grid.background.hex();
    let font_family = escape(&options.font_family);
    let font_size = font_size_for(options.cell_height);
    let (title_attrs, title_tag) = match &options.title {
        Some(title) => {
            let escaped = escape(title);
            (
                format!(" role=\"img\" aria-label=\"{escaped}\""),
                format!("<title>{escaped}</title>\n"),
            )
        }
        None => (String::new(), String::new()),
    };
    let pointer = pointer_markup(grid, options);
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width} {height}\" width=\"{width}\" height=\"{height}\"{title_attrs}>\n{title_tag}<style>{style}</style>\n<rect width=\"{width}\" height=\"{height}\" fill=\"{background}\"/>\n<g shape-rendering=\"crispEdges\" font-family=\"{font_family}\" font-size=\"{font_size}\">\n{body}</g>\n{pointer}</svg>\n"
    )
}

/// Two nested 1px rings outside the cell leave the glyph inside untouched and stay legible on both
/// light and dark themes.
fn pointer_markup(grid: &Grid, options: &Options) -> String {
    let Some((column, row)) = options.pointer else {
        return String::new();
    };
    if column >= grid.width || row >= grid.height {
        return String::new();
    }
    let left = f64::from(column) * f64::from(options.cell_width);
    let top = f64::from(row) * f64::from(options.cell_height);
    let width = f64::from(options.cell_width);
    let height = f64::from(options.cell_height);
    let outer = pointer_ring(
        left,
        top,
        width,
        height,
        POINTER_OUTER_OFFSET,
        POINTER_OUTER_COLOR,
    );
    let inner = pointer_ring(
        left,
        top,
        width,
        height,
        POINTER_INNER_OFFSET,
        POINTER_INNER_COLOR,
    );
    format!(
        "<g data-pointer=\"{column},{row}\" fill=\"none\" shape-rendering=\"crispEdges\">\n{outer}{inner}</g>\n"
    )
}

fn pointer_ring(left: f64, top: f64, width: f64, height: f64, offset: f64, color: &str) -> String {
    let expansion = offset * 2.0;
    format!(
        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" stroke=\"{color}\" stroke-width=\"1\"/>\n",
        left - offset,
        top - offset,
        width + expansion,
        height + expansion,
    )
}

/// Renders columns `start..end` of row `y` as background rectangles, shape paths, and text runs.
pub fn render_span(
    grid: &Grid,
    y: u16,
    start: usize,
    end: usize,
    paint_all: bool,
    options: &Options,
) -> String {
    let cells = &grid.row(y)[start..end];
    let top = u32::from(y) * options.cell_height;
    let mut out = String::new();
    for (from, to, cell) in runs(cells, |a, b| a.bg == b.bg) {
        if paint_all || cell.bg != grid.background {
            let x = (start + from) as u32 * options.cell_width;
            let width = (to - from) as u32 * options.cell_width;
            out.push_str(&format!(
                "<rect x=\"{x}\" y=\"{top}\" width=\"{width}\" height=\"{}\" fill=\"{}\"/>\n",
                options.cell_height,
                cell.bg.hex()
            ));
        }
    }
    let mut paths: BTreeMap<String, String> = BTreeMap::new();
    for (offset, cell) in cells.iter().enumerate() {
        if shapes::is_drawn(&cell.symbol) {
            for (fill, data) in shapes::shapes(
                cell,
                start + offset,
                top,
                options.cell_width,
                options.cell_height,
            ) {
                paths.entry(fill).or_default().push_str(&data);
            }
        }
    }
    for (fill, data) in paths {
        out.push_str(&format!("<path fill=\"{fill}\" d=\"{data}\"/>\n"));
    }
    for (from, to, cell) in runs(cells, same_text_style) {
        out.push_str(&text_markup(
            &cells[from..to],
            start + from,
            top,
            cell,
            options,
        ));
    }
    out
}

fn font_size_for(cell_height: u32) -> u32 {
    if cell_height == CELL_HEIGHT {
        DEFAULT_FONT_SIZE
    } else {
        (cell_height * DEFAULT_FONT_SIZE + CELL_HEIGHT / 2) / CELL_HEIGHT
    }
}

fn baseline_for(cell_height: u32) -> u32 {
    if cell_height == CELL_HEIGHT {
        DEFAULT_BASELINE
    } else {
        (cell_height * DEFAULT_BASELINE + CELL_HEIGHT / 2) / CELL_HEIGHT
    }
}

fn skipped(cell: &Cell) -> bool {
    cell.is_blank() || shapes::is_drawn(&cell.symbol)
}

fn same_text_style(a: &Cell, b: &Cell) -> bool {
    skipped(a) == skipped(b)
        && a.fg == b.fg
        && a.bold == b.bold
        && a.italic == b.italic
        && a.underline == b.underline
        && a.dim == b.dim
}

fn runs(cells: &[Cell], same: impl Fn(&Cell, &Cell) -> bool) -> Vec<(usize, usize, &Cell)> {
    let mut result: Vec<(usize, usize, &Cell)> = Vec::new();
    for (index, cell) in cells.iter().enumerate() {
        match result.last_mut() {
            Some((_, end, first)) if same(first, cell) => *end = index + 1,
            _ => result.push((index, index + 1, cell)),
        }
    }
    result
}

fn text_markup(
    cells: &[Cell],
    first_column: usize,
    top: u32,
    style: &Cell,
    options: &Options,
) -> String {
    if skipped(style) {
        return String::new();
    }
    let xs: Vec<String> = (0..cells.len())
        .map(|offset| ((first_column + offset) as u32 * options.cell_width).to_string())
        .collect();
    let glyphs: String = cells.iter().map(|cell| escape(&cell.symbol)).collect();
    let mut attributes = format!("fill=\"{}\"", style.fg.hex());
    if style.bold {
        attributes.push_str(" font-weight=\"bold\"");
    }
    if style.italic {
        attributes.push_str(" font-style=\"italic\"");
    }
    if style.underline {
        attributes.push_str(" text-decoration=\"underline\"");
    }
    if style.dim {
        attributes.push_str(" fill-opacity=\"0.6\"");
    }
    format!(
        "<text x=\"{}\" y=\"{}\" {attributes}>{glyphs}</text>\n",
        xs.join(" "),
        top + baseline_for(options.cell_height)
    )
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(c),
        }
    }
    out
}
