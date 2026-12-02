//! What a top-level item is for the `item-order` rule, read from its
//! syntax tree.

use syn::{Item, Type};

/// What a top-level item is, as far as the order of items goes, with the
/// name it declares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Kind {
    /// A struct, enum, union, trait or type alias, and its name.
    Type(String),
    /// A free function and its name.
    Fn(String),
    /// An `impl` block without a trait, and the last name of the type it is
    /// for, when the type has one.
    InherentImpl(Option<String>),
    /// An `impl` block of a trait, and the last name of the type it is
    /// for, when the type has one.
    TraitImpl(Option<String>),
    /// A `use` declaration, which names items without using them.
    Use,
    /// A macro call in the place of an item, such as `link!(..)`. Clippy
    /// orders the items it expands to, not the call.
    MacroCall,
    /// Any other item: a constant, a static, a macro definition, a module,
    /// an `extern crate` or an `extern` block.
    Other,
}

impl Kind {
    /// What `item` is and the name it declares.
    pub(super) fn of(item: &Item) -> Self {
        let named = |ident: &syn::Ident| ident.to_string();
        match item {
            Item::Struct(item) => Self::Type(named(&item.ident)),
            Item::Enum(item) => Self::Type(named(&item.ident)),
            Item::Union(item) => Self::Type(named(&item.ident)),
            Item::Trait(item) => Self::Type(named(&item.ident)),
            Item::TraitAlias(item) => Self::Type(named(&item.ident)),
            Item::Type(item) => Self::Type(named(&item.ident)),
            Item::Fn(item) => Self::Fn(named(&item.sig.ident)),
            Item::Impl(item) => {
                let of = Self::type_name(&item.self_ty);
                match item.trait_ {
                    None => Self::InherentImpl(of),
                    Some(_) => Self::TraitImpl(of),
                }
            }
            Item::Use(_) => Self::Use,
            Item::Macro(item) if item.ident.is_none() => Self::MacroCall,
            Item::Const(_)
            | Item::ExternCrate(_)
            | Item::ForeignMod(_)
            | Item::Macro(_)
            | Item::Mod(_)
            | Item::Static(_)
            | Item::Verbatim(_)
            | _ => Self::Other,
        }
    }

    /// The last name of the type an `impl` block is for.
    fn type_name(ty: &Type) -> Option<String> {
        match ty {
            Type::Path(path) => {
                path.path.segments.last().map(|last| last.ident.to_string())
            }
            Type::Reference(reference) => Self::type_name(&reference.elem),
            Type::Paren(paren) => Self::type_name(&paren.elem),
            Type::Group(group) => Self::type_name(&group.elem),
            Type::Array(_)
            | Type::FnPtr(_)
            | Type::ImplTrait(_)
            | Type::Infer(_)
            | Type::Macro(_)
            | Type::Never(_)
            | Type::Ptr(_)
            | Type::Slice(_)
            | Type::TraitObject(_)
            | Type::Tuple(_)
            | Type::Verbatim(_)
            | _ => None,
        }
    }

    /// The name a type or a free function declares.
    pub(super) fn declared_name(&self) -> Option<&str> {
        match self {
            Self::Type(name) | Self::Fn(name) => Some(name),
            Self::InherentImpl(_)
            | Self::TraitImpl(_)
            | Self::Use
            | Self::MacroCall
            | Self::Other => None,
        }
    }
}
