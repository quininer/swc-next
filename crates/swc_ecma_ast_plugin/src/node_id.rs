mod ast_node;
mod sub_range;

pub use ast_node::AstNode;
pub use sub_range::*;
pub use swc_next_ecma_ast::{ExtraDataId, NodeId};

pub(crate) mod sealed {
    pub trait AstNode {}
    pub trait SubRangeNode {}
}
