use std::{cell::RefCell, collections::HashMap, iter, ops::Range, sync::Arc};

use arborium::tree_sitter::{Node, Parser, Query, QueryCursor, TextProvider, Tree};
use rangemap::RangeMap;
use streaming_iterator::StreamingIterator;
use string_offset::{ByteOffset, CharOffset};
use warp_editor::content::{
    buffer::{Buffer, ToBufferByteOffset, ToBufferCharOffset},
    text::Bytes,
};
use warpui::color::ColorU;

thread_local! {
    static INJECTION_PARSER: RefCell<Parser> = RefCell::new(Parser::new());
}

/// Color mapping from parsed syntax token name to its corresponding highlighting color.
#[derive(Clone, Copy)]
pub struct ColorMap {
    pub keyword_color: ColorU,
    pub function_color: ColorU,
    pub string_color: ColorU,
    pub type_color: ColorU,
    pub number_color: ColorU,
    pub comment_color: ColorU,
    pub property_color: ColorU,
    pub tag_color: ColorU,
    pub variable_color: ColorU,
    pub parameter_color: ColorU,
    pub constant_color: ColorU,
    pub operator_color: ColorU,
    pub module_color: ColorU,
    pub attribute_color: ColorU,
    pub escape_color: ColorU,
    /// When set, variables, parameters, properties, functions and constants get a color derived
    /// from their name, so the same name has the same color everywhere in a file.
    pub name_colors: Option<NameColors>,
}

/// Saturation and lightness (0 to 100) of the colors derived from identifier names.
#[derive(Clone, Copy)]
pub struct NameColors {
    pub saturation: f32,
    pub lightness: f32,
}

/// How a capture is painted: one fixed color, or a color derived from the captured text.
#[derive(Clone, Copy)]
enum Paint {
    Fixed(ColorU),
    /// An identifier. Its syntax context may reclassify it as a function, type or constant;
    /// otherwise it gets `fallback`, or a color derived from its name when `by_name` is set.
    Identifier {
        by_name: Option<NameColors>,
        fallback: ColorU,
        kind: IdentifierKind,
        palette: RolePalette,
    },
}

#[derive(Clone, Copy)]
struct RolePalette {
    function: ColorU,
    type_: ColorU,
    constant: ColorU,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum IdentifierKind {
    /// Plain identifiers: callee, constructor, SCREAMING_CASE and PascalCase names are reclassified.
    Variable,
    /// Member names (`a.b`): only callee and SCREAMING_CASE are reclassified.
    Member,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Role {
    Function,
    Type,
    Constant,
}

impl Paint {
    fn color(self, node: Node, text: impl FnOnce() -> Vec<u8>) -> ColorU {
        match self {
            Paint::Fixed(color) => color,
            Paint::Identifier {
                by_name,
                fallback,
                kind,
                palette,
            } => {
                let text = text();
                let named = |base: ColorU| match by_name {
                    Some(colors) => color_for_name(&text, colors),
                    None => base,
                };
                match classify_identifier(node, &text, kind) {
                    Some(Role::Type) => palette.type_,
                    Some(Role::Function) => named(palette.function),
                    Some(Role::Constant) => named(palette.constant),
                    None => named(fallback),
                }
            }
        }
    }
}

/// Decide from the shape of the name and the syntax around it what an identifier really is.
fn classify_identifier(node: Node, text: &[u8], kind: IdentifierKind) -> Option<Role> {
    if is_callee(node) {
        // `Account()` builds an instance: VS Code paints the class, not a function.
        let builds_instance = kind == IdentifierKind::Variable && is_pascal_case(text);
        return Some(if builds_instance {
            Role::Type
        } else {
            Role::Function
        });
    }
    if kind == IdentifierKind::Variable && is_constructed_type(node) {
        return Some(Role::Type);
    }
    if is_screaming_case(text) {
        return Some(Role::Constant);
    }
    // PHP `$Foo` is a variable whatever its case.
    let is_php_variable = node.parent().is_some_and(|p| p.kind() == "variable_name");
    if kind == IdentifierKind::Variable && !is_php_variable && is_pascal_case(text) {
        return Some(Role::Type);
    }
    None
}

fn is_screaming_case(text: &[u8]) -> bool {
    text.len() > 1
        && text.iter().any(u8::is_ascii_uppercase)
        && text
            .iter()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || *b == b'_')
}

fn is_pascal_case(text: &[u8]) -> bool {
    text.first().is_some_and(u8::is_ascii_uppercase)
        && text.iter().any(u8::is_ascii_lowercase)
        && text.iter().all(|b| b.is_ascii_alphanumeric())
}

/// Field names grammars use for "the thing being called" in call-like nodes.
const CALLEE_FIELDS: [&str; 3] = ["function", "method", "name"];
/// Field names grammars use for "the member" in member-access nodes.
const MEMBER_FIELDS: [&str; 5] = ["property", "attribute", "field", "name", "member"];

fn is_call_kind(kind: &str) -> bool {
    kind.contains("call") || kind.contains("invocation")
}

fn is_member_kind(kind: &str) -> bool {
    kind.contains("member")
        || kind.contains("attribute")
        || kind.contains("field_expression")
        || kind.contains("selector")
        || kind.contains("scoped")
}

fn is_field(parent: Node, fields: &[&str], node: Node) -> bool {
    fields.iter().any(|field| {
        parent
            .child_by_field_name(field)
            .is_some_and(|child| child.id() == node.id())
    })
}

/// `foo` in `foo()`, `b` in `a.b()`, `b` in `A::b()`.
fn is_callee(node: Node) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    if is_call_kind(parent.kind()) && is_field(parent, &CALLEE_FIELDS, node) {
        return true;
    }
    if is_member_kind(parent.kind()) && is_field(parent, &MEMBER_FIELDS, node) {
        return parent.parent().is_some_and(|call| {
            is_call_kind(call.kind()) && is_field(call, &CALLEE_FIELDS, parent)
        });
    }
    false
}

