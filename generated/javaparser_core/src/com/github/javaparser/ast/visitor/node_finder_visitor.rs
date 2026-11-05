use crate::com::github::javaparser::range::Range;
use crate::com::github::javaparser::ast::array_creation_level::ArrayCreationLevel;
use crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
use crate::com::github::javaparser::ast::import_declaration::ImportDeclaration;
use crate::com::github::javaparser::ast::modifier::Modifier;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::package_declaration::PackageDeclaration;
use crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration;
use crate::com::github::javaparser::ast::body::annotation_member_declaration::AnnotationMemberDeclaration;
use crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration;
use crate::com::github::javaparser::ast::body::compact_constructor_declaration::CompactConstructorDeclaration;
use crate::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration;
use crate::com::github::javaparser::ast::body::enum_constant_declaration::EnumConstantDeclaration;
use crate::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration;
use crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration;
use crate::com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration;
use crate::com::github::javaparser::ast::body::method_declaration::MethodDeclaration;
use crate::com::github::javaparser::ast::body::parameter::Parameter;
use crate::com::github::javaparser::ast::body::receiver_parameter::ReceiverParameter;
use crate::com::github::javaparser::ast::body::record_declaration::RecordDeclaration;
use crate::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator;
use crate::com::github::javaparser::ast::comments::block_comment::BlockComment;
use crate::com::github::javaparser::ast::comments::line_comment::LineComment;
use crate::com::github::javaparser::ast::comments::traditional_javadoc_comment::TraditionalJavadocComment;
use crate::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr;
use crate::com::github::javaparser::ast::expr::array_creation_expr::ArrayCreationExpr;
use crate::com::github::javaparser::ast::expr::array_initializer_expr::ArrayInitializerExpr;
use crate::com::github::javaparser::ast::expr::assign_expr::AssignExpr;
use crate::com::github::javaparser::ast::expr::binary_expr::BinaryExpr;
use crate::com::github::javaparser::ast::expr::boolean_literal_expr::BooleanLiteralExpr;
use crate::com::github::javaparser::ast::expr::cast_expr::CastExpr;
use crate::com::github::javaparser::ast::expr::char_literal_expr::CharLiteralExpr;
use crate::com::github::javaparser::ast::expr::class_expr::ClassExpr;
use crate::com::github::javaparser::ast::expr::conditional_expr::ConditionalExpr;
use crate::com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr;
use crate::com::github::javaparser::ast::expr::enclosed_expr::EnclosedExpr;
use crate::com::github::javaparser::ast::expr::field_access_expr::FieldAccessExpr;
use crate::com::github::javaparser::ast::expr::instance_of_expr::InstanceOfExpr;
use crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr;
use crate::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr;
use crate::com::github::javaparser::ast::expr::long_literal_expr::LongLiteralExpr;
use crate::com::github::javaparser::ast::expr::marker_annotation_expr::MarkerAnnotationExpr;
use crate::com::github::javaparser::ast::expr::member_value_pair::MemberValuePair;
use crate::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr;
use crate::com::github::javaparser::ast::expr::method_reference_expr::MethodReferenceExpr;
use crate::com::github::javaparser::ast::expr::name::Name;
use crate::com::github::javaparser::ast::expr::name_expr::NameExpr;
use crate::com::github::javaparser::ast::expr::normal_annotation_expr::NormalAnnotationExpr;
use crate::com::github::javaparser::ast::expr::null_literal_expr::NullLiteralExpr;
use crate::com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr;
use crate::com::github::javaparser::ast::expr::simple_name::SimpleName;
use crate::com::github::javaparser::ast::expr::single_member_annotation_expr::SingleMemberAnnotationExpr;
use crate::com::github::javaparser::ast::expr::string_literal_expr::StringLiteralExpr;
use crate::com::github::javaparser::ast::expr::super_expr::SuperExpr;
use crate::com::github::javaparser::ast::expr::switch_expr::SwitchExpr;
use crate::com::github::javaparser::ast::expr::text_block_literal_expr::TextBlockLiteralExpr;
use crate::com::github::javaparser::ast::expr::this_expr::ThisExpr;
use crate::com::github::javaparser::ast::expr::type_expr::TypeExpr;
use crate::com::github::javaparser::ast::expr::type_pattern_expr::TypePatternExpr;
use crate::com::github::javaparser::ast::expr::unary_expr::UnaryExpr;
use crate::com::github::javaparser::ast::expr::variable_declaration_expr::VariableDeclarationExpr;
use crate::com::github::javaparser::ast::modules::module_declaration::ModuleDeclaration;
use crate::com::github::javaparser::ast::modules::module_exports_directive::ModuleExportsDirective;
use crate::com::github::javaparser::ast::modules::module_opens_directive::ModuleOpensDirective;
use crate::com::github::javaparser::ast::modules::module_provides_directive::ModuleProvidesDirective;
use crate::com::github::javaparser::ast::modules::module_requires_directive::ModuleRequiresDirective;
use crate::com::github::javaparser::ast::modules::module_uses_directive::ModuleUsesDirective;
use crate::com::github::javaparser::ast::stmt::assert_stmt::AssertStmt;
use crate::com::github::javaparser::ast::stmt::block_stmt::BlockStmt;
use crate::com::github::javaparser::ast::stmt::break_stmt::BreakStmt;
use crate::com::github::javaparser::ast::stmt::catch_clause::CatchClause;
use crate::com::github::javaparser::ast::stmt::continue_stmt::ContinueStmt;
use crate::com::github::javaparser::ast::stmt::do_stmt::DoStmt;
use crate::com::github::javaparser::ast::stmt::empty_stmt::EmptyStmt;
use crate::com::github::javaparser::ast::stmt::explicit_constructor_invocation_stmt::ExplicitConstructorInvocationStmt;
use crate::com::github::javaparser::ast::stmt::expression_stmt::ExpressionStmt;
use crate::com::github::javaparser::ast::stmt::for_each_stmt::ForEachStmt;
use crate::com::github::javaparser::ast::stmt::for_stmt::ForStmt;
use crate::com::github::javaparser::ast::stmt::if_stmt::IfStmt;
use crate::com::github::javaparser::ast::stmt::labeled_stmt::LabeledStmt;
use crate::com::github::javaparser::ast::stmt::local_class_declaration_stmt::LocalClassDeclarationStmt;
use crate::com::github::javaparser::ast::stmt::local_record_declaration_stmt::LocalRecordDeclarationStmt;
use crate::com::github::javaparser::ast::stmt::return_stmt::ReturnStmt;
use crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry;
use crate::com::github::javaparser::ast::stmt::switch_stmt::SwitchStmt;
use crate::com::github::javaparser::ast::stmt::synchronized_stmt::SynchronizedStmt;
use crate::com::github::javaparser::ast::stmt::throw_stmt::ThrowStmt;
use crate::com::github::javaparser::ast::stmt::try_stmt::TryStmt;
use crate::com::github::javaparser::ast::stmt::unparsable_stmt::UnparsableStmt;
use crate::com::github::javaparser::ast::stmt::while_stmt::WhileStmt;
use crate::com::github::javaparser::ast::stmt::yield_stmt::YieldStmt;
use crate::com::github::javaparser::ast::r#type::array_type::ArrayType;
use crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
use crate::com::github::javaparser::ast::r#type::intersection_type::IntersectionType;
use crate::com::github::javaparser::ast::r#type::primitive_type::PrimitiveType;
use crate::com::github::javaparser::ast::r#type::type_parameter::TypeParameter;
use crate::com::github::javaparser::ast::r#type::union_type::UnionType;
use crate::com::github::javaparser::ast::r#type::unknown_type::UnknownType;
use crate::com::github::javaparser::ast::r#type::var_type::VarType;
use crate::com::github::javaparser::ast::r#type::void_type::VoidType;
use crate::com::github::javaparser::ast::r#type::wildcard_type::WildcardType;
use java::util::function::BiFunction;

