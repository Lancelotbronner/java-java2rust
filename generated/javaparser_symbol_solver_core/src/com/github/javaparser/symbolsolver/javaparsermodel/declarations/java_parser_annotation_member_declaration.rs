use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::*;
use java::lang::*;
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
	wrapped_node: AnnotationMemberDeclaration,
	type_solver: TypeSolver,
}

impl JavaParserAnnotationMemberDeclaration {
	pub fn get_wrapped_node(&self) -> AnnotationMemberDeclaration {
		return self.wrapped_node;
	}

	pub fn new(wrapped_node: &AnnotationMemberDeclaration, type_solver: &TypeSolver) -> JavaParserAnnotationMemberDeclaration {
		let mut self_ = JavaParserAnnotationMemberDeclaration {
			wrapped_node: null,
			type_solver: null,
		};

		self_.wrappedNode = wrapped_node;
		self_.typeSolver = type_solver;
		self_
	}

	pub fn get_default_value(&self) -> Expression {
		return self.wrapped_node.get_default_value().orElse(null);
	}

	pub fn get_type(&self) -> ResolvedType {
		return JavaParserFacade::get(self.type_solver).convert(&self.wrapped_node.get_type(), &self.get_context());
	}

	pub fn get_name(&self) -> String {
		return self.wrapped_node.get_name_as_string();
	}

	fn get_context(&self) -> Context {
		return JavaParserFactory::get_context(self.wrapped_node, self.type_solver)?;
	}

	pub fn to_ast(&self) -> Optional {
		return Optional::of(self.wrapped_node);
	}
}

impl ResolvedAnnotationMemberDeclaration for JavaParserAnnotationMemberDeclaration {}

impl javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration for JavaParserAnnotationMemberDeclaration {}

impl javaparser_core::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavaParserAnnotationMemberDeclaration {}

impl javaparser_core::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavaParserAnnotationMemberDeclaration {}