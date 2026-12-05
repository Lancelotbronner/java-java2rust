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

/// A visitor that returns nothing, and has a default implementation for all its visit
/// methods that simply visit their children in an unspecified order.
/// @author Julio Vilmar Gesser
pub struct VoidVisitorAdapter<A>;

impl<A> VoidVisitorAdapter {
	pub fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &AnnotationMemberDeclaration, arg: A) {
		n.get_default_value().ifPresent(|l| l.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_type().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &ArrayAccessExpr, arg: A) {
		n.get_index().accept(self, arg);
		n.get_name().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &ArrayCreationExpr, arg: A) {
		n.get_element_type().accept(self, arg);
		n.get_initializer().ifPresent(|l| l.accept(self, arg));
		n.get_levels().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &ArrayInitializerExpr, arg: A) {
		n.get_values().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &AssertStmt, arg: A) {
		n.get_check().accept(self, arg);
		n.get_message().ifPresent(|l| l.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &AssignExpr, arg: A) {
		n.get_target().accept(self, arg);
		n.get_value().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &BinaryExpr, arg: A) {
		n.get_left().accept(self, arg);
		n.get_right().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &BlockComment, arg: A) {
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &BlockStmt, arg: A) {
		n.get_statements().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &BooleanLiteralExpr, arg: A) {
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &BreakStmt, arg: A) {
		n.get_label().ifPresent(|l| l.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &CastExpr, arg: A) {
		n.get_expression().accept(self, arg);
		n.get_type().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &CatchClause, arg: A) {
		n.get_body().accept(self, arg);
		n.get_parameter().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &CharLiteralExpr, arg: A) {
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &ClassExpr, arg: A) {
		n.get_type().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &ClassOrInterfaceDeclaration, arg: A) {
		n.get_extended_types().forEach(|p| p.accept(self, arg));
		n.get_implemented_types().forEach(|p| p.accept(self, arg));
		n.get_permitted_types().forEach(|p| p.accept(self, arg));
		n.get_type_parameters().forEach(|p| p.accept(self, arg));
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &ClassOrInterfaceType, arg: A) {
		n.get_name().accept(self, arg);
		n.get_scope().ifPresent(|l| l.accept(self, arg));
		n.get_type_arguments().ifPresent(|l| l.forEach(|v| v.accept(self, arg)));
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &CompilationUnit, arg: A) {
		n.get_imports().forEach(|p| p.accept(self, arg));
		n.get_module().ifPresent(|l| l.accept(self, arg));
		n.get_package_declaration().ifPresent(|l| l.accept(self, arg));
		n.get_types().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &ConditionalExpr, arg: A) {
		n.get_condition().accept(self, arg);
		n.get_else_expr().accept(self, arg);
		n.get_then_expr().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &ConstructorDeclaration, arg: A) {
		n.get_body().accept(self, arg);
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_parameters().forEach(|p| p.accept(self, arg));
		n.get_receiver_parameter().ifPresent(|l| l.accept(self, arg));
		n.get_thrown_exceptions().forEach(|p| p.accept(self, arg));
		n.get_type_parameters().forEach(|p| p.accept(self, arg));
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &ContinueStmt, arg: A) {
		n.get_label().ifPresent(|l| l.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &DoStmt, arg: A) {
		n.get_body().accept(self, arg);
		n.get_condition().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &DoubleLiteralExpr, arg: A) {
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &EmptyStmt, arg: A) {
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &EnclosedExpr, arg: A) {
		n.get_inner().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &EnumConstantDeclaration, arg: A) {
		n.get_arguments().forEach(|p| p.accept(self, arg));
		n.get_class_body().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &EnumDeclaration, arg: A) {
		n.get_entries().forEach(|p| p.accept(self, arg));
		n.get_implemented_types().forEach(|p| p.accept(self, arg));
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &ExplicitConstructorInvocationStmt, arg: A) {
		n.get_arguments().forEach(|p| p.accept(self, arg));
		n.get_expression().ifPresent(|l| l.accept(self, arg));
		n.get_type_arguments().ifPresent(|l| l.forEach(|v| v.accept(self, arg)));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &ExpressionStmt, arg: A) {
		n.get_expression().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &FieldAccessExpr, arg: A) {
		n.get_name().accept(self, arg);
		n.get_scope().accept(self, arg);
		n.get_type_arguments().ifPresent(|l| l.forEach(|v| v.accept(self, arg)));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &FieldDeclaration, arg: A) {
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_variables().forEach(|p| p.accept(self, arg));
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &ForEachStmt, arg: A) {
		n.get_body().accept(self, arg);
		n.get_iterable().accept(self, arg);
		n.get_variable().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &ForStmt, arg: A) {
		n.get_body().accept(self, arg);
		n.get_compare().ifPresent(|l| l.accept(self, arg));
		n.get_initialization().forEach(|p| p.accept(self, arg));
		n.get_update().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &IfStmt, arg: A) {
		n.get_condition().accept(self, arg);
		n.get_else_stmt().ifPresent(|l| l.accept(self, arg));
		n.get_then_stmt().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &InitializerDeclaration, arg: A) {
		n.get_body().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &InstanceOfExpr, arg: A) {
		n.get_expression().accept(self, arg);
		n.get_pattern().ifPresent(|l| l.accept(self, arg));
		n.get_type().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &IntegerLiteralExpr, arg: A) {
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &TraditionalJavadocComment, arg: A) {
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &LabeledStmt, arg: A) {
		n.get_label().accept(self, arg);
		n.get_statement().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &LineComment, arg: A) {
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &LongLiteralExpr, arg: A) {
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &MarkerAnnotationExpr, arg: A) {
		n.get_name().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &MemberValuePair, arg: A) {
		n.get_name().accept(self, arg);
		n.get_value().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &MethodCallExpr, arg: A) {
		n.get_arguments().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_scope().ifPresent(|l| l.accept(self, arg));
		n.get_type_arguments().ifPresent(|l| l.forEach(|v| v.accept(self, arg)));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &MethodDeclaration, arg: A) {
		n.get_body().ifPresent(|l| l.accept(self, arg));
		n.get_type().accept(self, arg);
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_parameters().forEach(|p| p.accept(self, arg));
		n.get_receiver_parameter().ifPresent(|l| l.accept(self, arg));
		n.get_thrown_exceptions().forEach(|p| p.accept(self, arg));
		n.get_type_parameters().forEach(|p| p.accept(self, arg));
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &NameExpr, arg: A) {
		n.get_name().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &NormalAnnotationExpr, arg: A) {
		n.get_pairs().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &NullLiteralExpr, arg: A) {
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &ObjectCreationExpr, arg: A) {
		n.get_anonymous_class_body().ifPresent(|l| l.forEach(|v| v.accept(self, arg)));
		n.get_arguments().forEach(|p| p.accept(self, arg));
		n.get_scope().ifPresent(|l| l.accept(self, arg));
		n.get_type().accept(self, arg);
		n.get_type_arguments().ifPresent(|l| l.forEach(|v| v.accept(self, arg)));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &PackageDeclaration, arg: A) {
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &Parameter, arg: A) {
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_type().accept(self, arg);
		n.get_var_args_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &PrimitiveType, arg: A) {
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &Name, arg: A) {
		n.get_qualifier().ifPresent(|l| l.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &SimpleName, arg: A) {
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &ArrayType, arg: A) {
		n.get_component_type().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &ArrayCreationLevel, arg: A) {
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_dimension().ifPresent(|l| l.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &IntersectionType, arg: A) {
		n.get_elements().forEach(|p| p.accept(self, arg));
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &UnionType, arg: A) {
		n.get_elements().forEach(|p| p.accept(self, arg));
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &ReturnStmt, arg: A) {
		n.get_expression().ifPresent(|l| l.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &SingleMemberAnnotationExpr, arg: A) {
		n.get_member_value().accept(self, arg);
		n.get_name().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &StringLiteralExpr, arg: A) {
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &SuperExpr, arg: A) {
		n.get_type_name().ifPresent(|l| l.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &SwitchEntry, arg: A) {
		n.get_guard().ifPresent(|l| l.accept(self, arg));
		n.get_labels().forEach(|p| p.accept(self, arg));
		n.get_statements().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &SwitchStmt, arg: A) {
		n.get_entries().forEach(|p| p.accept(self, arg));
		n.get_selector().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &SynchronizedStmt, arg: A) {
		n.get_body().accept(self, arg);
		n.get_expression().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &ThisExpr, arg: A) {
		n.get_type_name().ifPresent(|l| l.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &ThrowStmt, arg: A) {
		n.get_expression().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &TryStmt, arg: A) {
		n.get_catch_clauses().forEach(|p| p.accept(self, arg));
		n.get_finally_block().ifPresent(|l| l.accept(self, arg));
		n.get_resources().forEach(|p| p.accept(self, arg));
		n.get_try_block().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &LocalClassDeclarationStmt, arg: A) {
		n.get_class_declaration().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &LocalRecordDeclarationStmt, arg: A) {
		n.get_record_declaration().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &TypeParameter, arg: A) {
		n.get_name().accept(self, arg);
		n.get_type_bound().forEach(|p| p.accept(self, arg));
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &UnaryExpr, arg: A) {
		n.get_expression().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &UnknownType, arg: A) {
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &VariableDeclarationExpr, arg: A) {
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_variables().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &VariableDeclarator, arg: A) {
		n.get_initializer().ifPresent(|l| l.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_type().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &VoidType, arg: A) {
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &WhileStmt, arg: A) {
		n.get_body().accept(self, arg);
		n.get_condition().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &WildcardType, arg: A) {
		n.get_extended_type().ifPresent(|l| l.accept(self, arg));
		n.get_super_type().ifPresent(|l| l.accept(self, arg));
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &LambdaExpr, arg: A) {
		n.get_body().accept(self, arg);
		n.get_parameters().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &MethodReferenceExpr, arg: A) {
		n.get_scope().accept(self, arg);
		n.get_type_arguments().ifPresent(|l| l.forEach(|v| v.accept(self, arg)));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &TypeExpr, arg: A) {
		n.get_type().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &NodeList, arg: A) {
		for node in n {
			(node as Node).accept(self, arg);
		}
	}

	pub fn visit(&self, n: &ImportDeclaration, arg: A) {
		n.get_name().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &ModuleDeclaration, arg: A) {
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_directives().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &ModuleRequiresDirective, arg: A) {
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &ModuleExportsDirective, arg: A) {
		n.get_module_names().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &ModuleProvidesDirective, arg: A) {
		n.get_name().accept(self, arg);
		n.get_with().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &ModuleUsesDirective, arg: A) {
		n.get_name().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &ModuleOpensDirective, arg: A) {
		n.get_module_names().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &UnparsableStmt, arg: A) {
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &ReceiverParameter, arg: A) {
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_type().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &VarType, arg: A) {
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &Modifier, arg: A) {
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &SwitchExpr, arg: A) {
		n.get_entries().forEach(|p| p.accept(self, arg));
		n.get_selector().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &TextBlockLiteralExpr, arg: A) {
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &YieldStmt, arg: A) {
		n.get_expression().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &TypePatternExpr, arg: A) {
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_type().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &RecordDeclaration, arg: A) {
		n.get_implemented_types().forEach(|p| p.accept(self, arg));
		n.get_parameters().forEach(|p| p.accept(self, arg));
		n.get_receiver_parameter().ifPresent(|l| l.accept(self, arg));
		n.get_type_parameters().forEach(|p| p.accept(self, arg));
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &CompactConstructorDeclaration, arg: A) {
		n.get_body().accept(self, arg);
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_thrown_exceptions().forEach(|p| p.accept(self, arg));
		n.get_type_parameters().forEach(|p| p.accept(self, arg));
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &RecordPatternExpr, arg: A) /* thrown(java.lang.IllegalStateException) */ {
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_pattern_list().forEach(|p| p.accept(self, arg));
		n.get_type().accept(self, arg);
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &MatchAllPatternExpr, arg: A) {
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}

	pub fn visit(&self, n: &MarkdownComment, arg: A) {
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
}

impl<A> VoidVisitor for VoidVisitorAdapter<A> {}