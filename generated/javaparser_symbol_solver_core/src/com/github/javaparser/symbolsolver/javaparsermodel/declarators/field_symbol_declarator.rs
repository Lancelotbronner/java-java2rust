use javaparser_core::com::github::javaparser::ast::body::field_declaration::FieldDeclaration;
use javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_symbol_declaration::JavaParserSymbolDeclaration;
use java::util::LinkedList;
use java::util::List;

/// @author Federico Tomassetti
pub trait FieldSymbolDeclarator {
	fn get_symbol_declarations(&self) -> java::util::List;
}

pub struct FieldSymbolDeclarator {
	base: crate::com::github::javaparser::symbolsolver::javaparsermodel::declarators::abstract_symbol_declarator::AbstractSymbolDeclarator,
}

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::declarators::field_symbol_declarator::FieldSymbolDeclarator for FieldSymbolDeclarator {
	fn get_symbol_declarations(&self) -> java::util::List {
		let symbols: List = LinkedList::new();
		for v in self.base.wrapped_node.get_variables() {
			symbols.add(&JavaParserSymbolDeclaration::field(v, self.base.type_solver));
		}
		return symbols;
	}
}

impl FieldSymbolDeclarator {
	pub fn new(wrapped_node: &javaparser_core::com::github::javaparser::ast::body::field_declaration::FieldDeclaration, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarators::field_symbol_declarator::FieldSymbolDeclarator {
		let mut self_ = FieldSymbolDeclarator {
			base: AbstractSymbolDeclarator::new(wrapped_node, type_solver),
		};
		self_
	}
}

impl crate::com::github::javaparser::resolution::symbol_declarator::SymbolDeclarator for FieldSymbolDeclarator {}