use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarators::*;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration;
use java::util::Collections;
use java::util::List;

/// @author Federico Tomassetti
pub trait NoSymbolDeclarator {
	fn get_symbol_declarations(&self) -> List;
}

pub struct NoSymbolDeclarator<N> {
	base: AbstractSymbolDeclarator,
}

impl NoSymbolDeclarator for NoSymbolDeclarator {
	fn get_symbol_declarations(&self) -> List { Collections::emptyList() }
}

impl<N> NoSymbolDeclarator {
	pub fn new(wrapped_node: N, type_solver: &TypeSolver) -> NoSymbolDeclarator {
		NoSymbolDeclarator {
			base: AbstractSymbolDeclarator::new(wrapped_node, type_solver),
		}
	}
}

impl<N> javaparser_core::com::github::javaparser::resolution::symbol_declarator::SymbolDeclarator for NoSymbolDeclarator<N> {}