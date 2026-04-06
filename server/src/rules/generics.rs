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
            if let GenericParam::Type(type_param) = param {
                diagnostics.push(Diagnostic {
                    range: span_to_range(type_param.ident.span()),
                    severity: Some(DiagnosticSeverity::WARNING),
                    message: format!(
                        "Generic type parameter '{}' cannot be used in exported functions. C++ cannot resolve Rust generics across the FFI boundary. Replace '{}' with a concrete type such as 'i32' or 'f64'.",
                        type_param.ident, type_param.ident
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
    fn test_detects_generic_on_exported_fn() {
        let src = r#"
            #[legacy_export]
            pub fn process<T>(value: T) -> T { value }
        "#;
        let diagnostics = analyze(src);
        assert!(diagnostics.iter().any(|d| d.message.to_lowercase().contains("generic")));
    }
}
