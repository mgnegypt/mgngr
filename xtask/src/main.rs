//! Code generation: `cargo xtask gen` regenerates TL types from
//! `schema/api.tl` and `schema/mtproto.tl` into
//! `crates/mgngr-tl/src/generated/`, and records CRC32 exceptions
//! in `schema/crc-exceptions.txt`.
#![forbid(unsafe_code)]
#![allow(clippy::expect_used, clippy::too_many_lines)]

use mgngr_tl_parser::{Combinator, Param, TypeExpr, parse_schema};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

/// Fields sharing one flag bit in a combinator.
struct Group {
    flags: String,
    bit: u32,
    members: Vec<usize>,
    type_name: String,
    field_name: String,
}

#[derive(Clone)]
struct Item {
    combinator: Combinator,
    mtproto: bool,
}

fn pascal(name: &str) -> String {
    let mut out = String::new();
    for part in name.split('_') {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    if out.is_empty() {
        out.push_str("Empty");
    }
    out
}

fn snake(name: &str) -> String {
    let mut out = String::new();
    for (i, ch) in name.chars().enumerate() {
        if ch.is_ascii_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.extend(ch.to_lowercase());
        } else {
            out.push(ch);
        }
    }
    match out.as_str() {
        "type" | "ref" | "box" | "move" | "loop" | "match" | "where" | "async" | "await"
        | "dyn" | "impl" | "trait" | "struct" | "enum" | "fn" | "let" | "mut" | "pub" | "crate"
        | "self" | "super" | "in" | "for" | "if" | "else" | "return" | "static" | "const"
        | "use" | "mod" | "true" | "false" | "final" | "abstract" | "become" | "do" | "macro"
        | "override" | "priv" | "typeof" | "unsized" | "virtual" | "yield" | "try" | "gen"
        | "union" | "while" | "break" | "continue" | "extern" | "unsafe" | "as" => {
            format!("{out}_")
        }
        _ => out,
    }
}

fn split_ns(name: &str) -> (Option<&str>, &str) {
    match name.split_once('.') {
        Some((ns, rest)) => (Some(ns), rest),
        None => (None, name),
    }
}

/// Module path for a combinator struct, relative to `generated`.
fn struct_path(item: &Item) -> String {
    let (ns, base) = split_ns(&item.combinator.name);
    let kind = if item.combinator.is_function {
        "functions"
    } else {
        "types"
    };
    let mut name = pascal(base);
    if !item.combinator.is_function {
        name.push_str("Constructor");
    }
    if item.mtproto {
        format!("{kind}::mtproto::{name}")
    } else if let Some(ns) = ns {
        format!("{kind}::{ns}::{name}")
    } else {
        format!("{kind}::{name}")
    }
}

/// Module path for a result-type enum, relative to `generated`.
fn enum_path(result: &str, mtproto: bool) -> String {
    let (ns, base) = split_ns(result);
    let name = pascal(base);
    if mtproto {
        format!("types::mtproto::{name}")
    } else if let Some(ns) = ns {
        format!("types::{ns}::{name}")
    } else {
        format!("types::{name}")
    }
}

struct Gen<'a> {
    items: &'a [Item],
    /// Result type name -> constructor items (api only, then mtproto).
    enums: BTreeMap<(bool, String), Vec<usize>>,
    /// Constructor name -> item index, for bare references.
    by_name: BTreeMap<(bool, String), usize>,
}

