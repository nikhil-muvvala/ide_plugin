pub mod enums;
pub mod generics;
pub mod lifetimes;
pub mod pointers;
pub mod trait_objects;

use tower_lsp::lsp_types::{Position, Range};

pub fn span_to_range(span: proc_macro2::Span) -> Range {
    let start = span.start();
    let end = span.end();
    Range {
        start: Position {
            line: (start.line - 1) as u32,
            character: start.column as u32,
        },
        end: Position {
            line: (end.line - 1) as u32,
            character: end.column as u32,
        },
    }
}
