//! TL schema parser, written from the official TL specification:
//! <https://core.telegram.org/mtproto/TL>
//!
//! Parses combinator declarations: constructors and functions, with
//! flags, conditional fields, `true` flags, bare and boxed types,
//! vectors, generics (`{t:Type}`, `!X`), namespaces and comments.
//! No input, however malformed, causes a panic; errors are typed and
//! carry a byte position.
#![forbid(unsafe_code)]

use std::fmt;

/// A parsed TL schema.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schema {
    /// All combinators in declaration order.
    pub combinators: Vec<Combinator>,
}

/// One constructor or function declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Combinator {
    /// Combinator name, possibly namespaced (`auth.sendCode`).
    pub name: String,
    /// Explicit combinator number from `#xxxxxxxx`, if written.
    pub id: Option<u32>,
    /// Declared parameters, including template parameters.
    pub params: Vec<Param>,
    /// Result type expression.
    pub result: TypeExpr,
    /// True when declared after `---functions---`.
    pub is_function: bool,
}

/// One combinator parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Param {
    /// Field name, or `None` for anonymous and template parameters
    /// are named but marked by [`Param::is_template`].
    pub name: Option<String>,
    /// Parameter type expression.
    pub ty: TypeExpr,
    /// True for `{t:Type}` template parameters, never serialized.
    pub is_template: bool,
}

/// A TL type expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeExpr {
    /// Named type, possibly namespaced, e.g. `Vector`, `int`, `auth.Code`.
    Named(String),
    /// Generic application, e.g. `Vector<User>`.
    Generic(Box<TypeExpr>, Vec<TypeExpr>),
    /// Bare type `%T`: serialized without a constructor number.
    Bare(Box<TypeExpr>),
    /// The `#` flags word type.
    Hash,
    /// The `?` placeholder in built-in type declarations.
    Question,
    /// `!X`: a boxed value of the template type `X`.
    Bang(String),
    /// `flags.N?T`: present only when bit `N` of the named flags word is set.
    Conditional {
        /// Name of the flags field, e.g. `flags` or `flags2`.
        flags: String,
        /// Bit index within the flags word.
        bit: u32,
        /// Inner type, often `true`.
        inner: Box<TypeExpr>,
    },
    /// `[ t ]` vector body in the `vector` constructor declaration.
    Bracket(Box<TypeExpr>),
    /// `N*[ t ]` fixed repetition, e.g. `4*[ int ]` for int128.
    Repeat(u32, Box<TypeExpr>),
}

/// Parse error with byte position in the input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    /// Byte offset where parsing failed.
    pub position: usize,
    /// Human-readable reason.
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "TL parse error at byte {}: {}",
            self.position, self.message
        )
    }
}

impl std::error::Error for ParseError {}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Tok {
    Ident(String),
    Number(u32),
    HashId(u32),
    Sym(char),
    Section(bool), // true = functions, false = types
}

