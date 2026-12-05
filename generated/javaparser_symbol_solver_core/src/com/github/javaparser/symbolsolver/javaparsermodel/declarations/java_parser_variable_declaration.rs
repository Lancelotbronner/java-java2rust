use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demandParentNode;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator;
use javaparser_core::com::github::javaparser::ast::expr::variable_declaration_expr::VariableDeclarationExpr;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use java::util::Optional;

/// @author Federico Tomassetti
pub struct JavaParserVariableDeclaration {
	variable_declarator: VariableDeclarator,
	wrapped_node: VariableDeclarationExpr,
	type_solver: TypeSolver,
}

impl JavaParserVariableDeclaration {
	pub fn new(variable_declarator: &VariableDeclarator, type_solver: &TypeSolver) /* thrown(java.lang.IllegalArgumentException | java.lang.IllegalStateException) */ -> JavaParserVariableDeclaration {
		let mut self_ = JavaParserVariableDeclaration {
			variable_declarator: null,
			wrapped_node: null,
			type_solver: null,
		};

		if type_solver == null {
			return Err(IllegalArgumentException::new("typeSolver should not be null"));
		}
		self_.variableDeclarator = variable_declarator;
		self_.typeSolver = type_solver;
		if !(java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(variable_declarator))) {
			return Err(IllegalStateException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(variable_declarator).getClass().getCanonicalName()));
		}
		self_.wrappedNode = javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(variable_declarator) as VariableDeclarationExpr;
		self_
	}

	pub fn get_type(&self) -> ResolvedType {
		return JavaParserFacade::get(self.type_solver).convert(&self.variable_declarator.get_type(), self.wrapped_node);
	}

	pub fn get_name(&self) -> String {
		return self.variable_declarator.get_name().get_id();
	}

	pub fn is_variable(&self) -> bool {
		return true;
	}

	/// Returns the JavaParser node associated with this JavaParserFieldDeclaration.
	/// @return A visitable JavaParser node wrapped by this object.
	pub fn get_wrapped_node(&self) -> VariableDeclarationExpr {
		return self.wrapped_node;
	}

	pub fn get_variable_declarator(&self) -> VariableDeclarator {
		return self.variable_declarator;
	}

	pub fn to_string(&self) -> String {
		return "JavaParserVariableDeclaration{" + self.get_name() + "}";
	}

	pub fn to_ast(&self) -> Optional {
		return Optional::of(self.wrapped_node);
	}
}

impl ResolvedValueDeclaration for JavaParserVariableDeclaration {}

impl javaparser_core::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavaParserVariableDeclaration {}

impl javaparser_core::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavaParserVariableDeclaration {}