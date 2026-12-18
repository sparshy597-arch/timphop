//! Graphics device connecting the Windows compositor to Direct2D, allowing
//! icons and masks to be drawn on compositor surfaces.

#[path = "gfx/backdrop.rs"]
mod backdrop;
#[path = "gfx/fitness.rs"]
pub(crate) mod fitness;
#[path = "gfx/media.rs"]
pub(crate) mod media;
#[cfg(test)]
#[path = "gfx/startup_te