struct Lexer<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl Lexer<'_> {
    fn error(&self, message: &str) -> ParseError {
        ParseError {
            position: self.pos,
            message: message.to_owned(),
        }
    }

    fn skip_ws_and_comments(&mut self) -> Result<(), ParseError> {
        loop {
            while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
                self.pos += 1;
            }
            if self.bytes[self.pos..].starts_with(b"//") {
                while self.pos < self.bytes.len() && self.bytes[self.pos] != b'\n' {
                    self.pos += 1;
                }
            } else if self.bytes[self.pos..].starts_with(b"/*") {
                let end = self.bytes[self.pos + 2..]
                    .windows(2)
                    .position(|w| w == b"*/")
                    .ok_or_else(|| self.error("unterminated comment"))?;
                self.pos += 2 + end + 2;
            } else {
                return Ok(());
            }
        }
    }

    fn next_tok(&mut self) -> Result<Option<(Tok, usize)>, ParseError> {
        self.skip_ws_and_comments()?;
        if self.pos >= self.bytes.len() {
            return Ok(None);
        }
        let start = self.pos;
        let rest = &self.bytes[self.pos..];
        if rest.starts_with(b"---functions---") {
            self.pos += 15;
            return Ok(Some((Tok::Section(true), start)));
        }
        if rest.starts_with(b"---types---") {
            self.pos += 11;
            return Ok(Some((Tok::Section(false), start)));
        }
        let b = self.bytes[self.pos];
        if b.is_ascii_alphabetic() || b == b'_' {
            while self.pos < self.bytes.len() {
                let c = self.bytes[self.pos];
                if c.is_ascii_alphanumeric()
                    || c == b'_'
                    || (c == b'.'
                        && self.pos + 1 < self.bytes.len()
                        && (self.bytes[self.pos + 1].is_ascii_alphabetic()
                            || self.bytes[self.pos + 1] == b'_'))
                {
                    self.pos += 1;
                } else {
                    break;
                }
            }
            let text = std::str::from_utf8(&self.bytes[start..self.pos])
                .map_err(|_| self.error("invalid utf-8 in identifier"))?;
            return Ok(Some((Tok::Ident(text.to_owned()), start)));
        }
        if b.is_ascii_digit() {
            while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
                self.pos += 1;
            }
            let text = std::str::from_utf8(&self.bytes[start..self.pos])
                .map_err(|_| self.error("invalid number"))?;
            let n: u32 = text
                .parse()
                .map_err(|_| self.error("number out of range"))?;
            return Ok(Some((Tok::Number(n), start)));
        }
        if b == b'#' {
            // Either a combinator id #xxxxxxxx or the flags type #.
            let hex = &self.bytes[self.pos + 1..];
            let take = hex.iter().take_while(|c| c.is_ascii_hexdigit()).count();
            if take >= 1
                && (take == 8 || hex.get(take).is_none_or(u8::is_ascii_whitespace))
                && hex.first().is_some_and(u8::is_ascii_hexdigit)
                && self.prev_is_name()
            {
                let text =
                    std::str::from_utf8(&hex[..take]).map_err(|_| self.error("invalid hex id"))?;
                let id =
                    u32::from_str_radix(text, 16).map_err(|_| self.error("hex id out of range"))?;
                self.pos += 1 + take;
                return Ok(Some((Tok::HashId(id), start)));
            }
            self.pos += 1;
            return Ok(Some((Tok::Sym('#'), start)));
        }
        if b":;={}()<>[]%!?*.,".contains(&b) {
            self.pos += 1;
            return Ok(Some((Tok::Sym(b as char), start)));
        }
        Err(self.error("unexpected character"))
    }

    fn prev_is_name(&self) -> bool {
        // A #id directly follows the combinator name with no space.
        self.pos > 0
            && (self.bytes[self.pos - 1].is_ascii_alphanumeric()
                || self.bytes[self.pos - 1] == b'_')
    }
}

