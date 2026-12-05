use crate::com::github::javaparser::ast::node_types::*;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::stmt::block_stmt::BlockStmt;

/// A node with a body that is a BlockStmt.
pub trait NodeWithBlockStmt<N: Node> {
	fn get_body(&self) -> BlockStmt;

	fn set_body(&self, block: &BlockStmt) -> N;

	fn create_body(&self) -> BlockStmt {
		let block: BlockStmt = BlockStmt::new();
		self.set_body(block);
		return block;
	}
}