/// `Foo` in `new Foo()`.
fn is_constructed_type(node: Node) -> bool {
    node.parent().is_some_and(|parent| {
        matches!(
            parent.kind(),
            "new_expression" | "object_creation_expression"
        ) && is_field(parent, &["constructor", "type", "name"], node)
    })
}

/// CRC-8 (polynomial 0x07), the hash ColorMate and Colorcoder use for identifier colors.
fn crc8(bytes: &[u8]) -> u8 {
    let mut crc = 0u8;
    for &byte in bytes {
        crc ^= byte;
        for _ in 0..8 {
            crc = if crc & 0x80 != 0 {
                (crc << 1) ^ 0x07
            } else {
                crc << 1
            };
        }
    }
    crc
}

/// Color for an identifier: hue from the hash of its name, fixed saturation and lightness.
fn color_for_name(name: &[u8], colors: NameColors) -> ColorU {
    let hue = f32::from(crc8(name)) * 360. / 256.;
    hsl_to_color(hue, colors.saturation / 100., colors.lightness / 100.)
}

fn hsl_to_color(hue: f32, saturation: f32, lightness: f32) -> ColorU {
    let chroma = (1. - (2. * lightness - 1.).abs()) * saturation;
    let sector = hue / 60.;
    let x = chroma * (1. - (sector % 2. - 1.).abs());
    let (r, g, b) = match sector as u32 {
        0 => (chroma, x, 0.),
        1 => (x, chroma, 0.),
        2 => (0., chroma, x),
        3 => (0., x, chroma),
        4 => (x, 0., chroma),
        _ => (chroma, 0., x),
    };
    let m = lightness - chroma / 2.;
    let channel = |value: f32| ((value + m) * 255.).round().clamp(0., 255.) as u8;
    ColorU::new(channel(r), channel(g), channel(b), 255)
}

/// Query for retrieving syntax highlighting information on the tokens.
pub struct HighlightQuery {
    highlight_map: Vec<Option<Paint>>,
}

pub struct InjectionHighlightQuery {
    pub language: Arc<languages::Language>,
    pub highlight_query: HighlightQuery,
}

impl HighlightQuery {
    pub fn new(query: &Query, color_map: ColorMap) -> Self {
        let highlight_map = query
            .capture_names()
            .iter()
            .map(|name| convert_capture_name_to_color(name, &color_map))
            .collect();

        Self { highlight_map }
    }

