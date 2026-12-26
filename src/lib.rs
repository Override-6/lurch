// Float expressions copy the oracle's own: `(a - a) + k * a` keeps its sign of zero,
// `!(a < b)` keeps its answer for NaN, and `max(0).min(1)` is maxss/minss, which a NaN
// passes through differently from clamp. Rewriting any of them changes results.
#![allow(clippy::eq_op, clippy::neg_cmp_op_on_partial_ord, clippy::manual_clamp, clippy::neg_multiply)]

pub mod anim;
pub mod assets;
pub mod keys;
pub mod ltr;
pub mod oracle;
pub mod replay;
// These run the compiled code in the install's `ui.dll`.
#[cfg(not(target_arch = "wasm32"))]
pub mod rui;
pub mod sim;
pub mod sound;
pub mod testmap;
#[cfg(not(target_arch = "wasm32"))]
pub mod vgui;
pub mod world;
