use javaparser_core::com::github::javaparser::ast::Node;
use javaparser_core::com::github::javaparser::ast::body::Parameter;
use javaparser_core::com::github::javaparser::resolution::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::model::Value;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedArrayType;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedType;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::JavaParserFacade;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::JavaParserFactory;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::LambdaExprContext;
use java::util::Optional;

/// @author Federico Tomassetti
pub struct JavaParserParameterDeclaration {
	wrapped_node: javaparser_core::com::github::javaparser::ast::body::parameter::Parameter,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
}

impl JavaParserParameterDeclaration {
	pub fn new(wrapped_node: &javaparser_core::com::github::javaparser::ast::body::parameter::Parameter, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_parameter_declaration::JavaParserParameterDeclaration {
		let mut self_ = JavaParserParameterDeclaration {
			wrapped_node: null,
			type_solver: null,
		};

		self_.wrappedNode = wrapped_node;
		self_.typeSolver = type_solver;
		self_
	}

	pub fn get_name(&self) -> java::lang::String {
		return self.wrapped_node.get_name().get_id();
	}

	pub fn is_variadic(&self) -> bool {
		return self.wrapped_node.is_var_args();
	}

	pub fn get_type(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if self.wrapped_node.get_type().is_unknown_type() && java::lang::instance_of::<LambdaExprContext>(JavaParserFactory::get_context(self.wrapped_node, self.type_solver)?) {
			let value: Optional = JavaParserFactory::get_context(self.wrapped_node, self.type_solver)?.solve_symbol_as_value(&self.wrapped_node.get_name_as_string());
			if value.isPresent() {
				return value.get().get_type();
			}
		}
		let mut res: ResolvedType = JavaParserFacade::get(self.type_solver).convert(&self.wrapped_node.get_type(), self.wrapped_node);
		if self.is_variadic() {
			res = ResolvedArrayType::new(res);
		}
		return res;
	}

	/// Returns the JavaParser node associated with this JavaParserParameterDeclaration.
	/// @return A visitable JavaParser node wrapped by this object.
	pub fn get_wrapped_node(&self) -> javaparser_core::com::github::javaparser::ast::body::parameter::Parameter {
		return self.wrapped_node;
	}

	pub fn to_ast(&self) -> java::util::Optional {
		return Optional::of(self.wrapped_node);
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration for JavaParserParameterDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration for JavaParserParameterDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavaParserParameterDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavaParserParameterDeclaration {}