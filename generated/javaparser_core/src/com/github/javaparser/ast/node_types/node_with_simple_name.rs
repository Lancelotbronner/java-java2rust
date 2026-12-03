use crate::com::github::javaparser::utils::utils::Utils::assertNonEmpty;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::expr::name_expr::NameExpr;
use crate::com::github::javaparser::ast::expr::simple_name::SimpleName;

/// A node with a name.
/// <p>
/// The main reason for this interface is to permit users to manipulate homogeneously all nodes with a getName method.
pub trait NodeWithSimpleName<N: crate::com::github::javaparser::ast::node::Node> {
	fn get_name(&self) -> crate::com::github::javaparser::ast::expr::simple_name::SimpleName;

	fn set_name(&self, name: &crate::com::github::javaparser::ast::expr::simple_name::SimpleName) -> N;

	fn set_name(&self, name: &java::lang::String) -> N {
		crate::com::github::javaparser::utils::utils::Utils::assert_non_empty(name)?;
		return self.set_name(SimpleName::new(name));
	}

	fn get_name_as_string(&self) -> java::lang::String {
		return self.get_name().get_identifier();
	}

	fn get_name_as_expression(&self) -> crate::com::github::javaparser::ast::expr::name_expr::NameExpr {
		return NameExpr::new(&self.get_name());
	}
}