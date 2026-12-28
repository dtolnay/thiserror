use crate::ast::{ContainerKind, Field};
use crate::attr::{Display, Trait};
use crate::private;
use crate::scan_expr::scan_expr;
use crate::unraw::{IdentUnraw, MemberUnraw};
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::{format_ident, quote, quote_spanned, ToTokens as _};
use std::collections::{BTreeSet, HashMap};
use std::iter;
use syn::ext::IdentExt;
use syn::parse::discouraged::Speculative;
use syn::parse::{Error, ParseStream, Parser, Result};
use syn::{Expr, Ident, Index, LitStr, Token};

impl Display<'_> {
    pub fn expand_shorthand(&mut self, fields: &[Field], container: ContainerKind) -> Result<()> {
        let raw_args = self.args.clone();
        let FmtArguments {
            named: user_named_args,
            first_unnamed,
        } = explicit_named_args.parse2(raw_args).unwrap();

        let mut member_index = HashMap::new();
        let mut extra_positional_arguments_allowed = true;
        for (i, field) in fields.iter().enumerate() {
            member_index.insert(&field.member, i);
            extra_positional_arguments_allowed &= matches!(&field.member, MemberUnraw::Named(_));
        }

        let span = self.fmt.span();
        let fmt = self.fmt.value();
        let mut read = fmt.as_str();
        let mut out = String::new();
        let mut has_bonus_display = false;
        let mut infinite_recursive = false;
        let mut implied_bounds = BTreeSet::new();
        let mut bindings = Vec::new();
        let mut macro_named_args = BTreeSet::new();

        self.requires_fmt_machinery = self.requires_fmt_machinery || fmt.contains('}');

        while let Some(brace) = read.find('{') {
            self.requires_fmt_machinery = true;
            out += &read[..brace + 1];
            read = &read[brace + 1..];
            if read.starts_with('{') {
                out.push('{');
                read = &read[1..];
                continue;
            }
            let next = match read.chars().next() {
                Some(next) => next,
                None => return Ok(()),
            };
            let member = match next {
                '0'..='9' => {
                    let int = take_int(&mut read);
                    if !extra_positional_arguments_allowed {
                        if let Some(first_unnamed) = &first_unnamed {
                            let msg = format!("ambiguous reference to positional arguments by number in a {container}; change this to a named argument");
                            return Err(Error::new_spanned(first_unnamed, msg));
                        }
                    }
                    match int.parse::<u32>() {
                        Ok(index) => MemberUnraw::Unnamed(Index { index, span }),
                        Err(_) => return Ok(()),
                    }
                }
                ch if ch == '_' || unicode_ident::is_xid_start(ch) => {
                    if read.starts_with("r#") {
                        continue;
                    }
                    let repr = take_ident(&mut read);
                    if repr == "_" {
                        // Invalid. Let rustc produce the diagnostic.
                        out += repr;
                        continue;
                    }
                    let ident = IdentUnraw::new(Ident::new(repr, span));
                    if user_named_args.contains(&ident) {
                        // Refers to a named argument written by the user, not to field.
                        out += repr;
                        continue;
                    }
                    MemberUnraw::Named(ident)
                }
                _ => continue,
            };
            // '}' is a legal fill character when it is the first character of
            // the format spec and is immediately followed by an alignment
            // marker (`{0:}<12?}`).
            let skip_fill = if read.starts_with(":}") && read[2..].starts_with(['<', '^', '>']) {
                3
            } else {
                0
            };
            let end_spec = match read[skip_fill..].find('}') {
                Some(end_spec) => skip_fill + end_spec,
                None => return Ok(()),
            };
            // Rustc permits whitespace after the argument ({0 } or {0 :?}) and
            // at the end of the format spec ({0:? }).
            let spec = read[..end_spec].trim();
            if !spec.is_empty() && !spec.starts_with(':') {
                // Not a valid argument reference, e.g. field access like
                // {span.line}. Let rustc produce the diagnostic without
                // inferring a bound from the trailing character.
                out += &member.to_string();
                continue;
            }
            let mut bonus_display = false;
            let bound = match spec.chars().next_back() {
                Some('?') => Trait::Debug,
                Some('o') => Trait::Octal,
                Some('x') => Trait::LowerHex,
                Some('X') => Trait::UpperHex,
                Some('p') => Trait::Pointer,
                Some('b') => Trait::Binary,
                Some('e') => Trait::LowerExp,
                Some('E') => Trait::UpperExp,
                Some(_) => Trait::Display,
                None => {
                    bonus_display = true;
                    has_bonus_display = true;
                    Trait::Display
                }
            };
            infinite_recursive |= member == *"self" && bound == Trait::Display;
            let field = match member_index.get(&member) {
                Some(&field) => field,
                None => {
                    out += &member.to_string();
                    continue;
                }
            };
            implied_bounds.insert((field, bound));
            let formatvar_prefix = if bonus_display {
                "__display"
            } else if bound == Trait::Pointer {
                "__pointer"
            } else {
                "__field"
            };
            let mut formatvar = IdentUnraw::new(match &member {
                MemberUnraw::Unnamed(index) => format_ident!("{}{}", formatvar_prefix, index),
                MemberUnraw::Named(ident) => {
                    format_ident!("{}_{}", formatvar_prefix, ident.to_string())
                }
            });
            while user_named_args.contains(&formatvar) {
                formatvar = IdentUnraw::new(format_ident!("_{}", formatvar.to_string()));
            }
            formatvar.set_span(span);
            // In a container with unnamed fields, a positional parameter in
            // the format spec (`{0:1$}`) refers to a field just like the
            // argument itself does, so rewrite it to a named binding. In a
            // container with named fields it refers to an extra positional
            // argument supplied by the user and is left alone.
            let param_rewrites: Vec<(usize, usize, u32)> = if extra_positional_arguments_allowed {
                Vec::new()
            } else {
                spec_digit_parameters(spec)
                    .into_iter()
                    .filter(|&(_, _, index)| {
                        member_index.contains_key(&MemberUnraw::Unnamed(Index { index, span }))
                    })
                    .collect()
            };
            if !param_rewrites.is_empty() {
                if let Some(first_unnamed) = &first_unnamed {
                    let msg = format!("ambiguous reference to positional arguments by number in a {container}; change this to a named argument");
                    return Err(Error::new_spanned(first_unnamed, msg));
                }
                let mut rewritten_spec = String::new();
                let mut copied = 0;
                let mut param_bindings = Vec::new();
                for &(start, end, index) in &param_rewrites {
                    let mut param_var = IdentUnraw::new(format_ident!("__param{}", index));
                    while user_named_args.contains(&param_var) {
                        param_var = IdentUnraw::new(format_ident!("_{}", param_var.to_string()));
                    }
                    param_var.set_span(span);
                    rewritten_spec += &spec[copied..start];
                    rewritten_spec += &param_var.to_string();
                    copied = end;
                    param_bindings.push((param_var, index));
                }
                rewritten_spec += &spec[copied..];
                out += &formatvar.to_string();
                out += &rewritten_spec;
                out.push('}');
                read = &read[end_spec + 1..];
                if macro_named_args.insert(formatvar.clone()) {
                    let mut binding_value = match &member {
                        MemberUnraw::Unnamed(index) => format_ident!("_{}", index),
                        MemberUnraw::Named(ident) => ident.to_local(),
                    };
                    binding_value.set_span(span.resolved_at(fields[field].member.span()));
                    let wrapped_binding_value = if bonus_display {
                        quote_spanned!(span=> #binding_value.as_display())
                    } else if bound == Trait::Pointer {
                        quote!(::thiserror::#private::Var(#binding_value))
                    } else {
                        binding_value.into_token_stream()
                    };
                    bindings.push((formatvar.to_local(), wrapped_binding_value));
                }
                for (param_var, index) in param_bindings {
                    if macro_named_args.insert(param_var.clone()) {
                        let param_field =
                            member_index[&MemberUnraw::Unnamed(Index { index, span })];
                        let mut binding_value = format_ident!("_{}", index);
                        binding_value.set_span(span.resolved_at(fields[param_field].member.span()));
                        bindings.push((param_var.to_local(), binding_value.into_token_stream()));
                    }
                }
                continue;
            }
            out += &formatvar.to_string();
            if !macro_named_args.insert(formatvar.clone()) {
                // Already added to bindings by a previous use.
                continue;
            }
            let mut binding_value = match &member {
                MemberUnraw::Unnamed(index) => format_ident!("_{}", index),
                MemberUnraw::Named(ident) => ident.to_local(),
            };
            binding_value.set_span(span.resolved_at(fields[field].member.span()));
            let wrapped_binding_value = if bonus_display {
                quote_spanned!(span=> #binding_value.as_display())
            } else if bound == Trait::Pointer {
                quote!(::thiserror::#private::Var(#binding_value))
            } else {
                binding_value.into_token_stream()
            };
            bindings.push((formatvar.to_local(), wrapped_binding_value));
        }

        out += read;
        self.fmt = LitStr::new(&out, self.fmt.span());
        self.has_bonus_display = has_bonus_display;
        self.infinite_recursive = infinite_recursive;
        self.implied_bounds = implied_bounds;
        self.bindings = bindings;
        Ok(())
    }
}

struct FmtArguments {
    named: BTreeSet<IdentUnraw>,
    first_unnamed: Option<TokenStream>,
}

#[allow(clippy::unnecessary_wraps)]
fn explicit_named_args(input: ParseStream) -> Result<FmtArguments> {
    let ahead = input.fork();
    if let Ok(set) = try_explicit_named_args(&ahead) {
        input.advance_to(&ahead);
        return Ok(set);
    }

    let ahead = input.fork();
    if let Ok(set) = fallback_explicit_named_args(&ahead) {
        input.advance_to(&ahead);
        return Ok(set);
    }

    input.parse::<TokenStream>().unwrap();
    Ok(FmtArguments {
        named: BTreeSet::new(),
        first_unnamed: None,
    })
}

fn try_explicit_named_args(input: ParseStream) -> Result<FmtArguments> {
    let mut syn_full = None;
    let mut args = FmtArguments {
        named: BTreeSet::new(),
        first_unnamed: None,
    };

    while !input.is_empty() {
        input.parse::<Token![,]>()?;
        if input.is_empty() {
            break;
        }

        let mut begin_unnamed = None;
        if input.peek(Ident::peek_any) && input.peek2(Token![=]) && !input.peek2(Token![==]) {
            let ident: IdentUnraw = input.parse()?;
            input.parse::<Token![=]>()?;
            args.named.insert(ident);
        } else {
            begin_unnamed = Some(input.fork());
        }

        let ahead = input.fork();
        if *syn_full.get_or_insert_with(is_syn_full) && ahead.parse::<Expr>().is_ok() {
            input.advance_to(&ahead);
        } else {
            scan_expr(input)?;
        }

        if let Some(begin_unnamed) = begin_unnamed {
            if args.first_unnamed.is_none() {
                args.first_unnamed = Some(between(&begin_unnamed, input));
            }
        }
    }

    Ok(args)
}

fn fallback_explicit_named_args(input: ParseStream) -> Result<FmtArguments> {
    let mut args = FmtArguments {
        named: BTreeSet::new(),
        first_unnamed: None,
    };

    while !input.is_empty() {
        if input.peek(Token![,])
            && input.peek2(Ident::peek_any)
            && input.peek3(Token![=])
            && !input.peek3(Token![==])
        {
            input.parse::<Token![,]>()?;
            let ident: IdentUnraw = input.parse()?;
            input.parse::<Token![=]>()?;
            args.named.insert(ident);
        } else {
            input.parse::<TokenTree>()?;
        }
    }

    Ok(args)
}

fn is_syn_full() -> bool {
    // Expr::Block contains syn::Block which contains Vec<syn::Stmt>. In the
    // current version of Syn, syn::Stmt is exhaustive and could only plausibly
    // represent `trait Trait {}` in Stmt::Item which contains syn::Item. Most
    // of the point of syn's non-"full" mode is to avoid compiling Item and the
    // entire expansive syntax tree it comprises. So the following expression
    // being parsed to Expr::Block is a reliable indication that "full" is
    // enabled.
    let test = quote!({
        trait Trait {}
    });
    match syn::parse2(test) {
        Ok(Expr::Verbatim(_)) | Err(_) => false,
        Ok(Expr::Block(_)) => true,
        Ok(_) => unreachable!(),
    }
}

/// Positional parameters (`1$`) used as the width or precision of a format
/// spec, as `(start, end, index)` byte ranges of the digits within `spec`.
/// `spec` is the trimmed text between the argument and the closing brace,
/// starting with `:`.
fn spec_digit_parameters(spec: &str) -> Vec<(usize, usize, u32)> {
    let chars: Vec<(usize, char)> = spec.char_indices().collect();
    let mut params = Vec::new();
    // Skip the leading ':'.
    let mut pos = 1;

    let peek = |pos: usize| chars.get(pos).map(|&(_, c)| c);

    // [[fill]align]
    if matches!(peek(pos + 1), Some('<' | '^' | '>')) {
        pos += 2;
    } else if matches!(peek(pos), Some('<' | '^' | '>')) {
        pos += 1;
    }
    // [sign]
    if matches!(peek(pos), Some('+' | '-')) {
        pos += 1;
    }
    // [#]
    if peek(pos) == Some('#') {
        pos += 1;
    }

    // Width, then precision: each is a count, a `parameter$`, or (for
    // precision) `*`.
    for precision in [false, true] {
        if precision {
            if peek(pos) != Some('.') {
                break;
            }
            pos += 1;
            if peek(pos) == Some('*') {
                pos += 1;
                continue;
            }
        }
        let start = pos;
        while matches!(peek(pos), Some('0'..='9')) {
            pos += 1;
        }
        if pos > start {
            if peek(pos) == Some('$') {
                let (start_byte, _) = chars[start];
                let end_byte = chars[pos].0;
                if let Ok(index) = spec[start_byte..end_byte].parse::<u32>() {
                    params.push((start_byte, end_byte, index));
                }
                pos += 1;
            }
        } else {
            // A named parameter (`width$`) or no width/precision at all.
            while matches!(peek(pos), Some(c) if c == '_' || unicode_ident::is_xid_continue(c)) {
                pos += 1;
            }
            if peek(pos) == Some('$') {
                pos += 1;
            }
        }
    }

    params
}

fn take_int<'a>(read: &mut &'a str) -> &'a str {
    let mut int_len = 0;
    for ch in read.chars() {
        match ch {
            '0'..='9' => int_len += 1,
            _ => break,
        }
    }
    let (int, rest) = read.split_at(int_len);
    *read = rest;
    int
}

fn take_ident<'a>(read: &mut &'a str) -> &'a str {
    let ident_len = read
        .find(|ch| !unicode_ident::is_xid_continue(ch))
        .unwrap_or(read.len());
    let (ident, rest) = read.split_at(ident_len);
    *read = rest;
    ident
}

fn between<'a>(begin: ParseStream<'a>, end: ParseStream<'a>) -> TokenStream {
    let end = end.cursor();
    let mut cursor = begin.cursor();
    let mut tokens = TokenStream::new();

    while cursor < end {
        let (tt, next) = cursor.token_tree().unwrap();

        if end < next {
            if let Some((inside, _span, _after)) = cursor.group(Delimiter::None) {
                cursor = inside;
                continue;
            }
            if tokens.is_empty() {
                tokens.extend(iter::once(tt));
            }
            break;
        }

        tokens.extend(iter::once(tt));
        cursor = next;
    }

    tokens
}
