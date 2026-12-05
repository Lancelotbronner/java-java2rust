use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::body::parameter::Parameter;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::model::value::Value;
use javaparser_core::com::github::javaparser::resolution::types::resolved_array_type::ResolvedArrayType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_factory::JavaParserFactory;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::lambda_expr_context::LambdaExprContext;
use java::util::Optional;

/// @author Federico Tomassetti
pub struct JavaParserParameterDeclaration {
	wrapped_node: Parameter,
	type_solver: TypeSolver,
}

impl JavaParserParameterDeclaration {
	pub fn new(wrapped_node: &Parameter, type_solver: &TypeSolver) -> JavaParserParameterDeclaration {
		let mut self_ = JavaParserParameterDeclaration {
			wrapped_node: null,
			type_solver: null,
		};

		self_.wrappedNode = wrapped_node;
		self_.typeSolver = type_solver;
		self_
	}

	pub fn get_name(&self) -> String {
		return self.wrapped_node.get_name().get_id();
	}

	pub fn is_variadic(&self) -> bool {
		return self.wrapped_node.is_var_args();
	}

	pub fn get_type(&self) -> ResolvedType {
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
	pub fn get_wrapped_node(&self) -> Parameter {
		return self.wrapped_node;
	}

	pub fn to_ast(&self) -> Optional {
		return Optional::of(self.wrapped_node);
	}
}

impl ResolvedParameterDeclaration for JavaParserParameterDeclaration {}

impl javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration for JavaParserParameterDeclaration {}

impl javaparser_core::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavaParserParameterDeclaration {}

impl javaparser_core::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavaParserParameterDeclaration {}