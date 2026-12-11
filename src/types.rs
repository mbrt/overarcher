//! Renders rustdoc types as Rust text, for the impls whose source span has no
//! `impl` text, such as the impls that a macro generates.

use rustdoc_types::{GenericArg, GenericArgs, Impl, Path, Type};

/// `impl Trait<Args> for Type`, from the rustdoc data of an impl.
pub fn impl_header(imp: &Impl) -> String {
    let unsafety = if imp.is_unsafe { "unsafe " } else { "" };
    let negative = if imp.is_negative { "!" } else { "" };
    match &imp.trait_ {
        Some(trait_) => format!(
            "{unsafety}impl {negative}{} for {}",
            path(trait_),
            ty(&imp.for_)
        ),
        None => format!("{unsafety}impl {}", ty(&imp.for_)),
    }
}

fn ty(ty_: &Type) -> String {
    match ty_ {
        Type::ResolvedPath(p) => path(p),
        Type::DynTrait(dyn_trait) => {
            let traits: Vec<String> = dyn_trait
                .traits
                .iter()
                .map(|poly| path(&poly.trait_))
                .collect();
            format!("dyn {}", traits.join(" + "))
        }
        Type::Generic(name) | Type::Primitive(name) => name.clone(),
        Type::FunctionPointer(_) => "fn(..)".to_owned(),
        Type::Tuple(types) => {
            let types: Vec<String> = types.iter().map(ty).collect();
            format!("({})", types.join(", "))
        }
        Type::Slice(inner) => format!("[{}]", ty(inner)),
        Type::Array { type_, len } => format!("[{}; {len}]", ty(type_)),
        Type::Pat { type_, .. } => ty(type_),
        Type::ImplTrait(_) => "impl ..".to_owned(),
        Type::Infer => "_".to_owned(),
        Type::RawPointer { is_mutable, type_ } => {
            let kind = if *is_mutable { "mut" } else { "const" };
            format!("*{kind} {}", ty(type_))
        }
        Type::BorrowedRef {
            lifetime,
            is_mutable,
            type_,
        } => {
            let lifetime = lifetime
                .as_ref()
                .map(|l| format!("{l} "))
                .unwrap_or_default();
            let mutable = if *is_mutable { "mut " } else { "" };
            format!("&{lifetime}{mutable}{}", ty(type_))
        }
        Type::QualifiedPath {
            name,
            self_type,
            trait_,
            ..
        } => match trait_ {
            Some(trait_) => format!("<{} as {}>::{name}", ty(self_type), path(trait_)),
            None => format!("{}::{name}", ty(self_type)),
        },
    }
}

fn path(p: &Path) -> String {
    let args = match p.args.as_deref() {
        None => String::new(),
        Some(GenericArgs::AngleBracketed { args, constraints }) => {
            let mut parts: Vec<String> = args
                .iter()
                .map(|arg| match arg {
                    GenericArg::Lifetime(lifetime) => lifetime.clone(),
                    GenericArg::Type(t) => ty(t),
                    GenericArg::Const(constant) => constant.expr.clone(),
                    GenericArg::Infer => "_".to_owned(),
                })
                .collect();
            parts.extend(constraints.iter().map(|c| format!("{} = ..", c.name)));
            if parts.is_empty() {
                String::new()
            } else {
                format!("<{}>", parts.join(", "))
            }
        }
        Some(GenericArgs::Parenthesized { inputs, output }) => {
            let inputs: Vec<String> = inputs.iter().map(ty).collect();
            let output = output
                .as_ref()
                .map(|o| format!(" -> {}", ty(o)))
                .unwrap_or_default();
            format!("({}){output}", inputs.join(", "))
        }
        Some(GenericArgs::ReturnTypeNotation) => "(..)".to_owned(),
    };
    format!("{}{args}", p.path)
}
