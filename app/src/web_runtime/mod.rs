mod r#const;
mod r#fn;
#[cfg(target_arch = "wasm32")]
mod r#static;
#[cfg(target_arch = "wasm32")]
mod r#struct;
#[cfg(target_arch = "wasm32")]
mod r#type;

pub use {r#const::*, r#fn::*};
#[cfg(target_arch = "wasm32")]
pub use {r#struct::*, r#type::*};

#[cfg(target_arch = "wasm32")]
pub(crate) use r#static::*;

use super::*;
