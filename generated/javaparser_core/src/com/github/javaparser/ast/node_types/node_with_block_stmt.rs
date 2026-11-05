use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::stmt::block_stmt::BlockStmt;

/// A node with a body that is a BlockStmt.
pub trait NodeWithBlockStmt<N: crate::com::github::javaparser::ast::node::Node> {
	fn get_body(&self) -> crate::com::github::javaparser::ast::stmt::block_stmt::BlockStmt;

	fn set_body(&self, block: &crate::com::github::javaparser::ast::stmt::block_stmt::BlockStmt) -> N;

	fn create_body(&self) -> crate::com::github::javaparser::ast::stmt::block_stmt::BlockStmt {
		let block: BlockStmt = BlockStmt::new();
		self.set_body(block);
		return block;
	}
}