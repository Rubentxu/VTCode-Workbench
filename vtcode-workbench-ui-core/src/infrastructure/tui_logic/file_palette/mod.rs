//! File palette logic extracted from vtcode-tui.

mod filtering;
mod references;

pub use references::extract_file_reference;

// Re-export for backwards compatibility
pub use filtering::{FileEntry, FilePalette};
