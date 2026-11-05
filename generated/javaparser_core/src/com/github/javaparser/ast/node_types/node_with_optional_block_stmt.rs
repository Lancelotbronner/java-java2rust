use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::stmt::block_stmt::BlockStmt;
use java::util::Optional;

/// A node with a body that is a BlockStmt, which is optional.
pub trait NodeWithOptionalBlockStmt<N: crate::com::github::javaparser::ast::node::Node> {
	fn get_body(&self) -> java::util::Optional;

	fn set_body(&self, block: &crate::com::github::javaparser::ast::stmt::block_stmt::BlockStmt) -> N;

	fn remove_body(&self) -> N;

	fn create_body(&self) -> crate::com::github::javaparser::ast::stmt::block_stmt::BlockStmt {
		let block: BlockStmt = BlockStmt::new();
		self.set_body(block);
		return block;
	}
}