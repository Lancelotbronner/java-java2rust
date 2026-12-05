use crate::com::github::javaparser::resolution::*;
use java::lang::*;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::expr::expression::Expression;
use crate::com::github::javaparser::ast::r#type::r#type::Type;
use crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;

pub trait SymbolResolver {
	/// For a reference it would find the corresponding declaration.
	fn resolve_declaration<T>(&self, node: &Node, result_class: &Class) -> T;

	/// For types it would find the corresponding resolved types.
	fn to_resolved_type<T>(&self, javaparser_type: &Type, result_class: &Class) -> T;

	/// For an expression it would find the corresponding resolved type.
	fn calculate_type(&self, expression: &Expression) -> ResolvedType;

	/// For a node it would find the corresponding reference type declaration.
	fn to_type_declaration(&self, node: &Node) -> ResolvedReferenceTypeDeclaration;
}