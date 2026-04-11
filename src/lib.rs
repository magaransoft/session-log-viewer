//! Session log viewer library.
//!
//! Parses Magaran `.chat.md` files and renders them as self-contained HTML.

#![forbid(unsafe_code)]

pub mod ast;
pub mod highlight;
pub mod parser;
pub mod renderer;
pub mod themes;
