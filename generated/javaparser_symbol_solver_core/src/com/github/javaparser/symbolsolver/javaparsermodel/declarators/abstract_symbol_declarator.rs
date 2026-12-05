use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarators::*;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::resolution::symbol_declarator::SymbolDeclarator;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;

/// @author Federico Tomassetti
pub struct AbstractSymbolDeclarator<N> {
	wrapped_node: N,
	type_solver: TypeSolver,
}

impl<N> AbstractSymbolDeclarator {
	pub fn new(wrapped_node: N, type_solver: &TypeSolver) -> AbstractSymbolDeclarator {
		let mut self_ = AbstractSymbolDeclarator {
			wrapped_node: null,
			type_solver: null,
		};

		self_.wrappedNode = wrapped_node;
		self_.typeSolver = type_solver;
		self_
	}
}

impl<N> SymbolDeclarator for AbstractSymbolDeclarator<N> {}