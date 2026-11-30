//! Inspect the attributes at a syntax boundary without evaluating Cargo cfgs.

use syn::{Attribute, Expr, ImplItem, Item, TraitItem};

pub(super) fn conditional(attrs: &[Attribute]) -> Option<&Attribute> {
    attrs.iter().find(|attr| {
        let path = attr.path();
        path.is_ident("cfg") || path.is_ident("cfg_attr") || path.is_ident("test")
    })
}

macro_rules! attrs {
    ($node:ident, $kind:ident, $($variant:ident),+ $(,)?) => {
        match $node {
            $($kind::$variant(node) => &node.attrs,)+
            _ => &[],
        }
    };
}

pub(super) fn item(node: &Item) -> &[Attribute] {
    attrs!(
        node,
        Item,
        Const,
        Enum,
        ExternCrate,
        Fn,
        ForeignMod,
        Impl,
        Macro,
        Mod,
        Static,
        Struct,
        Trait,
        TraitAlias,
        Type,
        Union,
        Use,
    )
}

pub(super) fn expr(node: &Expr) -> &[Attribute] {
    attrs!(
        node, Expr, Array, Assign, Async, Await, Binary, Block, Break, Call, Cast, Closure, Const,
        Continue, Field, ForLoop, Group, If, Index, Infer, Let, Lit, Loop, Macro, Match,
        MethodCall, Paren, Path, Range, RawAddr, Reference, Repeat, Return, Struct, Try, TryBlock,
        Tuple, Unary, Unsafe, While, Yield,
    )
}

pub(super) fn impl_item(node: &ImplItem) -> &[Attribute] {
    attrs!(node, ImplItem, Const, Fn, Type, Macro)
}

pub(super) fn trait_item(node: &TraitItem) -> &[Attribute] {
    attrs!(node, TraitItem, Const, Fn, Type, Macro)
}