struct Parser {
    toks: Vec<(Tok, usize)>,
    idx: usize,
    end: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.idx).map(|(t, _)| t)
    }
    fn bump(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.idx).map(|(t, _)| t.clone());
        if t.is_some() {
            self.idx += 1;
        }
        t
    }
    fn error(&self, message: &str) -> ParseError {
        ParseError {
            position: self.toks.get(self.idx).map_or(self.end, |(_, p)| *p),
            message: message.to_owned(),
        }
    }
    fn expect_sym(&mut self, sym: char) -> Result<(), ParseError> {
        if self.peek() == Some(&Tok::Sym(sym)) {
            self.idx += 1;
            Ok(())
        } else {
            Err(self.error(&format!("expected '{sym}'")))
        }
    }
    fn eat_sym(&mut self, sym: char) -> bool {
        if self.peek() == Some(&Tok::Sym(sym)) {
            self.idx += 1;
            true
        } else {
            false
        }
    }

    fn parse_type(&mut self) -> Result<TypeExpr, ParseError> {
        // Conditional: flags.N?T  (lexed as Ident("flags"), '.', Number, '?', T)
        // The lexer keeps "flags" alone because '.' is followed by a digit.
        if let Some(Tok::Ident(name)) = self.peek().cloned() {
            let save = self.idx;
            self.idx += 1;
            if self.eat_sym('.')
                && let Some(Tok::Number(bit)) = self.bump()
                && self.eat_sym('?')
            {
                let inner = self.parse_type()?;
                return Ok(TypeExpr::Conditional {
                    flags: name,
                    bit,
                    inner: Box::new(inner),
                });
            }
            self.idx = save;
        }
        let mut ty = self.parse_atom()?;
        if self.eat_sym('<') {
            let mut args = vec![self.parse_type()?];
            while self.eat_sym(',') {
                args.push(self.parse_type()?);
            }
            self.expect_sym('>')?;
            ty = TypeExpr::Generic(Box::new(ty), args);
        }
        Ok(ty)
    }

    fn parse_atom(&mut self) -> Result<TypeExpr, ParseError> {
        match self.bump() {
            Some(Tok::Ident(name)) => Ok(TypeExpr::Named(name)),
            Some(Tok::Sym('%')) => Ok(TypeExpr::Bare(Box::new(self.parse_atom()?))),
            Some(Tok::Sym('#')) => Ok(TypeExpr::Hash),
            Some(Tok::Sym('?')) => Ok(TypeExpr::Question),
            Some(Tok::Sym('!')) => match self.bump() {
                Some(Tok::Ident(name)) => Ok(TypeExpr::Bang(name)),
                _ => Err(self.error("expected type variable after '!'")),
            },
            Some(Tok::Sym('(')) => {
                // (Vector int) application or parenthesized type.
                let head = self.parse_type()?;
                let mut args = Vec::new();
                while !matches!(self.peek(), Some(Tok::Sym(')')) | None) {
                    args.push(self.parse_type()?);
                }
                self.expect_sym(')')?;
                if args.is_empty() {
                    Ok(head)
                } else {
                    Ok(TypeExpr::Generic(Box::new(head), args))
                }
            }
            Some(Tok::Sym('[')) => {
                let inner = self.parse_type()?;
                self.expect_sym(']')?;
                Ok(TypeExpr::Bracket(Box::new(inner)))
            }
            Some(Tok::Number(n)) => {
                self.expect_sym('*')?;
                self.expect_sym('[')?;
                let inner = self.parse_type()?;
                self.expect_sym(']')?;
                Ok(TypeExpr::Repeat(n, Box::new(inner)))
            }
            _ => Err(self.error("expected a type")),
        }
    }

    fn parse_param(&mut self) -> Result<Param, ParseError> {
        if self.eat_sym('{') {
            let Some(Tok::Ident(name)) = self.bump() else {
                return Err(self.error("expected template parameter name"));
            };
            self.expect_sym(':')?;
            let ty = self.parse_type()?;
            self.expect_sym('}')?;
            return Ok(Param {
                name: Some(name),
                ty,
                is_template: true,
            });
        }
        // Named field: ident ':' type. A lone ident is an anonymous type,
        // except flags.N?T which parse_type handles.
        if let Some(Tok::Ident(name)) = self.peek().cloned() {
            let after = self.toks.get(self.idx + 1).map(|(t, _)| t);
            if after == Some(&Tok::Sym(':')) {
                self.idx += 2;
                let ty = self.parse_type()?;
                return Ok(Param {
                    name: Some(name),
                    ty,
                    is_template: false,
                });
            }
        }
        let ty = self.parse_type()?;
        Ok(Param {
            name: None,
            ty,
            is_template: false,
        })
    }

    fn parse_combinator(&mut self, is_function: bool) -> Result<Combinator, ParseError> {
        let Some(Tok::Ident(name)) = self.bump() else {
            return Err(self.error("expected combinator name"));
        };
        let id = match self.peek() {
            Some(Tok::HashId(id)) => {
                let id = *id;
                self.idx += 1;
                Some(id)
            }
            _ => None,
        };
        let mut params = Vec::new();
        while !matches!(self.peek(), Some(Tok::Sym('=')) | None) {
            params.push(self.parse_param()?);
        }
        self.expect_sym('=')?;
        let mut result = self.parse_type()?;
        // Result application without parentheses: `= Vector t;`
        let mut args = Vec::new();
        while !matches!(self.peek(), Some(Tok::Sym(';')) | None) {
            args.push(self.parse_type()?);
        }
        if !args.is_empty() {
            result = TypeExpr::Generic(Box::new(result), args);
        }
        self.expect_sym(';')?;
        Ok(Combinator {
            name,
            id,
            params,
            result,
            is_function,
        })
    }
}

