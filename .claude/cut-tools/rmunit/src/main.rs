use proc_macro2::TokenTree;
use quote::ToTokens;
use std::collections::BTreeMap;
use std::fs;
use syn::visit::Visit;

#[derive(Debug, Clone)]
struct Unit {
    start: usize, // 1-based line
    end: usize,
    scol: usize,
    ecol: usize,
    kind: &'static str,
    name: String,
}

fn extent<T: ToTokens>(n: &T) -> Option<(usize, usize, usize, usize)> {
    fn walk(ts: proc_macro2::TokenStream, acc: &mut Option<(usize, usize, usize, usize)>) {
        for t in ts {
            let (s, e) = (t.span().start(), t.span().end());
            let cur = acc.get_or_insert((s.line, s.column, e.line, e.column));
            if (s.line, s.column) < (cur.0, cur.1) {
                cur.0 = s.line;
                cur.1 = s.column;
            }
            if (e.line, e.column) > (cur.2, cur.3) {
                cur.2 = e.line;
                cur.3 = e.column;
            }
            if let TokenTree::Group(g) = &t {
                walk(g.stream(), acc);
            }
        }
    }
    let mut acc = None;
    walk(n.to_token_stream(), &mut acc);
    acc
}

struct V {
    units: Vec<Unit>,
}

impl V {
    fn add<T: ToTokens>(&mut self, n: &T, kind: &'static str) {
        if let Some((sl, sc, el, ec)) = extent(n) {
            self.units.push(Unit { start: sl, end: el, scol: sc, ecol: ec, kind, name: String::new() });
        }
    }
}

impl<'a> Visit<'a> for V {
    fn visit_stmt(&mut self, s: &'a syn::Stmt) {
        self.add(s, "stmt");
        syn::visit::visit_stmt(self, s);
    }
    fn visit_arm(&mut self, a: &'a syn::Arm) {
        self.add(a, "arm");
        syn::visit::visit_arm(self, a);
    }
    fn visit_field(&mut self, f: &'a syn::Field) {
        self.add(f, "field");
        syn::visit::visit_field(self, f);
    }
    fn visit_field_value(&mut self, f: &'a syn::FieldValue) {
        self.add(f, "fieldvalue");
        syn::visit::visit_field_value(self, f);
    }
    fn visit_field_pat(&mut self, f: &'a syn::FieldPat) {
        self.add(f, "fieldpat");
        syn::visit::visit_field_pat(self, f);
    }
    fn visit_variant(&mut self, v: &'a syn::Variant) {
        self.add(v, "variant");
        syn::visit::visit_variant(self, v);
    }
    fn visit_impl_item(&mut self, i: &'a syn::ImplItem) {
        self.add(i, "implitem");
        if let syn::ImplItem::Fn(f) = i { if let Some(u) = self.units.last_mut() { u.name = f.sig.ident.to_string(); } }
        syn::visit::visit_impl_item(self, i);
    }
    fn visit_trait_item(&mut self, i: &'a syn::TraitItem) {
        self.add(i, "traititem");
        syn::visit::visit_trait_item(self, i);
    }
    fn visit_item(&mut self, i: &'a syn::Item) {
        if !matches!(i, syn::Item::Use(_)) { self.add(i, "item"); }
        if let syn::Item::Fn(f) = i { if let Some(u) = self.units.last_mut() { u.name = f.sig.ident.to_string(); } }
        syn::visit::visit_item(self, i);
    }
    fn visit_fn_arg(&mut self, i: &'a syn::FnArg) {
        // function parameters: removing them needs call-site changes; skip as unit
        syn::visit::visit_fn_arg(self, i);
    }
}

