//! Core logic shared by the `pcb` CLI and `pcb-app`.

mod guard;
mod item;
mod matcher;
mod session;
mod simulate;

pub use matcher::{InvalidPattern, Matcher};
pub use session::{Error, Session, Status};
