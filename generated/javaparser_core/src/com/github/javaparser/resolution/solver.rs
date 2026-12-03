use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::r#type::r#type::Type;
use crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration;
use crate::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration;
use crate::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use crate::com::github::javaparser::resolution::model::value::Value;
use crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::util::List;
use java::util::Optional;

pub trait Solver {
	fn solve_symbol(&self, name: &java::lang::String, context: &crate::com::github::javaparser::resolution::context::Context) -> crate::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;

	fn solve_symbol(&self, name: &java::lang::String, node: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;

	fn solve_symbol_as_value(&self, name: &java::lang::String, context: &crate::com::github::javaparser::resolution::context::Context) -> java::util::Optional;

	fn solve_symbol_as_value(&self, name: &java::lang::String, node: &crate::com::github::javaparser::ast::node::Node) -> java::util::Optional;

	fn solve_type(&self, name: &java::lang::String, context: &crate::com::github::javaparser::resolution::context::Context) -> crate::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;

	fn solve_type(&self, name: &java::lang::String, node: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;

	fn solve_method(&self, method_name: &java::lang::String, arguments_types: &java::util::List, context: &crate::com::github::javaparser::resolution::context::Context) -> crate::com::github::javaparser::resolution::method_usage::MethodUsage;

	fn solve_method(&self, method_name: &java::lang::String, arguments_types: &java::util::List, node: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::resolution::method_usage::MethodUsage;

	fn solve_type(&self, r#type: &crate::com::github::javaparser::ast::r#type::r#type::Type) -> crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration;

	fn solve_type_usage(&self, name: &java::lang::String, context: &crate::com::github::javaparser::resolution::context::Context) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;

	/// Solve any possible visible symbols including: fields, internal types, type variables, the type itself or its
	/// containers.
	/// <p>
	/// It should contain its own private fields but not inherited private fields.
	fn solve_symbol_in_type(&self, type_declaration: &crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration, name: &java::lang::String) -> crate::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;

	/// Try to solve a symbol just in the declaration, it does not delegate to the container.
	/// @deprecated Similarly to solveType this should eventually disappear as the symbol resolution logic should be more general
	/// and do not be specific to JavaParser classes like in this case.
	fn solve_type_in_type(&self, type_declaration: &crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration, name: &java::lang::String) -> crate::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;

	/// Convert a {@link Class} into the corresponding {@link ResolvedType}.
	/// @param clazz The class to be converted.
	/// @return The class resolved.
	fn class_to_resolved_type(&self, clazz: &java::lang::Class) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
}