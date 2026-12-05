use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarators::*;
use javaparser_core::com::github::javaparser::ast::expr::type_pattern_expr::TypePatternExpr;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_symbol_declaration::JavaParserSymbolDeclaration;
use java::util::LinkedList;
use java::util::List;

/// @author Roger Howell
pub trait TypePatternSymbolDeclarator {
	fn get_symbol_declarations(&self) -> List;
}

pub struct TypePatternSymbolDeclarator {
	base: AbstractSymbolDeclarator,
}

impl TypePatternSymbolDeclarator for TypePatternSymbolDeclarator {
	fn get_symbol_declarations(&self) -> List {
		let symbols: List = LinkedList::new();
		symbols.add(&JavaParserSymbolDeclaration::pattern_var(self.base.wrapped_node, self.base.type_solver));
		return symbols;
	}
}

impl TypePatternSymbolDeclarator {
	pub fn new(wrapped_node: &TypePatternExpr, type_solver: &TypeSolver) -> TypePatternSymbolDeclarator {
		TypePatternSymbolDeclarator {
			base: AbstractSymbolDeclarator::new(wrapped_node, type_solver),
		}
	}
}

impl javaparser_core::com::github::javaparser::resolution::symbol_declarator::SymbolDeclarator for TypePatternSymbolDeclarator {}