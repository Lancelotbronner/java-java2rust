use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::expr::Expression;
use crate::com::github::javaparser::ast::type::Type;
use crate::com::github::javaparser::resolution::declarations::ResolvedReferenceTypeDeclaration;
use crate::com::github::javaparser::resolution::types::ResolvedType;

pub trait SymbolResolver {
	/// For a reference it would find the corresponding declaration.
	fn resolve_declaration<T>(&self, node: &com::github::javaparser::ast::node::Node, result_class: &/* Java */ java::lang::Class /**/) -> T;

	/// For types it would find the corresponding resolved types.
	fn to_resolved_type<T>(&self, javaparser_type: &com::github::javaparser::ast::type::type::Type, result_class: &/* Java */ java::lang::Class /**/) -> T;

	/// For an expression it would find the corresponding resolved type.
	fn calculate_type(&self, expression: &com::github::javaparser::ast::expr::expression::Expression) -> com::github::javaparser::resolution::types::resolved_type::ResolvedType;

	/// For a node it would find the corresponding reference type declaration.
	fn to_type_declaration(&self, node: &com::github::javaparser::ast::node::Node) -> com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
}