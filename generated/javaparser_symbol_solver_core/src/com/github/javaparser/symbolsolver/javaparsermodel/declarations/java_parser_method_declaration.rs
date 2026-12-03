use javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demandParentNode;
use javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr;
use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::symbol_resolver::SymbolResolver;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::java_symbol_solver::JavaSymbolSolver;
use crate::com::github::javaparser::symbolsolver::core::resolution::type_variable_resolution_capability::TypeVariableResolutionCapability;
use crate::com::github::javaparser::symbolsolver::declarations::common::method_declaration_common_logic::MethodDeclarationCommonLogic;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_factory::JavaParserFactory;
use java::util::List;
use java::util::Optional;
use java::util::stream::Collectors;

/// @author Federico Tomassetti
pub struct JavaParserMethodDeclaration {
	wrapped_node: javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
}

impl JavaParserMethodDeclaration {
	pub fn new(wrapped_node: &javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_method_declaration::JavaParserMethodDeclaration {
		let mut self_ = JavaParserMethodDeclaration {
			wrapped_node: null,
			type_solver: null,
		};

		self_.wrappedNode = wrapped_node;
		self_.typeSolver = type_solver;
		self_
	}

	pub fn to_string(&self) -> java::lang::String {
		return "JavaParserMethodDeclaration{" + "wrappedNode=" + self.wrapped_node + ", typeSolver=" + self.type_solver + '}';
	}

	pub fn declaring_type(&self) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration {
		if java::lang::instance_of::<ObjectCreationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(self.wrapped_node)) {
			let parent_node: ObjectCreationExpr = javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(self.wrapped_node) as ObjectCreationExpr;
			return JavaParserAnonymousClassDeclaration::new(parent_node, self.type_solver);
		}
		// return wrappedNode.getSymbolResolver().toTypeDeclaration(wrappedNode);
		return self.symbol_resolver(self.type_solver).to_type_declaration(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(self.wrapped_node));
	}

	fn symbol_resolver(&self, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> javaparser_core::com::github::javaparser::resolution::symbol_resolver::SymbolResolver {
		return JavaSymbolSolver::new(type_solver);
	}

	pub fn get_return_type(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return JavaParserFacade::get(self.type_solver).convert(&self.wrapped_node.get_type(), &self.get_context());
	}

	pub fn get_number_of_params(&self) -> i32 {
		return self.wrapped_node.get_parameters().size();
	}

	pub fn get_param(&self, i: i32) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration {
		if i < 0 || i >= self.get_number_of_params() {
			return Err(IllegalArgumentException::new(&String::format("No param with index %d. Number of params: %d", i, &self.get_number_of_params())));
		}
		return JavaParserParameterDeclaration::new(&self.wrapped_node.get_parameters().get(i), self.type_solver);
	}

	pub fn get_usage(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage {
		return Err(UnsupportedOperationException::new());
	}

	pub fn resolve_type_variables(&self, context: &javaparser_core::com::github::javaparser::resolution::context::Context, parameter_types: &java::util::List) -> javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage {
		return MethodDeclarationCommonLogic::new(self, self.type_solver).resolve_type_variables(context, parameter_types)?;
	}

	fn get_context(&self) -> javaparser_core::com::github::javaparser::resolution::context::Context {
		return JavaParserFactory::get_context(self.wrapped_node, self.type_solver)?;
	}

	pub fn is_abstract(&self) -> bool {
		return !self.wrapped_node.get_body().isPresent();
	}

	pub fn get_name(&self) -> java::lang::String {
		return self.wrapped_node.get_name().get_id();
	}

	pub fn get_type_parameters(&self) -> java::util::List {
		return self.wrappedNode.get_type_parameters().stream().map(|ast_tp| JavaParserTypeParameter::new(ast_tp, self.type_solver)).collect(&Collectors::toList());
	}

	pub fn is_default_method(&self) -> bool {
		return self.wrapped_node.is_default();
	}

	pub fn is_static(&self) -> bool {
		return self.wrapped_node.is_static();
	}

	/// Returns the JavaParser node associated with this JavaParserMethodDeclaration.
	/// @return A visitable JavaParser node wrapped by this object.
	pub fn get_wrapped_node(&self) -> javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration {
		return self.wrapped_node;
	}

	pub fn access_specifier(&self) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier {
		return self.wrapped_node.get_access_specifier();
	}

	pub fn get_number_of_specified_exceptions(&self) -> i32 {
		return self.wrapped_node.get_thrown_exceptions().size();
	}

	pub fn get_specified_exception(&self, index: i32) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if index < 0 || index >= self.get_number_of_specified_exceptions() {
			return Err(IllegalArgumentException::new(&String::format("No exception with index %d. Number of exceptions: %d", index, &self.get_number_of_specified_exceptions())));
		}
		return JavaParserFacade::get(self.type_solver).convert(&self.wrapped_node.get_thrown_exceptions().get(index), self.wrapped_node);
	}

	pub fn to_ast(&self) -> java::util::Optional {
		return Optional::of(self.wrapped_node);
	}

	pub fn to_descriptor(&self) -> java::lang::String {
		return self.wrapped_node.to_descriptor();
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration for JavaParserMethodDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_method_like_declaration::ResolvedMethodLikeDeclaration for JavaParserMethodDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavaParserMethodDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavaParserMethodDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for JavaParserMethodDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::has_access_specifier::HasAccessSpecifier for JavaParserMethodDeclaration {}

impl crate::com::github::javaparser::symbolsolver::core::resolution::type_variable_resolution_capability::TypeVariableResolutionCapability for JavaParserMethodDeclaration {}