use syn::{Item, TypeTraitObject};
use syn::visit::{self, Visit};
use syn::spanned::Spanned;
use tower_lsp::lsp_types::{Diagnostic, DiagnosticSeverity};
use crate::rules::span_to_range;

struct TraitObjectVisitor {
    diagnostics: Vec<Diagnostic>,
}

impl<'ast> Visit<'ast> for TraitObjectVisitor {
    fn visit_type_trait_object(&mut self, node: &'ast TypeTraitObject) {
        self.diagnostics.push(Diagnostic {
            range: span_to_range(node.span()),
            severity: Some(DiagnosticSeverity::WARNING),
            message: "Trait objects ('dyn Trait') cannot be used in exported functions or types. C++ cannot understand Rust's dynamic dispatch. Use a concrete type instead.".to_string(),
            ..Default::default()
        });
        visit::visit_type_trait_object(self, node);
    }
}

pub fn check(item: &Item) -> Vec<Diagnostic> {
    let mut visitor = TraitObjectVisitor { diagnostics: Vec::new() };
    visitor.visit_item(item);
    visitor.diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analyzer::analyze;

    #[test]
    fn test_detects_trait_objects() {
        let src = r#"
            #[legacy_export]
            pub fn handle(obj: Box<dyn std::fmt::Display>) {}
        "#;
        let diagnostics = analyze(src);
        assert!(diagnostics.iter().any(|d| d.message.to_lowercase().contains("trait object")));
    }
}