    /// Given the a character range, return its corresponding highlight colors.
    pub fn get_highlighted_chunks(
        &self,
        range: Range<CharOffset>,
        query: &Query,
        buffer: &Buffer,
        tree: &Tree,
    ) -> RangeMap<CharOffset, ColorU> {
        let mut range_map = RangeMap::new();

        let mut cursor = QueryCursor::new();
        let byte_start = range.start.to_buffer_byte_offset(buffer).as_usize();
        let byte_end = range.end.to_buffer_byte_offset(buffer).as_usize();
        cursor.set_byte_range(byte_start..byte_end);
        let mut captures = cursor.captures(query, tree.root_node(), TextBuffer(buffer));

        while let Some(matches) = captures.next() {
            for cap in matches.0.captures {
                let insertion_range = cap.node.byte_range();
                let paint = self
                    .highlight_map
                    .get(cap.index as usize)
                    .and_then(|inner| *inner);

                if let Some(paint) = paint {
                    let color = paint.color(cap.node, || {
                        collect_buffer_bytes(
                            buffer,
                            ByteOffset::from(insertion_range.start),
                            ByteOffset::from(insertion_range.end),
                        )
                    });
                    let char_start =
                        ByteOffset::from(insertion_range.start).to_buffer_char_offset(buffer);
                    let char_end =
                        ByteOffset::from(insertion_range.end).to_buffer_char_offset(buffer);
                    if char_start < char_end {
                        range_map.insert(char_start..char_end, color);
                    }
                }
            }
        }

        range_map
    }

    /// Character ranges drawn in the italic font, in buffer coordinates, sorted and merged:
    /// comments, JSX attribute names, `super`, and function parameters together with their uses
    /// in the function. This follows what VS Code themes such as One Dark Pro make italic.
    /// With `comments_only`, only comments are returned.
    pub fn italic_ranges(
        &self,
        query: &Query,
        buffer: &Buffer,
        tree: &Tree,
        comments_only: bool,
    ) -> Vec<Range<CharOffset>> {
        let mut byte_ranges: Vec<Range<usize>> = Vec::new();
        let mut cursor = QueryCursor::new();
        let mut captures = cursor.captures(query, tree.root_node(), TextBuffer(buffer));
        while let Some(matches) = captures.next() {
            for cap in matches.0.captures {
                let name = query.capture_names()[cap.index as usize];
                let is_comment = name.starts_with("comment");
                if is_comment
                    || (!comments_only && (name == "attribute" || cap.node.kind() == "super"))
                {
                    byte_ranges.push(cap.node.byte_range());
                }
            }
        }
        if !comments_only {
            collect_parameter_ranges(
                tree.root_node(),
                &|node| node_text(node, buffer),
                &mut byte_ranges,
            );
        }
        byte_ranges.sort_by_key(|range| (range.start, range.end));

        let mut ranges: Vec<Range<CharOffset>> = Vec::new();
        for range in byte_ranges {
            let start = ByteOffset::from(range.start).to_buffer_char_offset(buffer);
            let end = ByteOffset::from(range.end).to_buffer_char_offset(buffer);
            if start >= end {
                continue;
            }
            match ranges.last_mut() {
                Some(last) if last.end >= start => last.end = last.end.max(end),
                _ => ranges.push(start..end),
            }
        }
        ranges
    }

