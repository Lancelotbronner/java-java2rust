use javaparser_core::com::github::javaparser::ast::expr::type_pattern_expr::TypePatternExpr;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_symbol_declaration::JavaParserSymbolDeclaration;
use java::util::LinkedList;
use java::util::List;

/// @author Roger Howell
pub trait TypePatternSymbolDeclarator {
	fn get_symbol_declarations(&self) -> java::util::List;
}

pub struct TypePatternSymbolDeclarator {
	base: crate::com::github::javaparser::symbolsolver::javaparsermodel::declarators::abstract_symbol_declarator::AbstractSymbolDeclarator,
}

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::declarators::type_pattern_symbol_declarator::TypePatternSymbolDeclarator for TypePatternSymbolDeclarator {
	fn get_symbol_declarations(&self) -> java::util::List {
		let symbols: List = LinkedList::new();
		symbols.add(&JavaParserSymbolDeclaration::pattern_var(self.base.wrapped_node, self.base.type_solver));
		return symbols;
	}
}

impl TypePatternSymbolDeclarator {
	pub fn new(wrapped_node: &javaparser_core::com::github::javaparser::ast::expr::type_pattern_expr::TypePatternExpr, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarators::type_pattern_symbol_declarator::TypePatternSymbolDeclarator {
		let mut self_ = TypePatternSymbolDeclarator {
			base: AbstractSymbolDeclarator::new(wrapped_node, type_solver),
		};
		self_
	}
}

impl crate::com::github::javaparser::resolution::symbol_declarator::SymbolDeclarator for TypePatternSymbolDeclarator {}