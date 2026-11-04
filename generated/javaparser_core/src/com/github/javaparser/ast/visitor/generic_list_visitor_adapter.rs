use crate::com::github::javaparser::ast;
use crate::com::github::javaparser::ast::body;
use crate::com::github::javaparser::ast::comments::BlockComment;
use crate::com::github::javaparser::ast::comments::LineComment;
use crate::com::github::javaparser::ast::comments::MarkdownComment;
use crate::com::github::javaparser::ast::comments::TraditionalJavadocComment;
use crate::com::github::javaparser::ast::expr;
use crate::com::github::javaparser::ast::modules;
use crate::com::github::javaparser::ast::stmt;
use crate::com::github::javaparser::ast::r#type;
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
	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_member_declaration::AnnotationMemberDeclaration, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::array_creation_expr::ArrayCreationExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::array_creation_level::ArrayCreationLevel, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::array_initializer_expr::ArrayInitializerExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::r#type::array_type::ArrayType, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::assert_stmt::AssertStmt, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::comments::block_comment::BlockComment, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::block_stmt::BlockStmt, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::boolean_literal_expr::BooleanLiteralExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::cast_expr::CastExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::catch_clause::CatchClause, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::char_literal_expr::CharLiteralExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::class_expr::ClassExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::compilation_unit::CompilationUnit, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::conditional_expr::ConditionalExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::continue_stmt::ContinueStmt, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::do_stmt::DoStmt, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::empty_stmt::EmptyStmt, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::enclosed_expr::EnclosedExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::enum_constant_declaration::EnumConstantDeclaration, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::explicit_constructor_invocation_stmt::ExplicitConstructorInvocationStmt, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::expression_stmt::ExpressionStmt, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::field_access_expr::FieldAccessExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::for_stmt::ForStmt, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::for_each_stmt::ForEachStmt, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::if_stmt::IfStmt, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::import_declaration::ImportDeclaration, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::instance_of_expr::InstanceOfExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::r#type::intersection_type::IntersectionType, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::comments::traditional_javadoc_comment::TraditionalJavadocComment, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::labeled_stmt::LabeledStmt, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::comments::line_comment::LineComment, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::local_class_declaration_stmt::LocalClassDeclarationStmt, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::local_record_declaration_stmt::LocalRecordDeclarationStmt, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::long_literal_expr::LongLiteralExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::marker_annotation_expr::MarkerAnnotationExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::member_value_pair::MemberValuePair, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::method_declaration::MethodDeclaration, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::method_reference_expr::MethodReferenceExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name_expr::NameExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::normal_annotation_expr::NormalAnnotationExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::null_literal_expr::NullLiteralExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::package_declaration::PackageDeclaration, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::parameter::Parameter, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::r#type::primitive_type::PrimitiveType, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::return_stmt::ReturnStmt, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::simple_name::SimpleName, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::single_member_annotation_expr::SingleMemberAnnotationExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::string_literal_expr::StringLiteralExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::super_expr::SuperExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::switch_stmt::SwitchStmt, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::synchronized_stmt::SynchronizedStmt, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::this_expr::ThisExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::throw_stmt::ThrowStmt, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::try_stmt::TryStmt, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::type_expr::TypeExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::r#type::type_parameter::TypeParameter, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::unary_expr::UnaryExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::r#type::union_type::UnionType, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::r#type::unknown_type::UnknownType, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::variable_declaration_expr::VariableDeclarationExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::r#type::void_type::VoidType, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::while_stmt::WhileStmt, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::r#type::wildcard_type::WildcardType, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::node_list::NodeList, arg: A) -> java::util::List {
		return (n as NodeList<? extends Node>).stream().filter(Objects::nonNull).flatMap(|v| v.accept(self, arg).stream()).collect(&Collectors::toList());
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::modules::module_declaration::ModuleDeclaration, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::modules::module_exports_directive::ModuleExportsDirective, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::modules::module_opens_directive::ModuleOpensDirective, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::modules::module_provides_directive::ModuleProvidesDirective, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::modules::module_requires_directive::ModuleRequiresDirective, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::modules::module_uses_directive::ModuleUsesDirective, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::unparsable_stmt::UnparsableStmt, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::receiver_parameter::ReceiverParameter, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::r#type::var_type::VarType, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::modifier::Modifier, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::switch_expr::SwitchExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::yield_stmt::YieldStmt, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::text_block_literal_expr::TextBlockLiteralExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::type_pattern_expr::TypePatternExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::record_declaration::RecordDeclaration, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::compact_constructor_declaration::CompactConstructorDeclaration, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::record_pattern_expr::RecordPatternExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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
			tmp = n.get_type()?.accept(self, arg);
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::match_all_pattern_expr::MatchAllPatternExpr, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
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

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment, arg: A) -> java::util::List {
		let result: List<R> = ArrayList::new();
		let mut tmp: List<R>;
		if n.get_comment().isPresent() {
			tmp = n.get_comment().get().accept(self, arg);
			if tmp != null {
				result.addAll(tmp);
			}
		}
		return result;
	}
}

impl<R, A> crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor for GenericListVisitorAdapter<R, A> {}