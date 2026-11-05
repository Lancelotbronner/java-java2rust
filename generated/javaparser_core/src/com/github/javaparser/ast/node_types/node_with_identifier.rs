use crate::com::github::javaparser::utils::utils::Utils::assertNonEmpty;
use crate::com::github::javaparser::ast::node::Node;

pub trait NodeWithIdentifier<N: crate::com::github::javaparser::ast::node::Node> {
	fn get_identifier(&self) -> java::lang::String;

	fn set_identifier(&self, identifier: &java::lang::String) -> N;

	fn get_id(&self) -> java::lang::String {
		return self.get_identifier();
	}

	fn set_id(&self, identifier: &java::lang::String) -> N {
		crate::com::github::javaparser::utils::utils::Utils::assert_non_empty(identifier)?;
		return self.set_identifier(identifier);
	}
}