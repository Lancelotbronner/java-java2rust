use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarators::*;
use javaparser_core::com::github::javaparser::ast::body::parameter::Parameter;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_symbol_declaration::JavaParserSymbolDeclaration;
use java::util::LinkedList;
use java::util::List;

/// @author Federico Tomassetti
pub trait ParameterSymbolDeclarator {
	fn get_symbol_declarations(&self) -> List;
}

pub struct ParameterSymbolDeclarator {
	base: AbstractSymbolDeclarator,
}

impl ParameterSymbolDeclarator for ParameterSymbolDeclarator {
	fn get_symbol_declarations(&self) -> List {
		let symbols: List = LinkedList::new();
		symbols.add(&JavaParserSymbolDeclaration::parameter(self.base.wrapped_node, self.base.type_solver));
		return symbols;
	}
}

impl ParameterSymbolDeclarator {
	pub fn new(wrapped_node: &Parameter, type_solver: &TypeSolver) -> ParameterSymbolDeclarator {
		ParameterSymbolDeclarator {
			base: AbstractSymbolDeclarator::new(wrapped_node, type_solver),
		}
	}
}

impl javaparser_core::com::github::javaparser::resolution::symbol_declarator::SymbolDeclarator for ParameterSymbolDeclarator {}