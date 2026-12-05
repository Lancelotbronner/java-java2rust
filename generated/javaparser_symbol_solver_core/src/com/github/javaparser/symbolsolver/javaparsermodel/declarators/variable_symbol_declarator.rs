use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarators::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::ast::body::field_declaration::FieldDeclaration;
use javaparser_core::com::github::javaparser::ast::expr::variable_declaration_expr::VariableDeclarationExpr;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_symbol_declaration::JavaParserSymbolDeclaration;
use java::util::ArrayList;
use java::util::List;
use java::util::stream::Collectors;

/// @author Federico Tomassetti
pub trait VariableSymbolDeclarator {
	fn get_symbol_declarations(&self) -> List;
}

pub struct VariableSymbolDeclarator {
	base: AbstractSymbolDeclarator,
}

impl VariableSymbolDeclarator for VariableSymbolDeclarator {
	fn get_symbol_declarations(&self) -> List {
		let variables: List = self.base.wrapped_node.get_variables().stream().map(|v| JavaParserSymbolDeclaration::local_var(v, self.base.type_solver)).collect(&Collectors::toCollection(ArrayList::new));
		//        // FIXME: This returns ALL PatternExpr, regardless of whether it is in scope or not.
		//        List<JavaParserSymbolDeclaration> patterns = wrappedNode.getVariables()
		//                .stream()
		//                .filter(variableDeclarator -> variableDeclarator.getInitializer().isPresent())
		//                .map(variableDeclarator -> variableDeclarator.getInitializer().get())
		//                .map(expression -> expression.findAll(PatternExpr.class))
		//                .flatMap(Collection::stream)
		//                .map(v -> JavaParserSymbolDeclaration.patternVar(v, typeSolver))
		//                .collect(Collectors.toCollection(ArrayList::new));
		let all: List = ArrayList::new(variables);
		return all;
	}
}

impl VariableSymbolDeclarator {
	pub fn new(wrapped_node: &VariableDeclarationExpr, type_solver: &TypeSolver) -> VariableSymbolDeclarator {
		wrapped_node.get_parent_node().ifPresent(|p| {
			if java::lang::instance_of::<FieldDeclaration>(p) {
				return Err(IllegalArgumentException::new());
			}
		});
		VariableSymbolDeclarator {
			base: AbstractSymbolDeclarator::new(wrapped_node, type_solver),
		}
	}
}

impl javaparser_core::com::github::javaparser::resolution::symbol_declarator::SymbolDeclarator for VariableSymbolDeclarator {}