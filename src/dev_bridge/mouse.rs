//! The `mouse` command: its fields, the events each action sends and the button held between
//! commands.

use oxysol_tui::crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use oxysol_tui::{Input, Target};
use serde::Deserialize;

use super::ProtocolError;
use super::input_map::parse_modifiers;
use super::mouse_places;
use super::protocol::{CaptureArgs, default_true};

const DRAG: &str = "drag";
const DOWN: &str = "down";
const UP: &str = "up";
const DOUBLE_CLICK_COUNT: usize = 2;

/// Parameters of the `mouse` command.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MouseArgs {
    pub action: String,
    pub x: Option<u16>,
    pub y: Option<u16>,
    /// The id of a target of the frame, in place of `x` and `y`.
    pub target: Option<String>,
    /// The start of a `drag` as a target, in place of `x` and `y`.
    pub from: Option<String>,
    /// The end of a `drag`.
    pub to_x: Option<u16>,
    pub to_y: Option<u16>,
    /// The end of a `drag` as a target, in place of `to_x` and `to_y`.
    pub to: Option<String>,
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
/// frames. `targets` lists what the frame offers; it is asked only when a place is given by name.
pub fn mouse_inputs(
    args: &MouseArgs,
    held: Option<MouseButton>,
    size: (u16, u16),
    targets: &impl Fn() -> Vec<Target>,
) -> Result<Vec<Input>, ProtocolError> {
    let modifiers = parse_modifiers(&args.modifiers)?;
    let action = args.action.trim().to_ascii_lowercase();
    let kinds = kinds_of(args, &action, held)?;
    refuse_foreign_fields(args, &action)?;
    let by_name = [&args.target, &args.from, &args.to];
    let targets = if by_name.into_iter().any(Option::is_some) {
        targets()
    } else {
        Vec::new()
    };
    let is_drag = action == DRAG;
    let start = mouse_places::start(args, is_drag, &targets)?;
    if is_drag {
        return drag(start, mouse_places::end(args, &targets)?, modifiers, size);
    }
    Ok(kinds
        .into_iter()
        .map(|kind| event(kind, start, modifiers))
        .collect())
}

/// The events `action` sends to its one place; none for a `drag`, whose events follow from its two
/// ends.
fn kinds_of(
    args: &MouseArgs,
    action: &str,
    held: Option<MouseButton>,
) -> Result<Vec<MouseEventKind>, ProtocolError> {
    Ok(match action {
        DRAG => Vec::new(),
        "move" => vec![held.map_or(MouseEventKind::Moved, MouseEventKind::Drag)],
        DOWN => vec![MouseEventKind::Down(button_of(args.button.as_deref())?)],
        UP => vec![MouseEventKind::Up(button_of(args.button.as_deref())?)],
        _ => one_place_kinds(action)
            .ok_or_else(|| ProtocolError::InvalidMouseAction(args.action.clone()))?,
    })
}

/// The events of an action that needs neither a button nor the one held; `None` for an unknown
/// action.
fn one_place_kinds(action: &str) -> Option<Vec<MouseEventKind>> {
    let kinds = match action {
        "click" => clicks(MouseButton::Left, 1),
        "double_click" => clicks(MouseButton::Left, DOUBLE_CLICK_COUNT),
        "right_click" => clicks(MouseButton::Right, 1),
        "scroll_up" => vec![MouseEventKind::ScrollUp],
        "scroll_down" => vec![MouseEventKind::ScrollDown],
        _ => return None,
    };
    Some(kinds)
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

/// The cell `(column, row)` of the last mouse event in `inputs`, keeping `previous` if none.
pub fn pointer_after(inputs: &[Input], previous: Option<(u16, u16)>) -> Option<(u16, u16)> {
    inputs
        .iter()
        .rev()
        .find_map(|input| match input {
            Input::Mouse(MouseEvent { column, row, .. }) => Some((*column, *row)),
            _ => None,
        })
        .or(previous)
}

fn refuse_foreign_fields(args: &MouseArgs, action: &str) -> Result<(), ProtocolError> {
    let buttons: (&[&str], _) = (&[DOWN, UP], "`down` and `up`");
    let drags: (&[&str], _) = (&[DRAG], "`drag`");
    let fields = [
        ("button", args.button.is_some(), buttons),
        ("from", args.from.is_some(), drags),
        ("to", args.to.is_some(), drags),
        ("to_x`/`to_y", args.to_x.or(args.to_y).is_some(), drags),
    ];
    let foreign = fields
        .into_iter()
        .find(|(_, given, (takers, _))| *given && !takers.contains(&action));
    if let Some((field, _, (_, actions))) = foreign {
        return Err(ProtocolError::MouseField { field, actions });
    }
    if action == DRAG && args.target.is_some() {
        return Err(ProtocolError::DragTarget);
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
    from: (u16, u16),
    to: (u16, u16),
    modifiers: KeyModifiers,
    (cols, rows): (u16, u16),
) -> Result<Vec<Input>, ProtocolError> {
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
