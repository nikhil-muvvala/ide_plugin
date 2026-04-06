use crate::rules;
use syn::Item;
use tower_lsp::lsp_types::Diagnostic;

pub fn analyze(text: &str) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    let ast = match syn::parse_file(text) {
        Ok(f) => f,
        Err(_) => return diagnostics, // Silently ignore parse errors
    };

    for item in &ast.items {
        if is_legacy_export(item) {
            diagnostics.extend(rules::generics::check(item));
            diagnostics.extend(rules::enums::check(item));
            diagnostics.extend(rules::lifetimes::check(item));
            diagnostics.extend(rules::trait_objects::check(item));
            diagnostics.extend(rules::pointers::check(item));
        }
    }

    diagnostics
}

fn is_legacy_export(item: &Item) -> bool {
    let attrs = match item {
        Item::Fn(f) => &f.attrs,
        Item::Struct(s) => &s.attrs,
        Item::Enum(e) => &e.attrs,
        Item::Type(t) => &t.attrs,
        Item::Union(u) => &u.attrs,
        _ => return false,
    };

    for attr in attrs {
        if attr.path().is_ident("legacy_export") {
            return true;
        }
    }
    false
}
