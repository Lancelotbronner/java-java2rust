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

/// A visitor that calculates deep node equality by comparing all properties and child nodes of the node.
/// @author Julio Vilmar Gesser
pub struct ObjectIdentityEqualsVisitor;

impl ObjectIdentityEqualsVisitor {
	pub fn equals(n: &Node, n2: &Node) -> bool {
		return n.accept(crate::com::github::javaparser::ast::visitor::object_identity_equals_visitor::SINGLETON, n2);
	}

	pub fn visit(&self, n: &CompilationUnit, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &PackageDeclaration, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &TypeParameter, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &LineComment, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &BlockComment, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ClassOrInterfaceDeclaration, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &EnumDeclaration, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &EnumConstantDeclaration, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &AnnotationDeclaration, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &AnnotationMemberDeclaration, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &FieldDeclaration, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &VariableDeclarator, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ConstructorDeclaration, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &MethodDeclaration, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &Parameter, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &InitializerDeclaration, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &TraditionalJavadocComment, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ClassOrInterfaceType, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &PrimitiveType, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ArrayType, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ArrayCreationLevel, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &IntersectionType, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &UnionType, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &VoidType, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &WildcardType, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &UnknownType, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ArrayAccessExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ArrayCreationExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ArrayInitializerExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &AssignExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &BinaryExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &CastExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ClassExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ConditionalExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &EnclosedExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &FieldAccessExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &InstanceOfExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &StringLiteralExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &IntegerLiteralExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &LongLiteralExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &CharLiteralExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &DoubleLiteralExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &BooleanLiteralExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &NullLiteralExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &MethodCallExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &NameExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ObjectCreationExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &Name, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &SimpleName, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ThisExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &SuperExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &UnaryExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &VariableDeclarationExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &MarkerAnnotationExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &SingleMemberAnnotationExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &NormalAnnotationExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &MemberValuePair, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ExplicitConstructorInvocationStmt, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &LocalClassDeclarationStmt, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &LocalRecordDeclarationStmt, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &AssertStmt, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &BlockStmt, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &LabeledStmt, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &EmptyStmt, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ExpressionStmt, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &SwitchStmt, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &SwitchEntry, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &BreakStmt, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ReturnStmt, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &IfStmt, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &WhileStmt, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ContinueStmt, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &DoStmt, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ForEachStmt, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ForStmt, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ThrowStmt, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &SynchronizedStmt, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &TryStmt, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &CatchClause, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &LambdaExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &MethodReferenceExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &TypeExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ImportDeclaration, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &NodeList, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ModuleDeclaration, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ModuleRequiresDirective, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ModuleExportsDirective, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ModuleProvidesDirective, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ModuleUsesDirective, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ModuleOpensDirective, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &UnparsableStmt, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &ReceiverParameter, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &VarType, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &Modifier, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &SwitchExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &YieldStmt, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &TextBlockLiteralExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &TypePatternExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &RecordDeclaration, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &CompactConstructorDeclaration, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &RecordPatternExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &MatchAllPatternExpr, arg: &Visitable) -> Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &MarkdownComment, arg: &Visitable) -> Boolean {
		return n == arg;
	}
}

impl GenericVisitor for ObjectIdentityEqualsVisitor {}

static SINGLETON: ObjectIdentityEqualsVisitor = ObjectIdentityEqualsVisitor::new();