use std::collections::HashMap;

use arborium::tree_sitter::Parser;
use warpui::color::ColorU;

use super::{
    classify_identifier, color_for_name, crc8, hsl_to_color, IdentifierKind, NameColors, Role,
};

#[test]
fn crc8_matches_the_standard_check_value() {
    assert_eq!(crc8(b"123456789"), 0xF4);
}

#[test]
fn hsl_primary_colors() {
    assert_eq!(hsl_to_color(0., 1., 0.5), ColorU::new(255, 0, 0, 255));
    assert_eq!(hsl_to_color(120., 1., 0.5), ColorU::new(0, 255, 0, 255));
    assert_eq!(hsl_to_color(240., 1., 0.5), ColorU::new(0, 0, 255, 255));
}

#[test]
fn same_name_same_color_different_names_differ() {
    let colors = NameColors {
        saturation: 65.,
        lightness: 65.,
    };
    assert_eq!(
        color_for_name(b"count", colors),
        color_for_name(b"count", colors)
    );
    assert_ne!(
        color_for_name(b"count", colors),
        color_for_name(b"total", colors)
    );
}

#[test]
fn identifier_name_shapes() {
    use super::{is_pascal_case, is_screaming_case};
    assert!(is_screaming_case(b"MAX_SIZE"));
    assert!(is_screaming_case(b"X1"));
    assert!(!is_screaming_case(b"X"));
    assert!(!is_screaming_case(b"Max_Size"));
    assert!(!is_screaming_case(b"_"));
    assert!(is_pascal_case(b"HttpClient"));
    assert!(is_pascal_case(b"Foo"));
    assert!(!is_pascal_case(b"httpClient"));
    assert!(!is_pascal_case(b"HTTP"));
    assert!(!is_pascal_case(b"Foo_bar"));
}

/// Role of every identifier-like leaf in `source`, keyed by its text (the first one wins).
fn roles(filename: &str, source: &str) -> HashMap<String, Option<Role>> {
    let language = languages::language_by_filename(std::path::Path::new(filename))
        .expect("language for test file");
    let mut parser = Parser::new();
    parser.set_language(&language.grammar).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let mut roles = HashMap::new();
    let mut cursor = tree.walk();
    let mut stack = vec![tree.root_node()];
    while let Some(node) = stack.pop() {
        if node.child_count() == 0
            && matches!(
                node.kind(),
                "identifier"
                    | "property_identifier"
                    | "name"
                    | "field_identifier"
                    | "type_identifier"
            )
        {
            let text = &source.as_bytes()[node.byte_range()];
            roles
                .entry(String::from_utf8_lossy(text).into_owned())
                .or_insert_with(|| classify_identifier(node, text, IdentifierKind::Variable));
        }
        stack.extend(node.children(&mut cursor));
    }
    roles
}

#[test]
fn javascript_context() {
    let roles = roles(
        "a.js",
        "const MAX = 1; const client = new HttpClient(); client.send(MAX); run(client); let total = 0;",
    );
    assert_eq!(roles["MAX"], Some(Role::Constant));
    assert_eq!(roles["HttpClient"], Some(Role::Type));
    assert_eq!(roles["send"], Some(Role::Function));
    assert_eq!(roles["run"], Some(Role::Function));
    assert_eq!(roles["total"], None);
}

#[test]
fn python_context() {
    let roles = roles(
        "a.py",
        "LIMIT = 3\nuser = Account()\nuser.save(LIMIT)\nprint(user)\n",
    );
    assert_eq!(roles["LIMIT"], Some(Role::Constant));
    assert_eq!(roles["save"], Some(Role::Function));
    assert_eq!(roles["print"], Some(Role::Function));
    assert_eq!(roles["Account"], Some(Role::Type));
    assert_eq!(roles["user"], None);
}

#[test]
fn rust_context() {
    let roles = roles(
        "a.rs",
        "fn main() { let count = compute(MAX_LEN); count.max(1); }",
    );
    assert_eq!(roles["compute"], Some(Role::Function));
    assert_eq!(roles["MAX_LEN"], Some(Role::Constant));
    assert_eq!(roles["max"], Some(Role::Function));
    assert_eq!(roles["count"], None);
}

#[test]
fn php_context() {
    let roles = roles(
        "a.php",
        "<?php $Foo = new Bar(); $Foo->run(); strlen($Foo);",
    );
    assert_eq!(roles["Bar"], Some(Role::Type));
    assert_eq!(roles["run"], Some(Role::Function));
    assert_eq!(roles["strlen"], Some(Role::Function));
    assert_eq!(roles["Foo"], None);
}
