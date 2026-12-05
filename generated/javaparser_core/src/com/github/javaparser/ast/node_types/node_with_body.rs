use crate::com::github::javaparser::ast::node_types::*;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::stmt::block_stmt::BlockStmt;
use crate::com::github::javaparser::ast::stmt::empty_stmt::EmptyStmt;
use crate::com::github::javaparser::ast::stmt::statement::Statement;

pub trait NodeWithBody<N: Node> {
	fn get_body(&self) -> Statement;

	fn set_body(&self, body: &Statement) -> N;

	fn create_block_statement_as_body(&self) -> BlockStmt {
		let b: BlockStmt = BlockStmt::new();
		self.set_body(b);
		return b;
	}

	/// @return true if the body is an {@link EmptyStmt} or an empty {@link BlockStmt}
	fn has_empty_body(&self) -> bool {
		let body: Statement = self.get_body();
		return body.to_block_stmt().map(|bs| bs.is_empty()).orElse(&body.is_empty_stmt());
	}
}