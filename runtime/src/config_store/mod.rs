#[cfg(not(target_arch = "wasm32"))]
mod r#const;
mod r#fn;

pub use r#fn::*;

use super::*;
#[cfg(not(target_arch = "wasm32"))]
use r#const::*;
