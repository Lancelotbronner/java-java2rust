use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::expr::expression::Expression;
use crate::com::github::javaparser::ast::r#type::r#type::Type;
use crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;

pub trait SymbolResolver {
	/// For a reference it would find the corresponding declaration.
	fn resolve_declaration<T>(&self, node: &crate::com::github::javaparser::ast::node::Node, result_class: &java::lang::Class) -> T;

	/// For types it would find the corresponding resolved types.
	fn to_resolved_type<T>(&self, javaparser_type: &crate::com::github::javaparser::ast::r#type::r#type::Type, result_class: &java::lang::Class) -> T;

	/// For an expression it would find the corresponding resolved type.
	fn calculate_type(&self, expression: &crate::com::github::javaparser::ast::expr::expression::Expression) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;

	/// For a node it would find the corresponding reference type declaration.
	fn to_type_declaration(&self, node: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
}