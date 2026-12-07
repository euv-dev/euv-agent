mod r#const;
mod r#fn;
mod r#impl;
#[cfg(not(target_arch = "wasm32"))]
mod r#static;
mod r#struct;

pub use {r#const::*, r#fn::*, r#struct::*};

use super::*;
#[cfg(not(target_arch = "wasm32"))]
use r#static::*;