impl Gen<'_> {
    fn rust_type(&self, ty: &TypeExpr, mtproto: bool) -> String {
        match ty {
            TypeExpr::Named(name) => match name.as_str() {
                "int" => "i32".to_owned(),
                "long" => "i64".to_owned(),
                "double" => "f64".to_owned(),
                "string" => "crate::ByteString".to_owned(),
                "bytes" => "crate::Bytes".to_owned(),
                "int128" => "[u8; 16]".to_owned(),
                "int256" => "[u8; 32]".to_owned(),
                "true" => "bool".to_owned(),
                "Object" | "X" => "crate::RawObject".to_owned(),
                _ => {
                    if name.chars().next().is_some_and(char::is_uppercase)
                        || split_ns(name)
                            .1
                            .chars()
                            .next()
                            .is_some_and(char::is_uppercase)
                    {
                        format!("crate::generated::{}", enum_path(name, mtproto))
                    } else if let Some(idx) = self
                        .by_name
                        .get(&(mtproto, name.clone()))
                        .or_else(|| self.by_name.get(&(false, name.clone())))
                    {
                        format!("crate::generated::{}", struct_path(&self.items[*idx]))
                    } else {
                        "crate::RawObject".to_owned()
                    }
                }
            },
            TypeExpr::Generic(head, args) => {
                if let TypeExpr::Named(name) = &**head
                    && (name == "Vector" || name == "vector")
                    && args.len() == 1
                {
                    return format!("Vec<{}>", self.rust_type(&args[0], mtproto));
                }
                // Other generics do not occur in the official schema;
                // preserve raw bytes rather than inventing a type.
                "crate::RawObject".to_owned()
            }
            TypeExpr::Bare(inner) => self.rust_type(inner, mtproto),
            TypeExpr::Bang(_) => "crate::RawObject".to_owned(),
            TypeExpr::Conditional { inner, .. } => {
                format!("Option<{}>", self.rust_type(inner, mtproto))
            }
            TypeExpr::Hash => "u32".to_owned(),
            TypeExpr::Question | TypeExpr::Bracket(_) | TypeExpr::Repeat(_, _) => {
                "crate::RawObject".to_owned()
            }
        }
    }

    fn is_bare_vec(ty: &TypeExpr) -> Option<&TypeExpr> {
        if let TypeExpr::Generic(head, args) = ty
            && let TypeExpr::Named(name) = &**head
            && name == "vector"
            && args.len() == 1
        {
            return Some(&args[0]);
        }
        None
    }

    fn write_value(out: &mut String, expr: &str, ty: &TypeExpr) {
        match ty {
            TypeExpr::Bare(_) => {
                let _ = writeln!(out, "        {expr}.serialize_bare(out);");
            }
            _ if Self::is_bare_vec(ty).is_some() => {
                let reference = if expr == "v" {
                    expr.to_owned()
                } else {
                    format!("&{expr}")
                };
                let _ = writeln!(out, "        crate::serialize_bare_vec({reference}, out);");
            }
            _ => {
                let _ = writeln!(out, "        {expr}.serialize(out);");
            }
        }
    }

    fn read_value(&self, ty: &TypeExpr, mtproto: bool) -> String {
        let rust = self.rust_type(ty, mtproto);
        match ty {
            TypeExpr::Bare(_) => format!("<{rust}>::deserialize_bare(input, depth)?"),
            _ if Self::is_bare_vec(ty).is_some() => {
                "crate::deserialize_bare_vec(input, depth)?".to_string()
            }
            _ => format!("<{rust}>::deserialize_depth(input, depth)?"),
        }
    }

    fn is_true(ty: &TypeExpr) -> bool {
        matches!(ty, TypeExpr::Conditional { inner, .. }
            if **inner == TypeExpr::Named("true".to_owned()))
    }

    fn is_sensitive(name: &str, ty: &TypeExpr) -> bool {
        let lower = name.to_ascii_lowercase();
        if [
            "password", "token", "secret", "auth_key", "api_hash", "code", "hash", "session", "key",
        ]
        .iter()
        .any(|word| lower.contains(word))
        {
            return true;
        }
        match ty {
            TypeExpr::Named(n) => matches!(n.as_str(), "bytes" | "int128" | "int256"),
            TypeExpr::Generic(_, args) => args.iter().any(|a| Self::is_sensitive("", a)),
            TypeExpr::Bare(inner)
            | TypeExpr::Bracket(inner)
            | TypeExpr::Conditional { inner, .. }
            | TypeExpr::Repeat(_, inner) => Self::is_sensitive("", inner),
            _ => false,
        }
    }

    fn debug_field(out: &mut String, fname: &str, sensitive: bool) {
        if sensitive {
            let _ = writeln!(
                out,
                "            .field(\"{fname}\", &format_args!(\"<redacted>\"))"
            );
        } else {
            let _ = writeln!(out, "            .field(\"{fname}\", &self.{fname})");
        }
    }

    fn gen_struct(&self, item: &Item, out: &mut String) {
        let c = &item.combinator;
        let mut name = pascal(split_ns(&c.name).1);
        if !c.is_function {
            name.push_str("Constructor");
        }
        let id = c.id.unwrap_or(0);
        let fields: Vec<&Param> = c.params.iter().filter(|p| !p.is_template).collect();
        let fname_of = |i: usize, p: &Param| {
            p.name
                .as_deref()
                .map_or_else(|| format!("field_{i}"), snake)
        };

        // Wrapper validation: `query:!X` last, result `X` (contract fix 4).
        let bang: Vec<usize> = fields
            .iter()
            .enumerate()
            .filter(|(_, p)| matches!(p.ty, TypeExpr::Bang(_)))
            .map(|(i, _)| i)
            .collect();
        let wrapper = if bang.is_empty() {
            false
        } else {
            let ok = c.is_function
                && bang.len() == 1
                && bang[0] == fields.len() - 1
                && fields[bang[0]].name.as_deref() == Some("query")
                && matches!(&fields[bang[0]].ty, TypeExpr::Bang(var)
                    if c.result == TypeExpr::Named(var.clone()));
            assert!(
                ok,
                "generation error: {} has !X outside a wrapper query field",
                c.name
            );
            true
        };

        // Flags words are only fields declared with type `#`; a field
        // named flags with another type is an ordinary field, and a
        // conditional on an undeclared word is a generation error.
        let hash_words: BTreeSet<&str> = fields
            .iter()
            .filter(|p| p.ty == TypeExpr::Hash)
            .filter_map(|p| p.name.as_deref())
            .collect();
        for (i, p) in fields.iter().enumerate() {
            if let TypeExpr::Conditional { flags, bit, .. } = &p.ty {
                assert!(
                    hash_words.contains(flags.as_str()) && *bit < 32,
                    "generation error: {} field {} conditional on undeclared flags word {flags} bit {bit}",
                    c.name,
                    fname_of(i, p)
                );
            }
        }

        // Shared flag bits become one Option<Group> (contract fix 1).
        let mut group_map: BTreeMap<(String, u32), Vec<usize>> = BTreeMap::new();
        for (i, p) in fields.iter().enumerate() {
            if let TypeExpr::Conditional { flags, bit, .. } = &p.ty {
                group_map.entry((flags.clone(), *bit)).or_default().push(i);
            }
        }
        let mut groups: Vec<Group> = Vec::new();
        let mut group_of: BTreeMap<usize, usize> = BTreeMap::new();
        for ((flags, bit), members) in group_map {
            if members.len() < 2 {
                continue;
            }
            let field_name = members
                .iter()
                .find(|&&i| Self::is_true(&fields[i].ty))
                .map_or_else(
                    || format!("{}_bit{bit}", snake(&flags)),
                    |&i| fname_of(i, fields[i]),
                );
            let gi = groups.len();
            for &i in &members {
                group_of.insert(i, gi);
            }
            groups.push(Group {
                type_name: format!("{name}{}{bit}", pascal(&flags)),
                flags,
                bit,
                members,
                field_name,
            });
        }

        // Group structs first.
        for group in &groups {
            let _ = writeln!(
                out,
                "/// Fields sharing bit {} of `{}` in `{}`; presence of the group is the bit.",
                group.bit, group.flags, c.name
            );
            let _ = writeln!(out, "#[derive(Clone, PartialEq)]");
            let _ = writeln!(out, "pub struct {} {{", group.type_name);
            for &i in &group.members {
                let p = fields[i];
                if Self::is_true(&p.ty) {
                    continue;
                }
                let TypeExpr::Conditional { inner, .. } = &p.ty else {
                    unreachable!()
                };
                let _ = writeln!(out, "    /// Field `{}`.", p.name.as_deref().unwrap_or(""));
                let _ = writeln!(
                    out,
                    "    pub {}: {},",
                    fname_of(i, p),
                    self.rust_type(inner, item.mtproto)
                );
            }
            let _ = writeln!(out, "}}");
            let _ = writeln!(out, "impl std::fmt::Debug for {} {{", group.type_name);
            let _ = writeln!(
                out,
                "    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {{"
            );
            let _ = writeln!(out, "        f.debug_struct(\"{}\")", group.type_name);
            for &i in &group.members {
                let p = fields[i];
                if Self::is_true(&p.ty) {
                    continue;
                }
                Self::debug_field(
                    out,
                    &fname_of(i, p),
                    Self::is_sensitive(p.name.as_deref().unwrap_or(""), &p.ty),
                );
            }
            let _ = writeln!(out, "            .finish()");
            let _ = writeln!(out, "    }}");
            let _ = writeln!(out, "}}");
        }

        let generic = if wrapper { "<X>" } else { "" };
        let _ = writeln!(out, "/// `{}` combinator.", c.name);
        let _ = writeln!(out, "#[derive(Clone, PartialEq)]");
        let _ = writeln!(out, "pub struct {name}{generic} {{");
        for (i, p) in fields.iter().enumerate() {
            if p.ty == TypeExpr::Hash {
                continue;
            }
            if let Some(&gi) = group_of.get(&i) {
                if groups[gi].members[0] == i {
                    let _ = writeln!(
                        out,
                        "    /// Shared-bit group for bit {} of `{}`.",
                        groups[gi].bit, groups[gi].flags
                    );
                    let _ = writeln!(
                        out,
                        "    pub {}: Option<{}>,",
                        groups[gi].field_name, groups[gi].type_name
                    );
                }
                continue;
            }
            let fty = match &p.ty {
                TypeExpr::Bang(_) => "X".to_owned(),
                TypeExpr::Conditional { inner, .. }
                    if **inner == TypeExpr::Named("true".to_owned()) =>
                {
                    "bool".to_owned()
                }
                ty => self.rust_type(ty, item.mtproto),
            };
            let _ = writeln!(out, "    /// Field `{}`.", p.name.as_deref().unwrap_or(""));
            let _ = writeln!(out, "    pub {}: {fty},", fname_of(i, p));
        }
        let _ = writeln!(out, "}}");
        // Manual Debug with redaction (contract fix 2).
        if wrapper {
            let _ = writeln!(
                out,
                "impl<X: std::fmt::Debug> std::fmt::Debug for {name}<X> {{"
            );
        } else {
            let _ = writeln!(out, "impl std::fmt::Debug for {name} {{");
        }
        let _ = writeln!(
            out,
            "    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {{"
        );
        let _ = writeln!(out, "        f.debug_struct(\"{name}\")");
        for (i, p) in fields.iter().enumerate() {
            if p.ty == TypeExpr::Hash {
                continue;
            }
            if let Some(&gi) = group_of.get(&i) {
                if groups[gi].members[0] == i {
                    Self::debug_field(out, &groups[gi].field_name, false);
                }
                continue;
            }
            Self::debug_field(
                out,
                &fname_of(i, p),
                Self::is_sensitive(p.name.as_deref().unwrap_or(""), &p.ty),
            );
        }
        let _ = writeln!(out, "            .finish()");
        let _ = writeln!(out, "    }}");
        let _ = writeln!(out, "}}");
        let _ = writeln!(out, "impl{generic} {name}{generic} {{");
        let _ = writeln!(out, "    /// Combinator number.");
        let _ = writeln!(out, "    pub const ID: u32 = {id:#010x};");
        let _ = writeln!(out, "}}");

        // Serialize
        if wrapper {
            let _ = writeln!(
                out,
                "impl<X: crate::Function> crate::Serialize for {name}<X> {{"
            );
        } else {
            let _ = writeln!(out, "impl crate::Serialize for {name} {{");
        }
        let _ = writeln!(out, "    fn serialize(&self, out: &mut crate::BytesMut) {{");
        let _ = writeln!(
            out,
            "        out.extend_from_slice(&Self::ID.to_le_bytes());"
        );
        let _ = writeln!(out, "        self.serialize_bare(out);");
        let _ = writeln!(out, "    }}");
        let _ = writeln!(
            out,
            "    fn serialize_bare(&self, out: &mut crate::BytesMut) {{"
        );
        for (i, p) in fields.iter().enumerate() {
            let fname = fname_of(i, p);
            match &p.ty {
                TypeExpr::Hash => {
                    // Flags word computed from Option/bool/group
                    // presence only; never exposed, unknown bits are
                    // not preserved (contract fix for flags words).
                    let mut sets = String::new();
                    for (j, q) in fields.iter().enumerate() {
                        if let TypeExpr::Conditional { flags, bit, .. } = &q.ty
                            && Some(flags.as_str()) == p.name.as_deref()
                        {
                            if let Some(&gi) = group_of.get(&j) {
                                if groups[gi].members[0] == j {
                                    let _ = write!(
                                        sets,
                                        " | if self.{}.is_some() {{ 1u32 << {bit} }} else {{ 0 }}",
                                        groups[gi].field_name
                                    );
                                }
                            } else if Self::is_true(&q.ty) {
                                let _ = write!(
                                    sets,
                                    " | if self.{} {{ 1u32 << {bit} }} else {{ 0 }}",
                                    fname_of(j, q)
                                );
                            } else {
                                let _ = write!(
                                    sets,
                                    " | if self.{}.is_some() {{ 1u32 << {bit} }} else {{ 0 }}",
                                    fname_of(j, q)
                                );
                            }
                        }
                    }
                    if sets.is_empty() {
                        "0".clone_into(&mut sets);
                    } else {
                        sets = sets.trim_start_matches(" | ").to_owned();
                    }
                    let _ = writeln!(out, "        let {fname}_out: u32 = {sets};");
                    let _ = writeln!(
                        out,
                        "        out.extend_from_slice(&{fname}_out.to_le_bytes());"
                    );
                }
                TypeExpr::Conditional { inner, .. } => {
                    if Self::is_true(&p.ty) {
                        // Value is the flag bit itself; nothing on the wire.
                    } else if let Some(&gi) = group_of.get(&i) {
                        let _ = writeln!(
                            out,
                            "        if let Some(g) = &self.{} {{",
                            groups[gi].field_name
                        );
                        let mut inner_out = String::new();
                        Self::write_value(&mut inner_out, &format!("g.{fname}"), inner);
                        out.push_str(&inner_out.replace("        ", "            "));
                        let _ = writeln!(out, "        }}");
                    } else {
                        let _ = writeln!(out, "        if let Some(v) = &self.{fname} {{");
                        let mut inner_out = String::new();
                        Self::write_value(&mut inner_out, "v", inner);
                        out.push_str(&inner_out.replace("        ", "            "));
                        let _ = writeln!(out, "        }}");
                    }
                }
                TypeExpr::Bang(_) => {
                    let _ = writeln!(out, "        self.{fname}.serialize(out);");
                }
                ty => {
                    if c.name == "message" && fname == "bytes" {
                        let _ = writeln!(
                            out,
                            "        out.extend_from_slice(&i32::try_from(self.body.bytes.len()).unwrap_or(i32::MAX).to_le_bytes());"
                        );
                    } else {
                        Self::write_value(out, &format!("self.{fname}"), ty);
                    }
                }
            }
        }
        let _ = writeln!(out, "    }}");
        let _ = writeln!(out, "}}");

        // Deserialize
        if wrapper {
            let _ = writeln!(
                out,
                "impl<X: crate::Function + crate::Deserialize> crate::Deserialize for {name}<X> {{"
            );
        } else {
            let _ = writeln!(out, "impl crate::Deserialize for {name} {{");
        }
        let _ = writeln!(
            out,
            "    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {{"
        );
        let _ = writeln!(out, "        let id = crate::read_id(input)?;");
        let _ = writeln!(out, "        if id != Self::ID {{");
        let _ = writeln!(
            out,
            "            return Err(crate::Error::UnknownConstructor(id));"
        );
        let _ = writeln!(out, "        }}");
        let _ = writeln!(out, "        Self::deserialize_bare(input, depth)");
        let _ = writeln!(out, "    }}");
        let _ = writeln!(
            out,
            "    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {{"
        );
        let _ = writeln!(out, "        let depth = crate::check_depth(depth)?;");
        for (i, p) in fields.iter().enumerate() {
            let fname = fname_of(i, p);
            match &p.ty {
                TypeExpr::Hash => {
                    let mut known = 0u32;
                    for q in &fields {
                        if let TypeExpr::Conditional { flags, bit, .. } = &q.ty
                            && Some(flags.as_str()) == p.name.as_deref()
                        {
                            known |= 1u32 << bit;
                        }
                    }
                    let _ = writeln!(
                        out,
                        "        let {fname} = u32::deserialize_depth(input, depth)?;"
                    );
                    let _ = writeln!(
                        out,
                        "        if {fname} & !{known:#010x} != 0 {{ return Err(crate::Error::UnknownFlagBits({fname} & !{known:#010x})); }}"
                    );
                }
                TypeExpr::Conditional { flags, bit, inner } => {
                    let flags_name = snake(flags);
                    if Self::is_true(&p.ty) {
                        if group_of.contains_key(&i) {
                            // Group presence carries the true value.
                        } else {
                            let _ = writeln!(
                                out,
                                "        let {fname} = {flags_name} & (1u32 << {bit}) != 0;"
                            );
                        }
                    } else {
                        let read = self.read_value(inner, item.mtproto);
                        let _ = writeln!(
                            out,
                            "        let {fname} = if {flags_name} & (1u32 << {bit}) != 0 {{ Some({read}) }} else {{ None }};"
                        );
                    }
                }
                TypeExpr::Bang(_) => {
                    let _ = writeln!(
                        out,
                        "        let {fname} = <X>::deserialize_depth(input, depth)?;"
                    );
                }
                ty => {
                    if c.name == "message" && fname == "body" {
                        let _ = writeln!(
                            out,
                            "        let body_len = usize::try_from(bytes).map_err(|_| crate::Error::InvalidLength)?;"
                        );
                        let _ = writeln!(
                            out,
                            "        if body_len < 4 || body_len > crate::MAX_FIELD_LEN {{ return Err(crate::Error::InvalidLength); }}"
                        );
                        let _ = writeln!(
                            out,
                            "        let body = crate::RawObject {{ bytes: crate::Bytes::copy_from_slice(crate::take(input, body_len)?) }};"
                        );
                    } else {
                        let read = self.read_value(ty, item.mtproto);
                        let _ = writeln!(out, "        let {fname} = {read};");
                    }
                }
            }
        }
        let mut names: Vec<String> = Vec::new();
        for (i, p) in fields.iter().enumerate() {
            if p.ty == TypeExpr::Hash {
                continue;
            }
            if let Some(&gi) = group_of.get(&i) {
                if groups[gi].members[0] != i {
                    continue;
                }
                let group = &groups[gi];
                let value_members: Vec<usize> = group
                    .members
                    .iter()
                    .copied()
                    .filter(|&j| !Self::is_true(&fields[j].ty))
                    .collect();
                let expr = if value_members.is_empty() {
                    format!(
                        "if {} & (1u32 << {}) != 0 {{ Some({} {{}}) }} else {{ None }}",
                        snake(&group.flags),
                        group.bit,
                        group.type_name
                    )
                } else if value_members.len() == 1 {
                    let j = value_members[0];
                    let mname = fname_of(j, fields[j]);
                    format!("{mname}.map(|{mname}| {} {{ {mname} }})", group.type_name)
                } else {
                    let locals: Vec<String> = value_members
                        .iter()
                        .map(|&j| fname_of(j, fields[j]))
                        .collect();
                    format!(
                        "match ({}) {{ ({}) => Some({} {{ {} }}), _ => None }}",
                        locals.join(", "),
                        locals
                            .iter()
                            .map(|n| format!("Some({n})"))
                            .collect::<Vec<_>>()
                            .join(", "),
                        group.type_name,
                        locals.join(", ")
                    )
                };
                names.push(format!("{}: {expr}", group.field_name));
                continue;
            }
            names.push(fname_of(i, p));
        }
        let _ = writeln!(out, "        Ok(Self {{ {} }})", names.join(", "));
        let _ = writeln!(out, "    }}");
        let _ = writeln!(out, "}}");

        if c.is_function {
            if wrapper {
                let _ = writeln!(
                    out,
                    "impl<X: crate::Function> crate::Function for {name}<X> {{"
                );
                let _ = writeln!(out, "    type Response = <X as crate::Function>::Response;");
            } else {
                let response = self.rust_type(&c.result, item.mtproto);
                let _ = writeln!(out, "impl crate::Function for {name} {{");
                let _ = writeln!(out, "    type Response = {response};");
            }
            let _ = writeln!(out, "    const ID: u32 = {id:#010x};");
            let _ = writeln!(out, "}}");
        }
    }

    fn gen_enum(&self, mtproto: bool, result: &str, idxs: &[usize], out: &mut String) {
        let name = pascal(split_ns(result).1);
        let _ = writeln!(out, "/// `{result}` type.");
        let _ = writeln!(out, "#[derive(Clone, PartialEq)]");
        let _ = writeln!(out, "pub enum {name} {{");
        for idx in idxs {
            let item = &self.items[*idx];
            let variant = pascal(split_ns(&item.combinator.name).1);
            let path = format!("crate::generated::{}", struct_path(item));
            let _ = writeln!(out, "    /// `{}`.", item.combinator.name);
            let _ = writeln!(out, "    {variant}(Box<{path}>),");
        }
        let _ = writeln!(out, "}}");
        let _ = writeln!(out, "impl std::fmt::Debug for {name} {{");
        let _ = writeln!(
            out,
            "    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {{"
        );
        let _ = writeln!(out, "        match self {{");
        for idx in idxs {
            let variant = pascal(split_ns(&self.items[*idx].combinator.name).1);
            let _ = writeln!(
                out,
                "            Self::{variant}(v) => f.debug_tuple(\"{variant}\").field(v).finish(),"
            );
        }
        let _ = writeln!(out, "        }}");
        let _ = writeln!(out, "    }}");
        let _ = writeln!(out, "}}");
        let _ = writeln!(out, "impl crate::Serialize for {name} {{");
        let _ = writeln!(out, "    fn serialize(&self, out: &mut crate::BytesMut) {{");
        let _ = writeln!(out, "        match self {{");
        for idx in idxs {
            let variant = pascal(split_ns(&self.items[*idx].combinator.name).1);
            let _ = writeln!(out, "            Self::{variant}(v) => v.serialize(out),");
        }
        let _ = writeln!(out, "        }}");
        let _ = writeln!(out, "    }}");
        if idxs.len() == 1 {
            let variant = pascal(split_ns(&self.items[idxs[0]].combinator.name).1);
            let _ = writeln!(
                out,
                "    fn serialize_bare(&self, out: &mut crate::BytesMut) {{"
            );
            let _ = writeln!(
                out,
                "        match self {{ Self::{variant}(v) => v.serialize_bare(out) }}"
            );
            let _ = writeln!(out, "    }}");
        }
        let _ = writeln!(out, "}}");
        let _ = writeln!(out, "impl crate::Deserialize for {name} {{");
        let _ = writeln!(
            out,
            "    fn deserialize_depth(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {{"
        );
        let _ = writeln!(out, "        let depth = crate::check_depth(depth)?;");
        let _ = writeln!(out, "        let mut peek = *input;");
        let _ = writeln!(out, "        let id = crate::read_id(&mut peek)?;");
        let _ = writeln!(out, "        match id {{");
        for idx in idxs {
            let item = &self.items[*idx];
            let variant = pascal(split_ns(&item.combinator.name).1);
            let path = format!("crate::generated::{}", struct_path(item));
            let id = item.combinator.id.unwrap_or(0);
            let _ = writeln!(
                out,
                "            {id:#010x} => Ok(Self::{variant}(Box::new(<{path}>::deserialize_depth(input, depth)?))),"
            );
        }
        let _ = writeln!(
            out,
            "            other => Err(crate::Error::UnknownConstructor(other)),"
        );
        let _ = writeln!(out, "        }}");
        let _ = writeln!(out, "    }}");
        if idxs.len() == 1 {
            let variant = pascal(split_ns(&self.items[idxs[0]].combinator.name).1);
            let path = format!("crate::generated::{}", struct_path(&self.items[idxs[0]]));
            let _ = writeln!(
                out,
                "    fn deserialize_bare(input: &mut &[u8], depth: usize) -> Result<Self, crate::Error> {{"
            );
            let _ = writeln!(
                out,
                "        Ok(Self::{variant}(Box::new(<{path}>::deserialize_bare(input, depth)?)))"
            );
            let _ = writeln!(out, "    }}");
        }
        let _ = writeln!(out, "}}");
        let _ = mtproto;
    }
}

