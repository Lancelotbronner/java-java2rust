use crate::com::github::javaparser::ast::node_types::*;
use java::lang::*;
use crate::com::github::javaparser::utils::utils::Utils::assertNonEmpty;
use crate::com::github::javaparser::ast::node::Node;

pub trait NodeWithIdentifier<N: Node> {
	fn get_identifier(&self) -> String;

	fn set_identifier(&self, identifier: &String) -> N;

	fn get_id(&self) -> String {
		return self.get_identifier();
	}

	fn set_id(&self, identifier: &String) -> N {
		crate::com::github::javaparser::utils::utils::Utils::assert_non_empty(identifier)?;
		return self.set_identifier(identifier);
	}
}