use super::{NodeId, sealed::AstNode as SealedAstNode};

/// A generated AST handle. Implementations are restricted to this crate.
pub trait AstNode: SealedAstNode {
    fn node_id(self) -> NodeId;

    /// Creates a typed wrapper after the caller has verified the node kind.
    ///
    /// # Safety
    ///
    /// `node_id` must refer to the concrete node type represented by `Self`.
    unsafe fn from_node_id_unchecked(node_id: NodeId) -> Self
    where
        Self: Sized;
}
