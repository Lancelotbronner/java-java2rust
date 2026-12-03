use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration;
use java::util::Collections;
use java::util::List;

/// @author Federico Tomassetti
pub trait NoSymbolDeclarator {
	fn get_symbol_declarations(&self) -> java::util::List;
}

pub struct NoSymbolDeclarator<N> {
	base: crate::com::github::javaparser::symbolsolver::javaparsermodel::declarators::abstract_symbol_declarator::AbstractSymbolDeclarator,
}

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::declarators::no_symbol_declarator::NoSymbolDeclarator for NoSymbolDeclarator {
	fn get_symbol_declarations(&self) -> java::util::List { Collections::emptyList() }
}

impl<N> NoSymbolDeclarator {
	pub fn new(wrapped_node: N, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarators::no_symbol_declarator::NoSymbolDeclarator {
		let mut self_ = NoSymbolDeclarator {
			base: AbstractSymbolDeclarator::new(wrapped_node, type_solver),
		};
		self_
	}
}

impl<N> crate::com::github::javaparser::resolution::symbol_declarator::SymbolDeclarator for NoSymbolDeclarator<N> {}