use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::ToTokens;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap as Map, BTreeSet as Set};
use syn::punctuated::Punctuated;
use syn::{parse_quote, GenericArgument, Generics, Ident, PathArguments, Token, Type, WhereClause};

pub struct ParamsInScope<'a> {
    names: Set<&'a Ident>,
    const_names: Set<&'a Ident>,
}

impl<'a> ParamsInScope<'a> {
    pub fn new(generics: &'a Generics) -> Self {
        ParamsInScope {
            names: generics.type_params().map(|param| &param.ident).collect(),
            const_names: generics.const_params().map(|param| &param.ident).collect(),
        }
    }

    pub fn intersects(&self, ty: &Type) -> bool {
        let mut found = false;
        crawl(self, ty, &mut found);
        found
    }
}

fn crawl(in_scope: &ParamsInScope, ty: &Type, found: &mut bool) {
    if let Type::Path(ty) = ty {
        if let Some(qself) = &ty.qself {
            crawl(in_scope, &qself.ty, found);
        } else {
            let front = ty.path.segments.first().unwrap();
            if front.arguments.is_none() && in_scope.names.contains(&front.ident) {
                *found = true;
            }
        }
        for segment in &ty.path.segments {
            if let PathArguments::AngleBracketed(arguments) = &segment.arguments {
                for arg in &arguments.args {
                    if const_arg_in_scope(in_scope, arg) {
                        *found = true;
                    }
                    if let GenericArgument::Type(ty) = arg {
                        crawl(in_scope, ty, found);
                    }
                }
            }
        }
    }
}

// Syn represents a bare const parameter in angle brackets as a Type::Path.
// A braced const parameter may instead be a verbatim expression without Syn's
// full feature. Inspect the single identifier without interpreting arbitrary
// const expressions or confusing a field's concrete type with a const name.
fn const_arg_in_scope(in_scope: &ParamsInScope, arg: &GenericArgument) -> bool {
    match arg {
        GenericArgument::Type(Type::Path(ty)) if ty.qself.is_none() => ty
            .path
            .get_ident()
            .is_some_and(|ident| in_scope.const_names.contains(ident)),
        GenericArgument::Const(expr) => {
            let mut tokens = expr.to_token_stream().into_iter();
            let token = match (tokens.next(), tokens.next()) {
                (Some(TokenTree::Group(group)), None) if group.delimiter() == Delimiter::Brace => {
                    let mut inner = group.stream().into_iter();
                    match (inner.next(), inner.next()) {
                        (Some(token), None) => token,
                        _ => return false,
                    }
                }
                (Some(token), None) => token,
                _ => return false,
            };
            match token {
                TokenTree::Ident(ident) => in_scope.const_names.contains(&ident),
                _ => false,
            }
        }
        _ => false,
    }
}

pub struct InferredBounds {
    bounds: Map<String, (Set<String>, Punctuated<TokenStream, Token![+]>)>,
    order: Vec<TokenStream>,
}

impl InferredBounds {
    pub fn new() -> Self {
        InferredBounds {
            bounds: Map::new(),
            order: Vec::new(),
        }
    }

    pub fn insert(&mut self, ty: impl ToTokens, bound: impl ToTokens) {
        let ty = ty.to_token_stream();
        let bound = bound.to_token_stream();
        let entry = self.bounds.entry(ty.to_string());
        if let Entry::Vacant(_) = entry {
            self.order.push(ty);
        }
        let (set, tokens) = entry.or_default();
        if set.insert(bound.to_string()) {
            tokens.push(bound);
        }
    }

    pub fn augment_where_clause(&self, generics: &Generics) -> WhereClause {
        let mut generics = generics.clone();
        let where_clause = generics.make_where_clause();
        for ty in &self.order {
            let (_set, bounds) = &self.bounds[&ty.to_string()];
            where_clause.predicates.push(parse_quote!(#ty: #bounds));
        }
        generics.where_clause.unwrap()
    }
}
