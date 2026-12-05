use crate::com::github::javaparser::ast::node_types::*;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::stmt::block_stmt::BlockStmt;
use java::util::Optional;

/// A node with a body that is a BlockStmt, which is optional.
pub trait NodeWithOptionalBlockStmt<N: Node> {
	fn get_body(&self) -> Optional;

	fn set_body(&self, block: &BlockStmt) -> N;

	fn remove_body(&self) -> N;

	fn create_body(&self) -> BlockStmt {
		let block: BlockStmt = BlockStmt::new();
		self.set_body(block);
		return block;
	}
}