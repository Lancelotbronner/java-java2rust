use crate::com::github::javaparser::ast::node_types::*;
use java::lang::*;
use crate::com::github::javaparser::utils::utils::Utils::assertNonEmpty;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::expr::name_expr::NameExpr;
use crate::com::github::javaparser::ast::expr::simple_name::SimpleName;

/// A node with a name.
/// <p>
/// The main reason for this interface is to permit users to manipulate homogeneously all nodes with a getName method.
pub trait NodeWithSimpleName<N: Node> {
	fn get_name(&self) -> SimpleName;

	fn set_name(&self, name: &SimpleName) -> N;

	fn set_name(&self, name: &String) -> N {
		crate::com::github::javaparser::utils::utils::Utils::assert_non_empty(name)?;
		return self.set_name(SimpleName::new(name));
	}

	fn get_name_as_string(&self) -> String {
		return self.get_name().get_identifier();
	}

	fn get_name_as_expression(&self) -> NameExpr {
		return NameExpr::new(&self.get_name());
	}
}