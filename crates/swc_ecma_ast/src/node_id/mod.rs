mod ast_node;
mod extra_data;
mod extra_data_id;
mod node;
mod optional_index;
mod sub_range;

pub use ast_node::AstNode;
pub(crate) use extra_data::{ExtraData, ExtraDataUnit};
pub use extra_data_id::ExtraDataId;
pub use node::*;
pub use sub_range::*;

// Restrict AST handles and node-list entries to supported types.
pub(crate) mod sealed {
    pub trait AstNode {}

    pub trait SubRangeNode {}
}