fn main() {
    // args: FILE LINE [LINE...]   (one file per invocation)
    let args: Vec<String> = std::env::args().collect();
    let file = &args[1];
    let lines: Vec<usize> = args[2..].iter().filter_map(|a| a.parse().ok()).collect();
    let src = fs::read_to_string(file).unwrap();
    let ast = match syn::parse_file(&src) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("PARSE FAIL {file}: {e}");
            std::process::exit(2);
        }
    };
    let mut v = V { units: vec![] };
    v.visit_file(&ast);
    let src_lines: Vec<&str> = src.split('\n').collect();

    if let Ok(names) = std::env::var("DELFN") {
        let set: Vec<&str> = names.split(',').collect();
        let mut kill = vec![false; src_lines.len() + 2];
        for u in &v.units {
            if (u.kind == "implitem" || u.kind == "item") && set.contains(&u.name.as_str()) {
                eprintln!("delfn {} {}-{}", u.name, u.start, u.end);
                for i in u.start..=u.end { kill[i] = true; }
            }
        }
        let out: Vec<&str> = src_lines.iter().enumerate().filter(|(i, _)| !kill[i + 1]).map(|(_, l)| *l).collect();
        fs::write(file, out.join("\n")).unwrap();
        return;
    }
    if std::env::var("FNS").is_ok() {
        // list enclosing fn (implitem/item) per error line with count
        let mut agg: BTreeMap<(usize, usize), (usize, String)> = BTreeMap::new();
        for l in &lines {
            let best = v.units.iter().filter(|u| (u.kind == "implitem" || u.kind == "item") && u.start <= *l && *l <= u.end).min_by_key(|u| (u.end - u.start, u.start));
            if let Some(u) = best {
                let name = u.name.clone();
                let e = agg.entry((u.start, u.end)).or_insert((0, name));
                e.0 += 1;
            }
        }
        for ((st, en), (c, name)) in agg {
            println!("{st}-{en} len={} errs={c} | {name}", en - st + 1);
        }
        return;
    }
    let mut ranges: BTreeMap<usize, (usize, &'static str)> = BTreeMap::new();
    for l in lines {
        // smallest unit containing line l
        let best = v
            .units
            .iter()
            .filter(|u| u.start <= l && l <= u.end)
            .min_by_key(|u| (u.end - u.start, u.start));
        let Some(u) = best else {
            eprintln!("no unit for {file}:{l}");
            continue;
        };
        // STRICT: only units whose *header* contains the error line.
        let hdr_end = {
            // header = from start to first line containing '{' or '=>' or ';' (inclusive)
            let mut e = u.start;
            for k in u.start..=u.end {
                let t = src_lines[k - 1];
                if t.contains('{') || t.contains("=>") || t.contains(';') || t.trim_end().ends_with(',') { e = k; break; }
                e = k;
            }
            e
        };
        match u.kind {
            "arm" | "implitem" | "item" | "traititem" => {
                let short_arm = u.kind == "arm" && u.end - u.start < 8;
                if l > hdr_end && !short_arm {
                    eprintln!("BODY {file}:{}-{} ({}) for error line {l}", u.start, u.end, u.kind);
                    continue;
                }
            }
            "stmt" => {
                eprintln!("STMT {file}:{}-{} for error line {l}", u.start, u.end);
                continue;
            }
            _ => {}
        }
        let maxl: usize = std::env::var("MAXLINES").ok().and_then(|x| x.parse().ok()).unwrap_or(25);
        if u.end - u.start + 1 > maxl {
            eprintln!("BIG {file}:{}-{} ({}) for error line {l}", u.start, u.end, u.kind);
            continue;
        }
        let first = src_lines[u.start - 1];
        let last = src_lines[u.end - 1];
        let pre_ok = first.chars().take(u.scol).all(|c| c.is_whitespace());
        let post: String = last.chars().skip(u.ecol).collect();
        let post_ok = post.trim().is_empty() || post.trim() == "," || post.trim().starts_with("//");
        if !(pre_ok && post_ok) {
            eprintln!("SKIP (shared line) {file}:{l} kind={} {}-{}", u.kind, u.start, u.end);
            continue;
        }
        eprintln!("rm {file}:{}-{} ({}) for error line {l}", u.start, u.end, u.kind);
        ranges.insert(u.start, (u.end, u.kind));
    }
    // merge: drop ranges contained in others
    let mut kill = vec![false; src_lines.len() + 2];
    for (s, (e, _)) in &ranges {
        for i in *s..=*e {
            kill[i] = true;
        }
    }
    let out: Vec<&str> = src_lines
        .iter()
        .enumerate()
        .filter(|(i, _)| !kill[i + 1])
        .map(|(_, l)| *l)
        .collect();
    fs::write(file, out.join("\n")).unwrap();
}
