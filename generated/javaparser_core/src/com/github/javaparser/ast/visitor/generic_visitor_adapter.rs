use crate::com::github::javaparser::ast::visitor::*;
use crate::com::github::javaparser::ast::*;
use crate::com::github::javaparser::ast::body::*;
use crate::com::github::javaparser::ast::comments::block_comment::BlockComment;
use crate::com::github::javaparser::ast::comments::line_comment::LineComment;
use crate::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment;
use crate::com::github::javaparser::ast::comments::traditional_javadoc_comment::TraditionalJavadocComment;
use crate::com::github::javaparser::ast::expr::*;
use crate::com::github::javaparser::ast::modules::*;
use crate::com::github::javaparser::ast::stmt::*;
use crate::com::github::javaparser::ast::r#type::*;

/// A visitor that has a return value (R), and has a default implementation for all its visit
/// methods that visits their children in an unspecified order, and the first visit method
/// that returns a value will stop the visitation and be the end result.
/// @author Julio Vilmar Gesser
pub struct GenericVisitorAdapter<R, A>;

impl<R, A> GenericVisitorAdapter {
	pub fn visit(&self, n: &AnnotationDeclaration, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_members().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_modifiers().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &AnnotationMemberDeclaration, arg: A) -> R {
		let mut result: R;
		if n.get_default_value().isPresent() {
			result = n.get_default_value().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_modifiers().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_type().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ArrayAccessExpr, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_index().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ArrayCreationExpr, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_element_type().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_initializer().isPresent() {
			result = n.get_initializer().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_levels().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ArrayInitializerExpr, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_values().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &AssertStmt, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_check().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_message().isPresent() {
			result = n.get_message().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &AssignExpr, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_target().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_value().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &BinaryExpr, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_left().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_right().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &BlockStmt, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_statements().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &BooleanLiteralExpr, arg: A) -> R {
		let mut result: R;
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &BreakStmt, arg: A) -> R {
		let mut result: R;
		if n.get_label().isPresent() {
			result = n.get_label().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &CastExpr, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_expression().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_type().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &CatchClause, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_body().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_parameter().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &CharLiteralExpr, arg: A) -> R {
		let mut result: R;
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ClassExpr, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_type().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ClassOrInterfaceDeclaration, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_extended_types().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_implemented_types().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_permitted_types().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_type_parameters().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_members().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_modifiers().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ClassOrInterfaceType, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_scope().isPresent() {
			result = n.get_scope().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_type_arguments().isPresent() {
			result = n.get_type_arguments().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &CompilationUnit, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_imports().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_module().isPresent() {
			result = n.get_module().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_package_declaration().isPresent() {
			result = n.get_package_declaration().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_types().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ConditionalExpr, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_condition().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_else_expr().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_then_expr().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ConstructorDeclaration, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_body().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_modifiers().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_parameters().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_receiver_parameter().isPresent() {
			result = n.get_receiver_parameter().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_thrown_exceptions().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_type_parameters().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ContinueStmt, arg: A) -> R {
		let mut result: R;
		if n.get_label().isPresent() {
			result = n.get_label().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &DoStmt, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_body().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_condition().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &DoubleLiteralExpr, arg: A) -> R {
		let mut result: R;
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &EmptyStmt, arg: A) -> R {
		let mut result: R;
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &EnclosedExpr, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_inner().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &EnumConstantDeclaration, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_arguments().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_class_body().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &EnumDeclaration, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_entries().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_implemented_types().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_members().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_modifiers().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ExplicitConstructorInvocationStmt, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_arguments().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_expression().isPresent() {
			result = n.get_expression().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_type_arguments().isPresent() {
			result = n.get_type_arguments().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ExpressionStmt, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_expression().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &FieldAccessExpr, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_scope().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_type_arguments().isPresent() {
			result = n.get_type_arguments().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &FieldDeclaration, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_modifiers().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_variables().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ForEachStmt, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_body().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_iterable().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_variable().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ForStmt, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_body().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_compare().isPresent() {
			result = n.get_compare().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_initialization().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_update().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &IfStmt, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_condition().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_else_stmt().isPresent() {
			result = n.get_else_stmt().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_then_stmt().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &InitializerDeclaration, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_body().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &InstanceOfExpr, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_expression().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_pattern().isPresent() {
			result = n.get_pattern().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_type().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &IntegerLiteralExpr, arg: A) -> R {
		let mut result: R;
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &TraditionalJavadocComment, arg: A) -> R {
		let mut result: R;
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &LabeledStmt, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_label().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_statement().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &LongLiteralExpr, arg: A) -> R {
		let mut result: R;
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &MarkerAnnotationExpr, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &MemberValuePair, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_value().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &MethodCallExpr, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_arguments().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_scope().isPresent() {
			result = n.get_scope().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_type_arguments().isPresent() {
			result = n.get_type_arguments().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &MethodDeclaration, arg: A) -> R {
		let mut result: R;
		if n.get_body().isPresent() {
			result = n.get_body().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_type().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_modifiers().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_parameters().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_receiver_parameter().isPresent() {
			result = n.get_receiver_parameter().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_thrown_exceptions().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_type_parameters().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &NameExpr, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &NormalAnnotationExpr, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_pairs().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &NullLiteralExpr, arg: A) -> R {
		let mut result: R;
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ObjectCreationExpr, arg: A) -> R {
		let mut result: R;
		if n.get_anonymous_class_body().isPresent() {
			result = n.get_anonymous_class_body().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_arguments().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_scope().isPresent() {
			result = n.get_scope().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_type().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_type_arguments().isPresent() {
			result = n.get_type_arguments().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &PackageDeclaration, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &Parameter, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_modifiers().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_type().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_var_args_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &PrimitiveType, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &Name, arg: A) -> R {
		let mut result: R;
		if n.get_qualifier().isPresent() {
			result = n.get_qualifier().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &SimpleName, arg: A) -> R {
		let mut result: R;
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ArrayType, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_component_type().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ArrayCreationLevel, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_dimension().isPresent() {
			result = n.get_dimension().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &IntersectionType, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_elements().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &UnionType, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_elements().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ReturnStmt, arg: A) -> R {
		let mut result: R;
		if n.get_expression().isPresent() {
			result = n.get_expression().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &SingleMemberAnnotationExpr, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_member_value().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &StringLiteralExpr, arg: A) -> R {
		let mut result: R;
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &SuperExpr, arg: A) -> R {
		let mut result: R;
		if n.get_type_name().isPresent() {
			result = n.get_type_name().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &SwitchEntry, arg: A) -> R {
		let mut result: R;
		if n.get_guard().isPresent() {
			result = n.get_guard().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_labels().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_statements().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &SwitchStmt, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_entries().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_selector().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &SynchronizedStmt, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_body().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_expression().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ThisExpr, arg: A) -> R {
		let mut result: R;
		if n.get_type_name().isPresent() {
			result = n.get_type_name().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ThrowStmt, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_expression().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &TryStmt, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_catch_clauses().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_finally_block().isPresent() {
			result = n.get_finally_block().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_resources().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_try_block().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &LocalClassDeclarationStmt, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_class_declaration().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &LocalRecordDeclarationStmt, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_record_declaration().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &TypeParameter, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_type_bound().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &UnaryExpr, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_expression().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &UnknownType, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &VariableDeclarationExpr, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_modifiers().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_variables().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &VariableDeclarator, arg: A) -> R {
		let mut result: R;
		if n.get_initializer().isPresent() {
			result = n.get_initializer().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_type().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &VoidType, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &WhileStmt, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_body().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_condition().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &WildcardType, arg: A) -> R {
		let mut result: R;
		if n.get_extended_type().isPresent() {
			result = n.get_extended_type().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_super_type().isPresent() {
			result = n.get_super_type().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &LambdaExpr, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_body().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_parameters().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &MethodReferenceExpr, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_scope().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_type_arguments().isPresent() {
			result = n.get_type_arguments().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &TypeExpr, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_type().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ImportDeclaration, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &BlockComment, arg: A) -> R {
		let mut result: R;
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &LineComment, arg: A) -> R {
		let mut result: R;
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &NodeList, arg: A) -> R {
		for /* final */ v in n {
			let result: R = (v as Node).accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ModuleDeclaration, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_directives().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ModuleRequiresDirective, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_modifiers().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ModuleExportsDirective, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_module_names().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ModuleProvidesDirective, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_with().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ModuleUsesDirective, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ModuleOpensDirective, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_module_names().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &UnparsableStmt, arg: A) -> R {
		let mut result: R;
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &ReceiverParameter, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_type().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &VarType, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &Modifier, arg: A) -> R {
		let mut result: R;
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &SwitchExpr, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_entries().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_selector().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &YieldStmt, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_expression().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &TextBlockLiteralExpr, arg: A) -> R {
		let mut result: R;
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &TypePatternExpr, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_modifiers().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_type().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &RecordDeclaration, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_implemented_types().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_parameters().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_receiver_parameter().isPresent() {
			result = n.get_receiver_parameter().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_type_parameters().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_members().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_modifiers().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &CompactConstructorDeclaration, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_body().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_modifiers().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_name().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_thrown_exceptions().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_type_parameters().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_annotations().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &RecordPatternExpr, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_modifiers().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_pattern_list().accept(self, arg);
			if result != null {
				return result;
			}
		}
		{
			result = n.get_type().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &MatchAllPatternExpr, arg: A) -> R {
		let mut result: R;
		{
			result = n.get_modifiers().accept(self, arg);
			if result != null {
				return result;
			}
		}
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}

	pub fn visit(&self, n: &MarkdownComment, arg: A) -> R {
		let mut result: R;
		if n.get_comment().isPresent() {
			result = n.get_comment().get().accept(self, arg);
			if result != null {
				return result;
			}
		}
		unimplemented!();
	}
}

impl<R, A> GenericVisitor for GenericVisitorAdapter<R, A> {}