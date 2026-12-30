//! Static Rust syntax only. Never execute build scripts or expand macros.
use crate::architecture::ScriptFacts;
use std::collections::{BTreeMap, BTreeSet};
use syn::{
    visit::{self, Visit},
    Expr, FnArg, Item, Pat, Type, UseTree,
};

fn uses(tree: &UseTree, prefix: &str, links: &mut BTreeSet<String>) {
    match tree {
        UseTree::Path(p) => uses(&p.tree, &format!("{prefix}{}::", p.ident), links),
        UseTree::Group(g) => {
            for item in &g.items {
                uses(item, prefix, links)
            }
        }
        _ => {
            let name = match tree {
                UseTree::Name(n) => n.ident.to_string(),
                UseTree::Rename(n) => n.ident.to_string(),
                _ => "*".into(),
            };
            if matches!(prefix.split("::").next(), Some("crate" | "self" | "super")) {
                links.insert(format!("use:{prefix}{name}"));
            }
        }
    }
}

pub fn facts(text: &str, len: u64, mtime: Option<u128>) -> ScriptFacts {
    let mut links = BTreeSet::new();
    match syn::parse_file(text) {
        Ok(file) => {
            for item in file.items {
                match item {
                    Item::Mod(m)
                        if m.content.is_none()
                            && !m.attrs.iter().any(|a| a.path().is_ident("path")) =>
                    {
                        links.insert(format!("mod:{}", m.ident));
                    }
                    Item::Use(u) => uses(&u.tree, "", &mut links),
                    _ => {}
                }
            }
        }
        Err(e) => {
            links.insert(format!("parse:{}", e.span().start().line));
        }
    }
    ScriptFacts {
        lines: text.lines().count() as u64,
        imports: links.into_iter().collect(),
        namespaces: vec![],
        funcs: vec![],
        roles: BTreeMap::new(),
        len,
        mtime,
    }
}

// Resolve conventional src/main.rs, src/lib.rs, foo.rs and foo/mod.rs layouts.
// A use path may end in an item. Match its longest local module prefix.
pub fn resolve<'a>(
    file: &str,
    link: &str,
    files: &'a BTreeMap<String, ScriptFacts>,
) -> Option<&'a str> {
    let (kind, raw) = link.split_once(':')?;
    let mut parts: Vec<_> = file.split('/').collect();
    let base = parts.pop()?;
    let boundary = parts.iter().rposition(|p| *p == "src").map_or(0, |i| i + 1);
    if !matches!(base, "main.rs" | "lib.rs" | "mod.rs" | "build.rs") {
        parts.push(base.strip_suffix(".rs")?);
    }
    let mut names = raw.split("::").peekable();
    if kind == "use" {
        match *names.peek()? {
            "crate" => {
                parts.truncate(boundary);
                names.next();
            }
            "self" => {
                names.next();
            }
            _ => {
                while names.peek() == Some(&"super") {
                    if parts.len() <= boundary {
                        return None;
                    }
                    parts.pop();
                    names.next();
                }
            }
        }
    } else if kind != "mod" {
        return None;
    }
    let minimum = parts.len().max(boundary + 1);
    parts.extend(names.take_while(|s| !matches!(*s, "*" | "self")));
    while parts.len() >= minimum {
        let stem = parts.join("/");
        for path in [format!("{stem}.rs"), format!("{stem}/mod.rs")] {
            if let Some((key, _)) = files.get_key_value(&path) {
                return (key != file).then_some(key.as_str());
            }
        }
        parts.pop();
    }
    None
}

fn is_cfg_test(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("cfg")
            && attr
                .parse_args::<syn::Ident>()
                .is_ok_and(|ident| ident == "test")
    })
}

fn is_test_fn(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path()
            .segments
            .last()
            .is_some_and(|seg| seg.ident == "test")
    })
}

#[derive(Default)]
struct BevyChecks {
    query: BTreeSet<String>,
    asset_servers: BTreeSet<String>,
    issues: Vec<(&'static str, usize)>,
}

fn is_asset_server_res(t: &syn::TypePath) -> bool {
    let Some(last) = t.path.segments.last() else {
        return false;
    };
    if last.ident != "Res" {
        return false;
    }
    let syn::PathArguments::AngleBracketed(args) = &last.arguments else {
        return false;
    };
    args.args.iter().any(|arg| {
        matches!(
            arg,
            syn::GenericArgument::Type(Type::Path(inner))
                if inner.path.segments.last().is_some_and(|s| s.ident == "AssetServer")
        )
    })
}

impl<'ast> Visit<'ast> for BevyChecks {
    fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
        if is_cfg_test(&m.attrs) {
            return;
        }
        visit::visit_item_mod(self, m);
    }
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        if is_test_fn(&f.attrs) || is_cfg_test(&f.attrs) {
            return;
        }
        let prev_query = std::mem::take(&mut self.query);
        let prev_assets = std::mem::take(&mut self.asset_servers);
        for input in &f.sig.inputs {
            let FnArg::Typed(arg) = input else { continue };
            let (Pat::Ident(p), Type::Path(t)) = (&*arg.pat, &*arg.ty) else {
                continue;
            };
            if t.path.segments.last().is_some_and(|s| s.ident == "Query") {
                self.query.insert(p.ident.to_string());
            } else if is_asset_server_res(t) {
                self.asset_servers.insert(p.ident.to_string());
            }
        }
        visit::visit_item_fn(self, f);
        self.query = prev_query;
        self.asset_servers = prev_assets;
    }
    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        if call.method == "unwrap" {
            if let Expr::MethodCall(inner) = &*call.receiver {
                if matches!(
                    inner.method.to_string().as_str(),
                    "single" | "single_mut" | "get_single" | "get_single_mut"
                ) {
                    if let Expr::Path(q) = &*inner.receiver {
                        if q.path
                            .get_ident()
                            .is_some_and(|id| self.query.contains(&id.to_string()))
                        {
                            self.issues
                                .push(("bevy-hot-unwrap", call.method.span().start().line));
                        }
                    }
                }
            }
        } else if !self.query.is_empty() && call.method == "load" {
            if let Expr::Path(srv) = &*call.receiver {
                if srv
                    .path
                    .get_ident()
                    .is_some_and(|id| self.asset_servers.contains(&id.to_string()))
                {
                    self.issues
                        .push(("bevy-hot-loop-load", call.method.span().start().line));
                }
            }
        }
        visit::visit_expr_method_call(self, call);
    }
    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        if !self.query.is_empty() && m.path.is_ident("println") {
            self.issues
                .push(("hot-loop-log", m.path.segments[0].ident.span().start().line));
        }
    }
}

pub fn checks(text: &str) -> Result<Vec<(&'static str, usize)>, usize> {
    let file = syn::parse_file(text).map_err(|e| e.span().start().line)?;
    let mut checks = BevyChecks::default();
    if file.items.iter().any(|item| {
        matches!(
            item,
            Item::Use(u) if matches!(&u.tree, UseTree::Path(p) if p.ident == "bevy" || p.ident == "bevy_ecs")
        )
    }) {
        checks.visit_file(&file);
    }
    Ok(checks.issues)
}