    /// Process language injections and return highlights for injected regions.
    /// This handles embedded languages like JavaScript/CSS in Vue files.
    pub fn get_injection_highlights(
        &self,
        range: Range<CharOffset>,
        injections_query: &Query,
        injection_highlight_queries: &HashMap<String, InjectionHighlightQuery>,
        buffer: &Buffer,
        tree: &Tree,
    ) -> RangeMap<CharOffset, ColorU> {
        let mut range_map = RangeMap::new();

        let mut cursor = QueryCursor::new();
        let byte_start = range.start.to_buffer_byte_offset(buffer).as_usize();
        let byte_end = range.end.to_buffer_byte_offset(buffer).as_usize();
        cursor.set_byte_range(byte_start..byte_end);

        let injection_content_idx = injections_query
            .capture_names()
            .iter()
            .position(|name| *name == "injection.content")
            .map(|idx| idx as u32);
        let injection_language_idx = injections_query
            .capture_names()
            .iter()
            .position(|name| *name == "injection.language")
            .map(|idx| idx as u32);

        let mut matches = cursor.matches(injections_query, tree.root_node(), TextBuffer(buffer));

        while let Some(query_match) = matches.next() {
            // 中文注释：优先读取 query 的 #set! 属性，这是注入语言的权威来源。
            // Source: arborium-highlight-2.18.0/src/tree_sitter.rs
            let mut lang_name = injections_query
                .property_settings(query_match.pattern_index)
                .iter()
                .find(|prop| prop.key.as_ref() == "injection.language")
                .and_then(|prop| prop.value.as_deref())
                .map(str::to_owned);
            let mut content_node: Option<Node> = None;

            for cap in query_match.captures {
                if Some(cap.index) == injection_content_idx {
                    content_node = Some(cap.node);
                } else if Some(cap.index) == injection_language_idx && lang_name.is_none() {
                    let bytes = collect_buffer_bytes(
                        buffer,
                        ByteOffset::from(cap.node.start_byte()),
                        ByteOffset::from(cap.node.end_byte()),
                    );
                    if let Ok(value) = std::str::from_utf8(&bytes) {
                        if !value.is_empty() {
                            lang_name = Some(value.to_string());
                        }
                    }
                }
            }

            if let (Some(node), Some(lang_name)) = (content_node, lang_name) {
                let normalized_lang = normalize_injection_language_name(&lang_name);

                if let Some(injection_query) = injection_highlight_queries.get(normalized_lang) {
                    let content_range = node.byte_range();
                    let local_start = byte_start.saturating_sub(content_range.start);
                    let local_end = byte_end
                        .min(content_range.end)
                        .saturating_sub(content_range.start);

                    if local_start < local_end {
                        let source = collect_buffer_bytes(
                            buffer,
                            ByteOffset::from(content_range.start),
                            ByteOffset::from(content_range.end),
                        );

                        // 中文注释：注入片段必须先按目标语言单独建树，再把高亮偏移回原文件。
                        let highlights = injection_query
                            .highlight_query
                            .get_highlighted_chunks_for_injection(
                                local_start..local_end,
                                &injection_query.language,
                                &source,
                                content_range.start,
                                buffer,
                            );

                        for (highlight_range, color) in highlights.iter() {
                            range_map.insert(highlight_range.clone(), *color);
                        }
                    }
                }
            }
        }

        range_map
    }

    fn get_highlighted_chunks_for_injection(
        &self,
        local_byte_range: Range<usize>,
        language: &languages::Language,
        source: &[u8],
        base_byte_offset: usize,
        buffer: &Buffer,
    ) -> RangeMap<CharOffset, ColorU> {
        INJECTION_PARSER.with(|parser| {
            let mut parser = parser.borrow_mut();
            parser
                .set_language(&language.grammar)
                .expect("注入语言语法应当兼容 parser");

            let Some(tree) = parser.parse(source, None) else {
                return RangeMap::new();
            };

            let mut range_map = RangeMap::new();
            let mut cursor = QueryCursor::new();
            cursor.set_byte_range(local_byte_range);
            let mut captures = cursor.captures(
                &language.highlight_query,
                tree.root_node(),
                TextSlice(source),
            );

            while let Some(matches) = captures.next() {
                for cap in matches.0.captures {
                    let insertion_range = cap.node.byte_range();
                    let paint = self
                        .highlight_map
                        .get(cap.index as usize)
                        .and_then(|inner| *inner);

                    if let Some(paint) = paint {
                        let color = paint.color(cap.node, || {
                            source
                                .get(insertion_range.clone())
                                .unwrap_or_default()
                                .to_vec()
                        });
                        let global_start =
                            injection_byte_to_buffer_byte(base_byte_offset, insertion_range.start);
                        let global_end =
                            injection_byte_to_buffer_byte(base_byte_offset, insertion_range.end);
                        let char_start =
                            ByteOffset::from(global_start).to_buffer_char_offset(buffer);
                        let char_end = ByteOffset::from(global_end).to_buffer_char_offset(buffer);
                        if char_start < char_end {
                            range_map.insert(char_start..char_end, color);
                        }
                    }
                }
            }

            range_map
        })
    }
}

