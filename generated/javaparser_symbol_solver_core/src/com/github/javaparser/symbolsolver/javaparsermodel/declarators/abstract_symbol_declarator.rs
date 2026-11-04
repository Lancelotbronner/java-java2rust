use javaparser_core::com::github::javaparser::ast::Node;
use javaparser_core::com::github::javaparser::resolution::SymbolDeclarator;
use javaparser_core::com::github::javaparser::resolution::TypeSolver;

/// @author Federico Tomassetti
pub struct AbstractSymbolDeclarator<N> {
	wrapped_node: N,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
}

impl<N> AbstractSymbolDeclarator {
	pub fn new(wrapped_node: N, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarators::abstract_symbol_declarator::AbstractSymbolDeclarator {
		self.wrappedNode = wrapped_node;
		self.typeSolver = type_solver;
	}
}

impl<N> crate::com::github::javaparser::resolution::symbol_declarator::SymbolDeclarator for AbstractSymbolDeclarator<N> {}