/// Parse a whole TL schema.
///
/// # Errors
/// Returns [`ParseError`] with a byte position on malformed input.
pub fn parse_schema(input: &str) -> Result<Schema, ParseError> {
    let mut lexer = Lexer {
        bytes: input.as_bytes(),
        pos: 0,
    };
    let mut toks = Vec::new();
    while let Some(tok) = lexer.next_tok()? {
        toks.push(tok);
    }
    let mut parser = Parser {
        toks,
        idx: 0,
        end: input.len(),
    };
    let mut combinators = Vec::new();
    let mut is_function = false;
    while parser.idx < parser.toks.len() {
        if let Some(Tok::Section(functions)) = parser.peek().cloned() {
            is_function = functions;
            parser.idx += 1;
            continue;
        }
        combinators.push(parser.parse_combinator(is_function)?);
    }
    Ok(Schema { combinators })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn parses_flags_true_and_generics() {
        let schema = parse_schema(
            "user#31774388 flags:# self:flags.10?true id:long \
             photo:flags.5?UserProfilePhoto tags:Vector<string> = User;\n\
             ---functions---\ninvokeWithLayer#da9b0d0d {X:Type} layer:int query:!X = X;",
        )
        .unwrap();
        assert_eq!(schema.combinators.len(), 2);
        let user = &schema.combinators[0];
        assert_eq!(user.id, Some(0x3177_4388));
        assert_eq!(user.params.len(), 5);
        assert!(matches!(
            user.params[1].ty,
            TypeExpr::Conditional { bit: 10, .. }
        ));
        let invoke = &schema.combinators[1];
        assert!(invoke.is_function);
        assert!(invoke.params[0].is_template);
        assert_eq!(invoke.params[2].ty, TypeExpr::Bang("X".to_owned()));
    }

    #[test]
    fn parses_bare_vector_and_repeat() {
        let schema = parse_schema(
            "vector#1cb5c415 {t:Type} # [ t ] = Vector t;\n\
             int128 4*[ int ] = Int128;\n\
             msg_container#73f1f8dc messages:vector<%Message> = MessageContainer;",
        )
        .unwrap();
        assert_eq!(schema.combinators.len(), 3);
        assert!(matches!(
            schema.combinators[1].params[0].ty,
            TypeExpr::Repeat(4, _)
        ));
    }

    #[test]
    fn malformed_input_errors_not_panics() {
        for bad in [
            "",
            "user#zz = User;",
            "user id: = User;",
            "---functions--- x",
            "/* open",
        ] {
            let _ = parse_schema(bad);
        }
        assert!(parse_schema("user id: = User;").is_err());
        assert!(parse_schema("/* open").is_err());
    }

    #[test]
    fn parses_official_schemas() {
        let api = parse_schema(include_str!("../../../schema/api.tl")).unwrap();
        assert_eq!(api.combinators.len(), 2356);
        assert_eq!(
            api.combinators.iter().filter(|c| c.is_function).count(),
            783
        );
        let mtproto = parse_schema(include_str!("../../../schema/mtproto.tl")).unwrap();
        assert_eq!(mtproto.combinators.len(), 54);
    }
}