fn injection_byte_to_buffer_byte(base_byte_offset: usize, local_byte_offset: usize) -> usize {
    // 中文注释：注入片段来自已解析的 Vue tree-sitter 节点，映射回 Buffer 时需要抵消
    // Buffer/TreeSitter 边界上的 1-byte 偏移，避免 token 首字符漏高亮。
    base_byte_offset + local_byte_offset.saturating_sub(1)
}

fn normalize_injection_language_name(name: &str) -> &str {
    match name {
        "js" => "javascript",
        "ts" => "typescript",
        "less" | "postcss" => "scss",
        other => other,
    }
}

/// Text of a tree-sitter byte range. The tree is 0-indexed and the buffer is 1-indexed,
/// so shift by one or the text comes out one byte early.
fn collect_buffer_bytes(buffer: &Buffer, start: ByteOffset, end: ByteOffset) -> Vec<u8> {
    let mut bytes = Vec::new();
    for chunk in buffer.bytes_in_range(start + ByteOffset::from(1), end + ByteOffset::from(1)) {
        bytes.extend_from_slice(chunk);
    }
    bytes
}

fn convert_capture_name_to_color(name: &str, color_map: &ColorMap) -> Option<Paint> {
    let fixed = |color| Some(Paint::Fixed(color));
    let palette = RolePalette {
        function: color_map.function_color,
        type_: color_map.type_color,
        constant: color_map.constant_color,
    };
    let identifier = |fallback, kind| {
        Some(Paint::Identifier {
            by_name: color_map.name_colors,
            fallback,
            kind,
            palette,
        })
    };
    let by_name = |fallback| identifier(fallback, IdentifierKind::Variable);
    let by_member_name = |fallback| identifier(fallback, IdentifierKind::Member);
    let mut parts = name.split('.');
    let head = parts.next();
    // Built-in names (`self`, `true`, `console`...) keep one color for all of them.
    let is_builtin = parts.any(|part| matches!(part, "builtin" | "special"));
    match head {
        Some("keyword") | Some("boolean") | Some("conditional") | Some("repeat")
        | Some("include") | Some("exception") => fixed(color_map.keyword_color),
        Some("function") | Some("method") if is_builtin => fixed(color_map.function_color),
        Some("function") | Some("method") => by_member_name(color_map.function_color),
        Some("string") => fixed(color_map.string_color),
        Some("type") | Some("class") | Some("interface") | Some("enum") | Some("struct") => {
            fixed(color_map.type_color)
        }
        Some("number") | Some("float") => fixed(color_map.number_color),
        Some("comment") => fixed(color_map.comment_color),
        Some("property") | Some("field") => by_member_name(color_map.property_color),
        Some("tag") => fixed(color_map.tag_color),
        Some("variable") if is_builtin => fixed(color_map.keyword_color),
        Some("variable") if name.contains("parameter") => by_member_name(color_map.parameter_color),
        Some("variable") if name.contains("member") => by_member_name(color_map.property_color),
        Some("variable") => by_name(color_map.variable_color),
        Some("parameter") => by_member_name(color_map.parameter_color),
        Some("constant") if is_builtin => fixed(color_map.keyword_color),
        Some("constant") => by_name(color_map.constant_color),
        Some("operator") => fixed(color_map.operator_color),
        Some("module") | Some("namespace") => fixed(color_map.module_color),
        Some("attribute") | Some("annotation") | Some("decorator") => {
            fixed(color_map.attribute_color)
        }
        Some("escape") => fixed(color_map.escape_color),
        _ => None,
    }
}

// The default tree-sitter implementation here is unsafe (since the cursor could query invalid ranges outside of content length).
// TODO(kevin): Once we migrate buffer to store ArrayStrings. We should implement the chunks API on buffer directly to avoid collecting
// into a String and then chunking them again for highlighting.
pub struct TextSlice<'a>(pub &'a [u8]);

