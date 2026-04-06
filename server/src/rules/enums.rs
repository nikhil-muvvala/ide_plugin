use syn::{Item, Fields};
use syn::spanned::Spanned;
use tower_lsp::lsp_types::{Diagnostic, DiagnosticSeverity};
use crate::rules::span_to_range;

pub fn check(item: &Item) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    if let Item::Enum(e) = item {
        for variant in &e.variants {
            match &variant.fields {
                Fields::Named(_) | Fields::Unnamed(_) => {
                    diagnostics.push(Diagnostic {
                        range: span_to_range(variant.span()),
                        severity: Some(DiagnosticSeverity::WARNING),
                        message: format!(
                            "Enum '{}' has variants that carry data ('{}'). C++ cannot represent Rust enums with associated data. Use a C-style enum (variants with no data) or restructure the data into a separate struct.",
                            e.ident, variant.ident
                        ),
                        ..Default::default()
                    });
                }
                Fields::Unit => {}
            }
        }
    }

    diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analyzer::analyze;

    #[test]
    fn test_detects_complex_enum() {
        let src = r#"
            #[legacy_export]
            pub enum Status {
                Ok,
                Error(String),
            }
        "#;
        let diagnostics = analyze(src);
        assert!(diagnostics.iter().any(|d| d.message.to_lowercase().contains("enum")));
    }
}
