mod r#const;
mod r#fn;
mod r#impl;
mod r#struct;
#[cfg(not(target_arch = "wasm32"))]
mod r#type;

pub use {r#const::*, r#fn::*, r#struct::*};

#[cfg(not(target_arch = "wasm32"))]
pub(crate) use r#type::*;

use super::*;
