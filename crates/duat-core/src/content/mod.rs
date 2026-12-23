//! Everything a designer edits: plain tables, no logic.

pub mod advice;
pub mod difficulties;
pub mod foes;
pub mod gods;
pub mod heroes;
pub mod hours;
pub mod jars;
pub mod relics;
pub mod weapons;

/// Declares an identifier enum whose discriminants index a definition table.
macro_rules! ids {
    ($(#[$meta:meta])* $name:ident, $def:ident, $table:ident, [$($variant:ident),+ $(,)?]) => {
        $(#[$meta])*
        #[derive(
            Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord,
            serde::Serialize, serde::Deserialize,
        )]
        pub enum $name { $($variant),+ }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            pub fn def(self) -> &'static $def {
                &$table[self as usize]
            }
        }
    };
}
pub(crate) use ids;
