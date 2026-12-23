//! Screens and what they share with the application shell.
//!
//! A screen never touches the application directly. It receives a read-only [`ViewCtx`], and what
//! it wants done comes back as an [`Effect`] that `App` applies.

pub mod achievements;
pub mod board;
pub mod game_select;
pub mod latest;
pub mod main_menu;
pub mod settings;
pub mod stats;

pub use crate::effect::Effect;
pub use crate::view::ViewCtx;

/// Declares an enum together with its `ALL`, both from one list of variants in the order they are
/// written. A list written twice drifts: a variant missing from a hand-written `ALL` still
/// compiles, and no check over that `ALL` can see it, so the menu or the tab bar would silently
/// lose an entry. Here the list exists once, and `ALL` cannot disagree with it.
macro_rules! listed_enum {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident {
            $( $(#[$variant_meta:meta])* $variant:ident ),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        $vis enum $name {
            $( $(#[$variant_meta])* $variant, )+
        }

        impl $name {
            /// Every variant, in the order it is declared.
            pub const ALL: [Self; [$($name::$variant),+].len()] = [$($name::$variant),+];
        }
    };
}

pub(crate) use listed_enum;
