use javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demandParentNode;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::body::parameter::Parameter;
use javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator;
use javaparser_core::com::github::javaparser::ast::expr::type_pattern_expr::TypePatternExpr;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;

/// This should not be used to represent fields of parameters.
/// Eventually this should be renamed in JavaParserVariableDeclaration.
/// @author Federico Tomassetti
pub struct JavaParserSymbolDeclaration;

impl JavaParserSymbolDeclaration {
	pub fn field(wrapped_node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_field_declaration::JavaParserFieldDeclaration {
		return JavaParserFieldDeclaration::new(wrapped_node, type_solver);
	}

	pub fn parameter(parameter: &javaparser_core::com::github::javaparser::ast::body::parameter::Parameter, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_parameter_declaration::JavaParserParameterDeclaration {
		return JavaParserParameterDeclaration::new(parameter, type_solver);
	}

	pub fn local_var(variable_declarator: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_variable_declaration::JavaParserVariableDeclaration {
		return JavaParserVariableDeclaration::new(variable_declarator, type_solver);
	}

	pub fn pattern_var(type_pattern_expr: &javaparser_core::com::github::javaparser::ast::expr::type_pattern_expr::TypePatternExpr, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_type_pattern_declaration::JavaParserTypePatternDeclaration {
		return JavaParserTypePatternDeclaration::new(type_pattern_expr, type_solver);
	}

	pub fn get_param_pos(parameter: &javaparser_core::com::github::javaparser::ast::body::parameter::Parameter) -> i32 {
		let mut pos: i32 = 0;
		for node in javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(parameter).get_child_nodes() {
			if node == parameter {
				return pos;
			}
			if java::lang::instance_of::<Parameter>(node) {
				pos += 1;
			}
		}
		return pos;
	}

	fn new() -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_symbol_declaration::JavaParserSymbolDeclaration {
		let mut self_ = JavaParserSymbolDeclaration;
	// This private constructor is used to hide the public one
		self_
	}
}