use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::body::annotation_member_declaration::AnnotationMemberDeclaration;
use javaparser_core::com::github::javaparser::ast::expr::expression::Expression;
use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_annotation_member_declaration::ResolvedAnnotationMemberDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_factory::JavaParserFactory;
use java::util::Optional;

/// @author Federico Tomassetti
pub struct JavaParserAnnotationMemberDeclaration {
	wrapped_node: javaparser_core::com::github::javaparser::ast::body::annotation_member_declaration::AnnotationMemberDeclaration,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
}

impl JavaParserAnnotationMemberDeclaration {
	pub fn get_wrapped_node(&self) -> javaparser_core::com::github::javaparser::ast::body::annotation_member_declaration::AnnotationMemberDeclaration {
		return self.wrapped_node;
	}

	pub fn new(wrapped_node: &javaparser_core::com::github::javaparser::ast::body::annotation_member_declaration::AnnotationMemberDeclaration, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_annotation_member_declaration::JavaParserAnnotationMemberDeclaration {
		let mut self_ = JavaParserAnnotationMemberDeclaration {
			wrapped_node: null,
			type_solver: null,
		};

		self_.wrappedNode = wrapped_node;
		self_.typeSolver = type_solver;
		self_
	}

	pub fn get_default_value(&self) -> javaparser_core::com::github::javaparser::ast::expr::expression::Expression {
		return self.wrapped_node.get_default_value().orElse(null);
	}

	pub fn get_type(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return JavaParserFacade::get(self.type_solver).convert(&self.wrapped_node.get_type(), &self.get_context());
	}

	pub fn get_name(&self) -> java::lang::String {
		return self.wrapped_node.get_name_as_string();
	}

	fn get_context(&self) -> javaparser_core::com::github::javaparser::resolution::context::Context {
		return JavaParserFactory::get_context(self.wrapped_node, self.type_solver)?;
	}

	pub fn to_ast(&self) -> java::util::Optional {
		return Optional::of(self.wrapped_node);
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_annotation_member_declaration::ResolvedAnnotationMemberDeclaration for JavaParserAnnotationMemberDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration for JavaParserAnnotationMemberDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavaParserAnnotationMemberDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavaParserAnnotationMemberDeclaration {}