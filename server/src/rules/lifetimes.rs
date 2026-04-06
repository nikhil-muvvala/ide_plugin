use syn::{Item, GenericParam};
use tower_lsp::lsp_types::{Diagnostic, DiagnosticSeverity};
use crate::rules::span_to_range;

pub fn check(item: &Item) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    let generics = match item {
        Item::Fn(f) => Some(&f.sig.generics),
        Item::Struct(s) => Some(&s.generics),
        Item::Enum(e) => Some(&e.generics),
        Item::Type(t) => Some(&t.generics),
        Item::Union(u) => Some(&u.generics),
        _ => None,
    };

    if let Some(gens) = generics {
        for param in &gens.params {
            if let GenericParam::Lifetime(lifetime_param) = param {
                diagnostics.push(Diagnostic {
                    range: span_to_range(lifetime_param.lifetime.ident.span()),
                    severity: Some(DiagnosticSeverity::WARNING),
                    message: format!(
                        "Lifetime parameter '{}' cannot be used in exported functions. Lifetimes are a Rust-only memory safety concept that C++ does not understand. Replace the reference with an owned type or a raw pointer (*const T).",
                        &lifetime_param.lifetime.ident
                    ),
                    ..Default::default()
                });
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
    fn test_detects_lifetimes() {
        let src = r#"
            #[legacy_export]
            pub fn get_label<'a>(input: &'a str) -> &'a str {
                input
            }
        "#;
        let diagnostics = analyze(src);
        assert!(diagnostics.iter().any(|d| d.message.to_lowercase().contains("lifetime")));
    }
}
