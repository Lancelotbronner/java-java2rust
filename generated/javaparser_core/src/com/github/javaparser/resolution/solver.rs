use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::type::Type;
use crate::com::github::javaparser::resolution::declarations::ResolvedTypeDeclaration;
use crate::com::github::javaparser::resolution::declarations::ResolvedValueDeclaration;
use crate::com::github::javaparser::resolution::model::SymbolReference;
use crate::com::github::javaparser::resolution::model::Value;
use crate::com::github::javaparser::resolution::types::ResolvedType;
use java::util::List;
use java::util::Optional;

pub trait Solver {
	fn solve_symbol(&self, name: String, context: &com::github::javaparser::resolution::context::Context) -> com::github::javaparser::resolution::model::symbol_reference::SymbolReference;

	fn solve_symbol(&self, name: String, node: &com::github::javaparser::ast::node::Node) -> com::github::javaparser::resolution::model::symbol_reference::SymbolReference;

	fn solve_symbol_as_value(&self, name: String, context: &com::github::javaparser::resolution::context::Context) -> /* Java */ java::util::Optional /**/;

	fn solve_symbol_as_value(&self, name: String, node: &com::github::javaparser::ast::node::Node) -> /* Java */ java::util::Optional /**/;

	fn solve_type(&self, name: String, context: &com::github::javaparser::resolution::context::Context) -> com::github::javaparser::resolution::model::symbol_reference::SymbolReference;

	fn solve_type(&self, name: String, node: &com::github::javaparser::ast::node::Node) -> com::github::javaparser::resolution::model::symbol_reference::SymbolReference;

	fn solve_method(&self, method_name: String, arguments_types: Vec<com::github::javaparser::resolution::types::resolved_type::ResolvedType>, context: &com::github::javaparser::resolution::context::Context) -> com::github::javaparser::resolution::method_usage::MethodUsage;

	fn solve_method(&self, method_name: String, arguments_types: Vec<com::github::javaparser::resolution::types::resolved_type::ResolvedType>, node: &com::github::javaparser::ast::node::Node) -> com::github::javaparser::resolution::method_usage::MethodUsage;

	fn solve_type(&self, type_: &com::github::javaparser::ast::type::type::Type) -> com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration;

	fn solve_type_usage(&self, name: String, context: &com::github::javaparser::resolution::context::Context) -> com::github::javaparser::resolution::types::resolved_type::ResolvedType;

	/// Solve any possible visible symbols including: fields, internal types, type variables, the type itself or its
	/// containers.
	/// <p>
	/// It should contain its own private fields but not inherited private fields.
	fn solve_symbol_in_type(&self, type_declaration: &com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration, name: String) -> com::github::javaparser::resolution::model::symbol_reference::SymbolReference;

	/// Try to solve a symbol just in the declaration, it does not delegate to the container.
	/// @deprecated Similarly to solveType this should eventually disappear as the symbol resolution logic should be more general
	/// and do not be specific to JavaParser classes like in this case.
	fn solve_type_in_type(&self, type_declaration: &com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration, name: String) -> com::github::javaparser::resolution::model::symbol_reference::SymbolReference;

	/// Convert a {@link Class} into the corresponding {@link ResolvedType}.
	/// @param clazz The class to be converted.
	/// @return The class resolved.
	fn class_to_resolved_type(&self, clazz: &/* Java */ java::lang::Class /**/) -> com::github::javaparser::resolution::types::resolved_type::ResolvedType;
}