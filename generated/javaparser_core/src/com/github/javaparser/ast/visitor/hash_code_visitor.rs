use crate::com::github::javaparser::ast::visitor::*;
use java::lang::*;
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

/// A visitor that calculates a deep hash code for a node by using the hash codes of all its properties,
/// and the hash codes of all its child nodes (by visiting those too.)
pub struct HashCodeVisitor;

impl HashCodeVisitor {
	fn new() -> HashCodeVisitor {
	// hide constructor
		HashCodeVisitor
	}

	pub fn hash_code(node: &Node) -> i32 {
		return node.accept(crate::com::github::javaparser::ast::visitor::hash_code_visitor::SINGLETON, null);
	}

	pub fn visit(&self, n: &AnnotationDeclaration, arg: &Void) -> Integer {
		return (n.get_members().accept(self, arg)) * 31 + (n.get_modifiers().accept(self, arg)) * 31 + (n.get_name().accept(self, arg)) * 31 + (n.get_annotations().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &AnnotationMemberDeclaration, arg: &Void) -> Integer {
		return (if n.get_default_value().isPresent() { n.get_default_value().get().accept(self, arg) } else { 0 }) * 31 + (n.get_modifiers().accept(self, arg)) * 31 + (n.get_name().accept(self, arg)) * 31 + (n.get_type().accept(self, arg)) * 31 + (n.get_annotations().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ArrayAccessExpr, arg: &Void) -> Integer {
		return (n.get_index().accept(self, arg)) * 31 + (n.get_name().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ArrayCreationExpr, arg: &Void) -> Integer {
		return (n.get_element_type().accept(self, arg)) * 31 + (if n.get_initializer().isPresent() { n.get_initializer().get().accept(self, arg) } else { 0 }) * 31 + (n.get_levels().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ArrayCreationLevel, arg: &Void) -> Integer {
		return (n.get_annotations().accept(self, arg)) * 31 + (if n.get_dimension().isPresent() { n.get_dimension().get().accept(self, arg) } else { 0 }) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ArrayInitializerExpr, arg: &Void) -> Integer {
		return (n.get_values().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ArrayType, arg: &Void) -> Integer {
		return (n.get_component_type().accept(self, arg)) * 31 + (n.get_origin().hashCode()) * 31 + (n.get_annotations().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &AssertStmt, arg: &Void) -> Integer {
		return (n.get_check().accept(self, arg)) * 31 + (if n.get_message().isPresent() { n.get_message().get().accept(self, arg) } else { 0 }) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &AssignExpr, arg: &Void) -> Integer {
		return (n.get_operator().hashCode()) * 31 + (n.get_target().accept(self, arg)) * 31 + (n.get_value().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &BinaryExpr, arg: &Void) -> Integer {
		return (n.get_left().accept(self, arg)) * 31 + (n.get_operator().hashCode()) * 31 + (n.get_right().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &BlockComment, arg: &Void) -> Integer {
		return (n.get_content().hashCode()) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &BlockStmt, arg: &Void) -> Integer {
		return (n.get_statements().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &BooleanLiteralExpr, arg: &Void) -> Integer {
		return (if n.is_value() { 1 } else { 0 }) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &BreakStmt, arg: &Void) -> Integer {
		return (if n.get_label().isPresent() { n.get_label().get().accept(self, arg) } else { 0 }) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &CastExpr, arg: &Void) -> Integer {
		return (n.get_expression().accept(self, arg)) * 31 + (n.get_type().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &CatchClause, arg: &Void) -> Integer {
		return (n.get_body().accept(self, arg)) * 31 + (n.get_parameter().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &CharLiteralExpr, arg: &Void) -> Integer {
		return (n.get_value().hashCode()) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ClassExpr, arg: &Void) -> Integer {
		return (n.get_type().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ClassOrInterfaceDeclaration, arg: &Void) -> Integer {
		return (n.get_extended_types().accept(self, arg)) * 31 + (n.get_implemented_types().accept(self, arg)) * 31 + (if n.is_compact() { 1 } else { 0 }) * 31 + (if n.is_interface() { 1 } else { 0 }) * 31 + (n.get_permitted_types().accept(self, arg)) * 31 + (n.get_type_parameters().accept(self, arg)) * 31 + (n.get_members().accept(self, arg)) * 31 + (n.get_modifiers().accept(self, arg)) * 31 + (n.get_name().accept(self, arg)) * 31 + (n.get_annotations().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ClassOrInterfaceType, arg: &Void) -> Integer {
		return (n.get_name().accept(self, arg)) * 31 + (if n.get_scope().isPresent() { n.get_scope().get().accept(self, arg) } else { 0 }) * 31 + (if n.get_type_arguments().isPresent() { n.get_type_arguments().get().accept(self, arg) } else { 0 }) * 31 + (n.get_annotations().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &CompilationUnit, arg: &Void) -> Integer {
		return (n.get_imports().accept(self, arg)) * 31 + (if n.get_module().isPresent() { n.get_module().get().accept(self, arg) } else { 0 }) * 31 + (if n.get_package_declaration().isPresent() { n.get_package_declaration().get().accept(self, arg) } else { 0 }) * 31 + (n.get_types().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ConditionalExpr, arg: &Void) -> Integer {
		return (n.get_condition().accept(self, arg)) * 31 + (n.get_else_expr().accept(self, arg)) * 31 + (n.get_then_expr().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ConstructorDeclaration, arg: &Void) -> Integer {
		return (n.get_body().accept(self, arg)) * 31 + (n.get_modifiers().accept(self, arg)) * 31 + (n.get_name().accept(self, arg)) * 31 + (n.get_parameters().accept(self, arg)) * 31 + (if n.get_receiver_parameter().isPresent() { n.get_receiver_parameter().get().accept(self, arg) } else { 0 }) * 31 + (n.get_thrown_exceptions().accept(self, arg)) * 31 + (n.get_type_parameters().accept(self, arg)) * 31 + (n.get_annotations().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ContinueStmt, arg: &Void) -> Integer {
		return (if n.get_label().isPresent() { n.get_label().get().accept(self, arg) } else { 0 }) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &DoStmt, arg: &Void) -> Integer {
		return (n.get_body().accept(self, arg)) * 31 + (n.get_condition().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &DoubleLiteralExpr, arg: &Void) -> Integer {
		return (n.get_value().hashCode()) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &EmptyStmt, arg: &Void) -> Integer {
		return (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &EnclosedExpr, arg: &Void) -> Integer {
		return (n.get_inner().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &EnumConstantDeclaration, arg: &Void) -> Integer {
		return (n.get_arguments().accept(self, arg)) * 31 + (n.get_class_body().accept(self, arg)) * 31 + (n.get_name().accept(self, arg)) * 31 + (n.get_annotations().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &EnumDeclaration, arg: &Void) -> Integer {
		return (n.get_entries().accept(self, arg)) * 31 + (n.get_implemented_types().accept(self, arg)) * 31 + (n.get_members().accept(self, arg)) * 31 + (n.get_modifiers().accept(self, arg)) * 31 + (n.get_name().accept(self, arg)) * 31 + (n.get_annotations().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ExplicitConstructorInvocationStmt, arg: &Void) -> Integer {
		return (n.get_arguments().accept(self, arg)) * 31 + (if n.get_expression().isPresent() { n.get_expression().get().accept(self, arg) } else { 0 }) * 31 + (if n.is_this() { 1 } else { 0 }) * 31 + (if n.get_type_arguments().isPresent() { n.get_type_arguments().get().accept(self, arg) } else { 0 }) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ExpressionStmt, arg: &Void) -> Integer {
		return (n.get_expression().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &FieldAccessExpr, arg: &Void) -> Integer {
		return (n.get_name().accept(self, arg)) * 31 + (n.get_scope().accept(self, arg)) * 31 + (if n.get_type_arguments().isPresent() { n.get_type_arguments().get().accept(self, arg) } else { 0 }) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &FieldDeclaration, arg: &Void) -> Integer {
		return (n.get_modifiers().accept(self, arg)) * 31 + (n.get_variables().accept(self, arg)) * 31 + (n.get_annotations().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ForStmt, arg: &Void) -> Integer {
		return (n.get_body().accept(self, arg)) * 31 + (if n.get_compare().isPresent() { n.get_compare().get().accept(self, arg) } else { 0 }) * 31 + (n.get_initialization().accept(self, arg)) * 31 + (n.get_update().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ForEachStmt, arg: &Void) -> Integer {
		return (n.get_body().accept(self, arg)) * 31 + (n.get_iterable().accept(self, arg)) * 31 + (n.get_variable().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &IfStmt, arg: &Void) -> Integer {
		return (n.get_condition().accept(self, arg)) * 31 + (if n.get_else_stmt().isPresent() { n.get_else_stmt().get().accept(self, arg) } else { 0 }) * 31 + (n.get_then_stmt().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ImportDeclaration, arg: &Void) -> Integer {
		return (if n.is_asterisk() { 1 } else { 0 }) * 31 + (if n.is_module() { 1 } else { 0 }) * 31 + (if n.is_static() { 1 } else { 0 }) * 31 + (n.get_name().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &InitializerDeclaration, arg: &Void) -> Integer {
		return (n.get_body().accept(self, arg)) * 31 + (if n.is_static() { 1 } else { 0 }) * 31 + (n.get_annotations().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &InstanceOfExpr, arg: &Void) -> Integer {
		return (n.get_expression().accept(self, arg)) * 31 + (if n.get_pattern().isPresent() { n.get_pattern().get().accept(self, arg) } else { 0 }) * 31 + (n.get_type().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &IntegerLiteralExpr, arg: &Void) -> Integer {
		return (n.get_value().hashCode()) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &IntersectionType, arg: &Void) -> Integer {
		return (n.get_elements().accept(self, arg)) * 31 + (n.get_annotations().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &TraditionalJavadocComment, arg: &Void) -> Integer {
		return (n.get_content().hashCode()) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &LabeledStmt, arg: &Void) -> Integer {
		return (n.get_label().accept(self, arg)) * 31 + (n.get_statement().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &LambdaExpr, arg: &Void) -> Integer {
		return (n.get_body().accept(self, arg)) * 31 + (if n.is_enclosing_parameters() { 1 } else { 0 }) * 31 + (n.get_parameters().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &LineComment, arg: &Void) -> Integer {
		return (n.get_content().hashCode()) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &LocalClassDeclarationStmt, arg: &Void) -> Integer {
		return (n.get_class_declaration().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &LocalRecordDeclarationStmt, arg: &Void) -> Integer {
		return (n.get_record_declaration().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &LongLiteralExpr, arg: &Void) -> Integer {
		return (n.get_value().hashCode()) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &MarkerAnnotationExpr, arg: &Void) -> Integer {
		return (n.get_name().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &MemberValuePair, arg: &Void) -> Integer {
		return (n.get_name().accept(self, arg)) * 31 + (n.get_value().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &MethodCallExpr, arg: &Void) -> Integer {
		return (n.get_arguments().accept(self, arg)) * 31 + (n.get_name().accept(self, arg)) * 31 + (if n.get_scope().isPresent() { n.get_scope().get().accept(self, arg) } else { 0 }) * 31 + (if n.get_type_arguments().isPresent() { n.get_type_arguments().get().accept(self, arg) } else { 0 }) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &MethodDeclaration, arg: &Void) -> Integer {
		return (if n.get_body().isPresent() { n.get_body().get().accept(self, arg) } else { 0 }) * 31 + (n.get_type().accept(self, arg)) * 31 + (n.get_modifiers().accept(self, arg)) * 31 + (n.get_name().accept(self, arg)) * 31 + (n.get_parameters().accept(self, arg)) * 31 + (if n.get_receiver_parameter().isPresent() { n.get_receiver_parameter().get().accept(self, arg) } else { 0 }) * 31 + (n.get_thrown_exceptions().accept(self, arg)) * 31 + (n.get_type_parameters().accept(self, arg)) * 31 + (n.get_annotations().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &MethodReferenceExpr, arg: &Void) -> Integer {
		return (n.get_identifier().hashCode()) * 31 + (n.get_scope().accept(self, arg)) * 31 + (if n.get_type_arguments().isPresent() { n.get_type_arguments().get().accept(self, arg) } else { 0 }) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &NameExpr, arg: &Void) -> Integer {
		return (n.get_name().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &Name, arg: &Void) -> Integer {
		return (n.get_identifier().hashCode()) * 31 + (if n.get_qualifier().isPresent() { n.get_qualifier().get().accept(self, arg) } else { 0 }) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &NodeList, arg: &Void) -> Integer {
		let mut result: i32 = 0;
		for node in n {
			result += 31 * (node as Visitable).accept(self, arg);
		}
		return result;
	}

	pub fn visit(&self, n: &NormalAnnotationExpr, arg: &Void) -> Integer {
		return (n.get_pairs().accept(self, arg)) * 31 + (n.get_name().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &NullLiteralExpr, arg: &Void) -> Integer {
		return (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ObjectCreationExpr, arg: &Void) -> Integer {
		return (if n.get_anonymous_class_body().isPresent() { n.get_anonymous_class_body().get().accept(self, arg) } else { 0 }) * 31 + (n.get_arguments().accept(self, arg)) * 31 + (if n.get_scope().isPresent() { n.get_scope().get().accept(self, arg) } else { 0 }) * 31 + (n.get_type().accept(self, arg)) * 31 + (if n.get_type_arguments().isPresent() { n.get_type_arguments().get().accept(self, arg) } else { 0 }) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &PackageDeclaration, arg: &Void) -> Integer {
		return (n.get_annotations().accept(self, arg)) * 31 + (n.get_name().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &Parameter, arg: &Void) -> Integer {
		return (n.get_annotations().accept(self, arg)) * 31 + (if n.is_var_args() { 1 } else { 0 }) * 31 + (n.get_modifiers().accept(self, arg)) * 31 + (n.get_name().accept(self, arg)) * 31 + (n.get_type().accept(self, arg)) * 31 + (n.get_var_args_annotations().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &PrimitiveType, arg: &Void) -> Integer {
		return (n.get_type().hashCode()) * 31 + (n.get_annotations().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ReturnStmt, arg: &Void) -> Integer {
		return (if n.get_expression().isPresent() { n.get_expression().get().accept(self, arg) } else { 0 }) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &SimpleName, arg: &Void) -> Integer {
		return (n.get_identifier().hashCode()) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &SingleMemberAnnotationExpr, arg: &Void) -> Integer {
		return (n.get_member_value().accept(self, arg)) * 31 + (n.get_name().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &StringLiteralExpr, arg: &Void) -> Integer {
		return (n.get_value().hashCode()) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &SuperExpr, arg: &Void) -> Integer {
		return (if n.get_type_name().isPresent() { n.get_type_name().get().accept(self, arg) } else { 0 }) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &SwitchEntry, arg: &Void) -> Integer {
		return (if n.get_guard().isPresent() { n.get_guard().get().accept(self, arg) } else { 0 }) * 31 + (if n.is_default() { 1 } else { 0 }) * 31 + (n.get_labels().accept(self, arg)) * 31 + (n.get_statements().accept(self, arg)) * 31 + (n.get_type().hashCode()) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &SwitchStmt, arg: &Void) -> Integer {
		return (n.get_entries().accept(self, arg)) * 31 + (n.get_selector().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &SynchronizedStmt, arg: &Void) -> Integer {
		return (n.get_body().accept(self, arg)) * 31 + (n.get_expression().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ThisExpr, arg: &Void) -> Integer {
		return (if n.get_type_name().isPresent() { n.get_type_name().get().accept(self, arg) } else { 0 }) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ThrowStmt, arg: &Void) -> Integer {
		return (n.get_expression().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &TryStmt, arg: &Void) -> Integer {
		return (n.get_catch_clauses().accept(self, arg)) * 31 + (if n.get_finally_block().isPresent() { n.get_finally_block().get().accept(self, arg) } else { 0 }) * 31 + (n.get_resources().accept(self, arg)) * 31 + (n.get_try_block().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &TypeExpr, arg: &Void) -> Integer {
		return (n.get_type().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &TypeParameter, arg: &Void) -> Integer {
		return (n.get_name().accept(self, arg)) * 31 + (n.get_type_bound().accept(self, arg)) * 31 + (n.get_annotations().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &UnaryExpr, arg: &Void) -> Integer {
		return (n.get_expression().accept(self, arg)) * 31 + (n.get_operator().hashCode()) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &UnionType, arg: &Void) -> Integer {
		return (n.get_elements().accept(self, arg)) * 31 + (n.get_annotations().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &UnknownType, arg: &Void) -> Integer {
		return (n.get_annotations().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &VariableDeclarationExpr, arg: &Void) -> Integer {
		return (n.get_annotations().accept(self, arg)) * 31 + (n.get_modifiers().accept(self, arg)) * 31 + (n.get_variables().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &VariableDeclarator, arg: &Void) -> Integer {
		return (if n.get_initializer().isPresent() { n.get_initializer().get().accept(self, arg) } else { 0 }) * 31 + (n.get_name().accept(self, arg)) * 31 + (n.get_type().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &VoidType, arg: &Void) -> Integer {
		return (n.get_annotations().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &WhileStmt, arg: &Void) -> Integer {
		return (n.get_body().accept(self, arg)) * 31 + (n.get_condition().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &WildcardType, arg: &Void) -> Integer {
		return (if n.get_extended_type().isPresent() { n.get_extended_type().get().accept(self, arg) } else { 0 }) * 31 + (if n.get_super_type().isPresent() { n.get_super_type().get().accept(self, arg) } else { 0 }) * 31 + (n.get_annotations().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ModuleDeclaration, arg: &Void) -> Integer {
		return (n.get_annotations().accept(self, arg)) * 31 + (n.get_directives().accept(self, arg)) * 31 + (if n.is_open() { 1 } else { 0 }) * 31 + (n.get_name().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ModuleRequiresDirective, arg: &Void) -> Integer {
		return (n.get_modifiers().accept(self, arg)) * 31 + (n.get_name().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ModuleExportsDirective, arg: &Void) -> Integer {
		return (n.get_module_names().accept(self, arg)) * 31 + (n.get_name().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ModuleProvidesDirective, arg: &Void) -> Integer {
		return (n.get_name().accept(self, arg)) * 31 + (n.get_with().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ModuleUsesDirective, arg: &Void) -> Integer {
		return (n.get_name().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ModuleOpensDirective, arg: &Void) -> Integer {
		return (n.get_module_names().accept(self, arg)) * 31 + (n.get_name().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &UnparsableStmt, arg: &Void) -> Integer {
		return (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &ReceiverParameter, arg: &Void) -> Integer {
		return (n.get_annotations().accept(self, arg)) * 31 + (n.get_name().accept(self, arg)) * 31 + (n.get_type().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &VarType, arg: &Void) -> Integer {
		return (n.get_annotations().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &Modifier, arg: &Void) -> Integer {
		return (n.get_keyword().hashCode()) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &SwitchExpr, arg: &Void) -> Integer {
		return (n.get_entries().accept(self, arg)) * 31 + (n.get_selector().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &YieldStmt, arg: &Void) -> Integer {
		return (n.get_expression().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &TextBlockLiteralExpr, arg: &Void) -> Integer {
		return (n.get_value().hashCode()) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &TypePatternExpr, arg: &Void) -> Integer {
		return (n.get_modifiers().accept(self, arg)) * 31 + (n.get_name().accept(self, arg)) * 31 + (n.get_type().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &RecordDeclaration, arg: &Void) -> Integer {
		return (n.get_implemented_types().accept(self, arg)) * 31 + (n.get_parameters().accept(self, arg)) * 31 + (if n.get_receiver_parameter().isPresent() { n.get_receiver_parameter().get().accept(self, arg) } else { 0 }) * 31 + (n.get_type_parameters().accept(self, arg)) * 31 + (n.get_members().accept(self, arg)) * 31 + (n.get_modifiers().accept(self, arg)) * 31 + (n.get_name().accept(self, arg)) * 31 + (n.get_annotations().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &CompactConstructorDeclaration, arg: &Void) -> Integer {
		return (n.get_body().accept(self, arg)) * 31 + (n.get_modifiers().accept(self, arg)) * 31 + (n.get_name().accept(self, arg)) * 31 + (n.get_thrown_exceptions().accept(self, arg)) * 31 + (n.get_type_parameters().accept(self, arg)) * 31 + (n.get_annotations().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &RecordPatternExpr, arg: &Void) -> Integer {
		return (n.get_modifiers().accept(self, arg)) * 31 + (n.get_pattern_list().accept(self, arg)) * 31 + (n.get_type().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &MatchAllPatternExpr, arg: &Void) -> Integer {
		return (n.get_modifiers().accept(self, arg)) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}

	pub fn visit(&self, n: &MarkdownComment, arg: &Void) -> Integer {
		return (n.get_content().hashCode()) * 31 + (if n.get_comment().isPresent() { n.get_comment().get().accept(self, arg) } else { 0 });
	}
}

impl GenericVisitor for HashCodeVisitor {}

static SINGLETON: HashCodeVisitor = HashCodeVisitor::new();