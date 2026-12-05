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
pub struct ObjectIdentityHashCodeVisitor;

impl ObjectIdentityHashCodeVisitor {
	pub fn hash_code(node: &Node) -> i32 {
		return node.accept(crate::com::github::javaparser::ast::visitor::object_identity_hash_code_visitor::SINGLETON, null);
	}

	pub fn visit(&self, n: &AnnotationDeclaration, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &AnnotationMemberDeclaration, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ArrayAccessExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ArrayCreationExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ArrayCreationLevel, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ArrayInitializerExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ArrayType, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &AssertStmt, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &AssignExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &BinaryExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &BlockComment, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &BlockStmt, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &BooleanLiteralExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &BreakStmt, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &CastExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &CatchClause, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &CharLiteralExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ClassExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ClassOrInterfaceDeclaration, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ClassOrInterfaceType, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &CompilationUnit, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ConditionalExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ConstructorDeclaration, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ContinueStmt, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &DoStmt, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &DoubleLiteralExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &EmptyStmt, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &EnclosedExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &EnumConstantDeclaration, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &EnumDeclaration, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ExplicitConstructorInvocationStmt, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ExpressionStmt, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &FieldAccessExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &FieldDeclaration, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ForStmt, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ForEachStmt, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &IfStmt, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ImportDeclaration, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &InitializerDeclaration, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &InstanceOfExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &IntegerLiteralExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &IntersectionType, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &TraditionalJavadocComment, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &LabeledStmt, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &LambdaExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &LineComment, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &LocalClassDeclarationStmt, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &LocalRecordDeclarationStmt, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &LongLiteralExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &MarkerAnnotationExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &MemberValuePair, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &MethodCallExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &MethodDeclaration, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &MethodReferenceExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &NameExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &Name, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &NodeList, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &NormalAnnotationExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &NullLiteralExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ObjectCreationExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &PackageDeclaration, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &Parameter, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &PrimitiveType, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ReturnStmt, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &SimpleName, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &SingleMemberAnnotationExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &StringLiteralExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &SuperExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &SwitchEntry, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &SwitchStmt, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &SynchronizedStmt, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ThisExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ThrowStmt, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &TryStmt, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &TypeExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &TypeParameter, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &UnaryExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &UnionType, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &UnknownType, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &VariableDeclarationExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &VariableDeclarator, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &VoidType, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &WhileStmt, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &WildcardType, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ModuleDeclaration, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ModuleRequiresDirective, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ModuleExportsDirective, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ModuleProvidesDirective, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ModuleUsesDirective, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ModuleOpensDirective, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &UnparsableStmt, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &ReceiverParameter, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &VarType, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &Modifier, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &SwitchExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &YieldStmt, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &TextBlockLiteralExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &TypePatternExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &RecordDeclaration, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &CompactConstructorDeclaration, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &RecordPatternExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &MatchAllPatternExpr, arg: &Void) -> Integer {
		return n.hash_code();
	}

	pub fn visit(&self, n: &MarkdownComment, arg: &Void) -> Integer {
		return n.hash_code();
	}
}

impl GenericVisitor for ObjectIdentityHashCodeVisitor {}

static SINGLETON: ObjectIdentityHashCodeVisitor = ObjectIdentityHashCodeVisitor::new();