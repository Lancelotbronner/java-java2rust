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
use java::util::ArrayList;
use java::util::List;
use java::util::Objects;
use java::util::stream::Collectors;

/// A visitor that has a return value of {@link List List&lt;R&gt;}, and has a default implementation for all its visit
/// methods that visits their children in an unspecified order, and all visit methods
/// that returns a value be added to a flattened {@link List List&lt;R&gt;}.
/// @author Enno Boland
pub struct GenericListVisitorAdapter<R, A>;

impl<R, A> GenericListVisitorAdapter {
	pub fn visit(&self, n: &AnnotationDeclaration, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_members().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_modifiers().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &AnnotationMemberDeclaration, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_default_value().isPresent() {
			tmp = n.get_default_value().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_modifiers().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_type().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &ArrayAccessExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_index().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &ArrayCreationExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_element_type().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_initializer().isPresent() {
			tmp = n.get_initializer().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_levels().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &ArrayCreationLevel, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_dimension().isPresent() {
			tmp = n.get_dimension().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &ArrayInitializerExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_values().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &ArrayType, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_component_type().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &AssertStmt, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_check().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_message().isPresent() {
			tmp = n.get_message().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &AssignExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_target().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_value().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &BinaryExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_left().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_right().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &BlockComment, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &BlockStmt, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_statements().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &BooleanLiteralExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &BreakStmt, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_label().isPresent() {
			tmp = n.get_label().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &CastExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_expression().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_type().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &CatchClause, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_body().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_parameter().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &CharLiteralExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &ClassExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_type().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &ClassOrInterfaceDeclaration, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_extended_types().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_implemented_types().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_permitted_types().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_type_parameters().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_members().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_modifiers().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &ClassOrInterfaceType, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_scope().isPresent() {
			tmp = n.get_scope().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_type_arguments().isPresent() {
			tmp = n.get_type_arguments().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &CompilationUnit, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_imports().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_module().isPresent() {
			tmp = n.get_module().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_package_declaration().isPresent() {
			tmp = n.get_package_declaration().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_types().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &ConditionalExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_condition().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_else_expr().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_then_expr().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &ConstructorDeclaration, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_body().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_modifiers().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_parameters().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_receiver_parameter().isPresent() {
			tmp = n.get_receiver_parameter().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_thrown_exceptions().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_type_parameters().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &ContinueStmt, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_label().isPresent() {
			tmp = n.get_label().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &DoStmt, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_body().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_condition().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &DoubleLiteralExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &EmptyStmt, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &EnclosedExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_inner().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &EnumConstantDeclaration, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_arguments().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_class_body().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &EnumDeclaration, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_entries().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_implemented_types().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_members().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_modifiers().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &ExplicitConstructorInvocationStmt, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_arguments().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_expression().isPresent() {
			tmp = n.get_expression().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_type_arguments().isPresent() {
			tmp = n.get_type_arguments().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &ExpressionStmt, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_expression().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &FieldAccessExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_scope().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_type_arguments().isPresent() {
			tmp = n.get_type_arguments().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &FieldDeclaration, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_modifiers().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_variables().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &ForStmt, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_body().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_compare().isPresent() {
			tmp = n.get_compare().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_initialization().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_update().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &ForEachStmt, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_body().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_iterable().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_variable().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &IfStmt, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_condition().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_else_stmt().isPresent() {
			tmp = n.get_else_stmt().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_then_stmt().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &ImportDeclaration, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &InitializerDeclaration, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_body().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &InstanceOfExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_expression().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_pattern().isPresent() {
			tmp = n.get_pattern().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_type().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &IntegerLiteralExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &IntersectionType, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_elements().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &TraditionalJavadocComment, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &LabeledStmt, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_label().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_statement().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &LambdaExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_body().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_parameters().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &LineComment, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &LocalClassDeclarationStmt, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_class_declaration().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &LocalRecordDeclarationStmt, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_record_declaration().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &LongLiteralExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &MarkerAnnotationExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &MemberValuePair, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_value().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &MethodCallExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_arguments().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_scope().isPresent() {
			tmp = n.get_scope().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_type_arguments().isPresent() {
			tmp = n.get_type_arguments().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &MethodDeclaration, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_body().isPresent() {
			tmp = n.get_body().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_type().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_modifiers().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_parameters().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_receiver_parameter().isPresent() {
			tmp = n.get_receiver_parameter().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_thrown_exceptions().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_type_parameters().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &MethodReferenceExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_scope().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_type_arguments().isPresent() {
			tmp = n.get_type_arguments().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &NameExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &Name, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_qualifier().isPresent() {
			tmp = n.get_qualifier().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &NormalAnnotationExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_pairs().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &NullLiteralExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &ObjectCreationExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_anonymous_class_body().isPresent() {
			tmp = n.get_anonymous_class_body().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_arguments().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_scope().isPresent() {
			tmp = n.get_scope().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_type().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_type_arguments().isPresent() {
			tmp = n.get_type_arguments().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &PackageDeclaration, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &Parameter, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_modifiers().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_type().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_var_args_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &PrimitiveType, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &ReturnStmt, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_expression().isPresent() {
			tmp = n.get_expression().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &SimpleName, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &SingleMemberAnnotationExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_member_value().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &StringLiteralExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &SuperExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_type_name().isPresent() {
			tmp = n.get_type_name().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &SwitchEntry, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_guard().isPresent() {
			tmp = n.get_guard().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_labels().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_statements().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &SwitchStmt, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_entries().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_selector().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &SynchronizedStmt, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_body().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_expression().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &ThisExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_type_name().isPresent() {
			tmp = n.get_type_name().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &ThrowStmt, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_expression().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &TryStmt, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_catch_clauses().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_finally_block().isPresent() {
			tmp = n.get_finally_block().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_resources().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_try_block().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &TypeExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_type().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &TypeParameter, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_type_bound().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &UnaryExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_expression().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &UnionType, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_elements().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &UnknownType, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &VariableDeclarationExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_modifiers().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_variables().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &VariableDeclarator, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_initializer().isPresent() {
			tmp = n.get_initializer().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_type().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &VoidType, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &WhileStmt, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_body().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_condition().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &WildcardType, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_extended_type().isPresent() {
			tmp = n.get_extended_type().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_super_type().isPresent() {
			tmp = n.get_super_type().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &NodeList, arg: A) -> List {
		return (n as NodeList<? extends Node>).stream().filter(Objects::nonNull).flatMap(|v| v.accept(self, arg).stream()).collect(&Collectors::toList());
	}

	pub fn visit(&self, n: &ModuleDeclaration, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_directives().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &ModuleExportsDirective, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_module_names().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &ModuleOpensDirective, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_module_names().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &ModuleProvidesDirective, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_with().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &ModuleRequiresDirective, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_modifiers().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &ModuleUsesDirective, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &UnparsableStmt, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &ReceiverParameter, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_type().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &VarType, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &Modifier, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &SwitchExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_entries().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_selector().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &YieldStmt, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_expression().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &TextBlockLiteralExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &TypePatternExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_modifiers().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_type().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &RecordDeclaration, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_implemented_types().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_parameters().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_receiver_parameter().isPresent() {
			tmp = n.get_receiver_parameter().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_type_parameters().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_members().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_modifiers().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &CompactConstructorDeclaration, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_body().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_modifiers().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_name().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_thrown_exceptions().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_type_parameters().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_annotations().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &RecordPatternExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_modifiers().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_pattern_list().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		{
			tmp = n.get_type().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &MatchAllPatternExpr, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		{
			tmp = n.get_modifiers().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &MarkdownComment, arg: A) -> List {
		let result: List = ArrayList::new();
		let mut tmp: List;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}
}

impl<R, A> GenericVisitor for GenericListVisitorAdapter<R, A> {}