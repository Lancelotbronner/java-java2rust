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

/// A visitor that returns nothing, and has default methods that are used when a specific visit method is not
/// overridden.
pub struct VoidVisitorWithDefaults<A>;

impl<A> VoidVisitorWithDefaults {
	/// This will be called by every node visit method that is not overridden.
	pub fn default_action(&self, n: &Node, arg: A) {}

	/// This will be called by the NodeList visit method when it is not overridden.
	pub fn default_action(&self, n: &NodeList, arg: A) {}

	pub fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &AnnotationMemberDeclaration, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ArrayAccessExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ArrayCreationExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ArrayInitializerExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &AssertStmt, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &AssignExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &BinaryExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &BlockComment, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &BlockStmt, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &BooleanLiteralExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &BreakStmt, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &CastExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &CatchClause, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &CharLiteralExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ClassExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ClassOrInterfaceDeclaration, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ClassOrInterfaceType, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &CompilationUnit, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ConditionalExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ConstructorDeclaration, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ContinueStmt, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &DoStmt, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &DoubleLiteralExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &EmptyStmt, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &EnclosedExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &EnumConstantDeclaration, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &EnumDeclaration, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ExplicitConstructorInvocationStmt, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ExpressionStmt, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &FieldAccessExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &FieldDeclaration, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ForEachStmt, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ForStmt, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &IfStmt, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &InitializerDeclaration, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &InstanceOfExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &IntegerLiteralExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &TraditionalJavadocComment, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &LabeledStmt, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &LineComment, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &LongLiteralExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &MarkerAnnotationExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &MemberValuePair, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &MethodCallExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &MethodDeclaration, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &NameExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &NormalAnnotationExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &NullLiteralExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ObjectCreationExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &PackageDeclaration, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &Parameter, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &PrimitiveType, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &Name, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &SimpleName, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ArrayType, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ArrayCreationLevel, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &IntersectionType, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &UnionType, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ReturnStmt, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &SingleMemberAnnotationExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &StringLiteralExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &SuperExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &SwitchEntry, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &SwitchStmt, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &SynchronizedStmt, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ThisExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ThrowStmt, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &TryStmt, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &LocalClassDeclarationStmt, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &LocalRecordDeclarationStmt, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &TypeParameter, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &UnaryExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &UnknownType, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &VariableDeclarationExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &VariableDeclarator, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &VoidType, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &WhileStmt, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &WildcardType, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &LambdaExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &MethodReferenceExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &TypeExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &NodeList, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ImportDeclaration, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ModuleDeclaration, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ModuleRequiresDirective, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ModuleExportsDirective, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ModuleProvidesDirective, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ModuleUsesDirective, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ModuleOpensDirective, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &UnparsableStmt, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ReceiverParameter, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &Modifier, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &VarType, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &SwitchExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &TextBlockLiteralExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &YieldStmt, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &TypePatternExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &RecordDeclaration, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &CompactConstructorDeclaration, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &RecordPatternExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &MatchAllPatternExpr, arg: A) {
		self.default_action(n, arg);
	}

	pub fn visit(&self, n: &MarkdownComment, arg: A) {
		self.default_action(n, arg);
	}
}

impl<A> VoidVisitor for VoidVisitorWithDefaults<A> {}