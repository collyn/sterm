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

#[test]
fn buffer_text_matches_tree_offsets_after_multibyte_chars() {
    use crate::SyntaxTreeState;
    use warp_editor::content::buffer::Buffer;
    use warp_editor::content::selection_model::BufferSelectionModel;
    use warp_editor::content::text::IndentBehavior;
    use warpui::App;
    App::test((), |mut app| async move {
        let language = languages::language_by_filename(std::path::Path::new("a.js")).unwrap();
        let src = "// Chuyển đổi thành Moment\nlet moment1 = moment.unix(t);\n// số giờ lệch\nlet d = moment.duration(moment1.diff(moment2));\n";
        let handle = app.add_model(|_| Buffer::new(Box::new(|_, _| IndentBehavior::Ignore)));
        let selection = app.add_model(|_| BufferSelectionModel::new(handle.clone()));
        handle.update(&mut app, |buffer, ctx| {
            *buffer = Buffer::from_plain_text(
                src,
                None,
                Box::new(|_, _| IndentBehavior::Ignore),
                selection,
                ctx,
            );
        });
        let snapshot = handle.read(&app, |buffer, _| buffer.buffer_snapshot());
        let tree = warpui::r#async::block_on(async {
            SyntaxTreeState::parse_text(snapshot, None, &language).await
        });
        handle.read(&app, |buffer, _| {
            let mut stack = vec![tree.root_node()];
            let mut cursor = tree.walk();
            let mut seen = 0;
            while let Some(node) = stack.pop() {
                if node.kind() == "identifier" {
                    let bytes = super::collect_buffer_bytes(
                        buffer,
                        super::ByteOffset::from(node.start_byte()),
                        super::ByteOffset::from(node.end_byte()),
                    );
                    assert_eq!(bytes, src.as_bytes()[node.byte_range()]);
                    seen += 1;
                }
                stack.extend(node.children(&mut cursor));
            }
            assert_eq!(seen, 7);
        });
    });
}

/// Text of the parameters and their uses that `collect_parameter_ranges` finds in `source`.
fn parameter_texts(filename: &str, source: &str) -> Vec<String> {
    let language = languages::language_by_filename(std::path::Path::new(filename))
        .expect("language for test file");
    let mut parser = Parser::new();
    parser.set_language(&language.grammar).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let mut ranges = Vec::new();
    super::collect_parameter_ranges(
        tree.root_node(),
        &|node| source[node.byte_range()].to_string(),
        &mut ranges,
    );
    ranges.sort_by_key(|range| range.start);
    ranges.dedup();
    ranges.into_iter().map(|r| source[r].to_string()).collect()
}

#[test]
fn parameters_and_their_uses_are_italic_in_typescript() {
    let source = "function f({ initialSheet, onClose: close }: Props, n = 1) {\n  if (!initialSheet) return close(n.initialSheet);\n  const other = 2;\n}\nconst g = (x) => x + other;";
    assert_eq!(
        parameter_texts("a.tsx", source),
        [
            "initialSheet",
            "close",
            "n",
            "initialSheet",
            "close",
            "n",
            "x",
            "x"
        ]
    );
}

#[test]
fn parameter_uses_in_nested_arrow_functions_are_italic_in_javascript() {
    let source = "export default function Referral({ onClose, initialSheet }) {\n  useEffect(() => {\n    if (!initialSheet) return;\n    const id = window.setTimeout(onClose, 10);\n  }, [initialSheet]);\n}\n";
    assert_eq!(
        parameter_texts("b.js", source),
        [
            "onClose",
            "initialSheet",
            "initialSheet",
            "onClose",
            "initialSheet"
        ]
    );
}
