use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;

/// Allows for an implementing declaration type to support solving for field <i>(symbol)</i> usage.
pub trait SymbolResolutionCapability {
	/// @param name Field / symbol name.
	/// @param typeSolver Symbol solver to resolve type usage.
	/// @return Symbol reference of the resolved value.
	fn solve_symbol(&self, name: &java::lang::String, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
}