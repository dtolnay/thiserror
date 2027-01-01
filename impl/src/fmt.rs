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
            named_self: user_named_self,
            unnamed_self,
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
        let mut next_unnamed = 0usize;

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
            let Some(next) = read.chars().next() else {
                return Ok(());
            };
            enum Placeholder {
                ImplicitPositional,
                UserNamed(IdentUnraw),
                Member(MemberUnraw),
            }
            let placeholder = match next {
                '}' | ':' => Placeholder::ImplicitPositional,
                '0'..='9' => {
                    let int = take_int(&mut read);
                    if !extra_positional_arguments_allowed {
                        if let Some(first_unnamed) = &first_unnamed {
                            let msg = format!("ambiguous reference to positional arguments by number in a {container}; change this to a named argument");
                            return Err(Error::new_spanned(first_unnamed, msg));
                        }
                    }
                    match int.parse::<u32>() {
                        Ok(index) => {
                            Placeholder::Member(MemberUnraw::Unnamed(Index { index, span }))
                        }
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
                        Placeholder::UserNamed(ident)
                    } else {
                        Placeholder::Member(MemberUnraw::Named(ident))
                    }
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
                if let Placeholder::Member(member) = placeholder {
                    out += &member.to_string();
                }
                continue;
            }
            let bound = match spec.chars().next_back() {
                Some('?') => Trait::Debug,
                Some('o') => Trait::Octal,
                Some('x') => Trait::LowerHex,
                Some('X') => Trait::UpperHex,
                Some('p') => Trait::Pointer,
                Some('b') => Trait::Binary,
                Some('e') => Trait::LowerExp,
                Some('E') => Trait::UpperExp,
                Some(_) | None => Trait::Display,
            };
            if spec.contains(".*") {
                next_unnamed += 1;
            }
            let member = match placeholder {
                Placeholder::ImplicitPositional => {
                    let index = next_unnamed;
                    next_unnamed += 1;
                    infinite_recursive |= bound == Trait::Display && unnamed_self.contains(&index);
                    continue;
                }
                Placeholder::UserNamed(ident) => {
                    infinite_recursive |=
                        bound == Trait::Display && user_named_self.contains(&ident);
                    continue;
                }
                Placeholder::Member(member) => member,
            };
            let bonus_display = spec.is_empty();
            has_bonus_display |= bonus_display;
            infinite_recursive |= member == *"self" && bound == Trait::Display;
            let Some(&field) = member_index.get(&member) else {
                if let MemberUnraw::Unnamed(index) = &member {
                    infinite_recursive |=
                        bound == Trait::Display && unnamed_self.contains(&(index.index as usize));
                }
                out += &member.to_string();
                continue;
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
            while user_named_args.contains(&formatvar)
                || member_index.contains_key(&MemberUnraw::Named(formatvar.clone()))
            {
                formatvar = IdentUnraw::new(format_ident!("_{}", formatvar.to_string()));
            }
            formatvar.set_span(span);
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
    named_self: BTreeSet<IdentUnraw>,
    unnamed_self: BTreeSet<usize>,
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
        named_self: BTreeSet::new(),
        unnamed_self: BTreeSet::new(),
        first_unnamed: None,
    })
}

fn try_explicit_named_args(input: ParseStream) -> Result<FmtArguments> {
    let mut syn_full = None;
    let mut unnamed_index = 0usize;
    let mut args = FmtArguments {
        named: BTreeSet::new(),
        named_self: BTreeSet::new(),
        unnamed_self: BTreeSet::new(),
        first_unnamed: None,
    };

    while !input.is_empty() {
        input.parse::<Token![,]>()?;
        if input.is_empty() {
            break;
        }

        let named_ident =
            if input.peek(Ident::peek_any) && input.peek2(Token![=]) && !input.peek2(Token![==]) {
                let ident: IdentUnraw = input.parse()?;
                input.parse::<Token![=]>()?;
                args.named.insert(ident.clone());
                Some(ident)
            } else {
                None
            };

        let begin_expr = input.fork();
        let ahead = input.fork();
        if *syn_full.get_or_insert_with(is_syn_full) && ahead.parse::<Expr>().is_ok() {
            input.advance_to(&ahead);
        } else {
            scan_expr(input)?;
        }

        let expr_tokens = between(&begin_expr, input);
        if let Some(ident) = named_ident {
            if extra_arg_is_self(&expr_tokens) {
                args.named_self.insert(ident);
            }
        } else {
            if extra_arg_is_self(&expr_tokens) {
                args.unnamed_self.insert(unnamed_index);
            }
            if args.first_unnamed.is_none() {
                args.first_unnamed = Some(expr_tokens);
            }
            unnamed_index += 1;
        }
    }

    Ok(args)
}

fn fallback_explicit_named_args(input: ParseStream) -> Result<FmtArguments> {
    let mut args = FmtArguments {
        named: BTreeSet::new(),
        named_self: BTreeSet::new(),
        unnamed_self: BTreeSet::new(),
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

fn extra_arg_is_self(tokens: &TokenStream) -> bool {
    let mut iter = tokens.clone().into_iter();
    match (iter.next(), iter.next()) {
        (Some(TokenTree::Ident(ident)), None) => ident == "self",
        (Some(TokenTree::Group(group)), None) if group.delimiter() == Delimiter::Parenthesis => {
            extra_arg_is_self(&group.stream())
        }
        (Some(TokenTree::Punct(punct)), Some(rest)) if punct.as_char() == '&' => {
            let rest_tokens = iter::once(rest).chain(iter).collect();
            extra_arg_is_self(&rest_tokens)
        }
        _ => false,
    }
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