fn canonical(c: &Combinator) -> String {
    fn ty(t: &TypeExpr) -> String {
        match t {
            TypeExpr::Named(n) => n.clone(),
            TypeExpr::Generic(h, args) => {
                let mut s = ty(h);
                for a in args {
                    s.push(' ');
                    s.push_str(&ty(a));
                }
                s
            }
            TypeExpr::Bare(i) => format!("%{}", ty(i)),
            TypeExpr::Hash => "#".to_owned(),
            TypeExpr::Question => "?".to_owned(),
            TypeExpr::Bang(n) => format!("!{n}"),
            TypeExpr::Conditional { flags, bit, inner } => {
                format!("{flags}.{bit}?{}", ty(inner))
            }
            TypeExpr::Bracket(i) => format!("[ {} ]", ty(i)),
            TypeExpr::Repeat(n, i) => format!("{n}*[ {} ]", ty(i)),
        }
    }
    let mut s = c.name.clone();
    for p in &c.params {
        s.push(' ');
        if let Some(name) = &p.name {
            s.push_str(name);
            s.push(':');
        }
        s.push_str(&ty(&p.ty));
    }
    s.push_str(" = ");
    s.push_str(&ty(&c.result));
    s
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) != Some("gen") {
        println!("usage: cargo xtask gen [--check]");
        return;
    }
    let check = args.get(2).map(String::as_str) == Some("--check");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root");
    let snapshot = |root: &Path| -> BTreeMap<String, Vec<u8>> {
        let mut map = BTreeMap::new();
        for rel in ["schema/crc-exceptions.txt", "crates/mgngr-tl/Cargo.toml"] {
            map.insert(
                rel.to_owned(),
                std::fs::read(root.join(rel)).unwrap_or_default(),
            );
        }
        let mut stack = vec![root.join("crates/mgngr-tl/src/generated")];
        while let Some(dir) = stack.pop() {
            if let Ok(entries) = std::fs::read_dir(&dir) {
                for e in entries.flatten() {
                    let path = e.path();
                    if path.is_dir() {
                        stack.push(path);
                    } else if let Ok(rel) = path.strip_prefix(root) {
                        map.insert(
                            rel.to_string_lossy().into_owned(),
                            std::fs::read(&path).unwrap_or_default(),
                        );
                    }
                }
            }
        }
        map
    };
    let before = if check {
        snapshot(root)
    } else {
        BTreeMap::new()
    };
    let mut items = Vec::new();
    for (file, mtproto) in [("schema/api.tl", false), ("schema/mtproto.tl", true)] {
        let text = std::fs::read_to_string(root.join(file)).expect("read schema");
        let schema = parse_schema(&text).expect("parse schema");
        for combinator in schema.combinators {
            // Built-in declarations have no wire struct of their own.
            if combinator.params.iter().any(|p| p.ty == TypeExpr::Question) {
                continue;
            }
            if combinator.name == "vector" {
                continue;
            }
            items.push(Item {
                combinator,
                mtproto,
            });
        }
    }

    // CRC32 verification: written id is authoritative (PLAN phase 1).
    let mut exceptions = String::from(
        "# Combinators whose written id differs from CRC32 of the current\n\
         # declaration (historical ids kept after field changes).\n\
         # Format: name written computed\n",
    );
    let mut matched = 0usize;
    for item in &items {
        if let Some(id) = item.combinator.id {
            let crc = crc32fast::hash(canonical(&item.combinator).as_bytes());
            if crc == id {
                matched += 1;
            } else {
                let _ = writeln!(exceptions, "{} {id:08x} {crc:08x}", item.combinator.name);
            }
        }
    }
    std::fs::write(root.join("schema/crc-exceptions.txt"), exceptions).expect("write exceptions");

    let mut enums: BTreeMap<(bool, String), Vec<usize>> = BTreeMap::new();
    let mut by_name: BTreeMap<(bool, String), usize> = BTreeMap::new();
    for (idx, item) in items.iter().enumerate() {
        by_name.insert((item.mtproto, item.combinator.name.clone()), idx);
        if !item.combinator.is_function
            && let TypeExpr::Named(result) = &item.combinator.result
        {
            enums
                .entry((item.mtproto, result.clone()))
                .or_default()
                .push(idx);
        }
    }
    let generator = Gen {
        items: &items,
        enums,
        by_name,
    };

    // Group output by module file: types.rs, types/<ns>.rs, functions...
    let mut files: BTreeMap<String, String> = BTreeMap::new();
    let header = "// Generated by `cargo xtask gen` from schema/. Do not edit.\n\
                  use crate::{Deserialize as _, Serialize as _};\n\n";
    let mut namespaces: BTreeSet<String> = BTreeSet::new();
    for item in &items {
        let (ns, _) = split_ns(&item.combinator.name);
        let kind = if item.combinator.is_function {
            "functions"
        } else {
            "types"
        };
        let file = if item.mtproto {
            format!("{kind}/mtproto.rs")
        } else if let Some(ns) = ns {
            namespaces.insert(ns.to_owned());
            format!("{kind}/{ns}.rs")
        } else {
            format!("{kind}.rs")
        };
        let entry = files.entry(file).or_insert_with(|| header.to_owned());
        generator.gen_struct(item, entry);
    }
    for ((mtproto, result), idxs) in &generator.enums {
        let (ns, _) = split_ns(result);
        let file = if *mtproto {
            "types/mtproto.rs".to_owned()
        } else if let Some(ns) = ns {
            namespaces.insert(ns.to_owned());
            format!("types/{ns}.rs")
        } else {
            "types.rs".to_owned()
        };
        let entry = files.entry(file).or_insert_with(|| header.to_owned());
        generator.gen_enum(*mtproto, result, idxs, entry);
        if let Some(ns) = ns {
            namespaces.insert(ns.to_owned());
        }
    }

    let out_dir = root.join("crates/mgngr-tl/src/generated");
    std::fs::create_dir_all(out_dir.join("types")).expect("mkdir");
    std::fs::create_dir_all(out_dir.join("functions")).expect("mkdir");
    for (file, content) in &files {
        if content.len() > 600_000 {
            // Split large modules into parts so each file stays
            // reviewable and pushable through the GitHub API.
            let stem = file.trim_end_matches(".rs");
            let mut parts: Vec<String> = Vec::new();
            let mut current = String::new();
            for (i, chunk) in content.split("\n/// `").enumerate() {
                let piece = if i == 0 {
                    chunk.to_owned()
                } else {
                    format!("/// `{chunk}")
                };
                if !current.is_empty() && current.len() + piece.len() > 500_000 {
                    parts.push(std::mem::take(&mut current));
                }
                current.push_str(&piece);
                current.push('\n');
            }
            if !current.is_empty() {
                parts.push(current);
            }
            let mut index = String::from("// Generated by `cargo xtask gen`. Do not edit.\n");
            for (i, part) in parts.iter().enumerate() {
                let part_file = format!("{stem}_part{i}.rs");
                std::fs::write(out_dir.join(&part_file), part).expect("write part");
                let _ = writeln!(index, "include!(\"{part_file}\");");
            }
            std::fs::write(out_dir.join(file), index).expect("write index");
        } else {
            std::fs::write(out_dir.join(file), content).expect("write generated");
        }
    }

    // Module tree with per-namespace features.
    let mut mod_rs = String::from(
        "// Generated by `cargo xtask gen` from schema/. Do not edit.\n\
         /// TL layer of the pinned official schema.\n\
         pub const LAYER: i32 = 225;\n\n",
    );
    for kind in ["types", "functions"] {
        let _ = writeln!(mod_rs, "/// Generated {kind}.");
        let _ = writeln!(
            mod_rs,
            "#[allow(clippy::all, clippy::pedantic, unused, non_snake_case)]"
        );
        let _ = writeln!(mod_rs, "pub mod {kind} {{");
        let _ = writeln!(mod_rs, "    include!(\"{kind}.rs\");");
        let _ = writeln!(mod_rs, "    /// MTProto service combinators.");
        let _ = writeln!(mod_rs, "    pub mod mtproto {{");
        let _ = writeln!(mod_rs, "        include!(\"{kind}/mtproto.rs\");");
        let _ = writeln!(mod_rs, "    }}");
        for ns in &namespaces {
            if files.contains_key(&format!("{kind}/{ns}.rs")) {
                let _ = writeln!(
                    mod_rs,
                    "    #[cfg(any(feature = \"all-namespaces\", feature = \"ns-{ns}\"))]"
                );
                let _ = writeln!(mod_rs, "    /// `{ns}` namespace.");
                let _ = writeln!(mod_rs, "    pub mod {ns} {{");
                let _ = writeln!(mod_rs, "        include!(\"{kind}/{ns}.rs\");");
                let _ = writeln!(mod_rs, "    }}");
            }
        }
        let _ = writeln!(mod_rs, "}}");
    }
    std::fs::write(out_dir.join("mod.rs"), mod_rs).expect("write mod");

    // Features in mgngr-tl Cargo.toml between markers.
    let cargo_path = root.join("crates/mgngr-tl/Cargo.toml");
    let cargo = std::fs::read_to_string(&cargo_path).expect("read Cargo.toml");
    let mut features = String::from("# xtask:features\n");
    for ns in &namespaces {
        // A namespace feature enables every namespace it references,
        // so subset builds compile (PLAN phase 1 features).
        let mut deps: BTreeSet<String> = BTreeSet::new();
        for kind in ["types", "functions"] {
            // Root modules are always compiled and reference
            // namespaces, so every feature enables those too.
            for file in [format!("{kind}/{ns}.rs"), format!("{kind}.rs")] {
                if let Some(content) = files.get(&file) {
                    for other in &namespaces {
                        if other != ns
                            && (content.contains(&format!("types::{other}::"))
                                || content.contains(&format!("functions::{other}::")))
                        {
                            deps.insert(format!("\"ns-{other}\""));
                        }
                    }
                }
            }
        }
        let _ = writeln!(
            features,
            "ns-{ns} = [{}]",
            deps.iter().cloned().collect::<Vec<_>>().join(", ")
        );
    }
    features.push_str("# /xtask:features");
    let updated = if let (Some(start), Some(end)) = (
        cargo.find("# xtask:features"),
        cargo.find("# /xtask:features"),
    ) {
        format!(
            "{}{}{}",
            &cargo[..start],
            features,
            &cargo[end + "# /xtask:features".len()..]
        )
    } else {
        cargo.replacen(
            "all-namespaces = []\n",
            &format!("all-namespaces = []\n{features}\n"),
            1,
        )
    };
    std::fs::write(&cargo_path, updated).expect("write Cargo.toml");

    if check && snapshot(root) != before {
        eprintln!("generated code is stale: run cargo xtask gen");
        std::process::exit(1);
    }
    println!(
        "generated {} combinators, {} enums, {} namespaces, crc matched {matched}",
        items.len(),
        generator.enums.len(),
        namespaces.len()
    );
}
