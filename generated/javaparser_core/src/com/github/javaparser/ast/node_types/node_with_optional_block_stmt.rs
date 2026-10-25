use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::stmt::BlockStmt;
use java::util::Optional;

/// A node with a body that is a BlockStmt, which is optional.
pub trait NodeWithOptionalBlockStmt<N: com::github::javaparser::ast::node::Node> {
	fn get_body(&self) -> /* Java */ java::util::Optional /**/;

	fn set_body(&self, block: &com::github::javaparser::ast::stmt::block_stmt::BlockStmt) -> N;

	fn remove_body(&self) -> N;

	fn create_body(&self) -> com::github::javaparser::ast::stmt::block_stmt::BlockStmt {
		let block: BlockStmt = BlockStmt::new();
		self.set_body(block);
		return block;
	}
}