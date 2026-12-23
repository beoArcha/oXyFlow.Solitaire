//! The places of a `mouse` command: each one the name of a target or a pair of coordinates.

use oxysol_tui::Target;

use super::ProtocolError;
use super::mouse::MouseArgs;

/// One place as the command gave it, with the names of its fields for the errors.
struct Place<'a> {
    name: Option<&'a str>,
    cell: (Option<u16>, Option<u16>),
    fields: (&'static str, &'static str, &'static str),
}

/// Where the event of `args` happens; a `drag` starts there.
pub(super) fn start(
    args: &MouseArgs,
    is_drag: bool,
    targets: &[Target],
) -> Result<(u16, u16), ProtocolError> {
    let (name, field) = if is_drag {
        (&args.from, "from")
    } else {
        (&args.target, "target")
    };
    let place = Place {
        name: name.as_deref(),
        cell: (args.x, args.y),
        fields: (field, "x", "y"),
    };
    place.find(targets)
}

/// Where a `drag` ends.
pub(super) fn end(args: &MouseArgs, targets: &[Target]) -> Result<(u16, u16), ProtocolError> {
    let place = Place {
        name: args.to.as_deref(),
        cell: (args.to_x, args.to_y),
        fields: ("to", "to_x", "to_y"),
    };
    place.find(targets)
}

impl Place<'_> {
    fn find(&self, targets: &[Target]) -> Result<(u16, u16), ProtocolError> {
        let (field, x, y) = self.fields;
        match (self.name, self.cell) {
            (Some(name), (None, None)) => cell_of(name, targets),
            (None, (Some(x), Some(y))) => Ok((x, y)),
            (Some(_), (Some(_), _) | (_, Some(_))) => {
                Err(ProtocolError::TargetAndCell { name: field, x, y })
            }
            (None, (None, _) | (_, None)) => Err(ProtocolError::NoPlace { name: field, x, y }),
        }
    }
}

fn cell_of(name: &str, targets: &[Target]) -> Result<(u16, u16), ProtocolError> {
    if let Some(target) = targets.iter().find(|target| target.id == name) {
        return Ok((target.x, target.y));
    }
    if targets.is_empty() {
        return Err(ProtocolError::NoTargets(name.to_owned()));
    }
    let ids: Vec<&str> = targets.iter().map(|target| target.id.as_str()).collect();
    Err(ProtocolError::UnknownTarget {
        name: name.to_owned(),
        valid: ids.join(", "),
    })
}
