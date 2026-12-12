//! Complete search drivers whose exhausted search proves a position unwinnable.

pub(super) mod best_first;
pub(super) mod depth_first;

use super::{Finisher, Model, Outcome, Searched, path_to, poll, solution, step_buf, visited};