impl TextSlice<'_> {
    fn get(&self, range: Range<usize>) -> Self {
        Self(self.0.get(range).unwrap_or_default())
    }
}

impl AsRef<[u8]> for TextSlice<'_> {
    fn as_ref(&self) -> &[u8] {
        self.0
    }
}

impl<'a> TextProvider<TextSlice<'a>> for TextSlice<'a> {
    type I = iter::Once<TextSlice<'a>>;

    fn text(&mut self, node: Node) -> Self::I {
        iter::once(self.get(node.byte_range()))
    }
}

/// Function-like nodes whose parameters are drawn in italic, in the JavaScript and TypeScript grammars.
const FUNCTION_KINDS: &[&str] = &[
    "function_declaration",
    "function_expression",
    "function",
    "generator_function",
    "generator_function_declaration",
    "arrow_function",
    "method_definition",
];

fn node_text(node: Node, buffer: &Buffer) -> String {
    let range = node.byte_range();
    let bytes = collect_buffer_bytes(
        buffer,
        ByteOffset::from(range.start),
        ByteOffset::from(range.end),
    );
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Names bound by a parameter pattern, including destructured ones such as `{ a, b: c }`.
fn collect_pattern_names(node: Node, text: &dyn Fn(Node) -> String, names: &mut Vec<String>) {
    match node.kind() {
        "identifier" | "shorthand_property_identifier_pattern" => {
            names.push(text(node));
        }
        "required_parameter" | "optional_parameter" => {
            if let Some(pattern) = node
                .child_by_field_name("pattern")
                .or_else(|| node.named_child(0))
            {
                collect_pattern_names(pattern, text, names);
            }
        }
        "assignment_pattern" | "object_assignment_pattern" => {
            if let Some(left) = node.child_by_field_name("left") {
                collect_pattern_names(left, text, names);
            }
        }
        "pair_pattern" => {
            if let Some(value) = node.child_by_field_name("value") {
                collect_pattern_names(value, text, names);
            }
        }
        "object_pattern" | "array_pattern" | "rest_pattern" => {
            let mut walker = node.walk();
            for child in node.named_children(&mut walker) {
                collect_pattern_names(child, text, names);
            }
        }
        _ => {}
    }
}

/// Adds the byte ranges of every function parameter and of its uses inside that function.
pub(crate) fn collect_parameter_ranges(
    root: Node,
    text: &dyn Fn(Node) -> String,
    out: &mut Vec<Range<usize>>,
) {
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        let mut walker = node.walk();
        stack.extend(node.named_children(&mut walker));
        if !FUNCTION_KINDS.contains(&node.kind()) {
            continue;
        }
        let mut names = Vec::new();
        if let Some(single) = node.child_by_field_name("parameter") {
            collect_pattern_names(single, text, &mut names);
        }
        if let Some(parameters) = node.child_by_field_name("parameters") {
            let mut walker = parameters.walk();
            for parameter in parameters.named_children(&mut walker) {
                collect_pattern_names(parameter, text, &mut names);
            }
        }
        if names.is_empty() {
            continue;
        }
        // Uses of the names anywhere in the function, parameters list included.
        let mut inner = vec![node];
        while let Some(current) = inner.pop() {
            if matches!(
                current.kind(),
                "identifier"
                    | "shorthand_property_identifier_pattern"
                    | "shorthand_property_identifier"
            ) && names.contains(&text(current))
            {
                out.push(current.byte_range());
            }
            let mut walker = current.walk();
            inner.extend(current.named_children(&mut walker));
        }
    }
}

pub struct TextBuffer<'a>(pub &'a Buffer);

impl<'a> TextProvider<&'a [u8]> for TextBuffer<'a> {
    type I = Bytes<'a>;

    fn text(&mut self, node: Node) -> Self::I {
        let range = node.range();
        self.0.bytes_in_range(
            ByteOffset::from(range.start_byte),
            ByteOffset::from(range.end_byte),
        )
    }
}

#[cfg(test)]
#[path = "highlight_query_tests.rs"]
mod tests;