/*
 * A visitor who applies a function (based on a range) on each node of the AST and retains the node selected by the function.
 * An example usage might be to find the node that encompasses a range (the covering node).
 */
pub trait NodeFinderVisitor: crate::com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter {
	/// Returns the covering node. If more than one nodes are covering the selection,
	/// the returned node is last covering node found in a top-down traversal of the
	/// AST
	/// @return Node
	fn get_selected_node(&self) -> crate::com::github::javaparser::ast::node::Node;
}

pub struct NodeFinderVisitor {
	base: crate::com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter,
	selected_node: crate::com::github::javaparser::ast::node::Node,
}

impl crate::com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter for NodeFinderVisitor {
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
	fn visit(&mut self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::range::Range) {
		{
			n.get_members().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_modifiers().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_name().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		{
			n.get_annotations().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if n.get_comment().isPresent() {
			n.get_comment().get().accept(self, arg);
			if self.selected_node != null {
				return;
			}
		}
		if crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn.apply(n, arg) {
			self.selected_node = n;
		}
		return;
	}
}

impl crate::com::github::javaparser::ast::visitor::node_finder_visitor::NodeFinderVisitor for NodeFinderVisitor {
	/// Returns the covering node. If more than one nodes are covering the selection,
	/// the returned node is last covering node found in a top-down traversal of the
	/// AST
	/// @return Node
	fn get_selected_node(&self) -> crate::com::github::javaparser::ast::node::Node { self.selected_node }
}

impl NodeFinderVisitor {
	pub fn new(r#fn: &java::util::function::BiFunction) -> crate::com::github::javaparser::ast::visitor::node_finder_visitor::NodeFinderVisitor {
		let mut self_ = NodeFinderVisitor {
			base: crate::com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter::new(),
			selected_node: null,
		};

		crate::com::github::javaparser::ast::visitor::node_finder_visitor::fn = r#fn;
		self_
	}
}

impl crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor for NodeFinderVisitor {}

pub static fConveringNode: java::util::function::BiFunction = |n: &Node, range: &Range| {
	return n.has_range() && n.get_range().get().contains(range);
};

static fn: java::util::function::BiFunction;