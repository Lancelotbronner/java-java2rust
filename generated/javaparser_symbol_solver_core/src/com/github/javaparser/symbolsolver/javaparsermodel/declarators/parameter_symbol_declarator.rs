use javaparser_core::com::github::javaparser::ast::body::parameter::Parameter;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_symbol_declaration::JavaParserSymbolDeclaration;
use java::util::LinkedList;
use java::util::List;

/// @author Federico Tomassetti
pub trait ParameterSymbolDeclarator {
	fn get_symbol_declarations(&self) -> java::util::List;
}

pub struct ParameterSymbolDeclarator {
	base: crate::com::github::javaparser::symbolsolver::javaparsermodel::declarators::abstract_symbol_declarator::AbstractSymbolDeclarator,
}

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::declarators::parameter_symbol_declarator::ParameterSymbolDeclarator for ParameterSymbolDeclarator {
	fn get_symbol_declarations(&self) -> java::util::List {
		let symbols: List = LinkedList::new();
		symbols.add(&JavaParserSymbolDeclaration::parameter(self.base.wrapped_node, self.base.type_solver));
		return symbols;
	}
}

impl ParameterSymbolDeclarator {
	pub fn new(wrapped_node: &javaparser_core::com::github::javaparser::ast::body::parameter::Parameter, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarators::parameter_symbol_declarator::ParameterSymbolDeclarator {
		let mut self_ = ParameterSymbolDeclarator {
			base: AbstractSymbolDeclarator::new(wrapped_node, type_solver),
		};
		self_
	}
}

impl crate::com::github::javaparser::resolution::symbol_declarator::SymbolDeclarator for ParameterSymbolDeclarator {}