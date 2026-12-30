mod r#const;
mod r#fn;
mod r#impl;
#[cfg(not(target_arch = "wasm32"))]
mod r#static;
mod r#struct;
mod r#trait;

pub use {r#const::*, r#struct::*, r#trait::*};

pub(crate) use r#fn::*;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use r#static::*;

use super::*;
