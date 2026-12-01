use convert_case::{Case, Casing};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use super::{
    ast_builder::enum_builders, ast_property::generate_property_for_enum,
    ast_visitor::should_visit_type, wasm_plugin_sdk::SDK_CRATE_PATH,
};
use crate::{
    output::{RawOutput, RustOutput, output_path},
    schema::{AstType, Schema},
    util::safe_ident,
};

pub(super) const PROVIDER_CRATE_PATH: &str = "swc_ecma_ast_provider";

pub fn wasm_accessors(schema: &Schema) -> [RawOutput; 4] {
    let builders = enum_builders(schema);
    let mut nodes = TokenStream::new();
    let mut variant_accessors = TokenStream::new();
    for ty in &schema.types {
        let ast = match ty {
            AstType::Struct(ast) => ast,
            AstType::Enum(ast) => {
                variant_accessors.extend(generate_property_for_enum(ast, schema));
                continue;
            }
            _ => continue,
        };
        let node = format_ident!("{}", ast.name);
        let snake = ast.name.to_case(Case::Snake);
        let builder = safe_ident(&snake);
        let export_builder = format_ident!("ast_build_{snake}");
        let fields = ast.fields.iter().map(|field| {
            let field_name = &field.name;
            let getter_name = field_name.to_case(Case::Snake);
            let getter = safe_ident(&getter_name);
            let arg = format_ident!("{field_name}");
            let setter = format_ident!("set_{}", arg);
            let field_ty = schema.types[field.type_id].repr_ident(schema);
            let export_getter = format_ident!("ast_{snake}_get_{}", getter);
            let export_setter = format_ident!("ast_{snake}_{}", setter);
            quote!(#arg: #field_ty, #getter => #export_getter, #setter => #export_setter;)
        });
        nodes.extend(quote! {
            wasm_node! { #node, #builder => #export_builder; #(#fields)* }
        });
    }

    let scalars = schema
        .scalar_enums
        .iter()
        .map(|scalar| format_ident!("{}", scalar.name));
    let handles = schema.types.iter().filter_map(|ty| match ty {
        AstType::Struct(_) | AstType::Enum(_) => Some(ty.repr_ident(schema)),
        _ => None,
    });
    let accessors = quote! {
        wasm_enum!(#(#scalars),*);
        #nodes
    };

    [
        RustOutput {
            path: output_path(PROVIDER_CRATE_PATH, "wasm_accessors"),
            tokens: quote! {
                #(impl NodeWire for #handles {})*
                #accessors
            },
        }
        .into(),
        RustOutput {
            path: output_path(SDK_CRATE_PATH, "wasm_accessors"),
            tokens: accessors,
        }
        .into(),
        RustOutput {
            path: output_path(SDK_CRATE_PATH, "wasm_ast_variants"),
            tokens: quote! {
                #![allow(clippy::too_many_arguments)]
                use crate::*;

                impl Ast<'_> {
                    #(#builders)*
                }
                #variant_accessors
            },
        }
        .into(),
        RustOutput {
            path: output_path(PROVIDER_CRATE_PATH, "wasm_walk"),
            tokens: wasm_walk(schema),
        }
        .into(),
    ]
}

fn wasm_walk(schema: &Schema) -> TokenStream {
    let arms = schema.types.iter().filter_map(|ty| {
        let AstType::Struct(ast) = ty else {
            return None;
        };
        let ty = format_ident!("{}", ast.name);
        let children: TokenStream = ast
            .fields
            .iter()
            .filter(|field| should_visit_type(field.type_id, schema))
            .map(|field| {
                let getter = safe_ident(&field.name.to_case(Case::Snake));
                walk_child(
                    &schema.types[field.type_id],
                    schema,
                    quote!(node.#getter(ast)),
                )
            })
            .collect();
        if children.is_empty() {
            return Some(quote!(NodeKind::#ty => {}));
        }
        Some(quote! {
            NodeKind::#ty => {
                let node = unsafe { #ty::from_node_id_unchecked(id) };
                #children
            }
        })
    });

    quote! {
        use swc_next_ecma_ast::{wasm_plugin::storage, *};

        pub(crate) fn walk(ast: &Ast<'_>, visit: &mut impl FnMut(NodeKind, NodeId)) {
            /// Dispatch on concrete nodes so each edge uses the same recursive loop.
            #[inline(never)]
            fn walk(ast: &Ast<'_>, id: NodeId, visit: &mut impl FnMut(NodeKind, NodeId)) {
                let kind = unsafe { storage::node_kind_unchecked(ast, id) };
                visit(kind, id);
                match kind {
                    #(#arms)*
                }
            }
            walk(ast, storage::root(ast), visit);
        }
    }
}

fn walk_child(ty: &AstType, schema: &Schema, node: TokenStream) -> TokenStream {
    match ty {
        AstType::Struct(_) | AstType::Enum(_) => quote!(walk(ast, #node.node_id(), visit);),
        AstType::Option(ty) => {
            let walk = walk_child(&schema.types[ty.inner_type_id], schema, quote!(child));
            quote! {
                if let Some(child) = #node {
                    #walk
                }
            }
        }
        AstType::SubRange(ty) => {
            let walk = walk_child(&schema.types[ty.inner_type_id], schema, quote!(child));
            quote! {
                for slot in #node.iter() {
                    let child = ast.get_node_in_sub_range(slot);
                    #walk
                }
            }
        }
        AstType::Primitive(_) => unreachable!("non-node field in Wasm walker"),
    }
}
