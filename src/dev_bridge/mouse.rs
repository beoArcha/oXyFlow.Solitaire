//! The `mouse` command: its fields, the events each action sends and the button held between
//! commands.

use oxysol_tui::Input;
use oxysol_tui::crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use serde::Deserialize;

use super::ProtocolError;
use super::input_map::parse_modifiers;
use super::protocol::{CaptureArgs, default_true};

const DRAG: &str = "drag";
const DOWN: &str = "down";
const UP: &str = "up";

/// Parameters of the `mouse` command.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MouseArgs {
    pub action: String,
    pub x: u16,
    pub y: u16,
    /// The end of a `drag`.
    pub to_x: Option<u16>,
    pub to_y: Option<u16>,
    /// The button of `down` and `up`; the left one when omitted.
    pub button: Option<String>,
    #[serde(default)]
    pub modifiers: Vec<String>,
    #[serde(default)]
    pub include_text: bool,
    #[serde(default = "default_true")]
    pub include_state: bool,
    pub capture: Option<CaptureArgs>,
}

/// The events one `mouse` command sends, in order. `held` is the button already down, which turns
/// a `move` into a drag. A `drag` must stay inside `size`, so that it draws a bounded number of
/// frames.
pub fn mouse_inputs(
    args: &MouseArgs,
    held: Option<MouseButton>,
    size: (u16, u16),
) -> Result<Vec<Input>, ProtocolError> {
    let modifiers = parse_modifiers(&args.modifiers)?;
    let action = args.action.trim().to_ascii_lowercase();
    refuse_foreign_fields(args, &action)?;
    let start = (args.x, args.y);
    let kinds = match action.as_str() {
        "move" => vec![held.map_or(MouseEventKind::Moved, MouseEventKind::Drag)],
        DOWN => vec![MouseEventKind::Down(button_of(args.button.as_deref())?)],
        UP => vec![MouseEventKind::Up(button_of(args.button.as_deref())?)],
        "click" => clicks(MouseButton::Left, 1),
        "double_click" => clicks(MouseButton::Left, 2),
        "right_click" => clicks(MouseButton::Right, 1),
        "scroll_up" => vec![MouseEventKind::ScrollUp],
        "scroll_down" => vec![MouseEventKind::ScrollDown],
        DRAG => return drag(args, modifiers, size),
        _ => return Err(ProtocolError::InvalidMouseAction(args.action.clone())),
    };
    Ok(kinds
        .into_iter()
        .map(|kind| event(kind, start, modifiers))
        .collect())
}

/// The button held after `inputs`: the last one pressed and not yet released.
pub fn held_after(inputs: &[Input], held: Option<MouseButton>) -> Option<MouseButton> {
    inputs.iter().fold(held, |held, input| match input {
        Input::Mouse(MouseEvent { kind, .. }) => match *kind {
            MouseEventKind::Down(button) => Some(button),
            MouseEventKind::Up(button) if held == Some(button) => None,
            _ => held,
        },
        _ => held,
    })
}

fn refuse_foreign_fields(args: &MouseArgs, action: &str) -> Result<(), ProtocolError> {
    if args.button.is_some() && action != DOWN && action != UP {
        return Err(ProtocolError::MouseField {
            field: "button",
            actions: "`down` and `up`",
        });
    }
    if (args.to_x.is_some() || args.to_y.is_some()) && action != DRAG {
        return Err(ProtocolError::MouseField {
            field: "to_x`/`to_y",
            actions: "`drag`",
        });
    }
    Ok(())
}

fn button_of(name: Option<&str>) -> Result<MouseButton, ProtocolError> {
    let Some(name) = name else {
        return Ok(MouseButton::Left);
    };
    match name.trim().to_ascii_lowercase().as_str() {
        "left" => Ok(MouseButton::Left),
        "right" => Ok(MouseButton::Right),
        "middle" => Ok(MouseButton::Middle),
        _ => Err(ProtocolError::InvalidMouseButton(name.to_owned())),
    }
}

fn clicks(button: MouseButton, count: usize) -> Vec<MouseEventKind> {
    [MouseEventKind::Down(button), MouseEventKind::Up(button)].repeat(count)
}

fn event(kind: MouseEventKind, (column, row): (u16, u16), modifiers: KeyModifiers) -> Input {
    Input::Mouse(MouseEvent {
        kind,
        column,
        row,
        modifiers,
    })
}

fn drag(
    args: &MouseArgs,
    modifiers: KeyModifiers,
    (cols, rows): (u16, u16),
) -> Result<Vec<Input>, ProtocolError> {
    let (Some(to_x), Some(to_y)) = (args.to_x, args.to_y) else {
        return Err(ProtocolError::DragWithoutEnd);
    };
    let (from, to) = ((args.x, args.y), (to_x, to_y));
    if let Some((x, y)) = [from, to]
        .into_iter()
        .find(|&(x, y)| x >= cols || y >= rows)
    {
        return Err(ProtocolError::DragOutside { x, y, cols, rows });
    }
    let button = MouseButton::Left;
    let mut inputs = vec![event(MouseEventKind::Down(button), from, modifiers)];
    inputs.extend(
        cells_after(from, to).map(|cell| event(MouseEventKind::Drag(button), cell, modifiers)),
    );
    inputs.push(event(MouseEventKind::Up(button), to, modifiers));
    Ok(inputs)
}

/// The cells of the straight line from `from` to `to`, without `from`, one per column or row of the
/// longer side, rounded to the nearest cell.
fn cells_after(from: (u16, u16), to: (u16, u16)) -> impl Iterator<Item = (u16, u16)> {
    let steps = from.0.abs_diff(to.0).max(from.1.abs_diff(to.1));
    (1..=steps).map(move |step| {
        (
            between(from.0, to.0, step, steps),
            between(from.1, to.1, step, steps),
        )
    })
}

fn between(from: u16, to: u16, step: u16, steps: u16) -> u16 {
    let span = u32::from(from.abs_diff(to));
    let (step, steps) = (u32::from(step), u32::from(steps));
    let offset = (span * step * 2 + steps) / (steps * 2);
    let offset = u16::try_from(offset).unwrap_or(u16::MAX);
    if to >= from {
        from.saturating_add(offset)
    } else {
        from.saturating_sub(offset)
    }
}
