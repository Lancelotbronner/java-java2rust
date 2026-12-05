use crate::com::github::javaparser::ast::node_types::*;
use java::lang::*;
use crate::com::github::javaparser::static_java_parser::StaticJavaParser::parseName;
use crate::com::github::javaparser::utils::utils::Utils::assertNonEmpty;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::expr::name::Name;

/// A node with a (qualified) name.
/// <p>
/// The main reason for this interface is to permit users to manipulate homogeneously all nodes with a getName method.
/// @since 2.0.1
pub trait NodeWithName<N: Node> {
	fn get_name(&self) -> Name;

	fn set_name(&self, name: &Name) -> N;

	fn set_name(&self, name: &String) -> N {
		crate::com::github::javaparser::utils::utils::Utils::assert_non_empty(name)?;
		return self.set_name(&crate::com::github::javaparser::static_java_parser::StaticJavaParser::parse_name(name));
	}

	fn get_name_as_string(&self) -> String {
		return self.get_name().as_string();
	}
}