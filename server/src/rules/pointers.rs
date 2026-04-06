use syn::{Item, TypeReference};
use syn::visit::{self, Visit};
use syn::spanned::Spanned;
use tower_lsp::lsp_types::{Diagnostic, DiagnosticSeverity};
use crate::rules::span_to_range;

struct PointersVisitor {
    diagnostics: Vec<Diagnostic>,
}

impl<'ast> Visit<'ast> for PointersVisitor {
    fn visit_type_reference(&mut self, node: &'ast TypeReference) {
        if node.mutability.is_some() {
            self.diagnostics.push(Diagnostic {
                range: span_to_range(node.span()),
                severity: Some(DiagnosticSeverity::WARNING),
                message: "Mutable references ('&mut T') can cause aliasing issues across the FFI boundary. Use a raw pointer ('*mut T') instead.".to_string(),
                ..Default::default()
            });
        }
        visit::visit_type_reference(self, node);
    }
}

pub fn check(item: &Item) -> Vec<Diagnostic> {
    let mut visitor = PointersVisitor { diagnostics: Vec::new() };
    visitor.visit_item(item);
    visitor.diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analyzer::analyze;

    #[test]
    fn test_detects_unsupported_pointers() {
        let src = r#"
            #[legacy_export]
            pub fn mutate(data: &mut i32) {}
        "#;
        let diagnostics = analyze(src);
        assert!(diagnostics.iter().any(|d| d.message.to_lowercase().contains("mutable reference")));
    }
}
