use crate::com::github::javaparser::Range;
use crate::com::github::javaparser::ast::ArrayCreationLevel;
use crate::com::github::javaparser::ast::CompilationUnit;
use crate::com::github::javaparser::ast::ImportDeclaration;
use crate::com::github::javaparser::ast::Modifier;
use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::NodeList;
use crate::com::github::javaparser::ast::PackageDeclaration;
use crate::com::github::javaparser::ast::body::AnnotationDeclaration;
use crate::com::github::javaparser::ast::body::AnnotationMemberDeclaration;
use crate::com::github::javaparser::ast::body::ClassOrInterfaceDeclaration;
use crate::com::github::javaparser::ast::body::CompactConstructorDeclaration;
use crate::com::github::javaparser::ast::body::ConstructorDeclaration;
use crate::com::github::javaparser::ast::body::EnumConstantDeclaration;
use crate::com::github::javaparser::ast::body::EnumDeclaration;
use crate::com::github::javaparser::ast::body::FieldDeclaration;
use crate::com::github::javaparser::ast::body::InitializerDeclaration;
use crate::com::github::javaparser::ast::body::MethodDeclaration;
use crate::com::github::javaparser::ast::body::Parameter;
use crate::com::github::javaparser::ast::body::ReceiverParameter;
use crate::com::github::javaparser::ast::body::RecordDeclaration;
use crate::com::github::javaparser::ast::body::VariableDeclarator;
use crate::com::github::javaparser::ast::comments::BlockComment;
use crate::com::github::javaparser::ast::comments::LineComment;
use crate::com::github::javaparser::ast::comments::TraditionalJavadocComment;
use crate::com::github::javaparser::ast::expr::ArrayAccessExpr;
use crate::com::github::javaparser::ast::expr::ArrayCreationExpr;
use crate::com::github::javaparser::ast::expr::ArrayInitializerExpr;
use crate::com::github::javaparser::ast::expr::AssignExpr;
use crate::com::github::javaparser::ast::expr::BinaryExpr;
use crate::com::github::javaparser::ast::expr::BooleanLiteralExpr;
use crate::com::github::javaparser::ast::expr::CastExpr;
use crate::com::github::javaparser::ast::expr::CharLiteralExpr;
use crate::com::github::javaparser::ast::expr::ClassExpr;
use crate::com::github::javaparser::ast::expr::ConditionalExpr;
use crate::com::github::javaparser::ast::expr::DoubleLiteralExpr;
use crate::com::github::javaparser::ast::expr::EnclosedExpr;
use crate::com::github::javaparser::ast::expr::FieldAccessExpr;
use crate::com::github::javaparser::ast::expr::InstanceOfExpr;
use crate::com::github::javaparser::ast::expr::IntegerLiteralExpr;
use crate::com::github::javaparser::ast::expr::LambdaExpr;
use crate::com::github::javaparser::ast::expr::LongLiteralExpr;
use crate::com::github::javaparser::ast::expr::MarkerAnnotationExpr;
use crate::com::github::javaparser::ast::expr::MemberValuePair;
use crate::com::github::javaparser::ast::expr::MethodCallExpr;
use crate::com::github::javaparser::ast::expr::MethodReferenceExpr;
use crate::com::github::javaparser::ast::expr::Name;
use crate::com::github::javaparser::ast::expr::NameExpr;
use crate::com::github::javaparser::ast::expr::NormalAnnotationExpr;
use crate::com::github::javaparser::ast::expr::NullLiteralExpr;
use crate::com::github::javaparser::ast::expr::ObjectCreationExpr;
use crate::com::github::javaparser::ast::expr::SimpleName;
use crate::com::github::javaparser::ast::expr::SingleMemberAnnotationExpr;
use crate::com::github::javaparser::ast::expr::StringLiteralExpr;
use crate::com::github::javaparser::ast::expr::SuperExpr;
use crate::com::github::javaparser::ast::expr::SwitchExpr;
use crate::com::github::javaparser::ast::expr::TextBlockLiteralExpr;
use crate::com::github::javaparser::ast::expr::ThisExpr;
use crate::com::github::javaparser::ast::expr::TypeExpr;
use crate::com::github::javaparser::ast::expr::TypePatternExpr;
use crate::com::github::javaparser::ast::expr::UnaryExpr;
use crate::com::github::javaparser::ast::expr::VariableDeclarationExpr;
use crate::com::github::javaparser::ast::modules::ModuleDeclaration;
use crate::com::github::javaparser::ast::modules::ModuleExportsDirective;
use crate::com::github::javaparser::ast::modules::ModuleOpensDirective;
use crate::com::github::javaparser::ast::modules::ModuleProvidesDirective;
use crate::com::github::javaparser::ast::modules::ModuleRequiresDirective;
use crate::com::github::javaparser::ast::modules::ModuleUsesDirective;
use crate::com::github::javaparser::ast::stmt::AssertStmt;
use crate::com::github::javaparser::ast::stmt::BlockStmt;
use crate::com::github::javaparser::ast::stmt::BreakStmt;
use crate::com::github::javaparser::ast::stmt::CatchClause;
use crate::com::github::javaparser::ast::stmt::ContinueStmt;
use crate::com::github::javaparser::ast::stmt::DoStmt;
use crate::com::github::javaparser::ast::stmt::EmptyStmt;
use crate::com::github::javaparser::ast::stmt::ExplicitConstructorInvocationStmt;
use crate::com::github::javaparser::ast::stmt::ExpressionStmt;
use crate::com::github::javaparser::ast::stmt::ForEachStmt;
use crate::com::github::javaparser::ast::stmt::ForStmt;
use crate::com::github::javaparser::ast::stmt::IfStmt;
use crate::com::github::javaparser::ast::stmt::LabeledStmt;
use crate::com::github::javaparser::ast::stmt::LocalClassDeclarationStmt;
use crate::com::github::javaparser::ast::stmt::LocalRecordDeclarationStmt;
use crate::com::github::javaparser::ast::stmt::ReturnStmt;
use crate::com::github::javaparser::ast::stmt::SwitchEntry;
use crate::com::github::javaparser::ast::stmt::SwitchStmt;
use crate::com::github::javaparser::ast::stmt::SynchronizedStmt;
use crate::com::github::javaparser::ast::stmt::ThrowStmt;
use crate::com::github::javaparser::ast::stmt::TryStmt;
use crate::com::github::javaparser::ast::stmt::UnparsableStmt;
use crate::com::github::javaparser::ast::stmt::WhileStmt;
use crate::com::github::javaparser::ast::stmt::YieldStmt;
use crate::com::github::javaparser::ast::r#type::ArrayType;
use crate::com::github::javaparser::ast::r#type::ClassOrInterfaceType;
use crate::com::github::javaparser::ast::r#type::IntersectionType;
use crate::com::github::javaparser::ast::r#type::PrimitiveType;
use crate::com::github::javaparser::ast::r#type::TypeParameter;
use crate::com::github::javaparser::ast::r#type::UnionType;
use crate::com::github::javaparser::ast::r#type::UnknownType;
use crate::com::github::javaparser::ast::r#type::VarType;
use crate::com::github::javaparser::ast::r#type::VoidType;
use crate::com::github::javaparser::ast::r#type::WildcardType;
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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
		if self.r#fn.apply(n, arg) {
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

		crate::com::github::javaparser::ast::visitor::node_finder_visitor::NodeFinderVisitor::fn = r#fn;
		self_
	}
}

impl crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor for NodeFinderVisitor {}

pub static fConveringNode: java::util::function::BiFunction = |n: &Node, range: &Range| {
	return n.has_range() && n.get_range().get().contains(range);
};

static fn: java::util::function::BiFunction;