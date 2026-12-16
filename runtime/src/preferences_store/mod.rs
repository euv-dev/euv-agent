mod r#const;

#[cfg(any(test, not(target_arch = "wasm32")))]
mod r#fn;

pub use r#const::*;

#[cfg(any(test, not(target_arch = "wasm32")))]
pub(crate) use r#fn::*;

#[cfg(any(test, not(target_arch = "wasm32")))]
use super::*;
